//! Position of a check-in relative to the office (attendance only on site).

/// The office location and how close a check-in must be.
#[derive(Clone, Debug, PartialEq)]
pub struct OfficeGeo {
    pub lat: f64,
    pub lon: f64,
    /// Largest accepted distance from the office, in metres.
    pub radius_m: f64,
    /// Largest accepted accuracy reported by the device, in metres.
    pub max_accuracy_m: f64,
}

/// Outcome of a position check.
#[derive(Clone, Debug, PartialEq)]
pub enum GeoCheck {
    Ok { distance_m: f64 },
    TooFar { distance_m: f64 },
    TooImprecise { accuracy_m: f64 },
    Invalid,
}

/// Great-circle distance in metres (haversine, mean Earth radius).
pub fn distance_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    const EARTH_RADIUS_M: f64 = 6_371_000.0;
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = (lat2 - lat1).to_radians();
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * a.sqrt().min(1.0).asin()
}

/// Checks a position sent by the browser against the office.
pub fn check(office: &OfficeGeo, lat: f64, lon: f64, accuracy_m: f64) -> GeoCheck {
    let valid = lat.is_finite() && lon.is_finite() && accuracy_m.is_finite()
        && (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) && accuracy_m > 0.0;
    if !valid {
        return GeoCheck::Invalid;
    }
    if accuracy_m > office.max_accuracy_m {
        return GeoCheck::TooImprecise { accuracy_m };
    }
    let distance_m = distance_m(office.lat, office.lon, lat, lon);
    if distance_m <= office.radius_m { GeoCheck::Ok { distance_m } } else { GeoCheck::TooFar { distance_m } }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAT: f64 = 5.394526880723851;
    const LON: f64 = -3.978074779567175;

    fn office() -> OfficeGeo {
        OfficeGeo { lat: LAT, lon: LON, radius_m: 50.0, max_accuracy_m: 100.0 }
    }

    /// A point `m` metres north of the office.
    fn north(m: f64) -> f64 {
        LAT + m / 111_195.0
    }

    #[test]
    fn distance_zero() {
        assert!(distance_m(LAT, LON, LAT, LON) < 0.01);
    }

    #[test]
    fn distance_known() {
        let d = distance_m(LAT, LON, 5.394977, -3.978075);
        assert!((d - 50.0).abs() < 1.0, "{d}");
    }

    #[test]
    fn check_inside() {
        assert!(matches!(check(&office(), north(30.0), LON, 20.0), GeoCheck::Ok { distance_m } if (distance_m - 30.0).abs() < 1.0));
    }

    #[test]
    fn check_too_far() {
        assert!(matches!(check(&office(), north(80.0), LON, 20.0), GeoCheck::TooFar { distance_m } if (distance_m - 80.0).abs() < 1.0));
    }

    #[test]
    fn check_imprecise() {
        assert_eq!(check(&office(), north(10.0), LON, 150.0), GeoCheck::TooImprecise { accuracy_m: 150.0 });
    }

    #[test]
    fn check_invalid() {
        assert_eq!(check(&office(), 999.0, LON, 10.0), GeoCheck::Invalid);
        assert_eq!(check(&office(), LAT, 200.0, 10.0), GeoCheck::Invalid);
        assert_eq!(check(&office(), LAT, LON, -1.0), GeoCheck::Invalid);
        assert_eq!(check(&office(), f64::NAN, LON, 10.0), GeoCheck::Invalid);
        assert_eq!(check(&office(), LAT, LON, f64::INFINITY), GeoCheck::Invalid);
    }
}
