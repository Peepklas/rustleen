// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Mide la memoria y la CPU de Seelen UI y de esta barra con el mismo método.
//!
//! Usa la lista de procesos del propio Windows. La cifra principal es la memoria privada
//! en uso, la misma idea que muestra la columna "Memoria" del Administrador de tareas.

use std::time::Instant;
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
use windows::Win32::Foundation::{STATUS_INFO_LENGTH_MISMATCH, UNICODE_STRING};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX2};
use windows::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId};

/// Un proceso, con los datos que nos interesan.
#[derive(Clone, Debug)]
pub struct Proceso {
    pub nombre: String,
    pub pid: usize,
    pub padre: usize,
    pub creado: i64,
    pub privada: u64,
    pub reservada: u64,
    /// Tiempo de CPU usado desde que partió, en unidades de 100 nanosegundos.
    pub cpu: u64,
}

/// La suma de un grupo de procesos.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Grupo {
    pub procesos: u32,
    pub webview: u32,
    pub privada: u64,
    pub reservada: u64,
    pub cpu: u64,
}

impl Grupo {
    fn sumar(&mut self, p: &Proceso) {
        self.procesos += 1;
        self.webview += es_webview(p) as u32;
        self.privada += p.privada;
        self.reservada += p.reservada;
        self.cpu += p.cpu;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Medicion {
    /// `None` si Seelen UI no está abierto.
    pub seelen: Option<Grupo>,
    pub barra: Grupo,
    pub instante: Instant,
}

/// Porcentaje de CPU usado entre dos mediciones, sobre el total del equipo.
pub fn porcentaje_cpu(antes: (Grupo, Instant), ahora: (Grupo, Instant)) -> f32 {
    let nucleos = std::thread::available_parallelism().map_or(1, |n| n.get()) as f32;
    let segundos = (ahora.1 - antes.1).as_secs_f32().max(0.001);
    ahora.0.cpu.saturating_sub(antes.0.cpu) as f32 / 1e7 / segundos / nucleos * 100.0
}

pub fn medir() -> Option<Medicion> {
    let procesos = listar()?;
    let (seelen, barra) = agrupar(&procesos, unsafe { GetCurrentProcessId() } as usize);
    Some(Medicion { seelen, barra, instante: Instant::now() })
}

/// Los nombres de todos los programas abiertos.
pub fn nombres_abiertos() -> Vec<String> {
    listar().unwrap_or_default().into_iter().map(|p| p.nombre).collect()
}

/// El número de proceso de un programa abierto, según el nombre de su archivo.
pub fn proceso_de(nombre: &str) -> Option<u32> {
    listar()?.into_iter().find(|p| p.nombre.eq_ignore_ascii_case(nombre)).map(|p| p.pid as u32)
}

/// Memoria privada en uso de este proceso, para el número que muestra la barra.
pub fn propia() -> u64 {
    let mut m = PROCESS_MEMORY_COUNTERS_EX2 { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32, ..Default::default() };
    let leida = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut m).cast(), m.cb) };
    if leida.is_ok() && m.PrivateWorkingSetSize > 0 {
        return m.PrivateWorkingSetSize as u64;
    }
    // Windows sin las actualizaciones de 2023: se saca de la lista de procesos.
    medir().map_or(0, |m| m.barra.privada)
}

const DE_SEELEN: [&str; 3] = ["seelen-ui.exe", "slu-service.exe", "slu.exe"];

fn es_seelen(p: &Proceso) -> bool {
    DE_SEELEN.iter().any(|n| p.nombre.eq_ignore_ascii_case(n))
}

fn es_webview(p: &Proceso) -> bool {
    p.nombre.eq_ignore_ascii_case("msedgewebview2.exe")
}

/// Separa los procesos de Seelen UI y los de esta app.
///
/// Muchos programas usan WebView2, así que un proceso de WebView2 solo se le cobra a Seelen
/// si desciende de él. Las aplicaciones que abras desde su dock no se cuentan.
fn agrupar(procesos: &[Proceso], yo: usize) -> (Option<Grupo>, Grupo) {
    let mut seelen = Grupo::default();
    let mut barra = Grupo::default();
    for p in procesos {
        // El motor del fondo es otro proceso nuestro, y también cuenta.
        if p.pid == yo || (p.padre == yo && procesos.iter().any(|q| q.pid == yo && q.nombre == p.nombre)) {
            barra.sumar(p);
        } else if es_seelen(p) || (es_webview(p) && desciende_de_seelen(p, procesos)) {
            seelen.sumar(p);
        }
    }
    ((seelen.procesos > 0).then_some(seelen), barra)
}

fn desciende_de_seelen(p: &Proceso, procesos: &[Proceso]) -> bool {
    let mut actual = p;
    for _ in 0..8 {
        // Windows reutiliza los números de proceso: un padre de verdad partió antes que su hijo.
        let padre = procesos.iter().find(|q| q.pid == actual.padre && q.creado <= actual.creado);
        match padre {
            Some(q) if es_seelen(q) => return true,
            Some(q) if es_webview(q) => actual = q,
            _ => return false,
        }
    }
    false
}

/// Así entrega Windows cada proceso (SYSTEM_PROCESS_INFORMATION).
#[repr(C)]
struct Crudo {
    siguiente: u32,
    hilos: u32,
    privada_en_uso: u64,
    fallos_graves: u32,
    hilos_max: u32,
    ciclos: u64,
    creado: i64,
    cpu_usuario: u64,
    cpu_nucleo: u64,
    nombre: UNICODE_STRING,
    prioridad: i32,
    pid: usize,
    padre: usize,
    manejadores: u32,
    sesion: u32,
    clave: usize,
    virtual_max: usize,
    virtual_actual: usize,
    fallos: u32,
    residente_max: usize,
    residente: usize,
    cuotas: [usize; 4],
    paginada: usize,
    paginada_max: usize,
    paginas_privadas: usize,
}

fn listar() -> Option<Vec<Proceso>> {
    // u64 para que los datos queden alineados.
    let mut datos: Vec<u64> = vec![0; 48 * 1024];
    loop {
        let bytes = (datos.len() * 8) as u32;
        let mut usados = 0;
        let estado = unsafe { NtQuerySystemInformation(SystemProcessInformation, datos.as_mut_ptr().cast(), bytes, &mut usados) };
        if estado == STATUS_INFO_LENGTH_MISMATCH && datos.len() < 8 * 1024 * 1024 {
            datos = vec![0; (datos.len() * 2).max(usados as usize / 8 + 8 * 1024)];
            continue;
        }
        if estado.is_err() {
            return None;
        }
        break;
    }

    let mut procesos = Vec::with_capacity(256);
    let mut donde = 0usize;
    loop {
        // Cada registro viene completo dentro de los datos, pero no siempre alineado: se copia.
        let c = unsafe { datos.as_ptr().byte_add(donde).cast::<Crudo>().read_unaligned() };
        let nombre = if c.nombre.Buffer.is_null() {
            String::new()
        } else {
            let letras = unsafe { std::slice::from_raw_parts(c.nombre.Buffer.0, c.nombre.Length as usize / 2) };
            String::from_utf16_lossy(letras)
        };
        // Ambas cifras dicen lo mismo en Windows; se toma la que esté disponible.
        let reservada = c.paginas_privadas.max(c.paginada) as u64;
        procesos.push(Proceso {
            nombre,
            pid: c.pid,
            padre: c.padre,
            creado: c.creado,
            privada: if c.privada_en_uso > 0 { c.privada_en_uso } else { reservada },
            reservada,
            cpu: c.cpu_usuario + c.cpu_nucleo,
        });
        if c.siguiente == 0 {
            return Some(procesos);
        }
        donde += c.siguiente as usize;
    }
}

/// "5,2 MB", "512 MB" o "1,4 GB".
pub fn legible(bytes: u64) -> String {
    let mb = bytes as f64 / 1024.0 / 1024.0;
    if mb >= 1000.0 {
        con_coma(mb / 1024.0, "GB")
    } else if mb >= 99.95 {
        format!("{mb:.0} MB")
    } else {
        con_coma(mb, "MB")
    }
}

fn con_coma(n: f64, unidad: &str) -> String {
    crate::idioma::cifra(format!("{n:.1} {unidad}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn p(nombre: &str, pid: usize, padre: usize, creado: i64, mb: u64) -> Proceso {
        Proceso { nombre: nombre.into(), pid, padre, creado, privada: mb, reservada: mb * 2, cpu: 0 }
    }

    #[test]
    fn suma_seelen_y_sus_webview() {
        let lista = [
            p("explorer.exe", 1, 0, 1, 90),
            p("slu-service.exe", 10, 1, 2, 5),
            p("Seelen-UI.exe", 11, 10, 3, 60),
            p("msedgewebview2.exe", 12, 11, 4, 40),
            p("msedgewebview2.exe", 13, 12, 5, 100),
            p("RUSTLEEN.exe", 50, 1, 9, 4),
            p("RUSTLEEN.exe", 51, 50, 10, 30), // el motor del fondo
            p("notepad.exe", 52, 50, 10, 7),   // abierto desde el dock: no cuenta
        ];
        let (seelen, barra) = agrupar(&lista, 50);
        let seelen = seelen.unwrap();
        assert_eq!((seelen.procesos, seelen.webview, seelen.privada, seelen.reservada), (4, 2, 205, 410));
        assert_eq!((barra.procesos, barra.webview, barra.privada), (2, 0, 34));
    }

    #[test]
    fn no_cobra_lo_que_no_es_de_seelen() {
        let lista = [
            p("seelen-ui.exe", 11, 1, 3, 60),
            // Chrome abierto desde el dock, y Teams con su propio WebView2.
            p("chrome.exe", 20, 11, 6, 900),
            p("ms-teams.exe", 30, 11, 6, 300),
            p("msedgewebview2.exe", 31, 30, 7, 400),
            // Número de proceso reutilizado: el "padre" partió después que el hijo.
            p("msedgewebview2.exe", 40, 41, 2, 500),
            p("seelen-ui.exe", 41, 1, 8, 1),
        ];
        let (seelen, _) = agrupar(&lista, 999);
        assert_eq!(seelen.unwrap().privada, 61);
    }

    #[test]
    fn sin_seelen_no_inventa() {
        let lista = [p("msedgewebview2.exe", 31, 30, 7, 400)];
        assert!(agrupar(&lista, 1).0.is_none());
    }

    #[test]
    fn escribe_las_cifras_en_español() {
        assert_eq!(legible(5_452_595), "5,2 MB");
        assert_eq!(legible(512 * 1024 * 1024), "512 MB");
        assert_eq!(legible(1434 * 1024 * 1024), "1,4 GB");
    }

    #[test]
    fn la_lista_real_incluye_este_programa() {
        let yo = medir().expect("Windows entrega la lista").barra;
        assert_eq!(yo.procesos, 1);
        assert!(yo.privada > 0 && yo.privada < 200 * 1024 * 1024, "{yo:?}");
    }

    /// La estructura escrita a mano debe calzar con la que publica Microsoft.
    #[test]
    fn la_estructura_calza_con_la_oficial() {
        use std::mem::offset_of;
        use windows::Win32::System::WindowsProgramming::SYSTEM_PROCESS_INFORMATION as Oficial;
        assert_eq!(offset_of!(Crudo, siguiente), offset_of!(Oficial, NextEntryOffset));
        assert_eq!(offset_of!(Crudo, privada_en_uso), offset_of!(Oficial, Reserved1));
        assert_eq!(offset_of!(Crudo, nombre), offset_of!(Oficial, ImageName));
        assert_eq!(offset_of!(Crudo, pid), offset_of!(Oficial, UniqueProcessId));
        assert_eq!(offset_of!(Crudo, padre), offset_of!(Oficial, Reserved2));
        assert_eq!(offset_of!(Crudo, residente), offset_of!(Oficial, WorkingSetSize));
        assert_eq!(offset_of!(Crudo, paginas_privadas), offset_of!(Oficial, PrivatePageCount));
    }
}
