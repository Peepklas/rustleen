// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! RUSTLEEN: barra, dock, widgets y fondos para Windows escritos en Rust, sin navegador.
//!
//! El programa duerme casi todo el tiempo. Mientras nada se ve, solo mira unas diez veces por
//! segundo si el mouse tocó un borde de la pantalla. Lo demás lo avisa Windows.
#![windows_subsystem = "windows"]
#![allow(clippy::too_many_arguments, clippy::missing_const_for_thread_local)]

mod ajustes;
mod app;
mod apps;
mod archivos;
mod audio;
mod aviso_volumen;
mod ayudante;
mod barra;
mod barra_windows;
mod bateria;
mod buscador;
mod caidas;
mod campo;
mod clima;
mod datos;
mod dock;
mod editor;
mod escribir;
mod escritorio;
mod escritorios;
mod espectro;
mod estilos;
mod etiquetas;
mod fondos;
mod fuentes;
mod gpu;
mod historial;
mod iconos;
mod idioma;
mod imagenes;
mod instalador;
mod internet;
mod json;
mod lienzo;
mod logos;
mod memoria;
mod menus;
mod mesa;
mod modulos;
mod motor;
mod musica;
mod panel;
mod panel_ajustes;
mod pintar_widget;
mod portada;
mod procesos;
mod rapido;
mod red;
mod reloj;
mod superficie;
mod svg;
mod tecla_windows;
mod tema;
mod texto;
mod trazos;
mod ui;
mod ventana_activa;
use buscador::Busca;
mod version;
mod video;
mod vistas;
mod wallpaper_engine;
mod widgets;

use app::App;
use campo::{WM_CAMPO_FLECHA, WM_CAMPO_LISTO};
use idioma::{tr, tr_con};
use panel_ajustes::{Buscar, Mouse, elegir_archivo};
use std::cell::RefCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::Duration;
use ui::{Accion, Pestana};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::HDC;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, LOAD_LIBRARY_SEARCH_SYSTEM32, LOAD_LIBRARY_SEARCH_USER_DIRS, SetDefaultDllDirectories};
use windows::Win32::System::Power::RegisterPowerSettingNotification;
use windows::Win32::System::SystemServices::{GUID_ACDC_POWER_SOURCE, GUID_BATTERY_PERCENTAGE_REMAINING};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Accessibility::HWINEVENTHOOK;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_ESCAPE};
use windows::Win32::UI::Shell::ABN_POSCHANGED;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Result, w};

// Mensajes propios, todos dirigidos a la ventana de control.
pub const WM_VOLUMEN: u32 = WM_APP + 1;
pub const WM_EQUIPO: u32 = WM_APP + 2;
pub const WM_VENTANA: u32 = WM_APP + 3;
/// Solo para pruebas.
#[cfg(feature = "demo")]
const WM_CAER: u32 = WM_APP + 99;
pub const WM_APPBAR: u32 = WM_APP + 4;
pub const WM_MONITORES: u32 = WM_APP + 5;
pub const WM_ABRIR_PANEL: u32 = WM_APP + 6;
pub const WM_CERRAR_PANEL: u32 = WM_APP + 7;
pub const WM_MUSICA: u32 = WM_APP + 8;
pub const WM_PAPELERA: u32 = WM_APP + 9;
pub const WM_ABRIR_AJUSTES: u32 = WM_APP + 10;
pub const WM_CERRAR_AJUSTES: u32 = WM_APP + 11;
pub const WM_COLOR: u32 = WM_APP + 12;
/// Lo manda el proceso del fondo cuando no pudo dibujarlo.
pub const WM_FONDO_FALLIDO: u32 = WM_APP + 13;
/// Se abrieron imágenes que alguien esperaba.
pub const WM_VISTA: u32 = WM_APP + 14;
/// Llegó el clima.
pub const WM_DATOS: u32 = WM_APP + 15;
/// Se hizo clic fuera de lo que se estaba escribiendo en el escritorio. Lleva su ventana.
pub const WM_CERRAR_ESCRIBIR: u32 = WM_APP + 16;
/// El ayudante averiguó algo de lo que se le encargó.
pub const WM_AVERIGUADO: u32 = WM_APP + 18;
/// Hay que cerrar el buscador de apps: perdió el teclado o ya se eligió una.
pub const WM_CERRAR_BUSCADOR: u32 = WM_APP + 19;
/// Otro hilo terminó de leer la lista de apps instaladas.
pub const WM_INSTALADAS: u32 = WM_APP + 20;
/// Abrir el buscador, o cerrarlo si está abierto.
pub const WM_BUSCADOR: u32 = WM_APP + 21;
/// Se apretó una tecla de volumen: 0 silencio, 1 bajar, 2 subir.
pub const WM_TECLA_VOLUMEN: u32 = WM_APP + 22;
pub const WM_CERRAR_RAPIDO: u32 = WM_APP + 23;
/// Un cambio en Windows, y cuál.
const WM_CAMBIO: u32 = WM_APP + 17;
const CAMBIO_DE_TEMA: usize = 0;
const CAMBIO_DE_FOTO: usize = 1;
const CAMBIO_DE_HORA: usize = 2;
const CAMBIO_DE_ENERGIA: usize = 3;

// Temporizadores.
pub const T_MOUSE: usize = 1;
pub const T_RELOJ: usize = 2;
pub const T_MEMORIA: usize = 3;
pub const T_VENTANA: usize = 4;
pub const T_UBICAR: usize = 5;
pub const T_MONITORES: usize = 6;
pub const T_PANEL: usize = 7;
/// Solo para pruebas: Wine no avisa cuando cambia la ventana activa, así que se simula.
#[cfg(feature = "demo")]
const T_DEMO: usize = 8;
pub const T_WIDGETS: usize = 9;
const T_CERRAR: usize = 10;
pub const T_ESCRITORIO: usize = 11;
/// Pasó el rato en que el aviso de volumen queda a la vista.
pub const T_VOLUMEN: usize = 12;

pub const CLASE_CONTROL: PCWSTR = w!("RustleenControl");
pub const CLASE_BARRA: PCWSTR = w!("RustleenBarra");
pub const CLASE_DOCK: PCWSTR = w!("RustleenDock");
pub const CLASE_PANEL: PCWSTR = w!("RustleenPanel");
pub const CLASE_AJUSTES: PCWSTR = w!("RustleenAjustes");
pub const CLASE_WIDGET: PCWSTR = w!("RustleenWidget");
pub const CLASE_ESCRIBIR: PCWSTR = w!("RustleenEscribir");
pub const CLASE_BUSCADOR: PCWSTR = w!("RustleenBuscador");
pub const CLASE_VOLUMEN: PCWSTR = w!("RustleenVolumen");
pub const CLASE_RAPIDO: PCWSTR = w!("RustleenRapido");
pub const CLASE_MENU: PCWSTR = w!("RustleenMenu");

/// Ventana invisible que recibe los avisos de Windows.
static CONTROL: AtomicIsize = AtomicIsize::new(0);
/// Hay una lectura de la ventana activa en camino.
static VENTANA_PENDIENTE: AtomicBool = AtomicBool::new(false);

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

fn main() {
    // Las bibliotecas que Windows cargue de aquí en adelante se buscan solo entre las suyas, y no en la carpeta donde
    // esté este programa: en la de descargas, por ejemplo, cualquiera pudo dejar una con el mismo nombre. La segunda
    // opción deja que el controlador de la tarjeta de video agregue su propia carpeta.
    let _ = unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS) };
    caidas::vigilar();
    if let Err(e) = correr() {
        mostrar_error(&format!("{}\n\n{e}", tr("Windows no dejó completar la operación.")));
    }
}

fn correr() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;

        let argumento = std::env::args().nth(1);
        if argumento.as_deref() == Some("--fondo") {
            correr_fondo();
            return Ok(());
        }
        if instalador::atender(argumento.as_deref(), CLASE_CONTROL)? {
            return Ok(());
        }

        // Una sola copia a la vez: si ya está abierta, muestra los ajustes.
        let caidas = caidas::cuantas(std::env::args());
        let mut _unica = CreateMutexW(None, false, w!("Local\\Rustleen"))?;
        let mut ya_estaba = GetLastError() == ERROR_ALREADY_EXISTS;
        // Puede que la anterior todavía se esté cerrando: si viene de una caída, o si ya no tiene su ventana. O que recién
        // esté partiendo, y aún no la tenga.
        for _ in 0..50 {
            if !ya_estaba || caidas == 0 && FindWindowW(CLASE_CONTROL, None).is_ok() {
                break;
            }
            let _ = CloseHandle(_unica);
            std::thread::sleep(Duration::from_millis(100));
            _unica = CreateMutexW(None, false, w!("Local\\Rustleen"))?;
            ya_estaba = GetLastError() == ERROR_ALREADY_EXISTS;
        }
        if ya_estaba {
            if let Ok(v) = FindWindowW(CLASE_CONTROL, None) {
                let _ = AllowSetForegroundWindow(ASFW_ANY); // para que la ventana pueda ponerse al frente
                let _ = PostMessageW(Some(v), WM_ABRIR_AJUSTES, WPARAM(0), LPARAM(0));
            }
            return Ok(());
        }

        caidas::volver_si_cae(caidas);
        menus::seguir_tema_oscuro();
        let instancia: HINSTANCE = GetModuleHandleW(None)?.into();
        registrar(instancia, CLASE_CONTROL, proc_control)?;
        registrar(instancia, CLASE_BARRA, proc_superficie)?;
        registrar(instancia, CLASE_DOCK, proc_superficie)?;
        registrar(instancia, CLASE_PANEL, proc_panel)?;
        registrar(instancia, CLASE_AJUSTES, proc_ajustes)?;
        registrar(instancia, CLASE_WIDGET, proc_widget)?;
        registrar(instancia, CLASE_ESCRIBIR, proc_escribir)?;
        registrar(instancia, CLASE_BUSCADOR, proc_buscador)?;
        registrar(instancia, CLASE_VOLUMEN, proc_volumen)?;
        registrar(instancia, CLASE_RAPIDO, proc_rapido)?;
        registrar(instancia, CLASE_MENU, menus::proc_menu)?;

        let control = CreateWindowExW(WS_EX_TOOLWINDOW, CLASE_CONTROL, w!("RUSTLEEN"), WS_POPUP, 0, 0, 0, 0, None, None, Some(instancia), None)?;
        CONTROL.store(control.0 as isize, Ordering::Relaxed);
        APP.set(Some(App::nueva(instancia, Some(al_cambiar_ventana))?));
        con_app(|a| a.poner_atajo());
        con_app(|a| a.barra_de_windows());
        con_app(App::probar_aviso_volumen);

        let aviso = HANDLE(control.0);
        let _ = RegisterPowerSettingNotification(aviso, &GUID_BATTERY_PERCENTAGE_REMAINING, DEVICE_NOTIFY_WINDOW_HANDLE);
        let _ = RegisterPowerSettingNotification(aviso, &GUID_ACDC_POWER_SOURCE, DEVICE_NOTIFY_WINDOW_HANDLE);
        temporizador(T_MOUSE, 10);
        temporizador(T_RELOJ, reloj::hasta_el_cambio(false));
        temporizador(T_MEMORIA, 1500);
        #[cfg(feature = "demo")]
        if std::env::var_os("DEMO_QUIETO").is_none() {
            temporizador(T_DEMO, 300);
        }
        // Al abrirla a mano muestra los ajustes. Cuando parte con Windows, no interrumpe.
        if argumento.as_deref() != Some(instalador::EN_SILENCIO) {
            enviar(WM_ABRIR_AJUSTES, 0);
        }

        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    Ok(())
}

/// El proceso que dibuja el fondo. Si algo falla, avisa a las barras para que no lo intenten de nuevo.
fn correr_fondo() {
    let Err(e) = motor::correr() else { return };
    if let Ok(v) = unsafe { FindWindowW(CLASE_CONTROL, None) } {
        let _ = unsafe { PostMessageW(Some(v), WM_FONDO_FALLIDO, WPARAM(0), LPARAM(0)) };
    }
    let guardados = ajustes::solo_ajustes();
    if let Some(a) = &guardados {
        idioma::elegir(a.opcion(ajustes::Op::Idioma));
    }
    match guardados.map(|a| a.fondo) {
        Some(fondos::Fondo::Video(ruta)) => {
            mostrar_error(&format!("{}\n\n{ruta}", tr("No se pudo reproducir este video. Puede estar dañado, o a Windows le falta su formato.")));
        }
        _ => mostrar_error(&format!("{}\n\n{e}", tr("No se pudo mostrar el fondo animado."))),
    }
}

type Procedimiento = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

fn registrar(instancia: HINSTANCE, nombre: PCWSTR, procedimiento: Procedimiento) -> Result<()> {
    unsafe {
        let clase = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedimiento),
            hInstance: instancia,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            // El ícono del programa, que en los recursos es el número 1.
            hIcon: LoadIconW(Some(instancia), PCWSTR(std::ptr::without_provenance(1))).unwrap_or_default(),
            lpszClassName: nombre,
            ..Default::default()
        };
        if RegisterClassExW(&clase) == 0 { Err(windows::core::Error::from_thread()) } else { Ok(()) }
    }
}

// ---- Ayudas que usa todo el programa ----

pub fn control() -> HWND {
    HWND(CONTROL.load(Ordering::Relaxed) as _)
}

pub fn enviar(mensaje: u32, dato: usize) {
    let _ = unsafe { PostMessageW(Some(control()), mensaje, WPARAM(dato), LPARAM(0)) };
}

pub fn temporizador(cual: usize, ms: u32) {
    unsafe { SetTimer(Some(control()), cual, ms, None) };
}

/// Trabaja con la aplicación. Si justo está ocupada (Windows a veces entrega un aviso en
/// medio de otra llamada), no hace nada y devuelve `None`.
pub fn con_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

pub fn mostrar_error(texto: &str) {
    let letras: Vec<u16> = texto.encode_utf16().chain([0]).collect();
    unsafe { MessageBoxW(None, PCWSTR(letras.as_ptr()), w!("RUSTLEEN"), MB_OK | MB_ICONERROR) };
}

pub fn cerrar() {
    // Se saca la aplicación antes de destruir, para devolver el espacio reservado en cada monitor.
    let Ok(app) = APP.with(|a| a.try_borrow_mut().map(|mut a| a.take())) else {
        return temporizador(T_CERRAR, 50); // está en medio de algo: se intenta en un momento
    };
    if let Some(a) = app {
        a.cerrar();
    }
    let _ = unsafe { DestroyWindow(control()) };
}

// ---- Avisos de Windows ----

/// Windows llama aquí cuando cambia la ventana activa o su título.
unsafe extern "system" fn al_cambiar_ventana(_: HWINEVENTHOOK, evento: u32, v: HWND, objeto: i32, hijo: i32, _: u32, _: u32) {
    if evento == EVENT_SYSTEM_FOREGROUND {
        enviar(WM_VENTANA, 1);
    } else if objeto == OBJID_WINDOW.0 && hijo == 0 && v == unsafe { GetForegroundWindow() } {
        enviar(WM_VENTANA, 0);
    }
}

/// Aviso que manda el Explorador de Windows cada vez que parte.
fn barra_de_tareas_creada() -> u32 {
    static AVISO: OnceLock<u32> = OnceLock::new();
    *AVISO.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

unsafe extern "system" fn proc_control(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => {
                match wp.0 {
                    T_MOUSE => con_app(App::vuelta),
                    T_RELOJ => con_app(App::actualizar_hora),
                    T_MEMORIA => con_app(App::actualizar_memoria),
                    T_PANEL => con_app(App::medir_panel),
                    T_WIDGETS => con_app(|a| {
                        let todo = a.mesa.toca_todo();
                        a.repasar_widgets(todo);
                    }),
                    #[cfg(feature = "demo")]
                    T_DEMO => con_app(App::actualizar_ventana),
                    una_vez => {
                        let _ = KillTimer(Some(v), una_vez);
                        match una_vez {
                            T_VENTANA => {
                                VENTANA_PENDIENTE.store(false, Ordering::Relaxed);
                                con_app(App::actualizar_ventana)
                            }
                            T_UBICAR => con_app(App::ubicar),
                            T_ESCRITORIO => con_app(App::vigilar_escritorio),
                            T_VOLUMEN => con_app(App::cerrar_aviso_volumen),
                            T_MONITORES => con_app(|a| {
                                let _ = a.crear_superficies();
                            }),
                            T_CERRAR => {
                                cerrar();
                                None
                            }
                            _ => None,
                        }
                    }
                };
            }
            WM_VOLUMEN => {
                con_app(App::actualizar_volumen);
            }
            WM_TECLA_VOLUMEN => {
                con_app(|a| a.tecla_de_volumen(wp.0));
            }
            WM_EQUIPO => {
                con_app(App::cambiar_parlante);
            }
            WM_VENTANA => {
                con_app(|a| a.cambio_ventana(wp.0 == 1));
                // Junta los avisos seguidos: hay programas que cambian su título muchas veces por segundo.
                if !VENTANA_PENDIENTE.swap(true, Ordering::Relaxed) {
                    temporizador(T_VENTANA, 60);
                }
            }
            WM_APPBAR if wp.0 as u32 == ABN_POSCHANGED => temporizador(T_UBICAR, 250),
            // Cambió la resolución, la escala o los monitores, o se reinició el Explorador.
            WM_DISPLAYCHANGE | WM_MONITORES => temporizador(T_MONITORES, 500),
            // Estos los entrega Windows directo, a veces en medio de otra cosa que se está haciendo. Se dejan
            // para la vuelta siguiente, así no se pierden.
            WM_POWERBROADCAST => {
                enviar(WM_CAMBIO, CAMBIO_DE_ENERGIA);
                return LRESULT(1);
            }
            WM_TIMECHANGE => enviar(WM_CAMBIO, CAMBIO_DE_HORA),
            WM_SETTINGCHANGE if wp.0 as u32 == SPI_SETDESKWALLPAPER.0 => enviar(WM_CAMBIO, CAMBIO_DE_FOTO),
            WM_SETTINGCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => enviar(WM_CAMBIO, CAMBIO_DE_TEMA),
            WM_CAMBIO => {
                con_app(|a| match wp.0 {
                    CAMBIO_DE_FOTO => a.buscar_color(),
                    CAMBIO_DE_HORA => a.actualizar_hora(),
                    CAMBIO_DE_ENERGIA => {
                        a.actualizar_energia();
                        a.actualizar_hora(); // por si el equipo viene despertando
                    }
                    _ => a.actualizar_tema(),
                });
            }
            // Se apaga el equipo o se cierra la sesión: se guarda lo que se estaba escribiendo.
            WM_ENDSESSION if wp.0 != 0 => cerrar(),
            WM_COLOR => {
                con_app(|a| a.recibir_color(wp.0));
            }
            WM_ABRIR_AJUSTES => {
                let pestanas = [Pestana::Apariencia, Pestana::Barra, Pestana::Dock, Pestana::Widgets, Pestana::Fondo, Pestana::General];
                // 0 es donde haya quedado, y las pestañas se cuentan desde 1.
                let cual = wp.0.checked_sub(1).and_then(|i| pestanas.get(i)).copied();
                con_app(|a| a.abrir_ajustes(cual, (lp.0 != 0).then_some(lp.0 as u32)));
            }
            WM_CERRAR_AJUSTES => {
                con_app(App::cerrar_ajustes);
            }
            WM_FONDO_FALLIDO => {
                con_app(App::fondo_fallido);
            }
            WM_MUSICA => {
                con_app(App::actualizar_musica);
            }
            WM_DATOS => {
                con_app(App::llegaron_datos);
            }
            WM_VISTA => {
                con_app(App::llegaron_vistas);
            }
            WM_AVERIGUADO => {
                con_app(App::tomar_lo_averiguado);
            }
            WM_HOTKEY => {
                con_app(|a| a.alternar_buscador(false));
            }
            // Con un 1 se abre como menú Inicio.
            WM_BUSCADOR => {
                con_app(|a| a.alternar_buscador(wp.0 == 1));
            }
            WM_CERRAR_BUSCADOR => {
                con_app(App::cerrar_buscador);
            }
            WM_INSTALADAS => {
                con_app(App::llegaron_las_instaladas);
            }
            WM_CERRAR_ESCRIBIR => {
                con_app(|a| a.salir_de_escribir(HWND(wp.0 as _)));
            }
            WM_PAPELERA => {
                con_app(|a| a.actualizar_papelera(wp.0 == 1));
            }
            WM_ABRIR_PANEL => {
                con_app(|a| a.abrir_panel(None));
            }
            WM_CERRAR_RAPIDO => {
                con_app(App::cerrar_rapido);
            }
            WM_CERRAR_PANEL => {
                con_app(App::cerrar_panel);
            }
            #[cfg(feature = "demo")]
            WM_CAER if wp.0 == 1 => drop(std::thread::spawn(|| panic!("caída de prueba en otro hilo"))),
            #[cfg(feature = "demo")]
            WM_CAER => panic!("caída de prueba"),
            WM_CLOSE => cerrar(), // lo pide el instalador al actualizar o quitar la app
            WM_DESTROY => PostQuitMessage(0),
            _ if msg == barra_de_tareas_creada() => enviar(WM_MONITORES, 0),
            _ => return DefWindowProcW(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// La barra y el dock.
unsafe extern "system" fn proc_superficie(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_MOUSEMOVE => {
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: v, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
                con_app(|a| a.pasar_por(v, true));
            }
            WM_MOUSELEAVE => {
                con_app(|a| a.pasar_por(v, false));
            }
            WM_LBUTTONDOWN => {
                SetCapture(v); // para seguir el mouse aunque se salga mientras arrastra
                con_app(|a| a.apretar(v));
            }
            WM_LBUTTONUP => {
                con_app(|a| a.soltar(v));
                let _ = ReleaseCapture();
            }
            WM_CAPTURECHANGED => {
                con_app(App::olvidar_agarre);
            }
            WM_MBUTTONUP => {
                con_app(|a| a.clic_del_medio(v));
            }
            WM_RBUTTONUP => menus::abrir(v),
            WM_MOUSEWHEEL => {
                let vueltas = (wp.0 >> 16) as u16 as i16 as f32 / WHEEL_DELTA as f32;
                con_app(|a| a.rueda(v, vueltas));
            }
            WM_DPICHANGED => {
                // Solo si de verdad cambió: rehacer las ventanas puede provocar otro aviso igual.
                let escala = (wp.0 & 0xFFFF) as f32 / 96.0;
                if con_app(|a| a.escala_de(v).is_some_and(|e| e != escala)) == Some(true) {
                    enviar(WM_MONITORES, 0);
                }
            }
            WM_APPBAR => enviar(WM_APPBAR, wp.0),
            _ => return DefWindowProcW(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

unsafe extern "system" fn proc_panel(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ACTIVATE if wp.0 & 0xFFFF == WA_INACTIVE as usize => enviar(WM_CERRAR_PANEL, 0),
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => enviar(WM_CERRAR_PANEL, 0),
            WM_MOUSEMOVE | WM_LBUTTONUP => {
                let (x, y) = ((lp.0 & 0xFFFF) as i16 as f32, (lp.0 >> 16 & 0xFFFF) as i16 as f32);
                con_app(|a| a.mouse_en_panel(x, y, msg == WM_LBUTTONUP));
            }
            _ => return DefWindowProcW(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// El panel rápido.
unsafe extern "system" fn proc_rapido(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let (x, y) = ((lp.0 & 0xFFFF) as i16 as f32, (lp.0 >> 16 & 0xFFFF) as i16 as f32);
        match msg {
            WM_ACTIVATE if wp.0 & 0xFFFF == WA_INACTIVE as usize => enviar(WM_CERRAR_RAPIDO, 0),
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => enviar(WM_CERRAR_RAPIDO, 0),
            WM_MOUSEMOVE => {
                con_app(|a| a.mouse_en_rapido(x, y, Mouse::Mover));
            }
            WM_LBUTTONDOWN => {
                SetCapture(v);
                con_app(|a| a.mouse_en_rapido(x, y, Mouse::Apretar));
            }
            WM_LBUTTONUP => {
                con_app(|a| a.mouse_en_rapido(x, y, Mouse::Soltar));
                let _ = ReleaseCapture();
            }
            // Si otra ventana se quedó con el mouse, el deslizador se suelta.
            WM_CAPTURECHANGED => {
                con_app(|a| a.mouse_en_rapido(-1.0, -1.0, Mouse::Salir));
            }
            WM_MOUSEWHEEL => {
                let vueltas = (wp.0 >> 16) as u16 as i16 as f32 / WHEEL_DELTA as f32;
                con_app(|a| a.mover_volumen(vueltas * 2.0));
            }
            _ => return DefWindowProcW(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

unsafe extern "system" fn proc_ajustes(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let (x, y) = ((lp.0 & 0xFFFF) as i16 as f32, (lp.0 >> 16 & 0xFFFF) as i16 as f32);
        match msg {
            WM_PAINT if con_app(|a| a.copiar_ajustes()).is_some() => {}
            WM_ERASEBKGND => return LRESULT(1),
            WM_MOUSEMOVE => {
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: v, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
                con_app(|a| a.mouse_en_ajustes(x, y, Mouse::Mover));
            }
            WM_MOUSELEAVE => {
                con_app(|a| a.mouse_en_ajustes(x, y, Mouse::Salir));
            }
            WM_LBUTTONDOWN => {
                SetCapture(v);
                con_app(|a| a.mouse_en_ajustes(x, y, Mouse::Apretar));
            }
            WM_LBUTTONUP => {
                let accion = con_app(|a| a.mouse_en_ajustes(x, y, Mouse::Soltar)).flatten();
                let _ = ReleaseCapture();
                if let Some(a) = accion {
                    hacer(a, v);
                }
            }
            WM_CAPTURECHANGED => {
                con_app(App::olvidar_agarre_en_ajustes);
            }
            // Al volver a esta ventana, Windows le da el teclado a ella y no al campo donde se escribía.
            WM_SETFOCUS => {
                con_app(|a| a.enfocar_ajustes());
            }
            WM_MOUSEWHEEL => {
                let vueltas = (wp.0 >> 16) as u16 as i16 as f32 / WHEEL_DELTA as f32;
                con_app(|a| a.rueda_en_ajustes(vueltas));
            }
            WM_SIZE => {
                con_app(|a| a.medir_ajustes((lp.0 & 0xFFFF) as i32, (lp.0 >> 16 & 0xFFFF) as i32));
            }
            WM_GETMINMAXINFO => {
                let escala = con_app(|a| a.escala_de_ajustes()).unwrap_or(1.0);
                let info = &mut *(lp.0 as *mut MINMAXINFO);
                let (w, h) = panel_ajustes::MINIMA;
                info.ptMinTrackSize = POINT { x: (w * escala) as i32, y: (h * escala) as i32 };
                // Maximizada cabe entre la barra y el dock. Lo que venía en negativo es el marco, que queda fuera de la pantalla.
                let cabe = |r: &RECT| r.right - r.left >= info.ptMinTrackSize.x && r.bottom - r.top >= info.ptMinTrackSize.y;
                if let Some(Some((pantalla, libre))) = con_app(|a| a.libre_para_ajustes(v)).filter(|l| l.as_ref().is_some_and(|(_, libre)| cabe(libre))) {
                    let (mx, my) = ((-info.ptMaxPosition.x).max(0), (-info.ptMaxPosition.y).max(0));
                    info.ptMaxPosition = POINT { x: libre.left - pantalla.left - mx, y: libre.top - pantalla.top - my };
                    info.ptMaxSize = POINT { x: libre.right - libre.left + 2 * mx, y: libre.bottom - libre.top + 2 * my };
                }
            }
            WM_CTLCOLOREDIT => return campo::colores(HDC(wp.0 as _)),
            WM_COMMAND if (wp.0 >> 16) as u32 == EN_CHANGE => {
                con_app(App::al_escribir);
            }
            WM_CAMPO_LISTO => {
                con_app(|a| a.campo_listo(wp.0 == 1));
            }
            WM_DPICHANGED => {
                let lugar = *(lp.0 as *const RECT);
                con_app(|a| a.escalar_ajustes((wp.0 & 0xFFFF) as f32 / 96.0, lugar));
            }
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => {
                con_app(App::retroceder);
            }
            WM_KEYDOWN if con_app(|a| a.tecla_en_ajustes(wp.0 as u16)) == Some(true) => {}
            WM_CLOSE => enviar(WM_CERRAR_AJUSTES, 0),
            _ => return DefWindowProcW(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// Un widget del escritorio.
unsafe extern "system" fn proc_widget(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_MOUSEMOVE => {
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: v, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
                con_app(|a| a.mouse_en_widget(v, Mouse::Mover));
            }
            WM_MOUSELEAVE => {
                con_app(|a| a.mouse_en_widget(v, Mouse::Salir));
            }
            WM_LBUTTONDOWN => {
                SetCapture(v);
                con_app(|a| a.mouse_en_widget(v, Mouse::Apretar));
            }
            WM_LBUTTONUP => {
                con_app(|a| a.mouse_en_widget(v, Mouse::Soltar));
                let _ = ReleaseCapture();
            }
            WM_CAPTURECHANGED => {
                con_app(|a| a.mesa.olvidar_agarre());
            }
            WM_SETCURSOR if con_app(|a| a.mesa.en_la_esquina()) == Some(true) => {
                if let Ok(flechas) = LoadCursorW(None, IDC_SIZENWSE) {
                    SetCursor(Some(flechas));
                }
                return LRESULT(1);
            }
            WM_MOUSEWHEEL => {
                let vueltas = (wp.0 >> 16) as u16 as i16 as f32 / WHEEL_DELTA as f32;
                con_app(|a| a.rueda_en_widget(v, vueltas));
            }
            WM_RBUTTONUP => menus::abrir(v),
            _ => return DefWindowProcW(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// Lo que se abre para escribir en una nota o agregar una tarea.
unsafe extern "system" fn proc_escribir(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ACTIVATE if wp.0 & 0xFFFF == WA_INACTIVE as usize => enviar(WM_CERRAR_ESCRIBIR, v.0 as usize),
            WM_CTLCOLOREDIT => return campo::colores(HDC(wp.0 as _)),
            WM_ERASEBKGND => {
                let mut r = RECT::default();
                let _ = GetClientRect(v, &mut r);
                campo::rellenar(HDC(wp.0 as _), &r);
                return LRESULT(1);
            }
            WM_CAMPO_LISTO if wp.0 == 1 => {
                con_app(App::otra_tarea);
            }
            WM_CAMPO_LISTO => {
                con_app(App::soltar_el_lapiz);
            }
            _ => return DefWindowProcW(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// El aviso de volumen: solo se dibuja.
unsafe extern "system" fn proc_volumen(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT if con_app(App::copiar_aviso_volumen) == Some(true) => LRESULT(0),
            WM_ERASEBKGND => LRESULT(1),
            _ => DefWindowProcW(v, msg, wp, lp),
        }
    }
}

/// El buscador de apps.
unsafe extern "system" fn proc_buscador(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let (x, y) = ((lp.0 & 0xFFFF) as i16 as f32, (lp.0 >> 16 & 0xFFFF) as i16 as f32);
        match msg {
            WM_ACTIVATE if wp.0 & 0xFFFF == WA_INACTIVE as usize => enviar(WM_CERRAR_BUSCADOR, 0),
            WM_MOUSEWHEEL => {
                let vueltas = (wp.0 >> 16) as u16 as i16 as f32 / WHEEL_DELTA as f32;
                con_app(|a| a.en_buscador(Busca::Rueda(vueltas)));
            }
            WM_PAINT if con_app(App::copiar_buscador) == Some(true) => {}
            // Soltar Alt sola pone a la ventana a esperar un menú que no tiene, y el teclado deja de llegar al campo.
            WM_SYSCOMMAND if wp.0 & 0xFFF0 == SC_KEYMENU as usize => {}
            WM_ERASEBKGND => return LRESULT(1),
            WM_CTLCOLOREDIT => return campo::colores(HDC(wp.0 as _)),
            WM_COMMAND if (wp.0 >> 16) as u32 == EN_CHANGE => {
                con_app(|a| a.en_buscador(Busca::Escribir));
            }
            WM_CAMPO_FLECHA => {
                con_app(|a| a.en_buscador(Busca::Mover(if wp.0 == 1 { 1 } else { -1 })));
            }
            WM_MOUSEMOVE => {
                con_app(|a| a.en_buscador(Busca::Pasar(x, y)));
            }
            WM_LBUTTONUP => {
                con_app(|a| a.en_buscador(Busca::Clic(x, y)));
            }
            WM_CAMPO_LISTO if wp.0 == 1 => {
                con_app(|a| a.en_buscador(Busca::Abrir));
            }
            WM_CAMPO_LISTO => enviar(WM_CERRAR_BUSCADOR, 0),
            _ => return DefWindowProcW(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// Lo que abre otras ventanas se hace aquí, sin tener la aplicación ocupada mientras tanto.
fn hacer(a: Accion, ventana: HWND) {
    let preguntar = |texto: &str, botones| unsafe { MessageBoxW(Some(ventana), &HSTRING::from(texto), w!("RUSTLEEN"), botones | MB_ICONQUESTION) };
    match a {
        Accion::IniciarConWindows => {
            if let Some(Err(e)) = con_app(App::alternar_inicio) {
                mostrar_error(&format!("{}\n\n{e}", tr("No se pudo cambiar el inicio con Windows.")));
            }
        }
        Accion::TraerDeSeelen => {
            con_app(App::traer_de_seelen);
        }
        Accion::CompararRam => enviar(WM_ABRIR_PANEL, 0),
        Accion::AgregarFondo => {
            if let Some(ruta) = elegir_archivo(ventana, Buscar::Fondo) {
                con_app(|a| a.agregar_fondo(&ruta));
            }
        }
        Accion::AbrirPagina(url) => apps::abrir(url, ""),
        Accion::CerrarApp => enviar(WM_CLOSE, 0),
        Accion::PausarMotor => wallpaper_engine::ordenar(&["pause"]),
        Accion::SeguirMotor => wallpaper_engine::ordenar(&["play"]),
        Accion::ElegirImagen | Accion::AgregarAcceso | Accion::AgregarCarpeta => {
            let que = match a {
                Accion::ElegirImagen => Buscar::Foto,
                Accion::AgregarAcceso => Buscar::Programa,
                _ => Buscar::Carpeta,
            };
            if let Some(ruta) = elegir_archivo(ventana, que) {
                con_app(|a| a.poner_en_la_pieza(&ruta));
            }
        }
        Accion::ImagenDeApp(quien) => {
            if let Some(ruta) = elegir_archivo(ventana, Buscar::Imagen) {
                con_app(|a| a.elegir_imagen(&quien, Some(&ruta)));
            }
        }
        Accion::ImagenDeAcceso(cual) => {
            if let Some(ruta) = elegir_archivo(ventana, Buscar::Imagen) {
                con_app(|a| a.elegir_imagen_de_acceso(cual, &ruta));
            }
        }
        Accion::GuardarEstilo => {
            let mut para_compartir = false;
            if con_app(|a| a.hay_algo_personal()) == Some(true) {
                let texto =
                    tr("¿Guardar también tus notas, tareas, fotos y accesos directos?\n\nElige Sí si es un respaldo para ti, y No si lo vas a compartir.");
                match preguntar(texto, MB_YESNOCANCEL) {
                    IDYES => {}
                    IDNO => para_compartir = true,
                    _ => return,
                }
            }
            if let (Some(ruta), Some(texto)) = (elegir_archivo(ventana, Buscar::GuardarEstilo), con_app(|a| a.estilo_en_texto(para_compartir)))
                && let Err(e) = std::fs::write(ruta, texto)
            {
                mostrar_error(&format!("{}\n\n{e}", tr("No se pudo guardar el archivo.")));
            }
        }
        Accion::CargarEstilo => {
            let Some(ruta) = elegir_archivo(ventana, Buscar::Estilo) else { return };
            match archivos::leer_hasta(&ruta, 4 << 20).map(|d| archivos::descifrar(&d)) {
                // Las que se guardaron cuando la app se llamaba Barra Nativa también sirven.
                Ok(t) if t.contains("RUSTLEEN") || t.contains("Barra Nativa") => {
                    let sitios = app::sitios(&t);
                    let (primeros, resto) = sitios.split_at(sitios.len().min(6));
                    let lista = primeros.join(", ");
                    let aviso = match resto.len() {
                        _ if sitios.is_empty() => String::new(),
                        0 => format!("\n\n{}", tr_con("Sus widgets se van a conectar a: {sitios}.", &[("sitios", &lista)])),
                        n => format!("\n\n{}", tr_con("Sus widgets se van a conectar a: {sitios} y {n} más.", &[("sitios", &lista), ("n", &n)])),
                    };
                    if preguntar(&format!("{}{aviso}", tr("¿Reemplazar tu configuración y tus widgets por los de este archivo?")), MB_YESNO) != IDYES {
                        return;
                    }
                    // Un acceso puede abrir cualquier programa: solo se aceptan los propios.
                    let texto = tr(
                        "El archivo trae accesos a programas, fotos, archivos o aparatos de tu red.\n\n¿Lo guardaste tú? Si es de otra persona elige No, y se cargará sin ellos.",
                    );
                    let es_mio = !app::trae_rutas(&t) || preguntar(texto, MB_YESNO | MB_DEFBUTTON2) == IDYES;
                    con_app(|a| a.cargar_estilo(&t, es_mio));
                }
                _ => mostrar_error(tr("Ese archivo no es una configuración de RUSTLEEN.")),
            }
        }
        Accion::Restablecer => {
            if preguntar(tr("¿Volver los colores, la barra y el dock a como venían?\n\nTus apps del dock y tus widgets no se tocan."), MB_YESNO) == IDYES {
                con_app(App::restablecer);
            }
        }
    }
}
