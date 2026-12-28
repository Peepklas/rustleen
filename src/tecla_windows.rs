// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! La tecla Windows abre el menú Inicio de esta app en vez del de Windows.
//!
//! Windows no deja cambiar qué hace esa tecla, así que hay que mirar el teclado: cuando se suelta sin haber
//! apretado otra junto con ella, se abre el menú propio. De cada tecla solo se mira si es la de Windows o
//! no. Nada de lo que se escribe se guarda ni sale de aquí.
//!
//! Va en un hilo aparte: Windows espera la respuesta de este aviso antes de entregar cada tecla, y así el
//! teclado no depende de lo ocupada que esté la app dibujando.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_LWIN, VK_RWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::{WM_BUSCADOR, enviar};

/// El hilo que mira el teclado. Cero si no hay ninguno.
static HILO: AtomicU32 = AtomicU32::new(0);
static APRETADA: AtomicBool = AtomicBool::new(false);
/// No se apretó ninguna otra tecla mientras estaba abajo.
static SOLA: AtomicBool = AtomicBool::new(false);

/// Una tecla que no hace nada. Al mandarla con la de Windows apretada, Windows cree que fue una
/// combinación y no abre su menú.
const SIN_EFECTO: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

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
        APRETADA.store(false, Ordering::Relaxed);
        // El aviso llega mientras este hilo espera mensajes. Sale cuando le piden terminar.
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {}
        let _ = UnhookWindowsHookEx(aviso);
    }
}

unsafe extern "system" fn al_teclear(codigo: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if codigo == HC_ACTION as i32 {
        let tecla = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        // Las que manda un programa, esta app incluida, no cuentan.
        if tecla.flags.0 & LLKHF_INJECTED.0 == 0 {
            let de_windows = tecla.vkCode == VK_LWIN.0 as u32 || tecla.vkCode == VK_RWIN.0 as u32;
            match wp.0 as u32 {
                WM_KEYDOWN | WM_SYSKEYDOWN if de_windows => {
                    // Mantenerla apretada repite el aviso: solo cuenta la primera vez.
                    if !APRETADA.swap(true, Ordering::Relaxed) {
                        SOLA.store(true, Ordering::Relaxed);
                        // Desde ya Windows la toma por una combinación: al soltarla no abre su menú, y las
                        // combinaciones de verdad, como Windows + E, siguen funcionando igual.
                        tocar(SIN_EFECTO);
                    }
                }
                WM_KEYDOWN | WM_SYSKEYDOWN => SOLA.store(false, Ordering::Relaxed),
                WM_KEYUP | WM_SYSKEYUP if de_windows => {
                    let sola = APRETADA.swap(false, Ordering::Relaxed) && SOLA.swap(false, Ordering::Relaxed);
                    sola.then(|| enviar(WM_BUSCADOR, 1));
                }
                _ => {}
            }
        }
    }
    unsafe { CallNextHookEx(None, codigo, wp, lp) }
}

/// Aprieta y suelta una tecla.
fn tocar(cual: VIRTUAL_KEY) {
    let tecla = |suelta: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: cual, dwFlags: if suelta { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } },
    };
    unsafe { SendInput(&[tecla(false), tecla(true)], size_of::<INPUT>() as i32) };
}
