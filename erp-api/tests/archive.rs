//! The encrypted archive streamed to the Drive.
#![allow(deprecated)] // the classic X25519 keys stay supported

use std::{io::Read, path::Path, process::Stdio};

use erp_api::backup::archive;
use time::macros::datetime;

fn put(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

struct Setup {
    docs: std::path::PathBuf,
    work: std::path::PathBuf,
    identity: age::x25519::Identity,
}

fn setup() -> Setup {
    let root = std::env::temp_dir().join(format!("erp-archive-{}", uuid::Uuid::new_v4()));
    let docs = root.join("documents");
    put(&docs.join("a/b.pdf"), b"pdf");
    put(
        &docs.join("gros.bin"),
        &(0..700_000u32)
            .map(|i| (i * 31 % 253) as u8)
            .collect::<Vec<_>>(),
    );
    put(&docs.join(".sauvegardes/ancienne/base.dump"), b"vieux");
    let work = docs.join(".sauvegarde-en-cours/w1");
    put(&work.join("LISEZMOI.txt"), b"lisez-moi");
    put(&work.join("base.dump"), b"dump");
    Setup {
        docs,
        work,
        identity: age::x25519::Identity::generate(),
    }
}

async fn collect(s: &Setup, chunk: usize) -> Vec<Vec<u8>> {
    let recipient = s.identity.to_public().to_string();
    let (mut rx, task) = archive::encrypted(&s.work, &s.docs, &recipient, chunk).unwrap();
    let mut parts = Vec::new();
    while let Some(p) = rx.recv().await {
        parts.push(p);
    }
    task.await.unwrap().unwrap();
    parts
}

fn decrypt(s: &Setup, bytes: &[u8]) -> Vec<u8> {
    let d = age::Decryptor::new(bytes).unwrap();
    let mut r = d
        .decrypt(std::iter::once(&s.identity as &dyn age::Identity))
        .unwrap();
    let mut out = Vec::new();
    r.read_to_end(&mut out).unwrap();
    out
}

/// Extracts the tar into a fresh folder with the system tar.
fn untar(tar: &[u8]) -> std::path::PathBuf {
    use std::io::Write;
    let dir = std::env::temp_dir().join(format!("erp-untar-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut child = std::process::Command::new("tar")
        .arg("xf")
        .arg("-")
        .arg("-C")
        .arg(&dir)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(tar).unwrap();
    assert!(child.wait().unwrap().success());
    dir
}

#[tokio::test]
async fn archive_dechiffrable() {
    let s = setup();
    let all: Vec<u8> = collect(&s, 256 * 1024).await.concat();
    assert!(!all.windows(3).any(|w| w == b"pdf"), "rien en clair");
    let out = untar(&decrypt(&s, &all));
    assert_eq!(
        std::fs::read(out.join("LISEZMOI.txt")).unwrap(),
        b"lisez-moi"
    );
    assert_eq!(std::fs::read(out.join("base.dump")).unwrap(), b"dump");
    assert_eq!(
        std::fs::read(out.join("documents/a/b.pdf")).unwrap(),
        b"pdf"
    );
    assert_eq!(
        std::fs::read(out.join("documents/gros.bin")).unwrap().len(),
        700_000
    );
    assert!(!out.join("documents/.sauvegardes").exists());
    assert!(!out.join("documents/.sauvegarde-en-cours").exists());
}

#[tokio::test]
async fn morceaux_de_taille_fixe() {
    let s = setup();
    let parts = collect(&s, 256 * 1024).await;
    assert!(parts.len() >= 3, "{}", parts.len());
    // An empty chunk marks the end of a complete archive.
    let (end, parts) = parts.split_last().unwrap();
    assert!(end.is_empty());
    let (last, full) = parts.split_last().unwrap();
    assert!(full.iter().all(|p| p.len() == 256 * 1024));
    assert!(!last.is_empty() && last.len() <= 256 * 1024);
}

/// tar fails: the stream ends without the end mark, so no upload is ever finished.
#[tokio::test]
async fn tar_en_echec_sans_marque_de_fin() {
    let s = setup();
    let recipient = s.identity.to_public().to_string();
    // A file where the documents folder should be: tar has already sent the
    // read-me and the dump when it fails on it.
    let not_a_dir = s.docs.join("gros.bin");
    let (mut rx, task) = archive::encrypted(&s.work, &not_a_dir, &recipient, 1024).unwrap();
    let mut parts = Vec::new();
    while let Some(p) = rx.recv().await {
        parts.push(p);
    }
    assert!(task.await.unwrap().is_err());
    assert!(parts.iter().all(|p| !p.is_empty()), "marque de fin envoyée");
}

#[tokio::test]
async fn cle_publique_invalide() {
    let s = setup();
    let err = archive::encrypted(&s.work, &s.docs, "pas-une-cle", 256 * 1024)
        .err()
        .unwrap();
    assert_eq!(
        err.to_string(),
        "Clé publique de sauvegarde invalide (BACKUP_AGE_RECIPIENT)."
    );
}

#[test]
fn lisezmoi() {
    let t = archive::readme(datetime!(2027-01-05 2:00 UTC), 42 * 1024 * 1024);
    assert!(t.contains("2027-01-05 02:00"), "{t}");
    assert!(t.contains("42 Mo"), "{t}");
    for step in ["age -d", "pg_restore", "VAULT_KEY", "PASSWORD_PEPPER"] {
        assert!(t.contains(step), "{step} : {t}");
    }
}

#[tokio::test]
async fn cle_post_quantique() {
    let s = setup();
    let id = age::pq::Identity::generate();
    let (mut rx, task) =
        archive::encrypted(&s.work, &s.docs, &id.to_public().to_string(), 256 * 1024).unwrap();
    let mut all = Vec::new();
    while let Some(p) = rx.recv().await {
        all.extend(p);
    }
    task.await.unwrap().unwrap();
    let mut r = age::Decryptor::new(&all[..])
        .unwrap()
        .decrypt(std::iter::once(&id as &dyn age::Identity))
        .unwrap();
    let mut out = Vec::new();
    r.read_to_end(&mut out).unwrap();
    assert_eq!(
        std::fs::read(untar(&out).join("documents/a/b.pdf")).unwrap(),
        b"pdf"
    );
}
