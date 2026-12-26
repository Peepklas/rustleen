// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pide una página o un dato a internet, con el servicio de red del propio Windows.
//!
//! Lo usan solo el clima, los widgets que muestran un dato de una página y los logos de las páginas
//! que tengas en tus accesos o abiertas como app.

use std::ffi::c_void;
use std::net::Ipv4Addr;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{E_FAIL, E_INVALIDARG};
use windows::Win32::Globalization::GetUserDefaultLocaleName;
use windows::Win32::Networking::WinHttp::*;
use windows::core::{Error, HRESULT, HSTRING, PCWSTR, Result, w};

/// Con esto basta para un dato. Lo que venga después no se lee.
const TOPE: usize = 2 << 20;
/// Lo más que puede durar un pedido completo. Sin esto, un sitio que manda de a una letra no terminaría nunca.
const PLAZO: Duration = Duration::from_secs(40);

struct Asa(*mut c_void);

impl Asa {
    fn de(h: *mut c_void) -> Result<Self> {
        if h.is_null() { Err(Error::from_thread()) } else { Ok(Self(h)) }
    }
}

impl Drop for Asa {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Lo que se recibió, y de qué dirección terminó viniendo: muchas mandan a otra.
pub struct Recibido {
    pub datos: Vec<u8>,
    pub url: String,
}

/// Qué se espera recibir. Hay sitios que responden distinto según eso.
#[derive(Clone, Copy, PartialEq)]
pub enum Tipo {
    /// En el idioma de quien usa el equipo: varias no responden si no se les dice cuál.
    Pagina,
    /// Una imagen, o algo que no cambia con el idioma. Si se les dice uno, hay sitios que mandan a una
    /// dirección que no existe, como si fuera una página.
    Archivo,
    /// Un dato de un servicio hecho para programas: se pide de la forma más simple, y diciendo quién pregunta.
    Dato,
}

/// Los errores que Windows reserva para cuando un servidor contesta algo distinto de lo pedido.
const RESPONDIO: u32 = 0x8019_0000;

/// Con qué número contestó el servidor, si el error fue ese.
pub fn respondio(e: &Error) -> Option<u32> {
    let n = e.code().0 as u32;
    (n & 0xFFFF_0000 == RESPONDIO).then_some(n & 0xFFFF)
}

/// Trae lo que hay en una dirección. Espera la respuesta, así que va siempre en otro hilo.
pub fn pedir(url: &str) -> Result<Vec<u8>> {
    pedir_hasta(url, Tipo::Pagina, TOPE).map(|r| r.datos)
}

/// Lo mismo, sin leer más que `tope`.
pub fn pedir_hasta(url: &str, tipo: Tipo, tope: usize) -> Result<Recibido> {
    let agente = match tipo {
        Tipo::Dato => concat!("RUSTLEEN/", env!("CARGO_PKG_VERSION")),
        _ => "Mozilla/5.0 (Windows NT 10.0; Win64; x64) RUSTLEEN",
    };
    unsafe {
        let sesion = Asa::de(WinHttpOpen(&HSTRING::from(agente), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(sesion.0, 6000, 6000, 8000, 10_000)?;
        // Lo que esta versión de Windows no sepa hacer, queda como estaba.
        let poner = |opcion, valor: u32| drop(WinHttpSetOption(Some(sesion.0), opcion, Some(&valor.to_ne_bytes())));
        poner(WINHTTP_OPTION_SECURE_PROTOCOLS, WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3);
        // Si un sitio no contesta por el camino nuevo (IPv6), se prueba enseguida por el de siempre.
        poner(WINHTTP_OPTION_IPV6_FAST_FALLBACK, 1);
        if tipo != Tipo::Dato {
            // Comprimido, pero sin ofrecer la forma «deflate»: hay servidores que la mandan de un modo que Windows no entiende,
            // y en vez de la respuesta queda un error.
            poner(WINHTTP_OPTION_DECOMPRESSION, WINHTTP_DECOMPRESSION_FLAG_GZIP);
            poner(WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL, WINHTTP_PROTOCOL_FLAG_HTTP2);
        }
        let (mut url, limite) = (url.trim().to_string(), Instant::now() + PLAZO);
        for _ in 0..6 {
            match una_vez(&sesion, &url, tipo, tope, limite)? {
                Paso::Listo(datos) => return Ok(Recibido { datos, url }),
                // De una conexión segura no se pasa a una que no lo es.
                Paso::Otra(nueva) if es_segura(&nueva) || !es_segura(&url) => url = nueva,
                Paso::Otra(_) => break,
            }
        }
        Err(Error::from_hresult(E_FAIL))
    }
}

enum Paso {
    Listo(Vec<u8>),
    /// Hay que pedirla en otra dirección.
    Otra(String),
}

unsafe fn una_vez(sesion: &Asa, url: &str, tipo: Tipo, tope: usize, limite: Instant) -> Result<Paso> {
    let (segura, servidor, puerto, camino) = partes(url).ok_or(Error::from_hresult(E_INVALIDARG))?;
    unsafe {
        let conexion = Asa::de(WinHttpConnect(sesion.0, &HSTRING::from(servidor), puerto, 0))?;
        let opciones = if segura { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        let tipos = [w!("*/*"), PCWSTR::null()];
        let pedido = Asa::de(WinHttpOpenRequest(conexion.0, w!("GET"), &HSTRING::from(camino), PCWSTR::null(), PCWSTR::null(), tipos.as_ptr(), opciones))?;
        // Los cambios de dirección se siguen aquí, para saber en cuál se terminó. Y si un servidor pide identificarse,
        // Windows no tiene que contestarle con la cuenta de la persona.
        let sin = WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_AUTHENTICATION;
        WinHttpSetOption(Some(pedido.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&sin.to_ne_bytes()))?;
        WinHttpSendRequest(pedido.0, (tipo == Tipo::Pagina).then(idiomas), None, 0, 0, 0)?;
        WinHttpReceiveResponse(pedido.0, std::ptr::null_mut())?;

        let (mut estado, mut largo) = (0u32, 4u32);
        let que = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
        WinHttpQueryHeaders(pedido.0, que, PCWSTR::null(), Some((&raw mut estado).cast()), &mut largo, std::ptr::null_mut())?;
        if let 301 | 302 | 303 | 307 | 308 = estado {
            let mut letras = [0u16; 2048];
            let mut bytes = size_of_val(&letras) as u32;
            WinHttpQueryHeaders(pedido.0, WINHTTP_QUERY_LOCATION, PCWSTR::null(), Some(letras.as_mut_ptr().cast()), &mut bytes, std::ptr::null_mut())?;
            let destino = String::from_utf16_lossy(&letras[..(bytes as usize / 2).min(letras.len())]);
            return completar(url, destino.trim_end_matches('\0')).map(Paso::Otra).ok_or(Error::from_hresult(E_FAIL));
        }
        if estado != 200 {
            return Err(Error::from_hresult(HRESULT((RESPONDIO | estado & 0xFFFF) as i32)));
        }
        let mut todo = Vec::new();
        let mut trozo = vec![0u8; 16 << 10];
        while todo.len() < tope {
            let mut leidos = 0;
            WinHttpReadData(pedido.0, trozo.as_mut_ptr().cast(), trozo.len() as u32, &mut leidos)?;
            if leidos == 0 {
                break;
            }
            if Instant::now() > limite {
                return Err(Error::from_hresult(E_FAIL));
            }
            todo.extend_from_slice(&trozo[..leidos as usize]);
        }
        Ok(Paso::Listo(todo))
    }
}

/// Los idiomas de quien usa el equipo, como los manda un navegador.
fn idiomas() -> &'static [u16] {
    static LINEA: OnceLock<Vec<u16>> = OnceLock::new();
    LINEA.get_or_init(|| {
        let mut letras = [0u16; 85];
        let n = unsafe { GetUserDefaultLocaleName(&mut letras) }.max(1) as usize - 1;
        let propio = Some(String::from_utf16_lossy(&letras[..n])).filter(|t| t.len() >= 2).unwrap_or("es".into());
        let corto = propio.split('-').next().unwrap_or("es");
        format!("Accept-Language: {propio},{corto};q=0.9,en;q=0.5").encode_utf16().collect()
    })
}

/// ¿Es la dirección de una página?
pub fn es_web(ruta: &str) -> bool {
    let r = ruta.trim_start().to_ascii_lowercase();
    r.starts_with("https://") || r.starts_with("http://")
}

pub fn es_segura(url: &str) -> bool {
    url.trim_start().get(..8).is_some_and(|t| t.eq_ignore_ascii_case("https://"))
}

/// ¿Es de este equipo o de la red de la casa, como el router? Una página de internet no tiene por qué mandar ahí.
pub fn es_de_la_casa(url: &str) -> bool {
    let Some((_, servidor, ..)) = partes(url) else { return true };
    let servidor = servidor.trim_end_matches('.').to_ascii_lowercase();
    let Some((_, final_)) = servidor.rsplit_once('.') else { return true }; // un nombre suelto solo existe en la red propia
    if ["local", "localhost", "internal", "lan", "home", "arpa"].contains(&final_) {
        return true;
    }
    if !final_.starts_with(|c: char| c.is_ascii_digit()) {
        return false;
    }
    // Termina en un número: es una IP. Escrita de otra forma que la normal, mejor no confiar.
    let Ok(ip) = servidor.parse::<Ipv4Addr>() else { return true };
    let [a, b, ..] = ip.octets();
    ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_multicast() || a == 0 || a >= 240 || (a == 100 && (64..128).contains(&b))
}

/// La dirección completa de algo que una página nombra a medias, como "/logo.png". Una página de internet no puede
/// nombrar nada de la casa.
pub fn completar(base: &str, parte: &str) -> Option<String> {
    completa(base, parte.trim()).filter(|c| es_de_la_casa(base) || !es_de_la_casa(c))
}

fn completa(base: &str, parte: &str) -> Option<String> {
    if es_web(parte) {
        return Some(parte.to_string());
    }
    if parte.is_empty() || parte.starts_with('#') || parte.split(['/', '?']).next().is_some_and(|p| p.contains(':')) {
        return None; // como "data:…", que trae la imagen adentro
    }
    let (tipo, resto) = base.split_once("://")?;
    if let Some(otra) = parte.strip_prefix("//") {
        return Some(format!("{tipo}://{otra}"));
    }
    let resto = resto.split(['?', '#']).next().unwrap_or(resto);
    let (servidor, camino) = resto.split_once('/').unwrap_or((resto, ""));
    if let Some(desde_la_raiz) = parte.strip_prefix('/') {
        return Some(format!("{tipo}://{servidor}/{desde_la_raiz}"));
    }
    if parte.starts_with('?') {
        return Some(format!("{tipo}://{servidor}/{camino}{parte}"));
    }
    let mut carpetas: Vec<&str> = camino.split('/').collect();
    carpetas.pop(); // el archivo, que no es parte de la carpeta
    for p in parte.split('/') {
        match p {
            "." => {}
            ".." => drop(carpetas.pop()),
            p => carpetas.push(p),
        }
    }
    Some(format!("{tipo}://{servidor}/{}", carpetas.join("/")))
}

/// Separa una dirección: si es segura, el servidor, el puerto y el camino.
fn partes(url: &str) -> Option<(bool, &str, u16, String)> {
    let (tipo, resto) = url.trim().split_once("://")?;
    let segura = match tipo.to_ascii_lowercase().as_str() {
        "https" => true,
        "http" => false,
        _ => return None,
    };
    let corte = resto.find(['/', '?']).unwrap_or(resto.len());
    let (servidor, camino) = resto.split_at(corte);
    let (servidor, puerto) = match servidor.rsplit_once(':') {
        Some((s, p)) => (s, p.parse().ok()?),
        None => (servidor, if segura { 443 } else { 80 }),
    };
    let camino = if camino.starts_with('/') { camino.to_string() } else { format!("/{camino}") };
    let sano = !servidor.is_empty() && servidor.chars().all(|c| c.is_alphanumeric() || ".-_".contains(c)) && !camino.contains(char::is_control);
    sano.then_some((segura, servidor, puerto, camino.split('#').next().unwrap_or("/").to_string()))
}

/// Deja un texto listo para ir dentro de una dirección.
pub fn codificar(texto: &str) -> String {
    let uno = |b: u8| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") };
    texto.bytes().map(uno).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn separa_las_direcciones() {
        assert_eq!(partes("https://a.com/b?c=1#d"), Some((true, "a.com", 443, "/b?c=1".into())));
        assert_eq!(partes("http://127.0.0.1:8099"), Some((false, "127.0.0.1", 8099, "/".into())));
        assert_eq!(partes("https://a.com?x=1"), Some((true, "a.com", 443, "/?x=1".into())));
        assert!(partes("file://C:/x").is_none() && partes("a.com").is_none() && partes("https://a b/").is_none());
        assert!(partes("https://a.com/x\r\nCookie: 1").is_none());
        assert_eq!(codificar("Concepción, Chile"), "Concepci%C3%B3n%2C%20Chile");
    }

    #[test]
    fn distingue_lo_de_la_casa() {
        for url in [
            "http://192.168.1.1/",
            "http://10.0.0.8:8123/x",
            "http://172.20.1.1",
            "http://127.1/",
            "http://2130706433/",
            "http://0x7f.0.0.1/",
            "http://router/",
            "http://nas.local/",
            "https://LOCALHOST./",
            "http://169.254.169.254/x",
            "http://100.64.0.1",
            "http://0.0.0.0/",
            "algo",
        ] {
            assert!(es_de_la_casa(url), "{url}");
        }
        for url in ["https://a.com/", "https://8.8.8.8/x", "http://sub.dominio.cl:8080/", "https://172.32.0.1/", "https://123.cl"] {
            assert!(!es_de_la_casa(url), "{url}");
        }
    }

    #[test]
    fn completa_las_direcciones() {
        let r = |parte| completar("https://a.com/b/c?d=1", parte);
        assert_eq!(r("//cdn.com/x.png").as_deref(), Some("https://cdn.com/x.png"));
        assert_eq!(r("./x.png").as_deref(), Some("https://a.com/b/x.png"));
        assert_eq!(r("../../../x.png").as_deref(), Some("https://a.com/x.png"));
        assert_eq!(r("?e=2").as_deref(), Some("https://a.com/b/c?e=2"));
        assert_eq!(completar("http://127.0.0.1:8080", "x.png").as_deref(), Some("http://127.0.0.1:8080/x.png"));
        assert!(r("data:image/png;base64,AAAA").is_none() && r("").is_none() && r("javascript:x").is_none());
        // Una página de internet no puede mandar al router. Una de la casa sí puede nombrar lo suyo.
        assert!(r("http://192.168.0.1/reiniciar").is_none() && r("//router/x.png").is_none() && r("https://localhost:80/").is_none());
        assert_eq!(completar("http://192.168.0.1/a", "http://192.168.0.1/x.png").as_deref(), Some("http://192.168.0.1/x.png"));
        assert!(es_web("HTTP://a.com") && !es_web("steam://run/1"));
    }
}
