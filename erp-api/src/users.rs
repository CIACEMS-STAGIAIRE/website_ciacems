use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{error::AppResult, security::client::Client};

/// Roles of the internal ERP. Each one opens a different workspace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Creates every account (the CTO).
    Admin,
    /// Management (DG): company dashboard and personal space.
    Direction,
    Assistante,
    Employe,
    Stagiaire,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::Direction => "direction",
            Role::Assistante => "assistante",
            Role::Employe => "employe",
            Role::Stagiaire => "stagiaire",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "admin" => Role::Admin,
            "direction" => Role::Direction,
            "assistante" => Role::Assistante,
            "employe" => Role::Employe,
            "stagiaire" => Role::Stagiaire,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub role: String,
    pub password_hash: Option<String>,
    pub is_active: bool,
    pub failed_logins: i32,
    pub lock_level: i32,
    pub locked_until: Option<OffsetDateTime>,
}

macro_rules! user_select {
    ($where:literal) => {
        concat!(
            "SELECT id, email, full_name, role, password_hash, is_active, failed_logins, lock_level, locked_until FROM users WHERE ",
            $where
        )
    };
}

pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

pub fn looks_like_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else { return false };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && email.len() <= 254
        && !email.chars().any(|c| c.is_whitespace() || c.is_control())
}

pub async fn find_by_email(pool: &PgPool, email: &str) -> AppResult<Option<User>> {
    Ok(sqlx::query_as::<_, User>(user_select!("lower(email) = $1")).bind(email).fetch_optional(pool).await?)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<User>> {
    Ok(sqlx::query_as::<_, User>(user_select!("id = $1")).bind(id).fetch_optional(pool).await?)
}

/// Security audit log entry.
pub async fn audit(
    pool: &PgPool,
    user_id: Option<Uuid>,
    email: Option<&str>,
    kind: &str,
    client: &Client,
    detail: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO auth_events (user_id, email, kind, ip, user_agent, detail) VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(user_id)
    .bind(email)
    .bind(kind)
    .bind(client.ip.to_string())
    .bind(&client.user_agent)
    .bind(detail)
    .execute(pool)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails() {
        assert_eq!(normalize_email("  Alex@CIACEMS.net "), "alex@ciacems.net");
        assert!(looks_like_email("alex@ciacems.net"));
        assert!(!looks_like_email("alex"));
        assert!(!looks_like_email("alex@ciacems"));
        assert!(!looks_like_email("al ex@ciacems.net"));
    }
}
