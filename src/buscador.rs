// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! El buscador de apps: se abre con un atajo, se escribe parte del nombre y Enter la abre.
//! Con el botón de inicio se abre la misma ventana como menú Inicio: más alta, con todas las apps para
//! recorrer con la rueda, y abajo los botones de ajustes y de apagar.

use crate::campo::{Campo, Forma};
use crate::iconos;
use crate::idioma::tr;
use crate::lienzo::{Caja, Imagen, Lienzo};
use crate::tema::Tema;
use crate::texto::{Alinear, Estilo, Textos};
use crate::trazos::{self, Icono};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{BeginPaint, BitBlt, CreateRoundRectRgn, EndPaint, InvalidateRect, PAINTSTRUCT, SRCCOPY, SetWindowRgn};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_READ, RegCloseKey, RegEnumValueW, RegOpenKeyExW};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT, SHGetKnownFolderItem, SIGDN, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, PWSTR, Result, w};

/// Cuántas apps se muestran a la vez.
pub const FILAS: usize = 7;
const ANCHO: f32 = 560.0;
const ARRIBA: f32 = 58.0;
const FILA: f32 = 44.0;
const ICONO: f32 = 28.0;
const MARGEN: f32 = 8.0;
/// Como menú Inicio muestra más apps, y abajo lleva una franja con botones.
const PIE: f32 = 54.0;
const BOTON: f32 = 40.0;
/// Ahí las apps van en una cuadrícula.
const ANCHO_DE_INICIO: f32 = 700.0;
const COLUMNAS: usize = 6;
const HILERAS: usize = 4;
const CELDA: f32 = 98.0;
const ICONO_GRANDE: f32 = 40.0;

/// Algo que se puede abrir: su nombre, y lo que hay que pedirle a Windows.
#[derive(Clone, PartialEq, Debug)]
pub struct Entrada {
    pub nombre: String,
    pub abrir: String,
    /// El nombre en minúsculas y sin tildes, para comparar.
    clave: String,
    /// Cuánto la usa la persona, según Windows. Las más usadas van primero.
    usos: u32,
}

impl Entrada {
    pub fn nueva(nombre: &str, abrir: &str) -> Self {
        Self { nombre: nombre.into(), abrir: abrir.into(), clave: llano(nombre), usos: 0 }
    }
}

/// Minúsculas y sin tildes: quien busca "camara" espera encontrar "Cámara".
fn llano(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Qué tan bien calza un nombre con lo escrito: menos es mejor, y `None` es que no calza.
fn puntaje(clave: &str, busca: &str) -> Option<u32> {
    if clave.starts_with(busca) {
        return Some(clave.len() as u32); // entre dos que empiezan igual, primero el más corto
    }
    if clave.split(|c: char| !c.is_alphanumeric()).any(|palabra| palabra.starts_with(busca)) {
        return Some(1000 + clave.len() as u32);
    }
    if clave.contains(busca) {
        return Some(2000 + clave.len() as u32);
    }
    // Las letras en orden, aunque salteadas: "vsc" encuentra "Visual Studio Code". Con menos de tres letras, o sin
    // partir por la primera, calzaría casi todo.
    let mut resto = clave.chars();
    let salteada = busca.chars().count() >= 3 && clave.chars().next() == busca.chars().next() && busca.chars().all(|b| resto.any(|c| c == b));
    salteada.then_some(3000 + clave.len() as u32)
}

/// Las que calzan con lo escrito, de mejor a peor. Sin nada escrito, las primeras por orden alfabético.
pub fn buscar(lista: &[Entrada], consulta: &str, tope: usize) -> Vec<usize> {
    let busca = llano(consulta.trim());
    let mut con_puntaje: Vec<(u32, usize)> = if busca.is_empty() {
        (0..lista.len()).map(|i| (0, i)).collect()
    } else {
        // Al buscar manda el parecido del nombre.
        lista.iter().enumerate().filter_map(|(i, e)| Some((puntaje(&e.clave, &busca)?, i))).collect()
    };
    con_puntaje.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| lista[b.1].usos.cmp(&lista[a.1].usos)).then_with(|| lista[a.1].clave.cmp(&lista[b.1].clave)));
    con_puntaje.into_iter().take(tope).map(|(_, i)| i).collect()
}

/// Deja la lista ordenada y sin repetidos ni desinstaladores.
fn limpiar(mut lista: Vec<Entrada>) -> Vec<Entrada> {
    lista.retain(|e| !e.nombre.trim().is_empty() && !["uninstall", "desinstalar", "désinstaller"].iter().any(|d| e.clave.starts_with(d)));
    lista.sort_by(|a, b| a.clave.cmp(&b.clave).then_with(|| a.abrir.cmp(&b.abrir)));
    lista.dedup_by(|a, b| a.clave == b.clave);
    lista
}

/// Las apps que Windows muestra en su menú Inicio. Puede demorar: va en otro hilo.
pub fn instaladas() -> Vec<Entrada> {
    let mut lista = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let l = del_menu().unwrap_or_default();
        CoUninitialize();
        l
    };
    if lista.is_empty() {
        // Donde Windows no entrega esa lista, quedan los accesos directos del menú Inicio.
        for base in ["APPDATA", "ProgramData"] {
            if let Ok(raiz) = std::env::var(base) {
                accesos_en(&std::path::Path::new(&raiz).join(r"Microsoft\Windows\Start Menu\Programs"), 0, &mut lista);
            }
        }
    }
    let mut lista = limpiar(lista);
    let usos = usos_segun_windows();
    for e in &mut lista {
        e.usos = usos.get(&nombre_para_windows(&e.abrir)).copied().unwrap_or(0);
    }
    lista
}

unsafe fn del_menu() -> Result<Vec<Entrada>> {
    unsafe {
        let carpeta: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let todas: IEnumShellItems = carpeta.BindToHandler(None, &BHID_EnumItems)?;
        let nombre = |i: &IShellItem, cual: SIGDN| {
            let p = i.GetDisplayName(cual).ok()?;
            let texto = p.to_string().ok();
            CoTaskMemFree(Some(p.0.cast()));
            texto
        };
        let mut lista = Vec::new();
        loop {
            let (mut uno, mut cuantos) = ([None], 0);
            if todas.Next(&mut uno, Some(&mut cuantos)).is_err() || cuantos == 0 || lista.len() > 4000 {
                break;
            }
            let Some(item) = uno[0].take() else { break };
            if let (Some(n), Some(id)) = (nombre(&item, SIGDN_NORMALDISPLAY), nombre(&item, SIGDN_PARENTRELATIVEPARSING)) {
                lista.push(Entrada::nueva(&n, &format!("shell:AppsFolder\\{id}")));
            }
        }
        Ok(lista)
    }
}

fn accesos_en(carpeta: &std::path::Path, hondo: u8, lista: &mut Vec<Entrada>) {
    let Ok(dentro) = std::fs::read_dir(carpeta) else { return };
    for e in dentro.flatten() {
        let ruta = e.path();
        if ruta.is_dir() {
            if hondo < 4 {
                accesos_en(&ruta, hondo + 1, lista);
            }
        } else if ruta.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))
            && let (Some(nombre), Some(completa)) = (ruta.file_stem().and_then(|n| n.to_str()), ruta.to_str())
        {
            lista.push(Entrada::nueva(nombre, completa));
        }
    }
}

/// Cuántas veces se abrió cada app. Windows lo lleva para su propio menú Inicio, con los nombres escritos
/// con las letras corridas trece lugares. Solo se lee, y no sale de este equipo.
fn usos_segun_windows() -> HashMap<String, u32> {
    let mut usos = HashMap::new();
    let clave = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist\{CEBFF5CD-ACE2-4F4F-9178-9926F41749EA}\Count");
    let mut abierta = HKEY::default();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, clave, None, KEY_READ, &mut abierta) }.is_err() {
        return usos;
    }
    for i in 0..4000 {
        let (mut nombre, mut datos) = ([0u16; 1024], [0u8; 128]);
        let (mut letras, mut bytes) = (nombre.len() as u32, datos.len() as u32);
        let leido = unsafe { RegEnumValueW(abierta, i, Some(PWSTR(nombre.as_mut_ptr())), &mut letras, None, None, Some(datos.as_mut_ptr()), Some(&mut bytes)) };
        if leido.is_err() {
            // Uno demasiado largo se salta. Cualquier otro error es que se acabaron.
            if leido == windows::Win32::Foundation::ERROR_MORE_DATA {
                continue;
            }
            break;
        }
        if bytes >= 16 {
            let numero = |desde: usize| u32::from_le_bytes([datos[desde], datos[desde + 1], datos[desde + 2], datos[desde + 3]]);
            // Las veces que se abrió desde Windows y los milisegundos que estuvo al frente. Lo segundo cuenta
            // aunque se haya abierto desde otro lado, como un dock: es lo que mejor dice cuánto se usa.
            let (veces, al_frente) = (numero(4), numero(12));
            let puntos = (al_frente / 1000).saturating_add(veces.saturating_mul(30));
            let nombre = descorrer(&String::from_utf16_lossy(&nombre[..letras as usize])).to_lowercase();
            let anotado = usos.entry(nombre).or_insert(0u32);
            *anotado = (*anotado).max(puntos);
        }
    }
    let _ = unsafe { RegCloseKey(abierta) };
    usos
}

/// Cómo llama Windows a esa app en su cuenta de usos: sin el camino por la carpeta de apps, y en minúsculas.
fn nombre_para_windows(abrir: &str) -> String {
    let minusculas = abrir.to_lowercase();
    minusculas.strip_prefix("shell:appsfolder\\").map(str::to_string).unwrap_or(minusculas)
}

/// Devuelve cada letra a su lugar: la a es n, la b es o, y así.
fn descorrer(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'a'..='m' | 'A'..='M' => (c as u8 + 13) as char,
            'n'..='z' | 'N'..='Z' => (c as u8 - 13) as char,
            _ => c,
        })
        .collect()
}

thread_local! {
    /// Los íconos ya leídos. Leer uno toma un momento, y con esto el menú abre al instante.
    static GUARDADOS: std::cell::RefCell<HashMap<(String, i32), Option<Imagen>>> = std::cell::RefCell::new(HashMap::new());
}

fn icono_guardado(abrir: &str, lado: i32) -> Option<Imagen> {
    GUARDADOS.with(|g| {
        let mut g = g.borrow_mut();
        // Son chicos, pero no hace falta acumular los de todas las apps del equipo.
        if g.len() > 120 {
            g.clear();
        }
        g.entry((abrir.to_string(), lado)).or_insert_with(|| iconos::de_app(&[abrir], lado)).clone()
    })
}

/// Cuánto se agranda el menú Inicio en una pantalla de ese ancho, para ocupar cerca de la mitad en cualquiera.
fn escala_de_inicio(zona: &RECT, u: f32) -> f32 {
    u * ((zona.right - zona.left) as f32 / (1500.0 * u)).clamp(1.0, 1.7)
}

/// Lee de antemano los íconos de las apps que el menú Inicio muestra al abrirse. Así la ventana aparece
/// ya completa, en vez de mostrarse vacía mientras los busca.
pub fn preparar_inicio(lista: &[Entrada], zona: &RECT, u: f32) {
    let lado = (ICONO_GRANDE * escala_de_inicio(zona, u)).round() as i32;
    for i in buscar(lista, "", COLUMNAS * HILERAS) {
        let _ = icono_guardado(&lista[i].abrir, lado);
    }
}

/// Lo que la persona hace en el buscador.
pub enum Busca {
    Escribir,
    Mover(isize),
    Pasar(f32, f32),
    Clic(f32, f32),
    Rueda(f32),
    Abrir,
}

/// Los botones de abajo del menú Inicio.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pie {
    /// Los ajustes de esta app, con su logo.
    Ajustes,
    /// La configuración de Windows.
    Windows,
    Bloquear,
    Suspender,
    Reiniciar,
    Apagar,
}

const DEL_PIE: [Pie; 6] = [Pie::Ajustes, Pie::Windows, Pie::Bloquear, Pie::Suspender, Pie::Reiniciar, Pie::Apagar];

impl Pie {
    pub fn texto(self) -> &'static str {
        match self {
            Pie::Ajustes => tr("Ajustes de RUSTLEEN"),
            Pie::Windows => tr("Configuración de Windows"),
            Pie::Bloquear => tr("Bloquear"),
            Pie::Suspender => tr("Suspender"),
            Pie::Reiniciar => tr("Reiniciar"),
            Pie::Apagar => tr("Apagar"),
        }
    }

    fn icono(self) -> Icono {
        match self {
            Pie::Ajustes | Pie::Windows => Icono::Engranaje,
            Pie::Bloquear => Icono::Bloquear,
            Pie::Suspender => Icono::Luna,
            Pie::Reiniciar => Icono::Reiniciar,
            Pie::Apagar => Icono::Apagar,
        }
    }

    /// Apagar y reiniciar cierran todo lo abierto: piden un segundo clic.
    fn se_confirma(self) -> bool {
        matches!(self, Pie::Reiniciar | Pie::Apagar)
    }
}

/// Lo que resultó de un clic.
pub enum Hizo {
    Nada,
    /// Cambió algo que se ve.
    Pintar,
    Abrir(String),
    Pie(Pie),
}

pub struct Buscador {
    pub ventana: HWND,
    campo: Campo,
    lienzo: Lienzo,
    u: f32,
    lista: Arc<Vec<Entrada>>,
    /// Ya se sabe qué apps hay, aunque no haya ninguna.
    leida: bool,
    vistas: Vec<usize>,
    elegida: usize,
    /// La primera fila que se ve, cuando hay más apps que filas.
    desde: usize,
    /// Si es el menú Inicio, con su franja de botones.
    inicio: bool,
    pie_encima: Option<Pie>,
    /// El botón que ya recibió su primer clic y espera el segundo.
    por_confirmar: Option<Pie>,
    iconos: HashMap<usize, Option<Imagen>>,
    /// El logo de la app, para el botón de sus ajustes.
    logo: Option<Imagen>,
    abierto: Instant,
}

impl Buscador {
    /// `zona` es la parte de la pantalla donde se puede poner, y `u` su escala. `inicio`: como menú Inicio.
    #[allow(clippy::too_many_arguments)]
    pub fn abrir(instancia: HINSTANCE, clase: PCWSTR, zona: RECT, u: f32, lista: Arc<Vec<Entrada>>, tema: &Tema, letra: &str, inicio: bool) -> Result<Self> {
        let u = if inicio { escala_de_inicio(&zona, u) } else { u };
        let (ancho, alto) =
            if inicio { (ANCHO_DE_INICIO, ARRIBA + HILERAS as f32 * CELDA + 2.0 * MARGEN + PIE) } else { (ANCHO, ARRIBA + FILAS as f32 * FILA + MARGEN) };
        let (ancho, alto) = ((ancho * u).round() as i32, (alto * u).round() as i32);
        let x = zona.left + (zona.right - zona.left - ancho) / 2;
        // El menú Inicio va al centro de la pantalla. El buscador, a la altura de los ojos.
        let y = if inicio { (zona.top + (zona.bottom - zona.top - alto) / 2).max(zona.top) } else { zona.top + (zona.bottom - zona.top) / 5 };
        unsafe {
            let ventana = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                clase,
                w!("Buscar"),
                WS_POPUP | WS_CLIPCHILDREN,
                x,
                y,
                ancho,
                alto,
                None,
                None,
                Some(instancia),
                None,
            )?;
            let radio = (Self::radio(inicio) * tema.esquinas * u).round() as i32 * 2;
            // La región pasa a ser de la ventana, que la suelta al cerrarse.
            SetWindowRgn(ventana, Some(CreateRoundRectRgn(0, 0, ancho + 1, alto + 1, radio, radio)), false);
            let tam = 19.0 * u;
            let borde = (20.0 * u).round() as i32;
            let arriba = ((ARRIBA * u - tam * 1.36) / 2.0).round() as i32;
            let lugar = RECT { left: borde, top: arriba, right: ancho - borde, bottom: arriba + (tam * 1.36).round() as i32 };
            let forma = Forma { texto: tema.texto, fondo: tema.fondo.al(1.0), letra, tam, fuerte: false, varias_lineas: false };
            let _ = ShowWindow(ventana, SW_SHOW);
            let _ = SetForegroundWindow(ventana);
            // Windows a veces no deja pasar al frente a quien no tenía el teclado, como al abrirse con la tecla
            // Windows. Unida por un momento a la ventana que sí lo tiene, lo permite.
            let al_frente = GetForegroundWindow();
            if al_frente != ventana && !cfg!(feature = "demo") {
                let (suyo, mio) = (GetWindowThreadProcessId(al_frente, None), GetCurrentThreadId());
                if suyo != 0 && suyo != mio && AttachThreadInput(mio, suyo, true).as_bool() {
                    let _ = SetForegroundWindow(ventana);
                    let _ = AttachThreadInput(mio, suyo, false);
                }
            }
            let campo = Campo::nuevo(ventana, lugar, "", &forma)?;
            let mut b = Self {
                ventana,
                campo,
                lienzo: Lienzo::nuevo(ancho, alto)?,
                u,
                leida: !lista.is_empty(),
                lista,
                vistas: Vec::new(),
                elegida: 0,
                desde: 0,
                inicio,
                pie_encima: None,
                por_confirmar: None,
                iconos: HashMap::new(),
                logo: if inicio {
                    std::env::current_exe().ok().and_then(|yo| iconos::de_app(&[&yo.display().to_string()], (22.0 * u).round() as i32))
                } else {
                    None
                },
                abierto: Instant::now(),
            };
            b.filtrar();
            Ok(b)
        }
    }

    /// Llegó la lista de apps, o una más nueva.
    pub fn poner_lista(&mut self, lista: Arc<Vec<Entrada>>) {
        if self.lista != lista {
            self.iconos.clear();
        }
        self.lista = lista;
        self.leida = true;
        self.filtrar();
    }

    /// Vuelve a buscar con lo que hay escrito.
    pub fn filtrar(&mut self) {
        // El menú Inicio trae todas, para recorrerlas con la rueda.
        let tope = if self.inicio { usize::MAX } else { FILAS };
        self.vistas = buscar(&self.lista, &self.campo.texto(), tope);
        (self.elegida, self.desde) = (0, 0);
    }

    /// Cuántas apps caben a la vista.
    fn filas(&self) -> usize {
        if self.inicio { COLUMNAS * HILERAS } else { FILAS }
    }

    /// De a cuántas se avanza al recorrer: una hilera entera en la cuadrícula.
    fn paso(&self) -> usize {
        if self.inicio { COLUMNAS } else { 1 }
    }

    /// El menú Inicio es más recto que el buscador.
    fn radio(inicio: bool) -> f32 {
        if inicio { 8.0 } else { 14.0 }
    }

    /// Dónde va la app que ocupa ese lugar entre las que se ven.
    fn celda(&self, lugar: usize) -> Caja {
        let u = self.u;
        if self.inicio {
            let lado = (self.lienzo.ancho as f32 - 2.0 * MARGEN * u) / COLUMNAS as f32;
            let (columna, hilera) = ((lugar % COLUMNAS) as f32, (lugar / COLUMNAS) as f32);
            Caja::nueva(MARGEN * u + columna * lado + 3.0 * u, (ARRIBA + MARGEN + hilera * CELDA) * u + 3.0 * u, lado - 6.0 * u, (CELDA - 6.0) * u)
        } else {
            Caja::nueva(MARGEN * u, (ARRIBA + lugar as f32 * FILA) * u + 2.0 * u, self.lienzo.ancho as f32 - 2.0 * MARGEN * u, (FILA - 4.0) * u)
        }
    }

    /// Deja a la vista la fila elegida.
    fn seguir_a_la_elegida(&mut self) {
        let (filas, paso) = (self.filas(), self.paso());
        if self.elegida < self.desde {
            self.desde = self.elegida / paso * paso;
        } else if self.elegida >= self.desde + filas {
            self.desde = (self.elegida / paso + 1) * paso - filas;
        }
    }

    /// La rueda del mouse: hacia arriba, las de más arriba.
    pub fn rodar(&mut self, vueltas: f32) -> bool {
        let paso = self.paso() as isize;
        // Hasta donde la última hilera, aunque quede a medio llenar, se alcanza a ver.
        let tope = ((self.vistas.len() as isize + paso - 1) / paso * paso - self.filas() as isize).max(0);
        let saltos = if self.inicio { vueltas.round() as isize } else { (vueltas * 3.0).round() as isize };
        let nueva = (self.desde as isize - saltos * paso).clamp(0, tope) as usize;
        std::mem::replace(&mut self.desde, nueva) != nueva
    }

    pub fn mover(&mut self, pasos: isize) {
        if !self.vistas.is_empty() {
            self.elegida = (self.elegida as isize + pasos).rem_euclid(self.vistas.len() as isize) as usize;
            self.seguir_a_la_elegida();
        }
    }

    /// Lo que hay que abrir si se aprieta Enter.
    pub fn elegida(&self) -> Option<&Entrada> {
        self.lista.get(*self.vistas.get(self.elegida)?)
    }

    /// La app que hay en ese punto de la ventana.
    fn fila_en(&self, x: f32, y: f32) -> Option<usize> {
        let a_la_vista = self.filas().min(self.vistas.len().saturating_sub(self.desde));
        (0..a_la_vista)
            .find(|&lugar| {
                let c = self.celda(lugar);
                x >= c.x && x < c.x + c.w && y >= c.y && y < c.y + c.h
            })
            .map(|lugar| self.desde + lugar)
    }

    /// Dónde va cada botón de abajo: ajustes a la izquierda y los demás a la derecha.
    fn botones(&self) -> Vec<(Pie, Caja)> {
        if !self.inicio {
            return Vec::new();
        }
        let u = self.u;
        let (ancho, alto) = (self.lienzo.ancho as f32, self.lienzo.alto as f32);
        let (h, aire) = ((PIE - 18.0) * u, 4.0 * u);
        let y = alto - PIE * u + (PIE * u - h) / 2.0;
        let izquierda = 2.0 * MARGEN * u;
        let mut cajas =
            vec![(Pie::Ajustes, Caja::nueva(izquierda, y, BOTON * u, h)), (Pie::Windows, Caja::nueva(izquierda + BOTON * u + aire, y, BOTON * u, h))];
        let resto = &DEL_PIE[2..];
        let mut x = ancho - 2.0 * MARGEN * u - resto.len() as f32 * BOTON * u - (resto.len() - 1) as f32 * aire;
        for p in resto {
            cajas.push((*p, Caja::nueva(x, y, BOTON * u, h)));
            x += BOTON * u + aire;
        }
        cajas
    }

    fn boton_en(&self, x: f32, y: f32) -> Option<Pie> {
        self.botones().into_iter().find(|(_, c)| x >= c.x && x < c.x + c.w && y >= c.y && y < c.y + c.h).map(|(p, _)| p)
    }

    /// Mueve el mouse por la lista. Devuelve si cambió la elegida.
    pub fn pasar_por(&mut self, x: f32, y: f32) -> bool {
        let encima = self.boton_en(x, y);
        if encima != self.pie_encima {
            self.pie_encima = encima;
            // Al salir de un botón se olvida el primer clic: el segundo tiene que ser seguido.
            if encima != self.por_confirmar {
                self.por_confirmar = None;
            }
            return true;
        }
        match self.fila_en(x, y) {
            Some(i) if i != self.elegida => {
                self.elegida = i;
                true
            }
            _ => false,
        }
    }

    pub fn clic(&mut self, x: f32, y: f32) -> Hizo {
        if let Some(p) = self.boton_en(x, y) {
            if p.se_confirma() && self.por_confirmar != Some(p) {
                self.por_confirmar = Some(p);
                return Hizo::Pintar;
            }
            return Hizo::Pie(p);
        }
        let Some(fila) = self.fila_en(x, y) else { return Hizo::Nada };
        self.elegida = fila;
        self.elegida().map_or(Hizo::Nada, |e| Hizo::Abrir(e.abrir.clone()))
    }

    pub fn pintar(&mut self, tema: &Tema, t: &Textos) {
        let u = self.u;
        let (ancho, alto) = (self.lienzo.ancho as f32, self.lienzo.alto as f32);
        self.lienzo.caja(Caja::nueva(0.0, 0.0, ancho, alto), 0.0, tema.fondo.al(1.0));
        self.lienzo.caja(Caja::nueva(0.0, ARRIBA * u - u.max(1.0), ancho, u.max(1.0)), 0.0, tema.contorno);
        let inicio = self.inicio;
        let (normal, chica) = (Estilo::normal(15.0 * u), Estilo::normal(12.5 * u));
        let lado = ((if inicio { ICONO_GRANDE } else { ICONO }) * u).round() as i32;
        if self.vistas.is_empty() {
            let dice = if !self.leida { tr("Buscando tus apps…") } else { tr("Ninguna app se llama así") };
            t.linea(&mut self.lienzo, dice, normal, tema.suave, 20.0 * u, t.base((ARRIBA + FILA / 2.0) * u, normal), ancho - 40.0 * u);
        }
        let (desde, filas) = (self.desde, self.filas());
        for (fila, &i) in self.vistas.iter().enumerate().skip(desde).take(filas) {
            let elegida = fila == self.elegida;
            let c = self.celda(fila - desde);
            if elegida {
                self.lienzo.caja(c, (if inicio { 6.0 } else { 9.0 }) * tema.esquinas * u, tema.realce);
            }
            let Some(e) = self.lista.get(i) else { continue };
            let icono = self.iconos.entry(i).or_insert_with(|| icono_guardado(&e.abrir, lado));
            if inicio {
                // El ícono arriba y el nombre debajo, centrados.
                if let Some(img) = icono {
                    self.lienzo.imagen((c.x + (c.w - img.ancho as f32) / 2.0).round() as i32, (c.y + 12.0 * u).round() as i32, img);
                }
                let nombre = Caja::nueva(c.x + 4.0 * u, c.y + (12.0 + ICONO_GRANDE + 6.0) * u, c.w - 8.0 * u, 22.0 * u);
                t.en_caja(&mut self.lienzo, &e.nombre, chica, tema.texto, nombre, Alinear::Centro);
            } else {
                let cy = c.y + c.h / 2.0;
                if let Some(img) = icono {
                    self.lienzo.imagen((c.x + 10.0 * u).round() as i32, (cy - img.alto as f32 / 2.0).round() as i32, img);
                }
                let x = c.x + (10.0 + ICONO + 12.0) * u;
                t.linea(&mut self.lienzo, &e.nombre, normal, tema.texto, x, t.base(cy, normal), c.x + c.w - x - 10.0 * u);
            }
        }
        if inicio {
            self.lienzo.caja(Caja::nueva(0.0, alto - PIE * u, ancho, u.max(1.0)), 0.0, tema.contorno);
            let botones = self.botones();
            for (p, c) in &botones {
                let espera = self.por_confirmar == Some(*p);
                if espera {
                    self.lienzo.caja(*c, 6.0 * tema.esquinas * u, tema.acento);
                } else if self.pie_encima == Some(*p) {
                    self.lienzo.caja(*c, 6.0 * tema.esquinas * u, tema.realce);
                }
                let color = if espera { tema.fondo.al(1.0) } else { tema.texto };
                // Los ajustes propios llevan el logo de la app. Si no se pudo leer, queda la rueda.
                if let (Pie::Ajustes, Some(logo)) = (*p, &self.logo) {
                    let (x, y) = (c.x + (c.w - logo.ancho as f32) / 2.0, c.y + (c.h - logo.alto as f32) / 2.0);
                    self.lienzo.imagen(x.round() as i32, y.round() as i32, logo);
                    continue;
                }
                let dibujo = 20.0 * u;
                trazos::dibujar(&mut self.lienzo, p.icono(), Caja::nueva(c.x + (c.w - dibujo) / 2.0, c.y + (c.h - dibujo) / 2.0, dibujo, dibujo), color, tema);
            }
            // Entre los botones se dice para qué es el que está bajo el mouse, o qué falta para apagar.
            let dice = match (self.por_confirmar, self.pie_encima) {
                (Some(Pie::Apagar), _) => tr("Haz clic otra vez para apagar"),
                (Some(_), _) => tr("Haz clic otra vez para reiniciar"),
                (None, Some(p)) => p.texto(),
                (None, None) => "",
            };
            if let (Some((_, primero)), Some((_, segundo))) = (botones.get(1), botones.get(2)) {
                let libre = Caja::nueva(primero.x + primero.w + 10.0 * u, primero.y, segundo.x - primero.x - primero.w - 20.0 * u, primero.h);
                let color = if self.por_confirmar.is_some() { tema.texto } else { tema.suave };
                t.en_caja(&mut self.lienzo, dice, Estilo::normal(13.0 * u), color, libre, Alinear::Derecha);
            }
        }
        self.lienzo.borde(Caja::nueva(0.0, 0.0, ancho, alto), Self::radio(inicio) * tema.esquinas * u, u.max(1.0), tema.contorno);
        let _ = unsafe { InvalidateRect(Some(self.ventana), None, false) };
    }

    /// Copia el dibujo a la ventana, cuando Windows lo pide.
    pub fn copiar(&self) {
        unsafe {
            let mut p = PAINTSTRUCT::default();
            let dc = BeginPaint(self.ventana, &mut p);
            let _ = BitBlt(dc, 0, 0, self.lienzo.ancho, self.lienzo.alto, Some(self.lienzo.dc()), 0, 0, SRCCOPY);
            let _ = EndPaint(self.ventana, &p);
        }
    }

    /// No tiene el teclado y no lo va a tener: sin esto quedaría encima de todo sin poder cerrarse.
    pub fn abandonado(&self) -> bool {
        self.abierto.elapsed() > Duration::from_millis(900) && unsafe { GetForegroundWindow() } != self.ventana
    }

    pub fn cerrar(self) {
        let ventana = self.ventana;
        drop(self.campo);
        let _ = unsafe { DestroyWindow(ventana) };
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn lista() -> Vec<Entrada> {
        limpiar(
            ["Cámara", "Calculadora", "Visual Studio Code", "Código de prueba", "Notas", "Bloc de notas", "Spotify", "Uninstall Spotify", "Notas"]
                .iter()
                .map(|n| Entrada::nueva(n, &format!("x:\\{n}.lnk")))
                .collect(),
        )
    }

    fn nombres(l: &[Entrada], consulta: &str) -> Vec<String> {
        buscar(l, consulta, FILAS).into_iter().map(|i| l[i].nombre.clone()).collect()
    }

    #[test]
    fn primero_lo_que_empieza_asi() {
        let l = lista();
        assert_eq!(nombres(&l, "ca"), ["Cámara", "Calculadora"]);
        assert_eq!(nombres(&l, "camara"), ["Cámara"]);
        // Empieza así, después una palabra empieza así, y al final lo contiene.
        assert_eq!(nombres(&l, "not"), ["Notas", "Bloc de notas"]);
        assert_eq!(nombres(&l, "cod"), ["Código de prueba", "Visual Studio Code"]);
        assert_eq!(nombres(&l, "  SPOT "), ["Spotify"]);
    }

    #[test]
    fn las_letras_salteadas_tambien_sirven() {
        let l = lista();
        assert_eq!(nombres(&l, "vsc"), ["Visual Studio Code"]);
        assert!(nombres(&l, "zzz").is_empty() && nombres(&[], "a").is_empty());
    }

    #[test]
    fn sin_escribir_salen_por_orden_y_sin_repetidos() {
        let l = lista();
        assert_eq!(l.len(), 7, "{l:?}");
        assert_eq!(nombres(&l, ""), ["Bloc de notas", "Calculadora", "Cámara", "Código de prueba", "Notas", "Spotify", "Visual Studio Code"]);
        assert_eq!(buscar(&l, "", 3).len(), 3);
    }

    #[test]
    fn las_mas_usadas_van_primero() {
        let mut l = lista();
        let ultima = l.len() - 1;
        l[ultima].usos = 9;
        let orden = buscar(&l, "", usize::MAX);
        assert_eq!(orden[0], ultima, "la más usada sale primero aunque su nombre vaya al final");
        let resto: Vec<_> = orden[1..].iter().map(|&i| l[i].clave.clone()).collect();
        assert!(resto.windows(2).all(|p| p[0] <= p[1]), "las demás siguen por orden alfabético");
    }

    #[test]
    fn el_nombre_se_compara_sin_la_carpeta_de_apps() {
        assert_eq!(nombre_para_windows("shell:AppsFolder\\Chrome"), "chrome");
        assert_eq!(nombre_para_windows("shell:AppsFolder\\{6D809377}\\Blender\\blender.exe"), "{6d809377}\\blender\\blender.exe");
        assert_eq!(nombre_para_windows("C:\\Juegos\\Uno.lnk"), "c:\\juegos\\uno.lnk");
    }

    #[test]
    fn los_nombres_que_anota_windows_se_leen() {
        assert_eq!(descorrer("Puebzr"), "Chrome");
        assert_eq!(descorrer("{6Q809377}\\Oyraqre 5.3\\oyraqre.rkr"), "{6D809377}\\Blender 5.3\\blender.exe");
    }
}
