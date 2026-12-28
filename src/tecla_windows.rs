// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Las teclas que esta app atiende en vez de Windows: la tecla Windows, que abre el menú Inicio propio, y las
//! de volumen, para mostrar el aviso propio.
//!
//! Windows no deja cambiar qué hace esa tecla, así que hay que mirar el teclado. La tecla Windows se retiene:
//! Windows no llega a verla. Si se suelta sin haber apretado otra, se abre el menú propio. Si se aprieta
//! otra junto con ella, recién ahí se le entregan las dos a Windows, en orden, y la combinación funciona
//! como siempre.
//!
//! El aviso de volumen de Windows sale solo cuando él atiende esas teclas, y no hay forma de apagarlo. Por
//! eso también se retienen, y el volumen lo cambia la app.
//!
//! De cada tecla solo se mira si es una de esas: nada de lo que se escribe se guarda ni sale de aquí.
//!
//! Va en un hilo aparte: Windows espera la respuesta de este aviso antes de entregar cada tecla, y así el
//! teclado no depende de lo ocupada que esté la app dibujando.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY,
    VK_CONTROL, VK_L, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::{WM_BUSCADOR, WM_TECLA_VOLUMEN, enviar};

/// El hilo que mira el teclado, si hay uno.
static HILO: Mutex<Option<u32>> = Mutex::new(None);
static LA_DE_WINDOWS: AtomicBool = AtomicBool::new(false);
static LAS_DE_VOLUMEN: AtomicBool = AtomicBool::new(false);
/// En qué va la tecla Windows.
static ESTADO: AtomicU8 = AtomicU8::new(SUELTA);
/// Cuál de las dos teclas Windows es la que está apretada.
static CUAL: AtomicU16 = AtomicU16::new(0);

const SUELTA: u8 = 0;
/// Retenida, y hasta ahora sin otra tecla: si se suelta así, abre el menú.
const SOLA: u8 = 1;
/// Ya se le entregó a Windows junto con otra tecla. Al soltarla hay que avisarle.
const ENTREGADA: u8 = 2;
/// Retenida y ya usada para algo, como bloquear: al soltarla no pasa nada.
const GASTADA: u8 = 3;
/// Windows la vio tal cual, porque venía con Ctrl, Alt o Mayúsculas ya apretadas.
const A_LA_VISTA: u8 = 4;

/// Qué teclas atiende la app desde ahora. Sin ninguna, el teclado no se mira.
pub fn poner(la_de_windows: bool, las_de_volumen: bool) {
    if cfg!(feature = "demo") {
        return;
    }
    LA_DE_WINDOWS.store(la_de_windows, Ordering::Relaxed);
    LAS_DE_VOLUMEN.store(las_de_volumen, Ordering::Relaxed);
    let Ok(mut hilo) = HILO.lock() else { return };
    if la_de_windows || las_de_volumen {
        if hilo.is_none() {
            // Se espera a que el hilo diga quién es: así nunca quedan dos mirando a la vez.
            let (decir, oir) = std::sync::mpsc::channel();
            std::thread::spawn(move || mirar(&decir));
            *hilo = oir.recv().ok();
        }
    } else if let Some(h) = hilo.take() {
        let _ = unsafe { PostThreadMessageW(h, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

fn mirar(decir: &std::sync::mpsc::Sender<u32>) {
    unsafe {
        // Con esto el hilo ya puede recibir mensajes, como el de terminar.
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
        ESTADO.store(SUELTA, Ordering::Relaxed);
        let Ok(aviso) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(al_teclear), None, 0) else { return };
        let _ = decir.send(GetCurrentThreadId());
        // El aviso llega mientras este hilo espera mensajes. Sale cuando le piden terminar.
        while GetMessageW(&mut m, None, 0, 0).as_bool() {}
        let _ = UnhookWindowsHookEx(aviso);
        // Si Windows la tenía por apretada, se le avisa que se soltó: si no, quedaría pegada.
        if ESTADO.swap(SUELTA, Ordering::Relaxed) == ENTREGADA {
            mandar(&[tecla(VIRTUAL_KEY(CUAL.load(Ordering::Relaxed)), 0, false, true)]);
        }
    }
}

/// Devolver 1 es quedarse con la tecla: Windows y las demás apps no la ven.
unsafe extern "system" fn al_teclear(codigo: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let seguir = || unsafe { CallNextHookEx(None, codigo, wp, lp) };
    if codigo != HC_ACTION as i32 {
        return seguir();
    }
    let t = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
    // Las de volumen se atienden vengan de donde vengan: muchos teclados las mandan a través de su programa.
    if LAS_DE_VOLUMEN.load(Ordering::Relaxed)
        && let Some(que) = [VK_VOLUME_MUTE, VK_VOLUME_DOWN, VK_VOLUME_UP].iter().position(|k| k.0 as u32 == t.vkCode)
    {
        if matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
            enviar(WM_TECLA_VOLUMEN, que);
        }
        return LRESULT(1);
    }
    // Las que manda un programa, esta app incluida, pasan sin mirarse.
    if t.flags.0 & LLKHF_INJECTED.0 != 0 {
        return seguir();
    }
    let de_windows = t.vkCode == VK_LWIN.0 as u32 || t.vkCode == VK_RWIN.0 as u32;
    let baja = matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
    let sube = matches!(wp.0 as u32, WM_KEYUP | WM_SYSKEYUP);
    let estado = ESTADO.load(Ordering::Relaxed);
    let windows = VIRTUAL_KEY(CUAL.load(Ordering::Relaxed));
    match (estado, de_windows) {
        // Si se apagó la opción con la tecla abajo, igual se termina lo que se empezó.
        (SUELTA, true) if baja && LA_DE_WINDOWS.load(Ordering::Relaxed) => {
            CUAL.store(t.vkCode as u16, Ordering::Relaxed);
            let apretada = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
            if apretada(VK_CONTROL) || apretada(VK_MENU) || apretada(VK_SHIFT) {
                ESTADO.store(A_LA_VISTA, Ordering::Relaxed);
                return seguir();
            }
            ESTADO.store(SOLA, Ordering::Relaxed);
            LRESULT(1)
        }
        // Mantenerla apretada repite el aviso.
        (SOLA | GASTADA, true) if baja => LRESULT(1),
        (SOLA, true) if sube => {
            ESTADO.store(SUELTA, Ordering::Relaxed);
            enviar(WM_BUSCADOR, 1);
            LRESULT(1)
        }
        (GASTADA, true) if sube => {
            ESTADO.store(SUELTA, Ordering::Relaxed);
            LRESULT(1)
        }
        (ENTREGADA, true) if sube => {
            ESTADO.store(SUELTA, Ordering::Relaxed);
            mandar(&[tecla(windows, 0, false, true)]);
            LRESULT(1)
        }
        (A_LA_VISTA, true) if sube => {
            ESTADO.store(SUELTA, Ordering::Relaxed);
            seguir()
        }
        // Otra tecla con la de Windows retenida: es una combinación.
        (SOLA, false) if baja => {
            if t.vkCode == VK_L.0 as u32 {
                // Bloquear es la única que Windows no acepta de un programa: se pide directamente.
                ESTADO.store(GASTADA, Ordering::Relaxed);
                let _ = unsafe { LockWorkStation() };
                return LRESULT(1);
            }
            ESTADO.store(ENTREGADA, Ordering::Relaxed);
            let extendida = t.flags.0 & LLKHF_EXTENDED.0 != 0;
            mandar(&[tecla(windows, 0, false, false), tecla(VIRTUAL_KEY(t.vkCode as u16), t.scanCode as u16, extendida, false)]);
            LRESULT(1)
        }
        _ => seguir(),
    }
}

fn tecla(cual: VIRTUAL_KEY, codigo: u16, extendida: bool, suelta: bool) -> INPUT {
    let mut como = if suelta { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
    if extendida {
        como |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: cual, wScan: codigo, dwFlags: como, ..Default::default() } } }
}

fn mandar(teclas: &[INPUT]) {
    unsafe { SendInput(teclas, size_of::<INPUT>() as i32) };
}
