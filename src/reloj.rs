// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fecha y hora en español.

use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::GetLocalTime;

pub const DIAS: [&str; 7] = ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"];
const DIAS_ENTEROS: [&str; 7] = ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"];
const MESES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];

pub fn ahora() -> SYSTEMTIME {
    unsafe { GetLocalTime() }
}

/// La hora como se eligió verla: de 12 o 24 horas, con o sin segundos.
pub fn hora(t: &SYSTEMTIME, hora12: bool, segundos: bool) -> String {
    let (h, m) = (t.wHour, t.wMinute);
    let s = if segundos { format!(":{:02}", t.wSecond) } else { String::new() };
    if hora12 { format!("{:02}:{m:02}{s} {}", hora_de_12(h), marca(h)) } else { format!("{h:02}:{m:02}{s}") }
}

pub fn hora_de_12(h: u16) -> u16 {
    (h + 11) % 12 + 1
}

pub fn marca(h: u16) -> &'static str {
    if h < 12 { "AM" } else { "PM" }
}

pub fn dia(t: &SYSTEMTIME) -> &'static str {
    DIAS_ENTEROS[t.wDayOfWeek as usize % 7]
}

pub fn mes(numero: u16) -> &'static str {
    MESES[(numero as usize + 11) % 12]
}

/// La fecha en una de las formas de `Op::Fecha`.
pub fn fecha(t: &SYSTEMTIME, forma: &str) -> String {
    let corto = mes(t.wMonth).get(..3).unwrap_or_default();
    match forma {
        "corta" => format!("{} {} {corto}", DIAS[t.wDayOfWeek as usize % 7], t.wDay),
        "larga" => format!("{} {}", dia(t), t.wDay),
        "completa" => format!("{} {} de {}", dia(t), t.wDay, mes(t.wMonth)),
        "numeros" => format!("{:02}/{:02}", t.wDay, t.wMonth),
        _ => String::new(),
    }
}

pub fn dias_del_mes(anio: i32, mes: i32) -> i32 {
    match mes {
        2 if anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// De "2026-12-23" al año, el mes y el día. Lo escriben las personas y los servicios de internet, así que
/// puede venir cualquier cosa.
pub fn leer_fecha(texto: &str) -> Option<(i32, i32, i32)> {
    let mut n = texto.split('-').map(|p| p.trim().parse::<i32>().ok());
    let (anio, mes, dia) = (n.next()??, n.next()??, n.next()??);
    ((1..=9999).contains(&anio) && (1..=12).contains(&mes) && (1..=31).contains(&dia)).then_some((anio, mes, dia))
}

/// Los días que pasaron desde el 1 de marzo del año 0. Sirve para restar fechas y saber su día.
pub fn dia_absoluto(anio: i32, mes: i32, dia: i32) -> i32 {
    let (a, m) = if mes < 3 { (anio - 1, mes + 9) } else { (anio, mes - 3) };
    365 * a + a / 4 - a / 100 + a / 400 + (153 * m + 2) / 5 + dia - 1
}

/// Milisegundos que faltan para que cambie el minuto, o el segundo si se muestran.
pub fn hasta_el_cambio(segundos: bool) -> u32 {
    let t = ahora();
    if segundos {
        return 1000 - (t.wMilliseconds as u32).min(999) + 8;
    }
    60_000 - (t.wSecond as u32 * 1000 + t.wMilliseconds as u32).min(59_999) + 20
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn en(h: u16, m: u16) -> SYSTEMTIME {
        SYSTEMTIME { wYear: 2026, wMonth: 12, wDay: 23, wDayOfWeek: 3, wHour: h, wMinute: m, wSecond: 7, ..Default::default() }
    }

    #[test]
    fn las_formas_de_la_hora() {
        let doce: Vec<_> = [(0, 5), (9, 30), (12, 0), (15, 50), (23, 59)].iter().map(|&(h, m)| hora(&en(h, m), true, false)).collect();
        assert_eq!(doce, ["12:05 AM", "09:30 AM", "12:00 PM", "03:50 PM", "11:59 PM"]);
        assert_eq!(hora(&en(9, 5), false, false), "09:05");
        assert_eq!(hora(&en(21, 5), true, true), "09:05:07 PM");
    }

    #[test]
    fn fecha_en_español() {
        let formas: Vec<_> = ["corta", "larga", "completa", "numeros", "nada"].iter().map(|f| fecha(&en(1, 1), f)).collect();
        assert_eq!(formas, ["mié 23 dic", "miércoles 23", "miércoles 23 de diciembre", "23/12", ""]);
    }

    #[test]
    fn cuenta_los_dias() {
        assert_eq!(dia_absoluto(2027, 1, 1) - dia_absoluto(2026, 12, 23), 9);
        assert_eq!(dia_absoluto(2028, 3, 1) - dia_absoluto(2028, 2, 28), 2);
        // Y de ahí sale el día de la semana: el 1 de marzo del año 0 fue miércoles.
        assert_eq!((dia_absoluto(2026, 12, 23) + 3) % 7, 3);
        assert_eq!((dias_del_mes(2028, 2), dias_del_mes(2100, 2), dias_del_mes(2026, 9)), (29, 28, 30));
    }
}
