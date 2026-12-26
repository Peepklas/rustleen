// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Dibuja un widget, pieza por pieza. Lo usan el escritorio, la galería y el editor.

use crate::datos::{Datos, expandir};
use crate::espectro::{self, BANDAS};
use crate::idioma::{tr, tr_con};
use crate::lienzo::{Caja, Color, Lienzo};
use crate::musica::Musica;
use crate::portada;
use crate::reloj;
use crate::tema::Tema;
use crate::texto::{Alinear, Estilo, FINO, FUERTE, NORMAL, Textos};
use crate::trazos::{self, Icono};
use crate::vistas::{self, Que};
use crate::widgets::{self, ACCIONES, Pieza, Relleno, Tinta, Tipo, Widget};
use std::cell::Cell;
use std::ops::Range;

/// Lo que se puede tocar dentro de un widget. Los números son la pieza y, si es una lista, el lugar.
#[derive(Clone, PartialEq, Debug)]
pub enum Toque {
    Boton(String),
    Nota(usize),
    Tarea(usize, usize),
    QuitarTarea(usize, usize),
    AgregarTarea(usize),
    Acceso(String),
    /// Pasar al mes anterior o al siguiente.
    Mes(i32),
    /// La esquina que se arrastra para agrandar el widget entero.
    Esquina,
}

/// Con qué se dibuja.
pub struct Escena<'a> {
    pub datos: &'a Datos,
    pub tema: &'a Tema,
    pub textos: &'a Textos,
    /// Cuántos meses se corrió el calendario.
    pub mes: i32,
    /// Cuántas tareas o líneas de una nota se bajó con la rueda del mouse.
    pub bajada: usize,
    pub encima: Option<&'a Toque>,
    /// Es una vista previa: nada responde ni escucha el sonido.
    pub de_muestra: bool,
    /// Leer de verdad las páginas y archivos de donde sale `{dato}`. En la galería no hace falta.
    pub con_fuentes: bool,
}

struct Mano<'a, 'b> {
    l: &'a mut Lienzo,
    e: &'a Escena<'b>,
    w: &'a Widget,
    tema: Tema,
    u: f32,
    letra: u8,
    zonas: Vec<(Toque, Caja)>,
}

/// Los colores de un widget, según su propio fondo.
pub fn tema_de(w: &Widget, t: &Tema, m: Option<&Musica>) -> Tema {
    let mut tema = match (w.fondo, m.and_then(|m| m.caratula.as_ref())) {
        (Relleno::Portada, Some(c)) => {
            let t = portada::fondo(c, t).tema;
            Tema { acento: t.texto, ..t } // cualquier otro color pelearía con los de la portada
        }
        (Relleno::Tema | Relleno::Portada, _) => *t,
        (Relleno::Propio(c), _) => t.con_fondo(c),
        // Sobre la foto del escritorio se lee mejor el blanco, con una sombra.
        (Relleno::Nada, _) => t.con_fondo(Color::nuevo(20, 20, 24, 255)),
    };
    if let Some(c) = w.acento {
        tema = tema.con_acento(c);
    }
    if !w.borde {
        tema.contorno.a = 0;
    }
    tema
}

pub fn radio(w: &Widget, t: &Tema) -> f32 {
    w.esquinas.unwrap_or(t.r(18.0))
}

/// Dibuja el widget con su esquina en (x, y). `u` es cuántos puntos mide cada unidad.
/// Devuelve lo que se puede tocar.
pub fn pintar(l: &mut Lienzo, w: &Widget, e: &Escena, x: f32, y: f32, u: f32) -> Vec<(Toque, Caja)> {
    pintar_tramo(l, w, e, x, y, u, 0..w.piezas.len())
}

/// Lo mismo, pero solo algunas piezas. El fondo va con la primera.
pub fn pintar_tramo(l: &mut Lienzo, w: &Widget, e: &Escena, x: f32, y: f32, u: f32, tramo: Range<usize>) -> Vec<(Toque, Caja)> {
    let musica = e.datos.musica.as_ref();
    let tema = tema_de(w, e.tema, musica);
    let c = Caja::nueva(x, y, (w.ancho * u).round(), (w.alto * u).round());
    if tramo.start == 0 && w.fondo != Relleno::Nada {
        let (r, opacidad) = (radio(w, e.tema) * u, 1.0 - w.transparencia / 100.0);
        match musica.and_then(|m| m.caratula.as_ref()).filter(|_| w.fondo == Relleno::Portada) {
            Some(k) => l.imagen_en(c, &portada::fondo(k, e.tema).colores.clone().al(opacidad), r),
            None => l.caja(c, r, tema.fondo_al(opacidad)),
        }
        if tema.contorno.a > 0 {
            l.borde(c, r, u.max(1.0), tema.contorno);
        }
    }
    let mut m = Mano { l, e, w, tema, u, letra: e.textos.letra(&w.letra), zonas: Vec::new() };
    for i in tramo {
        let p = &w.piezas[i];
        m.pieza(i, p, Caja::nueva(x + p.c.x * u, y + p.c.y * u, p.c.w * u, p.c.h * u));
    }
    m.zonas
}

impl Mano<'_, '_> {
    fn tinta(&self, t: Tinta) -> Color {
        match t {
            Tinta::Texto => self.tema.texto,
            Tinta::Suave => self.tema.suave,
            Tinta::Acento => self.tema.acento,
            Tinta::Propia(c) => c,
        }
    }

    fn estilo(&self, tam: f32, peso: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT) -> Estilo {
        Estilo { tam: tam * self.u, peso, letra: self.letra }
    }

    /// Una línea de texto. Sobre el escritorio lleva una sombra, para que se lea en cualquier foto.
    fn linea(&mut self, texto: &str, e: Estilo, color: Color, c: Caja, alinear: Alinear) {
        if self.w.fondo == Relleno::Nada {
            let baja = Caja { y: c.y + (e.tam * 0.05).clamp(1.0, 3.0), ..c };
            self.e.textos.en_caja(self.l, texto, e, Color::nuevo(0, 0, 0, 120), baja, alinear);
        }
        self.e.textos.en_caja(self.l, texto, e, color, c, alinear);
    }

    fn sensible(&mut self, t: Toque, c: Caja) {
        if !self.e.de_muestra {
            self.zonas.push((t, c));
        }
    }

    fn encima(&self, t: &Toque) -> bool {
        self.e.encima == Some(t)
    }

    fn pieza(&mut self, i: usize, p: &Pieza, c: Caja) {
        let (u, color, d) = (self.u, self.tinta(p.color), self.e.datos);
        match p.tipo {
            Tipo::Texto => self.texto(p, c, color),
            Tipo::Barra => {
                let v = d.numero(&p.dice).unwrap_or(0.0) / 100.0;
                if p.es("partida") {
                    let paso = (c.h * 1.5).max(5.0 * u);
                    let n = ((c.w + paso * 0.3) / paso).floor().max(1.0);
                    for k in 0..n as i32 {
                        let trozo = Caja::nueva(c.x + k as f32 * c.w / n, c.y, c.w / n - paso * 0.25, c.h);
                        let lleno = (k as f32 + 0.5) / n <= v;
                        self.l.caja(trozo, 2.0 * u, if lleno { color } else { self.tema.carril });
                    }
                } else {
                    let r = c.h / 2.0;
                    self.l.caja(c, r, self.tema.carril);
                    if v > 0.0 {
                        self.l.caja(Caja { w: (c.w * v).max(c.h.min(c.w)), ..c }, r, color);
                    }
                }
            }
            Tipo::Anillo => {
                let v = d.numero(&p.dice).unwrap_or(0.0) / 100.0;
                let grosor = (p.tamano * u).min(c.w.min(c.h) / 2.0);
                let (centro, r) = ((c.x + c.w / 2.0, c.y + c.h / 2.0), (c.w.min(c.h) - grosor) / 2.0);
                let (desde, total) = if p.es("medio") { (0.625, 0.75) } else { (0.0, 1.0) };
                self.l.anillo(centro, r, grosor, desde, total, self.tema.carril);
                self.l.anillo(centro, r, grosor, desde, total * v.max(0.002), color);
            }
            Tipo::Grafico => self.grafico(p, c, color),
            Tipo::Imagen => self.imagen(p, c),
            Tipo::Forma => {
                let r = (p.tamano * u).min(c.w.min(c.h) / 2.0);
                let c = Caja::nueva(c.x.round(), c.y.round(), c.w.round().max(1.0), c.h.round().max(1.0));
                if p.es("borde") {
                    self.l.borde(c, r, (1.6 * u).max(1.0), color);
                } else {
                    self.l.caja(c, r, color);
                }
            }
            Tipo::Reloj => self.agujas(p, c, color),
            Tipo::Calendario => self.calendario(p, c, color),
            Tipo::Clima => {
                let (codigo, de_dia) = d.clima.as_ref().map_or((3, true), |k| (k.codigo, k.de_dia));
                trazos::dibujar(self.l, Icono::Clima { codigo, de_dia }, c, self.tema.texto, &self.tema);
            }
            Tipo::Pronostico => self.pronostico(p, c, color),
            Tipo::Espectro => self.ondas(p, c, color),
            Tipo::Boton => {
                let mut que = ACCIONES.iter().find(|a| a.0 == p.dice).map_or(Icono::Boton, |a| a.2);
                if p.dice == "pausa" && !d.musica.as_ref().is_some_and(|m| m.sonando) {
                    que = Icono::Seguir;
                }
                let toque = Toque::Boton(p.dice.clone());
                let (lado, encima) = (c.w.min(c.h), self.encima(&toque));
                let redondo = Caja::nueva(c.x + (c.w - lado) / 2.0, c.y + (c.h - lado) / 2.0, lado, lado);
                if encima || p.es("redondo") {
                    self.l.caja(redondo, lado / 2.0, if encima { self.tema.carril.hacia(color, 0.3) } else { self.tema.carril });
                }
                trazos::dibujar(self.l, que, redondo.hacia_adentro(lado * 0.24), color, &self.tema);
                self.sensible(toque, c);
            }
            Tipo::Nota => {
                let e = self.estilo(p.tamano, if p.es("fuerte") { FUERTE } else { NORMAL });
                let vacia = p.dice.trim().is_empty();
                let texto = if vacia { tr("Haz clic para escribir") } else { &p.dice };
                self.e.textos.parrafo_en(self.l, texto, e, if vacia { self.tema.suave } else { color }, c, p.alinear, self.e.bajada);
                self.sensible(Toque::Nota(i), c);
            }
            Tipo::Tareas => self.tareas(i, p, c, color),
            Tipo::Accesos => self.accesos(p, c, color),
        }
    }

    fn texto(&mut self, p: &Pieza, c: Caja, color: Color) {
        let (datos, vacios) = (Cell::new(0), Cell::new(0));
        let texto = expandir(&p.dice, |clave| {
            let v = match clave {
                // Una cifra creíble para el widget del dólar, que en cada idioma muestra otra moneda.
                "dato" if !self.e.con_fuentes => Some(tr("1.004 [de muestra]").into()),
                _ => self.w.valor(self.e.datos, clave),
            };
            datos.set(datos.get() + v.is_some() as u32);
            vacios.set(vacios.get() + v.as_ref().is_some_and(String::is_empty) as u32);
            v
        });
        // Si ninguno de sus datos tiene algo que decir, lo que los une tampoco: "{va} / {dura}" dejaría un "/".
        if datos.get() > 0 && datos == vacios {
            return;
        }
        let peso = if p.es("fuerte") {
            FUERTE
        } else if p.es("fina") {
            FINO
        } else {
            NORMAL
        };
        let mut e = self.estilo(p.tamano, peso);
        if p.es("parrafo") {
            return self.e.textos.parrafo_en(self.l, &texto, e, color, c, p.alinear, 0);
        }
        let lineas: Vec<&str> = texto.lines().take(60).collect();
        // Las cifras grandes se achican un poco antes que cortarse.
        let w = lineas.iter().map(|l| self.e.textos.ancho(l, e)).fold(0.0, f32::max);
        if p.tamano >= 18.0 && w > c.w {
            e.tam *= (c.w / w).max(0.55);
        }
        // Si lleva varias líneas, lo que va al centro de su lugar es el grupo.
        let paso = self.e.textos.paso(e);
        let arriba = c.y + (c.h - paso * lineas.len() as f32) / 2.0;
        for (i, linea) in lineas.iter().enumerate() {
            self.linea(linea, e, color, Caja::nueva(c.x, arriba + paso * i as f32, c.w, paso), p.alinear);
        }
    }

    fn grafico(&mut self, p: &Pieza, c: Caja, color: Color) {
        let h = self.e.datos.historia(&p.dice);
        let n = crate::datos::HISTORIA as f32;
        if p.es("barras") {
            let paso = c.w / n;
            for (i, v) in h.iter().enumerate() {
                let alto = (v * c.h).max(self.u);
                let x = c.x + c.w - (h.len() - i) as f32 * paso;
                self.l.caja(Caja::nueva(x, c.y + c.h - alto, paso * 0.66, alto), paso * 0.33, color);
            }
            return;
        }
        // Lo más nuevo queda a la derecha.
        let grosor = p.tamano * self.u;
        let alto = c.h - grosor;
        let puntos: Vec<(f32, f32)> =
            h.iter().enumerate().map(|(i, v)| (c.x + c.w - (h.len() - 1 - i) as f32 * c.w / (n - 1.0), c.y + grosor / 2.0 + alto * (1.0 - v))).collect();
        if p.es("relleno") {
            self.l.area(&puntos, c.y + c.h, color.al(0.38));
        }
        self.l.trazo(&puntos, grosor, color);
        self.l.caja(Caja::nueva(c.x, c.y + c.h - self.u.max(1.0), c.w, self.u.max(1.0)), 0.0, self.tema.carril);
    }

    fn imagen(&mut self, p: &Pieza, c: Caja) {
        let r = p.tamano * self.u;
        let c = Caja::nueva(c.x.round(), c.y.round(), c.w.round(), c.h.round());
        if p.dice == "{caratula}" {
            let d = self.e.datos;
            return portada::dibujar(self.l, c, d.musica.as_ref(), r, d.icono_reproductor, p.es("entera"), &self.tema);
        }
        if !p.dice.is_empty() {
            let que = if p.es("entera") { Que::Entera(p.dice.clone()) } else { Que::Cubrir(p.dice.clone()) };
            match vistas::pedir(que, c.w as i32, c.h as i32) {
                Some(Some(i)) => {
                    let (x, y) = (c.x + (c.w - i.ancho as f32) / 2.0, c.y + (c.h - i.alto as f32) / 2.0);
                    return self.l.imagen_redonda(x.round() as i32, y.round() as i32, &i, r);
                }
                Some(None) => {}
                None => return self.l.caja(c, r, self.tema.carril),
            }
        }
        self.l.caja(c, r, self.tema.carril);
        let lado = c.w.min(c.h) * 0.36;
        let centro = Caja::nueva(c.x + (c.w - lado) / 2.0, c.y + (c.h - lado) / 2.0, lado, lado);
        trazos::dibujar(self.l, Icono::Imagen, centro, self.tema.suave, &self.tema);
        if p.dice.is_empty() && !self.e.de_muestra {
            let abajo = Caja::nueva(c.x, centro.y + lado + 4.0 * self.u, c.w, 22.0 * self.u);
            let e = self.estilo(12.0, NORMAL);
            self.linea(tr("Clic derecho para elegir la foto"), e, self.tema.suave, abajo, Alinear::Centro);
        }
    }

    fn agujas(&mut self, p: &Pieza, c: Caja, color: Color) {
        let (t, u) = (&self.e.datos.t, self.u);
        let r = c.w.min(c.h) / 2.0;
        let centro = (c.x + c.w / 2.0, c.y + c.h / 2.0);
        let en = |vuelta: f32, largo: f32| {
            let (sen, cos) = (vuelta * std::f32::consts::TAU).sin_cos();
            (centro.0 + sen * largo, centro.1 - cos * largo)
        };
        for i in 0..12 {
            let lugar = i as f32 / 12.0;
            let cuarto = i % 3 == 0;
            if p.es("numeros") {
                let n = if i == 0 { 12 } else { i }.to_string();
                let e = self.estilo(r / u * if cuarto { 0.2 } else { 0.16 }, if cuarto { FUERTE } else { NORMAL });
                let (x, y) = en(lugar, r * 0.84);
                let caja = Caja::nueva(x - r * 0.2, y - r * 0.15, r * 0.4, r * 0.3);
                self.linea(&n, e, if cuarto { color } else { self.tema.suave }, caja, Alinear::Centro);
            } else if p.es("puntos") {
                self.l.disco(en(lugar, r * 0.92), r * if cuarto { 0.032 } else { 0.02 }, if cuarto { color } else { self.tema.suave });
            } else if cuarto {
                self.l.linea(en(lugar, r * 0.86), en(lugar, r * 0.95), r * 0.03, self.tema.suave);
            }
        }
        let (h, m, s) = (t.wHour as f32, t.wMinute as f32, t.wSecond as f32);
        let g = p.tamano * u;
        self.l.linea(centro, en((h % 12.0 + m / 60.0) / 12.0, r * 0.48), g * 1.9, color);
        self.l.linea(centro, en((m + s / 60.0) / 60.0, r * 0.72), g * 1.3, color);
        self.l.linea(en(s / 60.0 + 0.5, r * 0.14), en(s / 60.0, r * 0.78), g * 0.55, self.tema.acento);
        self.l.disco(centro, g * 1.5, self.tema.acento);
        self.l.disco(centro, g * 0.6, self.tema.fondo_al(1.0));
    }

    fn calendario(&mut self, p: &Pieza, c: Caja, color: Color) {
        let t = &self.e.datos.t;
        let meses = t.wYear as i32 * 12 + t.wMonth as i32 - 1 + self.e.mes;
        let (anio, mes) = (meses.div_euclid(12), meses.rem_euclid(12) + 1);
        let (normal, fuerte) = (self.estilo(p.tamano, NORMAL), self.estilo(p.tamano, FUERTE));
        let fila = c.h / 8.0;

        let nombre = reloj::mes(mes as u16);
        let arriba = Caja { h: fila * 1.1, ..c };
        let (e, sitio) = (Estilo { tam: fuerte.tam * 1.12, ..fuerte }, Caja { x: c.x + 6.0 * self.u, w: c.w - 6.0 * self.u - fila * 2.2, ..arriba });
        // Si es muy angosto, el mes va abreviado.
        let titulo = |largo: usize| format!("{}{} {anio}", nombre[..1].to_uppercase(), &nombre[1..largo]);
        let cabe = self.e.textos.ancho(&titulo(nombre.len()), e) <= sitio.w;
        self.linea(&titulo(if cabe { nombre.len() } else { 3 }), e, color, sitio, Alinear::Izquierda);
        for (paso, k) in [(-1, 2.0), (1, 1.0)] {
            let lado = fila * 1.05;
            let b = Caja::nueva(c.x + c.w - lado * k, c.y + (arriba.h - lado) / 2.0, lado, lado);
            let toque = Toque::Mes(paso);
            if self.encima(&toque) {
                self.l.caja(b, lado / 2.0, self.tema.carril);
            }
            let (cx, cy, g) = (b.x + lado / 2.0, b.y + lado / 2.0, lado * 0.13);
            let d = paso as f32;
            self.l.trazo(
                &[(cx - g * 0.7 * d, cy - 1.6 * g), (cx + g * 0.9 * d, cy), (cx - g * 0.7 * d, cy + 1.6 * g)],
                (1.5 * self.u).max(1.0),
                self.tema.suave,
            );
            self.sensible(toque, b);
        }

        let desde_domingo = p.es("domingo");
        let ancho = c.w / 7.0;
        let sitio = |col: i32, f: f32| Caja::nueva(c.x + col as f32 * ancho, c.y + fila * (1.2 + f), ancho, fila);
        for col in 0..7 {
            let inicial = reloj::inicial((col + if desde_domingo { 0 } else { 1 }) as usize);
            self.linea(inicial, Estilo { tam: normal.tam * 0.86, ..normal }, self.tema.suave, sitio(col, 0.0), Alinear::Centro);
        }
        let primero = reloj::dia_absoluto(anio, mes, 1);
        let semana = (primero + 3).rem_euclid(7); // 0 es domingo
        let hueco = if desde_domingo { semana } else { (semana + 6) % 7 };
        let hoy = reloj::dia_absoluto(t.wYear as i32, t.wMonth as i32, t.wDay as i32);
        for dia in 1..=reloj::dias_del_mes(anio, mes) {
            let lugar = hueco + dia - 1;
            let s = sitio(lugar % 7, 1.0 + (lugar / 7) as f32);
            let es_hoy = primero + dia - 1 == hoy;
            if es_hoy {
                self.l.disco((s.x + s.w / 2.0, s.y + s.h / 2.0), s.h.min(s.w) * 0.5, self.tema.acento);
            }
            let tono = if es_hoy { sobre(self.tema.acento) } else { color };
            self.linea(&dia.to_string(), if es_hoy { fuerte } else { normal }, tono, s, Alinear::Centro);
        }
    }

    fn pronostico(&mut self, p: &Pieza, c: Caja, color: Color) {
        let n = if p.es("tres") { 3 } else { 5 };
        let dias = self.e.datos.clima.as_ref().map(|k| k.dias.as_slice()).unwrap_or_default();
        // Hoy ya se ve en lo demás: se parte por mañana.
        for (i, d) in dias.iter().skip(1).take(n).enumerate() {
            let x = c.x + c.w * i as f32 / n as f32;
            let s = Caja { x, w: c.w / n as f32, ..c };
            let mut e = self.estilo(p.tamano, NORMAL);
            let texto = format!("{}° / {}°", d.maxima.round() as i32, d.minima.round() as i32);
            // Las temperaturas de un día no se pueden montar en las del siguiente.
            e.tam *= ((s.w - 6.0 * self.u) / self.e.textos.ancho(&texto, e)).clamp(0.4, 1.0);
            let letra = c.h * 0.24;
            self.linea(reloj::dia_corto(d.dia), e, self.tema.suave, Caja { h: letra, ..s }, Alinear::Centro);
            let lado = (c.h * 0.44).min(s.w);
            let icono = Caja::nueva(s.x + (s.w - lado) / 2.0, c.y + letra + c.h * 0.02, lado, lado);
            trazos::dibujar(self.l, Icono::Clima { codigo: d.codigo, de_dia: true }, icono, color, &self.tema);
            self.linea(&texto, e, color, Caja { y: c.y + c.h - letra, h: letra, ..s }, Alinear::Centro);
        }
        if dias.is_empty() {
            let e = self.estilo(p.tamano, NORMAL);
            self.linea(self.e.datos.sin_clima, e, self.tema.suave, c, Alinear::Centro);
        }
    }

    fn ondas(&mut self, p: &Pieza, c: Caja, color: Color) {
        let niveles = if self.e.de_muestra {
            std::array::from_fn(|i| {
                let x = i as f32;
                (0.42 + 0.3 * (x * 0.55).sin() + 0.24 * (x * 1.7 + 1.0).sin()).clamp(0.06, 1.0) * (1.0 - 0.008 * x)
            })
        } else {
            espectro::niveles()
        };
        let hueco = p.tamano * self.u;
        let n = ((c.w + hueco) / (hueco + 3.0 * self.u)).floor().clamp(4.0, BANDAS as f32) as usize;
        // Si caben menos barras que bandas, cada una lleva la más alta de las suyas.
        let nivel = |i: usize| niveles[i * BANDAS / n..((i + 1) * BANDAS / n).max(i * BANDAS / n + 1)].iter().copied().fold(0.0, f32::max);
        if p.es("onda") {
            let puntos: Vec<(f32, f32)> = (0..n).map(|i| (c.x + c.w * i as f32 / (n - 1) as f32, c.y + c.h * (1.0 - 0.94 * nivel(i)) - self.u)).collect();
            self.l.area(&puntos, c.y + c.h, color.al(0.4));
            self.l.trazo(&puntos, 2.0 * self.u, color);
            return;
        }
        let ancho = (c.w - hueco * (n - 1) as f32) / n as f32;
        for i in 0..n {
            let alto = (c.h * nivel(i)).max(ancho.min(3.0 * self.u));
            let y = if p.es("centro") { c.y + (c.h - alto) / 2.0 } else { c.y + c.h - alto };
            self.l.caja(Caja::nueva(c.x + (ancho + hueco) * i as f32, y, ancho, alto), ancho / 2.0, color);
        }
    }

    fn tareas(&mut self, pieza: usize, p: &Pieza, c: Caja, color: Color) {
        let (u, e) = (self.u, self.estilo(p.tamano, if p.es("fuerte") { FUERTE } else { NORMAL }));
        let fila = fila_de_tarea(p, u);
        self.l.limitar(Some(c));
        let lista = widgets::tareas(&p.dice);
        let caben = tareas_que_caben(p, u);
        let saltar = self.e.bajada.min(lista.len().saturating_sub(caben));
        for (n, (i, (hecha, texto))) in lista.iter().enumerate().skip(saltar).take(caben).enumerate() {
            let s = Caja { y: c.y + fila * n as f32, h: fila, ..c };
            let (marcar, quitar) = (Toque::Tarea(pieza, i), Toque::QuitarTarea(pieza, i));
            let con_mouse = self.encima(&marcar) || self.encima(&quitar);
            let (r, cy) = (p.tamano * 0.56 * u, s.y + fila / 2.0);
            let centro = (c.x + r + u, cy);
            if *hecha {
                self.l.disco(centro, r, self.tema.acento);
                let v = |x: f32, y: f32| (centro.0 + x * r, centro.1 + y * r);
                self.l.trazo(&[v(-0.42, 0.04), v(-0.1, 0.36), v(0.46, -0.34)], 1.6 * u, sobre(self.tema.acento));
            } else {
                self.l.anillo(centro, r - 0.7 * u, 1.4 * u, 0.0, 1.0, if con_mouse { self.tema.acento } else { self.tema.suave });
            }
            let x = c.x + 2.0 * r + 10.0 * u;
            let letras = Caja::nueva(x, s.y, c.x + c.w - x - if con_mouse { fila } else { 0.0 }, fila);
            self.linea(texto, e, if *hecha { self.tema.suave } else { color }, letras, Alinear::Izquierda);
            self.sensible(marcar, s);
            if con_mouse {
                let b = Caja::nueva(c.x + c.w - fila, s.y, fila, fila);
                let tono = if self.encima(&quitar) { self.tema.alerta } else { self.tema.suave };
                trazos::dibujar(self.l, Icono::Quitar, b.hacia_adentro(fila * 0.28), tono, &self.tema);
                self.sensible(quitar, b);
            }
        }
        self.l.limitar(None);
        let toque = Toque::AgregarTarea(pieza);
        let s = Caja { y: c.y + c.h - fila, h: fila, ..c };
        let tono = if self.encima(&toque) { self.tema.acento } else { self.tema.suave };
        let lado = p.tamano * 1.12 * u;
        trazos::dibujar(self.l, Icono::Mas, Caja::nueva(c.x + u, s.y + (fila - lado) / 2.0, lado, lado), tono, &self.tema);
        let x = c.x + lado + 11.0 * u;
        let abajo = Caja::nueva(x, s.y, c.x + c.w - x, fila);
        let (normal, chica) = (Estilo { peso: NORMAL, ..e }, Estilo { peso: NORMAL, tam: e.tam * 0.86, ..e });
        self.linea(tr("Agregar"), normal, tono, abajo, Alinear::Izquierda);
        let faltan = lista.len().saturating_sub(caben);
        if faltan > 0 {
            // Se baja con la rueda del mouse.
            let cuantas = if saltar == faltan { faltan } else { faltan - saltar };
            let largo = if saltar == faltan { tr_con("{n} más arriba", &[("n", &cuantas)]) } else { tr_con("{n} más abajo", &[("n", &cuantas)]) };
            let cabe = self.e.textos.ancho(tr("Agregar"), normal) + self.e.textos.ancho(&largo, chica) + 8.0 * u <= abajo.w;
            self.linea(&if cabe { largo } else { format!("+{cuantas}") }, chica, self.tema.suave, abajo, Alinear::Derecha);
        }
        self.sensible(toque, s);
    }

    fn accesos(&mut self, p: &Pieza, c: Caja, color: Color) {
        let (u, con_nombre) = (self.u, p.es("nombres"));
        let lista = widgets::accesos(&p.dice);
        if lista.is_empty() {
            let e = self.estilo(13.0, NORMAL);
            return self.linea(tr("Agrega tus accesos en los ajustes"), e, self.tema.suave, c, Alinear::Centro);
        }
        let icono = (p.tamano * u).round();
        let (minimo, alto) = widgets::celda_de_acceso(p);
        let (minimo, alto) = (minimo * u, alto * u);
        let columnas = ((c.w / minimo).floor() as usize).clamp(1, lista.len());
        let ancho = c.w / columnas as f32;
        for (i, acceso) in lista.iter().enumerate() {
            let s = Caja::nueva(c.x + ancho * (i % columnas) as f32, c.y + alto * (i / columnas) as f32, ancho, alto);
            if s.y + s.h > c.y + c.h + 2.0 * u {
                break;
            }
            let toque = Toque::Acceso(acceso.ruta.clone());
            if self.encima(&toque) {
                self.l.caja(s.hacia_adentro(u), 10.0 * u, self.tema.realce);
            }
            let (x, y) = ((s.x + (ancho - icono) / 2.0).round(), (s.y + 6.0 * u).round());
            let sitio = Caja::nueva(x, y, icono, icono);
            // En la galería no se pide nada a internet: todavía nadie puso ese widget.
            match vistas::de_acceso(acceso, self.e.con_fuentes, icono as i32) {
                Some(Some(i)) => self.l.imagen(x as i32, y as i32, &i),
                Some(None) => inicial(self.l, self.e.textos, &acceso.nombre, sitio, self.letra, self.tema.acento),
                None => {}
            }
            if con_nombre {
                let e = self.estilo(11.5, NORMAL);
                let abajo = Caja::nueva(s.x + 3.0 * u, y + icono + 2.0 * u, ancho - 6.0 * u, 18.0 * u);
                self.linea(&acceso.nombre, e, color, abajo, Alinear::Centro);
            }
            self.sensible(toque, s);
        }
    }
}

/// El alto de cada tarea en la pantalla.
fn fila_de_tarea(p: &Pieza, u: f32) -> f32 {
    (p.tamano * 2.0 * u).round().max(1.0)
}

/// El último lugar queda para agregar otra.
fn tareas_que_caben(p: &Pieza, u: f32) -> usize {
    let fila = fila_de_tarea(p, u);
    ((p.c.h * u - fila + 1.0) / fila).max(0.0) as usize
}

/// Cuántas líneas de una lista o de una nota no se alcanzan a ver, y se pueden bajar con la rueda.
pub fn por_bajar(w: &Widget, p: &Pieza, textos: &Textos, u: f32) -> usize {
    match p.tipo {
        Tipo::Tareas => widgets::tareas(&p.dice).len().saturating_sub(tareas_que_caben(p, u)),
        Tipo::Nota => {
            let e = Estilo { tam: p.tamano * u, peso: if p.es("fuerte") { FUERTE } else { NORMAL }, letra: textos.letra(&w.letra) };
            textos.partir(&p.dice, e, p.c.w * u).len().saturating_sub(textos.caben(e, p.c.h * u))
        }
        _ => 0,
    }
}

/// Lo que no tiene ninguna imagen lleva su inicial.
pub fn inicial(l: &mut Lienzo, textos: &Textos, nombre: &str, c: Caja, letra: u8, color: Color) {
    let centro = c.hacia_adentro(c.w * 0.08);
    l.caja(centro, c.w * 0.24, color);
    let inicial: String = nombre.chars().next().unwrap_or('?').to_uppercase().collect();
    textos.en_caja(l, &inicial, Estilo { tam: c.w * 0.44, peso: FUERTE, letra }, sobre(color), centro, Alinear::Centro);
}

/// Blanco o negro, lo que se lea mejor encima de un color.
pub fn sobre(c: Color) -> Color {
    if c.claridad() > 0.58 { Color::nuevo(22, 22, 26, 255) } else { Color::nuevo(255, 255, 255, 255) }
}
