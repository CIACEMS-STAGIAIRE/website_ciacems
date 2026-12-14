//! Rendu réel par Pdfium. La bibliothèque est cherchée dans `PDFIUM_DIR`
//! (en local : desktop/pdfium/lib, extraite de l'archive vérifiée ; en CI : téléchargée par le workflow).

use std::path::PathBuf;
use std::sync::Arc;

use escl::{Error, Page, to_pdf};
use ipp::raster::Sheet;
use pdfpage::{Renderer, SHEET_H, SHEET_W, fit};

fn renderer() -> Arc<Renderer> {
    let dir = std::env::var("PDFIUM_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../pdfium/lib")));
    Arc::new(Renderer::load(&dir).expect("Pdfium : définir PDFIUM_DIR"))
}

const RGB: &[u8] = include_bytes!("../../escl/tests/fixtures/rgb-40x60.jpg");
const GRAY: &[u8] = include_bytes!("../../escl/tests/fixtures/gray-30x20.jpg");

fn pdf(jpeg: &[u8], dpi: u32, pages: usize) -> Vec<u8> {
    let pages: Vec<Page> = (0..pages)
        .map(|_| Page {
            jpeg: jpeg.to_vec(),
            dpi,
        })
        .collect();
    to_pdf(&pages).unwrap()
}

fn render(pdf: &[u8], gray: bool) -> Vec<Sheet> {
    let mut out = vec![];
    renderer()
        .sheets(pdf, gray, &mut |s, _| {
            out.push(s);
            Ok(())
        })
        .unwrap();
    out
}

fn px(s: &Sheet, x: u32, y: u32) -> &[u8] {
    let bpp = if s.gray { 1 } else { 3 };
    let at = (y * s.width + x) as usize * bpp;
    &s.pixels[at..at + bpp]
}

#[test]
fn marges_blanches() {
    // 40×60 px à 10 dpi : une page de 288 × 432 points, plus petite qu'un A4.
    let sheets = render(&pdf(RGB, 10, 1), false);
    assert_eq!(sheets.len(), 1);
    let s = &sheets[0];
    assert_eq!((s.width, s.height, s.gray), (SHEET_W, SHEET_H, false));
    assert_eq!(s.pixels.len(), (SHEET_W * SHEET_H * 3) as usize);
    let p = fit(288.0, 432.0);
    // Contenu : le rouge de l'image ; hors de la zone : blanc.
    let c = px(s, p.x + p.w / 2, p.y + p.h / 2);
    assert!(c[0] > 150 && c[1] < 90 && c[2] < 90, "{c:?}");
    for (x, y) in [(0, 0), (SHEET_W - 1, SHEET_H - 1)] {
        if x < p.x || y < p.y || x >= p.x + p.w || y >= p.y + p.h {
            assert_eq!(px(s, x, y), [255, 255, 255], "({x},{y}) {p:?}");
        }
    }
    if p.y > 2 {
        assert_eq!(px(s, SHEET_W / 2, p.y - 2), [255, 255, 255]);
    }
}

#[test]
fn paysage_tourne_et_centre() {
    // 30×20 px à 10 dpi : 216 × 144 points, en paysage.
    let s = &render(&pdf(GRAY, 10, 1), false)[0];
    assert_eq!((s.width, s.height), (SHEET_W, SHEET_H));
    let p = fit(216.0, 144.0);
    assert!(p.rotate);
    let c = px(s, p.x + p.w / 2, p.y + p.h / 2);
    assert!(c.iter().all(|&v| (100..=160).contains(&v)), "{c:?}");
    // Tournée, la page fait 144 × 216 points : elle remplit la hauteur, marges blanches à gauche et à droite.
    assert!(p.y == 0 && p.x > 2, "{p:?}");
    assert_eq!(px(s, p.x - 2, SHEET_H / 2), [255, 255, 255]);
    assert_eq!(px(s, p.x + p.w + 1, SHEET_H / 2), [255, 255, 255]);
}

#[test]
fn page_plus_grande_reduite() {
    // 40×60 px à 5 dpi : 576 × 864 points, plus grand qu'un A4 (595 × 842) en hauteur.
    let s = &render(&pdf(RGB, 5, 1), false)[0];
    assert_eq!((s.width, s.height), (SHEET_W, SHEET_H));
    let p = fit(576.0, 864.0);
    assert!(p.h <= SHEET_H && p.x > 2, "{p:?}");
    assert_eq!(px(s, p.x - 2, SHEET_H / 2), [255, 255, 255]);
    let c = px(s, p.x + 3, SHEET_H / 2);
    assert!(c[0] > 150 && c[1] < 90, "{c:?}");
}

#[test]
fn gris_un_octet_par_pixel() {
    let s = &render(&pdf(RGB, 10, 1), true)[0];
    assert!(s.gray);
    assert_eq!(s.pixels.len(), (SHEET_W * SHEET_H) as usize);
    assert_eq!(s.pixels[0], 255);
    // Le rouge (202, 30, 28) devient un gris sombre, pas du blanc.
    let p = fit(288.0, 432.0);
    let c = px(s, p.x + p.w / 2, p.y + p.h / 2)[0];
    assert!((40..=120).contains(&c), "{c}");
}

#[test]
fn plusieurs_pages_dans_l_ordre() {
    let pages = vec![
        Page {
            jpeg: RGB.to_vec(),
            dpi: 10,
        },
        Page {
            jpeg: GRAY.to_vec(),
            dpi: 10,
        },
    ];
    let n = renderer()
        .sheets(&to_pdf(&pages).unwrap(), false, &mut |_, _| Ok(()))
        .unwrap();
    assert_eq!(n, 2);
}

#[test]
fn pdf_illisible() {
    let err = renderer()
        .sheets(b"%PDF-1.4 pas un pdf", false, &mut |_, _| Ok(()))
        .unwrap_err();
    assert!(
        matches!(&err, Error::Unsupported(m) if m == "Ce PDF ne peut pas être lu pour l'impression."),
        "{err:?}"
    );
}

#[test]
fn trop_de_pages() {
    let mut called = false;
    let err = renderer()
        .sheets(&pdf(GRAY, 300, 201), true, &mut |_, _| {
            called = true;
            Ok(())
        })
        .unwrap_err();
    assert!(
        matches!(&err, Error::Unsupported(m)
        if m == "Ce PDF compte 201 pages : 200 au plus par impression. Imprimez-le en plusieurs fois."),
        "{err:?}"
    );
    assert!(!called);
}
