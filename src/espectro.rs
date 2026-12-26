// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! El sonido que está saliendo, repartido de graves a agudos, para los widgets que se mueven con la música.
//!
//! Escucha la salida de audio de Windows (no el micrófono) y no guarda nada. El hilo existe solo
//! mientras un widget lo esté pidiendo.

use std::f32::consts::PI;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::core::Result;

pub const BANDAS: usize = 40;
/// Cuántas muestras se miran cada vez. Debe ser potencia de 2.
const MUESTRAS: usize = 2048;
/// Si nadie pregunta en este tiempo, el hilo termina.
const SIN_USO: u64 = 2500;

static NIVELES: Mutex<[f32; BANDAS]> = Mutex::new([0.0; BANDAS]);
static PEDIDO: AtomicU64 = AtomicU64::new(0);
static ANDANDO: AtomicBool = AtomicBool::new(false);

/// Los niveles de ahora, de 0 a 1.
pub fn niveles() -> [f32; BANDAS] {
    let ahora = unsafe { GetTickCount64() };
    #[cfg(feature = "demo")]
    if std::env::var_os("DEMO_MUSICA").is_some() {
        let t = ahora as f32 / 1000.0;
        return std::array::from_fn(|i| {
            (0.5 + 0.5 * (t * 3.0 + i as f32 * 0.7).sin()) * (0.9 - 0.012 * i as f32) * (0.6 + 0.4 * (t * 1.3 + i as f32 * 2.1).sin())
        });
    }
    PEDIDO.store(ahora, Ordering::Relaxed);
    if !ANDANDO.swap(true, Ordering::Relaxed) {
        std::thread::spawn(|| {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            // Si cambia el parlante, la escucha falla y se empieza de nuevo con el que quedó.
            while en_uso() {
                let _ = escuchar();
                std::thread::sleep(Duration::from_millis(600));
            }
            unsafe { CoUninitialize() };
            ANDANDO.store(false, Ordering::Relaxed);
        });
    }
    NIVELES.lock().map_or([0.0; BANDAS], |n| *n)
}

fn en_uso() -> bool {
    unsafe { GetTickCount64() }.saturating_sub(PEDIDO.load(Ordering::Relaxed)) < SIN_USO
}

fn escuchar() -> Result<()> {
    unsafe {
        let lista: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let cliente: IAudioClient = lista.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)?;
        let forma = cliente.GetMixFormat()?;
        let (canales, por_segundo, bits) = ((*forma).nChannels as usize, (*forma).nSamplesPerSec as f32, (*forma).wBitsPerSample);
        let lista = cliente.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, forma, None);
        CoTaskMemFree(Some(forma.cast()));
        lista?;
        if bits != 32 || canales == 0 {
            return Ok(()); // Windows siempre mezcla en decimales de 32 bits
        }
        let captura: IAudioCaptureClient = cliente.GetService()?;
        cliente.Start()?;
        let mut sonido = vec![0.0f32; MUESTRAS];
        let mut analisis = Analisis::nuevo(por_segundo);
        while en_uso() {
            std::thread::sleep(Duration::from_millis(16));
            let mut llegaron = 0;
            while captura.GetNextPacketSize()? > 0 {
                let (mut datos, mut cuadros, mut marcas) = (std::ptr::null_mut(), 0, 0);
                captura.GetBuffer(&mut datos, &mut cuadros, &mut marcas, None, None)?;
                let callado = marcas & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                let n = cuadros as usize;
                let numeros = if datos.is_null() { &[] } else { std::slice::from_raw_parts(datos.cast::<f32>(), n * canales) };
                // Se juntan los canales en uno, y entran por el final.
                let juntos = numeros.chunks_exact(canales).map(|c| if callado { 0.0 } else { c.iter().sum::<f32>() / canales as f32 });
                sonido.extend(juntos.skip(n.saturating_sub(MUESTRAS)));
                captura.ReleaseBuffer(cuadros)?;
                llegaron += n;
            }
            if llegaron == 0 {
                // Cuando no suena nada, Windows no entrega ni silencio.
                sonido.extend(std::iter::repeat_n(0.0, (por_segundo * 0.016) as usize));
            }
            sonido.drain(..sonido.len() - MUESTRAS);
            let nuevos = analisis.medir(&sonido);
            if let Ok(mut n) = NIVELES.lock() {
                *n = nuevos;
            }
        }
        cliente.Stop()
    }
}

struct Analisis {
    /// Desde y hasta qué frecuencia va cada banda, en lugares del resultado.
    limites: Vec<(usize, usize)>,
    ventana: Vec<f32>,
    antes: [f32; BANDAS],
    /// Lo más fuerte que ha sonado hace poco: así se mueve igual con cualquier volumen.
    maximo: f32,
}

impl Analisis {
    fn nuevo(por_segundo: f32) -> Self {
        let (desde, hasta) = (45.0f32, 13_000.0f32);
        let lugar = |i: usize| desde * (hasta / desde).powf(i as f32 / BANDAS as f32) * MUESTRAS as f32 / por_segundo;
        let limites = (0..BANDAS).map(|i| (lugar(i) as usize, (lugar(i + 1) as usize).max(lugar(i) as usize + 1).min(MUESTRAS / 2))).collect();
        let ventana = (0..MUESTRAS).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / (MUESTRAS - 1) as f32).cos()).collect();
        Self { limites, ventana, antes: [0.0; BANDAS], maximo: 0.0 }
    }

    fn medir(&mut self, sonido: &[f32]) -> [f32; BANDAS] {
        // Algún controlador de sonido manda valores infinitos: uno solo dejaría las ondas quietas para siempre.
        let sano = |s: f32| if s.is_finite() { s.clamp(-8.0, 8.0) } else { 0.0 };
        let mut re: Vec<f32> = sonido.iter().zip(&self.ventana).map(|(s, v)| sano(*s) * v).collect();
        let mut im = vec![0.0; MUESTRAS];
        transformar(&mut re, &mut im);
        let fuerza = |i: usize| (re[i] * re[i] + im[i] * im[i]).sqrt() / MUESTRAS as f32;
        let mut n: [f32; BANDAS] = std::array::from_fn(|b| {
            let (a, z) = self.limites[b];
            let pico = (a..z).map(fuerza).fold(0.0, f32::max);
            // Los agudos siempre suenan más débiles: se compensan un poco.
            pico * (1.0 + b as f32 * 0.09)
        });
        let pico = n.iter().copied().fold(0.0, f32::max);
        self.maximo = (self.maximo * 0.995).max(pico);
        for (nuevo, antes) in n.iter_mut().zip(self.antes) {
            let meta = if self.maximo > 0.0004 { (*nuevo / self.maximo).powf(0.6) } else { 0.0 };
            *nuevo = if meta > antes { antes + (meta - antes) * 0.6 } else { (antes - 0.035).max(meta) };
        }
        self.antes = n;
        n
    }
}

/// La transformada rápida de Fourier: separa un sonido en sus frecuencias.
fn transformar(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut largo = 2;
    while largo <= n {
        let (paso_im, paso_re) = (-2.0 * PI / largo as f32).sin_cos();
        for inicio in (0..n).step_by(largo) {
            let (mut wr, mut wi) = (1.0f32, 0.0f32);
            for k in inicio..inicio + largo / 2 {
                let m = k + largo / 2;
                let (tr, ti) = (re[m] * wr - im[m] * wi, re[m] * wi + im[m] * wr);
                (re[m], im[m]) = (re[k] - tr, im[k] - ti);
                re[k] += tr;
                im[k] += ti;
                (wr, wi) = (wr * paso_re - wi * paso_im, wr * paso_im + wi * paso_re);
            }
        }
        largo *= 2;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn encuentra_el_tono() {
        // Un tono puro de 1000 Hz debe levantar una sola zona, y el silencio ninguna.
        let tono: Vec<f32> = (0..MUESTRAS).map(|i| (2.0 * PI * 1000.0 * i as f32 / 48_000.0).sin() * 0.2).collect();
        let mut a = Analisis::nuevo(48_000.0);
        let mut n = [0.0; BANDAS];
        for _ in 0..20 {
            n = a.medir(&tono);
        }
        let mejor = (0..BANDAS).max_by(|x, y| n[*x].total_cmp(&n[*y])).unwrap();
        let (desde, hasta) = a.limites[mejor];
        let hz = |i: usize| i as f32 * 48_000.0 / MUESTRAS as f32;
        assert!(hz(desde) <= 1020.0 && hz(hasta) >= 980.0, "{} a {}", hz(desde), hz(hasta));
        assert!(n[mejor] > 0.9 && n[2] < 0.2 && n[BANDAS - 1] < 0.2);
        for _ in 0..40 {
            n = a.medir(&[0.0; MUESTRAS]);
        }
        assert!(n.iter().all(|v| *v < 0.01));
    }
}
