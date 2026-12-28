use super::{Acquired, FeedError, acquired, get, indexed_locations, snapshot};
use crate::{
    config::{City, Config, valid_custom_endpoint},
    model::{CityWeather, ForecastDay, ForecastHour, Point, SkyHour, Snapshot, sanitize},
};
use serde_json::Value;
use std::collections::BTreeMap;

const FORECAST: &str = "https://api.open-meteo.com/v1/forecast";
const MET_NO_ENDPOINT: &str = "https://api.met.no/weatherapi/locationforecast/2.0/compact";

pub fn fetch(agent: &ureq::Agent, config: &Config) -> Result<Acquired, FeedError> {
    if let Some(custom) = config
        .endpoints
        .weather
        .as_deref()
        .filter(|u| valid_custom_endpoint(u))
    {
        if custom.contains("api.met.no") {
            return fetch_met_no_from(agent, custom, config);
        }
        return fetch_from(agent, custom, config);
    }
    if config.profile.is_commercial() {
        return fetch_met_no_from(agent, MET_NO_ENDPOINT, config);
    }
    fetch_from(agent, FORECAST, config)
}

pub fn fetch_met_no(agent: &ureq::Agent, config: &Config) -> Result<Acquired, FeedError> {
    fetch_met_no_from(agent, MET_NO_ENDPOINT, config)
}

fn fetch_met_no_from(
    agent: &ureq::Agent,
    endpoint: &str,
    config: &Config,
) -> Result<Acquired, FeedError> {
    let cities = &config.cities[..config.cities.len().min(6)];
    if cities.is_empty() {
        return Ok(acquired(snapshot("weather", "MET Norway (CC BY 4.0)", 0)));
    }
    let mut snap = snapshot("weather", "MET Norway (CC BY 4.0)", 0);
    let mut last_err = None;
    for city in cities {
        let sep = if endpoint.contains('?') { '&' } else { '?' };
        let url = format!("{endpoint}{sep}lat={:.4}&lon={:.4}", city.lat, city.lon);
        match get(agent, &url, 512 * 1024).and_then(|(raw, _, _)| parse_met_no(&raw, &city.name)) {
            Ok((weather, observed)) => add_city(&mut snap, city, weather, observed),
            Err(err) => {
                if err.retry_after.is_some() {
                    return Err(err);
                }
                last_err = Some(err);
            }
        }
    }
    if snap.weather.is_empty() {
        return Err(
            last_err.unwrap_or_else(|| FeedError::new("MET Norway weather forecast unavailable"))
        );
    }
    Ok(acquired(snap))
}

fn met_no_symbol_wmo(code: &str) -> u64 {
    let base = code.split('_').next().unwrap_or(code);
    if base.contains("thunder") {
        95
    } else if base.contains("snow") || base.contains("sleet") {
        if base.contains("heavy") { 75 } else { 71 }
    } else if base.contains("rainshowers") {
        if base.contains("heavy") { 82 } else { 80 }
    } else if base.contains("rain") {
        if base.contains("heavy") {
            65
        } else if base.contains("light") {
            61
        } else {
            63
        }
    } else if base == "fog" {
        45
    } else if base == "cloudy" {
        3
    } else if base == "partlycloudy" || base == "fair" {
        2
    } else {
        0
    }
}

fn parse_met_no(raw: &str, name: &str) -> Result<(CityWeather, u64), FeedError> {
    let json: Value = serde_json::from_str(raw)
        .map_err(|_| FeedError::new("Invalid MET Norway forecast response"))?;
    let series = json["properties"]["timeseries"]
        .as_array()
        .filter(|arr| !arr.is_empty())
        .ok_or_else(|| FeedError::new("MET Norway timeseries missing"))?;
    let first = &series[0];
    let first_time = first["time"].as_str().unwrap_or("");
    let observed = sgp4::chrono::DateTime::parse_from_rfc3339(first_time)
        .map(|dt| dt.timestamp().max(0) as u64)
        .unwrap_or(0);
    let inst = &first["data"]["instant"]["details"];
    let temperature = inst["air_temperature"]
        .as_f64()
        .ok_or_else(|| FeedError::new("MET Norway missing air_temperature"))?;
    let symbol = first["data"]["next_1_hours"]["summary"]["symbol_code"]
        .as_str()
        .or_else(|| first["data"]["next_6_hours"]["summary"]["symbol_code"].as_str());
    let local_time = first_time.get(..16).unwrap_or(first_time);
    let mut hours = Vec::new();
    let mut daily: BTreeMap<String, (f64, f64, f64, f64, Option<u64>)> = BTreeMap::new();
    for entry in series {
        let Some(stamp) = entry["time"].as_str() else {
            continue;
        };
        let d = &entry["data"]["instant"]["details"];
        let temp = d["air_temperature"].as_f64();
        let wind = d["wind_speed"].as_f64().filter(|&v| v >= 0.0);
        let next1 = &entry["data"]["next_1_hours"];
        let next6 = &entry["data"]["next_6_hours"];
        let precip = next1["details"]["precipitation_amount"]
            .as_f64()
            .or_else(|| next6["details"]["precipitation_amount"].as_f64())
            .filter(|&v| v >= 0.0);
        let rain_pct = next1["details"]["probability_of_precipitation"]
            .as_f64()
            .or_else(|| next6["details"]["probability_of_precipitation"].as_f64())
            .filter(|&v| (0.0..=100.0).contains(&v));
        let sym = next1["summary"]["symbol_code"]
            .as_str()
            .or_else(|| next6["summary"]["symbol_code"].as_str())
            .map(met_no_symbol_wmo);
        if hours.len() < 48 {
            let pct = |k: &str| d[k].as_f64().filter(|&v| (0.0..=100.0).contains(&v));
            hours.push(ForecastHour {
                local_time: stamp.get(..16).unwrap_or(stamp).to_owned(),
                temperature: temp,
                rain_pct,
                precipitation_mm: precip,
                wind_ms: wind,
                gust_ms: d["wind_speed_of_gust"].as_f64().filter(|&v| v >= 0.0),
                uv: d["ultraviolet_index_clear_sky"]
                    .as_f64()
                    .filter(|&v| v >= 0.0),
                sky: SkyHour {
                    clouds: [
                        pct("cloud_area_fraction_low"),
                        pct("cloud_area_fraction_medium"),
                        pct("cloud_area_fraction_high"),
                    ],
                    cover: pct("cloud_area_fraction"),
                    visibility_km: None,
                    humidity: pct("relative_humidity"),
                    dew_c: d["dew_point_temperature"].as_f64(),
                    pressure: d["air_pressure_at_sea_level"].as_f64().filter(|&v| v > 0.0),
                },
            });
        }
        if let (Some(date), Some(t)) = (stamp.get(..10), temp) {
            let slot = daily
                .entry(date.to_owned())
                .or_insert((t, t, 0.0, 0.0, sym));
            slot.0 = slot.0.max(t);
            slot.1 = slot.1.min(t);
            if let Some(p) = rain_pct {
                slot.2 = slot.2.max(p);
            }
            if let Some(w) = wind {
                slot.3 = slot.3.max(w);
            }
            if stamp.get(11..13) == Some("12") && sym.is_some() {
                slot.4 = sym;
            }
        }
    }
    let days = daily
        .into_iter()
        .take(7)
        .map(|(date, (high, low, rain_pct, wind_ms, code))| ForecastDay {
            date,
            code,
            high: Some(high),
            low: Some(low),
            rain_pct: (rain_pct > 0.0).then_some(rain_pct),
            wind_ms: (wind_ms > 0.0).then_some(wind_ms),
        })
        .collect();
    let weather = CityWeather {
        city: sanitize(name),
        temperature,
        code: symbol.map(met_no_symbol_wmo),
        feels: None,
        humidity: inst["relative_humidity"].as_f64(),
        wind_ms: inst["wind_speed"].as_f64(),
        wind_deg: inst["wind_from_direction"].as_f64(),
        local_time: sanitize(local_time),
        days,
        hours,
    };
    Ok((weather, observed))
}

fn fetch_from(agent: &ureq::Agent, endpoint: &str, config: &Config) -> Result<Acquired, FeedError> {
    let cities = &config.cities[..config.cities.len().min(16)];
    if cities.is_empty() {
        return Ok(acquired(snapshot("weather", "Open-Meteo", 0)));
    }
    let lat = cities
        .iter()
        .map(|city| city.lat.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let lon = cities
        .iter()
        .map(|city| city.lon.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let url = format!(
        "{endpoint}?latitude={lat}&longitude={lon}&current=temperature_2m,relative_humidity_2m,apparent_temperature,weather_code,wind_speed_10m,wind_direction_10m&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,wind_speed_10m_max&hourly=temperature_2m,precipitation_probability,precipitation,wind_speed_10m,wind_gusts_10m,uv_index,cloud_cover,cloud_cover_low,cloud_cover_mid,cloud_cover_high,visibility,relative_humidity_2m,dew_point_2m,surface_pressure&forecast_hours=48&forecast_days=7&wind_speed_unit=ms&timezone=auto"
    );
    let (raw, _, _) = get(agent, &url, 128 * 1024)?;
    parse_batch(&raw, cities).map(acquired)
}

fn parse_batch(raw: &str, cities: &[City]) -> Result<Snapshot, FeedError> {
    let json: Value = serde_json::from_str(raw)
        .map_err(|_| FeedError::new("Invalid Open-Meteo forecast response"))?;
    let rows = forecast_rows(json, cities.len())?;
    let indexed = indexed_locations(rows, cities.len(), location_index)?;
    let mut snap = snapshot("weather", "Open-Meteo", 0);
    add_forecast_cities(&mut snap, cities, indexed);
    if snap.weather.is_empty() {
        return Err(FeedError::new(
            "No requested city had a usable weather forecast",
        ));
    }
    Ok(snap)
}

fn forecast_rows(json: Value, city_count: usize) -> Result<Vec<Value>, FeedError> {
    match json {
        Value::Array(rows) => Ok(rows),
        Value::Object(_) if city_count == 1 => Ok(vec![json]),
        _ => Err(FeedError::new("Open-Meteo did not return a forecast batch")),
    }
}

fn location_index(row: &Value) -> Option<usize> {
    let fields = row.as_object()?;
    match fields.get("location_id") {
        None => Some(0),
        Some(id) => usize::try_from(id.as_u64()?).ok(),
    }
}

fn add_forecast_cities(snap: &mut Snapshot, cities: &[City], indexed: Vec<Option<Value>>) {
    for (city, row) in cities.iter().zip(indexed) {
        add_forecast_city(snap, city, row);
    }
}

fn add_forecast_city(snap: &mut Snapshot, city: &City, row: Option<Value>) {
    let Some(row) = row else {
        return;
    };
    if let Ok((weather, observed)) = parse(&row, &city.name) {
        add_city(snap, city, weather, observed);
    }
}

fn add_city(snap: &mut Snapshot, city: &City, weather: CityWeather, observed: u64) {
    snap.observed = snap.observed.max(observed);
    snap.lines
        .push(format!("{}  {:.1}°C", weather.city, weather.temperature));
    snap.points.push(Point {
        lat: city.lat,
        lon: city.lon,
        label: weather.city.clone(),
        value: weather.temperature,
        ..Point::default()
    });
    snap.values.push(weather.temperature);
    snap.weather.push(weather);
}

fn parse(json: &Value, name: &str) -> Result<(CityWeather, u64), FeedError> {
    let c = &json["current"];
    let local_time = c["time"].as_str().unwrap_or("");
    let offset = json["utc_offset_seconds"].as_i64().unwrap_or(0);
    let observed = sgp4::chrono::NaiveDateTime::parse_from_str(local_time, "%Y-%m-%dT%H:%M")
        .map(|dt| dt.and_utc().timestamp().saturating_sub(offset).max(0) as u64)
        .unwrap_or(0);
    let weather = CityWeather {
        city: sanitize(name),
        temperature: c["temperature_2m"]
            .as_f64()
            .ok_or_else(|| FeedError::new("weather missing temperature"))?,
        code: c["weather_code"].as_u64(),
        feels: c["apparent_temperature"].as_f64(),
        humidity: c["relative_humidity_2m"].as_f64(),
        wind_ms: c["wind_speed_10m"].as_f64(),
        wind_deg: c["wind_direction_10m"].as_f64(),
        local_time: sanitize(local_time),
        days: forecast(&json["daily"]),
        hours: hourly(&json["hourly"]),
    };
    Ok((weather, observed))
}

// Preserve indices even for missing fields, so a hole never shifts a
// later forecast onto an earlier hour. Local labels come from the provider.
fn hourly(data: &Value) -> Vec<ForecastHour> {
    let Some(times) = data["time"].as_array() else {
        return vec![];
    };
    times
        .iter()
        .take(48)
        .enumerate()
        .map(|(i, stamp)| {
            let Some(time) = stamp.as_str().filter(|s| {
                sgp4::chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").is_ok()
            }) else {
                return ForecastHour::default();
            };
            let read = |key: &str| data[key][i].as_f64();
            let positive = |key: &str| read(key).filter(|&v| v >= 0.);
            let percent = |key: &str| positive(key).filter(|&v| v <= 100.);
            ForecastHour {
                local_time: time.to_owned(),
                temperature: read("temperature_2m"),
                rain_pct: percent("precipitation_probability"),
                precipitation_mm: positive("precipitation"),
                wind_ms: positive("wind_speed_10m"),
                gust_ms: positive("wind_gusts_10m"),
                uv: positive("uv_index"),
                sky: crate::model::SkyHour {
                    clouds: ["cloud_cover_low", "cloud_cover_mid", "cloud_cover_high"].map(percent),
                    cover: percent("cloud_cover"),
                    visibility_km: positive("visibility").map(|v| v / 1000.),
                    humidity: percent("relative_humidity_2m"),
                    dew_c: read("dew_point_2m"),
                    pressure: positive("surface_pressure").filter(|&v| v > 0.),
                },
            }
        })
        .collect()
}

fn forecast(d: &Value) -> Vec<ForecastDay> {
    let Some(dates) = d["time"].as_array() else {
        return Vec::new();
    };
    dates
        .iter()
        .enumerate()
        .take(7)
        .filter_map(|(i, date)| {
            Some(ForecastDay {
                date: sanitize(date.as_str()?),
                code: d["weather_code"][i].as_u64(),
                high: d["temperature_2m_max"][i].as_f64(),
                low: d["temperature_2m_min"][i].as_f64(),
                rain_pct: d["precipitation_probability_max"][i].as_f64(),
                wind_ms: d["wind_speed_10m_max"][i].as_f64(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn city(name: &str, lat: f64) -> City {
        City {
            name: name.into(),
            lat,
            lon: 0.0,
        }
    }

    #[test]
    fn hours_retain_local_timestamp_and_missing_values_without_shifting() {
        let data = serde_json::json!({
            "time":["2026-10-01T23:00","bad","2026-10-02T01:00"],
            "temperature_2m":[-2.1,5.0,0.0],
            "wind_speed_10m":[0.0],
            "cloud_cover_low":[0,5,51],"cloud_cover_high":[102,0,40],"cloud_cover":[77,50,null],
            "visibility":[12600,2000,-1],"dew_point_2m":[-6.5],"surface_pressure":[970.0,0.0,0.0],
            "precipitation_probability":[100,1,103],"uv_index":[null,3.1,1.0]
        });
        let hours = hourly(&data);
        assert_eq!(hours.len(), 3);
        assert_eq!(hours[0].temperature, Some(-2.1));
        assert_eq!(hours[0].sky.clouds, [Some(0.), None, None]);
        assert_eq!(hours[0].sky.cover, Some(77.));
        assert_eq!(hours[0].sky.visibility_km, Some(12.6));
        assert_eq!(hours[0].sky.dew_c, Some(-6.5));
        assert_eq!(hours[1].sky.clouds, [None; 3]);
        assert_eq!(hours[2].sky.clouds, [Some(51.), None, Some(40.)]);
        assert_eq!(hours[2].sky.pressure, None);
        assert_eq!(hours[2].sky.visibility_km, None);
        assert_eq!(hours[0].rain_pct, Some(100.));
        assert!(hours[1].temperature.is_none());
        assert_eq!(hours[2].local_time, "2026-10-02T01:00");
        assert!(hours[2].wind_ms.is_none() && hours[2].rain_pct.is_none());
        assert_eq!(hours[2].temperature, Some(0.));
        assert!(hourly(&Value::Null).is_empty());
    }

    #[test]
    fn local_observation_and_partial_forecast() {
        let raw = r#"{"utc_offset_seconds":7200,"current":{"time":"1970-01-02T02:00","temperature_2m":12.5},"daily":{"time":["2026-10-01","2026-10-02"],"weather_code":[61,null],"temperature_2m_max":[17],"precipitation_probability_max":[80]}}"#;
        let snap = parse_batch(raw, &[city("Oslo", 1.0)]).unwrap();
        let weather = &snap.weather[0];
        assert_eq!(snap.observed, 86400);
        assert_eq!(weather.days.len(), 2);
        assert_eq!(weather.days[0].rain_pct, Some(80.0));
        assert!(weather.days[1].high.is_none() && weather.wind_ms.is_none());
        assert!(parse_batch("{}", &[city("Oslo", 1.0)]).is_err());
    }

    #[test]
    fn batch_orders_valid_cities_and_uses_each_locations_utc_offset() {
        let cities = [city("West", 1.0), city("Missing", 2.0), city("East", 3.0)];
        let raw = r#"[
          {"location_id":2,"utc_offset_seconds":32400,"current":{"time":"1970-01-02T09:00","temperature_2m":27}},
          {"utc_offset_seconds":-28800,"current":{"time":"1970-01-01T16:00","temperature_2m":13}},
          {"location_id":1,"current":{"temperature_2m":null}}
        ]"#;
        let snap = parse_batch(raw, &cities).unwrap();
        assert_eq!(snap.observed, 86400);
        assert_eq!(
            snap.weather
                .iter()
                .map(|w| w.city.as_str())
                .collect::<Vec<_>>(),
            ["West", "East"]
        );
        assert_eq!(snap.weather[0].local_time, "1970-01-01T16:00");
        assert_eq!(snap.weather[1].local_time, "1970-01-02T09:00");
        assert_eq!(snap.points[1].lat, 3.0);
    }

    #[test]
    fn http_weather_sends_one_request_for_the_batch_and_never_fans_out() {
        use crate::providers::tests::accept_deadline;
        use std::{
            io::{BufRead, BufReader, Write},
            net::TcpListener,
            thread,
            time::Duration,
        };
        let config = Config {
            cities: vec![city("West", 1.0), city("Mid", 2.0), city("East", 3.0)],
            ..Config::default()
        };
        for (status, raw) in [
            (
                "200 OK",
                r#"[{"current":{"temperature_2m":12}},{"location_id":1,"current":{"temperature_2m":9}},{"location_id":2,"current":{"temperature_2m":22}}]"#,
            ),
            ("429 Too Many Requests\r\nRetry-After: 75", ""),
        ] {
            let server = TcpListener::bind("127.0.0.1:0").unwrap();
            let watch = server.try_clone().unwrap();
            let endpoint = format!("http://{}/forecast", server.local_addr().unwrap());
            let thread = thread::spawn(move || {
                let mut stream = accept_deadline(server).expect("batch request");
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                for q in [
                    "latitude=1,2,3",
                    "longitude=0,0,0",
                    "timezone=auto",
                    "forecast_days=7",
                    "forecast_hours=48",
                    "hourly=temperature_2m,precipitation_probability,precipitation,wind_speed_10m,wind_gusts_10m,uv_index,cloud_cover,cloud_cover_low,cloud_cover_mid,cloud_cover_high,visibility,relative_humidity_2m,dew_point_2m,surface_pressure",
                    "wind_speed_unit=ms",
                ] {
                    assert!(line.contains(q), "{line}");
                }
                while !line.trim_end().is_empty() {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                }
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{raw}",
                    raw.len()
                )
                .unwrap();
            });
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(1)))
                .build()
                .into();
            let result = fetch_from(&agent, &endpoint, &config);
            thread.join().unwrap();
            watch.set_nonblocking(true).unwrap();
            assert!(
                matches!(watch.accept(),Err(err) if err.kind() == std::io::ErrorKind::WouldBlock)
            );
            if status == "200 OK" {
                let weather = result.unwrap().snapshot.weather;
                assert_eq!(
                    weather.iter().map(|w| w.temperature).collect::<Vec<_>>(),
                    [12.0, 9.0, 22.0]
                );
            } else {
                assert_eq!(result.err().unwrap().retry_after, Some(75));
            }
        }
    }

    #[test]
    fn ambiguous_indexes_and_wholly_unavailable_batches_fail_closed() {
        let cities = [city("One", 1.0), city("Two", 2.0)];
        for bad in [
            r#"[{"location_id":1},{"location_id":1}]"#,
            r#"[{"location_id":5,"current":{"temperature_2m":22}}]"#,
            r#"[{},{"location_id":1,"error":true}]"#,
            r#"[{"location_id":null,"current":{"temperature_2m":22}}]"#,
        ] {
            assert!(parse_batch(bad, &cities).is_err(), "{bad}");
        }
    }

    #[test]
    fn met_norway_commercial_forecast_parses_hourly_and_daily_series() {
        let raw = r#"{
            "properties": {
                "timeseries": [
                    {
                        "time": "2026-10-01T12:00:00Z",
                        "data": {
                            "instant": {
                                "details": {
                                    "air_temperature": 16.4,
                                    "relative_humidity": 61.0,
                                    "wind_speed": 4.8,
                                    "wind_from_direction": 240.0,
                                    "cloud_area_fraction": 45.0,
                                    "air_pressure_at_sea_level": 1014.2
                                }
                            },
                            "next_1_hours": {
                                "summary": {"symbol_code": "partlycloudy_day"},
                                "details": {"precipitation_amount": 0.2, "probability_of_precipitation": 25.0}
                            }
                        }
                    },
                    {
                        "time": "2026-10-01T18:00:00Z",
                        "data": {
                            "instant": {"details": {"air_temperature": 12.1, "wind_speed": 6.2}},
                            "next_6_hours": {
                                "summary": {"symbol_code": "rain"},
                                "details": {"precipitation_amount": 3.1}
                            }
                        }
                    },
                    {
                        "time": "2026-10-02T12:00:00Z",
                        "data": {
                            "instant": {"details": {"air_temperature": 19.0, "wind_speed": 3.0}},
                            "next_1_hours": {"summary": {"symbol_code": "clearsky_day"}}
                        }
                    }
                ]
            }
        }"#;
        let (weather, observed) = parse_met_no(raw, "Oslo").expect("MET Norway parse");
        assert_eq!(weather.city, "Oslo");
        assert_eq!(weather.temperature, 16.4);
        assert_eq!(weather.code, Some(2));
        assert!(observed > 1_700_000_000);
        assert_eq!(weather.hours.len(), 3);
        assert_eq!(weather.days.len(), 2);
        assert_eq!(weather.days[0].high, Some(16.4));
        assert_eq!(weather.days[0].low, Some(12.1));
        assert_eq!(weather.days[1].code, Some(0));
    }
}
