//! El catálogo de la National Gallery of Art y lo que hace falta para llevar un cuadro a la tele.
use crate::obras::{self, Obra};
use image::{imageops::FilterType, DynamicImage, RgbImage};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Datos CC0 del museo; lo arma arte/armar-catalogo.py
const CATALOGO: &str = include_str!("../arte/catalogo.tsv");

pub const TEMAS: [&str; 10] = [
    "Paisajes",
    "Mar",
    "Montañas",
    "Ríos y lagos",
    "Bosques",
    "Ciudades",
    "Flores y frutas",
    "Noche y atardecer",
    "Invierno",
    "Animales",
];

/// Sin buscar nada, primero estos
const PRIMERO: [&str; 16] = [
    "Claude Monet",
    "Vincent van Gogh",
    "Joseph Mallord William Turner",
    "Winslow Homer",
    "Paul Cezanne",
    "Thomas Cole",
    "Auguste Renoir",
    "Camille Pissarro",
    "Albert Bierstadt",
    "Alfred Sisley",
    "Frederic Edwin Church",
    "Henri Rousseau",
    "Paul Gauguin",
    "Georges Seurat",
    "Jean-Baptiste-Camille Corot",
    "John Constable",
];

#[derive(Clone)]
pub struct Pieza {
    pub id: &'static str,
    pub titulo: &'static str,
    pub autor: &'static str,
    pub fecha: &'static str,
    ancho: u32,
    temas: &'static str,
    /// Título y autor, listos para buscar
    llano: String,
}

impl Pieza {
    pub fn quien(&self) -> String {
        if self.fecha.is_empty() {
            self.autor.into()
        } else {
            format!("{}, {}", self.autor, self.fecha)
        }
    }
}

/// Minúsculas y sin acentos, para que "cezanne" encuentre a Cézanne
fn llano(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

pub fn catalogo() -> Vec<Pieza> {
    let mut r: Vec<Pieza> = CATALOGO
        .lines()
        .filter_map(|l| {
            let mut c = l.split('\t');
            let (id, titulo, autor, fecha) = (c.next()?, c.next()?, c.next()?, c.next()?);
            let ancho = c.next()?.parse().ok()?;
            Some(Pieza {
                id,
                titulo,
                autor,
                fecha,
                ancho,
                temas: c.nth(1)?,
                llano: llano(&format!("{titulo} {autor}")),
            })
        })
        .collect();
    r.sort_by_key(|p| {
        let i = PRIMERO.iter().position(|a| *a == p.autor);
        i.unwrap_or(PRIMERO.len())
    });
    r
}

/// Todas las palabras tienen que estar, en el título o en el autor
pub fn buscar(todas: &[Pieza], que: &str, tema: i32) -> Vec<Pieza> {
    let que = llano(que);
    let palabras: Vec<&str> = que.split_whitespace().collect();
    let tema = tema.to_string();
    todas
        .iter()
        .filter(|p| tema == "-1" || p.temas.split(',').any(|t| t == tema))
        .filter(|p| palabras.iter().all(|x| p.llano.contains(x)))
        .cloned()
        .collect()
}

/// Con el curl que trae Windows. Lo que ya está bajado no se vuelve a pedir.
fn bajar(que: &[(String, PathBuf)]) {
    use std::os::windows::process::CommandExt;
    let faltan: Vec<_> = que.iter().filter(|x| !x.1.exists()).collect();
    if faltan.is_empty() {
        return;
    }
    let mut c = Command::new("curl.exe");
    c.args(["-sfL", "--parallel", "--parallel-max", "6", "-m", "40"]);
    c.args(["--connect-timeout", "8", "--remove-on-error"]);
    for (de, a) in faltan {
        if let Some(d) = a.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        c.arg("-o").arg(a).arg(de);
    }
    let _ = c.creation_flags(0x0800_0000).status();
}

/// Los cuadros grandes de la vez anterior pesan y no hacen falta: los elegidos ya están en su carpeta
pub fn limpiar(cache: &Path) {
    for f in std::fs::read_dir(cache).into_iter().flatten().flatten() {
        if f.file_name().to_string_lossy().ends_with("-g.jpg") {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

fn abrir(p: &Path) -> Option<RgbImage> {
    let i = image::load_from_memory(&std::fs::read(p).ok()?).ok();
    if i.is_none() {
        // A medio bajar: que la próxima vez se pida de nuevo
        let _ = std::fs::remove_file(p);
    }
    i.map(DynamicImage::into_rgb8)
}

fn direccion(id: &str, medida: &str) -> String {
    format!("https://api.nga.gov/iiif/{id}/full/{medida}/0/default.jpg")
}

pub fn muestras(cuales: &[Pieza], cache: &Path) -> Vec<Option<RgbImage>> {
    let que: Vec<_> = cuales
        .iter()
        .map(|p| {
            (
                direccion(p.id, "!480,480"),
                cache.join(format!("{}.jpg", p.id)),
            )
        })
        .collect();
    bajar(&que);
    que.iter()
        .map(|x| Some(recortar(&abrir(&x.1)?, 0.5, 300, 169)))
        .collect()
}

pub fn grande(p: &Pieza, cache: &Path) -> Option<RgbImage> {
    let a = cache.join(format!("{}-g.jpg", p.id));
    let medida = format!("{},", p.ancho.min(1920));
    bajar(&[(direccion(p.id, &medida), a.clone())]);
    abrir(&a)
}

/// Llena la medida sin deformar. Lo que sobra se corta según `lugar`: 0 deja el principio, 1 el final.
pub fn recortar(i: &RgbImage, lugar: f32, an: u32, al: u32) -> RgbImage {
    let (w, h) = (i.width() as f32, i.height() as f32);
    let e = (w / an as f32).min(h / al as f32);
    let (cw, ch) = ((an as f32 * e).min(w), (al as f32 * e).min(h));
    let (x, y) = ((w - cw) * lugar, (h - ch) * lugar);
    let c = image::imageops::crop_imm(
        i,
        x as u32,
        y as u32,
        cw.max(1.0) as u32,
        ch.max(1.0) as u32,
    );
    image::imageops::resize(&c.to_image(), an, al, FilterType::Triangle)
}

/// Tono (0 a 6), saturación y luz
fn hsl([r, g, b]: [f32; 3]) -> (f32, f32, f32) {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) / 2.0, max - min);
    if d < 1e-4 {
        return (0.0, 0.0, l);
    }
    let t = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (t, d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-4), l)
}

fn rgb(t: f32, s: f32, l: f32) -> u32 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (t % 2.0 - 1.0).abs());
    let (r, g, b) = match t as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let u = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u32;
    u(r) << 16 | u(g) << 8 | u(b)
}

/// Los colores de los paneles salen del cuadro: el tono de lo oscuro para la superficie y el de lo más
/// vivo entre lo claro para el acento. La luz es fija, así el texto se lee con cualquiera.
pub fn colores(i: &RgbImage) -> [u32; 3] {
    const N: usize = 24;
    let chica = image::imageops::resize(i, 64, 36, FilterType::Triangle);
    let (mut oscuro, mut vivo) = ([(0.0f32, 0.0f32); N], [(0.0f32, 0.0f32); N]);
    for p in chica.pixels() {
        let (t, s, l) = hsl(p.0.map(|x| f32::from(x) / 255.0));
        let k = (t / 6.0 * N as f32) as usize % N;
        let pesa = |v: &mut [(f32, f32); N], w: f32| {
            v[k].0 += w;
            v[k].1 += w * s;
        };
        if l < 0.5 {
            pesa(&mut oscuro, s * l.max(0.05));
        }
        if (0.35..0.92).contains(&l) {
            pesa(&mut vivo, s * s * l);
        }
    }
    let gana = |v: &[(f32, f32); N]| -> (f32, f32) {
        let i = (0..N)
            .max_by(|a, b| v[*a].0.total_cmp(&v[*b].0))
            .unwrap_or(0);
        let (w, s) = v[i];
        // Casi sin color: un tono cálido, apenas
        if w < 1.0 {
            return (0.6, 0.12);
        }
        ((i as f32 + 0.5) / N as f32 * 6.0, s / w)
    };
    let (t, s) = gana(&oscuro);
    let s = s.clamp(0.1, 0.32);
    let (ta, sa) = gana(&vivo);
    [
        rgb(t, s, 0.09),
        rgb(t, s, 0.17),
        rgb(ta, sa.clamp(0.3, 0.72), 0.76),
    ]
}

fn guardar(i: &RgbImage, a: &Path, calidad: u8) -> Option<()> {
    let mut v = Vec::new();
    let mut e = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut v, calidad);
    e.encode_image(i).ok()?;
    std::fs::write(a, v).ok()
}

/// Deja el cuadro y su miniatura en la carpeta de obras, como los lee la tele
pub fn sumar(p: &Pieza, i: &RgbImage, lugar: f32, raiz: &Path) -> Option<Obra> {
    let d = raiz.join(obras::CARPETA);
    std::fs::create_dir_all(&d).ok()?;
    let g = recortar(i, lugar, 1280, 720);
    guardar(&g, &d.join(format!("{}.jpg", p.id)), 86)?;
    let m = image::imageops::resize(&g, 240, 135, FilterType::Triangle);
    guardar(&m, &d.join(format!("{}-m.jpg", p.id)), 82)?;
    Some(Obra {
        id: p.id.into(),
        titulo: p.titulo.into(),
        autor: p.quien(),
        colores: colores(&g),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_catalogo_se_lee_entero_y_se_busca_sin_acentos() {
        let t = catalogo();
        assert_eq!(t.len(), CATALOGO.lines().count());
        assert_eq!(t[0].autor, "Claude Monet");
        assert!(buscar(&t, "eugène boudin", -1).len() > 20);
        assert_eq!(
            buscar(&t, "Eugene BOUDIN", -1).len(),
            buscar(&t, "eugène boudin", -1).len()
        );
        assert!(buscar(&t, "", 8).len() < buscar(&t, "", 0).len());
        assert!(buscar(&t, "zzzz", -1).is_empty());
        // Cada id sirve como nombre de archivo en la tele
        let o = |p: &Pieza| Obra {
            id: p.id.into(),
            ..Default::default()
        };
        assert!(t
            .iter()
            .all(|p| obras::leer(&obras::a_texto(&[o(p)])).is_some()));
    }

    #[test]
    fn una_lista_rara_no_deja_la_tele_sin_cuadro_ni_sale_de_la_carpeta() {
        assert!(obras::leer("[]").is_none());
        assert!(obras::leer("[{\"id\":").is_none());
        let mala = Obra {
            id: "../otra".into(),
            ..Default::default()
        };
        assert!(obras::leer(&obras::a_texto(&[mala])).is_none());
        let f = obras::de_fabrica();
        assert_eq!(obras::leer(&obras::a_texto(&f)), Some(f));
    }

    #[test]
    fn el_texto_se_lee_sobre_los_colores_de_cualquier_cuadro() {
        let luz = |c: u32| {
            let l = |x: u32| {
                let v = (x & 255) as f32 / 255.0;
                if v <= 0.04 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * l(c >> 16) + 0.7152 * l(c >> 8) + 0.0722 * l(c)
        };
        for c in [
            [250, 20, 20],
            [20, 40, 250],
            [250, 240, 20],
            [128; 3],
            [0; 3],
            [255; 3],
        ] {
            let i = RgbImage::from_pixel(80, 60, image::Rgb(c));
            let [s, s2, a] = colores(&i);
            // Letra clara sobre la ficha, y letra oscura sobre el acento
            assert!((luz(0xf3efe6) + 0.05) / (luz(s2) + 0.05) > 7.0, "{c:?}");
            assert!((luz(a) + 0.05) / (luz(s) + 0.05) > 4.5, "{c:?}");
        }
    }
}
