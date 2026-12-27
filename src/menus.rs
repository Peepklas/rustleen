// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Los menús del clic derecho.

use crate::ajustes::Si;
use crate::app::App;
use crate::apps;
use crate::dock::Pieza;
use crate::superficie::Lado;
use crate::*;
use windows::Wdk::System::SystemServices::RtlGetVersion;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows::Win32::UI::Shell::SHEmptyRecycleBinW;
use windows::core::{HSTRING, PCSTR};

static ABIERTO: AtomicBool = AtomicBool::new(false);

/// Mientras hay un menú abierto, ni la barra ni el dock se esconden.
pub fn hay_uno_abierto() -> bool {
    ABIERTO.load(Ordering::Relaxed)
}

/// Dónde se abre un menú, para que no tape la barra ni el dock.
#[derive(Clone, Copy)]
pub struct Lugar {
    pub x: i32,
    pub y: i32,
    /// De qué borde de la pantalla sale: el menú se abre hacia el otro lado.
    pub desde: Lado,
}

pub fn abrir(v: HWND) {
    let Some((pieza, widget, Some(lugar))) = con_app(|a| (a.pieza_bajo_el_mouse(v), a.mesa.id_de(v), a.lugar_del_menu(v))) else { return };
    if let Some(id) = widget {
        return de_widget(id, lugar);
    }
    match pieza {
        Some(Pieza::App(i)) => de_app(i, lugar),
        Some(Pieza::Papelera) => de_papelera(lugar),
        Some(Pieza::Musica(_) | Pieza::Tarjeta) => {}
        _ => general(lugar),
    }
}

/// Deja que los menús sigan el tema oscuro de Windows.
///
/// La función no tiene nombre público, solo un número, pero es la misma desde 2018 y la usan
/// también los navegadores. Si no está, los menús simplemente salen claros.
pub fn seguir_tema_oscuro() {
    const DESDE_2018: u32 = 17763;
    unsafe {
        let mut version = OSVERSIONINFOW { dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32, ..Default::default() };
        if RtlGetVersion(&mut version).is_err() || version.dwBuildNumber < DESDE_2018 {
            return;
        }
        let Ok(uxtheme) = LoadLibraryExW(w!("uxtheme.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else { return };
        if let Some(f) = GetProcAddress(uxtheme, PCSTR(135 as *const u8)) {
            let permitir: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
            permitir(1);
        }
    }
}

/// Un menú de Windows. Cada opción lleva un número, y `elegir` devuelve el de la elegida.
struct Menu(HMENU);

impl Menu {
    fn nuevo() -> Option<Self> {
        unsafe { CreatePopupMenu() }.ok().map(Self)
    }

    fn opcion(&self, numero: usize, texto: &str) {
        // En los menús, un & solo subraya la letra siguiente: para mostrarlo se escribe doble. Y una tabulación,
        // que puede venir en el título de una ventana, lo partiría en dos columnas.
        let texto = HSTRING::from(texto.replace('&', "&&").replace(['\t', '\r', '\n'], " "));
        let _ = unsafe { AppendMenuW(self.0, MF_STRING, numero, &texto) };
    }

    /// Una opción con visto bueno si está activa.
    fn marcable(&self, numero: usize, texto: &str, si: bool) {
        let marca = if si { MF_CHECKED } else { MF_UNCHECKED };
        let _ = unsafe { AppendMenuW(self.0, MF_STRING | marca, numero, &HSTRING::from(texto)) };
    }

    fn linea(&self) {
        let _ = unsafe { AppendMenuW(self.0, MF_SEPARATOR, 0, PCWSTR::null()) };
    }

    /// Muestra el menú y espera. 0 es que no se eligió nada.
    fn elegir(self, l: Lugar) -> usize {
        unsafe {
            // Windows exige una ventana propia al frente para que el menú se cierre al hacer clic afuera.
            let antes = GetForegroundWindow();
            let _ = SetForegroundWindow(control());
            ABIERTO.store(true, Ordering::Relaxed);
            let hacia = match l.desde {
                Lado::Abajo => TPM_CENTERALIGN | TPM_BOTTOMALIGN,
                Lado::Arriba => TPM_CENTERALIGN | TPM_TOPALIGN,
                Lado::Izquierda => TPM_LEFTALIGN | TPM_VCENTERALIGN,
                Lado::Derecha => TPM_RIGHTALIGN | TPM_VCENTERALIGN,
            };
            let opciones = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | hacia;
            let elegido = TrackPopupMenu(self.0, opciones, l.x, l.y, None, control(), None).0 as usize;
            ABIERTO.store(false, Ordering::Relaxed);
            enviar(WM_NULL, 0);
            // Si se cerró tocando otra ventana, esa ya quedó al frente: no hay que quitarle el lugar.
            if GetForegroundWindow() == control() {
                let _ = SetForegroundWindow(antes);
            }
            elegido
        }
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        let _ = unsafe { DestroyMenu(self.0) };
    }
}

fn general(lugar: Lugar) {
    let Some(m) = Menu::nuevo() else { return };
    m.opcion(1, tr("Personalizar…"));
    m.opcion(2, tr("Agregar un widget…"));
    m.opcion(3, tr("Fondo de pantalla…"));
    m.opcion(4, tr("Comparar RAM con Seelen UI"));
    m.linea();
    if let Some(v) = version::nueva() {
        m.opcion(6, &tr_con("Bajar la versión {version}…", &[("version", &v)]));
    }
    m.opcion(5, tr("Cerrar RUSTLEEN"));
    match m.elegir(lugar) {
        1 => enviar(WM_ABRIR_AJUSTES, 0),
        2 => enviar(WM_ABRIR_AJUSTES, Pestana::Widgets as usize + 1),
        3 => enviar(WM_ABRIR_AJUSTES, Pestana::Fondo as usize + 1),
        4 => enviar(WM_ABRIR_PANEL, 0),
        5 => cerrar(),
        6 => apps::abrir(version::PAGINA, ""),
        _ => {}
    }
}

fn de_widget(id: u32, lugar: Lugar) {
    let Some(m) = Menu::nuevo() else { return };
    let Some(Some((encima, fijos))) = con_app(|a| Some((a.mesa.widget(id)?.encima, a.ajustes.si(Si::WidgetsFijos)))) else { return };
    m.opcion(1, tr("Personalizar…"));
    m.opcion(2, tr("Duplicar"));
    m.marcable(3, tr("Encima de las ventanas"), encima);
    m.linea();
    m.opcion(4, tr("Agregar otro widget…"));
    m.marcable(5, tr("Dejar todos fijos en su lugar"), fijos);
    m.linea();
    m.opcion(6, tr("Quitar"));
    match m.elegir(lugar) {
        1 => {
            let _ = unsafe { PostMessageW(Some(control()), WM_ABRIR_AJUSTES, WPARAM(0), LPARAM(id as isize)) };
        }
        2 => drop(con_app(|a| a.duplicar_widget(id))),
        3 => drop(con_app(|a| a.alternar_encima(id))),
        4 => enviar(WM_ABRIR_AJUSTES, Pestana::Widgets as usize + 1),
        5 => drop(con_app(App::alternar_fijos)),
        6 => drop(con_app(|a| a.quitar_widget(id))),
        _ => {}
    }
}

fn de_app(i: usize, lugar: Lugar) {
    const ABRIR: usize = 1;
    const FIJAR: usize = 2;
    const CERRAR: usize = 3;
    const IMAGEN: usize = 4;
    const SU_IMAGEN: usize = 5;
    const VENTANA: usize = 100;
    let Some(m) = Menu::nuevo() else { return };
    let Some(Some(a)) = con_app(|a| a.apps.get(i).cloned()) else { return };
    let quien = a.quien();
    let con_otra = con_app(|a| a.ajustes.imagen_de(&quien).is_some()) == Some(true);
    for (n, v) in a.ventanas.iter().take(12).enumerate() {
        let titulo = apps::titulo(*v);
        let corto: String = titulo.chars().take(48).collect();
        m.opcion(VENTANA + n, &if corto == titulo { corto } else { format!("{}…", corto.trim_end()) });
    }
    if !a.ventanas.is_empty() {
        m.linea();
    }
    m.opcion(ABRIR, if a.ventanas.is_empty() { tr("Abrir") } else { tr("Abrir otra ventana") });
    if a.se_puede_fijar() {
        m.opcion(FIJAR, if a.fijada { tr("Quitar del dock") } else { tr("Fijar en el dock") });
    }
    m.opcion(IMAGEN, tr("Cambiar imagen…"));
    if con_otra {
        m.opcion(SU_IMAGEN, tr("Volver a su imagen"));
    }
    match a.ventanas.len() {
        0 => {}
        1 => m.opcion(CERRAR, tr("Cerrar la ventana")),
        n => m.opcion(CERRAR, &tr_con("Cerrar las {n} ventanas", &[("n", &n)])),
    }
    match m.elegir(lugar) {
        ABRIR => apps::abrir(&a.fija.abrir, &a.fija.argumentos),
        FIJAR => {
            con_app(|app| {
                // Mientras el menú estaba abierto la lista pudo cambiar: se busca por su clave.
                if let Some(b) = app.apps.iter_mut().find(|b| b.clave() == a.clave()) {
                    b.fijada = !b.fijada;
                }
                app.guardar_apps();
            });
        }
        CERRAR => a.ventanas.iter().for_each(|v| apps::pedir_cierre(*v)),
        IMAGEN => {
            if let Some(ruta) = panel_ajustes::elegir_archivo(control(), panel_ajustes::Buscar::Imagen) {
                con_app(|app| app.elegir_imagen(&quien, Some(&ruta)));
            }
        }
        SU_IMAGEN => drop(con_app(|app| app.elegir_imagen(&quien, None))),
        n if n >= VENTANA => {
            if let Some(v) = a.ventanas.get(n - VENTANA) {
                apps::traer(*v);
            }
        }
        _ => return,
    }
    con_app(App::repasar_pronto);
}

fn de_papelera(lugar: Lugar) {
    let Some(m) = Menu::nuevo() else { return };
    m.opcion(1, tr("Abrir la papelera"));
    m.opcion(2, tr("Vaciar la papelera…"));
    match m.elegir(lugar) {
        1 => apps::abrir("shell:RecycleBinFolder", ""),
        // Windows pregunta antes de borrar.
        2 => {
            let _ = unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), 0) };
        }
        _ => {}
    }
}
