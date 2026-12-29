//! Ferraria para la tele: primera prueba. Cuadro, hora y apps, sin reemplazar el inicio que ya hay.
#![cfg(any(target_os = "android", test))]

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
mod apps;
mod clima;
#[cfg(target_os = "android")]
mod diseno;
mod estante;
#[cfg(target_os = "android")]
mod obras;
#[cfg(target_os = "android")]
mod plataforma;
#[cfg(target_os = "android")]
mod tele;
#[cfg(target_os = "android")]
slint::include_modules!();
