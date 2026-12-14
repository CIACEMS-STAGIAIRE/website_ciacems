//! The four CIACEMS templates: their fields, checked before saving.

use std::collections::BTreeMap;

use serde_json::{Map, Value};
use time::Date;

use crate::error::{AppError, AppResult};

pub const TEMPLATES: &[&str] = &["lettre", "attestation_travail", "attestation_stage", "ordre_mission"];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Text,
    Date,
    Choice(&'static [&'static str]),
}

struct Field {
    key: &'static str,
    label: &'static str,
    max: usize,
    required: bool,
    kind: Kind,
}

const fn text(key: &'static str, label: &'static str, max: usize, required: bool) -> Field {
    Field { key, label, max, required, kind: Kind::Text }
}
const fn day(key: &'static str, label: &'static str, required: bool) -> Field {
    Field { key, label, max: 10, required, kind: Kind::Date }
}

const CIVILITIES: &[&str] = &["M.", "Mme"];
const CONTRACTS: &[&str] = &["cdi", "cdd", "stage", "consultant"];

/// Every template: place of signature and who signs (the manager by default).
const COMMON: &[Field] = &[text("place", "Le lieu", 60, false), text("signatory_name", "Le signataire", 120, false), text("signatory_title", "La qualité du signataire", 160, false)];

const LETTRE: &[Field] = &[
    text("recipient_name", "Le destinataire", 200, true),
    text("recipient_org", "La structure du destinataire", 200, false),
    text("recipient_address", "L'adresse du destinataire", 300, false),
    text("their_reference", "La référence du correspondant", 100, false),
    text("subject", "L'objet", 200, true),
    text("salutation", "L'appel", 120, false),
    text("body", "Le texte de la lettre", 8000, true),
    text("closing", "La formule de politesse", 500, false),
    text("attachments", "Les pièces jointes", 300, false),
    text("copies", "Les ampliations", 300, false),
];

const ATTESTATION_TRAVAIL: &[Field] = &[
    Field { key: "civility", label: "La civilité", max: 4, required: false, kind: Kind::Choice(CIVILITIES) },
    text("person_name", "Le nom", 160, true),
    text("job_title", "La fonction", 160, true),
    text("department", "Le service", 120, false),
    Field { key: "contract", label: "Le contrat", max: 12, required: false, kind: Kind::Choice(CONTRACTS) },
    day("start_date", "La date d'entrée", true),
    day("end_date", "La date de sortie", false),
    text("purpose", "La mention finale", 500, false),
];

const ATTESTATION_STAGE: &[Field] = &[
    Field { key: "civility", label: "La civilité", max: 4, required: false, kind: Kind::Choice(CIVILITIES) },
    text("person_name", "Le nom", 160, true),
    text("school", "L'établissement", 200, false),
    text("study_level", "Le niveau d'études", 160, false),
    text("department", "Le service", 120, false),
    day("start_date", "La date de début", true),
    day("end_date", "La date de fin", true),
    text("missions", "Les travaux réalisés", 2000, false),
    text("appreciation", "L'appréciation", 1000, false),
    text("purpose", "La mention finale", 500, false),
];

const ORDRE_MISSION: &[Field] = &[
    text("person_name", "Le nom", 160, true),
    text("job_title", "La fonction", 160, false),
    text("destination", "La destination", 200, true),
    text("purpose", "L'objet de la mission", 1000, true),
    day("departure_date", "La date de départ", true),
    day("return_date", "La date de retour", true),
    text("transport", "Le moyen de transport", 160, false),
    text("companions", "Les accompagnants", 300, false),
    text("costs", "La prise en charge des frais", 500, false),
];

fn fields_of(template: &str) -> &'static [Field] {
    match template {
        "lettre" => LETTRE,
        "attestation_travail" => ATTESTATION_TRAVAIL,
        "attestation_stage" => ATTESTATION_STAGE,
        _ => ORDRE_MISSION,
    }
}

pub fn parse_date(s: &str) -> Option<Date> {
    Date::parse(s, time::macros::format_description!("[year]-[month]-[day]")).ok()
}

pub type Fields = BTreeMap<String, String>;

fn bad(msg: impl Into<String>) -> AppError {
    AppError::BadRequest(msg.into())
}

/// Trimmed, empty values dropped, unknown fields refused, required ones present, dates in order.
pub fn clean(template: &str, input: Map<String, Value>) -> AppResult<Fields> {
    if !TEMPLATES.contains(&template) {
        return Err(bad("Modèle inconnu."));
    }
    let specs = fields_of(template);
    let mut out = Fields::new();
    for (key, value) in input {
        let spec = specs.iter().chain(COMMON).find(|f| f.key == key).ok_or_else(|| bad(format!("Champ inconnu : {key}.")))?;
        let value = match value {
            Value::Null => continue,
            Value::String(s) => s,
            _ => return Err(bad(format!("{} doit être un texte.", spec.label))),
        };
        // Long texts keep their paragraphs; one-line fields lose stray line breaks.
        let value = if spec.max > 300 { value.trim().replace("\r\n", "\n") } else { value.split_whitespace().collect::<Vec<_>>().join(" ") };
        if value.is_empty() {
            continue;
        }
        if value.chars().count() > spec.max {
            return Err(bad(format!("{} : {} caractères au plus.", spec.label, spec.max)));
        }
        match spec.kind {
            Kind::Date if parse_date(&value).is_none() => return Err(bad(format!("{} : date invalide.", spec.label))),
            Kind::Choice(allowed) if !allowed.contains(&value.as_str()) => return Err(bad(format!("{} : valeur invalide.", spec.label))),
            _ => {}
        }
        out.insert(key, value);
    }
    if let Some(missing) = specs.iter().find(|f| f.required && !out.contains_key(f.key)) {
        return Err(bad(format!("{} est obligatoire.", missing.label)));
    }
    let date = |k: &str| out.get(k).and_then(|v| parse_date(v));
    for (from, to, msg) in [
        ("start_date", "end_date", "La date de fin doit suivre la date de début."),
        ("departure_date", "return_date", "Le retour ne peut pas précéder le départ."),
    ] {
        if let (Some(a), Some(b)) = (date(from), date(to))
            && b < a
        {
            return Err(bad(msg));
        }
    }
    Ok(out)
}

pub fn template_label(template: &str) -> &'static str {
    match template {
        "lettre" => "Lettre",
        "attestation_travail" => "Attestation de travail",
        "attestation_stage" => "Attestation de stage",
        _ => "Ordre de mission",
    }
}

/// The line shown in the register.
pub fn title(template: &str, f: &Fields) -> String {
    let get = |k: &str| f.get(k).map(String::as_str).unwrap_or("");
    let label = template_label(template);
    match template {
        "lettre" => {
            let to = f.get("recipient_org").or(f.get("recipient_name")).map(String::as_str).unwrap_or("");
            format!("{label} — {} ({to})", get("subject"))
        }
        "ordre_mission" => format!("{label} — {}, {}", get("person_name"), get("destination")),
        _ => format!("{label} — {}", get("person_name")),
    }
}

/// Number series: letters, certificates, mission orders.
pub fn series(template: &str) -> &'static str {
    match template {
        "lettre" => "DG",
        "ordre_mission" => "DG/OM",
        _ => "DG/ATT",
    }
}

/// Category in the parapheur.
pub fn category(template: &str) -> &'static str {
    match template {
        "lettre" => "courrier_sortant",
        "ordre_mission" => "administratif",
        _ => "rh",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn map(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn fields_are_tidied() {
        let f = clean("attestation_travail", map(json!({"person_name": "  KOUASSI \n Aya ", "job_title": "Ingénieure", "start_date": "2024-03-01", "department": "", "end_date": null})))
            .unwrap();
        assert_eq!(f["person_name"], "KOUASSI Aya");
        assert!(!f.contains_key("department") && !f.contains_key("end_date"));
        let l = clean("lettre", map(json!({"recipient_name": "M. le Maire", "subject": "Objet", "body": " Un.\r\n\r\nDeux. "}))).unwrap();
        assert_eq!(l["body"], "Un.\n\nDeux.");
    }

    #[test]
    fn numbers_and_titles() {
        assert_eq!(series("attestation_stage"), "DG/ATT");
        let f = clean("lettre", map(json!({"recipient_name": "M. le Maire", "subject": "Visite", "body": "x"}))).unwrap();
        assert_eq!(title("lettre", &f), "Lettre — Visite (M. le Maire)");
    }
}
