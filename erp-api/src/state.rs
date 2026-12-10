use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    config::Config,
    mail::Mailer,
    security::{
        password::PasswordService,
        rate_limit::{DbLimiter, IpLimiter},
    },
};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub mailer: Mailer,
    pub passwords: PasswordService,
    pub limiter: DbLimiter,
    pub ip_limiter: IpLimiter,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config, mailer: Mailer) -> anyhow::Result<Self> {
        let passwords = PasswordService::new(config.password_pepper.clone())?;
        let ip_limiter = IpLimiter::new(config.limits.api_per_ip_per_minute);
        Ok(Self {
            limiter: DbLimiter::new(pool.clone()),
            pool,
            config: Arc::new(config),
            mailer,
            passwords,
            ip_limiter,
        })
    }
}
