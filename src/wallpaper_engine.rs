// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Conexión con Wallpaper Engine: ver tus fondos y ponerlos sin abrir su ventana.
//!
//! Usa su control oficial por línea de comandos (`wallpaper64.exe -control …`) y solo lee
//! los archivos que Steam deja en el equipo.
//! <https://help.wallpaperengine.io/en/functionality/cli.html>

use crate::json::Json;
use crate::lienzo::Color;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
use windows::core::w;

const APP_EN_STEAM: &str = "431960";

#[derive(Clone, PartialEq, Debug)]
pub struct Obra {
    pub titulo: String,
    pub vista: String,
    pub proyecto: String,
    /// Si es un simple video, su archivo: el motor propio puede reproducirlo con menos RAM.
    pub video: Option<String>,
    /// El color que su autor eligió para el tema.
    pub color: Option<Color>,
}

/// Las carpetas donde Steam instala juegos. Puede haber varias, en distintos discos.
fn bibliotecas() -> Vec<PathBuf> {
    let Some(steam) = carpeta_de_steam() else { return Vec::new() };
    let lista = std::fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")).unwrap_or_default();
    let mut carpetas = rutas_en(&lista);
    carpetas.insert(0, steam);
    sin_repetir(carpetas)
}

/// La misma carpeta escrita de dos maneras cuenta una vez: Steam anota la suya en minúsculas en el registro
/// y con mayúsculas en su lista, y con las dos todos los fondos salían dobles.
fn sin_repetir(carpetas: Vec<PathBuf>) -> Vec<PathBuf> {
    let igual = |c: &PathBuf| c.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase();
    let mut vistas = Vec::new();
    carpetas
        .into_iter()
        .filter(|c| {
            let k = igual(c);
            !vistas.contains(&k) && {
                vistas.push(k);
                true
            }
        })
        .collect()
}

fn carpeta_de_steam() -> Option<PathBuf> {
    let mut letras = [0u16; 520];
    let mut bytes = size_of_val(&letras) as u32;
    let (clave, valor) = (w!("Software\\Valve\\Steam"), w!("SteamPath"));
    unsafe { RegGetValueW(HKEY_CURRENT_USER, clave, valor, RRF_RT_REG_SZ, None, Some(letras.as_mut_ptr().cast()), Some(&mut bytes)) }.ok().ok()?;
    let largo = (bytes as usize / 2).saturating_sub(1);
    Some(PathBuf::from(String::from_utf16_lossy(&letras[..largo]).replace('/', "\\")))
}

/// Las líneas `"path"  "D:\\SteamLibrary"` de la lista de Steam.
fn rutas_en(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|l| {
            let mut partes = l.split('"').skip(1).step_by(2);
            (partes.next()? == "path").then(|| PathBuf::from(partes.next().unwrap_or_default().replace("\\\\", "\\")))
        })
        .collect()
}

/// El programa, si está instalado.
pub fn programa() -> Option<PathBuf> {
    bibliotecas().iter().find_map(|b| {
        let carpeta = b.join("steamapps").join("common").join("wallpaper_engine");
        ["wallpaper64.exe", "wallpaper32.exe"].iter().map(|n| carpeta.join(n)).find(|r| r.is_file())
    })
}

/// Todos los fondos que hay en el equipo: los suscritos, los propios y los que trae.
pub fn obras() -> Vec<Obra> {
    let mut lista: Vec<Obra> = bibliotecas()
        .iter()
        .flat_map(|b| {
            let apps = b.join("steamapps");
            let propios = apps.join("common").join("wallpaper_engine").join("projects");
            [apps.join("workshop").join("content").join(APP_EN_STEAM), propios.join("myprojects"), propios.join("defaultprojects")]
        })
        .filter_map(|c| std::fs::read_dir(c).ok())
        .flatten()
        .filter_map(|e| leer(&e.ok()?.path().join("project.json")))
        .collect();
    lista.sort_by_key(|o| (o.titulo.to_lowercase(), o.proyecto.to_lowercase()));
    lista.dedup_by_key(|o| o.proyecto.to_lowercase());
    lista
}

pub fn leer(proyecto: &Path) -> Option<Obra> {
    let j = Json::leer(&std::fs::read_to_string(proyecto).ok()?)?;
    obra_desde(&j, proyecto)
}

fn obra_desde(j: &Json, proyecto: &Path) -> Option<Obra> {
    let carpeta = proyecto.parent()?;
    // Los archivos se buscan solo dentro de la carpeta del fondo.
    let dentro = |clave: &str| {
        let nombre = j.en(clave).texto()?;
        let seguro = !nombre.is_empty() && !nombre.contains("..") && !nombre.contains(':') && !nombre.starts_with(['\\', '/']);
        seguro.then(|| carpeta.join(nombre.replace('/', "\\")).display().to_string())
    };
    let tipo = j.en("type").texto()?.to_lowercase();
    Some(Obra {
        titulo: j.en("title").texto().filter(|t| !t.trim().is_empty()).unwrap_or(crate::idioma::tr("Sin título")).trim().to_string(),
        vista: dentro("preview").unwrap_or_default(),
        proyecto: proyecto.display().to_string(),
        video: (tipo == "video").then(|| dentro("file")).flatten(),
        color: j.en("general").en("properties").en("schemecolor").en("value").texto().and_then(color_de),
    })
}

/// "0.1 0.5 1" → un color.
fn color_de(texto: &str) -> Option<Color> {
    let n: Vec<u8> = texto.split_whitespace().filter_map(|n| n.parse::<f32>().ok()).map(|n| (n.clamp(0.0, 1.0) * 255.0) as u8).collect();
    if let [r, g, b] = n[..] { Some(Color::nuevo(r, g, b, 255)) } else { None }
}

// ---- Órdenes ----

/// Le manda una orden, como `pause` o `mute`. Si no está abierto, no hace nada.
pub fn ordenar(orden: &[&str]) {
    if let Some(exe) = programa().filter(|_| esta_abierto()) {
        let _ = Command::new(&exe).arg("-control").args(orden).spawn();
    }
}

/// Pone uno de sus fondos. Va en otro hilo porque puede que primero haya que abrirlo.
pub fn poner(proyecto: &str) {
    let proyecto = proyecto.to_string();
    std::thread::spawn(move || {
        let Some(exe) = programa() else { return };
        if !esta_abierto() {
            let _ = Command::new(&exe).current_dir(exe.parent().unwrap_or(Path::new("."))).arg("-silent").spawn();
            for _ in 0..40 {
                std::thread::sleep(Duration::from_millis(500));
                if esta_abierto() {
                    break;
                }
            }
            std::thread::sleep(Duration::from_secs(2)); // recién abierto todavía no escucha órdenes
        }
        ordenar(&["play"]);
        ordenar(&["openWallpaper", "-file", &proyecto]);
    });
}

pub fn esta_abierto() -> bool {
    crate::memoria::nombres_abiertos().iter().any(|n| n.eq_ignore_ascii_case("wallpaper64.exe") || n.eq_ignore_ascii_case("wallpaper32.exe"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn encuentra_las_bibliotecas_de_steam() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\Juegos\"\n\t}\n}";
        assert_eq!(rutas_en(vdf), [PathBuf::from("C:\\Program Files (x86)\\Steam"), PathBuf::from("D:\\Juegos")]);
    }

    #[test]
    fn lee_un_fondo() {
        let ruta = Path::new("C:\\w\\123\\project.json");
        let texto = r#"{"general":{"properties":{"schemecolor":{"type":"color","value":"0 0.5 1"}}},"title":" Mar ","type":"Video","file":"mar.mp4","preview":"preview.gif"}"#;
        let o = obra_desde(&Json::leer(texto).unwrap(), ruta).unwrap();
        assert_eq!((o.titulo.as_str(), o.video.as_deref()), ("Mar", Some("C:\\w\\123\\mar.mp4")));
        assert_eq!(o.color, Some(Color::nuevo(0, 127, 255, 255)));
        let escena = obra_desde(&Json::leer(r#"{"type":"scene","file":"scene.json","preview":"..\\..\\x.jpg"}"#).unwrap(), ruta).unwrap();
        assert_eq!((escena.titulo.as_str(), escena.video, escena.vista.as_str()), ("Sin título", None, ""), "no sale de su carpeta");
    }

    #[test]
    fn la_carpeta_de_steam_no_se_cuenta_dos_veces() {
        let c = |t: &str| PathBuf::from(t);
        let dadas = vec![c("c:\\program files (x86)\\steam"), c("C:\\Program Files (x86)\\Steam"), c("D:\\SteamLibrary\\"), c("d:/steamlibrary")];
        assert_eq!(sin_repetir(dadas), [c("c:\\program files (x86)\\steam"), c("D:\\SteamLibrary\\")]);
    }
}
