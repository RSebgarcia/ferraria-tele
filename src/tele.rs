use crate::estante::Estante;
use crate::obras::{self, Obra};
use crate::{android, apps, clima, diseno, plataforma, App, Dia, Fila, Inicio, Vista};
use android_activity::AndroidApp;
use slint::{ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, VecModel, Weak};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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
fn poner_obra(ui: Weak<Inicio>, obra: Obra, raiz: Option<PathBuf>) {
    std::thread::spawn(move || {
        let abrir = |o: &Obra| image::load_from_memory(&o.jpg(raiz.as_deref(), false)?).ok();
        // Si falta el archivo, una de las que vienen con la app: sin cuadro no entran los paneles
        let Some((obra, i)) = std::iter::once(obra)
            .chain(obras::de_fabrica())
            .find_map(|o| abrir(&o).map(|i| (o, i)))
        else {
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
            let [s, s2, a] = obra.colores;
            ui.set_capa(capa);
            ui.set_titulo(obra.titulo.into());
            ui.set_autor(obra.autor.into());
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

/// Lo que se comparte con el editor de la PC, en la carpeta de la app que se ve por cable o ADB
const DISENO: &str = "diseno.json";

/// Si el editor mandó algo nuevo, lo aplica. A medio copiar no se entiende: se prueba a la vuelta.
fn mirar_diseno(ui: &Inicio, afuera: &Guardado, visto: &RefCell<Option<String>>) {
    let Some(t) = afuera.leer(DISENO) else { return };
    if visto.borrow().as_ref() == Some(&t) {
        return;
    }
    if let Some(d) = diseno::de_texto(&t, ui.get_d()) {
        ui.set_d(d);
        *visto.borrow_mut() = Some(t);
        println!("Diseño nuevo aplicado");
    }
}

/// Para que el editor muestre las mismas apps, en el mismo orden
fn contar_apps(afuera: &Guardado, e: &Estante) {
    let mut t = String::new();
    for i in e.lugares() {
        let p = &e.paquetes[i];
        let nombre = e.hay.iter().find(|x| x.0 == *p).map_or("", |x| &x.1);
        if !p.is_empty() && !e.oculta(p) {
            t += &format!("{p}\t{}\n", nombre.replace(['\t', '\n'], " "));
        }
    }
    if afuera.leer("apps").as_ref() != Some(&t) {
        afuera.poner("apps", &t);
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
    let (mut paquetes, mut caras): (Vec<_>, Vec<_>) = apps::caras(hay).into_iter().unzip();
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
fn obra_de_hoy(cuantas: usize) -> usize {
    ahora().tm_yday as usize % cuantas.max(1)
}

/// Las obras que hay, y dónde están los archivos de las que se sumaron
struct Museo {
    obras: RefCell<Vec<Obra>>,
    raiz: Option<PathBuf>,
    /// Lo último que mandó el editor
    visto: RefCell<Option<String>>,
}

impl Museo {
    fn una(&self, n: i32) -> Option<Obra> {
        self.obras.borrow().get(usize::try_from(n).ok()?).cloned()
    }

    /// Si el editor mandó otra lista, la toma. Lo que se está viendo sigue, salvo que lo hayan sacado.
    fn mirar(&self, ui: &Inicio, afuera: &Guardado, guardado: &Guardado) {
        let Some(t) = afuera.leer(obras::LISTA) else {
            return;
        };
        if self.visto.borrow().as_ref() == Some(&t) {
            return;
        }
        let Some(nuevas) = obras::leer(&t) else {
            return;
        };
        // La elegida puede ser una que al arrancar todavía no se podía leer
        let elegida = guardado.leer("obra").unwrap_or_default();
        let antes = self.una(ui.get_obra()).map(|o| o.id);
        *self.visto.borrow_mut() = Some(t);
        println!("Obras nuevas: {}", nuevas.len());
        *self.obras.borrow_mut() = nuevas;
        self.contar(ui);
        let donde = |id: &str| self.obras.borrow().iter().position(|o| o.id == id);
        let sigue = donde(&elegida).or_else(|| donde(&antes?));
        ui.set_obra(sigue.unwrap_or(0) as i32);
        ui.set_miniaturas(ModelRc::default());
        if ui.get_vista() == Vista::Arte {
            ui.set_vista(Vista::Inicio);
        }
        if !ui.get_titulo().is_empty() {
            ui.invoke_mostrar(ui.get_obra());
        }
    }

    fn contar(&self, ui: &Inicio) {
        let o = self.obras.borrow();
        let titulos = o.iter().map(|o| o.titulo.as_str().into());
        ui.set_nombres(ModelRc::new(VecModel::from_iter(titulos)));
        let autores = o.iter().map(|o| o.autor.as_str().into());
        ui.set_autores(ModelRc::new(VecModel::from_iter(autores)));
    }
}

#[no_mangle]
fn android_main(app: AndroidApp) {
    let ventana: Rc<RefCell<Weak<Inicio>>> = Rc::default();
    let lista = Arc::new(Mutex::new(Estante::default()));
    let (de_vuelta, a, l) = (ventana.clone(), app.clone(), lista.clone());
    plataforma::arrancar(app.clone(), move || {
        if let Some(ui) = de_vuelta.borrow().upgrade() {
            ui.invoke_volver();
            if android::a_casa(&a) {
                ui.invoke_a_casa();
            }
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
            _ => android::abrir(&a, apps::AJUSTES),
        };
        if let (false, Some(ui)) = (bien, w.upgrade()) {
            ui.invoke_volver();
        }
    });

    // Recién prendida la tele, el almacenamiento puede no estar listo: se sigue mirando ahí hasta que aparezca
    let lejos = app.external_data_path().unwrap_or_else(|| {
        "/storage/emulated/0/Android/data/com.rsebgarcia.ferraria.tele/files".into()
    });
    let afuera = Guardado(Some(lejos.clone()));
    let museo = Rc::new(Museo {
        obras: RefCell::new(obras::de_fabrica()),
        raiz: Some(lejos),
        visto: RefCell::default(),
    });
    museo.contar(&ui);
    museo.mirar(&ui, &afuera, &guardado);
    let (w, m) = (ui.as_weak(), museo.clone());
    ui.on_abre_arte(move || {
        let ui = w.unwrap();
        if ui.get_miniaturas().row_count() == 0 {
            // Una que no se pueda leer deja su lugar vacío, para no correr a las demás
            let todas = m.obras.borrow();
            let m = todas.iter().map(|o| {
                let i = o
                    .jpg(m.raiz.as_deref(), true)
                    .and_then(|j| image::load_from_memory(&j).ok());
                let Some(i) = i.map(image::DynamicImage::into_rgb8) else {
                    return Image::default();
                };
                let b = SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(&i, i.width(), i.height());
                Image::from_rgb8(b)
            });
            ui.set_miniaturas(ModelRc::new(VecModel::from_iter(m)));
        }
    });
    let (w, m) = (ui.as_weak(), museo.clone());
    ui.on_mostrar(move |n| {
        if let Some(o) = m.una(n) {
            if w.unwrap().get_titulo() != o.titulo {
                poner_obra(w.clone(), o, m.raiz.clone());
            }
        }
    });
    let (g, w, m) = (guardado.clone(), ui.as_weak(), museo.clone());
    ui.on_elegir(move |n| {
        let ui = w.unwrap();
        ui.set_obra(n);
        ui.set_por_dia(false);
        g.poner("obra", &m.una(n).unwrap_or_default().id);
        ui.invoke_mostrar(n);
    });
    let (g, w, m) = (guardado.clone(), ui.as_weak(), museo.clone());
    ui.on_cambiar_por_dia(move || {
        let ui = w.unwrap();
        let si = !ui.get_por_dia();
        ui.set_por_dia(si);
        if si {
            let hoy = obra_de_hoy(m.obras.borrow().len()) as i32;
            ui.set_obra(hoy);
            ui.invoke_mostrar(hoy);
        }
        g.poner(
            "obra",
            &if si {
                "dia".to_string()
            } else {
                m.una(ui.get_obra()).unwrap_or_default().id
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
    let (l, a, w) = (lista.clone(), app.clone(), ui.as_weak());
    ui.on_limpiar(move |n| {
        if n == 0 {
            decir(&w.unwrap(), "Cerrando");
            let hay = l.lock().unwrap().paquetes.clone();
            let p = hay.into_iter().filter(|p| !p.is_empty());
            cerrar_todo(a.clone(), w.clone(), p.collect());
        } else if let Some(f) = android::frenos(&a).get(n as usize - 1) {
            android::pagina(&a, f.0);
        }
    });

    let visto = RefCell::default();
    mirar_diseno(&ui, &afuera, &visto);
    let (l, m, g) = (lista.clone(), museo.clone(), guardado.clone());
    poner_hora(&ui);
    let (reloj, w, a) = (slint::Timer::default(), ui.as_weak(), app.clone());
    reloj.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(2),
        move || {
            let ui = w.unwrap();
            poner_hora(&ui);
            mirar_diseno(&ui, &afuera, &visto);
            m.mirar(&ui, &afuera, &g);
            contar_apps(&afuera, &l.lock().unwrap());
            if ui.get_vista() == Vista::Arriba {
                poner_apagado(&ui, &a);
            }
            let hoy = obra_de_hoy(m.obras.borrow().len()) as i32;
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
    let cuantas = museo.obras.borrow().len();
    let guardada = museo.obras.borrow().iter().position(|o| o.id == g);
    let n = if g == "dia" {
        obra_de_hoy(cuantas)
    } else {
        // Hasta la 0.0.5 se guardaba el número
        guardada
            .or(g.parse().ok())
            .filter(|n| *n < cuantas)
            .unwrap_or(0)
    };
    ui.set_obra(n as i32);
    let obra = museo.una(n as i32).unwrap_or_default();
    poner_obra(ui.as_weak(), obra, museo.raiz.clone());
    ui.run().unwrap();
    // Android puede volver a llamar en el mismo proceso, y Slint arranca una sola vez
    std::process::exit(0);
}
