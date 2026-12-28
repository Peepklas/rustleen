// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! La tecla Windows abre el menú Inicio de esta app en vez del de Windows.
//!
//! Windows no deja cambiar qué hace esa tecla, así que hay que mirar el teclado. La tecla Windows se retiene:
//! Windows no llega a verla. Si se suelta sin haber apretado otra, se abre el menú propio. Si se aprieta
//! otra junto con ella, recién ahí se le entregan las dos a Windows, en orden, y la combinación funciona
//! como siempre. De cada tecla solo se mira si es la de Windows o no: nada de lo que se escribe se guarda
//! ni sale de aquí.
//!
//! Va en un hilo aparte: Windows espera la respuesta de este aviso antes de entregar cada tecla, y así el
//! teclado no depende de lo ocupada que esté la app dibujando.

use std::sync::atomic::{AtomicU8, AtomicU16, AtomicU32, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY,
    VK_CONTROL, VK_L, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, MSG, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::{WM_BUSCADOR, enviar};

/// El hilo que mira el teclado. Cero si no hay ninguno.
static HILO: AtomicU32 = AtomicU32::new(0);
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

/// Empieza a mirar la tecla Windows, o deja de hacerlo.
pub fn poner(activa: bool) {
    if cfg!(feature = "demo") {
        return;
    }
    let hilo = HILO.load(Ordering::Relaxed);
    if activa && hilo == 0 {
        std::thread::spawn(mirar);
    } else if !activa && hilo != 0 {
        HILO.store(0, Ordering::Relaxed);
        let _ = unsafe { PostThreadMessageW(hilo, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

fn mirar() {
    unsafe {
        let Ok(aviso) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(al_teclear), None, 0) else { return };
        HILO.store(GetCurrentThreadId(), Ordering::Relaxed);
        ESTADO.store(SUELTA, Ordering::Relaxed);
        // El aviso llega mientras este hilo espera mensajes. Sale cuando le piden terminar.
        let mut m = MSG::default();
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
        (SUELTA, true) if baja => {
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
