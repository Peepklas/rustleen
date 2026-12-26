// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lee y guarda los archivos propios sin arriesgar lo que ya había.

use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use windows::Win32::Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW};
use windows::core::HSTRING;

/// Lo que hay en un archivo propio.
#[derive(Debug, PartialEq)]
pub enum Leido {
    Texto(String),
    /// Todavía no existe, o se dañó y no quedó una copia.
    Nada,
    /// Está, pero otro programa no deja leerlo. No se vuelve a guardar hasta la próxima vez que se abra la
    /// app: así no se pierde lo que tiene.
    Tomado,
}

static TOMADOS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// `sirve` dice si un texto tiene sentido. Si no, se usa la copia anterior.
pub fn leer(ruta: &Path, sirve: impl Fn(&str) -> bool) -> Leido {
    let sirve = |t: &String| !t.contains('\0') && sirve(t); // un corte de luz puede dejarlo lleno de ceros
    // Un antivirus o una copia de seguridad puede tenerlo tomado un momento.
    for intento in 0..20 {
        if intento > 0 {
            std::thread::sleep(Duration::from_millis(100));
        }
        match std::fs::read(ruta) {
            Ok(datos) => {
                let copia = || std::fs::read(ruta.with_extension("anterior")).ok().map(|d| descifrar(&d));
                return Some(descifrar(&datos)).filter(&sirve).or_else(|| copia().filter(&sirve)).map_or(Leido::Nada, Leido::Texto);
            }
            Err(e) if e.kind() == ErrorKind::NotFound => return Leido::Nada,
            Err(_) => {}
        }
    }
    if let Ok(mut t) = TOMADOS.lock() {
        t.push(ruta.to_path_buf());
    }
    Leido::Tomado
}

/// Lo escribe aparte y recién entonces reemplaza al que había, que queda como copia. Si algo falla a la
/// mitad, siempre hay uno completo.
pub fn guardar(ruta: &Path, texto: &str) {
    let tomado = TOMADOS.lock().is_ok_and(|t| t.iter().any(|x| x == ruta));
    if tomado || std::fs::read(ruta).is_ok_and(|d| d == texto.as_bytes()) {
        return;
    }
    if let Some(carpeta) = ruta.parent() {
        let _ = std::fs::create_dir_all(carpeta);
    }
    let nuevo = ruta.with_extension("nuevo");
    let reemplazar = || -> std::io::Result<()> {
        let mut f = File::create(&nuevo)?;
        f.write_all(texto.as_bytes())?;
        f.sync_all()?;
        drop(f);
        let [de, a, copia] = [&nuevo, &ruta.to_path_buf(), &ruta.with_extension("anterior")].map(|r| HSTRING::from(r.as_os_str()));
        if unsafe { ReplaceFileW(&a, &de, &copia, REPLACE_FILE_FLAGS(0), None, None) }.is_ok() {
            return Ok(());
        }
        std::fs::rename(&nuevo, ruta) // no había uno antes
    };
    if reemplazar().is_err() {
        let _ = std::fs::remove_file(&nuevo);
        let _ = std::fs::write(ruta, texto);
    }
}

/// Un archivo que eligió la persona, y que puede ser cualquiera. Si pesa más que `tope`, no es lo que se busca.
pub fn leer_hasta(ruta: &str, tope: u64) -> std::io::Result<Vec<u8>> {
    let mut datos = Vec::new();
    File::open(ruta)?.take(tope + 1).read_to_end(&mut datos)?;
    if datos.len() as u64 > tope { Err(ErrorKind::FileTooLarge.into()) } else { Ok(datos) }
}

/// Copia una carpeta entera. El archivo `ultimo` va al final: si ya está, es que llegó todo.
pub fn copiar_todo(de: &Path, a: &Path, ultimo: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(a)?;
    let mut archivos = Vec::new();
    for algo in std::fs::read_dir(de)? {
        let algo = algo?;
        let destino = a.join(algo.file_name());
        if algo.file_type()?.is_dir() {
            copiar_todo(&algo.path(), &destino, "")?;
        } else {
            archivos.push((algo.path(), destino));
        }
    }
    archivos.sort_by_key(|(de, _)| de.file_name().is_some_and(|n| n == ultimo));
    archivos.iter().try_for_each(|(de, a)| std::fs::copy(de, a).map(drop))
}

/// Lo borra, con su copia.
pub fn borrar(ruta: &Path) {
    for r in [ruta.to_path_buf(), ruta.with_extension("anterior"), ruta.with_extension("nuevo")] {
        let _ = std::fs::remove_file(r);
    }
}

/// Estos archivos se pueden cambiar a mano, y hay editores que los guardan de otra forma.
pub fn descifrar(datos: &[u8]) -> String {
    let de_a_dos = |d: &[u8], juntar: fn([u8; 2]) -> u16| String::from_utf16_lossy(&d.chunks_exact(2).map(|p| juntar([p[0], p[1]])).collect::<Vec<_>>());
    match datos {
        [0xEF, 0xBB, 0xBF, d @ ..] => descifrar(d),
        [0xFF, 0xFE, d @ ..] => de_a_dos(d, u16::from_le_bytes),
        [0xFE, 0xFF, d @ ..] => de_a_dos(d, u16::from_be_bytes),
        _ => datos.utf8_chunks().fold(String::new(), |mut t, trozo| {
            t += trozo.valid();
            t.extend(trozo.invalid().iter().map(|b| *b as char)); // como lo guardaban los editores antiguos
            t
        }),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    fn en_una_carpeta(nombre: &str, probar: impl FnOnce(&Path)) {
        let c = std::env::temp_dir().join(format!("rustleen-prueba-{nombre}-{}", std::process::id()));
        std::fs::create_dir_all(&c).unwrap();
        probar(&c.join("ajustes.txt"));
        std::fs::remove_dir_all(&c).unwrap();
    }

    #[test]
    fn guarda_dejando_una_copia() {
        en_una_carpeta("copia", |r| {
            let leer = || leer(r, |t| t.contains('='));
            assert_eq!(leer(), Leido::Nada);
            guardar(r, "a = 1");
            assert_eq!(leer(), Leido::Texto("a = 1".into()));
            guardar(r, "a = 2");
            guardar(r, "a = 2"); // sin cambios no gasta la copia
            assert_eq!(std::fs::read_to_string(r.with_extension("anterior")).unwrap(), "a = 1");
            assert!(!r.with_extension("nuevo").exists());
            // Dañado, vacío o lleno de ceros: vuelve la copia.
            for malo in [&b"\0\0\0\0\0\0"[..], b"", b"basura"] {
                std::fs::write(r, malo).unwrap();
                assert_eq!(leer(), Leido::Texto("a = 1".into()));
            }
            borrar(r);
            assert_eq!((leer(), std::fs::read_dir(r.parent().unwrap()).unwrap().count()), (Leido::Nada, 0));
        });
    }

    #[test]
    fn no_toca_uno_que_no_pudo_leer() {
        en_una_carpeta("tomado", |r| {
            std::fs::write(r, "lo mío = si").unwrap();
            let otro_programa = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(r).unwrap();
            assert_eq!(leer(r, |_| true), Leido::Tomado);
            drop(otro_programa);
            guardar(r, "de fábrica = si");
            assert_eq!(std::fs::read_to_string(r).unwrap(), "lo mío = si");
        });
    }

    #[test]
    fn espera_si_esta_tomado_un_momento() {
        en_una_carpeta("espera", |r| {
            std::fs::write(r, "a = 1").unwrap();
            let otro_programa = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(r).unwrap();
            let lo_suelta = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(350));
                drop(otro_programa);
            });
            assert_eq!(leer(r, |_| true), Leido::Texto("a = 1".into()));
            lo_suelta.join().unwrap();
        });
    }

    #[test]
    fn entiende_lo_que_guardan_otros_editores() {
        let u16s = |f: fn(u16) -> [u8; 2]| "ñandú = sí".encode_utf16().flat_map(f).collect::<Vec<u8>>();
        assert_eq!(descifrar("ñandú = sí".as_bytes()), "ñandú = sí");
        assert_eq!(descifrar(&[&b"\xEF\xBB\xBF"[..], "ñandú = sí".as_bytes()].concat()), "ñandú = sí");
        assert_eq!(descifrar(&[vec![0xFF, 0xFE], u16s(u16::to_le_bytes)].concat()), "ñandú = sí");
        assert_eq!(descifrar(&[vec![0xFE, 0xFF], u16s(u16::to_be_bytes)].concat()), "ñandú = sí");
        assert_eq!(descifrar(b"\xF1and\xFA = s\xED"), "ñandú = sí");
        assert_eq!(descifrar(b"\xFF\xFEa"), "");
    }
}
