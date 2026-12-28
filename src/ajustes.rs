// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ajustes y apps fijadas.
//!
//! La primera vez se traen de Seelen UI, si está instalado: qué se esconde, las medidas del
//! dock y las apps que tenías fijadas. Después se guardan en dos archivos de texto propios.

use crate::archivos::{self, Leido};
use crate::fondos::Fondo;
use crate::idioma::tr;
use crate::json::Json;
use crate::lienzo::Color;
use crate::logos;
use crate::modulos::Modulo;
use std::path::{Path, PathBuf};

/// Un ajuste de sí o no.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Si {
    Borde,
    VerBarra,
    EsconderBarra,
    Hora12,
    Segundos,
    VerDock,
    EsconderDock,
    NombresDock,
    VerInicio,
    VerEscritorio,
    VerPapelera,
    VerMusica,
    VerWidgets,
    WidgetsFijos,
    CederASeelen,
    PausarTapado,
    PausarBateria,
    FondoConMusica,
    FondoConSonido,
    IconosDeWindows,
    MusicaConPortada,
    IconoReproductor,
    AvisarVersion,
    EsconderBarraDeWindows,
    InicioPropio,
    TeclaWindows,
    VolumenPropio,
    PanelPropio,
}

/// Un ajuste con cifra.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Num {
    Letra,
    Esquinas,
    TamanoBarra,
    TransparenciaBarra,
    MargenBarra,
    TamanoDock,
    TransparenciaDock,
    Separacion,
    Icono,
    Relleno,
    Margen,
    Aumento,
    Paleta,
    Velocidad,
    EsperaBarra,
    EsperaDock,
    TamanoVolumen,
    RatoVolumen,
}

/// Un ajuste con varias opciones. Se guarda y se compara por la clave de cada una.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    Modo,
    Acento,
    Pantallas,
    LadoBarra,
    FormaBarra,
    Fecha,
    LadoDock,
    MarcaDock,
    Idioma,
    AtajoBuscador,
    AlturaVolumen,
    LadoVolumen,
}

pub struct DatoSi {
    cual: Si,
    clave: &'static str,
    /// En español. Para mostrarlo se pide con `texto()`.
    texto: &'static str,
    inicial: bool,
}

pub struct DatoNum {
    cual: Num,
    clave: &'static str,
    texto: &'static str,
    inicial: f32,
    pub min: f32,
    pub max: f32,
    pub paso: f32,
    pub unidad: &'static str,
}

pub struct DatoOp {
    cual: Op,
    clave: &'static str,
    texto: &'static str,
    /// La clave y el nombre de cada una, en español. La primera es la inicial.
    pub opciones: &'static [(&'static str, &'static str)],
}

const fn si(cual: Si, clave: &'static str, texto: &'static str, inicial: bool) -> DatoSi {
    DatoSi { cual, clave, texto, inicial }
}

const fn num(cual: Num, clave: &'static str, texto: &'static str, inicial: f32, rango: (f32, f32, f32), unidad: &'static str) -> DatoNum {
    DatoNum { cual, clave, texto, inicial, min: rango.0, max: rango.1, paso: rango.2, unidad }
}

const fn op(cual: Op, clave: &'static str, texto: &'static str, opciones: &'static [(&'static str, &'static str)]) -> DatoOp {
    DatoOp { cual, clave, texto, opciones }
}

// En el mismo orden que `Si`, `Num` y `Op`.
const SIES: [DatoSi; 28] = [
    si(Si::Borde, "borde", "Borde fino", true),
    si(Si::VerBarra, "ver_barra", "Mostrar la barra", true),
    si(Si::EsconderBarra, "esconder_barra", "Esconder cuando no la uso", false),
    si(Si::Hora12, "hora12", "Hora con AM y PM", false),
    si(Si::Segundos, "segundos", "Mostrar los segundos", false),
    si(Si::VerDock, "ver_dock", "Mostrar el dock", true),
    si(Si::EsconderDock, "esconder_dock", "Esconder cuando no lo uso", true),
    si(Si::NombresDock, "nombres_dock", "Mostrar el nombre al pasar el mouse", true),
    si(Si::VerInicio, "ver_inicio", "Inicio", true),
    si(Si::VerEscritorio, "ver_escritorio", "Mostrar escritorio", true),
    si(Si::VerPapelera, "ver_papelera", "Papelera", true),
    si(Si::VerMusica, "ver_musica", "Música que suena", true),
    si(Si::VerWidgets, "ver_widgets", "Mostrar los widgets", true),
    si(Si::WidgetsFijos, "widgets_fijos", "Dejarlos fijos en su lugar", false),
    si(Si::CederASeelen, "ceder_a_seelen", "Esconder esta barra y este dock mientras esté abierto", true),
    si(Si::PausarTapado, "pausar_tapado", "Pausar si una ventana lo tapa", true),
    si(Si::PausarBateria, "pausar_bateria", "Pausar al usar la batería", true),
    si(Si::FondoConMusica, "fondo_con_musica", "Moverse con la música", true),
    si(Si::FondoConSonido, "fondo_con_sonido", "Sonido del video", false),
    si(Si::IconosDeWindows, "iconos_de_windows", "Papelera y escritorio con las imágenes de Windows", true),
    si(Si::MusicaConPortada, "musica_con_portada", "Música con los colores de la portada", true),
    si(Si::IconoReproductor, "icono_reproductor", "Ícono del reproductor sobre la portada", true),
    si(Si::AvisarVersion, "avisar_version", "Avisar cuando salga una versión nueva", true),
    si(Si::EsconderBarraDeWindows, "esconder_barra_de_windows", "Esconder la barra de tareas de Windows", false),
    si(Si::InicioPropio, "inicio_propio", "Menú Inicio de RUSTLEEN", true),
    si(Si::TeclaWindows, "tecla_windows", "Abrirlo con la tecla Windows", true),
    si(Si::VolumenPropio, "volumen_propio", "Aviso de volumen de RUSTLEEN", true),
    si(Si::PanelPropio, "panel_propio", "Panel rápido de RUSTLEEN", true),
];

const NUMS: [DatoNum; 18] = [
    num(Num::Letra, "tamano_letra", "Tamaño de la letra", 100.0, (80.0, 140.0, 5.0), " %"),
    num(Num::Esquinas, "esquinas", "Esquinas redondas", 100.0, (0.0, 200.0, 10.0), " %"),
    num(Num::TamanoBarra, "tamano_barra", "Tamaño", 100.0, (70.0, 150.0, 5.0), " %"),
    num(Num::TransparenciaBarra, "transparencia_barra", "Transparencia", 10.0, (0.0, 90.0, 5.0), " %"),
    num(Num::MargenBarra, "margen_barra", "Distancia al borde", 6.0, (0.0, 30.0, 1.0), ""),
    num(Num::TamanoDock, "tamano_dock", "Tamaño", 100.0, (60.0, 180.0, 5.0), " %"),
    num(Num::TransparenciaDock, "transparencia_dock", "Transparencia", 25.0, (0.0, 90.0, 5.0), " %"),
    num(Num::Separacion, "separacion", "Separación entre íconos", 8.0, (0.0, 24.0, 1.0), ""),
    num(Num::Icono, "icono", "Tamaño de los íconos", 40.0, (16.0, 200.0, 1.0), ""),
    num(Num::Relleno, "relleno", "Espacio por dentro", 8.0, (0.0, 40.0, 1.0), ""),
    num(Num::Margen, "margen", "Distancia al borde", 8.0, (0.0, 60.0, 1.0), ""),
    num(Num::Aumento, "aumento", "Crecer al pasar el mouse", 0.0, (0.0, 100.0, 5.0), " %"),
    num(Num::Paleta, "paleta", "Colores", 0.0, (0.0, 20.0, 1.0), ""),
    num(Num::Velocidad, "velocidad", "Velocidad", 100.0, (20.0, 200.0, 10.0), " %"),
    num(Num::EsperaBarra, "espera_barra", "Tiempo antes de esconderse", 1.0, (0.0, 10.0, 0.5), " s"),
    num(Num::EsperaDock, "espera_dock", "Tiempo antes de esconderse", 1.0, (0.0, 10.0, 0.5), " s"),
    num(Num::TamanoVolumen, "tamano_volumen", "Tamaño", 100.0, (70.0, 160.0, 5.0), " %"),
    num(Num::RatoVolumen, "rato_volumen", "Tiempo a la vista", 1.5, (0.5, 5.0, 0.5), " s"),
];

const OPS: [DatoOp; 12] = [
    op(Op::Modo, "modo", "Modo", &[("windows", "Como Windows"), ("oscuro", "Oscuro"), ("claro", "Claro")]),
    op(Op::Acento, "acento", "Color principal", &[("fondo", "Del fondo"), ("windows", "De Windows"), ("propio", "Elegirlo")]),
    op(Op::Pantallas, "pantallas", "Mostrar la barra y el dock en", &[("todas", "Todas las pantallas"), ("principal", "Solo la principal")]),
    op(Op::LadoBarra, "lado_barra", "Lugar", &[("arriba", "Arriba"), ("abajo", "Abajo")]),
    op(Op::FormaBarra, "forma_barra", "Forma", &[("islas", "Islas"), ("completa", "Completa"), ("nada", "Sin fondo")]),
    op(Op::Fecha, "fecha", "Fecha", &[("corta", "mié 23 dic"), ("larga", "miércoles 23"), ("numeros", "23/12"), ("nada", "Sin fecha")]),
    op(Op::LadoDock, "lado_dock", "Lugar", &[("abajo", "Abajo"), ("izquierda", "Izquierda"), ("derecha", "Derecha")]),
    op(Op::MarcaDock, "marca_dock", "Marca de las abiertas", &[("raya", "Puntos y raya"), ("puntos", "Solo puntos"), ("nada", "Ninguna")]),
    // Cada idioma lleva su nombre como se escribe en él: así lo encuentra quien no entiende el que está puesto.
    op(Op::Idioma, "idioma", "Idioma", &[("windows", "El de Windows [idioma]"), ("es", "Español"), ("en", "English"), ("pt", "Português")]),
    op(Op::AtajoBuscador, "atajo_buscador", "Buscador de apps", &[("alt", "Alt + Espacio"), ("ctrl_alt", "Ctrl + Alt + Espacio"), ("nada", "Sin atajo")]),
    op(Op::AlturaVolumen, "altura_volumen", "Altura", &[("abajo", "Abajo"), ("medio", "Al medio"), ("arriba", "Arriba")]),
    op(Op::LadoVolumen, "lado_volumen", "Lado", &[("centro", "Centro"), ("izquierda", "Izquierda"), ("derecha", "Derecha")]),
];

impl DatoSi {
    pub fn texto(&self) -> &'static str {
        tr(self.texto)
    }
}

impl DatoNum {
    pub fn texto(&self) -> &'static str {
        tr(self.texto)
    }
}

impl DatoOp {
    pub fn texto(&self) -> &'static str {
        tr(self.texto)
    }
}

impl Si {
    pub fn dato(self) -> &'static DatoSi {
        &SIES[self as usize]
    }
}

impl Num {
    pub fn dato(self) -> &'static DatoNum {
        &NUMS[self as usize]
    }
}

impl Op {
    pub fn dato(self) -> &'static DatoOp {
        &OPS[self as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ajustes {
    si: [bool; SIES.len()],
    num: [f32; NUMS.len()],
    op: [u8; OPS.len()],
    /// El color principal, cuando se elige a mano.
    pub acento: Color,
    /// El color de las barras. Sin elegir, es el del modo claro u oscuro.
    pub color_barras: Option<Color>,
    /// La tipografía. Vacía es la de Windows.
    pub letra: String,
    /// La ciudad del clima.
    pub ciudad: String,
    /// Lo que lleva la barra: a la izquierda, al centro y a la derecha.
    pub modulos: [Vec<Modulo>; 3],
    pub fondo: Fondo,
    /// Los videos y fotos que se han usado, del más nuevo al más viejo.
    pub recientes: Vec<String>,
    /// La foto que tenía Windows antes de poner una desde aquí, para poder volver.
    pub foto_de_windows: String,
    /// La imagen elegida a mano para algunas apps del dock: de cuál es, y el archivo.
    pub imagenes: Vec<(String, String)>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            si: SIES.each_ref().map(|d| d.inicial),
            num: NUMS.each_ref().map(|d| d.inicial),
            op: [0; OPS.len()],
            acento: Color::nuevo(76, 154, 255, 255),
            color_barras: None,
            letra: String::new(),
            ciudad: String::new(),
            modulos: [vec![Modulo::Ventana], vec![Modulo::Reloj], vec![Modulo::Peso, Modulo::Red, Modulo::Volumen, Modulo::Bateria, Modulo::Avisos]],
            fondo: Fondo::DeWindows,
            recientes: Vec::new(),
            foto_de_windows: String::new(),
            imagenes: Vec::new(),
        }
    }
}

impl Ajustes {
    pub fn si(&self, cual: Si) -> bool {
        self.si[cual as usize]
    }

    pub fn num(&self, cual: Num) -> f32 {
        self.num[cual as usize]
    }

    pub fn poner_si(&mut self, cual: Si, valor: bool) {
        self.si[cual as usize] = valor;
    }

    /// ¿Está elegida esta opción?
    pub fn es(&self, cual: Op, clave: &str) -> bool {
        debug_assert!(cual.dato().opciones.iter().any(|o| o.0 == clave), "{cual:?} no tiene {clave}");
        self.opcion(cual) == clave
    }

    pub fn opcion(&self, cual: Op) -> &'static str {
        cual.dato().opciones[self.op[cual as usize] as usize].0
    }

    pub fn poner_op(&mut self, cual: Op, clave: &str) {
        if let Some(i) = cual.dato().opciones.iter().position(|o| o.0 == clave) {
            self.op[cual as usize] = i as u8;
        }
    }

    /// La imagen elegida para una app, si tiene.
    pub fn imagen_de(&self, quien: &str) -> Option<&str> {
        self.imagenes.iter().find(|i| i.0.eq_ignore_ascii_case(quien)).map(|i| i.1.as_str())
    }

    /// Le pone una imagen a una app, o con `None` la deja con la suya.
    pub fn poner_imagen(&mut self, quien: &str, ruta: Option<&str>) {
        self.imagenes.retain(|i| !i.0.eq_ignore_ascii_case(quien));
        self.imagenes.extend(ruta.map(|r| (quien.to_string(), r.to_string())));
    }

    /// Deja la cifra dentro de su rango y en su paso.
    pub fn poner_num(&mut self, cual: Num, valor: f32) {
        let d = cual.dato();
        self.num[cual as usize] = ((valor / d.paso).round() * d.paso).clamp(d.min, d.max);
    }
}

/// Una app fijada en el dock.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Fija {
    pub nombre: String,
    /// Identificador con que Windows agrupa sus ventanas.
    pub id: String,
    /// Lo que se abre al hacer clic.
    pub abrir: String,
    pub argumentos: String,
    /// Otro .exe que también es suyo (el de Steam, por ejemplo, no es el que se abre).
    pub programa: String,
    /// Archivo de su ícono, si no es el del programa.
    pub icono: String,
}

pub fn cargar() -> (Ajustes, Vec<Fija>) {
    let guardados = solo_ajustes();
    let fijas = leer_archivo("dock.txt").map(|t| leer_fijas(&t));
    match (guardados, fijas) {
        (Some(a), Some(f)) => (a, f),
        (a, f) => {
            let (de_seelen, sus_apps) = de_seelen().unwrap_or_else(|| (Ajustes::default(), por_defecto()));
            let resultado = (a.unwrap_or(de_seelen), f.unwrap_or(sus_apps));
            guardar_ajustes(&resultado.0);
            guardar_fijas(&resultado.1);
            resultado
        }
    }
}

/// Los ajustes guardados, sin las apps. Lo usa también el proceso del fondo.
pub fn solo_ajustes() -> Option<Ajustes> {
    leer_archivo("ajustes.txt").map(|t| leer_ajustes(&t))
}

pub fn guardar_ajustes(a: &Ajustes) {
    archivos::guardar(&carpeta().join("ajustes.txt"), &escribir_ajustes(a));
}

pub fn escribir_ajustes(a: &Ajustes) -> String {
    let sies = SIES.iter().map(|d| format!("{} = {}\r\n", d.clave, if a.si(d.cual) { "si" } else { "no" }));
    let nums = NUMS.iter().map(|d| format!("{} = {}\r\n", d.clave, a.num(d.cual)));
    let ops = OPS.iter().map(|d| format!("{} = {}\r\n", d.clave, a.opcion(d.cual)));
    let modulos = LADOS.iter().zip(&a.modulos).map(|(clave, lista)| format!("{clave} = {}\r\n", Modulo::escribir(lista)));
    let otros = [
        format!("acento_propio = {}\r\n", a.acento.a_texto()),
        format!("color_barras = {}\r\n", a.color_barras.map_or("modo".to_string(), Color::a_texto)),
        format!("letra = {}\r\n", a.letra),
        format!("ciudad = {}\r\n", a.ciudad),
        format!("fondo = {}\r\n", a.fondo.a_texto()),
        format!("foto_de_windows = {}\r\n", a.foto_de_windows),
    ];
    let recientes = a.recientes.iter().map(|r| format!("reciente = {r}\r\n"));
    let imagenes = a.imagenes.iter().map(|(quien, ruta)| format!("imagen_app = {quien} | {ruta}\r\n"));
    ops.chain(sies).chain(nums).chain(modulos).chain(otros).chain(recientes).chain(imagenes).collect()
}

const LADOS: [&str; 3] = ["barra_izquierda", "barra_centro", "barra_derecha"];

pub fn leer_ajustes(texto: &str) -> Ajustes {
    let mut a = Ajustes::default();
    aplicar(&mut a, texto);
    a
}

/// Separa una línea como "modo = claro". Si no es una de esas, queda todo como clave.
pub fn partir(linea: &str) -> (&str, &str) {
    let (clave, valor) = linea.split_once('=').unwrap_or((linea, ""));
    (clave.trim(), valor.trim())
}

/// Cambia solo lo que el texto nombra. Así se aplican también los estilos ya hechos.
pub fn aplicar(a: &mut Ajustes, texto: &str) {
    for (clave, valor) in texto.lines().filter(|l| l.contains('=')).map(partir) {
        if let Some(d) = SIES.iter().find(|d| d.clave == clave) {
            a.poner_si(d.cual, valor == "si");
        } else if let Some(d) = NUMS.iter().find(|d| d.clave == clave) {
            a.poner_num(d.cual, valor.parse().ok().filter(|n: &f32| n.is_finite()).unwrap_or(d.inicial));
        } else if let Some(d) = OPS.iter().find(|d| d.clave == clave) {
            a.poner_op(d.cual, valor);
        } else if let Some(i) = LADOS.iter().position(|l| *l == clave) {
            a.modulos[i] = Modulo::leer(valor);
        } else {
            match clave {
                "acento_propio" => a.acento = Color::de_texto(valor).unwrap_or(a.acento),
                "color_barras" => a.color_barras = Color::de_texto(valor),
                "letra" => a.letra = valor.to_string(),
                "ciudad" => a.ciudad = valor.to_string(),
                "fondo" => a.fondo = Fondo::de_texto(valor),
                "foto_de_windows" => a.foto_de_windows = valor.to_string(),
                "reciente" if !valor.is_empty() => a.recientes.push(valor.to_string()),
                "imagen_app" => {
                    if let Some((quien, ruta)) = valor.split_once(" | ") {
                        a.poner_imagen(quien, Some(ruta));
                    }
                }
                // Así se guardaba en la versión 0.4.
                "color_del_fondo" if valor == "no" => a.poner_op(Op::Acento, "windows"),
                "ver_ventana" | "ver_ram" | "ver_red" | "ver_volumen" | "ver_bateria" | "ver_avisos" if valor == "no" => {
                    let fuera = match clave {
                        "ver_ventana" => Modulo::Ventana,
                        "ver_ram" => Modulo::Peso,
                        "ver_red" => Modulo::Red,
                        "ver_volumen" => Modulo::Volumen,
                        "ver_bateria" => Modulo::Bateria,
                        _ => Modulo::Avisos,
                    };
                    a.modulos.iter_mut().for_each(|l| l.retain(|m| *m != fuera));
                }
                _ => {}
            }
        }
    }
}

pub fn guardar_fijas(fijas: &[Fija]) {
    archivos::guardar(&carpeta().join("dock.txt"), &escribir_fijas(fijas));
}

fn escribir_fijas(fijas: &[Fija]) -> String {
    let limpio = |s: &String| s.replace(['\t', '\r', '\n'], " ");
    let linea = |f: &Fija| [&f.nombre, &f.id, &f.abrir, &f.argumentos, &f.programa, &f.icono].map(limpio).join("\t") + "\r\n";
    fijas.iter().map(linea).collect()
}

fn leer_fijas(texto: &str) -> Vec<Fija> {
    texto
        .lines()
        .filter_map(|l| {
            let mut c = l.split('\t').map(str::to_string);
            let mut campo = || c.next().unwrap_or_default();
            let f = Fija { nombre: campo(), id: campo(), abrir: campo(), argumentos: campo(), programa: campo(), icono: campo() };
            (!f.abrir.is_empty()).then_some(f)
        })
        .collect()
}

pub fn leer_widgets() -> Option<String> {
    leer_archivo("widgets.txt")
}

pub fn guardar_widgets(texto: &str) {
    archivos::guardar(&carpeta().join("widgets.txt"), texto);
}

fn leer_archivo(archivo: &str) -> Option<String> {
    // El dock y los widgets pueden estar vacíos, si alguien los quitó todos. Los ajustes, nunca.
    match archivos::leer(&carpeta().join(archivo), |t| archivo != "ajustes.txt" || t.contains('=')) {
        Leido::Texto(t) => Some(t),
        Leido::Nada | Leido::Tomado => None,
    }
}

/// Al quitar la app: borra sus archivos, y la carpeta si quedó vacía.
/// Borra lo que esta app guardó en una carpeta, y la carpeta si queda vacía.
pub fn borrar(carpeta: &Path) {
    for archivo in ["ajustes.txt", "dock.txt", "widgets.txt", "portada", "errores.txt"] {
        archivos::borrar(&carpeta.join(archivo));
    }
    logos::borrar_todos(carpeta);
    let _ = std::fs::remove_dir(carpeta);
}

/// Al instalarla encima de Barra Nativa, se queda con sus ajustes, sus widgets y sus logos.
pub fn traer_de_barra_nativa() {
    mudar(&datos_de_apps().join(BARRA_NATIVA), &carpeta());
}

/// Si aquí ya hay ajustes, no se toca nada. Lo de allá se borra recién cuando se copió completo.
fn mudar(alla: &Path, aqui: &Path) {
    let tiene = |c: &Path| c.join("ajustes.txt").exists();
    if tiene(alla) && !tiene(aqui) && archivos::copiar_todo(alla, aqui, "ajustes.txt").is_ok() {
        borrar(alla);
    }
}

pub fn datos_de_apps() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
}

/// Como se llamaba la app hasta la 0.6.4.
pub const BARRA_NATIVA: &str = "Barra Nativa";

/// Donde esta app guarda lo suyo.
pub fn carpeta() -> PathBuf {
    datos_de_apps().join("RUSTLEEN")
}

/// Para quien no usa Seelen UI: lo básico, que después se cambia con el clic derecho.
fn por_defecto() -> Vec<Fija> {
    let windows = std::env::var("SystemRoot").unwrap_or("C:\\Windows".into());
    vec![Fija {
        nombre: tr("Explorador de archivos").into(),
        id: "Microsoft.Windows.Explorer".into(),
        abrir: format!("{windows}\\explorer.exe"),
        ..Default::default()
    }]
}

// ---- Seelen UI ----

fn configuracion_de_seelen() -> Option<Json> {
    let texto = std::fs::read_to_string(datos_de_apps().join("com.seelen.seelen-ui").join("settings.json")).ok()?;
    Json::leer(&texto)
}

/// Cómo muestra algo Seelen UI.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Muestra {
    #[default]
    Nada,
    /// Aparece al llevar el mouse al borde.
    Escondida,
    Siempre,
}

/// Cómo muestra Seelen UI su barra y su dock. Sirve para no ponerse encima.
pub fn seelen_muestra() -> [Muestra; 2] {
    muestra_de_seelen(&configuracion_de_seelen().unwrap_or(Json::Nulo))
}

fn muestra_de_seelen(c: &Json) -> [Muestra; 2] {
    ["@seelen/fancy-toolbar", "@seelen/weg"].map(|cual| {
        let de = c.en("byWidget").en(cual);
        if *de.en("enabled") == Json::Logico(false) {
            Muestra::Nada
        } else if de.en("hideMode").texto() == Some("Always") {
            Muestra::Escondida
        } else {
            Muestra::Siempre
        }
    })
}

/// Lee la configuración de Seelen UI. Nunca la modifica.
pub fn de_seelen() -> Option<(Ajustes, Vec<Fija>)> {
    let ajustes = ajustes_de_seelen(&configuracion_de_seelen()?);
    let dock = datos_de_apps().join("com.seelen.seelen-ui").join("data").join("seelen-weg").join("state.yml");
    let fijas = fijas_de_seelen(&std::fs::read_to_string(dock).unwrap_or_default());
    Some((ajustes, if fijas.is_empty() { por_defecto() } else { fijas }))
}

fn ajustes_de_seelen(j: &Json) -> Ajustes {
    let mut a = Ajustes::default();
    let (barra, dock) = (j.en("byWidget").en("@seelen/fancy-toolbar"), j.en("byWidget").en("@seelen/weg"));
    for (cual, de) in [(Si::EsconderBarra, barra), (Si::EsconderDock, dock)] {
        if let Some(modo) = de.en("hideMode").texto() {
            a.poner_si(cual, modo != "Never");
        }
    }
    for (cual, clave) in [(Num::Icono, "size"), (Num::Relleno, "padding"), (Num::Separacion, "spaceBetweenItems"), (Num::Margen, "margin")] {
        if let Some(n) = dock.en(clave).numero() {
            a.poner_num(cual, n);
        }
    }
    // En su formato, "A" es la marca de AM y PM.
    a.poner_si(Si::Hora12, j.en("dateFormat").texto().is_some_and(|f| f.contains(['A', 'a'])));
    a
}

/// Saca las apps fijadas del estado del dock, que Seelen guarda en YAML.
fn fijas_de_seelen(yaml: &str) -> Vec<Fija> {
    let mut lista = Vec::new();
    let mut campos: Option<Vec<(String, String)>> = None;
    for linea in yaml.lines().chain(["fin"]) {
        if !linea.starts_with(' ') {
            // Empieza otro elemento: se guarda el anterior.
            if let Some(c) = campos.take() {
                lista.extend(fija_desde(&c));
            }
            if linea == "- type: AppOrFile" {
                campos = Some(Vec::new());
            }
        } else if let (Some(c), Some((clave, valor))) = (&mut campos, linea.trim().split_once(": ")) {
            c.push((clave.to_string(), sin_comillas(valor)));
        }
    }
    lista
}

fn fija_desde(campos: &[(String, String)]) -> Option<Fija> {
    let valor = |clave: &str| {
        let v = campos.iter().find(|(c, _)| c == clave).map(|(_, v)| v.as_str());
        v.filter(|v| *v != "null").unwrap_or_default().to_string()
    };
    if valor("pinned") != "true" {
        return None;
    }
    let (id, ruta, orden) = (valor("umid"), valor("path"), valor("command"));
    // Las apps de la Tienda se abren por su identificador: su ruta cambia con cada versión.
    let abrir = if !orden.is_empty() {
        orden
    } else if id.contains('!') || ruta.is_empty() && !id.is_empty() {
        format!("shell:AppsFolder\\{id}")
    } else {
        ruta.clone()
    };
    if abrir.is_empty() {
        return None; // no dice cómo abrirla
    }
    let programa = if ruta.to_lowercase().ends_with(".exe") && ruta != abrir { ruta } else { String::new() };
    Some(Fija { nombre: valor("displayName"), id, abrir, argumentos: valor("args"), programa, ..Default::default() })
}

fn sin_comillas(v: &str) -> String {
    let v = v.trim();
    if let Some(d) = v.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')) {
        return d.replace("''", "'");
    }
    if let Some(d) = v.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
        return d.replace("\\\\", "\\").replace("\\\"", "\"");
    }
    v.to_string()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todos_los_nombres_estan_en_los_otros_idiomas() {
        let textos = SIES.iter().map(|d| d.texto).chain(NUMS.iter().map(|d| d.texto)).chain(OPS.iter().map(|d| d.texto));
        // Los ejemplos de fecha se arman con la de hoy, y cada idioma lleva su nombre tal como se escribe en él.
        let de_opciones =
            OPS.iter().filter(|d| d.cual != Op::Fecha).flat_map(|d| d.opciones).map(|o| o.1).filter(|n| !["Español", "English", "Português"].contains(n));
        let faltan: Vec<_> = textos.chain(de_opciones).chain(["Sin fecha"]).filter(|t| !crate::idioma::traducido(t)).collect();
        assert!(faltan.is_empty(), "faltan en en.txt o en pt.txt: {faltan:?}");
    }

    const JSON: &str = r#"{ "byWidget": {
        "@seelen/fancy-toolbar": { "enabled": true, "hideMode": "Always", "itemSize": 16, "padding": 8 },
        "@seelen/weg": { "hideMode": "Never", "margin": 6, "padding": 10, "size": 48, "spaceBetweenItems": 4, "x": { "y": 1 } } },
        "dateFormat": "ddd D MMM, hh:mm A" }"#;

    const YAML: &str = "isReorderDisabled: false\nleft:\n- type: Plugin\n  id: a\n  plugin: '@default/weg-start-menu'\ncenter:\n\
- type: AppOrFile\n  id: b\n  displayName: Steam\n  umid: Valve.Steam.Client\n  path: C:\\Steam\\bin\\steamwebhelper.exe\n  pinned: true\n  relaunch:\n    command: C:\\Steam\\Steam.exe\n    args: null\n\
- type: AppOrFile\n  id: c\n  displayName: Spotify\n  umid: SpotifyAB.SpotifyMusic_abc!Spotify\n  path: C:\\Program Files\\WindowsApps\\Spotify_1.0\\SpotifyMigrator.exe\n  pinned: true\n  relaunch: null\n\
- type: AppOrFile\n  id: d\n  displayName: 'Riot: Client'\n  umid: null\n  path: C:\\Riot Games\\Riot Client.exe\n  pinned: true\n  relaunch: null\n\
- type: AppOrFile\n  id: e\n  displayName: Panel de control\n  umid: Microsoft.Windows.ControlPanel\n  path: C:\\Windows\\explorer.exe\n  pinned: false\n  relaunch: null\n\
right:\n- type: Media\n  id: f\n";

    #[test]
    fn las_listas_van_en_orden() {
        assert!(SIES.iter().enumerate().all(|(i, d)| d.cual as usize == i));
        assert!(NUMS.iter().enumerate().all(|(i, d)| d.cual as usize == i && d.min <= d.inicial && d.inicial <= d.max));
        assert!(OPS.iter().enumerate().all(|(i, d)| d.cual as usize == i && d.opciones.len() > 1));
    }

    #[test]
    fn sabe_que_muestra_seelen() {
        assert_eq!(muestra_de_seelen(&Json::leer(JSON).unwrap()), [Muestra::Escondida, Muestra::Siempre]);
        let apagada = JSON.replacen("\"enabled\": true", "\"enabled\": false", 1);
        assert_eq!(muestra_de_seelen(&Json::leer(&apagada).unwrap())[0], Muestra::Nada);
        // Sin configuración, viene con las dos cosas a la vista.
        assert_eq!(muestra_de_seelen(&Json::Nulo), [Muestra::Siempre; 2]);
    }

    #[test]
    fn trae_los_ajustes_de_seelen() {
        let a = ajustes_de_seelen(&Json::leer(JSON).unwrap());
        assert_eq!([Si::EsconderBarra, Si::EsconderDock, Si::Hora12].map(|s| a.si(s)), [true, false, true]);
        assert_eq!([Num::Icono, Num::Relleno, Num::Separacion, Num::Margen].map(|n| a.num(n)), [48.0, 10.0, 4.0, 6.0]);
    }

    #[test]
    fn trae_solo_las_apps_fijadas_y_sabe_abrirlas() {
        let f = fijas_de_seelen(YAML);
        let resumen: Vec<_> = f.iter().map(|f| (f.nombre.as_str(), f.abrir.as_str(), f.programa.as_str())).collect();
        assert_eq!(
            resumen,
            [
                ("Steam", "C:\\Steam\\Steam.exe", "C:\\Steam\\bin\\steamwebhelper.exe"),
                ("Spotify", "shell:AppsFolder\\SpotifyAB.SpotifyMusic_abc!Spotify", "C:\\Program Files\\WindowsApps\\Spotify_1.0\\SpotifyMigrator.exe"),
                ("Riot: Client", "C:\\Riot Games\\Riot Client.exe", ""),
            ]
        );
        assert_eq!(f[2].id, "");
        // Sin ruta, por su identificador. Sin nada, no va: quedaría un ícono que no abre.
        let f = fijas_de_seelen(
            "- type: AppOrFile\n  umid: Valve.Steam.Client\n  path: null\n  pinned: true\n- type: AppOrFile\n  displayName: Nada\n  pinned: true\n",
        );
        assert_eq!(f.iter().map(|f| f.abrir.as_str()).collect::<Vec<_>>(), ["shell:AppsFolder\\Valve.Steam.Client"]);
    }

    #[test]
    fn lo_guardado_se_lee_igual() {
        let f = fijas_de_seelen(YAML);
        assert_eq!(leer_fijas(&escribir_fijas(&f)), f);
        let mut a = Ajustes::default();
        a.poner_si(Si::Borde, false);
        a.poner_op(Op::LadoDock, "izquierda");
        a.color_barras = Color::de_texto("#102030");
        a.letra = "Comic Sans MS".into();
        a.modulos[0] = vec![Modulo::Inicio, Modulo::Texto("CPU {cpu} | a = b".into()), Modulo::Ventana];
        a.modulos[1].clear();
        a.poner_num(Num::TamanoDock, 83.0);
        a.fondo = Fondo::Video("C:\\Mis videos\\mar = azul.mp4".into());
        a.recientes = vec!["C:\\Mis videos\\mar = azul.mp4".into(), "D:\\b.png".into()];
        a.poner_imagen("Chrome.127.0.0.1_/", Some("C:\\a = b.png"));
        a.poner_imagen("c:\\juego.exe", Some("D:\\c.png"));
        assert_eq!(a.num(Num::TamanoDock), 85.0, "queda en su paso");
        assert_eq!(leer_ajustes(&escribir_ajustes(&a)), a);
        a.poner_imagen("Chrome.127.0.0.1_/", None);
        assert_eq!((a.imagen_de("Chrome.127.0.0.1_/"), a.imagen_de("c:\\juego.exe")), (None, Some("D:\\c.png")));
        // Windows no distingue mayúsculas en estos nombres.
        assert_eq!(a.imagen_de("C:\\Juego.EXE"), Some("D:\\c.png"));
        a.poner_imagen("C:\\JUEGO.exe", Some("D:\\d.png"));
        assert_eq!((a.imagenes.len(), a.imagen_de("c:\\juego.exe")), (1, Some("D:\\d.png")));
        // Los archivos de la versión anterior traían menos cosas.
        let viejo = leer_ajustes("esconder_dock = no\r\nicono = 5\r\nhora12 = si\r\nbasura\r\n");
        assert!(!viejo.si(Si::EsconderDock) && viejo.si(Si::Hora12) && viejo.si(Si::VerMusica));
        assert_eq!(viejo.num(Num::Icono), 16.0);
        let v04 = leer_ajustes("color_del_fondo = no\r\nver_ram = no\r\nver_red = si\r\nver_ventana = no\r\n");
        assert!(v04.es(Op::Acento, "windows"));
        assert_eq!(v04.modulos, [vec![], vec![Modulo::Reloj], vec![Modulo::Red, Modulo::Volumen, Modulo::Bateria, Modulo::Avisos]]);
    }

    #[test]
    fn se_queda_con_lo_de_barra_nativa() {
        let base = std::env::temp_dir().join(format!("rustleen-prueba-mudar-{}", std::process::id()));
        let [nueva, vieja] = ["RUSTLEEN", "Barra Nativa"].map(|n| base.join(n));
        let leer = |c: &Path, a: &str| std::fs::read_to_string(c.join(a)).unwrap_or_default();
        mudar(&vieja, &nueva);
        assert!(!nueva.exists(), "no había nada");

        let escribir = || {
            std::fs::create_dir_all(vieja.join("logos")).unwrap();
            for (archivo, texto) in [("ajustes.txt", "modo = claro"), ("widgets.txt", "[widget]"), ("logos\\1.logo", "x")] {
                std::fs::write(vieja.join(archivo), texto).unwrap();
            }
        };
        escribir();
        mudar(&vieja, &nueva);
        assert_eq!([leer(&nueva, "ajustes.txt"), leer(&nueva, "widgets.txt"), leer(&nueva, "logos\\1.logo")], ["modo = claro", "[widget]", "x"]);
        assert!(!vieja.exists());
        // Si ya hay unos nuevos, mandan esos, y los otros no se pierden.
        escribir();
        std::fs::write(nueva.join("ajustes.txt"), "modo = oscuro").unwrap();
        mudar(&vieja, &nueva);
        assert_eq!((leer(&nueva, "ajustes.txt"), leer(&vieja, "ajustes.txt")), ("modo = oscuro".into(), "modo = claro".into()));
        std::fs::remove_dir_all(base).unwrap();
    }
}
