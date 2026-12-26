// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Un hilo aparte que averigua qué hay abierto: las apps del dock con sus íconos, la ventana que está al
//! frente y Seelen UI.
//!
//! Para saberlo hay que leer archivos y preguntarles cosas a los demás programas, y uno ocupado puede demorar en
//! responder. Así la barra y el dock no se detienen a esperar a nadie: muestran lo último que se supo, y se ponen
//! al día cuando llega la respuesta.
//!
//! El hilo existe solo mientras se le encarguen cosas.

use crate::ajustes::{self, Muestra};
use crate::apps::{self, App, Conocidas};
use crate::lienzo::Imagen;
use crate::memoria::{self, Grupo};
use crate::ventana_activa::{self, VentanaActiva};
use crate::{WM_AVERIGUADO, enviar, iconos};
use std::sync::{Condvar, Mutex};
use std::time::Duration;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::SHSTOCKICONID;

/// Si no se le encarga nada en este tiempo, el hilo termina. Con el dock a la vista se le encarga más seguido.
const SIN_USO: Duration = Duration::from_millis(1500);

/// Las apps del dock, tal como están.
pub struct Lista {
    pub apps: Vec<App>,
    /// En qué lados hacen falta sus íconos: el de siempre, y el que alcanzan al crecer o 0. Uno por cada dock que sea
    /// distinto de los demás.
    pub lados: Vec<(i32, i32)>,
    /// Los sellos de los que no hace falta leer.
    pub listos: Vec<String>,
    /// Los de Windows que faltan, con el nombre que les da el dock.
    pub de_windows: Vec<(String, SHSTOCKICONID)>,
}

/// Lo que averiguó de ellas.
pub struct Repaso {
    /// Cómo estaban al pedirlo. Si después cambiaron, lo averiguado ya no calza.
    pub antes: Vec<App>,
    pub apps: Vec<App>,
    /// Los íconos que faltaban.
    pub iconos: Vec<Icono>,
}

/// Un ícono listo para mostrarse.
pub struct Icono {
    /// Distingue a su imagen de las demás.
    pub sello: String,
    pub lados: (i32, i32),
    /// `None` si no tiene imagen.
    pub justo: Option<Imagen>,
    /// Lo mismo, y también si no va a crecer.
    pub grande: Option<Imagen>,
}

pub struct DeSeelen {
    /// Lo que usa Seelen UI, si está abierto, y cómo muestra su barra y su dock.
    pub usa: Option<Grupo>,
    pub muestra: [Muestra; 2],
    /// Lo que usa esta app, con el motor del fondo incluido.
    pub propio: Option<Grupo>,
}

#[derive(Default)]
struct Encargo {
    apps: Option<Lista>,
    ventana: Option<(Vec<i32>, VentanaActiva)>,
    seelen: bool,
}

/// Lo que ya se averiguó, y todavía nadie recoge.
#[derive(Default)]
pub struct Respuesta {
    pub apps: Option<Repaso>,
    /// Por dentro es `None` si hay que dejar la que estaba.
    pub ventana: Option<Option<VentanaActiva>>,
    pub seelen: Option<DeSeelen>,
}

struct Buzon {
    /// Si el hilo existe.
    andando: bool,
    encargo: Encargo,
    respuesta: Respuesta,
    /// Lo que va aprendiendo de las ventanas. Se guarda aquí para cuando el hilo vuelva.
    conocidas: Option<Conocidas>,
}

static BUZON: Mutex<Buzon> = Mutex::new(Buzon {
    andando: false,
    encargo: Encargo { apps: None, ventana: None, seelen: false },
    respuesta: Respuesta { apps: None, ventana: None, seelen: None },
    conocidas: None,
});
static HAY_ENCARGO: Condvar = Condvar::new();

pub fn mirar_apps(l: Lista) {
    encargar(|e| e.apps = Some(l));
}

/// La ventana que está al frente. `lados` son los tamaños en que hace falta su ícono.
pub fn mirar_ventana(lados: Vec<i32>, anterior: VentanaActiva) {
    encargar(|e| e.ventana = Some((lados, anterior)));
}

pub fn mirar_seelen() {
    encargar(|e| e.seelen = true);
}

fn encargar(que: impl FnOnce(&mut Encargo)) {
    let Ok(mut b) = BUZON.lock() else { return };
    que(&mut b.encargo);
    if std::mem::replace(&mut b.andando, true) {
        HAY_ENCARGO.notify_one();
    } else {
        std::thread::spawn(trabajar);
    }
}

/// Lo averiguado hasta ahora. Se avisa con `WM_AVERIGUADO` cuando hay algo.
pub fn recoger() -> Respuesta {
    BUZON.lock().map(|mut b| std::mem::take(&mut b.respuesta)).unwrap_or_default()
}

fn trabajar() {
    let mut conocidas = BUZON.lock().ok().and_then(|mut b| b.conocidas.take()).unwrap_or_default();
    while let Some(e) = proximo() {
        // Solo mientras trabaja: si se quedara esperando así, se trabarían los programas que les mandan un aviso a
        // todos los demás.
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        cumplir(e, &mut conocidas);
        unsafe { CoUninitialize() };
    }
    if let Ok(mut b) = BUZON.lock() {
        b.conocidas = Some(conocidas);
    }
}

/// Espera un encargo. `None` es que ya nadie le encarga nada.
fn proximo() -> Option<Encargo> {
    let b = BUZON.lock().ok()?;
    let nada = |b: &mut Buzon| b.encargo.apps.is_none() && b.encargo.ventana.is_none() && !b.encargo.seelen;
    let (mut b, espera) = HAY_ENCARGO.wait_timeout_while(b, SIN_USO, nada).ok()?;
    if espera.timed_out() {
        b.andando = false;
        return None;
    }
    Some(std::mem::take(&mut b.encargo))
}

/// Hace lo que le encargaron. Cada respuesta se entrega apenas está.
fn cumplir(e: Encargo, conocidas: &mut Conocidas) {
    if let Some((lados, anterior)) = e.ventana {
        let nueva = ventana_activa::leer(&lados, &anterior);
        responder(|r| r.ventana = Some(nueva));
    }
    if e.seelen {
        let como = de_seelen();
        responder(|r| r.seelen = Some(como));
    }
    if let Some(l) = e.apps {
        let repaso = repasar(l, conocidas);
        responder(|r| r.apps = Some(repaso));
    }
}

fn responder(que: impl FnOnce(&mut Respuesta)) {
    if let Ok(mut b) = BUZON.lock() {
        que(&mut b.respuesta);
    }
    enviar(WM_AVERIGUADO, 0);
}

fn repasar(l: Lista, conocidas: &mut Conocidas) -> Repaso {
    let mut apps = l.apps.clone();
    apps::repasar(&mut apps, conocidas);
    let mut iconos = Vec::new();
    // Cada imagen se achica apenas se lee: grandes pesan harto, y así nunca hay más de una.
    let mut agregar = |sello: String, i: Option<Imagen>| {
        iconos.extend(l.lados.iter().map(|&lados| {
            let vestir = |n: i32| i.as_ref().filter(|_| n > 0).map(|i| iconos::vestir(i, n, lados.0));
            Icono { sello: sello.clone(), lados, justo: vestir(lados.0), grande: vestir(lados.1) }
        }));
    };
    if !l.lados.is_empty() {
        l.de_windows.into_iter().for_each(|(sello, cual)| agregar(sello, iconos::de_sistema(cual)));
        for a in &apps {
            let sello = a.sello();
            if !l.listos.contains(&sello) {
                agregar(sello, a.imagen());
            }
        }
    }
    Repaso { antes: l.apps, apps, iconos }
}

/// Mira si Seelen UI está abierto. También sirve para saber cuánto ocupa esta app con su motor del fondo.
pub fn de_seelen() -> DeSeelen {
    let m = memoria::medir();
    let usa = m.as_ref().and_then(|m| m.seelen);
    DeSeelen { usa, muestra: if usa.is_some() { ajustes::seelen_muestra() } else { Default::default() }, propio: m.map(|m| m.barra) }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::time::Instant;

    #[test]
    fn responde_a_todo_y_despues_se_va() {
        let lista = || Lista { apps: Vec::new(), lados: Vec::new(), listos: Vec::new(), de_windows: Vec::new() };
        for _ in 0..2 {
            mirar_apps(lista());
            mirar_ventana(vec![16], VentanaActiva::default());
            mirar_seelen();
            let (desde, mut junto) = (Instant::now(), [false; 3]);
            while junto != [true; 3] {
                assert!(desde.elapsed() < Duration::from_secs(10), "falta algo: {junto:?}");
                std::thread::sleep(Duration::from_millis(5));
                let r = recoger();
                junto = [junto[0] | r.apps.is_some(), junto[1] | r.ventana.is_some(), junto[2] | r.seelen.is_some()];
            }
            // Sin nada que hacer, el hilo termina. A la segunda vuelta tiene que volver a aparecer.
            while BUZON.lock().unwrap().andando {
                assert!(desde.elapsed() < Duration::from_secs(20), "no termina");
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}
