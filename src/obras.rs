//! Las obras: las que vienen con la app y las que se suman desde el editor de la PC. Lo usan los dos.
use serde_json::{json, Value};
use std::borrow::Cow;
use std::path::Path;

/// Las que se suman van en esta carpeta: `<id>.jpg` y su miniatura, `<id>-m.jpg`
pub const CARPETA: &str = "obras";
pub const LISTA: &str = "obras.json";
/// Las miniaturas se cargan todas juntas, y la tele tiene poca memoria
pub const TOPE: usize = 40;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Obra {
    pub id: String,
    pub titulo: String,
    pub autor: String,
    /// Superficie, ficha y acento
    pub colores: [u32; 3],
}

type Fija = (
    &'static str,
    &'static [u8],
    &'static [u8],
    &'static str,
    &'static str,
    [u32; 3],
);

// Del Museo Metropolitano, dominio público. Los colores salen de cada cuadro.
#[rustfmt::skip]
const DE_FABRICA: [Fija; 7] = [
    ("10154", include_bytes!("../arte/10154.jpg"), include_bytes!("../arte/10154-m.jpg"), "Las Montañas Rocosas, pico Lander", "Albert Bierstadt, 1863", [0x141b1a, 0x26332f, 0xf0c98b]),
    ("435809", include_bytes!("../arte/435809.jpg"), include_bytes!("../arte/435809-m.jpg"), "La cosecha", "Pieter Bruegel el Viejo, 1565", [0x1d160d, 0x352a1a, 0xf2bf62]),
    ("45434", include_bytes!("../arte/45434.jpg"), include_bytes!("../arte/45434-m.jpg"), "La gran ola de Kanagawa", "Katsushika Hokusai, hacia 1830", [0x10203a, 0x1f3557, 0xf1dcb8]),
    ("10497", include_bytes!("../arte/10497.jpg"), include_bytes!("../arte/10497-m.jpg"), "El recodo del río", "Thomas Cole, 1836", [0x1b1a19, 0x322f2b, 0xdfc39a]),
    ("436535", include_bytes!("../arte/436535.jpg"), include_bytes!("../arte/436535-m.jpg"), "Campo de trigo con cipreses", "Vincent van Gogh, 1889", [0x10201d, 0x1f3933, 0xa5dcc4]),
    ("437853", include_bytes!("../arte/437853.jpg"), include_bytes!("../arte/437853-m.jpg"), "Venecia, desde la Madonna della Salute", "J. M. W. Turner, hacia 1835", [0x15212b, 0x273946, 0xb4d6ea]),
    ("10481", include_bytes!("../arte/10481.jpg"), include_bytes!("../arte/10481-m.jpg"), "El corazón de los Andes", "Frederic Edwin Church, 1859", [0x191a10, 0x30321f, 0xdcc87c]),
];

pub fn de_fabrica() -> Vec<Obra> {
    let una = |f: &Fija| Obra {
        id: f.0.into(),
        titulo: f.3.into(),
        autor: f.4.into(),
        colores: f.5,
    };
    DE_FABRICA.iter().map(una).collect()
}

impl Obra {
    /// El cuadro en 1280x720, o su miniatura
    pub fn jpg(&self, raiz: Option<&Path>, chica: bool) -> Option<Cow<'static, [u8]>> {
        if let Some(f) = DE_FABRICA.iter().find(|f| f.0 == self.id) {
            return Some(if chica { f.2 } else { f.1 }.into());
        }
        let nombre = format!("{}{}.jpg", self.id, if chica { "-m" } else { "" });
        Some(std::fs::read(raiz?.join(CARPETA).join(nombre)).ok()?.into())
    }

    #[allow(dead_code)] // La tele no lo pregunta
    pub fn viene_con_la_app(&self) -> bool {
        DE_FABRICA.iter().any(|f| f.0 == self.id)
    }
}

/// None si no se entiende o no queda ninguna: siempre tiene que haber un cuadro
pub fn leer(t: &str) -> Option<Vec<Obra>> {
    let v: Value = serde_json::from_str(t).ok()?;
    let mut r: Vec<Obra> = Vec::new();
    for x in v.as_array()? {
        let texto = |q: &str| x[q].as_str().map(String::from);
        let color = |i: usize| Some(x["colores"][i].as_u64()? as u32 & 0xff_ffff);
        let una = || {
            Some(Obra {
                id: texto("id")?,
                titulo: texto("titulo")?,
                autor: texto("autor")?,
                colores: [color(0)?, color(1)?, color(2)?],
            })
        };
        // El id es un nombre de archivo: nada que salga de la carpeta
        let sirve = |o: &Obra| {
            !o.id.is_empty() && o.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        };
        if let Some(o) = una().filter(sirve) {
            if r.len() < TOPE && !r.iter().any(|y| y.id == o.id) {
                r.push(o);
            }
        }
    }
    (!r.is_empty()).then_some(r)
}

#[allow(dead_code)] // Lo escribe sólo el editor
pub fn a_texto(obras: &[Obra]) -> String {
    let una = |o: &Obra| json!({ "id": o.id, "titulo": o.titulo, "autor": o.autor, "colores": o.colores });
    serde_json::to_string_pretty(&obras.iter().map(una).collect::<Vec<_>>()).unwrap_or_default()
}
