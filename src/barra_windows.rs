// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Esconde la barra de tareas de Windows mientras esta app muestra la suya, y la devuelve al salir.
//!
//! Windows no ofrece un ajuste para quitarla. Lo que se hace es dejarla en "ocultar automáticamente",
//! para que suelte su franja de la pantalla, y además esconder su ventana, para que no asome con el mouse.
//! Lo que había antes queda anotado en el registro: si la app se cae, la próxima vez lo devuelve igual.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
use windows::Win32::UI::Shell::{ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW, IsWindowVisible, SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow};
use windows::core::{PCWSTR, w};

const CLAVE: PCWSTR = w!("Software\\RUSTLEEN");
const VALOR: PCWSTR = w!("BarraDeWindows");
/// Lo anotado: la barra no se ocultaba sola, o ya lo hacía.
const SIEMPRE_A_LA_VISTA: u32 = 1;
const YA_SE_OCULTABA: u32 = 2;

static ESCONDIDA: AtomicBool = AtomicBool::new(false);

/// Deja la barra de Windows escondida o como estaba, según el ajuste.
pub fn poner(esconder: bool) {
    if cfg!(feature = "demo") {
        return;
    }
    if esconder { self::esconder() } else { devolver() }
}

/// Windows la vuelve a mostrar a veces, como al reiniciar el Explorador. Se llama cada tanto.
pub fn repasar() {
    if ESCONDIDA.load(Ordering::Relaxed) {
        esconder();
    }
}

fn esconder() {
    let Some(principal) = ventanas().first().copied() else { return };
    if anotado().is_none() {
        let se_ocultaba = estado(principal) & ABS_AUTOHIDE != 0;
        anotar(if se_ocultaba { YA_SE_OCULTABA } else { SIEMPRE_A_LA_VISTA });
    }
    if estado(principal) & ABS_AUTOHIDE == 0 {
        poner_estado(principal, ABS_AUTOHIDE);
    }
    for v in ventanas() {
        if unsafe { IsWindowVisible(v) }.as_bool() {
            let _ = unsafe { ShowWindow(v, SW_HIDE) };
        }
    }
    ESCONDIDA.store(true, Ordering::Relaxed);
}

/// La deja como estaba antes de esconderla. Si no se había tocado, no hace nada.
pub fn devolver() {
    ESCONDIDA.store(false, Ordering::Relaxed);
    let Some(antes) = anotado() else { return };
    let todas = ventanas();
    for v in &todas {
        let _ = unsafe { ShowWindow(*v, SW_SHOWNOACTIVATE) };
    }
    if let Some(principal) = todas.first() {
        poner_estado(*principal, if antes == YA_SE_OCULTABA { ABS_AUTOHIDE } else { 0 });
    }
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, CLAVE, VALOR);
    }
}

/// La barra de la pantalla principal primero, y después las de las otras pantallas.
fn ventanas() -> Vec<HWND> {
    let mut todas = Vec::new();
    unsafe {
        if let Ok(v) = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) {
            todas.push(v);
        }
        let mut anterior = None;
        while let Ok(v) = FindWindowExW(None, anterior, w!("Shell_SecondaryTrayWnd"), PCWSTR::null()) {
            if v.is_invalid() || todas.len() > 16 {
                break;
            }
            todas.push(v);
            anterior = Some(v);
        }
    }
    todas
}

fn estado(barra: HWND) -> u32 {
    let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: barra, ..Default::default() };
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut d) as u32 }
}

fn poner_estado(barra: HWND, estado: u32) {
    let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: barra, lParam: LPARAM(estado as isize), ..Default::default() };
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut d) };
}

fn anotado() -> Option<u32> {
    let (mut dato, mut bytes) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, CLAVE, VALOR, RRF_RT_REG_DWORD, None, Some((&raw mut dato).cast()), Some(&mut bytes)) }.ok().ok()?;
    Some(dato)
}

fn anotar(dato: u32) {
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, CLAVE, VALOR, REG_DWORD.0, Some((&raw const dato).cast()), 4);
    }
}
