//! Lo que se le pide a Android: qué apps hay y abrir una.
use crate::{apps, App};
use android_activity::AndroidApp;
use jni::objects::{JClass, JObject, JString, JValue};
use jni::{errors::Result, JNIEnv, JavaVM};

pub const AJUSTES: &str = "com.android.tv.settings";

fn con<T>(app: &AndroidApp, f: impl FnOnce(&mut JNIEnv, &JObject) -> Result<T>) -> Option<T> {
    // SAFETY: los dos punteros los da Android y valen mientras viva la app
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
    let actividad = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let mut e = vm.attach_current_thread().ok()?;
    let r = f(&mut e, &actividad);
    if r.is_err() && e.exception_check().unwrap_or(false) {
        let _ = e.exception_describe();
        let _ = e.exception_clear();
    }
    r.ok()
}

fn texto(e: &mut JNIEnv, o: JObject) -> Result<String> {
    let s = e
        .call_method(&o, "toString", "()Ljava/lang/String;", &[])?
        .l()?;
    Ok(e.get_string(&JString::from(s))?.into())
}

fn instaladas(
    e: &mut JNIEnv,
    act: &JObject,
    sabidas: &[(String, String)],
) -> Result<Vec<(String, String)>> {
    let pm = e
        .call_method(
            act,
            "getPackageManager",
            "()Landroid/content/pm/PackageManager;",
            &[],
        )?
        .l()?;
    let propia = e
        .call_method(act, "getPackageName", "()Ljava/lang/String;", &[])?
        .l()?;
    let propia = texto(e, propia)?;
    let accion = e.new_string("android.intent.action.MAIN")?;
    let que = e.new_object(
        "android/content/Intent",
        "(Ljava/lang/String;)V",
        &[JValue::Object(&accion)],
    )?;
    let cat = e.new_string("android.intent.category.LEANBACK_LAUNCHER")?;
    e.call_method(
        &que,
        "addCategory",
        "(Ljava/lang/String;)Landroid/content/Intent;",
        &[JValue::Object(&cat)],
    )?;
    let lista = e
        .call_method(
            &pm,
            "queryIntentActivities",
            "(Landroid/content/Intent;I)Ljava/util/List;",
            &[JValue::Object(&que), JValue::Int(0)],
        )?
        .l()?;
    let mut r: Vec<(String, String)> = Vec::new();
    for i in 0..e.call_method(&lista, "size", "()I", &[])?.i()? {
        // Cada vuelta suelta lo suyo
        let una = e.with_local_frame(16, |e| -> Result<_> {
            let x = e
                .call_method(&lista, "get", "(I)Ljava/lang/Object;", &[JValue::Int(i)])?
                .l()?;
            let info = e
                .get_field(&x, "activityInfo", "Landroid/content/pm/ActivityInfo;")?
                .l()?;
            let paquete = e
                .get_field(&info, "packageName", "Ljava/lang/String;")?
                .l()?;
            let paquete = texto(e, paquete)?;
            // Leer el nombre obliga a Android a abrir la app entera: sólo si no la conocemos
            if apps::TODAS.iter().any(|c| c.paquete == paquete) {
                return Ok((paquete, String::new()));
            }
            if let Some(x) = sabidas.iter().find(|x| x.0 == paquete) {
                return Ok(x.clone());
            }
            let nombre = e
                .call_method(
                    &x,
                    "loadLabel",
                    "(Landroid/content/pm/PackageManager;)Ljava/lang/CharSequence;",
                    &[JValue::Object(&pm)],
                )?
                .l()?;
            Ok((paquete, texto(e, nombre)?))
        })?;
        if una.0 != propia && !r.iter().any(|x| x.0 == una.0) {
            r.push(una);
        }
    }
    Ok(r)
}

/// Paquete y nombre de cada app. Tarda: Android abre las que no conocemos para leerles el nombre
pub fn hay(app: &AndroidApp, sabidas: &[(String, String)]) -> Option<Vec<(String, String)>> {
    con(app, |e, act| instaladas(e, act, sabidas))
}

/// Primero las conocidas, en su orden; después el resto, con su nombre
pub fn caras(hay: Vec<(String, String)>) -> Vec<(String, App)> {
    let mut r = Vec::new();
    for c in apps::TODAS {
        if c.paquete == AJUSTES || hay.iter().any(|x| x.0 == c.paquete) {
            let cara = App {
                nombre: c.nombre.into(),
                trazo: c.trazo.into(),
                texto: c.texto.into(),
                lado: c.lado,
                ..Default::default()
            };
            r.push((c.paquete.to_string(), cara));
        }
    }
    for (paquete, nombre) in hay {
        if !r.iter().any(|x| x.0 == paquete) {
            let nombre = slint::SharedString::from(nombre);
            let cara = App {
                nombre: nombre.clone(),
                trazo: "".into(),
                // Una palabra larga no entra a 23: se achica para no cortarla
                lado: if nombre.split(' ').any(|p| p.chars().count() > 10) {
                    19.0
                } else {
                    0.0
                },
                texto: nombre,
                ..Default::default()
            };
            r.push((paquete, cara));
        }
    }
    r
}

pub fn abrir(app: &AndroidApp, paquete: &str) -> bool {
    con(app, |e, act| {
        let que = if paquete == AJUSTES {
            let a = e.new_string("android.settings.SETTINGS")?;
            e.new_object(
                "android/content/Intent",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&a)],
            )?
        } else {
            let pm = e
                .call_method(
                    act,
                    "getPackageManager",
                    "()Landroid/content/pm/PackageManager;",
                    &[],
                )?
                .l()?;
            let p = e.new_string(paquete)?;
            e.call_method(
                &pm,
                "getLeanbackLaunchIntentForPackage",
                "(Ljava/lang/String;)Landroid/content/Intent;",
                &[JValue::Object(&p)],
            )?
            .l()?
        };
        if que.is_null() {
            return Ok(false);
        }
        e.call_method(
            act,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[JValue::Object(&que)],
        )?;
        Ok(true)
    })
    .unwrap_or(false)
}

const USUARIO: &str = "com.tcl.usercenter";
const GOOGLE: &str = "com.google.android.tvlauncher";
const GUARDIA: &str = "com.tcl.guard";

/// Lo que la tele suele volver a prender, y si ahora está frenado. Lo que no está instalado no aparece.
pub fn frenos(app: &AndroidApp) -> Vec<(&'static str, &'static str, bool)> {
    const TODOS: [(&str, &str); 3] = [
        (USUARIO, "Cuenta de TCL"),
        (GOOGLE, "Inicio de Google"),
        (GUARDIA, "Optimizador de TCL"),
    ];
    let uno = |p: &'static str, n| {
        con(app, |e, act| {
            let pm = gestor(e, act)?;
            let j = e.new_string(p)?;
            // 512: que cuente también las frenadas
            let i = e
                .call_method(
                    &pm,
                    "getApplicationInfo",
                    "(Ljava/lang/String;I)Landroid/content/pm/ApplicationInfo;",
                    &[JValue::Object(&j), JValue::Int(512)],
                )?
                .l()?;
            Ok((p, n, !e.get_field(&i, "enabled", "Z")?.z()?))
        })
    };
    TODOS.iter().filter_map(|(p, n)| uno(p, *n)).collect()
}

fn gestor<'a>(e: &mut JNIEnv<'a>, act: &JObject) -> Result<JObject<'a>> {
    e.call_method(
        act,
        "getPackageManager",
        "()Landroid/content/pm/PackageManager;",
        &[],
    )?
    .l()
}

fn ir<'a>(e: &mut JNIEnv<'a>, act: &JObject, accion: &str, uri: &JObject) -> Result<bool> {
    let a = e.new_string(accion)?;
    let i = e.new_object(
        "android/content/Intent",
        "(Ljava/lang/String;Landroid/net/Uri;)V",
        &[JValue::Object(&a), JValue::Object(uri)],
    )?;
    e.call_method(
        act,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[JValue::Object(&i)],
    )?;
    Ok(true)
}

fn sobre(app: &AndroidApp, accion: &str, paquete: &str) -> bool {
    con(app, |e, act| {
        let t = e.new_string(format!("package:{paquete}"))?;
        let uri = e
            .call_static_method(
                "android/net/Uri",
                "parse",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[JValue::Object(&t)],
            )?
            .l()?;
        ir(e, act, accion, &uri)
    })
    .unwrap_or(false)
}

/// La página de una app en los ajustes de la tele, donde se la puede detener
pub fn pagina(app: &AndroidApp, paquete: &str) -> bool {
    sobre(
        app,
        "android.settings.APPLICATION_DETAILS_SETTINGS",
        paquete,
    )
}

/// Pide desinstalar una app. La tele pregunta antes.
pub fn desinstalar(app: &AndroidApp, paquete: &str) -> bool {
    sobre(app, "android.intent.action.DELETE", paquete)
}

/// Si vino con la tele: esas no se pueden desinstalar
pub fn de_fabrica(app: &AndroidApp, paquete: &str) -> bool {
    con(app, |e, act| {
        let pm = gestor(e, act)?;
        let j = e.new_string(paquete)?;
        let i = e
            .call_method(
                &pm,
                "getApplicationInfo",
                "(Ljava/lang/String;I)Landroid/content/pm/ApplicationInfo;",
                &[JValue::Object(&j), JValue::Int(0)],
            )?
            .l()?;
        // 1: FLAG_SYSTEM
        Ok(e.get_field(&i, "flags", "I")?.i()? & 1 != 0)
    })
    .unwrap_or(true)
}

fn servicio<'a>(e: &mut JNIEnv<'a>, act: &JObject, cual: &str) -> Result<JObject<'a>> {
    let n = e.new_string(cual)?;
    e.call_method(
        act,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&n)],
    )?
    .l()
}

/// Pasa a una entrada HDMI, contando desde 0
pub fn hdmi(app: &AndroidApp, cual: usize) -> bool {
    const TIPO_HDMI: i32 = 1007;
    con(app, |e, act| {
        let tv = servicio(e, act, "tv_input")?;
        let lista = e
            .call_method(&tv, "getTvInputList", "()Ljava/util/List;", &[])?
            .l()?;
        let mut ids = Vec::new();
        for i in 0..e.call_method(&lista, "size", "()I", &[])?.i()? {
            let x = e
                .call_method(&lista, "get", "(I)Ljava/lang/Object;", &[JValue::Int(i)])?
                .l()?;
            if e.call_method(&x, "getType", "()I", &[])?.i()? == TIPO_HDMI {
                let id = e
                    .call_method(&x, "getId", "()Ljava/lang/String;", &[])?
                    .l()?;
                ids.push(texto(e, id)?);
            }
        }
        // El número de la entrada crece con el enchufe: HDMI 1 es la más baja
        ids.sort();
        let Some(id) = ids.get(cual) else {
            return Ok(false);
        };
        let id = e.new_string(id)?;
        let uri = e
            .call_static_method(
                "android/media/tv/TvContract",
                "buildChannelUriForPassthroughInput",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[JValue::Object(&id)],
            )?
            .l()?;
        ir(e, act, "android.intent.action.VIEW", &uri)
    })
    .unwrap_or(false)
}

/// Cierra lo que quedó de fondo. Android no toca lo que está sonando ni lo que se ve.
pub fn cerrar(app: &AndroidApp, paquetes: &[String]) {
    con(app, |e, act| {
        let am = servicio(e, act, "activity")?;
        for p in paquetes {
            let j = e.new_string(p)?;
            e.call_method(
                &am,
                "killBackgroundProcesses",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&j)],
            )?;
        }
        Ok(())
    });
}

pub fn zona(app: &AndroidApp) -> Option<String> {
    con(app, |e, _| {
        let z = e
            .call_static_method(
                "java/util/TimeZone",
                "getDefault",
                "()Ljava/util/TimeZone;",
                &[],
            )?
            .l()?;
        let id = e
            .call_method(&z, "getID", "()Ljava/lang/String;", &[])?
            .l()?;
        texto(e, id)
    })
}

/// Un pedido por internet con lo que ya trae Android: ahorra sumar una librería de cifrado
pub fn pedir(app: &AndroidApp, url: &str) -> Option<String> {
    con(app, |e, _| {
        let u = e.new_string(url)?;
        let u = e.new_object(
            "java/net/URL",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&u)],
        )?;
        let c = e
            .call_method(&u, "openConnection", "()Ljava/net/URLConnection;", &[])?
            .l()?;
        e.call_method(&c, "setConnectTimeout", "(I)V", &[JValue::Int(10_000)])?;
        e.call_method(&c, "setReadTimeout", "(I)V", &[JValue::Int(10_000)])?;
        let entra = e
            .call_method(&c, "getInputStream", "()Ljava/io/InputStream;", &[])?
            .l()?;
        let lee = e.new_object(
            "java/util/Scanner",
            "(Ljava/io/InputStream;)V",
            &[JValue::Object(&entra)],
        )?;
        // Hasta el final, de una vez
        let fin = e.new_string("\\A")?;
        e.call_method(
            &lee,
            "useDelimiter",
            "(Ljava/lang/String;)Ljava/util/Scanner;",
            &[JValue::Object(&fin)],
        )?;
        let t = e
            .call_method(&lee, "next", "()Ljava/lang/String;", &[])?
            .l()?;
        let t = texto(e, t)?;
        e.call_method(&lee, "close", "()V", &[])?;
        Ok(t)
    })
}

/// El servicio que apaga (android/java/Apagador.java). Su clase la encuentra el cargador de la app, no el del hilo.
fn apagador<'a>(e: &mut JNIEnv<'a>, act: &JObject) -> Result<JClass<'a>> {
    let c = e
        .call_method(act, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
        .l()?;
    let n = e.new_string("com.rsebgarcia.ferraria.tele.Apagador")?;
    let k = e.call_method(
        &c,
        "loadClass",
        "(Ljava/lang/String;)Ljava/lang/Class;",
        &[JValue::Object(&n)],
    )?;
    Ok(k.l()?.into())
}

/// Si está dado el permiso, y los minutos que faltan para apagarse (0 = no se pidió)
pub fn apagado(app: &AndroidApp) -> (bool, i32) {
    con(app, |e, act| {
        let k = apagador(e, act)?;
        let listo = e.call_static_method(&k, "listo", "()Z", &[])?.z()?;
        Ok((listo, e.call_static_method(&k, "faltan", "()I", &[])?.i()?))
    })
    .unwrap_or_default()
}

pub fn apagar_en(app: &AndroidApp, minutos: i32) {
    con(app, |e, act| {
        let k = apagador(e, act)?;
        e.call_static_method(&k, "en", "(I)V", &[JValue::Int(minutos)])?;
        Ok(())
    });
}

pub fn apagar(app: &AndroidApp) -> bool {
    con(app, |e, act| {
        let k = apagador(e, act)?;
        e.call_static_method(&k, "apagar", "()Z", &[])?.z()
    })
    .unwrap_or(false)
}

/// Abre los ajustes y dice cómo llegar al permiso. Lo da la persona, a mano.
pub fn pedir_permiso(app: &AndroidApp) -> bool {
    con(app, |e, act| {
        let k = apagador(e, act)?;
        e.call_static_method(
            &k,
            "pista",
            "(Landroid/content/Context;)V",
            &[JValue::Object(act)],
        )?;
        ir(e, act, "android.settings.SETTINGS", &JObject::null())
    })
    .unwrap_or(false)
}
