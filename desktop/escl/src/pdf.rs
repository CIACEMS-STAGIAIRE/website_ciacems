use lopdf::{Document, Object, Stream, dictionary};

use crate::{Error, Result};

/// Une page numérisée : un JPEG et la résolution à laquelle il a été pris.
#[derive(Debug, Clone)]
pub struct Page {
    pub jpeg: Vec<u8>,
    pub dpi: u32,
}

/// Largeur, hauteur et nombre de composantes (1 gris, 3 couleur) d'un JPEG.
pub fn jpeg_info(jpeg: &[u8]) -> Result<(u32, u32, u8)> {
    let bad = || Error::Protocol("image JPEG illisible".into());
    let byte = |i: usize| jpeg.get(i).copied().ok_or_else(bad);
    let word = |i: usize| Ok::<u32, Error>(u32::from(byte(i)?) << 8 | u32::from(byte(i + 1)?));
    if !jpeg.starts_with(&[0xFF, 0xD8]) {
        return Err(bad());
    }
    let mut i = 2;
    loop {
        if byte(i)? != 0xFF {
            return Err(bad());
        }
        while byte(i)? == 0xFF {
            i += 1;
        }
        let marker = byte(i)?;
        i += 1;
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        let len = word(i)? as usize;
        // SOF0 à SOF15, sauf DHT (C4), JPG (C8) et DAC (CC).
        if (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker) {
            let (height, width, components) = (word(i + 3)?, word(i + 5)?, byte(i + 7)?);
            if width == 0 || height == 0 {
                return Err(bad());
            }
            return Ok((width, height, components));
        }
        if marker == 0xDA || len < 2 {
            return Err(bad());
        }
        i += len;
    }
}

/// Un PDF d'une page par image, à la taille réelle du document.
pub fn to_pdf(pages: &[Page]) -> Result<Vec<u8>> {
    if pages.is_empty() {
        return Err(Error::Protocol("aucune page à assembler".into()));
    }
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut kids = Vec::new();
    for page in pages {
        let (w, h, components) = jpeg_info(&page.jpeg)?;
        let space = match components {
            1 => "DeviceGray",
            3 => "DeviceRGB",
            n => return Err(Error::Protocol(format!("JPEG à {n} composantes non géré"))),
        };
        if page.dpi == 0 {
            return Err(Error::Protocol("résolution nulle".into()));
        }
        let pt = |px: u32| px as f32 * 72.0 / page.dpi as f32;
        let (width, height) = (pt(w), pt(h));
        let image = doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject", "Subtype" => "Image", "Width" => i64::from(w), "Height" => i64::from(h),
                "ColorSpace" => space, "BitsPerComponent" => 8, "Filter" => "DCTDecode",
            },
            page.jpeg.clone(),
        ));
        let content = doc.add_object(Stream::new(
            dictionary! {},
            format!("q {width} 0 0 {height} 0 0 cm /Im0 Do Q").into_bytes(),
        ));
        let id = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => pages_id, "Contents" => content,
            "Resources" => dictionary! { "XObject" => dictionary! { "Im0" => image } },
            "MediaBox" => vec![0.into(), 0.into(), width.into(), height.into()],
        });
        kids.push(Object::Reference(id));
    }
    let count = kids.len() as i64;
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog);
    let info = doc
        .add_object(dictionary! { "Producer" => Object::string_literal("CIACEMS ERP (scanner)") });
    doc.trailer.set("Info", info);
    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| Error::Protocol(format!("PDF ({e})")))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RGB: &[u8] = include_bytes!("../tests/fixtures/rgb-40x60.jpg");
    const GRAY: &[u8] = include_bytes!("../tests/fixtures/gray-30x20.jpg");

    #[test]
    fn dimensions_des_jpeg() {
        assert_eq!(jpeg_info(RGB).unwrap(), (40, 60, 3));
        assert_eq!(jpeg_info(GRAY).unwrap(), (30, 20, 1));
        assert!(matches!(jpeg_info(b"%PDF-1.4"), Err(Error::Protocol(_))));
        assert!(matches!(jpeg_info(&RGB[..20]), Err(Error::Protocol(_))));
    }

    #[test]
    fn une_page_par_image_a_la_bonne_taille() {
        let pages = [
            Page {
                jpeg: RGB.to_vec(),
                dpi: 300,
            },
            Page {
                jpeg: GRAY.to_vec(),
                dpi: 150,
            },
        ];
        let pdf = to_pdf(&pages).unwrap();
        let doc = lopdf::Document::load_mem(&pdf).unwrap();
        let ids: Vec<_> = doc.get_pages().into_values().collect();
        assert_eq!(ids.len(), 2);
        let media = |id| -> Vec<f32> {
            let page = doc.get_dictionary(id).unwrap();
            page.get(b"MediaBox")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .map(|o| o.as_float().unwrap())
                .collect()
        };
        // 40 px à 300 dpi = 9,6 pt ; 30 px à 150 dpi = 14,4 pt.
        assert_eq!(media(ids[0]), vec![0.0, 0.0, 9.6, 14.4]);
        assert_eq!(media(ids[1]), vec![0.0, 0.0, 14.4, 9.6]);
        // Les JPEG sont repris tels quels, sans recompression.
        assert!(pdf.windows(RGB.len()).any(|w| w == RGB));
    }

    #[test]
    fn rien_a_assembler() {
        assert!(matches!(to_pdf(&[]), Err(Error::Protocol(_))));
    }
}
