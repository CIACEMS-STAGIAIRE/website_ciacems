//! Letters, certificates and mission orders on CIACEMS letterhead.

use time::Date;

use super::templates::{Fields, parse_date};
use crate::{
    modules::{leaves::requests::fr_date, sales::settings::Settings},
    pdfdoc::{BOTTOM, Font, GREY, H, LEFT, LIGHT, NAVY, Page, RED, RIGHT, W, build, legal_footer, letterhead, width, wrap},
};

pub struct Letter<'a> {
    pub template: &'a str,
    pub number: Option<&'a str>,
    /// Date printed: the day of validation, today for a draft.
    pub date: Date,
    pub fields: &'a Fields,
    pub company: &'a Settings,
}

/// Text flowing down the pages.
struct Flow {
    pages: Vec<Page>,
    p: Page,
    y: f32,
}

impl Flow {
    fn room(&mut self, h: f32) {
        if self.y - h < BOTTOM + 8.0 {
            self.pages.push(std::mem::take(&mut self.p));
            self.y = H - 60.0;
        }
    }
    /// A paragraph, line by line; `indent` shifts the first line.
    fn para(&mut self, font: Font, size: f32, x: f32, max: f32, text: &str, leading: f32) {
        for line in wrap(font, size, text, max) {
            self.room(leading);
            self.p.text(font, size, x, self.y, &line, NAVY);
            self.y -= leading;
        }
    }
    /// Paragraphs separated by blank lines in the text.
    fn body(&mut self, text: &str) {
        for para in text.split("\n\n") {
            self.para(Font::Regular, 10.5, LEFT, RIGHT - LEFT, para.trim(), 15.0);
            self.y -= 7.0;
        }
    }
    fn gap(&mut self, h: f32) {
        self.y -= h;
    }
    fn finish(mut self) -> Vec<Page> {
        self.pages.push(self.p);
        self.pages
    }
}

fn get<'a>(f: &'a Fields, k: &str) -> Option<&'a str> {
    f.get(k).map(String::as_str)
}

fn long_date(f: &Fields, k: &str) -> String {
    get(f, k).and_then(parse_date).map(fr_date).unwrap_or_default()
}

/// « Mme » → feminine endings; « M. » → masculine; unknown → both.
fn agree(f: &Fields, masc: &str, fem: &str) -> String {
    match get(f, "civility") {
        Some("Mme") => fem.to_owned(),
        Some("M.") => masc.to_owned(),
        _ => format!("{masc}({})", fem.strip_prefix(masc).unwrap_or(fem)),
    }
}

fn person(f: &Fields) -> String {
    match get(f, "civility") {
        Some(c) => format!("{c} {}", get(f, "person_name").unwrap_or("")),
        None => get(f, "person_name").unwrap_or("").to_owned(),
    }
}

/// « Gérant et Directeur général » → « Le Gérant et Directeur général », as written in the settings.
fn with_article(quality: &str) -> String {
    let lower = quality.to_lowercase();
    if ["le ", "la ", "l'", "l’"].iter().any(|a| lower.starts_with(a)) { quality.to_owned() } else { format!("Le {quality}") }
}

fn contract_label(c: &str) -> &'static str {
    match c {
        "cdi" => "contrat à durée indéterminée (CDI)",
        "cdd" => "contrat à durée déterminée (CDD)",
        "stage" => "convention de stage",
        _ => "contrat de consultant",
    }
}

/// « La société CIACEMS (…), SARL … au capital de …, RCCM …, représentée par X, Gérant, »
fn company_intro(l: &Letter, signatory: &str, quality: &str) -> String {
    let c = l.company;
    let mut s = format!("La société {}", c.company_name);
    if let Some(n) = &c.legal_name {
        s.push_str(&format!(" ({n})"));
    }
    match (&c.legal_form, &c.share_capital) {
        (Some(f), Some(k)) => s.push_str(&format!(", {f} au capital de {k}")),
        (Some(f), None) => s.push_str(&format!(", {f}")),
        _ => {}
    }
    if let Some(r) = &c.rccm {
        s.push_str(&format!(", RCCM {r}"));
    }
    if !signatory.is_empty() {
        s.push_str(&format!(", représentée par {signatory}"));
        if !quality.is_empty() {
            s.push_str(&format!(", {quality}"));
        }
    }
    s.push(',');
    s
}

pub fn render(l: &Letter) -> anyhow::Result<Vec<u8>> {
    let f = l.fields;
    let draft = l.number.is_none();
    let signatory = get(f, "signatory_name").or(l.company.signatory_name.as_deref()).unwrap_or("").to_owned();
    let quality = get(f, "signatory_title").or(l.company.signatory_title.as_deref()).unwrap_or("").to_owned();
    let place = get(f, "place").unwrap_or("Abidjan");
    let dated = format!("{place}, le {}", fr_date(l.date));

    let mut p = Page::default();
    let head_y = letterhead(&mut p, l.company);
    if draft {
        p.right(Font::Bold, 9.0, RIGHT, H - 52.0, "BROUILLON — sans valeur", RED);
    }
    let mut flow = Flow { pages: Vec::new(), p, y: (H - 140.0).min(head_y - 14.0) };

    match l.template {
        "lettre" => {
            // Place and date on the right, our reference on the left, then the addressee.
            flow.p.right(Font::Regular, 10.0, RIGHT, flow.y, &dated, NAVY);
            let mut ry = flow.y;
            flow.p.text(Font::Bold, 9.0, LEFT, ry, &format!("N/Réf. : {}", l.number.unwrap_or("(attribuée à la validation)")), NAVY);
            if let Some(v) = get(f, "their_reference") {
                ry -= 12.0;
                flow.p.text(Font::Regular, 9.0, LEFT, ry, &format!("V/Réf. : {v}"), GREY);
            }
            flow.y -= 30.0;
            let x = 320.0;
            let mut to: Vec<(Font, String)> = vec![(Font::Bold, get(f, "recipient_name").unwrap_or("").to_owned())];
            if let Some(o) = get(f, "recipient_org") {
                to.push((Font::Bold, o.to_owned()));
            }
            if let Some(a) = get(f, "recipient_address") {
                to.push((Font::Regular, a.to_owned()));
            }
            for (font, t) in to {
                flow.para(font, 10.5, x, RIGHT - x, &t, 14.0);
            }
            flow.y = flow.y.min(ry - 14.0) - 22.0;
            let label = "Objet : ";
            flow.p.text(Font::Bold, 10.5, LEFT, flow.y, label, NAVY);
            let lx = LEFT + width(Font::Bold, 10.5, label);
            for (i, line) in wrap(Font::Bold, 10.5, get(f, "subject").unwrap_or(""), RIGHT - lx).into_iter().enumerate() {
                if i > 0 {
                    flow.y -= 14.0;
                }
                flow.p.text(Font::Bold, 10.5, lx, flow.y, &line, NAVY);
            }
            flow.gap(30.0);
            flow.para(Font::Regular, 10.5, LEFT, RIGHT - LEFT, get(f, "salutation").unwrap_or("Madame, Monsieur,"), 15.0);
            flow.gap(9.0);
            flow.body(get(f, "body").unwrap_or(""));
            let closing = get(f, "closing").map(str::to_owned).unwrap_or_else(|| {
                let call = get(f, "salutation").map(|s| s.trim_end_matches([',', ' ']).to_owned()).unwrap_or_else(|| "Madame, Monsieur".into());
                format!("Nous vous prions d'agréer, {call}, l'expression de nos salutations distinguées.")
            });
            flow.body(&closing);
        }
        "attestation_travail" | "attestation_stage" => {
            let stage = l.template == "attestation_stage";
            flow.gap(16.0);
            let title = if stage { "ATTESTATION DE STAGE" } else { "ATTESTATION DE TRAVAIL" };
            flow.p.center(Font::Bold, 17.0, flow.y, title, NAVY);
            let tw = width(Font::Bold, 17.0, title);
            flow.p.line((W - tw) / 2.0, flow.y - 5.0, (W + tw) / 2.0, flow.y - 5.0, NAVY);
            flow.gap(22.0);
            flow.p.center(Font::Regular, 10.0, flow.y, &format!("N° {}", l.number.unwrap_or("— (attribué à la validation)")), GREY);
            flow.gap(44.0);

            let mut text = format!("{} atteste par la présente que {}", company_intro(l, &signatory, &quality), person(f));
            if stage {
                if let Some(level) = get(f, "study_level") {
                    text.push_str(&format!(", {level}"));
                }
                if let Some(s) = get(f, "school") {
                    text.push_str(&format!(", {} à {s},", agree(f, "inscrit", "inscrite")));
                }
                text.push_str(&format!(
                    " a effectué un stage au sein de notre société du {} au {}",
                    long_date(f, "start_date"),
                    long_date(f, "end_date")
                ));
                if let Some(d) = get(f, "department") {
                    text.push_str(&format!(", au sein du service {d}"));
                }
                text.push('.');
            } else {
                let job = get(f, "job_title").unwrap_or("");
                if get(f, "end_date").is_some() {
                    text.push_str(&format!(
                        " a été {} au sein de notre société du {} au {}, en qualité de {job}",
                        agree(f, "employé", "employée"),
                        long_date(f, "start_date"),
                        long_date(f, "end_date")
                    ));
                } else {
                    text.push_str(&format!(
                        " est {} au sein de notre société depuis le {}, en qualité de {job}",
                        agree(f, "employé", "employée"),
                        long_date(f, "start_date")
                    ));
                }
                if let Some(d) = get(f, "department") {
                    text.push_str(&format!(" (service {d})"));
                }
                if let Some(c) = get(f, "contract") {
                    text.push_str(&format!(", sous {}", contract_label(c)));
                }
                text.push('.');
            }
            flow.body(&text);
            if let Some(m) = get(f, "missions") {
                flow.body(&format!("Au cours de ce stage, {} a notamment pris part aux travaux suivants : {m}", agree(f, "il", "elle")));
            }
            if let Some(a) = get(f, "appreciation") {
                flow.body(a);
            }
            flow.body(get(f, "purpose").unwrap_or("En foi de quoi, la présente attestation lui est délivrée pour servir et valoir ce que de droit."));
            flow.gap(10.0);
            flow.room(16.0);
            flow.p.right(Font::Regular, 10.5, RIGHT, flow.y, &dated, NAVY);
            flow.gap(8.0);
        }
        _ => {
            // Mission order: a form, then the visas of the place of mission.
            flow.gap(16.0);
            flow.p.center(Font::Bold, 17.0, flow.y, "ORDRE DE MISSION", NAVY);
            let tw = width(Font::Bold, 17.0, "ORDRE DE MISSION");
            flow.p.line((W - tw) / 2.0, flow.y - 5.0, (W + tw) / 2.0, flow.y - 5.0, NAVY);
            flow.gap(22.0);
            flow.p.center(Font::Regular, 10.0, flow.y, &format!("N° {}", l.number.unwrap_or("— (attribué à la validation)")), GREY);
            flow.gap(30.0);
            let intro = if quality.is_empty() { "Il est ordonné à :".to_owned() } else { format!("{} de {} ordonne à :", with_article(&quality), l.company.company_name) };
            flow.para(Font::Regular, 10.5, LEFT, RIGHT - LEFT, &intro, 15.0);
            flow.gap(8.0);
            let rows: Vec<(&str, String)> = [
                ("Nom et prénoms", get(f, "person_name").map(str::to_owned)),
                ("Fonction", get(f, "job_title").map(str::to_owned)),
                ("Destination", get(f, "destination").map(str::to_owned)),
                ("Objet de la mission", get(f, "purpose").map(str::to_owned)),
                ("Date de départ", Some(long_date(f, "departure_date"))),
                ("Date de retour", Some(long_date(f, "return_date"))),
                ("Moyen de transport", get(f, "transport").map(str::to_owned)),
                ("Accompagné(e) de", get(f, "companions").map(str::to_owned)),
            ]
            .into_iter()
            .filter_map(|(k, v)| v.map(|v| (k, v)))
            .collect();
            let vx = LEFT + 150.0;
            for (k, v) in rows {
                let lines = wrap(Font::Bold, 10.5, &v, RIGHT - vx - 10.0);
                let h = 10.0 + lines.len() as f32 * 14.0;
                flow.room(h);
                flow.p.fill(LEFT, flow.y - h + 10.0, RIGHT - LEFT, h, LIGHT);
                flow.p.text(Font::Regular, 9.5, LEFT + 10.0, flow.y - 4.0, k, GREY);
                let mut vy = flow.y - 4.0;
                for line in lines {
                    flow.p.text(Font::Bold, 10.5, vx, vy, &line, NAVY);
                    vy -= 14.0;
                }
                flow.y -= h + 3.0;
            }
            flow.gap(14.0);
            flow.body(get(f, "costs").unwrap_or("Les frais de transport, d'hébergement et de restauration liés à cette mission sont à la charge de CIACEMS."));
            flow.body("Les autorités civiles et militaires sont priées de faciliter l'accomplissement de cette mission.");
            flow.room(16.0);
            flow.p.right(Font::Regular, 10.5, RIGHT, flow.y, &dated, NAVY);
            flow.gap(8.0);
        }
    }

    // Signature, on the right.
    flow.room(96.0);
    flow.gap(14.0);
    let sx = 340.0;
    if !quality.is_empty() {
        for line in wrap(Font::Regular, 10.0, &with_article(&quality), RIGHT - sx) {
            flow.p.text(Font::Regular, 10.0, sx, flow.y, &line, NAVY);
            flow.y -= 13.0;
        }
    }
    flow.p.text(Font::Bold, 10.5, sx, flow.y - 58.0, &signatory, NAVY);
    flow.y -= 76.0;

    if l.template == "ordre_mission" {
        flow.room(110.0);
        let bw = (RIGHT - LEFT - 16.0) / 2.0;
        for (i, label) in ["Arrivée à destination", "Départ de destination"].into_iter().enumerate() {
            let x = LEFT + i as f32 * (bw + 16.0);
            let top = flow.y;
            flow.p.line(x, top, x + bw, top, GREY);
            flow.p.line(x, top - 96.0, x + bw, top - 96.0, GREY);
            flow.p.line(x, top, x, top - 96.0, GREY);
            flow.p.line(x + bw, top, x + bw, top - 96.0, GREY);
            flow.p.text(Font::Bold, 8.5, x + 8.0, top - 14.0, label, NAVY);
            flow.p.text(Font::Regular, 8.5, x + 8.0, top - 28.0, "Le : ........................................", GREY);
            flow.p.text(Font::Regular, 8.0, x + 8.0, top - 88.0, "Cachet et visa", GREY);
        }
        flow.y -= 106.0;
    }

    if l.template == "lettre" {
        let notes: Vec<(&str, &str)> =
            [("P.J.", get(f, "attachments")), ("Ampliation", get(f, "copies"))].into_iter().filter_map(|(k, v)| v.map(|v| (k, v))).collect();
        for (k, v) in notes {
            flow.para(Font::Regular, 8.5, LEFT, RIGHT - LEFT, &format!("{k} : {v}"), 11.0);
        }
    }

    let mut pages = flow.finish();
    legal_footer(&mut pages, l.company, draft);
    let title = super::templates::template_label(l.template);
    build(pages, l.number.unwrap_or("Brouillon"), title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quality_keeps_its_capitals() {
        assert_eq!(with_article("Gérant et Directeur général"), "Le Gérant et Directeur général");
        assert_eq!(with_article("La Directrice générale"), "La Directrice générale");
    }

    #[test]
    fn agreement_follows_the_civility() {
        let mut f = Fields::new();
        assert_eq!(agree(&f, "employé", "employée"), "employé(e)");
        f.insert("civility".into(), "Mme".into());
        assert_eq!(agree(&f, "employé", "employée"), "employée");
        assert_eq!(agree(&f, "inscrit", "inscrite"), "inscrite");
    }
}
