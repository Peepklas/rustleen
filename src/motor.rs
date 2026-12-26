// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! El proceso del fondo: dibuja detrás de los íconos y se detiene cuando nadie lo ve.
//!
//! Va aparte de las barras para no cargarles la tarjeta de video. Existe solo mientras hay
//! un fondo animado o un video puesto.

use crate::ajustes::{self, Ajustes, Num, Si};
use crate::escritorio;
use crate::fondos::{self, CLASE_MOTOR, Efecto, Fondo, WM_RELEER};
use crate::gpu::{Cadena, Datos, Gpu};
use crate::ventana_activa;
use crate::video::Video;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR, ValidateRect};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia, eRender};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, Result, w};

const CLASE_PANTALLA: PCWSTR = w!("RustleenPantalla");
/// 30 imágenes por segundo: estos fondos se mueven lento, y el doble gastaría el doble.
const CUADRO: Duration = Duration::from_millis(33);
/// Si dibuja el procesador, porque no hay tarjeta de video: menos veces, y con menos puntos.
const CUADRO_EMULADO: Duration = Duration::from_millis(100);
const LINEAS_EMULADO: f32 = 270.0;
/// Cada cuánto se revisa si algo tapa el fondo.
const REVISION: Duration = Duration::from_millis(500);
/// Cuántas veces se vuelve a armar todo si algo falla, y en cuánto tiempo.
const INTENTOS: usize = 5;
const PLAZO: Duration = Duration::from_secs(120);
/// Si las barras no están en tantas revisiones seguidas, es que las cerraron a la fuerza: el fondo se va
/// también. Se cuentan las revisiones y no el tiempo, que sigue corriendo mientras el equipo duerme.
const SIN_BARRAS: u32 = 40;
/// Cada cuánto se busca de nuevo el escritorio, si el Explorador todavía no lo tiene listo.
const SIN_ESCRITORIO: Duration = Duration::from_secs(2);

struct Pantalla {
    ventana: HWND,
    monitor: RECT,
    cadena: Cadena,
    tapada: bool,
}

struct Motor {
    instancia: HINSTANCE,
    ajustes: Ajustes,
    gpu: Gpu,
    pantallas: Vec<Pantalla>,
    video: Option<Video>,
    medidor: Option<IAudioMeterInformation>,
    tiempo: f32,
    musica: f32,
    /// Lo más fuerte que ha sonado hace poco, para que dé lo mismo el volumen.
    maximo: f32,
    anterior: Instant,
    revisado: Instant,
    /// Alcanzó a mostrar el fondo que está puesto: si después falla, no es por culpa de ese fondo.
    anduvo: bool,
    /// En cuántas revisiones seguidas no han estado las barras.
    sin_barras: u32,
    /// Desde cuándo se está sin el escritorio, y cuántas veces se ha buscado.
    sin_escritorio: Option<(Instant, u32)>,
}

/// Por qué se dejó de dibujar.
#[derive(PartialEq)]
enum Fin {
    /// Lo pidieron, o ya no están las barras.
    Cerrar,
    /// Se eligió un fondo que no se dibuja aquí.
    OtroFondo,
}

/// Corre hasta que las barras lo cierran o se elige otro tipo de fondo.
///
/// La tarjeta de video se reinicia al actualizar su controlador, y en un notebook al pasar de una
/// tarjeta a la otra. No es culpa del fondo, así que se arma todo de nuevo antes de rendirse.
pub fn correr() -> Result<()> {
    unsafe {
        // Si se cambió de fondo y se volvió enseguida, el anterior todavía se está cerrando.
        let mut unico = CreateMutexW(None, false, w!("Local\\RustleenFondo"))?;
        for intento in 0.. {
            if GetLastError() != ERROR_ALREADY_EXISTS {
                break;
            }
            if intento == 50 || fondos::motor_abierto() {
                return Ok(());
            }
            let _ = CloseHandle(unico);
            std::thread::sleep(Duration::from_millis(100));
            unico = CreateMutexW(None, false, w!("Local\\RustleenFondo"))?;
        }
        let instancia: HINSTANCE = GetModuleHandleW(None)?.into();
        for clase in [CLASE_MOTOR, CLASE_PANTALLA] {
            let c = WNDCLASSW { lpfnWndProc: Some(recibir), hInstance: instancia, lpszClassName: clase, ..Default::default() };
            RegisterClassW(&c);
        }
        let mut control = abrir_control(instancia)?;
        let r = mostrar(instancia, &mut control);
        // Se deja el lugar libre de inmediato: si falló, después de esto se muestra un aviso, y mientras esté a la
        // vista se puede elegir otro fondo.
        cerrar_control(control);
        let _ = CloseHandle(unico);
        r
    }
}

/// Una ventana invisible para recibir los avisos de las barras y de Windows. Mientras exista, las barras
/// le avisan a ella en vez de abrir otro proceso.
fn abrir_control(instancia: HINSTANCE) -> Result<HWND> {
    unsafe { CreateWindowExW(WS_EX_TOOLWINDOW, CLASE_MOTOR, w!("Fondo de RUSTLEEN"), WS_POPUP, 0, 0, 0, 0, None, None, Some(instancia), None) }
}

fn cerrar_control(v: HWND) {
    unsafe {
        let _ = DestroyWindow(v);
        while PeekMessageW(&mut MSG::default(), None, 0, 0, PM_REMOVE).as_bool() {} // también el de terminar
    }
}

fn mostrar(instancia: HINSTANCE, control: &mut HWND) -> Result<()> {
    let (mut fallas, mut bueno) = (Vec::new(), None);
    loop {
        let error = match Motor::nuevo(instancia) {
            Ok(mut m) => match m.andar() {
                Ok(fin) => {
                    m.cerrar();
                    if fin == Fin::Cerrar {
                        return Ok(());
                    }
                    // Si justo ahora se eligió un fondo de nuevo, el aviso le llegó a una ventana que se estaba yendo:
                    // por eso, después de cerrarla, se mira otra vez.
                    cerrar_control(*control);
                    if !ajustes::solo_ajustes().is_some_and(|a| a.fondo.usa_motor()) {
                        return Ok(());
                    }
                    *control = abrir_control(instancia)?;
                    continue;
                }
                Err(e) => {
                    if m.anduvo {
                        bueno = Some(m.ajustes.fondo.clone());
                    }
                    m.quitar_pantallas();
                    e
                }
            },
            Err(e) => e,
        };
        fallas.retain(|f: &Instant| f.elapsed() < PLAZO);
        fallas.push(Instant::now());
        // Uno que nunca se alcanzó a ver no va a andar por insistir: es mejor decirlo de inmediato.
        let puesto = ajustes::solo_ajustes().map(|a| a.fondo);
        if fallas.len() > INTENTOS || !(puesto == bueno || puesto.as_ref().is_some_and(falta_el_archivo)) {
            return Err(error);
        }
        if !esperar(Duration::from_secs(fallas.len() as u64)) {
            return Ok(());
        }
    }
}

/// Un video en un disco externo o de red puede tardar en aparecer cuando recién parte Windows.
fn falta_el_archivo(f: &Fondo) -> bool {
    matches!(f, Fondo::Video(ruta) if !std::path::Path::new(ruta).exists())
}

/// Espera sin dejar de atender a Windows. Devuelve `false` si en ese rato pidieron cerrar.
fn esperar(cuanto: Duration) -> bool {
    let hasta = Instant::now() + cuanto;
    loop {
        let falta = hasta.saturating_duration_since(Instant::now());
        if falta.is_zero() {
            return true;
        }
        unsafe {
            MsgWaitForMultipleObjects(None, false, falta.as_millis().max(1) as u32, QS_ALLINPUT);
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT {
                    return false;
                }
                DispatchMessageW(&m);
            }
        }
    }
}

const WM_REHACER: u32 = WM_APP + 2;

unsafe extern "system" fn recibir(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let mut clase = [0u16; 32];
        let n = GetClassNameW(v, &mut clase) as usize;
        let de_control = clase[..n] == *CLASE_MOTOR.as_wide();
        match msg {
            WM_CLOSE if de_control => drop(DestroyWindow(v)),
            WM_DESTROY if de_control => PostQuitMessage(0),
            WM_DISPLAYCHANGE if de_control => drop(PostMessageW(None, WM_REHACER, WPARAM(0), LPARAM(0))),
            _ if de_control && msg == RegisterWindowMessageW(w!("TaskbarCreated")) => {
                drop(PostMessageW(None, WM_REHACER, WPARAM(0), LPARAM(0)));
            }
            WM_RELEER if de_control => drop(PostMessageW(None, WM_RELEER, WPARAM(0), LPARAM(0))),
            WM_PAINT if !de_control => {
                let _ = ValidateRect(Some(v), None);
            }
            WM_ERASEBKGND => return LRESULT(1),
            _ => return DefWindowProcW(v, msg, wp, lp),
        }
        LRESULT(0)
    }
}

impl Motor {
    fn nuevo(instancia: HINSTANCE) -> Result<Self> {
        let mut m = Self {
            ajustes: ajustes::solo_ajustes().unwrap_or_default(),
            gpu: Gpu::nueva()?,
            instancia,
            pantallas: Vec::new(),
            video: None,
            medidor: medidor().ok(),
            tiempo: 40.0,
            musica: 0.0,
            maximo: 0.0,
            anterior: Instant::now(),
            revisado: Instant::now(),
            anduvo: false,
            sin_barras: 0,
            sin_escritorio: None,
        };
        // Si alcanzaron a elegir otro tipo de fondo mientras este proceso se abría, no hay nada que mostrar.
        if m.ajustes.fondo.usa_motor() {
            m.abrir_video()?;
            m.crear_pantallas()?;
        }
        Ok(m)
    }

    /// Dibuja hasta que ya no haga falta.
    fn andar(&mut self) -> Result<Fin> {
        if !self.ajustes.fondo.usa_motor() {
            return Ok(Fin::OtroFondo);
        }
        let mut proximo = Instant::now();
        loop {
            let mut m = MSG::default();
            while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
                match m.message {
                    WM_QUIT => return Ok(Fin::Cerrar),
                    WM_RELEER => {
                        if !self.releer()? {
                            return Ok(Fin::OtroFondo);
                        }
                        proximo = Instant::now();
                    }
                    WM_REHACER => {
                        // Cambiaron los monitores o se reinició el Explorador: se espera a que se calme. Lo que
                        // llegue mientras tanto se pierde, así que también se leen los ajustes de nuevo.
                        if !esperar(Duration::from_millis(1200)) {
                            return Ok(Fin::Cerrar);
                        }
                        if !self.releer()? {
                            return Ok(Fin::OtroFondo);
                        }
                        self.crear_pantallas()?;
                        proximo = Instant::now();
                    }
                    _ => {
                        unsafe { DispatchMessageW(&m) };
                    }
                }
            }
            // A veces despierta por un mensaje y todavía no toca dibujar, como al mover el mouse sobre el fondo.
            let falta = proximo.saturating_duration_since(Instant::now());
            if !falta.is_zero() {
                unsafe { MsgWaitForMultipleObjects(None, false, falta.as_millis().max(1) as u32, QS_ALLINPUT) };
                continue;
            }
            if self.sin_barras > SIN_BARRAS {
                return Ok(Fin::Cerrar);
            }
            if let Some((cuando, veces)) = self.sin_escritorio
                && veces < 30
                && cuando.elapsed() > SIN_ESCRITORIO
            {
                self.sin_escritorio = Some((Instant::now(), veces + 1));
                if escritorio::buscar().is_ok() {
                    self.crear_pantallas()?;
                }
            }
            let activo = self.vuelta()?;
            let cuadro = if self.gpu.emulada { CUADRO_EMULADO } else { CUADRO };
            let espera = if activo { cuadro.mul_f32(lento()) } else { REVISION };
            proximo = (proximo + espera).max(Instant::now());
        }
    }

    fn cerrar(mut self) {
        self.quitar_pantallas();
        escritorio::redibujar();
    }

    fn quitar_pantallas(&mut self) {
        for p in self.pantallas.drain(..) {
            drop(p.cadena);
            let _ = unsafe { DestroyWindow(p.ventana) };
        }
    }

    /// Lee los ajustes de nuevo. Devuelve `false` si ya no hay nada que dibujar.
    fn releer(&mut self) -> Result<bool> {
        let nuevos = ajustes::solo_ajustes().unwrap_or_default();
        let otro_video = nuevos.fondo != self.ajustes.fondo || nuevos.si(Si::FondoConSonido) != self.ajustes.si(Si::FondoConSonido);
        self.anduvo &= nuevos.fondo == self.ajustes.fondo;
        self.ajustes = nuevos;
        if !self.ajustes.fondo.usa_motor() {
            return Ok(false);
        }
        if otro_video {
            self.abrir_video()?;
        }
        for p in &mut self.pantallas {
            let (ancho, alto) = medida(p.monitor, &self.ajustes.fondo, self.gpu.emulada);
            if (ancho, alto) != (p.cadena.ancho, p.cadena.alto) {
                p.cadena = self.gpu.cadena(p.ventana, ancho, alto)?;
            }
        }
        Ok(true)
    }

    fn abrir_video(&mut self) -> Result<()> {
        self.video = None;
        if let Fondo::Video(ruta) = &self.ajustes.fondo {
            self.video = Some(Video::abrir(&self.gpu, ruta, self.ajustes.si(Si::FondoConSonido))?);
        }
        Ok(())
    }

    /// Una ventana por monitor, detrás de los íconos.
    fn crear_pantallas(&mut self) -> Result<()> {
        self.quitar_pantallas();
        let lugar = escritorio::buscar();
        let mut falta = lugar.is_err();
        for monitor in monitores() {
            let (w, h) = (monitor.right - monitor.left, monitor.bottom - monitor.top);
            unsafe {
                let por_capas = lugar.as_ref().is_ok_and(|l| l.por_capas());
                let estilo = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | if por_capas { WS_EX_LAYERED } else { WINDOW_EX_STYLE(0) };
                let ventana =
                    CreateWindowExW(estilo, CLASE_PANTALLA, w!("Fondo"), WS_POPUP, monitor.left, monitor.top, w, h, None, None, Some(self.instancia), None)?;
                if por_capas {
                    SetLayeredWindowAttributes(ventana, COLORREF(0), 255, LWA_ALPHA)?;
                }
                if !lugar.as_ref().is_ok_and(|l| l.poner(ventana, monitor).is_ok()) {
                    // Sin escritorio (en las pruebas, o mientras el Explorador se abre): al fondo de todas las ventanas.
                    SetWindowPos(ventana, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW)?;
                    falta = true;
                }
                let (ancho, alto) = medida(monitor, &self.ajustes.fondo, self.gpu.emulada);
                let cadena = self.gpu.cadena(ventana, ancho, alto)?;
                self.pantallas.push(Pantalla { ventana, monitor, cadena, tapada: false });
            }
        }
        self.sin_escritorio = if falta { self.sin_escritorio.or(Some((Instant::now(), 0))) } else { None };
        Ok(())
    }

    /// Dibuja lo que toque. Devuelve si hay que seguir pronto o se puede descansar.
    fn vuelta(&mut self) -> Result<bool> {
        let ahora = Instant::now();
        let pasaron = (ahora - self.anterior).as_secs_f32().min(0.15 * lento()) / lento();
        self.anterior = ahora;
        if self.revisado.elapsed() >= REVISION || self.pantallas.iter().all(|p| p.tapada) {
            self.revisado = ahora;
            self.revisar();
        }
        let a_la_vista = self.pantallas.iter().any(|p| !p.tapada);
        if let Some(v) = &mut self.video {
            v.pausar(!a_la_vista);
            if v.fallo() {
                return Err(E_FAIL.into());
            }
        }
        if !a_la_vista {
            return Ok(false);
        }
        if let Some(v) = &mut self.video {
            if v.hay_cuadro() {
                for p in self.pantallas.iter().filter(|p| !p.tapada) {
                    v.copiar(&p.cadena)?;
                    self.gpu.mostrar(&p.cadena)?;
                }
                self.anduvo = true;
            }
            return Ok(true);
        }
        let Fondo::Animado(efecto) = self.ajustes.fondo else { return Ok(false) };
        self.escuchar(pasaron);
        self.tiempo += pasaron * self.ajustes.num(Num::Velocidad) / 100.0;
        let colores = fondos::colores(efecto, &self.ajustes).map(|c| [c.r, c.g, c.b, c.a].map(|n| n as f32 / 255.0));
        for p in self.pantallas.iter().filter(|p| !p.tapada) {
            self.gpu.dibujar(&p.cadena, efecto, &Datos::nuevos(&p.cadena, self.tiempo, self.musica, colores))?;
            self.gpu.mostrar(&p.cadena)?;
        }
        self.anduvo = true;
        #[cfg(feature = "demo")]
        if std::fs::remove_file("C:\\falla_del_video").is_ok() {
            return Err(E_FAIL.into());
        }
        Ok(true)
    }

    /// Qué monitores tienen el fondo tapado. Con batería, si así se eligió, cuentan todos.
    fn revisar(&mut self) {
        let hay_barras = unsafe { FindWindowW(crate::CLASE_CONTROL, None) }.is_ok();
        self.sin_barras = if hay_barras { 0 } else { self.sin_barras + 1 };
        let sin_enchufe = self.ajustes.si(Si::PausarBateria) && con_bateria();
        let bloqueado = unsafe { GetForegroundWindow() }.is_invalid() && unsafe { GetCursorPos(&mut POINT::default()) }.is_err();
        let ventanas = if self.ajustes.si(Si::PausarTapado) { ventana_activa::grandes() } else { Vec::new() };
        for p in &mut self.pantallas {
            p.tapada = sin_enchufe || bloqueado || ventanas.iter().any(|(_, r)| ventana_activa::cubre(r, &p.monitor));
        }
    }

    /// Sigue el volumen de lo que suena: sube rápido y baja suave.
    fn escuchar(&mut self, pasaron: f32) {
        let mut pico = 0.0;
        if self.ajustes.si(Si::FondoConMusica)
            && let Some(m) = &self.medidor
        {
            pico = unsafe { m.GetPeakValue() }.unwrap_or(0.0);
        }
        self.maximo = (self.maximo * (1.0 - 0.04 * pasaron)).max(pico);
        let meta = if self.maximo > 0.004 { (pico / self.maximo).powf(1.6) } else { 0.0 };
        let rapidez = if meta > self.musica { 16.0 } else { 3.2 };
        self.musica += (meta - self.musica) * (rapidez * pasaron).min(1.0);
    }
}

/// Cuántas veces más lento va todo. Es 1, salvo al grabar una demostración donde no hay tarjeta de video.
fn lento() -> f32 {
    #[cfg(feature = "demo")]
    if let Some(n) = std::env::var("DEMO_LENTO").ok().and_then(|n| n.parse().ok()) {
        return n;
    }
    1.0
}

/// De qué tamaño se dibuja un fondo en ese monitor. Los que son puras manchas suaves se ven igual dibujados más chicos,
/// y en una pantalla muy fina a ninguno le hacen falta todos los puntos: así la tarjeta de video trabaja mucho menos.
fn medida(m: RECT, f: &Fondo, emulada: bool) -> (u32, u32) {
    let (ancho, alto) = (m.right - m.left, m.bottom - m.top);
    let (parte, lineas) = match f {
        Fondo::Animado(Efecto::Aurora | Efecto::Nebulosa) => (0.6, 900.0),
        Fondo::Animado(Efecto::Burbujas) => (0.75, 1080.0),
        Fondo::Animado(Efecto::Viaje) => (0.85, 1200.0),
        Fondo::Animado(Efecto::Olas | Efecto::Neon) => (1.0, 1440.0),
        _ => (1.0, f32::MAX),
    };
    let lineas = if emulada { LINEAS_EMULADO } else { lineas };
    let parte = f32::min(parte, lineas / alto.max(1) as f32);
    let achicar = |n: i32| ((n as f32 * parte) as u32).max(16);
    (achicar(ancho), achicar(alto))
}

fn medidor() -> Result<IAudioMeterInformation> {
    unsafe {
        let lista: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        lista.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)
    }
}

fn con_bateria() -> bool {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.ACLineStatus == 0
}

fn monitores() -> Vec<RECT> {
    unsafe extern "system" fn anotar(_: HMONITOR, _: HDC, r: *mut RECT, lista: LPARAM) -> BOOL {
        unsafe { (*(lista.0 as *mut Vec<RECT>)).push(*r) };
        true.into()
    }
    let mut lista: Vec<RECT> = Vec::new();
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(anotar), LPARAM(&raw mut lista as isize)) };
    lista
}
