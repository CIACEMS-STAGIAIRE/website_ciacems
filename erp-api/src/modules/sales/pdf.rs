//! Quotes, invoices and credit notes printed as A4 PDF (standard Helvetica fonts, no embedding).

use axum::{
    extract::{Path, State},
    http::header,
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use super::{
    ROLES,
    documents::{self, Full},
    money::{self, Totals, group, quantity},
};
use crate::{
    auth::CurrentUser,
    error::AppResult,
    modules::require_roles,
    pdfdoc::{BOTTOM, Font, GREY, H, LEFT, LIGHT, NAVY, Page, RED, RIGHT, build, date, legal_footer, letterhead, wrap},
    state::AppState,
};

fn fcfa(n: i64) -> String {
    format!("{} FCFA", group(n))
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

    let y = letterhead(&mut p, company);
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

    legal_footer(&mut pages, company, draft);
    build(pages, r.number.as_deref().unwrap_or("Brouillon"), title(&r.kind))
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
