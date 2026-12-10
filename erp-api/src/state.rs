use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    config::Config,
    mail::Mailer,
    security::{
        password::PasswordService,
        rate_limit::{DbLimiter, IpLimiter},
        vault_crypto::VaultCrypto,
    },
    modules::vault::VaultSessions,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub mailer: Mailer,
    pub passwords: PasswordService,
    pub limiter: DbLimiter,
    pub ip_limiter: IpLimiter,
    /// Present when VAULT_KEY is set.
    pub vault: Option<VaultCrypto>,
    pub vault_sessions: VaultSessions,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config, mailer: Mailer) -> anyhow::Result<Self> {
        let passwords = PasswordService::new(config.password_pepper.clone())?;
        let ip_limiter = IpLimiter::new(config.limits.api_per_ip_per_minute);
        let vault = match &config.vault_key {
            Some(key) => Some(VaultCrypto::new(key.clone(), config.vault_kdf_mib)?),
            None => {
                tracing::warn!("VAULT_KEY is not set: the vault is disabled");
                None
            }
        };
        Ok(Self {
            limiter: DbLimiter::new(pool.clone()),
            pool,
            config: Arc::new(config),
            mailer,
            passwords,
            ip_limiter,
            vault,
            vault_sessions: VaultSessions::default(),
        })
    }
}
