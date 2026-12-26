// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! La ventana que estás usando: de qué programa es, su título y su ícono.

use crate::apps;
use crate::iconos;
use crate::lienzo::Imagen;
use crate::procesos;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent, WINEVENTPROC};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::BOOL;

#[derive(Clone, PartialEq, Default)]
pub struct VentanaActiva {
    pub id: isize,
    /// "Google Chrome".
    pub programa: String,
    /// El título, sin repetir el nombre del programa.
    pub titulo: String,
    /// El ícono, una vez por cada tamaño pedido (un monitor puede tener otra escala).
    pub iconos: Vec<Imagen>,
    /// De cuál salió, para notar cuando la ventana lo cambia.
    mango: usize,
}

impl VentanaActiva {
    /// La cerraron, la minimizaron o la escondieron.
    fn se_fue(&self) -> bool {
        let v = HWND(self.id as _);
        self.id != 0 && unsafe { !IsWindowVisible(v).as_bool() || IsIconic(v).as_bool() || oculta(v) }
    }
}

/// "Oculta" por Windows, aunque figure como visible: de otro escritorio virtual, o una app de la Tienda suspendida.
pub fn oculta(v: HWND) -> bool {
    let mut cual = 0u32;
    let _ = unsafe { DwmGetWindowAttribute(v, DWMWA_CLOAKED, (&raw mut cual).cast(), 4) };
    cual != 0
}

/// Lee la ventana activa. `None` si es de este mismo programa o es pasajera: se deja la anterior, mientras siga ahí.
/// Si solo cambió el título, reutiliza el nombre y los íconos que ya tenía.
pub fn leer(lados: &[i32], anterior: &VentanaActiva) -> Option<VentanaActiva> {
    unsafe {
        let v = GetForegroundWindow();
        if v.is_invalid() || IsIconic(v).as_bool() {
            return Some(escritorio());
        }
        let mut pid = 0;
        GetWindowThreadProcessId(v, Some(&mut pid));
        let suya = pid == std::process::id();
        match papel(v) {
            _ if suya => return anterior.se_fue().then(escritorio),
            Papel::Escritorio => return Some(escritorio()),
            Papel::Pasajera => return anterior.se_fue().then(escritorio),
            Papel::Normal => {}
        }
        let mut letras = [0u16; 256];
        let n = GetWindowTextW(v, &mut letras).max(0) as usize;
        let titulo = String::from_utf16_lossy(&letras[..n]).trim().to_string();
        let id = v.0 as isize;
        // En pantallas con escala sobre 100 % conviene partir del ícono grande.
        let grande = lados.iter().any(|&l| l > 18);
        let mango = mango(v, grande);
        if (id, mango) == (anterior.id, anterior.mango) && !lados.is_empty() && anterior.iconos.iter().map(|i| i.ancho).eq(lados.iter().copied()) {
            let titulo = sin_programa(&titulo, &anterior.programa);
            return Some(VentanaActiva { titulo, ..anterior.clone() });
        }
        let ruta = procesos::datos(pid).map(|d| d.0).unwrap_or_default();
        // Las apps de la Tienda viven dentro de un programa de Windows: ahí basta el título.
        let de_tienda = ruta.to_lowercase().ends_with("\\applicationframehost.exe");
        let programa = if ruta.is_empty() || de_tienda { String::new() } else { procesos::nombre(&ruta) };
        let suyo = if de_tienda { apps::icono_de_tienda(v) } else { None };
        let original = suyo.or_else(|| icono(v, grande)).or_else(|| iconos::de_programa(&ruta, 256));
        let iconos = original.map_or(Vec::new(), |o| lados.iter().map(|&lado| iconos::vestir(&o, lado, 0)).collect());
        let titulo = sin_programa(&titulo, &programa);
        Some(VentanaActiva { id, programa, titulo, iconos, mango })
    }
}

/// La ventana que está al frente, o 0. Una recién minimizada a veces sigue figurando: no cuenta.
pub fn al_frente() -> isize {
    unsafe {
        let v = GetForegroundWindow();
        if IsIconic(v).as_bool() { 0 } else { v.0 as isize }
    }
}

/// "YouTube - Google Chrome" queda en "YouTube", porque el programa se muestra aparte.
fn sin_programa(titulo: &str, programa: &str) -> String {
    if titulo == programa {
        return String::new();
    }
    let corto = titulo.strip_suffix(programa).filter(|_| !programa.is_empty()).map(str::trim_end);
    let corto = corto.and_then(|t| t.strip_suffix(['-', '–', '—', '|', ':'])).map(str::trim_end);
    corto.filter(|t| !t.is_empty()).unwrap_or(titulo).to_string()
}

fn escritorio() -> VentanaActiva {
    VentanaActiva { programa: crate::idioma::tr("Escritorio").into(), ..Default::default() }
}

/// Qué papel cumple una ventana, según su clase.
#[derive(PartialEq)]
enum Papel {
    Normal,
    Escritorio,
    /// Alt+Tab, el menú Inicio, el buscador, menús… aparecen un momento y se van.
    Pasajera,
}

pub fn es_normal(v: HWND) -> bool {
    papel(v) == Papel::Normal
}

fn papel(v: HWND) -> Papel {
    let mut letras = [0u16; 64];
    let n = unsafe { GetClassNameW(v, &mut letras) }.max(0) as usize;
    match String::from_utf16_lossy(&letras[..n]).as_str() {
        // El último es nuestro propio fondo de pantalla.
        "Progman" | "WorkerW" | "#32769" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "RustleenPantalla" => Papel::Escritorio,
        "XamlExplorerHostIslandWindow"
        | "MultitaskingViewFrame"
        | "TaskSwitcherWnd"
        | "ForegroundStaging"
        | "Windows.UI.Core.CoreWindow"
        | "TopLevelWindowForOverflowXamlIsland"
        | "Shell_InputSwitchTopLevelWindow"
        | "RainmeterMeterWindow"
        | "#32768" => Papel::Pasajera,
        _ => Papel::Normal,
    }
}

/// Qué ventana tapa por completo un monitor (un juego, un video), si hay alguna.
///
/// `antes` es la que lo tapaba en la revisión anterior: si pasaste a trabajar en otro monitor,
/// ese juego sigue ahí y la barra no debe aparecer encima.
///
/// `con_reserva` dice si la barra tiene su espacio apartado. Si no lo tiene, una ventana
/// maximizada también llega a los bordes, y eso no la convierte en pantalla completa.
pub fn quien_tapa(monitor: &RECT, antes: Option<HWND>, con_reserva: bool) -> Option<HWND> {
    let tapa = |v: HWND| tapa(v, monitor) && (con_reserva || !unsafe { IsZoomed(v) }.as_bool());
    let frente = unsafe { GetForegroundWindow() };
    if tapa(frente) {
        return Some(frente);
    }
    antes.filter(|&v| tapa(v) && !esta_en(frente, monitor))
}

fn tapa(v: HWND, monitor: &RECT) -> bool {
    unsafe {
        let mut r = RECT::default();
        if !IsWindowVisible(v).as_bool() || IsIconic(v).as_bool() || GetWindowRect(v, &mut r).is_err() {
            return false;
        }
        // Una ventana maximizada normal conserva su marco, y no cuenta como pantalla completa.
        let con_marco = GetWindowLongPtrW(v, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0;
        let cubre = r.left <= monitor.left && r.top <= monitor.top && r.right >= monitor.right && r.bottom >= monitor.bottom;
        cubre && !con_marco && papel(v) == Papel::Normal
    }
}

fn esta_en(v: HWND, monitor: &RECT) -> bool {
    let mut r = RECT::default();
    if unsafe { GetWindowRect(v, &mut r) }.is_err() {
        return false;
    }
    let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    x >= monitor.left && x < monitor.right && y >= monitor.top && y < monitor.bottom
}

/// Las ventanas normales que están a la vista, con su lugar.
pub fn grandes() -> Vec<(HWND, RECT)> {
    unsafe extern "system" fn anotar(v: HWND, lista: LPARAM) -> BOOL {
        if let Some(r) = lugar_si_es_grande(v)
            && !oculta(v)
            && es_normal(v)
        {
            unsafe { (*(lista.0 as *mut Vec<(HWND, RECT)>)).push((v, r)) };
        }
        true.into()
    }
    let mut lista: Vec<(HWND, RECT)> = Vec::new();
    let _ = unsafe { EnumWindows(Some(anotar), LPARAM(&raw mut lista as isize)) };
    lista
}

/// ¿Esa ventana sigue tapando ese lugar?
pub fn sigue_tapando(v: HWND, lugar: &RECT) -> bool {
    lugar_si_es_grande(v).is_some_and(|r| cubre(&r, lugar)) && !oculta(v)
}

/// Dónde está, si se ve, no es una capa encima de otra cosa y su tamaño alcanza para tapar algo.
fn lugar_si_es_grande(v: HWND) -> Option<RECT> {
    unsafe {
        let mut r = RECT::default();
        if !IsWindowVisible(v).as_bool() || IsIconic(v).as_bool() || GetWindowRect(v, &mut r).is_err() {
            return None;
        }
        let capa = GetWindowLongPtrW(v, GWL_EXSTYLE) as u32 & (WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0;
        (!capa && r.right - r.left > 600 && r.bottom - r.top > 400).then_some(r)
    }
}

/// ¿La ventana cubre casi todo ese lugar?
pub fn cubre(v: &RECT, m: &RECT) -> bool {
    let w = (v.right.min(m.right) - v.left.max(m.left)).max(0) as i64;
    let h = (v.bottom.min(m.bottom) - v.top.max(m.top)).max(0) as i64;
    let total = (m.right - m.left) as i64 * (m.bottom - m.top) as i64;
    w * h * 100 >= total * 92
}

/// El ícono que la ventana muestra en su esquina.
pub fn icono(v: HWND, grande: bool) -> Option<Imagen> {
    de_mango(mango(v, grande))
}

pub fn de_mango(mango: usize) -> Option<Imagen> {
    if mango == 0 { None } else { iconos::de_icono(HICON(mango as _)) }
}

/// Cuál es ese ícono, sin leerlo. Si la ventana lo cambia, este número también cambia.
pub fn mango(v: HWND, grande: bool) -> usize {
    // Se le pide a la ventana, con un plazo corto por si el programa está colgado.
    let pedir = |cual: u32| unsafe {
        let mut r = 0usize;
        SendMessageTimeoutW(v, WM_GETICON, WPARAM(cual as usize), LPARAM(0), SMTO_ABORTIFHUNG, 60, Some(&mut r));
        r
    };
    let de_clase = |cual| unsafe { GetClassLongPtrW(v, cual) };
    let chico = || Some(pedir(ICON_SMALL2)).filter(|i| *i != 0).unwrap_or_else(|| de_clase(GCLP_HICONSM));
    let mayor = || Some(pedir(ICON_BIG)).filter(|i| *i != 0).unwrap_or_else(|| de_clase(GCLP_HICON));
    match if grande { mayor() } else { chico() } {
        0 if grande => chico(),
        0 => mayor(),
        i => i,
    }
}

/// Vigila los cambios de ventana activa y de su título.
pub struct Vigia {
    aviso: WINEVENTPROC,
    general: HWINEVENTHOOK,
    titulo: HWINEVENTHOOK,
}

impl Vigia {
    pub fn nuevo(aviso: WINEVENTPROC) -> Self {
        let general = enganchar(EVENT_SYSTEM_FOREGROUND, aviso, 0, 0);
        Self { aviso, general, titulo: HWINEVENTHOOK::default() }
    }

    /// Deja de escuchar los títulos, cuando la barra se esconde.
    pub fn descansar(&mut self) {
        soltar(self.titulo);
        self.titulo = HWINEVENTHOOK::default();
    }

    /// Los cambios de título de todo el sistema son miles: se escuchan solo los de la ventana activa.
    pub fn seguir_titulo(&mut self) {
        soltar(self.titulo);
        unsafe {
            let mut pid = 0;
            let hilo = GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
            self.titulo =
                if hilo != 0 && pid != std::process::id() { enganchar(EVENT_OBJECT_NAMECHANGE, self.aviso, pid, hilo) } else { HWINEVENTHOOK::default() };
        }
    }
}

impl Drop for Vigia {
    fn drop(&mut self) {
        soltar(self.titulo);
        soltar(self.general);
    }
}

fn enganchar(evento: u32, aviso: WINEVENTPROC, pid: u32, hilo: u32) -> HWINEVENTHOOK {
    unsafe { SetWinEventHook(evento, evento, None, aviso, pid, hilo, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS) }
}

fn soltar(h: HWINEVENTHOOK) {
    if !h.is_invalid() {
        let _ = unsafe { UnhookWinEvent(h) };
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn no_repite_el_nombre_del_programa() {
        assert_eq!(sin_programa("YouTube - Google Chrome", "Google Chrome"), "YouTube");
        assert_eq!(sin_programa("notas.txt: Bloc de notas", "Bloc de notas"), "notas.txt");
        assert_eq!(sin_programa("Spotify", "Spotify"), "");
        assert_eq!(sin_programa("Mi título", "Otro"), "Mi título");
        assert_eq!(sin_programa("Mi título", ""), "Mi título");
        assert_eq!(sin_programa(" - Google Chrome", "Google Chrome"), " - Google Chrome");
    }

    #[test]
    fn sabe_cuando_algo_esta_tapado() {
        let m = RECT { left: 0, top: 0, right: 2560, bottom: 1600 };
        assert!(cubre(&RECT { left: -8, top: -8, right: 2568, bottom: 1520 }, &m), "maximizada, con la barra de tareas a la vista");
        assert!(!cubre(&RECT { left: 0, top: 0, right: 1280, bottom: 1600 }, &m), "media pantalla");
        assert!(!cubre(&RECT { left: 2560, top: 0, right: 5120, bottom: 1600 }, &m), "en el otro monitor");
    }
}
