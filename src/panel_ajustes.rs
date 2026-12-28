// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! La ventana de ajustes: una pestaña para cada parte de la app, y el editor de widgets.
//!
//! Cada cambio se ve al instante. Esta ventana cambia los ajustes y los widgets, y le cuenta a
//! `App` qué cambió para que lo aplique.

use crate::ajustes::{Ajustes, Num, Op, Si};
use crate::campo::{Campo, Forma};
use crate::clima;
use crate::datos::Datos;
use crate::editor;
use crate::estilos::ESTILOS;
use crate::fondos::{self, EFECTOS, Fondo, PALETAS};
use crate::fuentes;
use crate::idioma::{tr, tr_con};
use crate::imagenes;
use crate::lienzo::{Caja, Color, Imagen, Lienzo};
use crate::modulos::{Modulo, TODOS};
use crate::pintar_widget::{self, Escena, sobre};
use crate::tema::{self, Tema};
use crate::texto::{Alinear, Estilo, Textos};
use crate::trazos::Icono;
use crate::ui::*;
use crate::version;
use crate::vistas::{self, Que};
use crate::wallpaper_engine::{self, Obra};
use crate::widgets::{self, Relleno, Tinta, Widget};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::sync::Arc;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::{BeginPaint, BitBlt, EndPaint, InvalidateRect, PAINTSTRUCT, SRCCOPY};
use windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, Result, w};

const MEDIDA: (f32, f32) = (980.0, 690.0);
pub const MINIMA: (f32, f32) = (760.0, 540.0);
/// El ancho de la lista de páginas. En una ventana angosta quedan solo sus íconos.
const LISTA: f32 = 188.0;
const LISTA_ANGOSTA: f32 = 62.0;
const ANGOSTA: f32 = 900.0;
const MARGEN: f32 = 26.0;
const ESTILO: WINDOW_STYLE = WINDOW_STYLE(WS_OVERLAPPEDWINDOW.0 | WS_CLIPCHILDREN.0);

#[derive(Clone, Copy, PartialEq)]
pub enum Mouse {
    Mover,
    Apretar,
    Soltar,
    Salir,
}

/// Lo que cambió, para que `App` lo aplique.
#[derive(Default)]
pub struct Respuesta {
    pub redibujar: bool,
    pub ajustes: bool,
    pub widgets: bool,
    /// Hay que averiguar de nuevo el color del fondo.
    pub color: bool,
    /// Terminó el cambio: es momento de guardar.
    pub guardar: bool,
    pub fondo: Option<Fondo>,
    pub accion: Option<Accion>,
    /// Se agregó este widget, y hay que buscarle un lugar.
    pub nuevo: Option<u32>,
    /// Un paso en el historial: hacia atrás, o hacia adelante.
    pub paso: Option<bool>,
}

impl Respuesta {
    pub fn con_ajustes() -> Self {
        Self { redibujar: true, ajustes: true, guardar: true, ..Default::default() }
    }

    pub fn con_widgets() -> Self {
        Self { redibujar: true, widgets: true, guardar: true, ..Default::default() }
    }

    fn solo_dibujo() -> Self {
        Self { redibujar: true, ..Default::default() }
    }

    fn sumar(&mut self, otra: Self) {
        self.redibujar |= otra.redibujar;
        self.ajustes |= otra.ajustes;
        self.widgets |= otra.widgets;
        self.guardar |= otra.guardar;
    }
}

/// Una app del dock, para elegirle otra imagen.
pub struct AppDelDock<'a> {
    pub quien: String,
    pub nombre: &'a str,
    pub imagen: Option<&'a Imagen>,
    /// Ya tiene una elegida a mano.
    pub propia: bool,
}

/// Lo que se necesita para dibujar.
pub struct Vista<'a> {
    pub apps: Vec<AppDelDock<'a>>,
    pub a: &'a Ajustes,
    pub widgets: &'a [Widget],
    /// El tema y las letras de la app, para las vistas previas.
    pub tema: &'a Tema,
    /// El color sacado del fondo de pantalla, lo use o no el estilo que está puesto.
    pub del_fondo: Option<Color>,
    pub textos: &'a Textos,
    pub datos: &'a Datos,
    /// Si hay algo que deshacer, y algo que rehacer.
    pub historial: (bool, bool),
    /// Si la barra y el dock están escondidos porque Seelen UI ya muestra los suyos.
    pub cede: (bool, bool),
}

/// Lo que se lleva con el mouse.
pub struct Agarre {
    pub control: Control,
    /// Dónde estaba el control, y dónde se apretó.
    pub zona: Caja,
    pub desde: (f32, f32),
    pub movido: bool,
    /// La caja que tenía la pieza al empezar a moverla.
    pub antes: Caja,
    /// El tamaño del widget al empezar, y la caja de cada una de sus piezas.
    pub tamano: (f32, f32),
    pub cajas: Vec<Caja>,
}

/// Una vista previa ya dibujada.
struct Previa {
    /// Un resumen de todo lo que decide cómo se ve.
    clave: u64,
    imagen: Arc<Imagen>,
    /// Muestra fotos o íconos que pueden llegar después.
    lleva_imagenes: bool,
    /// En cuál de los dibujos de la ventana salió por última vez.
    dibujo: u32,
}

pub struct PanelAjustes {
    pub ventana: HWND,
    pub escala: f32,
    lienzo: Lienzo,
    textos: Rc<Textos>,
    lista: f32,
    pestana: Pestana,
    origen: Origen,
    /// Cuánto se bajó en la página, y hasta dónde se puede.
    bajado: f32,
    bajable: f32,
    zonas: Vec<(Caja, Control)>,
    campos: Vec<Sitio>,
    encima: Option<Control>,
    pub agarre: Option<Agarre>,
    mouse: (f32, f32),
    obras: Option<Vec<Obra>>,
    con_windows: bool,
    color_abierto: Option<CualColor>,
    /// El tono elegido, que en los grises se perdería.
    tono: f32,
    letras: Option<(CualLetra, Vec<String>)>,
    /// Lo escrito que se está cambiando en la barra.
    modulo: Option<(usize, usize)>,
    columnas: [Caja; 3],
    todos_los_datos: bool,
    campo: Option<(CualTexto, Campo)>,
    pub widget: Option<u32>,
    pub pieza: Option<usize>,
    /// Dónde está el widget en el editor, y cuánto mide ahí cada unidad.
    pub tablero: (f32, f32, f32),
    /// Cuántos widgets caben por línea en la página.
    por_linea: usize,
    galeria: Vec<Widget>,
    previas: Vec<Previa>,
    /// Cuántas veces se ha dibujado la ventana.
    dibujos: u32,
}

impl PanelAjustes {
    /// `libre` es lo que dejan la barra y el dock: siguen a la vista mientras se ajustan, y no pueden
    /// tapar esta ventana.
    pub fn abrir(instancia: HINSTANCE, clase: PCWSTR, escala: f32, libre: RECT, con_windows: bool) -> Result<Self> {
        let (libre_w, libre_h) = (libre.right - libre.left, libre.bottom - libre.top);
        let mut r = RECT { left: 0, top: 0, right: (MEDIDA.0 * escala) as i32, bottom: (MEDIDA.1 * escala) as i32 };
        let ventana = unsafe {
            AdjustWindowRectExForDpi(&mut r, ESTILO, false, WINDOW_EX_STYLE(0), (escala * 96.0) as u32)?;
            let aire = (8.0 * escala) as i32;
            let (tw, th) = ((r.right - r.left).min(libre_w - 2 * aire), (r.bottom - r.top).min(libre_h - 2 * aire));
            let x = libre.left + (libre_w - tw) / 2;
            let y = libre.top + ((libre_h - th) as f32 * 0.42) as i32;
            CreateWindowExW(WINDOW_EX_STYLE(0), clase, w!("RUSTLEEN"), ESTILO, x, y, tw, th, None, None, Some(instancia), None)?
        };
        let _ = unsafe { GetClientRect(ventana, &mut r) };
        Ok(Self {
            ventana,
            escala,
            lienzo: Lienzo::nuevo(r.right.max(1), r.bottom.max(1))?,
            textos: Rc::new(Textos::nuevo()?),
            lista: LISTA,
            pestana: Pestana::Apariencia,
            origen: Origen::Animados,
            bajado: 0.0,
            bajable: 0.0,
            zonas: Vec::new(),
            campos: Vec::new(),
            encima: None,
            agarre: None,
            mouse: (0.0, 0.0),
            obras: None,
            con_windows,
            color_abierto: None,
            tono: 0.0,
            letras: None,
            modulo: None,
            columnas: [Caja::default(); 3],
            todos_los_datos: false,
            campo: None,
            widget: None,
            pieza: None,
            tablero: (0.0, 0.0, 1.0),
            por_linea: 3,
            galeria: Vec::new(),
            previas: Vec::new(),
            dibujos: 0,
        })
    }

    /// Se movió a un monitor con otra escala.
    pub fn cambiar_escala(&mut self, escala: f32, lugar: RECT) {
        self.escala = escala;
        self.previas.clear();
        let (w, h) = (lugar.right - lugar.left, lugar.bottom - lugar.top);
        let _ = unsafe { SetWindowPos(self.ventana, None, lugar.left, lugar.top, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
    }

    /// Cambió el tamaño de la ventana. Devuelve si hay que dibujar.
    pub fn medir(&mut self, ancho: i32, alto: i32) -> bool {
        if ancho < 1 || alto < 1 || (ancho, alto) == (self.lienzo.ancho, self.lienzo.alto) {
            return false;
        }
        Lienzo::nuevo(ancho, alto).map(|l| self.lienzo = l).is_ok()
    }

    pub fn mostrar(&self) {
        unsafe {
            let _ = ShowWindow(self.ventana, if IsIconic(self.ventana).as_bool() { SW_RESTORE } else { SW_SHOW });
            let _ = SetForegroundWindow(self.ventana);
        }
    }

    pub fn destruir(mut self) {
        self.campo = None;
        let _ = unsafe { DestroyWindow(self.ventana) };
        vistas::limpiar();
    }

    pub fn ir_a(&mut self, p: Pestana) {
        self.cerrar_todo();
        self.previas.clear();
        self.pestana = p;
        self.widget = None;
        self.pieza = None;
        if p == Pestana::Fondo && self.obras.is_none() {
            self.obras = Some(if wallpaper_engine::programa().is_some() { wallpaper_engine::obras() } else { Vec::new() });
        }
        if p == Pestana::Widgets && self.galeria.is_empty() {
            self.galeria = widgets::galeria();
        }
    }

    /// Va directo a cambiar un widget.
    pub fn abrir_widget(&mut self, id: u32, ws: &[Widget]) {
        self.ir_a(Pestana::Widgets);
        self.editar(ws, id);
    }

    /// Abre el editor. Si el widget tiene una sola pieza, queda elegida.
    fn editar(&mut self, ws: &[Widget], id: u32) {
        self.cerrar_todo();
        self.widget = Some(id);
        self.pieza = ws.iter().any(|w| w.id == id && w.piezas.len() == 1).then_some(0);
    }

    /// Todo volvió a como estaba antes: se termina lo que se estaba escribiendo o moviendo.
    pub fn tras_un_paso(&mut self, a: &Ajustes, ws: &[Widget]) {
        (self.campo, self.modulo, self.agarre) = (None, None, None);
        let w = ws.iter().find(|w| Some(w.id) == self.widget);
        if self.pieza.is_some_and(|i| w.is_none_or(|w| i >= w.piezas.len())) {
            self.elegir_pieza(None);
        }
        if let Some(c) = self.color_abierto.and_then(|cual| self.color_de(cual, a, ws)) {
            self.tono = c.a_tono().0;
        }
        self.previas.clear();
    }

    /// Con otro idioma cambian los widgets que vienen listos, y todas las miniaturas.
    pub fn otro_idioma(&mut self) {
        self.previas.clear();
        if !self.galeria.is_empty() {
            self.galeria = widgets::galeria();
        }
    }

    fn cerrar_todo(&mut self) {
        self.bajado = 0.0;
        self.color_abierto = None;
        self.letras = None;
        self.modulo = None;
        self.campo = None;
    }

    pub fn poner_con_windows(&mut self, si: bool) {
        self.con_windows = si;
    }

    /// Llegaron imágenes que faltaban.
    pub fn renovar_vistas(&mut self) {
        self.previas.retain(|p| !p.lleva_imagenes);
    }

    /// Suelta las vistas previas que ya no están en la ventana, y los textos que nadie ha usado hace un rato.
    pub fn olvidar_los_viejos(&mut self) {
        self.previas.retain(|p| p.dibujo == self.dibujos);
        self.textos.olvidar_los_viejos();
    }

    /// Copia el dibujo a la ventana, cuando Windows lo pide.
    pub fn copiar(&self) {
        unsafe {
            let mut p = PAINTSTRUCT::default();
            let dc = BeginPaint(self.ventana, &mut p);
            let _ = BitBlt(dc, 0, 0, self.lienzo.ancho, self.lienzo.alto, Some(self.lienzo.dc()), 0, 0, SRCCOPY);
            let _ = EndPaint(self.ventana, &p);
        }
    }

    // ---- Mouse ----

    fn control_en(&self, x: f32, y: f32) -> Option<(Control, Caja)> {
        self.zonas.iter().rev().find(|(c, _)| c.contiene(x, y)).map(|(c, k)| (k.clone(), *c))
    }

    pub fn mouse(&mut self, x: f32, y: f32, que: Mouse, a: &mut Ajustes, ws: &mut Vec<Widget>) -> Respuesta {
        self.mouse = (x, y);
        let debajo = if que == Mouse::Salir { None } else { self.control_en(x, y) };
        let antes = self.encima.clone();
        if self.agarre.as_ref().is_none_or(|g| !g.movido) {
            self.encima = debajo.as_ref().map(|d| d.0.clone());
        }
        // Un clic fuera del campo termina de escribir.
        let escrito = if que == Mouse::Apretar { self.tomar_lo_escrito(a, ws) } else { Respuesta::default() };
        let mut r = match que {
            Mouse::Apretar => {
                let pieza_antes = self.pieza;
                if let Some(Control::Pieza(i)) = debajo.as_ref().map(|d| &d.0) {
                    self.elegir_pieza(Some(*i));
                }
                let antes = self.caja_de_la_pieza(ws);
                let w = ws.iter().find(|w| Some(w.id) == self.widget);
                let tamano = w.map_or((0.0, 0.0), |w| (w.ancho, w.alto));
                let cajas = w.map_or(Vec::new(), |w| w.piezas.iter().map(|p| p.c).collect());
                self.agarre = debajo.map(|(control, zona)| Agarre { control, zona, desde: (x, y), movido: false, antes, tamano, cajas });
                let mut r = self.arrastrar(x, y, a, ws);
                r.redibujar |= pieza_antes != self.pieza;
                r
            }
            Mouse::Mover => self.arrastrar(x, y, a, ws),
            Mouse::Soltar => match self.agarre.take() {
                Some(g) if g.control.se_arrastra() => self.soltar(g, a),
                Some(g) if Some(&g.control) == self.encima.as_ref() => self.tocar(g.control, a, ws),
                // Un clic en cualquier otra parte termina de escribir.
                _ if self.campo.is_some() => {
                    self.campo = None;
                    Respuesta { guardar: true, ..Respuesta::solo_dibujo() }
                }
                _ => Respuesta::default(),
            },
            Mouse::Salir => Respuesta::default(),
        };
        r.redibujar |= antes != self.encima;
        r.sumar(escrito);
        r
    }

    fn arrastrar(&mut self, x: f32, y: f32, a: &mut Ajustes, ws: &mut [Widget]) -> Respuesta {
        let Some(g) = &mut self.agarre else { return Respuesta::default() };
        g.movido |= (x - g.desde.0).abs().max((y - g.desde.1).abs()) > 4.0 * self.escala;
        let (c, orilla) = (g.zona, 8.0 * self.escala);
        let parte = ((x - c.x - orilla) / (c.w - 2.0 * orilla).max(1.0)).clamp(0.0, 1.0);
        match g.control.clone() {
            Control::Num(n) => {
                let (d, antes) = (n.dato(), a.num(n));
                a.poner_num(n, d.min + parte * (d.max - d.min));
                if a.num(n) == antes { Respuesta::default() } else { Respuesta { guardar: false, ..Respuesta::con_ajustes() } }
            }
            Control::Medida(m) => {
                let Some(w) = ws.iter_mut().find(|w| Some(w.id) == self.widget) else { return Respuesta::default() };
                let antes = w.clone();
                editor::poner_medida(w, self.pieza, m, parte);
                if matches!(m, Medida::Ancho | Medida::Alto) {
                    editor::estirar(w, &g.cajas, g.tamano);
                }
                if *w == antes { Respuesta::default() } else { Respuesta { guardar: false, ..Respuesta::con_widgets() } }
            }
            Control::Cuadro(cual) => {
                let (px, py) = (((x - c.x) / c.w).clamp(0.0, 1.0), ((y - c.y) / c.h).clamp(0.0, 1.0));
                self.poner_color(cual, Some(Color::de_tono(self.tono, px, 1.0 - py)), a, ws)
            }
            Control::Tono(cual) => {
                self.tono = ((x - c.x) / c.w).clamp(0.0, 0.9999);
                let (_, v, b) = self.color_de(cual, a, ws).unwrap_or(Color::nuevo(200, 80, 80, 255)).a_tono();
                // Con un gris no se notaría el cambio de tono.
                self.poner_color(cual, Some(Color::de_tono(self.tono, v.max(0.25), b.max(0.25))), a, ws)
            }
            Control::Modulo(..) if g.movido => Respuesta::solo_dibujo(),
            Control::Pieza(_) | Control::Manija if g.movido => {
                let (dx, dy) = ((x - g.desde.0) / self.tablero.2, (y - g.desde.1) / self.tablero.2);
                let (antes, es_manija) = (g.antes, g.control == Control::Manija);
                let Some(w) = ws.iter_mut().find(|w| Some(w.id) == self.widget) else { return Respuesta::default() };
                editor::mover_pieza(w, self.pieza, antes, dx, dy, es_manija);
                Respuesta { guardar: false, ..Respuesta::con_widgets() }
            }
            _ => Respuesta::default(),
        }
    }

    /// Terminó de arrastrar.
    fn soltar(&mut self, g: Agarre, a: &mut Ajustes) -> Respuesta {
        match g.control {
            Control::Modulo(lado, i) if g.movido => {
                if let (Some((destino, lugar)), true) = (self.lugar_del_modulo(a), i < a.modulos[lado].len()) {
                    let m = a.modulos[lado].remove(i);
                    let lugar = if lado == destino && lugar > i { lugar - 1 } else { lugar };
                    let largo = a.modulos[destino].len();
                    a.modulos[destino].insert(lugar.min(largo), m);
                }
                self.modulo = None;
                self.campo = None;
                Respuesta::con_ajustes()
            }
            Control::Modulo(lado, i) => {
                // Un clic sin mover: los de texto propio se pueden escribir.
                let es_texto = matches!(a.modulos[lado].get(i), Some(Modulo::Texto(_)));
                self.campo = None;
                self.modulo = if es_texto && self.modulo != Some((lado, i)) { Some((lado, i)) } else { None };
                Respuesta::solo_dibujo()
            }
            _ => Respuesta { guardar: true, ..Respuesta::solo_dibujo() },
        }
    }

    pub fn elegir_pieza(&mut self, pieza: Option<usize>) {
        if self.pieza != pieza {
            self.pieza = pieza;
            self.color_abierto = None;
            self.campo = None;
            self.bajado = 0.0;
        }
    }

    /// Deja a la vista donde se elige un color, partiendo del que hay.
    pub fn abrir_color(&mut self, cual: CualColor, actual: Color) {
        self.color_abierto = Some(cual);
        self.tono = actual.a_tono().0;
    }

    fn caja_de_la_pieza(&self, ws: &[Widget]) -> Caja {
        let w = ws.iter().find(|w| Some(w.id) == self.widget);
        w.zip(self.pieza).and_then(|(w, i)| w.piezas.get(i)).map(|p| p.c).unwrap_or_default()
    }

    fn tocar(&mut self, c: Control, a: &mut Ajustes, ws: &mut Vec<Widget>) -> Respuesta {
        // Lo que se inserta va donde está el cursor, así que ese campo sigue abierto.
        let sigue = matches!(&c, Control::Insertar(cual, _) if self.campo.as_ref().is_some_and(|x| x.0 == *cual));
        let hay_campo = !sigue && self.campo.take().is_some();
        let mut r = match c {
            Control::Pestana(p) => {
                self.ir_a(p);
                Respuesta::solo_dibujo()
            }
            Control::Volver => {
                self.retroceder();
                Respuesta::solo_dibujo()
            }
            Control::Deshacer => return Respuesta { paso: Some(true), ..Respuesta::default() },
            Control::Rehacer => return Respuesta { paso: Some(false), ..Respuesta::default() },
            Control::Si(s) => {
                a.poner_si(s, !a.si(s));
                Respuesta::con_ajustes()
            }
            Control::Op(o, clave) => {
                a.poner_op(o, clave);
                Respuesta { color: o == Op::Acento, ..Respuesta::con_ajustes() }
            }
            Control::AbrirColor(cual) => {
                self.color_abierto = if self.color_abierto == Some(cual) { None } else { Some(cual) };
                self.tono = self.color_de(cual, a, ws).map_or(0.6, |c| c.a_tono().0);
                Respuesta::solo_dibujo()
            }
            Control::Color(cual, color) => {
                if let Some(c) = color {
                    self.tono = c.a_tono().0;
                }
                Respuesta { guardar: true, ..self.poner_color(cual, color, a, ws) }
            }
            Control::Campo(cual) => {
                self.abrir_campo(cual, a, ws);
                Respuesta::solo_dibujo()
            }
            Control::Insertar(cual, dato) => {
                if !sigue {
                    self.abrir_campo(cual, a, ws);
                }
                if let Some((_, c)) = &self.campo {
                    c.agregar(&format!("{{{dato}}}"));
                }
                // El aviso de que cambió el texto llega mientras se atiende este clic, y se pierde.
                Respuesta { guardar: true, ..self.al_escribir(a, ws) }
            }
            Control::MasDatos => {
                self.todos_los_datos = !self.todos_los_datos;
                Respuesta::solo_dibujo()
            }
            Control::AbrirLetras(cual) => {
                self.letras = Some((cual, self.textos.instaladas()));
                self.bajado = 0.0;
                Respuesta::solo_dibujo()
            }
            Control::Letra(cual, nombre) => match (cual, ws.iter_mut().find(|w| Some(w.id) == self.widget)) {
                (CualLetra::App, _) => {
                    a.letra = nombre;
                    self.previas.clear();
                    Respuesta::con_ajustes()
                }
                (CualLetra::Widget, Some(w)) => {
                    w.letra = nombre;
                    Respuesta::con_widgets()
                }
                _ => Respuesta::default(),
            },
            Control::Estilo(i) => {
                ESTILOS[i].poner(a);
                self.previas.clear();
                Respuesta { color: true, ..Respuesta::con_ajustes() }
            }
            Control::SuImagen(quien) => {
                a.poner_imagen(&quien, None);
                Respuesta::con_ajustes()
            }
            Control::QuitarModulo(lado, i) => {
                if i < a.modulos[lado].len() {
                    a.modulos[lado].remove(i);
                }
                self.modulo = None;
                Respuesta::con_ajustes()
            }
            Control::AgregarModulo(i) => {
                let m = TODOS.get(i).map_or(Modulo::Texto("CPU {cpu}%".into()), |t| t.0.clone());
                // Los textos se pueden escribir de inmediato.
                self.modulo = matches!(m, Modulo::Texto(_)).then_some((0, a.modulos[0].len()));
                a.modulos[0].push(m);
                Respuesta::con_ajustes()
            }
            Control::Origen(o) => {
                self.origen = o;
                self.bajado = 0.0;
                Respuesta::solo_dibujo()
            }
            Control::Fondo(f) => Respuesta { fondo: Some(f), ..Respuesta::solo_dibujo() },
            Control::Paleta(n) => {
                a.poner_num(Num::Paleta, n as f32);
                Respuesta { color: true, ..Respuesta::con_ajustes() }
            }
            Control::Accion(x) => Respuesta { accion: Some(x), ..Respuesta::solo_dibujo() },
            Control::AgregarWidget(i) => {
                let Some(modelo) = self.galeria.get(i) else { return Respuesta::default() };
                let mut w = modelo.copia();
                let id = w.id;
                if w.piezas.is_empty() {
                    w.nombre = tr("Mi widget").into();
                }
                // Arriba aparece uno más: se baja lo mismo, para que la galería no se corra.
                self.bajado -= self.alto_de_los_puestos(ws.len());
                ws.push(w);
                self.bajado += self.alto_de_los_puestos(ws.len());
                if modelo.por_completar() {
                    self.editar(ws, id);
                }
                Respuesta { nuevo: Some(id), ..Respuesta::con_widgets() }
            }
            Control::AbrirWidget(id) => {
                self.editar(ws, id);
                Respuesta::solo_dibujo()
            }
            otro => {
                let r = editor::tocar(self, otro, ws);
                r.unwrap_or_default()
            }
        };
        r.guardar |= hay_campo;
        r.redibujar |= hay_campo;
        r
    }

    /// Un paso atrás. Devuelve `false` si ya no queda nada que cerrar.
    pub fn retroceder(&mut self) -> bool {
        self.campo = None;
        if self.color_abierto.take().is_some() || self.letras.take().is_some() || self.modulo.take().is_some() {
            return true;
        }
        if self.pieza.is_some() {
            self.elegir_pieza(None);
            return true;
        }
        if self.widget.take().is_some() {
            self.bajado = 0.0;
            return true;
        }
        false
    }

    pub fn rueda(&mut self, vueltas: f32, a: &mut Ajustes, ws: &mut [Widget]) -> Respuesta {
        // El campo de Windows no sabe quedar cortado por la mitad: se termina de escribir antes de bajar.
        let r = self.cerrar_campo(a, ws);
        self.bajado = (self.bajado - vueltas * 96.0).clamp(0.0, self.bajable);
        Respuesta { redibujar: true, ..r }
    }

    /// Termina de escribir, sin perder lo escrito.
    pub fn cerrar_campo(&mut self, a: &mut Ajustes, ws: &mut [Widget]) -> Respuesta {
        let mut r = self.tomar_lo_escrito(a, ws);
        r.guardar |= self.campo.take().is_some();
        r
    }

    /// La ventana volvió a estar al frente. Si se estaba escribiendo, el teclado es del campo.
    pub fn enfocar(&self) {
        if let Some((_, c)) = &self.campo {
            c.enfocar();
        }
    }

    /// El mouse se soltó en otra parte y Windows no avisa cuándo: lo que se arrastraba queda donde iba.
    pub fn olvidar_agarre(&mut self) -> Respuesta {
        let arrastraba = self.agarre.take().is_some_and(|g| g.control.se_arrastra());
        if arrastraba { Respuesta { guardar: true, ..Respuesta::solo_dibujo() } } else { Respuesta::default() }
    }

    /// Deja de editar el widget que estaba abierto.
    pub fn cerrar_widget(&mut self) {
        self.cerrar_todo();
        (self.widget, self.pieza) = (None, None);
    }

    /// Una tecla, cuando no se está escribiendo. Devuelve `None` si no significa nada aquí.
    pub fn tecla(&mut self, tecla: u16, ws: &mut [Widget]) -> Option<Respuesta> {
        let w = ws.iter_mut().find(|w| Some(w.id) == self.widget)?;
        editor::tecla(self, tecla, w)
    }

    // ---- Colores y textos ----

    fn color_de(&self, cual: CualColor, a: &Ajustes, ws: &[Widget]) -> Option<Color> {
        let w = ws.iter().find(|w| Some(w.id) == self.widget);
        match cual {
            CualColor::Acento => Some(a.acento),
            CualColor::Barras => a.color_barras,
            CualColor::FondoWidget => {
                if let Relleno::Propio(c) = w?.fondo {
                    Some(c)
                } else {
                    None
                }
            }
            CualColor::AcentoWidget => w?.acento,
            CualColor::Pieza => {
                if let Tinta::Propia(c) = w?.piezas.get(self.pieza?)?.color {
                    Some(c)
                } else {
                    None
                }
            }
        }
    }

    fn poner_color(&mut self, cual: CualColor, c: Option<Color>, a: &mut Ajustes, ws: &mut [Widget]) -> Respuesta {
        let antes = self.color_de(cual, a, ws);
        if antes == c && c.is_some() {
            return Respuesta::default();
        }
        let w = ws.iter_mut().find(|w| Some(w.id) == self.widget);
        let r = match (cual, w) {
            (CualColor::Acento, _) => {
                a.acento = c.unwrap_or(a.acento);
                Respuesta::con_ajustes()
            }
            (CualColor::Barras, _) => {
                a.color_barras = c;
                Respuesta::con_ajustes()
            }
            (CualColor::FondoWidget, Some(w)) => {
                w.fondo = c.map_or(Relleno::Tema, Relleno::Propio);
                Respuesta::con_widgets()
            }
            (CualColor::AcentoWidget, Some(w)) => {
                w.acento = c;
                Respuesta::con_widgets()
            }
            (CualColor::Pieza, Some(w)) => {
                if let Some(p) = self.pieza.and_then(|i| w.piezas.get_mut(i)) {
                    p.color = c.map_or(Tinta::Texto, Tinta::Propia);
                }
                Respuesta::con_widgets()
            }
            _ => Respuesta::default(),
        };
        if c.is_none() {
            self.color_abierto = None;
        }
        Respuesta { guardar: false, ..r }
    }

    fn texto_de(&self, cual: CualTexto, a: &Ajustes, ws: &[Widget]) -> String {
        let w = ws.iter().find(|w| Some(w.id) == self.widget);
        let del_widget = |f: fn(&Widget) -> &String| w.map(|w| f(w).clone()).unwrap_or_default();
        match cual {
            CualTexto::Ciudad => a.ciudad.clone(),
            CualTexto::Modulo(lado, i) => match a.modulos[lado].get(i) {
                Some(Modulo::Texto(t)) => t.clone(),
                _ => String::new(),
            },
            CualTexto::Color(c) => self.color_de(c, a, ws).map_or(String::new(), Color::a_texto),
            CualTexto::Nombre => del_widget(|w| &w.nombre),
            CualTexto::Cuando => del_widget(|w| &w.cuando),
            CualTexto::Fuente => del_widget(|w| &w.fuente),
            CualTexto::Ruta => del_widget(|w| &w.ruta),
            CualTexto::Dice => w.zip(self.pieza).and_then(|(w, i)| w.piezas.get(i)).map(|p| p.dice.clone()).unwrap_or_default(),
            CualTexto::Pagina => String::new(),
        }
    }

    /// Pone el campo de Windows encima del dibujado.
    fn abrir_campo(&mut self, cual: CualTexto, a: &Ajustes, ws: &[Widget]) {
        let Some(sitio) = self.campos.iter().find(|x| x.cual == cual) else { return };
        let (s, alto, falta) = (self.escala, sitio.alto, sitio.falta());
        // Si el borde de la página lo corta, primero se corre para que se vea entero.
        self.bajado = (self.bajado - falta / s).max(0.0);
        let c = Caja { y: sitio.caja.y + falta, ..sitio.caja };
        let texto = self.texto_de(cual, a, ws);
        let tema = tema::de_la_ventana(&tema::armar(a, None), a);
        // El campo no es transparente: su fondo es el que se ve por debajo, ya mezclado.
        let encima = |fondo: Color, c: Color| fondo.hacia(c, c.a as f32 / 255.0);
        let tarjeta = if cual == CualTexto::Nombre { tema.fondo.al(1.0) } else { encima(tema.fondo.al(1.0), tema.realce) };
        let fondo = encima(tarjeta, tema.carril).al(1.0);
        let forma = Forma { texto: tema.texto, fondo, letra: "", tam: 13.5 * s, fuerte: false, varias_lineas: alto };
        if let Ok(campo) = Campo::nuevo(self.ventana, dentro_del_campo(c, alto, s), &texto, &forma) {
            if matches!(cual, CualTexto::Color(_)) {
                campo.seleccionar_todo();
            }
            self.campo = Some((cual, campo));
        }
    }

    /// Cambió lo que se está escribiendo.
    pub fn al_escribir(&mut self, a: &mut Ajustes, ws: &mut [Widget]) -> Respuesta {
        let Some((cual, campo)) = &self.campo else { return Respuesta::default() };
        let (cual, texto) = (*cual, campo.texto());
        if cual != CualTexto::Pagina && texto == self.texto_de(cual, a, ws) {
            return Respuesta::default();
        }
        let w = ws.iter_mut().find(|w| Some(w.id) == self.widget);
        let r = match (cual, w) {
            (CualTexto::Modulo(lado, i), _) => {
                if let Some(Modulo::Texto(t)) = a.modulos[lado].get_mut(i) {
                    *t = texto;
                }
                Respuesta::con_ajustes()
            }
            (CualTexto::Color(c), _) => match Color::de_texto(&texto) {
                Some(color) => {
                    self.tono = color.a_tono().0;
                    self.poner_color(c, Some(color), a, ws)
                }
                None => Respuesta::default(),
            },
            (CualTexto::Nombre, Some(w)) => {
                w.nombre = texto;
                Respuesta { widgets: false, ..Respuesta::con_widgets() }
            }
            (CualTexto::Cuando, Some(w)) => {
                w.cuando = texto;
                Respuesta::con_widgets()
            }
            (CualTexto::Ruta, Some(w)) => {
                w.ruta = texto.trim().to_string();
                Respuesta::con_widgets()
            }
            (CualTexto::Dice, Some(w)) => {
                if let Some(p) = self.pieza.and_then(|i| w.piezas.get_mut(i)) {
                    p.dice = texto;
                }
                Respuesta::con_widgets()
            }
            _ => Respuesta::default(),
        };
        Respuesta { guardar: false, ..r }
    }

    /// La ciudad y el origen de un dato se toman recién al terminar de escribirlos: con cada letra se
    /// estaría preguntando a internet por algo a medias.
    pub fn tomar_lo_escrito(&mut self, a: &mut Ajustes, ws: &mut [Widget]) -> Respuesta {
        let Some((cual, campo)) = &self.campo else { return Respuesta::default() };
        match cual {
            CualTexto::Ciudad => {
                let ciudad = campo.texto().trim().to_string();
                let cambio = a.ciudad != ciudad;
                a.ciudad = ciudad;
                if cambio { Respuesta::con_ajustes() } else { Respuesta::default() }
            }
            CualTexto::Fuente => {
                let Some(w) = ws.iter_mut().find(|w| Some(w.id) == self.widget) else { return Respuesta::default() };
                let fuente = fuentes::completar(&campo.texto());
                let cambio = w.fuente != fuente;
                w.fuente = fuente;
                if cambio { Respuesta::con_widgets() } else { Respuesta::default() }
            }
            _ => Respuesta::default(),
        }
    }

    /// Se apretó Intro o Escape en el campo.
    pub fn terminar_de_escribir(&mut self, con_intro: bool, a: &mut Ajustes, ws: &mut [Widget]) -> Respuesta {
        let lento = if con_intro { self.tomar_lo_escrito(a, ws) } else { Respuesta::default() };
        let Some((cual, campo)) = self.campo.take() else { return Respuesta::default() };
        if cual == CualTexto::Pagina && con_intro {
            let pagina = campo.texto().trim().to_string();
            let w = ws.iter_mut().find(|w| Some(w.id) == self.widget);
            if let (Some(w), Some(i), false) = (w, self.pieza, pagina.is_empty()) {
                let url = if pagina.contains("://") { pagina } else { format!("https://{pagina}") };
                widgets::agregar_acceso(w, i, widgets::nombre_de(&url), url);
                return Respuesta::con_widgets();
            }
        }
        Respuesta { redibujar: true, guardar: true, ..lento }
    }

    // ---- Dibujo ----

    pub fn pintar(&mut self, v: &Vista) {
        self.dibujos = self.dibujos.wrapping_add(1);
        let tema = tema::de_la_ventana(v.tema, v.a);
        self.vestir(&tema);
        let Ok(mut lienzo) = Lienzo::nuevo(1, 1) else { return };
        std::mem::swap(&mut lienzo, &mut self.lienzo);
        let fondo = tema.fondo.al(1.0);
        lienzo.limitar(None);
        lienzo.llenar(0xFF00_0000 | (fondo.r as u32) << 16 | (fondo.g as u32) << 8 | fondo.b as u32);
        let (s, textos) = (self.escala, self.textos.clone());
        let (ancho, alto) = (lienzo.ancho as f32 / s, lienzo.alto as f32 / s);
        // El contenido no se estira más allá de lo cómodo para leer.
        self.lista = if ancho < ANGOSTA { LISTA_ANGOSTA } else { LISTA };
        let lista = self.lista;
        let w = (ancho - lista - 2.0 * MARGEN).min(1100.0);
        let elegido = v.widgets.iter().find(|w| Some(w.id) == self.widget);
        if elegido.is_none() && self.widget.is_some() {
            self.cerrar_widget(); // lo quitaron desde el escritorio
        }
        let mut ui = Ui {
            l: &mut lienzo,
            t: &textos,
            tema: &tema,
            a: v.a,
            s,
            x: lista + MARGEN,
            y: 28.0 - self.bajado,
            ancho: w,
            largo: 0.0,
            corte: None,
            zonas: Vec::new(),
            encima: self.encima.clone(),
            color_abierto: self.color_abierto,
            todos_los_datos: self.todos_los_datos,
            escribiendo: self.campo.as_ref().map(|c| c.0),
            lugar_del_campo: None,
            campos: Vec::new(),
        };
        let pagina = Caja::nueva((lista * s).round(), 0.0, ui.l.ancho as f32 - (lista * s).round(), ui.l.alto as f32);
        ui.cortar(Some(pagina));
        if self.letras.is_some() {
            self.pagina_letras(&mut ui, v);
        } else if let Some(w) = elegido {
            // El editor tiene sus propias columnas, y se encarga de lo que baja.
            editor::pagina(self, &mut ui, w, v, alto);
        } else {
            match self.pestana {
                Pestana::Apariencia => self.pagina_apariencia(&mut ui, v),
                Pestana::Barra => self.pagina_barra(&mut ui, v),
                Pestana::Dock => pagina_dock(&mut ui, v),
                Pestana::Widgets => self.pagina_widgets(&mut ui, v),
                Pestana::Fondo => self.pagina_fondo(&mut ui, v),
                Pestana::General => self.pagina_general(&mut ui),
            }
        }
        if elegido.is_none() || self.letras.is_some() {
            self.marcar_bajada(&mut ui, 0.0, alto, ancho - 9.0);
        }
        ui.cortar(None);
        self.menu(&mut ui, alto, v.historial);
        self.llevar_modulo(&mut ui);
        (self.zonas, self.campos) = (std::mem::take(&mut ui.zonas), std::mem::take(&mut ui.campos));
        if let Some((_, campo)) = &self.campo {
            match ui.lugar_del_campo {
                Some((c, alto)) => campo.mover(dentro_del_campo(c, alto, s)),
                None => campo.mover(RECT { left: -4000, top: 0, right: -3900, bottom: 20 }),
            }
        }
        self.lienzo = lienzo;
        let _ = unsafe { InvalidateRect(Some(self.ventana), None, false) };
        #[cfg(feature = "demo")]
        self.anotar_controles();
    }

    /// En las pruebas, deja escrito dónde quedó cada control, para poder tocarlos uno por uno.
    #[cfg(feature = "demo")]
    fn anotar_controles(&self) {
        let Some(archivo) = std::env::var_os("DEMO_CONTROLES") else { return };
        let linea = |(c, k): &(Caja, Control)| format!("{} {} {} {}\t{k:?}\n", c.x, c.y, c.w, c.h);
        let resumen = format!("{} {}\n", self.bajado, self.bajable);
        let _ = std::fs::write(archivo, resumen + &self.zonas.iter().map(linea).collect::<String>());
    }

    /// Calcula cuánto se puede bajar, y dibuja la marca que lo muestra.
    pub fn marcar_bajada(&mut self, ui: &mut Ui, arriba: f32, alto: f32, x: f32) {
        let total = ui.y + self.bajado - arriba + 20.0;
        self.bajable = (total - alto).max(0.0);
        if self.bajado > self.bajable {
            self.bajado = self.bajable;
        }
        if self.bajable > 0.0 {
            let largo = (alto * alto / total).max(36.0);
            let c = ui.c(x, arriba + 4.0 + (alto - largo - 8.0) * self.bajado / self.bajable, 4.0, largo);
            ui.l.caja(c, 2.0 * ui.s, ui.tema.carril);
        }
    }

    pub fn bajado(&self) -> f32 {
        self.bajado
    }

    /// La barra de título del mismo color que la ventana.
    fn vestir(&self, tema: &Tema) {
        let oscuro = BOOL::from(!tema.es_claro());
        let f = tema.fondo;
        let color = COLORREF((f.b as u32) << 16 | (f.g as u32) << 8 | f.r as u32);
        unsafe {
            let _ = DwmSetWindowAttribute(self.ventana, DWMWA_USE_IMMERSIVE_DARK_MODE, (&raw const oscuro).cast(), 4);
            let _ = DwmSetWindowAttribute(self.ventana, DWMWA_CAPTION_COLOR, (&raw const color).cast(), 4);
        }
    }

    fn menu(&self, ui: &mut Ui, alto: f32, (atras, adelante): (bool, bool)) {
        let tema = ui.tema;
        let (lista, angosta) = (self.lista, self.lista < LISTA);
        let columna = ui.c(0.0, 0.0, lista, alto + 1.0);
        ui.l.caja(columna, 0.0, tema.fondo.al(1.0));
        ui.l.caja(columna, 0.0, tema.realce.al(tema.realce.a as f32 / 255.0 * 0.5));
        let todas = [
            (Pestana::Apariencia, tr("Apariencia"), Icono::Pincel),
            (Pestana::Barra, tr("Barra"), Icono::BarraArriba),
            (Pestana::Dock, tr("Dock"), Icono::DockAbajo),
            (Pestana::Widgets, tr("Widgets"), Icono::Widgets),
            (Pestana::Fondo, tr("Fondo"), Icono::Fondo),
            (Pestana::General, tr("General"), Icono::Engranaje),
        ];
        for (i, (cual, nombre, icono)) in todas.into_iter().enumerate() {
            let y = 20.0 + 42.0 * i as f32;
            let c = ui.c(12.0, y, lista - 24.0, 38.0);
            let control = Control::Pestana(cual);
            let activa = self.pestana == cual;
            if activa || ui.es_encima(&control) {
                ui.l.caja(c, 8.0 * ui.s, tema.realce);
            }
            if activa {
                ui.l.caja(Caja::nueva(c.x, c.y + c.h * 0.28, 3.0 * ui.s, c.h * 0.44), 1.5 * ui.s, tema.acento);
            }
            let color = if activa { tema.texto } else { tema.suave };
            ui.icono(icono, if angosta { 23.0 } else { 26.0 }, y + 11.0, 16.0, color);
            if !angosta {
                ui.texto(nombre, 54.0, y + 19.0, if activa { Estilo::fuerte(14.0) } else { Estilo::normal(14.0) }, color, 120.0);
            }
            ui.zona(c, control);
        }
        // Abajo, deshacer y rehacer. Sirven para cualquier cambio, así que están siempre a la vista.
        let abajo = alto - 50.0;
        let deshacer = if angosta { ("", abajo - 42.0, 38.0) } else { (tr("Deshacer"), abajo, lista - 66.0) };
        for (icono, x, (texto, y, w), control, sirve) in
            [(Icono::Deshacer, 12.0, deshacer, Control::Deshacer, atras), (Icono::Rehacer, lista - 50.0, ("", abajo, 38.0), Control::Rehacer, adelante)]
        {
            let c = ui.c(x, y, w, 38.0);
            let color = if sirve { tema.texto } else { tema.suave.al(0.45) };
            if sirve && ui.es_encima(&control) {
                ui.l.caja(c, 8.0 * ui.s, tema.realce);
            }
            ui.icono(icono, x + if texto.is_empty() { 11.0 } else { 14.0 }, y + 11.0, 16.0, color);
            ui.texto(texto, x + 42.0, y + 19.0, Estilo::normal(14.0), color, 90.0);
            if sirve {
                ui.zona(c, control);
            }
        }
    }

    // ---- Páginas ----

    fn pagina_apariencia(&mut self, ui: &mut Ui, v: &Vista) {
        ui.titulo(tr("Apariencia"));
        ui.nota(tr("Elige un estilo para partir, y después cambia lo que quieras."));
        let columnas = if ui.ancho > 900.0 { 6 } else { 4 };
        let (hueco, alto) = (12.0, 92.0);
        let w = (ui.ancho - hueco * (columnas - 1) as f32) / columnas as f32;
        for (i, e) in ESTILOS.iter().enumerate() {
            let (x, y) = (ui.x + (w + hueco) * (i % columnas) as f32, ui.y + (alto + 30.0) * (i / columnas) as f32);
            let c = ui.c(x, y, w, alto);
            let control = Control::Estilo(i);
            let puesto = e.puesto(v.a);
            let imagen = self.muestra(i, c, ui, v);
            ui.l.imagen_redonda(c.x as i32, c.y as i32, &imagen, 9.0 * ui.s);
            marco(ui, c, 9.0, puesto, ui.es_encima(&control));
            let e = if puesto { Estilo::fuerte(12.5) } else { Estilo::normal(12.5) };
            ui.texto(tr(ESTILOS[i].nombre), x + 2.0, y + alto + 13.0, e, if puesto { ui.tema.texto } else { ui.tema.suave }, w);
            ui.zona(c, control);
        }
        ui.y += (alto + 30.0) * ESTILOS.len().div_ceil(columnas) as f32;

        ui.seccion(tr("Colores"));
        let mut filas = vec![Fila::Op(Op::Modo), Fila::Op(Op::Acento)];
        if v.a.es(Op::Acento, "propio") {
            filas.push(Fila::Color { texto: tr("El color principal"), valor: Some(v.a.acento), cual: CualColor::Acento, automatico: None });
        }
        filas.push(Fila::Color {
            texto: tr("Color de la barra y el dock"),
            valor: v.a.color_barras,
            cual: CualColor::Barras,
            automatico: Some(tr("Según el modo")),
        });
        ui.tarjeta(&filas);

        ui.seccion(tr("Letra y forma"));
        ui.tarjeta(&[
            Fila::Letra(tr("Tipo de letra"), v.a.letra.clone(), CualLetra::App),
            Fila::Num(Num::Letra),
            Fila::Num(Num::Esquinas),
            Fila::Si(Si::Borde),
        ]);
    }

    /// La vista previa de un estilo. También se guarda, porque son varias y no cambian.
    fn muestra(&mut self, i: usize, c: Caja, ui: &Ui, v: &Vista) -> Arc<Imagen> {
        let mut a = v.a.clone();
        ESTILOS[i].poner(&mut a);
        let t = tema::armar(&a, v.del_fondo);
        let mut h = DefaultHasher::new();
        (i, c.w as i32, c.h as i32, t.fondo.a_texto(), t.acento.a_texto(), "estilo").hash(&mut h);
        let clave = h.finish();
        if let Some(i) = self.previa_guardada(clave) {
            return i;
        }
        let imagen = Lienzo::nuevo(c.w as i32, c.h as i32).map_or(Imagen { ancho: 1, alto: 1, px: vec![0] }, |mut l| {
            muestra_de_estilo(&mut l, ui.t, ui.s, &a, &t);
            l.como_imagen()
        });
        self.guardar_previa(clave, imagen, false)
    }

    fn previa_guardada(&mut self, clave: u64) -> Option<Arc<Imagen>> {
        let p = self.previas.iter_mut().find(|p| p.clave == clave)?;
        p.dibujo = self.dibujos;
        Some(p.imagen.clone())
    }

    fn guardar_previa(&mut self, clave: u64, imagen: Imagen, lleva_imagenes: bool) -> Arc<Imagen> {
        if self.previas.len() > 120 {
            self.previas.drain(..60);
        }
        let imagen = Arc::new(imagen);
        self.previas.push(Previa { clave, imagen: imagen.clone(), lleva_imagenes, dibujo: self.dibujos });
        imagen
    }

    fn pagina_letras(&mut self, ui: &mut Ui, v: &Vista) {
        let Some((cual, lista)) = &self.letras else { return };
        // Lo de arriba no baja con la lista, para poder volver desde cualquier parte.
        ui.y = 28.0;
        ui.boton_icono(Icono::Volver, ui.x - 8.0, ui.y - 2.0, 32.0, Control::Volver);
        ui.x += 30.0;
        ui.titulo(tr("Tipo de letra"));
        ui.x -= 30.0;
        let pagina = ui.l.alto as f32 / ui.s;
        ui.cortar(Some(ui.c(self.lista, ui.y, ui.l.ancho as f32 / ui.s - self.lista, pagina - ui.y)));
        ui.y -= self.bajado;
        let puesta = match cual {
            CualLetra::App => v.a.letra.clone(),
            CualLetra::Widget => v.widgets.iter().find(|w| Some(w.id) == self.widget).map(|w| w.letra.clone()).unwrap_or_default(),
        };
        let columnas = 3;
        let (hueco, alto) = (8.0, 44.0);
        let w = (ui.ancho - hueco * (columnas - 1) as f32) / columnas as f32;
        let a_la_vista = ui.l.alto as f32 / ui.s;
        let todas = std::iter::once(String::new()).chain(lista.iter().cloned());
        let mut n = 0;
        for (i, nombre) in todas.enumerate() {
            n = i + 1;
            let (x, y) = (ui.x + (w + hueco) * (i % columnas) as f32, ui.y + (alto + hueco) * (i / columnas) as f32);
            if y + alto < 0.0 || y > a_la_vista {
                continue; // puede haber cientos: solo se dibujan las que se ven
            }
            let c = ui.c(x, y, w, alto);
            let control = Control::Letra(*cual, nombre.clone());
            ui.l.caja(c, 8.0 * ui.s, if ui.es_encima(&control) { ui.tema.carril } else { ui.tema.realce });
            if nombre == puesta {
                ui.l.borde(c, 8.0 * ui.s, 2.0 * ui.s, ui.tema.acento);
            }
            let e = Estilo { letra: ui.t.letra(&nombre), ..Estilo::normal(15.0) };
            let texto = match (nombre.is_empty(), cual) {
                (true, CualLetra::App) => tr("La de Windows"),
                (true, CualLetra::Widget) => tr("La de la app"),
                _ => &nombre,
            };
            ui.texto(texto, x + 14.0, y + alto / 2.0, e, ui.tema.texto, w - 26.0);
            ui.zona(c, control);
        }
        ui.y += (alto + hueco) * n.div_ceil(columnas) as f32;
    }

    fn pagina_barra(&mut self, ui: &mut Ui, v: &Vista) {
        ui.titulo(tr("Barra"));
        ui.tarjeta(&[Fila::Si(Si::VerBarra)]);
        if !v.a.si(Si::VerBarra) {
            como_volver(ui);
            return;
        }
        if v.cede.0 {
            ui.nota(tr("Seelen UI está abierto y ya muestra su barra: esta se ve solo mientras tienes los ajustes abiertos. Se cambia en General."));
        }
        ui.y += 4.0;
        ui.nota(tr("Arrastra cada elemento al lado y en el orden que quieras."));
        self.tablero_de_modulos(ui, v.a);
        if let Some((lado, i)) = self.modulo
            && let Some(Modulo::Texto(t)) = v.a.modulos[lado].get(i)
        {
            ui.tarjeta(&[Fila::Parrafo {
                texto: tr("Lo que dice"),
                valor: t.clone(),
                cual: CualTexto::Modulo(lado, i),
                pista: tr("Escribe algo"),
                datos: true,
            }]);
        }
        ui.seccion(tr("Forma y lugar"));
        ui.tarjeta(&[
            Fila::Op(Op::LadoBarra),
            Fila::Op(Op::FormaBarra),
            Fila::Num(Num::TamanoBarra),
            Fila::Num(Num::TransparenciaBarra),
            Fila::Num(Num::MargenBarra),
            Fila::Si(Si::EsconderBarra),
            Fila::Num(Num::EsperaBarra),
        ]);
        ui.seccion(tr("Fecha y hora"));
        ui.tarjeta(&[Fila::Op(Op::Fecha), Fila::Si(Si::Hora12), Fila::Si(Si::Segundos)]);
        if v.a.modulos.iter().flatten().any(|m| *m == Modulo::Clima) {
            ui.seccion(tr("Clima"));
            ui.tarjeta(&[ciudad(v.a)]);
            nota_del_clima(ui);
        }
    }

    fn tablero_de_modulos(&mut self, ui: &mut Ui, a: &Ajustes) {
        const ALTO: f32 = 34.0;
        const PASO: f32 = 40.0;
        let hueco = 10.0;
        let w = (ui.ancho - 2.0 * hueco) / 3.0;
        let filas = a.modulos.iter().map(Vec::len).max().unwrap_or(0).max(2) as f32;
        let alto = 38.0 + PASO * filas + 6.0;
        let llevado = self.agarre.as_ref().filter(|g| g.movido).and_then(|g| if let Control::Modulo(l, i) = g.control { Some((l, i)) } else { None });
        let destino = llevado.and_then(|_| self.lugar_del_modulo(a));
        for (lado, titulo) in [tr("Izquierda"), tr("Centro"), tr("Derecha")].into_iter().enumerate() {
            let x = ui.x + (w + hueco) * lado as f32;
            let c = ui.c(x, ui.y, w, alto);
            self.columnas[lado] = ui.c(x, ui.y + 34.0, w, alto - 34.0);
            ui.l.caja(c, 9.0 * ui.s, ui.tema.realce);
            ui.texto(titulo, x + 14.0, ui.y + 18.0, Estilo::normal(12.5), ui.tema.suave, w);
            for (i, m) in a.modulos[lado].iter().enumerate() {
                let y = ui.y + 34.0 + PASO * i as f32;
                let ficha = ui.c(x + 8.0, y, w - 16.0, ALTO);
                let (control, quitar) = (Control::Modulo(lado, i), Control::QuitarModulo(lado, i));
                let con_mouse = ui.es_encima(&control) || ui.es_encima(&quitar);
                if llevado == Some((lado, i)) {
                    ui.l.borde(ficha, 7.0 * ui.s, ui.s.max(1.0), ui.tema.carril);
                    continue;
                }
                ui.l.caja(ficha, 7.0 * ui.s, ui.tema.carril);
                if con_mouse || self.modulo == Some((lado, i)) {
                    ui.l.borde(ficha, 7.0 * ui.s, 1.4 * ui.s, if self.modulo == Some((lado, i)) { ui.tema.acento } else { ui.tema.suave });
                }
                ui.icono(icono_de(m), x + 18.0, y + 9.5, 15.0, ui.tema.texto);
                ui.texto(&m.nombre(), x + 42.0, y + ALTO / 2.0, Estilo::normal(13.0), ui.tema.texto, w - 84.0);
                ui.zona(ficha, control);
                ui.boton_icono(Icono::Quitar, x + w - 38.0, y + 4.0, 26.0, quitar);
            }
            if let Some((_, lugar)) = destino.filter(|d| d.0 == lado) {
                let linea = ui.c(x + 8.0, ui.y + 30.0 + PASO * lugar as f32, w - 16.0, 3.0);
                ui.l.caja(linea, 1.5 * ui.s, ui.tema.acento);
            }
        }
        ui.y += alto + 10.0;

        // Los que no están puestos.
        let puestos: Vec<&Modulo> = a.modulos.iter().flatten().collect();
        let mut x = 0.0;
        let faltan = TODOS.iter().enumerate().filter(|(_, t)| !puestos.contains(&&t.0)).map(|(i, t)| (i, tr(t.2)));
        ui.texto(tr("Agregar:"), ui.x + 2.0, ui.y + 17.0, Estilo::normal(12.5), ui.tema.suave, 80.0);
        x += 62.0;
        for (i, nombre) in faltan.chain([(TODOS.len(), tr("Texto propio"))]) {
            let w = ui.ancho_boton(nombre, true);
            if x + w > ui.ancho {
                (x, ui.y) = (0.0, ui.y + 40.0);
            }
            ui.boton(nombre, Some(Icono::Mas), ui.x + x, ui.y, Control::AgregarModulo(i));
            x += w + 6.0;
        }
        ui.y += 46.0;
    }

    /// En qué columna y lugar quedaría el módulo que se está llevando.
    fn lugar_del_modulo(&self, a: &Ajustes) -> Option<(usize, usize)> {
        let (x, y) = self.mouse;
        let cerca = |c: &Caja| if x < c.x { c.x - x } else { (x - c.x - c.w).max(0.0) };
        let lado = (0..3).min_by(|i, j| cerca(&self.columnas[*i]).total_cmp(&cerca(&self.columnas[*j])))?;
        let c = self.columnas[lado];
        if y < c.y - 60.0 * self.escala || y > c.y + c.h + 60.0 * self.escala {
            return None;
        }
        let lugar = ((y - c.y) / (40.0 * self.escala)).round().max(0.0) as usize;
        Some((lado, lugar.min(a.modulos[lado].len())))
    }

    /// Dibuja pegado al mouse el módulo que se está llevando.
    fn llevar_modulo(&self, ui: &mut Ui) {
        let Some(Agarre { control: Control::Modulo(lado, i), movido: true, zona, desde, .. }) = &self.agarre else { return };
        let Some(m) = ui.a.modulos[*lado].get(*i) else { return };
        let c = Caja { x: zona.x + self.mouse.0 - desde.0, y: zona.y + self.mouse.1 - desde.1, ..*zona };
        ui.l.sombra(c, 7.0 * ui.s, 12.0 * ui.s, ui.tema.sombra);
        ui.l.caja(c, 7.0 * ui.s, ui.tema.fondo.al(1.0).hacia(ui.tema.acento, 0.25));
        ui.l.borde(c, 7.0 * ui.s, 1.4 * ui.s, ui.tema.acento);
        let (x, y) = (c.x / ui.s, c.y / ui.s);
        ui.icono(icono_de(m), x + 10.0, y + 9.5, 15.0, ui.tema.texto);
        ui.texto(&m.nombre(), x + 34.0, y + c.h / ui.s / 2.0, Estilo::normal(13.0), ui.tema.texto, c.w / ui.s - 44.0);
    }

    fn pagina_widgets(&mut self, ui: &mut Ui, v: &Vista) {
        ui.titulo(tr("Widgets"));
        ui.tarjeta(&[Fila::Si(Si::VerWidgets), Fila::Si(Si::WidgetsFijos), Fila::Si(Si::IconoReproductor), ciudad(v.a)]);
        nota_del_clima(ui);
        if !v.widgets.is_empty() {
            ui.seccion(tr("En tu escritorio"));
            ui.nota(tr("Haz clic en uno para cambiarlo. En el escritorio puedes arrastrarlo, y agrandarlo desde la esquina."));
            self.rejilla(ui, v, v.widgets, |w, _| Control::AbrirWidget(w.id), true);
        }
        ui.seccion(tr("Agregar"));
        ui.nota(tr("Haz clic en uno y aparecerá en tu escritorio. Todos se pueden desarmar y cambiar, y con “En blanco” armas el tuyo."));
        let galeria = std::mem::take(&mut self.galeria);
        self.rejilla(ui, v, &galeria, |_, i| Control::AgregarWidget(i), false);
        self.galeria = galeria;
    }

    /// Lo que ocupa la parte de los que ya están en el escritorio.
    fn alto_de_los_puestos(&self, cuantos: usize) -> f32 {
        if cuantos == 0 { 0.0 } else { 66.0 + 152.0 * cuantos.div_ceil(self.por_linea) as f32 }
    }

    /// Widgets en miniatura, varios por línea.
    fn rejilla(&mut self, ui: &mut Ui, v: &Vista, lista: &[Widget], control: impl Fn(&Widget, usize) -> Control, propios: bool) {
        let hueco = 12.0;
        let columnas = ((ui.ancho + hueco) / 190.0).floor().max(2.0) as usize;
        self.por_linea = columnas;
        let w = (ui.ancho - hueco * (columnas - 1) as f32) / columnas as f32;
        let alto = 122.0;
        let de_muestra = Datos::de_muestra(v.datos);
        let a_la_vista = ui.l.alto as f32 / ui.s;
        for (i, widget) in lista.iter().enumerate() {
            let (x, y) = (ui.x + (w + hueco) * (i % columnas) as f32, ui.y + (alto + 30.0) * (i / columnas) as f32);
            if y + alto + 30.0 < 0.0 || y > a_la_vista {
                continue;
            }
            let c = ui.c(x, y, w, alto);
            let k = control(widget, i);
            let imagen = self.previa(widget, (c.w as i32, c.h as i32), ui.s, v, if propios { v.datos } else { &de_muestra }, propios);
            ui.l.imagen_redonda(c.x as i32, c.y as i32, &imagen, 10.0 * ui.s);
            let quitar = Control::QuitarWidget(widget.id);
            let encima = ui.es_encima(&k) || (propios && ui.es_encima(&quitar));
            marco(ui, c, 10.0, false, encima);
            ui.texto(&widget.nombre, x + 2.0, y + alto + 13.0, Estilo::normal(12.5), if encima { ui.tema.texto } else { ui.tema.suave }, w - 6.0);
            ui.zona(c, k);
            if propios && encima {
                let b = ui.c(x + w - 32.0, y + 6.0, 26.0, 26.0);
                ui.l.caja(b, 13.0 * ui.s, ui.tema.fondo.al(0.92));
                ui.boton_icono(Icono::Quitar, x + w - 32.0, y + 6.0, 26.0, quitar);
            }
        }
        ui.y += (alto + 30.0) * lista.len().div_ceil(columnas) as f32;
    }

    /// La miniatura de un widget. Se guarda, porque dibujarlas todas de nuevo cada vez sería lento.
    fn previa(&mut self, w: &Widget, medida: (i32, i32), s: f32, v: &Vista, d: &Datos, propios: bool) -> Arc<Imagen> {
        let mut h = DefaultHasher::new();
        let t = v.tema;
        (w.escribir(), medida, &v.a.letra, [t.fondo, t.texto, t.acento, t.contorno].map(Color::a_texto), t.fondo.a, (t.esquinas * 100.0) as i32).hash(&mut h);
        crate::idioma::actual().clave().hash(&mut h);
        (d.t.wHour, d.t.wMinute, d.t.wDay).hash(&mut h);
        d.musica.as_ref().map(|m| (&m.titulo, m.caratula.as_ref().map(|c| c.huella))).hash(&mut h);
        d.clima.as_ref().map(|c| (&c.ciudad, c.temperatura as i32, c.codigo)).hash(&mut h);
        let clave = h.finish();
        if let Some(i) = self.previa_guardada(clave) {
            return i;
        }
        let imagen = Lienzo::nuevo(medida.0, medida.1).map_or(Imagen { ancho: 1, alto: 1, px: vec![0] }, |mut l| {
            let c = Caja::nueva(0.0, 0.0, medida.0 as f32, medida.1 as f32);
            telon(&mut l, c, 0.0, t);
            let u = ((c.w - 20.0 * s) / w.ancho).min((c.h - 20.0 * s) / w.alto).min(0.9 * s);
            let e = Escena { datos: d, tema: t, textos: v.textos, mes: 0, bajada: 0, encima: None, de_muestra: true, con_fuentes: propios };
            pintar_widget::pintar(&mut l, w, &e, ((c.w - w.ancho * u) / 2.0).round(), ((c.h - w.alto * u) / 2.0).round(), u);
            if w.piezas.is_empty() {
                let lado = 26.0 * s;
                crate::trazos::dibujar(&mut l, Icono::Mas, Caja::nueva((c.w - lado) / 2.0, (c.h - lado) / 2.0, lado, lado), t.texto, t);
            }
            l.como_imagen()
        });
        self.guardar_previa(clave, imagen, w.lleva_imagenes())
    }

    fn pagina_fondo(&mut self, ui: &mut Ui, v: &Vista) {
        ui.titulo(tr("Fondo de pantalla"));
        let mut x = ui.x;
        for (o, nombre) in [(Origen::Animados, tr("Animados")), (Origen::Archivos, tr("Mis archivos")), (Origen::WallpaperEngine, "Wallpaper Engine")] {
            x += ui.ficha(nombre, x, ui.y, self.origen == o, Control::Origen(o)) + 8.0;
        }
        ui.y += 44.0;

        // Lo que se puede ajustar del fondo que está puesto.
        let a = v.a;
        if let Fondo::Animado(efecto) = a.fondo {
            let puesta = a.num(Num::Paleta) as usize;
            ui.tarjeta(&[Fila::Nota(""), Fila::Num(Num::Velocidad), Fila::Si(Si::FondoConMusica), Fila::Si(Si::PausarTapado), Fila::Si(Si::PausarBateria)]);
            // Los colores van en la primera fila, que quedó vacía para esto.
            let y = ui.y - 10.0 - FILA * 4.0 - 36.0;
            ui.texto(tr("Colores"), ui.x + 16.0, y + 19.0, Estilo::normal(13.5), ui.tema.texto, 100.0);
            for (i, (_, colores)) in PALETAS.iter().enumerate() {
                let [_, principal, luz] = if i == 0 { efecto.dato().colores } else { *colores };
                let c = ui.c(ui.x + ui.ancho - 14.0 - 31.0 * (PALETAS.len() - i) as f32, y + 8.0, 23.0, 23.0);
                let r = c.w / 2.0;
                ui.l.caja(c, r, principal);
                ui.l.disco((c.x + r * 1.38, c.y + r * 1.38), r * 0.43, luz);
                if i == puesta {
                    ui.l.borde(c.hacia_adentro(-3.0 * ui.s), r + 3.0 * ui.s, 1.8 * ui.s, ui.tema.texto);
                }
                ui.zona(c.hacia_adentro(-3.0 * ui.s), Control::Paleta(i));
            }
        } else if let Fondo::Video(_) = a.fondo {
            ui.tarjeta(&[Fila::Si(Si::FondoConSonido), Fila::Si(Si::PausarTapado), Fila::Si(Si::PausarBateria)]);
        } else if let Fondo::WallpaperEngine(_) = a.fondo {
            ui.tarjeta(&[Fila::Botones(vec![
                (tr("Pausar"), Some(Icono::Pausa), Control::Accion(Accion::PausarMotor)),
                (tr("Continuar"), Some(Icono::Seguir), Control::Accion(Accion::SeguirMotor)),
            ])]);
        }

        let mut fichas: Vec<(String, Miniatura, Control)> = Vec::new();
        match self.origen {
            Origen::Animados => {
                fichas.push((tr("El de Windows [fondo]").into(), Miniatura::Windows, Control::Fondo(Fondo::DeWindows)));
                fichas.extend(EFECTOS.iter().map(|e| (tr(e.nombre).to_string(), Miniatura::Propia(e.vista), Control::Fondo(Fondo::Animado(e.cual)))));
            }
            Origen::Archivos => {
                fichas.push((tr("Agregar…").into(), Miniatura::Mas, Control::Accion(Accion::AgregarFondo)));
                for ruta in &a.recientes {
                    let Some(f) = Fondo::de_archivo(ruta) else { continue };
                    fichas.push((widgets::nombre_de(ruta), Miniatura::Archivo(ruta.clone()), Control::Fondo(f)));
                }
            }
            Origen::WallpaperEngine => {
                // Los que son un simple video los toca el motor propio, que usa menos RAM.
                fichas.extend(self.obras.iter().flatten().map(|o| {
                    let f = o.video.clone().map_or(Fondo::WallpaperEngine(o.proyecto.clone()), Fondo::Video);
                    (o.titulo.clone(), Miniatura::Archivo(o.vista.clone()), Control::Fondo(f))
                }));
                if fichas.is_empty() {
                    ui.nota(tr("No encontré fondos de Wallpaper Engine en este equipo."));
                }
            }
        }
        let hueco = 12.0;
        let columnas = ((ui.ancho + hueco) / 170.0).floor().max(3.0) as usize;
        let w = (ui.ancho - hueco * (columnas - 1) as f32) / columnas as f32;
        let alto = (w * 0.625).round();
        let (cuantas, a_la_vista) = (fichas.len(), ui.l.alto as f32 / ui.s);
        for (i, (nombre, vista, control)) in fichas.into_iter().enumerate() {
            let (x, y) = (ui.x + (w + hueco) * (i % columnas) as f32, ui.y + (alto + 30.0) * (i / columnas) as f32);
            if y + alto + 30.0 < 0.0 || y > a_la_vista {
                continue;
            }
            let c = ui.c(x, y, w, alto);
            ui.l.caja(c, 9.0 * ui.s, ui.tema.carril);
            let icono = match vista {
                Miniatura::Windows => Some(Icono::Escritorio),
                Miniatura::Mas => Some(Icono::Mas),
                Miniatura::Propia(jpg) => {
                    let i = self.propia(jpg, c.w as i32, c.h as i32);
                    ui.l.imagen_redonda(c.x as i32, c.y as i32, &i, 9.0 * ui.s);
                    None
                }
                Miniatura::Archivo(ruta) => match vistas::pedir(Que::Cubrir(ruta), c.w as i32, c.h as i32) {
                    Some(Some(i)) => {
                        ui.l.imagen_redonda(c.x as i32, c.y as i32, &i, 9.0 * ui.s);
                        None
                    }
                    Some(None) => Some(Icono::Imagen),
                    None => None,
                },
            };
            if let Some(i) = icono {
                ui.icono(i, x + w / 2.0 - 14.0, y + alto / 2.0 - 14.0, 28.0, ui.tema.suave);
            }
            let puesto = matches!(&control, Control::Fondo(f) if *f == a.fondo);
            marco(ui, c, 9.0, puesto, ui.es_encima(&control));
            let e = if puesto { Estilo::fuerte(12.5) } else { Estilo::normal(12.5) };
            ui.texto(&nombre, x + 2.0, y + alto + 13.0, e, if puesto { ui.tema.texto } else { ui.tema.suave }, w - 4.0);
            ui.zona(c, control);
        }
        ui.y += (alto + 30.0) * cuantas.div_ceil(columnas) as f32;
    }

    /// La vista previa de un fondo propio, que viene dentro del programa.
    fn propia(&mut self, jpg: &'static [u8], w: i32, h: i32) -> Arc<Imagen> {
        let mut resumen = DefaultHasher::new();
        (jpg.as_ptr() as usize, w, h).hash(&mut resumen);
        let clave = resumen.finish();
        if let Some(i) = self.previa_guardada(clave) {
            return i;
        }
        let i = imagenes::de_bytes(jpg).map_or(Imagen { ancho: 1, alto: 1, px: vec![0] }, |i| i.cubrir(w, h));
        self.guardar_previa(clave, i, false)
    }

    fn pagina_general(&mut self, ui: &mut Ui) {
        ui.titulo(tr("General"));
        ui.tarjeta(&[
            Fila::Interruptor(tr("Iniciar con Windows"), self.con_windows, Control::Accion(Accion::IniciarConWindows)),
            Fila::Op(Op::Idioma),
            Fila::Op(Op::Pantallas),
            Fila::Op(Op::AtajoBuscador),
            Fila::Si(Si::EsconderBarraDeWindows),
            Fila::Si(Si::InicioPropio),
            Fila::Si(Si::TeclaWindows),
            Fila::Si(Si::PanelPropio),
            Fila::Si(Si::Hora12),
            ciudad(ui.a),
        ]);
        nota_del_clima(ui);
        ui.seccion(tr("Volumen"));
        ui.tarjeta(&[
            Fila::Si(Si::VolumenPropio),
            Fila::Op(Op::AlturaVolumen),
            Fila::Op(Op::LadoVolumen),
            Fila::Num(Num::TamanoVolumen),
            Fila::Num(Num::RatoVolumen),
        ]);
        ui.seccion(tr("Tu configuración"));
        ui.tarjeta(&[
            Fila::Botones(vec![
                (tr("Guardar en un archivo…"), None, Control::Accion(Accion::GuardarEstilo)),
                (tr("Cargar de un archivo…"), None, Control::Accion(Accion::CargarEstilo)),
                (tr("Volver al original…"), None, Control::Accion(Accion::Restablecer)),
            ]),
            Fila::Nota(tr("El archivo lleva los colores, la barra, el dock y los widgets. Sirve de respaldo, o para compartir tu estilo.")),
        ]);
        ui.seccion("Seelen UI");
        ui.tarjeta(&[
            Fila::Si(Si::CederASeelen),
            Fila::Botones(vec![
                (tr("Comparar RAM"), None, Control::Accion(Accion::CompararRam)),
                (tr("Traer mis apps y medidas"), None, Control::Accion(Accion::TraerDeSeelen)),
            ]),
        ]);
        ui.seccion(tr("Esta app"));
        const AVISOS: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new/choose");
        let nueva = version::nueva().map(|v| tr_con("Bajar la versión {version}…", &[("version", &v)]));
        let mut de_version = vec![Fila::Si(Si::AvisarVersion)];
        if let Some(bajar) = &nueva {
            de_version.push(Fila::Botones(vec![(bajar, None, Control::Accion(Accion::AbrirPagina(version::PAGINA)))]));
        }
        de_version
            .push(Fila::Nota(tr("Una vez al día le pregunta a GitHub cuál es la última versión. No envía nada tuyo, y no descarga ni instala nada sola.")));
        ui.tarjeta(&de_version);
        ui.tarjeta(&[
            Fila::Botones(vec![
                (tr("Avisar de un error o pedir una mejora"), None, Control::Accion(Accion::AbrirPagina(AVISOS))),
                (tr("Ver el código"), None, Control::Accion(Accion::AbrirPagina(env!("CARGO_PKG_REPOSITORY")))),
                (tr("Cerrar RUSTLEEN"), None, Control::Accion(Accion::CerrarApp)),
            ]),
            Fila::Nota(tr("Los avisos y el código están en GitHub. Para escribir ahí hace falta una cuenta, que es gratis.")),
        ]);
        ui.y += 6.0;
        ui.nota(&tr_con(
            "RUSTLEEN {version} · © 2026 Peepklas · Software libre, licencia GPL 3 · El clima viene de Open-Meteo.com",
            &[("version", &env!("CARGO_PKG_VERSION"))],
        ));
    }
}

enum Miniatura {
    Windows,
    Mas,
    Propia(&'static [u8]),
    Archivo(String),
}

/// Debajo de la ciudad, por qué no se supo el clima, si no se supo.
pub fn nota_del_clima(ui: &mut Ui) {
    if let Some(f) = clima::falla(&ui.a.ciudad) {
        ui.y += 4.0;
        ui.nota(&f.explicada());
    }
}

pub fn ciudad(a: &Ajustes) -> Fila<'static> {
    Fila::Campo { texto: tr("Ciudad del clima"), valor: a.ciudad.clone(), cual: CualTexto::Ciudad, pista: tr("Santiago, Chile") }
}

/// Sin barra ni dock no queda dónde hacer clic derecho: hay que saber cómo volver.
fn como_volver(ui: &mut Ui) {
    if !ui.a.si(Si::VerBarra) && !ui.a.si(Si::VerDock) {
        ui.nota(tr("La barra y el dock están apagados. Para volver a estos ajustes, abre RUSTLEEN otra vez."));
    }
}

fn pagina_dock(ui: &mut Ui, v: &Vista) {
    ui.titulo(tr("Dock"));
    ui.tarjeta(&[Fila::Si(Si::VerDock)]);
    if !ui.a.si(Si::VerDock) {
        como_volver(ui);
        return;
    }
    if v.cede.1 {
        ui.nota(tr("Seelen UI está abierto y ya muestra su dock: este se ve solo mientras tienes los ajustes abiertos. Se cambia en General."));
    }
    ui.tarjeta(&[
        Fila::Op(Op::LadoDock),
        Fila::Num(Num::TamanoDock),
        Fila::Num(Num::TransparenciaDock),
        Fila::Num(Num::Separacion),
        Fila::Num(Num::Relleno),
        Fila::Num(Num::Margen),
        Fila::Num(Num::Aumento),
        Fila::Op(Op::MarcaDock),
        Fila::Si(Si::NombresDock),
        Fila::Si(Si::EsconderDock),
        Fila::Num(Num::EsperaDock),
    ]);
    ui.seccion(tr("Qué mostrar"));
    ui.tarjeta(&[Fila::Si(Si::VerInicio), Fila::Si(Si::VerEscritorio), Fila::Si(Si::VerPapelera), Fila::Si(Si::IconosDeWindows)]);
    let mut musica = vec![Fila::Si(Si::VerMusica)];
    if ui.a.si(Si::VerMusica) {
        musica.extend([Fila::Si(Si::MusicaConPortada), Fila::Si(Si::IconoReproductor)]);
    }
    ui.tarjeta(&musica);
    if !v.apps.is_empty() {
        ui.seccion(tr("Tus apps"));
        ui.nota(tr("Haz clic en una para ponerle otra imagen. Para ordenarlas, arrástralas en el dock, y con el clic derecho las fijas o las quitas."));
        apps_del_dock(ui, &v.apps);
    }
}

/// Las apps del dock con su imagen, varias por línea.
fn apps_del_dock(ui: &mut Ui, apps: &[AppDelDock]) {
    let (hueco, alto) = (8.0, 88.0);
    let columnas = ((ui.ancho + hueco) / 104.0).floor().max(3.0) as usize;
    let w = (ui.ancho - hueco * (columnas - 1) as f32) / columnas as f32;
    for (i, a) in apps.iter().enumerate() {
        let (x, y) = (ui.x + (w + hueco) * (i % columnas) as f32, ui.y + (alto + hueco) * (i / columnas) as f32);
        let (cambiar, volver) = (Control::Accion(Accion::ImagenDeApp(a.quien.clone())), Control::SuImagen(a.quien.clone()));
        let encima = ui.es_encima(&cambiar) || ui.es_encima(&volver);
        let c = ui.c(x, y, w, alto);
        ui.l.caja(c, 9.0 * ui.s, if encima { ui.tema.carril } else { ui.tema.realce });
        match a.imagen {
            Some(imagen) => ui.imagen(imagen, x + (w - 38.0) / 2.0, y + 13.0, 38.0),
            None => ui.icono(Icono::Imagen, x + (w - 28.0) / 2.0, y + 18.0, 28.0, ui.tema.suave),
        }
        let abajo = ui.c(x + 6.0, y + alto - 28.0, w - 12.0, 20.0);
        ui.t.en_caja(ui.l, a.nombre, Estilo::normal(12.0 * ui.s), if encima { ui.tema.texto } else { ui.tema.suave }, abajo, Alinear::Centro);
        ui.zona(c, cambiar);
        if a.propia {
            ui.boton_icono(Icono::Deshacer, x + w - 30.0, y + 4.0, 26.0, volver);
        }
    }
    ui.y += (alto + hueco) * apps.len().div_ceil(columnas) as f32 + 4.0;
}

fn icono_de(m: &Modulo) -> Icono {
    match m {
        Modulo::Inicio => Icono::Inicio,
        Modulo::Ventana => Icono::Escritorio,
        Modulo::Reloj => Icono::Reloj,
        Modulo::Musica => Icono::Musica,
        Modulo::Clima => Icono::Pronostico,
        Modulo::Cpu => Icono::Cpu,
        Modulo::Ram => Icono::Ram,
        Modulo::Disco => Icono::Disco,
        Modulo::Velocidad => Icono::Baja,
        Modulo::Red => Icono::Red { internet: true },
        Modulo::Volumen => Icono::Volumen { nivel: 80, silencio: false },
        Modulo::Bateria => Icono::Enchufe,
        Modulo::Avisos => Icono::Avisos,
        Modulo::Buscar => Icono::Lupa,
        Modulo::Escritorios => Icono::Escritorio,
        Modulo::Peso => Icono::Grafico,
        Modulo::Texto(_) => Icono::Texto,
    }
}

/// Dónde va el campo de Windows dentro del dibujado.
fn dentro_del_campo(c: Caja, alto: bool, s: f32) -> RECT {
    let (dx, dy) = (11.0 * s, if alto { 8.0 * s } else { (c.h - 19.0 * s) / 2.0 });
    RECT { left: (c.x + dx) as i32, top: (c.y + dy) as i32, right: (c.x + c.w - dx) as i32, bottom: (c.y + c.h - dy) as i32 }
}

/// Un borde para lo elegido o lo que está bajo el mouse.
fn marco(ui: &mut Ui, c: Caja, radio: f32, puesto: bool, encima: bool) {
    let s = ui.s;
    if puesto {
        ui.l.borde(c.hacia_adentro(-3.0 * s), (radio + 3.0) * s, 2.0 * s, ui.tema.acento);
    } else if encima {
        ui.l.borde(c, radio * s, 1.6 * s, ui.tema.texto);
    }
}

/// Un fondo suave, para ver los widgets como si estuvieran en el escritorio.
pub fn telon(l: &mut Lienzo, c: Caja, radio: f32, t: &Tema) {
    let arriba = Color::nuevo(96, 112, 158, 255).hacia(t.acento, 0.35);
    l.degradado(c, radio, arriba, Color::nuevo(34, 36, 62, 255).hacia(t.acento, 0.12));
}

/// Un escritorio en miniatura con la barra y el dock de un estilo.
fn muestra_de_estilo(l: &mut Lienzo, letras: &Textos, s: f32, a: &Ajustes, t: &Tema) {
    let c = Caja::nueva(0.0, 0.0, l.ancho as f32, l.alto as f32);
    telon(l, c, 0.0, t);
    let transparente = |n: Num| t.fondo_al(1.0 - a.num(n) / 100.0);
    let (color, r) = (transparente(Num::TransparenciaBarra), t.r(4.0) * s);
    let y = c.y + a.num(Num::MargenBarra) * 0.9 * s;
    let isla = |x: f32, w: f32| Caja::nueva((c.x + x * s).round(), y, w * s, 12.0 * s);
    let w = c.w / s;
    let islas = [isla(7.0, 42.0), isla(w / 2.0 - 17.0, 34.0), isla(w - 45.0, 38.0)];
    if a.es(Op::FormaBarra, "completa") {
        let pegada = a.num(Num::MargenBarra) == 0.0;
        let x = if pegada { 0.0 } else { 6.0 };
        l.caja(isla(x, w - 2.0 * x), if pegada { 0.0 } else { r }, color);
    } else if a.es(Op::FormaBarra, "islas") {
        islas.iter().for_each(|i| l.caja(*i, r, color));
    }
    let raya = |l: &mut Lienzo, x: f32, w: f32, color: Color| l.caja(Caja::nueva(x, y + 4.5 * s, w * s, 3.0 * s), 1.5 * s, color);
    raya(l, islas[0].x + 6.0 * s, 28.0, t.texto);
    raya(l, islas[1].x + 8.0 * s, 18.0, t.texto);
    raya(l, islas[2].x + 7.0 * s, 8.0, t.suave);
    raya(l, islas[2].x + 21.0 * s, 10.0, t.suave);

    let lado = 13.0;
    let largo = 5.0 * (lado + 4.0) + 6.0;
    let margen = a.num(Num::Margen) * 0.8;
    let dock = Caja::nueva((c.x + (w - largo) / 2.0 * s).round(), c.y + c.h - (margen + lado + 9.0) * s, largo * s, (lado + 9.0) * s);
    l.caja(dock, t.r(6.0) * s, transparente(Num::TransparenciaDock));
    l.borde(dock, t.r(6.0) * s, s.max(1.0), t.contorno);
    for i in 0..5 {
        let b = Caja::nueva(dock.x + (5.0 + (lado + 4.0) * i as f32) * s, dock.y + 4.5 * s, lado * s, lado * s);
        let tono = if i == 1 { t.acento } else { t.suave.al(0.55) };
        l.caja(b, t.r(3.5).min(6.5) * s, tono);
    }
    let muestra = Caja::nueva(c.x + 8.0 * s, dock.y - 24.0 * s, c.w - 16.0 * s, 20.0 * s);
    let e = Estilo { letra: letras.letra(&a.letra), ..Estilo::fuerte(13.0 * s) };
    letras.en_caja(l, "Aa", e, sobre(Color::nuevo(60, 64, 90, 255)), muestra, Alinear::Centro);
}

/// Deja un archivo primero en la lista de los que se usaron, si es nuevo.
pub fn recordar(a: &mut Ajustes, ruta: &str) {
    if !a.recientes.iter().any(|r| r == ruta) {
        a.recientes.insert(0, ruta.to_string());
        a.recientes.truncate(24);
    }
}

/// Qué se busca con la ventana de Windows para elegir archivos.
pub enum Buscar {
    Fondo,
    Foto,
    /// Para usarla de ícono. Vale también un programa, y se toma el suyo.
    Imagen,
    Programa,
    Carpeta,
    Estilo,
    /// Dónde guardar.
    GuardarEstilo,
}

/// Pregunta por un archivo. Es una ventana de Windows, y espera a que se cierre.
pub fn elegir_archivo(padre: HWND, que: Buscar) -> Option<String> {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::*;
    use windows::core::{GUID, HSTRING};
    let lista = |que: &[&str]| que.iter().map(|e| format!("*.{e}")).collect::<Vec<_>>().join(";");
    let (titulo, nombre, extensiones) = match que {
        Buscar::Fondo => (tr("Elige un video o una foto"), tr("Videos y fotos"), format!("{};{}", lista(&fondos::VIDEOS), lista(&fondos::FOTOS))),
        Buscar::Foto => (tr("Elige una foto"), tr("Fotos"), lista(&fondos::FOTOS)),
        Buscar::Imagen => (tr("Elige una imagen"), tr("Imágenes, íconos y programas"), format!("{};{}", lista(&fondos::FOTOS), lista(&["ico", "exe", "lnk"]))),
        Buscar::Programa => (tr("Elige una app o un archivo"), tr("Todo"), "*.*".into()),
        Buscar::Carpeta => (tr("Elige una carpeta"), tr("Carpetas"), String::new()),
        Buscar::Estilo => (tr("Elige una configuración guardada"), tr("Configuración de RUSTLEEN"), "*.rustleen;*.barranativa".into()),
        Buscar::GuardarEstilo => (tr("Guardar mi configuración"), tr("Configuración de RUSTLEEN"), "*.rustleen".into()),
    };
    let (titulo, nombre, extensiones) = (HSTRING::from(titulo), HSTRING::from(nombre), HSTRING::from(extensiones));
    let filtro = [COMDLG_FILTERSPEC { pszName: PCWSTR(nombre.as_ptr()), pszSpec: PCWSTR(extensiones.as_ptr()) }];
    unsafe {
        let clase: &GUID = if let Buscar::GuardarEstilo = que { &FileSaveDialog } else { &FileOpenDialog };
        let d: IFileDialog = CoCreateInstance(clase, None, CLSCTX_INPROC_SERVER).ok()?;
        match que {
            Buscar::Carpeta => d.SetOptions(d.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?,
            // El atajo sirve más que el programa al que apunta: guarda cómo abrirlo, y su propio ícono.
            Buscar::Programa => d.SetOptions(d.GetOptions().ok()? | FOS_NODEREFERENCELINKS).ok()?,
            Buscar::Imagen => {
                d.SetOptions(d.GetOptions().ok()? | FOS_NODEREFERENCELINKS).ok()?;
                d.SetFileTypes(&filtro).ok()?;
            }
            _ => d.SetFileTypes(&filtro).ok()?,
        }
        if let Buscar::GuardarEstilo = que {
            d.SetDefaultExtension(w!("rustleen")).ok()?;
            d.SetFileName(&HSTRING::from(tr("Mi estilo"))).ok()?;
        }
        d.SetTitle(&titulo).ok()?;
        d.Show(Some(padre)).ok()?;
        let ruta = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let texto = ruta.to_string().ok();
        CoTaskMemFree(Some(ruta.0.cast()));
        texto
    }
}
