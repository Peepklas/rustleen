// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Las apps del dock: cuáles están abiertas, y abrirlas, traerlas al frente o cerrarlas.

use crate::ajustes::Fija;
use crate::iconos;
use crate::internet::es_web;
use crate::lienzo::Imagen;
use crate::memoria;
use crate::procesos;
use crate::ventana_activa;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, PROPERTYKEY, RECT, WPARAM};
use windows::Win32::Storage::EnhancedStorage::{
    PKEY_AppUserModel_ID, PKEY_AppUserModel_RelaunchCommand, PKEY_AppUserModel_RelaunchDisplayNameResource, PKEY_AppUserModel_RelaunchIconResource,
    PKEY_Link_Arguments,
};
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::{IShellItem2, SEE_MASK_NOASYNC, SHCreateItemFromParsingName, SHELLEXECUTEINFOW, SIGDN_NORMALDISPLAY, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR, w};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct App {
    pub fija: Fija,
    pub fijada: bool,
    /// Sus ventanas abiertas, la más reciente primero.
    pub ventanas: Vec<isize>,
    /// Si su imagen es la que muestra su ventana. Se averigua cuando se abre, y cada vez que la cambia.
    prestada: Option<bool>,
    /// El último ícono que se le vio a su ventana.
    visto: Option<usize>,
    /// El mismo, si la imagen depende de él. Con otro, hay que dibujarla de nuevo.
    pub marca: usize,
}

/// Una ventana abierta, con lo necesario para saber de qué app es.
#[derive(Clone, Debug, Default)]
pub struct Ventana {
    pub v: isize,
    pub id: String,
    pub programa: String,
    /// Cómo volver a abrirla, si la ventana lo dice.
    pub relanzar: Option<Relanzar>,
}

/// Lo que una ventana declara para que se pueda fijar: las páginas instaladas lo usan.
#[derive(Clone, Debug, Default)]
pub struct Relanzar {
    pub orden: String,
    pub nombre: String,
    pub icono: String,
}

impl App {
    pub fn de_fija(fija: Fija) -> Self {
        Self { fija, fijada: true, ..Self::default() }
    }

    fn es_suya(&self, w: &Ventana) -> bool {
        let igual = |a: &str, b: &str| !a.is_empty() && a.eq_ignore_ascii_case(b);
        let f = &self.fija;
        if !f.id.is_empty() && !w.id.is_empty() {
            // Si ambas se identifican, eso manda: el Explorador y el Panel de control comparten
            // programa, y también Chrome y sus páginas. Los perfiles de un navegador sí van juntos.
            let otro_perfil = w.id.to_lowercase().starts_with(&format!("{}.userdata.", f.id.to_lowercase()));
            return igual(&f.id, &w.id) || otro_perfil;
        }
        igual(&f.abrir, &w.programa) || igual(&f.programa, &w.programa)
    }

    /// Lo que la distingue de las demás, aunque compartan programa.
    pub fn clave(&self) -> String {
        [self.fija.id.as_str(), &self.fija.abrir, &self.fija.argumentos].join("\t")
    }

    /// Lo que distingue a su imagen, si no se le elige otra. Cambia si su ventana la cambia.
    pub fn sello(&self) -> String {
        format!("{}\t{}", self.clave(), self.marca)
    }

    /// Lo mismo, para comparar sin armar el texto.
    pub fn resumir_sello(&self, h: &mut impl Hasher) {
        (&self.fija.id, &self.fija.abrir, &self.fija.argumentos, self.marca).hash(h);
    }

    /// Una página de internet abierta como app. Comparte programa con el navegador.
    pub fn es_pagina(&self) -> bool {
        es_pagina(&self.fija.id, &self.fija.programa) || es_pagina(&self.fija.id, &self.fija.abrir)
    }

    /// Corre dentro de un programa que sirve para muchos, como Java o Python.
    fn es_huesped(&self) -> bool {
        es_anfitrion(&self.fija.programa) || es_anfitrion(&self.fija.abrir)
    }

    /// Si no está fijada y no se sabe cómo volver a abrirla, no tiene sentido fijarla.
    pub fn se_puede_fijar(&self) -> bool {
        self.fijada || !(self.es_pagina() || self.es_huesped()) || !self.fija.argumentos.is_empty()
    }

    /// Las apps de la Tienda viven dentro de un programa de Windows, y las páginas dentro del
    /// navegador: ahí el nombre del programa no sirve, pero el título de la ventana sí.
    pub fn se_llama_como_su_ventana(&self) -> bool {
        let p = self.fija.programa.to_lowercase();
        let suelta = (self.es_pagina() || self.es_huesped()) && self.fija.argumentos.is_empty();
        !self.fijada && (p.is_empty() || p.ends_with("\\applicationframehost.exe") || suelta)
    }

    /// Con qué se la reconoce para ponerle otra imagen, esté fijada o solo abierta.
    pub fn quien(&self) -> String {
        if self.fija.id.is_empty() { self.fija.abrir.to_lowercase() } else { self.fija.id.clone() }
    }

    /// La dirección de una página abierta como app, para pedirle su logo. Las instaladas ya traen el
    /// suyo, y las que están en este equipo no dicen por qué puerto responden.
    pub fn direccion(&self) -> Option<String> {
        if !self.es_pagina() || !self.fija.icono.is_empty() { None } else { direccion_de(&self.fija.id) }
    }

    /// Mira qué ícono muestra su ventana, si la app depende de ese. Puede cambiar: una página abierta
    /// como app muestra primero uno cualquiera, y el suyo aparece cuando termina de cargar.
    fn mirar_ventana(&mut self, conocidas: &mut Conocidas) {
        let f = &self.fija;
        let se_sabe = f.id.contains('!') || !f.icono.is_empty() || f.abrir.starts_with("shell:");
        let Some(v) = self.ventanas.first().filter(|_| !se_sabe) else {
            self.marca = 0;
            return;
        };
        let (mango, recien) = conocidas.mango(*v);
        // Una que recién aparece puede no tener ícono todavía: entonces se averigua de nuevo la próxima vez.
        if self.visto != Some(mango) || (recien && self.prestada.is_none()) {
            self.prestada = self.depende_de(mango);
            self.visto = Some(mango);
        }
        self.marca = if self.prestada == Some(true) { mango } else { 0 };
    }

    /// Le pone nombre si no lo tiene: el que declara su programa, o el título de su ventana.
    fn nombrar(&mut self) {
        let sin_nombre = self.fija.nombre.is_empty();
        if self.se_llama_como_su_ventana() || (sin_nombre && self.es_pagina()) {
            self.fija.nombre = self.ventanas.first().map(|v| titulo(*v)).unwrap_or_default();
        } else if sin_nombre {
            self.fija.nombre = procesos::nombre(&self.fija.programa);
        }
    }

    /// Si su imagen es la de ese ícono de su ventana, y no la de su programa.
    fn depende_de(&self, mango: usize) -> Option<bool> {
        let f = &self.fija;
        if self.es_pagina() {
            return Some(true);
        }
        let es_programa = |p: &&String| p.to_lowercase().ends_with(".exe");
        let Some(programa) = [&f.abrir, &f.programa].into_iter().find(es_programa) else { return Some(f.abrir.is_empty() && f.programa.is_empty()) };
        if self.es_huesped() || !iconos::trae_icono(programa) {
            return Some(true);
        }
        // Las del menú Inicio llevan siempre el mismo, aunque la ventana muestre otro: en el Explorador, por
        // ejemplo, es el de la carpeta que esté abierta.
        if en_inicio(&f.id).is_some() {
            return Some(false);
        }
        // Casi todas muestran el de su programa, y conviene sacarlo de ahí, donde viene más grande. Si la
        // ventana muestra otro, manda ese, igual que en la barra de Windows.
        let suyo = ventana_activa::de_mango(mango)?;
        let del_programa = iconos::de_programa(programa, suyo.ancho)?;
        Some(!iconos::se_parecen(&suyo, &del_programa) && !iconos::es_uno_cualquiera(&suyo))
    }

    /// Su imagen, tal como viene.
    pub fn imagen(&self) -> Option<Imagen> {
        let f = &self.fija;
        let de_ventana = || self.ventanas.first().filter(|_| self.prestada == Some(true)).and_then(|v| ventana_activa::icono(HWND(*v as _), true));
        let de_tienda = if f.id.contains('!') { de_la_lista(&f.id) } else { String::new() };
        iconos::buscar(&[&f.icono]).or_else(de_ventana).or_else(|| iconos::buscar(&[&de_tienda, &f.abrir, &f.programa]))
    }
}

/// Una app en la lista del menú Inicio, donde están también las de la Tienda.
pub fn de_la_lista(id: &str) -> String {
    format!("shell:AppsFolder\\{id}")
}

/// El acceso que tiene en el menú Inicio: su nombre y con qué argumentos llama a su programa.
fn en_inicio(id: &str) -> Option<(String, String)> {
    if id.is_empty() {
        return None;
    }
    unsafe {
        let acceso: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(de_la_lista(id)), None).ok()?;
        let nombre = tomar(acceso.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?)?;
        let argumentos = acceso.GetString(&PKEY_Link_Arguments).ok().and_then(|a| tomar(a)).unwrap_or_default();
        Some((nombre, argumentos))
    }
}

/// Un texto que Windows entrega para que uno lo borre después.
unsafe fn tomar(texto: PWSTR) -> Option<String> {
    unsafe {
        let s = texto.to_string().ok();
        CoTaskMemFree(Some(texto.0.cast()));
        s
    }
}

/// De "Chrome.www.ejemplo.cl_/tienda" a "https://www.ejemplo.cl/tienda".
fn direccion_de(id: &str) -> Option<String> {
    let (servidor, camino) = id.split_once('.')?.1.split_once('_')?;
    let nombre = servidor.rsplit('.').next()?;
    // Un nombre de verdad termina en letras: así quedan fuera las direcciones de red, como 127.0.0.1.
    let de_internet = servidor.contains('.') && nombre.len() >= 2 && nombre.chars().all(|c| c.is_ascii_alphabetic()) && nombre != "local";
    de_internet.then(|| format!("https://{servidor}/{}", camino.trim_start_matches('/')))
}

/// El ícono de un programa del que solo se sabe su identificador, como el reproductor que está sonando.
pub fn icono_de(id: &str, lado: i32) -> Option<Imagen> {
    // Los perfiles de un navegador se identifican como "Chrome.UserData.Profile 1".
    let corto = id.split(".UserData.").next().unwrap_or(id);
    if let Some(i) = iconos::de_app(&[&de_la_lista(id), &de_la_lista(corto)], lado) {
        return Some(i);
    }
    // Los demás se identifican con el nombre de su archivo, y están abiertos.
    let archivo = id.rsplit('\\').next().unwrap_or(id);
    let (ruta, _) = procesos::datos(memoria::proceso_de(archivo)?)?;
    iconos::de_app(&[&ruta], lado)
}

/// Mira qué hay abierto y pone al día las apps del dock. Puede demorar, porque les pregunta a los demás programas.
pub fn repasar(apps: &mut Vec<App>, conocidas: &mut Conocidas) {
    repartir(apps, &conocidas.abiertas());
    for a in apps {
        a.nombrar();
        a.mirar_ventana(conocidas);
    }
}

/// Reparte las ventanas entre las apps. Las que no están fijadas aparecen mientras tengan
/// alguna ventana abierta, y conservan su lugar.
fn repartir(apps: &mut Vec<App>, ventanas: &[Ventana]) {
    for a in apps.iter_mut() {
        a.ventanas.clear();
    }
    for w in ventanas {
        if let Some(a) = apps.iter_mut().find(|a| a.es_suya(w)) {
            a.ventanas.push(w.v);
        } else {
            apps.push(App { fija: fija_de(w), ventanas: vec![w.v], ..App::default() });
        }
    }
    apps.retain(|a| a.fijada || !a.ventanas.is_empty());
}

/// Cómo quedaría fijada la app de una ventana. El nombre, si falta, se busca después.
fn fija_de(w: &Ventana) -> Fija {
    let mut f = Fija { id: w.id.clone(), abrir: w.programa.clone(), programa: w.programa.clone(), ..Default::default() };
    if w.id.contains('!') {
        f.abrir = de_la_lista(&w.id);
    } else if let Some(r) = w.relanzar.as_ref().filter(|r| es_pagina(&w.id, &w.programa) && r.orden.contains("--app")) {
        (f.abrir, f.argumentos) = partir_orden(&r.orden);
        // El nombre y el ícono pueden venir como referencia a un recurso ("@…"), que no sirve aquí.
        f.nombre = Some(&r.nombre).filter(|n| !n.starts_with('@')).cloned().unwrap_or_default();
        f.icono = r.icono.rsplit_once(',').map_or(r.icono.as_str(), |(ruta, _)| ruta).to_string();
    } else if !es_pagina(&w.id, &w.programa)
        && let Some((nombre, argumentos)) = en_inicio(&w.id)
        && !argumentos.trim().is_empty()
    {
        // Hay programas que abren varias apps, como Overwolf. Lo que las distingue son esos argumentos.
        (f.nombre, f.abrir) = (nombre, de_la_lista(&w.id));
    }
    f
}

/// "Chrome._crx_…" y "Chrome.127.0.0.1_/" son páginas. "Chrome" y "Chrome.UserData.Profile 1" no.
fn es_pagina(id: &str, programa: &str) -> bool {
    let archivo = programa.rsplit('\\').next().unwrap_or_default().to_lowercase();
    id.contains('_') && ["chrome.exe", "msedge.exe", "brave.exe", "vivaldi.exe", "opera.exe", "chromium.exe"].contains(&archivo.as_str())
}

/// Programas que hacen funcionar a otros: su nombre y su ícono no dicen qué es lo que está abierto.
/// Minecraft, por ejemplo, corre en Java.
fn es_anfitrion(programa: &str) -> bool {
    let archivo = programa.rsplit('\\').next().unwrap_or_default().to_lowercase();
    ["javaw.exe", "java.exe", "pythonw.exe", "python.exe", "electron.exe"].contains(&archivo.as_str())
}

/// Separa el programa de sus argumentos en una orden como `"C:\…\chrome.exe" --app-id=abc`.
fn partir_orden(orden: &str) -> (String, String) {
    let orden = orden.trim();
    let (programa, resto) = match orden.strip_prefix('"') {
        Some(r) => r.split_once('"').unwrap_or((r, "")),
        None => orden.split_once(' ').unwrap_or((orden, "")),
    };
    (programa.to_string(), resto.trim().to_string())
}

/// Lo que ya se sabe de las ventanas abiertas.
///
/// Las respuestas casi nunca cambian, y cada una la da su propio programa. A una ventana recién abierta se le
/// pregunta seguido, porque puede que todavía no tenga listos su identificador ni su ícono. A las demás, de vez en
/// cuando.
#[derive(Default)]
pub struct Conocidas(HashMap<isize, Conocida>);

struct Conocida {
    pid: u32,
    desde: Instant,
    /// Cuándo se le preguntó qué es, y la respuesta. `None` es que no va en el dock.
    que_es: (Instant, Option<Ventana>),
    /// Lo mismo, con el ícono que muestra.
    mango: Option<(Instant, usize)>,
}

impl Conocida {
    fn toca(&self, ultima: Instant) -> bool {
        let recien = self.desde.elapsed() < Duration::from_secs(8);
        ultima.elapsed() >= Duration::from_millis(if recien { 300 } else { 6000 })
    }
}

impl Conocidas {
    /// Las ventanas que una barra de tareas mostraría, de adelante hacia atrás.
    fn abiertas(&mut self) -> Vec<Ventana> {
        let ventanas = de_usuario();
        self.0.retain(|v, _| ventanas.contains(&HWND(*v as _)));
        ventanas.into_iter().filter_map(|v| self.que_es(v)).collect()
    }

    fn que_es(&mut self, v: HWND) -> Option<Ventana> {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(v, Some(&mut pid)) };
        // Windows vuelve a usar los números de las ventanas que se cerraron: por eso se compara también el proceso.
        match self.0.get_mut(&(v.0 as isize)).filter(|c| c.pid == pid) {
            Some(c) if !c.toca(c.que_es.0) => c.que_es.1.clone(),
            Some(c) => {
                c.que_es = (Instant::now(), describir(v, pid));
                c.que_es.1.clone()
            }
            None => {
                let (ahora, es) = (Instant::now(), describir(v, pid));
                self.0.insert(v.0 as isize, Conocida { pid, desde: ahora, que_es: (ahora, es.clone()), mango: None });
                es
            }
        }
    }

    /// Cuál es el ícono que muestra, y si se lo acaba de preguntar.
    fn mango(&mut self, v: isize) -> (usize, bool) {
        let preguntar = || ventana_activa::mango(HWND(v as _), true);
        let Some(c) = self.0.get_mut(&v) else { return (preguntar(), true) };
        match c.mango {
            Some((cuando, mango)) if !c.toca(cuando) => (mango, false),
            _ => {
                let mango = preguntar();
                c.mango = Some((Instant::now(), mango));
                (mango, true)
            }
        }
    }
}

fn de_usuario() -> Vec<HWND> {
    unsafe extern "system" fn anotar(v: HWND, lista: LPARAM) -> BOOL {
        if es_de_usuario(v) {
            unsafe { (*(lista.0 as *mut Vec<HWND>)).push(v) };
        }
        true.into()
    }
    let mut lista: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(anotar), LPARAM(&raw mut lista as isize)) };
    lista
}

fn es_de_usuario(v: HWND) -> bool {
    unsafe {
        // Hay cientos, y casi ninguna se ve: esas se descartan de inmediato.
        if !IsWindowVisible(v).as_bool() {
            return false;
        }
        let estilo = GetWindowLongPtrW(v, GWL_EXSTYLE) as u32;
        let de_app = estilo & WS_EX_APPWINDOW.0 != 0;
        // Las que dejan pasar los clics son capas encima de otra cosa, como la de NVIDIA.
        let de_herramienta = estilo & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0) != 0;
        if (!de_app && (de_herramienta || GetWindow(v, GW_OWNER).is_ok())) || GetWindowTextLengthW(v) == 0 {
            return false;
        }
        // Pidió no aparecer en la barra de tareas (ITaskbarList::DeleteTab), o no tiene tamaño.
        let mut r = RECT::default();
        let sin_tamano = GetWindowRect(v, &mut r).is_err() || r.right <= r.left || r.bottom <= r.top;
        if sin_tamano || !GetPropW(v, w!("ITaskList_Deleted")).is_invalid() {
            return false;
        }
        !ventana_activa::oculta(v) && ventana_activa::es_normal(v)
    }
}

fn es_la_de_ajustes(v: HWND) -> bool {
    let mut letras = [0u16; 32];
    let n = unsafe { GetClassNameW(v, &mut letras) }.max(0) as usize;
    String::from_utf16_lossy(&letras[..n]) == "RustleenAjustes"
}

/// Programas cuyas ventanas son paneles sobre el escritorio, no algo que se cambie con el dock.
/// Las de WebView2 siempre son parte de otro programa, que es el que tiene la ventana.
fn es_adorno(programa: &str) -> bool {
    let archivo = programa.rsplit('\\').next().unwrap_or_default().to_lowercase();
    ["seelen-ui.exe", "slu-service.exe", "msedgewebview2.exe", "textinputhost.exe"].contains(&archivo.as_str())
}

fn describir(v: HWND, pid: u32) -> Option<Ventana> {
    // De las ventanas propias solo cuenta la de ajustes: es la única que alguien querría volver a traer.
    if pid == std::process::id() && !es_la_de_ajustes(v) {
        return None;
    }
    let (programa, id_proceso) = procesos::datos(pid).unwrap_or_default();
    if es_adorno(&programa) {
        return None;
    }
    let datos: Option<IPropertyStore> = unsafe { SHGetPropertyStoreForWindow(v) }.ok();
    let propiedad = |cual: &PROPERTYKEY| datos.as_ref().and_then(|d| texto_de(d, cual));
    let id = id_proceso.or_else(|| propiedad(&PKEY_AppUserModel_ID)).unwrap_or_default();
    let relanzar = propiedad(&PKEY_AppUserModel_RelaunchCommand).map(|orden| Relanzar {
        orden,
        nombre: propiedad(&PKEY_AppUserModel_RelaunchDisplayNameResource).unwrap_or_default(),
        icono: propiedad(&PKEY_AppUserModel_RelaunchIconResource).unwrap_or_default(),
    });
    (!programa.is_empty() || !id.is_empty()).then_some(Ventana { v: v.0 as isize, id, programa, relanzar })
}

/// El ícono de la app de la Tienda que tiene esa ventana. Todas viven dentro de un mismo programa de
/// Windows, así que ni la ventana ni el programa dan el suyo.
pub fn icono_de_tienda(v: HWND) -> Option<Imagen> {
    let datos: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(v) }.ok()?;
    iconos::buscar(&[&de_la_lista(&texto_de(&datos, &PKEY_AppUserModel_ID)?)])
}

/// Un dato que la ventana declara para la barra de tareas, como su identificador de app.
fn texto_de(datos: &IPropertyStore, cual: &PROPERTYKEY) -> Option<String> {
    unsafe {
        let mut valor = datos.GetValue(cual).ok()?;
        let texto = PropVariantToStringAlloc(&valor).ok().and_then(|t| tomar(t));
        let _ = PropVariantClear(&mut valor);
        texto.filter(|t| !t.is_empty())
    }
}

pub fn titulo(v: isize) -> String {
    let mut letras = [0u16; 256];
    let n = unsafe { GetWindowTextW(HWND(v as _), &mut letras) }.max(0) as usize;
    String::from_utf16_lossy(&letras[..n])
}

// ---- Acciones ----

/// Abre un programa desde otro hilo, para que el dock no se congele mientras Windows lo busca.
pub fn abrir(que: &str, argumentos: &str) {
    // Una comilla o un espacio en la dirección de una página podría pasarle otras órdenes al navegador.
    let que = &if es_web(que) { que.trim().replace('"', "%22").replace(char::is_whitespace, "%20") } else { que.to_string() };
    // El dock nunca toma el foco, así que hay que darle permiso al programa para ponerse al frente.
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    // Muchos programas esperan partir desde su propia carpeta.
    let carpeta = que.rsplit_once('\\').map(|(c, _)| c).filter(|c| c.contains(":\\")).unwrap_or_default();
    let (que, argumentos, carpeta) = (HSTRING::from(que), HSTRING::from(argumentos), HSTRING::from(carpeta));
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let mut orden = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            // Las apps de la Tienda se abren por partes: sin esto, al terminar este hilo quedarían a medio abrir.
            fMask: SEE_MASK_NOASYNC,
            lpFile: PCWSTR(que.as_ptr()),
            lpParameters: PCWSTR(argumentos.as_ptr()),
            lpDirectory: if carpeta.is_empty() { PCWSTR::null() } else { PCWSTR(carpeta.as_ptr()) },
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        // Si no se pudo, el mismo Windows dice por qué.
        let _ = ShellExecuteExW(&mut orden);
        CoUninitialize();
    });
}

pub fn traer(v: isize) {
    let v = HWND(v as _);
    unsafe {
        if IsIconic(v).as_bool() {
            let _ = ShowWindowAsync(v, SW_RESTORE);
        }
        let _ = SetForegroundWindow(v);
    }
}

pub fn minimizar(v: isize) {
    let _ = unsafe { ShowWindowAsync(HWND(v as _), SW_MINIMIZE) };
}

/// Le pide a la ventana que se cierre. Si tiene algo sin guardar, ella pregunta.
pub fn pedir_cierre(v: isize) {
    let _ = unsafe { PostMessageW(Some(HWND(v as _)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}

/// Qué hacer con un clic, según las ventanas de la app y cuál está al frente.
#[derive(Debug, PartialEq)]
pub enum Clic {
    Abrir,
    Traer(isize),
    Minimizar(isize),
}

pub fn al_hacer_clic(ventanas: &[isize], frente: isize) -> Clic {
    let Some(primera) = ventanas.first() else { return Clic::Abrir };
    if !ventanas.contains(&frente) {
        return Clic::Traer(*primera);
    }
    // Con varias ventanas, cada clic pasa a la que lleva más tiempo atrás.
    match ventanas.iter().rev().find(|v| **v != frente) {
        Some(otra) => Clic::Traer(*otra),
        None => Clic::Minimizar(frente),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn app(nombre: &str, id: &str, abrir: &str, programa: &str) -> App {
        App::de_fija(Fija { nombre: nombre.into(), id: id.into(), abrir: abrir.into(), programa: programa.into(), ..Default::default() })
    }

    fn w(v: isize, id: &str, programa: &str) -> Ventana {
        Ventana { v, id: id.into(), programa: programa.into(), relanzar: None }
    }

    #[test]
    fn cada_ventana_va_con_su_app() {
        let mut apps = vec![
            app("Explorador", "Microsoft.Windows.Explorer", "C:\\Windows\\explorer.exe", ""),
            app("Chrome", "Chrome", "C:\\Chrome\\chrome.exe", ""),
            app("Steam", "Valve.Steam.Client", "C:\\Steam\\Steam.exe", "C:\\Steam\\bin\\steamwebhelper.exe"),
            app("Spotify", "SpotifyAB!Spotify", "shell:AppsFolder\\SpotifyAB!Spotify", ""),
        ];
        let ventanas = [
            w(1, "Chrome.UserData.Profile2", "c:\\chrome\\CHROME.EXE"), // otro perfil: va con Chrome
            w(2, "", "C:\\Steam\\bin\\steamwebhelper.exe"),
            w(3, "Microsoft.Windows.ControlPanel", "C:\\Windows\\explorer.exe"),
            w(4, "Microsoft.Windows.Explorer", "C:\\Windows\\explorer.exe"),
            w(5, "SpotifyAB!Spotify", "C:\\Program Files\\WindowsApps\\Spotify_9\\Spotify.exe"),
            w(6, "Chrome", "C:\\Chrome\\chrome.exe"),
            w(7, "", "C:\\Notas\\notas.exe"),
            w(8, "Chrome.127.0.0.1_/", "C:\\Chrome\\chrome.exe"), // una página como app: va aparte
        ];
        repartir(&mut apps, &ventanas);
        let resumen: Vec<_> = apps.iter().map(|a| (a.ventanas.clone(), a.fijada)).collect();
        assert_eq!(resumen, [(vec![4], true), (vec![1, 6], true), (vec![2], true), (vec![5], true), (vec![3], false), (vec![7], false), (vec![8], false)]);

        // Al cerrarse, las que no están fijadas se van y las fijadas quedan.
        repartir(&mut apps, &ventanas[..1]);
        assert_eq!(apps.iter().map(|a| a.ventanas.len()).collect::<Vec<_>>(), [0, 1, 0, 0]);
    }

    #[test]
    fn lo_que_corre_en_java_no_se_confunde_con_java() {
        let mut apps = Vec::new();
        repartir(&mut apps, &[w(1, "", "C:\\CurseForge\\runtime\\bin\\javaw.exe"), w(2, "", "C:\\Notas\\notas.exe")]);
        let resumen: Vec<_> = apps.iter().map(|a| (a.se_llama_como_su_ventana(), a.se_puede_fijar())).collect();
        assert_eq!(resumen, [(true, false), (false, true)]);
    }

    #[test]
    fn el_explorador_se_reconoce_aunque_no_se_identifique() {
        let mut apps = vec![app("Explorador", "Microsoft.Windows.Explorer", "C:\\Windows\\explorer.exe", "")];
        repartir(&mut apps, &[w(1, "", "C:\\WINDOWS\\explorer.exe")]);
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].ventanas, [1]);
    }

    #[test]
    fn las_paginas_se_fijan_solo_si_se_sabe_abrirlas() {
        let chrome = "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe";
        let orden = format!("\"{chrome}\" --profile-directory=Default --app-id=abc");
        let instalada = Ventana {
            relanzar: Some(Relanzar { orden, nombre: "Mi página".into(), icono: "C:\\iconos\\mi pagina.ico,0".into() }),
            ..w(1, "Chrome._crx_abc", chrome)
        };
        let suelta = w(2, "Chrome.127.0.0.1_/", chrome);
        let mut apps = Vec::new();
        repartir(&mut apps, &[instalada, suelta, w(3, "Chrome", chrome)]);
        let f = &apps[0].fija;
        assert_eq!((f.nombre.as_str(), f.abrir.as_str(), f.argumentos.as_str()), ("Mi página", chrome, "--profile-directory=Default --app-id=abc"));
        assert_eq!(f.icono, "C:\\iconos\\mi pagina.ico");
        assert_eq!(apps.iter().map(App::se_puede_fijar).collect::<Vec<_>>(), [true, false, true]);
        assert_eq!(apps.iter().map(App::se_llama_como_su_ventana).collect::<Vec<_>>(), [false, true, false]);
        assert!(apps[0].clave() != apps[2].clave(), "cada una guarda su propio ícono");
    }

    #[test]
    fn sabe_la_direccion_de_una_pagina() {
        assert_eq!(direccion_de("Chrome.www.ejemplo.cl_/tienda").as_deref(), Some("https://www.ejemplo.cl/tienda"));
        assert_eq!(direccion_de("MSEdge.music.youtube.com_/").as_deref(), Some("https://music.youtube.com/"));
        for local in ["Chrome.127.0.0.1_/", "Chrome.localhost_/", "Chrome.192.168.1.9_/", "Chrome._crx_abcdef", "Chrome", "Chrome.pc.local_/"] {
            assert_eq!(direccion_de(local), None, "{local}");
        }
    }

    #[test]
    fn el_clic_hace_lo_esperado() {
        assert_eq!(al_hacer_clic(&[], 9), Clic::Abrir);
        assert_eq!(al_hacer_clic(&[1], 9), Clic::Traer(1));
        assert_eq!(al_hacer_clic(&[1], 1), Clic::Minimizar(1));
        assert_eq!(al_hacer_clic(&[1, 2, 3], 9), Clic::Traer(1));
        assert_eq!(al_hacer_clic(&[1, 2, 3], 1), Clic::Traer(3));
        assert_eq!(al_hacer_clic(&[1, 2], 2), Clic::Traer(1));
    }
}
