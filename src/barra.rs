// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! La barra: lleva los módulos que cada uno elija, a la izquierda, al centro y a la derecha.

use crate::ajustes::{Ajustes, Num, Op, Si};
use crate::bateria::Bateria;
use crate::datos::{Datos, expandir};
use crate::escritorios::Escritorios;
use crate::idioma::tr;
use crate::lienzo::{Caja, Color, Imagen, Lienzo};
use crate::memoria;
use crate::modulos::Modulo;
use crate::musica;
use crate::reloj;
use crate::superficie::{Lado, Superficie};
use crate::tema::Tema;
use crate::texto::{Estilo, Textos};
use crate::trazos::{self, Icono};
use crate::ventana_activa::VentanaActiva;
use std::sync::Arc;
use windows::Win32::Foundation::POINT;

/// Todo lo que la barra muestra.
pub struct Estado {
    pub datos: Datos,
    pub ventana: VentanaActiva,
    pub internet: bool,
    pub escritorios: Escritorios,
    /// Lo que ocupa esta app.
    pub peso: u64,
    pub tema: Tema,
}

/// Qué pasa al tocar un módulo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Accion {
    Inicio,
    Reloj,
    Musica,
    Clima,
    Equipo,
    Red,
    Volumen,
    Bateria,
    Avisos,
    Peso,
    Escritorios,
    Buscar,
}

/// Un módulo que se puede tocar: en qué lado va, en qué lugar, y qué hace.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Zona {
    lado: u8,
    lugar: u8,
    pub accion: Accion,
}

// Medidas sin escala.
const ISLA: f32 = 30.0;
/// El alto de cada punto de los escritorios virtuales, y el aire entre uno y otro.
const PUNTO: f32 = 6.0;
const SEPARA: f32 = 5.0;
/// Lo que queda libre entre la barra y las ventanas.
const AIRE: f32 = 4.0;
const RADIO: f32 = 10.0;
const ORILLA: f32 = 10.0;
const ICONO: f32 = 16.0;
const PORTADA: f32 = 20.0;
const LETRA: f32 = 13.0;
const JUNTA: f32 = 3.0;

pub struct Barra {
    pub s: Superficie,
    zonas: Vec<(Zona, Caja)>,
    encima: Option<Zona>,
}

/// Lo más largo que se deja un título o un texto, aunque haya lugar de sobra.
const LARGO: f32 = 620.0;

/// Alto total de la barra, con su distancia al borde.
pub fn alto(a: &Ajustes) -> f32 {
    a.num(Num::MargenBarra) + ISLA + AIRE
}

impl Barra {
    pub fn nueva(s: Superficie) -> Self {
        Self { s, zonas: Vec::new(), encima: None }
    }

    // ---- Mouse ----

    /// Zona que está bajo un punto de la pantalla.
    pub fn zona_en(&self, p: POINT) -> Option<Zona> {
        let (x, y) = self.s.adentro(p);
        self.zonas.iter().find(|(_, c)| c.contiene(x, y)).map(|(z, _)| *z)
    }

    /// Dónde abrir un panel que salga de un módulo: su esquina derecha, y si va hacia arriba.
    pub fn salida_de(&self, accion: Accion) -> ((i32, i32), bool) {
        let c = self.zonas.iter().find(|(z, _)| z.accion == accion).map(|(_, c)| c.x + c.w);
        let derecha = c.unwrap_or(self.s.ancho_monitor() as f32 - ORILLA * self.s.u());
        let (o, a, aire) = (self.s.origen, self.s.activa, 2.0 * self.s.u());
        let abajo = self.s.lado == Lado::Abajo;
        let y = if abajo { a.y - aire } else { a.y + a.h + aire };
        ((o.x + derecha as i32, o.y + y as i32), abajo)
    }

    /// Lo que mide de ancho un módulo, para centrar un panel en él.
    pub fn ancho_de(&self, accion: Accion) -> i32 {
        self.zonas.iter().find(|(z, _)| z.accion == accion).map_or(0, |(_, c)| c.w as i32)
    }

    /// Recuerda qué zona hay bajo el mouse. Devuelve si cambió.
    pub fn pasar_por(&mut self, zona: Option<Zona>) -> bool {
        let cambio = self.encima != zona;
        self.encima = zona;
        cambio
    }

    pub fn descansar(&mut self) {
        self.zonas.clear();
        self.encima = None;
    }

    // ---- Dibujo ----

    pub fn lado_icono(&self) -> i32 {
        (ICONO * self.s.u()).round() as i32
    }

    /// `lejos` es la distancia al borde de la pantalla, si ahí ya hay otra barra.
    pub fn pintar(&mut self, e: &Estado, a: &Ajustes, t: &Textos, lejos: f32) {
        let (u, ancho) = (self.s.u(), self.s.ancho_monitor());
        let (margen, todo) = (a.num(Num::MargenBarra), (alto(a) * u).round());
        let abajo = self.s.lado == Lado::Abajo;
        let m = self.s.monitor;
        self.s.origen = POINT { x: m.left, y: if abajo { m.bottom - (todo + lejos) as i32 } else { m.top + lejos.round() as i32 } };
        self.s.activa = Caja::nueva(0.0, 0.0, ancho as f32, todo);
        self.zonas.clear();
        let encima = self.encima;
        let Some(lienzo) = self.s.preparar(ancho, todo as i32) else { return };

        let y = (if abajo { AIRE } else { margen } * u).round();
        let completa = a.es(Op::FormaBarra, "completa");
        let fondo = (!a.es(Op::FormaBarra, "nada")).then(|| e.tema.fondo_al(1.0 - a.num(Num::TransparenciaBarra) / 100.0));
        let mut d = Dibujo { l: lienzo, u, e, t, a, y, abajo, zonas: &mut self.zonas, encima, isla: if completa { None } else { fondo } };
        // Pegada al borde ocupa todo el ancho; separada, deja la misma distancia a los lados.
        let orilla = if completa { margen } else { ORILLA } * u;
        if completa && let Some(f) = fondo {
            d.fondo(Caja::nueva(orilla.round(), y, (ancho as f32 - 2.0 * orilla).round(), (ISLA * u).round()), f, margen > 0.0);
        }

        let mitad = ancho as f32 / 2.0;
        let mut centro = d.armar_lado(1);
        d.achicar(&mut centro, ancho as f32 * 0.6);
        let w_centro = d.ancho_de(&centro);
        // Los lados llegan hasta donde parte el centro.
        let libre = if centro.is_empty() { mitad } else { mitad - w_centro / 2.0 } - orilla - 12.0 * u;
        let (mut izquierda, mut derecha) = (d.armar_lado(0), d.armar_lado(2));
        let w_derecha = d.ancho_de(&derecha);
        let libre_izquierda = if centro.is_empty() { ancho as f32 - 2.0 * orilla - w_derecha.min(mitad) - 12.0 * u } else { libre };
        d.achicar(&mut izquierda, libre_izquierda.max(libre));
        d.achicar(&mut derecha, libre);
        let w_derecha = d.ancho_de(&derecha);
        // Cada lado responde al mouse hasta el borde de la pantalla, para no tener que apuntarle.
        d.lado(0, &izquierda, orilla);
        d.lado(1, &centro, mitad - w_centro / 2.0);
        d.lado(2, &derecha, ancho as f32 - orilla - w_derecha);
        self.s.publicar();
    }
}

/// Un pedazo de un módulo.
enum Trozo<'a> {
    Icono(Icono),
    /// La portada de lo que suena, en miniatura.
    Portada(Arc<Imagen>),
    Bateria(u8, bool),
    /// Un punto por escritorio virtual; el actual va más largo.
    Puntos(Escritorios),
    Imagen(&'a Imagen),
    /// `minimo` evita que todo se corra cuando la cifra cambia de largo.
    Texto {
        texto: String,
        e: Estilo,
        color: Color,
        minimo: f32,
    },
    Hueco(f32),
}

struct Armado<'a> {
    lugar: u8,
    accion: Option<Accion>,
    trozos: Vec<Trozo<'a>>,
    relleno: f32,
    /// Puede achicarse si no cabe: se corta su último texto.
    elastico: bool,
}

/// Lo necesario para dibujar la barra una vez.
struct Dibujo<'a, 'b> {
    l: &'a mut Lienzo,
    u: f32,
    e: &'b Estado,
    t: &'b Textos,
    a: &'b Ajustes,
    y: f32,
    /// Si la barra va en el borde de abajo.
    abajo: bool,
    zonas: &'a mut Vec<(Zona, Caja)>,
    encima: Option<Zona>,
    /// El color de cada isla, si es que lleva.
    isla: Option<Color>,
}

impl<'b> Dibujo<'_, 'b> {
    /// La misma caja, estirada hasta el borde de la pantalla.
    fn hasta_el_borde(&self, c: Caja) -> Caja {
        if self.abajo { Caja { h: self.l.alto as f32 - c.y, ..c } } else { Caja { y: 0.0, h: c.y + c.h, ..c } }
    }

    fn fondo(&mut self, c: Caja, color: Color, redonda: bool) {
        let tema = &self.e.tema;
        let r = if redonda { tema.r(RADIO) * self.u } else { 0.0 };
        self.l.caja(c, r, color);
        self.l.borde(c, r, self.u.max(1.0), tema.contorno);
    }

    fn armar_lado(&self, lado: usize) -> Vec<Armado<'b>> {
        self.a.modulos[lado].iter().enumerate().filter_map(|(i, m)| self.armar(m, i as u8)).collect()
    }

    /// Convierte un módulo en lo que hay que dibujar. `None` si ahora no tiene nada que mostrar.
    fn armar(&self, m: &Modulo, lugar: u8) -> Option<Armado<'b>> {
        let (u, e, d) = (self.u, self.e, &self.e.datos);
        let tema = &e.tema;
        let (normal, fuerte, rotulo) = (Estilo::normal(LETRA * u), Estilo::fuerte(LETRA * u), Estilo::normal(11.5 * u));
        let texto = |texto: String, e: Estilo, color: Color| Trozo::Texto { texto, e, color, minimo: 0.0 };
        let fijo = |texto: String, e: Estilo, color: Color, molde: &str| Trozo::Texto { texto, e, color, minimo: self.t.ancho(molde, e) };
        let porciento = |clave: &str| fijo(format!("{}%", d.numero(clave).unwrap_or(0.0).round() as i32), normal, tema.texto, "100%");
        let hueco = Trozo::Hueco(7.0 * u);
        let armado = |accion: Option<Accion>, trozos: Vec<Trozo<'b>>| Armado { lugar, accion, trozos, relleno: 9.0 * u, elastico: false };
        Some(match m {
            Modulo::Inicio => armado(Some(Accion::Inicio), vec![Trozo::Icono(Icono::Inicio)]),
            Modulo::Ventana => {
                let v = &e.ventana;
                if v.programa.is_empty() && v.titulo.is_empty() {
                    return None;
                }
                let lado = (ICONO * u).round() as i32;
                let mut trozos = Vec::new();
                if let Some(i) = v.iconos.iter().find(|i| i.ancho == lado) {
                    trozos.extend([Trozo::Imagen(i), Trozo::Hueco(8.0 * u)]);
                }
                if !v.programa.is_empty() {
                    trozos.push(texto(v.programa.clone(), fuerte, tema.texto));
                }
                if !v.titulo.is_empty() {
                    trozos.extend([Trozo::Hueco(9.0 * u), texto(v.titulo.clone(), normal, tema.suave)]);
                }
                Armado { elastico: true, relleno: 10.0 * u, ..armado(None, trozos) }
            }
            Modulo::Reloj => {
                let fecha = reloj::fecha(&d.t, self.a.opcion(Op::Fecha));
                let hora = reloj::hora(&d.t, self.a.si(Si::Hora12), self.a.si(Si::Segundos));
                let molde: String = hora.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
                let hora = fijo(hora, fuerte, tema.texto, &molde);
                let trozos = if fecha.is_empty() { vec![hora] } else { vec![texto(fecha, normal, tema.suave), Trozo::Hueco(9.0 * u), hora] };
                Armado { relleno: 11.0 * u, ..armado(Some(Accion::Reloj), trozos) }
            }
            Modulo::Musica => {
                let m = d.musica.as_ref()?;
                let lado = (PORTADA * u).round() as i32;
                let dibujo = match &m.caratula {
                    Some(c) => Trozo::Portada(musica::en_medida(c, lado, lado)),
                    None => Trozo::Icono(if m.sonando { Icono::Musica } else { Icono::Seguir }),
                };
                let mut trozos = vec![dibujo, hueco, texto(m.titulo.clone(), normal, tema.texto)];
                if !m.artista.is_empty() {
                    trozos.extend([Trozo::Hueco(8.0 * u), texto(m.artista.clone(), normal, tema.suave)]);
                }
                Armado { elastico: true, ..armado(Some(Accion::Musica), trozos) }
            }
            Modulo::Clima => {
                let c = d.clima.as_ref()?;
                let icono = Trozo::Icono(Icono::Clima { codigo: c.codigo, de_dia: c.de_dia });
                armado(Some(Accion::Clima), vec![icono, hueco, texto(d.texto("temperatura")?, normal, tema.texto)])
            }
            Modulo::Cpu => armado(Some(Accion::Equipo), vec![Trozo::Icono(Icono::Cpu), hueco, porciento("cpu")]),
            Modulo::Ram => armado(Some(Accion::Equipo), vec![Trozo::Icono(Icono::Ram), hueco, porciento("ram")]),
            Modulo::Disco => armado(Some(Accion::Equipo), vec![Trozo::Icono(Icono::Disco), hueco, porciento("disco")]),
            Modulo::Velocidad => {
                let cifra = |clave: &str| fijo(d.texto(clave).unwrap_or_default(), normal, tema.texto, "88,8 MB/s");
                let junto = || Trozo::Hueco(3.0 * u);
                let trozos = vec![Trozo::Icono(Icono::Baja), junto(), cifra("bajada"), hueco, Trozo::Icono(Icono::Sube), junto(), cifra("subida")];
                armado(Some(Accion::Equipo), trozos)
            }
            Modulo::Red => Armado { relleno: 8.0 * u, ..armado(Some(Accion::Red), vec![Trozo::Icono(Icono::Red { internet: e.internet })]) },
            Modulo::Volumen => {
                let v = d.volumen;
                let icono = Icono::Volumen { nivel: v.map_or(0, |v| v.nivel), silencio: v.is_none_or(|v| v.silencio) };
                let cifra = match v {
                    None => texto(tr("Sin audio").into(), normal, tema.suave),
                    Some(v) => fijo(format!("{}%", v.nivel), normal, if v.silencio { tema.suave } else { tema.texto }, "100%"),
                };
                armado(Some(Accion::Volumen), vec![Trozo::Icono(icono), hueco, cifra])
            }
            Modulo::Bateria => match d.bateria {
                Bateria::SinBateria => {
                    armado(Some(Accion::Bateria), vec![Trozo::Icono(Icono::Enchufe), hueco, texto(tr("Sin batería").into(), normal, tema.suave)])
                }
                Bateria::Nivel { porcentaje, enchufada } => {
                    let cifra = fijo(format!("{porcentaje}%"), normal, tema.texto, "100%");
                    armado(Some(Accion::Bateria), vec![Trozo::Bateria(porcentaje, enchufada), hueco, cifra])
                }
            },
            Modulo::Avisos => Armado { relleno: 8.0 * u, ..armado(Some(Accion::Avisos), vec![Trozo::Icono(Icono::Avisos)]) },
            Modulo::Buscar => Armado { relleno: 8.0 * u, ..armado(Some(Accion::Buscar), vec![Trozo::Icono(Icono::Lupa)]) },
            Modulo::Escritorios => Armado { relleno: 10.0 * u, ..armado(Some(Accion::Escritorios), vec![Trozo::Puntos(e.escritorios)]) },
            Modulo::Peso => {
                let ram = if e.peso == 0 { "…".to_string() } else { memoria::legible(e.peso) };
                armado(Some(Accion::Peso), vec![texto("RAM".into(), rotulo, tema.suave), hueco, fijo(ram, normal, tema.texto, "88,8 MB")])
            }
            Modulo::Texto(t) => {
                let t = expandir(t, |c| d.texto(c));
                if t.trim().is_empty() {
                    return None;
                }
                Armado { elastico: true, ..armado(None, vec![texto(t, normal, tema.texto)]) }
            }
        })
    }

    // ---- Medidas ----

    fn ancho_trozo(&self, t: &Trozo) -> f32 {
        match t {
            Trozo::Icono(_) => ICONO * self.u,
            Trozo::Portada(i) => i.ancho as f32,
            Trozo::Bateria(..) => 22.0 * self.u,
            Trozo::Puntos(e) => (PUNTO * (e.total as f32 + 1.5) + SEPARA * (e.total as f32 - 1.0)) * self.u,
            Trozo::Imagen(i) => i.ancho as f32,
            Trozo::Texto { texto, e, minimo, .. } => self.t.ancho(texto, *e).max(*minimo),
            Trozo::Hueco(w) => *w,
        }
    }

    fn ancho_modulo(&self, m: &Armado) -> f32 {
        2.0 * m.relleno + m.trozos.iter().map(|t| self.ancho_trozo(t)).sum::<f32>()
    }

    fn ancho_de(&self, lista: &[Armado]) -> f32 {
        if lista.is_empty() { 0.0 } else { lista.iter().map(|m| self.ancho_modulo(m)).sum::<f32>() + 2.0 * JUNTA * self.u }
    }

    /// Hace caber un lado: primero corta los textos largos, y si no basta, saca los últimos módulos.
    fn achicar(&self, lista: &mut Vec<Armado>, tope: f32) {
        for m in lista.iter_mut().filter(|m| m.elastico) {
            self.cortar(m, self.ancho_modulo(m) - LARGO * self.u);
        }
        for i in 0..lista.len() {
            if lista[i].elastico {
                let sobra = self.ancho_de(lista) - tope;
                self.cortar(&mut lista[i], sobra);
            }
        }
        lista.retain(|m| !m.trozos.is_empty());
        while self.ancho_de(lista) > tope && !lista.is_empty() {
            lista.pop();
        }
    }

    /// Le quita a un módulo lo que sobra. De atrás hacia adelante: el título se corta antes que el nombre
    /// del programa.
    fn cortar(&self, m: &mut Armado, mut sobra: f32) {
        for k in (0..m.trozos.len()).rev() {
            if sobra <= 0.0 {
                return;
            }
            let w = self.ancho_trozo(&m.trozos[k]);
            let Trozo::Texto { texto, e, .. } = &mut m.trozos[k] else { continue };
            if w - sobra >= 40.0 * self.u {
                *texto = recortar(self.t, texto, *e, w - sobra);
                return;
            }
            // Quedaría demasiado corto para entenderse: se va entero, con el espacio que lo separaba.
            sobra -= w;
            m.trozos.truncate(k);
            if let Some(Trozo::Hueco(w)) = m.trozos.last() {
                sobra -= w;
                m.trozos.pop();
            }
        }
    }

    // ---- Dibujo ----

    fn lado(&mut self, lado: u8, lista: &[Armado], x: f32) {
        if lista.is_empty() {
            return;
        }
        let (u, tema) = (self.u, &self.e.tema);
        let c = Caja::nueva(x.round(), self.y, self.ancho_de(lista).round(), (ISLA * u).round());
        if let Some(color) = self.isla {
            self.fondo(c, color, true);
        }
        let (junta, cy) = (JUNTA * u, c.y + c.h / 2.0);
        let mut x = c.x + junta;
        for m in lista {
            let w = self.ancho_modulo(m);
            if let Some(accion) = m.accion {
                let zona = Zona { lado, lugar: m.lugar, accion };
                let sitio = Caja::nueva(x, c.y + junta, w, c.h - 2.0 * junta);
                if self.encima == Some(zona) {
                    self.l.caja(sitio, tema.r(RADIO - 3.0) * u, tema.realce);
                }
                self.zonas.push((zona, self.hasta_el_borde(sitio)));
            }
            let mut tx = x + m.relleno;
            for t in &m.trozos {
                let ancho = self.ancho_trozo(t);
                match t {
                    Trozo::Icono(i) => {
                        let lado = ICONO * u;
                        let apagado = matches!(i, Icono::Volumen { silencio: true, .. } | Icono::Enchufe | Icono::Red { internet: false });
                        let color = if apagado { tema.suave } else { tema.texto };
                        trazos::dibujar(self.l, *i, Caja::nueva(tx, cy - lado / 2.0, lado, lado), color, tema);
                    }
                    Trozo::Portada(i) => self.l.imagen_redonda(tx.round() as i32, (cy - i.alto as f32 / 2.0).round() as i32, i, tema.r(4.0) * u),
                    Trozo::Bateria(p, enchufada) => trazos::bateria(self.l, tx, cy, u, *p, *enchufada, tema),
                    Trozo::Puntos(e) => {
                        let mut px = tx;
                        for i in 0..e.total {
                            let (w, color) = if i == e.actual { (PUNTO * 2.5, tema.texto) } else { (PUNTO, tema.suave) };
                            self.l.caja(Caja::nueva(px, cy - PUNTO * u / 2.0, w * u, PUNTO * u), PUNTO * u / 2.0, color);
                            px += (w + SEPARA) * u;
                        }
                    }
                    Trozo::Imagen(i) => self.l.imagen(tx.round() as i32, (cy - i.alto as f32 / 2.0).round() as i32, i),
                    Trozo::Texto { texto, e, color, .. } => {
                        let base = self.t.base(cy, *e);
                        if self.isla.is_none() && self.a.es(Op::FormaBarra, "nada") {
                            // Sin fondo, una sombra ayuda a leer sobre cualquier foto.
                            self.t.linea(self.l, texto, *e, tema.sombra, tx, base + u.round().max(1.0), ancho + 1.0);
                        }
                        self.t.linea(self.l, texto, *e, *color, tx, base, ancho + 1.0);
                    }
                    Trozo::Hueco(_) => {}
                }
                tx += ancho;
            }
            x += w;
        }
        // Sin fondo, solo respondería al tocar justo un trazo de las letras.
        self.l.tocable(self.hasta_el_borde(c));
    }
}

/// Corta un texto y le pone "…" para que ocupe como máximo `ancho`.
fn recortar(t: &Textos, texto: &str, e: Estilo, ancho: f32) -> String {
    let letras: Vec<char> = texto.chars().collect();
    // Se busca por mitades cuántas letras caben.
    let (mut bien, mut mal) = (0, letras.len());
    while mal - bien > 1 {
        let medio = (bien + mal) / 2;
        let prueba: String = letras[..medio].iter().chain(['…'].iter()).collect();
        if t.ancho(&prueba, e) <= ancho { bien = medio } else { mal = medio }
    }
    let corto: String = letras[..bien].iter().collect();
    format!("{}…", corto.trim_end())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn recorta_a_la_medida() {
        let t = Textos::nuevo().unwrap();
        let e = Estilo::normal(13.0);
        let corto = recortar(&t, "Un título bastante largo que no cabe", e, 120.0);
        assert!(corto.ends_with('…') && corto.starts_with("Un t"));
        assert!(t.ancho(&corto, e) <= 120.0 && t.ancho(&corto, e) > 90.0);
    }
}
