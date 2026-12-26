// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Panel que compara la RAM de Seelen UI con la de esta barra.

use crate::idioma::{tr, tr_con};
use crate::lienzo::{Caja, Lienzo};
use crate::memoria::{self, Grupo, Medicion, legible, porcentaje_cpu};
use crate::tema::Tema;
use crate::texto::{Estilo, Textos};
use windows::Win32::Foundation::{HANDLE, HINSTANCE, HWND, POINT, RECT};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

const ANCHO: f32 = 360.0;
const SOMBRA: f32 = 22.0;
const RELLENO: f32 = 18.0;

pub struct Panel {
    pub ventana: HWND,
    escala: f32,
    /// Esquina derecha del panel en la pantalla, sin contar la sombra: la de arriba o la de abajo.
    esquina: (i32, i32),
    hacia_arriba: bool,
    lienzo: Lienzo,
    actual: Option<Medicion>,
    /// Lo que usaba Seelen UI la última vez que estuvo abierto.
    recuerdo: Option<Grupo>,
    /// Porcentaje de CPU de Seelen UI y de la barra. Requiere dos mediciones.
    cpu: Option<(f32, f32)>,
    boton: Caja,
    encima: bool,
    copiado: bool,
}

impl Panel {
    pub fn abrir(instancia: HINSTANCE, clase: PCWSTR, escala: f32, (esquina, hacia_arriba): ((i32, i32), bool), recuerdo: Option<Grupo>) -> Result<Self> {
        let ventana = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                clase,
                w!("Comparación de RAM"),
                WS_POPUP,
                esquina.0,
                esquina.1,
                1,
                1,
                None,
                None,
                Some(instancia),
                None,
            )?
        };
        Ok(Self {
            ventana,
            escala,
            esquina,
            hacia_arriba,
            lienzo: Lienzo::nuevo(1, 1)?,
            actual: None,
            recuerdo,
            cpu: None,
            boton: Caja::default(),
            encima: false,
            copiado: false,
        })
    }

    pub fn medir(&mut self) {
        let nueva = memoria::medir();
        if let (Some(antes), Some(ahora)) = (self.actual, nueva) {
            let de = |a: Grupo, b: Grupo| porcentaje_cpu((a, antes.instante), (b, ahora.instante));
            let seelen = antes.seelen.zip(ahora.seelen).map_or(0.0, |(a, b)| de(a, b));
            self.cpu = Some((seelen, de(antes.barra, ahora.barra)));
        }
        self.actual = nueva;
    }

    /// Mueve el mouse por el panel. Devuelve si hay que volver a dibujar.
    pub fn pasar_por(&mut self, x: f32, y: f32) -> bool {
        let encima = self.boton.contiene(x, y);
        let cambio = encima != self.encima;
        self.encima = encima;
        cambio
    }

    pub fn clic(&mut self, x: f32, y: f32) {
        if self.boton.contiene(x, y) {
            self.copiado = copiar(self.ventana, &self.resumen()).is_ok();
        }
    }

    /// Texto para pegar en otra parte.
    fn resumen(&self) -> String {
        let Some(m) = self.actual else { return tr("No se pudo medir la memoria.").into() };
        let linea = |nombre: &str, g: Grupo, cpu: Option<f32>| {
            let cpu = cpu.map_or(String::new(), |c| format!(", CPU {}", cpu_legible(c)));
            let (privada, reservada) = (legible(g.privada), legible(g.reservada));
            tr_con(
                "{nombre}: {privada} en {procesos}{cpu} (reservada: {reservada})",
                &[("nombre", &nombre), ("privada", &privada), ("procesos", &procesos(g)), ("cpu", &cpu), ("reservada", &reservada)],
            )
        };
        let seelen = match m.seelen {
            Some(g) => linea("Seelen UI", g, self.cpu.map(|c| c.0)),
            None => match self.recuerdo {
                Some(g) => tr_con("{medida}, la última vez que estuvo abierto", &[("medida", &linea("Seelen UI", g, None))]),
                None => tr("Seelen UI: no está abierto").into(),
            },
        };
        format!("{}\r\n{seelen}\r\n{}", tr("RAM en uso (memoria privada)"), linea("RUSTLEEN", m.barra, self.cpu.map(|c| c.1)))
    }

    pub fn pintar(&mut self, tema: &Tema, t: &Textos) {
        let s = self.escala;
        let abierto = self.actual.is_none_or(|m| m.seelen.is_some());
        let nota = match self.recuerdo {
            _ if abierto => tr("Seelen UI hace más cosas que esta app. Para comparar parejo, deja activos en él solo la barra y el dock."),
            Some(_) => tr("Seelen UI está cerrado: su cifra es de la última vez que estuvo abierto."),
            None => tr("Abre Seelen UI y la comparación aparecerá aquí."),
        };
        let letra_nota = Estilo::normal(12.0 * s);
        let interior = (ANCHO - 2.0 * RELLENO) * s;
        let alto_nota = t.alto_parrafo(nota, letra_nota, interior);

        let margen = (SOMBRA * s).round();
        let alto = 238.0 * s + alto_nota;
        let c = Caja::nueva(margen, margen, (ANCHO * s).round(), alto.round());
        let (total_w, total_h) = ((c.w + 2.0 * margen) as i32, (c.h + 2.0 * margen) as i32);
        if self.lienzo.ancho != total_w || self.lienzo.alto != total_h {
            match Lienzo::nuevo(total_w, total_h) {
                Ok(l) => self.lienzo = l,
                Err(_) => return,
            }
        }
        let l = &mut self.lienzo;
        l.llenar(0);
        l.sombra(Caja { y: c.y + 4.0 * s, ..c }, 14.0 * s, SOMBRA * s, tema.sombra);
        l.caja(c, 14.0 * s, crate::lienzo::Color { a: 255, ..tema.fondo });
        l.borde(c, 14.0 * s, s.max(1.0), tema.contorno);

        let x = c.x + RELLENO * s;
        let mut y = c.y + 27.0 * s;
        t.linea(l, tr("RAM en uso"), Estilo::fuerte(15.0 * s), tema.texto, x, t.base(y, Estilo::fuerte(15.0 * s)), interior);
        y += 34.0 * s;

        let seelen = self.actual.and_then(|m| m.seelen).or(self.recuerdo);
        let barra = self.actual.map(|m| m.barra);
        let maximo = seelen.map_or(0, |g| g.privada).max(barra.map_or(0, |g| g.privada)).max(1);
        let filas = [("Seelen UI", seelen, tema.suave, self.cpu.map(|c| c.0).filter(|_| abierto)), ("RUSTLEEN", barra, tema.acento, self.cpu.map(|c| c.1))];
        for (nombre, grupo, color, cpu) in filas {
            let normal = Estilo::normal(13.5 * s);
            let fuerte = Estilo::fuerte(13.5 * s);
            let chica = Estilo::normal(12.0 * s);
            let a_la_derecha = |l: &mut Lienzo, texto: &str, e: Estilo, color, y: f32| {
                let w = t.ancho(texto, e);
                t.linea(l, texto, e, color, x + interior - w, t.base(y, e), w + 1.0);
            };
            t.linea(l, nombre, normal, tema.texto, x, t.base(y, normal), interior);
            match grupo {
                Some(g) => a_la_derecha(l, &legible(g.privada), fuerte, tema.texto, y),
                None => a_la_derecha(l, tr("No está abierto"), normal, tema.suave, y),
            }
            let carril = Caja::nueva(x, y + 15.0 * s, interior, 8.0 * s);
            l.caja(carril, 4.0 * s, tema.carril);
            if let Some(g) = grupo {
                let w = (interior * (g.privada as f64 / maximo as f64) as f32).max(8.0 * s);
                l.caja(Caja { w, ..carril }, 4.0 * s, color);
                t.linea(l, &procesos(g), chica, tema.suave, x, t.base(y + 38.0 * s, chica), interior);
                if let Some(c) = cpu {
                    a_la_derecha(l, &format!("CPU {}", cpu_legible(c)), chica, tema.suave, y + 38.0 * s);
                }
            }
            y += 66.0 * s;
        }

        y -= 5.0 * s;
        t.parrafo(l, nota, letra_nota, tema.suave, x, y, interior);

        let texto = if self.copiado { tr("Copiado") } else { tr("Copiar resultado") };
        let letra = Estilo::fuerte(12.5 * s);
        let w = t.ancho(texto, letra);
        self.boton = Caja::nueva(x + interior - w - 10.0 * s, c.y + c.h - 40.0 * s, w + 20.0 * s, 28.0 * s);
        if self.encima {
            l.caja(self.boton, 7.0 * s, tema.realce);
        }
        let apoyo = t.base(self.boton.y + self.boton.h / 2.0, letra);
        t.linea(l, texto, letra, tema.acento, self.boton.x + 10.0 * s, apoyo, w + 1.0);

        // Con la barra abajo, el panel se abre hacia arriba.
        let (x, y, m) = (self.esquina.0, self.esquina.1, margen as i32);
        let y = if self.hacia_arriba { y - total_h + m } else { y - m };
        let _ = l.publicar(self.ventana, x - total_w + m, y, 255);
    }

    /// ¿Se está usando? Está al frente, o el mouse está encima.
    pub fn en_uso(&self, p: POINT) -> bool {
        let mut r = RECT::default();
        let dentro = unsafe { GetWindowRect(self.ventana, &mut r) }.is_ok() && p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom;
        dentro || unsafe { GetForegroundWindow() } == self.ventana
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

fn cpu_legible(c: f32) -> String {
    crate::idioma::cifra(format!("{c:.1}%"))
}

fn procesos(g: Grupo) -> String {
    let base = if g.procesos == 1 { tr("1 proceso").to_string() } else { tr_con("{n} procesos", &[("n", &g.procesos)]) };
    if g.webview > 0 { tr_con("{procesos}, {n} de WebView2", &[("procesos", &base), ("n", &g.webview)]) } else { base }
}

fn copiar(ventana: HWND, texto: &str) -> Result<()> {
    let letras: Vec<u16> = texto.encode_utf16().chain([0]).collect();
    unsafe {
        OpenClipboard(Some(ventana))?;
        let resultado = (|| {
            EmptyClipboard()?;
            let bloque = GlobalAlloc(GMEM_MOVEABLE, letras.len() * 2)?;
            let destino = GlobalLock(bloque).cast::<u16>();
            std::ptr::copy_nonoverlapping(letras.as_ptr(), destino, letras.len());
            let _ = GlobalUnlock(bloque);
            // Desde aquí la memoria es de Windows, que la libera cuando corresponde.
            SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(bloque.0)))?;
            Ok(())
        })();
        let _ = CloseClipboard();
        resultado
    }
}
