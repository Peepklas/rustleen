// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Los escritorios virtuales de Windows: cuántos hay, en cuál se está, y pasar a otro.
//!
//! Windows no tiene una función pública para esto. Lo que sí deja a la vista es su lista en el registro, y para
//! cambiar se aprietan las mismas teclas que usaría la persona: Ctrl+Win+flecha.

use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RegGetValueW};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_LCONTROL, VK_LEFT, VK_LWIN, VK_RIGHT,
};
use windows::core::HSTRING;

/// Más que esto no cabe en la barra, y nadie los usa.
const TOPE: usize = 12;
const CLAVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";

/// En cuál se está, contando desde cero, y cuántos hay.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Escritorios {
    pub actual: usize,
    pub total: usize,
}

impl Default for Escritorios {
    fn default() -> Self {
        Self { actual: 0, total: 1 }
    }
}

/// Lo que dice Windows ahora. Quien nunca creó un segundo escritorio no tiene lista: tiene uno.
pub fn leer() -> Escritorios {
    let lista = binario(CLAVE, "VirtualDesktopIDs");
    // Windows 11 anota el actual junto a la lista; Windows 10, en la sesión de cada persona.
    let actual = binario(CLAVE, "CurrentVirtualDesktop").or_else(|| {
        let mut sesion = 0;
        unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut sesion) }.ok()?;
        binario(&format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\SessionInfo\{sesion}\VirtualDesktops"), "CurrentVirtualDesktop")
    });
    posicion(lista.as_deref().unwrap_or_default(), actual.as_deref().unwrap_or_default())
}

fn binario(clave: &str, valor: &str) -> Option<Vec<u8>> {
    let (clave, valor) = (HSTRING::from(clave), HSTRING::from(valor));
    let mut datos = vec![0u8; 16 * 64];
    let mut largo = datos.len() as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, &clave, &valor, RRF_RT_REG_BINARY, None, Some(datos.as_mut_ptr().cast()), Some(&mut largo)) }.ok().ok()?;
    datos.truncate(largo as usize);
    Some(datos)
}

/// La lista trae un identificador de 16 bytes por escritorio, en el orden en que se ven.
fn posicion(lista: &[u8], actual: &[u8]) -> Escritorios {
    let total = (lista.len() / 16).clamp(1, TOPE);
    let actual = if actual.len() == 16 { lista.chunks_exact(16).take(total).position(|id| id == actual).unwrap_or(0) } else { 0 };
    Escritorios { actual, total }
}

/// Cuántos pasos dar, y hacia dónde, para ir de uno a otro. Con `vueltas`, del último se pasa al primero.
pub fn pasos(e: Escritorios, hacia: isize, da_la_vuelta: bool) -> isize {
    let (actual, total) = (e.actual as isize, e.total as isize);
    let destino = if da_la_vuelta { (actual + hacia).rem_euclid(total) } else { (actual + hacia).clamp(0, total - 1) };
    destino - actual
}

/// Pasa al escritorio que está a `pasos` de distancia: los positivos van a la derecha.
pub fn mover(pasos: isize) {
    if pasos == 0 {
        return;
    }
    let flecha = if pasos > 0 { VK_RIGHT } else { VK_LEFT };
    let tecla = |k: VIRTUAL_KEY, suelta: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: if suelta { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } },
    };
    let mut orden = vec![tecla(VK_LCONTROL, false), tecla(VK_LWIN, false)];
    for _ in 0..pasos.unsigned_abs().min(TOPE) {
        orden.extend([tecla(flecha, false), tecla(flecha, true)]);
    }
    orden.extend([tecla(VK_LWIN, true), tecla(VK_LCONTROL, true)]);
    unsafe { SendInput(&orden, size_of::<INPUT>() as i32) };
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn id(n: u8) -> [u8; 16] {
        [n; 16]
    }

    #[test]
    fn encuentra_el_actual_en_la_lista() {
        let lista: Vec<u8> = [id(7), id(3), id(9)].concat();
        assert_eq!(posicion(&lista, &id(3)), Escritorios { actual: 1, total: 3 });
        assert_eq!(posicion(&lista, &id(9)), Escritorios { actual: 2, total: 3 });
        // Sin lista, o con datos que no calzan, hay un solo escritorio y se está en él.
        assert_eq!(posicion(&[], &[]), Escritorios::default());
        assert_eq!(posicion(&lista, &id(1)), Escritorios { actual: 0, total: 3 });
        assert_eq!(posicion(&lista, &[3; 5]), Escritorios { actual: 0, total: 3 });
        assert_eq!(posicion(&lista[..20], &id(7)), Escritorios { actual: 0, total: 1 });
        // Una lista enorme no desborda la barra.
        let muchos: Vec<u8> = (0..40).flat_map(id).collect();
        assert_eq!(posicion(&muchos, &id(30)), Escritorios { actual: 0, total: TOPE });
    }

    #[test]
    fn da_la_vuelta_solo_si_se_le_pide() {
        let e = |actual| Escritorios { actual, total: 3 };
        assert_eq!([pasos(e(0), 1, true), pasos(e(2), 1, true), pasos(e(0), -1, true)], [1, -2, 2]);
        assert_eq!([pasos(e(2), 1, false), pasos(e(0), -1, false), pasos(e(1), -1, false)], [0, 0, -1]);
        assert_eq!(pasos(Escritorios::default(), 1, true), 0);
    }
}
