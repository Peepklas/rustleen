// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Escribir directo en el escritorio, encima de una nota o de una lista de tareas.

use crate::ajustes::{Ajustes, Num};
use crate::campo::{Campo, Forma};
use crate::lienzo::Color;
use crate::tema::Tema;
use crate::widgets::{Relleno, Tinta, Widget};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{CLR_INVALID, GetDC, GetPixel, ReleaseDC};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

pub struct Escribir {
    pub ventana: HWND,
    campo: Campo,
    pub widget: u32,
    pub pieza: usize,
    /// Es una tarea nueva, y no la nota completa.
    pub tarea: bool,
    abierta: Instant,
}

impl Escribir {
    pub fn abrir(
        instancia: HINSTANCE,
        clase: PCWSTR,
        w: &Widget,
        pieza: usize,
        lugar: RECT,
        u: f32,
        tarea: bool,
        tema: &Tema, // el de ese widget
        a: &Ajustes,
    ) -> Result<Self> {
        let p = &w.piezas[pieza];
        let tam = p.tamano * u * a.num(Num::Letra) / 100.0;
        let mut r = lugar;
        if tarea {
            // En la última línea de la lista, donde dice "Agregar".
            r.top = r.bottom - (p.tamano * 2.0 * u).round() as i32;
            r.left += (p.tamano * 1.12 * u + 9.0 * u) as i32;
        }
        let texto = match p.color {
            Tinta::Propia(c) => c,
            _ => tema.texto,
        };
        // El campo no puede ser transparente: se pinta del color que se está viendo justo ahí.
        let solido = if w.fondo == Relleno::Nada { Color::nuevo(30, 30, 36, 255) } else { tema.fondo.al(1.0) };
        let visto = color_en_pantalla(r.right - 3, r.top + 3).filter(|c| (c.claridad() - texto.claridad()).abs() > 0.4);
        let fondo = visto.unwrap_or(solido);
        let (ancho, alto) = (r.right - r.left, r.bottom - r.top);
        unsafe {
            let ventana = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                clase,
                w!("Escribir"),
                WS_POPUP | WS_CLIPCHILDREN,
                r.left,
                r.top,
                ancho,
                alto,
                None,
                None,
                Some(instancia),
                None,
            )?;
            let letra = if w.letra.is_empty() { a.letra.as_str() } else { w.letra.as_str() };
            let forma = Forma { texto, fondo, letra, tam, fuerte: false, varias_lineas: !tarea };
            // Una sola línea se centra a lo alto, como está dibujada.
            let sobra = if tarea { ((alto as f32 - tam * 1.36) / 2.0).max(0.0) as i32 } else { 0 };
            let dentro = RECT { left: 0, top: sobra, right: ancho, bottom: alto - sobra };
            let _ = ShowWindow(ventana, SW_SHOW);
            let _ = SetForegroundWindow(ventana);
            let campo = Campo::nuevo(ventana, dentro, if tarea { "" } else { &p.dice }, &forma)?;
            Ok(Self { ventana, campo, widget: w.id, pieza, tarea, abierta: Instant::now() })
        }
    }

    pub fn texto(&self) -> String {
        self.campo.texto()
    }

    pub fn vaciar(&self) {
        self.campo.vaciar();
    }

    /// No tiene el teclado. Windows avisa cuando lo pierde, pero no si nunca se lo dio: sin esto, quedaría
    /// encima de todo sin poder escribir ni cerrarla.
    pub fn abandonada(&self) -> bool {
        self.abierta.elapsed() > Duration::from_millis(900) && unsafe { GetForegroundWindow() } != self.ventana
    }

    pub fn cerrar(self) {
        let ventana = self.ventana;
        drop(self.campo);
        let _ = unsafe { DestroyWindow(ventana) };
    }
}

fn color_en_pantalla(x: i32, y: i32) -> Option<Color> {
    unsafe {
        let dc = GetDC(None);
        let c = GetPixel(dc, x, y);
        ReleaseDC(None, dc);
        (c.0 != CLR_INVALID).then(|| Color::nuevo(c.0 as u8, (c.0 >> 8) as u8, (c.0 >> 16) as u8, 255))
    }
}
