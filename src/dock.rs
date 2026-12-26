// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! El dock: apps fijadas y abiertas, inicio, escritorio, papelera y música.
//!
//! Puede ir abajo, a la izquierda o a la derecha. Por eso las medidas no se cuentan en "ancho" y
//! "alto", sino a lo largo del borde y hacia adentro de la pantalla.

use crate::ajustes::{Ajustes, Num, Op, Si};
use crate::apps::App;
use crate::ayudante::Icono;
use crate::idioma::tr;
use crate::lienzo::{Caja, Imagen, Lienzo};
use crate::menus::Lugar;
use crate::musica::{Musica, Orden};
use crate::portada;
use crate::superficie::{Lado, Superficie};
use crate::tema::Tema;
use crate::texto::{Alinear, Estilo, Textos};
use crate::trazos::{self, Icono as Trazo};
use crate::vistas::{self, Que};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Shell::{SHSTOCKICONID, SIID_DESKTOPPC, SIID_RECYCLER, SIID_RECYCLERFULL};

/// Lo que se puede tocar en el dock.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pieza {
    Inicio,
    Escritorio,
    App(usize),
    Papelera,
    Tarjeta,
    Musica(Orden),
}

/// Todo lo que el dock muestra.
pub struct Contenido<'a> {
    pub apps: &'a [App],
    pub musica: Option<&'a Musica>,
    pub papelera_llena: bool,
    /// La ventana que está al frente.
    pub frente: isize,
    pub tema: &'a Tema,
    pub ajustes: &'a Ajustes,
}

// Medidas sin escala. Las demás vienen de los ajustes.
/// Lugar para el nombre de lo que está bajo el mouse, hacia adentro de la pantalla.
const NOMBRE: f32 = 40.0;
const NOMBRE_AL_LADO: f32 = 280.0;
/// Lugar libre en los extremos, para los nombres y para lo que crece.
const AIRE: f32 = 130.0;
const MUSICA: f32 = 138.0;
const RADIO: f32 = 16.0;
/// Cuánto de su espacio ocupa el dibujo de cada ícono. El resto es aire.
const DIBUJO: f32 = 0.7;
/// Hasta cuántos íconos de distancia se nota que el mouse está cerca.
const ALCANCE: f32 = 2.4;

/// Un ícono en su medida justa y, si puede crecer, también en grande.
#[derive(Clone)]
pub struct Dibujo {
    /// De qué app es, o cuál de los de Windows.
    de: String,
    /// Cuál es, entre los que esa app puede tener. Si se le elige otra imagen, o su ventana la cambia, ya es otro.
    clave: String,
    /// Para qué lados se hizo. El grande es 0 si no va a crecer.
    lados: (i32, i32),
    justo: Option<Imagen>,
    grande: Option<Imagen>,
    /// Es el que hay por mientras: su logo o la imagen elegida todavía no llega.
    a_medias: bool,
}

/// De dónde sale un ícono.
#[derive(Clone, Copy)]
enum Fuente<'a> {
    App(&'a App),
    /// Uno de los de Windows, con el nombre que se le da aquí.
    Sistema(&'static str),
}

pub struct Dock {
    pub s: Superficie,
    zonas: Vec<(Pieza, Caja)>,
    encima: Option<Pieza>,
    /// Los íconos ya leídos. Pesan poco, y leerlos de nuevo cada vez haría lento al dock.
    iconos: Vec<Dibujo>,
    /// Para qué lados se necesitan ahora, y desde cuándo.
    lados: (i32, i32),
    con_estos_lados: Instant,
    /// Un resumen de cuáles se necesitan: mientras no cambie, no hay nada que revisar.
    resumen: u64,
    /// Si falta leer alguno, y si por eso hay algo que todavía no se puede mostrar. Los que solo cambiaron de tamaño
    /// se ven estirados mientras llegan.
    pub le_faltan: bool,
    pub incompleto: bool,
    /// Llegaron imágenes que algunos esperaban.
    por_revisar: bool,
    /// El fondo de la tarjeta de música, con los colores de su portada.
    tarjeta: Option<Arc<portada::Fondo>>,
    /// Dónde está el mouse a lo largo del dock, contado desde el centro y sin escala.
    mouse: Option<f32>,
    /// Cuánto han crecido los íconos, de 0 a 1: así crecen y se achican de a poco.
    crecido: f32,
    /// Cuándo se dibujó, y si desde entonces cambió algo que todavía no se ve.
    pub pintado: Instant,
    pub pendiente: bool,
}

/// Un elemento por dibujar.
#[derive(Clone, Copy, PartialEq)]
enum Parte {
    Pieza(Pieza),
    Separador,
    Tarjeta,
}

impl Parte {
    /// Lo que ocupa a lo largo del dock.
    fn largo(&self, icono: f32, de_pie: bool) -> f32 {
        match self {
            Parte::Pieza(_) => icono,
            Parte::Separador => 1.0,
            // De pie no cabe el título de la canción: queda la carátula sola.
            Parte::Tarjeta if de_pie => icono,
            Parte::Tarjeta => MUSICA,
        }
    }
}

/// Pasa de medidas "a lo largo" y "hacia adentro" a una caja en la ventana.
#[derive(Clone, Copy)]
struct Eje {
    lado: Lado,
    /// Cuánto mide la ventana hacia adentro.
    fondo: f32,
    /// Lo que separa al dock del borde de la ventana. Es parte de ella para poder tocar los íconos desde el
    /// borde mismo de la pantalla, sin apuntarles.
    aire: f32,
}

impl Eje {
    /// `m` es a lo largo del borde; `k` es la distancia desde la orilla del dock.
    fn caja(&self, m: f32, largo: f32, k: f32, grosor: f32) -> Caja {
        let k = k + self.aire;
        match self.lado {
            Lado::Abajo => Caja::nueva(m, self.fondo - k - grosor, largo, grosor),
            Lado::Arriba => Caja::nueva(m, k, largo, grosor),
            Lado::Izquierda => Caja::nueva(k, m, grosor, largo),
            Lado::Derecha => Caja::nueva(self.fondo - k - grosor, m, grosor, largo),
        }
    }
}

impl Dock {
    /// `iconos` son los que ya tenía el dock anterior, si había uno.
    pub fn nuevo(s: Superficie, iconos: Vec<Dibujo>) -> Self {
        Self {
            s,
            zonas: Vec::new(),
            encima: None,
            iconos,
            lados: (0, 0),
            con_estos_lados: Instant::now(),
            resumen: 0,
            le_faltan: false,
            incompleto: false,
            por_revisar: false,
            tarjeta: None,
            mouse: None,
            crecido: 0.0,
            pintado: Instant::now(),
            pendiente: false,
        }
    }

    /// Lo que ocupa hacia adentro de la pantalla, con su margen a ambos lados.
    pub fn grosor(a: &Ajustes, u: f32) -> f32 {
        (a.num(Num::Icono) + 2.0 * a.num(Num::Relleno) + 2.0 * a.num(Num::Margen)) * u
    }

    /// Se llama al esconderse.
    pub fn descansar(&mut self) {
        self.zonas.clear();
        self.encima = None;
        self.tarjeta = None;
        self.mouse = None;
        self.crecido = 0.0;
    }

    // ---- Mouse ----

    pub fn pieza_en(&self, p: POINT) -> Option<Pieza> {
        let (x, y) = self.s.adentro(p);
        // Los botones de la música están sobre su tarjeta: por eso se busca desde el final.
        self.zonas.iter().rev().find(|(_, c)| c.contiene(x, y)).map(|(z, _)| *z)
    }

    /// A lo largo del borde, el centro de una caja.
    fn medio(&self, c: &Caja) -> f32 {
        if self.s.lado.vertical() { c.y + c.h / 2.0 } else { c.x + c.w / 2.0 }
    }

    /// La app más cercana a un punto de la pantalla, para ordenarlas arrastrando.
    pub fn app_en(&self, p: POINT) -> Option<usize> {
        let (x, y) = self.s.adentro(p);
        let m = if self.s.lado.vertical() { y } else { x };
        let apps = self.zonas.iter().filter_map(|(p, c)| if let Pieza::App(i) = p { Some((*i, (self.medio(c) - m).abs())) } else { None });
        apps.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
    }

    /// Dónde abrir un menú, al lado de lo que está bajo el mouse y sin tapar el dock.
    pub fn lugar_del_menu(&self, p: POINT) -> Lugar {
        let (x, y) = self.s.adentro(p);
        let c = self.zonas.iter().find(|(_, c)| c.contiene(x, y)).map_or(Caja::nueva(x, y, 0.0, 0.0), |z| z.1);
        let (a, aire, o) = (self.s.activa, 6.0 * self.s.u(), self.s.origen);
        let (x, y) = match self.s.lado {
            Lado::Abajo => (c.x + c.w / 2.0, a.y - aire),
            Lado::Arriba => (c.x + c.w / 2.0, a.y + a.h + aire),
            Lado::Izquierda => (a.x + a.w + aire, c.y + c.h / 2.0),
            Lado::Derecha => (a.x - aire, c.y + c.h / 2.0),
        };
        Lugar { x: o.x + x as i32, y: o.y + y as i32, desde: self.s.lado }
    }

    /// Recuerda qué hay bajo el mouse, y dónde está. Devuelve si hay que dibujar de nuevo.
    pub fn pasar_por(&mut self, pieza: Option<Pieza>, p: Option<POINT>, crece: bool) -> bool {
        let cambio = self.encima != pieza;
        self.encima = pieza;
        let antes = self.mouse;
        if let Some(p) = p.filter(|_| crece) {
            let (m, desde, hasta) =
                if self.s.lado.vertical() { (p.y, self.s.monitor.top, self.s.monitor.bottom) } else { (p.x, self.s.monitor.left, self.s.monitor.right) };
            self.mouse = Some((m as f32 - (desde + hasta) as f32 / 2.0) / self.s.u());
        } else if p.is_none() || !crece {
            self.mouse = None;
        }
        cambio || (crece && self.mouse.is_some() && self.mouse != antes)
    }

    /// Hasta dónde tienen que crecer los íconos, de 0 a 1.
    fn meta(&self, crece: bool) -> f32 {
        if crece && self.mouse.is_some() { 1.0 } else { 0.0 }
    }

    pub fn va_a_cambiar(&self, crece: bool) -> bool {
        self.crecido != self.meta(crece)
    }

    /// Hace crecer o achicarse los íconos de a poco. Devuelve si hay que dibujar.
    pub fn animar(&mut self, segundos: f32, crece: bool) -> bool {
        if !self.va_a_cambiar(crece) {
            return false;
        }
        let meta = self.meta(crece);
        let paso = segundos / 0.11;
        self.crecido = if meta > self.crecido { (self.crecido + paso).min(1.0) } else { (self.crecido - paso).max(0.0) };
        true
    }

    // ---- Dibujo ----

    /// Cuánto mide la pantalla a lo largo del dock.
    fn pantalla(&self) -> i32 {
        let m = self.s.monitor;
        if self.s.lado.vertical() { m.bottom - m.top } else { m.right - m.left }
    }

    /// Cuánto mide un ícono, sin escala. Si hay tantas apps que no caben, se achican.
    fn icono_que_cabe(&self, a: &Ajustes, partes: &[Parte]) -> f32 {
        let maximo = self.pantalla() as f32 / self.s.u() - 2.0 * a.num(Num::Margen).max(8.0);
        let sumar = |icono: f32| partes.iter().map(|p| p.largo(icono, self.s.lado.vertical())).sum::<f32>();
        let fijo = sumar(0.0);
        let cuantos = (sumar(1.0) - fijo).max(1.0);
        a.num(Num::Icono).min(((maximo - fijo - huecos(partes, a) - 2.0 * a.num(Num::Relleno)) / cuantos).max(16.0))
    }

    /// `lejos` es la distancia al borde de la pantalla: su margen, más lo que ya haya ahí.
    pub fn pintar(&mut self, c: &Contenido, t: &Textos, lejos: f32) {
        (self.pintado, self.pendiente) = (Instant::now(), false);
        let (a, u, lado, m) = (c.ajustes, self.s.u(), self.s.lado, self.s.monitor);
        let (relleno, separacion) = (a.num(Num::Relleno), a.num(Num::Separacion));
        let aumento = a.num(Num::Aumento) / 100.0;
        let partes = partes(c);
        let icono = self.icono_que_cabe(a, &partes);
        let largo_de = |p: &Parte| p.largo(icono, lado.vertical());
        let largo = partes.iter().map(largo_de).sum::<f32>() + huecos(&partes, a) + 2.0 * relleno;
        let grosor = icono + 2.0 * relleno;

        // Los que están cerca del mouse crecen. Todo se corre para que lo que está debajo no se mueva.
        let mut sitios = Vec::with_capacity(partes.len());
        let mut x = -largo / 2.0 + relleno;
        for p in &partes {
            let w = largo_de(p);
            let crece = matches!(p, Parte::Pieza(_));
            let cerca = self.mouse.map_or(0.0, |r| ((r - x - w / 2.0) / (icono * ALCANCE)).abs());
            let factor = if crece && self.mouse.is_some() && cerca < 1.0 {
                1.0 + aumento * self.crecido * (cerca * std::f32::consts::FRAC_PI_2).cos().powi(2)
            } else {
                1.0
            };
            sitios.push((x, w, factor));
            x += w + separacion;
        }
        let extra: f32 = sitios.iter().map(|s| s.1 * (s.2 - 1.0)).sum();
        // Cuánto se estira lo que queda antes del mouse.
        let antes = self.mouse.map_or(extra / 2.0, |r| sitios.iter().map(|&(x, w, f)| ((r - x) / w).clamp(0.0, 1.0) * w * (f - 1.0)).sum());

        // La ventana lleva aire en los extremos y, hacia adentro, lugar para los nombres y lo que crece.
        let hacia_adentro = if lado.vertical() { NOMBRE_AL_LADO } else { NOMBRE } + icono * aumento;
        let total_m = (((largo + 2.0 * AIRE) * u).round() as i32).min(self.pantalla());
        // Entre el dock y el borde puede haber otra barra: de lo que los separa, solo es suyo su margen.
        let aire = (a.num(Num::Margen) * u).min(lejos).round().max(0.0);
        let total_k = ((grosor + hacia_adentro) * u).round() as i32 + aire as i32;
        let (ancho, alto) = if lado.vertical() { (total_k, total_m) } else { (total_m, total_k) };
        let (centro_x, centro_y) = ((m.left + m.right - ancho) / 2, (m.top + m.bottom - alto) / 2);
        let lejos = lejos.round() as i32 - aire as i32;
        self.s.origen = match lado {
            Lado::Abajo => POINT { x: centro_x, y: m.bottom - alto - lejos },
            Lado::Arriba => POINT { x: centro_x, y: m.top + lejos },
            Lado::Izquierda => POINT { x: m.left + lejos, y: centro_y },
            Lado::Derecha => POINT { x: m.right - ancho - lejos, y: centro_y },
        };
        let eje = Eje { lado, fondo: total_k as f32, aire };
        let cero = total_m as f32 / 2.0;
        let caja = {
            let desde = (cero + (-largo / 2.0 - antes) * u).round();
            eje.caja(desde, ((largo + extra) * u).round(), 0.0, (grosor * u).round())
        };
        self.s.activa = caja;

        let en_puntos = (icono * u).round();
        self.poner_iconos(c, lados(en_puntos, a), &[]);
        let caratula = c.musica.and_then(|m| m.caratula.as_ref()).filter(|_| a.si(Si::MusicaConPortada));
        self.tarjeta = caratula.map(|k| portada::fondo(k, c.tema));
        self.zonas.clear();
        let Some(l) = self.s.preparar(ancho, alto) else { return };
        let tema = c.tema;
        l.caja(caja, tema.r(RADIO) * u, tema.fondo_al(1.0 - a.num(Num::TransparenciaDock) / 100.0));
        l.borde(caja, tema.r(RADIO) * u, u.max(1.0), tema.contorno);

        let mut nombre_en: Option<(String, Caja)> = None;
        let mut corrido = -antes;
        for (parte, &(x, w, factor)) in partes.iter().zip(&sitios) {
            let largo = w * factor;
            let desde = cero + (x + corrido) * u;
            corrido += largo - w;
            let sitio = if factor == 1.0 {
                eje.caja(desde.round(), (largo * u).round(), (relleno * u).round(), en_puntos)
            } else {
                eje.caja(desde, largo * u, relleno * u, icono * factor * u)
            };
            match *parte {
                Parte::Separador => {
                    let c = eje.caja(desde.round(), u.max(1.0), (relleno + icono * 0.24) * u, icono * 0.52 * u);
                    l.caja(c, 0.0, tema.contorno.al(if tema.contorno.a == 0 { 0.1 } else { tema.contorno.a as f32 / 255.0 }));
                }
                Parte::Tarjeta => {
                    let Some(m) = c.musica else { continue };
                    self.zonas.push((Pieza::Tarjeta, sitio));
                    let con_icono = a.si(Si::IconoReproductor);
                    let tema = self.tarjeta.as_ref().map_or(tema, |f| &f.tema);
                    if lado.vertical() {
                        portada::dibujar(l, sitio, Some(m), tema.r(9.0) * u, con_icono, false, tema);
                    } else {
                        match &self.tarjeta {
                            Some(f) => l.imagen_en(sitio, &f.colores, tema.r(9.0) * u),
                            None => l.caja(sitio, tema.r(9.0) * u, tema.carril),
                        }
                        portada::dibujar(l, Caja { w: sitio.h, ..sitio }, Some(m), tema.r(9.0) * u, con_icono, false, tema);
                        self.zonas.extend(titulo_y_botones(l, sitio, m, tema, t, u, self.encima));
                    }
                    if self.encima == Some(Pieza::Tarjeta) {
                        nombre_en = Some((nombre(Pieza::Tarjeta, c), sitio));
                    }
                }
                Parte::Pieza(p) => {
                    // La zona llega hasta la mitad del hueco y hasta el borde, para que no haya puntos muertos.
                    let medio = separacion * u / 2.0;
                    let zona = eje.caja(desde - medio, largo * u + 2.0 * medio, -aire, aire + (relleno + icono * factor).max(grosor) * u);
                    self.zonas.push((p, zona));
                    if self.encima == Some(p) {
                        if aumento == 0.0 {
                            l.caja(sitio, tema.r(10.0) * u, tema.realce);
                        }
                        nombre_en = Some((nombre(p, c), sitio));
                    }
                    dibujar_pieza(l, p, sitio, c, &self.iconos, t);
                    if let Pieza::App(i) = p
                        && let Some(app) = c.apps.get(i)
                    {
                        // La marca va entre el ícono y el borde.
                        let v = icono / 40.0;
                        let centro = desde + largo * u / 2.0;
                        let punto =
                            |m: f32, largo: f32| eje.caja(centro + (m - largo / 2.0) * v * u, largo * v * u, (relleno - 4.0 * v).max(1.0) * u, 2.8 * v * u);
                        marcas(l, app, c, punto);
                    }
                }
            }
        }

        if let Some((texto, sitio)) = nombre_en.filter(|(t, _)| a.si(Si::NombresDock) && !t.is_empty()) {
            let e = Estilo::normal(12.5 * u);
            let w = t.ancho(&texto, e).min(250.0 * u);
            let (w, h, aire) = ((w + 20.0 * u).round(), (26.0 * u).round(), 8.0 * u);
            let (x, y) = match lado {
                Lado::Abajo => (sitio.x + (sitio.w - w) / 2.0, sitio.y.min(caja.y) - h - aire),
                Lado::Arriba => (sitio.x + (sitio.w - w) / 2.0, (sitio.y + sitio.h).max(caja.y + caja.h) + aire),
                Lado::Izquierda => ((sitio.x + sitio.w).max(caja.x + caja.w) + aire, sitio.y + (sitio.h - h) / 2.0),
                Lado::Derecha => (sitio.x.min(caja.x) - w - aire, sitio.y + (sitio.h - h) / 2.0),
            };
            let c = Caja::nueva(x.round().clamp(0.0, (ancho as f32 - w).max(0.0)), y.round().max(0.0), w, h);
            l.caja(c, tema.r(8.0) * u, tema.fondo_al(0.97));
            l.borde(c, tema.r(8.0) * u, u.max(1.0), tema.contorno);
            t.en_caja(l, &texto, e, tema.texto, c.hacia_adentro(4.0 * u), Alinear::Centro);
        }
        let entero = eje.caja(cero + (-largo / 2.0 - antes) * u, (largo + extra) * u, -aire, aire + grosor * u);
        l.tocable(entero);
        // Los íconos que crecieron se asoman.
        let holgado = entero.hacia_adentro(-0.5);
        let asoma = |z: &Caja| z.x < holgado.x || z.y < holgado.y || z.x + z.w > holgado.x + holgado.w || z.y + z.h > holgado.y + holgado.h;
        self.zonas.iter().filter(|(_, z)| asoma(z)).for_each(|(_, z)| l.tocable(*z));
        self.s.publicar();
    }

    /// Sus íconos, para el dock que lo va a reemplazar.
    pub fn soltar_iconos(&mut self) -> Vec<Dibujo> {
        std::mem::take(&mut self.iconos)
    }

    /// Deja listos los íconos antes de que haga falta mostrarlos.
    pub fn preparar_iconos(&mut self, c: &Contenido, llegados: &[Icono]) {
        let icono = self.icono_que_cabe(c.ajustes, &partes(c));
        self.poner_iconos(c, lados((icono * self.s.u()).round(), c.ajustes), llegados);
    }

    /// Pone los íconos que hayan llegado. Mientras llega uno, se queda el que había.
    fn poner_iconos(&mut self, c: &Contenido, lados: (i32, i32), llegados: &[Icono]) {
        let resumen = resumir(c, lados);
        let revisar = std::mem::take(&mut self.por_revisar);
        if resumen == self.resumen && !revisar && llegados.is_empty() {
            return;
        }
        self.resumen = resumen;
        if lados != self.lados {
            self.con_estos_lados = Instant::now();
        }
        let mut habia = std::mem::take(&mut self.iconos);
        (self.lados, self.le_faltan, self.incompleto) = (lados, false, false);
        for f in fuentes(c) {
            let (de, clave) = (f.de(), f.clave(c.ajustes));
            let mut sacar = |sirve: &dyn Fn(&Dibujo) -> bool| habia.iter().position(sirve).map(|i| habia.swap_remove(i));
            if let Some(d) = sacar(&|d| d.clave == clave && d.lados == lados && !(revisar && d.a_medias)) {
                self.iconos.push(d);
                continue;
            }
            let (elegida, a_medias) = match f {
                Fuente::App(x) => mejor_imagen(x, c.ajustes, lados.0.max(lados.1)),
                Fuente::Sistema(_) => (None, false),
            };
            let nuevo = |justo, grande| Dibujo { de: de.clone(), clave: clave.clone(), lados, justo, grande, a_medias };
            let sello = f.sello();
            let puesto = if let Some(i) = elegida {
                let en = |n: i32| (n > 0).then(|| if i.ancho == n { Imagen::clone(&i) } else { i.a_lado(n) });
                Some(nuevo(en(lados.0), en(lados.1)))
            } else {
                let llegado = llegados.iter().find(|i| i.sello == sello && i.lados == lados);
                llegado.map(|i| nuevo(i.justo.clone(), i.grande.clone()))
            };
            // Si se le acaba de elegir otra imagen, esa viene en camino: no hay que volver a la suya por un instante.
            let viene_otra = a_medias && matches!(f, Fuente::App(x) if c.ajustes.imagen_de(&x.quien()).is_some());
            let puesto = puesto.or_else(|| {
                let d = sacar(&|d| d.clave == clave).or_else(|| sacar(&|d| d.de == de));
                self.le_faltan |= d.as_ref().is_none_or(|d| !viene_otra && (d.clave != clave || d.lados != lados));
                self.incompleto |= d.is_none() && matches!(f, Fuente::App(_));
                d
            });
            self.iconos.extend(puesto);
        }
    }

    /// ¿Hay que leer íconos ahora? Mientras alguien les cambia el tamaño no vale la pena: se ven estirados, y se leen
    /// cuando se queda quieto.
    pub fn quiere_leer(&self) -> bool {
        self.incompleto || (self.le_faltan && self.con_estos_lados.elapsed() > Duration::from_millis(120))
    }

    /// En qué lados necesita sus íconos.
    pub fn lados(&self) -> (i32, i32) {
        self.lados
    }

    /// Los sellos de los que no necesita leer.
    pub fn listos(&self, c: &Contenido) -> Vec<String> {
        let esta = |f: &Fuente| {
            let clave = f.clave(c.ajustes);
            self.iconos.iter().any(|d| d.clave == clave && d.lados == self.lados)
        };
        fuentes(c).iter().filter(|f| esta(f)).map(Fuente::sello).collect()
    }

    /// Llegaron imágenes que faltaban: los íconos que estaban por mientras se cambian por las definitivas.
    pub fn llegaron_vistas(&mut self) {
        self.por_revisar = true;
    }

    /// El ícono de una app como se está mostrando.
    pub fn imagen_de(&self, app: &App) -> Option<&Imagen> {
        let de = app.clave();
        self.iconos.iter().find(|d| d.de == de)?.justo.as_ref()
    }
}

// Los íconos de Windows van junto a los de las apps, con un nombre que ninguna puede tener.
const PAPELERA: &str = "\npapelera";
const PAPELERA_LLENA: &str = "\npapelera llena";
const ESCRITORIO: &str = "\nescritorio";

impl Fuente<'_> {
    /// De quién es, tenga la imagen que tenga.
    fn de(&self) -> String {
        match self {
            Fuente::App(x) => x.clave(),
            Fuente::Sistema(PAPELERA_LLENA) => PAPELERA.to_string(),
            Fuente::Sistema(cual) => cual.to_string(),
        }
    }

    /// Lo que distingue a su propia imagen, la que hay que leer.
    fn sello(&self) -> String {
        match self {
            Fuente::App(x) => x.sello(),
            Fuente::Sistema(cual) => cual.to_string(),
        }
    }

    /// Lo que distingue a la que se muestra, que puede ser una elegida.
    fn clave(&self, a: &Ajustes) -> String {
        match self {
            Fuente::App(x) => format!("{}\t{}", x.sello(), a.imagen_de(&x.quien()).unwrap_or_default()),
            Fuente::Sistema(cual) => cual.to_string(),
        }
    }
}

/// Los íconos que el dock muestra.
fn fuentes<'a>(c: &Contenido<'a>) -> Vec<Fuente<'a>> {
    c.apps.iter().map(Fuente::App).chain(de_windows(c).into_iter().map(|(cual, _)| Fuente::Sistema(cual))).collect()
}

fn resumir(c: &Contenido, lados: (i32, i32)) -> u64 {
    let mut h = DefaultHasher::new();
    (lados, &c.ajustes.imagenes, de_windows(c).iter().map(|d| d.0).collect::<Vec<_>>()).hash(&mut h);
    c.apps.iter().for_each(|x| x.resumir_sello(&mut h));
    h.finish()
}

/// Los que Windows dibuja para lo suyo, si se eligió usar esos.
pub fn de_windows(c: &Contenido) -> Vec<(&'static str, SHSTOCKICONID)> {
    let papelera = if c.papelera_llena { (PAPELERA_LLENA, SIID_RECYCLERFULL) } else { (PAPELERA, SIID_RECYCLER) };
    let todos = [(Si::VerPapelera, papelera), (Si::VerEscritorio, (ESCRITORIO, SIID_DESKTOPPC))];
    todos.into_iter().filter(|(ver, _)| c.ajustes.si(Si::IconosDeWindows) && c.ajustes.si(*ver)).map(|t| t.1).collect()
}

/// La imagen elegida para la app o, si es una página, su logo. Dice también si todavía puede llegar.
fn mejor_imagen(app: &App, a: &Ajustes, lado: i32) -> (Option<Arc<Imagen>>, bool) {
    if let Some(ruta) = a.imagen_de(&app.quien()) {
        match vistas::pedir_justa(Que::Elegida(ruta.to_string()), lado, lado) {
            (Some(None), _) => {} // ya no está ese archivo
            (imagen, lista) => return (imagen.flatten(), !lista),
        }
    }
    let Some(url) = app.direccion() else { return (None, false) };
    let (logo, lista) = vistas::pedir_justa(Que::Logo(url), lado, lado);
    let logo = logo.flatten();
    let falta = logo.is_none() || !lista;
    (logo, falta)
}

/// De cuántos puntos se necesita el dibujo de un ícono: como se ve siempre y, si crece con el mouse, en grande.
fn lados(icono: f32, a: &Ajustes) -> (i32, i32) {
    let dibujo = |lado: f32| (lado * DIBUJO / 2.0).round() as i32 * 2;
    let aumento = a.num(Num::Aumento) / 100.0;
    (dibujo(icono), if aumento > 0.0 { dibujo(icono * (1.0 + aumento)) } else { 0 })
}

/// Lo que suman los espacios entre una parte y otra.
fn huecos(partes: &[Parte], a: &Ajustes) -> f32 {
    (partes.len() as f32 - 1.0).max(0.0) * a.num(Num::Separacion)
}

fn partes(c: &Contenido) -> Vec<Parte> {
    let a = c.ajustes;
    let mut v = Vec::new();
    v.extend(a.si(Si::VerInicio).then_some(Parte::Pieza(Pieza::Inicio)));
    v.extend(a.si(Si::VerEscritorio).then_some(Parte::Pieza(Pieza::Escritorio)));
    v.push(Parte::Separador);
    v.extend((0..c.apps.len()).map(|i| Parte::Pieza(Pieza::App(i))));
    v.push(Parte::Separador);
    v.extend(a.si(Si::VerPapelera).then_some(Parte::Pieza(Pieza::Papelera)));
    v.extend((a.si(Si::VerMusica) && c.musica.is_some()).then_some(Parte::Tarjeta));
    // Un separador sirve solo si hay algo a cada lado.
    v.dedup();
    let desde = v.iter().take_while(|p| **p == Parte::Separador).count();
    v.drain(..desde);
    while v.last() == Some(&Parte::Separador) {
        v.pop();
    }
    v
}

fn nombre(p: Pieza, c: &Contenido) -> String {
    match p {
        Pieza::Inicio => tr("Inicio").into(),
        Pieza::Escritorio => tr("Mostrar escritorio").into(),
        Pieza::Papelera if c.papelera_llena => tr("Papelera").into(),
        Pieza::Papelera => tr("Papelera (vacía)").into(),
        Pieza::App(i) => c.apps.get(i).map(|a| a.fija.nombre.clone()).unwrap_or_default(),
        Pieza::Tarjeta => c.musica.map_or(String::new(), |m| match m.artista.as_str() {
            "" => m.titulo.clone(),
            artista => format!("{} · {artista}", m.titulo),
        }),
        Pieza::Musica(_) => String::new(),
    }
}

fn dibujar_pieza(l: &mut Lienzo, p: Pieza, c: Caja, contenido: &Contenido, iconos: &[Dibujo], t: &Textos) {
    let tema = contenido.tema;
    let v = c.w / 40.0; // los dibujos están pensados para un espacio de 40
    let (de, que) = match p {
        Pieza::Inicio => (String::new(), Some(Trazo::Inicio)),
        Pieza::Escritorio => (ESCRITORIO.to_string(), Some(Trazo::Escritorio)),
        Pieza::Papelera => (PAPELERA.to_string(), Some(Trazo::Papelera { llena: contenido.papelera_llena })),
        Pieza::App(i) => (contenido.apps.get(i).map(App::clave).unwrap_or_default(), None),
        _ => return,
    };
    let imagen = iconos.iter().find(|d| d.de == de).and_then(|d| Some((d.justo.as_ref()?, d.grande.as_ref())));
    let lado = c.w * DIBUJO;
    match (imagen, que) {
        (Some((justo, _)), _) if (justo.ancho as f32 - lado).abs() < 1.5 => {
            let orilla = (c.w - justo.ancho as f32) / 2.0;
            l.imagen((c.x + orilla).round() as i32, (c.y + orilla).round() as i32, justo);
        }
        (Some((justo, grande)), _) => {
            let orilla = (c.w - lado) / 2.0;
            l.imagen_en(Caja::nueva(c.x + orilla, c.y + orilla, lado, lado), grande.unwrap_or(justo), 0.0);
        }
        (None, Some(que)) => trazos::dibujar(l, que, c.hacia_adentro(8.2 * v), tema.texto, tema),
        (None, None) => {
            // Sin ícono: su inicial.
            let dentro = c.hacia_adentro(6.0 * v);
            l.caja(dentro, tema.r(8.0) * v, tema.carril);
            let nombre = if let Pieza::App(i) = p { contenido.apps.get(i).map(|a| a.fija.nombre.as_str()) } else { None };
            let inicial: String = nombre.and_then(|n| n.chars().next()).unwrap_or('?').to_uppercase().collect();
            t.en_caja(l, &inicial, Estilo::fuerte(14.0 * v), tema.texto, dentro, Alinear::Centro);
        }
    }
}

/// Junto a cada app abierta: un punto por ventana (hasta tres), o una barrita si está al frente.
fn marcas(l: &mut Lienzo, a: &App, c: &Contenido, punto: impl Fn(f32, f32) -> Caja) {
    let (tema, ajustes) = (c.tema, c.ajustes);
    if a.ventanas.is_empty() || ajustes.es(Op::MarcaDock, "nada") {
        return;
    }
    let mut marca = |c: Caja, color| l.caja(c, c.w.min(c.h) / 2.0, color);
    let al_frente = a.ventanas.contains(&c.frente);
    if al_frente && ajustes.es(Op::MarcaDock, "raya") {
        return marca(punto(0.0, 12.0), tema.acento);
    }
    let n = a.ventanas.len().min(3);
    for i in 0..n {
        let lugar = (i as f32 - (n as f32 - 1.0) / 2.0) * 5.4;
        marca(punto(lugar, 2.8), if al_frente { tema.acento } else { tema.suave });
    }
}

/// El título de lo que suena y sus botones, al lado de la portada. Devuelve las zonas de los botones.
fn titulo_y_botones(l: &mut Lienzo, c: Caja, m: &Musica, tema: &Tema, t: &Textos, u: f32, encima: Option<Pieza>) -> Vec<(Pieza, Caja)> {
    let (x0, w) = (c.x + c.h, c.w - c.h);
    let titulo = Caja::nueva(x0 + 8.0 * u, c.y + c.h * 0.06, w - 16.0 * u, c.h * 0.5);
    t.en_caja(l, &m.titulo, Estilo::fuerte(12.0 * u), tema.texto, titulo, Alinear::Centro);

    let (boton, alto) = (25.0 * u, c.h * 0.5);
    let cy = c.y + c.h * 0.71;
    let desde = x0 + (w - 3.0 * boton) / 2.0;
    let mut zonas = Vec::new();
    for (i, orden) in [Orden::Anterior, Orden::Pausa, Orden::Siguiente].into_iter().enumerate() {
        let b = Caja::nueva(desde + boton * i as f32, cy - alto / 2.0, boton, alto);
        let pieza = Pieza::Musica(orden);
        if encima == Some(pieza) {
            l.caja(b, tema.r(6.0) * u, tema.realce);
        }
        let que = match orden {
            Orden::Anterior => Trazo::Anterior,
            Orden::Siguiente => Trazo::Siguiente,
            Orden::Pausa if m.sonando => Trazo::Pausa,
            Orden::Pausa => Trazo::Seguir,
        };
        let lado = 15.0 * u;
        trazos::dibujar(l, que, Caja::nueva(b.x + (boton - lado) / 2.0, cy - lado / 2.0, lado, lado), tema.texto, tema);
        zonas.push((pieza, b));
    }
    zonas
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::ajustes::Fija;
    use crate::tema;
    use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint};
    use windows::core::w;

    fn dock() -> Dock {
        let monitor = unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) };
        Dock::nuevo(Superficie::crear(Default::default(), w!("STATIC"), monitor, Lado::Abajo).unwrap(), Vec::new())
    }

    fn icono(app: &App, lados: (i32, i32), tono: u32) -> Icono {
        let de = |lado: i32| (lado > 0).then(|| Imagen { ancho: lado, alto: lado, px: vec![tono; (lado * lado) as usize] });
        Icono { sello: app.sello(), lados, justo: de(lados.0), grande: de(lados.1) }
    }

    #[test]
    fn mientras_llega_un_icono_se_queda_el_que_habia() {
        let apps: Vec<App> = ["uno", "dos"].map(|n| App::de_fija(Fija { nombre: n.into(), abrir: format!("C:\\{n}.exe"), ..Default::default() })).into();
        let (mut a, t) = (Ajustes::default(), tema::armar(&Ajustes::default(), None));
        a.poner_num(Num::Aumento, 35.0);
        a.poner_si(Si::IconosDeWindows, false); // esos también se piden, y aquí no llegan
        fn con<'a>(apps: &'a [App], a: &'a Ajustes, t: &'a Tema) -> Contenido<'a> {
            Contenido { apps, musica: None, papelera_llena: false, frente: 0, tema: t, ajustes: a }
        }
        let mut d = dock();
        d.preparar_iconos(&con(&apps, &a, &t), &[]);
        assert!(d.incompleto && d.quiere_leer(), "sin ninguno todavía no se puede mostrar");

        // Llega uno, y falta el otro.
        let lados = d.lados();
        assert!(lados.1 > lados.0 && lados.0 > 0);
        d.preparar_iconos(&con(&apps, &a, &t), &[icono(&apps[0], lados, 7)]);
        assert!(d.incompleto);
        assert_eq!(d.listos(&con(&apps, &a, &t)), [apps[0].sello()]);
        d.preparar_iconos(&con(&apps, &a, &t), &[icono(&apps[1], lados, 9)]);
        assert!(!d.incompleto && !d.le_faltan && !d.quiere_leer());

        // Al cambiar de tamaño se ven los de antes, y no se leen mientras siga cambiando.
        a.poner_num(Num::Icono, a.num(Num::Icono) + 12.0);
        d.preparar_iconos(&con(&apps, &a, &t), &[]);
        assert!(d.le_faltan && !d.incompleto && !d.quiere_leer());
        assert_eq!(d.imagen_de(&apps[1]).map(|i| (i.ancho, i.px[0])), Some((lados.0, 9)));
        // Uno que venía en camino para el tamaño anterior ya no sirve.
        d.preparar_iconos(&con(&apps, &a, &t), &[icono(&apps[0], lados, 1)]);
        assert_eq!(d.imagen_de(&apps[0]).map(|i| i.px[0]), Some(7));
        let nuevos = d.lados();
        d.preparar_iconos(&con(&apps, &a, &t), &[icono(&apps[0], nuevos, 1), icono(&apps[1], nuevos, 2)]);
        assert!(!d.le_faltan);
        assert_eq!(d.imagen_de(&apps[1]).map(|i| (i.ancho, i.px[0])), Some((nuevos.0, 2)));

        // Una app sin imagen también queda lista: lleva su inicial.
        let otra = [App::de_fija(Fija { nombre: "tres".into(), abrir: "C:\\tres.exe".into(), ..Default::default() })];
        d.preparar_iconos(&con(&otra, &a, &t), &[Icono { sello: otra[0].sello(), lados: nuevos, justo: None, grande: None }]);
        assert!(!d.incompleto && !d.le_faltan && d.imagen_de(&otra[0]).is_none());
        d.s.destruir();
    }
}
