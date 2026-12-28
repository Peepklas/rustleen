// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! El aviso que aparece al subir o bajar el volumen, con los colores de la app y en el lugar que se elija.
//! Reemplaza al de Windows, que sale siempre abajo al centro y queda encima del dock. Para que el de Windows
//! no salga, la app atiende las teclas de volumen: eso está en `tecla_windows`.

use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{BeginPaint, BitBlt, CreateRoundRectRgn, EndPaint, InvalidateRect, PAINTSTRUCT, SRCCOPY, SetWindowRgn};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

use crate::audio::Volumen;
use crate::lienzo::{Caja, Lienzo};
use crate::tema::Tema;
use crate::texto::{Alinear, Estilo, Textos};
use crate::trazos::{self, Icono};

const ANCHO: f32 = 300.0;
const ALTO: f32 = 52.0;

pub struct AvisoVolumen {
    pub ventana: HWND,
    lienzo: Lienzo,
    u: f32,
}

impl AvisoVolumen {
    /// `zona` es lo que la barra y el dock dejan libre en esa pantalla, y `lugar` su altura y su lado.
    pub fn abrir(instancia: HINSTANCE, clase: PCWSTR, zona: RECT, u: f32, lugar: (&str, &str), tema: &Tema) -> Result<Self> {
        let (ancho, alto, aire) = ((ANCHO * u).round() as i32, (ALTO * u).round() as i32, (18.0 * u).round() as i32);
        let (x, y) = donde(zona, (ancho, alto), aire, lugar);
        unsafe {
            // No toma el teclado ni recibe clics: solo informa.
            let estilo = WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED;
            let ventana = CreateWindowExW(estilo, clase, w!("Volumen"), WS_POPUP, x, y, ancho, alto, None, None, Some(instancia), None)?;
            let _ = SetLayeredWindowAttributes(ventana, Default::default(), 255, LWA_ALPHA);
            let radio = (12.0 * tema.esquinas * u).round() as i32 * 2;
            // La región pasa a ser de la ventana, que la suelta al cerrarse.
            SetWindowRgn(ventana, Some(CreateRoundRectRgn(0, 0, ancho + 1, alto + 1, radio, radio)), false);
            Ok(Self { ventana, lienzo: Lienzo::nuevo(ancho, alto)?, u })
        }
    }

    pub fn pintar(&mut self, v: Volumen, tema: &Tema, t: &Textos) {
        let u = self.u;
        let (ancho, alto) = (self.lienzo.ancho as f32, self.lienzo.alto as f32);
        self.lienzo.caja(Caja::nueva(0.0, 0.0, ancho, alto), 0.0, tema.fondo.al(1.0));
        let dibujo = 20.0 * u;
        let icono = Icono::Volumen { nivel: v.nivel, silencio: v.silencio };
        trazos::dibujar(&mut self.lienzo, icono, Caja::nueva(18.0 * u, (alto - dibujo) / 2.0, dibujo, dibujo), tema.texto, tema);
        // La barra, con lo lleno en el color principal. En silencio queda apagada.
        let (x, largo, grosor) = (52.0 * u, ancho - (52.0 + 62.0) * u, 4.0 * u);
        let y = (alto - grosor) / 2.0;
        self.lienzo.caja(Caja::nueva(x, y, largo, grosor), grosor / 2.0, tema.carril);
        let lleno = largo * v.nivel.min(100) as f32 / 100.0;
        if lleno >= grosor {
            self.lienzo.caja(Caja::nueva(x, y, lleno, grosor), grosor / 2.0, if v.silencio { tema.suave } else { tema.acento });
        }
        let cifra = Caja::nueva(ancho - 56.0 * u, 0.0, 40.0 * u, alto);
        t.en_caja(&mut self.lienzo, &v.nivel.to_string(), Estilo::normal(15.0 * u), tema.texto, cifra, Alinear::Derecha);
        self.lienzo.borde(Caja::nueva(0.0, 0.0, ancho, alto), 12.0 * tema.esquinas * u, u.max(1.0), tema.contorno);
        unsafe {
            let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
            let _ = InvalidateRect(Some(self.ventana), None, false);
        }
    }

    /// Copia el dibujo a la ventana, cuando Windows lo pide.
    pub fn copiar(&self) {
        unsafe {
            let mut p = PAINTSTRUCT::default();
            let dc = BeginPaint(self.ventana, &mut p);
            let _ = BitBlt(dc, 0, 0, self.lienzo.ancho, self.lienzo.alto, Some(self.lienzo.dc()), 0, 0, SRCCOPY);
            let _ = EndPaint(self.ventana, &p);
        }
    }

    pub fn cerrar(self) {
        let _ = unsafe { DestroyWindow(self.ventana) };
    }
}

/// La esquina de arriba a la izquierda del aviso.
fn donde(zona: RECT, (ancho, alto): (i32, i32), aire: i32, (altura, lado): (&str, &str)) -> (i32, i32) {
    let x = match lado {
        "izquierda" => zona.left + aire,
        "derecha" => zona.right - ancho - aire,
        _ => zona.left + (zona.right - zona.left - ancho) / 2,
    };
    let y = match altura {
        "arriba" => zona.top + aire,
        "medio" => zona.top + (zona.bottom - zona.top - alto) / 2,
        _ => zona.bottom - alto - aire,
    };
    (x, y)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn va_donde_se_le_pide() {
        // Una segunda pantalla, a la izquierda de la principal.
        let zona = RECT { left: -1920, top: 40, right: 0, bottom: 980 };
        assert_eq!(donde(zona, (300, 52), 18, ("abajo", "centro")), (-1110, 910));
        assert_eq!(donde(zona, (300, 52), 18, ("arriba", "derecha")), (-318, 58));
        assert_eq!(donde(zona, (300, 52), 18, ("medio", "izquierda")), (-1902, 484));
    }
}
