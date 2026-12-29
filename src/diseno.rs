//! La disposición de la pantalla: lo que cambia el editor de la PC. Lo leen los dos, la tele y el editor.
use crate::Diseno;
use serde_json::{json, Value};
use slint::{Model, ModelRc, VecModel};

/// Cuántas opciones hay para el menú de arriba (`panel`, en app.slint)
pub const OPCIONES: i32 = 8;

// Lo escribe sólo el editor
#[allow(dead_code)]
pub fn a_texto(d: &Diseno) -> String {
    // Sin esto un 1.1 se escribe 1.10000002384
    let n = |x: f32| (f64::from(x) * 1000.0).round() / 1000.0;
    let v = json!({
        "hora_x": n(d.hora_x), "hora_esc": n(d.hora_esc),
        "ver_fecha": d.ver_fecha, "ver_clima": d.ver_clima,
        "menu": d.menu.iter().collect::<Vec<i32>>(), "menu_esc": n(d.menu_esc),
        "apps_x": n(d.apps_x), "apps_esc": n(d.apps_esc),
        "apps_cols": d.apps_cols, "apps_filas": d.apps_filas,
        "opaco": n(d.opaco),
        "reposo_min": d.reposo_min, "reposo_zoom": d.reposo_zoom, "reposo_fecha": d.reposo_fecha,
        "obra_lugar": d.obra_lugar, "obra_esc": n(d.obra_esc),
        "reloj_lugar": d.reloj_lugar, "reloj_esc": n(d.reloj_esc),
    });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

/// Lo que falte o no se entienda queda como en `base`, y nada puede dejar la pantalla inservible
pub fn de_texto(t: &str, base: Diseno) -> Option<Diseno> {
    let v: Value = serde_json::from_str(t).ok()?;
    v.as_object()?;
    let num = |q: &str, si_no: f32, de: f32, a: f32| {
        v[q].as_f64().map_or(si_no, |x| (x as f32).clamp(de, a))
    };
    let ent = |q: &str, si_no: i32, de: i32, a: i32| {
        v[q].as_i64()
            .map_or(si_no, |x| x.clamp(de.into(), a.into()) as i32)
    };
    let si = |q: &str, si_no: bool| v[q].as_bool().unwrap_or(si_no);
    let mut menu: Vec<i32> = Vec::new();
    for x in v["menu"].as_array().into_iter().flatten() {
        let x = x.as_i64().unwrap_or(-1) as i32;
        if (0..OPCIONES).contains(&x) && !menu.contains(&x) {
            menu.push(x);
        }
    }
    let b = base;
    Some(Diseno {
        hora_x: num("hora_x", b.hora_x, 0.0, 1.0),
        hora_esc: num("hora_esc", b.hora_esc, 0.7, 1.8),
        ver_fecha: si("ver_fecha", b.ver_fecha),
        ver_clima: si("ver_clima", b.ver_clima),
        menu: if menu.is_empty() {
            b.menu
        } else {
            ModelRc::new(VecModel::from(menu))
        },
        menu_esc: num("menu_esc", b.menu_esc, 0.8, 1.14),
        apps_x: num("apps_x", b.apps_x, 0.0, 1.0),
        apps_esc: num("apps_esc", b.apps_esc, 0.7, 1.6),
        apps_cols: ent("apps_cols", b.apps_cols, 3, 8),
        apps_filas: ent("apps_filas", b.apps_filas, 1, 3),
        opaco: num("opaco", b.opaco, 0.4, 1.0),
        reposo_min: ent("reposo_min", b.reposo_min, 0, 120),
        reposo_zoom: si("reposo_zoom", b.reposo_zoom),
        reposo_fecha: si("reposo_fecha", b.reposo_fecha),
        obra_lugar: ent("obra_lugar", b.obra_lugar, -1, 5),
        obra_esc: num("obra_esc", b.obra_esc, 0.7, 1.8),
        reloj_lugar: ent("reloj_lugar", b.reloj_lugar, -1, 5),
        reloj_esc: num("reloj_esc", b.reloj_esc, 0.7, 2.4),
    })
}
