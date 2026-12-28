// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Estado de la batería. Windows avisa cuando cambia, así que no hay que preguntar a cada rato.

use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bateria {
    /// PC de escritorio, siempre enchufado.
    SinBateria,
    Nivel {
        porcentaje: u8,
        enchufada: bool,
    },
}

pub fn leer() -> Bateria {
    #[cfg(feature = "demo")]
    if let Some(b) = de_prueba() {
        return b;
    }
    let mut s = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut s) }.is_err() {
        return Bateria::SinBateria;
    }
    // BatteryFlag 128: el equipo no tiene batería. 255: Windows no lo sabe.
    if s.BatteryFlag == 255 || s.BatteryFlag & 128 != 0 || s.BatteryLifePercent > 100 {
        return Bateria::SinBateria;
    }
    Bateria::Nivel { porcentaje: s.BatteryLifePercent, enchufada: s.ACLineStatus == 1 }
}

/// Los minutos que le quedan, según Windows. Recién desenchufado todavía no lo sabe.
pub fn minutos() -> Option<u32> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.ok()?;
    (s.ACLineStatus == 0 && s.BatteryLifeTime != u32::MAX && s.BatteryLifeTime > 0).then_some(s.BatteryLifeTime / 60)
}

/// Solo para pruebas: DEMO_BATERIA=87 o DEMO_BATERIA=42+ (el + es "enchufada"). También puede ser un archivo
/// donde esté escrito, para cambiarlo mientras la app está abierta.
#[cfg(feature = "demo")]
fn de_prueba() -> Option<Bateria> {
    let v = std::env::var("DEMO_BATERIA").ok()?;
    let v = std::fs::read_to_string(&v).map_or(v, |t| t.trim().to_string());
    if v == "no" {
        return Some(Bateria::SinBateria);
    }
    let enchufada = v.ends_with('+');
    Some(Bateria::Nivel { porcentaje: v.trim_end_matches('+').parse().ok()?, enchufada })
}
