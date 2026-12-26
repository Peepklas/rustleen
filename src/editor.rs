// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! El editor de widgets: el widget en grande, sus piezas para moverlas con el mouse, y al lado todo
//! lo que se le puede cambiar.

use crate::datos::{Datos, PARA_GRAFICO, PARA_MEDIR};
use crate::fuentes;
use crate::idioma::tr;
use crate::lienzo::Caja;
use crate::panel_ajustes::{PanelAjustes, Respuesta, Vista, ciudad, nota_del_clima, telon};
use crate::pintar_widget::{self, Escena, tema_de};
use crate::texto::{Alinear, Estilo};
use crate::trazos::Icono;
use crate::ui::*;
use crate::vistas;
use crate::widgets::{self, ACCIONES, Dice, Pieza, Relleno, TIPOS, Tinta, Tipo, Widget};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_DELETE, VK_DOWN, VK_LEFT, VK_RIGHT, VK_SHIFT, VK_UP};

/// A qué distancia del centro o del borde del widget se pega una pieza al moverla.
const IMAN: f32 = 5.0;

// ---- Cambios ----

/// Entre qué valores va una medida, y de a cuánto cambia.
fn rango(w: &Widget, p: Option<&Pieza>, m: Medida) -> (f32, f32, f32) {
    let menor = w.ancho.min(w.alto);
    match m {
        Medida::Tamano => widgets::TAMANOS,
        Medida::Ancho => (60.0, 800.0, 2.0),
        Medida::Alto => (30.0, 600.0, 2.0),
        Medida::Transparencia => (0.0, 95.0, 5.0),
        Medida::Esquinas => (0.0, (menor / 2.0).min(100.0), 1.0),
        Medida::Cada => (5.0, 240.0, 5.0),
        Medida::PiezaX => (0.0, (w.ancho - 4.0).max(1.0), 1.0),
        Medida::PiezaY => (0.0, (w.alto - 2.0).max(1.0), 1.0),
        Medida::PiezaAncho => (4.0, w.ancho.max(5.0), 1.0),
        Medida::PiezaAlto => (1.0, w.alto.max(5.0), 1.0),
        Medida::PiezaTamano => {
            let (_, a, b) = p.and_then(|p| p.tipo.dato().tamano).unwrap_or(("", 0.0, 100.0));
            (a, b, if b <= 12.0 { 0.5 } else { 1.0 })
        }
    }
}

fn valor(w: &Widget, p: Option<&Pieza>, m: Medida) -> f32 {
    let c = p.map(|p| p.c).unwrap_or_default();
    match m {
        Medida::Tamano => w.tamano,
        Medida::Ancho => w.ancho,
        Medida::Alto => w.alto,
        Medida::Transparencia => w.transparencia,
        Medida::Esquinas => w.esquinas.unwrap_or(18.0),
        Medida::Cada => w.cada,
        Medida::PiezaX => c.x,
        Medida::PiezaY => c.y,
        Medida::PiezaAncho => c.w,
        Medida::PiezaAlto => c.h,
        Medida::PiezaTamano => p.map_or(0.0, |p| p.tamano),
    }
}

/// `parte` va de 0 a 1: es dónde quedó el deslizador.
pub fn poner_medida(w: &mut Widget, pieza: Option<usize>, m: Medida, parte: f32) {
    let (min, max, paso) = rango(w, pieza.and_then(|i| w.piezas.get(i)), m);
    let v = (((min + parte * (max - min)) / paso).round() * paso).clamp(min, max);
    match m {
        Medida::Tamano => w.tamano = v,
        Medida::Ancho => w.ancho = v,
        Medida::Alto => w.alto = v,
        Medida::Transparencia => w.transparencia = v,
        Medida::Esquinas => w.esquinas = Some(v),
        Medida::Cada => w.cada = v,
        _ => {
            let Some(p) = pieza.and_then(|i| w.piezas.get_mut(i)) else { return };
            match m {
                Medida::PiezaX => p.c.x = v,
                Medida::PiezaY => p.c.y = v,
                Medida::PiezaAncho => p.c.w = v,
                Medida::PiezaAlto => p.c.h = v,
                _ => p.tamano = v,
            }
        }
    }
}

/// Al cambiar el tamaño del widget, cada pieza guarda su distancia al borde que tiene más cerca, y la
/// que llega de lado a lado se estira. Se parte siempre de cómo estaba todo al tomar el control, para
/// que al volver atrás quede igual.
pub fn estirar(w: &mut Widget, cajas: &[Caja], (ancho, alto): (f32, f32)) {
    let eje = |x: f32, largo: f32, antes: f32, ahora: f32| {
        let (de_un_lado, del_otro) = (x, antes - x - largo);
        let mas = ahora - antes;
        if largo >= antes * 0.5 && (de_un_lado - del_otro).abs() <= antes * 0.1 {
            (x, (largo + mas).max(4.0))
        } else if (de_un_lado - del_otro).abs() <= 2.0 {
            ((x + mas / 2.0).max(0.0), largo)
        } else if del_otro < de_un_lado {
            ((x + mas).max(0.0), largo)
        } else {
            (x, largo)
        }
    };
    for (p, c) in w.piezas.iter_mut().zip(cajas) {
        (p.c.x, p.c.w) = eje(c.x, c.w, ancho, w.ancho);
        (p.c.y, p.c.h) = eje(c.y, c.h, alto, w.alto);
    }
}

/// Mueve la pieza elegida, o cambia su tamaño si se lleva de la esquina.
pub fn mover_pieza(w: &mut Widget, pieza: Option<usize>, antes: Caja, dx: f32, dy: f32, es_manija: bool) {
    let (ancho, alto) = (w.ancho, w.alto);
    let Some(p) = pieza.and_then(|i| w.piezas.get_mut(i)) else { return };
    if es_manija {
        p.c.w = (antes.w + dx).round().clamp(4.0, (ancho - antes.x).max(4.0));
        p.c.h = (antes.h + dy).round().clamp(1.0, (alto - antes.y).max(1.0));
        return;
    }
    // Se pega al centro, y a la misma distancia del borde en los dos lados.
    let pegar = |v: f32, largo: f32, total: f32| {
        let v = v.clamp(-largo * 0.5, total - largo * 0.5);
        let lugares = [0.0, (total - largo) / 2.0, total - largo, 16.0, total - largo - 16.0];
        lugares.into_iter().find(|l| (l - v).abs() <= IMAN && *l >= 0.0).unwrap_or(v).round()
    };
    p.c.x = pegar(antes.x + dx, antes.w, ancho);
    p.c.y = pegar(antes.y + dy, antes.h, alto);
}

/// Agrega una pieza donde se vea: en el centro o, si ya está ocupado, en el lugar libre más cerca. Si
/// no cabe, el widget crece.
fn colocar(w: &mut Widget, mut p: Pieza) {
    (w.ancho, w.alto) = (w.ancho.max(p.c.w + 16.0), w.alto.max(p.c.h + 16.0));
    let (ancho, alto) = (p.c.w, p.c.h);
    let centro = (((w.ancho - ancho) / 2.0).round(), ((w.alto - alto) / 2.0).round());
    // Lo que cubre casi todo es el fondo del widget: no cuenta como ocupado.
    let estorban: Vec<Caja> = w.piezas.iter().map(|o| o.c).filter(|o| o.w * o.h < 0.6 * w.ancho * w.alto).collect();
    let libre = |x: f32, y: f32| estorban.iter().all(|o| x >= o.x + o.w + 4.0 || x + ancho + 4.0 <= o.x || y >= o.y + o.h + 4.0 || y + alto + 4.0 <= o.y);
    let lugares = |centro: f32, sobra: f32| (0..).map(|i| 8.0 + 4.0 * i as f32).take_while(move |v| *v <= sobra - 8.0).chain([centro]);
    let lejos = |(x, y): &(f32, f32)| (x - centro.0).abs() * 1.5 + (y - centro.1).abs();
    let mut lugar = lugares(centro.1, w.alto - alto)
        .flat_map(|y| lugares(centro.0, w.ancho - ancho).map(move |x| (x, y)))
        .filter(|(x, y)| libre(*x, *y))
        .min_by(|a, b| lejos(a).total_cmp(&lejos(b)));
    let mas_alto = w.alto + alto + 12.0;
    if lugar.is_none() && mas_alto <= rango(w, None, Medida::Alto).1 {
        lugar = Some((centro.0, w.alto));
        w.alto = mas_alto;
    }
    (p.c.x, p.c.y) = lugar.unwrap_or(centro);
    w.piezas.push(p);
}

pub fn tocar(panel: &mut PanelAjustes, c: Control, ws: &mut Vec<Widget>) -> Option<Respuesta> {
    match c {
        Control::QuitarWidget(id) => {
            ws.retain(|w| w.id != id);
            if panel.widget == Some(id) {
                panel.cerrar_widget();
            }
            return Some(Respuesta::con_widgets());
        }
        Control::DuplicarWidget(id) => {
            let copia = ws.iter().find(|w| w.id == id)?.copia();
            let nuevo = Some(copia.id);
            panel.widget = nuevo;
            ws.push(copia);
            return Some(Respuesta { nuevo, ..Respuesta::con_widgets() });
        }
        Control::Tablero => {
            panel.elegir_pieza(None);
            return Some(Respuesta { redibujar: true, ..Default::default() });
        }
        _ => {}
    }
    let w = ws.iter_mut().find(|w| Some(w.id) == panel.widget)?;
    match c {
        Control::FondoWidget(n) => {
            let propio = crate::lienzo::Color::nuevo(40, 48, 84, 255);
            w.fondo = match n {
                0 => Relleno::Tema,
                1 => Relleno::Propio(propio),
                2 => Relleno::Portada,
                _ => Relleno::Nada,
            };
            if n == 1 {
                panel.abrir_color(CualColor::FondoWidget, propio);
            }
        }
        Control::Borde => w.borde = !w.borde,
        Control::Encima => w.encima = !w.encima,
        Control::AgregarPieza(tipo) => {
            colocar(w, Pieza::nueva(tipo));
            let ultima = w.piezas.len() - 1;
            panel.elegir_pieza(Some(ultima));
        }
        _ => {
            let i = panel.pieza.filter(|i| *i < w.piezas.len())?;
            match c {
                Control::QuitarPieza => {
                    w.piezas.remove(i);
                    panel.elegir_pieza(None);
                }
                Control::DuplicarPieza => {
                    let mut p = w.piezas[i].clone();
                    p.c.x = (p.c.x + 10.0).min((w.ancho - p.c.w).max(0.0));
                    p.c.y = (p.c.y + 10.0).min((w.alto - p.c.h).max(0.0));
                    w.piezas.push(p);
                    let ultima = w.piezas.len() - 1;
                    panel.elegir_pieza(Some(ultima));
                }
                Control::AlFrente => {
                    let p = w.piezas.remove(i);
                    w.piezas.push(p);
                    panel.pieza = Some(w.piezas.len() - 1);
                }
                Control::EstiloPieza(n) => w.piezas[i].estilo = n,
                Control::AlinearPieza(a) => w.piezas[i].alinear = a,
                Control::TintaPieza(n) => {
                    let actual = tema_de(w, &panel_tema(), None).acento;
                    w.piezas[i].color = [Tinta::Texto, Tinta::Suave, Tinta::Acento, Tinta::Propia(actual)][n as usize];
                    if n == 3 {
                        panel.abrir_color(CualColor::Pieza, actual);
                    }
                }
                Control::DicePieza(d) => w.piezas[i].dice = d,
                Control::QuitarAcceso(n) => {
                    let mut lista = widgets::accesos(&w.piezas[i].dice);
                    if n < lista.len() {
                        lista.remove(n);
                    }
                    w.piezas[i].dice = widgets::escribir_accesos(&lista);
                }
                Control::SuImagenDeAcceso(n) => widgets::elegir_imagen(&mut w.piezas[i], n, ""),
                _ => return None,
            }
        }
    }
    Some(Respuesta::con_widgets())
}

/// Un tema cualquiera, solo para tener un color con que partir.
fn panel_tema() -> crate::tema::Tema {
    crate::tema::armar(&crate::ajustes::Ajustes::default(), None)
}

/// Las flechas mueven la pieza elegida, y Supr la quita.
pub fn tecla(panel: &mut PanelAjustes, tecla: u16, w: &mut Widget) -> Option<Respuesta> {
    let i = panel.pieza.filter(|i| *i < w.piezas.len())?;
    let paso = if unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0 { 10.0 } else { 1.0 };
    let (dx, dy) = match tecla {
        t if t == VK_LEFT.0 => (-paso, 0.0),
        t if t == VK_RIGHT.0 => (paso, 0.0),
        t if t == VK_UP.0 => (0.0, -paso),
        t if t == VK_DOWN.0 => (0.0, paso),
        t if t == VK_DELETE.0 => {
            w.piezas.remove(i);
            panel.elegir_pieza(None);
            return Some(Respuesta::con_widgets());
        }
        _ => return None,
    };
    // Al menos la mitad de la pieza se queda adentro, igual que al arrastrarla.
    let c = &mut w.piezas[i].c;
    c.x = (c.x + dx).clamp(-c.w * 0.5, w.ancho - c.w * 0.5);
    c.y = (c.y + dy).clamp(-c.h * 0.5, w.alto - c.h * 0.5);
    Some(Respuesta::con_widgets())
}

// ---- Dibujo ----

pub fn pagina(panel: &mut PanelAjustes, ui: &mut Ui, w: &Widget, v: &Vista, alto: f32) {
    let (x0, ancho, y0) = (ui.x, ui.ancho, 24.0);
    // Arriba, su nombre y lo que se puede hacer con él.
    ui.boton_icono(Icono::Volver, x0 - 10.0, y0, 34.0, Control::Volver);
    ui.campo(Caja::nueva(x0 + 30.0, y0, 250.0, 34.0), &w.nombre, CualTexto::Nombre, tr("Nombre"), false);
    let mut bx = x0 + 292.0;
    bx += ui.boton(tr("Duplicar"), Some(Icono::Duplicar), bx, y0, Control::DuplicarWidget(w.id)) + 8.0;
    ui.boton(tr("Quitar"), Some(Icono::Papelera { llena: false }), bx, y0, Control::QuitarWidget(w.id));

    let hueco = 20.0;
    let izquierda = (ancho * 0.55).round();
    let arriba = y0 + 50.0;
    let filas = TIPOS.len().div_ceil(3) as f32;
    let alto_tablero = (alto - arriba - 40.0 - filas * 38.0 - 14.0).clamp(180.0, 420.0);
    tablero(panel, ui, w, v, Caja::nueva(x0, arriba, izquierda, alto_tablero));

    let y = arriba + alto_tablero + 10.0;
    ui.texto(tr("Agregar una pieza"), x0, y + 11.0, Estilo::fuerte(13.5), ui.tema.texto, 300.0);
    let ancho_ficha = (izquierda - 12.0) / 3.0;
    for (i, t) in TIPOS.iter().enumerate() {
        let (fx, fy) = (x0 + (ancho_ficha + 6.0) * (i % 3) as f32, y + 28.0 + 38.0 * (i / 3) as f32);
        let c = ui.c(fx, fy, ancho_ficha, 32.0);
        let control = Control::AgregarPieza(t.tipo);
        ui.l.caja(c, 7.0 * ui.s, if ui.es_encima(&control) { ui.tema.carril } else { ui.tema.realce });
        ui.icono(t.icono, fx + 10.0, fy + 8.5, 15.0, ui.tema.texto);
        // Si el nombre no cabe, va abreviado.
        let sitio = ancho_ficha - 38.0;
        let nombre = match t.tipo {
            _ if ui.ancho_texto(t.nombre(), Estilo::normal(12.5)) <= sitio => t.nombre(),
            Tipo::Reloj => tr("Agujas"),
            Tipo::Clima => tr("Clima"),
            Tipo::Tareas => tr("Tareas"),
            Tipo::Accesos => tr("Accesos"),
            _ => t.nombre(),
        };
        ui.texto(nombre, fx + 34.0, fy + 16.0, Estilo::normal(12.5), ui.tema.texto, sitio);
        ui.zona(c, control);
    }

    // A la derecha, lo que se puede cambiar. Es lo único que baja.
    let columna = Caja::nueva(x0 + izquierda + hueco, arriba, ancho - izquierda - hueco, alto - arriba);
    let corte = ui.c(columna.x - 4.0, columna.y, columna.w + 14.0, columna.h);
    ui.cortar(Some(corte));
    (ui.x, ui.y, ui.ancho) = (columna.x, columna.y - panel.bajado(), columna.w);
    match panel.pieza.and_then(|i| w.piezas.get(i)) {
        Some(p) => de_la_pieza(ui, w, p),
        None => del_widget(ui, w),
    }
    panel.marcar_bajada(ui, columna.y, columna.h, columna.x + columna.w + 5.0);
    (ui.x, ui.ancho) = (x0, ancho);
    let toda = Caja::nueva(0.0, 0.0, ui.l.ancho as f32, ui.l.alto as f32);
    ui.cortar(Some(toda));
}

/// El widget en grande, con la pieza elegida marcada.
fn tablero(panel: &mut PanelAjustes, ui: &mut Ui, w: &Widget, v: &Vista, sitio: Caja) {
    let s = ui.s;
    let c = ui.c(sitio.x, sitio.y, sitio.w, sitio.h);
    telon(ui.l, c, 12.0 * s, v.tema);
    ui.zona(c, Control::Tablero);
    let u = ((c.w - 48.0 * s) / w.ancho).min((c.h - 48.0 * s) / w.alto).min(1.8 * s);
    let (x, y) = ((c.x + (c.w - w.ancho * u) / 2.0).round(), (c.y + (c.h - w.alto * u) / 2.0).round());
    panel.tablero = (x, y, u);
    let datos = Datos::de_muestra(v.datos);
    let e = Escena { datos: &datos, tema: v.tema, textos: v.textos, mes: 0, bajada: 0, encima: None, de_muestra: true, con_fuentes: true };
    pintar_widget::pintar(ui.l, w, &e, x, y, u);
    if w.fondo == Relleno::Nada {
        ui.l.borde(Caja::nueva(x, y, w.ancho * u, w.alto * u), 4.0 * s, s.max(1.0), crate::lienzo::Color::nuevo(255, 255, 255, 60));
    }
    if w.piezas.is_empty() {
        let e = Estilo::normal(13.5 * s);
        ui.t.en_caja(
            ui.l,
            tr("Agrega piezas desde aquí abajo"),
            e,
            tema_de(w, v.tema, datos.musica.as_ref()).suave,
            Caja::nueva(x, y, w.ancho * u, w.alto * u),
            Alinear::Centro,
        );
    }
    let caja_de = |p: &Pieza| Caja::nueva(x + p.c.x * u, y + p.c.y * u, p.c.w * u, p.c.h * u);
    let blanco = crate::lienzo::Color::nuevo(255, 255, 255, 255);
    // En un widget claro, un marco blanco no se vería.
    let marca = if tema_de(w, v.tema, datos.musica.as_ref()).es_claro() { ui.tema.acento } else { blanco };
    for (i, p) in w.piezas.iter().enumerate() {
        let control = Control::Pieza(i);
        // Las muy delgadas se agrandan un poco, para poder tomarlas.
        let k = caja_de(p);
        let falta = ((12.0 * s - k.h) / 2.0).max(0.0);
        let zona = Caja::nueva(k.x, k.y - falta, k.w, k.h + 2.0 * falta);
        if ui.es_encima(&control) && panel.pieza != Some(i) {
            ui.l.borde(zona.hacia_adentro(-2.0 * s), 4.0 * s, 1.2 * s, marca.al(0.7));
        }
        ui.zona(zona, control);
    }
    if let Some((i, p)) = panel.pieza.and_then(|i| Some((i, w.piezas.get(i)?))) {
        let k = caja_de(p).hacia_adentro(-3.0 * s);
        // La elegida se puede tomar aunque tenga otra encima.
        ui.zona(k, Control::Pieza(i));
        ui.l.borde(k.hacia_adentro(-s), 4.0 * s, 3.4 * s, crate::lienzo::Color::nuevo(0, 0, 0, 70));
        ui.l.borde(k, 4.0 * s, 1.6 * s, marca);
        let esquina = (k.x + k.w, k.y + k.h);
        ui.l.disco(esquina, 6.5 * s, crate::lienzo::Color::nuevo(0, 0, 0, 90));
        ui.l.disco(esquina, 5.4 * s, blanco);
        ui.l.disco(esquina, 3.2 * s, ui.tema.acento);
        ui.zona(Caja::nueva(esquina.0 - 11.0 * s, esquina.1 - 11.0 * s, 22.0 * s, 22.0 * s), Control::Manija);
    }
}

fn medida<'a>(w: &Widget, p: Option<&Pieza>, m: Medida, texto: &'a str, unidad: &'a str) -> Fila<'a> {
    let (min, max, _) = rango(w, p, m);
    Fila::Deslizador { texto, valor: valor(w, p, m), min, max, unidad, control: Control::Medida(m) }
}

/// Lo que algunos datos necesitan saber: qué fecha se espera, de dónde se leen o de qué ciudad son.
fn de_los_datos(ui: &mut Ui, w: &Widget, piezas: &[Pieza]) {
    let dice = |clave: &str| piezas.iter().any(|p| p.dice.contains(clave));
    if dice("{faltan") {
        ui.tarjeta(&[Fila::Campo { texto: tr("Fecha que se espera (año-mes-día)"), valor: w.cuando.clone(), cual: CualTexto::Cuando, pista: "2027-01-01" }]);
    }
    if dice("{dato}") {
        let mut filas = vec![
            Fila::Campo {
                texto: tr("De dónde sale el dato"),
                valor: w.fuente.clone(),
                cual: CualTexto::Fuente,
                pista: tr("https://… o la ruta de un archivo"),
            },
            Fila::Campo { texto: tr("Qué parte tomar, si es JSON"), valor: w.ruta.clone(), cual: CualTexto::Ruta, pista: "rates.CLP" },
        ];
        if fuentes::es_de_internet(&w.fuente) {
            filas.push(medida(w, None, Medida::Cada, tr("Leerlo cada"), " min"));
        }
        ui.tarjeta(&filas);
    }
    if piezas.iter().any(|p| p.necesita().clima) {
        ui.tarjeta(&[ciudad(ui.a)]);
        nota_del_clima(ui);
    }
}

fn del_widget(ui: &mut Ui, w: &Widget) {
    de_los_datos(ui, w, &w.piezas);
    ui.tarjeta(&[
        medida(w, None, Medida::Tamano, tr("Tamaño"), " %"),
        medida(w, None, Medida::Ancho, tr("Ancho"), ""),
        medida(w, None, Medida::Alto, tr("Alto"), ""),
    ]);
    let n = match w.fondo {
        Relleno::Tema => 0,
        Relleno::Propio(_) => 1,
        Relleno::Portada => 2,
        Relleno::Nada => 3,
    };
    // Los colores de la portada se ofrecen solo si el widget muestra la música.
    let nombres =
        [tr("Del tema"), tr("Color [de fondo]"), tr("Portada"), tr("Sin fondo")].into_iter().enumerate().filter(|(i, _)| *i != 2 || w.necesita().musica);
    let opciones = nombres.map(|(i, t)| (t.to_string(), i == n, Control::FondoWidget(i as u8))).collect();
    let mut filas = vec![Fila::Opciones(tr("Fondo [del widget]"), opciones)];
    if let Relleno::Propio(c) = w.fondo {
        filas.push(Fila::Color { texto: tr("Color del fondo"), valor: Some(c), cual: CualColor::FondoWidget, automatico: None });
    }
    if n != 3 {
        filas.push(medida(w, None, Medida::Transparencia, tr("Transparencia"), " %"));
        filas.push(medida(w, None, Medida::Esquinas, tr("Esquinas"), ""));
        filas.push(Fila::Interruptor(tr("Borde fino"), w.borde, Control::Borde));
    }
    ui.tarjeta(&filas);
    ui.tarjeta(&[
        Fila::Color { texto: tr("Color principal"), valor: w.acento, cual: CualColor::AcentoWidget, automatico: Some(tr("El de la app")) },
        Fila::Letra(tr("Tipo de letra"), w.letra.clone(), CualLetra::Widget),
        Fila::Interruptor(tr("Encima de las ventanas"), w.encima, Control::Encima),
    ]);
    ui.nota(tr("Haz clic en una pieza del dibujo para cambiarla, moverla o agrandarla."));
}

fn de_la_pieza(ui: &mut Ui, w: &Widget, p: &Pieza) {
    let d = p.tipo.dato();
    let (x, y) = (ui.x, ui.y);
    // La flecha vuelve a lo del widget entero.
    ui.boton_icono(Icono::Volver, x - 8.0, y, 32.0, Control::Tablero);
    ui.icono(d.icono, x + 28.0, y + 8.0, 17.0, ui.tema.texto);
    ui.texto(d.nombre(), x + 54.0, y + 16.0, Estilo::fuerte(15.0), ui.tema.texto, ui.ancho - 166.0);
    for (i, (icono, control)) in
        [(Icono::AlFrente, Control::AlFrente), (Icono::Duplicar, Control::DuplicarPieza), (Icono::Papelera { llena: false }, Control::QuitarPieza)]
            .into_iter()
            .enumerate()
    {
        ui.boton_icono(icono, x + ui.ancho - 34.0 * (3 - i) as f32, y, 32.0, control);
    }
    ui.y += 42.0;

    let elegir = |lista: &[(&str, &str)]| {
        lista.iter().map(|(clave, nombre)| (tr(nombre).to_string(), p.dice == *clave, Control::DicePieza(clave.to_string()))).collect()
    };
    let parrafo = |texto, pista, datos| Fila::Parrafo { texto, valor: p.dice.clone(), cual: CualTexto::Dice, pista, datos };
    match d.dice {
        Dice::Nada => {}
        Dice::Texto => ui.tarjeta(&[parrafo(tr("Lo que dice"), tr("Escribe algo"), true)]),
        Dice::Nota => ui.tarjeta(&[parrafo(tr("La nota"), tr("Escribe algo"), false)]),
        Dice::Tareas => ui.tarjeta(&[parrafo(tr("Una tarea por línea"), tr("- Mi primera tarea"), false)]),
        Dice::Medida => ui.tarjeta(&[Fila::Opciones(tr("Qué mide"), elegir(&PARA_MEDIR))]),
        Dice::Historia => ui.tarjeta(&[Fila::Opciones(tr("Qué muestra"), elegir(&PARA_GRAFICO))]),
        Dice::Accion => {
            let lista = ACCIONES.iter().map(|a| (tr(a.1).to_string(), p.dice == a.0, Control::DicePieza(a.0.into()))).collect();
            ui.tarjeta(&[Fila::Opciones(tr("Qué hace"), lista)]);
        }
        Dice::Imagen => {
            let puesta = if p.dice.is_empty() || p.dice == "{caratula}" { String::new() } else { widgets::nombre_de(&p.dice) };
            let botones = Fila::Botones(vec![
                (tr("Elegir una foto…"), Some(Icono::Imagen), Control::Accion(Accion::ElegirImagen)),
                (tr("Portada de la música"), Some(Icono::Musica), Control::DicePieza("{caratula}".into())),
            ]);
            if puesta.is_empty() { ui.tarjeta(&[botones]) } else { ui.tarjeta(&[botones, Fila::Nota(&puesta)]) }
        }
        Dice::Accesos => {
            let lista = widgets::accesos(&p.dice);
            if !lista.is_empty() {
                let c = ui.c(ui.x, ui.y, ui.ancho, 38.0 * lista.len() as f32 + 8.0);
                ui.l.caja(c, 9.0 * ui.s, ui.tema.realce);
                for (i, a) in lista.iter().enumerate() {
                    let (x, y) = (ui.x, ui.y + 4.0 + 38.0 * i as f32);
                    match vistas::de_acceso(a, true, (26.0 * ui.s).round() as i32) {
                        Some(Some(imagen)) => ui.imagen(&imagen, x + 12.0, y + 6.0, 26.0),
                        Some(None) => pintar_widget::inicial(ui.l, ui.t, &a.nombre, ui.c(x + 12.0, y + 6.0, 26.0, 26.0), 0, ui.tema.acento),
                        None => {}
                    }
                    let propia = !a.imagen.is_empty();
                    ui.texto(&a.nombre, x + 48.0, y + 19.0, Estilo::normal(13.5), ui.tema.texto, ui.ancho - if propia { 154.0 } else { 122.0 });
                    let botones = [
                        (Icono::Quitar, Some(Control::QuitarAcceso(i))),
                        (Icono::Imagen, Some(Control::Accion(Accion::ImagenDeAcceso(i)))),
                        (Icono::Deshacer, propia.then_some(Control::SuImagenDeAcceso(i))),
                    ];
                    for (n, (icono, control)) in botones.into_iter().enumerate() {
                        if let Some(control) = control {
                            ui.boton_icono(icono, x + ui.ancho - 40.0 - 32.0 * n as f32, y + 4.0, 30.0, control);
                        }
                    }
                }
                ui.y += 38.0 * lista.len() as f32 + 18.0;
            }
            ui.tarjeta(&[
                Fila::Botones(vec![
                    (tr("App o archivo…"), Some(Icono::Mas), Control::Accion(Accion::AgregarAcceso)),
                    (tr("Carpeta…"), Some(Icono::Mas), Control::Accion(Accion::AgregarCarpeta)),
                ]),
                Fila::Campo { texto: tr("Agregar una página web"), valor: String::new(), cual: CualTexto::Pagina, pista: tr("Escríbela y aprieta Intro") },
            ]);
        }
    }
    de_los_datos(ui, w, std::slice::from_ref(p));

    let mut filas = Vec::new();
    if d.estilos.len() > 1 {
        filas.push(Fila::Opciones(
            tr("Estilo"),
            d.estilos.iter().enumerate().map(|(i, e)| (tr(e.1).to_string(), i == p.estilo as usize, Control::EstiloPieza(i as u8))).collect(),
        ));
    }
    if let Some((nombre, ..)) = d.tamano {
        filas.push(medida(w, Some(p), Medida::PiezaTamano, tr(nombre), ""));
    }
    if d.alinea {
        let lista = [(tr("Izquierda"), Alinear::Izquierda), (tr("Centro"), Alinear::Centro), (tr("Derecha"), Alinear::Derecha)];
        filas.push(Fila::Opciones(tr("Alinear"), lista.into_iter().map(|(t, a)| (t.to_string(), p.alinear == a, Control::AlinearPieza(a))).collect()));
    }
    if d.colorea {
        let n = match p.color {
            Tinta::Texto => 0,
            Tinta::Suave => 1,
            Tinta::Acento => 2,
            Tinta::Propia(_) => 3,
        };
        let lista = [tr("Normal [color]"), tr("Suave"), tr("Principal"), tr("Otro")]
            .iter()
            .enumerate()
            .map(|(i, t)| (t.to_string(), i == n, Control::TintaPieza(i as u8)))
            .collect();
        filas.push(Fila::Opciones(tr("Color"), lista));
        if let Tinta::Propia(c) = p.color {
            filas.push(Fila::Color { texto: tr("Elige el color"), valor: Some(c), cual: CualColor::Pieza, automatico: None });
        }
    }
    if !filas.is_empty() {
        ui.tarjeta(&filas);
    }
    ui.tarjeta(&[
        medida(w, Some(p), Medida::PiezaX, tr("Horizontal"), ""),
        medida(w, Some(p), Medida::PiezaY, tr("Vertical"), ""),
        medida(w, Some(p), Medida::PiezaAncho, tr("Ancho"), ""),
        medida(w, Some(p), Medida::PiezaAlto, tr("Alto"), ""),
    ]);
    ui.nota(tr("También puedes moverla con las flechas del teclado y quitarla con Supr."));
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn mueve_y_agranda_sin_salirse() {
        let mut w = Widget::en_blanco();
        colocar(&mut w, Pieza::nueva(Tipo::Reloj));
        let c = w.piezas[0].c;
        assert!(c.x >= 0.0 && c.y >= 0.0 && c.x + c.w <= w.ancho && c.y + c.h <= w.alto, "{c:?}");
        mover_pieza(&mut w, Some(0), c, 9000.0, 9000.0, false);
        assert!(w.piezas[0].c.x < w.ancho && w.piezas[0].c.y < w.alto, "siempre queda algo a la vista");
        mover_pieza(&mut w, Some(0), c, 2.0, 1.0, false);
        assert_eq!((w.piezas[0].c.x, w.piezas[0].c.y), (c.x, c.y), "se pega al centro");
        mover_pieza(&mut w, Some(0), c, -5000.0, -5000.0, true);
        assert_eq!((w.piezas[0].c.w, w.piezas[0].c.h), (4.0, 1.0));
        mover_pieza(&mut w, Some(8), c, 5.0, 5.0, false); // no existe: no pasa nada
    }

    #[test]
    fn las_piezas_siguen_al_widget() {
        let mut w = Widget::en_blanco();
        (w.ancho, w.alto) = (200.0, 100.0);
        // Una que llena, una a la izquierda, una al centro y una a la derecha.
        for c in [
            Caja::nueva(0.0, 0.0, 200.0, 100.0),
            Caja::nueva(10.0, 10.0, 40.0, 20.0),
            Caja::nueva(80.0, 40.0, 40.0, 20.0),
            Caja::nueva(150.0, 70.0, 40.0, 20.0),
        ] {
            w.piezas.push(Pieza { c, ..Pieza::nueva(Tipo::Texto) });
        }
        let cajas: Vec<Caja> = w.piezas.iter().map(|p| p.c).collect();
        let lugares = |w: &Widget| w.piezas.iter().map(|p| (p.c.x, p.c.w)).collect::<Vec<_>>();
        w.ancho = 300.0;
        estirar(&mut w, &cajas, (200.0, 100.0));
        assert_eq!(lugares(&w), [(0.0, 300.0), (10.0, 40.0), (130.0, 40.0), (250.0, 40.0)]);
        // Muy chico y de vuelta: nada se pierde en el camino.
        w.ancho = 60.0;
        estirar(&mut w, &cajas, (200.0, 100.0));
        assert!(w.piezas.iter().all(|p| p.c.x >= 0.0 && p.c.w >= 4.0));
        w.ancho = 200.0;
        estirar(&mut w, &cajas, (200.0, 100.0));
        assert_eq!(w.piezas.iter().map(|p| p.c).collect::<Vec<_>>(), cajas);
    }

    #[test]
    fn las_nuevas_caen_en_un_lugar_libre() {
        let chocan = |a: Caja, b: Caja| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
        let mut w = Widget::en_blanco();
        // El calendario no cabe y hace crecer el widget, y lo mismo pasa cuando ya no queda lugar.
        for tipo in [Tipo::Texto, Tipo::Barra, Tipo::Boton, Tipo::Texto, Tipo::Calendario, Tipo::Anillo] {
            colocar(&mut w, Pieza::nueva(tipo));
            let (p, otras) = w.piezas.split_last().unwrap();
            assert_eq!(p.c.w, Pieza::nueva(tipo).c.w);
            assert!(otras.iter().all(|o| !chocan(o.c, p.c)), "{tipo:?} {:?}", p.c);
            assert!(p.c.x >= 0.0 && p.c.y >= 0.0 && p.c.x + p.c.w <= w.ancho && p.c.y + p.c.h <= w.alto);
        }
        for _ in 0..40 {
            colocar(&mut w, Pieza::nueva(Tipo::Calendario));
        }
        assert!(w.alto <= 600.0 && w.ancho <= 800.0, "{} {}", w.ancho, w.alto);
    }

    #[test]
    fn las_medidas_quedan_en_su_rango() {
        let mut w = Widget::en_blanco();
        w.piezas.push(Pieza::nueva(Tipo::Anillo));
        for m in [Medida::Tamano, Medida::Ancho, Medida::Alto, Medida::Esquinas, Medida::Cada, Medida::PiezaX, Medida::PiezaAlto, Medida::PiezaTamano] {
            for parte in [0.0, 0.5, 1.0] {
                poner_medida(&mut w, Some(0), m, parte);
                let (min, max, _) = rango(&w, w.piezas.first(), m);
                let v = valor(&w, w.piezas.first(), m);
                assert!(v >= min - 0.01 && v <= max + 0.01, "{m:?} {v}");
            }
        }
    }
}
