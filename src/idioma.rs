// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Los idiomas de la app: español, inglés y portugués.
//!
//! En el código los textos van en español. `tr` los cambia por el del idioma elegido, que sale de
//! `idiomas/en.txt` o de `idiomas/pt.txt`. Lo que no esté ahí se muestra en español.
//!
//! Para agregar un texto se escribe en español dentro de `tr` y se agrega a los dos archivos.
//! Las pruebas avisan si falta en alguno, y también si en ellos quedó uno que ya nadie usa.

use std::fmt::Display;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};
use windows::Win32::Globalization::{GetLocaleInfoEx, GetUserDefaultUILanguage, LOCALE_IDATE};
use windows::core::PCWSTR;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Idioma {
    Es = 1,
    En = 2,
    Pt = 3,
}

impl Idioma {
    /// Como se escribe en los ajustes, y como se le pide a un servicio de internet.
    pub fn clave(self) -> &'static str {
        match self {
            Idioma::Es => "es",
            Idioma::En => "en",
            Idioma::Pt => "pt",
        }
    }
}

/// El que está puesto. Cero es que nadie ha elegido todavía: ahí vale el de Windows.
#[cfg_attr(test, allow(dead_code))]
static PUESTO: AtomicU8 = AtomicU8::new(0);

// En las pruebas cada hilo tiene el suyo, y parte en español: así una prueba no le cambia el idioma a otra.
#[cfg(test)]
thread_local!(static DE_PRUEBA: std::cell::Cell<Idioma> = const { std::cell::Cell::new(Idioma::Es) });

#[cfg(not(test))]
pub fn actual() -> Idioma {
    match PUESTO.load(Ordering::Relaxed) {
        1 => Idioma::Es,
        2 => Idioma::En,
        3 => Idioma::Pt,
        _ => {
            let i = de_windows();
            PUESTO.store(i as u8, Ordering::Relaxed);
            i
        }
    }
}

#[cfg(test)]
pub fn actual() -> Idioma {
    DE_PRUEBA.get()
}

/// Pone el idioma que dicen los ajustes: "es", "en", "pt" o, con cualquier otra cosa, el de Windows.
/// Devuelve si cambió.
#[cfg_attr(test, allow(dead_code))]
pub fn elegir(clave: &str) -> bool {
    let nuevo = match clave {
        "es" => Idioma::Es,
        "en" => Idioma::En,
        "pt" => Idioma::Pt,
        _ => de_windows(),
    };
    PUESTO.swap(nuevo as u8, Ordering::Relaxed) != nuevo as u8
}

/// El idioma en que la persona tiene Windows. Para los que no están, inglés.
fn de_windows() -> Idioma {
    #[cfg(feature = "demo")]
    match std::env::var("DEMO_IDIOMA").as_deref() {
        Ok("es") => return Idioma::Es,
        Ok("en") => return Idioma::En,
        Ok("pt") => return Idioma::Pt,
        _ => {}
    }
    // Los diez bits de abajo dicen el idioma, sin el país.
    match unsafe { GetUserDefaultUILanguage() } & 0x3FF {
        // Español. Y catalán, vasco y gallego, que se hablan junto a él.
        0x0A | 0x03 | 0x2D | 0x56 => Idioma::Es,
        0x16 => Idioma::Pt,
        _ => Idioma::En,
    }
}

/// El texto en el idioma elegido.
///
/// Algunos llevan al final, entre corchetes, de qué se trata: "Fondo [del widget]". Así un mismo texto en español
/// puede tener dos traducciones. Esa marca nunca se muestra.
pub fn tr(es: &str) -> &str {
    let idioma = actual();
    if idioma != Idioma::Es {
        let tabla = tabla(idioma);
        if let Ok(n) = tabla.binary_search_by(|par| par.0.cmp(es)) {
            return tabla[n].1;
        }
    }
    sin_marca(es)
}

fn sin_marca(es: &str) -> &str {
    match es.rfind(" [") {
        Some(n) if es.ends_with(']') => &es[..n],
        _ => es,
    }
}

/// Un texto con datos adentro: `tr_con("Cerrar las {n} ventanas", &[("n", &3)])`. Cada dato va a su lugar entre llaves.
///
/// Va así, y no con `format!`, porque en otro idioma los datos pueden ir en otro orden.
pub fn tr_con(es: &str, datos: &[(&str, &dyn Display)]) -> String {
    crate::datos::expandir(tr(es), |clave| datos.iter().find(|d| d.0 == clave).map(|d| d.1.to_string()))
}

/// Una cifra con decimales como se escribe en el idioma elegido: con coma en español y portugués, con punto en inglés.
pub fn cifra(con_punto: String) -> String {
    if actual() == Idioma::En { con_punto } else { con_punto.replace('.', ",") }
}

/// Si en las fechas con números el mes va antes que el día. En español y portugués, nunca. En inglés depende del
/// país, y se le pregunta a Windows.
pub fn mes_primero() -> bool {
    static EN_WINDOWS: OnceLock<bool> = OnceLock::new();
    actual() == Idioma::En
        && *EN_WINDOWS.get_or_init(|| {
            let mut orden = [0u16; 4];
            // "0" es mes, día y año; "1", día, mes y año; "2", año, mes y día.
            let largo = unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_IDATE, Some(&mut orden)) };
            largo < 2 || orden[0] != '1' as u16
        })
}

type Par = (&'static str, &'static str);

fn tabla(idioma: Idioma) -> &'static [Par] {
    static EN: OnceLock<Vec<Par>> = OnceLock::new();
    static PT: OnceLock<Vec<Par>> = OnceLock::new();
    match idioma {
        Idioma::Es => &[],
        Idioma::En => EN.get_or_init(|| leer(include_str!("idiomas/en.txt"))),
        Idioma::Pt => PT.get_or_init(|| leer(include_str!("idiomas/pt.txt"))),
    }
}

/// Cada línea es el texto en español, « = » y su traducción. Las que parten con # son comentarios.
fn leer(archivo: &'static str) -> Vec<Par> {
    let mut pares: Vec<Par> = archivo
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once(" = "))
        .map(|(es, otro)| (con_saltos(es.trim_end()), con_saltos(otro.trim_start())))
        .collect();
    pares.sort_unstable_by_key(|par| par.0);
    pares
}

/// En los archivos un salto de línea se escribe `\n`. Son pocos, y solo esos ocupan memoria aparte.
fn con_saltos(texto: &'static str) -> &'static str {
    if texto.contains("\\n") { Box::leak(texto.replace("\\n", "\n").into_boxed_str()) } else { texto }
}

/// Para las pruebas de otras partes: corre algo en otro idioma.
#[cfg(test)]
pub fn en<R>(idioma: Idioma, que: impl FnOnce() -> R) -> R {
    let antes = DE_PRUEBA.replace(idioma);
    let resultado = que();
    DE_PRUEBA.set(antes);
    resultado
}

/// Para las pruebas de otras partes: ¿está este texto en los dos archivos?
#[cfg(test)]
pub fn traducido(es: &str) -> bool {
    [Idioma::En, Idioma::Pt].iter().all(|i| tabla(*i).binary_search_by(|par| par.0.cmp(es)).is_ok())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::collections::BTreeSet;

    fn llaves(texto: &str) -> Vec<&str> {
        let mut todas: Vec<&str> = texto.split('{').skip(1).filter_map(|resto| resto.split_once('}')).map(|par| par.0).collect();
        todas.sort_unstable();
        todas
    }

    #[test]
    fn los_dos_archivos_traen_lo_mismo() {
        let (en, pt) = (tabla(Idioma::En), tabla(Idioma::Pt));
        assert!(en.len() > 300, "se leyeron solo {} textos", en.len());
        let claves = |t: &[Par]| t.iter().map(|par| par.0).collect::<Vec<_>>();
        for (cual, t) in [("en", en), ("pt", pt)] {
            assert!(t.windows(2).all(|w| w[0].0 != w[1].0), "{cual}.txt repite un texto: {:?}", t.windows(2).find(|w| w[0].0 == w[1].0).map(|w| w[0].0));
            for (es, otro) in t {
                assert!(!otro.is_empty(), "{cual}.txt: «{es}» quedó sin traducción");
                assert_eq!(llaves(es), llaves(otro), "{cual}.txt: «{es}» no lleva los mismos datos entre llaves");
                assert_eq!(es.matches('\n').count(), otro.matches('\n').count(), "{cual}.txt: «{es}» no lleva los mismos saltos de línea");
                assert_eq!(es.ends_with('…'), otro.ends_with('…'), "{cual}.txt: «{es}» y los puntos suspensivos");
            }
        }
        let (a, b) = (claves(en), claves(pt));
        let solo = |x: &[&str], y: &[&str]| x.iter().filter(|c| !y.contains(c)).map(|c| c.to_string()).collect::<Vec<_>>();
        assert_eq!((solo(&a, &b), solo(&b, &a)), (Vec::new(), Vec::new()), "a la izquierda, lo que falta en pt.txt; a la derecha, en en.txt");
    }

    #[test]
    fn se_cambia_y_lo_que_no_esta_queda_en_espanol() {
        assert_eq!(tr("Apariencia"), "Apariencia");
        assert_eq!(en(Idioma::En, || tr("Apariencia")), "Appearance");
        assert_eq!(en(Idioma::Pt, || tr("Apariencia")), "Aparência");
        assert_eq!(en(Idioma::En, || tr("Esto no está en ningún archivo")), "Esto no está en ningún archivo");
        assert_eq!(tr("Fondo [del widget]"), "Fondo");
        assert_eq!(en(Idioma::En, || tr("Fondo [del widget]")), "Background");
        assert_eq!(en(Idioma::En, || tr("Algo que no está [con marca]")), "Algo que no está");
        assert_eq!(tr("Un texto [con corchetes] al medio"), "Un texto [con corchetes] al medio");
    }

    #[test]
    fn los_datos_van_a_su_lugar_en_cualquier_orden() {
        assert_eq!(tr_con("Cerrar las {n} ventanas", &[("n", &3)]), "Cerrar las 3 ventanas");
        assert_eq!(en(Idioma::En, || tr_con("Cerrar las {n} ventanas", &[("n", &3)])), "Close all 3 windows");
        assert_eq!(tr_con("{b} antes que {a}, y {otro} queda", &[("a", &"uno"), ("b", &2.5)]), "2.5 antes que uno, y {otro} queda");
        assert_eq!(
            (cifra("6.3 MB".into()), en(Idioma::En, || cifra("6.3 MB".into())), en(Idioma::Pt, || cifra("6.3 MB".into()))),
            ("6,3 MB".into(), "6.3 MB".into(), "6,3 MB".into())
        );
        assert!(!mes_primero() && !en(Idioma::Pt, mes_primero));
    }

    /// Los textos que el código pasa por `tr` o por `tr_con`, tal como quedan al correr.
    fn usados(codigo: &str) -> Vec<String> {
        let mut lista = Vec::new();
        let mut resto = codigo;
        while let Some(n) = resto.find("tr(").into_iter().chain(resto.find("tr_con(")).min() {
            let antes = resto[..n].chars().next_back();
            resto = resto[n..].split_once('(').unwrap().1;
            // Entre el paréntesis y el texto puede haber un salto de línea. Y si no parte con comillas, no es un texto
            // sino un nombre que lo lleva.
            let Some(desde) = resto.trim_start().strip_prefix('"') else { continue };
            if antes.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                continue; // es otra función, que termina igual
            }
            let (mut texto, mut letras) = (String::new(), desde.chars());
            loop {
                match letras.next().expect("un texto sin cerrar") {
                    '"' => break,
                    '\\' => match letras.next() {
                        Some('n') => texto.push('\n'),
                        Some('"') => texto.push('"'),
                        Some('\\') => texto.push('\\'),
                        otra => panic!("en un texto de `tr` hay un «\\{otra:?}», que esta prueba no sabe leer"),
                    },
                    c => texto.push(c),
                }
            }
            lista.push(texto);
        }
        lista
    }

    fn el_codigo() -> Vec<(String, String)> {
        let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut archivos = Vec::new();
        for entrada in std::fs::read_dir(&carpeta).expect("no se pudo leer la carpeta del código") {
            let ruta = entrada.unwrap().path();
            if ruta.extension().is_some_and(|e| e == "rs") {
                archivos.push((ruta.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&ruta).unwrap()));
            }
        }
        assert!(archivos.len() > 40);
        archivos
    }

    #[test]
    fn todo_lo_que_pasa_por_tr_esta_en_los_dos_archivos() {
        let mut faltan = BTreeSet::new();
        for (archivo, codigo) in el_codigo() {
            // Lo de esta parte son ejemplos de las pruebas.
            let codigo = if archivo == "idioma.rs" { codigo.split("#[cfg(test)]\nmod pruebas").next().unwrap().to_string() } else { codigo };
            for texto in usados(&codigo) {
                if !traducido(&texto) {
                    faltan.insert(format!("{archivo}: {texto}"));
                }
            }
        }
        assert!(faltan.is_empty(), "faltan en en.txt o en pt.txt:\n{}", faltan.into_iter().collect::<Vec<_>>().join("\n"));
    }

    #[test]
    fn en_los_archivos_no_queda_nada_que_ya_no_se_use() {
        let codigo: String = el_codigo().into_iter().map(|a| a.1).collect();
        let sobran: Vec<&str> = tabla(Idioma::En)
            .iter()
            .map(|par| par.0)
            .filter(|es| !codigo.contains(&format!("\"{}\"", es.replace('\\', "\\\\").replace('\n', "\\n").replace('"', "\\\""))))
            .collect();
        assert!(sobran.is_empty(), "están en los archivos y nadie los usa:\n{}", sobran.join("\n"));
    }
}
