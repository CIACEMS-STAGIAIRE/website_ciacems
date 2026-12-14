//! Quotes, invoices and credit notes printed as A4 PDF (standard Helvetica fonts, no embedding).

use axum::{
    extract::{Path, State},
    http::header,
    response::{IntoResponse, Response},
};
use lopdf::{Document, Object, Stream, dictionary};
use time::Date;
use uuid::Uuid;

use super::{
    ROLES,
    documents::{self, Full},
    money::{self, Totals, group, quantity},
};
use crate::{auth::CurrentUser, error::AppResult, modules::require_roles, pdfsign::number, pdfsign::pdf_text, state::AppState};

const LOGO: &[u8] = include_bytes!("../../../assets/logo-ciacems.jpg");
const LOGO_SIZE: (u32, u32) = (240, 177);

const W: f32 = 595.0;
const H: f32 = 842.0;
const LEFT: f32 = 40.0;
const RIGHT: f32 = 555.0;
/// Content stops above this line: the footer is below.
const BOTTOM: f32 = 72.0;

const NAVY: (f32, f32, f32) = (0.008, 0.122, 0.208);
const GREY: (f32, f32, f32) = (0.42, 0.47, 0.53);
const RED: (f32, f32, f32) = (0.75, 0.15, 0.15);
const LIGHT: (f32, f32, f32) = (0.93, 0.95, 0.97);

#[derive(Clone, Copy, PartialEq)]
enum Font {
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
fn width(font: Font, size: f32, s: &str) -> f32 {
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
fn wrap(font: Font, size: f32, text: &str, max: f32) -> Vec<String> {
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

fn date(d: Option<Date>) -> String {
    d.map(|d| format!("{:02}/{:02}/{}", d.day(), u8::from(d.month()), d.year())).unwrap_or_else(|| "—".into())
}

fn fcfa(n: i64) -> String {
    format!("{} FCFA", group(n))
}

#[derive(Default)]
struct Page(Vec<u8>);

impl Page {
    fn raw(&mut self, s: &str) {
        self.0.extend_from_slice(s.as_bytes());
        self.0.push(b'\n');
    }
    fn color(&mut self, (r, g, b): (f32, f32, f32)) {
        self.raw(&format!("{} {} {} rg", number(r), number(g), number(b)));
    }
    fn text(&mut self, font: Font, size: f32, x: f32, y: f32, s: &str, color: (f32, f32, f32)) {
        self.color(color);
        let f = if font == Font::Bold { "F2" } else { "F1" };
        self.0.extend_from_slice(format!("BT /{f} {} Tf {} {} Td ", number(size), number(x), number(y)).as_bytes());
        self.0.extend_from_slice(&pdf_text(s));
        self.0.extend_from_slice(b" Tj ET\n");
    }
    fn right(&mut self, font: Font, size: f32, x: f32, y: f32, s: &str, color: (f32, f32, f32)) {
        self.text(font, size, x - width(font, size, s), y, s, color);
    }
    fn center(&mut self, font: Font, size: f32, y: f32, s: &str, color: (f32, f32, f32)) {
        self.text(font, size, (W - width(font, size, s)) / 2.0, y, s, color);
    }
    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: (f32, f32, f32)) {
        self.color(color);
        self.raw(&format!("{} {} {} {} re f", number(x), number(y), number(w), number(h)));
    }
    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: (f32, f32, f32)) {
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

/// Column positions of the lines table: description (left), then right edges.
const COL_DESC_W: f32 = 228.0;
const COL_QTY: f32 = 312.0;
const COL_UNIT: f32 = 318.0;
const COL_PRICE: f32 = 420.0;
const COL_DISC: f32 = 452.0;
const COL_TVA: f32 = 485.0;

fn table_header(p: &mut Page, y: f32) -> f32 {
    p.fill(LEFT, y - 6.0, RIGHT - LEFT, 20.0, NAVY);
    let white = (1.0, 1.0, 1.0);
    p.text(Font::Bold, 8.0, LEFT + 6.0, y, "Désignation", white);
    p.right(Font::Bold, 8.0, COL_QTY, y, "Qté", white);
    p.text(Font::Bold, 8.0, COL_UNIT, y, "Unité", white);
    p.right(Font::Bold, 8.0, COL_PRICE, y, "P.U. HT", white);
    p.right(Font::Bold, 8.0, COL_DISC, y, "Rem.", white);
    p.right(Font::Bold, 8.0, COL_TVA, y, "TVA", white);
    p.right(Font::Bold, 8.0, RIGHT - 6.0, y, "Montant HT", white);
    y - 22.0
}

fn title(kind: &str) -> &'static str {
    match kind {
        "devis" => "DEVIS",
        "avoir" => "AVOIR",
        _ => "FACTURE",
    }
}

/// The PDF of a document.
pub fn render(full: &Full, totals: &Totals) -> anyhow::Result<Vec<u8>> {
    let r = &full.row;
    let company = &full.company;
    let draft = r.status == "brouillon";
    let mut pages: Vec<Page> = vec![Page::default()];
    let mut p = pages.pop().unwrap();

    // Header: logo and company, title and number.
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

    p.right(Font::Bold, 22.0, RIGHT, H - 56.0, title(&r.kind), NAVY);
    p.right(Font::Bold, 11.0, RIGHT, H - 72.0, r.number.as_deref().unwrap_or("Brouillon"), NAVY);
    p.right(Font::Regular, 8.5, RIGHT, H - 86.0, &format!("Date : {}", date(r.issue_date)), GREY);
    let due_label = match r.kind.as_str() {
        "devis" => Some("Valable jusqu'au"),
        "facture" => Some("Échéance"),
        _ => None,
    };
    if let Some(label) = due_label {
        p.right(Font::Regular, 8.5, RIGHT, H - 97.0, &format!("{label} : {}", date(r.due_date)), GREY);
    }
    if draft {
        p.right(Font::Bold, 9.0, RIGHT, H - 110.0, "BROUILLON — sans valeur", RED);
    }

    // Client box (right) and subject (left), below the header.
    let top = (H - 128.0).min(y - 6.0);
    let c = &full.client;
    let mut client_lines: Vec<(Font, f32, String)> = vec![(Font::Bold, 10.5, c.name.clone())];
    for v in [c.contact_name.as_ref().map(|n| format!("À l'attention de {n}")), c.address.clone(), c.city.clone(), c.phone.clone(), c.email.clone()]
        .into_iter()
        .flatten()
    {
        client_lines.push((Font::Regular, 8.5, v));
    }
    if let Some(t) = &c.tax_id {
        client_lines.push((Font::Regular, 8.5, format!("Compte contribuable : {t}")));
    }
    let box_x = 322.0;
    let box_w = RIGHT - box_x;
    let wrapped: Vec<(Font, f32, String)> =
        client_lines.into_iter().flat_map(|(f, s, t)| wrap(f, s, &t, box_w - 20.0).into_iter().map(move |l| (f, s, l))).collect();
    let box_h = 26.0 + wrapped.iter().map(|(_, s, _)| s + 3.5).sum::<f32>();
    p.fill(box_x, top - box_h, box_w, box_h, LIGHT);
    p.text(Font::Bold, 7.0, box_x + 10.0, top - 13.0, "CLIENT", GREY);
    let mut cy = top - 27.0;
    for (f, s, l) in &wrapped {
        p.text(*f, *s, box_x + 10.0, cy, l, NAVY);
        cy -= s + 3.5;
    }

    let mut ly = top - 13.0;
    if r.kind == "avoir"
        && let Some(n) = &r.source_number
    {
        p.text(Font::Bold, 9.0, LEFT, ly, &format!("Avoir sur la facture {n}"), NAVY);
        ly -= 14.0;
    }
    if let Some(s) = &r.subject {
        p.text(Font::Bold, 7.0, LEFT, ly, "OBJET", GREY);
        ly -= 12.0;
        for l in wrap(Font::Regular, 9.5, s, 265.0) {
            p.text(Font::Regular, 9.5, LEFT, ly, &l, NAVY);
            ly -= 12.5;
        }
    }
    if let Some(proj) = &r.project_name {
        p.text(Font::Regular, 8.5, LEFT, ly - 2.0, &format!("Projet : {proj}"), GREY);
        ly -= 14.0;
    }

    // Lines.
    let mut y = (top - box_h).min(ly) - 22.0;
    y = table_header(&mut p, y);
    for (i, l) in full.lines.iter().enumerate() {
        let desc = wrap(Font::Regular, 8.5, &l.description, COL_DESC_W - 6.0);
        let row_h = desc.len() as f32 * 11.0 + 7.0;
        if y - row_h < BOTTOM {
            pages.push(std::mem::take(&mut p));
            y = table_header(&mut p, H - 50.0);
        }
        if i % 2 == 1 {
            p.fill(LEFT, y - row_h + 9.0, RIGHT - LEFT, row_h, LIGHT);
        }
        for (k, d) in desc.iter().enumerate() {
            p.text(Font::Regular, 8.5, LEFT + 6.0, y - k as f32 * 11.0, d, NAVY);
        }
        p.right(Font::Regular, 8.5, COL_QTY, y, &quantity(l.quantity), NAVY);
        p.text(Font::Regular, 8.5, COL_UNIT, y, l.unit.as_deref().unwrap_or(""), NAVY);
        p.right(Font::Regular, 8.5, COL_PRICE, y, &group(l.unit_price), NAVY);
        p.right(Font::Regular, 8.5, COL_DISC, y, &if l.discount_pct > 0 { format!("{} %", l.discount_pct) } else { "—".into() }, NAVY);
        p.right(Font::Regular, 8.5, COL_TVA, y, &format!("{} %", l.tva_rate), NAVY);
        p.right(Font::Regular, 8.5, RIGHT - 6.0, y, &group(l.total_ht), NAVY);
        y -= row_h;
    }
    p.line(LEFT, y + 6.0, RIGHT, y + 6.0, GREY);

    // Totals.
    let mut rows: Vec<(String, String, bool)> = vec![("Total HT".into(), fcfa(totals.ht), false)];
    for t in &totals.by_rate {
        if t.rate == 0 {
            rows.push((format!("Exonéré de TVA (base {})", group(t.base)), fcfa(0), false));
        } else {
            rows.push((format!("TVA {} % (base {})", t.rate, group(t.base)), fcfa(t.tva), false));
        }
    }
    rows.push(("Total TTC".into(), fcfa(totals.ttc), true));
    if r.kind == "facture" && !draft && (r.paid > 0 || r.credited > 0) {
        if r.credited > 0 {
            rows.push(("Avoirs".into(), fcfa(-r.credited), false));
        }
        if r.paid > 0 {
            rows.push(("Déjà réglé".into(), fcfa(-r.paid), false));
        }
        rows.push(("Reste à payer".into(), fcfa(r.remaining().unwrap_or(0)), true));
    }
    let what = match r.kind.as_str() {
        "devis" => "le présent devis",
        "avoir" => "le présent avoir",
        _ => "la présente facture",
    };
    let words = format!(
        "Arrêté {what} à la somme de {} francs CFA ({}).",
        money::in_words(totals.ttc),
        group(totals.ttc)
    );
    let words = wrap(Font::Regular, 8.5, &words, RIGHT - LEFT);
    let needed = rows.len() as f32 * 17.0 + 20.0 + words.len() as f32 * 11.0;
    if y - needed < BOTTOM {
        pages.push(std::mem::take(&mut p));
        y = H - 50.0;
    }
    y -= 12.0;
    let tx = 330.0;
    for (label, value, strong) in &rows {
        if *strong {
            p.fill(tx, y - 6.0, RIGHT - tx, 18.0, NAVY);
            p.text(Font::Bold, 9.5, tx + 8.0, y, label, (1.0, 1.0, 1.0));
            p.right(Font::Bold, 9.5, RIGHT - 8.0, y, value, (1.0, 1.0, 1.0));
        } else {
            p.text(Font::Regular, 8.5, tx + 8.0, y, label, GREY);
            p.right(Font::Regular, 8.5, RIGHT - 8.0, y, value, NAVY);
        }
        y -= if *strong { 20.0 } else { 15.0 };
    }
    y -= 8.0;
    for l in &words {
        p.text(Font::Regular, 8.5, LEFT, y, l, NAVY);
        y -= 11.0;
    }

    // Signature of the manager.
    if r.kind != "avoir"
        && let Some(name) = &company.signatory_name
    {
        if y - 60.0 < BOTTOM {
            pages.push(std::mem::take(&mut p));
            y = H - 50.0;
        }
        y -= 8.0;
        let sx = 360.0;
        p.text(Font::Regular, 8.5, sx, y, &format!("Pour {},", company.company_name), GREY);
        if let Some(t) = &company.signatory_title {
            p.text(Font::Regular, 8.5, sx, y - 11.0, &format!("le {}", t.to_lowercase()), GREY);
        }
        p.text(Font::Bold, 9.0, sx, y - 48.0, name, NAVY);
        y -= 60.0;
    }

    // Terms, notes, bank, FNE.
    let mut blocks: Vec<(&str, String)> = Vec::new();
    if let Some(t) = &r.terms {
        blocks.push(("Conditions", t.clone()));
    }
    if let Some(n) = &r.notes {
        blocks.push(("Mentions", n.clone()));
    }
    if r.kind != "avoir" && (company.bank_name.is_some() || company.bank_account.is_some()) {
        let bank = [company.bank_name.clone(), company.bank_account.clone().map(|a| format!("RIB : {a}"))].into_iter().flatten().collect::<Vec<_>>();
        blocks.push(("Règlement par virement", bank.join(" — ")));
    }
    if let Some(f) = &r.fne_reference {
        blocks.push(("Facture normalisée électronique", format!("Référence FNE : {f}")));
    }
    y -= 6.0;
    for (label, text) in blocks {
        let lines = wrap(Font::Regular, 8.5, &text, RIGHT - LEFT);
        if y - 12.0 - lines.len() as f32 * 11.0 < BOTTOM {
            pages.push(std::mem::take(&mut p));
            y = H - 50.0;
        }
        p.text(Font::Bold, 7.0, LEFT, y, &label.to_uppercase(), GREY);
        y -= 11.0;
        for l in lines {
            p.text(Font::Regular, 8.5, LEFT, y, &l, NAVY);
            y -= 11.0;
        }
        y -= 6.0;
    }
    pages.push(p);

    // Footer on every page: legal identity of the company, page number.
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

    build(pages, r.number.as_deref().unwrap_or("Brouillon"), title(&r.kind))
}

fn build(pages: Vec<Page>, number: &str, title: &str) -> anyhow::Result<Vec<u8>> {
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

pub async fn download(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Response> {
    require_roles(&me, ROLES)?;
    let full = documents::load(&state, id).await?;
    let totals = documents::totals(&full.lines);
    let name = full.row.number.clone().unwrap_or_else(|| format!("{}-brouillon", title(&full.row.kind).to_lowercase()));
    let bytes = tokio::task::spawn_blocking(move || render(&full, &totals)).await.map_err(anyhow::Error::from)??;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_owned()),
            (header::CONTENT_DISPOSITION, format!("inline; filename=\"{name}.pdf\"")),
            (header::CACHE_CONTROL, "private, no-store".to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        ],
        bytes,
    )
        .into_response())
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
