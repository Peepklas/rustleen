// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lienzo: una imagen en memoria donde se dibuja con la CPU.
//!
//! No usa la tarjeta de video a propósito: así el programa no carga los controladores
//! de la GPU, que por sí solos ocupan decenas de MB. Cada figura se calcula con su
//! "distancia al borde", y de ahí sale el suavizado.

use std::f32::consts::{PI, TAU};
use std::ffi::c_void;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, HBITMAP, HDC, HGDIOBJ, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::Result;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn nuevo(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Mezcla este color con otro. `t` va de 0 (este) a 1 (el otro).
    pub fn hacia(self, otro: Color, t: f32) -> Self {
        let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
        Self { r: m(self.r, otro.r), g: m(self.g, otro.g), b: m(self.b, otro.b), a: self.a }
    }

    /// Lee un color escrito como "#RRGGBB".
    pub fn de_texto(texto: &str) -> Option<Self> {
        let cifras = texto.trim().trim_start_matches('#');
        let n = u32::from_str_radix(cifras, 16).ok().filter(|_| cifras.len() == 6)?;
        Some(Self::nuevo((n >> 16) as u8, (n >> 8) as u8, n as u8, 255))
    }

    pub fn a_texto(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// El mismo color con otra opacidad, de 0 a 1.
    pub fn al(self, opacidad: f32) -> Self {
        Self { a: (opacidad.clamp(0.0, 1.0) * 255.0).round() as u8, ..self }
    }

    /// Un color según su tono, su viveza y su brillo, los tres de 0 a 1.
    pub fn de_tono(tono: f32, viveza: f32, brillo: f32) -> Self {
        let canal = |n: f32| {
            let k = (n + tono * 6.0).rem_euclid(6.0);
            ((brillo - brillo * viveza * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
        };
        Self::nuevo(canal(5.0), canal(3.0), canal(1.0), 255)
    }

    /// Lo contrario: su tono, su viveza y su brillo.
    pub fn a_tono(self) -> (f32, f32, f32) {
        let (r, g, b) = (self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0);
        let (mayor, menor) = (r.max(g).max(b), r.min(g).min(b));
        let vida = mayor - menor;
        let tono = if vida == 0.0 {
            0.0
        } else if mayor == r {
            (g - b) / vida
        } else if mayor == g {
            2.0 + (b - r) / vida
        } else {
            4.0 + (r - g) / vida
        };
        ((tono / 6.0).rem_euclid(1.0), if mayor > 0.0 { vida / mayor } else { 0.0 }, mayor)
    }

    /// ¿Es un color, y no un gris?
    pub fn es_vivo(self) -> bool {
        let (mayor, menor) = (self.r.max(self.g).max(self.b), self.r.min(self.g).min(self.b));
        mayor - menor > 45
    }

    /// Qué tan claro se percibe, de 0 (negro) a 1 (blanco).
    pub fn claridad(self) -> f32 {
        (0.299 * self.r as f32 + 0.587 * self.g as f32 + 0.114 * self.b as f32) / 255.0
    }
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Caja {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Caja {
    pub const fn nueva(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contiene(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    pub fn hacia_adentro(&self, m: f32) -> Self {
        Self { x: self.x + m, y: self.y + m, w: self.w - 2.0 * m, h: self.h - 2.0 * m }
    }
}

/// Una imagen lista para dibujar: un ícono, una carátula, la vista previa de un fondo.
/// Los colores van multiplicados por su opacidad.
#[derive(Clone, PartialEq, Debug)]
pub struct Imagen {
    pub ancho: i32,
    pub alto: i32,
    pub px: Vec<u32>,
}

impl Imagen {
    /// La misma imagen como cuadrado de otro tamaño.
    pub fn a_lado(&self, lado: i32) -> Self {
        self.a_medida(lado, lado)
    }

    /// Recorta lo que sobra a los lados para llenar la medida pedida sin deformarse.
    pub fn cubrir(&self, ancho: i32, alto: i32) -> Self {
        let razon = (self.ancho as f32 / ancho as f32).min(self.alto as f32 / alto as f32);
        let (w, h) = (((ancho as f32 * razon) as i32).clamp(1, self.ancho), ((alto as f32 * razon) as i32).clamp(1, self.alto));
        self.recortar((self.ancho - w) / 2, (self.alto - h) / 2, w, h).a_medida(ancho, alto)
    }

    /// La más grande que cabe entera en esa medida.
    pub fn dentro_de(&self, ancho: i32, alto: i32) -> Self {
        let razon = (ancho as f32 / self.ancho as f32).min(alto as f32 / self.alto as f32);
        let medida = |n: i32| ((n as f32 * razon).round() as i32).max(1);
        self.a_medida(medida(self.ancho), medida(self.alto))
    }

    pub fn recortar(&self, x: i32, y: i32, ancho: i32, alto: i32) -> Self {
        if (x, y, ancho, alto) == (0, 0, self.ancho, self.alto) {
            return self.clone();
        }
        let filas = self.px.chunks(self.ancho as usize).skip(y as usize).take(alto as usize);
        let px = filas.flat_map(|f| &f[x as usize..(x + ancho) as usize]).copied().collect();
        Self { ancho, alto, px }
    }

    /// Dónde está lo que se ve: x, y, ancho y alto. Lo de afuera es transparente.
    pub fn contenido(&self) -> (i32, i32, i32, i32) {
        let visible = |p: &u32| p >> 24 > 12;
        let filas = || self.px.chunks(self.ancho as usize);
        let Some(arriba) = filas().position(|f| f.iter().any(visible)) else { return (0, 0, self.ancho, self.alto) };
        let abajo = filas().rposition(|f| f.iter().any(visible)).unwrap_or(arriba);
        let desde = filas().filter_map(|f| f.iter().position(visible)).min().unwrap_or(0);
        let hasta = filas().filter_map(|f| f.iter().rposition(visible)).max().unwrap_or(desde);
        (desde as i32, arriba as i32, (hasta - desde + 1) as i32, (abajo - arriba + 1) as i32)
    }

    /// El color promedio de lo que se ve.
    pub fn promedio(&self) -> Color {
        let (mut suma, mut peso) = ([0u64; 3], 0u64);
        for p in &self.px {
            peso += (p >> 24) as u64;
            for (i, s) in suma.iter_mut().enumerate() {
                *s += (p >> (16 - 8 * i) & 255) as u64;
            }
        }
        // Los colores ya vienen multiplicados por su opacidad.
        let canal = |i: usize| (suma[i] * 255).checked_div(peso).unwrap_or(0).min(255) as u8;
        Color::nuevo(canal(0), canal(1), canal(2), 255)
    }

    /// Mezcla todos sus puntos con un color, de 0 (igual) a 1 (solo el color).
    pub fn hacia(mut self, c: Color, cuanto: f32) -> Self {
        for p in &mut self.px {
            let a = *p >> 24;
            let canal = |i: u32, otro: u8| {
                let (v, otro) = ((*p >> i & 255) as f32, otro as f32 * a as f32 / 255.0);
                ((v + (otro - v) * cuanto + 0.5) as u32).min(a) << i
            };
            *p = a << 24 | canal(16, c.r) | canal(8, c.g) | canal(0, c.b);
        }
        self
    }

    /// La misma imagen con menos opacidad, de 0 a 1.
    pub fn al(mut self, opacidad: f32) -> Self {
        let t = (opacidad.clamp(0.0, 1.0) * 256.0) as u32;
        for p in &mut self.px {
            let (rojo_azul, alfa_verde) = ((*p & 0x00FF_00FF) * t, (*p >> 8 & 0x00FF_00FF) * t);
            *p = (rojo_azul >> 8 & 0x00FF_00FF) | (alfa_verde & 0xFF00_FF00);
        }
        self
    }

    /// Cambia de tamaño promediando los puntos vecinos, para que no se vea dentada.
    /// Primero a lo ancho y después a lo alto, que da lo mismo y cuesta mucho menos.
    fn a_medida(&self, ancho: i32, alto: i32) -> Self {
        if (ancho, alto) == (self.ancho, self.alto) {
            return self.clone();
        }
        /// Un punto con sus cuatro canales por separado.
        type Punto = [f32; 4];
        let sumar = |s: &mut Punto, p: &Punto, parte: f32| (0..4).for_each(|c| s[c] += p[c] * parte);

        let columnas = pesos(self.ancho, ancho);
        let mut fila = vec![Punto::default(); self.ancho as usize];
        let mut angosta: Vec<Punto> = Vec::with_capacity((ancho * self.alto) as usize);
        for puntos in self.px.chunks_exact(self.ancho as usize) {
            fila.iter_mut().zip(puntos).for_each(|(f, p)| *f = p.to_le_bytes().map(f32::from));
            angosta.extend(columnas.iter().map(|c| {
                let mut suma = Punto::default();
                fila[c.desde..].iter().zip(&c.partes).for_each(|(p, parte)| sumar(&mut suma, p, *parte));
                suma
            }));
        }

        let mut px = Vec::with_capacity((ancho * alto) as usize);
        for f in pesos(self.alto, alto) {
            fila.clear();
            fila.resize(ancho as usize, Punto::default());
            for (puntos, parte) in angosta.chunks_exact(ancho as usize).skip(f.desde).zip(&f.partes) {
                fila.iter_mut().zip(puntos).for_each(|(s, p)| sumar(s, p, *parte));
            }
            px.extend(fila.iter().map(|p| {
                // Ningún color puede quedar por encima de su propia opacidad.
                let alfa = (p[3] + 0.5).clamp(0.0, 255.0) as u32;
                (0..3).fold(alfa << 24, |n, c| n | ((p[c] + 0.5) as u32).min(alfa) << (c * 8))
            }));
        }
        Self { ancho, alto, px }
    }
}

/// Qué puntos originales seguidos forman uno nuevo, y cuánto pesa cada uno.
struct Peso {
    desde: usize,
    partes: Vec<f32>,
}

/// Los pesos de cada punto nuevo.
///
/// Siguen la curva de Catmull y Rom, que deja los bordes más nítidos que un promedio simple.
fn pesos(antes: i32, ahora: i32) -> Vec<Peso> {
    let razon = antes as f32 / ahora as f32;
    let paso = razon.max(1.0);
    let curva = |lejos: f32| {
        let t = lejos.abs();
        if t < 1.0 {
            (1.5 * t - 2.5) * t * t + 1.0
        } else if t < 2.0 {
            ((2.5 - 0.5 * t) * t - 4.0) * t + 2.0
        } else {
            0.0
        }
    };
    (0..ahora)
        .map(|i| {
            let centro = (i as f32 + 0.5) * razon - 0.5;
            let (desde, hasta) = ((centro - 2.0 * paso).ceil() as i32, (centro + 2.0 * paso).floor() as i32);
            // Lo que cae fuera de la imagen le toca al punto de la orilla.
            let dentro = |j: i32| j.clamp(0, antes - 1);
            let primero = dentro(desde);
            let mut partes = vec![0.0; (dentro(hasta) - primero + 1) as usize];
            (desde..=hasta).for_each(|j| partes[(dentro(j) - primero) as usize] += curva((j as f32 - centro) / paso));
            let total: f32 = partes.iter().sum();
            partes.iter_mut().for_each(|p| *p /= total);
            Peso { desde: primero as usize, partes }
        })
        .collect()
}

pub struct Lienzo {
    dc: HDC,
    bmp: HBITMAP,
    previo: HGDIOBJ,
    px: *mut u32,
    pub ancho: i32,
    pub alto: i32,
    /// Fuera de aquí no se dibuja nada: x0, y0, x1, y1.
    zona: (i32, i32, i32, i32),
}

impl Lienzo {
    pub fn nuevo(ancho: i32, alto: i32) -> Result<Self> {
        const TOPE: i32 = 1 << 14; // más que cualquier pantalla
        let (ancho, alto) = (ancho.clamp(1, TOPE), alto.clamp(1, TOPE));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: ancho,
                biHeight: -alto, // negativo: la primera fila es la de arriba
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let dc = CreateCompatibleDC(None);
            let mut datos: *mut c_void = std::ptr::null_mut();
            let bmp = match CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut datos, None, 0) {
                Ok(b) => b,
                Err(e) => {
                    let _ = DeleteDC(dc);
                    return Err(e);
                }
            };
            let previo = SelectObject(dc, bmp.into());
            Ok(Self { dc, bmp, previo, px: datos.cast(), ancho, alto, zona: (0, 0, ancho, alto) })
        }
    }

    pub fn dc(&self) -> HDC {
        self.dc
    }

    pub fn pixeles(&mut self) -> &mut [u32] {
        // El mapa de bits vive tanto como el lienzo y mide exactamente ancho × alto.
        unsafe { std::slice::from_raw_parts_mut(self.px, (self.ancho * self.alto) as usize) }
    }

    /// Limita el dibujo a una caja, o lo deja libre con `None`.
    pub fn limitar(&mut self, c: Option<Caja>) {
        self.zona = c.map_or((0, 0, self.ancho, self.alto), |c| {
            let (x0, y0) = ((c.x.round() as i32).clamp(0, self.ancho), (c.y.round() as i32).clamp(0, self.alto));
            (x0, y0, ((c.x + c.w).round() as i32).clamp(x0, self.ancho), ((c.y + c.h).round() as i32).clamp(y0, self.alto))
        });
    }

    /// Los puntos enteros que toca una caja, sin salirse del límite.
    fn puntos_de(&self, c: Caja, orilla: i32) -> (i32, i32, i32, i32) {
        let (zx0, zy0, zx1, zy1) = self.zona;
        let desde = |v: f32, tope: i32| (v.floor() as i32).saturating_sub(orilla).max(tope);
        let hasta = |v: f32, tope: i32| (v.ceil() as i32).saturating_add(orilla).min(tope);
        (desde(c.x, zx0), desde(c.y, zy0), hasta(c.x + c.w, zx1), hasta(c.y + c.h, zy1))
    }

    pub fn llenar(&mut self, valor: u32) {
        self.pixeles().fill(valor);
    }

    /// Muestra el lienzo en la ventana, respetando la transparencia de cada punto.
    /// `opacidad` la baja completa, para que aparezca y se vaya de a poco.
    pub fn publicar(&self, ventana: HWND, x: i32, y: i32, opacidad: u8) -> Result<()> {
        let mezcla = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: opacidad, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe {
            UpdateLayeredWindow(
                ventana,
                None,
                Some(&POINT { x, y }),
                Some(&SIZE { cx: self.ancho, cy: self.alto }),
                Some(self.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&mezcla),
                ULW_ALPHA,
            )
        }
    }

    /// Los clics pasan de largo por los puntos vacíos de una ventana. A los de esta zona les pone una pizca de
    /// opacidad que no se alcanza a ver, para que respondan igual que lo dibujado.
    pub fn tocable(&mut self, zona: Caja) {
        let (x0, y0, x1, y1) = self.puntos_de(zona, 0);
        if x0 >= x1 {
            return;
        }
        let ancho = self.ancho as usize;
        let px = self.pixeles();
        for y in y0..y1 {
            let vacios = px[y as usize * ancho..][x0 as usize..x1 as usize].iter_mut().filter(|p| **p >> 24 == 0);
            vacios.for_each(|p| *p = 0x0100_0000);
        }
    }

    // ---- Figuras ----

    /// Pinta todos los puntos de una zona según su distancia al borde de la figura
    /// (negativa adentro, positiva afuera).
    fn figura(&mut self, zona: Caja, color: Color, distancia: impl Fn(f32, f32) -> f32) {
        self.figura_con_centro(zona, color, distancia, |_| (0.0, 0.0), false);
    }

    /// Igual, pero sin calcular punto por punto el tramo que `centro` indica para cada fila:
    /// o va lleno de color, o queda como estaba. En las cajas grandes eso es casi todo.
    fn figura_con_centro(&mut self, zona: Caja, color: Color, distancia: impl Fn(f32, f32) -> f32, centro: impl Fn(f32) -> (f32, f32), lleno: bool) {
        let (x0, y0, x1, y1) = self.puntos_de(zona, 1);
        if x0 >= x1 {
            return;
        }
        let ancho = self.ancho as usize;
        let px = self.pixeles();
        for y in y0..y1 {
            let fila = &mut px[y as usize * ancho..][..ancho];
            let cy = y as f32 + 0.5;
            let (a, b) = centro(cy);
            let a = (a.ceil() as i32).clamp(x0, x1);
            let b = (b.floor() as i32).clamp(a, x1);
            for x in (x0..a).chain(b..x1) {
                let d = distancia(x as f32 + 0.5, cy);
                if d < 0.5 {
                    let punto = &mut fila[x as usize];
                    *punto = mezclar(*punto, color, (0.5 - d).min(1.0));
                }
            }
            if lleno {
                cubrir(&mut fila[a as usize..b as usize], color);
            }
        }
    }

    pub fn caja(&mut self, c: Caja, radio: f32, color: Color) {
        self.figura_con_centro(c, color, |x, y| distancia_caja(x, y, c, radio), |y| centro_de(c, radio, 1.0, y), true);
    }

    /// Una caja que va de un color a otro, de arriba hacia abajo.
    pub fn degradado(&mut self, c: Caja, radio: f32, arriba: Color, abajo: Color) {
        let (x0, y0, x1, y1) = self.puntos_de(c, 1);
        let ancho = self.ancho;
        let px = self.pixeles();
        for y in y0..y1 {
            let cy = y as f32 + 0.5;
            let color = arriba.hacia(abajo, ((cy - c.y) / c.h).clamp(0.0, 1.0));
            for x in x0..x1 {
                let d = distancia_caja(x as f32 + 0.5, cy, c, radio);
                if d < 0.5 {
                    let punto = &mut px[(y * ancho + x) as usize];
                    *punto = mezclar(*punto, color, (0.5 - d).min(1.0));
                }
            }
        }
    }

    /// Pinta cada punto de una caja según su lugar en ella, de 0 a 1 en los dos sentidos.
    pub fn por_punto(&mut self, c: Caja, radio: f32, color: impl Fn(f32, f32) -> Color) {
        let (x0, y0, x1, y1) = self.puntos_de(c, 1);
        let ancho = self.ancho;
        let px = self.pixeles();
        for y in y0..y1 {
            for x in x0..x1 {
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                let d = distancia_caja(cx, cy, c, radio);
                if d < 0.5 {
                    let punto = &mut px[(y * ancho + x) as usize];
                    let tono = color(((cx - c.x) / c.w).clamp(0.0, 1.0), ((cy - c.y) / c.h).clamp(0.0, 1.0));
                    *punto = mezclar(*punto, tono, (0.5 - d).min(1.0));
                }
            }
        }
    }

    /// Contorno por dentro de la caja.
    pub fn borde(&mut self, c: Caja, radio: f32, grosor: f32, color: Color) {
        let medio = grosor / 2.0;
        let distancia = |x, y| (distancia_caja(x, y, c, radio) + medio).abs() - medio;
        self.figura_con_centro(c, color, distancia, |y| centro_de(c, radio, grosor + 1.0, y), false);
    }

    /// Sombra suave alrededor de una caja.
    pub fn sombra(&mut self, c: Caja, radio: f32, alcance: f32, color: Color) {
        let (x0, y0, x1, y1) = self.puntos_de(c.hacia_adentro(-alcance), 0);
        let ancho = self.ancho;
        let px = self.pixeles();
        for y in y0..y1 {
            for x in x0..x1 {
                let d = distancia_caja(x as f32 + 0.5, y as f32 + 0.5, c, radio);
                let t = (1.0 - d.max(0.0) / alcance).clamp(0.0, 1.0);
                if t > 0.0 {
                    let punto = &mut px[(y * ancho + x) as usize];
                    *punto = mezclar(*punto, color, t * t * t);
                }
            }
        }
    }

    pub fn linea(&mut self, a: (f32, f32), b: (f32, f32), grosor: f32, color: Color) {
        let r = grosor / 2.0;
        let zona = Caja::nueva(a.0.min(b.0) - r, a.1.min(b.1) - r, (a.0 - b.0).abs() + grosor, (a.1 - b.1).abs() + grosor);
        self.figura(zona, color, |x, y| distancia_tramo((x, y), a, b) - r);
    }

    /// Arco abierto hacia la derecha: `apertura` es el ángulo a cada lado del eje, en radianes.
    pub fn arco(&mut self, centro: (f32, f32), radio: f32, grosor: f32, apertura: f32, color: Color) {
        let r = grosor / 2.0;
        let (sen, cos) = apertura.sin_cos();
        let zona = Caja::nueva(centro.0 - radio - r, centro.1 - radio - r, 2.0 * (radio + r), 2.0 * (radio + r));
        self.figura(zona, color, |x, y| {
            let (px, py) = (x - centro.0, (y - centro.1).abs());
            if cos * py > sen * px {
                largo(px - cos * radio, py - sen * radio) - r // más allá de la punta
            } else {
                (largo(px, py) - radio).abs() - r
            }
        });
    }

    /// Lo mismo, abierto hacia arriba.
    pub fn arco_arriba(&mut self, centro: (f32, f32), radio: f32, grosor: f32, apertura: f32, color: Color) {
        let r = grosor / 2.0;
        let (sen, cos) = apertura.sin_cos();
        let zona = Caja::nueva(centro.0 - radio - r, centro.1 - radio - r, 2.0 * (radio + r), 2.0 * (radio + r));
        self.figura(zona, color, |x, y| {
            let (px, py) = ((x - centro.0).abs(), centro.1 - y);
            if cos * px > sen * py { largo(px - sen * radio, py - cos * radio) - r } else { (largo(px, py) - radio).abs() - r }
        });
    }

    /// Un anillo que parte arriba y avanza con el reloj. `desde` y `cuanto` van de 0 a 1, en vueltas.
    pub fn anillo(&mut self, centro: (f32, f32), radio: f32, grosor: f32, desde: f32, cuanto: f32, color: Color) {
        let r = grosor / 2.0;
        let zona = Caja::nueva(centro.0 - radio - r, centro.1 - radio - r, 2.0 * (radio + r), 2.0 * (radio + r));
        if cuanto <= 0.0 {
            return;
        }
        if cuanto >= 0.999 {
            return self.figura(zona, color, |x, y| (largo(x - centro.0, y - centro.1) - radio).abs() - r);
        }
        // Se mide desde el eje que lo parte por la mitad: así las dos puntas son iguales.
        let (eje_x, eje_y) = ((desde + cuanto / 2.0) * TAU).sin_cos();
        let (sen, cos) = (cuanto * PI).sin_cos();
        self.figura(zona, color, |x, y| {
            let (dx, dy) = (x - centro.0, centro.1 - y);
            let (a, b) = (dx * eje_x + dy * eje_y, (dx * eje_y - dy * eje_x).abs());
            if cos * b > sen * a { largo(a - cos * radio, b - sen * radio) - r } else { (largo(dx, dy) - radio).abs() - r }
        });
    }

    pub fn disco(&mut self, centro: (f32, f32), radio: f32, color: Color) {
        self.caja(Caja::nueva(centro.0 - radio, centro.1 - radio, 2.0 * radio, 2.0 * radio), radio, color);
    }

    /// Une varios puntos con líneas.
    pub fn trazo(&mut self, puntos: &[(f32, f32)], grosor: f32, color: Color) {
        for par in puntos.windows(2) {
            self.linea(par[0], par[1], grosor, color);
        }
    }

    /// Rellena lo que hay debajo de una línea, y se va desvaneciendo hacia `piso`.
    pub fn area(&mut self, puntos: &[(f32, f32)], piso: f32, color: Color) {
        let (Some(a), Some(b)) = (puntos.first(), puntos.last()) else { return };
        let techo = puntos.iter().map(|p| p.1).fold(piso, f32::min);
        let (x0, _, x1, _) = self.puntos_de(Caja::nueva(a.0, 0.0, b.0 - a.0, 1.0), 0);
        let (ancho, (_, zy0, _, zy1)) = (self.ancho, self.zona);
        let px = self.pixeles();
        let mut i = 0;
        for x in x0..x1 {
            let cx = x as f32 + 0.5;
            while i + 2 < puntos.len() && puntos[i + 1].0 < cx {
                i += 1;
            }
            let (p, q) = (puntos[i], puntos[(i + 1).min(puntos.len() - 1)]);
            let y = p.1 + (q.1 - p.1) * ((cx - p.0) / (q.0 - p.0).max(0.001)).clamp(0.0, 1.0);
            for fila in (y.round() as i32).max(zy0)..(piso.round() as i32).min(zy1) {
                let t = (piso - fila as f32) / (piso - techo).max(1.0);
                let punto = &mut px[(fila * ancho + x) as usize];
                *punto = mezclar(*punto, color, t.clamp(0.0, 1.0));
            }
        }
    }

    pub fn poligono(&mut self, puntos: &[(f32, f32)], redondeo: f32, color: Color) {
        let lim = |f: fn(f32, f32) -> f32, g: fn(&(f32, f32)) -> f32| puntos.iter().map(g).reduce(f).unwrap_or(0.0);
        let (x0, x1) = (lim(f32::min, |p| p.0), lim(f32::max, |p| p.0));
        let (y0, y1) = (lim(f32::min, |p| p.1), lim(f32::max, |p| p.1));
        let zona = Caja::nueva(x0, y0, x1 - x0, y1 - y0).hacia_adentro(-redondeo);
        self.figura(zona, color, |x, y| distancia_poligono((x, y), puntos) - redondeo);
    }

    /// Pinta letras: `alfas` dice cuánto cubre la letra cada punto (0 a 255).
    pub fn mascara(&mut self, x: i32, y: i32, w: i32, h: i32, alfas: &[u8], color: Color) {
        // Windows engrosa un poco las letras, y más si son oscuras. Aquí se imita ese ajuste.
        let extra = 0.5 - 0.33 * color.claridad();
        let opacidad: [u32; 256] = std::array::from_fn(|i| {
            let a = i as f32 / 255.0;
            opacidad_de(color, a + extra * a * (1.0 - a))
        });
        let (ancho, (zx0, zy0, zx1, zy1)) = (self.ancho, self.zona);
        let desde = zx0.saturating_sub(x).clamp(0, w);
        let hasta = zx1.saturating_sub(x).clamp(desde, w);
        if desde == hasta {
            return;
        }
        let px = self.pixeles();
        for fila in zy0.saturating_sub(y).max(0)..zy1.saturating_sub(y).min(h) {
            let destino = &mut px[((y + fila) * ancho + x + desde) as usize..][..(hasta - desde) as usize];
            let letras = &alfas[(fila * w + desde) as usize..(fila * w + hasta) as usize];
            for (punto, alfa) in destino.iter_mut().zip(letras).filter(|(_, alfa)| **alfa > 0) {
                *punto = encima_de(*punto, color, opacidad[*alfa as usize]);
            }
        }
    }

    pub fn imagen(&mut self, x: i32, y: i32, img: &Imagen) {
        self.imagen_con(x, y, img, |_, _| 1.0, |_| (0.0, img.ancho as f32));
    }

    /// Con las esquinas redondeadas.
    pub fn imagen_redonda(&mut self, x: i32, y: i32, img: &Imagen, radio: f32) {
        let c = Caja::nueva(0.0, 0.0, img.ancho as f32, img.alto as f32);
        self.imagen_con(x, y, img, |px, py| cobertura(px, py, c, radio), |py| centro_de(c, radio, 1.0, py));
    }

    /// `cobertura` es cuánto se ve cada punto, de 0 a 1, y `centro` el tramo de cada fila que se ve completo.
    fn imagen_con(&mut self, x: i32, y: i32, img: &Imagen, cobertura: impl Fn(f32, f32) -> f32, centro: impl Fn(f32) -> (f32, f32)) {
        let (ancho, (zx0, zy0, zx1, zy1)) = (self.ancho, self.zona);
        let desde = zx0.saturating_sub(x).max(0);
        let hasta = img.ancho.min(zx1.saturating_sub(x));
        if desde >= hasta {
            return;
        }
        let px = self.pixeles();
        for fila in zy0.saturating_sub(y).max(0)..img.alto.min(zy1.saturating_sub(y)) {
            let destino = &mut px[((y + fila) * ancho + x + desde) as usize..][..(hasta - desde) as usize];
            let fuente = &img.px[(fila * img.ancho + desde) as usize..][..(hasta - desde) as usize];
            let cy = fila as f32 + 0.5;
            let (a, b) = centro(cy);
            let a = (a.ceil() as i32).clamp(desde, hasta);
            let b = (b.floor() as i32).clamp(a, hasta);
            let (a, b) = ((a - desde) as usize, (b - desde) as usize);
            for i in (0..a).chain(b..destino.len()) {
                destino[i] = encimar(destino[i], fuente[i], cobertura((desde + i as i32) as f32 + 0.5, cy));
            }
            destino[a..b].iter_mut().zip(&fuente[a..b]).for_each(|(d, f)| *d = encimar(*d, *f, 1.0));
        }
    }

    /// Dibuja una imagen de cualquier tamaño llenando la caja. Sirve para lo que crece y se achica
    /// sin parar: `imagen` es más nítida, pero exige tenerla en su medida justa.
    pub fn imagen_en(&mut self, c: Caja, img: &Imagen, radio: f32) {
        let (x0, y0, x1, y1) = self.puntos_de(c, 0);
        if x0 >= x1 {
            return;
        }
        let (fx, fy) = (img.ancho as f32 / c.w, img.alto as f32 / c.h);
        let ancho = self.ancho;
        let px = self.pixeles();
        // Dónde cae cada punto entre dos de la imagen, y cuánto pesa el segundo (de 0 a 256).
        let entre = |v: f32, tope: i32| {
            let v = v.clamp(0.0, (tope - 1) as f32);
            (v as usize, (v as i32 + 1).min(tope - 1) as usize, (v.fract() * 256.0) as u32)
        };
        let columnas: Vec<_> = (x0..x1).map(|x| entre((x as f32 + 0.5 - c.x) * fx - 0.5, img.ancho)).collect();
        let mezcla = |p: u32, q: u32, t: u32| {
            let par = |v: u32, w: u32| ((v * (256 - t) + w * t) >> 8) & 0x00FF_00FF;
            par(p & 0x00FF_00FF, q & 0x00FF_00FF) | par(p >> 8 & 0x00FF_00FF, q >> 8 & 0x00FF_00FF) << 8
        };
        for y in y0..y1 {
            let cy = y as f32 + 0.5;
            let (fila_a, fila_b, py) = entre((cy - c.y) * fy - 0.5, img.alto);
            let (a, b) = (&img.px[fila_a * img.ancho as usize..][..img.ancho as usize], &img.px[fila_b * img.ancho as usize..][..img.ancho as usize]);
            let (desde, hasta) = centro_de(c, radio, 1.0, cy);
            let destino = &mut px[(y * ancho + x0) as usize..][..columnas.len()];
            for ((punto, &(i, j, pesa)), x) in destino.iter_mut().zip(&columnas).zip(x0..) {
                let fuente = mezcla(mezcla(a[i], a[j], pesa), mezcla(b[i], b[j], pesa), py);
                let cx = x as f32 + 0.5;
                let completo = cx >= desde && cx < hasta;
                *punto = encimar(*punto, fuente, if completo { 1.0 } else { cobertura(cx, cy, c, radio) });
            }
        }
    }

    /// Una copia de lo dibujado, para usarla como imagen.
    pub fn como_imagen(&mut self) -> Imagen {
        Imagen { ancho: self.ancho, alto: self.alto, px: self.pixeles().to_vec() }
    }
}

impl Drop for Lienzo {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previo);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Pone un color encima de un punto. Los puntos se guardan con el color ya multiplicado
/// por su opacidad, que es lo que pide Windows para las ventanas transparentes.
fn mezclar(fondo: u32, c: Color, cobertura: f32) -> u32 {
    encima_de(fondo, c, opacidad_de(c, cobertura))
}

/// Cuánto se ve un color que cubre solo una parte de un punto, de 0 a 255.
fn opacidad_de(c: Color, cobertura: f32) -> u32 {
    (c.a as f32 * cobertura + 0.5) as u32
}

fn encima_de(fondo: u32, c: Color, a: u32) -> u32 {
    if a == 0 {
        return fondo;
    }
    let resto = 255 - a;
    let canal = |i: u32, valor: u32| ((valor * a + (fondo >> i & 255) * resto + 127) / 255) << i;
    canal(24, 255) | canal(16, c.r as u32) | canal(8, c.g as u32) | canal(0, c.b as u32)
}

/// Pone encima un punto de una imagen, que ya viene multiplicado por su opacidad.
fn encimar(fondo: u32, mut fuente: u32, cobertura: f32) -> u32 {
    let cuanto = (cobertura * 255.0) as u32;
    if cuanto < 255 {
        fuente = (0..4).fold(0, |n, i| n | ((fuente >> (i * 8) & 255) * cuanto / 255) << (i * 8));
    }
    // En un ícono casi todos los puntos están llenos o vacíos.
    let resto = match fuente >> 24 {
        0 if fuente == 0 => return fondo,
        255 => return fuente,
        a => 255 - a,
    };
    let canal = |i: u32| ((fuente >> i & 255) + ((fondo >> i & 255) * resto + 127) / 255).min(255) << i;
    canal(24) | canal(16) | canal(8) | canal(0)
}

/// Pone un color encima de varios puntos seguidos. Es la misma cuenta de `mezclar`, pero de a
/// dos canales por multiplicación.
fn cubrir(puntos: &mut [u32], c: Color) {
    let a = c.a as u32;
    let resto = 255 - a;
    let encima = |i: u32, j: u32| (i << 16 | j) * a + 0x0080_0080;
    let (rojo_azul, alfa_verde) = (encima(c.r as u32, c.b as u32), encima(255, c.g as u32));
    let entre_255 = |v: u32| (v + (v >> 8 & 0x00FF_00FF)) >> 8 & 0x00FF_00FF;
    for p in puntos {
        let rb = entre_255((*p & 0x00FF_00FF) * resto + rojo_azul);
        let ag = entre_255((*p >> 8 & 0x00FF_00FF) * resto + alfa_verde);
        *p = ag << 8 | rb;
    }
}

/// Largo de un trazo. Hace lo mismo que `hypot`, que es más cuidadoso pero mucho más lento.
fn largo(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

/// Qué parte de un punto queda dentro de una caja, de 0 a 1.
fn cobertura(x: f32, y: f32, c: Caja, radio: f32) -> f32 {
    (0.5 - distancia_caja(x, y, c, radio)).clamp(0.0, 1.0)
}

fn distancia_caja(x: f32, y: f32, c: Caja, radio: f32) -> f32 {
    let (mx, my) = (c.w / 2.0, c.h / 2.0);
    let radio = radio.min(mx).min(my);
    let qx = (x - c.x - mx).abs() - mx + radio;
    let qy = (y - c.y - my).abs() - my + radio;
    largo(qx.max(0.0), qy.max(0.0)) + qx.max(qy).min(0.0) - radio
}

/// El tramo de una fila que queda a más de `orilla` del borde de una caja, sin contar las esquinas.
fn centro_de(c: Caja, radio: f32, orilla: f32, y: f32) -> (f32, f32) {
    let al_borde = (y - c.y).min(c.y + c.h - y);
    let lado = if al_borde < radio { radio.max(orilla) } else { orilla };
    if al_borde < orilla { (0.0, 0.0) } else { (c.x + lado, c.x + c.w - lado) }
}

fn distancia_tramo(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (ex, ey) = (b.0 - a.0, b.1 - a.1);
    let (wx, wy) = (p.0 - a.0, p.1 - a.1);
    let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-6)).clamp(0.0, 1.0);
    largo(wx - ex * t, wy - ey * t)
}

fn distancia_poligono(p: (f32, f32), v: &[(f32, f32)]) -> f32 {
    let mut minima = f32::MAX;
    let mut adentro = false;
    let mut j = v.len() - 1;
    for i in 0..v.len() {
        minima = minima.min(distancia_tramo(p, v[i], v[j]));
        if (v[i].1 > p.1) != (v[j].1 > p.1) {
            let cruce = (v[j].0 - v[i].0) * (p.1 - v[i].1) / (v[j].1 - v[i].1) + v[i].0;
            if p.0 < cruce {
                adentro = !adentro;
            }
        }
        j = i;
    }
    if adentro { -minima } else { minima }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lo_vacio_se_puede_tocar_sin_que_se_note() {
        let mut l = Lienzo::nuevo(20, 10).unwrap();
        l.llenar(0);
        l.caja(Caja::nueva(4.0, 4.0, 6.0, 3.0), 0.0, Color::nuevo(200, 100, 50, 255));
        let antes = l.pixeles().to_vec();
        l.tocable(Caja::nueva(2.0, 0.0, 10.0, 8.0));
        l.tocable(Caja::nueva(-30.0, -5.0, 4.0, 400.0)); // afuera no hay nada que tocar
        for (i, (antes, ahora)) in antes.iter().zip(l.pixeles().iter()).enumerate() {
            let (x, y) = (i % 20, i / 20);
            let vacio_adentro = *antes == 0 && (2..12).contains(&x) && y < 8;
            assert_eq!(*ahora, if vacio_adentro { 0x0100_0000 } else { *antes }, "{x},{y}");
        }
    }

    /// El atajo para el centro de las cajas debe dar lo mismo que calcular punto por punto.
    #[test]
    fn el_centro_se_llena_igual_que_el_resto() {
        let colores = [Color::nuevo(26, 27, 33, 238), Color::nuevo(255, 255, 255, 20), Color::nuevo(90, 160, 250, 255)];
        for (radio, c) in [
            (16.0, Caja::nueva(5.0, 4.0, 120.0, 56.0)),
            (0.0, Caja::nueva(3.4, 2.6, 60.3, 20.7)),
            (12.5, Caja::nueva(-8.0, 10.2, 200.0, 25.0)),
            (3.0, Caja::nueva(20.0, 20.0, 4.0, 4.0)),
        ] {
            for color in colores {
                let nuevo = || {
                    let mut l = Lienzo::nuevo(140, 64).unwrap();
                    let fondo: Vec<u32> = (0..140 * 64).map(|i| if i % 3 == 0 { 0 } else { 0xC040_2010 }).collect();
                    l.pixeles().copy_from_slice(&fondo);
                    l
                };
                let (mut rapido, mut lento) = (nuevo(), nuevo());
                rapido.caja(c, radio, color);
                lento.figura(c, color, |x, y| distancia_caja(x, y, c, radio));
                assert_parecidos(&mut rapido, &mut lento);
                let (mut rapido, mut lento) = (nuevo(), nuevo());
                rapido.borde(c, radio, 1.5, color);
                lento.figura(c, color, |x, y| (distancia_caja(x, y, c, radio) + 0.75).abs() - 0.75);
                assert_parecidos(&mut rapido, &mut lento);
            }
        }
    }

    fn assert_parecidos(a: &mut Lienzo, b: &mut Lienzo) {
        for (i, (p, q)) in a.pixeles().iter().zip(b.pixeles().iter()).enumerate() {
            let igual = (0..4).all(|c| (p >> (c * 8) & 255).abs_diff(q >> (c * 8) & 255) <= 1);
            assert!(igual, "punto {i}: {p:08x} y {q:08x}");
        }
    }

    #[test]
    fn los_colores_van_y_vuelven() {
        assert_eq!(Color::de_texto("#FF8000"), Some(Color::nuevo(255, 128, 0, 255)));
        assert_eq!(Color::de_texto("ff80"), None);
        assert_eq!(Color::nuevo(1, 171, 255, 255).a_texto(), "#01ABFF");
        for c in [0xFF0000, 0x00FF00, 0x0000FF, 0x123456, 0xE75A9B, 0xFFFFFF, 0x000000, 0x808080] {
            let c = Color::nuevo((c >> 16) as u8, (c >> 8) as u8, c as u8, 255);
            let (t, v, b) = c.a_tono();
            let d = Color::de_tono(t, v, b);
            assert!([(c.r, d.r), (c.g, d.g), (c.b, d.b)].iter().all(|(x, y)| x.abs_diff(*y) <= 1), "{c:?} {d:?}");
        }
    }

    #[test]
    fn cuentas_con_imagenes() {
        // Un punto rojo opaco y uno azul a medias en una imagen casi vacía.
        let mut px = vec![0u32; 12];
        (px[5], px[6]) = (0xFFFF_0000, 0x8000_0080);
        let i = Imagen { ancho: 4, alto: 3, px };
        assert_eq!(i.contenido(), (1, 1, 2, 1));
        assert_eq!(i.promedio(), Color::nuevo(169, 0, 85, 255), "pesa más lo más opaco");
        assert_eq!((i.clone().al(0.5).px[5], i.clone().al(1.0).px[5]), (0x7F7F_0000, 0xFFFF_0000));
        let blanco = i.clone().hacia(Color::nuevo(255, 255, 255, 255), 1.0);
        assert_eq!((blanco.px[0], blanco.px[5], blanco.px[6]), (0, 0xFFFF_FFFF, 0x8080_8080), "respeta la opacidad");
        assert_eq!(Imagen { ancho: 2, alto: 1, px: vec![0, 0] }.contenido(), (0, 0, 2, 1));
        // Al agrandar o achicar no se inventan puntos más claros que su opacidad.
        for lado in [3, 9, 40] {
            assert!(i.a_lado(lado).px.iter().all(|p| (0..3).all(|c| (p >> (c * 8) & 255) <= p >> 24)));
        }
    }

    #[test]
    fn no_dibuja_fuera_del_limite() {
        let mut l = Lienzo::nuevo(40, 40).unwrap();
        l.llenar(0);
        l.limitar(Some(Caja::nueva(10.0, 10.0, 10.0, 10.0)));
        let blanco = Color::nuevo(255, 255, 255, 255);
        l.caja(Caja::nueva(0.0, 0.0, 40.0, 40.0), 0.0, blanco);
        l.imagen_en(Caja::nueva(0.0, 0.0, 40.0, 40.0), &Imagen { ancho: 2, alto: 2, px: vec![0xFFFF_FFFF; 4] }, 0.0);
        l.anillo((15.0, 15.0), 12.0, 4.0, 0.0, 0.6, blanco);
        assert_eq!(l.pixeles().iter().filter(|p| **p != 0).count(), 100);
    }

    #[test]
    fn el_anillo_parte_arriba_y_va_con_el_reloj() {
        let mut l = Lienzo::nuevo(60, 60).unwrap();
        l.llenar(0);
        l.anillo((30.0, 30.0), 20.0, 4.0, 0.0, 0.7, Color::nuevo(255, 0, 0, 255));
        let mut en = |x: usize, y: usize| l.pixeles()[y * 60 + x] >> 24 > 128;
        // Derecha (25 %), abajo (50 %) y casi a la izquierda (70 %) están; la izquierda de arriba no.
        assert!(en(50, 30) && en(30, 50) && en(11, 34));
        assert!(!en(12, 20) && !en(30, 30));
    }
}
