// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! El clima de la ciudad elegida. Los datos son de Open-Meteo.com, que es gratis y no pide cuenta.
//!
//! Se pregunta solo si hay algo que lo muestre, cada media hora.

use crate::idioma::{self, Idioma, tr, tr_con};
use crate::internet::{self, Tipo};
use crate::json::Json;
use crate::reloj;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::System::Time::{DYNAMIC_TIME_ZONE_INFORMATION, GetDynamicTimeZoneInformation};

const CADA: Duration = Duration::from_secs(30 * 60);
/// La respuesta no pasa de unas pocas letras: esto sobra.
const TOPE: usize = 256 << 10;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Clima {
    pub ciudad: String,
    pub temperatura: f32,
    pub sensacion: f32,
    pub humedad: f32,
    pub viento: f32,
    pub codigo: u8,
    pub de_dia: bool,
    pub dias: Vec<Dia>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Dia {
    /// Qué día de la semana es, con el domingo en 0. Sin eso, es hoy.
    pub dia: Option<u8>,
    pub codigo: u8,
    pub maxima: f32,
    pub minima: f32,
    /// Probabilidad de lluvia.
    pub lluvia: f32,
}

/// Por qué no se pudo saber el clima.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Falla {
    /// Ninguna ciudad se llama así.
    NoEsta,
    /// No se pudo hablar con el servicio, y con qué error de Windows.
    SinConexion(u32),
    /// El servicio contestó con un error, y con cuál.
    Respondio(u32),
    NoSeEntiende,
}

impl Falla {
    /// Cuánto se espera para preguntar de nuevo, sin molestar a un servicio que es gratis.
    fn espera(self) -> Duration {
        match self {
            Falla::SinConexion(_) => Duration::from_secs(60),
            Falla::NoSeEntiende | Falla::Respondio(500..) => Duration::from_secs(5 * 60),
            Falla::NoEsta | Falla::Respondio(_) => CADA,
        }
    }

    /// Lo que se muestra en los ajustes.
    pub fn explicada(self) -> String {
        match self {
            Falla::NoEsta => tr("No encontré esa ciudad. Prueba escribiéndola junto con su país, como «Santiago, Chile».").into(),
            Falla::SinConexion(n) => tr_con(
                "Open-Meteo.com, de donde viene el clima, no contesta (error {n}). Puede ser la conexión a internet: se vuelve a preguntar en un minuto.",
                &[("n", &n)],
            ),
            Falla::Respondio(n) => {
                tr_con("Open-Meteo.com, de donde viene el clima, contestó con el error {n}. Se vuelve a preguntar en un rato.", &[("n", &n)])
            }
            Falla::NoSeEntiende => tr("Open-Meteo.com, de donde viene el clima, contestó algo que no se entiende. Se vuelve a preguntar en un rato.").into(),
        }
    }
}

struct Guardado {
    ciudad: String,
    clima: Option<Clima>,
    falla: Option<Falla>,
    cuando: Instant,
}

static GUARDADO: Mutex<Option<Guardado>> = Mutex::new(None);

/// Lo último que se supo de esa ciudad.
pub fn actual(ciudad: &str) -> Option<Clima> {
    GUARDADO.lock().ok()?.as_ref().filter(|g| g.ciudad == ciudad)?.clima.clone()
}

/// Por qué no se sabe el clima de esa ciudad, si se preguntó y no resultó.
pub fn falla(ciudad: &str) -> Option<Falla> {
    GUARDADO.lock().ok()?.as_ref().filter(|g| g.ciudad == ciudad && g.clima.is_none())?.falla
}

/// Lo que va en un widget mientras no hay clima.
pub fn en_su_lugar(ciudad: &str) -> &'static str {
    match falla(ciudad) {
        _ if ciudad.is_empty() => tr("Elige tu ciudad en los ajustes"),
        None => tr("Buscando el clima…"),
        Some(Falla::NoEsta) => tr("No encontré esa ciudad"),
        Some(Falla::SinConexion(_)) => tr("Sin conexión"),
        Some(_) => tr("El clima no responde"),
    }
}

/// Pregunta de nuevo si hace falta, y llama a `aviso` al tener respuesta.
pub fn consultar(ciudad: &str, aviso: impl Fn() + Send + 'static) {
    static EN_CAMINO: AtomicBool = AtomicBool::new(false);
    let vigente = GUARDADO.lock().is_ok_and(|g| {
        let al_dia = |g: &Guardado| g.ciudad == ciudad && g.cuando.elapsed() < g.falla.map_or(CADA, Falla::espera);
        g.as_ref().is_some_and(al_dia)
    });
    if ciudad.is_empty() || vigente || EN_CAMINO.swap(true, Ordering::Relaxed) {
        return;
    }
    let ciudad = ciudad.to_string();
    std::thread::spawn(move || {
        let nuevo = pedir(&ciudad);
        if let Ok(mut g) = GUARDADO.lock() {
            // Si esta vez falló, se sigue mostrando lo anterior de la misma ciudad.
            let anterior = g.take().filter(|a| a.ciudad == ciudad).and_then(|a| a.clima);
            let falla = nuevo.as_ref().err().copied();
            *g = Some(Guardado { ciudad, clima: nuevo.ok().or(anterior), falla, cuando: Instant::now() });
        }
        EN_CAMINO.store(false, Ordering::Relaxed);
        aviso();
    });
}

fn servidor(cual: &str) -> String {
    #[cfg(feature = "demo")]
    if let Ok(s) = std::env::var("DEMO_CLIMA") {
        return s;
    }
    format!("https://{cual}.open-meteo.com")
}

/// Pregunta como un programa y, si no resulta, una vez más como lo haría un navegador.
fn leer(url: String) -> Result<Json, Falla> {
    let mut falla = Falla::SinConexion(0);
    for tipo in [Tipo::Dato, Tipo::Pagina] {
        match internet::pedir_hasta(&url, tipo, TOPE) {
            Ok(r) => return Json::leer(&String::from_utf8_lossy(&r.datos)).ok_or(Falla::NoSeEntiende),
            Err(e) => falla = internet::respondio(&e).map_or(Falla::SinConexion(e.code().0 as u32 & 0xFFFF), Falla::Respondio),
        }
    }
    Err(falla)
}

fn pedir(ciudad: &str) -> Result<Clima, Falla> {
    let nombre = internet::codificar(ciudad);
    let lugares = leer(format!("{}/v1/search?name={nombre}&count=1&language={}&format=json", servidor("geocoding-api"), idioma::actual().clave()))?;
    let lugar = lugares.en("results").elemento(0);
    let (Some(lat), Some(lon)) = (lugar.en("latitude").numero(), lugar.en("longitude").numero()) else { return Err(Falla::NoEsta) };
    let pronostico = leer(format!(
        "{}/v1/forecast?latitude={lat:.2}&longitude={lon:.2}\
         &current=temperature_2m,apparent_temperature,relative_humidity_2m,is_day,weather_code,wind_speed_10m\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max&timezone=auto&forecast_days=6",
        servidor("api")
    ))?;
    let nombre = lugar.en("name").texto().unwrap_or(ciudad);
    desde(&pronostico, nombre).ok_or(Falla::NoSeEntiende)
}

fn desde(j: &Json, ciudad: &str) -> Option<Clima> {
    let (ahora, diario) = (j.en("current"), j.en("daily"));
    let n = |clave: &str| ahora.en(clave).numero().unwrap_or(0.0);
    let del_dia = |clave: &str, i: usize| diario.en(clave).elemento(i).numero().unwrap_or(0.0);
    let cuantos = diario.en("time").largo();
    let dias = (0..cuantos)
        .map(|i| Dia {
            dia: diario.en("time").elemento(i).texto().and_then(dia_de_la_semana),
            codigo: del_dia("weather_code", i) as u8,
            maxima: del_dia("temperature_2m_max", i),
            minima: del_dia("temperature_2m_min", i),
            lluvia: del_dia("precipitation_probability_max", i),
        })
        .collect();
    Some(Clima {
        ciudad: ciudad.to_string(),
        temperatura: ahora.en("temperature_2m").numero()?,
        sensacion: n("apparent_temperature"),
        humedad: n("relative_humidity_2m"),
        viento: n("wind_speed_10m"),
        codigo: n("weather_code") as u8,
        de_dia: n("is_day") != 0.0,
        dias,
    })
}

/// De "2026-12-23" a 3, que es miércoles.
fn dia_de_la_semana(fecha: &str) -> Option<u8> {
    let (anio, mes, dia) = reloj::leer_fecha(fecha)?;
    Some(((reloj::dia_absoluto(anio, mes, dia) + 3) % 7) as u8)
}

pub fn descripcion(codigo: u8) -> &'static str {
    match codigo {
        0 => tr("Despejado"),
        1 => tr("Casi despejado"),
        2 => tr("Parcialmente nublado"),
        3 => tr("Nublado"),
        45 | 48 => tr("Neblina"),
        51..=57 => tr("Llovizna"),
        61..=67 => tr("Lluvia"),
        71..=77 => tr("Nieve"),
        80..=82 => tr("Chubascos"),
        85 | 86 => tr("Chubascos de nieve"),
        95..=99 => tr("Tormenta eléctrica"),
        _ => tr("Sin datos"),
    }
}

/// Una ciudad para partir, según la zona horaria del equipo. No se consulta la ubicación.
pub fn ciudad_probable() -> &'static str {
    let mut z = DYNAMIC_TIME_ZONE_INFORMATION::default();
    unsafe { GetDynamicTimeZoneInformation(&mut z) };
    let largo = z.TimeZoneKeyName.iter().position(|c| *c == 0).unwrap_or(z.TimeZoneKeyName.len());
    let zona = String::from_utf16_lossy(&z.TimeZoneKeyName[..largo]);
    // Algunas zonas cubren países de varios idiomas: ahí se elige por el de la app.
    match (zona.as_str(), idioma::actual()) {
        ("GMT Standard Time", Idioma::Pt) => return "Lisboa",
        ("Romance Standard Time", Idioma::En | Idioma::Pt) => return "Paris",
        _ => {}
    }
    match zona.as_str() {
        "Pacific SA Standard Time" => "Santiago, Chile",
        "Magallanes Standard Time" => "Punta Arenas, Chile",
        "Argentina Standard Time" => "Buenos Aires, Argentina",
        "Montevideo Standard Time" => "Montevideo, Uruguay",
        "Paraguay Standard Time" => "Asunción, Paraguay",
        "SA Western Standard Time" => "La Paz, Bolivia",
        "SA Pacific Standard Time" => "Bogotá, Colombia",
        "Venezuela Standard Time" => "Caracas, Venezuela",
        "Central America Standard Time" => "Ciudad de Guatemala",
        "Central Standard Time (Mexico)" => "Ciudad de México",
        "Romance Standard Time" => "Madrid, España",
        "E. South America Standard Time" => "São Paulo",
        "Central Brazilian Standard Time" => "Cuiabá",
        "SA Eastern Standard Time" => "Fortaleza",
        "Bahia Standard Time" => "Salvador, Brasil",
        "Eastern Standard Time" => "New York",
        "Central Standard Time" => "Chicago",
        "Mountain Standard Time" => "Denver",
        "US Mountain Standard Time" => "Phoenix",
        "Pacific Standard Time" => "Los Angeles",
        "Alaskan Standard Time" => "Anchorage",
        "Hawaiian Standard Time" => "Honolulu",
        "Atlantic Standard Time" => "Halifax",
        "GMT Standard Time" => "London",
        "W. Europe Standard Time" => "Berlin",
        "Central European Standard Time" => "Warsaw",
        "Central Europe Standard Time" => "Prague",
        "India Standard Time" => "New Delhi",
        "China Standard Time" => "Beijing",
        "Tokyo Standard Time" => "Tokyo",
        "Singapore Standard Time" => "Singapore",
        "AUS Eastern Standard Time" => "Sydney",
        "New Zealand Standard Time" => "Auckland",
        "South Africa Standard Time" => "Johannesburg",
        _ => "",
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_la_respuesta() {
        let j = r#"{"current":{"time":"2026-12-23T22:30","temperature_2m":24.3,"apparent_temperature":23.0,"relative_humidity_2m":41,"is_day":0,"weather_code":2,"wind_speed_10m":9.4},
            "daily":{"time":["2026-12-23","2026-12-24"],"weather_code":[0,61],"temperature_2m_max":[31.2,29.8],"temperature_2m_min":[14.0,13.1],"precipitation_probability_max":[0,65]}}"#;
        let c = desde(&Json::leer(j).unwrap(), "Santiago").unwrap();
        assert_eq!((c.temperatura, c.codigo, c.de_dia, c.dias.len()), (24.3, 2, false, 2));
        assert_eq!((c.dias[1].dia, c.dias[1].codigo, c.dias[1].lluvia), (Some(4), 61, 65.0));
        assert!(desde(&Json::leer("{}").unwrap(), "x").is_none());
        assert_eq!(dia_de_la_semana("2027-01-01"), Some(5));
        assert_eq!((dia_de_la_semana("0000-00-00"), dia_de_la_semana("20262026-12-23"), dia_de_la_semana("0001-01-01")), (None, None, Some(1)));
    }

    /// Le pregunta al servicio de verdad. Se corre aparte, con `cargo test contesta -- --ignored --nocapture`.
    #[test]
    #[ignore = "usa internet"]
    fn contesta_el_servicio() {
        let pronostico = "/v1/forecast?latitude=-33.46&longitude=-70.65&current=temperature_2m";
        for url in [servidor("geocoding-api") + "/v1/search?name=Santiago%2C%20Chile&count=1", servidor("api") + pronostico] {
            for (cual, tipo) in [("dato", Tipo::Dato), ("página", Tipo::Pagina)] {
                match internet::pedir_hasta(&url, tipo, TOPE) {
                    Ok(r) => eprintln!("{url} como {cual}: {}", String::from_utf8_lossy(&r.datos)),
                    Err(e) => eprintln!("{url} como {cual}: falló {e:?}"),
                }
            }
        }
        let c = pedir("Santiago, Chile");
        eprintln!("{c:?}");
        assert!(c.is_ok_and(|c| c.dias.len() == 6 && (-30.0..50.0).contains(&c.temperatura)));
    }

    #[test]
    fn dice_por_que_no_hay_clima() {
        assert_eq!(en_su_lugar(""), "Elige tu ciudad en los ajustes");
        let poner = |clima, falla| *GUARDADO.lock().unwrap() = Some(Guardado { ciudad: "A".into(), clima, falla, cuando: Instant::now() });
        poner(None, Some(Falla::NoEsta));
        assert_eq!((en_su_lugar("A"), en_su_lugar("B")), ("No encontré esa ciudad", "Buscando el clima…"));
        poner(None, Some(Falla::Respondio(429)));
        assert_eq!((en_su_lugar("A"), Falla::Respondio(429).espera()), ("El clima no responde", CADA));
        assert!(Falla::Respondio(429).explicada().contains("error 429"));
        // Mientras haya algo anterior que mostrar, no se dice nada.
        poner(Some(Clima::default()), Some(Falla::SinConexion(12007)));
        assert_eq!((falla("A"), actual("A").is_some()), (None, true));
    }
}
