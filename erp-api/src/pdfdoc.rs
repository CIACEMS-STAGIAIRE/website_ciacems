//! A4 documents on CIACEMS letterhead: standard Helvetica (WinAnsi, no embedding), logo,
//! legal footer. Used by sales documents and by the document templates.

use lopdf::{Document, Object, Stream, dictionary};
use time::Date;

use crate::{modules::sales::settings::Settings, pdfsign::number, pdfsign::pdf_text};

const LOGO: &[u8] = include_bytes!("../assets/logo-ciacems.jpg");
const LOGO_SIZE: (u32, u32) = (240, 177);

pub(crate) const W: f32 = 595.0;
pub(crate) const H: f32 = 842.0;
pub(crate) const LEFT: f32 = 40.0;
pub(crate) const RIGHT: f32 = 555.0;
/// Content stops above this line: the footer is below.
pub(crate) const BOTTOM: f32 = 72.0;

pub(crate) const NAVY: (f32, f32, f32) = (0.008, 0.122, 0.208);
pub(crate) const GREY: (f32, f32, f32) = (0.42, 0.47, 0.53);
pub(crate) const RED: (f32, f32, f32) = (0.75, 0.15, 0.15);
pub(crate) const LIGHT: (f32, f32, f32) = (0.93, 0.95, 0.97);

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Font {
    Regular,
    Bold,
}

const HELVETICA: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278,
    584, 584, 584, 556, 1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667,
    944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556,
    333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];
const HELVETICA_BOLD: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 333, 333,
    584, 584, 584, 611, 975, 722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667,
    944, 667, 667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611, 611, 611,
    389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

fn base_letter(c: char) -> char {
    match c {
        'à' | 'â' | 'ä' | 'á' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' | 'í' => 'i',
        'ô' | 'ö' | 'ó' => 'o',
        'ù' | 'û' | 'ü' | 'ú' => 'u',
        'ç' => 'c',
        'À' | 'Â' | 'Ä' => 'A',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'Î' | 'Ï' => 'I',
        'Ô' | 'Ö' => 'O',
        'Ù' | 'Û' | 'Ü' => 'U',
        'Ç' => 'C',
        '’' | '‘' => '\'',
        '\u{a0}' | '\u{202f}' => ' ',
        _ => c,
    }
}

/// Width of a text in points.
pub(crate) fn width(font: Font, size: f32, s: &str) -> f32 {
    let table = if font == Font::Bold { &HELVETICA_BOLD } else { &HELVETICA };
    let units: u32 = s
        .chars()
        .map(|c| match base_letter(c) {
            c @ ' '..='~' => table[c as usize - 32] as u32,
            '—' | '…' => 1000,
            _ => 556,
        })
        .sum();
    units as f32 * size / 1000.0
}

/// Lines of at most `max` points; long words are cut.
pub(crate) fn wrap(font: Font, size: f32, text: &str, max: f32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.lines() {
        let mut line = String::new();
        for word in para.split_whitespace() {
            let candidate = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
            if width(font, size, &candidate) <= max {
                line = candidate;
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            // A word longer than the line is cut.
            for c in word.chars() {
                if width(font, size, &format!("{line}{c}")) > max && !line.is_empty() {
                    out.push(std::mem::take(&mut line));
                }
                line.push(c);
            }
        }
        out.push(line);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

pub(crate) fn date(d: Option<Date>) -> String {
    d.map(|d| format!("{:02}/{:02}/{}", d.day(), u8::from(d.month()), d.year())).unwrap_or_else(|| "—".into())
}

#[derive(Default)]
pub(crate) struct Page(pub(crate) Vec<u8>);

impl Page {
    pub(crate) fn raw(&mut self, s: &str) {
        self.0.extend_from_slice(s.as_bytes());
        self.0.push(b'\n');
    }
    pub(crate) fn color(&mut self, (r, g, b): (f32, f32, f32)) {
        self.raw(&format!("{} {} {} rg", number(r), number(g), number(b)));
    }
    pub(crate) fn text(&mut self, font: Font, size: f32, x: f32, y: f32, s: &str, color: (f32, f32, f32)) {
        self.color(color);
        let f = if font == Font::Bold { "F2" } else { "F1" };
        self.0.extend_from_slice(format!("BT /{f} {} Tf {} {} Td ", number(size), number(x), number(y)).as_bytes());
        self.0.extend_from_slice(&pdf_text(s));
        self.0.extend_from_slice(b" Tj ET\n");
    }
    pub(crate) fn right(&mut self, font: Font, size: f32, x: f32, y: f32, s: &str, color: (f32, f32, f32)) {
        self.text(font, size, x - width(font, size, s), y, s, color);
    }
    pub(crate) fn center(&mut self, font: Font, size: f32, y: f32, s: &str, color: (f32, f32, f32)) {
        self.text(font, size, (W - width(font, size, s)) / 2.0, y, s, color);
    }
    pub(crate) fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: (f32, f32, f32)) {
        self.color(color);
        self.raw(&format!("{} {} {} {} re f", number(x), number(y), number(w), number(h)));
    }
    pub(crate) fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: (f32, f32, f32)) {
        let (r, g, b) = color;
        self.raw(&format!(
            "{} {} {} RG 0.6 w {} {} m {} {} l S",
            number(r),
            number(g),
            number(b),
            number(x1),
            number(y1),
            number(x2),
            number(y2)
        ));
    }
}

/// Logo, company name, legal name, RCCM and contacts, top left. Returns the height reached.
pub(crate) fn letterhead(p: &mut Page, company: &Settings) -> f32 {
    let logo_h = 46.0;
    let logo_w = logo_h * LOGO_SIZE.0 as f32 / LOGO_SIZE.1 as f32;
    p.raw(&format!("q {} 0 0 {} {} {} cm /Im1 Do Q", number(logo_w), number(logo_h), number(LEFT), number(H - 40.0 - logo_h)));
    let cx = LEFT + logo_w + 12.0;
    p.text(Font::Bold, 13.0, cx, H - 52.0, &company.company_name, NAVY);
    let mut y = H - 64.0;
    if let Some(full_name) = &company.legal_name {
        for line in wrap(Font::Bold, 7.5, full_name, 230.0) {
            p.text(Font::Bold, 7.5, cx, y, &line, GREY);
            y -= 9.5;
        }
        y -= 2.0;
    }
    if let Some(rccm) = &company.rccm {
        p.text(Font::Bold, 7.5, cx, y, &format!("RCCM {rccm}"), NAVY);
        y -= 11.5;
    }
    let contact: Vec<String> = [
        company.address.clone(),
        [company.phone.clone(), company.email.clone()].into_iter().flatten().collect::<Vec<_>>().join(" · ").into(),
        company.website.clone(),
    ]
    .into_iter()
    .flatten()
    .filter(|s| !s.is_empty())
    .collect();
    for line in contact.iter().flat_map(|l| wrap(Font::Regular, 8.0, l, 230.0)) {
        p.text(Font::Regular, 8.0, cx, y, &line, GREY);
        y -= 10.5;
    }

    y
}

/// On every page: legal identity of the company, page number, and the draft mark after page 1.
pub(crate) fn legal_footer(pages: &mut [Page], company: &Settings, draft: bool) {
    let identity = match (&company.legal_form, &company.share_capital) {
        (Some(f), Some(c)) => format!("{}, {f} au capital de {c}", company.company_name),
        (Some(f), None) => format!("{}, {f}", company.company_name),
        (None, Some(c)) => format!("{} au capital de {c}", company.company_name),
        (None, None) => company.company_name.clone(),
    };
    let legal: Vec<String> = [
        Some(identity),
        company.rccm.as_ref().map(|v| format!("RCCM {v}")),
        company.tax_id.as_ref().map(|v| format!("Compte contribuable {v}")),
        company.tax_regime.as_ref().map(|v| format!("Régime : {v}")),
        company.tax_office.as_ref().map(|v| format!("Centre des impôts : {v}")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut legal = wrap(Font::Regular, 7.0, &legal.join(" · "), RIGHT - LEFT - 60.0);
    if let Some(a) = &company.address {
        legal.extend(wrap(Font::Regular, 7.0, &format!("Siège social : {a}"), RIGHT - LEFT - 60.0));
    }
    let count = pages.len();
    for (i, page) in pages.iter_mut().enumerate() {
        page.line(LEFT, 58.0, RIGHT, 58.0, LIGHT);
        let mut fy = 48.0;
        for l in &legal {
            page.center(Font::Regular, 7.0, fy, l, GREY);
            fy -= 9.0;
        }
        page.right(Font::Regular, 7.0, RIGHT, 18.0, &format!("Page {}/{}", i + 1, count), GREY);
        if draft && i > 0 {
            page.right(Font::Bold, 8.0, RIGHT, H - 30.0, "BROUILLON — sans valeur", RED);
        }
    }

}

pub(crate) fn build(pages: Vec<Page>, number: &str, title: &str) -> anyhow::Result<Vec<u8>> {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font = |base: &str| {
        dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => Object::Name(base.as_bytes().to_vec()), "Encoding" => "WinAnsiEncoding" }
    };
    let f1 = doc.add_object(font("Helvetica"));
    let f2 = doc.add_object(font("Helvetica-Bold"));
    let logo = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject", "Subtype" => "Image",
            "Width" => LOGO_SIZE.0 as i64, "Height" => LOGO_SIZE.1 as i64,
            "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8, "Filter" => "DCTDecode",
        },
        LOGO.to_vec(),
    ));
    let resources = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => f1, "F2" => f2 },
        "XObject" => dictionary! { "Im1" => logo },
    });
    let mut kids = Vec::new();
    for page in pages {
        let content = doc.add_object(Stream::new(dictionary! {}, page.0));
        let id = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => pages_id, "Contents" => content, "Resources" => resources,
            "MediaBox" => vec![0.into(), 0.into(), W.into(), H.into()],
        });
        kids.push(Object::Reference(id));
    }
    let count = kids.len() as i64;
    doc.objects.insert(pages_id, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }));
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog);
    let info = doc.add_object(dictionary! {
        "Title" => Object::string_literal(format!("{title} {number}")),
        "Producer" => Object::string_literal("CIACEMS ERP"),
    });
    doc.trailer.set("Info", info);
    doc.compress();
    let mut out = Vec::new();
    doc.save_to(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_and_wrapping() {
        assert_eq!(width(Font::Regular, 10.0, "ab"), 11.12);
        assert!(width(Font::Bold, 10.0, "é") == width(Font::Bold, 10.0, "e"));
        let lines = wrap(Font::Regular, 10.0, "Audit complet du réseau informatique du ministère", 100.0);
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|l| width(Font::Regular, 10.0, l) <= 100.0));
        let long = wrap(Font::Regular, 10.0, &"x".repeat(80), 50.0);
        assert!(long.len() > 1 && long.iter().all(|l| width(Font::Regular, 10.0, l) <= 50.0));
        assert_eq!(wrap(Font::Regular, 10.0, "a\nb", 100.0), vec!["a", "b"]);
    }

    #[test]
    fn dates_are_french() {
        assert_eq!(date(Some(time::macros::date!(2027 - 03 - 09))), "09/03/2027");
        assert_eq!(date(None), "—");
    }
}
