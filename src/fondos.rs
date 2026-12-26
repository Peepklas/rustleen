// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Los fondos de pantalla: cuáles hay, cuál está puesto y qué color les va a las barras.

use crate::ajustes::{Ajustes, Num};
use crate::lienzo::{Color, Imagen};
use crate::wallpaper_engine;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::{DWPOS_FILL, DesktopWallpaper, IDesktopWallpaper};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_APP, WM_CLOSE};
use windows::core::{HSTRING, PCWSTR, Result, w};

/// Ventana de control del proceso que dibuja el fondo.
pub const CLASE_MOTOR: PCWSTR = w!("RustleenFondo");
/// Le avisa que cambiaron los ajustes.
pub const WM_RELEER: u32 = WM_APP + 1;

#[derive(Clone, PartialEq, Debug, Default)]
pub enum Fondo {
    /// El que tenga puesto Windows. No se hace nada.
    #[default]
    DeWindows,
    /// Uno animado propio.
    Animado(Efecto),
    /// Un video, reproducido por el motor propio.
    Video(String),
    /// Una foto. La muestra el mismo Windows, así que no gasta nada.
    Foto(String),
    /// Un fondo de Wallpaper Engine, por su `project.json`. Lo dibuja Wallpaper Engine.
    WallpaperEngine(String),
}

impl Fondo {
    pub fn a_texto(&self) -> String {
        match self {
            Fondo::DeWindows => "windows".into(),
            Fondo::Animado(e) => format!("animado {}", e.dato().clave),
            Fondo::Video(r) => format!("video {r}"),
            Fondo::Foto(r) => format!("foto {r}"),
            Fondo::WallpaperEngine(r) => format!("wallpaper_engine {r}"),
        }
    }

    pub fn de_texto(texto: &str) -> Self {
        let (tipo, resto) = texto.split_once(' ').unwrap_or((texto, ""));
        match tipo {
            "animado" => EFECTOS.iter().find(|e| e.clave == resto).map_or(Fondo::DeWindows, |e| Fondo::Animado(e.cual)),
            "video" if !resto.is_empty() => Fondo::Video(resto.into()),
            "foto" if !resto.is_empty() => Fondo::Foto(resto.into()),
            "wallpaper_engine" if !resto.is_empty() => Fondo::WallpaperEngine(resto.into()),
            _ => Fondo::DeWindows,
        }
    }

    /// Un archivo que eligió la persona: video o foto, según su extensión.
    pub fn de_archivo(ruta: &str) -> Option<Self> {
        let extension = ruta.rsplit('.').next().unwrap_or_default().to_lowercase();
        if VIDEOS.contains(&extension.as_str()) {
            Some(Fondo::Video(ruta.into()))
        } else if FOTOS.contains(&extension.as_str()) {
            Some(Fondo::Foto(ruta.into()))
        } else {
            None
        }
    }

    /// ¿Lo dibuja el motor propio?
    pub fn usa_motor(&self) -> bool {
        matches!(self, Fondo::Animado(_) | Fondo::Video(_))
    }
}

pub const VIDEOS: [&str; 6] = ["mp4", "m4v", "mov", "wmv", "webm", "mkv"];
pub const FOTOS: [&str; 6] = ["jpg", "jpeg", "png", "bmp", "webp", "gif"];

// ---- Fondos animados ----

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Efecto {
    Aurora,
    Olas,
    Nebulosa,
    Viaje,
    Burbujas,
    Neon,
}

pub struct DatoEfecto {
    pub cual: Efecto,
    pub clave: &'static str,
    pub nombre: &'static str,
    /// Sus colores originales: el del fondo, el principal y el de la luz.
    pub colores: [Color; 3],
    pub vista: &'static [u8],
}

const fn c(rgb: u32) -> Color {
    Color::nuevo((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255)
}

macro_rules! efecto {
    ($cual:ident, $clave:literal, $nombre:literal, $a:literal, $b:literal, $c:literal) => {
        DatoEfecto {
            cual: Efecto::$cual,
            clave: $clave,
            nombre: $nombre,
            colores: [c($a), c($b), c($c)],
            vista: include_bytes!(concat!("../recursos/fondos/", $clave, ".jpg")),
        }
    };
}

// En el mismo orden que `Efecto` y que los casos de `fondos.hlsl`.
pub const EFECTOS: [DatoEfecto; 6] = [
    efecto!(Aurora, "aurora", "Aurora", 0x050A1C, 0x1FB58F, 0x8C6BFF),
    efecto!(Olas, "olas", "Olas", 0x071330, 0x2563D9, 0x7FE0FF),
    efecto!(Nebulosa, "nebulosa", "Nebulosa", 0x07051A, 0x7A2BD6, 0xFF6FB1),
    efecto!(Viaje, "viaje", "Viaje", 0x03040C, 0x3B6CFF, 0xE8F1FF),
    efecto!(Burbujas, "burbujas", "Burbujas", 0x160A2B, 0xE0457B, 0xFFB057),
    efecto!(Neon, "neon", "Neón", 0x12052B, 0xFF2E93, 0x25D6FF),
];

impl Efecto {
    pub fn dato(self) -> &'static DatoEfecto {
        &EFECTOS[self as usize]
    }
}

/// Otros colores para los fondos animados. El primero deja los originales de cada uno.
pub const PALETAS: [(&str, [Color; 3]); 7] = [
    ("Originales", [c(0), c(0), c(0)]),
    ("Océano", [c(0x04121F), c(0x0E7FA8), c(0x7CF3E4)]),
    ("Bosque", [c(0x06140D), c(0x2E8B57), c(0xD6F28A)]),
    ("Fuego", [c(0x1A0606), c(0xE2482D), c(0xFFC857)]),
    ("Violeta", [c(0x0F0820), c(0x7C4DFF), c(0xF0A6FF)]),
    ("Rosa", [c(0x1D0A18), c(0xE75A9B), c(0xFFD9E8)]),
    ("Noche", [c(0x07080C), c(0x4A5878), c(0xC9D6F2)]),
];

/// Los tres colores con que se dibuja un fondo animado.
pub fn colores(e: Efecto, a: &Ajustes) -> [Color; 3] {
    match a.num(Num::Paleta) as usize {
        0 => e.dato().colores,
        n => PALETAS.get(n).map_or(e.dato().colores, |p| p.1),
    }
}

// ---- Ponerlos ----

/// Pone el fondo elegido. `antes` es el que había.
pub fn poner(a: &mut Ajustes, antes: &Fondo) {
    if !a.fondo.usa_motor() {
        avisar_motor(); // al leer los ajustes, ve que ya no hace falta y se cierra
    }
    if matches!(antes, Fondo::WallpaperEngine(_)) && !matches!(a.fondo, Fondo::WallpaperEngine(_)) {
        wallpaper_engine::ordenar(&["stop"]); // si no, los dos dibujarían en el mismo lugar
    }
    match &a.fondo {
        Fondo::Animado(_) | Fondo::Video(_) => abrir_motor(),
        Fondo::Foto(ruta) => {
            if !matches!(antes, Fondo::Foto(_)) {
                a.foto_de_windows = foto_puesta().unwrap_or_default();
            }
            let _ = poner_foto(ruta);
        }
        Fondo::WallpaperEngine(proyecto) => wallpaper_engine::poner(proyecto),
        Fondo::DeWindows => {}
    }
    // Al dejar una foto elegida aquí, vuelve la que tenía Windows.
    if matches!(antes, Fondo::Foto(_)) && !matches!(a.fondo, Fondo::Foto(_)) && !a.foto_de_windows.is_empty() {
        let _ = poner_foto(&std::mem::take(&mut a.foto_de_windows));
    }
}

fn motor() -> Option<HWND> {
    unsafe { FindWindowW(CLASE_MOTOR, None) }.ok()
}

pub fn motor_abierto() -> bool {
    motor().is_some()
}

/// Abre el proceso que dibuja el fondo o, si ya está abierto, le avisa del cambio.
pub fn abrir_motor() {
    if motor().is_some() {
        avisar_motor();
    } else if let Ok(yo) = std::env::current_exe() {
        let _ = std::process::Command::new(yo).arg("--fondo").spawn();
    }
}

/// Le dice al motor que lea los ajustes de nuevo.
pub fn avisar_motor() {
    if let Some(v) = motor() {
        let _ = unsafe { PostMessageW(Some(v), WM_RELEER, WPARAM(0), LPARAM(0)) };
    }
}

pub fn cerrar_motor() {
    if let Some(v) = motor() {
        let _ = unsafe { PostMessageW(Some(v), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
}

fn poner_foto(ruta: &str) -> Result<()> {
    unsafe {
        let escritorio: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
        escritorio.SetPosition(DWPOS_FILL)?;
        escritorio.SetWallpaper(None, &HSTRING::from(ruta))
    }
}

/// La foto que Windows tiene puesta.
pub fn foto_puesta() -> Option<String> {
    unsafe {
        let escritorio: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).ok()?;
        let ruta = escritorio.GetWallpaper(None).ok()?;
        let texto = ruta.to_string().ok();
        CoTaskMemFree(Some(ruta.0.cast()));
        texto.filter(|t| !t.is_empty())
    }
}

// ---- El color del fondo ----

/// El color más vivo y presente de una imagen, para usarlo en las barras.
pub fn color_vivo(i: &Imagen) -> Option<Color> {
    // Se reparten los puntos en 24 tonos, y cada uno pesa según lo vivo que es.
    let mut tonos = [(0.0f32, [0.0f32; 3]); 24];
    for p in i.px.iter().step_by(7) {
        let rgb = [16, 8, 0].map(|k| (p >> k & 255) as f32 / 255.0);
        let (mayor, menor) = (rgb.iter().copied().fold(0.0, f32::max), rgb.iter().copied().fold(1.0, f32::min));
        let vida = mayor - menor;
        if vida < 0.12 || mayor < 0.2 {
            continue;
        }
        let peso = vida * vida * mayor;
        let celda = &mut tonos[(tono(rgb, mayor, vida) * 24.0) as usize % 24];
        celda.0 += peso;
        for (suma, canal) in celda.1.iter_mut().zip(rgb) {
            *suma += canal * peso;
        }
    }
    let (peso, suma) = tonos.into_iter().max_by(|a, b| a.0.total_cmp(&b.0))?;
    let [r, g, b] = suma.map(|s| (s / peso * 255.0) as u8);
    (peso > i.px.len() as f32 * 0.0004).then(|| Color::nuevo(r, g, b, 255))
}

/// De 0 a 1, la vuelta del círculo de colores.
fn tono(rgb: [f32; 3], mayor: f32, vida: f32) -> f32 {
    let [r, g, b] = rgb;
    let h = if mayor == r {
        (g - b) / vida
    } else if mayor == g {
        2.0 + (b - r) / vida
    } else {
        4.0 + (r - g) / vida
    };
    (h / 6.0).rem_euclid(1.0)
}

/// El color que las barras toman del fondo puesto. `None` si no se pudo saber.
pub fn color_de(a: &Ajustes) -> Option<Color> {
    let vivo = |ruta: &str| crate::imagenes::de_archivo(ruta, 160, 100).and_then(|i| color_vivo(&i));
    match &a.fondo {
        Fondo::Animado(e) => Some(colores(*e, a)[1]),
        Fondo::Video(r) | Fondo::Foto(r) => vivo(r),
        Fondo::WallpaperEngine(proyecto) => {
            let obra = wallpaper_engine::leer(proyecto.as_ref())?;
            obra.color.filter(|c| c.es_vivo()).or_else(|| vivo(&obra.vista))
        }
        Fondo::DeWindows => vivo(&foto_puesta()?),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todos_los_nombres_estan_en_los_otros_idiomas() {
        let faltan: Vec<_> = EFECTOS.iter().map(|e| e.nombre).filter(|t| !crate::idioma::traducido(t)).collect();
        assert!(faltan.is_empty(), "faltan en en.txt o en pt.txt: {faltan:?}");
    }

    #[test]
    fn van_en_orden_y_se_guardan_bien() {
        assert!(EFECTOS.iter().enumerate().all(|(i, e)| e.cual as usize == i));
        let todos = [
            Fondo::DeWindows,
            Fondo::Animado(Efecto::Neon),
            Fondo::Video("C:\\Mis videos\\mar.mp4".into()),
            Fondo::Foto("D:\\a b.png".into()),
            Fondo::WallpaperEngine("C:\\x\\project.json".into()),
        ];
        for f in todos {
            assert_eq!(Fondo::de_texto(&f.a_texto()), f);
        }
        assert_eq!(Fondo::de_texto("animado inventado"), Fondo::DeWindows);
        assert_eq!(Fondo::de_archivo("C:\\a.MP4"), Some(Fondo::Video("C:\\a.MP4".into())));
        assert_eq!(Fondo::de_archivo("C:\\a.txt"), None);
    }

    #[test]
    fn encuentra_el_color_vivo() {
        // Mucho gris, algo de rojo y más azul: gana el azul.
        let px = (0..7000)
            .map(|i| match i % 10 {
                0 | 1 => 0xFFD0_2020,
                2..=5 => 0xFF20_50E0,
                _ => 0xFF80_8080,
            })
            .collect();
        let c = color_vivo(&Imagen { ancho: 100, alto: 70, px }).unwrap();
        assert!(c.b > 200 && c.r < 60, "{c:?}");
        assert_eq!(color_vivo(&Imagen { ancho: 10, alto: 10, px: vec![0xFF77_7777; 100] }), None);
    }
}
