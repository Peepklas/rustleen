// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! El panel rápido: volumen, por dónde sale el sonido, internet y batería.
//!
//! El de Windows se abre siempre en la pantalla principal. Este sale del módulo donde se hizo clic.

use crate::audio::{Salida, Volumen};
use crate::bateria::Bateria;
use crate::idioma::{tr, tr_con};
use crate::lienzo::{Caja, Color, Lienzo};
use crate::tema::Tema;
use crate::texto::{Alinear, Estilo, Textos};
use crate::trazos::{self, Icono};
use windows::Win32::Foundation::{HINSTANCE, HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

const ANCHO: f32 = 340.0;
const SOMBRA: f32 = 22.0;
const RELLENO: f32 = 16.0;
const FILA: f32 = 38.0;
/// Más parlantes que estos no se muestran: el panel no cabría en una pantalla chica.
const TOPE_DE_SALIDAS: usize = 6;

/// Lo que se puede tocar en el panel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Parte {
    Silencio,
    /// El deslizador del volumen.
    Nivel,
    Salida(usize),
    Internet,
    Energia,
}

/// Lo que muestra.
#[derive(Default)]
pub struct Contenido {
    pub volumen: Option<Volumen>,
    pub salidas: Vec<Salida>,
    pub internet: bool,
    /// Cómo se llama la red a la que está conectado.
    pub red: Option<String>,
    pub bateria: Option<Bateria>,
    /// Los minutos que le quedan a la batería, cuando Windows lo sabe.
    pub minutos: Option<u32>,
}

pub struct Rapido {
    pub ventana: HWND,
    escala: f32,
    /// Esquina derecha del panel en la pantalla, sin contar la sombra: la de arriba o la de abajo.
    esquina: (i32, i32),
    hacia_arriba: bool,
    /// Lo más a la izquierda que puede llegar: el borde de su pantalla.
    tope: i32,
    lienzo: Lienzo,
    pub contenido: Contenido,
    zonas: Vec<(Parte, Caja)>,
    encima: Option<Parte>,
    /// Se apretó el deslizador y todavía no se suelta.
    pub arrastrando: bool,
}

impl Rapido {
    pub fn abrir(instancia: HINSTANCE, clase: PCWSTR, escala: f32, (esquina, hacia_arriba): ((i32, i32), bool), tope: i32) -> Result<Self> {
        let estilo = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        let ventana = unsafe { CreateWindowExW(estilo, clase, w!("Panel rápido"), WS_POPUP, esquina.0, esquina.1, 1, 1, None, None, Some(instancia), None)? };
        Ok(Self {
            ventana,
            escala,
            esquina,
            hacia_arriba,
            tope,
            lienzo: Lienzo::nuevo(1, 1)?,
            contenido: Contenido::default(),
            zonas: Vec::new(),
            encima: None,
            arrastrando: false,
        })
    }

    pub fn que_hay_en(&self, x: f32, y: f32) -> Option<Parte> {
        self.zonas.iter().find(|(_, c)| c.contiene(x, y)).map(|(q, _)| *q)
    }

    /// Mueve el mouse por el panel. Devuelve si hay que volver a dibujar.
    pub fn pasar_por(&mut self, x: f32, y: f32) -> bool {
        let encima = self.que_hay_en(x, y);
        std::mem::replace(&mut self.encima, encima) != encima
    }

    /// A qué volumen corresponde ese lugar del deslizador.
    pub fn nivel_en(&self, x: f32) -> Option<f32> {
        let (_, c) = self.zonas.iter().find(|(q, _)| *q == Parte::Nivel)?;
        let orilla = 8.0 * self.escala;
        Some(((x - c.x - orilla) / (c.w - 2.0 * orilla).max(1.0)).clamp(0.0, 1.0) * 100.0)
    }

    pub fn pintar(&mut self, tema: &Tema, t: &Textos) {
        let s = self.escala;
        let salidas = self.contenido.salidas.len().min(TOPE_DE_SALIDAS);
        let filas_de_salida = if salidas > 0 { 26.0 + salidas as f32 * FILA } else { 0.0 };
        let con_bateria = matches!(self.contenido.bateria, Some(Bateria::Nivel { .. }));
        let alto = 12.0 + 50.0 + filas_de_salida + 10.0 + 54.0 + if con_bateria { 54.0 } else { 0.0 } + 6.0;

        let margen = (SOMBRA * s).round();
        let c = Caja::nueva(margen, margen, (ANCHO * s).round(), (alto * s).round());
        let (total_w, total_h) = ((c.w + 2.0 * margen) as i32, (c.h + 2.0 * margen) as i32);
        if self.lienzo.ancho != total_w || self.lienzo.alto != total_h {
            match Lienzo::nuevo(total_w, total_h) {
                Ok(l) => self.lienzo = l,
                Err(_) => return,
            }
        }
        let l = &mut self.lienzo;
        let radio = 14.0 * tema.esquinas * s;
        l.llenar(0);
        l.sombra(Caja { y: c.y + 4.0 * s, ..c }, radio, SOMBRA * s, tema.sombra);
        l.caja(c, radio, Color { a: 255, ..tema.fondo });
        l.borde(c, radio, s.max(1.0), tema.contorno);

        let (normal, chica, titulo) = (Estilo::normal(13.5 * s), Estilo::normal(12.0 * s), Estilo::fuerte(12.0 * s));
        let (x, interior) = (c.x + RELLENO * s, c.w - 2.0 * RELLENO * s);
        let encima = self.encima;
        let realzar = |l: &mut Lienzo, que: Parte, caja: Caja| {
            if encima == Some(que) {
                l.caja(caja, 8.0 * tema.esquinas * s, tema.realce);
            }
        };
        self.zonas.clear();
        let mut y = c.y + 12.0 * s;

        // ---- Volumen ----
        let boton = Caja::nueva(x - 6.0 * s, y + 7.0 * s, 36.0 * s, 36.0 * s);
        realzar(l, Parte::Silencio, boton);
        let v = self.contenido.volumen;
        let dibujo = 18.0 * s;
        let icono = v.map_or(Icono::Silencio, |v| Icono::Volumen { nivel: v.nivel, silencio: v.silencio });
        trazos::dibujar(l, icono, Caja::nueva(boton.x + 9.0 * s, boton.y + 9.0 * s, dibujo, dibujo), tema.texto, tema);
        let cy = y + 25.0 * s;
        if let Some(v) = v {
            self.zonas.push((Parte::Silencio, boton));
            let zona = Caja::nueva(x + 36.0 * s, y + 7.0 * s, interior - (36.0 + 42.0) * s, 36.0 * s);
            let orilla = 8.0 * s;
            let (x0, largo) = (zona.x + orilla, zona.w - 2.0 * orilla);
            let hasta = largo * v.nivel.min(100) as f32 / 100.0;
            let color = if v.silencio { tema.suave } else { tema.acento };
            l.caja(Caja::nueva(x0, cy - 2.0 * s, largo, 4.0 * s), 2.0 * s, tema.carril);
            l.caja(Caja::nueva(x0, cy - 2.0 * s, hasta.max(1.0), 4.0 * s), 2.0 * s, color);
            let r = if encima == Some(Parte::Nivel) || self.arrastrando { 8.5 } else { 7.5 } * s;
            l.disco((x0 + hasta, cy), r, tema.texto);
            l.disco((x0 + hasta, cy), r * 0.62, color);
            self.zonas.push((Parte::Nivel, zona));
            t.en_caja(l, &v.nivel.to_string(), normal, tema.texto, Caja::nueva(x + interior - 38.0 * s, y, 38.0 * s, 50.0 * s), Alinear::Derecha);
        } else {
            t.linea(l, tr("No hay parlantes"), normal, tema.suave, x + 38.0 * s, t.base(cy, normal), interior - 38.0 * s);
        }
        y += 50.0 * s;

        // ---- Por dónde sale el sonido ----
        if salidas > 0 {
            t.linea(l, tr("Salida de sonido"), titulo, tema.suave, x, t.base(y + 13.0 * s, titulo), interior);
            y += 26.0 * s;
            for (i, salida) in self.contenido.salidas.iter().take(salidas).enumerate() {
                let caja = Caja::nueva(x - 6.0 * s, y + s, interior + 12.0 * s, (FILA - 2.0) * s);
                realzar(l, Parte::Salida(i), caja);
                // Un círculo, lleno en la que está sonando.
                let centro = (x + 9.0 * s, y + FILA / 2.0 * s);
                let color = if salida.en_uso { tema.acento } else { tema.suave };
                l.anillo(centro, 6.5 * s, 1.5 * s, 0.0, 1.0, color);
                if salida.en_uso {
                    l.disco(centro, 3.5 * s, tema.acento);
                }
                t.linea(l, &salida.nombre, normal, tema.texto, x + 28.0 * s, t.base(centro.1, normal), interior - 28.0 * s);
                self.zonas.push((Parte::Salida(i), caja));
                y += FILA * s;
            }
        }
        y += 5.0 * s;
        l.caja(Caja::nueva(x, y, interior, s.max(1.0)), 0.0, tema.contorno);
        y += 5.0 * s;

        // ---- Internet y batería: un ícono, dos líneas, y al tocarlos se abre su página de Windows ----
        let red = match (&self.contenido.red, self.contenido.internet) {
            (Some(r), _) => r.clone(),
            (None, true) => tr("Conectado").to_string(),
            (None, false) => tr("Sin conexión").to_string(),
        };
        let bajada = if self.contenido.internet { tr("Con internet") } else { tr("Sin internet") };
        let mut fila = |l: &mut Lienzo, que: Parte, arriba: &str, abajo: &str| {
            let caja = Caja::nueva(x - 6.0 * s, y + 2.0 * s, interior + 12.0 * s, 50.0 * s);
            realzar(l, que, caja);
            t.linea(l, arriba, normal, tema.texto, x + 38.0 * s, t.base(y + 18.0 * s, normal), interior - 60.0 * s);
            t.linea(l, abajo, chica, tema.suave, x + 38.0 * s, t.base(y + 36.0 * s, chica), interior - 60.0 * s);
            t.en_caja(l, "›", Estilo::normal(18.0 * s), tema.suave, Caja::nueva(x + interior - 20.0 * s, y, 16.0 * s, 52.0 * s), Alinear::Derecha);
            self.zonas.push((que, caja));
            let cy = y + 27.0 * s;
            y += 54.0 * s;
            cy
        };
        let cy = fila(l, Parte::Internet, &red, bajada);
        trazos::dibujar(l, Icono::Red { internet: self.contenido.internet }, Caja::nueva(x + 3.0 * s, cy - dibujo / 2.0, dibujo, dibujo), tema.texto, tema);
        if let Some(Bateria::Nivel { porcentaje, enchufada }) = self.contenido.bateria {
            let cifra = format!("{porcentaje}%");
            let cy = fila(l, Parte::Energia, &cifra, &estado_de_la_bateria(porcentaje, enchufada, self.contenido.minutos));
            trazos::bateria(l, x, cy, s, porcentaje, enchufada, tema);
        }

        // Con la barra abajo, el panel se abre hacia arriba.
        let (ex, ey, m) = (self.esquina.0, self.esquina.1, margen as i32);
        let py = if self.hacia_arriba { ey - total_h + m } else { ey - m };
        let px = (ex - total_w + m).max(self.tope - m);
        let _ = self.lienzo.publicar(self.ventana, px, py, 255);
    }

    /// ¿Se está usando? Está al frente, o el mouse está encima.
    pub fn en_uso(&self, p: POINT) -> bool {
        let mut r = RECT::default();
        let dentro = unsafe { GetWindowRect(self.ventana, &mut r) }.is_ok() && p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom;
        dentro || self.arrastrando || unsafe { GetForegroundWindow() } == self.ventana
    }

    pub fn mostrar(&self) {
        unsafe {
            let _ = ShowWindow(self.ventana, SW_SHOW);
            // Al activarlo, un clic en cualquier otra parte lo cierra.
            let _ = SetForegroundWindow(self.ventana);
        }
    }

    pub fn destruir(self) {
        let _ = unsafe { DestroyWindow(self.ventana) };
    }
}

fn estado_de_la_bateria(porcentaje: u8, enchufada: bool, minutos: Option<u32>) -> String {
    match (enchufada, minutos) {
        (true, _) if porcentaje >= 100 => tr("Cargada").into(),
        (true, _) => tr("Enchufada").into(),
        (false, Some(m)) if m >= 60 => tr_con("Quedan {h} h {m} min", &[("h", &(m / 60)), ("m", &(m % 60))]),
        (false, Some(m)) => tr_con("Quedan {m} min", &[("m", &m)]),
        (false, None) => tr("Usando la batería").into(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn dice_cuanto_le_queda_a_la_bateria() {
        assert_eq!(estado_de_la_bateria(50, false, Some(200)), "Quedan 3 h 20 min");
        assert_eq!(estado_de_la_bateria(10, false, Some(25)), "Quedan 25 min");
        assert_eq!(estado_de_la_bateria(10, false, None), "Usando la batería");
        assert_eq!(estado_de_la_bateria(77, true, Some(25)), "Enchufada");
        assert_eq!(estado_de_la_bateria(100, true, None), "Cargada");
    }
}
