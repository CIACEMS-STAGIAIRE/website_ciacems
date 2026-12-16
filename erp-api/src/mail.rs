use std::sync::{Arc, Mutex};

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
    transport::smtp::authentication::Credentials,
};

use crate::config::{Config, MailTransport, SmtpTls};

#[derive(Clone, Debug)]
pub struct Email {
    pub to: String,
    pub subject: String,
    pub body: String,
}

#[derive(Clone)]
enum Backend {
    Smtp(AsyncSmtpTransport<Tokio1Executor>),
    Log,
    /// Tests: messages are kept in memory to be read back.
    Memory(Arc<Mutex<Vec<Email>>>),
}

/// Sends the ERP's emails. Sending happens in the background so that response times
/// do not depend on whether an email was sent (no account enumeration by timing).
#[derive(Clone)]
pub struct Mailer {
    from: Mailbox,
    backend: Backend,
}

impl Mailer {
    pub fn from_config(cfg: &Config) -> anyhow::Result<Self> {
        let from: Mailbox = cfg.mail_from.parse().map_err(|e| anyhow::anyhow!("MAIL_FROM: {e}"))?;
        let backend = match cfg.mail_transport {
            MailTransport::Log => Backend::Log,
            MailTransport::Smtp => {
                let s = cfg.smtp.as_ref().expect("smtp config");
                let builder = match s.tls {
                    SmtpTls::Implicit => AsyncSmtpTransport::<Tokio1Executor>::relay(&s.host)?,
                    SmtpTls::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&s.host)?,
                };
                Backend::Smtp(
                    builder
                        .port(s.port)
                        .credentials(Credentials::new(s.username.clone(), s.password.clone()))
                        .build(),
                )
            }
        };
        Ok(Self { from, backend })
    }

    pub fn memory() -> (Self, Arc<Mutex<Vec<Email>>>) {
        let outbox = Arc::new(Mutex::new(Vec::new()));
        let from = "CIACEMS ERP <erp@example.test>".parse().expect("mailbox");
        (Self { from, backend: Backend::Memory(outbox.clone()) }, outbox)
    }

    pub async fn send_now(&self, email: Email) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Memory(outbox) => {
                outbox.lock().expect("outbox").push(email);
                Ok(())
            }
            Backend::Log => {
                tracing::info!(to = %email.to, subject = %email.subject, "email (not sent, MAIL_TRANSPORT=log)\n{}", email.body);
                Ok(())
            }
            Backend::Smtp(transport) => {
                let msg = Message::builder()
                    .from(self.from.clone())
                    .to(email.to.parse()?)
                    .subject(email.subject)
                    .header(ContentType::TEXT_PLAIN)
                    .body(email.body)?;
                transport.send(msg).await?;
                Ok(())
            }
        }
    }

    /// Sends without waiting. Failures are logged, never shown to the visitor.
    pub fn send(&self, email: Email) {
        let mailer = self.clone();
        if let Backend::Memory(_) = self.backend {
            // Keep tests deterministic: store synchronously.
            let _ = futures_lite_block(mailer.send_now(email));
            return;
        }
        tokio::spawn(async move {
            let to = email.to.clone();
            if let Err(e) = mailer.send_now(email).await {
                tracing::error!(%to, error = %e, "email delivery failed");
            }
        });
    }
}

/// The memory backend never awaits anything, so polling it once completes it.
fn futures_lite_block<F: std::future::Future>(fut: F) -> Option<F::Output> {
    use std::task::{Context, Poll, Waker};
    let mut fut = std::pin::pin!(fut);
    match fut.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => Some(v),
        Poll::Pending => None,
    }
}

/// Texts of the emails, in French.
pub mod templates {
    use super::Email;

    const SIGNATURE: &str = "\n\n— CIACEMS · ERP interne\nCe message est automatique, merci de ne pas y répondre.";

    pub fn login_code(to: &str, name: &str, code: &str, minutes: u64) -> Email {
        Email {
            to: to.into(),
            subject: format!("{code} est votre code de connexion CIACEMS"),
            body: format!(
                "Bonjour {name},\n\nVotre code de connexion à l'ERP CIACEMS est :\n\n    {code}\n\nIl est valable {minutes} minutes et ne sert qu'une fois.\nSi vous n'êtes pas à l'origine de cette connexion, votre mot de passe est connu de quelqu'un d'autre : changez-le et prévenez l'administrateur.{SIGNATURE}"
            ),
        }
    }

    pub fn invitation(to: &str, name: &str, link: &str, hours: u64) -> Email {
        Email {
            to: to.into(),
            subject: "Votre accès à l'ERP CIACEMS".into(),
            body: format!(
                "Bonjour {name},\n\nUn compte a été créé pour vous sur l'ERP interne de CIACEMS.\nChoisissez votre mot de passe avec ce lien (valable {hours} heures) :\n\n{link}\n\nVotre identifiant est cette adresse email.{SIGNATURE}"
            ),
        }
    }

    pub fn reset(to: &str, name: &str, link: &str, minutes: u64) -> Email {
        Email {
            to: to.into(),
            subject: "Réinitialisation de votre mot de passe CIACEMS".into(),
            body: format!(
                "Bonjour {name},\n\nUne réinitialisation de votre mot de passe a été demandée.\nSi c'est bien vous, utilisez ce lien (valable {minutes} minutes, une seule fois) :\n\n{link}\n\nSi vous n'avez rien demandé, ignorez ce message : votre mot de passe reste inchangé.{SIGNATURE}"
            ),
        }
    }

    pub fn password_changed(to: &str, name: &str) -> Email {
        Email {
            to: to.into(),
            subject: "Votre mot de passe CIACEMS a été modifié".into(),
            body: format!(
                "Bonjour {name},\n\nLe mot de passe de votre compte ERP vient d'être modifié et vos autres sessions ont été fermées.\nSi vous n'êtes pas à l'origine de ce changement, prévenez immédiatement l'administrateur.{SIGNATURE}"
            ),
        }
    }

    pub fn backup_failed(to: &str, name: &str, reason: &str) -> Email {
        Email {
            to: to.into(),
            subject: "Sauvegarde de l'ERP échouée".into(),
            body: format!(
                "Bonjour {name},\n\nLa sauvegarde de l'ERP vers Google Drive a échoué :\n\n    {reason}\n\nLa page Administration → Sauvegardes donne le détail ; vous pouvez y relancer une sauvegarde.{SIGNATURE}"
            ),
        }
    }

    pub fn backup_stale(to: &str, name: &str, since: &str) -> Email {
        Email {
            to: to.into(),
            subject: "Aucune sauvegarde de l'ERP depuis 48 h".into(),
            body: format!(
                "Bonjour {name},\n\nAucune sauvegarde de l'ERP n'a réussi depuis {since}.\nOuvrez Administration → Sauvegardes pour voir la cause et relancer une sauvegarde.{SIGNATURE}"
            ),
        }
    }

    pub fn account_locked(to: &str, name: &str, until: &str) -> Email {
        Email {
            to: to.into(),
            subject: "Votre compte CIACEMS est temporairement verrouillé".into(),
            body: format!(
                "Bonjour {name},\n\nAprès plusieurs mots de passe incorrects, votre compte est verrouillé jusqu'à {until} (heure UTC).\nSi ce n'était pas vous, quelqu'un essaie peut-être de deviner votre mot de passe : prévenez l'administrateur.{SIGNATURE}"
            ),
        }
    }
}
