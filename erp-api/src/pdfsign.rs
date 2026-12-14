//! Signed copy of a PDF for the signature book (parapheur).
//!
//! The signed file is an *incremental update* of the original (ISO 32000-1, 7.5.6): the
//! submitted bytes are kept unchanged at the start of the file, and the update only adds
//! a footer on every page and a certificate page at the end. Anyone can check that the
//! first `size` bytes of the signed file still have the fingerprint shown on the
//! certificate.

use lopdf::{Dictionary, Document, IncrementalDocument, Object, ObjectId, Stream, dictionary};

/// What a PDF looks like once checked: its number of pages.
pub struct Checked {
    pub pages: u32,
}

/// Refuses what cannot be signed reliably: unreadable, encrypted or empty files.
pub fn check(bytes: &[u8]) -> Result<Checked, &'static str> {
    let doc = Document::load_mem(bytes).map_err(|_| "Ce PDF est illisible ou endommagé.")?;
    if doc.trailer.has(b"Encrypt") || doc.was_encrypted() {
        return Err("Ce PDF est protégé par un mot de passe ou chiffré : enregistrez-en une copie sans protection.");
    }
    let pages = doc.get_pages().len() as u32;
    if pages == 0 {
        return Err("Ce PDF ne contient aucune page.");
    }
    Ok(Checked { pages })
}

pub struct SignInfo<'a> {
    pub reference: &'a str,
    pub title: &'a str,
    pub file_name: &'a str,
    pub version: i32,
    pub pages: u32,
    pub original_size: u64,
    pub original_sha256: &'a str,
    pub requester: &'a str,
    /// "9 décembre 2026 à 10:42"
    pub submitted_at: &'a str,
    pub signer: &'a str,
    pub signer_function: &'a str,
    pub signer_email: &'a str,
    pub signed_at: &'a str,
    pub ip: &'a str,
    pub comment: Option<&'a str>,
}

const FONT: &[u8] = b"CiaSignF1";
const FONT_BOLD: &[u8] = b"CiaSignF2";

/// Text for a PDF string in WinAnsiEncoding, escaped.
pub(crate) fn pdf_text(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() + 2);
    out.push(b'(');
    for c in s.chars() {
        let b = match c {
            '(' | ')' | '\\' => {
                out.push(b'\\');
                c as u8
            }
            '\u{20}'..='\u{7e}' => c as u8,
            '\u{a0}'..='\u{ff}' => c as u32 as u8,
            '€' => 0x80,
            '…' => 0x85,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '•' => 0x95,
            '–' => 0x96,
            '—' => 0x97,
            '\u{202f}' => 0xa0,
            _ => b'?',
        };
        out.push(b);
    }
    out.push(b')');
    out
}

/// Approximate width of Helvetica text, enough to fit lines on a page.
fn text_width(s: &str, size: f32) -> f32 {
    s.chars()
        .map(|c| match c {
            'i' | 'j' | 'l' | '.' | ',' | ':' | ';' | '\'' | '’' | '|' | '!' | ' ' => 0.278,
            'f' | 't' | 'r' | 'I' | '(' | ')' | '/' | '-' => 0.333,
            'm' | 'M' | 'W' => 0.833,
            'w' => 0.722,
            'A'..='Z' => 0.667,
            '0'..='9' => 0.556,
            _ => 0.556,
        })
        .sum::<f32>()
        * size
}

/// Cuts a string to fit a width, with an ellipsis.
fn fit(s: &str, size: f32, width: f32) -> String {
    if text_width(s, size) <= width {
        return s.to_owned();
    }
    let mut out = String::new();
    for c in s.chars() {
        if text_width(&out, size) + text_width(&format!("{c}…"), size) > width {
            break;
        }
        out.push(c);
    }
    out.push('…');
    out
}

/// Splits a paragraph into lines that fit a width.
fn wrap(s: &str, size: f32, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        let candidate = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if text_width(&candidate, size) > width && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
            line = word.to_owned();
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

pub(crate) fn number(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn as_f32(o: &Object) -> Option<f32> {
    match o {
        Object::Integer(i) => Some(*i as f32),
        Object::Real(r) => Some(*r as f32),
        _ => None,
    }
}

/// A page attribute that may be inherited from the page tree (MediaBox, CropBox, Rotate).
fn inherited<'a>(doc: &'a Document, page: &'a Dictionary, key: &[u8]) -> Option<&'a Object> {
    let mut node = page;
    for _ in 0..64 {
        if let Ok(v) = node.get(key) {
            return doc.dereference(v).ok().map(|(_, o)| o);
        }
        let parent = node.get(b"Parent").and_then(Object::as_reference).ok()?;
        node = doc.get_dictionary(parent).ok()?;
    }
    None
}

/// Visible box of a page (x0, y0, x1, y1) and its rotation.
fn page_geometry(doc: &Document, page_id: ObjectId) -> ([f32; 4], i64) {
    let Ok(page) = doc.get_dictionary(page_id) else { return ([0.0, 0.0, 595.28, 841.89], 0) };
    let rect = |key: &[u8]| -> Option<[f32; 4]> {
        let arr = inherited(doc, page, key)?.as_array().ok()?;
        let v: Vec<f32> = arr.iter().filter_map(|o| doc.dereference(o).ok().and_then(|(_, o)| as_f32(o))).collect();
        (v.len() == 4).then(|| [v[0].min(v[2]), v[1].min(v[3]), v[0].max(v[2]), v[1].max(v[3])])
    };
    let media = rect(b"MediaBox").unwrap_or([0.0, 0.0, 612.0, 792.0]);
    let bx = match rect(b"CropBox") {
        // The crop box is clipped to the media box.
        Some(c) => [c[0].max(media[0]), c[1].max(media[1]), c[2].min(media[2]), c[3].min(media[3])],
        None => media,
    };
    let rotate = inherited(doc, page, b"Rotate").and_then(|o| o.as_i64().ok()).unwrap_or(0).rem_euclid(360);
    (bx, rotate)
}

/// Matrix from "as displayed" coordinates (origin at the bottom left of what the reader
/// sees) to the page's own coordinates, and the displayed width and height.
fn display_matrix(bx: [f32; 4], rotate: i64) -> (String, f32, f32) {
    let (x0, y0, w, h) = (bx[0], bx[1], bx[2] - bx[0], bx[3] - bx[1]);
    let n = number;
    match rotate {
        90 => (format!("0 1 -1 0 {} {} cm", n(x0 + w), n(y0)), h, w),
        180 => (format!("-1 0 0 -1 {} {} cm", n(x0 + w), n(y0 + h)), w, h),
        270 => (format!("0 -1 1 0 {} {} cm", n(x0), n(y0 + h)), h, w),
        _ => (format!("1 0 0 1 {} {} cm", n(x0), n(y0)), w, h),
    }
}

fn font_dict(base: &str) -> Dictionary {
    dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => Object::Name(base.as_bytes().to_vec()),
        "Encoding" => "WinAnsiEncoding",
    }
}

/// Adds our two fonts to a page's resources, following references to shared dictionaries.
fn add_fonts(inc: &mut IncrementalDocument, page_id: ObjectId, regular: ObjectId, bold: ObjectId) -> lopdf::Result<()> {
    let font_ref = {
        let res = inc.get_or_create_resources(page_id)?.as_dict_mut()?;
        match res.get(b"Font") {
            Ok(Object::Reference(id)) => Some(*id),
            Ok(Object::Dictionary(_)) => None,
            _ => {
                res.set("Font", Dictionary::new());
                None
            }
        }
    };
    let fonts = match font_ref {
        Some(id) => {
            inc.opt_clone_object_to_new_document(id)?;
            inc.new_document.get_object_mut(id)?.as_dict_mut()?
        }
        None => inc.get_or_create_resources(page_id)?.as_dict_mut()?.get_mut(b"Font")?.as_dict_mut()?,
    };
    fonts.set(FONT, Object::Reference(regular));
    fonts.set(FONT_BOLD, Object::Reference(bold));
    Ok(())
}

/// The streams that make up a page's content, as references.
fn page_contents(doc: &Document, page_id: ObjectId) -> Vec<Object> {
    let Ok(page) = doc.get_dictionary(page_id) else { return vec![] };
    match page.get(b"Contents") {
        Ok(Object::Reference(id)) => match doc.get_object(*id) {
            Ok(Object::Array(arr)) => arr.clone(),
            _ => vec![Object::Reference(*id)],
        },
        Ok(Object::Array(arr)) => arr.clone(),
        _ => vec![],
    }
}

struct Canvas(Vec<u8>);

impl Canvas {
    fn text(&mut self, font: &[u8], size: f32, x: f32, y: f32, s: &str) {
        self.0.extend_from_slice(b"BT /");
        self.0.extend_from_slice(font);
        self.0.extend_from_slice(format!(" {} Tf {} {} Td ", number(size), number(x), number(y)).as_bytes());
        self.0.extend_from_slice(&pdf_text(s));
        self.0.extend_from_slice(b" Tj ET\n");
    }
    fn raw(&mut self, s: &str) {
        self.0.extend_from_slice(s.as_bytes());
        self.0.push(b'\n');
    }
}

/// Builds the signed copy. Runs in a blocking thread (parsing a large PDF takes time).
pub fn sign(original: &[u8], info: &SignInfo) -> anyhow::Result<Vec<u8>> {
    let prev = Document::load_mem(original)?;
    if prev.trailer.has(b"Encrypt") || prev.was_encrypted() {
        anyhow::bail!("encrypted PDF");
    }
    let pages = prev.get_pages();
    let page_count = pages.len();
    let root_pages = prev.catalog()?.get(b"Pages")?.as_reference()?;
    let geometry: Vec<(ObjectId, [f32; 4], i64, Vec<Object>)> =
        pages.values().map(|&id| {
            let (bx, rot) = page_geometry(&prev, id);
            (id, bx, rot, page_contents(&prev, id))
        }).collect();

    let mut inc = IncrementalDocument::create_from(original.to_vec(), prev);
    let regular = inc.new_document.add_object(font_dict("Helvetica"));
    let bold = inc.new_document.add_object(font_dict("Helvetica-Bold"));

    // 1. Footer on every page. The original content is wrapped in q … Q so that whatever
    //    graphics state it leaves behind does not move or hide the footer.
    let save = inc.new_document.add_object(Stream::new(Dictionary::new(), b"q\n".to_vec()));
    for (i, (page_id, bx, rotate, contents)) in geometry.iter().enumerate() {
        let (matrix, w, _h) = display_matrix(*bx, *rotate);
        let line = format!(
            "Signé électroniquement par {} le {} — {} — page {}/{}",
            info.signer, info.signed_at, info.reference, i + 1, page_count + 1
        );
        let size = 6.5;
        let line = fit(&line, size, w - 24.0);
        let width = text_width(&line, size);
        let mut c = Canvas(Vec::new());
        c.raw("Q q");
        c.raw(&matrix);
        // A light band so the footer stays legible over whatever is at the bottom.
        c.raw(&format!("1 1 1 rg 0.86 0.87 0.9 RG 0.5 w {} 4 {} 13 re B", number(8.0), number(width + 8.0)));
        c.raw("0.11 0.12 0.15 rg");
        c.text(FONT, size, 12.0, 8.4, &line);
        c.raw("Q");
        let stamp = inc.new_document.add_object(Stream::new(Dictionary::new(), c.0));
        add_fonts(&mut inc, *page_id, regular, bold)?;
        let mut list = Vec::with_capacity(contents.len() + 2);
        list.push(Object::Reference(save));
        list.extend(contents.iter().cloned());
        list.push(Object::Reference(stamp));
        inc.opt_clone_object_to_new_document(*page_id)?;
        inc.new_document.get_object_mut(*page_id)?.as_dict_mut()?.set("Contents", list);
    }

    // 2. Certificate page, added at the end of the document.
    let content = certificate(info, page_count as u32 + 1);
    let content_id = inc.new_document.add_object(Stream::new(Dictionary::new(), content));
    let page = dictionary! {
        "Type" => "Page",
        "Parent" => Object::Reference(root_pages),
        "MediaBox" => vec![0.into(), 0.into(), Object::Real(595.28), Object::Real(841.89)],
        "Resources" => dictionary! {
            "Font" => dictionary! {
                "CiaSignF1" => Object::Reference(regular),
                "CiaSignF2" => Object::Reference(bold),
            },
        },
        "Contents" => Object::Reference(content_id),
    };
    let page_id = inc.new_document.add_object(page);
    inc.opt_clone_object_to_new_document(root_pages)?;
    let root = inc.new_document.get_object_mut(root_pages)?.as_dict_mut()?;
    let mut kids = root.get(b"Kids").and_then(Object::as_array).cloned().unwrap_or_default();
    kids.push(Object::Reference(page_id));
    root.set("Kids", kids);
    let count = root.get(b"Count").and_then(Object::as_i64).unwrap_or(page_count as i64);
    root.set("Count", count + 1);

    let mut out = Vec::with_capacity(original.len() + 16 * 1024);
    inc.save_to(&mut out)?;
    Ok(out)
}

fn certificate(info: &SignInfo, page_no: u32) -> Vec<u8> {
    let mut c = Canvas(Vec::new());
    let (left, right) = (56.0, 595.28 - 56.0);
    let width = right - left;
    // Header band.
    c.raw("0.07 0.08 0.1 rg 0 761.89 595.28 80 re f");
    c.raw("0.93 0.45 0.1 rg 56 793 22 22 re f");
    c.raw("1 1 1 rg");
    c.text(FONT_BOLD, 13.0, 62.0, 799.0, "C");
    c.text(FONT_BOLD, 15.0, 88.0, 806.0, "Certificat de signature électronique");
    c.raw("0.75 0.77 0.8 rg");
    c.text(FONT, 9.0, 88.0, 792.0, "CIACEMS · Parapheur de l’ERP");

    let mut y = 728.0;
    c.raw("0.11 0.12 0.15 rg");
    for line in wrap(info.title, 14.0, width).into_iter().take(3) {
        c.text(FONT_BOLD, 14.0, left, y, &line);
        y -= 18.0;
    }
    c.raw("0.4 0.42 0.47 rg");
    c.text(FONT, 9.5, left, y, &format!("Référence {} · version {}", info.reference, info.version));
    y -= 28.0;

    let row = |c: &mut Canvas, y: &mut f32, label: &str, value: &str| {
        c.raw("0.4 0.42 0.47 rg");
        c.text(FONT, 8.5, left, *y, label);
        c.raw("0.11 0.12 0.15 rg");
        let lines = wrap(value, 10.0, width - 150.0);
        for (i, l) in lines.iter().enumerate() {
            c.text(FONT, 10.0, left + 150.0, *y - i as f32 * 13.0, l);
        }
        *y -= 13.0 * lines.len().max(1) as f32 + 9.0;
        c.raw(&format!("0.9 0.91 0.93 RG 0.5 w {} {} m {} {} l S", number(left), number(*y + 4.0), number(right), number(*y + 4.0)));
        *y -= 9.0;
    };

    let section = |c: &mut Canvas, y: &mut f32, title: &str| {
        c.raw("0.93 0.45 0.1 rg");
        c.text(FONT_BOLD, 9.0, left, *y, &title.to_uppercase());
        *y -= 20.0;
    };

    section(&mut c, &mut y, "Signature");
    row(&mut c, &mut y, "Signataire", &format!("{} — {}", info.signer, info.signer_function));
    row(&mut c, &mut y, "Compte", info.signer_email);
    row(&mut c, &mut y, "Date et heure", &format!("{} (heure d’Abidjan, GMT)", info.signed_at));
    row(&mut c, &mut y, "Adresse IP", info.ip);
    row(
        &mut c,
        &mut y,
        "Méthode",
        "Signature électronique simple : accord donné dans l’ERP après confirmation du mot de passe du compte, \
         dans une session ouverte avec un code de vérification envoyé par e-mail.",
    );
    if let Some(comment) = info.comment {
        row(&mut c, &mut y, "Commentaire", comment);
    }
    y -= 6.0;
    section(&mut c, &mut y, "Document soumis");
    row(&mut c, &mut y, "Fichier", info.file_name);
    row(&mut c, &mut y, "Pages", &format!("{} (cette page de certificat en plus)", info.pages));
    row(&mut c, &mut y, "Taille", &format!("{} octets", info.original_size));
    row(&mut c, &mut y, "Empreinte SHA-256", &format!("{} {}", &info.original_sha256[..32], &info.original_sha256[32..]));
    row(&mut c, &mut y, "Préparé par", &format!("{}, le {}", info.requester, info.submitted_at));

    y -= 6.0;
    section(&mut c, &mut y, "Vérification");
    c.raw("0.25 0.27 0.31 rg");
    let note = format!(
        "Ce fichier contient le document soumis à l’identique : ses {} premiers octets sont le fichier d’origine, \
         dont l’empreinte SHA-256 est indiquée ci-dessus. La signature y a été ajoutée par une mise à jour \
         incrémentale (pied de page sur chaque page et ce certificat). Le journal de la demande est conservé dans l’ERP.",
        info.original_size
    );
    for line in wrap(&note, 9.0, width) {
        c.text(FONT, 9.0, left, y, &line);
        y -= 12.5;
    }

    c.raw("0.55 0.57 0.62 rg");
    c.text(FONT, 7.5, left, 40.0, &format!("{} — page {}/{}", info.reference, page_no, page_no));
    c.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_escaped_and_encoded() {
        assert_eq!(pdf_text("a(b)\\é—"), b"(a\\(b\\)\\\\\xe9\x97)".to_vec());
        assert_eq!(pdf_text("漢"), b"(?)".to_vec());
    }

    #[test]
    fn lines_fit() {
        let lines = wrap("un deux trois quatre cinq six sept huit neuf dix", 10.0, 60.0);
        assert!(lines.len() > 2);
        assert!(lines.iter().all(|l| text_width(l, 10.0) <= 60.0 || !l.contains(' ')));
        assert!(fit(&"x".repeat(500), 8.0, 100.0).ends_with('…'));
    }
}
