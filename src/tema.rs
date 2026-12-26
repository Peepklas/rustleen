// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Colores y formas: parte del modo y el color de Windows, y le suma lo que cada uno eligió.

use crate::ajustes::{Ajustes, Num, Op, Si};
use crate::lienzo::Color;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::{PCWSTR, w};

#[derive(Clone, Copy, PartialEq)]
pub struct Tema {
    pub fondo: Color,
    pub contorno: Color,
    pub texto: Color,
    pub suave: Color,
    pub realce: Color,
    pub carril: Color,
    pub sombra: Color,
    pub acento: Color,
    pub alerta: Color,
    pub carga: Color,
    /// Cuánto se redondean las esquinas: 1 es lo normal, 0 es recto.
    pub esquinas: f32,
}

impl Tema {
    /// El color de fondo con otra opacidad, de 0 a 1.
    pub fn fondo_al(&self, opacidad: f32) -> Color {
        self.fondo.al(opacidad)
    }

    pub fn es_claro(&self) -> bool {
        self.fondo.claridad() > 0.5
    }

    /// El radio de una esquina, según lo redondas que se eligieron.
    pub fn r(&self, radio: f32) -> f32 {
        radio * self.esquinas
    }

    /// El mismo tema con otro color principal.
    pub fn con_acento(self, c: Color) -> Self {
        Self { acento: legible(c, self.es_claro()), ..self }
    }

    /// El mismo tema sobre otro color de fondo: cambia también el de los textos.
    pub fn con_fondo(self, c: Color) -> Self {
        let base = if c.claridad() > 0.5 { claro() } else { oscuro() };
        let contorno = Color { a: if self.contorno.a == 0 { 0 } else { base.contorno.a }, ..base.contorno };
        Self { fondo: c.al(base.fondo.a as f32 / 255.0), contorno, esquinas: self.esquinas, ..base }.con_acento(self.acento)
    }
}

/// El tema con que se dibuja todo. `del_fondo` es el color sacado del fondo de pantalla.
pub fn armar(a: &Ajustes, del_fondo: Option<Color>) -> Tema {
    let personalizar = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let es_claro = match a.opcion(Op::Modo) {
        "claro" => true,
        "oscuro" => false,
        _ => numero(personalizar, w!("SystemUsesLightTheme")) == Some(1),
    };
    // Windows guarda su color como 0xAABBGGRR.
    let de_windows = || {
        numero(w!("Software\\Microsoft\\Windows\\DWM"), w!("AccentColor"))
            .map_or(Color::nuevo(76, 194, 255, 255), |n| Color::nuevo(n as u8, (n >> 8) as u8, (n >> 16) as u8, 255))
    };
    let acento = match a.opcion(Op::Acento) {
        "propio" => a.acento,
        "fondo" => del_fondo.unwrap_or_else(de_windows),
        _ => de_windows(),
    };
    let mut t = if es_claro { claro() } else { oscuro() };
    t.esquinas = a.num(Num::Esquinas) / 100.0;
    if !a.si(Si::Borde) {
        t.contorno.a = 0;
    }
    match a.color_barras {
        Some(c) => t.con_fondo(c).con_acento(acento),
        None => t.con_acento(acento),
    }
}

/// El de la ventana de ajustes: sigue el modo y el color, pero no lo demás, para que siempre se lea bien.
pub fn de_la_ventana(t: &Tema, a: &Ajustes) -> Tema {
    let base = match a.opcion(Op::Modo) {
        "claro" => claro(),
        "oscuro" => oscuro(),
        _ if t.es_claro() && a.color_barras.is_none() => claro(),
        _ if a.color_barras.is_none() => oscuro(),
        _ => armar(&Ajustes::default(), None),
    };
    Tema { esquinas: 1.0, ..base }.con_acento(t.acento)
}

fn claro() -> Tema {
    Tema {
        fondo: Color::nuevo(250, 250, 252, 236),
        contorno: Color::nuevo(0, 0, 0, 24),
        texto: Color::nuevo(27, 27, 31, 255),
        suave: Color::nuevo(27, 27, 31, 165),
        realce: Color::nuevo(0, 0, 0, 16),
        carril: Color::nuevo(0, 0, 0, 20),
        sombra: Color::nuevo(0, 0, 0, 60),
        acento: Color::nuevo(0, 95, 184, 255),
        alerta: Color::nuevo(196, 43, 28, 255),
        carga: Color::nuevo(15, 123, 15, 255),
        esquinas: 1.0,
    }
}

fn oscuro() -> Tema {
    Tema {
        fondo: Color::nuevo(24, 24, 28, 232),
        contorno: Color::nuevo(255, 255, 255, 26),
        texto: Color::nuevo(244, 244, 247, 255),
        suave: Color::nuevo(244, 244, 247, 168),
        realce: Color::nuevo(255, 255, 255, 22),
        carril: Color::nuevo(255, 255, 255, 26),
        sombra: Color::nuevo(0, 0, 0, 120),
        acento: Color::nuevo(76, 194, 255, 255),
        alerta: Color::nuevo(255, 122, 112, 255),
        carga: Color::nuevo(108, 203, 95, 255),
        esquinas: 1.0,
    }
}

/// Aclara u oscurece el énfasis hasta que se distinga del fondo.
fn legible(mut c: Color, sobre_claro: bool) -> Color {
    let hacia = if sobre_claro { Color::nuevo(0, 0, 0, 255) } else { Color::nuevo(255, 255, 255, 255) };
    for _ in 0..12 {
        if if sobre_claro { c.claridad() <= 0.55 } else { c.claridad() >= 0.5 } {
            break;
        }
        c = c.hacia(hacia, 0.12);
    }
    c
}

fn numero(clave: PCWSTR, valor: PCWSTR) -> Option<u32> {
    let mut dato = 0u32;
    let mut largo = 4u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, clave, valor, RRF_RT_REG_DWORD, None, Some((&raw mut dato).cast()), Some(&mut largo)) };
    r.is_ok().then_some(dato)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_texto_se_lee_sobre_cualquier_color() {
        let mut a = Ajustes::default();
        for (fondo, letra_clara) in [("#FFF7E8", false), ("#102A20", true), ("#F0A6FF", false), ("#0B0F0B", true)] {
            a.color_barras = Color::de_texto(fondo);
            let t = armar(&a, None);
            assert_eq!(t.texto.claridad() > 0.5, letra_clara, "{fondo}");
            assert!((t.acento.claridad() - t.fondo.claridad()).abs() > 0.2, "{fondo}");
        }
        a.poner_si(Si::Borde, false);
        assert_eq!(armar(&a, None).contorno.a, 0);
    }
}
