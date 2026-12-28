//! El clima, de Open-Meteo, como en Ferraria. La ciudad sale de la zona horaria de la tele: no se pide la ubicación.
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Clima {
    pub icono: &'static str,
    pub cielo: &'static str,
    pub grados: i32,
    /// Día de la semana (0 = domingo), icono y máxima, desde mañana
    pub dias: Vec<(usize, &'static str, i32)>,
}

/// "America/Argentina/Buenos_Aires" es Buenos%20Aires
pub fn ruta_ciudad(zona: &str) -> String {
    let ciudad = zona.rsplit('/').next().unwrap_or(zona).replace('_', "%20");
    format!("https://geocoding-api.open-meteo.com/v1/search?name={ciudad}&count=1")
}

pub fn lugar(json: &str) -> Option<(f64, f64)> {
    let v: Value = serde_json::from_str(json).ok()?;
    let c = v["results"].get(0)?;
    Some((c["latitude"].as_f64()?, c["longitude"].as_f64()?))
}

pub fn ruta_clima((la, lo): (f64, f64)) -> String {
    format!("https://api.open-meteo.com/v1/forecast?latitude={la:.1}&longitude={lo:.1}&current=temperature_2m,weather_code,is_day&daily=weather_code,temperature_2m_max&timezone=auto&forecast_days=5")
}

pub fn leer(json: &str, hoy: usize) -> Option<Clima> {
    let v: Value = serde_json::from_str(json).ok()?;
    let (c, d) = (&v["current"], &v["daily"]);
    let (cielo, icono) = describir(c["weather_code"].as_i64()?, c["is_day"].as_i64() != Some(0));
    let dias = (1..5).filter_map(|i| {
        let icono = describir(d["weather_code"][i].as_i64()?, true).1;
        Some((
            (hoy + i) % 7,
            icono,
            d["temperature_2m_max"][i].as_f64()?.round() as i32,
        ))
    });
    Some(Clima {
        icono,
        cielo,
        grados: c["temperature_2m"].as_f64()?.round() as i32,
        dias: dias.collect(),
    })
}

/// Los códigos de la OMM
fn describir(codigo: i64, de_dia: bool) -> (&'static str, &'static str) {
    let algo = if de_dia { "\u{f172}" } else { "\u{ea46}" };
    match codigo {
        0 => ("Despejado", if de_dia { "\u{e81a}" } else { "\u{e1f9}" }),
        1 => ("Casi despejado", algo),
        2 => ("Algo nublado", algo),
        3 => ("Nublado", "\u{e2bd}"),
        45 | 48 => ("Niebla", "\u{e818}"),
        51..=55 => ("Llovizna", "\u{f176}"),
        56 | 57 | 66 | 67 => ("Lluvia helada", "\u{f60b}"),
        61..=65 => ("Lluvia", "\u{f176}"),
        71..=77 | 85 | 86 => ("Nieve", "\u{e2cd}"),
        80..=82 => ("Chaparrones", "\u{f176}"),
        95..=99 => ("Tormenta", "\u{ebdb}"),
        _ => ("Nublado", "\u{e2bd}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arma_la_ciudad() {
        assert!(ruta_ciudad("America/Argentina/Buenos_Aires").contains("name=Buenos%20Aires&"));
        assert!(ruta_ciudad("UTC").contains("name=UTC&"));
        assert_eq!(
            lugar(r#"{"results":[{"latitude":-34.6,"longitude":-58.4}]}"#),
            Some((-34.6, -58.4))
        );
        assert_eq!(lugar("{}"), None);
    }

    #[test]
    fn lee_el_pronostico() {
        let j = r#"{"current":{"temperature_2m":27.4,"weather_code":0,"is_day":0},"daily":{"weather_code":[3,3,95,0,0],"temperature_2m_max":[28.1,31.5,27.8,24.9,28.2]}}"#;
        let c = leer(j, 6).unwrap();
        assert_eq!((c.cielo, c.icono, c.grados), ("Despejado", "\u{e1f9}", 27));
        assert_eq!(c.dias[0], (0, "\u{e2bd}", 32));
        assert_eq!(c.dias[1].1, "\u{ebdb}");
        assert_eq!(leer("{}", 0), None);
    }
}
