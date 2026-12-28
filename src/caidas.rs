// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Si algo falla de improviso, la app lo anota y vuelve a abrirse sola.

use crate::{ajustes, instalador, mostrar_error, reloj, superficie};
use std::panic::PanicHookInfo;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::System::Recovery::{RESTART_NO_PATCH, RESTART_NO_REBOOT, RegisterApplicationRestart};
use windows::core::w;

/// Va seguido de cuántas veces se ha caído hace poco.
pub const TRAS_CAIDA: &str = "--tras-error";
/// Si se cae antes de esto, abrirla de nuevo no sirve de nada: es mejor decirlo.
const RECIEN_ABIERTA: Duration = Duration::from_secs(if cfg!(feature = "demo") { 5 } else { 60 });
/// Después de este rato sin problemas, la cuenta parte de cero.
const RATO_SANO: Duration = Duration::from_secs(3600);
const TOPE: u32 = 5;

/// Desde cuándo está abierta, y cuántas caídas trae.
static PARTIDA: OnceLock<(Instant, u32)> = OnceLock::new();

/// Lo primero de todo, para cualquier proceso de la app.
pub fn vigilar() {
    std::panic::set_hook(Box::new(al_caer));
}

/// Desde aquí, si se cae, vuelve. Es solo para la que muestra las barras: no para el instalador.
pub fn volver_si_cae(caidas: u32) {
    let _ = PARTIDA.set((Instant::now(), caidas));
    // Para las fallas que ocurren dentro del propio Windows, él también sabe volver a abrirla.
    let _ = unsafe { RegisterApplicationRestart(w!("--inicio"), RESTART_NO_PATCH | RESTART_NO_REBOOT) };
}

/// Cuántas caídas trae, según cómo la abrieron.
pub fn cuantas(argumentos: impl Iterator<Item = String>) -> u32 {
    argumentos.skip_while(|a| a != TRAS_CAIDA).nth(1).and_then(|n| n.parse().ok()).unwrap_or(0)
}

fn al_caer(info: &PanicHookInfo) {
    static CAYENDO: AtomicBool = AtomicBool::new(false);
    if CAYENDO.swap(true, Ordering::Relaxed) {
        std::thread::sleep(Duration::from_secs(600)); // otro hilo ya está en esto, y al terminar cierra todo
    }
    anotar(&info.to_string());
    superficie::devolver_reservas();
    crate::barra_windows::devolver();
    if let Some(caidas) = PARTIDA.get().and_then(|(desde, caidas)| siguiente(desde.elapsed(), *caidas))
        && let Ok(yo) = std::env::current_exe()
        && std::process::Command::new(yo).args([instalador::EN_SILENCIO, TRAS_CAIDA, &caidas.to_string()]).spawn().is_ok()
    {
        std::process::exit(1);
    }
    mostrar_error(&format!("{}\n\n{info}", crate::idioma::tr("RUSTLEEN se cerró por un error.")));
}

/// Con qué cuenta volver a abrirla. `None` es que no conviene.
fn siguiente(duro: Duration, caidas: u32) -> Option<u32> {
    let caidas = if duro > RATO_SANO { 0 } else { caidas };
    (duro > RECIEN_ABIERTA && caidas < TOPE).then_some(caidas + 1)
}

/// Queda en un archivo de texto junto a los ajustes, por si hay que averiguar qué pasó.
fn anotar(que: &str) {
    const LARGO: usize = 20_000;
    let archivo = ajustes::carpeta().join("errores.txt");
    let t = reloj::ahora();
    let cuando = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    let nuevo = format!("{cuando}  versión {}\r\n{que}\r\n\r\n", env!("CARGO_PKG_VERSION"));
    let anterior = std::fs::read(&archivo).unwrap_or_default();
    let desde = anterior.len().saturating_sub(LARGO);
    let _ = std::fs::write(archivo, [&anterior[desde..], nuevo.as_bytes()].concat());
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn vuelve_pero_no_para_siempre() {
        let (segundos, minutos) = (Duration::from_secs, |m: u64| Duration::from_secs(m * 60));
        assert_eq!(siguiente(segundos(4), 0), None, "recién abierta");
        assert_eq!((siguiente(minutos(2), 0), siguiente(minutos(2), 4)), (Some(1), Some(5)));
        assert_eq!(siguiente(minutos(2), 5), None, "ya van muchas");
        assert_eq!(siguiente(minutos(90), 5), Some(1), "pero llevaba rato bien");
    }

    #[test]
    fn sabe_cuantas_lleva() {
        let c = |a: &[&str]| cuantas(a.iter().map(|x| x.to_string()));
        assert_eq!((c(&["x.exe", "--inicio", "--tras-error", "3"]), c(&["x.exe", "--inicio"]), c(&["x.exe", "--tras-error"])), (3, 0, 0));
    }
}
