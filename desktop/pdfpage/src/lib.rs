//! Impression des PDF sur une imprimante qui ne les lit pas : chaque page est rendue par Pdfium
//! sur une feuille A4 à 300 dpi, puis envoyée en PWG Raster.

mod render;
mod send;

pub use render::{MAX_PAGES, Placement, Renderer, SHEET_H, SHEET_W, fit};
pub use send::{Progress, Step, print};
