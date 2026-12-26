// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fecha y hora, con los nombres y el orden del idioma elegido.

use crate::idioma::{self, Idioma, tr};
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::GetLocalTime;

/// Los nombres de un idioma. Los días parten en domingo, como los cuenta Windows.
struct Nombres {
    cortos: [&'static str; 7],
    dias: [&'static str; 7],
    /// La letra de cada día, para la primera fila del calendario.
    iniciales: [&'static str; 7],
    meses: [&'static str; 12],
}

const ES: Nombres = Nombres {
    cortos: ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"],
    dias: ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"],
    iniciales: ["D", "L", "M", "M", "J", "V", "S"],
    meses: ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"],
};

const EN: Nombres = Nombres {
    cortos: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
    dias: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
    iniciales: ["S", "M", "T", "W", "T", "F", "S"],
    meses: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
};

const PT: Nombres = Nombres {
    cortos: ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"],
    dias: ["domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"],
    iniciales: ["D", "S", "T", "Q", "Q", "S", "S"],
    meses: ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"],
};

fn nombres() -> &'static Nombres {
    match idioma::actual() {
        Idioma::Es => &ES,
        Idioma::En => &EN,
        Idioma::Pt => &PT,
    }
}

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
    nombres().dias[t.wDayOfWeek as usize % 7]
}

/// El nombre corto de un día de la semana, con el domingo en 0: "jue". Sin día, es hoy.
pub fn dia_corto(dia: Option<u8>) -> &'static str {
    dia.map_or(tr("hoy"), |d| nombres().cortos[d as usize % 7])
}

/// La letra de un día de la semana, con el domingo en 0.
pub fn inicial(dia: usize) -> &'static str {
    nombres().iniciales[dia % 7]
}

pub fn mes(numero: u16) -> &'static str {
    nombres().meses[(numero as usize + 11) % 12]
}

/// La fecha en una de las formas de `Op::Fecha`. Cada idioma tiene su orden: "sáb 26 dic", "Sat, Dec 26", "sáb, 26 dez".
pub fn fecha(t: &SYSTEMTIME, forma: &str) -> String {
    let (corto, entero, numero) = (dia_corto(Some(t.wDayOfWeek as u8)), dia(t), t.wDay);
    let mes = mes(t.wMonth);
    // En los tres idiomas el mes abreviado son sus tres primeras letras.
    let mes_corto = mes.get(..3).unwrap_or(mes);
    match (forma, idioma::actual()) {
        ("corta", Idioma::Es) => format!("{corto} {numero} {mes_corto}"),
        ("corta", Idioma::En) => format!("{corto}, {mes_corto} {numero}"),
        ("corta", Idioma::Pt) => format!("{corto}, {numero} {mes_corto}"),
        ("larga", _) => format!("{entero} {numero}"),
        ("completa", Idioma::Es) => format!("{entero} {numero} de {mes}"),
        ("completa", Idioma::En) => format!("{entero}, {mes} {numero}"),
        ("completa", Idioma::Pt) => format!("{entero}, {numero} de {mes}"),
        ("numeros", _) if idioma::mes_primero() => format!("{:02}/{numero:02}", t.wMonth),
        ("numeros", _) => format!("{numero:02}/{:02}", t.wMonth),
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
    fn la_fecha_en_cada_idioma() {
        let formas = || ["corta", "larga", "completa", "numeros", "nada"].map(|f| fecha(&en(1, 1), f));
        assert_eq!(formas(), ["mié 23 dic", "miércoles 23", "miércoles 23 de diciembre", "23/12", ""]);
        assert_eq!(idioma::en(Idioma::Pt, formas), ["qua, 23 dez", "quarta-feira 23", "quarta-feira, 23 de dezembro", "23/12", ""]);
        // En inglés el orden de los números es el del país que tenga puesto Windows.
        let ingles = idioma::en(Idioma::En, formas);
        assert_eq!(ingles[..3], ["Wed, Dec 23", "Wednesday 23", "Wednesday, December 23"]);
        assert!(ingles[3] == "12/23" || ingles[3] == "23/12");
        let marzo = SYSTEMTIME { wMonth: 3, ..en(1, 1) };
        assert_eq!(idioma::en(Idioma::Pt, || fecha(&marzo, "corta")), "qua, 23 mar");
        assert_eq!((dia_corto(None), idioma::en(Idioma::En, || dia_corto(None)), idioma::en(Idioma::Pt, || dia_corto(Some(1)))), ("hoy", "Today", "seg"));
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
