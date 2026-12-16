//! The Google Drive client, against the local fake.

mod common;

use common::fake_drive::{self, FakeDrive};
use erp_api::{
    backup::drive::{Drive, DriveError},
    config::Config,
};
use tokio::sync::mpsc;

async fn setup() -> (FakeDrive, Config, Drive) {
    let fake = FakeDrive::start().await;
    let mut c = Config::for_tests(String::new());
    fake.configure(&mut c);
    let drive = Drive::new(&c).expect("configured");
    (fake, c, drive)
}

/// Sends `bytes` in chunks of `size`, as the archive does.
fn chunks(bytes: &[u8], size: usize) -> mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = mpsc::channel(4);
    let parts: Vec<Vec<u8>> = bytes.chunks(size).map(<[u8]>::to_vec).collect();
    tokio::spawn(async move {
        for p in parts {
            tx.send(p).await.unwrap();
        }
    });
    rx
}

fn noise(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i * 7919 % 251) as u8).collect()
}

async fn access(drive: &Drive) -> String {
    let refresh = drive
        .exchange_code(fake_drive::CODE, "http://localhost:5174/sauvegardes/google")
        .await
        .unwrap();
    drive.access_token(&refresh).await.unwrap()
}

#[tokio::test]
async fn jeton_et_compte() {
    let (_fake, _c, drive) = setup().await;
    let refresh = drive
        .exchange_code(fake_drive::CODE, "http://localhost:5174/sauvegardes/google")
        .await
        .unwrap();
    let access = drive.access_token(&refresh).await.unwrap();
    assert_eq!(
        drive.account_email(&access).await.unwrap(),
        fake_drive::EMAIL
    );
    assert!(
        drive
            .exchange_code("mauvais", "http://localhost:5174/sauvegardes/google")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn non_configure_sans_identifiants() {
    let c = Config::for_tests(String::new());
    assert!(Drive::new(&c).is_none());
}

#[tokio::test]
async fn dossier_cree_une_fois() {
    let (fake, _c, drive) = setup().await;
    let a = access(&drive).await;
    let first = drive.ensure_folder(&a, None).await.unwrap();
    let again = drive.ensure_folder(&a, Some(&first)).await.unwrap();
    let found = drive.ensure_folder(&a, None).await.unwrap();
    assert_eq!(
        (first.as_str(), again.as_str()),
        (found.as_str(), found.as_str())
    );
    assert_eq!(fake.folders().len(), 1);
    assert_eq!(fake.folders()[0].name, "Sauvegardes ERP");
    // A folder id that no longer exists: found again by name.
    assert_eq!(
        drive.ensure_folder(&a, Some("disparu")).await.unwrap(),
        first
    );
}

#[tokio::test]
async fn envoi_en_plusieurs_morceaux() {
    let (fake, c, drive) = setup().await;
    let a = access(&drive).await;
    let folder = drive.ensure_folder(&a, None).await.unwrap();
    let data = noise(1_300_000);
    let up = drive
        .upload(
            &a,
            &folder,
            "erp-ciacems-2027-01-01-0200.tar.age",
            chunks(&data, c.backup_chunk_bytes),
            1,
        )
        .await
        .unwrap();
    assert_eq!(up.size, data.len() as u64);
    let files = fake.files();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].bytes, data);
    assert_eq!(files[0].parent.as_deref(), Some(folder.as_str()));
}

#[tokio::test]
async fn envoi_d_un_multiple_exact() {
    let (fake, c, drive) = setup().await;
    let a = access(&drive).await;
    let folder = drive.ensure_folder(&a, None).await.unwrap();
    let data = noise(c.backup_chunk_bytes * 2);
    drive
        .upload(
            &a,
            &folder,
            "erp-ciacems-2027-01-01-0200.tar.age",
            chunks(&data, c.backup_chunk_bytes),
            1,
        )
        .await
        .unwrap();
    assert_eq!(fake.files()[0].bytes, data);
}

#[tokio::test]
async fn morceau_en_echec_reessaye() {
    let (fake, c, drive) = setup().await;
    let a = access(&drive).await;
    let folder = drive.ensure_folder(&a, None).await.unwrap();
    let data = noise(1_300_000);
    fake.fail_chunk_once(2);
    drive
        .upload(
            &a,
            &folder,
            "erp-ciacems-2027-01-01-0200.tar.age",
            chunks(&data, c.backup_chunk_bytes),
            1,
        )
        .await
        .unwrap();
    assert_eq!(fake.files()[0].bytes, data);
}

#[tokio::test]
async fn envoi_impossible_echoue() {
    let (fake, c, drive) = setup().await;
    let a = access(&drive).await;
    let folder = drive.ensure_folder(&a, None).await.unwrap();
    fake.set_down(true);
    let r = drive
        .upload(
            &a,
            &folder,
            "erp-ciacems-2027-01-01-0200.tar.age",
            chunks(&noise(1000), c.backup_chunk_bytes),
            1,
        )
        .await;
    assert!(r.is_err());
    assert!(fake.files().is_empty());
}

#[tokio::test]
async fn acces_revoque_reconnu() {
    let (fake, _c, drive) = setup().await;
    let refresh = drive
        .exchange_code(fake_drive::CODE, "http://localhost:5174/sauvegardes/google")
        .await
        .unwrap();
    fake.revoke();
    assert!(matches!(
        drive.access_token(&refresh).await,
        Err(DriveError::Revoked)
    ));
}

#[tokio::test]
async fn liste_et_suppression() {
    let (fake, _c, drive) = setup().await;
    let a = access(&drive).await;
    let folder = drive.ensure_folder(&a, None).await.unwrap();
    let t = time::macros::datetime!(2027-01-01 2:00 UTC);
    let id = fake.put_file(&folder, "erp-ciacems-2027-01-01-0200.tar.age", t);
    fake.put_file(&folder, "autre.txt", t);
    let mut listed = drive.list(&a, &folder).await.unwrap();
    listed.sort_by(|a, b| a.name.cmp(&b.name));
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[1].id, id);
    assert_eq!(listed[1].created, t);
    assert_eq!(listed[1].size, 1);
    drive.delete(&a, &id).await.unwrap();
    assert_eq!(drive.list(&a, &folder).await.unwrap().len(), 1);
}
