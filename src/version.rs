// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Saber si salió una versión nueva.
//!
//! Una vez al día le pregunta a GitHub cuál es la última publicada. No manda nada de la persona ni del equipo,
//! y no descarga ni instala: solo avisa, y la persona decide. Se apaga en los ajustes.

use crate::internet::{self, Tipo};
use crate::json::Json;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Dónde está la última versión, para quien quiera bajarla.
pub const PAGINA: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");
const PREGUNTA: &str = "https://api.github.com/repos/Peepklas/rustleen/releases/latest";
const CADA: Duration = Duration::from_secs(24 * 3600);
/// Si no hubo respuesta, se prueba de nuevo más tarde, sin insistir.
const REINTENTO: Duration = Duration::from_secs(3600);
/// Recién abierta la app hay cosas más urgentes que esto.
const AL_PARTIR: Duration = Duration::from_secs(45);
const TOPE: usize = 256 << 10;

struct Sabido {
    /// La que hay publicada, si es más nueva que esta.
    nueva: Option<String>,
    proxima: Instant,
}

static SABIDO: Mutex<Option<Sabido>> = Mutex::new(None);

/// La versión nueva que hay para bajar, si se sabe de una.
pub fn nueva() -> Option<String> {
    #[cfg(feature = "demo")]
    if let Ok(v) = std::env::var("DEMO_VERSION") {
        return mas_nueva(&v, env!("CARGO_PKG_VERSION")).then_some(v);
    }
    SABIDO.lock().ok()?.as_ref()?.nueva.clone()
}

/// Pregunta si ya toca, y llama a `aviso` si aparece una versión nueva.
pub fn consultar(quiere: bool, aviso: impl Fn() + Send + 'static) {
    static EN_CAMINO: AtomicBool = AtomicBool::new(false);
    if !quiere || cfg!(feature = "demo") {
        return;
    }
    let ahora = Instant::now();
    {
        let Ok(mut s) = SABIDO.lock() else { return };
        match s.as_ref() {
            None => return *s = Some(Sabido { nueva: None, proxima: ahora + AL_PARTIR }),
            Some(s) if ahora < s.proxima => return,
            _ => {}
        }
    }
    if EN_CAMINO.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        let publicada = internet::pedir_hasta(PREGUNTA, Tipo::Dato, TOPE).ok().and_then(|r| de_la_respuesta(&String::from_utf8_lossy(&r.datos)));
        let nueva = publicada.clone().filter(|p| mas_nueva(p, env!("CARGO_PKG_VERSION")));
        if let Ok(mut s) = SABIDO.lock() {
            // Si esta vez no hubo respuesta, vale lo que ya se sabía.
            let antes = s.take().and_then(|s| s.nueva);
            let espera = if publicada.is_some() { CADA } else { REINTENTO };
            let avisar = nueva.is_some() && nueva != antes;
            *s = Some(Sabido { nueva: nueva.or(antes), proxima: Instant::now() + espera });
            drop(s);
            if avisar {
                aviso();
            }
        }
        EN_CAMINO.store(false, Ordering::Relaxed);
    });
}

/// El número de la versión que anuncia GitHub. Los borradores y las de prueba no cuentan.
fn de_la_respuesta(texto: &str) -> Option<String> {
    let j = Json::leer(texto)?;
    let nombre = j.en("tag_name").texto()?.trim_start_matches('v');
    numeros(nombre).map(|_| nombre.to_string())
}

/// Los tres números de una versión. Algo que no sea "1.2.3" no es una versión de las que se publican.
fn numeros(v: &str) -> Option<[u32; 3]> {
    let mut partes = v.split('.');
    let n = [partes.next()?.parse().ok()?, partes.next()?.parse().ok()?, partes.next()?.parse().ok()?];
    partes.next().is_none().then_some(n)
}

fn mas_nueva(una: &str, que: &str) -> bool {
    matches!((numeros(una), numeros(que)), (Some(a), Some(b)) if a > b)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn compara_por_numeros_y_no_por_letras() {
        assert!(mas_nueva("1.10.0", "1.9.3") && mas_nueva("2.0.0", "1.99.99") && mas_nueva("1.1.1", "1.1.0"));
        assert!(!mas_nueva("1.1.0", "1.1.0") && !mas_nueva("1.0.9", "1.1.0"));
        // Lo que no es una versión publicada nunca gana.
        for rara in ["", "1.2", "1.2.3.4", "1.2.x", "2.0.0-beta", "v9.9.9", "-1.0.0", "99999999999.0.0"] {
            assert!(!mas_nueva(rara, "1.0.0"), "{rara}");
        }
    }

    #[test]
    fn lee_la_respuesta_de_github() {
        assert_eq!(de_la_respuesta(r#"{"url":"x","tag_name":"v1.2.0","draft":false}"#).as_deref(), Some("1.2.0"));
        for mala in ["", "no es json", "{}", r#"{"tag_name":7}"#, r#"{"tag_name":"prueba"}"#, r#"{"message":"API rate limit exceeded"}"#] {
            assert_eq!(de_la_respuesta(mala), None, "{mala}");
        }
    }

    #[test]
    fn la_pagina_es_la_del_proyecto() {
        assert_eq!(PAGINA, "https://github.com/Peepklas/rustleen/releases/latest");
        assert!(PREGUNTA.contains("/repos/Peepklas/rustleen/"));
    }
}
