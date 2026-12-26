// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Los widgets en el escritorio: una ventana para cada uno, debajo de todas las demás.
//!
//! Cada ventana se dibuja solo cuando cambia algo de lo que muestra, y nunca si otra la tapa.

use crate::ajustes;
use crate::datos::{Datos, Necesita, expandir};
use crate::espectro;
use crate::lienzo::{Caja, Color, Lienzo};
use crate::pintar_widget::{self, Escena, Toque};
use crate::reloj;
use crate::superficie::segun_pantalla;
use crate::tema::Tema;
use crate::texto::Textos;
use crate::ventana_activa;
use crate::widgets::{self, Relleno, Tipo, Widget};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HINSTANCE, HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

/// A qué distancia se pegan a un borde o a otro widget al moverlos.
const IMAN: f32 = 8.0;
/// Lo que queda libre entre el borde de la pantalla y un widget pegado a él.
const ORILLA: f32 = 14.0;

/// Una pantalla: su lugar y la escala que tiene en Windows.
pub type Pantalla = (RECT, f32);

/// Con qué se dibuja todo.
#[derive(Clone, Copy)]
pub struct Colores<'a> {
    pub tema: &'a Tema,
    pub textos: &'a Textos,
}

struct Ventana {
    v: HWND,
    id: u32,
    u: f32,
    lugar: RECT,
    lienzo: Lienzo,
    zonas: Vec<(Toque, Caja)>,
    /// Lo que no se mueve, ya dibujado: sirve para no repetirlo en cada cuadro de los que bailan con la música.
    base: Option<Vec<u32>>,
    zonas_base: usize,
    mes: i32,
    bajada: usize,
    /// Un resumen de lo que muestra: si no cambia, no se dibuja.
    huella: u64,
    /// La ventana que la tapa, si hay una.
    tapada: Option<HWND>,
}

struct Agarre {
    v: HWND,
    desde: POINT,
    lugar: RECT,
    toque: Option<Toque>,
    moviendo: bool,
    /// El tamaño que tenía el widget, si se tomó de la esquina.
    tamano: Option<f32>,
}

pub struct Mesa {
    pub widgets: Vec<Widget>,
    ventanas: Vec<Ventana>,
    pantallas: Vec<Pantalla>,
    agarre: Option<Agarre>,
    encima: Option<(HWND, Toque)>,
    /// El widget que tiene el mouse encima: ese muestra la esquina para agrandarlo.
    sobre: Option<HWND>,
    /// Los widgets no se mueven ni cambian de tamaño.
    pub fijos: bool,
    /// Con Win+D el escritorio pasa adelante: los widgets lo siguen.
    escritorio_al_frente: bool,
    /// Cuándo se miró qué ventanas los tapan. Con `None` hay que mirarlo ahora.
    revisada: Option<Instant>,
    /// Desde cuándo no suena nada.
    silencio: Instant,
    /// El último segundo en que se repasaron todos.
    segundo: u16,
}

impl Mesa {
    pub fn nueva() -> Self {
        Self {
            widgets: ajustes::leer_widgets().map(|t| widgets::leer(&t)).unwrap_or_default(),
            ventanas: Vec::new(),
            pantallas: Vec::new(),
            agarre: None,
            encima: None,
            sobre: None,
            fijos: false,
            escritorio_al_frente: false,
            revisada: None,
            silencio: Instant::now(),
            segundo: u16::MAX,
        }
    }

    pub fn guardar(&self) {
        ajustes::guardar_widgets(&widgets::escribir(&self.widgets));
    }

    pub fn widget(&self, id: u32) -> Option<&Widget> {
        self.widgets.iter().find(|w| w.id == id)
    }

    pub fn widget_mut(&mut self, id: u32) -> Option<&mut Widget> {
        self.widgets.iter_mut().find(|w| w.id == id)
    }

    /// Qué hay que estar midiendo para los que se ven.
    pub fn necesita(&self) -> Necesita {
        let visibles = self.ventanas.iter().filter(|x| x.tapada.is_none()).filter_map(|x| self.widget(x.id));
        visibles.fold(Necesita::default(), |n, w| n.con(w.necesita()))
    }

    // ---- Ventanas ----

    /// Deja una ventana por widget, en su lugar y con su tamaño. Con `si` falso las quita todas.
    pub fn acomodar(&mut self, instancia: HINSTANCE, clase: PCWSTR, pantallas: &[Pantalla], si: bool, d: &Datos, c: Colores) {
        self.pantallas = pantallas.to_vec();
        let widgets = if si { self.widgets.as_slice() } else { &[] };
        self.ventanas.retain(|x| {
            let queda = widgets.iter().any(|w| w.id == x.id);
            if !queda {
                let _ = unsafe { DestroyWindow(x.v) };
            }
            queda
        });
        for w in widgets {
            let (lugar, u) = lugar_de(w, pantallas);
            let (ancho, alto) = (lugar.right - lugar.left, lugar.bottom - lugar.top);
            match self.ventanas.iter_mut().find(|x| x.id == w.id) {
                Some(x) => {
                    if (x.lienzo.ancho, x.lienzo.alto) != (ancho, alto)
                        && let Ok(l) = Lienzo::nuevo(ancho, alto)
                    {
                        x.lienzo = l;
                    }
                    (x.lugar, x.u) = (lugar, u);
                }
                None => {
                    if let Ok(x) = crear(instancia, clase, w.id, lugar, u) {
                        self.ventanas.push(x);
                    }
                }
            }
        }
        for i in 0..self.ventanas.len() {
            self.ventanas[i].tapada = None;
            self.pintar(i, d, c, true);
            self.ordenar(i);
        }
    }

    pub fn quitar_todas(&mut self) {
        for x in self.ventanas.drain(..) {
            let _ = unsafe { DestroyWindow(x.v) };
        }
    }

    /// La pone abajo de todo o, si así se eligió, siempre encima.
    fn ordenar(&self, i: usize) {
        let x = &self.ventanas[i];
        let arriba = self.escritorio_al_frente || self.widget(x.id).is_some_and(|w| w.encima);
        let sin_mover = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
        unsafe {
            if arriba {
                let _ = SetWindowPos(x.v, Some(HWND_TOPMOST), 0, 0, 0, 0, sin_mover);
            } else {
                let _ = SetWindowPos(x.v, Some(HWND_NOTOPMOST), 0, 0, 0, 0, sin_mover);
                let _ = SetWindowPos(x.v, Some(HWND_BOTTOM), 0, 0, 0, 0, sin_mover);
            }
        }
    }

    /// Cambió la ventana activa: hay que mirar de nuevo cuáles quedaron tapados.
    pub fn cambio_ventana(&mut self) {
        self.revisada = None;
    }

    /// Si con Win+D el escritorio pasó adelante, los widgets también, y al revés. Devuelve si el escritorio es la ventana
    /// activa, porque entonces puede cambiar en cualquier momento.
    pub fn revisar_escritorio(&mut self) -> bool {
        if self.ventanas.is_empty() {
            return false;
        }
        let (activo, encima) = escritorio_encima(|v| self.ventanas.iter().any(|x| x.v == v));
        // Una vez adelante, sigue ahí mientras no se vaya a otra ventana.
        let al_frente = activo && (encima || self.escritorio_al_frente);
        if al_frente != self.escritorio_al_frente {
            self.escritorio_al_frente = al_frente;
            self.revisada = None;
            (0..self.ventanas.len()).for_each(|i| self.ordenar(i));
        }
        activo
    }

    // ---- Dibujo ----

    /// Dibuja una ventana si cambió algo, o siempre si `obligado`.
    fn pintar(&mut self, i: usize, d: &Datos, c: Colores, obligado: bool) {
        let x = &mut self.ventanas[i];
        let Some(w) = self.widgets.iter().find(|w| w.id == x.id) else { return };
        let huella = huella(w, d, x.mes);
        let baila = w.piezas.iter().position(|p| p.tipo == Tipo::Espectro);
        if !obligado && huella == x.huella && baila.is_none() {
            return;
        }
        let encima = self.encima.as_ref().filter(|e| e.0 == x.v).map(|e| &e.1);
        let con_esquina = self.sobre == Some(x.v) && !self.fijos;
        let e = Escena { datos: d, tema: c.tema, textos: c.textos, mes: x.mes, bajada: x.bajada, encima, de_muestra: false, con_fuentes: true };
        let cuantas = w.piezas.len();
        if let (Some(k), Some(base), false) = (baila, &x.base, obligado || huella != x.huella) {
            // Solo cambió la música: se parte de lo que ya estaba dibujado.
            x.lienzo.pixeles().copy_from_slice(base);
            x.zonas.truncate(x.zonas_base);
            x.zonas.extend(pintar_widget::pintar_tramo(&mut x.lienzo, w, &e, 0.0, 0.0, x.u, k..cuantas));
        } else {
            // Casi transparente, pero no del todo: así el mouse también encuentra los espacios vacíos.
            x.lienzo.llenar(0x0100_0000);
            let k = baila.unwrap_or(cuantas);
            x.zonas = pintar_widget::pintar_tramo(&mut x.lienzo, w, &e, 0.0, 0.0, x.u, 0..k);
            x.zonas_base = x.zonas.len();
            x.base = baila.is_some().then(|| x.lienzo.pixeles().to_vec());
            x.zonas.extend(pintar_widget::pintar_tramo(&mut x.lienzo, w, &e, 0.0, 0.0, x.u, k..cuantas));
        }
        if con_esquina {
            // Mide lo mismo en todos, sin importar el tamaño de cada uno.
            let s = x.u * 100.0 / w.tamano;
            let centro = (x.lienzo.ancho as f32 - 11.0 * s, x.lienzo.alto as f32 - 11.0 * s);
            let llena = if encima == Some(&Toque::Esquina) { 1.25 } else { 1.0 };
            x.lienzo.disco(centro, 7.0 * llena * s, Color::nuevo(0, 0, 0, 90));
            x.lienzo.disco(centro, 5.8 * llena * s, Color::nuevo(255, 255, 255, 255));
            x.lienzo.disco(centro, 3.6 * llena * s, c.tema.acento);
            x.zonas.push((Toque::Esquina, Caja::nueva(centro.0 - 11.0 * s, centro.1 - 11.0 * s, 22.0 * s, 22.0 * s)));
        }
        x.huella = huella;
        let _ = x.lienzo.publicar(x.v, x.lugar.left, x.lugar.top, 255);
    }

    pub fn pintar_todo(&mut self, d: &Datos, c: Colores) {
        (0..self.ventanas.len()).for_each(|i| self.pintar(i, d, c, true));
    }

    /// Dibuja de nuevo los que llevan imágenes, porque llegaron algunas.
    pub fn pintar_los_de_imagenes(&mut self, d: &Datos, c: Colores) {
        for i in 0..self.ventanas.len() {
            if self.widget(self.ventanas[i].id).is_some_and(Widget::lleva_imagenes) {
                self.pintar(i, d, c, true);
            }
        }
    }

    /// ¿Toca repasarlos todos? Los que bailan con la música se dibujan 30 veces por segundo, pero
    /// para los demás basta con una.
    pub fn toca_todo(&self) -> bool {
        reloj::ahora().wSecond != self.segundo
    }

    /// Repasa lo que cambió. Devuelve en cuántos milisegundos hay que volver.
    pub fn vuelta(&mut self, todo: bool, d: &Datos, c: Colores) -> u32 {
        if self.ventanas.is_empty() {
            return 60_000;
        }
        if todo {
            self.segundo = d.t.wSecond;
        }
        if self.mirar_si_los_tapan() {
            self.segundo = u16::MAX; // alguno quedó a la vista: lo primero es medir lo que muestra
            return 10;
        }
        for i in 0..self.ventanas.len() {
            if self.ventanas[i].tapada.is_none() && (todo || self.ventanas[i].base.is_some()) {
                self.pintar(i, d, c, false);
            }
        }
        let n = self.necesita();
        if n.espectro {
            if espectro::niveles().iter().any(|v| *v > 0.015) {
                self.silencio = Instant::now();
            }
            // En silencio basta con mirar de vez en cuando.
            return if self.silencio.elapsed() < Duration::from_secs(2) { 33 } else { 250 };
        }
        if n.segundos || n.equipo {
            reloj::hasta_el_cambio(true)
        } else if n.musica {
            2000
        } else {
            // Un repaso cada tanto, por si llegó un dato de internet, y más seguido si alguno se puede destapar.
            let tapados = self.ventanas.iter().any(|x| x.tapada.is_some());
            reloj::hasta_el_cambio(false).min(if tapados { 1000 } else { 4000 })
        }
    }

    /// Los widgets que otra ventana tapa no se miden ni se dibujan. Devuelve si alguno se destapó.
    fn mirar_si_los_tapan(&mut self) -> bool {
        // Que se vaya lo que tapaba a uno tiene que notarse luego, y cuesta poco saberlo. Lo otro puede esperar.
        let destapado = self.ventanas.iter().any(|x| x.tapada.is_some_and(|v| !ventana_activa::sigue_tapando(v, &x.lugar)));
        if !destapado && self.revisada.is_some_and(|r| r.elapsed() < Duration::from_millis(2900)) {
            return false;
        }
        self.revisada = Some(Instant::now());
        let grandes = ventana_activa::grandes();
        let mut destapado = false;
        for x in &mut self.ventanas {
            let encima = self.escritorio_al_frente || self.widgets.iter().any(|w| w.id == x.id && w.encima);
            let antes = x.tapada;
            x.tapada = grandes.iter().find(|(_, r)| !encima && ventana_activa::cubre(r, &x.lugar)).map(|g| g.0);
            destapado |= antes.is_some() && x.tapada.is_none();
        }
        destapado
    }

    // ---- Mouse ----

    fn indice(&self, v: HWND) -> Option<usize> {
        self.ventanas.iter().position(|x| x.v == v)
    }

    pub fn id_de(&self, v: HWND) -> Option<u32> {
        self.indice(v).map(|i| self.ventanas[i].id)
    }

    fn toque_en(&self, i: usize, p: POINT) -> Option<Toque> {
        let x = &self.ventanas[i];
        let (px, py) = ((p.x - x.lugar.left) as f32, (p.y - x.lugar.top) as f32);
        x.zonas.iter().rev().find(|(_, c)| c.contiene(px, py)).map(|(t, _)| t.clone())
    }

    /// El mouse pasó por encima, o se fue con `None`.
    pub fn pasar_por(&mut self, v: HWND, p: Option<POINT>, d: &Datos, c: Colores) {
        let Some(i) = self.indice(v) else { return };
        if let (Some(p), Some(a)) = (p, &mut self.agarre) {
            if a.v == v && !self.fijos {
                let (dx, dy) = (p.x - a.desde.x, p.y - a.desde.y);
                a.moviendo |= (dx.abs().max(dy.abs())) as f32 > 5.0;
                if let Some(tamano) = a.tamano {
                    let (ancho, alto) = ((a.lugar.right - a.lugar.left) as f32, (a.lugar.bottom - a.lugar.top) as f32);
                    let veces = ((ancho + dx as f32) / ancho).max((alto + dy as f32) / alto);
                    let esquina = (a.lugar.left, a.lugar.top);
                    self.agrandar(i, esquina, tamano * veces, d, c);
                } else if a.moviendo {
                    let r = RECT { left: a.lugar.left + dx, top: a.lugar.top + dy, right: a.lugar.right + dx, bottom: a.lugar.bottom + dy };
                    self.mover(i, r);
                }
            }
            return;
        }
        let nuevo = p.and_then(|p| self.toque_en(i, p)).map(|t| (v, t));
        let sobre = p.map(|_| v);
        if sobre != self.sobre && (sobre.is_some() || self.sobre == Some(v)) {
            let antes = std::mem::replace(&mut self.sobre, sobre).and_then(|o| self.indice(o));
            if let Some(j) = antes.filter(|j| *j != i) {
                self.pintar(j, d, c, true);
            }
            self.pintar(i, d, c, true);
        }
        if nuevo != self.encima {
            let antes = std::mem::replace(&mut self.encima, nuevo).and_then(|(o, _)| self.indice(o));
            if let Some(j) = antes.filter(|j| *j != i) {
                self.pintar(j, d, c, true);
            }
            self.pintar(i, d, c, true);
        }
    }

    pub fn apretar(&mut self, v: HWND, p: POINT) {
        let Some(i) = self.indice(v) else { return };
        let (toque, id) = (self.toque_en(i, p), self.ventanas[i].id);
        let tamano = if toque == Some(Toque::Esquina) { self.widget(id).map(|w| w.tamano) } else { None };
        self.agarre = Some(Agarre { v, desde: p, lugar: self.ventanas[i].lugar, toque, moviendo: false, tamano });
    }

    /// ¿El mouse está en la esquina que agranda, o la está arrastrando?
    pub fn en_la_esquina(&self) -> bool {
        match &self.agarre {
            Some(a) => a.tamano.is_some(),
            None => self.encima.as_ref().is_some_and(|e| e.1 == Toque::Esquina),
        }
    }

    /// Cambia el tamaño de un widget sin mover su esquina de arriba.
    fn agrandar(&mut self, i: usize, (x, y): (i32, i32), tamano: f32, d: &Datos, c: Colores) {
        let id = self.ventanas[i].id;
        let (min, max, paso) = widgets::TAMANOS;
        let nuevo = ((tamano / paso).round() * paso).clamp(min, max);
        let Some(w) = self.widgets.iter_mut().find(|w| w.id == id).filter(|w| w.tamano != nuevo) else { return };
        w.tamano = nuevo;
        let (r, _) = lugar_de(w, &self.pantallas);
        let Some(&(m, _)) = self.pantallas.get(w.pantalla).or(self.pantallas.first()) else { return };
        w.x = parte(x, m.left, m.right - m.left - (r.right - r.left));
        w.y = parte(y, m.top, m.bottom - m.top - (r.bottom - r.top));
        let (lugar, u) = lugar_de(w, &self.pantallas);
        let Ok(lienzo) = Lienzo::nuevo(lugar.right - lugar.left, lugar.bottom - lugar.top) else { return };
        let v = &mut self.ventanas[i];
        (v.lienzo, v.lugar, v.u) = (lienzo, lugar, u);
        self.pintar(i, d, c, true);
    }

    /// Devuelve lo que se tocó, si fue un clic y no un arrastre.
    pub fn soltar(&mut self, v: HWND, p: POINT) -> Option<(u32, Toque)> {
        let i = self.indice(v)?;
        let a = self.agarre.take()?;
        if a.moviendo {
            self.guardar();
            return None;
        }
        let toque = self.toque_en(i, p)?;
        (a.toque.as_ref() == Some(&toque)).then_some((self.ventanas[i].id, toque))
    }

    /// ¿Se dejó en una pantalla con otra escala? Ahí le toca otro tamaño.
    pub fn cambio_de_escala(&self, v: HWND) -> bool {
        let Some(x) = self.indice(v).map(|i| &self.ventanas[i]) else { return false };
        self.widget(x.id).is_some_and(|w| (lugar_de(w, &self.pantallas).1 - x.u).abs() > 0.001)
    }

    pub fn olvidar_agarre(&mut self) {
        self.agarre = None;
    }

    /// Lo lleva a otro lugar, pegándolo a los bordes y a los demás si quedó muy cerca.
    fn mover(&mut self, i: usize, mut r: RECT) {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let centro = POINT { x: r.left + w / 2, y: r.top + h / 2 };
        let dentro = |m: &RECT| centro.x >= m.left && centro.x < m.right && centro.y >= m.top && centro.y < m.bottom;
        let n = self.pantallas.iter().position(|(m, _)| dentro(m)).unwrap_or(0);
        let Some(&(m, escala)) = self.pantallas.get(n) else { return };
        let (iman, orilla) = ((IMAN * escala) as i32, (ORILLA * escala) as i32);
        // Los lugares donde se puede pegar: los bordes, el centro y los demás widgets.
        let otros: Vec<RECT> = self.ventanas.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, x)| x.lugar).collect();
        let pegar = |desde: i32, largo: i32, a: i32, b: i32, lados: Vec<(i32, i32)>| {
            let mut lugares = vec![a + orilla, b - orilla - largo, (a + b - largo) / 2];
            for (x0, x1) in lados {
                lugares.extend([x0, x1 - largo, x1 + orilla, x0 - orilla - largo]);
            }
            lugares.into_iter().min_by_key(|l| (l - desde).abs()).filter(|l| (l - desde).abs() <= iman).unwrap_or(desde).clamp(a, (b - largo).max(a))
        };
        r.left = pegar(r.left, w, m.left, m.right, otros.iter().map(|o| (o.left, o.right)).collect());
        r.top = pegar(r.top, h, m.top, m.bottom, otros.iter().map(|o| (o.top, o.bottom)).collect());
        (r.right, r.bottom) = (r.left + w, r.top + h);
        let (x, y) = (parte(r.left, m.left, m.right - m.left - w), parte(r.top, m.top, m.bottom - m.top - h));
        let v = &mut self.ventanas[i];
        v.lugar = r;
        let _ = v.lienzo.publicar(v.v, r.left, r.top, 255);
        let id = v.id;
        if let Some(w) = self.widget_mut(id) {
            (w.pantalla, w.x, w.y) = (n, x, y);
        }
    }

    /// La rueda del mouse baja las listas y las notas largas, y cambia el mes del calendario.
    pub fn rueda(&mut self, v: HWND, vueltas: f32, textos: &Textos) {
        let Some(i) = self.indice(v) else { return };
        let (id, u) = (self.ventanas[i].id, self.ventanas[i].u);
        let Some(w) = self.widget(id) else { return };
        let paso = if vueltas > 0.0 { -1 } else { 1 };
        let tope = w.piezas.iter().map(|p| pintar_widget::por_bajar(w, p, textos, u)).max().unwrap_or(0);
        let con_calendario = w.piezas.iter().any(|p| p.tipo == Tipo::Calendario);
        let x = &mut self.ventanas[i];
        if tope > 0 {
            x.bajada = (x.bajada.min(tope) as i32 + paso).clamp(0, tope as i32) as usize;
        } else if con_calendario {
            x.mes += paso;
        }
    }

    /// Deja a la vista lo último de una lista.
    pub fn bajar_del_todo(&mut self, id: u32, cuantas: usize) {
        if let Some(x) = self.ventanas.iter_mut().find(|x| x.id == id) {
            x.bajada = cuantas;
        }
    }

    pub fn cambiar_mes(&mut self, id: u32, cuanto: i32) {
        if let Some(x) = self.ventanas.iter_mut().find(|x| x.id == id) {
            x.mes += cuanto;
            x.huella = 0;
        }
    }

    /// Dónde está en la pantalla una pieza, y cuánto mide ahí cada unidad.
    pub fn lugar_de_pieza(&self, id: u32, pieza: usize) -> Option<(RECT, f32)> {
        let x = self.ventanas.iter().find(|x| x.id == id)?;
        let c = self.widget(id)?.piezas.get(pieza)?.c;
        let en = |v: f32| (v * x.u).round() as i32;
        let (l, t) = (x.lugar.left + en(c.x), x.lugar.top + en(c.y));
        Some((RECT { left: l, top: t, right: l + en(c.w), bottom: t + en(c.h) }, x.u))
    }

    /// Un lugar libre para uno nuevo: se busca desde arriba a la derecha, en columnas.
    pub fn buscar_lugar(&self, w: &mut Widget) {
        let cual = if w.pantalla < self.pantallas.len() { w.pantalla } else { 0 };
        let Some(&(m, escala)) = self.pantallas.get(cual) else { return };
        let (_, u) = lugar_de(w, &self.pantallas);
        let (ancho, alto) = ((w.ancho * u) as i32, (w.alto * u) as i32);
        let (paso, orilla) = ((ORILLA * escala) as i32, (56.0 * escala) as i32);
        let (libre_x, libre_y) = ((m.right - m.left - ancho).max(1), (m.bottom - m.top - alto).max(1));
        let choca = |x: i32, y: i32| {
            self.ventanas.iter().any(|o| {
                let o = o.lugar;
                x < o.right + paso && x + ancho + paso > o.left && y < o.bottom + paso && y + alto + paso > o.top
            })
        };
        let mut x = m.right - ancho - paso;
        while x > m.left {
            let mut y = m.top + orilla;
            while y + alto < m.bottom - orilla {
                if !choca(x, y) {
                    (w.pantalla, w.x, w.y) = (cual, (x - m.left) as f32 / libre_x as f32, (y - m.top) as f32 / libre_y as f32);
                    return;
                }
                y += paso;
            }
            x -= paso * 2;
        }
        (w.pantalla, w.x, w.y) = (cual, 0.5, 0.4);
    }
}

/// Qué parte del espacio libre queda antes de `v`: 0 es pegado al principio, y 1 al final.
fn parte(v: i32, desde: i32, libre: i32) -> f32 {
    if libre > 0 { ((v - desde) as f32 / libre as f32).clamp(0.0, 1.0) } else { 0.0 }
}

fn crear(instancia: HINSTANCE, clase: PCWSTR, id: u32, r: RECT, u: f32) -> Result<Ventana> {
    let (ancho, alto) = (r.right - r.left, r.bottom - r.top);
    let estilo = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    let v = unsafe { CreateWindowExW(estilo, clase, w!("Widget"), WS_POPUP, r.left, r.top, ancho, alto, None, None, Some(instancia), None)? };
    Ok(Ventana {
        v,
        id,
        u,
        lugar: r,
        lienzo: Lienzo::nuevo(ancho, alto)?,
        zonas: Vec::new(),
        base: None,
        zonas_base: 0,
        mes: 0,
        bajada: 0,
        huella: 0,
        tapada: None,
    })
}

/// Dónde va un widget y cuánto mide ahí cada unidad.
fn lugar_de(w: &Widget, pantallas: &[Pantalla]) -> (RECT, f32) {
    let normal = (RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, 1.0);
    let (m, escala) = pantallas.get(w.pantalla).or(pantallas.first()).copied().unwrap_or(normal);
    let u = escala * segun_pantalla(&m, escala, 0.85, 1.2) * w.tamano / 100.0;
    // Por grande que sea, no pasa del tamaño de la pantalla.
    let u = u.min((m.right - m.left) as f32 / w.ancho).min((m.bottom - m.top) as f32 / w.alto);
    let (ancho, alto) = ((w.ancho * u).round() as i32, (w.alto * u).round() as i32);
    let x = m.left + ((m.right - m.left - ancho).max(0) as f32 * w.x).round() as i32;
    let y = m.top + ((m.bottom - m.top - alto).max(0) as f32 * w.y).round() as i32;
    (RECT { left: x, top: y, right: x + ancho, bottom: y + alto }, u)
}

/// Resume todo lo que un widget está mostrando.
fn huella(w: &Widget, d: &Datos, mes: i32) -> u64 {
    let mut h = DefaultHasher::new();
    mes.hash(&mut h);
    // Con otro idioma cambian los nombres de los días y de los meses, aunque la fecha sea la misma.
    crate::idioma::actual().clave().hash(&mut h);
    let portada = || d.musica.as_ref().map(|m| (&m.app, m.caratula.as_ref().map(|c| c.huella)));
    if w.fondo == Relleno::Portada {
        portada().hash(&mut h);
    }
    for p in &w.piezas {
        match p.tipo {
            Tipo::Texto => expandir(&p.dice, |c| w.valor(d, c)).hash(&mut h),
            Tipo::Barra | Tipo::Anillo => ((d.numero(&p.dice).unwrap_or(0.0) * 4.0) as i32).hash(&mut h),
            Tipo::Grafico => d.historia(&p.dice).iter().for_each(|v| ((v * 400.0) as i32).hash(&mut h)),
            Tipo::Reloj => (d.t.wHour, d.t.wMinute, d.t.wSecond).hash(&mut h),
            Tipo::Calendario => (d.t.wDay, d.t.wMonth).hash(&mut h),
            Tipo::Clima => d.clima.as_ref().map(|c| (c.codigo, c.de_dia)).hash(&mut h),
            Tipo::Pronostico => {
                let dias = d.clima.as_ref().map(|c| c.dias.as_slice()).unwrap_or_default();
                dias.iter().for_each(|x| (x.dia, x.codigo, x.maxima.round() as i32, x.minima.round() as i32).hash(&mut h));
                if dias.is_empty() {
                    d.sin_clima.hash(&mut h);
                }
            }
            Tipo::Boton => d.musica.as_ref().is_some_and(|m| m.sonando).hash(&mut h),
            Tipo::Imagen if p.dice == "{caratula}" => portada().hash(&mut h),
            // Estas cambian solo al editarlas, y ahí se dibujan siempre.
            Tipo::Imagen | Tipo::Forma | Tipo::Espectro | Tipo::Nota | Tipo::Tareas | Tipo::Accesos => {}
        }
    }
    h.finish().max(1)
}

/// Si el escritorio es la ventana activa, y si además está encima de las nuestras, como pasa al apretar Win+D.
///
/// Normalmente el escritorio es lo último de la lista de ventanas. Si aparece antes que las nuestras, es que Windows lo
/// trajo adelante.
fn escritorio_encima(es_nuestra: impl Fn(HWND) -> bool) -> (bool, bool) {
    unsafe {
        let frente = GetForegroundWindow();
        let mut nombre = [0u16; 32];
        let n = GetClassNameW(frente, &mut nombre).max(0) as usize;
        if nombre[..n] != *w!("WorkerW").as_wide() && nombre[..n] != *w!("Progman").as_wide() {
            return (false, false);
        }
        let mut v = GetTopWindow(None).unwrap_or_default();
        while !v.is_invalid() && v != frente {
            if es_nuestra(v) {
                return (true, false);
            }
            v = GetWindow(v, GW_HWNDNEXT).unwrap_or_default();
        }
        (true, !v.is_invalid())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const DOS: [Pantalla; 2] = [(RECT { left: 0, top: 0, right: 2560, bottom: 1600 }, 2.0), (RECT { left: 2560, top: 0, right: 4480, bottom: 1080 }, 1.0)];

    #[test]
    fn se_ubica_en_cualquier_pantalla() {
        let mut w = Widget::en_blanco();
        (w.ancho, w.alto, w.x, w.y) = (200.0, 100.0, 1.0, 0.0);
        let (r, u) = lugar_de(&w, &DOS);
        assert!((1.7..2.4).contains(&u), "{u}");
        assert_eq!((r.right, r.top, r.right - r.left), (2560, 0, (200.0 * u).round() as i32));
        w.pantalla = 1;
        let (r, _) = lugar_de(&w, &DOS);
        assert!(r.right == 4480 && r.left > 2560);
        w.pantalla = 7; // una pantalla que ya no está conectada
        assert_eq!(lugar_de(&w, &DOS).0.right, 2560);
        (w.pantalla, w.ancho, w.alto, w.tamano) = (1, 2000.0, 900.0, 300.0); // no cabría
        let (r, _) = lugar_de(&w, &DOS);
        assert_eq!((r.left, r.right, r.bottom - r.top), (2560, 4480, 864));
    }

    #[test]
    fn la_huella_cambia_con_lo_que_se_ve() {
        let mut d = Datos::nuevos();
        let g = widgets::galeria();
        let reloj = g.iter().find(|w| w.nombre == "Reloj").unwrap();
        (d.t.wHour, d.t.wMinute, d.t.wSecond) = (10, 5, 1);
        let antes = huella(reloj, &d, 0);
        d.t.wSecond = 30;
        assert_eq!(huella(reloj, &d, 0), antes, "no muestra los segundos");
        d.t.wMinute = 6;
        assert_ne!(huella(reloj, &d, 0), antes);
    }
}
