//! El puente entre Android y Slint, dibujando con la placa de video (OpenGL ES y FemtoVG).
//! El que trae Slint usa Skia, que no se publica para televisores de 32 bits.
use android_activity::input::{InputEvent, KeyAction, Keycode};
use android_activity::{AndroidApp, AndroidAppWaker, InputStatus, MainEvent, PollEvent};
use i_slint_renderer_femtovg::opengl::OpenGLInterface;
use i_slint_renderer_femtovg::{
    opengl::OpenGLBackend, FemtoVGOpenGLRendererExt, FemtoVGRenderer, FemtoVGRendererExt,
};
use slint::platform::{
    EventLoopProxy, Key, Platform, PlatformError, Renderer, WindowAdapter, WindowEvent,
};
use slint::{EventLoopError, PhysicalSize, Window};
use std::cell::{Cell, RefCell};
use std::ffi::{c_char, c_void, CStr};
use std::num::NonZeroU32;
use std::ptr::null_mut;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Fallo = Box<dyn std::error::Error + Send + Sync>;

#[link(name = "EGL")]
extern "C" {
    fn eglGetDisplay(d: *mut c_void) -> *mut c_void;
    fn eglInitialize(d: *mut c_void, a: *mut i32, b: *mut i32) -> u32;
    fn eglChooseConfig(
        d: *mut c_void,
        a: *const i32,
        c: *mut *mut c_void,
        n: i32,
        r: *mut i32,
    ) -> u32;
    fn eglCreateContext(
        d: *mut c_void,
        c: *mut c_void,
        s: *mut c_void,
        a: *const i32,
    ) -> *mut c_void;
    fn eglCreateWindowSurface(
        d: *mut c_void,
        c: *mut c_void,
        w: *mut c_void,
        a: *const i32,
    ) -> *mut c_void;
    fn eglMakeCurrent(d: *mut c_void, s: *mut c_void, r: *mut c_void, c: *mut c_void) -> u32;
    fn eglSwapBuffers(d: *mut c_void, s: *mut c_void) -> u32;
    fn eglDestroySurface(d: *mut c_void, s: *mut c_void) -> u32;
    fn eglDestroyContext(d: *mut c_void, c: *mut c_void) -> u32;
    fn eglGetProcAddress(n: *const c_char) -> *const c_void;
    fn eglGetError() -> i32;
}

struct Lienzo {
    d: *mut c_void,
    s: *mut c_void,
    c: *mut c_void,
    // Android la mantiene viva mientras la tengamos
    _ventana: android_activity::ndk::native_window::NativeWindow,
}

impl Lienzo {
    fn nuevo(ventana: android_activity::ndk::native_window::NativeWindow) -> Result<Self, Fallo> {
        const NADA: i32 = 0x3038;
        // Color de 8 bits, plantilla para los bordes suaves, ventana y OpenGL ES 2 o más
        const PIDE: [i32; 13] = [
            0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3026, 8, 0x3033, 4, 0x3040, 4, NADA,
        ];
        // SAFETY: llamadas de EGL con punteros que ella misma devuelve, revisados uno por uno
        unsafe {
            let falla = |que: &str| -> Fallo { format!("{que}: {:#x}", eglGetError()).into() };
            let d = eglGetDisplay(null_mut());
            if eglInitialize(d, null_mut(), null_mut()) == 0 {
                return Err(falla("eglInitialize"));
            }
            let (mut cfg, mut n) = (null_mut(), 0);
            if eglChooseConfig(d, PIDE.as_ptr(), &mut cfg, 1, &mut n) == 0 || n < 1 {
                return Err(falla("eglChooseConfig"));
            }
            let c = eglCreateContext(d, cfg, null_mut(), [0x3098, 2, NADA].as_ptr());
            if c.is_null() {
                return Err(falla("eglCreateContext"));
            }
            let s = eglCreateWindowSurface(d, cfg, ventana.ptr().as_ptr().cast(), [NADA].as_ptr());
            if s.is_null() {
                let f = falla("eglCreateWindowSurface");
                eglDestroyContext(d, c);
                return Err(f);
            }
            let yo = Self {
                d,
                s,
                c,
                _ventana: ventana,
            };
            // El motor le pregunta la versión a OpenGL apenas lo recibe
            yo.ensure_current()?;
            Ok(yo)
        }
    }
}

impl Drop for Lienzo {
    fn drop(&mut self) {
        // SAFETY: son los que creó `nuevo`, y nadie más los usa
        unsafe {
            eglMakeCurrent(self.d, null_mut(), null_mut(), null_mut());
            eglDestroySurface(self.d, self.s);
            eglDestroyContext(self.d, self.c);
        }
    }
}

// SAFETY: las direcciones salen de EGL tal cual
unsafe impl OpenGLInterface for Lienzo {
    fn ensure_current(&self) -> Result<(), Fallo> {
        match unsafe { eglMakeCurrent(self.d, self.s, self.s, self.c) } {
            0 => Err("eglMakeCurrent".into()),
            _ => Ok(()),
        }
    }
    fn swap_buffers(&self) -> Result<(), Fallo> {
        match unsafe { eglSwapBuffers(self.d, self.s) } {
            0 => Err("eglSwapBuffers".into()),
            _ => Ok(()),
        }
    }
    fn resize(&self, _: NonZeroU32, _: NonZeroU32) -> Result<(), Fallo> {
        Ok(())
    }
    fn get_proc_address(&self, name: &CStr) -> *const c_void {
        unsafe { eglGetProcAddress(name.as_ptr()) }
    }
}

struct Ventana {
    window: Window,
    motor: FemtoVGRenderer<OpenGLBackend>,
    medida: Cell<PhysicalSize>,
    hay: Cell<bool>,
    pide: Cell<bool>,
    /// Cuadros que faltan para avisar que la pantalla ya está puesta
    faltan: Cell<u8>,
}

impl WindowAdapter for Ventana {
    fn window(&self) -> &Window {
        &self.window
    }
    fn size(&self) -> PhysicalSize {
        self.medida.get()
    }
    fn renderer(&self) -> &dyn Renderer {
        &self.motor
    }
    fn request_redraw(&self) {
        self.pide.set(true);
    }
}

impl Ventana {
    fn medir(&self, app: &AndroidApp) {
        let Some(w) = app.native_window() else {
            return;
        };
        let m = PhysicalSize::new(w.width().max(1) as u32, w.height().max(1) as u32);
        self.medida.set(m);
        let scale_factor = m.width as f32 / 1280.0;
        self.window
            .dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor });
        self.window.dispatch_event(WindowEvent::Resized {
            size: m.to_logical(scale_factor),
        });
        self.pide.set(true);
    }
}

type Tarea = Box<dyn FnOnce() + Send>;

struct Cola {
    tareas: Arc<Mutex<Vec<Tarea>>>,
    avisa: AndroidAppWaker,
}

impl EventLoopProxy for Cola {
    fn quit_event_loop(&self) -> Result<(), EventLoopError> {
        Ok(())
    }
    fn invoke_from_event_loop(&self, t: Tarea) -> Result<(), EventLoopError> {
        self.tareas.lock().unwrap().push(t);
        self.avisa.wake();
        Ok(())
    }
}

struct Tele {
    app: AndroidApp,
    ventana: Rc<Ventana>,
    tareas: Arc<Mutex<Vec<Tarea>>>,
    al_volver: RefCell<Box<dyn Fn()>>,
}

impl Platform for Tele {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.ventana.clone())
    }
    fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> {
        Some(Box::new(Cola {
            tareas: self.tareas.clone(),
            avisa: self.app.create_waker(),
        }))
    }
    fn run_event_loop(&self) -> Result<(), PlatformError> {
        let v = &self.ventana;
        let mut fin = false;
        while !fin {
            let mut espera = slint::platform::duration_until_next_timer_update();
            // Con algo en movimiento no espera: el ritmo lo marca la pantalla al mostrar el cuadro
            if v.hay.get() && (v.pide.get() || v.window.has_active_animations()) {
                espera = Some(Duration::ZERO);
            }
            let mut fallo = None;
            self.app.poll_events(espera, |e| {
                let PollEvent::Main(e) = e else {
                    return;
                };
                match e {
                    MainEvent::InitWindow { .. } => {
                        let puesto = self.app.native_window().ok_or("sin ventana".into());
                        match puesto.and_then(Lienzo::nuevo).and_then(|l| {
                            self.ventana
                                .motor
                                .set_opengl_context(l)
                                .map_err(|e| e.to_string().into())
                        }) {
                            Ok(()) => {
                                v.hay.set(true);
                                // Al soltar la placa, el motor olvida qué textos midió y no los vuelve a medir
                                // si cambian (el reloj salía cortado). Otra escala, un momento, lo obliga.
                                v.window.dispatch_event(WindowEvent::ScaleFactorChanged {
                                    scale_factor: 0.5,
                                });
                                v.medir(&self.app);
                            }
                            Err(e) => fallo = Some(e),
                        }
                    }
                    // Con otra app adelante se suelta todo lo de la placa: esa memoria la usa la otra
                    MainEvent::TerminateWindow { .. } => {
                        v.hay.set(false);
                        let _ = v.motor.clear_graphics_context();
                    }
                    MainEvent::WindowResized { .. }
                    | MainEvent::ContentRectChanged { .. }
                    | MainEvent::ConfigChanged { .. } => v.medir(&self.app),
                    MainEvent::RedrawNeeded { .. } => v.pide.set(true),
                    MainEvent::GainedFocus => {
                        v.window
                            .dispatch_event(WindowEvent::WindowActiveChanged(true));
                    }
                    MainEvent::LostFocus => {
                        v.window
                            .dispatch_event(WindowEvent::WindowActiveChanged(false));
                    }
                    // Volver a cargar los gráficos traba un instante: se anima recién después
                    MainEvent::Resume { .. } => {
                        v.faltan.set(3);
                        v.pide.set(true);
                    }
                    MainEvent::Destroy => fin = true,
                    _ => {}
                }
            });
            if let Some(f) = fallo {
                return Err(PlatformError::Other(f.to_string()));
            }
            self.teclas();
            let tareas = std::mem::take(&mut *self.tareas.lock().unwrap());
            for t in tareas {
                t();
            }
            slint::platform::update_timers_and_animations();
            if v.hay.get() && (v.pide.replace(false) || v.window.has_active_animations()) {
                v.motor.render()?;
                match v.faltan.get() {
                    0 => {}
                    1 => {
                        v.faltan.set(0);
                        (self.al_volver.borrow())();
                    }
                    n => {
                        v.faltan.set(n - 1);
                        v.pide.set(true);
                    }
                }
            }
        }
        Ok(())
    }
}

impl Tele {
    fn teclas(&self) {
        let Ok(mut hay) = self.app.input_events_iter() else {
            return;
        };
        while hay.next(|e| {
            let InputEvent::KeyEvent(k) = e else {
                return InputStatus::Unhandled;
            };
            let text = match k.key_code() {
                Keycode::DpadUp => Key::UpArrow,
                Keycode::DpadDown => Key::DownArrow,
                Keycode::DpadLeft => Key::LeftArrow,
                Keycode::DpadRight => Key::RightArrow,
                Keycode::DpadCenter | Keycode::Enter | Keycode::NumpadEnter => Key::Return,
                Keycode::Back | Keycode::Escape => Key::Escape,
                // El volumen y lo demás son de la tele
                _ => return InputStatus::Unhandled,
            }
            .into();
            self.ventana
                .window
                .dispatch_event(match (k.action(), k.repeat_count()) {
                    (KeyAction::Down, 0) => WindowEvent::KeyPressed { text },
                    (KeyAction::Down, _) => WindowEvent::KeyPressRepeated { text },
                    _ => WindowEvent::KeyReleased { text },
                });
            InputStatus::Handled
        }) {}
    }
}

pub fn arrancar(app: AndroidApp, al_volver: impl Fn() + 'static) {
    let ventana = Rc::new_cyclic(|yo: &Weak<Ventana>| Ventana {
        window: Window::new(yo.clone()),
        motor: FemtoVGRenderer::new_suspended(),
        medida: Cell::new(PhysicalSize::new(1280, 720)),
        hay: Cell::new(false),
        pide: Cell::new(false),
        faltan: Cell::new(0),
    });
    slint::platform::set_platform(Box::new(Tele {
        app,
        ventana,
        tareas: Arc::default(),
        al_volver: RefCell::new(Box::new(al_volver)),
    }))
    .expect("se arranca una sola vez");
}
