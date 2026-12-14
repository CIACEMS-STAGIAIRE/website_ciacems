use std::path::Path;
use std::sync::{Mutex, OnceLock};

use escl::{Error, Result};
use ipp::raster::Sheet;
use pdfium_render::prelude::*;

/// Feuille A4 à 300 dpi.
pub const SHEET_W: u32 = 2480;
pub const SHEET_H: u32 = 3508;
pub const MAX_PAGES: u16 = 200;

const NO_ENGINE: &str =
    "Le moteur PDF de l'application est introuvable : réinstallez l'application.";
const UNREADABLE: &str = "Ce PDF ne peut pas être lu pour l'impression.";

/// Où et comment poser une page sur la feuille, en pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub rotate: bool,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Page de `width_pt` × `height_pt` points : tournée si paysage, mise à l'échelle sans
/// déformation pour tenir dans la feuille A4, centrée.
pub fn fit(width_pt: f32, height_pt: f32) -> Placement {
    let rotate = width_pt > height_pt;
    let (w, h) = if rotate {
        (height_pt, width_pt)
    } else {
        (width_pt, height_pt)
    };
    let scale = (SHEET_W as f32 / w).min(SHEET_H as f32 / h);
    let pw = ((w * scale).round() as u32).clamp(1, SHEET_W);
    let ph = ((h * scale).round() as u32).clamp(1, SHEET_H);
    Placement {
        rotate,
        x: (SHEET_W - pw) / 2,
        y: (SHEET_H - ph) / 2,
        w: pw,
        h: ph,
    }
}

/// Pdfium ne se lie qu'une fois par processus : le premier chargement réussi sert ensuite.
static PDFIUM: OnceLock<Pdfium> = OnceLock::new();
static LOADING: Mutex<()> = Mutex::new(());

pub struct Renderer {
    pdfium: &'static Pdfium,
}

impl Renderer {
    /// Charge Pdfium depuis `dir` (pdfium.dll sous Windows, libpdfium.so sous Linux).
    pub fn load(dir: &Path) -> Result<Renderer> {
        // Un dossier relatif ou vide ferait chercher la DLL par Windows ailleurs (dossier courant, PATH).
        if !dir.is_absolute() {
            return Err(Error::Unsupported(NO_ENGINE.into()));
        }
        let _guard = LOADING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(pdfium) = PDFIUM.get() {
            return Ok(Renderer { pdfium });
        }
        let bindings = Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(dir))
            .map_err(|_| Error::Unsupported(NO_ENGINE.into()))?;
        let pdfium = PDFIUM.get_or_init(|| Pdfium::new(bindings));
        Ok(Renderer { pdfium })
    }

    /// Rend chaque page sur une feuille A4 blanche, une à la fois (avec le nombre total de pages) ;
    /// rapporte le nombre de pages.
    pub fn sheets(
        &self,
        pdf: &[u8],
        gray: bool,
        each: &mut dyn FnMut(Sheet, u16) -> Result<()>,
    ) -> Result<u16> {
        let unreadable = |_| Error::Unsupported(UNREADABLE.into());
        let doc = self
            .pdfium
            .load_pdf_from_byte_slice(pdf, None)
            .map_err(unreadable)?;
        let count = u32::try_from(doc.pages().len()).unwrap_or(0);
        if count > u32::from(MAX_PAGES) {
            return Err(Error::Unsupported(format!(
                "Ce PDF compte {count} pages : {MAX_PAGES} au plus par impression. Imprimez-le en plusieurs fois."
            )));
        }
        for page in doc.pages().iter() {
            let p = fit(page.width().value, page.height().value);
            let mut config = PdfRenderConfig::new()
                .set_fixed_size(p.w as i32, p.h as i32)
                // Toujours en couleur : le rendu Pdfium en niveaux de gris sort blanc pour les images
                // (constaté avec chromium/8179) ; le gris est calculé ensuite, au collage.
                .set_format(PdfBitmapFormat::BGR)
                // Ordre inversé (défaut de pdfium-render, fixé ici) : les pixels sortent en R, V, B.
                .set_reverse_byte_order(true)
                .set_clear_color(PdfColor::WHITE)
                .render_form_data(true)
                .use_print_quality(true);
            if p.rotate {
                config = config.rotate(PdfPageRenderRotation::Degrees90, false);
            }
            let bitmap = page.render_with_config(&config).map_err(unreadable)?;
            each(paste(&bitmap, &p, gray), count as u16)?;
        }
        Ok(count as u16)
    }
}

/// Copie le rendu (RGB, lignes éventuellement bourrées) au centre d'une feuille blanche,
/// en RGB ou en gris (luminance Rec. 601).
fn paste(bitmap: &PdfBitmap, p: &Placement, gray: bool) -> Sheet {
    let bpp = if gray { 1 } else { 3 };
    let (bw, bh) = (bitmap.width().max(0) as u32, bitmap.height().max(0) as u32);
    let raw = bitmap.as_raw_bytes();
    let stride = if bh == 0 { 0 } else { raw.len() / bh as usize };
    let mut pixels = vec![255u8; (SHEET_W * SHEET_H) as usize * bpp];
    let (w, h) = (bw.min(SHEET_W), bh.min(SHEET_H));
    let x0 = p.x + p.w.saturating_sub(w) / 2;
    let y0 = p.y + p.h.saturating_sub(h) / 2;
    let (x0, y0) = (x0.min(SHEET_W - w), y0.min(SHEET_H - h));
    for y in 0..h as usize {
        let src = &raw[y * stride..y * stride + w as usize * 3];
        let at = ((y0 as usize + y) * SHEET_W as usize + x0 as usize) * bpp;
        let dst = &mut pixels[at..at + w as usize * bpp];
        if gray {
            for (d, s) in dst.iter_mut().zip(src.as_chunks::<3>().0) {
                let l = 299 * s[0] as u32 + 587 * s[1] as u32 + 114 * s[2] as u32;
                *d = ((l + 500) / 1000) as u8;
            }
        } else {
            dst.copy_from_slice(src);
        }
    }
    Sheet {
        width: SHEET_W,
        height: SHEET_H,
        gray,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a4_portrait_remplit_la_feuille() {
        let p = fit(595.0, 842.0);
        assert!(!p.rotate);
        assert!((2478..=2480).contains(&p.w), "{p:?}");
        assert_eq!((p.y, p.h), (0, 3508), "{p:?}");
        assert!(p.x <= 1, "{p:?}");
    }

    #[test]
    fn paysage_tourne() {
        let p = fit(842.0, 595.0);
        assert!(p.rotate);
        assert!((2478..=2480).contains(&p.w) && p.h == 3508, "{p:?}");
    }

    #[test]
    fn letter_centre_verticalement() {
        let p = fit(612.0, 792.0);
        assert!(!p.rotate);
        assert_eq!((p.x, p.w), (0, 2480), "{p:?}");
        assert!(
            p.y > 0 && p.y + p.h <= SHEET_H && (SHEET_H - p.h - p.y).abs_diff(p.y) <= 1,
            "{p:?}"
        );
    }

    #[test]
    fn a3_reduit_et_centre() {
        let p = fit(842.0, 1191.0);
        assert!(!p.rotate);
        assert!(p.w <= SHEET_W && p.h <= SHEET_H, "{p:?}");
        assert!(p.x + p.w <= SHEET_W && p.y + p.h <= SHEET_H);
        assert!(
            (SHEET_W - p.w - p.x).abs_diff(p.x) <= 1 && (SHEET_H - p.h - p.y).abs_diff(p.y) <= 1,
            "{p:?}"
        );
    }
}
