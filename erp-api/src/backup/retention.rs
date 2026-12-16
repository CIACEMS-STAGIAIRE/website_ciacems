//! Which backups to keep on the Drive: the last of each of the 7 most recent days,
//! of the 4 most recent weeks and of the 6 most recent months; the newest always.

use std::collections::HashSet;

use super::drive::DriveFile;

/// Backup files made by the ERP; anything else in the folder is left alone.
pub fn is_backup(name: &str) -> bool {
    name.starts_with("erp-ciacems-") && name.ends_with(".tar.age")
}

/// Ids of the backups the rule no longer keeps.
pub fn to_delete(files: &[DriveFile]) -> Vec<String> {
    let mut backups: Vec<&DriveFile> = files.iter().filter(|f| is_backup(&f.name)).collect();
    backups.sort_by_key(|f| std::cmp::Reverse(f.created));
    // The last backup of each day, newest day first.
    let mut days: Vec<&DriveFile> = Vec::new();
    for f in &backups {
        if days
            .last()
            .is_none_or(|d| d.created.date() != f.created.date())
        {
            days.push(f);
        }
    }
    let mut keep: HashSet<&str> = days.iter().take(7).map(|f| f.id.as_str()).collect();
    let mut last_of = |period: fn(&DriveFile) -> (i32, u8), count: usize| {
        let mut seen = Vec::new();
        for f in &days {
            let p = period(f);
            if !seen.contains(&p) {
                if seen.len() == count {
                    break;
                }
                seen.push(p);
                keep.insert(f.id.as_str());
            }
        }
    };
    last_of(
        |f| {
            let (y, w, _) = f.created.date().to_iso_week_date();
            (y, w)
        },
        4,
    );
    last_of(|f| (f.created.year(), f.created.month() as u8), 6);
    if let Some(newest) = backups.first() {
        keep.insert(newest.id.as_str());
    }
    backups
        .iter()
        .filter(|f| !keep.contains(f.id.as_str()))
        .map(|f| f.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::{Duration, OffsetDateTime, macros::datetime};

    fn file(name: &str, created: OffsetDateTime) -> DriveFile {
        DriveFile {
            id: name.to_owned(),
            name: name.to_owned(),
            size: 1,
            created,
        }
    }

    fn nightly(from: OffsetDateTime, days: i64) -> Vec<DriveFile> {
        (0..days)
            .map(|d| {
                let t = from + Duration::days(d);
                file(&format!("erp-ciacems-{}.tar.age", t.date()), t)
            })
            .collect()
    }

    fn kept(files: &[DriveFile]) -> Vec<String> {
        let gone = to_delete(files);
        let mut k: Vec<String> = files
            .iter()
            .filter(|f| !gone.contains(&f.id))
            .map(|f| f.name.clone())
            .collect();
        k.sort();
        k
    }

    #[test]
    fn garde_sept_jours() {
        // 1 → 30 January 2027; the 30th is a Saturday.
        let files = nightly(datetime!(2027-01-01 2:00 UTC), 30);
        let expected: Vec<String> = ["10", "17", "24", "25", "26", "27", "28", "29", "30"]
            .iter()
            .map(|d| format!("erp-ciacems-2027-01-{d}.tar.age"))
            .collect();
        assert_eq!(kept(&files), expected);
    }

    #[test]
    fn garde_six_mois() {
        let files = nightly(datetime!(2026-06-01 2:00 UTC), 245); // → 31 January 2027
        let k = kept(&files);
        for m in [
            "2026-08-31",
            "2026-09-30",
            "2026-10-31",
            "2026-11-30",
            "2026-12-31",
            "2027-01-31",
        ] {
            assert!(
                k.contains(&format!("erp-ciacems-{m}.tar.age")),
                "{m} : {k:?}"
            );
        }
        assert!(
            !k.iter()
                .any(|n| n.contains("2026-07") || n.contains("2026-06")),
            "{k:?}"
        );
        assert!(k.len() <= 7 + 4 + 6);
    }

    #[test]
    fn une_par_jour() {
        let d = datetime!(2027-01-05 0:00 UTC);
        let files = vec![
            file("erp-ciacems-a.tar.age", d + Duration::hours(1)),
            file("erp-ciacems-b.tar.age", d + Duration::hours(23)),
            file("erp-ciacems-c.tar.age", d + Duration::hours(2)),
        ];
        assert_eq!(kept(&files), ["erp-ciacems-b.tar.age"]);
    }

    #[test]
    fn garde_la_plus_recente() {
        let files = vec![file(
            "erp-ciacems-seule.tar.age",
            datetime!(2025-01-01 2:00 UTC),
        )];
        assert!(to_delete(&files).is_empty());
    }

    #[test]
    fn ignore_les_autres_fichiers() {
        let mut files = nightly(datetime!(2026-01-01 2:00 UTC), 400);
        files.push(file("autre.txt", datetime!(2020-01-01 2:00 UTC)));
        files.push(file(
            "erp-ciacems-copie.zip",
            datetime!(2020-01-01 2:00 UTC),
        ));
        let gone = to_delete(&files);
        assert!(
            !gone.contains(&"autre.txt".to_owned())
                && !gone.contains(&"erp-ciacems-copie.zip".to_owned())
        );
        assert!(gone.len() > 350);
    }
}
