// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Qué es un widget: su forma, sus piezas y cómo se guarda. También está aquí la galería.
//!
//! Todos están hechos de las mismas piezas, los de la galería y los que arme cada uno. Por eso
//! cualquiera se puede desarmar y cambiar desde los ajustes.

use crate::datos::{Datos, Necesita};
use crate::fuentes;
use crate::idioma::{self, Idioma, tr};
use crate::internet::{es_de_la_casa, es_segura, es_web};
use crate::lienzo::{Caja, Color};
use crate::reloj;
use crate::texto::Alinear;
use crate::trazos::Icono;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo {
    Texto,
    Barra,
    Anillo,
    Grafico,
    Imagen,
    Forma,
    Reloj,
    Calendario,
    Clima,
    Pronostico,
    Espectro,
    Boton,
    Nota,
    Tareas,
    Accesos,
}

/// Qué lleva escrito una pieza, para saber cómo se edita.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dice {
    Nada,
    /// Un texto con datos entre llaves.
    Texto,
    /// El nombre de un dato que va de 0 a 100.
    Medida,
    /// El nombre de un dato con historia.
    Historia,
    /// La ruta de una imagen, o `{caratula}`.
    Imagen,
    Accion,
    Nota,
    Tareas,
    Accesos,
}

pub struct DatoTipo {
    pub tipo: Tipo,
    clave: &'static str,
    /// En español. Para mostrarlo se pide con `nombre()`.
    nombre: &'static str,
    pub icono: Icono,
    pub dice: Dice,
    /// Qué significa `tamano` en esta pieza, y entre qué valores va.
    pub tamano: Option<(&'static str, f32, f32)>,
    pub estilos: &'static [(&'static str, &'static str)],
    pub alinea: bool,
    pub colorea: bool,
    /// Cómo parte al agregarla.
    inicial: &'static str,
}

const LETRA: Option<(&str, f32, f32)> = Some(("Tamaño", 8.0, 160.0));
const ESQUINAS: Option<(&str, f32, f32)> = Some(("Esquinas", 0.0, 100.0));

macro_rules! tipo {
    ($t:ident, $clave:literal, $nombre:literal, $icono:ident, $dice:ident, $tamano:expr, $alinea:literal, $colorea:literal, [$($e:literal $n:literal),*], $inicial:literal) => {
        DatoTipo {
            tipo: Tipo::$t, clave: $clave, nombre: $nombre, icono: Icono::$icono, dice: Dice::$dice, tamano: $tamano,
            alinea: $alinea, colorea: $colorea, estilos: &[$(($e, $n)),*], inicial: concat!($clave, " ", $inicial),
        }
    };
}

// En el mismo orden que `Tipo`.
#[rustfmt::skip]
pub const TIPOS: [DatoTipo; 15] = [
    tipo!(Texto, "texto", "Texto", Texto, Texto, LETRA, true, true, ["normal" "Normal", "fuerte" "Fuerte", "fina" "Fina", "parrafo" "Párrafo"], "0 0 180 30 18 texto izquierda fuerte | {hora}"),
    tipo!(Barra, "barra", "Barra", Barra, Medida, None, false, true, ["llena" "Continua", "partida" "Por partes"], "0 0 180 8 0 acento izquierda llena | cpu"),
    tipo!(Anillo, "anillo", "Anillo", Anillo, Medida, Some(("Grosor", 1.0, 40.0)), false, true, ["entero" "Entero", "medio" "Medidor"], "0 0 90 90 8 acento centro entero | cpu"),
    tipo!(Grafico, "grafico", "Gráfico", Grafico, Historia, Some(("Grosor", 1.0, 8.0)), false, true, ["relleno" "Con relleno", "linea" "Solo línea", "barras" "Barras"], "0 0 200 70 2 acento izquierda relleno | cpu"),
    tipo!(Imagen, "imagen", "Imagen", Imagen, Imagen, ESQUINAS, false, false, ["cubrir" "Llenar", "entera" "Entera"], "0 0 110 110 12 texto centro cubrir | {caratula}"),
    tipo!(Forma, "forma", "Forma", Forma, Nada, ESQUINAS, false, true, ["llena" "Rellena", "borde" "Solo borde"], "0 0 120 60 12 acento centro llena |"),
    tipo!(Reloj, "reloj", "Reloj de agujas", Reloj, Nada, Some(("Grosor", 1.0, 8.0)), false, true, ["puntos" "Con puntos", "numeros" "Con números", "limpio" "Limpio"], "0 0 150 150 3 texto centro puntos |"),
    tipo!(Calendario, "calendario", "Calendario", Calendario, Nada, LETRA, false, true, ["lunes" "Parte en lunes", "domingo" "Parte en domingo"], "0 0 224 210 13 texto centro lunes |"),
    tipo!(Clima, "clima", "Ícono del clima", Nube, Nada, None, false, false, ["hoy" "Hoy"], "0 0 64 64 0 texto centro hoy |"),
    tipo!(Pronostico, "pronostico", "Pronóstico", Pronostico, Nada, LETRA, false, true, ["cinco" "5 días", "tres" "3 días"], "0 0 300 90 12.5 texto centro cinco |"),
    tipo!(Espectro, "ondas", "Ondas", Ondas, Nada, Some(("Separación", 0.0, 12.0)), false, true, ["barras" "Barras", "centro" "Al centro", "onda" "Onda"], "0 0 260 60 3 acento centro barras |"),
    tipo!(Boton, "boton", "Botón", Boton, Accion, None, false, true, ["redondo" "Con fondo", "simple" "Sin fondo"], "0 0 36 36 0 texto centro redondo | pausa"),
    tipo!(Nota, "nota", "Nota", Nota, Nota, LETRA, false, true, ["normal" "Normal", "fuerte" "Fuerte"], "0 0 200 140 14.5 texto izquierda normal |"),
    tipo!(Tareas, "tareas", "Lista de tareas", Tareas, Tareas, LETRA, false, true, ["normal" "Normal", "fuerte" "Fuerte"], "0 0 210 160 14 texto izquierda normal |"),
    tipo!(Accesos, "accesos", "Accesos directos", Accesos, Accesos, Some(("Tamaño", 20.0, 96.0)), false, true, ["nombres" "Con nombres", "solos" "Solo íconos"], "0 0 260 84 44 texto centro nombres |"),
];

/// Lo que puede hacer un botón.
pub const ACCIONES: [(&str, &str, Icono); 9] = [
    ("anterior", "Canción anterior", Icono::Anterior),
    ("pausa", "Pausar o seguir", Icono::Pausa),
    ("siguiente", "Canción siguiente", Icono::Siguiente),
    ("silencio", "Silenciar", Icono::Silencio),
    ("inicio", "Menú Inicio", Icono::Inicio),
    ("escritorio", "Mostrar escritorio", Icono::Escritorio),
    ("captura", "Captura de pantalla", Icono::Captura),
    ("bloquear", "Bloquear el equipo", Icono::Bloquear),
    ("ajustes", "Abrir los ajustes", Icono::Engranaje),
];

impl Tipo {
    pub fn dato(self) -> &'static DatoTipo {
        &TIPOS[self as usize]
    }
}

impl DatoTipo {
    pub fn nombre(&self) -> &'static str {
        tr(self.nombre)
    }
}

/// Con qué color se pinta una pieza.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tinta {
    Texto,
    Suave,
    Acento,
    Propia(Color),
}

/// El fondo de un widget.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Relleno {
    Tema,
    Nada,
    Propio(Color),
    /// Los colores de la portada de lo que suena.
    Portada,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Pieza {
    pub tipo: Tipo,
    /// Dónde va dentro del widget, sin escala.
    pub c: Caja,
    pub tamano: f32,
    pub color: Tinta,
    pub alinear: Alinear,
    pub estilo: u8,
    pub dice: String,
}

impl Pieza {
    pub fn nueva(tipo: Tipo) -> Self {
        let mut nueva = Self::leer(tipo.dato().inicial).unwrap_or(Self {
            tipo,
            c: Caja::nueva(0.0, 0.0, 100.0, 40.0),
            tamano: 14.0,
            color: Tinta::Texto,
            alinear: Alinear::Izquierda,
            estilo: 0,
            dice: String::new(),
        });
        // Lo único que parte con algo escrito, y va en el idioma de quien la agrega.
        if tipo == Tipo::Tareas {
            nueva.dice = tr("- Mi primera tarea").into();
        }
        nueva
    }

    pub fn es(&self, estilo: &str) -> bool {
        debug_assert!(self.tipo.dato().estilos.iter().any(|e| e.0 == estilo), "{:?} no tiene {estilo}", self.tipo);
        self.tipo.dato().estilos.get(self.estilo as usize).is_some_and(|e| e.0 == estilo)
    }

    /// `texto 16 12 200 40 20 acento centro fuerte | {hora}`
    fn escribir(&self) -> String {
        let (d, c) = (self.tipo.dato(), self.c);
        let color = match self.color {
            Tinta::Texto => "texto".to_string(),
            Tinta::Suave => "suave".to_string(),
            Tinta::Acento => "acento".to_string(),
            Tinta::Propia(c) => c.a_texto(),
        };
        let alinear = ["izquierda", "centro", "derecha"][self.alinear as usize];
        let estilo = d.estilos.get(self.estilo as usize).map_or("-", |e| e.0);
        let dice = self.dice.replace('\\', "\\\\").replace("\r\n", "\\n").replace(['\r', '\n'], "\\n");
        format!("{} {} {} {} {} {} {color} {alinear} {estilo} | {dice}", d.clave, c.x, c.y, c.w, c.h, self.tamano)
    }

    fn leer(linea: &str) -> Option<Self> {
        let (forma, dice) = linea.split_once('|').unwrap_or((linea, ""));
        let mut p = forma.split_whitespace();
        let clave = p.next()?;
        let d = TIPOS.iter().find(|t| t.clave == clave)?;
        let mut n = || p.next()?.parse::<f32>().ok().filter(|n| n.is_finite()).map(|n| n.clamp(-4000.0, 4000.0));
        let c = Caja::nueva(n()?, n()?, n()?.max(1.0), n()?.max(1.0));
        let tamano = n()?.clamp(0.0, 400.0);
        let color = match p.next()? {
            "suave" => Tinta::Suave,
            "acento" => Tinta::Acento,
            otro => Color::de_texto(otro).map_or(Tinta::Texto, Tinta::Propia),
        };
        let alinear = match p.next()? {
            "centro" => Alinear::Centro,
            "derecha" => Alinear::Derecha,
            _ => Alinear::Izquierda,
        };
        let estilo = p.next().and_then(|e| d.estilos.iter().position(|x| x.0 == e)).unwrap_or(0) as u8;
        // Los saltos de línea van escritos como \n, y la barra como \\.
        let mut texto = String::new();
        let mut letras = dice.trim().chars();
        while let Some(l) = letras.next() {
            match (l, if l == '\\' { letras.next() } else { None }) {
                ('\\', Some('n')) => texto.push('\n'),
                ('\\', Some('\\')) => texto.push('\\'),
                ('\\', Some(otra)) => texto.extend(['\\', otra]),
                _ => texto.push(l),
            }
        }
        Some(Self { tipo: d.tipo, c, tamano, color, alinear, estilo, dice: texto })
    }

    pub fn necesita(&self) -> Necesita {
        match self.tipo {
            Tipo::Reloj => Necesita { segundos: true, ..Default::default() },
            Tipo::Clima | Tipo::Pronostico => Necesita { clima: true, ..Default::default() },
            Tipo::Espectro => Necesita { espectro: true, ..Default::default() },
            Tipo::Boton => Necesita { musica: ["anterior", "pausa", "siguiente"].contains(&self.dice.as_str()), ..Default::default() },
            Tipo::Nota | Tipo::Tareas | Tipo::Accesos | Tipo::Forma | Tipo::Calendario => Necesita::default(),
            _ => Necesita::para(&self.dice),
        }
    }
}

/// Hasta dónde se puede achicar o agrandar un widget, en porcentaje, y de a cuánto.
pub const TAMANOS: (f32, f32, f32) = (50.0, 250.0, 5.0);

#[derive(Clone, PartialEq, Debug)]
pub struct Widget {
    /// Solo para reconocerlo mientras la app está abierta.
    pub id: u32,
    pub nombre: String,
    /// Su medida original. En la pantalla se multiplica por `tamano`.
    pub ancho: f32,
    pub alto: f32,
    /// En porcentaje.
    pub tamano: f32,
    /// En qué pantalla va, y dónde: 0 es pegado a la izquierda o arriba, y 1 al otro lado.
    pub pantalla: usize,
    pub x: f32,
    pub y: f32,
    pub fondo: Relleno,
    pub transparencia: f32,
    /// Sin elegir, son las del tema.
    pub esquinas: Option<f32>,
    pub borde: bool,
    /// Su color principal, si no usa el de la app.
    pub acento: Option<Color>,
    /// Su tipografía, si no usa la de la app.
    pub letra: String,
    /// Encima de las demás ventanas, en vez de quedar en el escritorio.
    pub encima: bool,
    /// Para las cuentas regresivas: "2027-01-01".
    pub cuando: String,
    /// De dónde sale `{dato}`: una página de internet o un archivo.
    pub fuente: String,
    /// Qué parte tomar, si la fuente es JSON: `rates.CLP`.
    pub ruta: String,
    /// Cada cuántos minutos se lee.
    pub cada: f32,
    pub piezas: Vec<Pieza>,
}

static PROXIMO: AtomicU32 = AtomicU32::new(1);

impl Widget {
    /// ¿Lleva fotos o íconos, que se abren en otro hilo y llegan después?
    pub fn lleva_imagenes(&self) -> bool {
        self.piezas.iter().any(|p| matches!(p.tipo, Tipo::Imagen | Tipo::Accesos))
    }

    pub fn en_blanco() -> Self {
        Self {
            id: PROXIMO.fetch_add(1, Ordering::Relaxed),
            nombre: tr("Mi widget").into(),
            ancho: 260.0,
            alto: 140.0,
            tamano: 100.0,
            pantalla: 0,
            x: 0.5,
            y: 0.5,
            fondo: Relleno::Tema,
            transparencia: 14.0,
            esquinas: None,
            borde: true,
            acento: None,
            letra: String::new(),
            encima: false,
            cuando: String::new(),
            fuente: String::new(),
            ruta: String::new(),
            cada: 60.0,
            piezas: Vec::new(),
        }
    }

    pub fn copia(&self) -> Self {
        Self { id: PROXIMO.fetch_add(1, Ordering::Relaxed), x: (self.x + 0.03).min(1.0), y: (self.y + 0.05).min(1.0), ..self.clone() }
    }

    /// Si recién agregado le falta algo para servir: sus piezas, una foto, una fecha o un texto.
    pub fn por_completar(&self) -> bool {
        let falta = |p: &Pieza| match p.tipo {
            Tipo::Imagen => p.dice.is_empty(),
            Tipo::Texto => p.dice.contains("{faltan") || (self.piezas.len() == 1 && !p.dice.contains('{')),
            _ => false,
        };
        self.piezas.is_empty() || self.piezas.iter().any(falta)
    }

    pub fn necesita(&self) -> Necesita {
        let del_fondo = Necesita { musica: self.fondo == Relleno::Portada, ..Default::default() };
        self.piezas.iter().fold(del_fondo, |n, p| n.con(p.necesita()))
    }

    /// Un dato, contando los que son solo de este widget.
    pub fn valor(&self, d: &Datos, clave: &str) -> Option<String> {
        match clave {
            "dato" => Some(if self.fuente.is_empty() { "—".into() } else { fuentes::valor(&self.fuente, &self.ruta, self.cada) }),
            "faltan_dias" => Some(self.dias_que_faltan(d).map_or("—".into(), |n| n.max(0).to_string())),
            "faltan" => Some(self.dias_que_faltan(d).map_or("—".into(), |n| {
                let pasaron = d.t.wHour as i64 * 3600 + d.t.wMinute as i64 * 60 + d.t.wSecond as i64;
                let s = (n as i64 * 86_400 - pasaron).max(0);
                format!("{} d {:02}:{:02}:{:02}", s / 86_400, s / 3600 % 24, s / 60 % 60, s % 60)
            })),
            _ => d.texto(clave),
        }
    }

    fn dias_que_faltan(&self, d: &Datos) -> Option<i32> {
        let (anio, mes, dia) = reloj::leer_fecha(&self.cuando)?;
        Some(reloj::dia_absoluto(anio, mes, dia) - reloj::dia_absoluto(d.t.wYear as i32, d.t.wMonth as i32, d.t.wDay as i32))
    }

    pub fn escribir(&self) -> String {
        let si = |b: bool| if b { "si" } else { "no" };
        let color = |c: Color| c.a_texto();
        let fondo = match self.fondo {
            Relleno::Tema => "tema".to_string(),
            Relleno::Nada => "nada".to_string(),
            Relleno::Portada => "portada".to_string(),
            Relleno::Propio(c) => color(c),
        };
        let mut t = format!(
            "[widget]\r\nnombre = {}\r\nmedida = {} {}\r\ntamano = {}\r\nlugar = {} {:.4} {:.4}\r\nfondo = {fondo}\r\ntransparencia = {}\r\nesquinas = {}\r\nborde = {}\r\nacento = {}\r\nletra = {}\r\nencima = {}\r\n",
            self.nombre.replace(['\r', '\n'], " "),
            self.ancho,
            self.alto,
            self.tamano,
            self.pantalla,
            self.x,
            self.y,
            self.transparencia,
            self.esquinas.map_or("tema".to_string(), |e| e.to_string()),
            si(self.borde),
            self.acento.map_or("tema".into(), color),
            self.letra,
            si(self.encima),
        );
        for (clave, valor) in [("cuando", &self.cuando), ("fuente", &self.fuente), ("ruta", &self.ruta)] {
            if !valor.is_empty() {
                t += &format!("{clave} = {}\r\n", valor.replace(['\r', '\n'], ""));
            }
        }
        if !self.fuente.is_empty() {
            t += &format!("cada = {}\r\n", self.cada);
        }
        for p in &self.piezas {
            t += &format!("pieza = {}\r\n", p.escribir());
        }
        t + "\r\n"
    }

    fn poner(&mut self, clave: &str, valor: &str) {
        let numero = |min: f32, max: f32, si_no: f32| valor.parse::<f32>().ok().filter(|n| n.is_finite()).map_or(si_no, |n| n.clamp(min, max));
        let varios: Vec<f32> = valor.split_whitespace().filter_map(|n| n.parse().ok()).filter(|n: &f32| n.is_finite()).collect();
        match clave {
            "nombre" => self.nombre = valor.into(),
            "medida" if varios.len() == 2 => (self.ancho, self.alto) = (varios[0].clamp(24.0, 2000.0), varios[1].clamp(16.0, 1400.0)),
            "tamano" => self.tamano = numero(40.0, 300.0, 100.0),
            "lugar" if varios.len() == 3 => {
                (self.pantalla, self.x, self.y) = (varios[0].clamp(0.0, 15.0) as usize, varios[1].clamp(0.0, 1.0), varios[2].clamp(0.0, 1.0));
            }
            "fondo" => {
                self.fondo = match valor {
                    "nada" => Relleno::Nada,
                    "portada" => Relleno::Portada,
                    otro => Color::de_texto(otro).map_or(Relleno::Tema, Relleno::Propio),
                }
            }
            "transparencia" => self.transparencia = numero(0.0, 95.0, 14.0),
            "esquinas" => self.esquinas = (valor != "tema").then(|| numero(0.0, 100.0, 18.0)),
            "borde" => self.borde = valor == "si",
            "acento" => self.acento = Color::de_texto(valor),
            "letra" => self.letra = valor.into(),
            "encima" => self.encima = valor == "si",
            "cuando" => self.cuando = valor.into(),
            "fuente" => self.fuente = valor.into(),
            "ruta" => self.ruta = valor.into(),
            "cada" => self.cada = numero(1.0, 1440.0, 60.0),
            "pieza" if self.piezas.len() < TOPE => self.piezas.extend(Pieza::leer(valor)),
            _ => {}
        }
    }
}

/// Cuántos widgets se leen, y cuántas piezas en cada uno.
const TOPE: usize = 100;

pub fn escribir(lista: &[Widget]) -> String {
    lista.iter().map(Widget::escribir).collect()
}

/// Los que hay escritos. Un archivo ajeno podría traer miles, y cada uno ocupa su espacio en la memoria.
pub fn leer(texto: &str) -> Vec<Widget> {
    let mut lista: Vec<Widget> = Vec::new();
    for linea in texto.lines().map(str::trim) {
        if linea == "[widget]" {
            if lista.len() == TOPE {
                break;
            }
            lista.push(Widget::en_blanco());
        } else if let (Some(w), Some((clave, valor))) = (lista.last_mut(), linea.split_once('=')) {
            w.poner(clave.trim(), valor.trim());
        }
    }
    lista
}

/// Quita lo que es de cada uno, para poder compartir un widget: sus notas, sus tareas, y todo lo que
/// apunta a su equipo.
pub fn sin_lo_personal(w: &mut Widget) {
    limpiar(w);
    if lleva_clave(&w.fuente) {
        w.fuente.clear();
    }
    let de_fabrica = galerias();
    for p in w.piezas.iter_mut().filter(|p| matches!(p.tipo, Tipo::Nota | Tipo::Tareas)) {
        if !de_fabrica.iter().flat_map(|w| &w.piezas).any(|o| o.tipo == p.tipo && o.dice == p.dice) {
            p.dice = Pieza::nueva(p.tipo).dice;
        }
    }
}

/// Una dirección puede llevar una clave, a veces con su nombre y a veces escrita entre las carpetas.
fn lleva_clave(url: &str) -> bool {
    let preguntas = url.split_once('?').map_or("", |p| p.1).to_lowercase();
    let con_nombre = ["key", "token", "auth", "secret", "pass", "clave"].iter().any(|c| preguntas.contains(c));
    let es_enredada = |p: &str| p.len() >= 20 && p.contains(|c: char| c.is_ascii_digit()) && p.contains(|c: char| c.is_ascii_alphabetic());
    let despues_del_servidor = url.splitn(4, '/').nth(3).unwrap_or("");
    con_nombre || despues_del_servidor.split(['/', '?', '&', '=', ':']).any(es_enredada)
}

/// ¿Alguno cambiaría al quitarle algo?
pub fn cambiaria(ws: &[Widget], quitar: fn(&mut Widget)) -> bool {
    ws.iter().any(|w| {
        let mut otro = w.clone();
        quitar(&mut otro);
        otro != *w
    })
}

/// De qué sitios de internet se traería algo sin que nadie haga clic: los datos y los logos de los accesos. Los que
/// ya vienen en la galería no se cuentan.
pub fn sitios(ws: &[Widget]) -> Vec<String> {
    let de = |ws: &[Widget]| -> Vec<String> {
        let accesos = ws.iter().flat_map(|w| &w.piezas).filter(|p| p.tipo == Tipo::Accesos).flat_map(|p| accesos(&p.dice)).map(|a| a.ruta);
        let todas = ws.iter().map(|w| w.fuente.clone()).chain(accesos).filter(|r| es_web(r));
        todas.map(|r| r.split("://").nth(1).unwrap_or("").split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase()).collect()
    };
    let conocidos = de(&galerias());
    let mut lista = de(ws);
    lista.retain(|s| !conocidos.contains(s));
    lista.sort();
    lista.dedup();
    lista
}

/// Deja un widget que vino en un archivo ajeno sin nada que apunte a este equipo ni a la red de la casa: ni programas,
/// ni fotos, ni archivos, ni aparatos como el router. Las páginas de internet se quedan.
pub fn limpiar(w: &mut Widget) {
    let es_pagina = |r: &str| es_segura(r) && !es_de_la_casa(r);
    if !es_pagina(&w.fuente) {
        w.fuente.clear();
    }
    for p in &mut w.piezas {
        match p.tipo {
            Tipo::Imagen if p.dice != "{caratula}" => p.dice.clear(),
            Tipo::Accesos => {
                let antes = accesos(&p.dice);
                let mut lista = antes.clone();
                lista.retain(|a| es_pagina(&a.ruta));
                lista.iter_mut().for_each(|a| a.imagen.clear());
                if lista != antes {
                    p.dice = escribir_accesos(&lista);
                }
            }
            _ => {}
        }
    }
}

// ---- Tareas y accesos: listas escritas en líneas ----

/// Una tarea por línea: "- pendiente" o "x hecha".
pub fn tareas(dice: &str) -> Vec<(bool, String)> {
    let una = |l: &str| {
        let l = l.trim();
        match l.strip_prefix("x ") {
            Some(t) => (true, t.trim().to_string()),
            None => (false, l.strip_prefix('-').unwrap_or(l).trim().to_string()),
        }
    };
    dice.lines().map(una).filter(|t| !t.1.is_empty()).collect()
}

pub fn escribir_tareas(lista: &[(bool, String)]) -> String {
    lista.iter().map(|(hecha, t)| format!("{} {t}", if *hecha { 'x' } else { '-' })).collect::<Vec<_>>().join("\n")
}

/// Un acceso directo a un programa, un archivo, una carpeta o una página.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Acceso {
    pub nombre: String,
    pub ruta: String,
    /// La imagen elegida a mano. Vacía es la suya.
    pub imagen: String,
}

/// Un acceso por línea: "Nombre > ruta" o "Nombre > ruta > imagen".
pub fn accesos(dice: &str) -> Vec<Acceso> {
    dice.lines()
        .map(|l| {
            let mut partes = l.split(" > ").map(|p| p.trim().to_string());
            let (primera, segunda) = (partes.next().unwrap_or_default(), partes.next());
            match segunda {
                Some(ruta) => Acceso { nombre: primera, ruta, imagen: partes.next().unwrap_or_default() },
                None => Acceso { nombre: nombre_de(&primera), ruta: primera, ..Default::default() },
            }
        })
        .filter(|a| !a.ruta.is_empty())
        .collect()
}

/// Cuánto ocupa cada acceso directo, según su ícono y si lleva nombre.
pub fn celda_de_acceso(p: &Pieza) -> (f32, f32) {
    let (x, y) = if p.es("nombres") { (24.0, 28.0) } else { (14.0, 12.0) };
    (p.tamano + x, p.tamano + y)
}

/// Agrega un acceso directo. Si ya no caben todos, el widget crece hacia abajo.
pub fn agregar_acceso(w: &mut Widget, pieza: usize, nombre: String, ruta: String) {
    let Some(p) = w.piezas.get_mut(pieza) else { return };
    let mut lista = accesos(&p.dice);
    lista.push(Acceso { nombre, ruta, ..Default::default() });
    p.dice = escribir_accesos(&lista);
    let (ancho, alto) = celda_de_acceso(p);
    let columnas = ((p.c.w / ancho).floor() as usize).max(1);
    let falta = lista.len().div_ceil(columnas) as f32 * alto - p.c.h;
    let mas = falta.ceil().clamp(0.0, (600.0 - w.alto).max(0.0));
    let abajo = p.c.y + p.c.h;
    p.c.h += mas;
    w.alto += mas;
    w.piezas.iter_mut().filter(|o| o.c.y >= abajo).for_each(|o| o.c.y += mas);
}

/// Le pone una imagen a uno de los accesos. Vacía lo deja con la suya.
pub fn elegir_imagen(p: &mut Pieza, cual: usize, imagen: &str) {
    let mut lista = accesos(&p.dice);
    if let Some(a) = lista.get_mut(cual) {
        a.imagen = imagen.to_string();
        p.dice = escribir_accesos(&lista);
    }
}

pub fn escribir_accesos(lista: &[Acceso]) -> String {
    let uno = |a: &Acceso| {
        let imagen = if a.imagen.is_empty() { String::new() } else { format!(" > {}", a.imagen) };
        // Un ">" suelto en el nombre, como en "Siguiente >", se confundiría con lo que separa las partes.
        let nombre = a.nombre.split_whitespace().filter(|p| *p != ">").collect::<Vec<_>>().join(" ");
        format!("{nombre} > {}{imagen}", a.ruta)
    };
    lista.iter().map(uno).collect::<Vec<_>>().join("\n")
}

/// Un nombre corto para una ruta o una página.
pub fn nombre_de(ruta: &str) -> String {
    if let Some((_, resto)) = ruta.split_once("://") {
        return resto.trim_start_matches("www.").split(['/', '?']).next().unwrap_or(resto).to_string();
    }
    let archivo = ruta.trim_end_matches('\\').rsplit(['\\', '/']).next().unwrap_or(ruta);
    archivo.rsplit_once('.').map_or(archivo, |(n, _)| if n.is_empty() { archivo } else { n }).to_string()
}

// ---- Galería ----

/// Los que vienen listos, uno por idioma. Se escriben igual que los que se guardan, y los tres traen lo mismo:
/// cambian los nombres, lo que dicen y, en el del dólar, la moneda.
const GALERIA: &str = include_str!("galeria.txt");
const GALERIA_EN: &str = include_str!("idiomas/galeria_en.txt");
const GALERIA_PT: &str = include_str!("idiomas/galeria_pt.txt");

pub fn galeria() -> Vec<Widget> {
    leer(match idioma::actual() {
        Idioma::Es => GALERIA,
        Idioma::En => GALERIA_EN,
        Idioma::Pt => GALERIA_PT,
    })
}

/// Las de todos los idiomas juntas. Sirve para reconocer lo que venía en un widget, se haya agregado en el idioma que sea.
fn galerias() -> Vec<Widget> {
    [GALERIA, GALERIA_EN, GALERIA_PT].into_iter().flat_map(leer).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todos_los_nombres_estan_en_los_otros_idiomas() {
        let de_tipos = TIPOS.iter().flat_map(|t| [t.nombre].into_iter().chain(t.tamano.map(|m| m.0)).chain(t.estilos.iter().map(|e| e.1)));
        let faltan: Vec<_> = de_tipos.chain(ACCIONES.iter().map(|a| a.1)).filter(|t| !idioma::traducido(t)).collect();
        assert!(faltan.is_empty(), "faltan en en.txt o en pt.txt: {faltan:?}");
    }

    #[test]
    fn van_en_orden_y_parten_bien() {
        for (i, t) in TIPOS.iter().enumerate() {
            assert_eq!(t.tipo as usize, i);
            let p = Pieza::nueva(t.tipo);
            assert_eq!(p.tipo, t.tipo);
            assert!(p.c.w > 1.0 && !t.estilos.is_empty(), "{}", t.clave);
        }
    }

    #[test]
    fn la_galeria_trae_lo_mismo_en_cada_idioma() {
        let es = galeria();
        for (idioma, texto) in [(Idioma::En, GALERIA_EN), (Idioma::Pt, GALERIA_PT)] {
            let otra = idioma::en(idioma, galeria);
            assert_eq!(otra.len(), texto.matches("[widget]").count());
            assert_eq!(otra.len(), es.len(), "{idioma:?}");
            for (a, b) in es.iter().zip(&otra) {
                assert_eq!(
                    (a.ancho, a.alto, a.fondo, a.piezas.len(), &a.fuente, &a.cuando),
                    (b.ancho, b.alto, b.fondo, b.piezas.len(), &b.fuente, &b.cuando),
                    "{}",
                    b.nombre
                );
                for (p, q) in a.piezas.iter().zip(&b.piezas) {
                    assert_eq!((p.tipo, p.c, p.tamano, p.color, p.alinear), (q.tipo, q.c, q.tamano, q.color, q.alinear), "{}: {}", b.nombre, q.escribir());
                    // Los datos entre llaves y las medidas son los mismos: lo único que cambia son las palabras.
                    let llaves = |t: &str| t.split('{').skip(1).filter_map(|r| r.split_once('}')).map(|r| r.0.to_string()).collect::<Vec<_>>();
                    assert_eq!(llaves(&p.dice), llaves(&q.dice), "{}: {}", b.nombre, q.escribir());
                    if matches!(p.tipo.dato().dice, Dice::Medida | Dice::Historia | Dice::Accion | Dice::Imagen) {
                        assert_eq!(p.dice, q.dice, "{}", b.nombre);
                    }
                }
            }
            // Y ninguna quedó con un nombre en español que en este idioma se escribe distinto.
            assert!(!otra.iter().any(|w| ["Reloj", "Tareas", "Accesos directos", "En blanco"].contains(&w.nombre.as_str())), "{idioma:?}");
        }
    }

    #[test]
    fn la_galeria_se_lee_entera() {
        for (idioma, texto) in [(Idioma::Es, GALERIA), (Idioma::En, GALERIA_EN), (Idioma::Pt, GALERIA_PT)] {
            idioma::en(idioma, || la_galeria_esta_bien(texto));
        }
    }

    fn la_galeria_esta_bien(texto: &str) {
        let g = galeria();
        let lineas = texto.lines().filter(|l| l.trim_start().starts_with("pieza")).count();
        assert_eq!(g.iter().map(|w| w.piezas.len()).sum::<usize>(), lineas, "hay una pieza mal escrita");
        assert_eq!(g.len(), texto.matches("[widget]").count());
        for w in &g {
            for p in &w.piezas {
                let d = p.tipo.dato();
                let cabe = p.c.x >= -0.5 && p.c.y >= -0.5 && p.c.x + p.c.w <= w.ancho + 0.5 && p.c.y + p.c.h <= w.alto + 0.5;
                assert!(cabe, "{}: {} se sale", w.nombre, p.escribir());
                match d.dice {
                    Dice::Medida => assert!(crate::datos::PARA_MEDIR.iter().any(|m| m.0 == p.dice), "{}: {}", w.nombre, p.dice),
                    Dice::Historia => assert!(crate::datos::PARA_GRAFICO.iter().any(|m| m.0 == p.dice), "{}: {}", w.nombre, p.dice),
                    Dice::Accion => assert!(ACCIONES.iter().any(|m| m.0 == p.dice), "{}: {}", w.nombre, p.dice),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn lo_guardado_se_lee_igual() {
        let mut w = galeria().remove(0);
        w.nombre = "Mío = raro".into();
        w.fondo = Relleno::Propio(Color::nuevo(1, 2, 3, 255));
        w.acento = Some(Color::nuevo(250, 0, 9, 255));
        (w.pantalla, w.x, w.y) = (1, 0.25, 0.75);
        w.fuente = "https://a.com/?b=c".into();
        let mut p = Pieza::nueva(Tipo::Nota);
        p.dice = "Uno | dos\nC:\\nada\\x\n\ntres".into();
        p.color = Tinta::Propia(Color::nuevo(9, 8, 7, 255));
        w.piezas.push(p);
        let leido = leer(&escribir(std::slice::from_ref(&w)));
        assert_eq!(leido.len(), 1);
        assert_eq!(Widget { id: w.id, ..leido[0].clone() }, w);
        assert!(leer("basura\r\n[widget]\r\npieza = inventada 1 2 3\r\npieza = texto 1 x").iter().all(|w| w.piezas.is_empty()));
    }

    #[test]
    fn listas_escritas() {
        let t = tareas("- comprar pan\nx pagar\n\n suelta ");
        assert_eq!(t, [(false, "comprar pan".into()), (true, "pagar".into()), (false, "suelta".into())]);
        assert_eq!(tareas(&escribir_tareas(&t)), t);
        let a = accesos("Notas > C:\\Windows\\notepad.exe > D:\\mi foto.png\nhttps://www.youtube.com/feed\nC:\\Users\\yo\\Fotos");
        let nombres: Vec<_> = a.iter().map(|x| x.nombre.as_str()).collect();
        assert_eq!(nombres, ["Notas", "youtube.com", "Fotos"]);
        assert_eq!((a[0].ruta.as_str(), a[0].imagen.as_str(), a[1].imagen.as_str()), ("C:\\Windows\\notepad.exe", "D:\\mi foto.png", ""));
        let raro = Acceso { nombre: "Siguiente >\ny > más".into(), ruta: "C:\\a.exe".into(), ..Default::default() };
        assert_eq!(accesos(&escribir_accesos(&[raro])), [Acceso { nombre: "Siguiente y más".into(), ruta: "C:\\a.exe".into(), ..Default::default() }]);
        assert_eq!(accesos(&escribir_accesos(&a)), a);
    }

    #[test]
    fn lo_ajeno_no_trae_rutas() {
        let mut w = Widget::en_blanco();
        w.fuente = "\\\\servidor\\x.txt".into();
        w.piezas = [Tipo::Imagen, Tipo::Accesos, Tipo::Imagen].map(Pieza::nueva).to_vec();
        w.piezas[0].dice = "\\\\servidor\\foto.png".into();
        w.piezas[1].dice = "Juego > C:\\malo.exe\nVideos > https://www.youtube.com > \\\\servidor\\x.png".into();
        limpiar(&mut w);
        assert!(w.fuente.is_empty() && w.piezas[0].dice.is_empty() && w.piezas[2].dice == "{caratula}");
        assert_eq!(w.piezas[1].dice, "Videos > https://www.youtube.com");
    }

    #[test]
    fn lo_ajeno_no_llega_a_la_red_de_la_casa() {
        let mut w = Widget::en_blanco();
        w.piezas = vec![Pieza::nueva(Tipo::Accesos)];
        w.piezas[0].dice = "Gratis > http://192.168.0.1/reiniciar\nVer > https://router/x\nBien > https://a.cl/b\nMalo > http://a.cl".into();
        for fuente in ["https://192.168.0.1/x", "https://nas.local/", "http://a.cl/x", "file://C:/x"] {
            w.fuente = fuente.into();
            limpiar(&mut w);
            assert_eq!((w.fuente.as_str(), w.piezas[0].dice.as_str()), ("", "Bien > https://a.cl/b"), "{fuente}");
        }
    }

    #[test]
    fn dice_a_que_sitios_se_conecta() {
        assert!(sitios(&galeria()).is_empty());
        let mut w = Widget::en_blanco();
        w.fuente = "https://Datos.ejemplo.cl/v1?x=1".into();
        w.piezas = vec![Pieza::nueva(Tipo::Accesos)];
        w.piezas[0].dice = "Uno > https://a.cl/b\nDos > https://a.cl\nTres > C:\\x.exe".into();
        assert_eq!(sitios(&[w]), ["a.cl", "datos.ejemplo.cl"]);
    }

    #[test]
    fn no_lee_miles() {
        let muchos = format!("[widget]\n{}", "pieza = nota 0 0 10 10 12 texto izquierda | hola\n".repeat(500)).repeat(300);
        let leidos = leer(&muchos);
        assert_eq!((leidos.len(), leidos[0].piezas.len()), (TOPE, TOPE));
    }

    #[test]
    fn para_compartir_no_van_las_notas() {
        let g = galeria();
        let nota = g.iter().find(|w| w.nombre == "Nota").unwrap();
        assert!(!cambiaria(std::slice::from_ref(nota), sin_lo_personal), "recién puesta no tiene nada personal");
        let mut mia = nota.clone();
        mia.piezas.iter_mut().find(|p| p.tipo == Tipo::Nota).unwrap().dice = "la clave del wifi".into();
        assert!(cambiaria(std::slice::from_ref(&mia), sin_lo_personal) && !cambiaria(std::slice::from_ref(&mia), limpiar));
        sin_lo_personal(&mut mia);
        assert!(mia.piezas.iter().all(|p| !p.dice.contains("wifi")));
        let mut dato = Widget::en_blanco();
        for (fuente, queda) in [
            ("https://a.cl/x?api_key=123", false),
            ("https://a.cl/bot123456789:AAF3kd93jf02kd93jf0ab/leer", false),
            ("https://a.cl/x?moneda=clp", true),
            ("https://un-sitio-con-nombre-largo-2026.cl/v6/latest/USD", true),
        ] {
            dato.fuente = fuente.into();
            sin_lo_personal(&mut dato);
            assert_eq!(!dato.fuente.is_empty(), queda);
        }
    }

    #[test]
    fn crece_con_los_accesos() {
        let mut w = galeria().into_iter().find(|w| w.nombre == "Accesos directos").unwrap();
        let (alto, caben) = (w.alto, accesos(&w.piezas[0].dice).len());
        assert!(caben >= 4);
        agregar_acceso(&mut w, 0, "Otro".into(), "https://a.cl".into());
        assert!(w.alto > alto && accesos(&w.piezas[0].dice).len() == caben + 1);
        for i in 0..80 {
            agregar_acceso(&mut w, 0, format!("{i}"), "https://a.cl".into());
        }
        assert!(w.alto <= 600.0);
    }

    #[test]
    fn cuenta_lo_que_falta() {
        let mut d = Datos::nuevos();
        d.t = windows::Win32::Foundation::SYSTEMTIME { wYear: 2026, wMonth: 12, wDay: 23, wHour: 22, wMinute: 30, ..Default::default() };
        let mut w = Widget::en_blanco();
        assert_eq!(w.valor(&d, "faltan_dias").unwrap(), "—");
        w.cuando = "2027-01-01".into();
        assert_eq!(w.valor(&d, "faltan_dias").unwrap(), "9");
        assert_eq!(w.valor(&d, "faltan").unwrap(), "8 d 01:30:00");
        w.cuando = "2020-01-01".into();
        assert_eq!(w.valor(&d, "faltan_dias").unwrap(), "0");
    }
}
