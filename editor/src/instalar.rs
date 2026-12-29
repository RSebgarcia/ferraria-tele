//! Pone Ferraria en una tele, la deja como inicio y permite volver al de antes
use crate::{adb, al_lado, conectar};

const F: &str = "com.rsebgarcia.ferraria.tele";
const PROYECTIVY: &str = "com.spocky.projengmenu";
/// La app que viene con este editor. `armar-descarga.sh` mira que las dos sean la misma versión.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const ANTES: &str = "inicio-de-antes.json";

const MIRAR: &str = r#"echo "modelo=$(getprop ro.product.manufacturer) $(getprop ro.product.model)"
echo "android=$(getprop ro.build.version.release)"
echo "sdk=$(getprop ro.build.version.sdk)"
echo "abis=$(getprop ro.product.cpu.abilist)"
echo "serie=$(getprop ro.serialno)"
echo "tele=$(pm list features | grep -c android.software.leanback)"
echo "version=$(dumpsys package com.rsebgarcia.ferraria.tele | grep -m1 versionName)"
echo "inicio=$(cmd package resolve-activity --brief -a android.intent.action.MAIN -c android.intent.category.HOME | tail -n 1)"
echo "permisos=$(settings get secure enabled_accessibility_services)"
echo "suena=$(dumpsys media_session | grep -c 'state=PlaybackState {state=3')""#;

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Tele {
    pub modelo: String,
    pub android: String,
    sdk: u32,
    abis: String,
    serie: String,
    es_tele: bool,
    /// Vacía si Ferraria no está
    pub version: String,
    /// El componente que abre el botón de inicio
    inicio: String,
    permisos: Vec<String>,
    suena: bool,
}

impl Tele {
    fn leer(t: &str) -> Tele {
        let de = |k: &str| {
            t.lines()
                .find_map(|l| l.trim().strip_prefix(k)?.strip_prefix('='))
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let n = |k: &str| de(k).parse::<u32>().unwrap_or(0);
        Tele {
            modelo: de("modelo"),
            android: de("android"),
            sdk: n("sdk"),
            abis: de("abis"),
            serie: de("serie"),
            es_tele: n("tele") > 0,
            version: de("version").replace("versionName=", ""),
            inicio: de("inicio"),
            permisos: servicios(&de("permisos")),
            suena: n("suena") > 0,
        }
    }

    pub fn es_inicio(&self) -> bool {
        self.inicio.starts_with(&format!("{F}/"))
    }

    pub fn puede_apagar(&self) -> bool {
        self.permisos
            .iter()
            .any(|s| s.starts_with(&format!("{F}/")))
    }

    /// Lo que hay es igual o más nuevo que lo que trae el editor
    pub fn al_dia(&self) -> bool {
        !self.version.is_empty() && numeros(&self.version) >= numeros(VERSION)
    }

    /// Por qué no se puede instalar acá
    pub fn pero(&self) -> Option<&'static str> {
        if !self.es_tele {
            Some("Eso no parece una tele con Android. Revisá la dirección.")
        } else if self.sdk < 26 {
            Some("Esta tele tiene un Android anterior al 8, y Ferraria necesita ese o uno más nuevo.")
        } else if !self.abis.split(',').any(|a| a == "armeabi-v7a") {
            Some("El procesador de esta tele no puede usar Ferraria.")
        } else {
            None
        }
    }
}

fn numeros(v: &str) -> Vec<u32> {
    v.split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

fn servicios(t: &str) -> Vec<String> {
    t.split(':')
        .filter(|s| !s.is_empty() && *s != "null")
        .map(String::from)
        .collect()
}

pub fn mirar(direccion: &str) -> Result<Tele, String> {
    ver(&conectar(direccion)?)
}

fn ver(d: &str) -> Result<Tele, String> {
    Ok(Tele::leer(&adb(&["-s", d, "shell", MIRAR])?))
}

/// Instala o actualiza, y la abre
pub fn poner(direccion: &str) -> Result<Tele, String> {
    let d = conectar(direccion)?;
    let t = ver(&d)?;
    if let Some(p) = t.pero() {
        return Err(p.into());
    }
    libre(&t)?;
    let apk = al_lado("ferraria-tele.apk");
    if !apk.exists() {
        return Err(
            "Falta ferraria-tele.apk al lado del editor. Descomprimí la carpeta entera.".into(),
        );
    }
    adb(&["-s", &d, "install", "-r", &apk.to_string_lossy()]).map_err(|e| por_que(&e))?;
    abrir(&d)?;
    ver(&d)
}

/// No se le corta un video a nadie
fn libre(t: &Tele) -> Result<(), String> {
    if t.suena {
        return Err("En la tele hay algo reproduciéndose. Pausalo y probá de nuevo.".into());
    }
    Ok(())
}

fn abrir(d: &str) -> Result<(), String> {
    adb(&[
        "-s",
        d,
        "shell",
        "am",
        "start",
        "-W",
        "-n",
        &format!("{F}/.Pantalla"),
    ])
    .map(|_| ())
}

fn por_que(e: &str) -> String {
    const CASOS: [(&str, &str); 6] = [
        ("INSUFFICIENT_STORAGE", "No hay lugar en la tele. Desinstalá algo que no uses y probá de nuevo."),
        ("UPDATE_INCOMPATIBLE", "La tele tiene una Ferraria armada en otra PC. Desinstalala desde los ajustes de la tele y probá de nuevo."),
        ("VERSION_DOWNGRADE", "La tele tiene una Ferraria más nueva que la de este editor."),
        ("NO_MATCHING_ABIS", "El procesador de esta tele no puede usar Ferraria."),
        ("OLDER_SDK", "El Android de esta tele es anterior al que necesita Ferraria."),
        ("USER_RESTRICTED", "La tele no permitió instalar. Fijate si te está preguntando algo en la pantalla."),
    ];
    CASOS.iter().find(|(c, _)| e.contains(c)).map_or_else(
        || {
            let codigo = e.split(['[', ']']).nth(1).unwrap_or("sin motivo");
            format!("La tele no aceptó la instalación ({codigo}).")
        },
        |(_, t)| t.to_string(),
    )
}

/// Que el botón de inicio abra Ferraria
pub fn ser_inicio(direccion: &str) -> Result<Tele, String> {
    let d = conectar(direccion)?;
    let t = ver(&d)?;
    libre(&t)?;
    if !t.es_inicio() {
        anotar(&t);
    }
    // El servicio de Projectivy atrapa el botón de inicio. Los demás no se tocan.
    let quedan: Vec<_> = t
        .permisos
        .iter()
        .filter(|s| !es_de(s, PROYECTIVY))
        .cloned()
        .collect();
    if quedan != t.permisos {
        permisos(&d, &quedan)?;
    }
    elegir(&d, &t, &format!("{F}/.Pantalla"))?;
    // Algunas marcas dicen que sí y el botón sigue abriendo el de ellas: se lo toca y se mira
    adb(&["-s", &d, "shell", "input", "keyevent", "KEYCODE_HOME"])?;
    std::thread::sleep(std::time::Duration::from_secs(2));
    let foco = adb(&["-s", &d, "shell", "dumpsys window | grep mCurrentFocus"]).unwrap_or_default();
    let t = ver(&d)?;
    if t.es_inicio() && foco.contains(F) {
        Ok(t)
    } else {
        Err("Esta tele no deja cambiar el botón de inicio. Ferraria quedó instalada y se abre desde la lista de apps.".into())
    }
}

fn es_de(servicio: &str, paquete: &str) -> bool {
    servicio.split('/').next() == Some(paquete)
}

/// Deja el inicio que había antes de Ferraria
pub fn volver(direccion: &str) -> Result<Tele, String> {
    let d = conectar(direccion)?;
    let t = ver(&d)?;
    libre(&t)?;
    let hay = adb(&[
        "-s",
        &d,
        "shell",
        "cmd",
        "package",
        "query-activities",
        "--brief",
        "-a",
        "android.intent.action.MAIN",
        "-c",
        "android.intent.category.HOME",
    ])?;
    let otros = otros_inicios(&hay);
    let (antes, atrapa) = anotado(&t.serie);
    let c = otros
        .iter()
        .find(|c| **c == antes)
        .or(otros.first())
        .ok_or("No encontré otro inicio en esta tele. Mejor que Ferraria siga siendo el inicio.")?;
    if atrapa && es_de(c, PROYECTIVY) && !t.permisos.iter().any(|s| es_de(s, PROYECTIVY)) {
        let mut p = t.permisos.clone();
        p.insert(
            0,
            format!("{PROYECTIVY}/{PROYECTIVY}.services.ProjectivyAccessibilityService"),
        );
        permisos(&d, &p)?;
    }
    elegir(&d, &t, c)?;
    adb(&["-s", &d, "shell", "input", "keyevent", "KEYCODE_HOME"])?;
    let t = ver(&d)?;
    if t.es_inicio() {
        return Err("La tele no aceptó el cambio y el inicio sigue siendo Ferraria.".into());
    }
    Ok(t)
}

fn otros_inicios(t: &str) -> Vec<String> {
    t.lines()
        .map(str::trim)
        .filter(|l| {
            l.contains('/') && !l.contains(' ') && !es_de(l, F) && !l.ends_with("FallbackHome")
        })
        .map(String::from)
        .collect()
}

fn elegir(d: &str, t: &Tele, componente: &str) -> Result<(), String> {
    let paquete = componente.split('/').next().unwrap_or("");
    // Los papeles existen desde Android 10
    if t.sdk >= 29 {
        adb(&[
            "-s",
            d,
            "shell",
            "cmd",
            "role",
            "add-role-holder",
            "android.app.role.HOME",
            paquete,
        ])
        .map_err(|_| "La tele no dejó cambiar el inicio.")?;
    }
    adb(&[
        "-s",
        d,
        "shell",
        "cmd",
        "package",
        "set-home-activity",
        &entre_comillas(componente),
    ])
    .map_err(|_| "La tele no dejó cambiar el inicio.")?;
    Ok(())
}

fn permisos(d: &str, l: &[String]) -> Result<(), String> {
    // Vacío no se puede escribir: se borra
    let que = if l.is_empty() {
        "settings delete secure enabled_accessibility_services".into()
    } else {
        format!(
            "settings put secure enabled_accessibility_services {}",
            entre_comillas(&l.join(":"))
        )
    };
    adb(&["-s", d, "shell", &que]).map(|_| ())
}

/// Para la consola de la tele: los nombres pueden traer un $
fn entre_comillas(t: &str) -> String {
    format!("'{}'", t.replace('\'', ""))
}

/// Abre la página donde la persona da el permiso para apagar. Darlo es cosa suya.
pub fn abrir_permiso(direccion: &str) -> Result<Tele, String> {
    let d = conectar(direccion)?;
    libre(&ver(&d)?)?;
    adb(&[
        "-s",
        &d,
        "shell",
        "am",
        "start",
        "-a",
        "android.settings.ACCESSIBILITY_SETTINGS",
    ])?;
    ver(&d)
}

fn todo_lo_anotado() -> serde_json::Map<String, serde_json::Value> {
    std::fs::read_to_string(al_lado(ANTES))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Qué inicio tenía cada tele, y si Projectivy atrapaba el botón
fn anotar(t: &Tele) {
    let mut m = todo_lo_anotado();
    let atrapa = t.permisos.iter().any(|s| es_de(s, PROYECTIVY));
    m.insert(
        t.serie.clone(),
        serde_json::json!({ "inicio": t.inicio, "atrapa": atrapa }),
    );
    let _ = std::fs::write(al_lado(ANTES), serde_json::Value::Object(m).to_string());
}

fn anotado(serie: &str) -> (String, bool) {
    let m = todo_lo_anotado();
    let x = m.get(serie);
    (
        x.and_then(|x| x["inicio"].as_str()).unwrap_or("").into(),
        x.and_then(|x| x["atrapa"].as_bool()).unwrap_or(false),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TCL: &str = "modelo=TCL Smart TV\r\nandroid=11\nsdk=30\nabis=armeabi-v7a,armeabi\nserie=X\ntele=2\nversion=    versionName=0.0.7\ninicio=com.spocky.projengmenu/.ui.home.MainActivity\npermisos=com.spocky.projengmenu/com.spocky.projengmenu.services.ProjectivyAccessibilityService:com.rsebgarcia.ferraria.tele/com.rsebgarcia.ferraria.tele.Apagador\nsuena=0\n";

    #[test]
    fn entiende_la_tele() {
        let t = Tele::leer(TCL);
        assert_eq!(
            (t.modelo.as_str(), t.version.as_str()),
            ("TCL Smart TV", "0.0.7")
        );
        assert!(t.pero().is_none() && !t.es_inicio() && t.puede_apagar() && !t.suena);
        assert_eq!(t.permisos.len(), 2);
    }

    #[test]
    fn dice_que_no_a_tiempo() {
        assert!(Tele::leer(&TCL.replace("tele=2", "tele=0"))
            .pero()
            .is_some());
        assert!(Tele::leer(&TCL.replace("sdk=30", "sdk=25"))
            .pero()
            .is_some());
        assert!(Tele::leer(&TCL.replace("armeabi-v7a,armeabi", "arm64-v8a"))
            .pero()
            .is_some());
        assert!(Tele::leer("").pero().is_some());
        assert!(Tele::leer("permisos=null").permisos.is_empty());
    }

    #[test]
    fn compara_versiones() {
        let con = |v: &str| {
            Tele {
                version: v.into(),
                ..Default::default()
            }
            .al_dia()
        };
        assert!(!con("") && !con("0.0.2") && con(VERSION) && con("10.0.0"));
    }

    #[test]
    fn encuentra_el_otro_inicio() {
        let t = "3 activities found:\n  Activity #0:\n    priority=0 match=0x1\n    com.rsebgarcia.ferraria.tele/.Pantalla\n    com.spocky.projengmenu/.ui.home.MainActivity\n    com.android.tv.settings/.system.FallbackHome\n";
        assert_eq!(
            otros_inicios(t),
            ["com.spocky.projengmenu/.ui.home.MainActivity"]
        );
    }

    #[test]
    fn explica_por_que_no_se_instalo() {
        assert!(por_que("Failure [INSTALL_FAILED_INSUFFICIENT_STORAGE]").contains("lugar"));
        assert!(por_que("Failure [INSTALL_FAILED_OTRA: algo]").contains("INSTALL_FAILED_OTRA"));
    }

    /// Con una tele de verdad que ya tiene Ferraria de inicio:
    /// TELE=192.168.0.10 cargo test -p ferraria-tele-editor -- --ignored
    #[test]
    #[ignore]
    fn ida_y_vuelta_en_la_tele() {
        let d = std::env::var("TELE").unwrap();
        let t = mirar(&d).unwrap();
        assert!(t.es_inicio());
        let v = volver(&d).unwrap();
        println!("volvió a {} con {:?}", v.inicio, v.permisos);
        let f = ser_inicio(&d).unwrap();
        println!("quedó {} con {:?}", f.inicio, f.permisos);
        assert!(f.es_inicio() && f.permisos == t.permisos);
        assert_eq!(anotado(&t.serie).0, v.inicio);
    }
}
