// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Imágenes que se abren en otro hilo: fotos, vistas previas, íconos y logos. Leerlas toma tiempo, y
//! nada puede quedar esperando.
//!
//! Se guardan solo mientras se estén usando.

use crate::lienzo::Imagen;
use crate::widgets::Acceso;
use crate::{WM_VISTA, apps, enviar, iconos, imagenes, internet, logos};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Storage::FileSystem::SearchPathW;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::core::{HSTRING, PCWSTR, w};

#[derive(Clone, PartialEq, Debug)]
pub enum Que {
    /// Una foto o la miniatura de un video, llenando la medida.
    Cubrir(String),
    /// Una foto completa, sin recortar.
    Entera(String),
    /// El ícono de un programa, una carpeta, un enlace o cualquier archivo.
    Icono(String),
    /// La imagen que alguien eligió para una app o un acceso.
    Elegida(String),
    /// El ícono de una app, según el identificador con que Windows la conoce.
    App(String),
    /// El logo de una página web. Si no está guardado se pide a internet, y mientras tanto no hay.
    Logo(String),
    /// El logo de una página, solo si ya está guardado.
    LogoGuardado(String),
}

struct Vista {
    que: Que,
    medida: (i32, i32),
    /// Por fuera, si ya se intentó. Por dentro, si se pudo.
    lista: Option<Option<Arc<Imagen>>>,
    /// Desde cuándo se puede pedir a internet, si falta hacerlo.
    bajar: Option<Instant>,
    /// Cuántas veces no se pudo.
    fallas: u32,
    usada: Instant,
}

static VISTAS: Mutex<Vec<Vista>> = Mutex::new(Vec::new());

/// `None`: todavía no está, y avisará con `WM_VISTA`. `Some(None)`: no se pudo abrir.
pub fn pedir(que: Que, ancho: i32, alto: i32) -> Option<Option<Arc<Imagen>>> {
    pedir_justa(que, ancho, alto).0
}

/// Lo mismo, y si lo que hay ya es lo definitivo. Mientras no lo sea, puede ser la imagen que se tenía en
/// otra medida: así no desaparece un momento cada vez que algo cambia de tamaño.
pub fn pedir_justa(que: Que, ancho: i32, alto: i32) -> (Option<Option<Arc<Imagen>>>, bool) {
    let Ok(mut v) = VISTAS.lock() else { return (None, false) };
    let puesta = v.iter_mut().find(|x| x.medida == (ancho, alto) && x.que == que);
    let nueva = puesta.is_none();
    if let Some(x) = puesta {
        x.usada = Instant::now();
        if x.lista.is_some() {
            return (x.lista.clone(), true);
        }
    }
    let otras = v.iter().filter(|x| x.que == que).filter_map(|x| x.lista.clone().flatten());
    let parecida = otras.min_by_key(|i| (i.ancho - ancho).abs());
    let entera = matches!(que, Que::Entera(_));
    if nueva {
        v.push(Vista { que, medida: (ancho, alto), lista: None, bajar: None, fallas: 0, usada: Instant::now() });
    }
    drop(v);
    if nueva {
        trabajar(Turno::Equipo);
    }
    let estirar = |i: Arc<Imagen>| Arc::new(if entera { i.dentro_de(ancho, alto) } else { i.cubrir(ancho.max(1), alto.max(1)) });
    (parecida.map(|i| Some(estirar(i))), false)
}

/// La imagen de un acceso directo: la que se eligió, el logo si es una página o, si no, su ícono.
pub fn de_acceso(a: &Acceso, con_internet: bool, lado: i32) -> Option<Option<Arc<Imagen>>> {
    let elegida = (!a.imagen.is_empty()).then(|| Que::Elegida(a.imagen.clone()));
    let logo = internet::es_web(&a.ruta).then(|| if con_internet { Que::Logo(a.ruta.clone()) } else { Que::LogoGuardado(a.ruta.clone()) });
    for que in elegida.into_iter().chain(logo) {
        match pedir(que, lado, lado) {
            Some(None) => {} // no hay: se prueba con lo que sigue
            otra => return otra,
        }
    }
    pedir(Que::Icono(a.ruta.clone()), lado, lado)
}

/// Olvida las que nadie ha pedido hace un rato.
pub fn limpiar() {
    if let Ok(mut v) = VISTAS.lock() {
        v.retain(|x| x.usada.elapsed() < Duration::from_secs(20));
        v.shrink_to_fit();
    }
}

/// Un repaso cada minuto: suelta lo que ya no se usa, y vuelve a pedir los logos que no llegaron si ya pasó
/// suficiente tiempo. Pasa al encender el equipo antes de que haya internet.
pub fn reintentar() {
    if let Ok(mut v) = VISTAS.lock() {
        olvidar_las_de_paso(&mut v);
    }
    if hay(Turno::Internet) {
        trabajar(Turno::Internet);
    }
}

/// Los que no llegaron se piden ahora, sin esperar más.
pub fn volvio_internet() {
    if let Ok(mut v) = VISTAS.lock() {
        for x in v.iter_mut().filter(|x| x.bajar.is_some()) {
            (x.bajar, x.fallas) = (Some(Instant::now()), 0);
        }
    }
    reintentar();
}

/// Van en hilos aparte: así, lo que se espera de internet no atrasa a lo que está en el equipo.
#[derive(Clone, Copy, PartialEq)]
enum Turno {
    Equipo,
    Internet,
}

/// Cuántos hilos puede tener cada turno. Las páginas tardan en responder, así que se les pide a varias
/// a la vez.
const HILOS: [usize; 2] = [1, 4];

fn trabajar(t: Turno) {
    static ANDANDO: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
    let andando = &ANDANDO[t as usize];
    if andando.fetch_add(1, Ordering::Relaxed) >= HILOS[t as usize] {
        andando.fetch_sub(1, Ordering::Relaxed);
        return;
    }
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let mut avisado = Instant::now();
        while let Some((que, medida)) = tomar(t) {
            match t {
                Turno::Equipo => abrir_una(&que, medida),
                Turno::Internet => bajar_una(&que),
            }
            if avisado.elapsed() > Duration::from_millis(60) {
                avisado = Instant::now();
                enviar(WM_VISTA, 0);
            }
        }
        unsafe { CoUninitialize() };
        andando.fetch_sub(1, Ordering::Relaxed);
        enviar(WM_VISTA, 0);
        // Alguien pudo pedir otra justo cuando este hilo ya se iba.
        if hay(t) {
            trabajar(t);
        }
    });
}

impl Vista {
    fn le_toca(&self, t: Turno) -> bool {
        match t {
            Turno::Equipo => self.lista.is_none(),
            Turno::Internet => self.bajar.is_some_and(|b| b <= Instant::now()),
        }
    }
}

fn hay(t: Turno) -> bool {
    VISTAS.lock().is_ok_and(|v| v.iter().any(|x| x.le_toca(t)))
}

/// La que sigue. La saca de la fila, para que dos hilos no bajen lo mismo.
fn tomar(t: Turno) -> Option<(Que, (i32, i32))> {
    let mut v = VISTAS.lock().ok()?;
    if t == Turno::Equipo {
        olvidar_las_de_paso(&mut v);
    }
    let primera = v.iter().find(|x| x.le_toca(t))?;
    let x = v.iter().filter(|x| x.le_toca(t) && x.que == primera.que).max_by_key(|x| x.usada)?;
    let (que, medida) = (x.que.clone(), x.medida);
    if t == Turno::Internet {
        v.iter_mut().filter(|x| x.que == que).for_each(|x| x.bajar = None);
    }
    Some((que, medida))
}

/// Lo que se agranda de a poco va pidiendo la misma imagen en cada medida por la que pasa. Las que quedaron
/// atrás no se abren, y las que ya se abrieron no se guardan.
fn olvidar_las_de_paso(v: &mut Vec<Vista>) {
    let ultimas: Vec<(Que, Instant)> = v.iter().map(|x| (x.que.clone(), x.usada)).collect();
    v.retain(|x| {
        let plazo = Duration::from_millis(if x.lista.is_some() { 3000 } else { 250 });
        // Dos partes que muestran lo mismo en distinta medida la piden casi al mismo tiempo: esas se quedan.
        let otro_momento = Duration::from_millis(200);
        x.usada.elapsed() < plazo || !ultimas.iter().any(|(que, usada)| *usada > x.usada + otro_momento && *que == x.que)
    });
}

fn abrir_una(que: &Que, medida: (i32, i32)) {
    // Un logo viejo se muestra igual, pero se pide de nuevo.
    let (imagen, falta) = match que {
        Que::Logo(url) => logos::guardado(url).map_or((None, true), |(i, sirve)| (Some(iconos::lamina(&i, medida.0)), !sirve)),
        otro => (abrir(otro, medida.0, medida.1), false),
    };
    let imagen = imagen.map(Arc::new);
    if let Ok(mut v) = VISTAS.lock()
        && let Some(x) = v.iter_mut().find(|x| x.medida == medida && x.que == *que)
    {
        x.lista = Some(imagen);
        x.bajar = falta.then(Instant::now);
    }
    if falta {
        trabajar(Turno::Internet);
    }
}

/// Baja un logo y lo reparte a todos los que lo esperaban, cada uno en su medida.
fn bajar_una(que: &Que) {
    let Que::Logo(url) = que else { return };
    let logo = logos::bajar(url);
    let Ok(mut v) = VISTAS.lock() else { return };
    for x in v.iter_mut().filter(|x| x.que == *que && x.lista.is_some()) {
        match &logo {
            Some(i) => (x.lista, x.bajar) = (Some(Some(Arc::new(iconos::lamina(i, x.medida.0)))), None),
            None => {
                // Cada vez se espera más: hay páginas que simplemente no tienen.
                x.bajar = Some(Instant::now() + Duration::from_secs(90 << (2 * x.fallas).min(8)));
                x.fallas += 1;
            }
        }
    }
}

fn abrir(que: &Que, w: i32, h: i32) -> Option<Imagen> {
    match que {
        Que::Cubrir(ruta) => imagenes::de_archivo(ruta, w, h),
        Que::Entera(ruta) => imagenes::entera(ruta, w, h),
        Que::Icono(ruta) => iconos::de_app(&[&completa(ruta)], w),
        Que::Elegida(ruta) => iconos::elegida(ruta, w),
        Que::App(id) => apps::icono_de(id, w),
        Que::Logo(url) | Que::LogoGuardado(url) => logos::guardado(url).map(|(i, _)| iconos::lamina(&i, w)),
    }
}

/// De "notepad.exe" a su ruta completa. Lo demás queda igual.
pub fn completa(ruta: &str) -> String {
    if ruta.contains(['\\', '/', ':']) {
        return ruta.to_string();
    }
    let mut letras = [0u16; 520];
    let n = unsafe { SearchPathW(PCWSTR::null(), &HSTRING::from(ruta), w!(".exe"), Some(&mut letras), None) } as usize;
    if n == 0 || n >= letras.len() { ruta.to_string() } else { String::from_utf16_lossy(&letras[..n]) }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn suelta_las_medidas_de_paso() {
        let hace = |ms| Instant::now().checked_sub(Duration::from_millis(ms)).unwrap();
        let vista = |que: &str, lado, abierta: bool, ms| Vista {
            que: Que::Cubrir(que.into()),
            medida: (lado, lado),
            lista: abierta.then_some(None),
            bajar: None,
            fallas: 0,
            usada: hace(ms),
        };
        let mut v = vec![
            vista("playa", 1, true, 5000),    // abierta, y ya nadie la muestra así
            vista("playa", 2, false, 900),    // pedida, y dejada atrás antes de abrirla
            vista("playa", 3, false, 320),    // la muestran dos partes, en
            vista("playa", 4, false, 280),    // distinta medida
            vista("bosque", 5, true, 60_000), // vieja, pero la única de esa foto
            vista("cerro", 6, true, 2000),
            vista("cerro", 7, true, 0),
        ];
        olvidar_las_de_paso(&mut v);
        assert_eq!(v.iter().map(|x| x.medida.0).collect::<Vec<_>>(), [3, 4, 5, 6, 7]);
    }

    #[test]
    fn mientras_llega_se_ve_en_otra_medida() {
        let que = || Que::Entera("no existe.png".into());
        assert_eq!(pedir_justa(que(), 40, 40), (None, false));
        let ancha = Arc::new(Imagen { ancho: 30, alto: 10, px: vec![0xFF20_4060; 300] });
        let abierta = Vista { que: que(), medida: (30, 30), lista: Some(Some(ancha)), bajar: None, fallas: 0, usada: Instant::now() };
        VISTAS.lock().unwrap().push(abierta);
        let (imagen, lista) = pedir_justa(que(), 60, 60);
        let imagen = imagen.unwrap().unwrap();
        assert_eq!((imagen.ancho, imagen.alto, lista), (60, 20, false));
        assert!(pedir_justa(que(), 30, 30).1, "esa sí es la definitiva");
    }
}
