//! USGS ground magnetometer observatory groups.
use crate::places::Place;

const URL: &str = "https://www.usgs.gov/programs/geomagnetism/science/observatories";

pub const PLACES: &[Place] = &[
    Place::new(
        "western",
        "College / Boulder / Tucson",
        "Alaska to Arizona, US",
        "CMO BOU TUC / USGS 1-min XYZ / May 10-11, 2024 demo",
        URL,
    )
    .coords(64.874, -147.86)
    .aliases("Colorado Fairbanks"),
    Place::new(
        "alaska",
        "Barrow / Deadhorse / Shumagin",
        "Alaska, US",
        "BRW DED SHU / USGS 1-min XYZ / May 10-11, 2024 demo",
        URL,
    )
    .coords(71.322, -156.622)
    .aliases("Utqiagvik Arctic Sand Point"),
    Place::new(
        "pacific-coast",
        "Sitka / Newport / Fresno",
        "Alaska to California, US",
        "SIT NEW FRN / USGS 1-min XYZ / May 10-11, 2024 demo",
        URL,
    )
    .coords(57.058, -135.325)
    .aliases("Washington"),
    Place::new(
        "eastern",
        "Fredericksburg / Stennis / San Juan",
        "Virginia to Puerto Rico, US",
        "FRD BSL SJG / USGS 1-min XYZ / May 10-11, 2024 demo",
        URL,
    )
    .coords(38.205, -77.37299999999999)
    .aliases("Mississippi Bay St Louis Caribbean"),
    Place::new(
        "pacific-islands",
        "Shumagin / Honolulu / Guam",
        "Pacific islands, US",
        "SHU HON GUA / USGS 1-min XYZ / May 10-11, 2024 demo lacks HON",
        URL,
    )
    .coords(55.348, -160.462)
    .aliases("Alaska Hawaii"),
];
