// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Texto con DirectWrite, el mismo motor de letras que usa Windows.
//!
//! DirectWrite calcula la forma de cada letra y nosotros la pintamos en el lienzo.

use crate::lienzo::{Caja, Color, Lienzo};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::DirectWrite::*;
use windows::core::{BOOL, HSTRING, IUnknown, IUnknownImpl, Ref, Result, implement, w};

#[derive(Clone, Copy)]
pub struct Estilo {
    /// Tamaño de la letra en puntos de pantalla.
    pub tam: f32,
    pub peso: DWRITE_FONT_WEIGHT,
    /// Qué tipografía usa: la 0 es la elegida para toda la app. Las demás las entrega `Textos::letra`.
    pub letra: u8,
}

pub const FINO: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_LIGHT;
pub const NORMAL: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_NORMAL;
pub const FUERTE: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_SEMI_BOLD;

impl Estilo {
    pub const fn normal(tam: f32) -> Self {
        Self { tam, peso: NORMAL, letra: 0 }
    }

    pub const fn fuerte(tam: f32) -> Self {
        Self { tam, peso: FUERTE, letra: 0 }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Alinear {
    #[default]
    Izquierda,
    Centro,
    Derecha,
}

impl Alinear {
    /// Dónde parte algo de ancho `w` dentro de una caja.
    pub fn en(self, c: Caja, w: f32) -> f32 {
        match self {
            Alinear::Izquierda => c.x,
            Alinear::Centro => c.x + (c.w - w) / 2.0,
            Alinear::Derecha => c.x + c.w - w,
        }
    }
}

struct Tipografia {
    nombre: HSTRING,
    /// Qué parte del tamaño de la letra miden sus mayúsculas.
    mayusculas: f32,
}

/// Letras ya convertidas en puntos: cuánto cubren cada uno, sin color todavía.
struct Mascara {
    x: i32,
    y: i32,
    ancho: i32,
    alto: i32,
    alfas: Vec<u8>,
}

/// Lo que ya se calculó. Casi todos los textos se repiten de un dibujo al siguiente, y armarlos otra vez es
/// lo que más demora. Cada cierto rato, o si se llena, se olvidan los que nadie volvió a usar desde la vez anterior.
struct Memoria<T> {
    nuevos: Tabla<T>,
    viejos: Tabla<T>,
    /// Cuántos bytes ocupan los nuevos.
    ocupan: usize,
}

/// Cuántos bytes ocupa algo que se guarda. Lo que es siempre chico no se cuenta.
trait Ocupa {
    fn ocupa(&self) -> usize {
        0
    }
}

impl Ocupa for (f32, f32) {}
impl Ocupa for Rc<Vec<String>> {}
impl Ocupa for Rc<Vec<Mascara>> {
    fn ocupa(&self) -> usize {
        self.iter().map(|m| m.alfas.len()).sum()
    }
}

type Tabla<T> = HashMap<u64, T, BuildHasherDefault<Directo>>;

/// Las claves ya son un número al azar: sirven tal como están para ubicarlas en la tabla.
#[derive(Default)]
struct Directo(u64);

impl Hasher for Directo {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0 = bytes.iter().fold(self.0, |n, b| n.rotate_left(8) ^ *b as u64);
    }

    fn write_u64(&mut self, clave: u64) {
        self.0 = clave;
    }
}

impl<T> Default for Memoria<T> {
    fn default() -> Self {
        Self { nuevos: Tabla::default(), viejos: Tabla::default(), ocupan: 0 }
    }
}

impl<T: Clone + Ocupa> Memoria<T> {
    /// Una ventana llena de textos cabe entera, también en una pantalla con mucho aumento.
    const TOPE: usize = 300;
    const BYTES: usize = 1 << 20;

    fn buscar(&mut self, clave: u64) -> Option<T> {
        if let Some(t) = self.nuevos.get(&clave) {
            return Some(t.clone());
        }
        let t = self.viejos.remove(&clave)?;
        self.guardar(clave, t.clone());
        Some(t)
    }

    fn guardar(&mut self, clave: u64, t: T) {
        if self.nuevos.len() >= Self::TOPE || self.ocupan >= Self::BYTES {
            self.pasar();
        }
        self.ocupan += t.ocupa();
        self.nuevos.insert(clave, t);
    }

    fn pasar(&mut self) {
        self.viejos = std::mem::take(&mut self.nuevos);
        self.ocupan = 0;
    }
}

pub struct Textos {
    fabrica: IDWriteFactory2,
    letras: RefCell<Vec<Tipografia>>,
    /// Cuánto se agrandan todas las letras, según los ajustes.
    factor: Cell<f32>,
    medidas: RefCell<Memoria<(f32, f32)>>,
    partidos: RefCell<Memoria<Rc<Vec<String>>>>,
    trazados: RefCell<Memoria<Rc<Vec<Mascara>>>>,
}

/// Más ancho que cualquier pantalla: nada se corta.
const SIN_CORTAR: f32 = 100_000.0;

impl Textos {
    pub fn nuevo() -> Result<Self> {
        let fabrica: IDWriteFactory2 = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };
        let textos = Self {
            fabrica,
            letras: RefCell::new(Vec::new()),
            factor: Cell::new(1.0),
            medidas: RefCell::default(),
            partidos: RefCell::default(),
            trazados: RefCell::default(),
        };
        textos.poner("", 1.0);
        textos.calentar();
        Ok(textos)
    }

    /// Cambia la tipografía de toda la app. Vacía es la de Windows.
    pub fn poner(&self, nombre: &str, factor: f32) {
        self.factor.set(factor);
        let elegida = self.buscar(nombre).or_else(|| {
            // Windows 11 trae "Segoe UI Variable"; Windows 10 solo "Segoe UI".
            self.buscar("Segoe UI Variable Text")
        });
        let elegida = elegida.unwrap_or(Tipografia { nombre: HSTRING::from("Segoe UI"), mayusculas: 0.7 });
        let mut letras = self.letras.borrow_mut();
        if letras.first().is_none_or(|l| l.nombre != elegida.nombre) {
            self.olvidar();
        }
        if letras.is_empty() {
            letras.push(elegida);
        } else {
            letras[0] = elegida;
        }
    }

    /// Olvida los textos que nadie usó desde la vez anterior. Uno que cambia cada segundo, como la hora, deja muchos.
    pub fn olvidar_los_viejos(&self) {
        self.medidas.borrow_mut().pasar();
        self.partidos.borrow_mut().pasar();
        self.trazados.borrow_mut().pasar();
    }

    /// Cambió la tipografía de algún número: lo que se sabía de los textos ya no sirve.
    fn olvidar(&self) {
        self.medidas.take();
        self.partidos.take();
        self.trazados.take();
    }

    /// Distingue un texto de otro, junto con todo lo que cambia cómo se ve.
    fn clave(&self, texto: &str, e: Estilo, ancho: f32, detalle: u8) -> u64 {
        let mut h = DefaultHasher::new();
        (texto, (e.tam * self.factor.get()).to_bits(), e.peso.0, e.letra, ancho.to_bits(), detalle).hash(&mut h);
        h.finish()
    }

    /// El número de una tipografía, para usarla en un `Estilo`. Si no existe, la de toda la app.
    pub fn letra(&self, nombre: &str) -> u8 {
        if nombre.is_empty() {
            return 0;
        }
        if let Some(i) = self.letras.borrow().iter().skip(1).position(|t| t.nombre.to_string_lossy() == nombre) {
            return i as u8 + 1;
        }
        let Some(t) = self.buscar(nombre) else { return 0 };
        let mut letras = self.letras.borrow_mut();
        if letras.len() > 250 {
            letras.truncate(1);
            self.olvidar();
        }
        letras.push(t);
        letras.len() as u8 - 1
    }

    fn buscar(&self, nombre: &str) -> Option<Tipografia> {
        if nombre.is_empty() {
            return None;
        }
        let nombre = HSTRING::from(nombre);
        unsafe {
            let (mut coleccion, mut i, mut existe) = (None, 0, BOOL(0));
            self.fabrica.GetSystemFontCollection(&mut coleccion, false).ok()?;
            let coleccion = coleccion?;
            coleccion.FindFamilyName(&nombre, &mut i, &mut existe).ok()?;
            if !existe.as_bool() {
                return None;
            }
            let fuente = coleccion.GetFontFamily(i).ok()?.GetFont(0).ok()?;
            let mut m = DWRITE_FONT_METRICS::default();
            fuente.GetMetrics(&mut m);
            let mayusculas = m.capHeight as f32 / (m.designUnitsPerEm as f32).max(1.0);
            Some(Tipografia { nombre, mayusculas: if (0.4..1.0).contains(&mayusculas) { mayusculas } else { 0.7 } })
        }
    }

    /// Todas las tipografías instaladas, en orden alfabético.
    pub fn instaladas(&self) -> Vec<String> {
        let leer = || -> Result<Vec<String>> {
            unsafe {
                let mut coleccion = None;
                self.fabrica.GetSystemFontCollection(&mut coleccion, false)?;
                let Some(coleccion) = coleccion else { return Ok(Vec::new()) };
                let nombre = |i: u32| -> Result<String> {
                    let familia = coleccion.GetFontFamily(i)?;
                    // Las de símbolos no sirven para escribir.
                    if familia.GetFont(0)?.IsSymbolFont().as_bool() {
                        return Ok(String::new());
                    }
                    let nombres = familia.GetFamilyNames()?;
                    let (mut cual, mut existe) = (0, BOOL(0));
                    nombres.FindLocaleName(w!("en-us"), &mut cual, &mut existe)?;
                    let cual = if existe.as_bool() { cual } else { 0 };
                    let mut letras = vec![0u16; nombres.GetStringLength(cual)? as usize + 1];
                    nombres.GetString(cual, &mut letras)?;
                    Ok(String::from_utf16_lossy(&letras[..letras.len() - 1]))
                };
                Ok((0..coleccion.GetFontFamilyCount()).filter_map(|i| nombre(i).ok()).filter(|n| !n.is_empty()).collect())
            }
        };
        let mut lista = leer().unwrap_or_default();
        lista.sort_by_key(|n| n.to_lowercase());
        lista.dedup();
        lista
    }

    /// Altura donde se apoya un texto para verse centrado en `centro_y`: se centran sus mayúsculas.
    pub fn base(&self, centro_y: f32, e: Estilo) -> f32 {
        let letras = self.letras.borrow();
        let mayusculas = letras.get(e.letra as usize).map_or(0.7, |t| t.mayusculas);
        (centro_y + e.tam * self.factor.get() * mayusculas / 2.0).round()
    }

    /// Lo que baja cada línea, cuando un texto lleva varias.
    pub fn paso(&self, e: Estilo) -> f32 {
        e.tam * self.factor.get() * 1.36
    }

    /// Una línea dentro de una caja, centrada a lo alto. Si no cabe se corta con "…".
    pub fn en_caja(&self, l: &mut Lienzo, texto: &str, e: Estilo, color: Color, c: Caja, alinear: Alinear) {
        let w = self.ancho(texto, e).min(c.w);
        self.linea(l, texto, e, color, alinear.en(c, w), self.base(c.y + c.h / 2.0, e), w + 1.0);
    }

    /// La primera letra que se dibuja es la más lenta, porque Windows carga la tipografía.
    /// Se hace al partir, para que la barra y el dock aparezcan al instante.
    fn calentar(&self) {
        if let Ok(mut l) = Lienzo::nuevo(1, 1) {
            for peso in [NORMAL, FUERTE] {
                self.linea(&mut l, "0", Estilo { tam: 13.0, peso, letra: 0 }, Color::nuevo(0, 0, 0, 255), 0.0, 1.0, 20.0);
            }
        }
    }

    /// Prepara un texto. En una línea se corta con "…" si no cabe; en párrafo baja de línea.
    fn componer(&self, texto: &str, e: Estilo, ancho: f32, parrafo: bool) -> Result<IDWriteTextLayout> {
        let nombre = {
            let letras = self.letras.borrow();
            letras.get(e.letra as usize).or(letras.first()).map(|t| t.nombre.clone()).unwrap_or_default()
        };
        let e = Estilo { tam: (e.tam * self.factor.get()).max(1.0), ..e };
        if !(1.0..4000.0).contains(&e.tam) {
            return Err(E_INVALIDARG.into());
        }
        // Así también queda en 1 lo que no es un número.
        let ancho = if ancho > 1.0 { ancho.min(1e6) } else { 1.0 };
        unsafe {
            let formato = self.fabrica.CreateTextFormat(&nombre, None, e.peso, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, e.tam, w!("es-CL"))?;
            if parrafo {
                formato.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, e.tam * 1.45, e.tam * 1.12)?;
            } else {
                formato.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                let puntos = self.fabrica.CreateEllipsisTrimmingSign(&formato)?;
                let corte = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 };
                formato.SetTrimming(&corte, &puntos)?;
            }
            let letras: Vec<u16> = texto.encode_utf16().collect();
            self.fabrica.CreateTextLayout(&letras, &formato, ancho, 4096.0)
        }
    }

    /// Ancho que ocupa un texto en una línea.
    pub fn ancho(&self, texto: &str, e: Estilo) -> f32 {
        self.medir(texto, e, SIN_CORTAR, false).0
    }

    /// Alto que ocupa un párrafo dentro de un ancho dado.
    pub fn alto_parrafo(&self, texto: &str, e: Estilo, ancho: f32) -> f32 {
        self.medir(texto, e, ancho, true).1
    }

    fn medir(&self, texto: &str, e: Estilo, ancho: f32, parrafo: bool) -> (f32, f32) {
        let medir = || {
            let mut m = DWRITE_TEXT_METRICS::default();
            let c = self.componer(texto, e, ancho, parrafo).ok()?;
            unsafe { c.GetMetrics(&mut m) }.ok()?;
            Some((m.widthIncludingTrailingWhitespace.min(ancho).ceil(), m.height.ceil()))
        };
        recordar(&self.medidas, self.clave(texto, e, ancho, parrafo as u8), medir).unwrap_or_default()
    }

    /// Dibuja una línea de texto apoyada en la altura `base`.
    pub fn linea(&self, l: &mut Lienzo, texto: &str, e: Estilo, color: Color, x: f32, base: f32, ancho: f32) {
        // Una letra puede partir entre dos puntos de la pantalla, y ahí cambia un poco. Contando el lugar en partes de
        // un punto se ve igual, y casi siempre sirve la que ya está hecha.
        const PARTES: f32 = 16.0;
        let lugar = (x * PARTES).round();
        let resto = lugar.rem_euclid(PARTES);
        let ancho = if self.ancho(texto, e) <= ancho { SIN_CORTAR } else { ancho };
        let trazar = || self.trazar(texto, e, resto / PARTES, ancho, false, |alto_base| -alto_base).ok().map(Rc::new);
        let Some(letras) = recordar(&self.trazados, self.clave(texto, e, ancho, resto as u8), trazar) else { return };
        let (x, y) = (((lugar - resto) / PARTES) as i32, base.round() as i32);
        for m in letras.iter() {
            l.mascara(x.saturating_add(m.x), y.saturating_add(m.y), m.ancho, m.alto, &m.alfas, color);
        }
    }

    /// Un párrafo dentro de una caja, desde la línea que se pida. Lo que no cabe a lo alto no se ve.
    pub fn parrafo_en(&self, l: &mut Lienzo, texto: &str, e: Estilo, color: Color, c: Caja, alinear: Alinear, desde: usize) {
        l.limitar(Some(c));
        let lineas = self.partir(texto, e, c.w);
        let desde = desde.min(lineas.len().saturating_sub(self.caben(e, c.h)));
        for (i, linea) in lineas[desde..].iter().enumerate() {
            let alto = self.alto_linea(e);
            let y = c.y + alto * i as f32;
            if y > c.y + c.h {
                break;
            }
            self.en_caja(l, linea, e, color, Caja { y, h: alto, ..c }, alinear);
        }
        l.limitar(None);
    }

    /// Cuántas líneas enteras caben en un alto. Al menos una, para que siempre se vea algo.
    pub fn caben(&self, e: Estilo, alto: f32) -> usize {
        (alto / self.alto_linea(e).max(1.0)).max(1.0) as usize
    }

    pub fn alto_linea(&self, e: Estilo) -> f32 {
        (e.tam * self.factor.get() * 1.45).round()
    }

    /// Separa un texto en las líneas que caben en un ancho. Una palabra que no cabe sola, como una
    /// dirección larga, se corta donde haga falta.
    pub fn partir(&self, texto: &str, e: Estilo, ancho: f32) -> Rc<Vec<String>> {
        let partir = || Some(Rc::new(self.cortar(texto, e, ancho)));
        recordar(&self.partidos, self.clave(texto, e, ancho, 0), partir).unwrap_or_default()
    }

    fn cortar(&self, texto: &str, e: Estilo, ancho: f32) -> Vec<String> {
        let medir = || -> Result<Vec<DWRITE_LINE_METRICS>> {
            let c = self.componer(texto, e, ancho, true)?;
            let (mut lineas, mut cuantas) = (vec![DWRITE_LINE_METRICS::default(); 32], 0);
            unsafe {
                if c.GetLineMetrics(Some(&mut lineas), &mut cuantas).is_err() {
                    lineas.resize(cuantas as usize, DWRITE_LINE_METRICS::default()); // eran más
                    c.GetLineMetrics(Some(&mut lineas), &mut cuantas)?;
                }
            }
            lineas.truncate(cuantas as usize);
            Ok(lineas)
        };
        let Ok(lineas) = medir() else { return texto.lines().map(str::to_string).collect() };
        let letras: Vec<u16> = texto.encode_utf16().collect();
        let mut resto = &letras[..];
        let mut cortar = |m: DWRITE_LINE_METRICS| {
            let (esta, otras) = resto.split_at((m.length as usize).min(resto.len()));
            resto = otras;
            String::from_utf16_lossy(esta).trim_end().to_string()
        };
        lineas.into_iter().map(&mut cortar).collect()
    }

    /// Dibuja un párrafo desde `y` hacia abajo.
    pub fn parrafo(&self, l: &mut Lienzo, texto: &str, e: Estilo, color: Color, x: f32, y: f32, ancho: f32) {
        for m in self.trazar(texto, e, x, ancho, true, |_| y).unwrap_or_default() {
            l.mascara(m.x, m.y, m.ancho, m.alto, &m.alfas, color);
        }
    }

    /// Convierte un texto en puntos. `arriba` dice dónde parte, según a qué altura se apoya su primera línea.
    fn trazar(&self, texto: &str, e: Estilo, x: f32, ancho: f32, parrafo: bool, arriba: impl Fn(f32) -> f32) -> Result<Vec<Mascara>> {
        let composicion = self.componer(texto, e, ancho, parrafo)?;
        let mut mascaras = Vec::new();
        unsafe {
            let mut lineas = [DWRITE_LINE_METRICS::default(); 200];
            let mut cuantas = 0;
            composicion.GetLineMetrics(Some(&mut lineas), &mut cuantas)?;
            let pintor: IDWriteTextRenderer = Pintor { mascaras: &mut mascaras, fabrica: self.fabrica.clone() }.into();
            composicion.Draw(None, &pintor, x, arriba(lineas[0].baseline))?;
        }
        Ok(mascaras)
    }
}

/// Entrega lo que ya se sabía, o lo averigua y lo guarda para la próxima.
fn recordar<T: Clone + Ocupa>(donde: &RefCell<Memoria<T>>, clave: u64, averiguar: impl FnOnce() -> Option<T>) -> Option<T> {
    let sabido = donde.borrow_mut().buscar(clave);
    sabido.or_else(|| {
        let t = averiguar()?;
        donde.borrow_mut().guardar(clave, t.clone());
        Some(t)
    })
}

/// Recibe las letras ya ubicadas por DirectWrite y las convierte en puntos.
#[implement(IDWriteTextRenderer)]
struct Pintor {
    // El puntero solo se usa durante `Draw`, mientras la lista sigue prestada.
    mascaras: *mut Vec<Mascara>,
    fabrica: IDWriteFactory2,
}

impl IDWritePixelSnapping_Impl for Pintor_Impl {
    fn IsPixelSnappingDisabled(&self, _: *const c_void) -> Result<BOOL> {
        Ok(false.into())
    }

    fn GetCurrentTransform(&self, _: *const c_void, matriz: *mut DWRITE_MATRIX) -> Result<()> {
        unsafe { *matriz = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 } };
        Ok(())
    }

    fn GetPixelsPerDip(&self, _: *const c_void) -> Result<f32> {
        Ok(1.0)
    }
}

impl IDWriteTextRenderer_Impl for Pintor_Impl {
    fn DrawGlyphRun(
        &self,
        _: *const c_void,
        x: f32,
        y: f32,
        medida: DWRITE_MEASURING_MODE,
        letras: *const DWRITE_GLYPH_RUN,
        _: *const DWRITE_GLYPH_RUN_DESCRIPTION,
        _: Ref<IUnknown>,
    ) -> Result<()> {
        unsafe {
            let analisis = self.fabrica.CreateGlyphRunAnalysis(
                letras,
                None,
                DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
                medida,
                DWRITE_GRID_FIT_MODE_ENABLED,
                DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE,
                x,
                y.round(),
            )?;
            let r = analisis.GetAlphaTextureBounds(DWRITE_TEXTURE_ALIASED_1x1)?;
            let (ancho, alto) = (r.right.saturating_sub(r.left), r.bottom.saturating_sub(r.top));
            const TOPE: i32 = 1 << 14;
            if !(1..TOPE).contains(&ancho) || !(1..TOPE).contains(&alto) {
                return Ok(()); // solo espacios, o letras que no caben en ninguna pantalla
            }
            let mut alfas = vec![0u8; (ancho * alto) as usize];
            analisis.CreateAlphaTexture(DWRITE_TEXTURE_ALIASED_1x1, &r, &mut alfas)?;
            (*self.mascaras).push(Mascara { x: r.left, y: r.top, ancho, alto, alfas });
        }
        Ok(())
    }

    fn DrawUnderline(&self, _: *const c_void, _: f32, _: f32, _: *const DWRITE_UNDERLINE, _: Ref<IUnknown>) -> Result<()> {
        Ok(())
    }

    fn DrawStrikethrough(&self, _: *const c_void, _: f32, _: f32, _: *const DWRITE_STRIKETHROUGH, _: Ref<IUnknown>) -> Result<()> {
        Ok(())
    }

    /// Aquí llegan los "…" cuando el texto no cabe.
    fn DrawInlineObject(
        &self,
        contexto: *const c_void,
        x: f32,
        y: f32,
        objeto: Ref<IDWriteInlineObject>,
        de_lado: BOOL,
        derecha_a_izquierda: BOOL,
        _: Ref<IUnknown>,
    ) -> Result<()> {
        let yo: IDWriteTextRenderer = self.to_interface();
        match objeto.as_ref() {
            Some(o) => unsafe { o.Draw(Some(contexto), &yo, x, y, de_lado.as_bool(), derecha_a_izquierda.as_bool(), None::<&IUnknown>) },
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    impl Ocupa for u64 {}

    #[test]
    fn mide_y_dibuja_texto() {
        let t = Textos::nuevo().expect("DirectWrite disponible");
        let e = Estilo::normal(13.0);
        t.componer("mié 23 dic", e, 500.0, false).map(|_| ()).expect("compone una línea");
        assert!(t.ancho("mié 23 dic", e) > 40.0);
        assert!(t.alto_parrafo("una frase larga que no cabe en una sola línea", e, 90.0) > 40.0);

        let mut l = Lienzo::nuevo(120, 30).unwrap();
        l.llenar(0);
        t.linea(&mut l, "Un título que no cabe entero", e, Color::nuevo(255, 255, 255, 255), 5.0, t.base(15.0, e), 100.0);
        assert!(l.pixeles().iter().filter(|p| **p >> 24 > 128).count() > 60, "se ven las letras");
        let fuera = (0..30).flat_map(|y| (108..120).map(move |x| (x, y))).any(|(x, y)| l.pixeles()[y * 120 + x] != 0);
        assert!(!fuera, "el corte con … respeta el ancho");
    }

    #[test]
    fn olvida_lo_que_no_se_usa() {
        let mut m = Memoria::default();
        for i in 0..2000u64 {
            m.guardar(i, i * 2);
            assert_eq!(m.buscar(7).is_some(), i >= 7, "lo que se sigue usando no se va: {i}");
            assert!(m.nuevos.len() + m.viejos.len() <= 2 * Memoria::<u64>::TOPE, "no crece sin parar");
        }
        assert_eq!((m.buscar(1999), m.buscar(1000)), (Some(3998), None));
        // Con el tiempo pasa lo mismo, aunque no se llene.
        for _ in 0..3 {
            m.pasar();
            assert_eq!(m.buscar(1999), Some(3998));
        }
        assert_eq!(m.nuevos.len() + m.viejos.len(), 1);
    }

    #[test]
    fn las_letras_grandes_no_se_acumulan() {
        let mut m = Memoria::default();
        for i in 0..200 {
            let letras = Mascara { x: 0, y: 0, ancho: 400, alto: 200, alfas: vec![0; 80_000] };
            m.guardar(i, Rc::new(vec![letras]));
            let todas: usize = m.nuevos.values().chain(m.viejos.values()).map(Ocupa::ocupa).sum();
            assert!(todas <= 2 * (1 << 20) + 2 * 80_000, "{todas} bytes con {i}");
        }
        assert!(m.buscar(199).is_some() && m.buscar(0).is_none());
    }

    #[test]
    fn repetir_un_texto_da_lo_mismo() {
        let t = Textos::nuevo().unwrap();
        let dibujar = |texto: &str, x: f32, color: Color| {
            let mut l = Lienzo::nuevo(170, 30).unwrap();
            l.llenar(0xFF20_2428);
            t.linea(&mut l, texto, Estilo::normal(14.0), color, x, 20.0, 150.0);
            l.pixeles().to_vec()
        };
        let (claro, rojo) = (Color::nuevo(250, 240, 230, 220), Color::nuevo(220, 40, 30, 255));
        let primera = dibujar("Reloj 10:45", 6.3, claro);
        assert_eq!(dibujar("Reloj 10:45", 6.3, claro), primera);
        assert_ne!(dibujar("Reloj 10:45", 6.3, rojo), primera, "guarda la forma, no el color");
        let corrida = dibujar("Reloj 10:45", 16.3, claro);
        assert!((0..30 * 170 - 10).all(|i| i % 170 >= 160 || corrida[i + 10] == primera[i]), "en otro lugar es la misma");
        t.poner("", 1.4);
        assert_ne!(dibujar("Reloj 10:45", 6.3, claro), primera, "crece junto con la letra");
    }

    #[test]
    fn parte_los_parrafos() {
        let t = Textos::nuevo().unwrap();
        let e = Estilo::normal(13.0);
        assert_eq!(*t.partir("uno\r\n\ndos", e, 500.0), ["uno", "", "dos"]);
        assert_eq!(*t.partir("", e, 500.0), [""]);
        let frase = "una frase con varias palabras que no cabe de una vez";
        let l = t.partir(frase, e, 120.0);
        assert!(l.len() > 2 && l.iter().all(|x| t.ancho(x, e) <= 121.0), "{l:?}");
        assert_eq!(l.join(" "), frase);
        let direccion = "https://www.una-direccion-larga.com/que/no/cabe/en/una/linea";
        let l = t.partir(direccion, e, 120.0);
        assert!(l.len() > 2 && l.concat() == direccion, "{l:?}");
        assert!(t.partir(&"a\n".repeat(99), e, 100.0).len() >= 99, "más líneas de las que se piden la primera vez");
    }

    #[test]
    fn cambia_de_tipografia() {
        let t = Textos::nuevo().unwrap();
        let antes = t.ancho("0123456789", Estilo::normal(20.0));
        t.poner("Una letra que no existe", 1.5);
        let grande = t.ancho("0123456789", Estilo::normal(20.0));
        assert!((grande / antes - 1.5).abs() < 0.08, "crece con el tamaño elegido: {antes} {grande}");
        assert_eq!(t.letra("Una letra que no existe"), 0);
        let lista = t.instaladas();
        assert!(!lista.is_empty());
        let n = t.letra(&lista[0]);
        assert_eq!(n, t.letra(&lista[0]), "no la repite");
    }
}
