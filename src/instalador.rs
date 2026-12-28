// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Instala la app en la cuenta de la persona, sin pedir permisos de administrador.
//!
//! El mismo programa hace de instalador: si el archivo se llama "Instalar…", se copia a su
//! carpeta, crea los accesos directos y se registra en "Aplicaciones instaladas" de Windows.

use crate::ajustes;
use crate::fondos::CLASE_MOTOR;
use crate::idioma::{self, tr};
use std::io::ErrorKind;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, LPARAM, WIN32_ERROR, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, IPersistFile};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_Programs, IShellLinkW, KF_FLAG_CREATE, SHGetKnownFolderPath, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, IDYES, MB_DEFBUTTON2, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO, MessageBoxW, PostMessageW, WM_CLOSE,
};
use windows::core::{Error, GUID, HSTRING, Interface, PCWSTR, Result, w};

const NOMBRE: &str = "RUSTLEEN";
const ARCHIVO: &str = "RUSTLEEN.exe";
const ACCESO: &str = "RUSTLEEN.lnk";
/// Va junto al programa, para que quien lo reciba sepa qué puede hacer con él.
const LICENCIA: &str = "Licencia.txt";
const TEXTO_LICENCIA: &str = concat!(
    include_str!("../AVISO.md"),
    "\n\n",
    include_str!("../AVISO.en.md"),
    "\n\n",
    include_str!("../AVISO.pt-BR.md"),
    "\n\n",
    include_str!("../LICENCIAS-DE-TERCEROS.md"),
    "\n\n",
    include_str!("../LICENSE")
);
const VALOR: PCWSTR = w!("RUSTLEEN");
/// Así parte con Windows: sin mostrar los ajustes.
pub const EN_SILENCIO: &str = "--inicio";
const CLAVE_ARRANQUE: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const CLAVE_APP: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RUSTLEEN");

/// Atiende la instalación o la desinstalación. Devuelve `true` si el programa ya terminó su tarea
/// y no hay que abrir la barra.
pub fn atender(argumento: Option<&str>, clase_control: PCWSTR) -> Result<bool> {
    let yo = std::env::current_exe()?;
    match argumento {
        Some("--cerrar") => {
            cerrar_abierta(clase_control);
            Ok(true)
        }
        Some("--desinstalar") => desinstalar(&yo, clase_control).map(|_| true),
        Some("--instalar") => instalar(&yo, clase_control).map(|_| true),
        _ if es_instalador(&yo) => instalar(&yo, clase_control).map(|_| true),
        _ => Ok(false),
    }
}

/// "Instalar RUSTLEEN.exe" y copias como "Instalar RUSTLEEN (1).exe". También si alguien le puso el nombre en inglés.
fn es_instalador(yo: &Path) -> bool {
    yo.file_stem().is_some_and(|n| ["instal", "setup"].iter().any(|parte| n.to_string_lossy().to_lowercase().starts_with(parte)))
}

fn instalar(yo: &Path, clase_control: PCWSTR) -> Result<()> {
    let carpeta = carpeta_de_la_app()?;
    let destino = carpeta.join(ARCHIVO);
    cerrar_abierta(clase_control);
    let partia = reemplazar_a_barra_nativa();
    std::fs::create_dir_all(&carpeta)?;
    if yo != destino {
        let programa = std::fs::read(yo)?;
        insistir(|| std::fs::write(&destino, &programa))?;
    }
    let _ = std::fs::write(carpeta.join(LICENCIA), TEXTO_LICENCIA);
    for lugar in [&FOLDERID_Desktop, &FOLDERID_Programs] {
        crear_acceso(&conocida(lugar)?.join(ACCESO), &destino, &carpeta)?;
    }
    registrar(&destino, &carpeta)?;
    if partia || inicia_con_windows() {
        anotar_arranque(&destino)?;
    }
    Command::new(&destino).current_dir(&carpeta).spawn()?;
    Ok(())
}

/// Hasta la 0.6.4 la app se llamaba Barra Nativa. Se queda con sus ajustes y quita lo demás. Devuelve si partía con
/// Windows.
fn reemplazar_a_barra_nativa() -> bool {
    let valor = w!("BarraNativa");
    cerrar_ventana(w!("BarraNativaControl"));
    cerrar_ventana(w!("BarraNativaFondo"));
    ajustes::traer_de_barra_nativa();
    let partia = esta_anotada(valor);
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, CLAVE_ARRANQUE, valor);
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\BarraNativa"));
    }
    borrar_accesos(&format!("{}.lnk", ajustes::BARRA_NATIVA));
    if let Ok(programas) = conocida(&FOLDERID_LocalAppData) {
        let carpeta = programas.join("Programs").join(ajustes::BARRA_NATIVA);
        let _ = insistir(|| std::fs::remove_file(carpeta.join("BarraNativa.exe")).or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) }));
        let _ = std::fs::remove_dir(carpeta);
    }
    partia
}

fn desinstalar(yo: &Path, clase_control: PCWSTR) -> Result<()> {
    // En el idioma que la persona eligió en los ajustes, mientras todavía existen.
    if let Some(a) = ajustes::solo_ajustes() {
        idioma::elegir(a.opcion(ajustes::Op::Idioma));
    }
    let pregunta =
        HSTRING::from(tr("¿Quieres quitar RUSTLEEN de este equipo?\n\nTambién se borran sus ajustes, tus widgets y tus notas. Los de Seelen UI no se tocan."));
    let listo = HSTRING::from(tr("RUSTLEEN se quitó de este equipo."));
    let titulo = w!("RUSTLEEN");
    if unsafe { MessageBoxW(None, &pregunta, titulo, MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) } != IDYES {
        return Ok(());
    }
    cerrar_abierta(clase_control);
    // Si la app se cerró mal con la barra de Windows escondida, aquí vuelve a su lugar.
    crate::barra_windows::devolver();
    borrar_accesos(ACCESO);
    ajustes::borrar(&ajustes::carpeta());
    iniciar_con_windows(false)?;
    comprobar(unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, CLAVE_APP) })?;
    unsafe { MessageBoxW(None, &listo, titulo, MB_OK | MB_ICONINFORMATION) };

    // Un programa abierto no puede borrar su propio archivo: lo hace Windows un momento después.
    // `rmdir` sin opciones solo quita la carpeta si quedó vacía.
    let carpeta = carpeta_de_la_app()?;
    let _ = std::fs::remove_file(carpeta.join(LICENCIA));
    if yo == carpeta.join(ARCHIVO) {
        let orden = format!("/C ping -n 3 127.0.0.1 >nul & del /q \"{}\" & rmdir \"{}\"", yo.display(), carpeta.display());
        // Con su ruta completa: si no, Windows usaría uno que estuviera en la carpeta desde donde se abrió esto.
        let cmd = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32\\cmd.exe");
        Command::new(cmd).raw_arg(orden).current_dir(std::env::temp_dir()).creation_flags(CREATE_NO_WINDOW.0).spawn()?;
    }
    Ok(())
}

// ---- Iniciar con Windows ----

pub fn inicia_con_windows() -> bool {
    esta_anotada(VALOR)
}

fn esta_anotada(valor: PCWSTR) -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, CLAVE_ARRANQUE, valor, RRF_RT_REG_SZ, None, None, None) }.is_ok()
}

pub fn iniciar_con_windows(si: bool) -> Result<()> {
    if si {
        return anotar_arranque(&std::env::current_exe()?);
    }
    comprobar(unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, CLAVE_ARRANQUE, VALOR) })
}

fn anotar_arranque(programa: &Path) -> Result<()> {
    escribir_texto(CLAVE_ARRANQUE, VALOR, &format!("\"{}\" {EN_SILENCIO}", programa.display()))
}

// ---- Piezas ----

/// `AppData\Local\Programs`: el lugar de Windows para las apps de una sola cuenta.
fn carpeta_de_la_app() -> Result<PathBuf> {
    Ok(conocida(&FOLDERID_LocalAppData)?.join("Programs").join(NOMBRE))
}

fn conocida(cual: &GUID) -> Result<PathBuf> {
    unsafe {
        let ruta = SHGetKnownFolderPath(cual, KF_FLAG_CREATE, None)?;
        let texto = ruta.to_string();
        CoTaskMemFree(Some(ruta.0.cast()));
        Ok(PathBuf::from(texto?))
    }
}

/// Le pide a la barra que esté abierta que se cierre, y espera a que termine.
fn cerrar_abierta(clase_control: PCWSTR) {
    cerrar_ventana(clase_control);
    // El fondo animado va en otro proceso, y puede haber quedado solo si a la barra la cerraron a la fuerza.
    cerrar_ventana(CLASE_MOTOR);
}

fn cerrar_ventana(clase: PCWSTR) {
    for _ in 0..30 {
        let Ok(v) = (unsafe { FindWindowW(clase, None) }) else { return };
        let _ = unsafe { PostMessageW(Some(v), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Un programa que se está cerrando todavía tiene tomado su archivo: se intenta por un momento.
fn insistir(que: impl Fn() -> std::io::Result<()>) -> std::io::Result<()> {
    for _ in 0..20 {
        if que().is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    que()
}

fn borrar_accesos(nombre: &str) {
    for lugar in [&FOLDERID_Desktop, &FOLDERID_Programs] {
        if let Ok(c) = conocida(lugar) {
            let _ = std::fs::remove_file(c.join(nombre));
        }
    }
}

fn crear_acceso(donde: &Path, programa: &Path, carpeta: &Path) -> Result<()> {
    unsafe {
        let acceso: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        acceso.SetPath(&HSTRING::from(programa.as_os_str()))?;
        acceso.SetWorkingDirectory(&HSTRING::from(carpeta.as_os_str()))?;
        acceso.SetIconLocation(&HSTRING::from(programa.as_os_str()), 0)?;
        acceso.SetDescription(&HSTRING::from(tr("Barra, dock y widgets livianos para Windows")))?;
        acceso.cast::<IPersistFile>()?.Save(&HSTRING::from(donde.as_os_str()), true)
    }
}

/// La agrega a "Aplicaciones instaladas", desde donde también se puede quitar.
fn registrar(programa: &Path, carpeta: &Path) -> Result<()> {
    let ruta = programa.display().to_string();
    let kb = std::fs::metadata(programa)?.len().div_ceil(1024) as u32;
    escribir_texto(CLAVE_APP, w!("DisplayName"), NOMBRE)?;
    escribir_texto(CLAVE_APP, w!("DisplayVersion"), env!("CARGO_PKG_VERSION"))?;
    escribir_texto(CLAVE_APP, w!("Publisher"), "Peepklas")?;
    escribir_texto(CLAVE_APP, w!("URLInfoAbout"), env!("CARGO_PKG_REPOSITORY"))?;
    escribir_texto(CLAVE_APP, w!("DisplayIcon"), &ruta)?;
    escribir_texto(CLAVE_APP, w!("InstallLocation"), &carpeta.display().to_string())?;
    escribir_texto(CLAVE_APP, w!("UninstallString"), &format!("\"{ruta}\" --desinstalar"))?;
    escribir_numero(CLAVE_APP, w!("EstimatedSize"), kb)?;
    escribir_numero(CLAVE_APP, w!("NoModify"), 1)?;
    escribir_numero(CLAVE_APP, w!("NoRepair"), 1)
}

fn escribir_texto(clave: PCWSTR, valor: PCWSTR, texto: &str) -> Result<()> {
    let letras: Vec<u16> = texto.encode_utf16().chain([0]).collect();
    let bytes = (letras.len() * 2) as u32;
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, clave, valor, REG_SZ.0, Some(letras.as_ptr().cast()), bytes) }.ok()
}

fn escribir_numero(clave: PCWSTR, valor: PCWSTR, numero: u32) -> Result<()> {
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, clave, valor, REG_DWORD.0, Some((&raw const numero).cast()), 4) }.ok()
}

/// Borrar algo que ya no existe no es un error.
fn comprobar(r: WIN32_ERROR) -> Result<()> {
    if r.is_ok() || r == ERROR_FILE_NOT_FOUND { Ok(()) } else { Err(Error::from(r)) }
}

#[cfg(test)]
mod pruebas {
    use super::es_instalador;
    use std::path::Path;

    /// La versión está escrita en varios archivos. Si se cambia una, hay que cambiar todas.
    #[test]
    fn la_version_es_la_misma_en_todas_partes() {
        let v = env!("CARGO_PKG_VERSION");
        let (rc, manifiesto) = (include_str!("../recursos/app.rc"), include_str!("../recursos/app.manifest"));
        assert_eq!(rc.matches(&format!("\"{v}\"")).count(), 2);
        assert_eq!(rc.matches(&format!("{},0", v.replace('.', ","))).count(), 2);
        assert!(manifiesto.contains(&format!("version=\"{v}.0\"")));
        // La página la dice dos veces en cada idioma: a la vista y para los buscadores.
        for pagina in [include_str!("../web/index.html"), include_str!("../web/en/index.html"), include_str!("../web/pt/index.html")] {
            assert!(pagina.contains(&format!("\"softwareVersion\":\"{v}\"")));
            assert_eq!(pagina.matches(v).count(), 2);
        }
    }

    #[test]
    fn reconoce_al_instalador_por_su_nombre() {
        assert!(es_instalador(Path::new("Instalar RUSTLEEN.exe")));
        assert!(es_instalador(Path::new("instalar rustleen (1).exe")));
        assert!(es_instalador(Path::new("Install-RUSTLEEN.exe")) && es_instalador(Path::new("Setup.exe")));
        assert!(!es_instalador(Path::new("RUSTLEEN.exe")));
        assert!(!es_instalador(Path::new("Instalar/RUSTLEEN.exe")));
    }
}
