// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Los menús del clic derecho.

use crate::ajustes::Si;
use crate::app::App;
use crate::apps;
use crate::dock::Pieza;
use crate::lienzo::{Caja, Color, Lienzo};
use crate::superficie::Lado;
use crate::tema::Tema;
use crate::texto::{Estilo, Textos};
use crate::trazos::{self, Icono};
use crate::*;
use windows::Wdk::System::SystemServices::RtlGetVersion;
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_DOWN, VK_RETURN, VK_UP};
use windows::Win32::UI::Shell::SHEmptyRecycleBinW;
use windows::core::PCSTR;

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

/// Deja que los menús de Windows, como el de un campo de texto, sigan su tema oscuro.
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

enum Fila {
    Opcion { numero: usize, texto: String, icono: Option<Icono>, marca: bool },
    Linea,
}

/// Un menú dibujado por la app. Cada opción lleva un número, y `elegir` devuelve el de la elegida.
struct Menu(Vec<Fila>);

/// Medidas del menú, sin escala.
const FILA: f32 = 34.0;
const LINEA: f32 = 9.0;
const ORILLA: f32 = 6.0;
const SOMBRA: f32 = 18.0;
/// Dónde parte el texto, después del ícono.
const TEXTO: f32 = 38.0;
const ANCHO_MINIMO: f32 = 200.0;
const ANCHO_MAXIMO: f32 = 420.0;

/// Otra ventana pasó al frente: el menú se cierra.
static PERDIO_EL_FRENTE: AtomicBool = AtomicBool::new(false);

pub unsafe extern "system" fn proc_menu(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_ACTIVATE && wp.0 & 0xFFFF == WA_INACTIVE as usize {
            PERDIO_EL_FRENTE.store(true, Ordering::Relaxed);
            // El menú espera mensajes: con uno cualquiera se entera.
            let _ = PostMessageW(Some(v), WM_NULL, WPARAM(0), LPARAM(0));
        }
        DefWindowProcW(v, msg, wp, lp)
    }
}

impl Menu {
    fn nuevo() -> Self {
        Self(Vec::new())
    }

    fn opcion(&mut self, numero: usize, icono: Icono, texto: &str) {
        // El título de una ventana puede traer saltos de línea.
        let texto = texto.replace(['\t', '\r', '\n'], " ");
        self.0.push(Fila::Opcion { numero, texto, icono: Some(icono), marca: false });
    }

    /// Una opción con visto bueno si está activa.
    fn marcable(&mut self, numero: usize, texto: &str, si: bool) {
        self.0.push(Fila::Opcion { numero, texto: texto.into(), icono: si.then_some(Icono::Visto), marca: true });
    }

    fn linea(&mut self) {
        self.0.push(Fila::Linea);
    }

    /// Lo que ocupa cada fila de alto, y dónde parte, sin escala y contando desde el borde del menú.
    fn lugares(&self) -> Vec<(f32, f32)> {
        let mut y = ORILLA;
        let alto = |f: &Fila| if matches!(f, Fila::Linea) { LINEA } else { FILA };
        self.0
            .iter()
            .map(|f| {
                let este = (y, alto(f));
                y += este.1;
                este
            })
            .collect()
    }

    /// La opción que hay a esa altura.
    fn fila_en(&self, y: f32) -> Option<usize> {
        let i = self.lugares().iter().position(|(desde, alto)| y >= *desde && y < desde + alto)?;
        matches!(self.0[i], Fila::Opcion { .. }).then_some(i)
    }

    /// La opción siguiente o la anterior, dando la vuelta y saltando las líneas.
    fn vecina(&self, actual: Option<usize>, paso: isize) -> Option<usize> {
        let n = self.0.len() as isize;
        let desde = actual.map_or(if paso > 0 { -1 } else { n }, |i| i as isize);
        (1..=n).map(|k| (desde + paso * k).rem_euclid(n) as usize).find(|&i| matches!(self.0[i], Fila::Opcion { .. }))
    }

    /// Muestra el menú y espera. 0 es que no se eligió nada.
    fn elegir(self, l: Lugar) -> usize {
        let m = unsafe { MonitorFromPoint(POINT { x: l.x, y: l.y }, MONITOR_DEFAULTTONEAREST) };
        let Some((pantalla, s)) = app::pantalla(m) else { return 0 };
        let letra = Estilo::normal(13.5 * s);
        let largo = con_app(|a| {
            a.para_dibujar(|_, t| self.0.iter().map(|f| if let Fila::Opcion { texto, .. } = f { t.ancho(texto, letra) } else { 0.0 }).fold(0.0, f32::max))
        });
        let Some(largo) = largo else { return 0 };
        let margen = (SOMBRA * s).round();
        let ancho = (largo + (TEXTO + 20.0) * s).clamp(ANCHO_MINIMO * s, ANCHO_MAXIMO * s).round();
        let alto = (self.lugares().last().map_or(0.0, |(y, h)| y + h + ORILLA) * s).round();
        let c = Caja::nueva(margen, margen, ancho, alto);
        let Ok(mut lienzo) = Lienzo::nuevo((ancho + 2.0 * margen) as i32, (alto + 2.0 * margen) as i32) else { return 0 };

        let (x, y) = donde(l, (ancho as i32, alto as i32), pantalla);
        let (x, y) = (x - margen as i32, y - margen as i32);
        unsafe {
            let estilo = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
            let Ok(ventana) = CreateWindowExW(estilo, CLASE_MENU, w!("Menú"), WS_POPUP, x, y, 1, 1, None, None, None, None) else { return 0 };
            let antes = GetForegroundWindow();
            let mut encima = None;
            let mut pintar = |encima: Option<usize>| {
                con_app(|a| a.para_dibujar(|tema, t| self.pintar(&mut lienzo, c, s, encima, tema, t)));
                let _ = lienzo.publicar(ventana, x, y, 255);
            };
            pintar(encima);
            ABIERTO.store(true, Ordering::Relaxed);
            PERDIO_EL_FRENTE.store(false, Ordering::Relaxed);
            let _ = ShowWindow(ventana, SW_SHOW);
            let _ = SetForegroundWindow(ventana);
            let abierto = std::time::Instant::now();

            // El menú atiende aquí sus mensajes, y los demás siguen su camino: la barra y los widgets no se detienen.
            let mut elegido = 0;
            let mut msg = MSG::default();
            loop {
                let sigue = GetMessageW(&mut msg, None, 0, 0).0;
                if sigue <= 0 {
                    // La app se está cerrando: el aviso es para el ciclo de afuera.
                    PostQuitMessage(msg.wParam.0 as i32);
                    break;
                }
                let sin_frente = abierto.elapsed() > Duration::from_millis(700) && GetForegroundWindow() != ventana;
                if PERDIO_EL_FRENTE.load(Ordering::Relaxed) || sin_frente {
                    // Lo que llegó es para otra ventana, y no se pierde.
                    DispatchMessageW(&msg);
                    break;
                }
                if msg.hwnd != ventana {
                    // La barra, el dock y los widgets no pasan al frente al tocarlos: hay que cerrarlo desde aquí.
                    if matches!(msg.message, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_LBUTTONDBLCLK | WM_HOTKEY) {
                        let _ = PostMessageW(msg.hwnd.is_invalid().then_some(control()).or(Some(msg.hwnd)), msg.message, msg.wParam, msg.lParam);
                        break;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                    continue;
                }
                let (mx, my) = ((msg.lParam.0 & 0xFFFF) as i16 as f32, (msg.lParam.0 >> 16 & 0xFFFF) as i16 as f32);
                let bajo_el_mouse = c.contiene(mx, my).then(|| self.fila_en((my - c.y) / s)).flatten();
                let nueva = match msg.message {
                    WM_MOUSEMOVE => bajo_el_mouse,
                    WM_LBUTTONUP | WM_RBUTTONUP => match bajo_el_mouse {
                        Some(i) => {
                            elegido = self.numero(i);
                            break;
                        }
                        None => encima,
                    },
                    WM_KEYDOWN => match VIRTUAL_KEY(msg.wParam.0 as u16) {
                        VK_ESCAPE => break,
                        VK_DOWN => self.vecina(encima, 1),
                        VK_UP => self.vecina(encima, -1),
                        VK_RETURN if encima.is_some() => {
                            elegido = encima.map_or(0, |i| self.numero(i));
                            break;
                        }
                        _ => encima,
                    },
                    _ => {
                        DispatchMessageW(&msg);
                        encima
                    }
                };
                if nueva != encima {
                    encima = nueva;
                    pintar(encima);
                }
            }
            // Si se cerró tocando otra ventana, esa ya quedó al frente: no hay que quitarle el lugar.
            if GetForegroundWindow() == ventana {
                let _ = SetForegroundWindow(antes);
            }
            let _ = DestroyWindow(ventana);
            ABIERTO.store(false, Ordering::Relaxed);
            elegido
        }
    }

    fn numero(&self, i: usize) -> usize {
        if let Fila::Opcion { numero, .. } = &self.0[i] { *numero } else { 0 }
    }

    fn pintar(&self, l: &mut Lienzo, c: Caja, s: f32, encima: Option<usize>, tema: &Tema, t: &Textos) {
        let radio = 10.0 * tema.esquinas * s;
        l.llenar(0);
        l.sombra(Caja { y: c.y + 3.0 * s, ..c }, radio, SOMBRA * s, tema.sombra);
        l.caja(c, radio, Color { a: 255, ..tema.fondo });
        l.borde(c, radio, s.max(1.0), tema.contorno);
        let letra = Estilo::normal(13.5 * s);
        for (i, (f, (y, alto))) in self.0.iter().zip(self.lugares()).enumerate() {
            let fila = Caja::nueva(c.x + ORILLA * s, c.y + y * s, c.w - 2.0 * ORILLA * s, alto * s);
            let cy = fila.y + fila.h / 2.0;
            match f {
                Fila::Linea => l.caja(Caja::nueva(fila.x + 6.0 * s, cy.round(), fila.w - 12.0 * s, s.max(1.0)), 0.0, tema.contorno),
                Fila::Opcion { texto, icono, marca, .. } => {
                    if encima == Some(i) {
                        l.caja(fila, 7.0 * tema.esquinas * s, tema.realce);
                    }
                    let lado = 16.0 * s;
                    if let Some(icono) = icono {
                        let color = if *marca { tema.acento } else { tema.texto };
                        trazos::dibujar(l, *icono, Caja::nueva(fila.x + 8.0 * s, cy - lado / 2.0, lado, lado), color, tema);
                    }
                    let x = c.x + TEXTO * s;
                    t.linea(l, texto, letra, tema.texto, x, t.base(cy, letra), c.x + c.w - x - 12.0 * s);
                }
            }
        }
    }
}

/// La esquina de arriba a la izquierda del menú: hacia el lado contrario del borde del que sale, y dentro de la pantalla.
fn donde(l: Lugar, (ancho, alto): (i32, i32), p: RECT) -> (i32, i32) {
    let (x, y) = match l.desde {
        Lado::Abajo => (l.x - ancho / 2, l.y - alto),
        Lado::Arriba => (l.x - ancho / 2, l.y),
        Lado::Izquierda => (l.x, l.y - alto / 2),
        Lado::Derecha => (l.x - ancho, l.y - alto / 2),
    };
    const AIRE: i32 = 6;
    let dentro = |v: i32, desde: i32, hasta: i32| v.min(hasta - AIRE).max(desde + AIRE);
    (dentro(x, p.left, p.right - ancho), dentro(y, p.top, p.bottom - alto))
}

fn general(lugar: Lugar) {
    let mut m = Menu::nuevo();
    m.opcion(1, Icono::Engranaje, tr("Personalizar…"));
    m.opcion(2, Icono::Widgets, tr("Agregar un widget…"));
    m.opcion(3, Icono::Fondo, tr("Fondo de pantalla…"));
    m.opcion(4, Icono::Ram, tr("Comparar RAM con Seelen UI"));
    m.linea();
    if let Some(v) = version::nueva() {
        m.opcion(6, Icono::Baja, &tr_con("Bajar la versión {version}…", &[("version", &v)]));
    }
    m.opcion(5, Icono::Apagar, tr("Cerrar RUSTLEEN"));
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
    let mut m = Menu::nuevo();
    let Some(Some((encima, fijos))) = con_app(|a| Some((a.mesa.widget(id)?.encima, a.ajustes.si(Si::WidgetsFijos)))) else { return };
    m.opcion(1, Icono::Lapiz, tr("Personalizar…"));
    m.opcion(2, Icono::Duplicar, tr("Duplicar"));
    m.marcable(3, tr("Encima de las ventanas"), encima);
    m.linea();
    m.opcion(4, Icono::Mas, tr("Agregar otro widget…"));
    m.marcable(5, tr("Dejar todos fijos en su lugar"), fijos);
    m.linea();
    m.opcion(6, Icono::Cerrar, tr("Quitar"));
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
    let mut m = Menu::nuevo();
    let Some(Some(a)) = con_app(|a| a.apps.get(i).cloned()) else { return };
    let quien = a.quien();
    let con_otra = con_app(|a| a.ajustes.imagen_de(&quien).is_some()) == Some(true);
    for (n, v) in a.ventanas.iter().take(12).enumerate() {
        let titulo = apps::titulo(*v);
        let corto: String = titulo.chars().take(48).collect();
        m.opcion(VENTANA + n, Icono::BarraArriba, &if corto == titulo { corto } else { format!("{}…", corto.trim_end()) });
    }
    if !a.ventanas.is_empty() {
        m.linea();
    }
    m.opcion(ABRIR, Icono::Mas, if a.ventanas.is_empty() { tr("Abrir") } else { tr("Abrir otra ventana") });
    if a.se_puede_fijar() {
        m.opcion(FIJAR, Icono::DockAbajo, if a.fijada { tr("Quitar del dock") } else { tr("Fijar en el dock") });
    }
    m.opcion(IMAGEN, Icono::Imagen, tr("Cambiar imagen…"));
    if con_otra {
        m.opcion(SU_IMAGEN, Icono::Volver, tr("Volver a su imagen"));
    }
    match a.ventanas.len() {
        0 => {}
        1 => m.opcion(CERRAR, Icono::Cerrar, tr("Cerrar la ventana")),
        n => m.opcion(CERRAR, Icono::Cerrar, &tr_con("Cerrar las {n} ventanas", &[("n", &n)])),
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
    let mut m = Menu::nuevo();
    m.opcion(1, Icono::Papelera { llena: true }, tr("Abrir la papelera"));
    m.opcion(2, Icono::Cerrar, tr("Vaciar la papelera…"));
    match m.elegir(lugar) {
        1 => apps::abrir("shell:RecycleBinFolder", ""),
        // Windows pregunta antes de borrar.
        2 => {
            let _ = unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), 0) };
        }
        _ => {}
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn menu() -> Menu {
        let mut m = Menu::nuevo();
        m.opcion(1, Icono::Mas, "Uno");
        m.linea();
        m.marcable(2, "Dos", true);
        m
    }

    #[test]
    fn el_teclado_salta_las_lineas_y_da_la_vuelta() {
        let m = menu();
        assert_eq!([m.vecina(None, 1), m.vecina(Some(0), 1), m.vecina(Some(2), 1)], [Some(0), Some(2), Some(0)]);
        assert_eq!([m.vecina(None, -1), m.vecina(Some(2), -1), m.vecina(Some(0), -1)], [Some(2), Some(0), Some(2)]);
    }

    #[test]
    fn una_linea_no_se_elige() {
        let m = menu();
        assert_eq!([m.fila_en(0.0), m.fila_en(10.0), m.fila_en(44.0), m.fila_en(60.0), m.fila_en(90.0)], [None, Some(0), None, Some(2), None]);
    }

    #[test]
    fn no_se_sale_de_la_pantalla() {
        let p = RECT { left: -1920, top: 0, right: 0, bottom: 1080 };
        assert_eq!(donde(Lugar { x: -10, y: 1000, desde: Lado::Abajo }, (200, 300), p), (-206, 700));
        assert_eq!(donde(Lugar { x: -1900, y: 40, desde: Lado::Izquierda }, (200, 300), p), (-1900, 6));
    }
}
