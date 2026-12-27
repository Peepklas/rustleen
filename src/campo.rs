// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Un campo para escribir. Es el de Windows, con nuestros colores: así funcionan los acentos, el
//! portapapeles, deshacer y el panel de emojis.

use std::cell::Cell;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{EM_GETSEL, EM_REPLACESEL, EM_SETMARGINS, EM_SETSEL};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, SetFocus, VK_BACK, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_MENU, VK_RETURN, VK_TAB, VK_UP,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Result, w};

/// Lo recibe la ventana del campo cuando se terminó de escribir. `wparam`: 1 con Intro, 0 con Escape.
pub const WM_CAMPO_LISTO: u32 = WM_APP + 40;
/// En un campo de una línea se apretó la flecha de arriba (0) o la de abajo (1).
pub const WM_CAMPO_FLECHA: u32 = WM_APP + 41;

thread_local! {
    /// Texto, fondo y pincel del campo que está abierto. Solo hay uno a la vez.
    static COLORES: Cell<(COLORREF, COLORREF, HBRUSH)> = const { Cell::new((COLORREF(0), COLORREF(0), HBRUSH(std::ptr::null_mut()))) };
}

pub struct Campo {
    ventana: HWND,
    letra: HFONT,
    pincel: HBRUSH,
}

/// Cómo se ve un campo.
pub struct Forma<'a> {
    pub texto: crate::lienzo::Color,
    pub fondo: crate::lienzo::Color,
    pub letra: &'a str,
    /// Alto de la letra, en puntos de la pantalla.
    pub tam: f32,
    pub fuerte: bool,
    pub varias_lineas: bool,
}

fn rgb(c: crate::lienzo::Color) -> COLORREF {
    COLORREF((c.b as u32) << 16 | (c.g as u32) << 8 | c.r as u32)
}

impl Campo {
    pub fn nuevo(padre: HWND, lugar: RECT, texto: &str, f: &Forma) -> Result<Self> {
        unsafe {
            let base = WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32);
            let varias = WS_CHILD | WS_VISIBLE | WINDOW_STYLE((ES_MULTILINE | ES_WANTRETURN | ES_AUTOVSCROLL) as u32);
            let ventana = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("EDIT"),
                PCWSTR::null(),
                if f.varias_lineas { varias } else { base },
                lugar.left,
                lugar.top,
                lugar.right - lugar.left,
                lugar.bottom - lugar.top,
                Some(padre),
                None,
                Some(GetModuleHandleW(None)?.into()),
                None,
            )?;
            let nombre = if f.letra.is_empty() { "Segoe UI" } else { f.letra };
            let letra = CreateFontW(
                -f.tam.round() as i32,
                0,
                0,
                0,
                if f.fuerte { FW_SEMIBOLD.0 } else { FW_NORMAL.0 } as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                &HSTRING::from(nombre),
            );
            let pincel = CreateSolidBrush(rgb(f.fondo));
            COLORES.set((rgb(f.texto), rgb(f.fondo), pincel));
            let _ = SetWindowSubclass(ventana, Some(teclas), 1, f.varias_lineas as usize);
            SendMessageW(ventana, WM_SETFONT, Some(WPARAM(letra.0 as usize)), Some(LPARAM(0)));
            // Sin márgenes propios, las letras quedan justo donde estaban dibujadas.
            SendMessageW(ventana, EM_SETMARGINS, Some(WPARAM((EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize)), Some(LPARAM(0)));
            let _ = SetWindowTextW(ventana, &HSTRING::from(texto.replace("\r\n", "\n").replace('\n', "\r\n")));
            // El cursor parte al final de lo escrito.
            SendMessageW(ventana, EM_SETSEL, Some(WPARAM(usize::MAX >> 33)), Some(LPARAM(i32::MAX as isize)));
            let _ = SetFocus(Some(ventana));
            Ok(Self { ventana, letra, pincel })
        }
    }

    pub fn texto(&self) -> String {
        unsafe {
            let mut letras = vec![0u16; GetWindowTextLengthW(self.ventana).max(0) as usize + 1];
            let n = GetWindowTextW(self.ventana, &mut letras).max(0) as usize;
            String::from_utf16_lossy(&letras[..n]).replace("\r\n", "\n")
        }
    }

    pub fn seleccionar_todo(&self) {
        unsafe { SendMessageW(self.ventana, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1))) };
    }

    /// Escribe donde está el cursor.
    pub fn agregar(&self, texto: &str) {
        unsafe {
            let letras = HSTRING::from(texto);
            SendMessageW(self.ventana, EM_REPLACESEL, Some(WPARAM(1)), Some(LPARAM(letras.as_ptr() as isize)));
            let _ = SetFocus(Some(self.ventana));
        }
    }

    pub fn enfocar(&self) {
        let _ = unsafe { SetFocus(Some(self.ventana)) };
    }

    pub fn vaciar(&self) {
        let _ = unsafe { SetWindowTextW(self.ventana, w!("")) };
    }

    pub fn mover(&self, r: RECT) {
        let _ = unsafe { MoveWindow(self.ventana, r.left, r.top, r.right - r.left, r.bottom - r.top, true) };
    }
}

impl Drop for Campo {
    fn drop(&mut self) {
        unsafe {
            // El teclado vuelve a la ventana que lo tenía adentro.
            if GetFocus() == self.ventana
                && let Ok(padre) = GetParent(self.ventana)
            {
                let _ = SetFocus(Some(padre));
            }
            let _ = DestroyWindow(self.ventana);
            let _ = DeleteObject(self.letra.into());
            let _ = DeleteObject(self.pincel.into());
        }
    }
}

/// Responde `WM_CTLCOLOREDIT`: Windows pregunta con qué colores pintar.
pub fn colores(dc: HDC) -> LRESULT {
    let (texto, fondo, pincel) = COLORES.get();
    unsafe {
        SetTextColor(dc, texto);
        SetBkColor(dc, fondo);
    }
    LRESULT(pincel.0 as isize)
}

/// Pinta lo que rodea al campo con su mismo fondo.
pub fn rellenar(dc: HDC, r: &RECT) {
    unsafe { FillRect(dc, r, COLORES.get().2) };
}

unsafe extern "system" fn teclas(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _: usize, varias_lineas: usize) -> LRESULT {
    unsafe {
        let avisar = |dato: usize| {
            if let Ok(padre) = GetParent(v) {
                let _ = PostMessageW(Some(padre), WM_CAMPO_LISTO, WPARAM(dato), LPARAM(0));
            }
        };
        // Con AltGr, Windows dice que también está apretado Control.
        let control = GetKeyState(VK_CONTROL.0 as i32) < 0 && GetKeyState(VK_MENU.0 as i32) >= 0;
        match msg {
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => avisar(0),
            WM_KEYDOWN if wp.0 == VK_RETURN.0 as usize && (varias_lineas == 0 || control) => avisar(1),
            WM_KEYDOWN if varias_lineas == 0 && (wp.0 == VK_UP.0 as usize || wp.0 == VK_DOWN.0 as usize) => {
                if let Ok(padre) = GetParent(v) {
                    let _ = PostMessageW(Some(padre), WM_CAMPO_FLECHA, WPARAM((wp.0 == VK_DOWN.0 as usize) as usize), LPARAM(0));
                }
            }
            WM_KEYDOWN if wp.0 == 'A' as usize && control => {
                SendMessageW(v, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
            }
            WM_KEYDOWN if wp.0 == VK_BACK.0 as usize && control => borrar_palabra(v),
            // Estas teclas ya se atendieron arriba: sin esto, Windows hace sonar un aviso o escribe un cuadrado.
            WM_CHAR if [0x1B, 0x01, 0x7F].contains(&wp.0) || wp.0 == VK_TAB.0 as usize => {}
            WM_CHAR if [0x0D, 0x0A].contains(&wp.0) && (varias_lineas == 0 || control) => {}
            _ => return DefSubclassProc(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// Control con Retroceso: borra lo elegido o, si no hay nada, la palabra anterior.
fn borrar_palabra(v: HWND) {
    let (mut desde, mut hasta) = (0u32, 0u32);
    unsafe {
        SendMessageW(v, EM_GETSEL, Some(WPARAM(&raw mut desde as usize)), Some(LPARAM(&raw mut hasta as isize)));
        if desde == hasta {
            let mut letras = vec![0u16; GetWindowTextLengthW(v).max(0) as usize + 1];
            let n = GetWindowTextW(v, &mut letras).max(0) as usize;
            let inicio = inicio_de_la_palabra(&letras[..n], hasta as usize);
            SendMessageW(v, EM_SETSEL, Some(WPARAM(inicio)), Some(LPARAM(hasta as isize)));
        }
        SendMessageW(v, EM_REPLACESEL, Some(WPARAM(1)), Some(LPARAM(w!("").as_ptr() as isize)));
    }
}

/// Dónde empieza la palabra que termina en `i`, contando los espacios que la siguen. Al principio de una
/// línea es el salto, para juntarla con la anterior.
fn inicio_de_la_palabra(letras: &[u16], i: usize) -> usize {
    let mut i = i.min(letras.len());
    let es = |i: usize, cuales: &[u16]| i > 0 && cuales.contains(&letras[i - 1]);
    if es(i, &[0x0A]) {
        return i - if es(i - 1, &[0x0D]) { 2 } else { 1 };
    }
    while es(i, &[0x20, 0x09, 0xA0]) {
        i -= 1;
    }
    while i > 0 && !es(i, &[0x20, 0x09, 0xA0, 0x0A]) {
        i -= 1;
    }
    i
}

#[cfg(test)]
mod pruebas {
    use super::inicio_de_la_palabra;

    #[test]
    fn encuentra_la_palabra_anterior() {
        let hasta = |texto: &str| {
            let letras: Vec<u16> = texto.encode_utf16().collect();
            String::from_utf16_lossy(&letras[..inicio_de_la_palabra(&letras, letras.len())])
        };
        assert_eq!(hasta("comprar pan"), "comprar ");
        assert_eq!(hasta("comprar pan  "), "comprar ");
        assert_eq!((hasta("uno"), hasta(""), hasta("   ")), ("".into(), "".into(), "".into()));
        // De una línea vacía se borra solo el salto, y al empezar una línea se junta con la anterior.
        assert_eq!((hasta("uno\r\ndos"), hasta("uno\r\n"), hasta("uno\r\n\r\n")), ("uno\r\n".into(), "uno".into(), "uno\r\n".into()));
    }
}
