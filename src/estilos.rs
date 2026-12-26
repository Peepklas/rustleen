// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Estilos listos: cambian de una vez los colores, la letra y la forma de todo.

use crate::ajustes::{Ajustes, aplicar};

pub struct Estilo {
    pub nombre: &'static str,
    modo: &'static str,
    /// El color de las barras. Vacío es el del modo claro u oscuro.
    color: &'static str,
    /// El color principal. Vacío es el del fondo de pantalla.
    acento: &'static str,
    letra: &'static str,
    esquinas: u32,
    borde: bool,
    forma: &'static str,
    /// Distancia al borde de la barra y del dock.
    margen: (u32, u32),
    /// Transparencia de la barra y del dock.
    transparencia: (u32, u32),
    aumento: u32,
    marca: &'static str,
}

#[rustfmt::skip]
const fn e(nombre: &'static str, modo: &'static str, color: &'static str, acento: &'static str, letra: &'static str, esquinas: u32, borde: bool, forma: &'static str, margen: (u32, u32), transparencia: (u32, u32), aumento: u32, marca: &'static str) -> Estilo {
    Estilo { nombre, modo, color, acento, letra, esquinas, borde, forma, margen, transparencia, aumento, marca }
}

#[rustfmt::skip]
pub const ESTILOS: [Estilo; 12] = [
    e("Original",   "windows", "",        "",        "",             100, true,  "islas",    (6, 8),  (10, 25), 0,  "raya"),
    e("Cristal",    "oscuro",  "",        "",        "",             140, true,  "islas",    (8, 10), (50, 60), 30, "raya"),
    e("Píldora",    "oscuro",  "",        "",        "",             200, false, "islas",    (6, 10), (5, 10),  40, "puntos"),
    e("Minimal",    "oscuro",  "",        "",        "",             120, false, "nada",     (4, 6),  (0, 75),  25, "puntos"),
    e("Recto",      "windows", "",        "",        "",             0,   false, "completa", (0, 0),  (0, 0),   0,  "raya"),
    e("Noche azul", "oscuro",  "#0B1026", "#4C9AFF", "",             110, true,  "islas",    (6, 8),  (8, 12),  20, "raya"),
    e("Neón",       "oscuro",  "#12052B", "#FF2E93", "Bahnschrift",  90,  true,  "islas",    (6, 8),  (10, 15), 35, "raya"),
    e("Bosque",     "oscuro",  "#0F2018", "#7FD18B", "",             130, false, "islas",    (6, 8),  (6, 10),  20, "puntos"),
    e("Café",       "oscuro",  "#231813", "#D9A066", "Candara",      110, true,  "completa", (6, 8),  (6, 8),   20, "raya"),
    e("Papel",      "claro",   "#F7F0E1", "#B4552D", "Georgia",      70,  true,  "islas",    (6, 8),  (0, 4),   0,  "raya"),
    e("Pastel",     "claro",   "#FBE7F1", "#D8498C", "",             170, false, "islas",    (6, 10), (4, 8),   35, "puntos"),
    e("Terminal",   "oscuro",  "#0B0F0B", "#4AF07A", "Consolas",     20,  true,  "completa", (0, 0),  (4, 4),   0,  "raya"),
];

impl Estilo {
    pub fn poner(&self, a: &mut Ajustes) {
        let o = |v: &str, si_no: &str| if v.is_empty() { si_no.to_string() } else { v.to_string() };
        let mut texto = format!(
            "modo = {}\ncolor_barras = {}\nacento = {}\nletra = {}\ntamano_letra = 100\nesquinas = {}\nborde = {}\nforma_barra = {}\nmargen_barra = {}\nmargen = {}\n\
             transparencia_barra = {}\ntransparencia_dock = {}\naumento = {}\nmarca_dock = {}\n",
            self.modo,
            o(self.color, "modo"),
            if self.acento.is_empty() { "fondo" } else { "propio" },
            self.letra,
            self.esquinas,
            if self.borde { "si" } else { "no" },
            self.forma,
            self.margen.0,
            self.margen.1,
            self.transparencia.0,
            self.transparencia.1,
            self.aumento,
            self.marca
        );
        if !self.acento.is_empty() {
            texto += &format!("acento_propio = {}\n", self.acento);
        }
        aplicar(a, &texto);
    }

    pub fn puesto(&self, a: &Ajustes) -> bool {
        let mut b = a.clone();
        self.poner(&mut b);
        b == *a
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todos_los_nombres_estan_en_los_otros_idiomas() {
        let faltan: Vec<_> = ESTILOS.iter().map(|e| e.nombre).filter(|t| !crate::idioma::traducido(t)).collect();
        assert!(faltan.is_empty(), "faltan en en.txt o en pt.txt: {faltan:?}");
    }

    #[test]
    fn cada_estilo_se_reconoce_solo() {
        let mut a = Ajustes::default();
        for (i, e) in ESTILOS.iter().enumerate() {
            e.poner(&mut a);
            let puestos: Vec<usize> = ESTILOS.iter().enumerate().filter(|(_, x)| x.puesto(&a)).map(|x| x.0).collect();
            assert_eq!(puestos, [i], "{}", e.nombre);
        }
        ESTILOS[0].poner(&mut a);
        a.acento = Ajustes::default().acento;
        assert_eq!(a, Ajustes::default(), "el original deja todo como venía");
    }
}
