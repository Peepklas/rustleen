// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Los datos que se pueden mostrar en un widget o en la barra, cada uno con su nombre entre llaves:
//! `{hora}`, `{cpu}`, `{cancion}`, `{temperatura}`…

use crate::audio::Volumen;
use crate::bateria::Bateria;
use crate::clima::{self, Clima};
use crate::idioma::{self, tr};
use crate::memoria;
use crate::musica::{self, Musica};
use crate::reloj;
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::core::{HSTRING, PWSTR};

/// Cuántas mediciones se recuerdan para los gráficos. Con una por segundo, es un minuto.
pub const HISTORIA: usize = 60;

/// Lo que hay que estar midiendo, según lo que se muestra.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Necesita {
    pub segundos: bool,
    pub equipo: bool,
    pub musica: bool,
    pub clima: bool,
    pub espectro: bool,
}

impl Necesita {
    pub fn con(self, o: Necesita) -> Self {
        Self {
            segundos: self.segundos || o.segundos,
            equipo: self.equipo || o.equipo,
            musica: self.musica || o.musica,
            clima: self.clima || o.clima,
            espectro: self.espectro || o.espectro,
        }
    }

    /// Lo que hace falta para un texto con datos entre llaves, o para el nombre de uno solo.
    pub fn para(texto: &str) -> Self {
        let tiene = |claves: &[&str]| claves.iter().any(|c| texto == *c || texto.contains(&format!("{{{c}}}")));
        Self {
            segundos: tiene(&["seg", "hora_segundos", "faltan", "minuto_cancion", "avance_cancion"]),
            equipo: tiene(&["cpu", "ram", "ram_usada", "ram_total", "bajada", "subida", "disco", "disco_libre"]),
            musica: tiene(&["cancion", "artista", "minuto_cancion", "largo_cancion", "avance_cancion", "caratula"]),
            clima: tiene(&["temperatura", "sensacion", "clima", "maxima", "minima", "humedad", "viento", "lluvia", "ciudad"]),
            espectro: false,
        }
    }
}

/// Los que se ofrecen al armar un texto: su clave y para qué sirve.
pub const PARA_TEXTO: [(&str, &str); 36] = [
    ("hora", "Hora"),
    ("fecha_larga", "Fecha completa"),
    ("saludo", "Saludo"),
    ("usuario", "Tu nombre"),
    ("temperatura", "Temperatura"),
    ("cpu", "Procesador"),
    ("cancion", "Canción"),
    ("dato", "Dato de internet"),
    ("hora_segundos", "Hora con segundos"),
    ("h", "Solo la hora"),
    ("min", "Minutos"),
    ("seg", "Segundos"),
    ("ampm", "AM o PM"),
    ("fecha", "Fecha corta"),
    ("dia_semana", "Día de la semana"),
    ("dia", "Número del día"),
    ("mes", "Mes"),
    ("año", "Año"),
    ("artista", "Artista"),
    ("clima", "Cómo está el tiempo"),
    ("sensacion", "Sensación térmica"),
    ("maxima", "Máxima"),
    ("minima", "Mínima"),
    ("lluvia", "Probabilidad de lluvia"),
    ("humedad", "Humedad"),
    ("ciudad", "Ciudad"),
    ("ram", "Memoria"),
    ("ram_usada", "Memoria usada"),
    ("disco", "Disco"),
    ("disco_libre", "Disco libre"),
    ("bajada", "Bajada"),
    ("subida", "Subida"),
    ("bateria", "Batería"),
    ("volumen", "Volumen"),
    ("encendido", "Tiempo encendido"),
    ("faltan_dias", "Días que faltan"),
];

/// Los que van de 0 a 100, para las barras y los anillos.
pub const PARA_MEDIR: [(&str, &str); 14] = [
    ("cpu", "Procesador"),
    ("ram", "Memoria"),
    ("disco", "Disco"),
    ("bateria", "Batería"),
    ("volumen", "Volumen"),
    ("avance_cancion", "Avance de la canción"),
    ("seg", "Segundos"),
    ("min", "Minutos"),
    ("h", "Horas"),
    ("avance_dia", "Avance del día"),
    ("avance_mes", "Avance del mes"),
    ("avance_año", "Avance del año"),
    ("humedad", "Humedad"),
    ("lluvia", "Probabilidad de lluvia"),
];

/// Los que tienen historia, para los gráficos.
pub const PARA_GRAFICO: [(&str, &str); 4] = [("cpu", "Procesador"), ("ram", "Memoria"), ("bajada", "Bajada"), ("subida", "Subida")];

pub struct Datos {
    pub t: SYSTEMTIME,
    pub hora12: bool,
    /// Si la portada lleva el ícono del reproductor.
    pub icono_reproductor: bool,
    pub musica: Option<Musica>,
    pub clima: Option<Clima>,
    /// Lo que se dice mientras no hay clima.
    pub sin_clima: &'static str,
    pub volumen: Option<Volumen>,
    pub bateria: Bateria,
    usuario: String,
    cpu: f32,
    tiempos: Option<(u64, u64)>,
    /// Usada y total, en bytes.
    memoria: (u64, u64),
    /// Libre y total del disco de Windows.
    disco: (u64, u64),
    disco_leido: Option<Instant>,
    /// Bytes por segundo de bajada y de subida.
    red: (f32, f32),
    red_antes: Option<(u64, u64, Instant)>,
    historias: [VecDeque<f32>; 4],
    medido: Option<Instant>,
}

impl Datos {
    pub fn nuevos() -> Self {
        Self {
            t: reloj::ahora(),
            hora12: false,
            icono_reproductor: true,
            musica: None,
            clima: None,
            sin_clima: "",
            volumen: None,
            bateria: Bateria::SinBateria,
            usuario: usuario(),
            cpu: 0.0,
            tiempos: None,
            memoria: (0, 1),
            disco: (0, 1),
            disco_leido: None,
            red: (0.0, 0.0),
            red_antes: None,
            historias: Default::default(),
            medido: None,
        }
    }

    /// Unos de mentira pero creíbles, para las vistas previas.
    pub fn de_muestra(reales: &Datos) -> Self {
        let ola = |f: f32, base: f32, alto: f32| (0..HISTORIA).map(|i| base + alto * (i as f32 * f).sin() * (i as f32 * f * 0.37).cos()).collect();
        let dia = |dia: Option<u8>, codigo, maxima, minima| clima::Dia { dia, codigo, maxima, minima, lluvia: 10.0 };
        Self {
            hora12: reales.hora12,
            icono_reproductor: reales.icono_reproductor,
            musica: reales.musica.clone().or_else(|| Some(musica::de_ejemplo())),
            clima: reales.clima.clone().or(Some(Clima {
                ciudad: tr("Tu ciudad").into(),
                temperatura: 24.0,
                sensacion: 23.0,
                humedad: 41.0,
                viento: 9.0,
                codigo: 1,
                de_dia: true,
                dias: vec![
                    dia(None, 1, 29.0, 14.0),
                    dia(Some(4), 0, 31.0, 15.0),
                    dia(Some(5), 2, 28.0, 13.0),
                    dia(Some(6), 61, 21.0, 12.0),
                    dia(Some(0), 3, 23.0, 11.0),
                    dia(Some(1), 0, 27.0, 12.0),
                ],
            })),
            volumen: reales.volumen.or(Some(Volumen { nivel: 40, silencio: false })),
            bateria: if reales.bateria == Bateria::SinBateria { Bateria::Nivel { porcentaje: 80, enchufada: false } } else { reales.bateria },
            usuario: reales.usuario.clone(),
            cpu: 34.0,
            memoria: (9 << 30, 16 << 30),
            disco: (180 << 30, 500 << 30),
            red: (3_400_000.0, 420_000.0),
            historias: [ola(0.35, 34.0, 26.0), ola(0.22, 55.0, 9.0), ola(0.42, 1.7e6, 1.5e6), ola(0.3, 4.0e5, 3.4e5)],
            medido: Some(Instant::now()),
            ..Self::nuevos()
        }
    }

    pub fn tomar_clima(&mut self, ciudad: &str) {
        self.clima = clima::actual(ciudad);
        self.sin_clima = clima::en_su_lugar(ciudad);
    }

    /// De cuándo es la última medición del equipo.
    pub fn medido(&self) -> Option<Instant> {
        self.medido
    }

    /// Pone todo al día. El equipo se mide una vez por segundo, aunque lo pidan varios.
    pub fn medir(&mut self, que: Necesita, ciudad: &str) {
        self.t = reloj::ahora();
        if que.clima {
            self.tomar_clima(ciudad);
        }
        if que.musica {
            self.musica = musica::actual().filter(|m| !m.titulo.is_empty());
        }
        if !que.equipo || self.medido.is_some_and(|m| m.elapsed() < Duration::from_millis(900)) {
            return;
        }
        self.medido = Some(Instant::now());
        self.medir_procesador();
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        if unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() {
            self.memoria = (m.ullTotalPhys - m.ullAvailPhys, m.ullTotalPhys.max(1));
        }
        self.medir_red();
        if self.disco_leido.is_none_or(|d| d.elapsed() > Duration::from_secs(60)) {
            self.disco_leido = Some(Instant::now());
            let unidad = std::env::var("SystemDrive").unwrap_or("C:".into()) + "\\";
            let (mut libre, mut total) = (0, 0);
            if unsafe { GetDiskFreeSpaceExW(&HSTRING::from(unidad), Some(&mut libre), Some(&mut total), None) }.is_ok() {
                self.disco = (libre, total.max(1));
            }
        }
        let nuevos = [self.cpu, self.porcentaje_ram(), self.red.0, self.red.1];
        for (h, n) in self.historias.iter_mut().zip(nuevos) {
            h.push_back(n);
            while h.len() > HISTORIA {
                h.pop_front();
            }
        }
    }

    fn medir_procesador(&mut self) {
        let (mut libre, mut nucleo, mut programas) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        if unsafe { GetSystemTimes(Some(&mut libre), Some(&mut nucleo), Some(&mut programas)) }.is_err() {
            return;
        }
        let n = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
        // El tiempo del núcleo ya incluye el libre.
        let ahora = (n(libre), n(nucleo) + n(programas));
        if let Some(antes) = self.tiempos.replace(ahora) {
            let (ocioso, total) = (ahora.0.saturating_sub(antes.0) as f32, ahora.1.saturating_sub(antes.1) as f32);
            if total > 0.0 {
                self.cpu = (100.0 * (1.0 - ocioso / total)).clamp(0.0, 100.0);
            }
        }
    }

    fn medir_red(&mut self) {
        let Some((baja, sube)) = bytes_de_red() else { return };
        let ahora = Instant::now();
        if let Some((b, s, cuando)) = self.red_antes.replace((baja, sube, ahora)) {
            let segundos = (ahora - cuando).as_secs_f32().max(0.1);
            self.red = (baja.saturating_sub(b) as f32 / segundos, sube.saturating_sub(s) as f32 / segundos);
        }
    }

    fn porcentaje_ram(&self) -> f32 {
        100.0 * self.memoria.0 as f32 / self.memoria.1 as f32
    }

    // ---- Preguntar por un dato ----

    pub fn texto(&self, clave: &str) -> Option<String> {
        let (t, h) = (&self.t, self.t.wHour);
        let grados = |n: f32| format!("{}°", n.round() as i32);
        let hoy = |f: fn(&clima::Dia) -> f32| self.clima.as_ref().map_or("—".into(), |c| c.dias.first().map_or("—".into(), |d| grados(f(d))));
        let del_clima = |f: &dyn Fn(&Clima) -> String| self.clima.as_ref().map_or("—".to_string(), f);
        Some(match clave {
            "hora" => reloj::hora(t, self.hora12, false),
            "hora_segundos" => reloj::hora(t, self.hora12, true),
            "h" if self.hora12 => reloj::hora_de_12(h).to_string(),
            "h" => format!("{h:02}"),
            "min" => format!("{:02}", t.wMinute),
            "seg" => format!("{:02}", t.wSecond),
            "ampm" => if self.hora12 { reloj::marca(h) } else { "" }.into(),
            "fecha" => reloj::fecha(t, "corta"),
            "fecha_larga" => reloj::fecha(t, "completa"),
            "dia_semana" => reloj::dia(t).into(),
            "dia" => t.wDay.to_string(),
            "mes" => reloj::mes(t.wMonth).into(),
            "año" | "anio" => t.wYear.to_string(),
            "saludo" => match h {
                5..=11 => tr("Buenos días"),
                12..=19 => tr("Buenas tardes"),
                _ => tr("Buenas noches"),
            }
            .into(),
            "usuario" => self.usuario.clone(),
            "cancion" => self.musica.as_ref().map_or(tr("Nada sonando").into(), |m| m.titulo.clone()),
            "artista" => self.musica.as_ref().map_or(String::new(), |m| m.artista.clone()),
            "minuto_cancion" => musica::avance().map_or(String::new(), |a| minutos(a.0)),
            "largo_cancion" => musica::avance().map_or(String::new(), |a| minutos(a.1)),
            "temperatura" => del_clima(&|c| grados(c.temperatura)),
            "sensacion" => del_clima(&|c| grados(c.sensacion)),
            "clima" => del_clima(&|c| clima::descripcion(c.codigo).into()),
            "viento" => del_clima(&|c| format!("{} km/h", c.viento.round() as i32)),
            "ciudad" => self.clima.as_ref().map_or(self.sin_clima.into(), |c| c.ciudad.clone()),
            "maxima" => hoy(|d| d.maxima),
            "minima" => hoy(|d| d.minima),
            "ram_usada" => memoria::legible(self.memoria.0),
            "ram_total" => memoria::legible(self.memoria.1),
            "disco_libre" => memoria::legible(self.disco.0),
            "bajada" => velocidad(self.red.0),
            "subida" => velocidad(self.red.1),
            "encendido" => {
                let min = unsafe { GetTickCount64() } / 60_000;
                if min < 60 { format!("{min} min") } else { format!("{} h {:02} min", min / 60, min % 60) }
            }
            "bateria" if self.bateria == Bateria::SinBateria => "—".into(),
            // Las que quedan son las que van de 0 a 100.
            _ => format!("{}", self.numero(clave)?.round() as i32),
        })
    }

    /// Un dato como parte de 100.
    pub fn numero(&self, clave: &str) -> Option<f32> {
        let t = &self.t;
        let del_dia = (t.wHour as f32 * 3600.0 + t.wMinute as f32 * 60.0 + t.wSecond as f32) / 86_400.0;
        let (anio, mes, dia) = (t.wYear as i32, t.wMonth as i32, t.wDay as i32);
        Some(match clave {
            "cpu" => self.cpu,
            "ram" => self.porcentaje_ram(),
            "disco" => 100.0 * (1.0 - self.disco.0 as f32 / self.disco.1 as f32),
            "bateria" => match self.bateria {
                Bateria::Nivel { porcentaje, .. } => porcentaje as f32,
                Bateria::SinBateria => 100.0,
            },
            "volumen" => self.volumen.map_or(0.0, |v| if v.silencio { 0.0 } else { v.nivel as f32 }),
            "avance_cancion" => musica::avance().map_or(0.0, |(va, de)| 100.0 * va / de),
            "seg" => t.wSecond as f32 * 100.0 / 60.0,
            "min" => t.wMinute as f32 * 100.0 / 60.0,
            "h" => (t.wHour % 12) as f32 * 100.0 / 12.0,
            "avance_dia" => 100.0 * del_dia,
            "avance_mes" => 100.0 * ((dia - 1) as f32 + del_dia) / reloj::dias_del_mes(anio, mes) as f32,
            "avance_año" | "avance_anio" => {
                let desde = reloj::dia_absoluto(anio, 1, 1);
                let largo = reloj::dia_absoluto(anio + 1, 1, 1) - desde;
                100.0 * ((reloj::dia_absoluto(anio, mes, dia) - desde) as f32 + del_dia) / largo as f32
            }
            "humedad" => self.clima.as_ref().map_or(0.0, |c| c.humedad),
            "lluvia" => self.clima.as_ref().and_then(|c| c.dias.first()).map_or(0.0, |d| d.lluvia),
            _ => return None,
        })
    }

    /// Las últimas mediciones, de 0 a 1. Las de internet se comparan con la más alta.
    pub fn historia(&self, clave: &str) -> Vec<f32> {
        let Some(i) = PARA_GRAFICO.iter().position(|g| g.0 == clave) else { return Vec::new() };
        let h = &self.historias[i];
        let tope = if i < 2 { 100.0 } else { h.iter().copied().fold(20_000.0, f32::max) };
        h.iter().map(|v| (v / tope).clamp(0.0, 1.0)).collect()
    }
}

/// Reemplaza cada `{dato}` por su valor. Los que no se conocen quedan como están.
pub fn expandir(plantilla: &str, valor: impl Fn(&str) -> Option<String>) -> String {
    let mut listo = String::with_capacity(plantilla.len() + 16);
    let mut resto = plantilla;
    while let Some((a, b)) = resto.find('{').and_then(|a| Some((a, resto[a..].find('}')?))) {
        listo.push_str(&resto[..a]);
        let clave = &resto[a + 1..a + b];
        match valor(clave) {
            Some(v) => listo.push_str(&v),
            None => listo.push_str(&resto[a..=a + b]),
        }
        resto = &resto[a + b + 1..];
    }
    listo.push_str(resto);
    listo
}

fn minutos(segundos: f32) -> String {
    let s = segundos as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

fn velocidad(bytes: f32) -> String {
    let kb = bytes / 1024.0;
    if kb >= 1000.0 { idioma::cifra(format!("{:.1} MB/s", kb / 1024.0)) } else { format!("{kb:.0} KB/s") }
}

/// Todo lo que ha entrado y salido por las tarjetas de red de verdad, sin contar las que otros programas simulan.
fn bytes_de_red() -> Option<(u64, u64)> {
    const DE_VERDAD: u8 = 1;
    const FILTRO: u8 = 2;
    unsafe {
        let mut tabla: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        GetIfTable2(&mut tabla).ok().ok()?;
        let filas = std::slice::from_raw_parts(
            (&raw const (*tabla).Table).cast::<windows::Win32::NetworkManagement::IpHelper::MIB_IF_ROW2>(),
            (*tabla).NumEntries as usize,
        );
        let suma = filas
            .iter()
            .filter(|f| {
                let marcas = f.InterfaceAndOperStatusFlags._bitfield;
                marcas & DE_VERDAD != 0 && marcas & FILTRO == 0 && f.OperStatus == IfOperStatusUp
            })
            .fold((0, 0), |s, f| (s.0 + f.InOctets, s.1 + f.OutOctets));
        FreeMibTable(tabla.cast());
        Some(suma)
    }
}

/// El primer nombre de quien usa el equipo, para saludar.
fn usuario() -> String {
    let mut letras = [0u16; 256];
    let mut largo = letras.len() as u32;
    let entero = if unsafe { GetUserNameExW(NameDisplay, Some(PWSTR(letras.as_mut_ptr())), &mut largo) } {
        String::from_utf16_lossy(&letras[..largo as usize])
    } else {
        String::new()
    };
    let entero = if entero.trim().is_empty() { std::env::var("USERNAME").unwrap_or_default() } else { entero };
    let primero = entero.split_whitespace().next().unwrap_or_default();
    let mut c = primero.chars();
    c.next().map_or(String::new(), |p| p.to_uppercase().chain(c).collect())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todos_los_nombres_estan_en_los_otros_idiomas() {
        let faltan: Vec<_> = PARA_TEXTO.iter().chain(&PARA_MEDIR).chain(&PARA_GRAFICO).map(|d| d.1).filter(|t| !idioma::traducido(t)).collect();
        assert!(faltan.is_empty(), "faltan en en.txt o en pt.txt: {faltan:?}");
    }

    fn datos() -> Datos {
        let mut d = Datos::de_muestra(&Datos::nuevos());
        d.t = SYSTEMTIME { wYear: 2026, wMonth: 12, wDay: 23, wDayOfWeek: 3, wHour: 22, wMinute: 5, ..Default::default() };
        d.hora12 = true;
        d
    }

    #[test]
    fn arma_los_textos() {
        let d = datos();
        let e = |t: &str| expandir(t, |c| d.texto(c));
        assert_eq!(e("{h}:{min} {ampm}"), "10:05 PM");
        assert_eq!(e("{saludo}, hoy es {fecha_larga}"), "Buenas noches, hoy es miércoles 23 de diciembre");
        assert_eq!(e("CPU {cpu}% y {inventado} {"), "CPU 34% y {inventado} {");
        assert_eq!(e("{temperatura} {clima}"), "24° Casi despejado");
        assert_eq!(e("{bajada}"), "3,2 MB/s");
    }

    #[test]
    fn los_que_se_ofrecen_existen() {
        let d = datos();
        for (clave, _) in PARA_TEXTO.iter().filter(|c| !["faltan_dias", "dato"].contains(&c.0)) {
            assert!(d.texto(clave).is_some(), "{clave}");
        }
        for (clave, _) in PARA_MEDIR {
            let n = d.numero(clave).unwrap_or(-1.0);
            assert!((0.0..=100.0).contains(&n), "{clave} {n}");
        }
        for (clave, _) in PARA_GRAFICO {
            assert_eq!(d.historia(clave).len(), HISTORIA);
        }
        assert!((d.numero("avance_año").unwrap() - 97.7).abs() < 0.3);
    }

    #[test]
    fn sabe_que_medir() {
        assert_eq!(Necesita::para("{hora}"), Necesita::default());
        assert!(Necesita::para("{hora_segundos}").segundos);
        assert!(Necesita::para("cpu").equipo && !Necesita::para("cpu").musica);
        assert!(Necesita::para("Suena {cancion}").musica);
    }

    /// Si un dato cambia y nadie lo sabe, se queda pegado en la pantalla.
    #[test]
    fn cada_dato_pide_lo_suyo() {
        type Cambio = (&'static str, fn(&mut Datos), fn(&Necesita) -> bool);
        let cambios: [Cambio; 4] = [
            ("equipo", |d| (d.cpu, d.memoria, d.disco, d.red) = (71.0, (3 << 30, 32 << 30), (20 << 30, 900 << 30), (9.0e6, 8.0e6)), |n| n.equipo),
            ("clima", |d| (d.clima, d.sin_clima) = (None, "…"), |n| n.clima),
            ("música", |d| d.musica = None, |n| n.musica),
            ("segundos", |d| d.t.wSecond = 40, |n| n.segundos),
        ];
        let ocultos = ["anio", "viento", "ram_total", "avance_anio"];
        let claves = PARA_TEXTO.iter().chain(&PARA_MEDIR).chain(&PARA_GRAFICO).map(|c| c.0).chain(ocultos);
        for clave in claves.filter(|c| !c.starts_with("avance_")) {
            for (que, cambiar, pide) in &cambios {
                let (antes, mut despues) = (datos(), datos());
                cambiar(&mut despues);
                if (antes.texto(clave), antes.numero(clave)) != (despues.texto(clave), despues.numero(clave)) {
                    assert!(pide(&Necesita::para(clave)) && pide(&Necesita::para(&format!("Hay {{{clave}}}"))), "{clave} necesita {que}");
                }
            }
        }
    }

    #[test]
    fn mide_este_equipo() {
        let mut d = Datos::nuevos();
        let que = Necesita { equipo: true, ..Default::default() };
        d.medir(que, "");
        let primera = d.medido();
        d.medir(que, "");
        assert!(primera.is_some() && d.medido() == primera, "no mide dos veces seguidas");
        assert!(d.memoria.1 > 1 << 28 && d.disco.1 > 1 << 28);
    }
}
