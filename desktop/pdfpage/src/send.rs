use std::sync::Arc;

use escl::{Error, Result};
use ipp::raster::{SYNC, encode_page, set_total_pages};
use ipp::{PrintOptions, Printer};

use crate::Renderer;

/// Imprime un document : tel quel si l'imprimante le lit, sinon (PDF sur une imprimante PWG)
/// rendu page par page puis envoyé en un seul travail PWG Raster, exemplaires assemblés.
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
    let stream = tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
        let mut pages: Vec<Vec<u8>> = vec![];
        renderer.sheets(&document, gray, &mut |sheet| {
            pages.push(encode_page(&sheet, 0));
            Ok(())
        })?;
        let total = pages.len() as u32 * copies;
        let mut stream = SYNC.to_vec();
        for page in &mut pages {
            set_total_pages(page, total);
        }
        for _ in 0..copies {
            for page in &pages {
                stream.extend_from_slice(page);
            }
        }
        Ok(stream)
    })
    .await
    .map_err(|_| Error::Protocol("la préparation des pages a échoué".into()))??;
    printer.print_raster(&stream, options).await
}
