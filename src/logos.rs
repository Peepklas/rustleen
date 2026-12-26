// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! El logo de las páginas web que estén en tus accesos o abiertas como app.
//!
//! Se le pide a la propia página, sin pasar por otro servicio. Queda guardado en el equipo: así se
//! pide una vez al mes, y se ve también sin internet.

use crate::ajustes;
use crate::archivos;
use crate::etiquetas::atributos;
use crate::imagenes;
use crate::internet::{self, Recibido, Tipo, es_segura, es_web};
use crate::json::Json;
use crate::lienzo::Imagen;
use crate::svg;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const VIGENCIA: Duration = Duration::from_secs(30 * 24 * 3600);
/// Los que nadie ha vuelto a pedir se borran.
const OLVIDO: Duration = Duration::from_secs(90 * 24 * 3600);
/// Con este tamaño ya se ve bien: no hace falta seguir buscando.
const BASTA: i32 = 96;
/// Los logos se anuncian al principio de la página.
const TOPE_PAGINA: usize = 768 << 10;
const TOPE_LOGO: usize = 512 << 10;
/// Cuántas imágenes se le piden, como mucho, a una página.
const TOPE_PEDIDOS: usize = 10;
/// De qué tamaño se dibujan los que vienen en SVG.
const LADO_DIBUJO: i32 = 192;
/// Cambia cuando se mejora la forma de buscarlos. Así los guardados con la anterior se piden de nuevo.
const MANERA: u8 = 2;

/// La página que abre un atajo de internet (un archivo `.url`). Si el atajo ya trae su propio ícono,
/// como los de los juegos de Steam, no devuelve nada: ese es mejor.
pub fn pagina_del_atajo(archivo: &str) -> Option<String> {
    if !archivo.to_lowercase().ends_with(".url") {
        return None;
    }
    leer_atajo(&archivos::descifrar(&std::fs::read(archivo).ok()?))
}

fn leer_atajo(texto: &str) -> Option<String> {
    let valor = |clave: &str| {
        let linea = texto.lines().map(str::trim).find(|l| l.get(..clave.len()).is_some_and(|c| c.eq_ignore_ascii_case(clave)))?;
        Some(linea[clave.len()..].trim()).filter(|v| !v.is_empty())
    };
    valor("url=").filter(|u| es_web(u) && valor("iconfile=").is_none()).map(str::to_string)
}

/// El que ya está en el equipo, y si todavía sirve o conviene pedirlo de nuevo.
pub fn guardado(url: &str) -> Option<(Imagen, bool)> {
    let archivo = archivo_de(url);
    let edad = std::fs::metadata(&archivo).ok()?.modified().ok()?.elapsed().unwrap_or_default();
    let i = imagenes::de_bytes(&std::fs::read(archivo).ok()?)?;
    // Si es chico, puede que ese día la página no haya entregado el bueno.
    let sirve = edad < if util(&i) < BASTA { VIGENCIA / 10 } else { VIGENCIA };
    Some((i, sirve))
}

/// Lo busca en internet y lo guarda. Espera las respuestas, así que va siempre en otro hilo.
pub fn bajar(url: &str) -> Option<Imagen> {
    let (bytes, imagen) = buscar(url)?;
    let archivo = archivo_de(url);
    // Si ahora solo entregó uno peor que el que ya había, se queda ese.
    if util(&imagen) < BASTA
        && let Ok(anteriores) = std::fs::read(&archivo)
        && let Some(anterior) = imagenes::de_bytes(&anteriores).filter(|a| util(a) > util(&imagen))
    {
        let _ = std::fs::write(archivo, anteriores);
        return Some(anterior);
    }
    if let Some(carpeta) = archivo.parent() {
        let _ = std::fs::create_dir_all(carpeta);
        borrar(carpeta, OLVIDO);
    }
    let _ = std::fs::write(archivo, bytes);
    Some(imagen)
}

/// Al quitar la app: borra los que guardó en `donde`, y su carpeta si quedó vacía.
pub fn borrar_todos(donde: &Path) {
    let carpeta = donde.join("logos");
    borrar(&carpeta, Duration::ZERO);
    let _ = std::fs::remove_dir(carpeta);
}

fn borrar(carpeta: &Path, desde: Duration) {
    let viejo = |a: &PathBuf| std::fs::metadata(a).and_then(|m| m.modified()).is_ok_and(|m| SystemTime::now().duration_since(m).unwrap_or_default() >= desde);
    let archivos = std::fs::read_dir(carpeta).into_iter().flatten().flatten().map(|a| a.path());
    for a in archivos.filter(|a| a.extension().is_some_and(|e| e == "logo")).filter(viejo) {
        let _ = std::fs::remove_file(a);
    }
}

fn carpeta() -> PathBuf {
    ajustes::carpeta().join("logos")
}

/// Cada página guarda el suyo: dentro de un mismo sitio pueden ser distintos.
fn archivo_de(url: &str) -> PathBuf {
    let sin_datos = url.trim().split(['?', '#']).next().unwrap_or(url).trim_end_matches('/').to_ascii_lowercase();
    let mut h = DefaultHasher::new();
    (MANERA, sin_datos).hash(&mut h);
    carpeta().join(format!("{:016x}.logo", h.finish()))
}

type Logo = (Vec<u8>, Imagen);

/// De qué tamaño se verá. Los que son una palabra larga apenas se leen en un cuadrado: sirven solo si no
/// hay otro.
fn util(i: &Imagen) -> i32 {
    let (menor, mayor) = (i.ancho.min(i.alto), i.ancho.max(i.alto));
    if mayor * 10 > menor * 22 { 1 } else { menor }
}

/// El mejor logo que se ha encontrado hasta ahora.
#[derive(Default)]
struct Busqueda {
    mejor: Option<Logo>,
    vistos: Vec<String>,
    /// Lo primero que llegó en lugar de un logo.
    en_su_lugar: Option<Recibido>,
}

impl Busqueda {
    fn lado(&self) -> i32 {
        self.mejor.as_ref().map_or(0, |m| util(&m.1))
    }

    fn basta(&self) -> bool {
        self.lado() >= BASTA
    }

    /// Prueba cada dirección hasta dar con uno que se vea bien.
    fn probar(&mut self, direcciones: impl IntoIterator<Item = String>) {
        for url in direcciones {
            if self.basta() || self.vistos.len() >= TOPE_PEDIDOS {
                return;
            }
            if self.vistos.contains(&url) {
                continue;
            }
            if let Ok(r) = internet::pedir_hasta(&url, Tipo::Archivo, TOPE_LOGO) {
                match abrir_logo(&r.datos) {
                    Some(l) if util(&l.1) > self.lado() => self.mejor = Some(l),
                    None if self.en_su_lugar.is_none() => self.en_su_lugar = Some(r),
                    _ => {}
                }
            }
            self.vistos.push(url);
        }
    }

    /// Prueba los que anuncia una página.
    fn probar_los_de(&mut self, html: &str, base: &str) {
        let mut a = anunciados(html, base);
        let (grandes, chicos) = std::mem::take(&mut a.logos).into_iter().partition(|l| l.0 >= BASTA);
        self.probar(en_orden(grandes));
        // El tamaño que anuncian no siempre es verdad, así que el manifiesto se mira aunque hubiera grandes.
        if !self.basta()
            && let Some(m) = &a.manifiesto
            && let Ok(r) = internet::pedir_hasta(m, Tipo::Archivo, TOPE_LOGO)
        {
            let m = del_manifiesto(&String::from_utf8_lossy(&r.datos), &r.url);
            self.probar(en_orden(m.logos));
            a.dibujos.extend(m.dibujos);
        }
        self.probar(a.dibujos);
        self.probar(en_orden(chicos));
    }
}

fn buscar(url: &str) -> Option<Logo> {
    let mut b = Busqueda::default();
    b.probar(de_google(url));
    if b.basta() {
        return b.mejor;
    }
    let pagina = internet::pedir_hasta(url, Tipo::Pagina, TOPE_PAGINA).ok();
    // Hay páginas que mandan a iniciar sesión a otra, y el logo de esa no es el suyo. El propio está
    // donde siempre.
    if pagina.as_ref().is_some_and(|p| pide_entrar(url, &p.url)) {
        b.probar(de_siempre(url));
        if b.mejor.is_some() {
            return b.mejor;
        }
    }
    // Hay páginas que no responden a un programa, pero sí entregan su logo.
    let base = pagina.as_ref().map_or(url.to_string(), |p| p.url.clone());
    let html = pagina.map_or(String::new(), |p| String::from_utf8_lossy(&p.datos).into_owned());
    b.probar_los_de(&html, &base);
    b.probar(de_siempre(&base));
    // Hay sitios que no muestran la entrada, pero en cualquier otra dirección entregan la página
    // completa. Si llegó en lugar de un logo, ahí dice dónde están.
    if let Some(r) = b.en_su_lugar.take_if(|_| b.mejor.is_none()) {
        b.probar_los_de(&String::from_utf8_lossy(&r.datos), &r.url);
    }
    b.mejor
}

fn abrir_logo(datos: &[u8]) -> Option<Logo> {
    let Some(i) = imagenes::de_bytes(datos) else {
        // Si es un dibujo en SVG, se guarda ya dibujado.
        let i = svg::dibujar(datos, LADO_DIBUJO)?;
        return Some((imagenes::a_png(&i)?, i));
    };
    (i.ancho.min(i.alto) >= 12).then(|| (datos.to_vec(), i))
}

/// La dirección de una imagen que nombra una página. Si la página es segura, la imagen se pide igual de segura.
fn completar(base: &str, parte: &str) -> Option<String> {
    let url = internet::completar(base, parte)?;
    Some(if es_segura(base) && !es_segura(&url) { format!("https{}", &url["http".len()..]) } else { url })
}

/// Donde están casi siempre, aunque la página no los anuncie.
fn de_siempre(base: &str) -> Vec<String> {
    ["/apple-touch-icon.png", "/favicon.ico"].iter().filter_map(|c| completar(base, c)).collect()
}

/// Los servicios de Google piden entrar antes de mostrar nada, y varios comparten dirección: a todos les
/// saldría el mismo logo. Google tiene publicado el de cada uno.
const DE_GOOGLE: [(&str, &str); 18] = [
    ("docs.google.com/spreadsheets", "sheets"),
    ("docs.google.com/presentation", "slides"),
    ("docs.google.com/forms", "forms"),
    ("docs.google.com", "docs"),
    ("sheets.google.com", "sheets"),
    ("slides.google.com", "slides"),
    ("forms.google.com", "forms"),
    ("drive.google.com", "drive"),
    ("calendar.google.com", "calendar"),
    ("meet.google.com", "meet"),
    ("keep.google.com", "keep"),
    ("mail.google.com", "gmail"),
    ("contacts.google.com", "contacts"),
    ("classroom.google.com", "classroom"),
    ("play.google.com", "play_prism"),
    ("studio.youtube.com", "youtube_studio"),
    ("console.cloud.google.com", "google_cloud"),
    ("cloud.google.com", "google_cloud"),
];

fn de_google(url: &str) -> Option<String> {
    let lugar = url.split_once("://")?.1.split(['?', '#']).next()?.trim_end_matches('/').to_ascii_lowercase();
    let lugar = lugar.trim_start_matches("www.");
    const PUBLICADOS: &str = "https://www.gstatic.com/images/branding";
    if ["google.com", "google.cl"].contains(&lugar) {
        return Some(format!("{PUBLICADOS}/googleg_gradient/2x/googleg_gradient_standard_96dp.png"));
    }
    let suyo = |g: &&(&str, &str)| lugar.strip_prefix(g.0).is_some_and(|r| r.is_empty() || r.starts_with('/'));
    Some(match DE_GOOGLE.iter().find(suyo)?.1 {
        n @ ("classroom" | "play_prism" | "youtube_studio" | "google_cloud") => format!("{PUBLICADOS}/product/2x/{n}_96dp.png"),
        n => format!("{PUBLICADOS}/productlogos/{n}_2026/v1/web-96dp/logo_{n}_2026_color_2x_web_96dp.png"),
    })
}

/// Si una página terminó en la de otro servicio para iniciar sesión.
fn pide_entrar(desde: &str, hasta: &str) -> bool {
    let servidor = |u: &str| {
        let s = u.split_once("://").map_or(u, |p| p.1).split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
        s.trim_start_matches("www.").to_string()
    };
    let destino = hasta.split(['?', '#']).next().unwrap_or(hasta).to_ascii_lowercase();
    servidor(desde) != servidor(hasta) && ["accounts.", "account.", "login", "signin", "sign-in", "auth", "sso"].iter().any(|p| destino.contains(p))
}

/// Los de 180 puntos son los que se diseñan como ícono de app. Más grandes solo gastan datos.
fn preferencia(lado: i32) -> i32 {
    if lado > 512 {
        400
    } else if lado >= BASTA {
        1000 - (lado - 180).abs()
    } else {
        lado
    }
}

fn en_orden(mut logos: Vec<(i32, String)>) -> impl Iterator<Item = String> {
    logos.sort_by_key(|l| std::cmp::Reverse(preferencia(l.0)));
    logos.into_iter().map(|l| l.1)
}

/// Lo que una página dice de sus logos.
#[derive(Default)]
struct Anuncios {
    /// Con el tamaño que dicen tener.
    logos: Vec<(i32, String)>,
    /// Los que son un dibujo en SVG.
    dibujos: Vec<String>,
    manifiesto: Option<String>,
}

fn anunciados(html: &str, base: &str) -> Anuncios {
    let mut a = Anuncios::default();
    let minusculas = html.to_ascii_lowercase(); // mide lo mismo, así que los lugares coinciden
    let mut desde = 0;
    while let Some(i) = minusculas[desde..].find("<link") {
        let i = desde + i + 5;
        let fin = minusculas[i..].find('>').map_or(html.len(), |f| i + f);
        desde = fin;
        let atributos = atributos(&html[i..fin]);
        let cual = |clave: &str| atributos.iter().find(|a| a.0.eq_ignore_ascii_case(clave)).map(|a| a.1);
        let (Some(rel), Some(href)) = (cual("rel"), cual("href")) else { continue };
        let Some(url) = completar(base, &href.replace("&amp;", "&")) else { continue };
        let rel = rel.to_ascii_lowercase();
        if rel.split_whitespace().any(|r| r == "manifest") {
            a.manifiesto.get_or_insert(url);
            continue;
        }
        let de_apple = rel.contains("apple-touch-icon");
        if !de_apple && !rel.split_whitespace().any(|r| r == "icon" || r == "fluid-icon") {
            continue;
        }
        if es_dibujo(&url, cual("type")) {
            a.dibujos.push(url);
            continue;
        }
        let supuesto = if de_apple {
            180
        } else if url.contains(".ico") {
            48
        } else {
            64
        };
        a.logos.push((cual("sizes").and_then(lado_de).unwrap_or(supuesto), url));
    }
    a
}

/// Los que trae el manifiesto de una página que se puede instalar como app.
fn del_manifiesto(texto: &str, base: &str) -> Anuncios {
    let mut a = Anuncios::default();
    let j = Json::leer(texto).unwrap_or(Json::Nulo);
    let lista = j.en("icons");
    for i in 0..lista.largo() {
        let l = lista.elemento(i);
        let Some(url) = l.en("src").texto().and_then(|s| completar(base, s)) else { continue };
        if l.en("purpose").texto().is_some_and(|p| p == "monochrome") {
            continue;
        }
        if es_dibujo(&url, l.en("type").texto()) {
            a.dibujos.push(url);
        } else {
            a.logos.push((l.en("sizes").texto().and_then(lado_de).unwrap_or(64), url));
        }
    }
    a
}

fn es_dibujo(url: &str, tipo: Option<&str>) -> bool {
    let camino = url.split(['?', '#']).next().unwrap_or(url).to_ascii_lowercase();
    camino.ends_with(".svg") || tipo.is_some_and(|t| t.contains("svg"))
}

/// De "32x32 180x180", el mayor. "any" no dice nada.
fn lado_de(tamanos: &str) -> Option<i32> {
    tamanos.split_whitespace().filter_map(|t| t.to_ascii_lowercase().split_once('x')?.0.parse().ok()).max()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn encuentra_los_logos_de_una_pagina() {
        let html = r#"<!doctype html><html><head><title>Ñandú</title>
            <LINK REL="shortcut icon" href='/favicon.ico'>
            <link rel=icon sizes=144x144 href=https://otra.com/logo_144.png>
            <link rel="icon" type="image/svg+xml" href="/logo.svg">
            <link rel="apple-touch-icon" href="img/app.png?v=1&amp;w=2"/>
            <link rel="stylesheet" href="/icon.css"><link rel="mask-icon" href="/m.png">
            <link rel="manifest" href="../app.webmanifest"></head>"#;
        let Anuncios { logos, dibujos, manifiesto } = anunciados(html, "https://www.a.com/tienda/ropa/lista.html?x=1");
        let esperados =
            [(48, "https://www.a.com/favicon.ico"), (144, "https://otra.com/logo_144.png"), (180, "https://www.a.com/tienda/ropa/img/app.png?v=1&w=2")];
        assert_eq!(logos, esperados.map(|(n, u)| (n, u.to_string())));
        assert_eq!(dibujos, ["https://www.a.com/logo.svg"]);
        assert_eq!(manifiesto.as_deref(), Some("https://www.a.com/tienda/app.webmanifest"));
        assert_eq!(anunciados("<link rel=icon href=", "https://a.com").logos.len(), 0);
    }

    #[test]
    fn lee_el_manifiesto() {
        let m = r#"{"name":"App","icons":[{"src":"i/192.png","sizes":"192x192","type":"image/png"},
            {"src":"/i.svg","sizes":"any"},{"src":"mono.png","sizes":"96x96","purpose":"monochrome"}]}"#;
        let a = del_manifiesto(m, "https://a.com/x/m.json");
        assert_eq!((a.logos, a.dibujos), (vec![(192, "https://a.com/x/i/192.png".to_string())], vec!["https://a.com/i.svg".to_string()]));
        assert!(del_manifiesto("<html>", "https://a.com").logos.is_empty());
    }

    #[test]
    fn deja_para_el_final_los_que_son_una_palabra() {
        let i = |ancho, alto| Imagen { ancho, alto, px: vec![0; (ancho * alto) as usize] };
        assert_eq!((util(&i(180, 180)), util(&i(180, 120)), util(&i(900, 128)), util(&i(16, 16))), (180, 120, 1, 16));
    }

    #[test]
    fn prefiere_los_de_tamano_de_app() {
        let mut l = [16, 512, 180, 48, 192, 1024, 96];
        l.sort_by_key(|n| std::cmp::Reverse(preferencia(*n)));
        assert_eq!(l, [180, 192, 96, 512, 1024, 48, 16]);
        assert_eq!((lado_de("16x16 48X48"), lado_de("any")), (Some(48), None));
    }

    #[test]
    fn sabe_donde_estan_los_de_google() {
        let cual = |u: &str| de_google(u).map(|l| l.rsplit('/').next().unwrap().to_string());
        assert_eq!(cual("https://docs.google.com/spreadsheets/u/0/?tgif=d").as_deref(), Some("logo_sheets_2026_color_2x_web_96dp.png"));
        assert_eq!(cual("https://docs.google.com/document/d/abc/edit").as_deref(), Some("logo_docs_2026_color_2x_web_96dp.png"));
        assert_eq!(cual("https://classroom.google.com").as_deref(), Some("classroom_96dp.png"));
        assert_eq!(cual("https://studio.youtube.com/channel/abc").as_deref(), Some("youtube_studio_96dp.png"));
        assert_eq!(cual("https://www.google.com/?hl=es").as_deref(), Some("googleg_gradient_standard_96dp.png"));
        for otra in ["https://www.google.com/maps", "https://drive.google.com.otra.cl/", "https://a.com/drive.google.com", "nada"] {
            assert_eq!(cual(otra), None);
        }
    }

    #[test]
    fn reconoce_cuando_mandan_a_iniciar_sesion() {
        assert!(pide_entrar("https://mail.google.com/", "https://accounts.google.com/v3/signin/identifier?continue=x"));
        assert!(pide_entrar("https://outlook.office.com/mail", "https://login.microsoftonline.com/common/oauth2/authorize?x=1"));
        // Moverse dentro del mismo sitio, o a otro que no es para entrar, está bien.
        assert!(!pide_entrar("https://instagram.com", "https://www.instagram.com/accounts/login/"));
        assert!(!pide_entrar("https://twitter.com/", "https://x.com/"));
        assert!(!pide_entrar("https://a.com/", "https://b.com/?de=login"));
    }

    #[test]
    fn lee_los_atajos_de_internet() {
        assert_eq!(leer_atajo("[InternetShortcut]\r\nURL=https://a.com/x\r\n").as_deref(), Some("https://a.com/x"));
        assert_eq!(leer_atajo("[InternetShortcut]\nURL=steam://rungameid/730\nIconFile=C:\\cs.ico"), None);
        assert_eq!(leer_atajo("[InternetShortcut]\nurl=https://a.com\nIconFile=C:\\a.ico"), None);
        assert_eq!(leer_atajo("ñandú\nbasura"), None);
    }

    #[test]
    fn cada_pagina_tiene_su_archivo() {
        assert_eq!(archivo_de("https://A.com/"), archivo_de("https://a.com?x=1"));
        assert_ne!(archivo_de("https://a.com/uno"), archivo_de("https://a.com/dos"));
    }
}
