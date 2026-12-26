// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Los controles de la ventana de ajustes: interruptores, deslizadores, opciones, colores y campos.
//!
//! No guardan nada: cada vez se dibujan con el valor que corresponde y anotan qué lugar de la
//! ventana es cada uno. Las medidas van sin escala.

use crate::ajustes::{Ajustes, Num, Op, Si};
use crate::fondos::Fondo;
use crate::idioma::{self, Idioma, tr};
use crate::lienzo::{Caja, Color, Imagen, Lienzo};
use crate::pintar_widget::sobre;
use crate::reloj;
use crate::tema::Tema;
use crate::texto::{Alinear, Estilo, Textos};
use crate::trazos::{self, Icono};
use crate::widgets::Tipo;

pub const FILA: f32 = 44.0;
/// Lo que se abre para elegir un color.
const SELECTOR: f32 = 176.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pestana {
    Apariencia,
    Barra,
    Dock,
    Widgets,
    Fondo,
    General,
}

/// De dónde vienen los fondos que se están viendo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Origen {
    Animados,
    Archivos,
    WallpaperEngine,
}

/// Lo que se hace fuera de esta ventana.
#[derive(Clone, PartialEq, Debug)]
pub enum Accion {
    IniciarConWindows,
    TraerDeSeelen,
    CompararRam,
    AgregarFondo,
    PausarMotor,
    SeguirMotor,
    GuardarEstilo,
    CargarEstilo,
    Restablecer,
    ElegirImagen,
    AgregarAcceso,
    AgregarCarpeta,
    /// Elegir otra imagen para una app del dock, o para uno de los accesos de un widget.
    ImagenDeApp(String),
    ImagenDeAcceso(usize),
    /// Una de las páginas de esta app en internet.
    AbrirPagina(&'static str),
    CerrarApp,
}

/// Qué color se está cambiando.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CualColor {
    Acento,
    Barras,
    FondoWidget,
    AcentoWidget,
    Pieza,
}

/// Qué texto se está escribiendo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CualTexto {
    Ciudad,
    Modulo(usize, usize),
    Color(CualColor),
    Nombre,
    Cuando,
    Fuente,
    Ruta,
    Dice,
    /// Una página web para los accesos directos.
    Pagina,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CualLetra {
    App,
    Widget,
}

/// Las cifras de un widget y de sus piezas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Medida {
    Tamano,
    Ancho,
    Alto,
    Transparencia,
    Esquinas,
    Cada,
    PiezaX,
    PiezaY,
    PiezaAncho,
    PiezaAlto,
    PiezaTamano,
}

/// Lo que se puede tocar.
#[derive(Clone, PartialEq, Debug)]
pub enum Control {
    Pestana(Pestana),
    Volver,
    Deshacer,
    Rehacer,
    Si(Si),
    Num(Num),
    Op(Op, &'static str),
    AbrirColor(CualColor),
    Color(CualColor, Option<Color>),
    /// El cuadro donde se elige la viveza y el brillo.
    Cuadro(CualColor),
    Tono(CualColor),
    Campo(CualTexto),
    /// Escribe `{dato}` en el campo.
    Insertar(CualTexto, &'static str),
    MasDatos,
    AbrirLetras(CualLetra),
    Letra(CualLetra, String),
    Estilo(usize),
    Modulo(usize, usize),
    QuitarModulo(usize, usize),
    AgregarModulo(usize),
    Origen(Origen),
    Fondo(Fondo),
    Paleta(usize),
    Accion(Accion),
    // Widgets
    AgregarWidget(usize),
    AbrirWidget(u32),
    QuitarWidget(u32),
    DuplicarWidget(u32),
    Medida(Medida),
    FondoWidget(u8),
    Borde,
    Encima,
    AgregarPieza(Tipo),
    Pieza(usize),
    /// La esquina que cambia el tamaño de la pieza elegida.
    Manija,
    /// El espacio vacío del editor.
    Tablero,
    QuitarPieza,
    DuplicarPieza,
    AlFrente,
    EstiloPieza(u8),
    AlinearPieza(Alinear),
    TintaPieza(u8),
    DicePieza(String),
    QuitarAcceso(usize),
    // Volver a la imagen de siempre.
    SuImagen(String),
    SuImagenDeAcceso(usize),
}

impl Control {
    /// Los que se manejan arrastrando.
    pub fn se_arrastra(&self) -> bool {
        matches!(self, Control::Num(_) | Control::Medida(_) | Control::Cuadro(_) | Control::Tono(_) | Control::Modulo(..) | Control::Pieza(_) | Control::Manija)
    }
}

/// Una fila de una tarjeta de ajustes.
pub enum Fila<'a> {
    Si(Si),
    Num(Num),
    Op(Op),
    Interruptor(&'a str, bool, Control),
    Deslizador {
        texto: &'a str,
        valor: f32,
        min: f32,
        max: f32,
        unidad: &'a str,
        control: Control,
    },
    Opciones(&'a str, Vec<(String, bool, Control)>),
    /// `automatico` es el nombre de la opción de no elegir ninguno.
    Color {
        texto: &'a str,
        valor: Option<Color>,
        cual: CualColor,
        automatico: Option<&'a str>,
    },
    Campo {
        texto: &'a str,
        valor: String,
        cual: CualTexto,
        pista: &'a str,
    },
    /// Un campo alto, con los datos que se pueden insertar.
    Parrafo {
        texto: &'a str,
        valor: String,
        cual: CualTexto,
        pista: &'a str,
        datos: bool,
    },
    Letra(&'a str, String, CualLetra),
    Botones(Vec<(&'a str, Option<Icono>, Control)>),
    Nota(&'a str),
}

pub struct Ui<'a> {
    pub l: &'a mut Lienzo,
    pub t: &'a Textos,
    pub tema: &'a Tema,
    pub a: &'a Ajustes,
    pub s: f32,
    /// La columna donde se va dibujando, y por dónde va.
    pub x: f32,
    pub y: f32,
    pub ancho: f32,
    /// Lo que miden los deslizadores de la tarjeta que se está dibujando.
    pub largo: f32,
    /// Lo que quede fuera de aquí no se ve ni se toca.
    pub corte: Option<Caja>,
    pub zonas: Vec<(Caja, Control)>,
    pub encima: Option<Control>,
    pub color_abierto: Option<CualColor>,
    pub todos_los_datos: bool,
    /// El campo donde se está escribiendo, y dónde quedó.
    pub escribiendo: Option<CualTexto>,
    pub lugar_del_campo: Option<(Caja, bool)>,
    /// Todos los campos de la página.
    pub campos: Vec<Sitio>,
}

/// Un campo completo, aunque el borde de la página lo corte.
pub struct Sitio {
    pub cual: CualTexto,
    pub caja: Caja,
    /// Lleva varias líneas.
    pub alto: bool,
    pub corte: Option<Caja>,
}

impl Sitio {
    /// Cuánto hay que correrlo hacia abajo para que se vea entero.
    pub fn falta(&self) -> f32 {
        let Some(k) = self.corte else { return 0.0 };
        let (arriba, abajo) = (k.y - self.caja.y, self.caja.y + self.caja.h - k.y - k.h);
        if arriba > 0.0 { arriba } else { -abajo.max(0.0) }
    }
}

/// Los nombres de las opciones de un ajuste. Las formas de la fecha se muestran con la de hoy.
fn nombres_de(o: Op) -> Vec<String> {
    let hoy = reloj::ahora();
    let nombre = |(clave, nombre): &(&str, &str)| if o == Op::Fecha && *clave != "nada" { reloj::fecha(&hoy, clave) } else { tr(nombre).to_string() };
    o.dato().opciones.iter().map(nombre).collect()
}

/// En la barra el texto va en una sola línea; en un widget puede llevar varias.
fn alto_del_parrafo(cual: CualTexto) -> f32 {
    if matches!(cual, CualTexto::Modulo(..)) { 36.0 } else { 88.0 }
}

impl Ui<'_> {
    pub fn c(&self, x: f32, y: f32, w: f32, h: f32) -> Caja {
        let s = self.s;
        Caja::nueva((x * s).round(), (y * s).round(), (w * s).round(), (h * s).round())
    }

    pub fn zona(&mut self, c: Caja, control: Control) {
        let c = match self.corte {
            None => c,
            Some(k) => {
                let (x, y) = (c.x.max(k.x), c.y.max(k.y));
                Caja::nueva(x, y, (c.x + c.w).min(k.x + k.w) - x, (c.y + c.h).min(k.y + k.h) - y)
            }
        };
        if c.w > 0.0 && c.h > 0.0 {
            self.zonas.push((c, control));
        }
    }

    /// Desde aquí, lo que se dibuje queda dentro de esta caja.
    pub fn cortar(&mut self, c: Option<Caja>) {
        self.corte = c;
        self.l.limitar(c);
    }

    pub fn es_encima(&self, c: &Control) -> bool {
        self.encima.as_ref() == Some(c)
    }

    /// Una línea de texto centrada en la altura `y`.
    pub fn texto(&mut self, texto: &str, x: f32, y: f32, e: Estilo, color: Color, ancho: f32) {
        let e = Estilo { tam: e.tam * self.s, ..e };
        self.t.linea(self.l, texto, e, color, x * self.s, self.t.base(y * self.s, e), ancho * self.s);
    }

    pub fn ancho_texto(&self, texto: &str, e: Estilo) -> f32 {
        self.t.ancho(texto, Estilo { tam: e.tam * self.s, ..e }) / self.s
    }

    pub fn icono(&mut self, que: Icono, x: f32, y: f32, lado: f32, color: Color) {
        let c = Caja::nueva(x * self.s, y * self.s, lado * self.s, lado * self.s);
        trazos::dibujar(self.l, que, c, color, self.tema);
    }

    /// Una imagen al centro de un cuadrado. Si calza casi justa va tal cual, que es más nítido.
    pub fn imagen(&mut self, i: &Imagen, x: f32, y: f32, lado: f32) {
        let c = self.c(x, y, lado, lado);
        if (i.ancho as f32) <= c.w && i.ancho as f32 > c.w * 0.72 {
            self.l.imagen((c.x + (c.w - i.ancho as f32) / 2.0) as i32, (c.y + (c.h - i.alto as f32) / 2.0) as i32, i);
        } else {
            self.l.imagen_en(c, i, 0.0);
        }
    }

    // ---- Títulos ----

    pub fn titulo(&mut self, texto: &str) {
        self.texto(texto, self.x, self.y + 14.0, Estilo::fuerte(21.0), self.tema.texto, self.ancho);
        self.y += 40.0;
    }

    pub fn seccion(&mut self, texto: &str) {
        self.y += 14.0;
        self.texto(texto, self.x, self.y + 10.0, Estilo::fuerte(13.5), self.tema.texto, self.ancho);
        self.y += 28.0;
    }

    pub fn nota(&mut self, texto: &str) {
        let e = Estilo::normal(12.5 * self.s);
        let lineas = self.t.partir(texto, e, self.ancho * self.s);
        for linea in lineas.iter() {
            self.texto(linea, self.x, self.y + 9.0, Estilo::normal(12.5), self.tema.suave, self.ancho);
            self.y += 18.0;
        }
        self.y += 6.0;
    }

    // ---- Tarjetas ----

    fn alto_de(&self, f: &Fila) -> f32 {
        match f {
            Fila::Color { cual, .. } if self.color_abierto == Some(*cual) => FILA + SELECTOR,
            Fila::Op(o) => self.alto_opciones(o.dato().texto(), nombres_de(*o).iter().map(|n| n.as_str())),
            Fila::Opciones(texto, lista) => self.alto_opciones(texto, lista.iter().map(|x| x.0.as_str())),
            Fila::Parrafo { datos, cual, .. } => 46.0 + alto_del_parrafo(*cual) + if *datos { self.alto_datos() + 8.0 } else { 0.0 },
            Fila::Campo { .. } if self.ancho < 420.0 => 72.0,
            Fila::Letra(..) if self.ancho < 420.0 => 72.0,
            Fila::Nota(texto) => {
                let e = Estilo::normal(12.5 * self.s);
                self.t.partir(texto, e, (self.ancho - 32.0) * self.s).len() as f32 * 18.0 + 18.0
            }
            Fila::Botones(lista) => self.acomodar(lista.iter().map(|b| self.ancho_boton(b.0, b.1.is_some())), self.ancho - 32.0, 8.0).1 as f32 * 42.0 + 14.0,
            _ => FILA,
        }
    }

    /// Un grupo de ajustes, uno por fila.
    pub fn tarjeta(&mut self, filas: &[Fila]) {
        // En una columna angosta los deslizadores se achican antes que cortar los rótulos, y todos lo mismo.
        let rotulo = |f: &Fila| match f {
            Fila::Num(n) => self.ancho_texto(n.dato().texto(), Estilo::normal(13.5)),
            Fila::Deslizador { texto, .. } => self.ancho_texto(texto, Estilo::normal(13.5)),
            _ => 0.0,
        };
        let sobra = self.ancho - 92.0 - filas.iter().map(rotulo).fold(0.0, f32::max);
        self.largo = (self.ancho * 0.42).clamp(96.0, 240.0).min(sobra).max(54.0);
        let altos: Vec<f32> = filas.iter().map(|f| self.alto_de(f)).collect();
        let c = self.c(self.x, self.y, self.ancho, altos.iter().sum());
        self.l.caja(c, 9.0 * self.s, self.tema.realce);
        for (i, (f, alto)) in filas.iter().zip(altos).enumerate() {
            if i > 0 {
                let linea = self.c(self.x + 16.0, self.y, self.ancho - 32.0, 1.0);
                self.l.caja(linea, 0.0, self.tema.realce);
            }
            self.fila(f);
            self.y += alto;
        }
        self.y += 10.0;
    }

    fn fila(&mut self, f: &Fila) {
        let a = self.a;
        match f {
            Fila::Si(s) => self.interruptor(s.dato().texto(), a.si(*s), Control::Si(*s)),
            Fila::Num(n) => {
                let d = n.dato();
                self.deslizador(d.texto(), a.num(*n), d.min, d.max, d.unidad, Control::Num(*n));
            }
            Fila::Op(o) => {
                let d = o.dato();
                let lista: Vec<_> =
                    d.opciones.iter().zip(nombres_de(*o)).map(|((clave, _), nombre)| (nombre, a.es(*o, clave), Control::Op(*o, clave))).collect();
                self.opciones(d.texto(), &lista);
            }
            Fila::Interruptor(texto, si, control) => self.interruptor(texto, *si, control.clone()),
            Fila::Deslizador { texto, valor, min, max, unidad, control } => self.deslizador(texto, *valor, *min, *max, unidad, control.clone()),
            Fila::Opciones(texto, lista) => self.opciones(texto, lista),
            Fila::Color { texto, valor, cual, automatico } => self.color(texto, *valor, *cual, *automatico),
            Fila::Campo { texto, valor, cual, pista } => {
                let c = self.sitio_a_la_derecha(texto);
                self.campo(c, valor, *cual, pista, false);
            }
            Fila::Parrafo { texto, valor, cual, pista, datos } => {
                self.rotulo(texto, self.y + 18.0);
                let alto = alto_del_parrafo(*cual);
                self.campo(Caja::nueva(self.x + 16.0, self.y + 34.0, self.ancho - 32.0, alto), valor, *cual, pista, alto > 50.0);
                if *datos {
                    self.datos(*cual, self.y + 44.0 + alto);
                }
            }
            Fila::Letra(texto, nombre, cual) => {
                let c = self.sitio_a_la_derecha(texto);
                let control = Control::AbrirLetras(*cual);
                let caja = self.c(c.x, c.y, c.w, c.h);
                self.l.caja(caja, 7.0 * self.s, if self.es_encima(&control) { self.tema.realce } else { self.tema.carril });
                let e = Estilo { letra: self.t.letra(nombre), ..Estilo::normal(13.5) };
                let como = if *cual == CualLetra::App { tr("La de Windows") } else { tr("La de la app") };
                self.texto(if nombre.is_empty() { como } else { nombre }, c.x + 12.0, c.y + c.h / 2.0, e, self.tema.texto, c.w - 44.0);
                let (px, py) = (c.x + c.w - 18.0, c.y + c.h / 2.0);
                let punta = [(px - 2.0, py - 4.0), (px + 2.0, py), (px - 2.0, py + 4.0)].map(|p| (p.0 * self.s, p.1 * self.s));
                self.l.trazo(&punta, 1.5 * self.s, self.tema.suave);
                self.zona(caja, control);
            }
            Fila::Botones(lista) => {
                let anchos: Vec<f32> = lista.iter().map(|b| self.ancho_boton(b.0, b.1.is_some())).collect();
                let lugares = self.acomodar(anchos.into_iter(), self.ancho - 32.0, 8.0).0;
                for ((texto, icono, control), (bx, linea)) in lista.iter().zip(lugares) {
                    self.boton(texto, *icono, self.x + 16.0 + bx, self.y + 9.0 + 42.0 * linea as f32, control.clone());
                }
            }
            Fila::Nota(texto) => {
                let e = Estilo::normal(12.5 * self.s);
                for (i, linea) in self.t.partir(texto, e, (self.ancho - 32.0) * self.s).iter().enumerate() {
                    self.texto(linea, self.x + 16.0, self.y + 18.0 + 18.0 * i as f32, Estilo::normal(12.5), self.tema.suave, self.ancho - 32.0);
                }
            }
        }
    }

    fn rotulo(&mut self, texto: &str, y: f32) {
        self.texto(texto, self.x + 16.0, y, Estilo::normal(13.5), self.tema.texto, self.ancho - 32.0);
    }

    /// El lugar de un campo o una lista: al lado del rótulo o, en una columna angosta, debajo.
    fn sitio_a_la_derecha(&mut self, texto: &str) -> Caja {
        if self.ancho < 420.0 {
            self.rotulo(texto, self.y + 18.0);
            return Caja::nueva(self.x + 16.0, self.y + 32.0, self.ancho - 32.0, 32.0);
        }
        self.rotulo(texto, self.y + FILA / 2.0);
        let w = self.ancho * 0.52;
        Caja::nueva(self.x + self.ancho - 12.0 - w, self.y + 6.0, w, 32.0)
    }

    fn interruptor(&mut self, texto: &str, si: bool, control: Control) {
        let (tema, s, x, y, ancho) = (self.tema, self.s, self.x, self.y, self.ancho);
        self.texto(texto, x + 16.0, y + FILA / 2.0, Estilo::normal(13.5), tema.texto, ancho - 84.0);
        let c = self.c(x + ancho - 54.0, y + (FILA - 20.0) / 2.0, 38.0, 20.0);
        let toda = self.c(x, y, ancho, FILA);
        let r = c.h / 2.0;
        let bola = if self.es_encima(&control) { 6.6 } else { 6.0 } * s;
        if si {
            self.l.caja(c, r, tema.acento);
            self.l.disco((c.x + c.w - r, c.y + r), bola, sobre(tema.acento));
        } else {
            self.l.caja(c, r, tema.carril);
            self.l.borde(c, r, 1.2 * s, tema.suave);
            self.l.disco((c.x + r, c.y + r), bola, tema.suave);
        }
        self.zona(toda, control);
    }

    fn deslizador(&mut self, texto: &str, valor: f32, min: f32, max: f32, unidad: &str, control: Control) {
        let (tema, s, x, y, ancho) = (self.tema, self.s, self.x, self.y, self.ancho);
        let largo = self.largo;
        self.texto(texto, x + 16.0, y + FILA / 2.0, Estilo::normal(13.5), tema.texto, ancho - largo - 84.0);
        // En español el signo de porcentaje va separado de la cifra. En inglés y en portugués, pegado.
        let unidad = if unidad == " %" && idioma::actual() != Idioma::Es { "%" } else { unidad };
        let cifra = idioma::cifra(format!("{}{unidad}", (valor * 10.0).round() / 10.0));
        let sitio = self.c(x + ancho - 66.0, y, 50.0, FILA);
        self.t.en_caja(self.l, &cifra, Estilo::normal(12.5 * s), tema.suave, sitio, Alinear::Derecha);
        let zona = self.c(x + ancho - 68.0 - largo, y + 6.0, largo, FILA - 12.0);
        let orilla = 8.0 * s;
        let (x0, x1, cy) = (zona.x + orilla, zona.x + zona.w - orilla, zona.y + zona.h / 2.0);
        let px = x0 + (x1 - x0) * ((valor - min) / (max - min)).clamp(0.0, 1.0);
        self.l.caja(Caja::nueva(x0, cy - 2.0 * s, x1 - x0, 4.0 * s), 2.0 * s, tema.carril);
        self.l.caja(Caja::nueva(x0, cy - 2.0 * s, px - x0, 4.0 * s), 2.0 * s, tema.acento);
        let r = if self.es_encima(&control) { 8.5 } else { 7.5 } * s;
        self.l.disco((px, cy), r, tema.texto);
        self.l.disco((px, cy), r * 0.62, tema.acento);
        self.zona(zona, control);
    }

    // ---- Opciones ----

    fn ancho_ficha(&self, texto: &str) -> f32 {
        self.ancho_texto(texto, Estilo::fuerte(12.5)) + 22.0
    }

    /// Reparte cosas de distinto ancho en líneas. Devuelve dónde va cada una y cuántas líneas son.
    fn acomodar(&self, anchos: impl Iterator<Item = f32>, tope: f32, hueco: f32) -> (Vec<(f32, usize)>, usize) {
        let (mut x, mut linea, mut lugares) = (0.0, 0, Vec::new());
        for w in anchos {
            if x > 0.0 && x + w > tope {
                (x, linea) = (0.0, linea + 1);
            }
            lugares.push((x, linea));
            x += w + hueco;
        }
        (lugares, linea + 1)
    }

    fn alto_opciones<'t>(&self, texto: &str, nombres: impl Iterator<Item = &'t str>) -> f32 {
        let anchos: Vec<f32> = nombres.map(|n| self.ancho_ficha(n)).collect();
        let total = anchos.iter().sum::<f32>() + 6.0 * (anchos.len() as f32 - 1.0);
        if total + self.ancho_texto(texto, Estilo::normal(13.5)) + 44.0 <= self.ancho {
            return FILA;
        }
        36.0 + 36.0 * self.acomodar(anchos.into_iter(), self.ancho - 32.0, 6.0).1 as f32 + 4.0
    }

    fn opciones(&mut self, texto: &str, lista: &[(String, bool, Control)]) {
        let en_linea = self.alto_opciones(texto, lista.iter().map(|x| x.0.as_str())) == FILA;
        self.rotulo(texto, self.y + if en_linea { FILA / 2.0 } else { 18.0 });
        let anchos: Vec<f32> = lista.iter().map(|x| self.ancho_ficha(&x.0)).collect();
        let total = anchos.iter().sum::<f32>() + 6.0 * (anchos.len() as f32 - 1.0);
        let (lugares, _) = self.acomodar(anchos.iter().copied(), if en_linea { f32::MAX } else { self.ancho - 32.0 }, 6.0);
        let (x0, y0) = if en_linea { (self.x + self.ancho - 12.0 - total, self.y + 7.0) } else { (self.x + 16.0, self.y + 33.0) };
        for ((nombre, activa, control), (dx, linea)) in lista.iter().zip(lugares) {
            self.ficha(nombre, x0 + dx, y0 + 36.0 * linea as f32, *activa, control.clone());
        }
    }

    /// Un botón chico para elegir entre varios. Devuelve su ancho.
    pub fn ficha(&mut self, texto: &str, x: f32, y: f32, activa: bool, control: Control) -> f32 {
        let (tema, s) = (self.tema, self.s);
        let w = self.ancho_ficha(texto);
        let c = self.c(x, y, w, 30.0);
        let fondo = if activa {
            tema.acento
        } else if self.es_encima(&control) {
            tema.carril.al(tema.carril.a as f32 / 255.0 + 0.08)
        } else {
            tema.carril
        };
        self.l.caja(c, 7.0 * s, fondo);
        let color = if activa { sobre(tema.acento) } else { tema.texto };
        self.t.en_caja(self.l, texto, if activa { Estilo::fuerte(12.5 * s) } else { Estilo::normal(12.5 * s) }, color, c, Alinear::Centro);
        self.zona(c, control);
        w
    }

    // ---- Botones ----

    pub fn ancho_boton(&self, texto: &str, con_icono: bool) -> f32 {
        self.ancho_texto(texto, Estilo::normal(13.0)) + 28.0 + if con_icono { 22.0 } else { 0.0 }
    }

    pub fn boton(&mut self, texto: &str, icono: Option<Icono>, x: f32, y: f32, control: Control) -> f32 {
        let (tema, s) = (self.tema, self.s);
        let w = self.ancho_boton(texto, icono.is_some());
        let c = self.c(x, y, w, 34.0);
        let encima = self.es_encima(&control);
        self.l.caja(c, 7.0 * s, if encima { tema.carril.al(tema.carril.a as f32 / 255.0 + 0.08) } else { tema.carril });
        let mut tx = x + 14.0;
        if let Some(i) = icono {
            self.icono(i, tx - 1.0, y + 9.5, 15.0, tema.texto);
            tx += 22.0;
        }
        self.texto(texto, tx, y + 17.0, Estilo::normal(13.0), tema.texto, w);
        self.zona(c, control);
        w
    }

    /// Un botón que es solo un ícono, con su nombre para saber qué hace.
    pub fn boton_icono(&mut self, icono: Icono, x: f32, y: f32, lado: f32, control: Control) {
        let c = self.c(x, y, lado, lado);
        let encima = self.es_encima(&control);
        if encima {
            self.l.caja(c, 7.0 * self.s, self.tema.carril);
        }
        self.icono(icono, x + lado * 0.24, y + lado * 0.24, lado * 0.52, if encima { self.tema.texto } else { self.tema.suave });
        self.zona(c, control);
    }

    // ---- Campos ----

    /// Un lugar para escribir. Mientras se escribe, encima va el campo de Windows.
    pub fn campo(&mut self, c: Caja, valor: &str, cual: CualTexto, pista: &str, alto: bool) {
        let (tema, s) = (self.tema, self.s);
        let caja = self.c(c.x, c.y, c.w, c.h);
        let control = Control::Campo(cual);
        self.campos.push(Sitio { cual, caja, alto, corte: self.corte });
        self.l.caja(caja, 7.0 * s, tema.carril);
        if self.escribiendo == Some(cual) {
            self.l.borde(caja, 7.0 * s, 1.6 * s, tema.acento);
            let visible = self.corte.is_none_or(|k| caja.y >= k.y - 1.0 && caja.y + caja.h <= k.y + k.h + 1.0);
            self.lugar_del_campo = visible.then_some((caja, alto));
        } else {
            if self.es_encima(&control) {
                self.l.borde(caja, 7.0 * s, s.max(1.0), tema.suave);
            }
            let (texto, color) = if valor.is_empty() { (pista, tema.suave) } else { (valor, tema.texto) };
            let dentro = Caja::nueva(caja.x + 11.0 * s, caja.y + 7.0 * s, caja.w - 22.0 * s, caja.h - 14.0 * s);
            if alto {
                let lineas = self.t.partir(texto, Estilo::normal(13.5 * s), dentro.w);
                for (i, linea) in lineas.iter().take(4).enumerate() {
                    self.texto(linea, c.x + 11.0, c.y + 17.0 + 18.0 * i as f32, Estilo::normal(13.5), color, c.w - 22.0);
                }
            } else {
                self.t.en_caja(self.l, texto, Estilo::normal(13.5 * s), color, dentro, Alinear::Izquierda);
            }
        }
        self.zona(caja, control);
    }

    fn datos_a_la_vista(&self) -> &'static [(&'static str, &'static str)] {
        let todos = &crate::datos::PARA_TEXTO;
        if self.todos_los_datos { todos } else { &todos[..8] }
    }

    fn alto_datos(&self) -> f32 {
        let mas = self.ancho_texto(tr("Ver todos"), Estilo::normal(12.0)).max(self.ancho_texto(tr("Menos"), Estilo::normal(12.0))) + 18.0;
        let anchos = self.datos_a_la_vista().iter().map(|d| self.ancho_texto(tr(d.1), Estilo::normal(12.0)) + 18.0).chain([mas]);
        20.0 + 30.0 * self.acomodar(anchos, self.ancho - 32.0, 5.0).1 as f32
    }

    /// Los datos que se pueden poner dentro de un texto.
    fn datos(&mut self, cual: CualTexto, y: f32) {
        self.texto(tr("Insertar un dato:"), self.x + 16.0, y + 7.0, Estilo::normal(12.0), self.tema.suave, 200.0);
        let lista = self.datos_a_la_vista();
        let ancho_mas = self.ancho_texto(tr("Ver todos"), Estilo::normal(12.0)).max(self.ancho_texto(tr("Menos"), Estilo::normal(12.0))) + 18.0;
        let anchos = lista.iter().map(|d| self.ancho_texto(tr(d.1), Estilo::normal(12.0)) + 18.0).chain([ancho_mas]);
        let lugares = self.acomodar(anchos, self.ancho - 32.0, 5.0).0;
        let mas = if self.todos_los_datos { tr("Menos") } else { tr("Ver todos") };
        let fichas = lista.iter().map(|d| (tr(d.1), Control::Insertar(cual, d.0))).chain([(mas, Control::MasDatos)]);
        for ((nombre, control), (dx, linea)) in fichas.zip(lugares) {
            let es_mas = control == Control::MasDatos;
            let w = self.ancho_texto(nombre, Estilo::normal(12.0)) + 18.0;
            let c = self.c(self.x + 16.0 + dx, y + 18.0 + 30.0 * linea as f32, w, 25.0);
            let encima = self.es_encima(&control);
            if !es_mas || encima {
                self.l.caja(c, 6.0 * self.s, if encima { self.tema.acento.al(0.35) } else { self.tema.carril });
            }
            let color = if es_mas { self.tema.acento } else { self.tema.texto };
            self.t.en_caja(self.l, nombre, Estilo::normal(12.0 * self.s), color, c, Alinear::Centro);
            self.zona(c, control);
        }
    }

    // ---- Colores ----

    fn color(&mut self, texto: &str, valor: Option<Color>, cual: CualColor, automatico: Option<&str>) {
        let (tema, s, x, y, ancho) = (self.tema, self.s, self.x, self.y, self.ancho);
        // El rótulo no se mete debajo de los botones, aunque la columna sea angosta.
        let botones = automatico.map_or(0.0, |nombre| self.ancho_ficha(nombre) + 8.0) + 58.0;
        let (sitio, e) = (ancho - 24.0 - botones, Estilo::normal(13.5));
        // De "Color principal" queda "Color", que se entiende mejor que "Color prin…".
        let texto = if self.ancho_texto(texto, e) <= sitio { texto } else { texto.split(' ').next().unwrap_or(texto) };
        self.texto(texto, x + 16.0, y + FILA / 2.0, e, tema.texto, sitio);
        let control = Control::AbrirColor(cual);
        let boton = self.c(x + ancho - 58.0, y + 8.0, 46.0, 28.0);
        match valor {
            Some(c) => self.l.caja(boton, 7.0 * s, c),
            // Sin color elegido: un arcoíris apagado, para que se note que se puede elegir.
            None => self.l.por_punto(boton, 7.0 * s, |px, _| Color::de_tono(px, 0.45, 0.85)),
        }
        self.l.borde(boton, 7.0 * s, 1.4 * s, if self.es_encima(&control) { tema.texto } else { tema.suave });
        self.zona(boton, control);
        if let Some(nombre) = automatico {
            let w = self.ancho_ficha(nombre);
            self.ficha(nombre, x + ancho - 66.0 - w, y + 7.0, valor.is_none(), Control::Color(cual, None));
        }
        if self.color_abierto != Some(cual) {
            return;
        }

        let actual = valor.unwrap_or(tema.acento);
        let (tono, viveza, brillo) = actual.a_tono();
        let lado = (ancho * 0.44).min(230.0);
        let cuadro = self.c(x + 16.0, y + FILA + 2.0, lado, 126.0);
        self.l.por_punto(cuadro, 7.0 * s, |px, py| Color::de_tono(tono, px, 1.0 - py));
        let marca = (cuadro.x + viveza * cuadro.w, cuadro.y + (1.0 - brillo) * cuadro.h);
        self.l.anillo(marca, 6.5 * s, 2.4 * s, 0.0, 1.0, Color::nuevo(255, 255, 255, 255));
        self.l.anillo(marca, 8.0 * s, 1.0 * s, 0.0, 1.0, Color::nuevo(0, 0, 0, 120));
        self.zona(cuadro, Control::Cuadro(cual));
        let franja = self.c(x + 16.0, y + FILA + 138.0, lado, 16.0);
        self.l.por_punto(franja, 8.0 * s, |px, _| Color::de_tono(px, 0.9, 0.96));
        let marca = (franja.x + tono * franja.w, franja.y + franja.h / 2.0);
        self.l.disco(marca, 9.0 * s, Color::nuevo(255, 255, 255, 255));
        self.l.disco(marca, 6.6 * s, Color::de_tono(tono, 0.9, 0.96));
        self.zona(franja, Control::Tono(cual));

        // Al lado, algunos ya elegidos y el código.
        let x2 = x + 16.0 + lado + 16.0;
        let caben = (((x + ancho - 12.0 - x2) / 32.0).floor() as usize).max(3);
        for (i, codigo) in MUESTRAS.iter().enumerate() {
            let c = Color::nuevo((codigo >> 16) as u8, (codigo >> 8) as u8, *codigo as u8, 255);
            let b = self.c(x2 + 32.0 * (i % caben) as f32, y + FILA + 2.0 + 32.0 * (i / caben) as f32, 26.0, 26.0);
            if b.y + b.h > (y + FILA + 118.0) * s {
                break;
            }
            self.l.caja(b, 13.0 * s, c);
            let control = Control::Color(cual, Some(c));
            if valor == Some(c) || self.es_encima(&control) {
                self.l.borde(b.hacia_adentro(-2.5 * s), 15.0 * s, 1.6 * s, tema.texto);
            }
            self.zona(b, control);
        }
        let campo = Caja::nueva(x2, y + FILA + 128.0, (x + ancho - 12.0 - x2).min(120.0), 30.0);
        self.campo(campo, &actual.a_texto(), CualTexto::Color(cual), "#RRGGBB", false);
    }
}

/// Colores para elegir de una vez.
const MUESTRAS: [u32; 18] = [
    0x4C9AFF, 0x25C2E3, 0x1FB58F, 0x57C84D, 0xB6D63A, 0xFFC857, 0xFF9F43, 0xFF6B4A, 0xE8435A, 0xFF5FA2, 0xC86BFA, 0x7C5CFF, 0xFFFFFF, 0xF5EBDD, 0x8A93A6,
    0x3A4256, 0x17181D, 0x0B1026,
];

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn un_campo_cortado_se_corre_lo_justo() {
        let sitio =
            |y: f32| Sitio { cual: CualTexto::Dice, caja: Caja::nueva(0.0, y, 200.0, 80.0), alto: true, corte: Some(Caja::nueva(0.0, 100.0, 300.0, 400.0)) };
        assert_eq!(sitio(200.0).falta(), 0.0, "se ve entero");
        assert_eq!(sitio(70.0).falta(), 30.0, "le falta arriba");
        assert_eq!(sitio(450.0).falta(), -30.0, "le falta abajo");
        assert_eq!(Sitio { corte: None, ..sitio(-900.0) }.falta(), 0.0);
    }
}
