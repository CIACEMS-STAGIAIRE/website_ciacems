//! The bell of the top bar: what is waiting for the person, computed from the data on each call
//! (nothing to keep in sync). Actions first (to sign, to decide, to fix), then news of the last days.

use axum::{
    Json,
    extract::{Query, State},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use time::{Date, Duration, OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use super::{is_manager, leaves};
use crate::{auth::CurrentUser, error::AppResult, state::AppState, users::Role};

/// News stay in the bell this long.
const NEWS_DAYS: i64 = 7;

#[derive(Serialize)]
struct Item {
    kind: &'static str,
    title: String,
    detail: Option<String>,
    to: String,
    /// Something to do (counted in the badge); otherwise news.
    action: bool,
    urgent: bool,
    /// When it happened, for news: the page compares it with what was already seen.
    at: Option<String>,
}

fn rfc(t: OffsetDateTime) -> Option<String> {
    t.format(&Rfc3339).ok()
}

const MONTHS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

/// « du 15 mars 2027 », « du 5 au 9 avril 2027 », « du 28 mars au 2 avril 2027 ».
fn period(a: Date, b: Date) -> String {
    let full = |d: Date| format!("{} {} {}", if d.day() == 1 { "1er".into() } else { d.day().to_string() }, MONTHS[d.month() as usize - 1], d.year());
    if a == b {
        format!("du {}", full(a))
    } else if a.year() == b.year() && a.month() == b.month() {
        format!("du {} au {}", if a.day() == 1 { "1er".into() } else { a.day().to_string() }, full(b))
    } else if a.year() == b.year() {
        format!("du {} {} au {}", if a.day() == 1 { "1er".into() } else { a.day().to_string() }, MONTHS[a.month() as usize - 1], full(b))
    } else {
        format!("du {} au {}", full(a), full(b))
    }
}

fn plural(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n > 1 { many } else { one })
}

#[derive(Deserialize)]
pub struct BellQuery {
    /// Only when the clock is fixed for tests (`today_override`).
    pub now: Option<String>,
}

pub async fn list(State(state): State<AppState>, me: CurrentUser, Query(q): Query<BellQuery>) -> AppResult<Json<Value>> {
    let today = leaves::today(&state.config);
    let now = match (&state.config.today_override, q.now.as_deref().and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok())) {
        (Some(_), Some(t)) => t,
        _ => OffsetDateTime::now_utc(),
    };
    let since = now - Duration::days(NEWS_DAYS);
    let role = me.role();
    let mut items: Vec<Item> = Vec::new();

    // To sign: one line per document, urgent ones first.
    let to_sign: Vec<(Uuid, String, String, bool, Option<String>)> = sqlx::query_as(
        "SELECT r.id, r.title, r.reference, r.urgent, u.full_name FROM signature_requests r LEFT JOIN users u ON u.id = r.requested_by
         WHERE r.signer_id = $1 AND r.status = 'en_attente' ORDER BY r.urgent DESC, r.created_at LIMIT 20",
    )
    .bind(me.id)
    .fetch_all(&state.pool)
    .await?;
    for (id, title, reference, urgent, by) in to_sign {
        items.push(Item {
            kind: "a_signer",
            title: format!("À signer : {title}"),
            detail: Some(match by {
                Some(b) => format!("{reference} · soumis par {b}"),
                None => reference,
            }),
            to: format!("/parapheur?demande={id}"),
            action: true,
            urgent,
            at: None,
        });
    }

    // My documents refused in the parapheur: to fix and resubmit.
    let refused: Vec<(Uuid, String, Option<String>, OffsetDateTime)> = sqlx::query_as(
        "SELECT id, title, decision_comment, decided_at FROM signature_requests
         WHERE requested_by = $1 AND status = 'refuse' AND decided_at > $2 ORDER BY decided_at DESC LIMIT 20",
    )
    .bind(me.id)
    .bind(now - Duration::days(30))
    .fetch_all(&state.pool)
    .await?;
    for (id, title, comment, at) in refused {
        items.push(Item {
            kind: "parapheur_refuse",
            title: format!("Refusé au parapheur : {title}"),
            detail: comment,
            to: format!("/parapheur?demande={id}"),
            action: true,
            urgent: false,
            at: rfc(at),
        });
    }

    let leaves_to_decide = leaves::requests::to_decide(&state, &me).await?;
    if leaves_to_decide > 0 {
        items.push(Item {
            kind: "conges_a_traiter",
            title: format!("{} à traiter", plural(leaves_to_decide, "demande de congé", "demandes de congé")),
            detail: None,
            to: "/conges/demandes".into(),
            action: true,
            urgent: false,
            at: None,
        });
    }

    if is_manager(&me) {
        let reports = super::reports::pending_count(&state).await?;
        if reports > 0 {
            items.push(Item {
                kind: "rapports_a_lire",
                title: format!("{} à lire", plural(reports, "rapport d'activité", "rapports d'activité")),
                detail: None,
                to: "/rapports".into(),
                action: true,
                urgent: false,
                at: None,
            });
        }
    }

    let to_redo: Vec<(Date, Option<String>)> = sqlx::query_as(
        "SELECT week_start, review_comment FROM activity_reports WHERE user_id = $1 AND status = 'a_revoir' ORDER BY week_start DESC LIMIT 5",
    )
    .bind(me.id)
    .fetch_all(&state.pool)
    .await?;
    for (week, comment) in to_redo {
        items.push(Item {
            kind: "rapport_a_revoir",
            title: format!("Rapport à revoir : semaine du {}", period(week, week).trim_start_matches("du ")),
            detail: comment,
            to: format!("/rapports?vue=mien&semaine={week}"),
            action: true,
            urgent: false,
            at: None,
        });
    }

    let late: i64 = sqlx::query_scalar("SELECT count(*) FROM tasks WHERE assignee_id = $1 AND status <> 'termine' AND due_date < $2")
        .bind(me.id)
        .bind(today)
        .fetch_one(&state.pool)
        .await?;
    if late > 0 {
        items.push(Item {
            kind: "taches_en_retard",
            title: plural(late, "tâche en retard", "tâches en retard"),
            detail: None,
            to: "/mes-taches".into(),
            action: true,
            urgent: false,
            at: None,
        });
    }

    // News: my documents signed, my leave requests decided.
    let signed: Vec<(Uuid, String, OffsetDateTime)> = sqlx::query_as(
        "SELECT id, title, decided_at FROM signature_requests WHERE requested_by = $1 AND status = 'signe' AND decided_at > $2
         ORDER BY decided_at DESC LIMIT 10",
    )
    .bind(me.id)
    .bind(since)
    .fetch_all(&state.pool)
    .await?;
    for (id, title, at) in signed {
        items.push(Item {
            kind: "parapheur_signe",
            title: format!("Signé : {title}"),
            detail: None,
            to: format!("/parapheur?demande={id}"),
            action: false,
            urgent: false,
            at: rfc(at),
        });
    }

    let decided: Vec<(String, String, Date, Date, OffsetDateTime)> = sqlx::query_as(
        "SELECT kind, status, start_date, end_date, decided_at FROM leave_requests
         WHERE user_id = $1 AND status IN ('acceptee', 'refusee') AND decided_by IS NOT NULL AND decided_by <> $1 AND decided_at > $2
         ORDER BY decided_at DESC LIMIT 10",
    )
    .bind(me.id)
    .bind(since)
    .fetch_all(&state.pool)
    .await?;
    for (kind, status, a, b, at) in decided {
        let what = match kind.as_str() {
            "conge_paye" => "congé payé",
            "permission" => "permission",
            "maladie" => "congé maladie",
            _ => "congé sans solde",
        };
        items.push(Item {
            kind: "conge_decide",
            title: format!("Demande {} : {what} {}", if status == "acceptee" { "acceptée" } else { "refusée" }, period(a, b)),
            detail: None,
            to: "/conges".into(),
            action: false,
            urgent: false,
            at: rfc(at),
        });
    }

    // The next appointment of the day, for those who keep the agenda.
    if matches!(role, Some(Role::Direction | Role::Assistante)) {
        let end_of_day = today.midnight().assume_utc() + Duration::days(1);
        let next: Option<(String, OffsetDateTime, bool)> = sqlx::query_as(
            "SELECT CASE WHEN private AND $3 THEN 'Occupé (privé)' ELSE title END, starts_at, private FROM agenda_events
             WHERE NOT all_day AND starts_at >= $1 AND starts_at < $2 ORDER BY starts_at LIMIT 1",
        )
        .bind(now)
        .bind(end_of_day)
        .bind(role == Some(Role::Assistante))
        .fetch_optional(&state.pool)
        .await?;
        if let Some((title, at, _)) = next {
            items.push(Item {
                kind: "agenda",
                title: format!("Prochain rendez-vous : {:02}:{:02} · {title}", at.hour(), at.minute()),
                detail: None,
                to: "/agenda".into(),
                action: false,
                urgent: false,
                at: None,
            });
        }
    }

    let count = items.iter().filter(|i| i.action).count();
    Ok(Json(json!({ "count": count, "items": items })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;

    #[test]
    fn periods_read_well() {
        assert_eq!(period(date!(2027 - 03 - 15), date!(2027 - 03 - 15)), "du 15 mars 2027");
        assert_eq!(period(date!(2027 - 04 - 05), date!(2027 - 04 - 09)), "du 5 au 9 avril 2027");
        assert_eq!(period(date!(2027 - 03 - 29), date!(2027 - 04 - 02)), "du 29 mars au 2 avril 2027");
        assert_eq!(period(date!(2027 - 12 - 30), date!(2028 - 01 - 01)), "du 30 décembre 2027 au 1er janvier 2028");
    }
}
