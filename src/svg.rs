// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Los logos que son un dibujo en SVG.
//!
//! Los dibuja Direct2D, que ya viene en Windows. Aquí solo se le deja el texto como él lo entiende: no
//! sabe de hojas de estilo, y hay cosas que mejor ni se le muestran.

use crate::etiquetas::{Pieza, piezas};
use crate::gpu;
use crate::lienzo::Imagen;
use std::collections::HashMap;
use std::ffi::c_void;
use std::fmt::Write;
use windows::Win32::Foundation::E_OUTOFMEMORY;
use windows::Win32::Graphics::Direct2D::Common::{D2D_SIZE_F, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT};
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_RENDER_TARGET_PROPERTIES, ID2D1DeviceContext5, ID2D1Factory,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Imaging::{CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory, WICBitmapCacheOnLoad};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{GUID, HRESULT, Interface, Result, s};

/// El dibujo completo dentro de un cuadrado de `lado` puntos.
pub fn dibujar(datos: &[u8], lado: i32) -> Option<Imagen> {
    let texto = preparar(&String::from_utf8_lossy(datos), lado)?;
    let i = con_direct2d(&texto, lado).ok()?;
    // Si traía algo que Direct2D no conoce, puede quedar en blanco.
    i.px.iter().any(|p| p >> 24 > 40).then_some(i)
}

type CrearFabrica = unsafe extern "system" fn(D2D1_FACTORY_TYPE, *const GUID, *const c_void, *mut *mut c_void) -> HRESULT;

fn con_direct2d(texto: &str, lado: i32) -> Result<Imagen> {
    unsafe {
        let crear: CrearFabrica = gpu::funcion("d2d1.dll", s!("D2D1CreateFactory"))?;
        let mut nueva = std::ptr::null_mut();
        crear(D2D1_FACTORY_TYPE_SINGLE_THREADED, &ID2D1Factory::IID, std::ptr::null(), &mut nueva).ok()?;
        let fabrica = ID2D1Factory::from_raw(nueva);
        let imagenes: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let mapa = imagenes.CreateBitmap(lado as u32, lado as u32, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)?;
        let como = D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        let hoja: ID2D1DeviceContext5 = fabrica.CreateWicBitmapRenderTarget(&mapa, &como)?.cast()?;
        let flujo = SHCreateMemStream(Some(texto.as_bytes())).ok_or(E_OUTOFMEMORY)?;
        let dibujo = hoja.CreateSvgDocument(&flujo, D2D_SIZE_F { width: lado as f32, height: lado as f32 })?;
        hoja.BeginDraw();
        hoja.Clear(None);
        hoja.DrawSvgDocument(&dibujo);
        hoja.EndDraw(None, None)?;
        let mut bytes = vec![0u8; (lado * lado * 4) as usize];
        mapa.CopyPixels(std::ptr::null(), lado as u32 * 4, &mut bytes)?;
        let px = bytes.chunks_exact(4).map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]])).collect();
        Ok(Imagen { ancho: lado, alto: lado, px })
    }
}

/// Lo que se puede decidir con un estilo. El resto no cambia nada en un logo.
const DE_ESTILO: [&str; 21] = [
    "fill",
    "fill-rule",
    "fill-opacity",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "stroke-dasharray",
    "stroke-dashoffset",
    "stroke-opacity",
    "opacity",
    "color",
    "display",
    "visibility",
    "clip-path",
    "clip-rule",
    "stop-color",
    "stop-opacity",
    "transform",
    "overflow",
];

/// Lo que se quita, con todo lo que tenga adentro.
const DE_MAS: [&str; 11] = ["style", "title", "desc", "metadata", "script", "filter", "mask", "text", "foreignObject", "animate", "animateTransform"];

/// Los que solo agrupan, y Direct2D no conoce.
const GRUPOS: [&str; 2] = ["switch", "a"];

/// El mismo dibujo, con los estilos puestos como atributos y del tamaño pedido.
fn preparar(texto: &str, lado: i32) -> Option<String> {
    let piezas = piezas(texto);
    if cuantas_dibuja(&piezas) > 2000 {
        return None;
    }
    let mut css = String::new();
    let mut en_estilo = false;
    for p in &piezas {
        match p {
            Pieza::Abre { nombre, .. } => en_estilo = *nombre == "style",
            Pieza::Texto(t) if en_estilo => css += t,
            _ => {}
        }
    }
    let reglas = reglas(&css);
    let mut sale = String::new();
    let mut abiertas: Vec<&str> = Vec::new();
    let mut quitando = 0;
    for p in piezas {
        match p {
            Pieza::Texto(_) => {}
            Pieza::Cierra if quitando > 0 => quitando -= 1,
            Pieza::Cierra => {
                if let Some(nombre) = abiertas.pop() {
                    let _ = write!(sale, "</{nombre}>");
                }
            }
            Pieza::Abre { y_cierra, .. } if quitando > 0 => quitando += usize::from(!y_cierra),
            Pieza::Abre { nombre, y_cierra, .. } if DE_MAS.contains(&nombre) || nombre.contains(':') => quitando += usize::from(!y_cierra),
            Pieza::Abre { nombre, atributos, y_cierra } => {
                let nombre = if GRUPOS.contains(&nombre) { "g" } else { nombre };
                if sale.is_empty() {
                    if nombre != "svg" {
                        return None;
                    }
                    let vista = vista(&atributos)?;
                    let _ = write!(
                        sale,
                        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{lado}" height="{lado}" viewBox="{vista}""#
                    );
                } else {
                    let _ = write!(sale, "<{nombre}");
                }
                let es_raiz = abiertas.is_empty();
                for (clave, valor) in con_estilos(nombre, &atributos, &reglas) {
                    if !es_raiz || DE_ESTILO.contains(&clave) {
                        let _ = write!(sale, r#" {clave}="{}""#, valor.replace('"', "&quot;"));
                    }
                }
                sale += if y_cierra { "/>" } else { ">" };
                if !y_cierra {
                    abiertas.push(nombre);
                }
            }
        }
    }
    // Un dibujo cortado a la mitad se cierra igual.
    while let Some(nombre) = abiertas.pop() {
        let _ = write!(sale, "</{nombre}>");
    }
    (!sale.is_empty()).then_some(sale)
}

/// Qué parte del plano muestra: la que dice o, si no, la de su tamaño.
fn vista(atributos: &[(&str, &str)]) -> Option<String> {
    let cual = |clave: &str| atributos.iter().find(|a| a.0 == clave).map(|a| a.1);
    let numeros = |t: &str| -> Vec<f32> { t.split([' ', ',', '\n', '\t']).filter_map(|n| n.trim().trim_end_matches("px").parse().ok()).collect() };
    if let Some(v) = cual("viewBox").map(numeros)
        && let [x, y, w, h] = v[..]
        && w > 0.0
        && h > 0.0
    {
        return Some(format!("{x} {y} {w} {h}"));
    }
    let medida = |clave| cual(clave).map(numeros).and_then(|n| n.first().copied()).filter(|n| *n > 0.0);
    Some(format!("0 0 {} {}", medida("width")?, medida("height")?))
}

/// Los atributos de una etiqueta después de aplicarle los estilos. Manda el de más peso, como en una página.
fn con_estilos<'a>(nombre: &str, atributos: &[(&'a str, &'a str)], reglas: &'a [Regla]) -> Vec<(&'a str, String)> {
    let mut lista: Vec<(&str, String)> = Vec::new();
    let mut poner = |clave: &'a str, valor: &str| {
        let valor = arreglar(valor);
        match lista.iter_mut().find(|a| a.0 == clave) {
            Some(a) => a.1 = valor,
            None => lista.push((clave, valor)),
        }
    };
    let cual = |clave: &str| atributos.iter().find(|a| a.0 == clave).map_or("", |a| a.1);
    for (clave, valor) in atributos {
        match *clave {
            "class" | "style" => {}
            // Así se escribía antes, y es como lo entiende Direct2D. Un logo no tiene por qué traer nada de afuera.
            "href" | "xlink:href" if es_de_adentro(valor) => poner("xlink:href", valor),
            "href" | "xlink:href" => {}
            c if c.contains(':') => {}
            c => poner(c, valor),
        }
    }
    let clases: Vec<&str> = cual("class").split_whitespace().collect();
    let mut le_tocan: Vec<&Regla> = reglas.iter().filter(|r| r.le_toca(nombre, &clases, cual("id"))).collect();
    le_tocan.sort_by_key(|r| r.peso());
    for (clave, valor) in le_tocan.iter().flat_map(|r| &r.pone) {
        poner(clave, valor);
    }
    for (clave, valor) in declaraciones(cual("style")) {
        poner(clave, valor);
    }
    for (clave, opacidad) in [("fill", "fill-opacity"), ("stroke", "stroke-opacity"), ("stop-color", "stop-opacity")] {
        let Some((i, c)) = lista.iter().enumerate().find(|a| a.1.0 == clave).and_then(|(i, a)| Some((i, color(&a.1)?))) else { continue };
        lista[i].1 = format!("#{:02x}{:02x}{:02x}", c.0[0], c.0[1], c.0[2]);
        if c.1 < 1.0 {
            lista.push((opacidad, format!("{:.3}", c.1)));
        }
    }
    lista
}

/// Si apunta a otra parte del mismo dibujo, o trae la imagen completa ahí mismo.
fn es_de_adentro(destino: &str) -> bool {
    let d = destino.trim_start();
    d.starts_with('#') || d.get(..11).is_some_and(|t| t.eq_ignore_ascii_case("data:image/"))
}

/// Cuántas partes terminaría dibujando, contando las que se repiten con `<use>`. Una que repite a otra que repite a
/// otra… crece tan rápido que un archivo muy chico puede ocupar al equipo por horas.
fn cuantas_dibuja(piezas: &[Pieza]) -> usize {
    // Por cada parte con nombre, y para el dibujo entero, cuáles usa. También cuenta lo que tiene adentro.
    let mut usa: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut abiertas: Vec<Option<&str>> = Vec::new();
    for p in piezas {
        match p {
            Pieza::Cierra => drop(abiertas.pop()),
            Pieza::Abre { nombre, atributos, y_cierra } => {
                let cual = |clave: &str| atributos.iter().find(|a| a.0 == clave).map(|a| a.1);
                let id = cual("id");
                if *nombre == "use" {
                    let otra = cual("href").or(cual("xlink:href")).map_or("", |d| d.trim().trim_start_matches('#'));
                    for quien in abiertas.iter().flatten().copied().chain(id).chain([""]) {
                        usa.entry(quien).or_default().push(otra);
                    }
                }
                if !y_cierra {
                    abiertas.push(id);
                }
            }
            Pieza::Texto(_) => {}
        }
    }
    fn contar<'a>(quien: &'a str, usa: &HashMap<&'a str, Vec<&'a str>>, listas: &mut HashMap<&'a str, usize>) -> usize {
        if let Some(n) = listas.get(quien) {
            return *n;
        }
        listas.insert(quien, usize::MAX); // si vuelve a aparecer antes de terminar, es que se usa a sí misma
        let n = usa.get(quien).into_iter().flatten().fold(1, |n: usize, otra| n.saturating_add(contar(otra, usa, listas)));
        listas.insert(quien, n);
        n
    }
    if usa.len() > 500 { usize::MAX } else { contar("", &usa, &mut HashMap::new()) }
}

/// Un color escrito de una forma que Direct2D no conoce, por partes: rojo, verde y azul, y su opacidad.
fn color(texto: &str) -> Option<([u8; 3], f32)> {
    let texto = texto.trim();
    if let Some(cifras) = texto.strip_prefix('#') {
        // Con la opacidad al final, como "#1234" o "#11223344".
        let largo = if cifras.len() == 4 { 1 } else { 2 };
        let parte = |i: usize| u8::from_str_radix(cifras.get(i * largo..(i + 1) * largo)?, 16).ok().map(|n| if largo == 1 { n * 17 } else { n });
        return (cifras.len() == largo * 4).then(|| Some(([parte(0)?, parte(1)?, parte(2)?], parte(3)? as f32 / 255.0)))?;
    }
    let (como, dentro) = texto.strip_suffix(')')?.split_once('(')?;
    let partes: Vec<&str> = dentro.split([',', ' ', '/']).filter(|p| !p.is_empty()).collect();
    let numero = |i: usize, entero: f32| {
        let p = partes.get(i)?;
        match p.strip_suffix('%') {
            Some(n) => n.parse::<f32>().ok().map(|n| n / 100.0 * entero),
            None => p.trim_end_matches("deg").parse().ok(),
        }
    };
    let opacidad = numero(3, 1.0).unwrap_or(1.0).clamp(0.0, 1.0);
    let rgb = match como.trim().to_ascii_lowercase().as_str() {
        "rgb" | "rgba" => [numero(0, 255.0)?, numero(1, 255.0)?, numero(2, 255.0)?],
        "hsl" | "hsla" => {
            let (tono, saturacion, luz) = (numero(0, 360.0)?, numero(1, 1.0)?, numero(2, 1.0)?);
            [0.0, 8.0, 4.0].map(|n| {
                let k = (n + tono / 30.0).rem_euclid(12.0);
                255.0 * (luz - saturacion * luz.min(1.0 - luz) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0))
            })
        }
        _ => return None,
    };
    Some((rgb.map(|c| c.round().clamp(0.0, 255.0) as u8), opacidad))
}

/// Lo que se escribe distinto y significa lo mismo.
fn arreglar(valor: &str) -> String {
    let v = valor.trim();
    if v.eq_ignore_ascii_case("currentcolor") {
        return "#000".into();
    }
    v.replace("url('", "url(").replace("url(\"", "url(").replace("url(&quot;", "url(").replace("')", ")").replace("\")", ")").replace("&quot;)", ")")
}

struct Regla {
    etiqueta: String,
    clases: Vec<String>,
    id: String,
    pone: Vec<(String, String)>,
}

impl Regla {
    fn le_toca(&self, nombre: &str, clases: &[&str], id: &str) -> bool {
        (self.etiqueta.is_empty() || self.etiqueta == nombre)
            && (self.id.is_empty() || self.id == id)
            && self.clases.iter().all(|c| clases.contains(&c.as_str()))
    }

    fn peso(&self) -> usize {
        usize::from(!self.id.is_empty()) * 100 + self.clases.len() * 10 + usize::from(!self.etiqueta.is_empty())
    }
}

/// Las reglas simples de una hoja de estilos. Las que dependen de algo, como del modo oscuro, se saltan.
fn reglas(css: &str) -> Vec<Regla> {
    let mut limpio = String::new();
    let mut resto = css;
    while let Some((antes, sigue)) = resto.split_once("/*") {
        limpio += antes;
        resto = sigue.split_once("*/").map_or("", |p| p.1);
    }
    limpio += resto;
    let mut lista = Vec::new();
    let mut resto = limpio.as_str();
    while let Some(i) = resto.find('{') {
        let quien = resto[..i].rsplit(';').next().unwrap_or("").trim();
        let fin = fin_del_bloque(&resto[i..]);
        let dentro = resto[i + 1..i + fin].trim();
        resto = &resto[(i + fin + 1).min(resto.len())..];
        if quien.starts_with('@') {
            continue;
        }
        let pone: Vec<(String, String)> = declaraciones(dentro).map(|(c, v)| (c.to_string(), v.to_string())).collect();
        for q in quien.split(',').filter_map(|q| q.split_whitespace().last()).filter(|q| !q.contains([':', '[', '>', '+', '~'])) {
            let mut r = Regla { etiqueta: String::new(), clases: Vec::new(), id: String::new(), pone: pone.clone() };
            // "path.a.b" o "#logo": cada parte empieza con su signo.
            let mut resto = q.trim_start_matches('*');
            while !resto.is_empty() {
                let largo = resto.char_indices().skip(1).find(|c| ".#".contains(c.1)).map_or(resto.len(), |c| c.0);
                let (parte, sigue) = resto.split_at(largo);
                match parte.as_bytes()[0] {
                    b'.' => r.clases.push(parte[1..].to_string()),
                    b'#' => r.id = parte[1..].to_string(),
                    _ => r.etiqueta = parte.to_string(),
                }
                resto = sigue;
            }
            lista.push(r);
        }
    }
    lista
}

/// Dónde se cierra el bloque con que empieza el texto.
fn fin_del_bloque(texto: &str) -> usize {
    let mut hondo = 0;
    for (i, c) in texto.char_indices() {
        match c {
            '{' => hondo += 1,
            '}' if hondo == 1 => return i,
            '}' => hondo -= 1,
            _ => {}
        }
    }
    texto.len()
}

/// "fill:#fff; stroke:none", por partes.
fn declaraciones(texto: &str) -> impl Iterator<Item = (&str, &str)> {
    texto.split(';').filter_map(|d| {
        let (clave, valor) = d.split_once(':')?;
        let (clave, valor) = (clave.trim(), valor.split('!').next().unwrap_or("").trim());
        (DE_ESTILO.contains(&clave) && !valor.is_empty() && !valor.contains("var(")).then_some((clave, valor))
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Lo que queda después de la primera etiqueta.
    fn dentro(svg: &str) -> String {
        let t = preparar(svg, 64).unwrap();
        let (raiz, resto) = t.split_once('>').unwrap();
        assert!(raiz.contains(r#"width="64" height="64""#));
        resto.trim_end_matches("</svg>").to_string()
    }

    #[test]
    fn aplica_las_hojas_de_estilo() {
        let svg = r##"<?xml version="1.0"?><!DOCTYPE svg PUBLIC "a" "b"><svg viewBox="0 0 35 27" xmlns="http://www.w3.org/2000/svg">
            <style>/* a */ path { fill: #363636; } .b, g .c{fill:red;stroke:none !important} #x{fill:blue}
              @media (prefers-color-scheme: dark) { path { fill: #ffffff } } .d:hover{fill:pink} path.b.z{fill:gold}</style>
            <title>Hola</title><path d="M0 0"/><path class="b" fill="green" d="M1 1"/><path id="x" class="b" d="M2 2"/>
            <rect class="c" style="fill:lime"/><path class="b z"/><circle class="d"/></svg>"##;
        let d = dentro(svg);
        let esperado = [
            r##"<path d="M0 0" fill="#363636"/>"##,
            r##"<path fill="red" d="M1 1" stroke="none"/>"##,
            r##"<path id="x" d="M2 2" fill="blue" stroke="none"/>"##,
            r##"<rect fill="lime" stroke="none"/><path fill="gold" stroke="none"/><circle/>"##,
        ];
        assert_eq!(d, esperado.concat());
    }

    #[test]
    fn calcula_la_vista_y_quita_lo_que_sobra() {
        let v = |raiz: &str| preparar(&format!("{raiz}</svg>"), 32).map(|t| t.split("viewBox=\"").nth(1).unwrap().split('"').next().unwrap().to_string());
        assert_eq!(v(r#"<svg width="48px" height="24">"#).as_deref(), Some("0 0 48 24"));
        assert_eq!(v(r#"<svg width="1em" height="1em" viewBox="-1,-2 10  20">"#).as_deref(), Some("-1 -2 10 20"));
        assert_eq!((v("<svg>"), v("<svg width='100%' height='100%'>"), preparar("<html><svg/></html>", 32)), (None, None, None));
        let raro = r##"<svg viewBox="0 0 9 9" fill="none" id="r" xmlns:sodipodi="a"><metadata><g><path/></g></metadata><sodipodi:view><g/></sodipodi:view>
            <g inkscape:label="a" fill="currentColor"><mask id="m"><rect/></mask><use href='#a "b"' fill="url('#g')"/></g><path d="M1"##;
        let t = preparar(raro, 32).unwrap();
        assert!(t.contains(r##"viewBox="0 0 9 9" fill="none"><g fill="#000"><use xlink:href="#a &quot;b&quot;" fill="url(#g)"/></g>"##), "{t}");
        assert!(t.ends_with("</svg>") && !t.contains("metadata") && !t.contains("sodipodi") && !t.contains("mask"));
    }

    #[test]
    fn traduce_los_colores() {
        let c = |t: &str| color(t).map(|(c, a)| (c, (a * 100.0).round() as i32));
        assert_eq!((c("#2196F380"), c("#0f08")), (Some(([0x21, 0x96, 0xF3], 50)), Some(([0, 255, 0], 53))));
        assert_eq!((c("rgba(76, 175, 80, .5)"), c("rgb(100% 0% 50% / 25%)")), (Some(([76, 175, 80], 50)), Some(([255, 0, 128], 25))));
        assert_eq!((c("hsl(280, 80%, 50%)"), c("hsla(120deg 100% 25% / 1)")), (Some(([161, 25, 230], 100)), Some(([0, 128, 0], 100))));
        for ya_lo_conoce in ["#fff", "#112233", "red", "none", "url(#a)", "#ññ", "rgb(", "rgb()", ""] {
            assert_eq!(c(ya_lo_conoce), None, "{ya_lo_conoce}");
        }
        let d = dentro(r#"<svg viewBox="0 0 1 1"><a><path fill="rgba(0,0,255,.5)" stroke="hsl(0,100%,50%)"/></a></svg>"#);
        assert_eq!(d, r##"<g><path fill="#0000ff" stroke="#ff0000" fill-opacity="0.500"/></g>"##);
    }

    #[test]
    fn no_trae_nada_de_afuera() {
        let d = dentro(
            r##"<svg viewBox="0 0 1 1"><image href="http://a.com/x.png"/><image xlink:href="\\\\servidor\\x.png"/><use href="otro.svg#a"/><use href=" #b"/><image href="DATA:image/png;base64,AA"/></svg>"##,
        );
        assert_eq!(d, r##"<image/><image/><use/><use xlink:href="#b"/><image xlink:href="DATA:image/png;base64,AA"/>"##);
    }

    #[test]
    fn no_dibuja_uno_que_se_repite_sin_fin() {
        // Cada grupo usa diez veces al anterior: con diez grupos son diez mil millones de partes.
        let bomba = |grupos: usize| {
            let grupo = |i: usize| format!("<g id='g{i}'>{}</g>", format!("<use href='#g{}'/>", i.wrapping_sub(1)).repeat(10));
            format!("<svg viewBox='0 0 9 9'><g id='g0'><path d='M0 0h9v9z'/></g>{}</svg>", (1..=grupos).map(grupo).collect::<String>())
        };
        assert!(preparar(&bomba(2), 32).is_some());
        assert!(preparar(&bomba(10), 32).is_none() && preparar(&bomba(400), 32).is_none());
        let en_circulo = "<svg viewBox='0 0 9 9'><g id='a'><use href='#b'/></g><g id='b'><use href='#a'/></g></svg>";
        assert!(preparar(en_circulo, 32).is_none());
        let normal = "<svg viewBox='0 0 9 9'><defs><path id='a' d='M0 0h1v1z'/></defs><use href='#a'/><use href='#a' x='3'/></svg>";
        assert!(preparar(normal, 32).is_some());
    }

    #[test]
    fn aguanta_estilos_rotos() {
        for css in ["", "{", "}", "a{", ".{}", "#{fill:red}", "@media{", "a{fill:red", "/*", "*{fill:red}", ". .a{}"] {
            reglas(css);
        }
        assert_eq!(reglas("*{fill:red}")[0].peso(), 0);
    }
}
