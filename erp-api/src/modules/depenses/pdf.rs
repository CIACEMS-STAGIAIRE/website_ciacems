//! The expense order printed as A4 PDF, on the company letterhead, for the DG's signature.

use time::Date;

use crate::{
    modules::{
        leaves::requests::fr_date,
        sales::{
            money::{group, in_words},
            settings::Settings,
        },
    },
    pdfdoc::{
        BOTTOM, Font, GREY, H, LEFT, LIGHT, NAVY, Page, RED, RIGHT, build, legal_footer,
        letterhead, wrap,
    },
};

pub struct OrderPdf<'a> {
    /// None for a draft.
    pub number: Option<&'a str>,
    pub date: Date,
    pub subject: &'a str,
    pub beneficiary: &'a str,
    pub payment_mode: &'a str,
    pub advanced_by: Option<&'a str>,
    /// Label, structure, amount.
    pub lines: &'a [(String, String, i64)],
    pub total: i64,
    pub attachments: &'a [String],
    pub prepared_by: &'a str,
    pub company: &'a Settings,
}

pub fn mode_label(mode: &str) -> &'static str {
    match mode {
        "mobile_money" => "Mobile Money",
        "virement" => "Virement",
        _ => "Espèces",
    }
}

const COL_N: f32 = LEFT + 6.0;
const COL_LABEL: f32 = LEFT + 30.0;
const COL_LABEL_W: f32 = 270.0;
const COL_STRUCT: f32 = COL_LABEL + COL_LABEL_W + 8.0;

fn table_header(p: &mut Page, y: f32) -> f32 {
    p.fill(LEFT, y - 6.0, RIGHT - LEFT, 20.0, NAVY);
    let white = (1.0, 1.0, 1.0);
    p.text(Font::Bold, 8.0, COL_N, y, "N°", white);
    p.text(Font::Bold, 8.0, COL_LABEL, y, "Libellé", white);
    p.text(Font::Bold, 8.0, COL_STRUCT, y, "Structure", white);
    p.right(Font::Bold, 8.0, RIGHT - 6.0, y, "Montant (FCFA)", white);
    y - 22.0
}

/// Lines of text flowing down, with a page break when needed.
struct Flow {
    pages: Vec<Page>,
    p: Page,
    y: f32,
}

impl Flow {
    fn room(&mut self, h: f32) {
        if self.y - h < BOTTOM {
            self.pages.push(std::mem::take(&mut self.p));
            self.y = H - 50.0;
        }
    }
    fn para(&mut self, font: Font, size: f32, text: &str) {
        for line in wrap(font, size, text, RIGHT - LEFT) {
            self.room(size + 4.0);
            self.p.text(font, size, LEFT, self.y, &line, NAVY);
            self.y -= size + 4.0;
        }
    }
}

pub fn render(o: &OrderPdf) -> anyhow::Result<Vec<u8>> {
    let draft = o.number.is_none();
    let mut p = Page::default();
    let top = letterhead(&mut p, o.company);
    p.right(Font::Bold, 20.0, RIGHT, H - 56.0, "ORDRE DE DÉPENSE", NAVY);
    match o.number {
        Some(n) => p.right(Font::Bold, 11.0, RIGHT, H - 72.0, &format!("N° {n}"), NAVY),
        None => p.right(
            Font::Bold,
            11.0,
            RIGHT,
            H - 72.0,
            "BROUILLON — sans valeur",
            RED,
        ),
    }
    p.right(
        Font::Regular,
        9.0,
        RIGHT,
        H - 86.0,
        &format!("Abidjan, le {}", fr_date(o.date)),
        GREY,
    );

    let mut f = Flow {
        pages: Vec::new(),
        p,
        y: (H - 112.0).min(top - 10.0),
    };
    f.para(Font::Bold, 10.5, &format!("Objet : {}", o.subject));
    f.para(
        Font::Regular,
        10.0,
        &format!("Bénéficiaire : {}", o.beneficiary),
    );
    f.y -= 12.0;

    // Lines.
    f.room(40.0);
    f.y = table_header(&mut f.p, f.y);
    for (i, (label, structure, amount)) in o.lines.iter().enumerate() {
        let wrapped = wrap(Font::Regular, 8.5, label, COL_LABEL_W - 6.0);
        let row_h = wrapped.len() as f32 * 11.0 + 7.0;
        if f.y - row_h < BOTTOM {
            f.pages.push(std::mem::take(&mut f.p));
            f.y = table_header(&mut f.p, H - 50.0);
        }
        if i % 2 == 1 {
            f.p.fill(LEFT, f.y - row_h + 9.0, RIGHT - LEFT, row_h, LIGHT);
        }
        f.p.text(Font::Regular, 8.5, COL_N, f.y, &(i + 1).to_string(), NAVY);
        for (k, l) in wrapped.iter().enumerate() {
            f.p.text(
                Font::Regular,
                8.5,
                COL_LABEL,
                f.y - k as f32 * 11.0,
                l,
                NAVY,
            );
        }
        f.p.text(Font::Regular, 8.5, COL_STRUCT, f.y, structure, NAVY);
        f.p.right(Font::Regular, 8.5, RIGHT - 6.0, f.y, &group(*amount), NAVY);
        f.y -= row_h;
    }
    f.p.line(LEFT, f.y + 6.0, RIGHT, f.y + 6.0, GREY);
    f.room(30.0);
    f.y -= 12.0;
    f.p.fill(330.0, f.y - 6.0, RIGHT - 330.0, 18.0, NAVY);
    f.p.text(Font::Bold, 9.5, 338.0, f.y, "Total", (1.0, 1.0, 1.0));
    f.p.right(
        Font::Bold,
        9.5,
        RIGHT - 8.0,
        f.y,
        &format!("{} FCFA", group(o.total)),
        (1.0, 1.0, 1.0),
    );
    f.y -= 26.0;

    f.para(
        Font::Regular,
        9.5,
        &format!(
            "Arrêté le présent ordre de dépense à la somme de {} francs CFA.",
            in_words(o.total)
        ),
    );
    f.y -= 6.0;
    f.para(
        Font::Regular,
        9.5,
        &format!("Mode de paiement prévu : {}", mode_label(o.payment_mode)),
    );
    if let Some(a) = o.advanced_by {
        f.para(
            Font::Regular,
            9.5,
            &format!("Avancé par : {a} — à rembourser"),
        );
    }
    f.y -= 6.0;
    f.para(Font::Bold, 9.5, "Pièces jointes :");
    if o.attachments.is_empty() {
        f.para(Font::Regular, 9.0, "Aucune");
    }
    for a in o.attachments {
        f.para(Font::Regular, 9.0, &format!("– {a}"));
    }
    f.y -= 6.0;
    f.para(
        Font::Regular,
        9.5,
        &format!("Préparé par : {}", o.prepared_by),
    );

    // Signature box of the DG.
    f.room(90.0);
    f.y -= 10.0;
    let sx = 330.0;
    let (x0, y0, x1, y1) = (sx, f.y - 70.0, RIGHT, f.y + 10.0);
    for (a, b, c, d) in [
        (x0, y0, x1, y0),
        (x1, y0, x1, y1),
        (x1, y1, x0, y1),
        (x0, y1, x0, y0),
    ] {
        f.p.line(a, b, c, d, GREY);
    }
    f.p.text(
        Font::Bold,
        9.0,
        sx + 10.0,
        f.y - 4.0,
        "Le Directeur Général",
        NAVY,
    );
    f.p.text(
        Font::Regular,
        8.0,
        sx + 10.0,
        f.y - 16.0,
        "Bon pour accord",
        GREY,
    );
    f.pages.push(f.p);

    legal_footer(&mut f.pages, o.company, draft);
    build(f.pages, o.number.unwrap_or("Brouillon"), "ORDRE DE DÉPENSE")
}
