// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Todos los íconos propios, dibujados con líneas y figuras. Se ven nítidos en cualquier tamaño.
//!
//! Cada uno está pensado en un cuadrado de 16 × 16.

use crate::lienzo::{Caja, Color, Lienzo};
use crate::tema::Tema;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icono {
    // Para la barra y el dock.
    Inicio,
    Escritorio,
    Papelera {
        llena: bool,
    },
    Musica,
    Red {
        internet: bool,
    },
    Avisos,
    Enchufe,
    Volumen {
        nivel: u8,
        silencio: bool,
    },
    Cpu,
    Ram,
    Disco,
    Baja,
    Sube,
    /// Según el código del tiempo que usan los servicios meteorológicos.
    Clima {
        codigo: u8,
        de_dia: bool,
    },
    // Reproductor y sistema.
    Anterior,
    Pausa,
    Seguir,
    Siguiente,
    Silencio,
    Bloquear,
    Captura,
    // Tipos de pieza de los widgets.
    Texto,
    Barra,
    Anillo,
    Grafico,
    Imagen,
    Forma,
    Reloj,
    Lupa,
    Calendario,
    Nube,
    Pronostico,
    Ondas,
    Boton,
    Nota,
    Tareas,
    Accesos,
    // La ventana de ajustes.
    Pincel,
    BarraArriba,
    DockAbajo,
    Widgets,
    Fondo,
    Engranaje,
    Mas,
    Quitar,
    Volver,
    Deshacer,
    Rehacer,
    Duplicar,
    AlFrente,
    Lapiz,
    // El menú Inicio.
    Luna,
    Reiniciar,
    Apagar,
    // Los menús.
    Visto,
    Cerrar,
}

const SOL: Color = Color::nuevo(255, 196, 61, 255);
const LUNA: Color = Color::nuevo(196, 208, 255, 255);
const GOTA: Color = Color::nuevo(86, 170, 255, 255);

struct Pluma<'a> {
    l: &'a mut Lienzo,
    c: Caja,
    s: f32,
    g: f32,
    color: Color,
}

impl Pluma<'_> {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.c.x + x * self.s, self.c.y + y * self.s)
    }

    fn trazo(&mut self, puntos: &[(f32, f32)]) {
        for par in puntos.windows(2) {
            let (a, b) = (self.p(par[0].0, par[0].1), self.p(par[1].0, par[1].1));
            self.l.linea(a, b, self.g, self.color);
        }
    }

    fn marco(&mut self, x: f32, y: f32, w: f32, h: f32, radio: f32) {
        let c = self.caja_en(x, y, w, h);
        self.l.borde(c, radio * self.s, self.g, self.color);
    }

    fn llena(&mut self, x: f32, y: f32, w: f32, h: f32, radio: f32, color: Color) {
        let c = self.caja_en(x, y, w, h);
        self.l.caja(c, radio * self.s, color);
    }

    fn disco(&mut self, x: f32, y: f32, r: f32, color: Color) {
        self.llena(x - r, y - r, 2.0 * r, 2.0 * r, r, color);
    }

    fn poligono(&mut self, puntos: &[(f32, f32)], redondeo: f32, color: Color) {
        let v: Vec<_> = puntos.iter().map(|p| self.p(p.0, p.1)).collect();
        self.l.poligono(&v, redondeo * self.s, color);
    }

    fn caja_en(&self, x: f32, y: f32, w: f32, h: f32) -> Caja {
        let (px, py) = self.p(x, y);
        Caja::nueva(px, py, w * self.s, h * self.s)
    }
}

/// Dibuja un ícono dentro de una caja, centrado.
pub fn dibujar(l: &mut Lienzo, que: Icono, c: Caja, color: Color, tema: &Tema) {
    let lado = c.w.min(c.h);
    let c = Caja::nueva(c.x + (c.w - lado) / 2.0, c.y + (c.h - lado) / 2.0, lado, lado);
    let s = lado / 16.0;
    let mut d = Pluma { l, c, s, g: 1.4 * s, color };
    match que {
        Icono::Inicio => {
            for fila in 0..3 {
                for col in 0..3 {
                    let tono = if (fila, col) == (1, 1) { tema.acento } else { color };
                    d.llena(1.9 + 4.4 * col as f32, 1.9 + 4.4 * fila as f32, 3.4, 3.4, 1.1, tono);
                }
            }
        }
        Icono::Escritorio => {
            d.marco(1.4, 2.6, 13.2, 9.0, 1.9);
            d.trazo(&[(8.0, 11.6), (8.0, 13.6)]);
            d.trazo(&[(5.0, 13.9), (11.0, 13.9)]);
        }
        Icono::Papelera { llena } => {
            d.trazo(&[(2.4, 4.2), (13.6, 4.2)]);
            d.trazo(&[(6.3, 2.3), (9.7, 2.3)]);
            d.trazo(&[(3.7, 4.2), (4.5, 13.0), (5.4, 13.9), (10.6, 13.9), (11.5, 13.0), (12.3, 4.2)]);
            if llena {
                d.color = tema.acento;
                d.trazo(&[(6.6, 6.9), (6.9, 11.3)]);
                d.trazo(&[(9.4, 6.9), (9.1, 11.3)]);
            }
        }
        Icono::Musica => {
            d.trazo(&[(5.6, 12.0), (5.6, 3.4), (13.0, 2.2), (13.0, 10.6)]);
            d.disco(3.9, 12.2, 2.0, color);
            d.disco(11.3, 10.9, 2.0, color);
        }
        Icono::Red { internet } => {
            let centro = d.p(8.0, 13.0);
            d.disco(8.0, 13.0, 1.5, color);
            for radio in [5.0, 9.2] {
                d.l.arco_arriba(centro, radio * s, 1.5 * s, 0.78, color);
            }
            if !internet {
                d.color = tema.alerta;
                d.trazo(&[(10.6, 9.4), (15.0, 13.8)]);
                d.trazo(&[(10.6, 13.8), (15.0, 9.4)]);
            }
        }
        Icono::Avisos => {
            d.g = 1.5 * s;
            let campana = [(3.0, 11.2), (4.3, 9.4), (4.3, 6.4), (5.4, 3.6), (8.0, 2.4), (10.6, 3.6), (11.7, 6.4), (11.7, 9.4), (13.0, 11.2), (3.0, 11.2)];
            d.trazo(&campana);
            d.trazo(&[(6.8, 13.8), (9.2, 13.8)]);
        }
        Icono::Enchufe => {
            d.g = 1.5 * s;
            d.trazo(&[(5.4, 2.4), (5.4, 5.4)]);
            d.trazo(&[(10.6, 2.4), (10.6, 5.4)]);
            d.poligono(&[(3.6, 6.1), (12.4, 6.1), (12.4, 8.2), (9.6, 10.6), (6.4, 10.6), (3.6, 8.2)], 0.9, color);
            d.trazo(&[(8.0, 11.2), (8.0, 13.8)]);
        }
        Icono::Volumen { nivel, silencio } => {
            d.poligono(&[(1.3, 5.8), (3.6, 5.8), (6.6, 3.1), (6.6, 12.9), (3.6, 10.2), (1.3, 10.2)], 0.8, color);
            if silencio {
                d.trazo(&[(10.4, 5.6), (15.2, 10.4)]);
                d.trazo(&[(10.4, 10.4), (15.2, 5.6)]);
            } else {
                let centro = d.p(7.4, 8.0);
                let onda = |si: bool| if si { color } else { Color { a: (color.a as f32 * 0.32) as u8, ..color } };
                d.l.arco(centro, 3.3 * s, 1.4 * s, 0.85, onda(nivel > 0));
                d.l.arco(centro, 6.5 * s, 1.4 * s, 0.85, onda(nivel >= 50));
            }
        }
        Icono::Silencio => dibujar(d.l, Icono::Volumen { nivel: 0, silencio: true }, c, color, tema),
        Icono::Cpu => {
            d.marco(3.4, 3.4, 9.2, 9.2, 1.9);
            d.llena(6.2, 6.2, 3.6, 3.6, 0.8, color);
            for k in [5.7, 10.3] {
                d.trazo(&[(k, 1.4), (k, 3.0)]);
                d.trazo(&[(k, 13.0), (k, 14.6)]);
                d.trazo(&[(1.4, k), (3.0, k)]);
                d.trazo(&[(13.0, k), (14.6, k)]);
            }
        }
        Icono::Ram => {
            d.marco(1.2, 4.2, 13.6, 7.0, 1.4);
            for x in [4.1, 6.9] {
                d.llena(x - 0.8, 6.2, 1.7, 3.0, 0.4, color);
            }
            d.llena(9.0, 6.2, 1.7, 3.0, 0.4, color);
            d.llena(11.6, 6.2, 1.2, 3.0, 0.4, color);
            for x in [3.6, 6.4, 9.6, 12.4] {
                d.trazo(&[(x, 11.6), (x, 13.0)]);
            }
        }
        Icono::Disco => {
            d.marco(1.4, 3.6, 13.2, 8.8, 2.0);
            d.trazo(&[(4.2, 9.4), (8.2, 9.4)]);
            d.disco(11.6, 9.4, 1.0, tema.acento);
        }
        Icono::Baja | Icono::Sube => {
            let y = |v: f32| if que == Icono::Baja { v } else { 16.0 - v };
            d.trazo(&[(8.0, y(2.6)), (8.0, y(13.0))]);
            d.trazo(&[(3.9, y(9.0)), (8.0, y(13.2)), (12.1, y(9.0))]);
        }
        Icono::Clima { codigo, de_dia } => clima(&mut d, codigo, de_dia, tema),
        Icono::Anterior | Icono::Siguiente => {
            let x = |v: f32| if que == Icono::Siguiente { v } else { 16.0 - v };
            d.poligono(&[(x(3.8), 4.0), (x(10.2), 8.0), (x(3.8), 12.0)], 1.0, color);
            d.g = 2.0 * s;
            d.trazo(&[(x(12.4), 4.0), (x(12.4), 12.0)]);
        }
        Icono::Pausa => {
            d.g = 2.8 * s;
            d.trazo(&[(5.2, 4.2), (5.2, 11.8)]);
            d.trazo(&[(10.8, 4.2), (10.8, 11.8)]);
        }
        Icono::Seguir => d.poligono(&[(5.0, 3.4), (12.8, 8.0), (5.0, 12.6)], 1.1, color),
        Icono::Bloquear => {
            d.marco(3.0, 7.0, 10.0, 7.0, 1.8);
            let centro = d.p(8.0, 6.0);
            d.l.arco_arriba(centro, 3.0 * s, 1.4 * s, 1.57, color);
            d.disco(8.0, 10.5, 1.1, color);
        }
        Icono::Captura => {
            for (x, y, dx, dy) in [(2.2, 2.2, 1.0, 1.0), (13.8, 2.2, -1.0, 1.0), (2.2, 13.8, 1.0, -1.0), (13.8, 13.8, -1.0, -1.0)] {
                d.trazo(&[(x + 3.2 * dx, y), (x, y), (x, y + 3.2 * dy)]);
            }
            d.disco(8.0, 8.0, 2.2, color);
        }
        Icono::Texto => {
            d.trazo(&[(3.0, 5.0), (3.0, 3.0), (13.0, 3.0), (13.0, 5.0)]);
            d.trazo(&[(8.0, 3.0), (8.0, 13.0)]);
            d.trazo(&[(6.0, 13.2), (10.0, 13.2)]);
        }
        Icono::Barra => {
            d.llena(1.4, 6.2, 13.2, 3.6, 1.8, Color { a: color.a / 3, ..color });
            d.llena(1.4, 6.2, 8.2, 3.6, 1.8, color);
        }
        Icono::Anillo => {
            let centro = d.p(8.0, 8.0);
            d.l.anillo(centro, 5.6 * s, 2.2 * s, 0.0, 1.0, Color { a: color.a / 3, ..color });
            d.l.anillo(centro, 5.6 * s, 2.2 * s, 0.0, 0.68, color);
        }
        Icono::Grafico => {
            d.trazo(&[(1.6, 11.4), (5.0, 7.0), (8.0, 9.4), (11.4, 4.0), (14.4, 6.4)]);
            d.trazo(&[(1.6, 14.0), (14.4, 14.0)]);
        }
        Icono::Imagen | Icono::Fondo => {
            d.marco(1.6, 2.6, 12.8, 10.8, 2.2);
            d.disco(5.4, 6.2, 1.3, if que == Icono::Fondo { tema.acento } else { color });
            d.trazo(&[(3.0, 11.8), (6.6, 8.6), (8.6, 10.4), (10.8, 7.6), (13.2, 10.4)]);
        }
        Icono::Forma => {
            d.marco(1.8, 1.8, 8.6, 8.6, 1.8);
            let centro = d.p(10.2, 10.2);
            d.l.anillo(centro, 3.8 * s, 1.4 * s, 0.0, 1.0, color);
        }
        Icono::Lupa => {
            d.l.anillo(d.p(7.0, 7.0), 4.4 * s, 1.4 * s, 0.0, 1.0, color);
            d.trazo(&[(10.4, 10.4), (13.8, 13.8)]);
        }
        Icono::Reloj => {
            let centro = d.p(8.0, 8.0);
            d.l.anillo(centro, 5.9 * s, 1.4 * s, 0.0, 1.0, color);
            d.trazo(&[(8.0, 4.8), (8.0, 8.2), (10.4, 9.6)]);
        }
        Icono::Calendario => {
            d.marco(1.8, 3.0, 12.4, 11.0, 2.2);
            d.trazo(&[(2.4, 6.6), (13.6, 6.6)]);
            d.trazo(&[(5.0, 1.8), (5.0, 3.8)]);
            d.trazo(&[(11.0, 1.8), (11.0, 3.8)]);
            d.llena(8.8, 9.0, 2.6, 2.6, 0.7, tema.acento);
        }
        Icono::Nube => {
            d.disco(5.0, 4.8, 2.4, SOL);
            d.disco(5.0, 10.4, 2.7, color);
            d.disco(8.4, 8.4, 3.4, color);
            d.disco(11.6, 10.3, 2.8, color);
            d.llena(4.6, 9.4, 7.4, 3.7, 1.6, color);
        }
        Icono::Pronostico => {
            for (i, h) in [4.0, 7.0, 5.4, 8.6].into_iter().enumerate() {
                let x = 2.0 + 3.3 * i as f32;
                d.llena(x, 13.6 - h, 2.1, h, 1.0, color);
            }
            d.disco(4.6, 4.0, 1.9, SOL);
        }
        Icono::Ondas => {
            for (i, h) in [3.0, 7.0, 11.0, 5.6, 8.6, 4.0].into_iter().enumerate() {
                d.llena(1.6 + 2.3 * i as f32, 8.0 - h / 2.0, 1.4, h, 0.7, color);
            }
        }
        Icono::Boton => {
            d.marco(1.6, 3.8, 12.8, 8.4, 4.2);
            d.poligono(&[(6.8, 6.4), (10.0, 8.0), (6.8, 9.6)], 0.5, color);
        }
        Icono::Nota => {
            d.trazo(&[(2.4, 2.4), (13.6, 2.4), (13.6, 9.4), (9.4, 13.6), (2.4, 13.6), (2.4, 2.4)]);
            d.trazo(&[(9.4, 13.6), (9.4, 9.4), (13.6, 9.4)]);
        }
        Icono::Tareas => {
            for y in [4.4, 11.0] {
                d.trazo(&[(1.8, y), (3.2, y + 1.5), (5.8, y - 1.6)]);
                d.trazo(&[(8.4, y), (14.2, y)]);
            }
        }
        Icono::Accesos => {
            for (x, y) in [(1.8, 1.8), (9.0, 1.8), (1.8, 9.0), (9.0, 9.0)] {
                d.marco(x, y, 5.2, 5.2, 1.4);
            }
        }
        Icono::Pincel => {
            d.trazo(&[(13.8, 2.2), (7.6, 8.6)]);
            d.poligono(&[(2.4, 13.6), (3.0, 10.6), (5.2, 8.8), (7.4, 10.8), (6.0, 13.0)], 0.7, color);
        }
        Icono::BarraArriba | Icono::DockAbajo => {
            d.marco(1.4, 2.4, 13.2, 11.2, 2.0);
            if que == Icono::BarraArriba {
                d.llena(3.4, 4.4, 9.2, 1.8, 0.9, color);
            } else {
                d.llena(4.6, 9.8, 6.8, 1.9, 0.9, color);
            }
        }
        Icono::Widgets => {
            d.marco(1.6, 1.6, 5.6, 8.0, 1.5);
            d.marco(8.8, 1.6, 5.6, 4.6, 1.5);
            d.marco(1.6, 11.0, 5.6, 3.4, 1.4);
            d.marco(8.8, 7.8, 5.6, 6.6, 1.5);
        }
        Icono::Engranaje => {
            let centro = d.p(8.0, 8.0);
            // Un aro grueso con los dientes pegados a él y el centro vacío: así se lee como rueda y no como sol.
            d.l.anillo(centro, 3.7 * s, 2.0 * s, 0.0, 1.0, color);
            for i in 0..8 {
                let (sen, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                d.g = 2.3 * s;
                d.trazo(&[(8.0 + 4.6 * cos, 8.0 + 4.6 * sen), (8.0 + 5.9 * cos, 8.0 + 5.9 * sen)]);
            }
        }
        Icono::Mas => {
            d.trazo(&[(8.0, 3.0), (8.0, 13.0)]);
            d.trazo(&[(3.0, 8.0), (13.0, 8.0)]);
        }
        Icono::Quitar => {
            d.trazo(&[(4.2, 4.2), (11.8, 11.8)]);
            d.trazo(&[(4.2, 11.8), (11.8, 4.2)]);
        }
        Icono::Volver => {
            d.trazo(&[(9.8, 3.6), (5.4, 8.0), (9.8, 12.4)]);
        }
        Icono::Deshacer | Icono::Rehacer => {
            // Una flecha que se devuelve. La de rehacer es la misma, al revés.
            let x = |x: f32| if que == Icono::Deshacer { x } else { 16.0 - x };
            d.trazo(&[(x(5.4), 2.6), (x(2.4), 5.6), (x(5.4), 8.6)]);
            let curva: Vec<(f32, f32)> =
                (0..=8).map(|i| (i as f32 * std::f32::consts::PI / 8.0).sin_cos()).map(|(sen, cos)| (x(9.6 + 3.8 * sen), 9.4 - 3.8 * cos)).collect();
            d.trazo(&[(x(2.4), 5.6), (x(9.6), 5.6)]);
            d.trazo(&curva);
            d.trazo(&[(x(9.6), 13.2), (x(6.4), 13.2)]);
        }
        Icono::Duplicar => {
            d.marco(1.8, 1.8, 8.8, 8.8, 1.8);
            d.trazo(&[(12.6, 5.4), (14.0, 6.6), (14.0, 12.6), (12.6, 14.0), (6.6, 14.0), (5.4, 12.6)]);
        }
        Icono::AlFrente => {
            d.llena(5.0, 5.0, 9.2, 9.2, 1.8, color);
            d.trazo(&[(11.0, 3.2), (9.8, 1.9), (3.2, 1.9), (1.9, 3.2), (1.9, 9.8), (3.2, 11.0)]);
        }
        Icono::Lapiz => {
            d.trazo(&[(2.4, 13.6), (3.2, 10.4), (11.0, 2.6), (13.4, 5.0), (5.6, 12.8), (2.4, 13.6)]);
        }
        Icono::Luna => {
            let borde = [(10.6, 2.6), (8.2, 2.4), (5.6, 3.4), (3.6, 5.6), (3.0, 8.4), (3.8, 11.0), (5.8, 13.0), (8.6, 13.6), (11.2, 12.8), (13.0, 10.8)];
            let hueco = [(10.6, 11.0), (8.4, 10.0), (7.2, 8.0), (7.6, 5.4), (9.0, 3.6), (10.6, 2.6)];
            d.trazo(&[&borde[..], &hueco[..]].concat());
        }
        Icono::Reiniciar => {
            let centro = d.p(8.0, 8.4);
            d.l.anillo(centro, 4.8 * s, 1.4 * s, 0.14, 0.76, color);
            d.trazo(&[(11.9, 1.8), (12.0, 5.2), (8.8, 5.4)]);
        }
        Icono::Visto => d.trazo(&[(3.0, 8.4), (6.6, 12.0), (13.0, 4.6)]),
        Icono::Cerrar => {
            d.trazo(&[(4.0, 4.0), (12.0, 12.0)]);
            d.trazo(&[(12.0, 4.0), (4.0, 12.0)]);
        }
        Icono::Apagar => {
            let centro = d.p(8.0, 8.8);
            d.l.anillo(centro, 5.0 * s, 1.4 * s, 0.11, 0.78, color);
            d.trazo(&[(8.0, 2.0), (8.0, 8.0)]);
        }
    }
}

/// Sol, luna, nubes, lluvia y lo demás, según el código de la Organización Meteorológica Mundial.
fn clima(d: &mut Pluma, codigo: u8, de_dia: bool, tema: &Tema) {
    let nube = tema.texto.hacia(Color::nuevo(150, 160, 176, 255), 0.35);
    let astro = |d: &mut Pluma, x: f32, y: f32, r: f32| {
        if de_dia {
            d.disco(x, y, r, SOL);
            d.color = SOL;
            for i in 0..8 {
                let (sen, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                d.trazo(&[(x + (r + 1.5) * cos, y + (r + 1.5) * sen), (x + (r + 2.7) * cos, y + (r + 2.7) * sen)]);
            }
        } else {
            // Un disco al que otro, corrido hacia arriba a la derecha, le tapa un lado. Los ángulos son
            // los de las dos puntas, medidos desde cada centro.
            const PUNTA: (f32, f32) = (1.016, 1.597);
            const OTRO: (f32, f32) = (0.55, 0.85);
            let giro = (-0.5f32).sin_cos();
            let punto = |u: f32, v: f32| (x + r * (u * giro.1 - v * giro.0), y + r * (u * giro.0 + v * giro.1));
            let vuelta = |desde: f32, i: usize| desde + (std::f32::consts::TAU - 2.0 * desde) * i as f32 / 16.0;
            let afuera = (0..=16).map(|i| vuelta(PUNTA.0, i).sin_cos()).map(|(sen, cos)| punto(cos, sen));
            let adentro = (0..=16).rev().map(|i| vuelta(PUNTA.1, i).sin_cos()).map(|(sen, cos)| punto(OTRO.0 + OTRO.1 * cos, OTRO.1 * sen));
            let puntos: Vec<(f32, f32)> = afuera.chain(adentro).collect();
            d.poligono(&puntos, 0.15, LUNA);
        }
    };
    let nublado = |d: &mut Pluma, dy: f32, color: Color| {
        d.disco(5.0, 9.6 + dy, 2.7, color);
        d.disco(8.4, 7.4 + dy, 3.5, color);
        d.disco(11.6, 9.4 + dy, 2.9, color);
        d.llena(4.6, 8.4 + dy, 7.4, 3.9, 1.6, color);
    };
    match codigo {
        0 => astro(d, 8.0, 8.0, 3.7),
        1 | 2 => {
            astro(d, 5.6, 5.4, 2.7);
            nublado(d, 1.6, nube);
        }
        3 => nublado(d, 0.0, nube),
        45 | 48 => {
            d.color = nube;
            for (y, a, b) in [(4.4, 3.4, 12.6), (7.2, 1.8, 11.4), (10.0, 4.6, 14.2), (12.8, 2.8, 11.6)] {
                d.trazo(&[(a, y), (b, y)]);
            }
        }
        71..=77 | 85 | 86 => {
            nublado(d, -2.4, nube);
            for (x, y) in [(4.8, 12.4), (8.2, 13.8), (11.4, 12.4)] {
                d.disco(x, y, 0.95, tema.texto);
            }
        }
        95..=99 => {
            nublado(d, -2.4, nube);
            d.poligono(&[(8.8, 9.2), (6.2, 12.4), (8.0, 12.4), (7.2, 15.0), (10.2, 11.4), (8.4, 11.4)], 0.2, SOL);
        }
        _ => {
            nublado(d, -2.4, nube);
            d.color = GOTA;
            for (x, y) in [(5.4, 11.6), (8.4, 12.4), (11.4, 11.6)] {
                d.trazo(&[(x, y), (x - 0.9, y + 2.2)]);
            }
        }
    }
}

/// La batería es más ancha que los demás: ocupa 22 × 11.
pub fn bateria(l: &mut Lienzo, x: f32, cy: f32, s: f32, porcentaje: u8, enchufada: bool, tema: &Tema) {
    let cuerpo = Caja::nueva(x, cy - 5.5 * s, 19.5 * s, 11.0 * s);
    l.borde(cuerpo, 3.4 * s, 1.3 * s, tema.suave);
    l.caja(Caja::nueva(x + 20.4 * s, cy - 2.0 * s, 1.6 * s, 4.0 * s), 0.8 * s, tema.suave);
    let color = match porcentaje {
        _ if enchufada => tema.carga,
        0..=20 => tema.alerta,
        _ => tema.texto,
    };
    let interior = cuerpo.hacia_adentro(2.3 * s);
    let w = (interior.w * porcentaje as f32 / 100.0).max(1.6 * s);
    l.caja(Caja { w, ..interior }, 1.5 * s, color);
    if enchufada {
        let p = |dx: f32, dy: f32| (x + (9.75 + dx) * s, cy + dy * s);
        let rayo = [p(1.3, -4.4), p(-3.0, 0.8), p(-0.3, 0.8), p(-1.3, 4.4), p(3.0, -0.8), p(0.3, -0.8)];
        l.poligono(&rayo, 1.3 * s, tema.fondo.al(1.0));
        l.poligono(&rayo, 0.2 * s, tema.texto);
    }
}
