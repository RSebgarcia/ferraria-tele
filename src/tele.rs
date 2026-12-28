use crate::estante::Estante;
use crate::{android, clima, plataforma, App, Dia, Fila, Inicio, Vista};
use android_activity::AndroidApp;
use slint::{ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, VecModel, Weak};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Obra(
    &'static [u8],
    &'static [u8],
    &'static str,
    &'static str,
    [u32; 3],
);

// Del Museo Metropolitano, dominio público. Superficie, ficha y acento salen de cada cuadro.
#[rustfmt::skip]
const OBRAS: [Obra; 7] = [
    Obra(include_bytes!("../arte/10154.jpg"), include_bytes!("../arte/10154-m.jpg"), "Las Montañas Rocosas, pico Lander", "Albert Bierstadt, 1863", [0x141b1a, 0x26332f, 0xf0c98b]),
    Obra(include_bytes!("../arte/435809.jpg"), include_bytes!("../arte/435809-m.jpg"), "La cosecha", "Pieter Bruegel el Viejo, 1565", [0x1d160d, 0x352a1a, 0xf2bf62]),
    Obra(include_bytes!("../arte/45434.jpg"), include_bytes!("../arte/45434-m.jpg"), "La gran ola de Kanagawa", "Katsushika Hokusai, hacia 1830", [0x10203a, 0x1f3557, 0xf1dcb8]),
    Obra(include_bytes!("../arte/10497.jpg"), include_bytes!("../arte/10497-m.jpg"), "El recodo del río", "Thomas Cole, 1836", [0x1b1a19, 0x322f2b, 0xdfc39a]),
    Obra(include_bytes!("../arte/436535.jpg"), include_bytes!("../arte/436535-m.jpg"), "Campo de trigo con cipreses", "Vincent van Gogh, 1889", [0x10201d, 0x1f3933, 0xa5dcc4]),
    Obra(include_bytes!("../arte/437853.jpg"), include_bytes!("../arte/437853-m.jpg"), "Venecia, desde la Madonna della Salute", "J. M. W. Turner, hacia 1835", [0x15212b, 0x273946, 0xb4d6ea]),
    Obra(include_bytes!("../arte/10481.jpg"), include_bytes!("../arte/10481-m.jpg"), "El corazón de los Andes", "Frederic Edwin Church, 1859", [0x191a10, 0x30321f, 0xdcc87c]),
];

fn color(c: u32) -> slint::Color {
    slint::Color::from_argb_encoded(0xff00_0000 | c)
}

/// Al prender: primero el cuadro, y cuando ya están las apps entran los paneles
fn entrar(ui: &Inicio) {
    if ui.get_vista() != Vista::Nada || ui.get_titulo().is_empty() || ui.get_apps().row_count() == 0
    {
        return;
    }
    let ui = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(450), move || {
        if let Some(ui) = ui.upgrade() {
            if ui.get_vista() == Vista::Nada {
                ui.set_vista(Vista::Inicio);
            }
        }
    });
}

/// Lee la obra fuera del hilo que dibuja, para que no se trabe nada mientras tanto
fn poner_obra(ui: Weak<Inicio>, n: usize) {
    std::thread::spawn(move || {
        let Ok(i) = image::load_from_memory(OBRAS[n].0) else {
            return;
        };
        let i = i.into_rgb8();
        let b = SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(&i, i.width(), i.height());
        let _ = ui.upgrade_in_event_loop(move |ui| {
            let capa = 1 - ui.get_capa();
            if capa == 0 {
                ui.set_cuadro0(Image::from_rgb8(b));
            } else {
                ui.set_cuadro1(Image::from_rgb8(b));
            }
            let Obra(_, _, titulo, autor, [s, s2, a]) = OBRAS[n];
            ui.set_capa(capa);
            ui.set_titulo(titulo.into());
            ui.set_autor(autor.into());
            ui.set_s(color(s));
            ui.set_s2(color(s2));
            ui.set_a(color(a));
            entrar(&ui);
            // La obra que ya no se ve no tiene por qué ocupar memoria
            let ui = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(1500), move || {
                if let Some(ui) = ui.upgrade() {
                    if ui.get_capa() != capa {
                    } else if capa == 0 {
                        ui.set_cuadro1(Image::default());
                    } else {
                        ui.set_cuadro0(Image::default());
                    }
                }
            });
        });
    });
}

const DIAS: [&str; 7] = [
    "Domingo",
    "Lunes",
    "Martes",
    "Miércoles",
    "Jueves",
    "Viernes",
    "Sábado",
];

/// La hora de la tele
fn ahora() -> libc::tm {
    // SAFETY: localtime_r sólo escribe en la estructura que le pasamos
    unsafe {
        let ahora = libc::time(std::ptr::null_mut());
        let mut t = std::mem::zeroed();
        libc::localtime_r(&ahora, &mut t);
        t
    }
}

fn poner_hora(ui: &Inicio) {
    const MESES: [&str; 12] = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    let t = ahora();
    ui.set_hora(format!("{:02}:{:02}", t.tm_hour, t.tm_min).into());
    let (dia, mes) = (DIAS[t.tm_wday as usize % 7], MESES[t.tm_mon as usize % 12]);
    ui.set_fecha(format!("{dia}, {} de {mes}", t.tm_mday).into());
}

/// Cuenta los cuadros por segundo de cada animación y los deja en el registro
fn medir(ui: &Inicio) {
    let tandas: RefCell<(Option<Instant>, Vec<f32>)> = RefCell::default();
    let _ = ui.window().set_rendering_notifier(move |estado, _| {
        if !matches!(estado, slint::RenderingState::AfterRendering) {
            return;
        }
        let ahora = Instant::now();
        let mut t = tandas.borrow_mut();
        if let Some(antes) = t.0.replace(ahora) {
            let ms = (ahora - antes).as_secs_f32() * 1000.0;
            if ms < 200.0 && t.1.len() < 300 {
                t.1.push(ms);
            } else {
                if t.1.len() > 4 {
                    let n = t.1.len() as f32;
                    let total: f32 = t.1.iter().sum();
                    let peor = t.1.iter().copied().fold(0.0, f32::max);
                    let tarde = t.1.iter().filter(|x| **x > 25.0).count();
                    println!(
                        "MEDIDA {n} cuadros en {total:.0} ms, {:.1} por segundo, peor {peor:.0} ms, {tarde} tarde",
                        n * 1000.0 / total
                    );
                }
                t.1.clear();
            }
        }
    });
}

/// Lo que recuerda entre encendidos: un renglón por dato, en la carpeta propia de la app
struct Guardado(Option<PathBuf>);

impl Guardado {
    fn leer(&self, que: &str) -> Option<String> {
        std::fs::read_to_string(self.0.as_ref()?.join(que)).ok()
    }
    fn poner(&self, que: &str, valor: &str) {
        if let Some(d) = &self.0 {
            let _ = std::fs::write(d.join(que), valor);
        }
    }
}

/// Libre y total, en MB
fn memoria() -> Option<(u64, u64)> {
    let t = std::fs::read_to_string("/proc/meminfo").ok()?;
    let dato = |q: &str| -> Option<u64> {
        let l = t.lines().find(|l| l.starts_with(q))?;
        Some(l.split_whitespace().nth(1)?.parse::<u64>().ok()? / 1024)
    };
    Some((dato("MemAvailable:")?, dato("MemTotal:")?))
}

fn espacio() -> Option<(u64, u64)> {
    // SAFETY: statvfs sólo escribe en la estructura que le pasamos
    unsafe {
        let mut s: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(c"/data".as_ptr(), &mut s) != 0 {
            return None;
        }
        let mb = |n: u64| n * s.f_frsize as u64 / 1_048_576;
        Some((mb(s.f_bavail as u64), mb(s.f_blocks as u64)))
    }
}

fn poner_medidores(ui: &Inicio) {
    let usado = |(l, t): (u64, u64)| 1.0 - l as f32 / t.max(1) as f32;
    if let Some(m) = memoria() {
        ui.set_memoria(format!("{} MB libres", m.0).into());
        ui.set_memoria_usada(usado(m));
    }
    if let Some(m) = espacio() {
        ui.set_espacio(format!("{} MB libres", m.0).into());
        ui.set_espacio_usado(usado(m));
    }
}

fn poner_apagado(ui: &Inicio, app: &AndroidApp) {
    let (listo, faltan) = android::apagado(app);
    ui.set_puede_apagar(listo);
    ui.set_falta(faltan);
}

/// Cada toque pasa al siguiente: no, 30 minutos, una hora, dos horas, no
fn siguiente(faltan: i32) -> i32 {
    match faltan {
        0 => 30,
        1..=30 => 60,
        31..=60 => 120,
        _ => 0,
    }
}

fn poner_apps(ui: &Inicio, lista: &Mutex<Estante>, hay: Vec<(String, String)>) {
    let mut e = lista.lock().unwrap();
    e.hay = hay.clone();
    let (mut paquetes, mut caras): (Vec<_>, Vec<_>) = android::caras(hay).into_iter().unzip();
    // La última junta las ocultas
    paquetes.push(String::new());
    caras.push(App {
        nombre: "Ocultas".into(),
        grupo: true,
        ..Default::default()
    });
    e.paquetes = paquetes;
    // Se acomodan antes de mostrarlas, para que no entren corriéndose
    let m = ModelRc::new(VecModel::from(caras));
    acomodar(ui, &e, &m);
    ui.set_apps(m);
    entrar(ui);
}

/// Le dice a cada ficha su lugar. Las que cambian se deslizan solas.
fn acomodar(ui: &Inicio, e: &Estante, fichas: &ModelRc<App>) {
    let lugares = e.lugares();
    for (i, mut f) in fichas.iter().enumerate() {
        let antes = f.clone();
        let lugar = lugares.iter().position(|l| *l == i);
        f.fuera = lugar.is_none();
        // La que se va se apaga donde estaba
        f.lugar = lugar.map_or(f.lugar, |l| l as i32);
        f.apagada = e.oculta(&e.paquetes[i]);
        if f.grupo {
            f.texto = match e.cuantas_ocultas() {
                0 => f.texto,
                1 => "1 oculta".into(),
                n => format!("{n} ocultas").into(),
            };
        }
        if f != antes {
            fichas.set_row_data(i, f);
        }
    }
    ui.set_viendo(e.ver);
    ui.set_n(ui.get_n().min(lugares.len() as i32 - 1).max(0));
    ui.set_orden(ModelRc::new(VecModel::from_iter(
        lugares.into_iter().map(|l| l as i32),
    )));
}

/// Mira qué apps hay, en otro hilo, y si cambió algo lo muestra. Sin `todo` no relee los nombres que ya sabe.
fn buscar_apps(app: AndroidApp, ui: Weak<Inicio>, lista: Arc<Mutex<Estante>>, todo: bool) {
    std::thread::spawn(move || {
        let t = Instant::now();
        let antes = lista.lock().unwrap().hay.clone();
        let Some(hay) = android::hay(&app, if todo { &[] } else { &antes }) else {
            return;
        };
        println!(
            "MEDIDA {} apps en {} ms",
            hay.len(),
            t.elapsed().as_millis()
        );
        if hay != antes {
            let t: String = hay
                .iter()
                .map(|(p, n)| format!("{p}\t{}\n", n.replace(['\t', '\n'], " ")))
                .collect();
            Guardado(app.internal_data_path()).poner("apps", &t);
            let _ = ui.upgrade_in_event_loop(move |ui| poner_apps(&ui, &lista, hay));
        }
    });
}

/// El estado de lo que se puede frenar. Va en otro hilo porque le pregunta a Android.
fn mirar_frenos(app: AndroidApp, ui: Weak<Inicio>) {
    std::thread::spawn(move || {
        let hay = android::frenos(&app);
        let _ = ui.upgrade_in_event_loop(move |ui| {
            let detalle = ui
                .get_frenos()
                .row_data(0)
                .map_or("Libera memoria para la próxima app".into(), |f| f.detalle);
            let mut filas = vec![Fila {
                nombre: "Cerrar lo que quedó abierto".into(),
                detalle,
                icono: "\u{f0ff}".into(),
                frenada: false,
            }];
            filas.extend(hay.iter().map(|(_, n, frenada)| Fila {
                nombre: (*n).into(),
                detalle: if *frenada { "Inhabilitada" } else { "Prendida" }.into(),
                icono: if *frenada { "\u{e5ca}" } else { "\u{e8ac}" }.into(),
                frenada: *frenada,
            }));
            ui.set_frenos(ModelRc::new(VecModel::from(filas)));
        });
    });
}

fn decir(ui: &Inicio, que: &str) {
    let m = ui.get_frenos();
    if let Some(mut f) = m.row_data(0) {
        f.detalle = que.into();
        m.set_row_data(0, f);
    }
}

fn cerrar_todo(app: AndroidApp, ui: Weak<Inicio>, paquetes: Vec<String>) {
    std::thread::spawn(move || {
        let antes = memoria();
        android::cerrar(&app, &paquetes);
        std::thread::sleep(Duration::from_millis(1500));
        let gano = antes
            .zip(memoria())
            .map_or(0, |(a, d)| d.0.saturating_sub(a.0));
        println!("MEDIDA cerrar libero {gano} MB");
        let _ = ui.upgrade_in_event_loop(move |ui| {
            poner_medidores(&ui);
            decir(
                &ui,
                &match gano {
                    0..=2 => "Listo, no quedaba casi nada".to_string(),
                    n => format!("Listo, {n} MB más libres"),
                },
            );
        });
    });
}

fn seguir_clima(app: AndroidApp, ui: Weak<Inicio>) {
    std::thread::spawn(move || {
        let mut lugar = None;
        loop {
            lugar = lugar.or_else(|| {
                let zona = android::zona(&app)?;
                clima::lugar(&android::pedir(&app, &clima::ruta_ciudad(&zona))?)
            });
            let c = lugar.and_then(|l| {
                clima::leer(
                    &android::pedir(&app, &clima::ruta_clima(l))?,
                    ahora().tm_wday as usize,
                )
            });
            let espera = if c.is_some() { 30 } else { 2 };
            if let Some(c) = c {
                let _ = ui.upgrade_in_event_loop(move |ui| {
                    ui.set_clima_icono(c.icono.into());
                    ui.set_cielo(c.cielo.into());
                    ui.set_grados(format!("{}°", c.grados).into());
                    let dias = c.dias.iter().map(|(d, i, g)| Dia {
                        nombre: DIAS[*d]
                            .chars()
                            .take(3)
                            .collect::<String>()
                            .to_lowercase()
                            .into(),
                        icono: (*i).into(),
                        grados: format!("{g}°").into(),
                    });
                    ui.set_dias(ModelRc::new(VecModel::from_iter(dias)));
                });
            }
            std::thread::sleep(Duration::from_secs(espera * 60));
        }
    });
}

/// La de hoy, si se eligió una distinta por día
fn obra_de_hoy() -> usize {
    ahora().tm_yday as usize % OBRAS.len()
}

#[no_mangle]
fn android_main(app: AndroidApp) {
    let ventana: Rc<RefCell<Weak<Inicio>>> = Rc::default();
    let lista = Arc::new(Mutex::new(Estante::default()));
    let (de_vuelta, a, l) = (ventana.clone(), app.clone(), lista.clone());
    plataforma::arrancar(app.clone(), move || {
        if let Some(ui) = de_vuelta.borrow().upgrade() {
            ui.invoke_volver();
            poner_medidores(&ui);
            poner_apagado(&ui, &a);
            mirar_frenos(a.clone(), ui.as_weak());
            // Pudo instalarse o desinstalarse algo
            buscar_apps(a.clone(), ui.as_weak(), l.clone(), false);
        }
    });

    let ui = Inicio::new().unwrap();
    *ventana.borrow_mut() = ui.as_weak();
    let guardado = Rc::new(Guardado(app.internal_data_path()));

    // Con lo de la última vez entra enseguida; la lista de verdad llega después
    let renglones = |que: &str| -> Vec<String> {
        let t = guardado.leer(que).unwrap_or_default();
        t.lines().map(String::from).collect()
    };
    {
        let mut e = lista.lock().unwrap();
        e.orden = renglones("orden");
        e.ocultas = renglones("ocultas");
    }
    let sabidas = guardado.leer("apps").unwrap_or_default();
    let antes: Vec<(String, String)> = sabidas
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(p, n)| (p.to_string(), n.to_string()))
        .collect();
    if !antes.is_empty() {
        poner_apps(&ui, &lista, antes);
    }
    buscar_apps(app.clone(), ui.as_weak(), lista.clone(), true);

    let (l, a, w) = (lista.clone(), app.clone(), ui.as_weak());
    ui.on_abrir(move |n| {
        let paquete = l.lock().unwrap().paquete_en(n);
        let bien = paquete.is_some_and(|x| android::abrir(&a, &x));
        if let (false, Some(ui)) = (bien, w.upgrade()) {
            ui.invoke_volver();
        }
    });
    let (l, g, w) = (lista.clone(), guardado.clone(), ui.as_weak());
    ui.on_mover(move |desde, hasta| {
        let ui = w.unwrap();
        let mut e = l.lock().unwrap();
        let n = e.mover(desde, hasta);
        g.poner("orden", &e.orden.join("\n"));
        acomodar(&ui, &e, &ui.get_apps());
        n
    });
    let (l, g, w) = (lista.clone(), guardado.clone(), ui.as_weak());
    ui.on_ocultar(move |n| {
        let ui = w.unwrap();
        let mut e = l.lock().unwrap();
        let Some(p) = e.paquete_en(n) else { return };
        e.alternar(&p);
        g.poner("ocultas", &e.ocultas.join("\n"));
        acomodar(&ui, &e, &ui.get_apps());
        // Si volvió, lo elegido la sigue
        if !e.oculta(&p) {
            let lugar = e.lugares().iter().position(|i| e.paquetes[*i] == p);
            ui.set_n(lugar.map_or(n, |l| l as i32));
        }
    });
    let (l, w) = (lista.clone(), ui.as_weak());
    ui.on_ver_ocultas(move |si| {
        let ui = w.unwrap();
        let mut e = l.lock().unwrap();
        if e.ver != si {
            e.ver = si;
            acomodar(&ui, &e, &ui.get_apps());
        }
    });
    let (l, a, w) = (lista.clone(), app.clone(), ui.as_weak());
    ui.on_mirar_app(move |n| {
        let p = l.lock().unwrap().paquete_en(n);
        w.unwrap()
            .set_de_fabrica(p.is_none_or(|p| android::de_fabrica(&a, &p)));
    });
    let (l, a) = (lista.clone(), app.clone());
    ui.on_quitar(move |n| {
        if let Some(p) = l.lock().unwrap().paquete_en(n) {
            if android::de_fabrica(&a, &p) {
                android::pagina(&a, &p);
            } else {
                android::desinstalar(&a, &p);
            }
        }
    });
    let (a, w) = (app.clone(), ui.as_weak());
    ui.on_abrir_panel(move |n| {
        let bien = match n {
            0 | 1 => android::hdmi(&a, n as usize),
            _ => android::abrir(&a, android::AJUSTES),
        };
        if let (false, Some(ui)) = (bien, w.upgrade()) {
            ui.invoke_volver();
        }
    });

    ui.set_nombres(ModelRc::new(VecModel::from_iter(
        OBRAS.iter().map(|o| o.2.into()),
    )));
    ui.set_autores(ModelRc::new(VecModel::from_iter(
        OBRAS.iter().map(|o| o.3.into()),
    )));
    let w = ui.as_weak();
    ui.on_abre_arte(move || {
        let ui = w.unwrap();
        if ui.get_miniaturas().row_count() == 0 {
            let m = OBRAS.iter().filter_map(|o| {
                let i = image::load_from_memory(o.1).ok()?.into_rgb8();
                let b = SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(&i, i.width(), i.height());
                Some(Image::from_rgb8(b))
            });
            ui.set_miniaturas(ModelRc::new(VecModel::from_iter(m)));
        }
    });
    let w = ui.as_weak();
    ui.on_mostrar(move |n| {
        if w.unwrap().get_titulo() != OBRAS[n as usize].2 {
            poner_obra(w.clone(), n as usize);
        }
    });
    let (g, w) = (guardado.clone(), ui.as_weak());
    ui.on_elegir(move |n| {
        let ui = w.unwrap();
        ui.set_obra(n);
        ui.set_por_dia(false);
        g.poner("obra", &n.to_string());
        ui.invoke_mostrar(n);
    });
    let (g, w) = (guardado.clone(), ui.as_weak());
    ui.on_cambiar_por_dia(move || {
        let ui = w.unwrap();
        let si = !ui.get_por_dia();
        ui.set_por_dia(si);
        if si {
            ui.set_obra(obra_de_hoy() as i32);
            ui.invoke_mostrar(obra_de_hoy() as i32);
        }
        g.poner(
            "obra",
            &if si {
                "dia".to_string()
            } else {
                ui.get_obra().to_string()
            },
        );
    });

    let (a, w) = (app.clone(), ui.as_weak());
    ui.on_mirar_panel(move || {
        poner_medidores(&w.unwrap());
        poner_apagado(&w.unwrap(), &a);
        mirar_frenos(a.clone(), w.clone());
    });
    let (a, w) = (app.clone(), ui.as_weak());
    ui.on_apagar_en(move || {
        let (listo, faltan) = android::apagado(&a);
        if listo {
            android::apagar_en(&a, siguiente(faltan));
        } else {
            android::pedir_permiso(&a);
        }
        poner_apagado(&w.unwrap(), &a);
    });
    let (a, w) = (app.clone(), ui.as_weak());
    ui.on_apagar(move || {
        if !android::apagado(&a).0 {
            android::pedir_permiso(&a);
        } else if android::apagar(&a) {
            // Que al prenderla esté el inicio, no el panel abierto
            w.unwrap().set_vista(Vista::Inicio);
        }
    });
    let (a, w) = (app.clone(), ui.as_weak());
    ui.on_limpiar(move |n| {
        if n == 0 {
            decir(&w.unwrap(), "Cerrando");
            // Las del inicio que hoy usa la tele se dejan: volverían a abrirse solas
            let hay = lista.lock().unwrap().paquetes.clone();
            let p = hay
                .into_iter()
                .filter(|p| !p.is_empty() && p != "com.spocky.projengmenu");
            cerrar_todo(a.clone(), w.clone(), p.collect());
        } else if let Some(f) = android::frenos(&a).get(n as usize - 1) {
            android::pagina(&a, f.0);
        }
    });

    poner_hora(&ui);
    let (reloj, w, a) = (slint::Timer::default(), ui.as_weak(), app.clone());
    reloj.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(2),
        move || {
            let ui = w.unwrap();
            poner_hora(&ui);
            if ui.get_vista() == Vista::Arriba {
                poner_apagado(&ui, &a);
            }
            let hoy = obra_de_hoy() as i32;
            if ui.get_por_dia() && ui.get_obra() != hoy && ui.get_vista() != Vista::Arte {
                ui.set_obra(hoy);
                ui.invoke_mostrar(hoy);
            }
        },
    );
    medir(&ui);
    poner_medidores(&ui);
    seguir_clima(app.clone(), ui.as_weak());
    let g = guardado.leer("obra").unwrap_or_default();
    ui.set_por_dia(g == "dia");
    let n = if g == "dia" {
        obra_de_hoy()
    } else {
        g.parse().unwrap_or(0)
    }
    .min(OBRAS.len() - 1);
    ui.set_obra(n as i32);
    poner_obra(ui.as_weak(), n);
    ui.run().unwrap();
    // Android puede volver a llamar en el mismo proceso, y Slint arranca una sola vez
    std::process::exit(0);
}
