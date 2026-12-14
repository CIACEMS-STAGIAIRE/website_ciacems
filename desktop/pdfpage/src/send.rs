use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::sync::Arc;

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

/// Imprime un document : tel quel si l'imprimante le lit, sinon (PDF sur une imprimante PWG)
/// rendu page par page dans un fichier temporaire, puis envoyé au fil de l'eau en un seul
/// travail PWG Raster, exemplaires assemblés. Une seule page est en mémoire à la fois.
/// `renderer` n'est appelé que si la conversion est nécessaire.
pub async fn print(
    printer: &Printer,
    renderer: impl FnOnce() -> Result<Arc<Renderer>>,
    document: Vec<u8>,
    options: &PrintOptions,
) -> Result<i32> {
    if !document.starts_with(b"%PDF-") {
        return printer.print(&document, options).await;
    }
    let info = printer.info().await?;
    if !info.needs_raster() {
        return printer.print(&document, options).await;
    }
    if !(1..=99).contains(&options.copies) {
        return Err(Error::Unsupported(
            "Le nombre de copies va de 1 à 99.".into(),
        ));
    }
    let renderer = renderer()?;
    let (gray, copies) = (!options.color, options.copies);
    let pages =
        tokio::task::spawn_blocking(move || render_to_file(&renderer, &document, gray, copies))
            .await
            .map_err(|_| Error::Protocol("la préparation des pages a échoué".into()))??;
    printer.print_raster(pages.path(), copies, options).await
}

/// Pages encodées l'une après l'autre dans un fichier temporaire (effacé à la fin) ;
/// le nombre total de pages du flux est inscrit ensuite dans chaque en-tête.
fn render_to_file(
    renderer: &Renderer,
    pdf: &[u8],
    gray: bool,
    copies: u32,
) -> Result<tempfile::NamedTempFile> {
    let io = |_| Error::Protocol("écriture des pages converties impossible".into());
    let mut file = tempfile::NamedTempFile::new().map_err(io)?;
    let mut offsets = vec![];
    let mut written = 0u64;
    {
        let mut out = BufWriter::new(file.as_file_mut());
        renderer.sheets(pdf, gray, &mut |sheet| {
            let page = encode_page(&sheet, 0);
            offsets.push(written);
            written += page.len() as u64;
            check_size(written * u64::from(copies))?;
            out.write_all(&page).map_err(io)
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
