// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Una ventana pegada a un borde de la pantalla: aparece al acercar el mouse y se va sola.

use crate::lienzo::{Caja, Lienzo};
use crate::ventana_activa;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HINSTANCE, HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, APPBARDATA, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

// Los mismos tiempos de Seelen UI, para que se sienta igual.
const ANTES_DE_MOSTRAR: Duration = Duration::from_millis(100);
const ANTES_DE_ESCONDER: Duration = Duration::from_millis(800);
/// Lo que dura el movimiento, en segundos.
const MOVIMIENTO: f32 = 0.16;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lado {
    Arriba,
    Abajo,
    Izquierda,
    Derecha,
}

impl Lado {
    /// ¿Va de arriba hacia abajo?
    pub fn vertical(self) -> bool {
        matches!(self, Lado::Izquierda | Lado::Derecha)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Orden {
    Nada,
    Mostrar,
    Esconder,
}

pub struct Superficie {
    pub ventana: HWND,
    pub monitor: RECT,
    /// La escala de Windows en este monitor.
    pub escala: f32,
    /// Cuánto se agranda o achica además de eso, según la pantalla y los ajustes.
    pub tamano: f32,
    /// Solo existe mientras se ve: escondida no gasta memoria.
    pub lienzo: Option<Lienzo>,
    /// Esquina superior izquierda de la ventana cuando está a la vista.
    pub origen: POINT,
    /// La parte dibujada, en puntos de la ventana. Fuera de ella el mouse ya "salió".
    pub activa: Caja,
    pub a_la_vista: bool,
    /// No se esconde sola.
    pub fija: bool,
    pub lado: Lado,
    pantalla: HMONITOR,
    avance: f32,
    en_borde: Option<Instant>,
    afuera: Option<Instant>,
    reserva: Option<RECT>,
    tapada_por: Option<HWND>,
    revisada: Instant,
}

impl Superficie {
    pub fn crear(instancia: HINSTANCE, clase: PCWSTR, monitor: HMONITOR, lado: Lado) -> Result<Self> {
        unsafe {
            let m = medidas(monitor)?.rcMonitor;
            let (mut ppp, mut ppp_y) = (96, 96);
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut ppp, &mut ppp_y);
            let y = if lado == Lado::Arriba { m.top } else { m.bottom - 1 };
            let ventana = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                clase,
                w!("RUSTLEEN"),
                WS_POPUP,
                m.left,
                y,
                m.right - m.left,
                1,
                None,
                None,
                Some(instancia),
                None,
            )?;
            Ok(Self {
                ventana,
                monitor: m,
                escala: ppp as f32 / 96.0,
                tamano: 1.0,
                lienzo: None,
                origen: POINT { x: m.left, y },
                activa: Caja::default(),
                a_la_vista: false,
                fija: false,
                pantalla: monitor,
                lado,
                avance: 0.0,
                en_borde: None,
                afuera: None,
                reserva: None,
                tapada_por: None,
                revisada: Instant::now(),
            })
        }
    }

    pub fn destruir(mut self) {
        self.soltar_reserva();
        let _ = unsafe { DestroyWindow(self.ventana) };
    }

    pub fn ancho_monitor(&self) -> i32 {
        self.monitor.right - self.monitor.left
    }

    /// Lo que mide una unidad de dibujo, en puntos de la pantalla.
    pub fn u(&self) -> f32 {
        self.escala * self.tamano
    }

    pub fn segun_pantalla(&self, minimo: f32, maximo: f32) -> f32 {
        segun_pantalla(&self.monitor, self.escala, minimo, maximo)
    }

    /// Cuánto ocupan en este borde otras barras que siempre se ven, como la de tareas de Windows.
    pub fn ocupado(&self) -> i32 {
        medidas(self.pantalla).map_or(0, |i| match self.lado {
            Lado::Arriba => i.rcWork.top - i.rcMonitor.top,
            Lado::Abajo => i.rcMonitor.bottom - i.rcWork.bottom,
            Lado::Izquierda => i.rcWork.left - i.rcMonitor.left,
            Lado::Derecha => i.rcMonitor.right - i.rcWork.right,
        })
    }

    /// Entrega el lienzo limpio, del tamaño pedido.
    pub fn preparar(&mut self, ancho: i32, alto: i32) -> Option<&mut Lienzo> {
        if self.lienzo.as_ref().is_none_or(|l| l.ancho != ancho || l.alto != alto) {
            self.lienzo = Lienzo::nuevo(ancho, alto).ok();
        }
        let l = self.lienzo.as_mut()?;
        l.llenar(0);
        Some(l)
    }

    /// Un punto de la pantalla, en puntos de esta ventana.
    pub fn adentro(&self, p: POINT) -> (f32, f32) {
        ((p.x - self.origen.x) as f32, (p.y - self.origen.y) as f32)
    }

    // ---- Aparecer y esconderse ----

    /// Decide según dónde está el mouse. `siempre`: no se esconde, salvo a pantalla completa.
    /// `retener`: hay un menú o un panel abierto que depende de ella.
    pub fn vigilar(&mut self, p: POINT, arrastrando: impl Fn() -> bool, retener: bool, siempre: bool) -> Orden {
        self.fija = siempre;
        let toca = self.toca_borde(p) && !arrastrando();
        // Saber si hay algo a pantalla completa cuesta un poco: se mira seguido solo si importa ahora.
        let cada = if toca || siempre || self.a_la_vista { 100 } else { 1000 };
        if self.revisada.elapsed() >= Duration::from_millis(cada) {
            self.revisada = Instant::now();
            self.tapada_por = ventana_activa::quien_tapa(&self.monitor, self.tapada_por, self.reserva.is_some());
        }
        if self.tapada_por.is_some() {
            self.en_borde = None;
            return if self.a_la_vista { Orden::Esconder } else { Orden::Nada };
        }
        if !self.a_la_vista {
            if siempre {
                return Orden::Mostrar;
            }
            if !toca {
                self.en_borde = None;
            } else if self.en_borde.get_or_insert_with(Instant::now).elapsed() >= ANTES_DE_MOSTRAR {
                self.en_borde = None;
                return Orden::Mostrar;
            }
            return Orden::Nada;
        }
        if siempre || retener || toca || self.encima(p) {
            self.afuera = None;
        } else if self.afuera.get_or_insert_with(Instant::now).elapsed() >= ANTES_DE_ESCONDER {
            self.afuera = None;
            return Orden::Esconder;
        }
        Orden::Nada
    }

    /// Otra app ya ocupa este lugar: se esconde, y no responde al mouse.
    pub fn ceder(&mut self) -> Orden {
        self.en_borde = None;
        if self.a_la_vista { Orden::Esconder } else { Orden::Nada }
    }

    fn toca_borde(&self, p: POINT) -> bool {
        let m = self.monitor;
        let dentro = p.x >= m.left && p.x < m.right && p.y >= m.top && p.y < m.bottom;
        dentro
            && match self.lado {
                Lado::Arriba => p.y == m.top,
                Lado::Abajo => p.y == m.bottom - 1,
                Lado::Izquierda => p.x == m.left,
                Lado::Derecha => p.x == m.right - 1,
            }
    }

    /// ¿El mouse está sobre lo dibujado, o entre eso y el borde de la pantalla?
    fn encima(&self, p: POINT) -> bool {
        let (x, y) = self.adentro(p);
        let (c, aire) = (self.activa, 6.0 * self.u());
        let m = self.monitor;
        let a_lo_ancho = x >= c.x - aire && x < c.x + c.w + aire;
        let a_lo_alto = y >= c.y - aire && y < c.y + c.h + aire;
        match self.lado {
            Lado::Arriba => p.y >= m.top && y < c.y + c.h + aire && a_lo_ancho,
            Lado::Abajo => p.y < m.bottom && y >= c.y - aire && a_lo_ancho,
            Lado::Izquierda => p.x >= m.left && x < c.x + c.w + aire && a_lo_alto,
            Lado::Derecha => p.x < m.right && x >= c.x - aire && a_lo_alto,
        }
    }

    pub fn mostrar(&mut self) {
        self.a_la_vista = true;
        self.publicar();
        unsafe {
            // Al frente de las demás ventanas fijas, como la barra de Seelen UI.
            let sin_mover = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
            let _ = SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, sin_mover);
        }
    }

    pub fn esconder(&mut self) {
        self.a_la_vista = false;
        self.en_borde = None;
        self.afuera = None;
    }

    /// ¿El mouse está en el borde, y falta poco para mostrarse?
    pub fn por_aparecer(&self) -> bool {
        self.en_borde.is_some()
    }

    /// ¿Se está viendo, aunque sea a medio camino?
    pub fn se_ve(&self) -> bool {
        self.a_la_vista || self.avance > 0.0
    }

    /// Avanza el movimiento. Devuelve si todavía falta.
    pub fn animar(&mut self, segundos: f32) -> bool {
        let meta = if self.a_la_vista { 1.0 } else { 0.0 };
        if self.avance == meta {
            return false;
        }
        let paso = segundos / MOVIMIENTO;
        self.avance = if self.a_la_vista { (self.avance + paso).min(1.0) } else { (self.avance - paso).max(0.0) };
        if self.avance == 0.0 {
            let _ = unsafe { ShowWindow(self.ventana, SW_HIDE) };
            self.lienzo = None;
        } else {
            self.publicar();
        }
        self.avance != meta
    }

    pub fn publicar(&self) {
        let Some(l) = &self.lienzo else { return };
        let suave = 1.0 - (1.0 - self.avance).powi(3);
        let lejos = ((1.0 - suave) * 14.0 * self.u()) as i32;
        let (dx, dy) = match self.lado {
            Lado::Arriba => (0, -lejos),
            Lado::Abajo => (0, lejos),
            Lado::Izquierda => (-lejos, 0),
            Lado::Derecha => (lejos, 0),
        };
        let _ = l.publicar(self.ventana, self.origen.x + dx, self.origen.y + dy, (suave * 255.0) as u8);
    }

    // ---- Espacio reservado (solo cuando no se esconde) ----

    /// Reserva su espacio, para que las ventanas maximizadas no queden debajo. Si ya hay otra
    /// barra ahí, Windows la acomoda a continuación. Devuelve si cambió de lugar.
    pub fn reservar(&mut self, grosor: i32, mensaje: u32) -> bool {
        let (m, lado) = (self.monitor, self.lado);
        if self.reserva.is_none() {
            let mut d = APPBARDATA { uCallbackMessage: mensaje, ..datos(self.ventana) };
            unsafe { SHAppBarMessage(ABM_NEW, &mut d) };
            if let Ok(mut r) = RESERVAS.lock() {
                r.push(self.ventana.0 as isize);
            }
        }
        // Deja el pedido con el grosor justo, desde el borde que haya quedado.
        let ajustar = |r: &mut RECT| match lado {
            Lado::Arriba => r.bottom = r.top + grosor,
            Lado::Abajo => r.top = r.bottom - grosor,
            Lado::Izquierda => r.right = r.left + grosor,
            Lado::Derecha => r.left = r.right - grosor,
        };
        let borde = match lado {
            Lado::Arriba => ABE_TOP,
            Lado::Abajo => ABE_BOTTOM,
            Lado::Izquierda => ABE_LEFT,
            Lado::Derecha => ABE_RIGHT,
        };
        let mut d = APPBARDATA { uEdge: borde, rc: m, ..datos(self.ventana) };
        ajustar(&mut d.rc);
        unsafe {
            SHAppBarMessage(ABM_QUERYPOS, &mut d);
            ajustar(&mut d.rc);
            if self.reserva == Some(d.rc) {
                return false;
            }
            SHAppBarMessage(ABM_SETPOS, &mut d);
        }
        ajustar(&mut d.rc);
        self.reserva = Some(d.rc);
        true
    }

    /// A qué distancia del borde de la pantalla quedó su espacio, si lo tiene.
    pub fn reservado(&self) -> Option<i32> {
        let (r, m) = (self.reserva?, self.monitor);
        Some(match self.lado {
            Lado::Arriba => r.top - m.top,
            Lado::Abajo => m.bottom - r.bottom,
            Lado::Izquierda => r.left - m.left,
            Lado::Derecha => m.right - r.right,
        })
    }

    pub fn soltar_reserva(&mut self) {
        if self.reserva.take().is_some() {
            unsafe { SHAppBarMessage(ABM_REMOVE, &mut datos(self.ventana)) };
            if let Ok(mut r) = RESERVAS.lock() {
                r.retain(|v| *v != self.ventana.0 as isize);
            }
        }
    }
}

/// Las ventanas que tienen un espacio reservado.
static RESERVAS: Mutex<Vec<isize>> = Mutex::new(Vec::new());

/// Si la app se cae, devuelve los espacios: Windows no se entera solo, y quedaría un hueco en la pantalla.
pub fn devolver_reservas() {
    for v in RESERVAS.try_lock().map(|r| r.clone()).unwrap_or_default() {
        unsafe { SHAppBarMessage(ABM_REMOVE, &mut datos(HWND(v as _))) };
    }
}

/// Adapta un tamaño a la pantalla: en una chica ocupa menos y en una grande algo más.
/// La referencia es una de 1080 puntos de alto, y el cambio es suave para que siga siendo legible.
pub fn segun_pantalla(m: &RECT, escala: f32, minimo: f32, maximo: f32) -> f32 {
    let (w, h) = ((m.right - m.left) as f32 / escala, (m.bottom - m.top) as f32 / escala);
    // En una pantalla vertical manda el ancho.
    (h.min(w * 0.625) / 1080.0).sqrt().clamp(minimo, maximo)
}

fn medidas(monitor: HMONITOR) -> Result<MONITORINFO> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(monitor, &mut info) }.ok().map(|_| info)
}

fn datos(ventana: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: ventana, ..Default::default() }
}
