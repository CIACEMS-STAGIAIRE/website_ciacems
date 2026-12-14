//! PWG Raster (PWG 5102.4) : le format d'images que la HP du bureau imprime sans pilote.
//! Un flux = `RaS2`, puis pour chaque page un en-tête de 1796 octets et ses lignes compressées.

/// Une feuille rendue : 1 octet par pixel en gris, 3 (R, V, B) en couleur, lignes sans bourrage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub width: u32,
    pub height: u32,
    pub gray: bool,
    pub pixels: Vec<u8>,
}

pub const SYNC: &[u8; 4] = b"RaS2";

const HEADER_LEN: usize = 1796;

fn put_u32(h: &mut [u8], at: usize, v: u32) {
    h[at..at + 4].copy_from_slice(&v.to_be_bytes());
}

fn put_str(h: &mut [u8], at: usize, s: &str) {
    h[at..at + s.len()].copy_from_slice(s.as_bytes());
}

/// Une page : en-tête A4 300 dpi puis lignes compressées. `total_pages` : pages du flux entier.
pub fn encode_page(sheet: &Sheet, total_pages: u32) -> Vec<u8> {
    let bpp: usize = if sheet.gray { 1 } else { 3 };
    let line_len = sheet.width as usize * bpp;
    assert_eq!(
        sheet.pixels.len(),
        line_len * sheet.height as usize,
        "taille de feuille"
    );

    let mut h = vec![0u8; HEADER_LEN];
    put_str(&mut h, 0, "PwgRaster");
    put_u32(&mut h, 276, 300);
    put_u32(&mut h, 280, 300);
    put_u32(&mut h, 340, 1);
    put_u32(&mut h, 352, 595);
    put_u32(&mut h, 356, 842);
    put_u32(&mut h, 372, sheet.width);
    put_u32(&mut h, 376, sheet.height);
    put_u32(&mut h, 384, 8);
    put_u32(&mut h, 388, 8 * bpp as u32);
    put_u32(&mut h, 392, line_len as u32);
    put_u32(&mut h, 400, if sheet.gray { 18 } else { 19 });
    put_u32(&mut h, 420, bpp as u32);
    put_u32(&mut h, 452, total_pages);
    put_u32(&mut h, 456, 1);
    put_u32(&mut h, 460, 1);
    put_u32(&mut h, 472, sheet.width);
    put_u32(&mut h, 476, sheet.height);
    put_str(&mut h, 1732, "iso_a4_210x297mm");

    let mut out = h;
    let lines: Vec<&[u8]> = sheet.pixels.chunks(line_len.max(1)).collect();
    let mut y = 0;
    while y < lines.len() {
        let mut repeat = 1;
        while repeat < 256 && y + repeat < lines.len() && lines[y + repeat] == lines[y] {
            repeat += 1;
        }
        out.push((repeat - 1) as u8);
        encode_line(&mut out, lines[y], bpp);
        y += repeat;
    }
    out
}

/// Le nombre total de pages du flux, connu seulement une fois toutes les pages rendues.
pub fn set_total_pages(page: &mut [u8], total: u32) {
    put_u32(page, 452, total);
}

/// Paquets : 0..=127 → le pixel suivant répété n+1 fois ; 129..=255 → 257−n pixels tels quels.
fn encode_line(out: &mut Vec<u8>, line: &[u8], bpp: usize) {
    let px: Vec<&[u8]> = line.chunks(bpp).collect();
    let run_at = |i: usize| {
        let mut n = 1;
        while n < 128 && i + n < px.len() && px[i + n] == px[i] {
            n += 1;
        }
        n
    };
    let mut i = 0;
    while i < px.len() {
        let run = run_at(i);
        if run >= 2 {
            out.push((run - 1) as u8);
            out.extend_from_slice(px[i]);
            i += run;
            continue;
        }
        let start = i;
        while i < px.len() && i - start < 128 && (i == start || run_at(i) < 2) {
            i += 1;
        }
        // Un pixel seul s'écrit « répété 1 fois » (0) : 257 − 1 ne tient pas dans un octet.
        let count = i - start;
        out.push(if count == 1 { 0 } else { (257 - count) as u8 });
        for p in &px[start..i] {
            out.extend_from_slice(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: usize = 1796;

    fn u32_at(b: &[u8], at: usize) -> u32 {
        u32::from_be_bytes(b[at..at + 4].try_into().unwrap())
    }

    /// Décodeur de référence, écrit d'après PWG 5102.4 et indépendant de l'encodeur.
    fn decode(page: &[u8]) -> Sheet {
        let width = u32_at(page, 372) as usize;
        let height = u32_at(page, 376) as usize;
        let bpp = u32_at(page, 388) as usize / 8;
        let mut pixels = Vec::with_capacity(width * height * bpp);
        let mut i = HEADER;
        let mut rows = 0;
        while rows < height {
            let repeat = page[i] as usize + 1;
            i += 1;
            let mut line = Vec::with_capacity(width * bpp);
            while line.len() < width * bpp {
                let n = page[i] as usize;
                i += 1;
                if n <= 127 {
                    let px = &page[i..i + bpp];
                    i += bpp;
                    for _ in 0..n + 1 {
                        line.extend_from_slice(px);
                    }
                } else {
                    assert_ne!(n, 128, "128 n'est pas utilisé");
                    let count = 257 - n;
                    line.extend_from_slice(&page[i..i + count * bpp]);
                    i += count * bpp;
                }
                assert!(line.len() <= width * bpp, "paquet qui déborde de la ligne");
            }
            for _ in 0..repeat {
                pixels.extend_from_slice(&line);
            }
            rows += repeat;
        }
        assert_eq!(rows, height, "lignes répétées au-delà de la page");
        assert_eq!(i, page.len(), "octets en trop après la dernière ligne");
        Sheet {
            width: width as u32,
            height: height as u32,
            gray: bpp == 1,
            pixels,
        }
    }

    fn sheet(width: u32, height: u32, gray: bool, f: impl Fn(u32, u32) -> [u8; 3]) -> Sheet {
        let mut pixels = vec![];
        for y in 0..height {
            for x in 0..width {
                let p = f(x, y);
                if gray {
                    pixels.push(p[0]);
                } else {
                    pixels.extend_from_slice(&p);
                }
            }
        }
        Sheet {
            width,
            height,
            gray,
            pixels,
        }
    }

    #[test]
    fn en_tete_gris() {
        let s = sheet(5, 3, true, |x, _| [x as u8 * 40; 3]);
        let page = encode_page(&s, 4);
        assert!(page.len() > HEADER);
        assert!(page.starts_with(b"PwgRaster\0"));
        assert!(page[192..256].iter().all(|&b| b == 0));
        for (at, want) in [
            (276, 300),
            (280, 300),
            (340, 1),
            (352, 595),
            (356, 842),
            (372, 5),
            (376, 3),
            (384, 8),
            (388, 8),
            (392, 5),
            (396, 0),
            (400, 18),
            (420, 1),
            (452, 4),
            (456, 1),
            (460, 1),
            (464, 0),
            (468, 0),
            (472, 5),
            (476, 3),
        ] {
            assert_eq!(u32_at(&page, at), want, "offset {at}");
        }
        assert!(page[1732..].starts_with(b"iso_a4_210x297mm\0"));
        assert_eq!(decode(&page), s);
    }

    #[test]
    fn en_tete_couleur() {
        let s = sheet(5, 3, false, |x, y| [x as u8, y as u8, 200]);
        let page = encode_page(&s, 1);
        for (at, want) in [(388, 24), (392, 15), (400, 19), (420, 3), (452, 1)] {
            assert_eq!(u32_at(&page, at), want, "offset {at}");
        }
        assert_eq!(decode(&page), s);
    }

    #[test]
    fn aller_retour_exact() {
        let s = sheet(2480, 7, false, |x, y| match y {
            0..=2 => [255; 3],
            3 => [(x % 256) as u8, (x / 10 % 256) as u8, 7],
            4 => {
                if x < 1000 {
                    [0, 0, 0]
                } else {
                    [255, 0, 0]
                }
            }
            _ => [(x % 3) as u8 * 100, 50, (y * 9) as u8],
        });
        assert_eq!(decode(&encode_page(&s, 1)), s);
    }

    #[test]
    fn plages_longues_decoupees() {
        let s = sheet(2480, 1, true, |_, _| [17; 3]);
        let page = encode_page(&s, 1);
        // 2480 pixels identiques : au moins 20 paquets de 128 au plus ; le décodeur vérifie chaque paquet.
        assert!(page.len() - HEADER <= 1 + 20 * 2);
        assert_eq!(decode(&page), s);
    }

    #[test]
    fn lignes_repetees_bornees() {
        let s = sheet(10, 300, true, |_, _| [255; 3]);
        let page = encode_page(&s, 1);
        assert_eq!(page[HEADER], 255, "premier groupe : 256 lignes");
        assert_eq!(decode(&page), s);
    }

    #[test]
    fn total_des_pages_corrige_apres_coup() {
        let s = sheet(4, 2, true, |_, _| [0; 3]);
        let mut page = encode_page(&s, 0);
        set_total_pages(&mut page, 6);
        assert_eq!(u32_at(&page, 452), 6);
        assert_eq!(decode(&page), s);
    }
}
