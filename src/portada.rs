// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! La portada de lo que suena, como la muestran el dock y los widgets.

use crate::lienzo::{Caja, Color, Imagen, Lienzo};
use crate::musica::{self, Caratula, Musica};
use crate::tema::Tema;
use crate::trazos::{self, Icono};
use crate::vistas::{self, Que};
use std::sync::{Arc, Mutex};

/// Qué parte de la portada ocupa el ícono del reproductor.
const PARTE: f32 = 0.27;

/// Dibuja la portada llenando la caja, o completa con `entera`. Con `con_icono`, en una esquina va el
/// ícono del reproductor. Si la canción no tiene portada, ese ícono va al centro.
pub fn dibujar(l: &mut Lienzo, c: Caja, m: Option<&Musica>, radio: f32, con_icono: bool, entera: bool, tema: &Tema) {
    let c = Caja::nueva(c.x.round(), c.y.round(), c.w.round().max(1.0), c.h.round().max(1.0));
    let icono = |lado: f32| icono_de(m?, lado as i32);
    let Some(caratula) = m.and_then(|m| m.caratula.as_ref()) else {
        l.caja(c, radio, tema.carril);
        let lado = (c.w.min(c.h) * 0.5).round();
        let centro = Caja::nueva((c.x + (c.w - lado) / 2.0).round(), (c.y + (c.h - lado) / 2.0).round(), lado, lado);
        match icono(lado) {
            Some(i) => l.imagen(centro.x as i32, centro.y as i32, &i),
            None => trazos::dibujar(l, Icono::Musica, centro, tema.suave, tema),
        }
        return;
    };
    let (w, h) = (caratula.imagen.ancho as f32, caratula.imagen.alto as f32);
    let sitio = if entera {
        let razon = (c.w / w).min(c.h / h);
        let (w, h) = ((w * razon).round().max(1.0), (h * razon).round().max(1.0));
        Caja::nueva((c.x + (c.w - w) / 2.0).round(), (c.y + (c.h - h) / 2.0).round(), w, h)
    } else {
        c
    };
    l.imagen_redonda(sitio.x as i32, sitio.y as i32, &musica::en_medida(caratula, sitio.w as i32, sitio.h as i32), radio);
    if con_icono {
        let menor = sitio.w.min(sitio.h);
        let (lado, orilla) = ((menor * PARTE).round().min(72.0), (menor * 0.055).round());
        if let Some(i) = icono(lado) {
            let (x, y) = (sitio.x + sitio.w - lado - orilla, sitio.y + sitio.h - lado - orilla);
            l.imagen(x as i32, y as i32, &i);
        }
    }
}

/// El ícono del reproductor, si ya está leído. Si no, avisará cuando llegue.
fn icono_de(m: &Musica, lado: i32) -> Option<Arc<Imagen>> {
    if m.app.is_empty() || lado < 8 { None } else { vistas::pedir(Que::App(m.app.clone()), lado, lado).flatten() }
}

/// Un fondo hecho con la misma portada, tan borrosa que quedan solo sus colores, y el tema para
/// escribir encima.
#[derive(Clone)]
pub struct Fondo {
    pub huella: u64,
    pub colores: Imagen,
    pub tema: Tema,
}

/// Se recuerda el último: sacarle los colores toma su tiempo, y un widget que baila con la música lo
/// pide 30 veces por segundo.
pub fn fondo(c: &Caratula, tema: &Tema) -> Arc<Fondo> {
    static ULTIMO: Mutex<Option<(Tema, Arc<Fondo>)>> = Mutex::new(None);
    let Ok(mut u) = ULTIMO.lock() else { return Arc::new(armar_fondo(c, tema)) };
    if let Some((_, f)) = u.as_ref().filter(|(t, f)| t == tema && f.huella == c.huella) {
        return f.clone();
    }
    let nuevo = Arc::new(armar_fondo(c, tema));
    *u = Some((*tema, nuevo.clone()));
    nuevo
}

fn armar_fondo(c: &Caratula, tema: &Tema) -> Fondo {
    let colores = c.imagen.cubrir(4, 3);
    // Se lleva un poco hacia el blanco o el negro, para que el texto se lea sin perder el color.
    let clara = colores.promedio().claridad() > 0.6;
    let hacia = if clara { Color::nuevo(255, 255, 255, 255) } else { Color::nuevo(12, 12, 16, 255) };
    let colores = colores.hacia(hacia, 0.36);
    let tema = tema.con_fondo(colores.promedio());
    Fondo { huella: c.huella, colores, tema }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::ajustes::Ajustes;
    use crate::tema;

    #[test]
    fn aguanta_portadas_de_cualquier_medida() {
        let base = tema::armar(&Ajustes::default(), None);
        for (n, (ancho, alto)) in [1, 2, 3, 40].into_iter().flat_map(|a| [1, 2, 5, 90].map(|b| (a, b))).enumerate() {
            for color in [0, 0xFF00_0000, 0x4040_4040, 0xFFFF_FFFF] {
                let c =
                    Caratula { imagen: Arc::new(Imagen { ancho, alto, px: vec![color; (ancho * alto) as usize] }), huella: (n as u64) << 32 | color as u64 };
                assert_eq!(fondo(&c, &base).colores.px.len(), 12);
                assert_eq!(musica::en_medida(&c, 33, 21).px.len(), 33 * 21);
                assert_eq!(musica::en_medida(&c, 0, -4).px.len(), 1);
                crate::fondos::color_vivo(&c.imagen);
            }
        }
    }

    #[test]
    fn el_texto_se_lee_sobre_cualquier_portada() {
        let base = tema::armar(&Ajustes::default(), None);
        for color in [0xFFFF_FFFF, 0xFF00_0000, 0xFFFF_E000, 0xFF12_2B7A, 0xFF80_8080, 0xFFE0_2020, 0xFF20_C060] {
            let c = Caratula { imagen: Arc::new(Imagen { ancho: 30, alto: 30, px: vec![color; 900] }), huella: color as u64 };
            let f = fondo(&c, &base);
            let (letra, atras) = (f.tema.texto.claridad(), f.colores.promedio().claridad());
            assert!((letra - atras).abs() > 0.42, "{color:x}: {letra} sobre {atras}");
        }
    }
}
