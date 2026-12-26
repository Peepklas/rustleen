// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Qué está sonando, sea en Spotify, en el navegador o en otro reproductor, y su portada.
//!
//! Se pregunta desde otro hilo, porque Windows puede demorar en responder. Ese hilo existe solo
//! mientras haya algo a la vista que muestre la música.

use crate::lienzo::{Caja, Color, Imagen, Lienzo};
use crate::{ajustes, iconos, imagenes};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, Once, OnceLock};
use std::time::{Duration, Instant};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Sesion, GlobalSystemMediaTransportControlsSessionManager as Sesiones,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Reproduccion,
};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::Win32::Foundation::{E_ABORT, HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoIncrementMTAUsage, CoInitializeEx, CoUninitialize};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{Error, Result};

#[derive(Clone, PartialEq, Default, Debug)]
pub struct Musica {
    pub titulo: String,
    pub artista: String,
    pub sonando: bool,
    /// El identificador del reproductor, para traerlo al frente y mostrar su ícono.
    pub app: String,
    pub caratula: Option<Caratula>,
}

/// La portada de una canción.
#[derive(Clone, Debug)]
pub struct Caratula {
    pub imagen: Arc<Imagen>,
    /// Distingue una portada de otra sin compararlas punto por punto.
    pub huella: u64,
}

impl PartialEq for Caratula {
    fn eq(&self, otra: &Self) -> bool {
        self.huella == otra.huella
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Orden {
    Anterior,
    Pausa,
    Siguiente,
}

/// Lado con que se guarda la portada: alcanza para un widget grande en una pantalla al 200 %.
const LADO: i32 = 440;
/// Si nadie pregunta en este tiempo, se deja de seguir la música.
const SIN_USO: Duration = Duration::from_secs(6);

static ACTUAL: Mutex<Option<Musica>> = Mutex::new(None);

/// Por dónde va la canción. Va aparte porque cambia a cada momento.
#[derive(Clone, Copy)]
struct Avance {
    segundos: f32,
    largo: f32,
    leido: Instant,
    sonando: bool,
}

static AVANCE: Mutex<Option<Avance>> = Mutex::new(None);

/// En qué segundo va la canción y cuántos dura. No todos los reproductores lo cuentan.
pub fn avance() -> Option<(f32, f32)> {
    #[cfg(feature = "demo")]
    if std::env::var_os("DEMO_MUSICA").is_some() {
        return Some((83.0, 214.0));
    }
    let a = (*AVANCE.lock().ok()?)?;
    let pasaron = if a.sonando { a.leido.elapsed().as_secs_f32() } else { 0.0 };
    (a.largo > 1.0).then(|| ((a.segundos + pasaron).clamp(0.0, a.largo), a.largo))
}

/// Lo último que se supo.
pub fn actual() -> Option<Musica> {
    #[cfg(feature = "demo")]
    if let Ok(v) = std::env::var("DEMO_MUSICA") {
        static DE_PRUEBA: OnceLock<Option<Caratula>> = OnceLock::new();
        let (titulo, artista) = v.split_once('/').unwrap_or((&v, ""));
        let abrir = || std::env::var("DEMO_CARATULA").ok().and_then(|r| std::fs::read(r).ok()).and_then(|b| caratula_de(&b, ""));
        let app = std::env::var("DEMO_REPRODUCTOR").unwrap_or_default();
        return Some(Musica { titulo: titulo.into(), artista: artista.into(), sonando: true, app, caratula: DE_PRUEBA.get_or_init(abrir).clone() });
    }
    ACTUAL.lock().ok()?.clone()
}

/// Una canción inventada, para mostrar en la galería cómo se ve un widget cuando no suena nada.
pub fn de_ejemplo() -> Musica {
    static DIBUJO: OnceLock<Option<Caratula>> = OnceLock::new();
    let dibujar = || {
        let mut l = Lienzo::nuevo(160, 160).ok()?;
        l.degradado(Caja::nueva(0.0, 0.0, 160.0, 160.0), 0.0, Color::nuevo(92, 63, 214, 255), Color::nuevo(255, 128, 104, 255));
        l.disco((112.0, 52.0), 26.0, Color::nuevo(255, 214, 140, 255));
        for (i, y) in [92.0, 112.0, 134.0].into_iter().enumerate() {
            let ola: Vec<(f32, f32)> = (0..=32).map(|x| (x as f32 * 5.0, y + 9.0 * (x as f32 * 0.32 + i as f32 * 1.9).sin())).collect();
            l.area(&ola, 160.0, Color::nuevo(48, 26, 110, 255).al(0.42));
        }
        Some(Caratula { imagen: Arc::new(l.como_imagen()), huella: 1 })
    };
    Musica {
        titulo: crate::idioma::tr("Tu canción").into(),
        artista: crate::idioma::tr("Artista").into(),
        sonando: true,
        app: String::new(),
        caratula: DIBUJO.get_or_init(dibujar).clone(),
    }
}

/// La portada en una medida justa. Se guarda, porque achicarla con cuidado toma su tiempo.
pub fn en_medida(c: &Caratula, ancho: i32, alto: i32) -> Arc<Imagen> {
    static LISTAS: Mutex<Vec<(u64, Arc<Imagen>)>> = Mutex::new(Vec::new());
    let Ok(mut listas) = LISTAS.lock() else { return c.imagen.clone() };
    if let Some(i) = listas.iter().position(|(h, i)| *h == c.huella && (i.ancho, i.alto) == (ancho, alto)) {
        let usada = listas.remove(i); // la última usada queda al final, y las del principio son las que se van
        listas.push(usada.clone());
        return usada.1;
    }
    let nueva = Arc::new(c.imagen.cubrir(ancho.max(1), alto.max(1)));
    if listas.len() >= 8 {
        listas.remove(0);
    }
    listas.push((c.huella, nueva.clone()));
    nueva
}

// ---- El hilo que la sigue ----

/// Lo que se le pide.
struct Encargo {
    /// Hasta cuándo sirve seguir preguntando, si nadie más lo pide.
    hasta: Instant,
    ordenes: Vec<Orden>,
    /// A qué ventana avisar los cambios, y con qué mensaje.
    aviso: (isize, u32),
}

/// Está vacío cuando el hilo no existe.
static ENCARGO: Mutex<Option<Encargo>> = Mutex::new(None);
static HAY_ORDEN: Condvar = Condvar::new();

/// Sigue la música por unos segundos más, y avisa a la ventana si cambia. Con `orden`, la ejecuta.
pub fn consultar(ventana: HWND, mensaje: u32, orden: Option<Orden>) {
    let Ok(mut e) = ENCARGO.lock() else { return };
    let nuevo = e.is_none();
    let aviso = (ventana.0 as isize, mensaje);
    let x = e.get_or_insert_with(|| Encargo { hasta: Instant::now(), ordenes: Vec::new(), aviso });
    (x.hasta, x.aviso) = (Instant::now() + SIN_USO, aviso);
    x.ordenes.extend(orden);
    drop(e);
    if nuevo {
        std::thread::spawn(seguir);
    } else if orden.is_some() {
        HAY_ORDEN.notify_one();
    }
}

fn seguir() {
    // Este hilo aparece y desaparece con el dock, pero lo que Windows prestó la primera vez se vuelve a
    // usar. Con esto queda cargado entre una vez y otra.
    static SIEMPRE: Once = Once::new();
    SIEMPRE.call_once(|| drop(unsafe { CoIncrementMTAUsage() }));
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    // La portada se recuerda de una vez a otra, para que no parpadee al volver a mostrar el dock.
    static RECORDADA: Mutex<Option<Vigilada>> = Mutex::new(None);
    let recordada = RECORDADA.lock().ok().and_then(|mut r| r.take());
    let mut oyente = Oyente { portada: recordada.unwrap_or_else(|| Vigilada::nueva(Some(ajustes::carpeta().join("portada")))), ..Oyente::default() };
    while let Some((ordenes, (ventana, mensaje))) = proximo_encargo(oyente.espera) {
        let publicar = |nueva: Option<&Musica>| {
            let cambio = ACTUAL.lock().is_ok_and(|mut a| std::mem::replace(&mut *a, nueva.cloned()).as_ref() != nueva);
            if cambio {
                let _ = unsafe { PostMessageW(Some(HWND(ventana as _)), mensaje, WPARAM(0), LPARAM(0)) };
            }
        };
        oyente.escuchar(&ordenes, publicar);
    }
    drop(oyente.gestor); // lo que Windows prestó se devuelve antes de despedirse
    if let Ok(mut r) = RECORDADA.lock() {
        *r = Some(oyente.portada);
    }
    unsafe { CoUninitialize() };
}

/// Espera hasta la próxima vuelta, o hasta que llegue una orden. `None` es que ya nadie la necesita.
fn proximo_encargo(espera: Duration) -> Option<(Vec<Orden>, (isize, u32))> {
    let mut e = ENCARGO.lock().ok()?;
    if !espera.is_zero() && e.as_ref()?.ordenes.is_empty() {
        e = HAY_ORDEN.wait_timeout(e, espera).ok()?.0;
    }
    match e.as_mut() {
        Some(x) if x.hasta > Instant::now() || !x.ordenes.is_empty() => Some((std::mem::take(&mut x.ordenes), x.aviso)),
        _ => {
            *e = None;
            None
        }
    }
}

/// Espera una respuesta, pero no para siempre: un reproductor pegado podría no darla nunca.
macro_rules! esperar {
    ($pedido:expr) => {{
        let (pedido, desde, mut pausa) = ($pedido?, Instant::now(), 1);
        while pedido.Status()?.0 == 0 {
            if desde.elapsed() > Duration::from_secs(3) {
                let _ = pedido.Cancel();
                return Err(Error::from_hresult(E_ABORT));
            }
            std::thread::sleep(Duration::from_millis(pausa));
            pausa = (pausa * 2).min(40); // casi siempre responde de inmediato
        }
        pedido.GetResults()
    }};
}

/// Lo que se recuerda entre una vuelta y otra.
#[derive(Default)]
struct Oyente {
    gestor: Option<Sesiones>,
    portada: Vigilada,
    fallas: u32,
    /// Cuánto falta para volver a preguntar.
    espera: Duration,
}

impl Oyente {
    /// Averigua qué suena y lo cuenta con `publicar`. `None` es que no suena nada.
    fn escuchar(&mut self, ordenes: &[Orden], publicar: impl Fn(Option<&Musica>)) {
        let hay = self.leer(ordenes, |m| publicar(Some(m)));
        self.espera = Duration::from_millis(if hay.is_err() || self.portada.por_confirmar() { 350 } else { 1000 });
        self.fallas = if hay.is_err() { self.fallas + 1 } else { 0 };
        if hay.is_err() {
            self.gestor = None;
        }
        // Justo al cambiar de canción puede fallar: no se da por hecho a la primera que no suena nada.
        if matches!(hay, Ok(false)) || self.fallas >= 3 {
            if let Ok(mut a) = AVANCE.lock() {
                *a = None;
            }
            publicar(None);
        }
    }

    /// Devuelve si hay algún reproductor abierto.
    fn leer(&mut self, ordenes: &[Orden], publicar: impl Fn(&Musica)) -> Result<bool> {
        let gestor = match &self.gestor {
            Some(g) => g.clone(),
            None => self.gestor.insert(esperar!(Sesiones::RequestAsync())?).clone(),
        };
        let Some(sesion) = self.elegir(&gestor)? else { return Ok(false) };
        for o in ordenes {
            let _ = ordenar(&sesion, *o); // hay reproductores que no aceptan todas las órdenes: igual se sigue
        }
        if !ordenes.is_empty() {
            std::thread::sleep(Duration::from_millis(250)); // el reproductor tarda en contarlo
        }
        let datos = esperar!(sesion.TryGetMediaPropertiesAsync())?;
        let mut m = Musica {
            titulo: datos.Title()?.to_string(),
            artista: datos.Artist()?.to_string(),
            sonando: suena(&sesion),
            app: sesion.SourceAppUserModelId()?.to_string(),
            caratula: None,
        };
        if let Ok(mut a) = AVANCE.lock() {
            *a = leer_avance(&sesion, m.sonando).ok();
        }
        let cancion = [m.titulo.as_str(), &m.artista].join("\t");
        // Traer la portada puede demorar: el título se cuenta antes.
        m.caratula = self.portada.vigente(&cancion, &m.app, Instant::now());
        publicar(&m);
        let traer = || datos.Thumbnail().and_then(|t| leer_bytes(&t)).ok().filter(|b| !b.is_empty());
        m.caratula = self.portada.al_dia(Instant::now(), traer);
        publicar(&m);
        Ok(true)
    }

    /// Qué reproductor seguir. Puede haber varios abiertos: gana el que está sonando y, si son dos, el
    /// que Windows considera principal. Si ninguno suena, sigue el de antes.
    fn elegir(&self, gestor: &Sesiones) -> Result<Option<Sesion>> {
        let principal = gestor.GetCurrentSession().ok();
        if principal.as_ref().is_some_and(suena) {
            return Ok(principal);
        }
        let todas: Vec<Sesion> = gestor.GetSessions()?.into_iter().collect();
        let el_de_antes = |s: &&Sesion| s.SourceAppUserModelId().is_ok_and(|id| id == self.portada.app.as_str());
        Ok(todas.iter().find(|s| suena(s)).or_else(|| todas.iter().find(el_de_antes)).cloned().or(principal))
    }
}

fn ordenar(s: &Sesion, orden: Orden) -> Result<bool> {
    esperar!(match orden {
        Orden::Anterior => s.TrySkipPreviousAsync(),
        Orden::Pausa => s.TryTogglePlayPauseAsync(),
        Orden::Siguiente => s.TrySkipNextAsync(),
    })
}

fn suena(s: &Sesion) -> bool {
    s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|e| e == Reproduccion::Playing)
}

/// El reproductor informa la posición cada tanto, y también cuándo la informó: el resto se calcula.
fn leer_avance(sesion: &Sesion, sonando: bool) -> Result<Avance> {
    const TICS: f32 = 10_000_000.0; // en un segundo
    let linea = sesion.GetTimelineProperties()?;
    let ahora = unsafe { GetSystemTimeAsFileTime() };
    let ahora = (ahora.dwHighDateTime as i64) << 32 | ahora.dwLowDateTime as i64;
    let hace = (ahora - linea.LastUpdatedTime()?.UniversalTime).clamp(0, 36_000 * TICS as i64);
    let segundos = linea.Position()?.Duration as f32 / TICS + if sonando { hace as f32 / TICS } else { 0.0 };
    Ok(Avance { segundos, largo: linea.EndTime()?.Duration as f32 / TICS, leido: Instant::now(), sonando })
}

// ---- La portada ----

/// La portada de la canción que se está siguiendo.
///
/// Al cambiar de canción, muchos reproductores entregan por un momento la portada de la anterior, o
/// ninguna, y la correcta llega después. Por eso se vuelve a leer varias veces seguidas, y luego solo
/// de vez en cuando.
///
/// También la pueden retirar: Spotify no la entrega si se abre con la canción en pausa. Por eso, una
/// vez confirmada se deja mientras no cambie la canción, y la última queda en un archivo.
#[derive(Default)]
struct Vigilada {
    archivo: Option<PathBuf>,
    cancion: String,
    /// El reproductor que se viene siguiendo.
    app: String,
    /// Cuándo empezó la canción, y cuándo se leyó su portada por última vez.
    desde: Option<Instant>,
    leida: Option<Instant>,
    /// Resumen de lo último que se recibió, aunque no se haya podido abrir.
    recibido: u64,
    /// Cuántas veces seguidas no entregó ninguna.
    vacias: u32,
    caratula: Option<Caratula>,
    /// Ya se confirmó lo que entrega: no es la portada de la canción anterior.
    propia: bool,
}

impl Vigilada {
    /// Por cuánto rato la portada puede ser todavía la de la canción anterior.
    const DUDA: Duration = Duration::from_secs(4);
    /// Cuánto se deja la anterior si la nueva no llega. Sin esto parpadearía en cada cambio.
    const PACIENCIA: Duration = Duration::from_millis(1200);

    fn nueva(archivo: Option<PathBuf>) -> Self {
        Self { archivo, ..Self::default() }
    }

    fn edad(&self, ahora: Instant) -> Duration {
        self.desde.map_or(Duration::ZERO, |d| ahora - d)
    }

    fn por_confirmar(&self) -> bool {
        self.edad(Instant::now()) < Self::DUDA
    }

    /// La que hay que mostrar mientras se pregunta por la de esta canción.
    fn vigente(&mut self, cancion: &str, app: &str, ahora: Instant) -> Option<Caratula> {
        if self.app != app {
            *self = Self { app: app.into(), ..Self::nueva(self.archivo.take()) }; // la de otro reproductor no sirve
        }
        if self.desde.is_none() || self.cancion != cancion {
            (self.cancion, self.desde, self.leida, self.propia) = (cancion.into(), Some(ahora), None, false);
            if self.caratula.is_none() {
                self.caratula = self.guardada();
                self.propia = self.caratula.is_some();
            }
        }
        self.caratula.clone()
    }

    /// La portada de la canción. `traer` se la pide al reproductor, y se llama solo si ya toca.
    fn al_dia(&mut self, ahora: Instant, traer: impl FnOnce() -> Option<Vec<u8>>) -> Option<Caratula> {
        let edad = self.edad(ahora);
        let cada = match edad.as_secs() {
            0..4 => 300,
            4..14 => 1500,
            _ => 20_000,
        };
        // Mientras no entregue ninguna, preguntar otra vez no cuesta casi nada. Y apenas se acaba la duda
        // se lee una vez más, para confirmarla.
        let toca = self.recibido == 0 || (!self.propia && edad >= Self::DUDA);
        if !toca && self.leida.is_some_and(|l| ahora - l < Duration::from_millis(cada)) {
            return self.caratula.clone();
        }
        self.leida = Some(ahora);
        match traer() {
            Some(bytes) => {
                self.vacias = 0;
                let huella = resumir(&bytes);
                if huella != self.recibido {
                    self.recibido = huella;
                    // Si no se puede abrir, mejor sin portada que con la de otra canción.
                    (self.caratula, self.propia) = (caratula_de(&bytes, &self.app), false);
                }
                if edad >= Self::DUDA && !self.propia {
                    self.propia = true;
                    if self.caratula.is_some() {
                        self.guardar(&bytes);
                    }
                }
            }
            None => {
                self.vacias += 1;
                if !self.propia && edad > Self::PACIENCIA && self.vacias >= 2 {
                    (self.caratula, self.recibido) = (None, 0);
                }
            }
        }
        self.caratula.clone()
    }

    /// De quién es la portada. En el archivo va esto, y no el nombre de la canción.
    fn de_quien(&self) -> [u8; 8] {
        resumir([self.app.as_str(), &self.cancion].join("\t").as_bytes()).to_le_bytes()
    }

    fn guardar(&self, bytes: &[u8]) {
        if let Some(archivo) = &self.archivo {
            let _ = std::fs::write(archivo, [&self.de_quien(), bytes].concat());
        }
    }

    fn guardada(&self) -> Option<Caratula> {
        let todo = std::fs::read(self.archivo.as_ref()?).ok()?;
        caratula_de(todo.strip_prefix(&self.de_quien())?, &self.app)
    }
}

fn resumir(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

fn caratula_de(bytes: &[u8], app: &str) -> Option<Caratula> {
    let i = sobre_un_color(sin_margen(imagenes::de_bytes(bytes)?, app))?;
    // No hace falta guardarla más grande de lo que se va a mostrar.
    let menor = i.ancho.min(i.alto);
    let imagen = if menor > LADO { i.cubrir(i.ancho * LADO / menor, i.alto * LADO / menor) } else { i };
    Some(Caratula { imagen: Arc::new(imagen), huella: resumir(bytes) })
}

fn leer_bytes(referencia: &IRandomAccessStreamReference) -> Result<Vec<u8>> {
    const TOPE: u64 = 8 << 20;
    let flujo = esperar!(referencia.OpenReadAsync())?;
    let largo = flujo.Size()?.min(TOPE) as u32;
    let lector = DataReader::CreateDataReader(&flujo)?;
    let leidos = esperar!(lector.LoadAsync(largo))?;
    let mut bytes = vec![0u8; leidos as usize];
    lector.ReadBytes(&mut bytes)?;
    let _ = lector.Close();
    Ok(bytes)
}

/// Una portada con partes transparentes se ve sobre un color parejo. Si es casi toda transparente, es solo
/// un relleno: como si no hubiera.
fn sobre_un_color(mut i: Imagen) -> Option<Imagen> {
    let visibles = i.px.iter().filter(|p| **p >> 24 > 128).count();
    // Un logo oscuro no se distinguiría en un fondo oscuro.
    let es_logo = visibles * 4 < i.px.len() * 3;
    let fondo = if es_logo && iconos::placa_para(&i) == Some(iconos::PLACA) { 236 } else { 28 };
    for p in i.px.iter_mut().filter(|p| **p >> 24 < 255) {
        let falta = (255 - (*p >> 24)) * fondo / 255;
        *p = 0xFF00_0000 | (*p & 0x00FF_FFFF).saturating_add(falta << 16 | falta << 8 | falta) & 0x00FF_FFFF;
    }
    (visibles * 100 > i.px.len() * 15).then_some(i)
}

/// Spotify entrega la portada con un margen a los lados y su logo abajo: se deja solo la portada. Otros
/// mandan un logo suelto con mucho aire alrededor, y se vería diminuto.
fn sin_margen(i: Imagen, app: &str) -> Imagen {
    if i.ancho.min(i.alto) < 28 {
        return i; // tan chica no trae margen: algunos mandan un punto como relleno
    }
    let punto = |x: i32, y: i32| i.px[(y * i.ancho + x) as usize];
    let medio = i.alto / 2;
    let base = punto(0, medio);
    let vacio = base >> 24 < 16;
    // El margen puede venir transparente o pintado. Se reconoce porque sigue igual al lado del logo.
    if i.ancho == i.alto && (vacio || app.to_lowercase().contains("spotify")) {
        let igual = |p: u32| if vacio { p >> 24 < 16 } else { (0..3).all(|k| (p >> (k * 8) & 255).abs_diff(base >> (k * 8) & 255) < 10) };
        let m = (0..i.ancho).take_while(|x| igual(punto(*x, medio))).count() as i32;
        let abajo = i.alto - m;
        let en_el_borde = |x: i32| igual(punto(x, abajo)) && igual(punto(i.ancho - 1 - x, abajo));
        // Arriba no lleva: si también hay, es una portada con su propio marco.
        let sin_marco = !igual(punto(i.ancho / 2, 2));
        if sin_marco && (i.ancho / 14..i.ancho / 6).contains(&m) && [0, m / 2, m, m + 3].into_iter().all(en_el_borde) {
            let lado = i.ancho - 2 * m;
            return i.recortar(m, 0, lado, lado);
        }
    }
    let (x, y, w, h) = i.contenido();
    if !vacio || w < 1 || h < 1 {
        return i;
    }
    // Una vertical, con los lados vacíos.
    if h * 25 >= i.alto * 24 {
        return i.recortar(x, y, w, h);
    }
    const PARTE: f32 = 0.72;
    let lado = (w.max(h) as f32 / PARTE).round() as i32;
    if lado < i.ancho.max(i.alto) { iconos::centrar(&i.recortar(x, y, w, h), lado, PARTE) } else { i }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;

    #[test]
    fn deja_solo_la_caratula() {
        // Las medidas de Spotify: 300 por lado, la carátula de 234 arriba y, abajo, su logo.
        let hoja = |dentro: &dyn Fn(i32, i32) -> bool| {
            let px = (0..90_000).map(|n| if dentro(n % 300, n / 300) { 0xFF00_0000 | n as u32 } else { 0 }).collect();
            Imagen { ancho: 300, alto: 300, px }
        };
        let i = sin_margen(hoja(&|x, y| (33..267).contains(&x) && y < 234 || (110..190).contains(&x) && (250..280).contains(&y)), "");
        assert_eq!((i.ancho, i.alto, i.px[0] & 0xF_FFFF, i.px[234 * 234 - 1] & 0xF_FFFF), (234, 234, 33, 233 * 300 + 266));
        // Un logo suelto queda entero y más grande, y una vertical pierde solo los lados.
        let i = sin_margen(hoja(&|x, y| (100..200).contains(&x) && (120..180).contains(&y)), "");
        assert_eq!((i.ancho, i.alto, i.contenido()), (139, 139, (19, 39, 100, 60)));
        let i = sin_margen(hoja(&|x, _| (60..240).contains(&x)), "");
        assert_eq!((i.ancho, i.alto), (180, 300));
        // Con poco aire queda como venía.
        let casi = hoja(&|x, y| (30..270).contains(&x) && (30..270).contains(&y));
        assert_eq!(sin_margen(casi.clone(), ""), casi);
        let entera = Imagen { ancho: 4, alto: 3, px: vec![0xFFFF_FFFF; 12] };
        assert_eq!(sin_margen(entera.clone(), ""), entera);
    }

    #[test]
    fn las_transparentes_no_dejan_la_tarjeta_vacia() {
        let i = |px: Vec<u32>| Imagen { ancho: 10, alto: 1, px };
        assert_eq!(sobre_un_color(i(vec![0; 10])), None);
        assert_eq!(sobre_un_color(i([vec![0; 9], vec![0xFFFF_FFFF]].concat())), None);
        let mitad = sobre_un_color(i([vec![0; 5], vec![0xFF20_6090; 4], vec![0x8080_0000]].concat())).unwrap();
        assert_eq!((mitad.px[0], mitad.px[5], mitad.px[9]), (0xFF1C_1C1C, 0xFF20_6090, 0xFF8D_0D0D));
        // Uno casi negro va sobre un fondo claro, pero no la portada oscura a la que le falta un borde.
        let negro = |vacios| sobre_un_color(i([vec![0; vacios], vec![0xFF08_0808; 10 - vacios]].concat())).unwrap().px[0];
        assert_eq!((negro(6), negro(1)), (0xFFEC_ECEC, 0xFF1C_1C1C));
    }

    #[test]
    fn aguanta_portadas_de_cualquier_medida() {
        for (ancho, alto) in [1, 2, 3, 5, 27, 28, 29, 40].into_iter().flat_map(|a| [1, 2, 3, 27, 28, 33, 64].map(|b| (a, b))) {
            for color in [0, 0xFF00_0000, 0xFFFF_FFFF, 0x1010_1010] {
                let i = Imagen { ancho, alto, px: vec![color; (ancho * alto) as usize] };
                for app in ["Spotify.exe", "Chrome"] {
                    let r = sin_margen(i.clone(), app);
                    assert_eq!(r.px.len(), (r.ancho * r.alto) as usize, "{ancho}x{alto}");
                }
            }
        }
    }

    #[test]
    fn reconoce_el_margen_pintado_de_spotify() {
        // Como la entrega Spotify: 300 de lado, la portada de 234 arriba y su logo al centro de lo que queda.
        let px = |x: i32, y: i32| match (x, y) {
            (33..267, 0..234) => 0xFF20_8040 + (x as u32 % 50),
            (110..190, 245..280) => 0xFF1D_B954,
            _ => 0xFF00_0000,
        };
        let i = Imagen { ancho: 300, alto: 300, px: (0..90_000).map(|n| px(n % 300, n / 300)).collect() };
        let r = sin_margen(i.clone(), "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify");
        assert_eq!((r.ancho, r.alto, r.px[0]), (234, 234, 0xFF20_8040 + 33));
        assert_eq!(sin_margen(i, "Chrome").ancho, 300, "en otros puede ser parte del dibujo");
        // Una portada con su propio borde liso no se corta.
        let px = |x: i32, y: i32| if (30..270).contains(&x) && (30..270).contains(&y) { 0xFFAA_3311 } else { 0xFFFF_FFFF };
        let propia = Imagen { ancho: 300, alto: 300, px: (0..90_000).map(|n| px(n % 300, n / 300)).collect() };
        assert_eq!(sin_margen(propia, "Spotify.exe").ancho, 300);
    }

    /// Un BMP de un solo color, que hace de portada.
    fn bmp(color: [u8; 3]) -> Vec<u8> {
        let mut b = b"BM\x46\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0\x02\0\0\0\x02\0\0\0\x01\0\x18\0\0\0\0\0\x10\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0".to_vec();
        for _ in 0..2 {
            b.extend(color.iter().chain(&color).chain(&[0, 0]));
        }
        b
    }

    fn pedir(v: &mut Vigilada, cancion: &str, app: &str, ahora: Instant, traer: impl FnOnce() -> Option<Vec<u8>>) -> Option<Caratula> {
        v.vigente(cancion, app, ahora);
        v.al_dia(ahora, traer)
    }

    #[test]
    fn no_se_queda_con_la_portada_anterior() {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let (roja, azul) = (bmp([0, 0, 255]), bmp([255, 0, 0]));
        let t0 = Instant::now();
        let en = |ms: u64| t0 + Duration::from_millis(ms);
        let color = |c: Option<Caratula>| c.map(|c| c.imagen.px[0]);
        let (rojo, celeste) = (Some(0xFFFF_0000), Some(0xFF00_00FF));
        let mut v = Vigilada::default();
        assert_eq!(color(pedir(&mut v, "uno", "app", en(0), || Some(roja.clone()))), rojo);

        // Cambia la canción, pero el reproductor todavía entrega la portada de antes.
        assert_eq!(color(pedir(&mut v, "dos", "app", en(60_000), || Some(roja.clone()))), rojo);
        assert_eq!(color(pedir(&mut v, "dos", "app", en(60_400), || Some(azul.clone()))), celeste, "llegó la suya");
        // Más tarde no se pide a cada rato.
        assert_eq!(color(pedir(&mut v, "dos", "app", en(75_000), || Some(azul.clone()))), celeste);
        assert_eq!(color(pedir(&mut v, "dos", "app", en(76_000), || panic!("no tocaba"))), celeste);

        // La siguiente no tiene portada: la anterior se va, pero no de inmediato.
        assert_eq!(color(pedir(&mut v, "tres", "app", en(90_000), || None)), celeste);
        assert_eq!(color(pedir(&mut v, "tres", "app", en(91_500), || None)), None);
        // Y si aparece después, se muestra.
        assert_eq!(color(pedir(&mut v, "tres", "app", en(99_000), || Some(roja.clone()))), rojo);

        // Una falla suelta no la borra.
        assert_eq!(color(pedir(&mut v, "tres", "app", en(140_000), || None)), rojo);
        // De otro reproductor no sirve ni por un momento.
        assert_eq!(color(pedir(&mut v, "cuatro", "otra", en(141_000), || None)), None);
        // Algo que no se puede abrir tampoco deja la de otra canción.
        assert_eq!(color(pedir(&mut v, "cinco", "otra", en(150_000), || Some(azul.clone()))), celeste);
        assert_eq!(color(pedir(&mut v, "seis", "otra", en(160_000), || Some(b"nada".to_vec()))), None);
    }

    #[test]
    fn recuerda_la_portada_cuando_la_retiran() {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let (roja, azul) = (bmp([0, 0, 255]), bmp([255, 0, 0]));
        let archivo = std::env::temp_dir().join(format!("portada de prueba {}", std::process::id()));
        let t0 = Instant::now();
        let en = |ms: u64| t0 + Duration::from_millis(ms);
        let color = |c: Option<Caratula>| c.map(|c| c.imagen.px[0]);
        let (rojo, celeste) = (Some(0xFFFF_0000), Some(0xFF00_00FF));

        let mut v = Vigilada::nueva(Some(archivo.clone()));
        pedir(&mut v, "uno", "app", en(0), || Some(roja.clone()));
        assert!(!archivo.exists(), "recién empieza: todavía podría ser la de la canción anterior");
        pedir(&mut v, "uno", "app", en(5_000), || Some(roja.clone()));
        // Se confirmó, y al pausar el reproductor la retira.
        for ms in [30_000, 60_000, 90_000] {
            assert_eq!(color(pedir(&mut v, "uno", "app", en(ms), || None)), rojo);
        }

        // Al volver a abrir todo, la canción sigue en pausa y sin portada: se usa la guardada.
        let mut v = Vigilada::nueva(Some(archivo.clone()));
        assert_eq!(color(v.vigente("uno", "app", en(0))), rojo);
        assert_eq!(color(pedir(&mut v, "uno", "app", en(9_000), || None)), rojo);
        // Pero no le sirve a otra canción, ni a otro reproductor.
        assert_eq!(color(Vigilada::nueva(Some(archivo.clone())).vigente("dos", "app", en(0))), None);
        assert_eq!(color(Vigilada::nueva(Some(archivo.clone())).vigente("uno", "otra", en(0))), None);
        // Y si el reproductor entrega una, gana la que entrega.
        assert_eq!(color(pedir(&mut v, "uno", "app", en(9_700), || Some(azul.clone()))), celeste);
        let _ = std::fs::remove_file(archivo);
    }

    #[test]
    fn guarda_la_portada_en_cada_medida() {
        let c = Caratula { imagen: Arc::new(Imagen { ancho: 40, alto: 20, px: vec![0xFF11_2233; 800] }), huella: 99 };
        let (a, b) = (en_medida(&c, 10, 10), en_medida(&c, 10, 10));
        assert!(Arc::ptr_eq(&a, &b) && (a.ancho, a.alto) == (10, 10));
        for lado in 11..30 {
            en_medida(&c, lado, lado);
        }
        assert!(!Arc::ptr_eq(&a, &en_medida(&c, 10, 10)), "las que no se usan se olvidan");
    }
}
