//! The backup archive: one tar (read-me, database dump, documents) encrypted with
//! age as it is produced, handed out in fixed-size chunks for the upload. Nothing
//! but the database dump is staged on disk.

use std::{
    io::{self, Read, Write},
    path::Path,
    process::{Command, Stdio},
};

use anyhow::{Context, anyhow, bail};
use time::OffsetDateTime;
use tokio::sync::mpsc;

pub const README: &str = "LISEZMOI.txt";
pub const DUMP: &str = "base.dump";
/// Folders of the documents volume never put in the archive.
pub const SKIPPED: [&str; 2] = [".sauvegardes", ".sauvegarde-en-cours"];

/// Collects the encrypted bytes and sends them on in chunks of exactly `size`.
struct ChunkSink {
    buf: Vec<u8>,
    size: usize,
    tx: mpsc::Sender<Vec<u8>>,
}

impl ChunkSink {
    fn push(&mut self, part: Vec<u8>) -> io::Result<()> {
        self.tx
            .blocking_send(part)
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "envoi interrompu"))
    }
}

impl Write for ChunkSink {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.buf.extend_from_slice(data);
        while self.buf.len() >= self.size {
            let rest = self.buf.split_off(self.size);
            let full = std::mem::replace(&mut self.buf, rest);
            self.push(full)?;
        }
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Starts the archive of `work` (read-me and dump) and `documents_dir`, encrypted to
/// `recipient`. Chunks of `chunk` bytes, then an empty chunk once tar and age
/// have both succeeded: a stream that stops without it is a failed archive.
/// The task ends with tar's or age's error, if any.
#[allow(clippy::type_complexity)]
pub fn encrypted(
    work: &Path,
    documents_dir: &Path,
    recipient: &str,
    chunk: usize,
) -> anyhow::Result<(
    mpsc::Receiver<Vec<u8>>,
    tokio::task::JoinHandle<anyhow::Result<()>>,
)> {
    let recipient = parse_recipient(recipient)?;
    // Absolute paths: with GNU tar a relative -C follows the previous one.
    let docs = documents_dir
        .canonicalize()
        .context("dossier des documents introuvable")?;
    let work = work
        .canonicalize()
        .context("dossier de travail introuvable")?;
    // Whatever the volume is called, its content goes under "documents/".
    let mut tar = Command::new("tar");
    tar.arg("cf")
        .arg("-")
        .arg("-C")
        .arg(&work)
        .arg(README)
        .arg(DUMP)
        .arg("-C")
        .arg(&docs);
    for skip in SKIPPED {
        tar.arg(format!("--exclude=./{skip}"));
    }
    tar.arg("--transform=s,^\\./,documents/,")
        .arg(".")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let (tx, rx) = mpsc::channel(2);
    let task = tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        let mut child = tar.spawn().context("tar introuvable")?;
        let mut stderr = child.stderr.take().expect("piped");
        let errors = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = stderr.read_to_string(&mut s);
            s
        });
        let mut stdout = child.stdout.take().expect("piped");
        let streamed = (|| -> anyhow::Result<ChunkSink> {
            let encryptor = age::Encryptor::with_recipients(std::iter::once(
                recipient.as_ref() as &dyn age::Recipient
            ))
            .context("chiffrement impossible")?;
            let mut writer = encryptor.wrap_output(ChunkSink {
                buf: Vec::with_capacity(chunk),
                size: chunk,
                tx,
            })?;
            io::copy(&mut stdout, &mut writer)?;
            let mut sink = writer.finish()?;
            if !sink.buf.is_empty() {
                let last = std::mem::take(&mut sink.buf);
                sink.push(last)?;
            }
            Ok(sink)
        })();
        if streamed.is_err() {
            let _ = child.kill();
        }
        let status = child.wait()?;
        let message = errors.join().unwrap_or_default();
        let mut sink = streamed?;
        if !status.success() {
            // No end mark: the upload is dropped, never finished.
            bail!("l'archive des documents a échoué : {}", message.trim());
        }
        sink.push(Vec::new())?;
        Ok(())
    });
    Ok((rx, task))
}

/// A post-quantum key (age 1.3 and later, `age-keygen -pq`) or a classic X25519 one.
fn parse_recipient(s: &str) -> anyhow::Result<Box<dyn age::Recipient + Send>> {
    let s = s.trim();
    if let Ok(r) = s.parse::<age::pq::Recipient>() {
        return Ok(Box::new(r));
    }
    #[allow(deprecated)]
    let classic = s
        .parse::<age::x25519::Recipient>()
        .map(|r| Box::new(r) as Box<dyn age::Recipient + Send>);
    classic.map_err(|_| anyhow!("Clé publique de sauvegarde invalide (BACKUP_AGE_RECIPIENT)."))
}

/// "850 Ko", "412 Mo", "1,2 Go".
pub fn size_label(bytes: u64) -> String {
    const K: f64 = 1024.0;
    let b = bytes as f64;
    if b < K * K {
        format!("{} Ko", (b / K).round() as u64)
    } else if b < K * K * K {
        format!("{} Mo", (b / K / K).round() as u64)
    } else {
        format!("{:.1} Go", b / K / K / K).replace('.', ",")
    }
}

pub fn readme(now: OffsetDateTime, dump_bytes: u64) -> String {
    format!(
        "Sauvegarde de l'ERP CIACEMS\n\
         Date : {:04}-{:02}-{:02} {:02}:{:02} (heure d'Abidjan)\n\
         Version de l'ERP : {}\n\
         Base de données ({DUMP}) : {}\n\n\
         Contenu : {README}, {DUMP} (pg_dump, format custom), documents/ (volume des documents).\n\n\
         Restauration (détail : docs/restauration-sauvegarde.md) :\n\
         1. Déchiffrer : age -d -i cle-sauvegarde.txt erp-ciacems-....tar.age > sauvegarde.tar\n\
         2. Extraire : tar xf sauvegarde.tar\n\
         3. Base : pg_restore --clean --if-exists --no-owner --dbname \"$DATABASE_URL\" {DUMP}\n\
         4. Documents : copier le contenu de documents/ dans le volume des documents (/data/documents).\n\
         5. Remettre les VAULT_KEY et PASSWORD_PEPPER d'origine, puis redémarrer l'ERP.\n\
         6. Si le serveur est neuf : reconnecter Google Drive depuis la page Sauvegardes.\n",
        now.year(),
        now.month() as u8,
        now.day(),
        now.hour(),
        now.minute(),
        env!("CARGO_PKG_VERSION"),
        size_label(dump_bytes),
    )
}
