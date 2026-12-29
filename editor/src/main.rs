//! Editor, para la PC, de la pantalla de Ferraria para la tele. Le habla a la tele por ADB.
#![windows_subsystem = "windows"]

#[path = "../../src/apps.rs"]
mod apps;
#[path = "../../src/diseno.rs"]
mod diseno;
mod instalar;
mod museo;
#[path = "../../src/obras.rs"]
mod obras;

slint::include_modules!();

use museo::Pieza;
use obras::Obra;
use slint::{ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, VecModel, Weak};
use std::cell::{Cell, RefCell};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

const NO_ESTA: &str =
    "La tele no responde. Fijate que esté prendida y que la dirección sea la suya.";
const PERMISO: &str =
    "La tele pregunta si dejás que esta PC la maneje. Marcá la opción de permitir siempre, aceptá con el control y probá de nuevo.";
const LEJOS: &str = "/sdcard/Android/data/com.rsebgarcia.ferraria.tele/files";

/// Todo lo del editor queda al lado del programa
fn al_lado(que: &str) -> PathBuf {
    let mut p = std::env::current_exe().unwrap_or_default();
    p.set_file_name(que);
    p
}

/// Donde el editor guarda las obras
fn raiz() -> PathBuf {
    al_lado("")
}

fn adb(que: &[&str]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let propio = al_lado("adb.exe");
    let mut c = Command::new(if propio.exists() {
        propio
    } else {
        "adb".into()
    });
    // Sin la ventana negra
    let s = c
        .args(que)
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|_| {
            "Falta adb.exe al lado del editor. Descomprimí la carpeta entera.".to_string()
        })?;
    if s.status.success() {
        Ok(String::from_utf8_lossy(&s.stdout).into())
    } else {
        Err(String::from_utf8_lossy(&s.stderr).trim().to_string())
    }
}

/// La dirección completa, con la tele ya conectada
fn conectar(direccion: &str) -> Result<String, String> {
    let d = direccion.trim();
    let d = if d.contains(':') {
        d.to_string()
    } else {
        format!("{d}:5555")
    };
    let Ok(lugar) = d.parse::<SocketAddr>() else {
        return Err("Esa dirección no parece de una tele. Es como 192.168.0.10.".into());
    };
    // ADB espera casi un minuto a una tele apagada: antes se prueba si hay alguien
    TcpStream::connect_timeout(&lugar, Duration::from_secs(3)).map_err(|_| NO_ESTA)?;
    // Una conexión vieja puede figurar bien y estar cortada: se prueba dos veces
    for vez in 0..2 {
        let r = adb(&["connect", &d])?;
        match adb(&["-s", &d, "shell", "true"]) {
            Ok(_) => return Ok(d),
            // Falta que la persona acepte en la tele. Reconectar haría la pregunta otra vez.
            Err(e) if e.contains("unauthorized") || r.contains("authenticate") => {
                return Err(PERMISO.into())
            }
            Err(_) if vez == 0 => drop(adb(&["disconnect", &d])),
            Err(_) => {}
        }
    }
    Err(NO_ESTA.into())
}

/// Los archivos de las obras que se sumaron y, al final, la lista. Las que ya no van se borran de la tele.
fn mandar_obras(d: &str, lista: &[Obra], raiz: &Path) -> Result<(), String> {
    let mal =
        |_| "No se pudieron copiar las obras. Puede que no haya lugar en la tele.".to_string();
    let carpeta = format!("{LEJOS}/{}", obras::CARPETA);
    adb(&["-s", d, "shell", "mkdir", "-p", &carpeta]).map_err(mal)?;
    let hay = adb(&["-s", d, "shell", "ls", &carpeta]).map_err(mal)?;
    let hay: Vec<&str> = hay.split_whitespace().collect();
    let mut van = Vec::new();
    for o in lista.iter().filter(|o| !o.viene_con_la_app()) {
        // La miniatura primero: si se corta, el cuadro falta y se vuelve a mandar
        for n in [format!("{}-m.jpg", o.id), format!("{}.jpg", o.id)] {
            if !hay.contains(&n.as_str()) {
                let de = raiz.join(obras::CARPETA).join(&n);
                adb(&[
                    "-s",
                    d,
                    "push",
                    &de.to_string_lossy(),
                    &format!("{carpeta}/{n}"),
                ])
                .map_err(mal)?;
            }
            van.push(n);
        }
    }
    let aca = raiz.join(obras::LISTA);
    let alla = format!("{LEJOS}/{}", obras::LISTA);
    adb(&["-s", d, "push", &aca.to_string_lossy(), &alla]).map_err(mal)?;
    for n in hay {
        let nuestro = n.ends_with(".jpg")
            && n.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
        if nuestro && !van.iter().any(|v| v == n) {
            let _ = adb(&["-s", d, "shell", "rm", "-f", &format!("{carpeta}/{n}")]);
        }
    }
    Ok(())
}

/// Si acá no están las obras que tiene la tele, se traen de ahí
fn traer_obras(d: &str, raiz: &Path) -> Option<Vec<Obra>> {
    let lista = obras::leer(&leer(d, obras::LISTA)?)?;
    let c = raiz.join(obras::CARPETA);
    let _ = std::fs::create_dir_all(&c);
    for o in lista.iter().filter(|o| !o.viene_con_la_app()) {
        for n in [format!("{}-m.jpg", o.id), format!("{}.jpg", o.id)] {
            if !c.join(&n).exists() {
                let de = format!("{LEJOS}/{}/{n}", obras::CARPETA);
                adb(&["-s", d, "pull", &de, &c.join(&n).to_string_lossy()]).ok()?;
            }
        }
    }
    Some(lista)
}

fn leer(d: &str, que: &str) -> Option<String> {
    adb(&["-s", d, "exec-out", "cat", &format!("{LEJOS}/{que}")])
        .ok()
        .filter(|t| !t.is_empty())
}

fn mandar(direccion: &str, t: &str, lista: &[Obra]) -> Result<(), String> {
    let d = conectar(direccion)?;
    let aca = al_lado("diseno.json");
    std::fs::write(&aca, t).map_err(|e| e.to_string())?;
    adb(&[
        "-s",
        &d,
        "push",
        &aca.to_string_lossy(),
        &format!("{LEJOS}/diseno.json"),
    ])
    .map_err(|_| "No se pudo copiar a la tele. ¿Está instalada Ferraria?".to_string())?;
    mandar_obras(&d, lista, &raiz())
}

fn a_slint(i: &image::RgbImage) -> SharedPixelBuffer<Rgb8Pixel> {
    SharedPixelBuffer::clone_from_slice(i, i.width(), i.height())
}

fn imagen(jpg: Option<std::borrow::Cow<'static, [u8]>>) -> Image {
    let i = jpg.and_then(|j| image::load_from_memory(&j).ok());
    i.map_or(Image::default(), |i| {
        Image::from_rgb8(a_slint(&i.into_rgb8()))
    })
}

fn vestir(ui: &Editor, o: &Obra) {
    let c = |c: u32| slint::Color::from_argb_encoded(0xff00_0000 | c);
    ui.set_titulo(o.titulo.as_str().into());
    ui.set_autor(o.autor.as_str().into());
    ui.set_s(c(o.colores[0]));
    ui.set_s2(c(o.colores[1]));
    ui.set_a(c(o.colores[2]));
}

/// Lo que se está haciendo con las obras
struct Taller {
    /// Las que van a la tele
    lista: RefCell<Vec<Obra>>,
    /// La lista como la tiene la tele
    mandada: RefCell<String>,
    catalogo: Vec<Pieza>,
    /// La hoja de resultados a la vista
    hoja: RefCell<Vec<Pieza>>,
    /// Para no mostrar lo que llega de una búsqueda anterior
    turno: Cell<u32>,
    abierta: RefCell<Option<(Pieza, Option<image::RgbImage>)>>,
}

impl Taller {
    fn tiene(&self, id: &str) -> bool {
        self.lista.borrow().iter().any(|o| o.id == id)
    }

    fn probar(&self, ui: &Editor, n: usize) {
        let l = self.lista.borrow();
        let n = n.min(l.len().saturating_sub(1));
        let Some(o) = l.get(n) else { return };
        ui.set_cuadro(imagen(o.jpg(Some(&raiz()), false)));
        vestir(ui, o);
        ui.set_prueba(n as i32);
    }

    /// La tira de abajo
    fn tira(&self, ui: &Editor) {
        let l = self.lista.borrow();
        ui.set_pruebas(ModelRc::new(VecModel::from_iter(l.iter().map(|o| {
            Prueba {
                chica: imagen(o.jpg(Some(&raiz()), true)),
                nombre: o.titulo.as_str().into(),
            }
        }))));
        ui.set_llena(l.len() >= obras::TOPE);
    }

    /// Después de tocar la lista: la tira, el archivo y los carteles de los resultados
    fn cambio(&self, ui: &Editor) {
        self.tira(ui);
        let l = self.lista.borrow();
        let _ = std::fs::write(raiz().join(obras::LISTA), obras::a_texto(&l));
        drop(l);
        let m = ui.get_cartas();
        for (i, p) in self.hoja.borrow().iter().enumerate() {
            if let Some(mut c) = m.row_data(i) {
                if c.esta != self.tiene(p.id) {
                    c.esta = !c.esta;
                    m.set_row_data(i, c);
                }
            }
        }
        ui.invoke_cambio();
    }

    fn sin_mandar(&self) -> bool {
        obras::a_texto(&self.lista.borrow()) != *self.mandada.borrow()
    }

    fn buscar(&self, ui: &Editor) {
        let r = museo::buscar(&self.catalogo, &ui.get_busca(), ui.get_tema());
        ui.set_cuantas(r.len() as i32);
        let desde = ui.get_hoja_m().max(0) as usize * POR_HOJA;
        let hoja: Vec<Pieza> = r.into_iter().skip(desde).take(POR_HOJA).collect();
        let cartas = hoja.iter().map(|p| Carta {
            titulo: p.titulo.into(),
            autor: p.quien().into(),
            esta: self.tiene(p.id),
            ..Default::default()
        });
        ui.set_cartas(ModelRc::new(VecModel::from_iter(cartas)));
        *self.hoja.borrow_mut() = hoja.clone();
        let turno = self.turno.get() + 1;
        self.turno.set(turno);
        ui.set_turno(turno as i32);
        let w = ui.as_weak();
        std::thread::spawn(move || {
            let fotos: Vec<_> = museo::muestras(&hoja, &al_lado("cache"))
                .into_iter()
                .map(|f| f.map(|f| a_slint(&f)))
                .collect();
            let _ = w.upgrade_in_event_loop(move |ui| {
                if ui.get_turno() != turno as i32 {
                    return;
                }
                let m = ui.get_cartas();
                let faltan = fotos.iter().filter(|f| f.is_none()).count();
                for (i, f) in fotos.into_iter().enumerate() {
                    if let (Some(f), Some(mut c)) = (f, m.row_data(i)) {
                        c.foto = Image::from_rgb8(f);
                        c.lista = true;
                        m.set_row_data(i, c);
                    }
                }
                if faltan > 0 {
                    decir(
                        &ui,
                        "Faltaron fotos: el museo no respondió. Cambiá de hoja y volvé.",
                        true,
                    );
                }
            });
        });
    }

    /// Pone de fondo el cuadro abierto, con el encuadre elegido
    fn encuadrar(&self, ui: &Editor) {
        if let Some((p, Some(i))) = &*self.abierta.borrow() {
            let g = museo::recortar(i, ui.get_encuadre(), 1280, 720);
            let o = Obra {
                titulo: p.titulo.into(),
                autor: p.quien(),
                colores: museo::colores(&g),
                ..Default::default()
            };
            ui.set_cuadro(Image::from_rgb8(a_slint(&g)));
            vestir(ui, &o);
        }
    }
}

const POR_HOJA: usize = 12;

/// Las apps de la tele, o las conocidas mientras no se pudo hablar con ella
fn poner_apps(ui: &Editor, texto: Option<&str>) {
    let hay: Vec<(String, String)> = match texto {
        Some(t) => t
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .map(|(p, n)| (p.to_string(), n.to_string()))
            .collect(),
        None => apps::TODAS
            .iter()
            .map(|c| (c.paquete.to_string(), String::new()))
            .collect(),
    };
    let orden: Vec<String> = hay.iter().map(|x| x.0.clone()).collect();
    let mut caras = apps::caras(hay);
    caras.retain(|c| orden.contains(&c.0));
    caras.sort_by_key(|c| orden.iter().position(|o| *o == c.0));
    let n = caras.len() as i32;
    ui.set_apps(ModelRc::new(VecModel::from_iter(
        caras.into_iter().enumerate().map(|(i, (_, a))| App {
            lugar: i as i32,
            ..a
        }),
    )));
    ui.set_orden(ModelRc::new(VecModel::from_iter(0..n)));
}

fn poner_lista(ui: &Editor) {
    let mut l: Vec<i32> = ui.get_d().menu.iter().collect();
    l.extend(
        (0..diseno::OPCIONES)
            .filter(|x| !l.contains(x))
            .collect::<Vec<_>>(),
    );
    if ui.get_lista().iter().collect::<Vec<_>>() != l {
        ui.set_lista(ModelRc::new(VecModel::from(l)));
    }
}

fn poner_menu(ui: &Editor, menu: Vec<i32>) {
    let mut d = ui.get_d();
    d.menu = ModelRc::new(VecModel::from(menu));
    ui.set_d(d);
}

/// Lo que hay en la tele: el diseño, las apps y la lista de obras
type Traido = Result<(Option<String>, Option<String>, Option<String>), String>;

fn traer(
    ui: Weak<Editor>,
    direccion: String,
    con_obras: bool,
    al_llegar: impl FnOnce(&Editor, Traido) + Send + 'static,
) {
    std::thread::spawn(move || {
        let r = conectar(&direccion).map(|d| {
            let o = con_obras.then(|| traer_obras(&d, &raiz())).flatten();
            (
                leer(&d, "diseno.json"),
                leer(&d, "apps"),
                o.map(|o| obras::a_texto(&o)),
            )
        });
        if let Ok((_, Some(a), _)) = &r {
            let _ = std::fs::write(al_lado("apps.txt"), a);
        }
        let _ = ui.upgrade_in_event_loop(move |ui| {
            ui.set_ocupado(false);
            if let Ok((_, Some(a), _)) = &r {
                poner_apps(&ui, Some(a));
            }
            al_llegar(&ui, r);
        });
    });
}

fn decir(ui: &Editor, que: &str, mal: bool) {
    ui.set_dice(que.into());
    ui.set_mal(mal);
}

/// Lo que se sabe de la tele, para la hoja de instalar
fn poner_tele(ui: &Editor, t: &instalar::Tele) {
    let mal = t.pero();
    ui.set_tele_vista(TeleVista {
        hay: true,
        sirve: mal.is_none(),
        modelo: t.modelo.as_str().into(),
        android: format!("Android {}", t.android).into(),
        version: t.version.as_str().into(),
        al_dia: t.al_dia(),
        es_inicio: t.es_inicio(),
        puede_apagar: t.puede_apagar(),
    });
    if let Some(m) = mal {
        decir(ui, m, true);
    }
}

/// La ventana mide 1640 por 880. En una pantalla más chica se dibuja todo más chico.
fn escala(ppp: f32, ancho: f32, alto: f32) -> Option<f32> {
    let entra = (ancho / 1640.0).min(alto / 880.0);
    (entra > 0.0 && entra < ppp).then_some(entra)
}

fn achicar_si_no_entra() {
    #[link(name = "user32")]
    extern "system" {
        fn SetProcessDpiAwarenessContext(cual: isize) -> i32;
        fn GetDpiForSystem() -> u32;
        fn GetSystemMetrics(cual: i32) -> i32;
    }
    // -4: cada monitor con su escala, lo mismo que pide winit. 16 y 17: lo que entra en una ventana maximizada.
    let (ppp, w, h) = unsafe {
        SetProcessDpiAwarenessContext(-4);
        (
            GetDpiForSystem(),
            GetSystemMetrics(16),
            GetSystemMetrics(17),
        )
    };
    if let Some(e) = escala(ppp as f32 / 96.0, w as f32, h as f32) {
        std::env::set_var("SLINT_SCALE_FACTOR", e.to_string());
    }
}

fn main() {
    achicar_si_no_entra();
    let ui = Editor::new().unwrap();
    let fabrica = ui.get_d();
    // Lo que tiene la tele, hasta donde se sabe
    let en_la_tele = Rc::new(RefCell::new(
        std::fs::read_to_string(al_lado("en-la-tele.json")).unwrap_or_default(),
    ));
    let antes: Rc<RefCell<Vec<String>>> = Rc::default();

    ui.set_direccion(
        std::fs::read_to_string(al_lado("tele.txt"))
            .unwrap_or_default()
            .trim()
            .into(),
    );
    museo::limpiar(&al_lado("cache"));
    let guardada = std::fs::read_to_string(raiz().join(obras::LISTA)).ok();
    let sin_lista = guardada.is_none();
    let taller = Rc::new(Taller {
        lista: RefCell::new(
            guardada
                .and_then(|t| obras::leer(&t))
                .unwrap_or_else(obras::de_fabrica),
        ),
        // Hasta que se mande otra, la tele tiene las de fábrica
        mandada: RefCell::new(
            std::fs::read_to_string(al_lado("obras-en-la-tele.json"))
                .unwrap_or_else(|_| obras::a_texto(&obras::de_fabrica())),
        ),
        catalogo: museo::catalogo(),
        hoja: RefCell::default(),
        turno: Cell::default(),
        abierta: RefCell::default(),
    });
    ui.set_temas(ModelRc::new(VecModel::from_iter(
        museo::TEMAS.iter().map(|t| (*t).into()),
    )));
    taller.tira(&ui);
    taller.probar(&ui, 0);
    ui.set_hora("21:47".into());
    ui.set_fecha("Sábado, 14 de noviembre".into());
    ui.set_dias(ModelRc::new(VecModel::from_iter(
        [
            ("dom", "\u{e81a}", "26°"),
            ("lun", "\u{f172}", "22°"),
            ("mar", "\u{f176}", "19°"),
            ("mié", "\u{e81a}", "25°"),
        ]
        .map(|(n, i, g)| Dia {
            nombre: n.into(),
            icono: i.into(),
            grados: g.into(),
        }),
    )));
    poner_apps(
        &ui,
        std::fs::read_to_string(al_lado("apps.txt")).ok().as_deref(),
    );

    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_probar(move |n| {
        let ui = w.unwrap();
        ui.set_mirando(false);
        m.probar(&ui, n as usize);
        // En la hoja de obras se lo ve de fondo pasando al inicio
        if ui.get_hoja() == 4 {
            ui.set_hoja(0);
        }
    });
    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_buscar(move || m.buscar(&w.unwrap()));
    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_encuadrar(move || m.encuadrar(&w.unwrap()));
    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_mirar(move |n| {
        let ui = w.unwrap();
        let Some(p) = m.hoja.borrow().get(n as usize).cloned() else {
            return;
        };
        ui.set_mira_titulo(p.titulo.into());
        ui.set_mira_autor(p.quien().into());
        ui.set_mira_esta(m.tiene(p.id));
        ui.set_encuadre(0.5);
        ui.set_bajando(true);
        ui.set_mirando(true);
        *m.abierta.borrow_mut() = Some((p.clone(), None));
        let w = w.clone();
        std::thread::spawn(move || {
            let i = museo::grande(&p, &al_lado("cache"));
            let _ = w.upgrade_in_event_loop(move |ui| ui.invoke_llego(p.id.into(), i.is_some()));
        });
    });
    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_llego(move |id, bien| {
        let ui = w.unwrap();
        // Pudo cerrarse, o abrirse otro, mientras venía
        let espera = |a: &Option<(Pieza, _)>| a.as_ref().is_some_and(|a| a.0.id == id.as_str());
        if !ui.get_mirando() || !espera(&m.abierta.borrow()) {
            return;
        }
        ui.set_bajando(false);
        if !bien {
            ui.invoke_cerrar_cuadro();
            decir(
                &ui,
                "El museo no mandó el cuadro. Probá de nuevo en un rato.",
                true,
            );
            return;
        }
        if let Some(a) = &mut *m.abierta.borrow_mut() {
            a.1 = museo::grande(&a.0, &al_lado("cache"));
        }
        m.encuadrar(&ui);
    });
    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_cerrar_cuadro(move || {
        let ui = w.unwrap();
        ui.set_mirando(false);
        *m.abierta.borrow_mut() = None;
        m.probar(&ui, ui.get_prueba() as usize);
    });
    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_sumar(move || {
        let ui = w.unwrap();
        let nueva = match &*m.abierta.borrow() {
            Some((p, Some(i))) if !m.tiene(p.id) => museo::sumar(p, i, ui.get_encuadre(), &raiz()),
            _ => return,
        };
        let Some(o) = nueva else {
            decir(&ui, "No se pudo guardar el cuadro en esta PC.", true);
            return;
        };
        m.lista.borrow_mut().push(o);
        ui.set_mira_esta(true);
        m.cambio(&ui);
    });
    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_sacar(move |n| {
        let ui = w.unwrap();
        if m.lista.borrow().len() < 2 || n as usize >= m.lista.borrow().len() {
            return;
        }
        let o = m.lista.borrow_mut().remove(n as usize);
        if !o.viene_con_la_app() {
            for t in ["", "-m"] {
                let f = raiz().join(obras::CARPETA).join(format!("{}{t}.jpg", o.id));
                let _ = std::fs::remove_file(f);
            }
        }
        if let Some((p, _)) = &*m.abierta.borrow() {
            ui.set_mira_esta(m.tiene(p.id));
        }
        m.cambio(&ui);
        let antes = ui.get_prueba();
        let ahora = if n < antes { antes - 1 } else { antes };
        ui.set_prueba(ahora);
        if !ui.get_mirando() {
            m.probar(&ui, ahora as usize);
        }
    });
    let (w, t, m) = (ui.as_weak(), en_la_tele.clone(), taller.clone());
    ui.on_cambio(move || {
        let ui = w.unwrap();
        poner_lista(&ui);
        ui.set_dice("".into());
        ui.set_mal(false);
        ui.set_sin_enviar(diseno::a_texto(&ui.get_d()) != *t.borrow() || m.sin_mandar());
    });
    let (w, a) = (ui.as_weak(), antes.clone());
    ui.on_marca(move || {
        let ui = w.unwrap();
        let ahora = diseno::a_texto(&ui.get_d());
        let mut a = a.borrow_mut();
        if a.last() != Some(&ahora) {
            a.push(ahora);
        }
        ui.set_hay_antes(true);
    });
    let (w, a) = (ui.as_weak(), antes.clone());
    ui.on_deshacer(move || {
        let ui = w.unwrap();
        let ahora = diseno::a_texto(&ui.get_d());
        let mut a = a.borrow_mut();
        // Un toque que no llegó a cambiar nada no cuenta
        while let Some(t) = a.pop() {
            if t != ahora {
                if let Some(d) = diseno::de_texto(&t, ui.get_d()) {
                    ui.set_d(d);
                }
                break;
            }
        }
        ui.set_hay_antes(!a.is_empty());
    });
    let (w, f) = (ui.as_weak(), fabrica.clone());
    ui.on_de_fabrica(move || w.unwrap().set_d(f.clone()));
    let w = ui.as_weak();
    ui.on_alternar(move |id| {
        let ui = w.unwrap();
        let mut m: Vec<i32> = ui.get_d().menu.iter().collect();
        match m.iter().position(|x| *x == id) {
            Some(i) => {
                m.remove(i);
            }
            None => m.push(id),
        }
        poner_menu(&ui, m);
    });
    let w = ui.as_weak();
    ui.on_llevar(move |desde, hasta| {
        let ui = w.unwrap();
        let mut m: Vec<i32> = ui.get_d().menu.iter().collect();
        let x = m.remove(desde as usize);
        m.insert(hasta as usize, x);
        poner_menu(&ui, m);
    });

    // Lo que se mandó o se trajo es lo que tiene la tele
    let (w, tele, m) = (ui.as_weak(), en_la_tele.clone(), taller.clone());
    let anotar = Rc::new(move |t: &str| {
        let ui = w.unwrap();
        let _ = std::fs::write(al_lado("en-la-tele.json"), t);
        *tele.borrow_mut() = t.to_string();
        ui.set_sin_enviar(diseno::a_texto(&ui.get_d()) != t || m.sin_mandar());
    });
    ui.set_sin_enviar(true);

    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_enviar(move || {
        let ui = w.unwrap();
        ui.set_ocupado(true);
        decir(&ui, "", false);
        let (t, dir, w) = (
            diseno::a_texto(&ui.get_d()),
            ui.get_direccion().to_string(),
            w.clone(),
        );
        let _ = std::fs::write(al_lado("tele.txt"), dir.trim());
        let lista = m.lista.borrow().clone();
        let _ = std::fs::write(raiz().join(obras::LISTA), obras::a_texto(&lista));
        std::thread::spawn(move || {
            let r = mandar(&dir, &t, &lista);
            let _ = w.upgrade_in_event_loop(move |ui| {
                ui.set_ocupado(false);
                match r {
                    Ok(()) => {
                        ui.invoke_obras_mandadas(obras::a_texto(&lista).into());
                        ui.invoke_anotado(t.into());
                        decir(
                            &ui,
                            "Enviado. En la tele cambia en un par de segundos.",
                            false,
                        );
                    }
                    Err(e) => decir(&ui, &e, true),
                }
            });
        });
    });
    let m = taller.clone();
    ui.on_obras_mandadas(move |t| {
        let _ = std::fs::write(al_lado("obras-en-la-tele.json"), &t);
        *m.mandada.borrow_mut() = t.into();
    });
    let (w, m) = (ui.as_weak(), taller.clone());
    ui.on_tomar_obras(move |t| {
        let Some(l) = obras::leer(&t) else { return };
        let ui = w.unwrap();
        *m.lista.borrow_mut() = l;
        ui.invoke_obras_mandadas(t);
        m.cambio(&ui);
        ui.set_mirando(false);
        m.probar(&ui, 0);
    });
    let a = anotar.clone();
    ui.on_anotado(move |t| a(&t));

    let w = ui.as_weak();
    ui.on_traer(move || {
        let ui = w.unwrap();
        ui.set_ocupado(true);
        decir(&ui, "", false);
        traer(w.clone(), ui.get_direccion().into(), true, |ui, r| {
            if let Ok((_, _, Some(o))) = &r {
                ui.invoke_tomar_obras(o.into());
            }
            match r {
                Ok((Some(t), _, _)) => {
                    if let Some(d) = diseno::de_texto(&t, ui.get_d()) {
                        ui.invoke_marca();
                        ui.set_d(d);
                        ui.invoke_anotado(t.into());
                    }
                }
                Ok(_) => decir(ui, "La tele está como de fábrica.", false),
                Err(e) => decir(ui, &e, true),
            }
        });
    });

    ui.set_version(instalar::VERSION.into());
    let w = ui.as_weak();
    ui.on_instalar(move |que| {
        let ui = w.unwrap();
        ui.set_ocupado(true);
        ui.set_haciendo(que);
        decir(&ui, "", false);
        let dir = ui.get_direccion().to_string();
        let (w, habia) = (w.clone(), !ui.get_tele_vista().version.is_empty());
        std::thread::spawn(move || {
            let r = match que {
                1 => instalar::poner(&dir),
                2 => instalar::ser_inicio(&dir),
                3 => instalar::abrir_permiso(&dir),
                4 => instalar::volver(&dir),
                _ => instalar::mirar(&dir),
            };
            // Si algo salió mal a mitad de camino, que se vea cómo quedó
            let queda = match &r {
                Err(_) if que > 0 => instalar::mirar(&dir).ok(),
                r => r.clone().ok(),
            };
            let _ = w.upgrade_in_event_loop(move |ui| {
                ui.set_ocupado(false);
                match &queda {
                    Some(t) => {
                        let _ = std::fs::write(al_lado("tele.txt"), dir.trim());
                        poner_tele(&ui, t);
                    }
                    None => ui.set_tele_vista(Default::default()),
                }
                match r {
                    Err(e) => decir(&ui, &e, true),
                    Ok(_) if que == 1 => {
                        if !habia {
                            ui.invoke_tele_nueva();
                        }
                        decir(&ui, "Instalada. Ya la abrí en la tele.", false);
                    }
                    Ok(_) if que == 2 => {
                        decir(&ui, "Listo. El botón de inicio abre Ferraria.", false)
                    }
                    Ok(_) if que == 4 => decir(&ui, "Listo. Volvió el inicio de antes.", false),
                    Ok(_) => {}
                }
            });
        });
    });
    // Recién instalada tiene todo de fábrica
    let w = ui.as_weak();
    ui.on_tele_nueva(move || {
        let ui = w.unwrap();
        ui.invoke_obras_mandadas(obras::a_texto(&obras::de_fabrica()).into());
        ui.invoke_anotado("".into());
    });
    let w = ui.as_weak();
    ui.on_acomodar(move || {
        let ui = w.unwrap();
        ui.set_hoja(0);
        ui.set_ocupado(true);
        decir(&ui, "", false);
        // Las apps de esta tele, para verlas en el inicio
        traer(w.clone(), ui.get_direccion().into(), false, |ui, r| {
            if let Err(e) = r {
                decir(ui, &e, true);
            }
        });
    });

    // Arranca con lo último que se editó acá; si no hay, con lo que tenga la tele
    let borrador = std::fs::read_to_string(al_lado("borrador.json")).ok();
    let habia = borrador
        .and_then(|t| diseno::de_texto(&t, fabrica))
        .map(|d| ui.set_d(d))
        .is_some();
    poner_lista(&ui);
    if ui.get_direccion().is_empty() {
        ui.set_hoja(5);
    } else {
        ui.set_ocupado(true);
        traer(
            ui.as_weak(),
            ui.get_direccion().into(),
            sin_lista,
            move |ui, r| match r {
                Ok((t, _, o)) => {
                    if let Some(o) = o {
                        ui.invoke_tomar_obras(o.into());
                    }
                    let t = t.unwrap_or_default();
                    if !habia {
                        if let Some(d) = diseno::de_texto(&t, ui.get_d()) {
                            ui.set_d(d);
                        }
                    }
                    ui.invoke_anotado(t.into());
                }
                Err(_) => decir(
                    ui,
                    "La tele no responde. Podés editar igual y enviarlo cuando esté prendida.",
                    false,
                ),
            },
        );
    }

    // El borrador se guarda solo, sin escribir en cada pixel que se arrastra
    let (w, ultimo) = (ui.as_weak(), RefCell::new(String::new()));
    let reloj = slint::Timer::default();
    reloj.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(1),
        move || {
            let t = diseno::a_texto(&w.unwrap().get_d());
            if *ultimo.borrow() != t {
                let _ = std::fs::write(al_lado("borrador.json"), &t);
                *ultimo.borrow_mut() = t;
            }
        },
    );

    ui.run().unwrap();
    let _ = std::fs::write(al_lado("borrador.json"), diseno::a_texto(&ui.get_d()));
    if !ui.get_direccion().is_empty() {
        let _ = adb(&["kill-server"]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Diseno {
        Diseno {
            menu: ModelRc::new(VecModel::from(vec![0, 1])),
            opaco: 1.0,
            apps_cols: 6,
            ..Default::default()
        }
    }

    #[test]
    fn ida_y_vuelta() {
        let t = r#"{"hora_x":0.25,"menu":[7,2],"apps_cols":4,"opaco":0.65,"reloj_lugar":1}"#;
        let d = diseno::de_texto(t, base()).unwrap();
        let d = diseno::de_texto(&diseno::a_texto(&d), base()).unwrap();
        assert_eq!((d.hora_x, d.apps_cols, d.opaco), (0.25, 4, 0.65));
        assert_eq!(d.menu.iter().collect::<Vec<_>>(), [7, 2]);
    }

    #[test]
    fn entra_en_pantallas_chicas() {
        assert_eq!(escala(1.0, 1920.0, 1017.0), None);
        assert_eq!(escala(1.0, 1640.0, 880.0), None);
        let e = escala(1.25, 1920.0, 1000.0).unwrap();
        assert!(e * 880.0 <= 1000.0 && e > 1.1);
        assert!(escala(1.0, 1366.0, 705.0).unwrap() * 880.0 <= 705.1);
    }

    #[test]
    fn lo_roto_no_rompe_la_pantalla() {
        assert!(diseno::de_texto("{\"hora_x\": 0.", base()).is_none());
        assert!(diseno::de_texto("[]", base()).is_none());
        let t = r#"{"apps_cols":0,"opaco":-3,"menu":[99,-1],"apps_esc":"grande"}"#;
        let d = diseno::de_texto(t, base()).unwrap();
        assert_eq!((d.apps_cols, d.opaco), (3, 0.4));
        assert_eq!(d.menu.iter().collect::<Vec<_>>(), [0, 1]);
    }
}
