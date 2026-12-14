use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use escl::{Error, Result};
use ipp::raster::encode_page;
use ipp::{PrintOptions, Printer};

use crate::Renderer;

/// Au-delà, la conversion est trop lourde pour le poste (fichier temporaire) et pour l'imprimante.
pub const MAX_RASTER_BYTES: u64 = 4 * 1024 * 1024 * 1024;

const TOO_HEAVY: &str = "Ce document est trop lourd une fois converti pour l'imprimante : imprimez-le en plusieurs fois.";

pub(crate) fn check_size(bytes: u64) -> Result<()> {
    if bytes > MAX_RASTER_BYTES {
        return Err(Error::Unsupported(TOO_HEAVY.into()));
    }
    Ok(())
}

/// Où en est une impression, pour l'afficher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "etape", rename_all = "lowercase")]
pub enum Step {
    /// Conversion : `fait` pages prêtes sur `total`.
    Pages { fait: u16, total: u16 },
    /// Envoi à l'imprimante : on ne peut plus annuler depuis l'application.
    Envoi,
}

/// Suivi et annulation d'une impression.
pub struct Progress<'a> {
    /// Mis à `true` pour annuler ; lu entre deux pages et juste avant l'envoi.
    pub cancel: &'a AtomicBool,
    pub on_step: &'a (dyn Fn(Step) + Sync),
}

impl Progress<'_> {
    fn check(&self) -> Result<()> {
        if self.cancel.load(Ordering::SeqCst) {
            return Err(Error::Cancelled);
        }
        Ok(())
    }
}

/// Imprime un document : tel quel si l'imprimante le lit, sinon (PDF sur une imprimante PWG)
/// rendu page par page dans un fichier temporaire, puis envoyé au fil de l'eau en un seul
/// travail PWG Raster, exemplaires assemblés. Une seule page est en mémoire à la fois, et le
/// document n'est pas recopié. `renderer` n'est appelé que si la conversion est nécessaire.
/// La conversion bloque un fil du moteur d'exécution : à appeler depuis un runtime multi-fil.
pub async fn print(
    printer: &Printer,
    renderer: impl FnOnce() -> Result<Arc<Renderer>>,
    document: &[u8],
    options: &PrintOptions,
    progress: &Progress<'_>,
) -> Result<i32> {
    let direct = !document.starts_with(b"%PDF-") || !printer.info().await?.needs_raster();
    if direct {
        progress.check()?;
        (progress.on_step)(Step::Envoi);
        return printer.print(document, options).await;
    }
    if !(1..=99).contains(&options.copies) {
        return Err(Error::Unsupported(
            "Le nombre de copies va de 1 à 99.".into(),
        ));
    }
    let renderer = renderer()?;
    let (gray, copies) = (!options.color, options.copies);
    let pages = tokio::task::block_in_place(|| {
        render_to_file(&renderer, document, gray, copies, progress)
    })?;
    progress.check()?;
    (progress.on_step)(Step::Envoi);
    printer.print_raster(pages.path(), copies, options).await
}

/// Pages encodées l'une après l'autre dans un fichier temporaire (effacé à la fin) ;
/// le nombre total de pages du flux est inscrit ensuite dans chaque en-tête.
fn render_to_file(
    renderer: &Renderer,
    pdf: &[u8],
    gray: bool,
    copies: u32,
    progress: &Progress<'_>,
) -> Result<tempfile::NamedTempFile> {
    let io = |_| Error::Protocol("écriture des pages converties impossible".into());
    let mut file = tempfile::NamedTempFile::new().map_err(io)?;
    let mut offsets = vec![];
    let mut written = 0u64;
    {
        let mut out = BufWriter::new(file.as_file_mut());
        renderer.sheets(pdf, gray, &mut |sheet, total| {
            progress.check()?;
            let page = encode_page(&sheet, 0);
            offsets.push(written);
            written += page.len() as u64;
            check_size(written * u64::from(copies))?;
            out.write_all(&page).map_err(io)?;
            (progress.on_step)(Step::Pages {
                fait: offsets.len() as u16,
                total,
            });
            Ok(())
        })?;
        out.flush().map_err(io)?;
    }
    let total = (offsets.len() as u32 * copies).to_be_bytes();
    let f: &mut File = file.as_file_mut();
    for at in offsets {
        f.seek(SeekFrom::Start(at + 452)).map_err(io)?;
        f.write_all(&total).map_err(io)?;
    }
    f.flush().map_err(io)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trop_lourd_une_fois_converti() {
        assert!(check_size(MAX_RASTER_BYTES).is_ok());
        let err = check_size(MAX_RASTER_BYTES + 1).unwrap_err();
        assert!(matches!(&err, Error::Unsupported(m) if m == TOO_HEAVY));
    }
}
