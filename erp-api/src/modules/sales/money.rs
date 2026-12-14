//! Amounts of quotes and invoices: francs CFA (no cents), quantities in hundredths.
//! Every total is computed here, never trusted from the browser.

/// Rates of VAT allowed on a line, in percent: normal, reduced, exempt.
pub const TVA_RATES: &[i16] = &[18, 9, 0];

/// Amount before tax of a line: quantity (hundredths) × unit price × (1 − discount %), rounded half up.
pub fn line_ht(quantity_cents: i64, unit_price: i64, discount_pct: i16) -> i64 {
    let num = quantity_cents as i128 * unit_price as i128 * (100 - discount_pct as i128);
    round_div(num, 10_000) as i64
}

/// Division rounded half away from zero.
fn round_div(num: i128, den: i128) -> i128 {
    if num >= 0 { (num + den / 2) / den } else { -((-num + den / 2) / den) }
}

#[derive(Debug, PartialEq, Eq, Clone, serde::Serialize)]
pub struct RateTotal {
    pub rate: i16,
    pub base: i64,
    pub tva: i64,
}

#[derive(Debug, PartialEq, Eq, Clone, serde::Serialize)]
pub struct Totals {
    pub ht: i64,
    pub tva: i64,
    pub ttc: i64,
    pub by_rate: Vec<RateTotal>,
}

/// Totals of a document from its lines (amount before tax, rate), VAT computed per rate.
pub fn totals(lines: &[(i64, i16)]) -> Totals {
    let mut by_rate: Vec<RateTotal> = Vec::new();
    for &rate in TVA_RATES {
        let base: i64 = lines.iter().filter(|(_, r)| *r == rate).map(|(ht, _)| ht).sum();
        if lines.iter().any(|(_, r)| *r == rate) {
            by_rate.push(RateTotal { rate, base, tva: round_div(base as i128 * rate as i128, 100) as i64 });
        }
    }
    let ht = by_rate.iter().map(|r| r.base).sum();
    let tva = by_rate.iter().map(|r| r.tva).sum();
    Totals { ht, tva, ttc: ht + tva, by_rate }
}

/// An amount written in French words, as on an invoice (« un million deux cent mille »).
pub fn in_words(n: i64) -> String {
    if n == 0 {
        return "zéro".into();
    }
    if n < 0 {
        return format!("moins {}", in_words(-n));
    }
    let mut parts: Vec<String> = Vec::new();
    let mut rest = n as u64;
    for (unit, singular, plural) in [(1_000_000_000u64, "milliard", "milliards"), (1_000_000, "million", "millions")] {
        let k = rest / unit;
        rest %= unit;
        if k > 0 {
            parts.push(format!("{} {}", below_thousand(k, false), if k > 1 { plural } else { singular }));
        }
    }
    let thousands = rest / 1000;
    rest %= 1000;
    if thousands == 1 {
        parts.push("mille".into());
    } else if thousands > 1 {
        // « mille » is invariable and « cent / vingt » lose their s before it.
        parts.push(format!("{} mille", below_thousand(thousands, true)));
    }
    if rest > 0 {
        parts.push(below_thousand(rest, false));
    }
    parts.join(" ")
}

const UNITS: [&str; 17] =
    ["", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze", "douze", "treize", "quatorze", "quinze", "seize"];

/// 1..=999; `before_mille`: no plural s on « cents / quatre-vingts ».
fn below_thousand(n: u64, before_mille: bool) -> String {
    let hundreds = n / 100;
    let rest = n % 100;
    let mut out = String::new();
    if hundreds > 0 {
        if hundreds > 1 {
            out.push_str(UNITS[hundreds as usize]);
            out.push(' ');
        }
        out.push_str("cent");
        if hundreds > 1 && rest == 0 && !before_mille {
            out.push('s');
        }
    }
    if rest > 0 {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&below_hundred(rest, before_mille));
    }
    out
}

fn below_hundred(n: u64, before_mille: bool) -> String {
    if n <= 16 {
        return UNITS[n as usize].into();
    }
    if n < 20 {
        return format!("dix-{}", UNITS[(n - 10) as usize]);
    }
    let tens = ["", "", "vingt", "trente", "quarante", "cinquante", "soixante"];
    let (t, u) = (n / 10, n % 10);
    match t {
        2..=6 => match u {
            0 => tens[t as usize].into(),
            1 => format!("{} et un", tens[t as usize]),
            _ => format!("{}-{}", tens[t as usize], UNITS[u as usize]),
        },
        7 => match u {
            1 => "soixante et onze".into(),
            _ => format!("soixante-{}", below_hundred(10 + u, false)),
        },
        _ => {
            let r = n - 80;
            if r == 0 {
                if before_mille { "quatre-vingt".into() } else { "quatre-vingts".into() }
            } else {
                format!("quatre-vingt-{}", below_hundred(r, false))
            }
        }
    }
}

/// « 1 250 000 » (thin no-break spaces between thousands).
pub fn group(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// A quantity in hundredths, as written: « 3 », « 1,5 », « 0,25 ».
pub fn quantity(q: i64) -> String {
    let (whole, cents) = (q / 100, (q % 100).abs());
    match cents {
        0 => whole.to_string(),
        c if c % 10 == 0 => format!("{whole},{}", c / 10),
        c => format!("{whole},{c:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_amounts_round_half_up() {
        assert_eq!(line_ht(100, 150_000, 0), 150_000);
        assert_eq!(line_ht(150, 75_000, 0), 112_500); // 1,5 jour
        assert_eq!(line_ht(100, 99_999, 10), 89_999); // 89 999,1
        assert_eq!(line_ht(100, 5, 10), 5); // 4,5 → 5
        assert_eq!(line_ht(33, 100, 0), 33);
        assert_eq!(line_ht(100, 1_000, 100), 0);
    }

    #[test]
    fn vat_is_computed_per_rate() {
        let t = totals(&[(100_000, 18), (50_001, 18), (20_000, 9), (30_000, 0)]);
        assert_eq!(
            t.by_rate,
            vec![
                RateTotal { rate: 18, base: 150_001, tva: 27_000 },
                RateTotal { rate: 9, base: 20_000, tva: 1_800 },
                RateTotal { rate: 0, base: 30_000, tva: 0 },
            ]
        );
        assert_eq!((t.ht, t.tva, t.ttc), (200_001, 28_800, 228_801));
        assert_eq!(totals(&[]).ttc, 0);
    }

    #[test]
    fn amounts_in_french_words() {
        for (n, w) in [
            (0, "zéro"),
            (1, "un"),
            (16, "seize"),
            (17, "dix-sept"),
            (21, "vingt et un"),
            (71, "soixante et onze"),
            (72, "soixante-douze"),
            (80, "quatre-vingts"),
            (81, "quatre-vingt-un"),
            (91, "quatre-vingt-onze"),
            (100, "cent"),
            (101, "cent un"),
            (200, "deux cents"),
            (280, "deux cent quatre-vingts"),
            (1_000, "mille"),
            (1_080, "mille quatre-vingts"),
            (2_000, "deux mille"),
            (200_000, "deux cent mille"),
            (80_000, "quatre-vingt mille"),
            (1_000_000, "un million"),
            (1_250_000, "un million deux cent cinquante mille"),
            (3_000_000_000, "trois milliards"),
            (228_801, "deux cent vingt-huit mille huit cent un"),
        ] {
            assert_eq!(in_words(n), w, "{n}");
        }
    }

    #[test]
    fn grouping_and_quantities() {
        assert_eq!(group(0), "0");
        assert_eq!(group(999), "999");
        assert_eq!(group(1_250_000), "1\u{202f}250\u{202f}000");
        assert_eq!(group(-5_000), "-5\u{202f}000");
        assert_eq!(quantity(300), "3");
        assert_eq!(quantity(150), "1,5");
        assert_eq!(quantity(25), "0,25");
    }
}
