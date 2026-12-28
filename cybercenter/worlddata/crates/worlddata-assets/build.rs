use flate2::{Compression, write::ZlibEncoder};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const ASSET_INPUTS: &[&str] = &["borders.txt", "coastlines.txt", "plates.txt"];

const FIXTURE_INPUTS: &[&str] = &[
    "magnetometer/regional.json",
    "ocean_ais/ocean-lanes.bin",
    "ocean_ais/coasts.txt",
    "ocean_ais/harbor-coast.txt",
    "ocean_ais/kystverket-cargo.json",
    "ocean_ais/baltic-capture.json",
    "solar_butterfly/solar-butterfly.cbf",
    "ridgecrest/catalog.csv",
    "ridgecrest/grid.csv",
    "ridgecrest/moment.csv",
    "eclipse/paths.json",
    "polar_ice/paired-extent.csv",
    "mola/olympus.mola",
    "mola/hebes.mola",
    "canyon_relief/etopo.bin",
    "saturn_uvis/2008-111-ingress.cuv",
    "drifters/north-atlantic-2012.csv",
    "dart/window.json",
    "earth_rotation/finals2000A.daily",
    "magnetometer/CMO.json",
    "magnetometer/BOU.json",
    "magnetometer/TUC.json",
    "igra/2021-06-24T12.igra",
    "igra/2021-06-28T12.igra",
    "solar_radio/rad2-20240511.bin",
    "solar_radio/rad2-20240515.bin",
    "aerosol_prism/direct-sun.csv",
    "grid_eclipse/reported.csv",
    "wave_spectrum/bins.csv",
    "wave_spectrum/wind.csv",
    "wave_spectrum/swell.csv",
    "kilauea_pressure/pressure-db10.i16le",
    "kilauea_pressure/rms.csv",
    "wasp39/wasp39-native-bins.csv",
    "cascadia_gps/daily.csv",
    "cascadia_gps/cascadia-coasts.txt",
    "supernova/ztf-dr1.csv",
    "sierra_snow/sierra-3dep-96.i16le",
    "sierra_snow/sierra-snotel-daily.csv",
];

// Keep the relative path of each archive. Independent providers often choose
// the same export filename (e.g. reported.csv).
const OBSERVATIONS: &[&str] = &[
    "ocean_ais/noaa-20250115.json",
    "ocean_ais/noaa-20250715.json",
    "ocean_ais/harbor-capture.json",
    "battery_clock/reported.csv",
    "border_replay/monthly.csv",
    "carbon_helix/months.bin",
    "collision/bins.csv",
    "enso_replay/1997.bin",
    "enso_replay/2015.bin",
    "enso_replay/2023.bin",
    "enso_replay/climatology.bin",
    "erie/observations.csv",
    "erie/shore.csv",
    "erie/stations.csv",
    "erie/superior/observations.csv",
    "erie/superior/shore.csv",
    "erie/superior/stations.csv",
    "erie/michigan/observations.csv",
    "erie/michigan/shore.csv",
    "erie/michigan/stations.csv",
    "erie/huron/observations.csv",
    "erie/huron/shore.csv",
    "erie/huron/stations.csv",
    "erie/ontario/observations.csv",
    "erie/ontario/shore.csv",
    "erie/ontario/stations.csv",
    "gatun_replay/levels.bin",
    "gatun_replay/transits.csv",
    "hunga_lightning/counts.csv",
    "hunga_lightning/land.csv",
    "hunga_lightning/outlines.csv",
    "ice_core/samples.csv",
    "mars_impact/crater-3m.i16le",
    "mars_impact/elyse-counts-1s.i16le",
    "meda/meda-lmst.csv",
    "merced/merced-3dep-120x60.i16le",
    "merced/merced-daily-2022-2023.csv",
    "polar_soundings/areas.csv",
    "polar_soundings/du.bin",
    "polar_soundings/launches.csv",
    "port_flow/portla-flow.csv",
    "port_flow/ports.csv",
    "rail_replay/fixes.csv",
    "rail_replay/stations.csv",
    "rail_replay/stops.csv",
    "rd6_rebuilt/ethanol_flow_stock.csv",
    "rd6_rebuilt/ethanol_regions.csv",
    "rd6_rebuilt/real_gdp_expenditure.csv",
    "soil_pulse/observations.bin",
    "superior_ice/published.csv",
];

fn main() -> io::Result<()> {
    let crate_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let repo_root = fs::canonicalize(crate_dir.join("../.."))?;
    let assets_dir = repo_root.join("assets");
    let fixtures_dir = repo_root.join("fixtures");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));

    for rel in ASSET_INPUTS {
        let src = assets_dir.join(rel);
        println!("cargo:rerun-if-changed={}", src.display());
        compress_zlib(&src, &out_dir)?;
    }
    for rel in FIXTURE_INPUTS {
        let src = fixtures_dir.join(rel);
        println!("cargo:rerun-if-changed={}", src.display());
        compress_zlib(&src, &out_dir)?;
    }
    for rel in OBSERVATIONS {
        let src = fixtures_dir.join(rel);
        let dest = out_dir.join(Path::new(rel).parent().expect("archive directory"));
        println!("cargo:rerun-if-changed={}", src.display());
        fs::create_dir_all(&dest)?;
        compress_zlib(&src, &dest)?;
    }

    // Export paths both for this crate and for direct Cargo dependents via `links`.
    println!("cargo:assets={}", assets_dir.display());
    println!("cargo:fixtures={}", fixtures_dir.display());
    println!("cargo:compressed={}", out_dir.display());
    println!(
        "cargo:rustc-env=WORLDDATA_ASSETS_DIR={}",
        assets_dir.display()
    );
    println!(
        "cargo:rustc-env=WORLDDATA_FIXTURES_DIR={}",
        fixtures_dir.display()
    );
    println!(
        "cargo:rustc-env=WORLDDATA_COMPRESSED_DIR={}",
        out_dir.display()
    );
    Ok(())
}

fn compress_zlib(input: &Path, out_dir: &Path) -> io::Result<()> {
    let source = fs::read(input)?;
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&source)?;
    let compressed = encoder.finish()?;
    let name = input
        .file_name()
        .expect("fixture file name")
        .to_string_lossy();
    let target = out_dir.join(format!("{name}.zlib"));
    if fs::read(&target).ok().as_deref() != Some(compressed.as_slice()) {
        fs::write(target, compressed)?;
    }
    Ok(())
}
