use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher as _, PasswordVerifier as _, phc::PasswordHash},
};

use crate::error::{AppError, AppResult};

pub const MIN_LENGTH: usize = 12;
pub const MAX_LENGTH: usize = 128;

/// A few of the most common passwords that pass the length rule.
const COMMON: &[&str] = &[
    "123456789012", "1234567890123", "azertyuiop12", "azertyuiopqs", "qwertyuiop12",
    "motdepasse123", "motdepasse1234", "password1234", "password12345", "passwordpassword",
    "ciacems123456", "ciacems2026!!", "administrateur", "bienvenue1234", "abidjan12345",
    "000000000000", "111111111111", "azerty123456", "qwerty123456", "iloveyou1234",
];

/// Argon2id (OWASP parameters: 19 MiB, 2 passes, 1 lane), with an optional pepper.
/// Hashing runs on a blocking thread so it never stalls the async runtime.
#[derive(Clone)]
pub struct PasswordService {
    pepper: Option<&'static [u8]>,
    /// Hash of a random password, verified when the account does not exist so that
    /// the response time does not reveal whether an email is registered.
    dummy_hash: String,
}

impl PasswordService {
    pub fn new(pepper: Option<String>) -> anyhow::Result<Self> {
        let pepper: Option<&'static [u8]> = pepper.map(|p| &*Box::leak(p.into_bytes().into_boxed_slice()));
        let mut svc = Self { pepper, dummy_hash: String::new() };
        svc.dummy_hash = svc.hash_sync(&crate::security::crypto::random_token())?;
        Ok(svc)
    }

    fn argon2(&self) -> anyhow::Result<Argon2<'static>> {
        let params = Params::default();
        Ok(match self.pepper {
            Some(secret) => Argon2::new_with_secret(secret, Algorithm::Argon2id, Version::V0x13, params)
                .map_err(|e| anyhow::anyhow!("argon2: {e}"))?,
            None => Argon2::new(Algorithm::Argon2id, Version::V0x13, params),
        })
    }

    fn hash_sync(&self, password: &str) -> anyhow::Result<String> {
        let hash = self
            .argon2()?
            .hash_password(password.as_bytes())
            .map_err(|e| anyhow::anyhow!("argon2 hash: {e}"))?;
        Ok(hash.to_string())
    }

    fn verify_sync(&self, password: &str, stored: &str) -> bool {
        let Ok(parsed) = PasswordHash::new(stored) else { return false };
        let Ok(argon2) = self.argon2() else { return false };
        argon2.verify_password(password.as_bytes(), &parsed).is_ok()
    }

    pub async fn hash(&self, password: String) -> AppResult<String> {
        let svc = self.clone();
        tokio::task::spawn_blocking(move || svc.hash_sync(&password))
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .map_err(AppError::Internal)
    }

    /// Verifies against the stored hash, or against the dummy hash when there is none,
    /// so that every call costs the same time.
    pub async fn verify(&self, password: String, stored: Option<String>) -> AppResult<bool> {
        let svc = self.clone();
        let has_real = stored.is_some();
        let target = stored.unwrap_or_else(|| self.dummy_hash.clone());
        let ok = tokio::task::spawn_blocking(move || svc.verify_sync(&password, &target))
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
        Ok(ok && has_real)
    }
}

/// Password policy: length matters most (NIST SP 800-63B). No forced character classes.
pub fn validate_policy(password: &str, email: &str) -> AppResult<()> {
    let len = password.chars().count();
    if len < MIN_LENGTH {
        return Err(AppError::BadRequest(format!("Le mot de passe doit contenir au moins {MIN_LENGTH} caractères.")));
    }
    if len > MAX_LENGTH {
        return Err(AppError::BadRequest(format!("Le mot de passe ne doit pas dépasser {MAX_LENGTH} caractères.")));
    }
    let lower = password.to_lowercase();
    if COMMON.contains(&lower.as_str()) {
        return Err(AppError::BadRequest("Ce mot de passe est trop courant. Choisissez-en un autre.".into()));
    }
    let local = email.split('@').next().unwrap_or("").to_lowercase();
    if local.len() >= 4 && lower.contains(&local) {
        return Err(AppError::BadRequest("Le mot de passe ne doit pas contenir votre adresse email.".into()));
    }
    let first = lower.chars().next();
    if lower.chars().all(|c| Some(c) == first) {
        return Err(AppError::BadRequest("Le mot de passe ne doit pas répéter un seul caractère.".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hash_and_verify() {
        let svc = PasswordService::new(Some("pepper".into())).unwrap();
        let h = svc.hash("une phrase de passe solide".into()).await.unwrap();
        assert!(h.starts_with("$argon2id$"));
        assert!(svc.verify("une phrase de passe solide".into(), Some(h.clone())).await.unwrap());
        assert!(!svc.verify("mauvais mot de passe".into(), Some(h.clone())).await.unwrap());
        // Without the pepper the hash does not verify.
        let other = PasswordService::new(Some("autre".into())).unwrap();
        assert!(!other.verify("une phrase de passe solide".into(), Some(h)).await.unwrap());
    }

    #[tokio::test]
    async fn unknown_account_never_verifies() {
        let svc = PasswordService::new(None).unwrap();
        assert!(!svc.verify("n'importe quoi".into(), None).await.unwrap());
    }

    #[test]
    fn policy() {
        assert!(validate_policy("court", "a@b.c").is_err());
        assert!(validate_policy("motdepasse123", "a@b.c").is_err());
        assert!(validate_policy("aaaaaaaaaaaaaa", "a@b.c").is_err());
        assert!(validate_policy("alexandre-2026-secret", "alexandre@ciacems.net").is_err());
        assert!(validate_policy("cheval batterie agrafe", "alexandre@ciacems.net").is_ok());
    }
}
