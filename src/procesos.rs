// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! De qué programa es una ventana y cómo se llama.

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
#[cfg(not(feature = "demo"))]
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::core::{HSTRING, PWSTR};

/// La ruta del .exe de un proceso y, si es una app de la Tienda, su identificador.
pub fn datos(pid: u32) -> Option<(String, Option<String>)> {
    unsafe {
        let proceso = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut ruta = [0u16; 1024];
        let mut largo = ruta.len() as u32;
        let leida = QueryFullProcessImageNameW(proceso, PROCESS_NAME_WIN32, PWSTR(ruta.as_mut_ptr()), &mut largo);
        let id = de_tienda(proceso);
        let _ = CloseHandle(proceso);
        leida.ok()?;
        Some((String::from_utf16_lossy(&ruta[..largo as usize]), id))
    }
}

#[cfg(not(feature = "demo"))]
fn de_tienda(proceso: HANDLE) -> Option<String> {
    let mut id = [0u16; 256];
    let mut largo = id.len() as u32;
    let leido = unsafe { GetApplicationUserModelId(proceso, &mut largo, Some(PWSTR(id.as_mut_ptr()))) };
    leido.is_ok().then(|| String::from_utf16_lossy(&id[..(largo as usize).saturating_sub(1)]))
}

/// Wine, donde se hacen las pruebas, no trae esa función.
#[cfg(feature = "demo")]
fn de_tienda(_: HANDLE) -> Option<String> {
    None
}

/// El nombre que el programa declara ("Google Chrome"), o el del archivo si no trae uno.
pub fn nombre(ruta: &str) -> String {
    declarado(ruta).unwrap_or_else(|| {
        let archivo = ruta.rsplit(['\\', '/']).next().unwrap_or(ruta);
        archivo.strip_suffix(".exe").unwrap_or(archivo).to_string()
    })
}

fn declarado(ruta: &str) -> Option<String> {
    let archivo = HSTRING::from(ruta);
    unsafe {
        let largo = GetFileVersionInfoSizeW(&archivo, None);
        if largo == 0 {
            return None;
        }
        let mut datos = vec![0u8; largo as usize];
        GetFileVersionInfoW(&archivo, None, largo, datos.as_mut_ptr().cast()).ok()?;
        // Los números que hay en ese lugar. Un programa puede anotar mal el largo, así que nunca se lee más allá de los datos.
        let buscar = |que: &str| -> Option<Vec<u16>> {
            let (mut p, mut n) = (std::ptr::null_mut(), 0u32);
            let hay = VerQueryValueW(datos.as_ptr().cast(), &HSTRING::from(que), &mut p, &mut n);
            let desde = (p as usize).checked_sub(datos.as_ptr() as usize).filter(|_| hay.as_bool())?;
            Some(datos.get(desde..)?.chunks_exact(2).take(n as usize).map(|b| u16::from_le_bytes([b[0], b[1]])).collect())
        };
        // Primero dice en qué idioma están los textos, y con eso se pide el nombre.
        let [lengua, pagina, ..] = buscar("\\VarFileInfo\\Translation")?[..] else { return None };
        let letras = buscar(&format!("\\StringFileInfo\\{lengua:04x}{pagina:04x}\\FileDescription"))?;
        let nombre = String::from_utf16_lossy(letras.split(|l| *l == 0).next()?).trim().to_string();
        (!nombre.is_empty()).then_some(nombre)
    }
}
