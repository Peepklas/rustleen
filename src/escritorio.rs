// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pone una ventana detrás de los íconos del escritorio.
//!
//! Windows no tiene una función oficial para esto. El método es el que usan los programas de
//! fondos animados: el Explorador, al recibir cierto mensaje, separa los íconos de la foto, y en
//! ese espacio cabe otra ventana. Desde Windows 11 24H2 la separación es distinta, y se
//! siguen las instrucciones que dio Microsoft para ella.

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::MapWindowPoints;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, Error, Result, w};

pub struct Lugar {
    padre: HWND,
    /// La capa de los íconos, si es que quedan en la misma ventana que el fondo (24H2 en adelante).
    iconos: Option<HWND>,
}

pub fn buscar() -> Result<Lugar> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), None)?;
        // El mensaje que hace la separación. Si ya estaba hecha, no pasa nada.
        let mut r = 0usize;
        SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(1), SMTO_NORMAL, 1000, Some(&mut r));

        // Windows 11 24H2 y posteriores: todo vive dentro de Progman, en capas.
        let nuevo = GetWindowLongPtrW(progman, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP.0 != 0;
        if nuevo {
            let iconos = FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None)?;
            return Ok(Lugar { padre: progman, iconos: Some(iconos) });
        }
        // Antes: una ventana WorkerW que va justo después de la que tiene los íconos.
        let mut capa = HWND::default();
        let _ = EnumWindows(Some(con_iconos), LPARAM(&raw mut capa as isize));
        if capa.is_invalid() {
            return Err(Error::from_thread());
        }
        Ok(Lugar { padre: capa, iconos: None })
    }
}

unsafe extern "system" fn con_iconos(v: HWND, salida: LPARAM) -> BOOL {
    unsafe {
        if FindWindowExW(Some(v), None, w!("SHELLDLL_DefView"), None).is_ok()
            && let Ok(capa) = FindWindowExW(None, Some(v), w!("WorkerW"), None)
        {
            *(salida.0 as *mut HWND) = capa;
            return false.into();
        }
    }
    true.into()
}

impl Lugar {
    /// Mete la ventana detrás de los íconos, cubriendo un monitor.
    pub fn poner(&self, v: HWND, monitor: RECT) -> Result<()> {
        unsafe {
            SetWindowLongPtrW(v, GWL_STYLE, (WS_CHILD | WS_CLIPSIBLINGS).0 as isize);
            SetParent(v, Some(self.padre))?;
            // En las versiones nuevas la ventana debe ser «por capas» (así lo pide Microsoft). Tiene que hacerse cuando ya
            // está adentro: si venía así desde antes, Windows no la muestra.
            if self.iconos.is_some() {
                SetWindowLongPtrW(v, GWL_EXSTYLE, GetWindowLongPtrW(v, GWL_EXSTYLE) | WS_EX_LAYERED.0 as isize);
                SetLayeredWindowAttributes(v, COLORREF(0), 255, LWA_ALPHA)?;
            }
            let mut esquina = [POINT { x: monitor.left, y: monitor.top }];
            MapWindowPoints(None, Some(self.padre), &mut esquina);
            let (w, h) = (monitor.right - monitor.left, monitor.bottom - monitor.top);
            let sin_foco = SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED;
            SetWindowPos(v, Some(self.iconos.unwrap_or(HWND_TOP)), esquina[0].x, esquina[0].y, w, h, sin_foco)
        }
    }
}

/// Pide que Windows vuelva a dibujar su foto, al sacar el fondo en las versiones antiguas.
pub fn redibujar() {
    unsafe {
        let nuevo = FindWindowW(w!("Progman"), None).is_ok_and(|p| GetWindowLongPtrW(p, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP.0 != 0);
        if !nuevo {
            let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, None, SPIF_UPDATEINIFILE);
        }
    }
}
