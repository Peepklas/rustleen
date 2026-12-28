// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! La aplicación: junta la barra, el dock, los widgets y los ajustes, y decide cuándo mostrar cada cosa.

use crate::ajustes::{self, Ajustes, Muestra, Num, Op, Si};
use crate::apps::{self, Clic};
use crate::audio::{self, Audio};
use crate::aviso_volumen::AvisoVolumen;
use crate::ayudante::{self, Icono};
use crate::barra::{self, Accion as Toca, Barra, Estado, Zona};
use crate::bateria;
use crate::buscador::{self, Busca, Buscador, Entrada, Hizo, Pie};
use crate::clima;
use crate::datos::{Datos, Necesita};
use crate::dock::{self, Contenido, Dock, Pieza};
use crate::escribir::Escribir;
use crate::fondos::{self, Fondo};
use crate::historial::Historial;
use crate::lienzo::Color;
use crate::logos;
use crate::memoria::{self, Grupo};
use crate::mesa::{Colores, Mesa, Pantalla};
use crate::modulos::Modulo;
use crate::musica::{self, Orden as Pista};
use crate::panel::Panel;
use crate::panel_ajustes::{self, AppDelDock, Mouse, PanelAjustes, Respuesta, Vista};
use crate::pintar_widget::{Toque, tema_de};
use crate::rapido::{self, Parte, Rapido};
use crate::red::Red;
use crate::reloj;
use crate::superficie::{Lado, Orden, Superficie};
use crate::tema;
use crate::texto::Textos;
use crate::ui::{Accion, Pestana};
use crate::ventana_activa::{self, Vigia};
use crate::vistas;
use crate::widgets::{self, Tipo, Widget};
use crate::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// La lista de apps instaladas que acaba de leer otro hilo.
static LEIDAS: Mutex<Option<Vec<Entrada>>> = Mutex::new(None);
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, MonitorFromWindow,
};
use windows::Win32::System::Com::CoUninitialize;
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::Accessibility::WINEVENTPROC;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    RegisterHotKey, SendInput, UnregisterHotKey, VIRTUAL_KEY, VK_A, VK_CONTROL, VK_D, VK_LBUTTON, VK_LWIN, VK_N, VK_S, VK_SHIFT, VK_SPACE, VK_Y, VK_Z,
};
use windows::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};
use windows::core::BOOL;

/// Mientras el dock se ve, cada cuánto se revisan las ventanas abiertas, y cada cuánto la música.
const REPASO: Duration = Duration::from_millis(700);
const REPASO_MUSICA: Duration = Duration::from_secs(2);
/// El panel de RAM se cierra solo si pasa este tiempo sin que nadie lo use.
const PANEL_SOLO: Duration = Duration::from_secs(8);
/// Dónde parte la barra si la de Seelen UI está encendida, para quedar justo debajo.
const BARRA_DE_SEELEN: f32 = 28.0;
/// Cada cuánto se mira si Seelen UI está abierto.
const CADA_SEELEN: Duration = Duration::from_secs(5);
/// Lo mínimo entre un dibujo y otro cuando se mueve el mouse. Hay mouses que avisan mil veces por segundo, y la
/// pantalla muestra muchas menos.
const CUADRO: Duration = Duration::from_millis(6);
/// Al partir, un dock espera sus íconos antes de mostrarse. Pero no para siempre.
const ESPERA_ICONOS: Duration = Duration::from_secs(4);

// Lo que se le encarga al ayudante.
const APPS: usize = 0;
const VENTANA: usize = 1;
const SEELEN: usize = 2;

/// Cómo va algo que se le encargó al ayudante.
#[derive(Clone, Copy, PartialEq, Default)]
enum Encargado {
    #[default]
    Nada,
    EnCamino,
    /// Mientras lo averiguaba pudo cambiar: hay que mirar otra vez.
    OtraVez,
}

/// Lo que se está apretando con el mouse.
struct Agarre {
    zona: Option<Zona>,
    pieza: Option<Pieza>,
    desde: POINT,
    /// Se movió lo suficiente: ya no es un clic, se está ordenando el dock.
    arrastrando: bool,
}

pub struct App {
    pub ajustes: Ajustes,
    pub apps: Vec<apps::App>,
    pub vigia: Vigia,
    pub mesa: Mesa,
    instancia: HINSTANCE,
    estado: Estado,
    textos: Textos,
    audio: Option<Audio>,
    red: Red,
    barras: Vec<Barra>,
    docks: Vec<Dock>,
    papelera_llena: bool,
    /// Si Seelen UI está abierto con su barra y con su dock encendidos.
    seelen: [Muestra; 2],
    seelen_revisado: Instant,
    /// Lo que usaba Seelen UI la última vez que estuvo abierto.
    recuerdo: Option<Grupo>,
    panel: Option<Panel>,
    rapido: Option<Rapido>,
    rapido_usado: Instant,
    panel_usado: Instant,
    panel_ajustes: Option<PanelAjustes>,
    /// Lo que se está escribiendo en una nota del escritorio.
    escribir: Option<Escribir>,
    buscador: Option<Buscador>,
    aviso_volumen: Option<AvisoVolumen>,
    /// Cómo estaba puesto el aviso de volumen la última vez que se miró.
    volumen_visto: Option<(bool, &'static str, &'static str, f32)>,
    /// Las apps instaladas, tal como se leyeron la última vez.
    instaladas: Arc<Vec<Entrada>>,
    historial: Historial,
    /// El color que las barras toman del fondo de pantalla.
    color_del_fondo: Option<Color>,
    agarre: Option<Agarre>,
    ritmo: u32,
    ultimo_mouse: ((i32, i32), Instant),
    ultima_vuelta: Instant,
    ultimo_repaso: Instant,
    /// Se hizo clic en una app: hay que mirar luego qué pasó.
    repaso_pronto: bool,
    ultima_ventana: Instant,
    /// Lo que el ayudante está averiguando: las apps, la ventana activa y Seelen UI.
    mirando: [Encargado; 3],
    /// El mouse está en un borde, y ya se pidió poner todo al día antes de mostrar lo que va ahí.
    asomando: bool,
    /// Desde cuándo existen estas barras.
    creadas: Instant,
    ultima_musica: Option<Instant>,
    ultimos_datos: Instant,
    /// De cuándo es la medición del equipo que muestra la barra.
    medida_mostrada: Option<Instant>,
    /// Si en la revisión anterior no estaba el proceso del fondo, y cuántas veces se ha vuelto a abrir.
    sin_motor: (bool, u32),
}

impl App {
    pub fn nueva(instancia: HINSTANCE, aviso: WINEVENTPROC) -> Result<Self> {
        let (mut ajustes, fijas) = ajustes::cargar();
        idioma::elegir(ajustes.opcion(Op::Idioma));
        if ajustes.ciudad.is_empty() {
            ajustes.ciudad = clima::ciudad_probable().into();
        }
        let mut datos = Datos::nuevos();
        datos.hora12 = ajustes.si(Si::Hora12);
        datos.icono_reproductor = ajustes.si(Si::IconoReproductor);
        datos.bateria = bateria::leer();
        let estado = Estado { datos, ventana: Default::default(), internet: true, escritorios: Default::default(), peso: 0, tema: tema::armar(&ajustes, None) };
        let textos = Textos::nuevo()?;
        textos.poner(&ajustes.letra, ajustes.num(Num::Letra) / 100.0);
        let mesa = Mesa::nueva();
        let mut app = Self {
            historial: Historial::nuevo(&ajustes, &mesa.widgets),
            ajustes,
            apps: fijas.into_iter().map(apps::App::de_fija).collect(),
            vigia: Vigia::nuevo(aviso),
            mesa,
            instancia,
            estado,
            textos,
            audio: Audio::nuevo(control(), WM_VOLUMEN, WM_EQUIPO).ok(),
            red: Red::nueva(),
            barras: Vec::new(),
            docks: Vec::new(),
            papelera_llena: false,
            seelen: Default::default(),
            seelen_revisado: Instant::now(),
            recuerdo: None,
            panel: None,
            rapido: None,
            rapido_usado: Instant::now(),
            panel_usado: Instant::now(),
            panel_ajustes: None,
            escribir: None,
            buscador: None,
            aviso_volumen: None,
            volumen_visto: None,
            instaladas: Arc::default(),
            color_del_fondo: None,
            agarre: None,
            ritmo: 0,
            ultimo_mouse: ((0, 0), Instant::now()),
            ultima_vuelta: Instant::now(),
            ultimo_repaso: Instant::now(),
            repaso_pronto: false,
            ultima_ventana: Instant::now(),
            mirando: Default::default(),
            asomando: false,
            creadas: Instant::now(),
            ultima_musica: None,
            ultimos_datos: Instant::now(),
            medida_mostrada: None,
            sin_motor: (false, 0),
        };
        app.estado.datos.volumen = app.leer_volumen();
        app.tomar_seelen(ayudante::de_seelen()); // antes de mostrar nada, por si hay que cederle el lugar
        app.crear_superficies()?;
        app.buscar_color();
        if app.ajustes.fondo.usa_motor() {
            fondos::abrir_motor();
        }
        Ok(app)
    }

    pub fn cerrar(mut self) {
        crate::barra_windows::devolver();
        crate::tecla_windows::poner(false, false);
        self.cerrar_panel();
        self.cerrar_ajustes();
        self.dejar_de_escribir(true);
        self.quitar_superficies();
        self.mesa.quitar_todas();
        fondos::cerrar_motor();
    }

    // ---- Ventanas ----

    /// En qué lado va cada cosa, según los ajustes.
    fn lados(&self) -> (Lado, Lado) {
        let barra = if self.ajustes.es(Op::LadoBarra, "abajo") { Lado::Abajo } else { Lado::Arriba };
        let dock = match self.ajustes.opcion(Op::LadoDock) {
            "izquierda" => Lado::Izquierda,
            "derecha" => Lado::Derecha,
            _ => Lado::Abajo,
        };
        (barra, dock)
    }

    fn monitores_con_barras(&self) -> Vec<HMONITOR> {
        let mut m = monitores();
        if self.ajustes.es(Op::Pantallas, "principal") {
            m.truncate(1);
        }
        m
    }

    /// Una barra y un dock por monitor. Cada uno se puede apagar.
    pub fn crear_superficies(&mut self) -> Result<()> {
        self.cerrar_panel();
        // Los íconos que ya se leyeron sirven igual, aunque el dock cambie de lado o de pantalla.
        let iconos = self.docks.first_mut().map(Dock::soltar_iconos).unwrap_or_default();
        self.quitar_superficies();
        let (lado_barra, lado_dock) = self.lados();
        for m in self.monitores_con_barras() {
            if self.ajustes.si(Si::VerBarra) {
                self.barras.push(Barra::nueva(Superficie::crear(self.instancia, CLASE_BARRA, m, lado_barra)?));
            }
            if self.ajustes.si(Si::VerDock) {
                self.docks.push(Dock::nuevo(Superficie::crear(self.instancia, CLASE_DOCK, m, lado_dock)?, iconos.clone()));
            }
        }
        self.creadas = Instant::now();
        self.ubicar();
        self.acomodar_widgets();
        Ok(())
    }

    fn quitar_superficies(&mut self) {
        self.barras.drain(..).for_each(|b| b.s.destruir());
        self.docks.drain(..).for_each(|d| d.s.destruir());
    }

    /// Ajusta el tamaño a cada pantalla, y reserva o devuelve el espacio según si se esconden o no.
    pub fn ubicar(&mut self) {
        let (cede_barra, cede_dock) = self.cede();
        let a = &self.ajustes;
        for b in &mut self.barras {
            b.s.tamano = b.s.segun_pantalla(0.92, 1.15) * a.num(Num::TamanoBarra) / 100.0;
            if a.si(Si::EsconderBarra) || cede_barra {
                b.s.soltar_reserva();
            } else {
                b.s.reservar((barra::alto(a) * b.s.u()).round() as i32, WM_APPBAR);
            }
        }
        for d in &mut self.docks {
            d.s.tamano = d.s.segun_pantalla(0.8, 1.25) * a.num(Num::TamanoDock) / 100.0;
            if a.si(Si::EsconderDock) || cede_dock {
                d.s.soltar_reserva();
            } else {
                d.s.reservar(Dock::grosor(a, d.s.u()).round() as i32, WM_APPBAR);
            }
        }
        self.mirar_ventana(); // su ícono puede hacer falta ahora en otro tamaño
        self.preparar_iconos(&[]);
        self.pedir_los_que_falten();
        self.pintar();
    }

    /// Pone cada widget en su lugar, o los quita si están apagados.
    pub fn acomodar_widgets(&mut self) {
        let pantallas: Vec<Pantalla> = monitores().into_iter().filter_map(pantalla).collect();
        let colores = Colores { tema: &self.estado.tema, textos: &self.textos };
        self.mesa.fijos = self.ajustes.si(Si::WidgetsFijos);
        self.mesa.acomodar(self.instancia, CLASE_WIDGET, &pantallas, self.ajustes.si(Si::VerWidgets), &self.estado.datos, colores);
        self.vigilar_escritorio(); // puede que ya estuviera adelante
        temporizador(T_WIDGETS, 30);
    }

    pub fn escala_de(&self, v: HWND) -> Option<f32> {
        self.superficies().find(|s| s.ventana == v).map(|s| s.escala)
    }

    fn superficies(&self) -> impl Iterator<Item = &Superficie> {
        self.barras.iter().map(|b| &b.s).chain(self.docks.iter().map(|d| &d.s))
    }

    fn superficies_mut(&mut self) -> impl Iterator<Item = &mut Superficie> {
        self.barras.iter_mut().map(|b| &mut b.s).chain(self.docks.iter_mut().map(|d| &mut d.s))
    }

    // ---- El pulso del programa ----

    /// Mira dónde está el mouse, muestra o esconde lo que corresponda y avanza el movimiento.
    pub fn vuelta(&mut self) {
        let ahora = Instant::now();
        let segundos = (ahora - self.ultima_vuelta).as_secs_f32().min(0.035);
        self.ultima_vuelta = ahora;
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p) }.is_err() {
            return; // la sesión está bloqueada
        }
        if (p.x, p.y) != self.ultimo_mouse.0 {
            self.ultimo_mouse = ((p.x, p.y), ahora);
        }
        // Por si el aviso llegó justo cuando la app estaba ocupada.
        if self.mirando.iter().any(|m| *m != Encargado::Nada) {
            self.tomar_lo_averiguado();
        }
        let arrastrando = || unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0;
        let ocupado = menus::hay_uno_abierto() || self.agarre.is_some();
        // Con los ajustes abiertos todo queda a la vista, para ver los cambios al hacerlos.
        // Mientras se usan los ajustes, la barra y el dock se quedan a la vista para ir viendo los cambios.
        // Solo mientras se usan: con la ventana abierta pero detrás de otra, todo vuelve a esconderse como siempre.
        // Cuentan también las ventanas que salen de ella, como la de elegir un archivo, y los widgets que se editan.
        let a_prueba = self.panel_ajustes.as_ref().is_some_and(|p| {
            let (al_frente, mut de_quien) = (unsafe { GetForegroundWindow() }, 0u32);
            unsafe { GetWindowThreadProcessId(al_frente, Some(&mut de_quien)) };
            !unsafe { IsIconic(p.ventana) }.as_bool() && (al_frente == p.ventana || de_quien == std::process::id())
        });
        if self.rapido.as_ref().is_none_or(|x| x.en_uso(p)) {
            self.rapido_usado = ahora;
        } else if self.rapido_usado.elapsed() > PANEL_SOLO {
            self.cerrar_rapido();
        }
        if self.panel.as_ref().is_none_or(|x| x.en_uso(p)) {
            self.panel_usado = ahora;
        } else if self.panel_usado.elapsed() > PANEL_SOLO {
            self.cerrar_panel();
        }
        if self.buscador.as_ref().is_some_and(Buscador::abandonado) {
            self.cerrar_buscador();
        }
        if self.escribir.as_ref().is_some_and(Escribir::abandonada) {
            self.dejar_de_escribir(true);
        }

        let (cede_barra, cede_dock) = if a_prueba { (false, false) } else { self.cede() };
        let espera = |n| Duration::from_secs_f32(self.ajustes.num(n).max(0.0));
        let (espera_barra, espera_dock) = (espera(Num::EsperaBarra), espera(Num::EsperaDock));
        // Con todo escondido no importa: se mira antes de mostrar algo.
        let importa = cede_barra || cede_dock || self.superficies().any(|s| s.a_la_vista);
        if importa && self.seelen_revisado.elapsed() >= CADA_SEELEN {
            self.mirar_seelen();
        }
        for i in 0..self.barras.len() {
            let retener = ocupado || self.panel.is_some() || self.rapido.is_some();
            let s = &mut self.barras[i].s;
            match if cede_barra { s.ceder() } else { s.vigilar(p, arrastrando, retener, a_prueba || !self.ajustes.si(Si::EsconderBarra), espera_barra) } {
                Orden::Mostrar => self.mostrar_barra(i),
                Orden::Esconder => {
                    self.barras[i].s.esconder();
                    self.barras[i].descansar();
                    if !self.se_ve_una_barra() {
                        self.vigia.descansar();
                    }
                }
                Orden::Nada => {}
            }
        }
        for i in 0..self.docks.len() {
            let s = &mut self.docks[i].s;
            match if cede_dock { s.ceder() } else { s.vigilar(p, arrastrando, ocupado, a_prueba || !self.ajustes.si(Si::EsconderDock), espera_dock) } {
                // Sin sus íconos se vería a medio hacer: aparece apenas lleguen.
                Orden::Mostrar if self.docks[i].incompleto && self.creadas.elapsed() < ESPERA_ICONOS => {}
                Orden::Mostrar => self.mostrar_dock(i),
                Orden::Esconder => {
                    self.docks[i].s.esconder();
                    self.docks[i].descansar();
                }
                Orden::Nada => {}
            }
        }

        // Entre que el mouse toca el borde y aparece lo que va ahí, alcanza a averiguarse todo.
        let asomando = self.superficies().any(Superficie::por_aparecer);
        if asomando && !self.asomando {
            self.averiguar_todo();
        }
        self.asomando = asomando;

        let moviendo = self.superficies_mut().fold(false, |m, s| s.animar(segundos) | m);
        let crece = self.ajustes.num(Num::Aumento) > 0.0;
        let mut creciendo = false;
        for i in 0..self.docks.len() {
            let d = &mut self.docks[i];
            let crecio = d.s.a_la_vista && d.animar(segundos, crece);
            creciendo |= crecio;
            if crecio || (d.pendiente && d.s.a_la_vista) {
                self.pintar_dock_a_tiempo(i);
            }
        }
        self.pedir_los_que_falten();
        let con_dock = self.docks.iter().any(|d| d.s.a_la_vista);
        if con_dock && self.ultimo_repaso.elapsed() >= REPASO {
            self.repasar_dock();
        }
        if self.se_ve_una_barra() && self.ultimos_datos.elapsed() >= Duration::from_millis(950) {
            self.repasar_barra();
        }
        self.cambiar_ritmo(if moviendo || creciendo || asomando || self.docks.iter().any(|d| d.pendiente) {
            10
        } else if self.superficies().any(|s| s.se_ve() && !s.fija) || (con_dock && self.repaso_pronto) || self.docks.iter().any(|d| d.le_faltan) {
            50 // hay que notar luego si se fue el mouse, si se abrió la app o si ya se pueden leer los íconos
        } else if self.superficies().next().is_none() && self.panel.is_none() && self.rapido.is_none() {
            1000 // solo hay widgets, que llevan su propio ritmo
        } else if self.superficies().all(|s| s.a_la_vista) {
            250 // todo queda a la vista: basta con notar si algo pasa a pantalla completa
        } else if self.ultimo_mouse.1.elapsed() < Duration::from_secs(3) {
            90
        } else {
            200 // nadie está moviendo el mouse
        });
    }

    fn cambiar_ritmo(&mut self, ms: u32) {
        if self.ritmo != ms {
            self.ritmo = ms;
            temporizador(T_MOUSE, ms);
        }
    }

    fn se_ve_una_barra(&self) -> bool {
        self.barras.iter().any(|b| b.s.a_la_vista)
    }

    // Al leer algo de nuevo hay que avisarles a todos los que lo muestran, y no solo a la barra o al dock que lo
    // pidió: cuando llegue el aviso de Windows ya no se va a notar que cambió.

    fn mostrar_barra(&mut self, i: usize) {
        self.averiguar_todo();
        self.actualizar_volumen();
        self.actualizar_energia();
        self.mirar_internet();
        self.leer_peso();
        self.pedir_datos(self.necesita_la_barra());
        self.vigia.seguir_titulo();
        self.pintar_barra(i);
        self.barras[i].s.mostrar();
        self.esperar_la_hora();
    }

    fn mostrar_dock(&mut self, i: usize) {
        self.averiguar_todo();
        consultar_papelera();
        self.ultima_musica = None; // para saber de inmediato qué suena
        self.pedir_datos(Necesita { musica: true, ..Default::default() });
        self.pintar_dock(i);
        self.docks[i].s.mostrar();
    }

    fn repasar_dock(&mut self) {
        self.mirar_apps();
        self.actualizar_ventana();
        self.pedir_datos(Necesita { musica: true, ..Default::default() });
    }

    // ---- Lo que averigua el ayudante ----

    /// Pide todo de nuevo, menos lo que se haya pedido recién.
    fn averiguar_todo(&mut self) {
        let toca = |ultima: Instant| ultima.elapsed() > Duration::from_millis(400);
        if toca(self.ultima_ventana) {
            self.mirar_ventana();
        }
        if toca(self.seelen_revisado) {
            self.mirar_seelen();
        }
        if toca(self.ultimo_repaso) {
            self.mirar_apps();
        }
    }

    /// Anota un encargo. Devuelve si hay que hacerlo ahora, porque no hay otro igual en camino.
    fn encargar(&mut self, cual: usize) -> bool {
        let antes = self.mirando[cual];
        self.mirando[cual] = if antes == Encargado::Nada { Encargado::EnCamino } else { Encargado::OtraVez };
        antes == Encargado::Nada
    }

    /// Llegó lo que se había encargado. Devuelve si hay que mirar otra vez.
    fn cumplido(&mut self, cual: usize) -> bool {
        std::mem::take(&mut self.mirando[cual]) == Encargado::OtraVez
    }

    /// Qué apps están abiertas, y los íconos que falten.
    fn mirar_apps(&mut self) {
        (self.ultimo_repaso, self.repaso_pronto) = (Instant::now(), false);
        // Mientras se ordena el dock, la lista no cambia.
        if self.agarre.is_some() || !self.encargar(APPS) {
            return;
        }
        let c = contenido(&self.apps, &self.estado, &self.ajustes, self.papelera_llena);
        let mut lados: Vec<_> = self.docks.iter().map(Dock::lados).collect();
        lados.sort_unstable();
        lados.dedup();
        // Con varias pantallas sobran solo los que ya tienen todos los docks.
        let en_comun = |juntos: Vec<String>, otros: Vec<String>| juntos.into_iter().filter(|x| otros.contains(x)).collect();
        let listos = self.docks.iter().map(|d| d.listos(&c)).reduce(en_comun).unwrap_or_default();
        let de_windows = dock::de_windows(&c).into_iter().map(|(cual, id)| (cual.to_string(), id)).filter(|x| !listos.contains(&x.0)).collect();
        ayudante::mirar_apps(ayudante::Lista { apps: self.apps.clone(), lados, listos, de_windows });
    }

    fn mirar_ventana(&mut self) {
        self.ultima_ventana = Instant::now();
        if self.encargar(VENTANA) {
            let mut lados: Vec<i32> = self.barras.iter().map(Barra::lado_icono).collect();
            lados.sort_unstable();
            lados.dedup();
            ayudante::mirar_ventana(lados, self.estado.ventana.clone());
        }
    }

    fn mirar_seelen(&mut self) {
        self.seelen_revisado = Instant::now();
        if self.encargar(SEELEN) {
            ayudante::mirar_seelen();
        }
    }

    pub fn tomar_lo_averiguado(&mut self) {
        let r = ayudante::recoger();
        if let Some(s) = r.seelen {
            self.mirando[SEELEN] = Encargado::Nada;
            let (antes, peso) = (self.cede(), self.estado.peso);
            self.tomar_seelen(s);
            if self.cede() != antes {
                self.ubicar();
                self.pintar_ajustes();
            } else if self.muestra_peso() && memoria::legible(self.estado.peso) != memoria::legible(peso) {
                self.pintar_barras();
            }
        }
        if let Some(nueva) = r.ventana {
            let otra_vez = self.cumplido(VENTANA);
            if let Some(v) = nueva.filter(|v| *v != self.estado.ventana) {
                let otra = v.id != self.estado.ventana.id;
                self.estado.ventana = v;
                self.pintar_barras();
                if otra {
                    self.pintar_docks(); // marcan cuál está al frente
                }
            }
            if otra_vez {
                self.mirar_ventana();
            }
        }
        if let Some(r) = r.apps {
            self.tomar_apps(r);
        }
    }

    fn tomar_apps(&mut self, r: ayudante::Repaso) {
        let otra_vez = self.cumplido(APPS);
        // Si mientras tanto se fijó, se quitó o se movió alguna, lo averiguado ya no calza.
        let calza = r.antes == self.apps && self.agarre.is_none();
        let cambio = calza && r.apps != self.apps;
        if calza {
            self.apps = r.apps;
        }
        if cambio || !r.iconos.is_empty() {
            self.preparar_iconos(&r.iconos);
            self.pintar_docks();
            if !r.iconos.is_empty() {
                self.pintar_ajustes(); // en su página se ven los íconos del dock
            }
        }
        if otra_vez || !calza {
            self.mirar_apps();
        } else {
            self.pedir_los_que_falten(); // pudieron cambiar de tamaño mientras se leían
        }
    }

    /// Si a un dock le falta algún ícono, lo encarga, salvo que ya esté en camino.
    fn pedir_los_que_falten(&mut self) {
        if self.docks.iter().any(Dock::quiere_leer) && self.mirando[APPS] == Encargado::Nada {
            self.mirar_apps();
        }
    }

    /// Les da a los docks los íconos que hayan llegado.
    fn preparar_iconos(&mut self, llegados: &[Icono]) {
        let c = contenido(&self.apps, &self.estado, &self.ajustes, self.papelera_llena);
        self.docks.iter_mut().for_each(|d| d.preparar_iconos(&c, llegados));
    }

    /// Si Seelen UI está abierto, lo de aquí se ubica al lado de lo suyo, sin taparlo.
    fn tomar_seelen(&mut self, s: ayudante::DeSeelen) {
        self.seelen = s.muestra;
        self.recuerdo = s.usa.or(self.recuerdo);
        if let Some(g) = s.propio.filter(|_| self.ajustes.fondo.usa_motor()) {
            self.estado.peso = g.privada; // el motor del fondo es otro proceso: su memoria sale de esa misma lista
        }
    }

    fn muestra_peso(&self) -> bool {
        self.ajustes.modulos.iter().flatten().any(|m| *m == Modulo::Peso)
    }

    /// La memoria que ocupa la app, si la barra la muestra. Con el motor del fondo se sabe al mirar Seelen UI.
    fn leer_peso(&mut self) {
        if !self.muestra_peso() {
            return;
        }
        if !self.ajustes.fondo.usa_motor() {
            self.estado.peso = memoria::propia();
        } else if self.seelen_revisado.elapsed() > Duration::from_secs(1) {
            self.mirar_seelen();
        }
    }

    /// Pone al día los módulos de la barra que cambian solos.
    fn repasar_barra(&mut self) {
        self.ultimos_datos = Instant::now();
        let que = self.necesita_la_barra();
        if que != Necesita::default() {
            let antes = (self.estado.datos.musica.clone(), self.estado.datos.clima.clone());
            self.pedir_datos(que);
            // La última medición pudo pedirla un widget: importa si la barra ya la mostró, y no quién la hizo.
            let medida = self.estado.datos.medido();
            let nueva = que.equipo && medida != self.medida_mostrada;
            self.medida_mostrada = medida;
            if nueva || antes != (self.estado.datos.musica.clone(), self.estado.datos.clima.clone()) {
                self.pintar_barras();
            }
        }
    }

    /// Lo que hay que medir para los módulos que están puestos.
    fn necesita_la_barra(&self) -> Necesita {
        if !self.ajustes.si(Si::VerBarra) {
            return Necesita::default();
        }
        self.ajustes.modulos.iter().flatten().fold(Necesita::default(), |n, m| {
            n.con(match m {
                Modulo::Cpu | Modulo::Ram | Modulo::Disco | Modulo::Velocidad => Necesita { equipo: true, ..Default::default() },
                Modulo::Musica => Necesita { musica: true, ..Default::default() },
                Modulo::Clima => Necesita { clima: true, ..Default::default() },
                Modulo::Reloj => Necesita { segundos: self.ajustes.si(Si::Segundos), ..Default::default() },
                Modulo::Texto(t) => Necesita::para(t),
                _ => Necesita::default(),
            })
        })
    }

    /// Mide lo que haga falta, y pregunta por la música y el clima si ya toca.
    fn pedir_datos(&mut self, que: Necesita) {
        if que.musica && self.ultima_musica.is_none_or(|m| m.elapsed() >= REPASO_MUSICA) {
            self.ultima_musica = Some(Instant::now());
            musica::consultar(control(), WM_MUSICA, None);
        }
        if que.clima {
            clima::consultar(&self.ajustes.ciudad, || enviar(WM_DATOS, 0));
        }
        version::consultar(self.ajustes.si(Si::AvisarVersion), || enviar(WM_DATOS, 0));
        self.estado.datos.medir(que, &self.ajustes.ciudad);
    }

    /// Si la barra y el dock le dejan el lugar a los de Seelen UI, que está abierto.
    fn cede(&self) -> (bool, bool) {
        let si = |suyo: Muestra| self.ajustes.si(Si::CederASeelen) && suyo != Muestra::Nada;
        (si(self.seelen[0]), si(self.seelen[1]))
    }

    /// ¿Hay que dejarle espacio a lo de Seelen UI en ese borde? Lo que él esconde solo molesta si las
    /// dos cosas aparecen al llevar el mouse al mismo borde.
    fn estorba(&self, suyo: Muestra) -> bool {
        suyo == Muestra::Siempre || (suyo == Muestra::Escondida && !self.ajustes.si(Si::CederASeelen))
    }

    // ---- Dibujo ----

    fn pintar(&mut self) {
        self.pintar_barras();
        self.pintar_docks();
    }

    fn pintar_barras(&mut self) {
        for i in 0..self.barras.len() {
            if self.barras[i].s.a_la_vista {
                self.pintar_barra(i);
            }
        }
        self.pintar_rapido();
    }

    fn pintar_docks(&mut self) {
        for i in 0..self.docks.len() {
            if self.docks[i].s.a_la_vista {
                self.pintar_dock(i);
            }
        }
    }

    /// A qué distancia del borde de la pantalla va una barra, contando lo que otros ya tengan ahí.
    fn lejos_de_la_barra(&self, s: &Superficie) -> f32 {
        let de_seelen = if self.estorba(self.seelen[0]) && s.lado == Lado::Arriba { BARRA_DE_SEELEN * s.escala } else { 0.0 };
        s.reservado().map_or((s.ocupado() as f32).max(de_seelen), |r| r as f32)
    }

    /// Lo mismo para un dock. `a_prueba`: como queda cuando se ve todo, aunque la barra no haya aparecido.
    fn lejos_del_dock(&self, s: &Superficie, a_prueba: bool) -> f32 {
        let margen = self.ajustes.num(Num::Margen) * s.u();
        let de_seelen = if self.estorba(self.seelen[1]) && s.lado == Lado::Abajo { Dock::grosor(&self.ajustes, s.escala) } else { 0.0 };
        // Si la barra también aparece por este borde, el dock va encima de ella.
        let barra =
            self.barras.iter().map(|b| &b.s).find(|b| b.monitor == s.monitor && b.lado == s.lado && (a_prueba || b.a_la_vista) && b.reservado().is_none());
        let de_la_barra = barra.map_or(0.0, |b| barra::alto(&self.ajustes) * b.u());
        margen + s.reservado().map_or((s.ocupado() as f32).max(de_seelen) + de_la_barra, |r| r as f32)
    }

    /// Lo que la barra y el dock de una pantalla dejan libre cuando están a la vista.
    fn entre_las_barras(&self, pantalla: RECT, trabajo: RECT) -> RECT {
        let a = &self.ajustes;
        let barras = self.barras.iter().map(|b| (&b.s, self.lejos_de_la_barra(&b.s) + barra::alto(a) * b.s.u()));
        let docks = self.docks.iter().map(|d| (&d.s, self.lejos_del_dock(&d.s, true) + (a.num(Num::Icono) + 2.0 * a.num(Num::Relleno)) * d.s.u()));
        let ocupan = barras.chain(docks).filter(|(s, _)| s.monitor == pantalla).map(|(s, grosor)| (s.lado, grosor.ceil() as i32));
        ocupan.fold(trabajo, |r, (lado, g)| match lado {
            Lado::Arriba => RECT { top: r.top.max(pantalla.top + g), ..r },
            Lado::Abajo => RECT { bottom: r.bottom.min(pantalla.bottom - g), ..r },
            Lado::Izquierda => RECT { left: r.left.max(pantalla.left + g), ..r },
            Lado::Derecha => RECT { right: r.right.min(pantalla.right - g), ..r },
        })
    }

    fn pintar_barra(&mut self, i: usize) {
        let lejos = self.lejos_de_la_barra(&self.barras[i].s);
        self.barras[i].pintar(&self.estado, &self.ajustes, &self.textos, lejos);
    }

    /// Lo dibuja si no lo acaba de hacer. Si no, queda para la vuelta siguiente, que es en un instante.
    fn pintar_dock_a_tiempo(&mut self, i: usize) {
        if self.docks[i].pintado.elapsed() >= CUADRO {
            self.pintar_dock(i);
        } else {
            self.docks[i].pendiente = true;
            self.cambiar_ritmo(10);
        }
    }

    fn pintar_dock(&mut self, i: usize) {
        let lejos = self.lejos_del_dock(&self.docks[i].s, false);
        let c = contenido(&self.apps, &self.estado, &self.ajustes, self.papelera_llena);
        self.docks[i].pintar(&c, &self.textos, lejos);
        self.pedir_los_que_falten();
    }

    // ---- Datos ----

    fn leer_volumen(&self) -> Option<audio::Volumen> {
        #[cfg(feature = "demo")]
        if let Ok(v) = std::env::var("DEMO_VOLUMEN") {
            let v = std::fs::read_to_string(&v).map_or(v, |t| t.trim().to_string());
            let silencio = v.ends_with('x');
            return v.trim_end_matches('x').parse().ok().map(|nivel| audio::Volumen { nivel, silencio });
        }
        self.audio.as_ref()?.leer()
    }

    pub fn actualizar_volumen(&mut self) {
        let nuevo = self.leer_volumen();
        if nuevo != self.estado.datos.volumen {
            // Al partir no hay un valor anterior: eso no es un cambio que alguien hizo.
            let cambio = self.estado.datos.volumen.is_some();
            self.estado.datos.volumen = nuevo;
            self.pintar_barras();
            self.vuelta_widgets();
            if cambio {
                self.avisar_volumen();
            }
        }
    }

    /// Muestra el aviso propio de volumen por un rato, en la pantalla donde está el mouse.
    fn avisar_volumen(&mut self) {
        let Some(v) = self.estado.datos.volumen else { return };
        // Con el panel rápido abierto ya se ve ahí.
        if !self.ajustes.si(Si::VolumenPropio) || self.rapido.is_some() {
            return;
        }
        let tema = self.estado.tema;
        if self.aviso_volumen.is_none() {
            let m = mouse().map_or_else(|| monitores().first().copied(), |p| Some(unsafe { MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST) }));
            let Some((zona, u)) = m.and_then(pantalla) else { return };
            let libre = self.entre_las_barras(zona, zona);
            let u = u * self.ajustes.num(Num::TamanoVolumen) / 100.0;
            let lugar = (self.ajustes.opcion(Op::AlturaVolumen), self.ajustes.opcion(Op::LadoVolumen));
            self.aviso_volumen = AvisoVolumen::abrir(self.instancia, CLASE_VOLUMEN, libre, u, lugar, &tema).ok();
        }
        if let Some(a) = &mut self.aviso_volumen {
            a.pintar(v, &tema, &self.textos);
            // Cada cambio le da otro rato a la vista.
            temporizador(T_VOLUMEN, (self.ajustes.num(Num::RatoVolumen) * 1000.0) as u32);
        }
    }

    /// La app atiende las teclas de volumen, para que no salga el aviso de Windows. Sube y baja de a dos, como él.
    pub fn tecla_de_volumen(&mut self, cual: usize) {
        let Some(audio) = &self.audio else { return };
        match cual {
            0 => audio.alternar_silencio(),
            1 => audio.mover(-2.0),
            _ => audio.mover(2.0),
        }
        self.actualizar_volumen();
        // Aunque ya estuviera al tope: la tecla se apretó, y algo tiene que responder.
        self.avisar_volumen();
    }

    /// Si se cambió cómo se ve el aviso, lo muestra para ver cómo queda.
    pub fn probar_aviso_volumen(&mut self) {
        let a = &self.ajustes;
        let nueva = (a.si(Si::VolumenPropio), a.opcion(Op::AlturaVolumen), a.opcion(Op::LadoVolumen), a.num(Num::TamanoVolumen));
        if self.volumen_visto.replace(nueva).is_some_and(|antes| antes != nueva) {
            self.cerrar_aviso_volumen();
            self.avisar_volumen();
        }
    }

    pub fn cerrar_aviso_volumen(&mut self) {
        if let Some(a) = self.aviso_volumen.take() {
            a.cerrar();
        }
    }

    pub fn copiar_aviso_volumen(&mut self) -> bool {
        self.aviso_volumen.as_ref().map(AvisoVolumen::copiar).is_some()
    }

    pub fn cambiar_parlante(&mut self) {
        if let Some(audio) = &mut self.audio {
            audio.conectar();
        }
        self.actualizar_volumen();
        self.pintar_rapido();
    }

    pub fn actualizar_energia(&mut self) {
        let nueva = bateria::leer();
        if nueva != self.estado.datos.bateria {
            self.estado.datos.bateria = nueva;
            self.pintar_barras();
            self.vuelta_widgets();
        }
    }

    /// Avisa cuando cambie el minuto o, si en una barra se ven los segundos, cuando cambie el segundo.
    fn esperar_la_hora(&self) {
        let segundos = self.se_ve_una_barra() && self.necesita_la_barra().segundos;
        temporizador(T_RELOJ, reloj::hasta_el_cambio(segundos));
    }

    pub fn actualizar_hora(&mut self) {
        self.esperar_la_hora();
        self.estado.datos.t = reloj::ahora();
        self.mirar_internet();
        self.pintar_barras();
        self.vuelta_widgets();
        self.pintar_ajustes(); // las vistas previas también dan la hora
        vistas::reintentar();
    }

    /// Si internet vuelve después de un rato, los logos que faltan se piden de inmediato.
    fn mirar_internet(&mut self) {
        let hay = self.red.hay_internet();
        if hay && !self.estado.internet {
            vistas::volvio_internet();
        }
        self.estado.internet = hay;
        crate::barra_windows::repasar();
        // De paso, en qué escritorio virtual se está, si la barra lo muestra.
        if self.ajustes.modulos.iter().flatten().any(|m| *m == Modulo::Escritorios) {
            self.estado.escritorios = escritorios::leer();
        }
    }

    pub fn actualizar_memoria(&mut self) {
        let falta = self.cuidar_el_fondo();
        temporizador(T_MEMORIA, if falta { 1500 } else { 10_000 });
        self.textos.olvidar_los_viejos();
        self.panel_ajustes.iter_mut().for_each(PanelAjustes::olvidar_los_viejos);
        if !self.se_ve_una_barra() {
            return;
        }
        self.leer_peso();
        self.mirar_internet();
        self.actualizar_ventana(); // repaso, por si se perdió algún aviso
        self.pintar_barras();
    }

    /// Si el proceso del fondo se cayó, lo abre de nuevo. Pocas veces: si se sigue cayendo, no es casualidad.
    /// Devuelve si hay que volver a mirar luego.
    fn cuidar_el_fondo(&mut self) -> bool {
        let falta = self.ajustes.fondo.usa_motor() && !fondos::motor_abierto();
        let (faltaba, veces) = self.sin_motor;
        let abrir = falta && faltaba && veces < 5;
        if abrir {
            fondos::abrir_motor();
        }
        self.sin_motor = (falta && !abrir, veces + abrir as u32);
        falta && veces < 5
    }

    /// Vuelve a armar los colores, y si cambiaron dibuja todo de nuevo.
    pub fn actualizar_tema(&mut self) {
        let nuevo = tema::armar(&self.ajustes, self.color_del_fondo);
        if nuevo != self.estado.tema {
            self.estado.tema = nuevo;
            self.pintar();
            self.pintar_widgets();
            self.pintar_panel();
            self.pintar_ajustes();
        }
    }

    /// Averigua qué color le va al fondo puesto. Va en otro hilo porque hay que abrir la imagen.
    pub fn buscar_color(&self) {
        if !self.ajustes.es(Op::Acento, "fondo") {
            return;
        }
        static ULTIMA: AtomicUsize = AtomicUsize::new(0);
        let a = self.ajustes.clone();
        let esta = ULTIMA.fetch_add(1, Ordering::Relaxed) + 1;
        std::thread::spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            let c = fondos::color_de(&a).map_or(0, |c| 1 << 24 | (c.r as usize) << 16 | (c.g as usize) << 8 | c.b as usize);
            unsafe { CoUninitialize() };
            // Si mientras tanto se puso otro fondo, este color ya no sirve.
            if ULTIMA.load(Ordering::Relaxed) == esta {
                enviar(WM_COLOR, c);
            }
        });
    }

    pub fn recibir_color(&mut self, c: usize) {
        self.color_del_fondo = (c != 0).then(|| Color::nuevo((c >> 16) as u8, (c >> 8) as u8, c as u8, 255));
        self.actualizar_tema();
    }

    /// Cambió la canción o su portada. El aviso llega solo cuando cambió algo, así que se dibuja siempre:
    /// los datos pudieron ponerse al día un instante antes, y no se notaría la diferencia.
    pub fn actualizar_musica(&mut self) {
        self.estado.datos.musica = musica::actual().filter(|m| !m.titulo.is_empty());
        self.pintar();
        self.vuelta_widgets();
        self.pintar_ajustes();
    }

    /// Llegó el clima.
    pub fn llegaron_datos(&mut self) {
        self.estado.datos.tomar_clima(&self.ajustes.ciudad);
        self.pintar_barras();
        self.vuelta_widgets();
        self.pintar_ajustes();
    }

    /// Se terminaron de abrir imágenes que alguien esperaba.
    pub fn llegaron_vistas(&mut self) {
        self.docks.iter_mut().for_each(Dock::llegaron_vistas);
        self.pintar_docks();
        self.mesa.pintar_los_de_imagenes(&self.estado.datos, Colores { tema: &self.estado.tema, textos: &self.textos });
        if let Some(p) = &mut self.panel_ajustes {
            p.renovar_vistas();
        }
        self.pintar_ajustes();
    }

    pub fn actualizar_papelera(&mut self, llena: bool) {
        if self.papelera_llena != llena {
            self.papelera_llena = llena;
            self.pintar_docks();
        }
    }

    /// Con Win+D el escritorio pasa adelante, y los widgets tienen que seguirlo. Windows avisa cuando cambia la ventana
    /// activa, pero no cuándo termina de pasar, ni si el escritorio ya era la activa: mientras lo sea, se mira seguido.
    pub fn vigilar_escritorio(&mut self) {
        if self.mesa.revisar_escritorio() {
            temporizador(T_ESCRITORIO, 400);
        }
    }

    /// Cambió la ventana activa (`otra`) o solo su título.
    pub fn cambio_ventana(&mut self, otra: bool) {
        if otra {
            self.mesa.cambio_ventana();
            self.vigilar_escritorio();
            temporizador(T_WIDGETS, 120); // los que quedaron a la vista se ponen al día
            if self.se_ve_una_barra() {
                self.vigia.seguir_titulo();
            }
            // Si se abrió algo, su ícono queda listo aunque el dock esté escondido.
            if !self.docks.is_empty() {
                self.mirar_apps();
            }
        }
    }

    pub fn actualizar_ventana(&mut self) {
        // Con todo escondido no hace falta: se lee al volver a mostrarse.
        if self.superficies().any(|s| s.a_la_vista) {
            self.mirar_ventana();
        }
    }

    pub fn guardar_apps(&self) {
        let fijas: Vec<_> = self.apps.iter().filter(|a| a.fijada).map(|a| a.fija.clone()).collect();
        ajustes::guardar_fijas(&fijas);
    }

    /// Vuelve a copiar las apps fijadas y las medidas del dock que tengas en Seelen UI.
    pub fn traer_de_seelen(&mut self) {
        if let Some((suyos, fijas)) = ajustes::de_seelen() {
            self.apps = fijas.into_iter().map(apps::App::de_fija).collect();
            self.guardar_apps();
            self.mirar_apps();
            for n in [Num::Icono, Num::Relleno, Num::Separacion, Num::Margen] {
                self.ajustes.poner_num(n, suyos.num(n));
            }
            ajustes::guardar_ajustes(&self.ajustes);
            self.ubicar();
            self.pintar_ajustes();
        }
    }

    // ---- Mouse ----

    pub fn pasar_por(&mut self, v: HWND, dentro: bool) {
        let p = mouse().filter(|_| dentro);
        if let Some(i) = self.barras.iter().position(|b| b.s.ventana == v && b.s.a_la_vista) {
            let zona = p.and_then(|p| self.barras[i].zona_en(p));
            if self.barras[i].pasar_por(zona) {
                self.pintar_barra(i);
            }
        } else if let Some(i) = self.docks.iter().position(|d| d.s.ventana == v && d.s.a_la_vista) {
            let movida = p.is_some_and(|p| self.arrastrar(i, p));
            // Al arrastrar, lo iluminado es lo que se lleva, no lo que hay debajo.
            let llevada = self.agarre.as_ref().filter(|a| a.arrastrando).and_then(|a| a.pieza);
            let pieza = llevada.or_else(|| p.and_then(|p| self.docks[i].pieza_en(p)));
            let crece = self.ajustes.num(Num::Aumento) > 0.0 && llevada.is_none();
            if self.docks[i].pasar_por(pieza, p, crece) || movida {
                self.pintar_dock_a_tiempo(i);
            }
            if self.docks[i].va_a_cambiar(crece) {
                self.cambiar_ritmo(10); // los íconos empiezan a crecer o a achicarse
            }
        }
    }

    pub fn apretar(&mut self, v: HWND) {
        let Some(desde) = mouse() else { return };
        let (zona, pieza) = (self.zona_bajo_el_mouse(v), self.pieza_bajo_el_mouse(v));
        self.agarre = Some(Agarre { zona, pieza, desde, arrastrando: false });
    }

    /// Un clic cuenta solo si se soltó en lo mismo que se apretó.
    pub fn soltar(&mut self, v: HWND) {
        let Some(a) = self.agarre.take() else { return };
        if a.arrastrando {
            self.guardar_apps();
            self.pasar_por(v, true);
        } else if a.zona == self.zona_bajo_el_mouse(v) && a.pieza == self.pieza_bajo_el_mouse(v) {
            self.clic(a.zona.map(|z| z.accion), a.pieza, v);
        }
    }

    pub fn olvidar_agarre(&mut self) {
        if self.agarre.take().is_some_and(|a| a.arrastrando) {
            self.guardar_apps(); // lo que se alcanzó a mover queda así
        }
    }

    /// Mueve la app que se lleva con el mouse al lugar donde está el puntero. Devuelve si cambió.
    fn arrastrar(&mut self, i: usize, p: POINT) -> bool {
        let Some(a) = &mut self.agarre else { return false };
        let Some(Pieza::App(de)) = a.pieza else { return false };
        let lejos = (p.x - a.desde.x).abs().max((p.y - a.desde.y).abs());
        a.arrastrando |= lejos as f32 > 8.0 * self.docks[i].s.escala;
        if !a.arrastrando {
            return false;
        }
        match self.docks[i].app_en(p) {
            Some(a_donde) if a_donde != de && de < self.apps.len() && a_donde < self.apps.len() => {
                let app = self.apps.remove(de);
                self.apps.insert(a_donde, app);
                a.pieza = Some(Pieza::App(a_donde));
                true
            }
            _ => false,
        }
    }

    fn zona_bajo_el_mouse(&self, v: HWND) -> Option<Zona> {
        self.barras.iter().find(|b| b.s.ventana == v)?.zona_en(mouse()?)
    }

    pub fn pieza_bajo_el_mouse(&self, v: HWND) -> Option<Pieza> {
        self.docks.iter().find(|d| d.s.ventana == v)?.pieza_en(mouse()?)
    }

    pub fn lugar_del_menu(&self, v: HWND) -> Option<menus::Lugar> {
        let p = mouse()?;
        if let Some(b) = self.barras.iter().find(|b| b.s.ventana == v) {
            let ((_, y), _) = b.salida_de(Toca::Peso);
            return Some(menus::Lugar { x: p.x, y, desde: b.s.lado });
        }
        if self.mesa.id_de(v).is_some() {
            return Some(menus::Lugar { x: p.x, y: p.y, desde: Lado::Izquierda });
        }
        Some(self.docks.iter().find(|d| d.s.ventana == v)?.lugar_del_menu(p))
    }

    fn clic(&mut self, zona: Option<Toca>, pieza: Option<Pieza>, v: HWND) {
        match zona {
            Some(Toca::Peso) if self.panel.is_some() => self.cerrar_panel(),
            Some(Toca::Peso) => self.abrir_panel(Some(v)),
            Some(Toca::Volumen | Toca::Red | Toca::Bateria | Toca::Reloj) if self.rapido.is_some() => self.cerrar_rapido(),
            Some(cual @ (Toca::Volumen | Toca::Red | Toca::Bateria | Toca::Reloj)) if self.ajustes.si(Si::PanelPropio) => self.abrir_rapido(v, cual),
            Some(Toca::Volumen) => self.alternar_silencio(),
            Some(Toca::Musica) => musica::consultar(control(), WM_MUSICA, Some(Pista::Pausa)),
            Some(Toca::Inicio) => self.inicio(),
            Some(Toca::Escritorios) => self.cambiar_de_escritorio(1, true),
            Some(Toca::Buscar) => enviar(WM_BUSCADOR, 0),
            // Los paneles de Windows ya resuelven esto y no gastan memoria nuestra.
            Some(Toca::Red | Toca::Bateria) => teclas(&[VK_LWIN, VK_A]),
            Some(Toca::Reloj | Toca::Avisos) => teclas(&[VK_LWIN, VK_N]),
            Some(Toca::Equipo) => apps::abrir(&vistas::completa("taskmgr.exe"), ""),
            Some(Toca::Clima) => enviar(WM_ABRIR_AJUSTES, Pestana::Widgets as usize + 1),
            None => {}
        }
        match pieza {
            Some(Pieza::Inicio) => self.inicio(),
            Some(Pieza::Escritorio) => teclas(&[VK_LWIN, VK_D]),
            Some(Pieza::Papelera) => apps::abrir("shell:RecycleBinFolder", ""),
            Some(Pieza::Musica(orden)) => musica::consultar(control(), WM_MUSICA, Some(orden)),
            Some(Pieza::Tarjeta) => {
                // Trae al frente el reproductor, o lo abre si solo está sonando de fondo.
                let Some(id) = self.estado.datos.musica.as_ref().map(|m| m.app.clone()).filter(|a| !a.is_empty()) else { return };
                match self.apps.iter().find(|a| a.fija.id.eq_ignore_ascii_case(&id)).and_then(|a| a.ventanas.first()) {
                    Some(v) => apps::traer(*v),
                    None if id.contains('!') => apps::abrir(&format!("shell:AppsFolder\\{id}"), ""),
                    None => {}
                }
            }
            Some(Pieza::App(i)) => {
                let Some(a) = self.apps.get(i) else { return };
                match apps::al_hacer_clic(&a.ventanas, ventana_activa::al_frente()) {
                    Clic::Abrir => apps::abrir(&a.fija.abrir, &a.fija.argumentos),
                    Clic::Traer(v) => apps::traer(v),
                    Clic::Minimizar(v) => apps::minimizar(v),
                }
                self.repasar_pronto();
            }
            None => {}
        }
    }

    /// Sube o baja el volumen en puntos.
    fn mover_volumen(&mut self, puntos: f32) {
        if let Some(audio) = &self.audio {
            audio.mover(puntos);
        }
        self.actualizar_volumen();
    }

    fn alternar_silencio(&mut self) {
        if let Some(audio) = &self.audio {
            audio.alternar_silencio();
        }
        self.actualizar_volumen();
    }

    /// Con el botón del medio se abre otra ventana, igual que en Seelen UI.
    pub fn clic_del_medio(&mut self, v: HWND) {
        if let Some(Pieza::App(i)) = self.pieza_bajo_el_mouse(v)
            && let Some(a) = self.apps.get(i)
        {
            apps::abrir(&a.fija.abrir, &a.fija.argumentos);
            self.repasar_pronto();
        }
    }

    pub fn rueda(&mut self, v: HWND, vueltas: f32) {
        match self.zona_bajo_el_mouse(v).map(|z| z.accion) {
            Some(Toca::Volumen) => {
                self.mover_volumen(vueltas * 2.0);
            }
            Some(Toca::Musica) => musica::consultar(control(), WM_MUSICA, Some(if vueltas < 0.0 { Pista::Siguiente } else { Pista::Anterior })),
            Some(Toca::Escritorios) => self.cambiar_de_escritorio(if vueltas < 0.0 { 1 } else { -1 }, false),
            _ => {}
        }
    }

    // ---- Buscador de apps ----

    /// Esconde la barra de tareas de Windows o la deja como estaba, según el ajuste.
    pub fn barra_de_windows(&self) {
        crate::barra_windows::poner(self.ajustes.si(Si::EsconderBarraDeWindows));
        // La tecla Windows solo se mira si abre el menú propio, y las de volumen si se usa el aviso propio.
        // Sin un parlante que manejar, se le dejan a Windows.
        let a = &self.ajustes;
        crate::tecla_windows::poner(a.si(Si::InicioPropio) && a.si(Si::TeclaWindows), a.si(Si::VolumenPropio) && self.audio.is_some());
    }

    /// El botón de inicio: el menú propio, o el de Windows si así se eligió.
    fn inicio(&self) {
        if self.ajustes.si(Si::InicioPropio) { enviar(WM_BUSCADOR, 1) } else { teclas(&[VK_LWIN]) }
    }

    /// Deja el atajo del teclado como dicen los ajustes. Si otro programa ya lo usa, queda sin atajo.
    pub fn poner_atajo(&self) {
        const ATAJO: i32 = 1;
        unsafe {
            let _ = UnregisterHotKey(Some(control()), ATAJO);
            let teclas = match self.ajustes.opcion(Op::AtajoBuscador) {
                "alt" => MOD_ALT,
                "ctrl_alt" => MOD_CONTROL | MOD_ALT,
                _ => return,
            };
            let _ = RegisterHotKey(Some(control()), ATAJO, teclas | MOD_NOREPEAT, VK_SPACE.0 as u32);
        }
    }

    /// `inicio`: como menú Inicio, con todas las apps y los botones de ajustes y de apagar.
    pub fn alternar_buscador(&mut self, inicio: bool) {
        if self.buscador.is_some() {
            return self.cerrar_buscador();
        }
        // Se pone en la pantalla donde está el mouse, que es donde se está mirando.
        let m = mouse().map_or_else(|| monitores().first().copied(), |p| Some(unsafe { MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST) }));
        let Some((zona, u)) = m.and_then(pantalla) else { return };
        // El menú Inicio queda sobre el dock, no encima de él.
        let zona = if inicio { self.entre_las_barras(zona, zona) } else { zona };
        if inicio {
            buscador::preparar_inicio(&self.instaladas, &zona, u);
        }
        let tema = self.estado.tema;
        if let Ok(mut b) = Buscador::abrir(self.instancia, CLASE_BUSCADOR, zona, u, self.instaladas.clone(), &tema, &self.ajustes.letra, inicio) {
            b.pintar(&tema, &self.textos);
            self.buscador = Some(b);
        }
        // Cada vez que se abre se lee la lista de nuevo, por si se instaló algo.
        static LEYENDO: AtomicBool = AtomicBool::new(false);
        if !LEYENDO.swap(true, Ordering::Relaxed) {
            std::thread::spawn(|| {
                let lista = buscador::instaladas();
                if let Ok(mut l) = LEIDAS.lock() {
                    *l = Some(lista);
                }
                LEYENDO.store(false, Ordering::Relaxed);
                enviar(WM_INSTALADAS, 0);
            });
        }
    }

    pub fn llegaron_las_instaladas(&mut self) {
        let Some(lista) = LEIDAS.lock().ok().and_then(|mut l| l.take()) else { return };
        if *self.instaladas != lista {
            self.instaladas = Arc::new(lista);
        }
        if let Some(b) = &mut self.buscador {
            b.poner_lista(self.instaladas.clone());
            b.pintar(&self.estado.tema, &self.textos);
        }
    }

    pub fn en_buscador(&mut self, que: Busca) {
        let Some(b) = &mut self.buscador else { return };
        let abrir = match que {
            Busca::Escribir => {
                b.filtrar();
                None
            }
            Busca::Mover(pasos) => {
                b.mover(pasos);
                None
            }
            Busca::Pasar(x, y) => {
                if !b.pasar_por(x, y) {
                    return;
                }
                None
            }
            Busca::Rueda(vueltas) => {
                if !b.rodar(vueltas) {
                    return;
                }
                None
            }
            Busca::Clic(x, y) => match b.clic(x, y) {
                Hizo::Nada => return,
                Hizo::Pintar => None,
                Hizo::Abrir(cual) => Some(Some(cual)),
                Hizo::Pie(boton) => {
                    self.cerrar_buscador();
                    return self.boton_de_inicio(boton);
                }
            },
            Busca::Abrir => Some(b.elegida().map(|e| e.abrir.clone())),
        };
        match abrir {
            None => b.pintar(&self.estado.tema, &self.textos),
            Some(None) => {}
            Some(Some(cual)) => {
                self.cerrar_buscador();
                apps::abrir(&cual, "");
            }
        }
    }

    /// Los botones de abajo del menú Inicio.
    fn boton_de_inicio(&mut self, boton: Pie) {
        match boton {
            Pie::Ajustes => return self.abrir_ajustes(None, None),
            Pie::Windows => return apps::abrir("ms-settings:", ""),
            _ => {}
        }
        // En las pruebas no se apaga ni se bloquea nada.
        if cfg!(feature = "demo") {
            return;
        }
        let apagar = |como: &str| {
            use std::os::windows::process::CommandExt;
            const SIN_VENTANA: u32 = 0x0800_0000;
            let _ = std::process::Command::new(vistas::completa("shutdown.exe")).args([como, "/t", "0"]).creation_flags(SIN_VENTANA).spawn();
        };
        match boton {
            Pie::Bloquear => {
                let _ = unsafe { LockWorkStation() };
            }
            Pie::Suspender => {
                let _ = unsafe { SetSuspendState(false, false, false) };
            }
            Pie::Reiniciar => apagar("/r"),
            Pie::Apagar => apagar("/s"),
            Pie::Ajustes | Pie::Windows => {}
        }
    }

    pub fn copiar_buscador(&mut self) -> bool {
        self.buscador.as_ref().map(Buscador::copiar).is_some()
    }

    pub fn cerrar_buscador(&mut self) {
        if let Some(b) = self.buscador.take() {
            b.cerrar();
        }
    }

    /// Pasa al escritorio virtual de al lado. Con un clic, del último se vuelve al primero.
    fn cambiar_de_escritorio(&mut self, hacia: isize, da_la_vuelta: bool) {
        let ahora = escritorios::leer();
        escritorios::mover(escritorios::pasos(ahora, hacia, da_la_vuelta));
        self.repasar_pronto();
    }

    /// Tras un clic, adelanta el próximo repaso para que el cambio se note luego.
    pub fn repasar_pronto(&mut self) {
        self.ultimo_repaso = Instant::now().checked_sub(REPASO - Duration::from_millis(180)).unwrap_or(self.ultimo_repaso);
        self.repaso_pronto = true;
        self.cambiar_ritmo(50);
    }

    // ---- Widgets ----

    fn pintar_widgets(&mut self) {
        self.mesa.pintar_todo(&self.estado.datos, Colores { tema: &self.estado.tema, textos: &self.textos });
    }

    /// Pone al día los widgets, y programa la próxima vez según lo que muestren.
    pub fn vuelta_widgets(&mut self) {
        self.repasar_widgets(true);
    }

    pub fn repasar_widgets(&mut self, todo: bool) {
        if todo {
            let que = self.mesa.necesita();
            self.pedir_datos(que);
        }
        let ms = self.mesa.vuelta(todo, &self.estado.datos, Colores { tema: &self.estado.tema, textos: &self.textos });
        temporizador(T_WIDGETS, ms);
    }

    pub fn mouse_en_widget(&mut self, v: HWND, que: Mouse) {
        let Some(p) = mouse() else { return };
        match que {
            Mouse::Mover | Mouse::Salir => {
                let p = (que == Mouse::Mover).then_some(p);
                self.mesa.pasar_por(v, p, &self.estado.datos, Colores { tema: &self.estado.tema, textos: &self.textos });
            }
            Mouse::Apretar => self.mesa.apretar(v, p),
            Mouse::Soltar => {
                if let Some((id, toque)) = self.mesa.soltar(v, p) {
                    self.tocar_widget(id, toque);
                }
                if self.mesa.cambio_de_escala(v) {
                    self.acomodar_widgets();
                }
                self.anotar(); // quizás se movió de lugar o cambió de tamaño
                self.pintar_ajustes();
            }
        }
    }

    pub fn rueda_en_widget(&mut self, v: HWND, vueltas: f32) {
        self.mesa.rueda(v, vueltas, &self.textos);
        self.pintar_widgets();
    }

    fn tocar_widget(&mut self, id: u32, t: Toque) {
        match t {
            Toque::Boton(b) => return self.boton_de_widget(&b),
            Toque::Acceso(ruta) => return apps::abrir(&vistas::completa(&ruta), ""),
            Toque::Nota(i) => return self.escribir_en(id, i, false),
            Toque::AgregarTarea(i) => return self.escribir_en(id, i, true),
            Toque::Mes(n) => self.mesa.cambiar_mes(id, n),
            Toque::Tarea(i, n) => self.cambiar_tareas(id, i, |t| {
                if let Some(t) = t.get_mut(n) {
                    t.0 = !t.0;
                }
            }),
            Toque::Esquina => {}
            Toque::QuitarTarea(i, n) => self.cambiar_tareas(id, i, |t| {
                if n < t.len() {
                    t.remove(n);
                }
            }),
        }
        self.pintar_widgets();
    }

    fn cambiar_tareas(&mut self, id: u32, pieza: usize, f: impl FnOnce(&mut Vec<(bool, String)>)) {
        if let Some(p) = self.mesa.widget_mut(id).and_then(|w| w.piezas.get_mut(pieza)) {
            let mut lista = widgets::tareas(&p.dice);
            f(&mut lista);
            p.dice = widgets::escribir_tareas(&lista);
            self.mesa.guardar();
            self.anotar();
        }
    }

    fn boton_de_widget(&mut self, cual: &str) {
        let pista = |p: Pista| musica::consultar(control(), WM_MUSICA, Some(p));
        match cual {
            "anterior" => pista(Pista::Anterior),
            "pausa" => pista(Pista::Pausa),
            "siguiente" => pista(Pista::Siguiente),
            "silencio" => self.alternar_silencio(),
            "inicio" => self.inicio(),
            "escritorio" => teclas(&[VK_LWIN, VK_D]),
            "captura" => teclas(&[VK_LWIN, VK_SHIFT, VK_S]),
            "bloquear" => drop(unsafe { LockWorkStation() }),
            "ajustes" => enviar(WM_ABRIR_AJUSTES, 0),
            _ => {}
        }
    }

    /// Abre un lugar para escribir justo encima de la nota o de la lista de tareas.
    fn escribir_en(&mut self, id: u32, pieza: usize, tarea: bool) {
        self.dejar_de_escribir(true);
        let Some((lugar, u)) = self.mesa.lugar_de_pieza(id, pieza) else { return };
        let Some(w) = self.mesa.widget(id) else { return };
        let tema = tema_de(w, &self.estado.tema, self.estado.datos.musica.as_ref());
        self.escribir = Escribir::abrir(self.instancia, CLASE_ESCRIBIR, w, pieza, lugar, u, tarea, &tema, &self.ajustes).ok();
    }

    /// Esa ventana de escribir perdió el foco. Si ya hay otra abierta, el aviso llegó tarde.
    pub fn salir_de_escribir(&mut self, v: HWND) {
        if self.escribir.as_ref().is_some_and(|e| e.ventana == v) {
            self.dejar_de_escribir(true);
        }
    }

    /// Guarda lo escrito, si corresponde, y cierra.
    pub fn dejar_de_escribir(&mut self, guardar: bool) {
        let Some(e) = self.escribir.take() else { return };
        let (id, pieza, tarea, texto) = (e.widget, e.pieza, e.tarea, e.texto());
        e.cerrar();
        if !guardar {
            return;
        }
        if tarea {
            self.agregar_tarea(id, pieza, &texto);
        } else if let Some(p) = self.mesa.widget_mut(id).and_then(|w| w.piezas.get_mut(pieza)) {
            p.dice = texto;
            self.mesa.guardar();
            self.anotar();
        }
        self.pintar_widgets();
        self.pintar_ajustes();
    }

    /// Escape: una nota queda como se escribió, pero una tarea a medias no se agrega.
    pub fn soltar_el_lapiz(&mut self) {
        let tarea = self.escribir.as_ref().is_some_and(|e| e.tarea);
        self.dejar_de_escribir(!tarea);
    }

    /// Intro en una tarea nueva: la agrega y queda listo para la siguiente.
    pub fn otra_tarea(&mut self) {
        let Some(e) = self.escribir.as_ref().filter(|e| e.tarea) else { return self.dejar_de_escribir(true) };
        let (id, pieza, texto) = (e.widget, e.pieza, e.texto());
        e.vaciar();
        self.agregar_tarea(id, pieza, &texto);
        self.pintar_widgets();
    }

    fn agregar_tarea(&mut self, id: u32, pieza: usize, texto: &str) {
        let texto = texto.trim().replace('\n', " ");
        if !texto.is_empty() {
            let mut cuantas = 0;
            self.cambiar_tareas(id, pieza, |t| {
                t.push((false, texto));
                cuantas = t.len();
            });
            self.mesa.bajar_del_todo(id, cuantas);
        }
    }

    /// Lo que se elige en el menú de un widget.
    pub fn duplicar_widget(&mut self, id: u32) {
        if let Some(mut copia) = self.mesa.widget(id).map(Widget::copia) {
            self.mesa.buscar_lugar(&mut copia);
            self.mesa.widgets.push(copia);
            self.mesa.guardar();
            self.anotar();
            self.acomodar_widgets();
            self.pintar_ajustes();
        }
    }

    pub fn quitar_widget(&mut self, id: u32) {
        self.mesa.widgets.retain(|w| w.id != id);
        self.mesa.guardar();
        self.anotar();
        self.acomodar_widgets();
        self.pintar_ajustes();
    }

    pub fn alternar_encima(&mut self, id: u32) {
        if let Some(w) = self.mesa.widget_mut(id) {
            w.encima = !w.encima;
        }
        self.mesa.guardar();
        self.anotar();
        self.acomodar_widgets();
        self.pintar_ajustes();
    }

    pub fn alternar_fijos(&mut self) {
        self.ajustes.poner_si(Si::WidgetsFijos, !self.ajustes.si(Si::WidgetsFijos));
        ajustes::guardar_ajustes(&self.ajustes);
        self.anotar();
        self.acomodar_widgets();
        self.pintar_ajustes();
    }

    // ---- Panel de comparación ----

    pub fn abrir_panel(&mut self, ventana: Option<HWND>) {
        if self.panel.is_some() {
            return;
        }
        let (salida, escala) = if self.barras.is_empty() || self.cede().0 {
            // Si no hay una barra a la vista, sale en la esquina de la pantalla principal.
            let Some((r, escala)) = monitores().first().and_then(|m| pantalla(*m)) else { return };
            let aire = (24.0 * escala) as i32;
            (((r.right - aire, r.top + aire), false), escala)
        } else {
            let i = self.barras.iter().position(|b| Some(b.s.ventana) == ventana).unwrap_or(0);
            if !self.barras[i].s.a_la_vista {
                self.mostrar_barra(i);
                self.cambiar_ritmo(10);
            }
            (self.barras[i].salida_de(Toca::Peso), self.barras[i].s.escala)
        };
        if let Ok(mut p) = Panel::abrir(self.instancia, CLASE_PANEL, escala, salida, self.recuerdo) {
            p.medir();
            p.pintar(&self.estado.tema, &self.textos);
            p.mostrar();
            self.panel = Some(p);
            self.panel_usado = Instant::now();
            temporizador(T_PANEL, 1000);
        }
    }

    pub fn cerrar_panel(&mut self) {
        if let Some(p) = self.panel.take() {
            p.destruir();
            let _ = unsafe { KillTimer(Some(control()), T_PANEL) };
        }
    }

    fn pintar_panel(&mut self) {
        if let Some(p) = &mut self.panel {
            p.pintar(&self.estado.tema, &self.textos);
        }
    }

    pub fn medir_panel(&mut self) {
        temporizador(T_PANEL, 2000);
        if let Some(p) = &mut self.panel {
            p.medir();
        }
        self.pintar_panel();
    }

    pub fn mouse_en_panel(&mut self, x: f32, y: f32, clic: bool) {
        let Some(p) = &mut self.panel else { return };
        let cambio = p.pasar_por(x, y);
        if clic {
            p.clic(x, y);
        }
        if cambio || clic {
            self.pintar_panel();
        }
    }

    /// Para dibujar algo que no es de la app, como un menú: con qué colores y con qué letra.
    pub fn para_dibujar<R>(&self, dibujar: impl FnOnce(&tema::Tema, &Textos) -> R) -> R {
        dibujar(&self.estado.tema, &self.textos)
    }

    // ---- Panel rápido ----

    /// Sale del módulo de la barra donde se hizo clic.
    fn abrir_rapido(&mut self, ventana: HWND, cual: Toca) {
        let Some(b) = self.barras.iter().find(|b| b.s.ventana == ventana) else { return };
        let (mut salida, escala, m) = (b.salida_de(cual), b.s.escala, b.s.monitor);
        let mes = (cual == Toca::Reloj).then_some(0);
        if mes.is_some() {
            // El calendario queda centrado bajo la hora.
            salida.0.0 += ((rapido::ANCHO * escala) as i32 - b.ancho_de(cual)) / 2;
        }
        if let Ok(r) = Rapido::abrir(self.instancia, CLASE_RAPIDO, escala, salida, (m.left, m.right), mes) {
            self.cerrar_aviso_volumen();
            self.rapido = Some(r);
            self.pintar_rapido();
            if let Some(r) = &self.rapido {
                r.mostrar();
            }
        }
    }

    pub fn cerrar_rapido(&mut self) {
        if let Some(r) = self.rapido.take() {
            r.destruir();
        }
    }

    fn pintar_rapido(&mut self) {
        let Some(r) = &mut self.rapido else { return };
        // Mientras se arrastra el deslizador lo demás no cambia: no hace falta preguntarlo de nuevo.
        if !r.arrastrando && r.mes.is_none() {
            r.contenido.salidas = self.audio.as_ref().map(Audio::salidas).unwrap_or_default();
            #[cfg(feature = "demo")]
            if r.contenido.salidas.is_empty() {
                r.contenido.salidas = crate::audio::de_prueba();
            }
            r.contenido.red = self.red.nombre();
            r.contenido.minutos = bateria::minutos();
        }
        r.contenido.volumen = self.estado.datos.volumen;
        r.contenido.internet = self.estado.internet;
        r.contenido.bateria = Some(self.estado.datos.bateria);
        r.pintar(&self.estado.tema, &self.textos);
    }

    /// La rueda: en el calendario pasa de mes, y en lo demás cambia el volumen.
    pub fn rueda_en_rapido(&mut self, vueltas: f32) {
        let Some(r) = &mut self.rapido else { return };
        let Some(m) = &mut r.mes else { return self.mover_volumen(vueltas * 2.0) };
        *m -= vueltas.signum() as i32;
        r.pintar(&self.estado.tema, &self.textos);
    }

    pub fn mouse_en_rapido(&mut self, x: f32, y: f32, que: Mouse) {
        let Some(r) = &mut self.rapido else { return };
        let cambio = r.pasar_por(x, y);
        let en = r.que_hay_en(x, y);
        match que {
            Mouse::Apretar if en == Some(Parte::Nivel) => r.arrastrando = true,
            Mouse::Soltar if !r.arrastrando => {
                match en {
                    Some(Parte::Silencio) => self.alternar_silencio(),
                    Some(Parte::Salida(i)) => {
                        if let (Some(audio), Some(s)) = (&self.audio, r.contenido.salidas.get(i)) {
                            audio.usar(s);
                        }
                        self.cambiar_parlante();
                    }
                    Some(Parte::Internet) => {
                        self.cerrar_rapido();
                        apps::abrir("ms-settings:network", "");
                    }
                    Some(Parte::Mes(paso)) => {
                        r.mes = r.mes.map(|m| m + paso);
                        r.pintar(&self.estado.tema, &self.textos);
                    }
                    Some(Parte::Hoy) => {
                        r.mes = Some(0);
                        r.pintar(&self.estado.tema, &self.textos);
                    }
                    Some(Parte::Avisos) => {
                        self.cerrar_rapido();
                        teclas(&[VK_LWIN, VK_N]);
                    }
                    Some(Parte::Energia) => {
                        self.cerrar_rapido();
                        apps::abrir("ms-settings:powersleep", "");
                    }
                    _ => {}
                }
                return;
            }
            _ => {}
        }
        if r.arrastrando && que != Mouse::Salir {
            if let (Some(n), Some(audio)) = (r.nivel_en(x), &self.audio) {
                audio.poner(n);
            }
            if que == Mouse::Soltar {
                r.arrastrando = false;
            }
            self.actualizar_volumen();
            return self.pintar_rapido();
        }
        if que == Mouse::Salir {
            r.arrastrando = false;
        }
        if cambio {
            r.pintar(&self.estado.tema, &self.textos);
        }
    }

    // ---- Ventana de ajustes ----

    pub fn abrir_ajustes(&mut self, pestana: Option<Pestana>, widget: Option<u32>) {
        let nueva = self.panel_ajustes.is_none();
        if nueva {
            // En la pantalla donde está el mouse.
            let m = unsafe { MonitorFromPoint(mouse().unwrap_or_default(), MONITOR_DEFAULTTOPRIMARY) };
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = unsafe { GetMonitorInfoW(m, &mut info) };
            let escala = pantalla(m).map_or(1.0, |p| p.1);
            let con_windows = instalador::inicia_con_windows();
            let libre = self.entre_las_barras(info.rcMonitor, info.rcWork);
            let Ok(p) = PanelAjustes::abrir(self.instancia, CLASE_AJUSTES, escala, libre, con_windows) else { return };
            self.panel_ajustes = Some(p);
        }
        if let Some(p) = &mut self.panel_ajustes {
            let mut r = Respuesta::default();
            if widget.is_some() || pestana.is_some() {
                r = p.cerrar_campo(&mut self.ajustes, &mut self.mesa.widgets);
            }
            match (widget, pestana) {
                (Some(id), _) => p.abrir_widget(id, &self.mesa.widgets),
                (_, Some(t)) => p.ir_a(t),
                _ if nueva => p.ir_a(Pestana::Apariencia),
                _ => {}
            }
            self.aplicar(r);
        }
        self.pintar_ajustes();
        if let Some(p) = &self.panel_ajustes {
            p.mostrar();
        }
        self.cambiar_ritmo(10);
        // Windows no avisa de las ventanas propias: el dock tiene que mirar de nuevo para mostrarla.
        self.repaso_pronto = true;
    }

    pub fn cerrar_ajustes(&mut self) {
        if self.panel_ajustes.is_some() {
            // Al cerrar se olvidan las imágenes sin uso: así se sabe cuáles siguen a la vista.
            self.pintar_widgets();
            self.pintar_docks();
        }
        if let Some(mut p) = self.panel_ajustes.take() {
            let r = p.tomar_lo_escrito(&mut self.ajustes, &mut self.mesa.widgets);
            p.destruir();
            self.aplicar(r);
            self.mesa.guardar();
            ajustes::guardar_ajustes(&self.ajustes);
            self.anotar();
            self.repaso_pronto = true;
        }
    }

    /// Escape: primero cierra lo que haya abierto adentro, y después la ventana.
    pub fn retroceder(&mut self) {
        if self.panel_ajustes.as_mut().is_some_and(PanelAjustes::retroceder) {
            self.pintar_ajustes();
        } else {
            self.cerrar_ajustes();
        }
    }

    pub fn pintar_ajustes(&mut self) {
        let cede = self.cede();
        let dock = self.docks.first();
        let apps = self.apps.iter().map(|a| {
            let quien = a.quien();
            let propia = self.ajustes.imagen_de(&quien).is_some();
            AppDelDock { quien, nombre: &a.fija.nombre, imagen: dock.and_then(|d| d.imagen_de(a)), propia }
        });
        if let Some(p) = &mut self.panel_ajustes {
            p.pintar(&Vista {
                apps: apps.collect(),
                a: &self.ajustes,
                widgets: &self.mesa.widgets,
                tema: &self.estado.tema,
                del_fondo: self.color_del_fondo,
                textos: &self.textos,
                datos: &self.estado.datos,
                historial: self.historial.hay(),
                cede,
            });
        }
    }

    pub fn copiar_ajustes(&self) {
        if let Some(p) = &self.panel_ajustes {
            p.copiar();
        }
    }

    pub fn escalar_ajustes(&mut self, escala: f32, lugar: RECT) {
        if let Some(p) = &mut self.panel_ajustes {
            let r = p.cerrar_campo(&mut self.ajustes, &mut self.mesa.widgets);
            p.cambiar_escala(escala, lugar);
            self.aplicar(r);
        }
        self.pintar_ajustes();
    }

    pub fn medir_ajustes(&mut self, ancho: i32, alto: i32) {
        if self.panel_ajustes.as_mut().is_some_and(|p| p.medir(ancho, alto)) {
            self.pintar_ajustes();
        }
    }

    /// La pantalla donde está la ventana de ajustes y lo que la barra y el dock dejan libre en ella.
    /// Con eso la ventana, al maximizarse, queda entre los dos y no debajo: sus botones siguen a mano.
    pub fn libre_para_ajustes(&self, ventana: HWND) -> Option<(RECT, RECT)> {
        let m = unsafe { MonitorFromWindow(ventana, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe { GetMonitorInfoW(m, &mut info) }.as_bool().then(|| (info.rcMonitor, self.entre_las_barras(info.rcMonitor, info.rcWork)))
    }

    pub fn escala_de_ajustes(&self) -> f32 {
        self.panel_ajustes.as_ref().map_or(1.0, |p| p.escala)
    }

    /// Se perdió el mouse en medio de un arrastre: otra ventana pasó al frente, por ejemplo.
    pub fn olvidar_agarre_en_ajustes(&mut self) {
        if let Some(p) = &mut self.panel_ajustes {
            let r = p.olvidar_agarre();
            self.aplicar(r);
        }
    }

    pub fn enfocar_ajustes(&self) {
        if let Some(p) = &self.panel_ajustes {
            p.enfocar();
        }
    }

    pub fn rueda_en_ajustes(&mut self, vueltas: f32) {
        if let Some(p) = &mut self.panel_ajustes {
            let r = p.rueda(vueltas, &mut self.ajustes, &mut self.mesa.widgets);
            self.aplicar(r);
        }
    }

    /// Aplica lo que se tocó. Devuelve lo que hay que hacer afuera, sin la aplicación ocupada.
    pub fn mouse_en_ajustes(&mut self, x: f32, y: f32, que: Mouse) -> Option<Accion> {
        let r = self.panel_ajustes.as_mut()?.mouse(x, y, que, &mut self.ajustes, &mut self.mesa.widgets);
        self.aplicar(r)
    }

    pub fn tecla_en_ajustes(&mut self, tecla: u16) -> bool {
        if unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0 && (tecla == VK_Z.0 || tecla == VK_Y.0) {
            self.dar_un_paso(tecla == VK_Z.0);
            return true;
        }
        let r = self.panel_ajustes.as_mut().and_then(|p| p.tecla(tecla, &mut self.mesa.widgets));
        r.is_some_and(|r| {
            self.aplicar(r);
            true
        })
    }

    /// Se está escribiendo en un campo de los ajustes.
    pub fn al_escribir(&mut self) {
        if let Some(p) = &mut self.panel_ajustes {
            let r = p.al_escribir(&mut self.ajustes, &mut self.mesa.widgets);
            self.aplicar(r);
        }
    }

    pub fn campo_listo(&mut self, con_intro: bool) {
        if let Some(p) = &mut self.panel_ajustes {
            let r = p.terminar_de_escribir(con_intro, &mut self.ajustes, &mut self.mesa.widgets);
            self.aplicar(r);
        }
    }

    fn aplicar(&mut self, r: Respuesta) -> Option<Accion> {
        if let Some(mut w) = r.nuevo.and_then(|id| self.mesa.widget(id).cloned()) {
            self.mesa.buscar_lugar(&mut w);
            let id = w.id;
            if let Some(x) = self.mesa.widget_mut(id) {
                *x = w;
            }
            // Agregar uno y no verlo sería raro.
            self.ajustes.poner_si(Si::VerWidgets, true);
        }
        if r.ajustes {
            self.aplicar_ajustes();
        }
        if r.widgets {
            self.acomodar_widgets();
        }
        if r.color {
            self.buscar_color();
        }
        if r.guardar {
            ajustes::guardar_ajustes(&self.ajustes);
            fondos::avisar_motor();
            self.mesa.guardar();
            self.anotar();
        }
        if let Some(f) = r.fondo {
            self.poner_fondo(f);
        }
        if let Some(atras) = r.paso {
            self.dar_un_paso(atras);
        }
        if r.redibujar {
            self.pintar_ajustes();
        }
        r.accion
    }

    // ---- Deshacer ----

    fn anotar(&mut self) {
        self.historial.anotar(&self.ajustes, &self.mesa.widgets);
    }

    /// Deshace el último cambio, o lo vuelve a hacer.
    fn dar_un_paso(&mut self, atras: bool) {
        let Some(m) = self.historial.mover(atras) else { return };
        // El fondo se cambia al final y aparte, porque hay que abrir o cerrar su motor.
        let nuevos = (*m.ajustes).clone();
        let actuales = std::mem::replace(&mut self.ajustes, nuevos);
        let fondo = std::mem::replace(&mut self.ajustes.fondo, actuales.fondo);
        self.ajustes.foto_de_windows = actuales.foto_de_windows;
        self.mesa.widgets = (*m.widgets).clone();
        if let Some(p) = &mut self.panel_ajustes {
            p.tras_un_paso(&self.ajustes, &self.mesa.widgets);
        }
        self.aplicar_ajustes();
        self.buscar_color();
        ajustes::guardar_ajustes(&self.ajustes);
        self.mesa.guardar();
        fondos::avisar_motor();
        self.cambiar_fondo(fondo);
        self.historial.quedo(&self.ajustes);
        self.pintar_ajustes();
    }

    /// Los ajustes cambiaron: se arma todo de nuevo con ellos.
    fn aplicar_ajustes(&mut self) {
        if idioma::elegir(self.ajustes.opcion(Op::Idioma)) {
            if let Some(p) = &mut self.panel_ajustes {
                p.otro_idioma();
            }
            // El escritorio no es una ventana: su nombre lo pone la app, y quedó en el idioma anterior.
            if self.estado.ventana.id == 0 {
                self.estado.ventana.programa = tr("Escritorio").into();
            }
        }
        self.poner_atajo();
        self.barra_de_windows();
        self.probar_aviso_volumen();
        self.textos.poner(&self.ajustes.letra, self.ajustes.num(Num::Letra) / 100.0);
        self.estado.datos.hora12 = self.ajustes.si(Si::Hora12);
        self.estado.datos.icono_reproductor = self.ajustes.si(Si::IconoReproductor);
        self.estado.tema = tema::armar(&self.ajustes, self.color_del_fondo);
        self.pedir_datos(self.necesita_la_barra());
        let (barra, dock) = self.lados();
        let pantallas = self.monitores_con_barras().len();
        let cuantas = |ver: Si| if self.ajustes.si(ver) { pantallas } else { 0 };
        let otro_lado = self.barras.iter().any(|b| b.s.lado != barra) || self.docks.iter().any(|d| d.s.lado != dock);
        if otro_lado || self.barras.len() != cuantas(Si::VerBarra) || self.docks.len() != cuantas(Si::VerDock) {
            let _ = self.crear_superficies();
        } else {
            self.ubicar();
            self.acomodar_widgets();
        }
        self.esperar_la_hora();
    }

    pub fn poner_fondo(&mut self, f: Fondo) {
        self.cambiar_fondo(f);
        self.anotar();
        self.pintar_ajustes();
    }

    fn cambiar_fondo(&mut self, f: Fondo) {
        if f == self.ajustes.fondo {
            return;
        }
        if let Fondo::Video(ruta) | Fondo::Foto(ruta) = &f {
            // Los de Wallpaper Engine ya tienen su propia lista.
            if !ruta.contains("\\431960\\") {
                panel_ajustes::recordar(&mut self.ajustes, ruta);
            }
        }
        let antes = std::mem::replace(&mut self.ajustes.fondo, f);
        ajustes::guardar_ajustes(&self.ajustes); // antes de abrir el motor, que lee este archivo
        fondos::poner(&mut self.ajustes, &antes);
        ajustes::guardar_ajustes(&self.ajustes);
        self.buscar_color();
    }

    /// El motor no pudo con el fondo: se vuelve al de Windows.
    pub fn fondo_fallido(&mut self) {
        self.poner_fondo(Fondo::DeWindows);
    }

    pub fn agregar_fondo(&mut self, ruta: &str) {
        if let Some(f) = Fondo::de_archivo(ruta) {
            self.poner_fondo(f);
        }
    }

    pub fn alternar_inicio(&mut self) -> Result<()> {
        instalador::iniciar_con_windows(!instalador::inicia_con_windows())?;
        if let Some(p) = &mut self.panel_ajustes {
            p.poner_con_windows(instalador::inicia_con_windows());
        }
        self.pintar_ajustes();
        Ok(())
    }

    /// Cambia lo que lleva la pieza que se está editando: una foto o un acceso nuevo.
    pub fn poner_en_la_pieza(&mut self, ruta: &str) {
        let Some((id, i)) = self.panel_ajustes.as_ref().and_then(|p| Some((p.widget?, p.pieza?))) else { return };
        let Some(w) = self.mesa.widget_mut(id) else { return };
        match w.piezas.get_mut(i) {
            Some(p) if p.tipo == Tipo::Accesos => {
                // De un atajo de internet sirve más la página: así se le puede poner su logo.
                let destino = logos::pagina_del_atajo(ruta).unwrap_or(ruta.to_string());
                widgets::agregar_acceso(w, i, widgets::nombre_de(ruta), destino);
            }
            Some(p) => p.dice = ruta.to_string(),
            None => return,
        }
        self.aplicar(Respuesta::con_widgets());
    }

    /// Le pone otra imagen a una app del dock, o con `None` la deja con la suya.
    pub fn elegir_imagen(&mut self, quien: &str, ruta: Option<&str>) {
        self.ajustes.poner_imagen(quien, ruta);
        self.aplicar(Respuesta::con_ajustes());
    }

    /// Lo mismo, para uno de los accesos del widget que se está editando.
    pub fn elegir_imagen_de_acceso(&mut self, cual: usize, ruta: &str) {
        let Some((id, i)) = self.panel_ajustes.as_ref().and_then(|p| Some((p.widget?, p.pieza?))) else { return };
        if let Some(p) = self.mesa.widget_mut(id).and_then(|w| w.piezas.get_mut(i)) {
            widgets::elegir_imagen(p, cual, ruta);
            self.aplicar(Respuesta::con_widgets());
        }
    }

    /// ¿Hay notas, fotos o accesos en los widgets? Eso se pregunta antes de guardarlo en un archivo.
    pub fn hay_algo_personal(&self) -> bool {
        !self.ajustes.imagenes.is_empty() || widgets::cambiaria(&self.mesa.widgets, widgets::sin_lo_personal)
    }

    /// La configuración para guardarla en un archivo. Si es para compartir, va sin lo personal.
    pub fn estilo_en_texto(&self, para_compartir: bool) -> String {
        // El idioma es de cada persona: no viaja con un estilo que se comparte.
        let fuera: &[&str] =
            if para_compartir { &["foto_de_windows", "reciente", "fondo", "ciudad", "imagen_app", "idioma"] } else { &["foto_de_windows", "reciente"] };
        let ajustes = ajustes::escribir_ajustes(&self.ajustes);
        let propios: Vec<_> = ajustes.lines().filter(|l| !fuera.contains(&ajustes::partir(l).0)).collect();
        let mut ws = self.mesa.widgets.clone();
        if para_compartir {
            ws.iter_mut().for_each(widgets::sin_lo_personal);
        }
        format!("# Configuración de RUSTLEEN\r\n{}\r\n\r\n{}", propios.join("\r\n"), widgets::escribir(&ws))
    }

    /// Pone una configuración guardada. Si el archivo es de otra persona, no se le aceptan rutas de
    /// este equipo ni accesos a programas.
    pub fn cargar_estilo(&mut self, texto: &str, es_mio: bool) {
        let (generales, resto) = partes_del_estilo(texto);
        let vetados: &[&str] =
            if es_mio { &["foto_de_windows", "reciente"] } else { &["foto_de_windows", "reciente", "fondo", "ciudad", "imagen_app", "idioma"] };
        let permitido = |l: &&str| !vetados.contains(&ajustes::partir(l).0);
        let antes = self.ajustes.fondo.clone();
        ajustes::aplicar(&mut self.ajustes, &generales.lines().filter(permitido).collect::<Vec<_>>().join("\n"));
        let fondo = std::mem::replace(&mut self.ajustes.fondo, antes);
        let mut nuevos = widgets::leer(resto);
        if !es_mio {
            nuevos.iter_mut().for_each(widgets::limpiar);
        }
        self.mesa.widgets = nuevos;
        self.cambiar_fondo(fondo);
        self.estado_nuevo();
    }

    /// Vuelve todo a como viene, menos las apps del dock y los widgets.
    pub fn restablecer(&mut self) {
        let antes = std::mem::take(&mut self.ajustes);
        self.ajustes.poner_op(Op::Idioma, antes.opcion(Op::Idioma));
        self.ajustes.fondo = antes.fondo;
        self.ajustes.recientes = antes.recientes;
        self.ajustes.foto_de_windows = antes.foto_de_windows;
        self.ajustes.ciudad = antes.ciudad;
        self.ajustes.imagenes = antes.imagenes; // son de las apps del dock, que tampoco cambian
        self.estado_nuevo();
    }

    fn estado_nuevo(&mut self) {
        if let Some(p) = &mut self.panel_ajustes {
            p.ir_a(Pestana::General);
        }
        self.aplicar(Respuesta { redibujar: true, ajustes: true, widgets: true, color: true, guardar: true, ..Default::default() });
    }
}

/// Todo lo que muestra un dock.
fn contenido<'a>(apps: &'a [apps::App], estado: &'a Estado, ajustes: &'a Ajustes, papelera_llena: bool) -> Contenido<'a> {
    Contenido { apps, musica: estado.datos.musica.as_ref(), papelera_llena, frente: estado.ventana.id, tema: &estado.tema, ajustes }
}

/// Los ajustes por un lado, y los widgets por otro.
fn partes_del_estilo(texto: &str) -> (&str, &str) {
    texto.find("[widget]").map_or((texto, ""), |i| texto.split_at(i))
}

/// ¿El archivo trae programas, fotos o archivos de un equipo?
pub fn trae_rutas(texto: &str) -> bool {
    let (generales, resto) = partes_del_estilo(texto);
    let con_ruta = generales.lines().map(ajustes::partir).any(|(clave, valor)| match clave {
        "fondo" => !matches!(Fondo::de_texto(valor), Fondo::DeWindows | Fondo::Animado(_)),
        "imagen_app" => true,
        _ => false,
    });
    con_ruta || widgets::cambiaria(&widgets::leer(resto), widgets::limpiar)
}

/// A qué sitios de internet se conectaría por su cuenta, si se carga.
pub fn sitios(texto: &str) -> Vec<String> {
    widgets::sitios(&widgets::leer(partes_del_estilo(texto).1))
}

fn mouse() -> Option<POINT> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p) }.ok().map(|_| p)
}

fn monitores() -> Vec<HMONITOR> {
    unsafe extern "system" fn anotar(m: HMONITOR, _: HDC, _: *mut RECT, lista: LPARAM) -> BOOL {
        unsafe { (*(lista.0 as *mut Vec<HMONITOR>)).push(m) };
        true.into()
    }
    let mut lista: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(anotar), LPARAM(&raw mut lista as isize));
        let principal = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        lista.sort_by_key(|m| *m != principal); // el principal queda primero
    }
    lista
}

/// El lugar de un monitor y su escala.
pub fn pantalla(m: HMONITOR) -> Option<Pantalla> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        GetMonitorInfoW(m, &mut info).ok().ok()?;
        let (mut ppp, mut ppp_y) = (96, 96);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut ppp, &mut ppp_y);
        Some((info.rcMonitor, ppp as f32 / 96.0))
    }
}

/// Averigua si hay algo en la papelera y avisa con `WM_PAPELERA`. Va aparte porque Windows cuenta
/// los archivos uno por uno: con miles de ellos se demora, y el dock no puede quedar esperando.
fn consultar_papelera() {
    static EN_CAMINO: AtomicBool = AtomicBool::new(false);
    if EN_CAMINO.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(|| {
        let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
        let leida = unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let r = SHQueryRecycleBinW(PCWSTR::null(), &mut info);
            CoUninitialize();
            r.is_ok()
        };
        EN_CAMINO.store(false, Ordering::Relaxed);
        enviar(WM_PAPELERA, (leida && info.i64NumItems > 0) as usize);
    });
}

/// Aprieta una combinación de teclas de Windows, como Win+D.
fn teclas(cuales: &[VIRTUAL_KEY]) {
    let tecla = |k: VIRTUAL_KEY, suelta: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: if suelta { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } },
    };
    let baja = cuales.iter().map(|k| tecla(*k, false));
    let sube = cuales.iter().rev().map(|k| tecla(*k, true));
    let orden: Vec<INPUT> = baja.chain(sube).collect();
    unsafe { SendInput(&orden, size_of::<INPUT>() as i32) };
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nota_si_un_estilo_trae_rutas() {
        for con in ["fondo = video C:\\a.mp4", "fondo=foto \\\\servidor\\x.png", "  imagen_app=a | C:\\b.png", "fondo = wallpaper_engine C:\\p.json"] {
            assert!(trae_rutas(&format!("# RUSTLEEN\r\nmodo = claro\r\n{con}\r\n")), "{con}");
        }
        assert!(!trae_rutas("modo = claro\nfondo = animado aurora\nfondo_con_musica = si\nciudad = Lima"));
        assert!(trae_rutas("modo = claro\n[widget]\nfuente = http://192.168.0.1/reiniciar\n"), "no es una página segura");
    }
}
