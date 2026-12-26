// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! De dónde sale el `{dato}` de un widget: una página de internet o un archivo del equipo.

use crate::idioma::{self, Idioma, tr};
use crate::internet;
use crate::json::Json;
use std::io::Read;
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct Leida {
    fuente: String,
    /// `None` mientras no se haya podido leer ni una vez.
    texto: Option<String>,
    cuando: Option<Instant>,
    en_camino: bool,
    fallo: bool,
}

static LEIDAS: Mutex<Vec<Leida>> = Mutex::new(Vec::new());

/// Un archivo del equipo se lee seguido, para que el widget cambie apenas se guarda.
const CADA_ARCHIVO: Duration = Duration::from_secs(5);
/// Lo más que se lee de un archivo: es para mostrar un dato, no un documento.
const TOPE: u64 = 1 << 20;

pub fn es_de_internet(fuente: &str) -> bool {
    fuente.contains("://")
}

/// Arregla una dirección escrita a la rápida: sin comillas, y con `https://` si parece una página.
pub fn completar(texto: &str) -> String {
    let t = texto.trim().trim_matches('"').trim();
    let (servidor, resto) = t.split_at(t.find(['/', '?']).unwrap_or(t.len()));
    let sano = |s: &str| s.chars().all(|c| c.is_alphanumeric() || ".-".contains(c));
    let final_de_pagina = |s: &str| s.rsplit_once('.').is_some_and(|(a, f)| !a.is_empty() && f.len() >= 2 && f.chars().all(|c| c.is_ascii_alphabetic()));
    let es_pagina = !es_de_internet(t) && !resto.is_empty() && sano(servidor) && final_de_pagina(servidor);
    if es_pagina { format!("https://{t}") } else { t.into() }
}

/// Lo que dice una fuente. Si toca leerla de nuevo, lo hace en otro hilo y por ahora entrega lo anterior.
pub fn valor(fuente: &str, ruta: &str, minutos: f32) -> String {
    let Ok(mut lista) = LEIDAS.lock() else { return "—".into() };
    let i = lista.iter().position(|l| l.fuente == fuente).unwrap_or_else(|| {
        lista.push(Leida { fuente: fuente.into(), texto: None, cuando: None, en_camino: false, fallo: false });
        lista.len() - 1
    });
    let l = &mut lista[i];
    let espera = match (es_de_internet(fuente), l.fallo) {
        (false, _) => CADA_ARCHIVO,
        (true, true) => Duration::from_secs(60),
        (true, false) => Duration::from_secs_f32(minutos.max(1.0) * 60.0),
    };
    if !l.en_camino && l.cuando.is_none_or(|c| c.elapsed() >= espera) {
        l.en_camino = true;
        let fuente = fuente.to_string();
        std::thread::spawn(move || {
            let nuevo = leer(&fuente);
            if let Ok(mut lista) = LEIDAS.lock()
                && let Some(l) = lista.iter_mut().find(|l| l.fuente == fuente)
            {
                l.fallo = nuevo.is_none();
                l.texto = nuevo.or(l.texto.take());
                l.cuando = Some(Instant::now());
                l.en_camino = false;
            }
        });
    }
    match &lista[i].texto {
        Some(t) => elegir(t, ruta).unwrap_or("—".into()),
        None if lista[i].en_camino => "…".into(),
        None => "—".into(),
    }
}

fn leer(fuente: &str) -> Option<String> {
    let bytes = if es_de_internet(fuente) {
        internet::pedir(fuente).ok()?
    } else {
        let mut bytes = Vec::new();
        std::fs::File::open(fuente).ok()?.take(TOPE).read_to_end(&mut bytes).ok()?;
        bytes
    };
    Some(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string())
}

/// La parte pedida de un JSON o, sin ruta, el texto tal cual.
fn elegir(texto: &str, ruta: &str) -> Option<String> {
    if ruta.is_empty() {
        let corto: String = texto.trim().chars().take(600).collect();
        return Some(corto);
    }
    match Json::leer(texto)?.camino(ruta) {
        Json::Texto(t) => Some(t.clone()),
        Json::Numero(n) => Some(con_separadores(*n)),
        Json::Logico(b) => Some(if *b { tr("Sí") } else { tr("No") }.into()),
        _ => None,
    }
}

/// 1004.327 → "1.004", 0.9213 → "0,92", 7 → "7". En inglés el punto y la coma van al revés.
fn con_separadores(n: f64) -> String {
    let (miles, decimal) = if idioma::actual() == Idioma::En { (',', ".") } else { ('.', ",") };
    let decimales = if n.fract() == 0.0 || n.abs() >= 1000.0 { 0 } else { 2 };
    let texto = format!("{:.decimales$}", n.abs());
    let (entero, resto) = texto.split_once('.').unwrap_or((&texto, ""));
    let mut con_puntos = String::new();
    for (i, c) in entero.chars().enumerate() {
        if i > 0 && (entero.len() - i) % 3 == 0 {
            con_puntos.push(miles);
        }
        con_puntos.push(c);
    }
    format!("{}{con_puntos}{}{resto}", if n < 0.0 { "-" } else { "" }, if resto.is_empty() { "" } else { decimal })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn elige_la_parte_pedida() {
        let j = r#"{"rates":{"CLP":1004.326711,"EUR":0.9213},"serie":[{"valor":7,"dia":"hoy"}]}"#;
        let e = |r: &str| elegir(j, r);
        assert_eq!(
            [e("rates.CLP"), e("rates.EUR"), e("serie.0.valor"), e("serie.0.dia"), e("no.esta")],
            [Some("1.004".into()), Some("0,92".into()), Some("7".into()), Some("hoy".into()), None]
        );
        assert_eq!(elegir("  hola\n", ""), Some("hola".into()));
        assert_eq!([con_separadores(-1234567.0), con_separadores(999.5)], ["-1.234.567", "999,50"]);
        assert_eq!(idioma::en(Idioma::En, || [con_separadores(-1234567.0), con_separadores(999.5)]), ["-1,234,567", "999.50"]);
    }

    #[test]
    fn completa_las_direcciones() {
        let casos = [
            ("open.er-api.com/v6/latest/USD", "https://open.er-api.com/v6/latest/USD"),
            (" http://a.cl/x ", "http://a.cl/x"),
            ("\"C:\\mis datos\\ventas.txt\"", "C:\\mis datos\\ventas.txt"),
            ("\\\\servidor.local\\x.txt", "\\\\servidor.local\\x.txt"),
            ("ventas.txt", "ventas.txt"),
            ("", ""),
        ];
        for (escrito, queda) in casos {
            assert_eq!(completar(escrito), queda);
        }
    }

    #[test]
    fn lee_un_archivo() {
        let ruta = std::env::temp_dir().join("rustleen_prueba.txt").display().to_string();
        std::fs::write(&ruta, "del archivo").unwrap();
        valor(&ruta, "", 60.0);
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(valor(&ruta, "", 60.0), "del archivo");
        let _ = std::fs::remove_file(ruta);
    }
}
