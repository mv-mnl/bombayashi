//! Stable geographic place identity shared by all data sources and UIs.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub id: &'static str,
    pub name: &'static str,
    pub region: &'static str,
    pub detail: &'static str,
    pub url: &'static str,
    pub coordinates: Option<(f64, f64)>,
    pub aliases: &'static str,
}

impl Place {
    pub const fn new(
        id: &'static str,
        name: &'static str,
        region: &'static str,
        detail: &'static str,
        url: &'static str,
    ) -> Self {
        Self {
            id,
            name,
            region,
            detail,
            url,
            coordinates: None,
            aliases: "",
        }
    }

    pub const fn coords(mut self, lat: f64, lon: f64) -> Self {
        self.coordinates = Some((lat, lon));
        self
    }

    pub const fn aliases(mut self, aliases: &'static str) -> Self {
        self.aliases = aliases;
        self
    }
}

pub fn distance_km((lat, lon): (f64, f64), (other_lat, other_lon): (f64, f64)) -> f64 {
    let sine = |degrees: f64| (degrees.to_radians() * 0.5).sin().powi(2);
    let a = sine(other_lat - lat)
        + lat.to_radians().cos() * other_lat.to_radians().cos() * sine(other_lon - lon);
    2.0 * crate::orbit::EARTH_KM * a.sqrt().min(1.0).asin()
}
