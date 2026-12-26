// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Saca los íconos de los programas y los convierte en imágenes listas para dibujar.

use crate::apps::de_la_lista;
use crate::imagenes;
use crate::internet::es_web;
use crate::lienzo::{Caja, Color, Imagen, Lienzo};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GdiFlush, GetDIBits, GetObjectW, HBITMAP};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6432KEY, RRF_SUBKEY_WOW6464KEY, RegGetValueW};
use windows::Win32::UI::Shell::{
    ASSOCF_IS_PROTOCOL, ASSOCSTR_EXECUTABLE, AssocQueryStringW, ExtractIconExW, IShellItemImageFactory, SHCreateItemFromParsingName, SHDefExtractIconW,
    SHGSI_ICONLOCATION, SHGetStockIconInfo, SHSTOCKICONID, SHSTOCKICONINFO, SIIGBF, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, SIIGBF_THUMBNAILONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DI_NORMAL, DestroyIcon, DrawIconEx, GetIconInfo, HICON, ICONINFO, IDI_APPLICATION, LoadIconW, PrivateExtractIconsW,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

/// El mejor ícono que se encuentre para una app, en el tamaño pedido.
/// `candidatos` son rutas de .exe, accesos directos, enlaces o apps de la Tienda, en orden de preferencia.
pub fn de_app(candidatos: &[&str], lado: i32) -> Option<Imagen> {
    buscar(candidatos).map(|i| vestir(&i, lado, lado))
}

/// Lo mismo, tal como viene.
pub fn buscar(candidatos: &[&str]) -> Option<Imagen> {
    candidatos.iter().filter(|c| !c.is_empty()).find_map(|c| {
        if es_enlace(c) {
            return de_enlace(c);
        }
        let es_programa = c.to_lowercase().ends_with(".exe");
        es_programa.then(|| de_programa(c, 256)).flatten().or_else(|| de_windows(c))
    })
}

/// Una dirección como "https://…" o "steam://…". Las de `shell:` no: son carpetas y apps de Windows.
pub fn es_enlace(que: &str) -> bool {
    que.contains("://") && !que.starts_with("shell:")
}

/// Un enlace lleva el ícono del juego de Steam que abre, el que tenga en el menú Inicio o, si no, el del
/// programa que lo abre.
fn de_enlace(enlace: &str) -> Option<Imagen> {
    let juego = ["steam://rungameid/", "steam://run/"].iter().find_map(|p| enlace.strip_prefix(p));
    let numero = juego.map(|j| j.chars().take_while(char::is_ascii_digit).collect::<String>());
    let de_steam = numero.and_then(|n| icono_de_steam(&n)).and_then(|ruta| buscar(&[&ruta]));
    // El de una página sería una hoja en blanco: ahí es mejor el del navegador.
    let de_inicio = || if es_web(enlace) { None } else { de_windows(&de_la_lista(enlace)) };
    if let Some(i) = de_steam.or_else(de_inicio) {
        return Some(i);
    }
    let protocolo = HSTRING::from(enlace.split(':').next()?);
    let mut letras = [0u16; 520];
    let mut largo = letras.len() as u32;
    unsafe { AssocQueryStringW(ASSOCF_IS_PROTOCOL, ASSOCSTR_EXECUTABLE, &protocolo, None, Some(PWSTR(letras.as_mut_ptr())), &mut largo) }.ok().ok()?;
    let programa = String::from_utf16_lossy(&letras[..(largo as usize).saturating_sub(1)]);
    // Las apps de la Tienda responden con un programa de Windows que no es el suyo.
    let es_suyo = !programa.is_empty() && !programa.to_lowercase().ends_with("\\openwith.exe") && !programa.starts_with('@');
    es_suyo.then(|| buscar(&[&programa])).flatten()
}

/// Steam anota el ícono de cada juego en la lista de programas instalados.
fn icono_de_steam(numero: &str) -> Option<String> {
    let clave = HSTRING::from(format!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steam App {numero}"));
    [RRF_SUBKEY_WOW6464KEY, RRF_SUBKEY_WOW6432KEY].into_iter().find_map(|vista| {
        let mut letras = [0u16; 520];
        let mut bytes = size_of_val(&letras) as u32;
        let r = unsafe {
            RegGetValueW(HKEY_LOCAL_MACHINE, &clave, w!("DisplayIcon"), RRF_RT_REG_SZ | vista, None, Some(letras.as_mut_ptr().cast()), Some(&mut bytes))
        };
        r.ok().ok()?;
        Some(String::from_utf16_lossy(&letras[..(bytes as usize / 2).saturating_sub(1)])).filter(|t| !t.is_empty())
    })
}

/// Una de las imágenes que Windows usa para lo suyo, como la papelera.
pub fn de_sistema(cual: SHSTOCKICONID) -> Option<Imagen> {
    let mut info = SHSTOCKICONINFO { cbSize: size_of::<SHSTOCKICONINFO>() as u32, ..Default::default() };
    let mut icono = HICON::default();
    unsafe {
        SHGetStockIconInfo(cual, SHGSI_ICONLOCATION, &mut info).ok()?;
        SHDefExtractIconW(PCWSTR(info.szPath.as_ptr()), info.iIcon, 0, Some(&mut icono), None, 256).ok().ok()?;
        if icono.is_invalid() {
            return None;
        }
        let imagen = de_icono(icono);
        let _ = DestroyIcon(icono);
        imagen
    }
}

/// La imagen que alguien eligió para una app: una foto, un ícono o el de otro programa.
pub fn elegida(ruta: &str, lado: i32) -> Option<Imagen> {
    let minusculas = ruta.to_lowercase();
    if [".exe", ".lnk", ".dll"].iter().any(|e| minusculas.ends_with(e)) {
        return de_app(&[ruta], lado);
    }
    imagenes::de_foto(ruta).map(|i| lamina(&i, lado))
}

// ---- Dejarlas listas ----

/// Los íconos que miden menos que esta parte del lugar que les toca van sobre una placa.
const MUY_CHICO: f32 = 0.55;

/// Deja una imagen lista como ícono de `lado` puntos.
///
/// `normal` es el tamaño con que se ve casi siempre: si después crece al pasar el mouse, no cambia de
/// forma. Con 0 nunca lleva placa.
pub fn vestir(i: &Imagen, lado: i32, normal: i32) -> Imagen {
    let i = sin_aire(i);
    let natural = detalle(&i);
    if natural >= normal as f32 * MUY_CHICO {
        return if i.ancho == i.alto && llena(&i) { redondeada(&i, lado) } else { centrar(&i, lado, 1.0) };
    }
    // Agrandarlo tanto lo dejaría borroso: va al doble de su tamaño, como mucho, al centro de una placa.
    let parte = natural * 2.0 / normal as f32;
    match orilla(&i) {
        Some(color) => en_placa(&i, lado, parte.min(0.86), color),
        None => en_placa(&i, lado, parte.min(0.62), placa_para(&i).unwrap_or(PLACA)),
    }
}

/// Cuánto se redondean las esquinas de una lámina, según su lado.
const REDONDO: f32 = 0.23;
pub const PLACA: Color = Color::nuevo(240, 241, 246, 255);
const PLACA_OSCURA: Color = Color::nuevo(38, 39, 47, 255);

/// Una foto o el logo de una página. Los que llenan su cuadrado llevan las esquinas redondeadas, como
/// los de las apps. Los demás ya tienen su propia forma.
pub fn lamina(i: &Imagen, lado: i32) -> Imagen {
    if (i.ancho.min(i.alto) as f32) < lado as f32 * MUY_CHICO {
        return vestir(i, lado, lado);
    }
    if llena(i) {
        return redondeada(i, lado);
    }
    match placa_para(i) {
        Some(color) => en_placa(&sin_aire(i), lado, 0.68, color),
        None => vestir(i, lado, lado),
    }
}

fn redondeada(i: &Imagen, lado: i32) -> Imagen {
    let Ok(mut l) = Lienzo::nuevo(lado, lado) else { return i.cubrir(lado, lado) };
    l.llenar(0);
    l.imagen_redonda(0, 0, &i.cubrir(lado, lado), REDONDO * lado as f32);
    l.como_imagen()
}

fn en_placa(i: &Imagen, lado: i32, parte: f32, color: Color) -> Imagen {
    let Ok(mut l) = Lienzo::nuevo(lado, lado) else { return centrar(i, lado, 1.0) };
    l.llenar(0);
    l.caja(Caja::nueva(0.0, 0.0, lado as f32, lado as f32), REDONDO * lado as f32, color);
    l.imagen(0, 0, &centrar(i, lado, parte));
    l.como_imagen()
}

/// Si ocupa todo su cuadrado, aunque le falten las puntas de las esquinas.
fn llena(i: &Imagen) -> bool {
    let visibles = i.px.iter().filter(|p| **p >> 24 > 200).count();
    visibles * 100 >= i.px.len() * 97
}

/// El color parejo que rodea a una imagen que llena su cuadrado. Una placa de ese color la continúa, y no
/// se nota dónde termina una y empieza la otra.
fn orilla(i: &Imagen) -> Option<Color> {
    let (w, h, hacia_adentro) = (i.ancho, i.alto, i32::from(i.ancho > 24));
    if !llena(i) || w.min(h) < 8 {
        return None;
    }
    let en_orilla = |n: &i32| {
        let (x, y) = (n % w, n / w);
        x.min(w - 1 - x).min(y).min(h - 1 - y) == hacia_adentro
    };
    let puntos: Vec<u32> = (0..w * h).filter(en_orilla).map(|n| i.px[n as usize]).filter(|p| p >> 24 > 200).collect();
    let canal = |p: u32, c: u32| (p >> c & 255) * 255 / (p >> 24);
    let [r, g, b] = [16, 8, 0].map(|c| puntos.iter().map(|p| canal(*p, c)).sum::<u32>() / puntos.len().max(1) as u32);
    let parecido = |p: &&u32| [(16, r), (8, g), (0, b)].iter().all(|(c, v)| canal(**p, *c).abs_diff(*v) < 28);
    let parejos = puntos.iter().filter(parecido).count();
    (parejos * 100 > puntos.len() * 92).then(|| Color::nuevo(r as u8, g as u8, b as u8, 255))
}

/// Un logo casi negro se pierde en un fondo oscuro, y uno blanco en uno claro. Con esta placa se
/// distingue en cualquiera.
pub fn placa_para(i: &Imagen) -> Option<Color> {
    let (mut oscuro, mut claro, mut todo) = (0.0, 0.0, 0.0);
    for p in i.px.iter().filter(|p| **p >> 24 != 0) {
        let a = (p >> 24) as f32;
        let c = |i: u32| ((p >> i & 255) as f32 / a).powi(2);
        // Cuánta luz da: para el ojo, el azul da muy poca y el verde mucha.
        let luz = 0.21 * c(16) + 0.72 * c(8) + 0.07 * c(0);
        todo += a;
        oscuro += if luz < 0.07 { a } else { 0.0 };
        claro += if luz > 0.7 { a } else { 0.0 };
    }
    let pasa = |parte: f32, de: f32| parte > todo * de;
    if pasa(oscuro, 0.28) && !pasa(claro, 0.08) {
        Some(PLACA)
    } else if pasa(claro, 0.92) {
        Some(PLACA_OSCURA)
    } else {
        None
    }
}

/// Algunos íconos vienen chicos al centro de una imagen casi vacía, y se verían diminutos. A otros, además,
/// Windows les dibuja un marco delgado alrededor.
fn sin_aire(i: &Imagen) -> Imagen {
    const POCO: f32 = 0.62;
    let mayor = i.ancho.max(i.alto) as f32;
    let (x, y, w, h) = i.contenido();
    if (w.max(h) as f32) < mayor * POCO {
        return i.recortar(x, y, w, h);
    }
    let grosor = (mayor / 48.0).ceil() as i32;
    let (dw, dh) = (w - grosor * 2, h - grosor * 2);
    if dw < 24 || dh < 24 {
        return i.clone();
    }
    let dentro = i.recortar(x + grosor, y + grosor, dw, dh);
    let (x, y, w, h) = dentro.contenido();
    // Entre el ícono y el marco no tiene que haber nada, por ningún lado.
    let suelto = w > 0 && h > 0 && x > 1 && y > 1 && x + w < dw - 1 && y + h < dh - 1;
    if suelto && (w.max(h) as f32) < mayor * POCO { dentro.recortar(x, y, w, h) } else { i.clone() }
}

/// Cuánto mide de verdad un ícono. Chrome, por ejemplo, entrega ya agrandados los de algunas páginas, y
/// se verían borrosos. Se nota en que ningún borde es nítido: el color cambia de a poco entre puntos
/// vecinos, y mientras más lo agrandaron, más de a poco.
fn detalle(i: &Imagen) -> f32 {
    const BORROSO: std::ops::Range<u32> = 16..100; // con menos es un color parejo, que se ve bien igual
    let salto = |a: u32, b: u32| (0..4).map(|c| (a >> (c * 8) & 255).abs_diff(b >> (c * 8) & 255)).max().unwrap_or(0);
    let ancho = i.ancho as usize;
    let al_lado = i.px.chunks_exact(ancho).flat_map(|f| f.windows(2)).map(|p| salto(p[0], p[1]));
    let abajo = i.px.iter().zip(&i.px[ancho..]).map(|(a, b)| salto(*a, *b));
    let mayor = al_lado.chain(abajo).max().unwrap_or(255);
    let lado = i.ancho.max(i.alto) as f32;
    if BORROSO.contains(&mayor) { lado * mayor as f32 / 255.0 } else { lado }
}

/// La imagen entera al centro de un cuadrado, ocupando esa parte de él.
pub fn centrar(i: &Imagen, lado: i32, parte: f32) -> Imagen {
    let mayor = i.ancho.max(i.alto) as f32;
    let medida = |n: i32| ((n as f32 / mayor * lado as f32 * parte).round() as i32).clamp(1, lado);
    let (w, h) = (medida(i.ancho), medida(i.alto));
    let justa = i.cubrir(w, h);
    if (w, h) == (lado, lado) {
        return justa;
    }
    let (x, y) = ((lado - w) / 2, (lado - h) / 2);
    let mut px = vec![0u32; (lado * lado) as usize];
    for fila in 0..h {
        let desde = ((y + fila) * lado + x) as usize;
        px[desde..desde + w as usize].copy_from_slice(&justa.px[(fila * w) as usize..][..w as usize]);
    }
    Imagen { ancho: lado, alto: lado, px }
}

// ---- De dónde salen ----

/// Directo del .exe, que es lo más liviano. Conviene pedirlo en grande y después achicarlo con cuidado.
pub fn de_programa(ruta: &str, lado: i32) -> Option<Imagen> {
    let mut nombre = [0u16; 260];
    let letras: Vec<u16> = ruta.encode_utf16().collect();
    if letras.len() >= nombre.len() {
        return None;
    }
    nombre[..letras.len()].copy_from_slice(&letras);
    let mut icono = [HICON::default()];
    unsafe {
        let cuantos = PrivateExtractIconsW(&nombre, 0, lado, lado, Some(&mut icono), None, 0);
        if cuantos == 0 || cuantos == u32::MAX || icono[0].is_invalid() {
            return None;
        }
        let imagen = de_icono(icono[0]);
        let _ = DestroyIcon(icono[0]);
        imagen
    }
}

/// Hay programas que no traen ninguno, y Windows les pone uno cualquiera.
pub fn trae_icono(programa: &str) -> bool {
    unsafe { ExtractIconExW(&HSTRING::from(programa), -1, None, None, 0) > 0 }
}

/// Si es el que Windows les pone a las ventanas que no eligieron uno.
pub fn es_uno_cualquiera(i: &Imagen) -> bool {
    let cualquiera = unsafe { LoadIconW(None, IDI_APPLICATION) }.ok().and_then(de_icono);
    cualquiera.is_some_and(|c| se_parecen(&c, i))
}

/// Si dos íconos muestran lo mismo, aunque uno sea más grande, tenga otro margen o lleve un adorno en una
/// esquina, como el del perfil en Chrome.
pub fn se_parecen(a: &Imagen, b: &Imagen) -> bool {
    let [a, b] = [a, b].map(|i| {
        let (x, y, w, h) = i.contenido();
        centrar(&i.recortar(x, y, w, h), 16, 1.0)
    });
    let canal = |p: u32, c: u32| p >> (c * 8) & 255;
    let puntos = || a.px.iter().zip(&b.px);
    let distinto: u32 = puntos().map(|(p, q)| (0..4).map(|c| canal(*p, c).abs_diff(canal(*q, c))).max().unwrap_or(0)).sum();
    let visible: u32 = puntos().map(|(p, q)| (p >> 24).max(q >> 24)).sum();
    distinto * 100 < visible * 35
}

/// Se lo pide a Windows. Sirve para las apps de la Tienda y los accesos directos.
fn de_windows(que: &str) -> Option<Imagen> {
    pedir(que, 256, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
}

/// La miniatura que muestra el Explorador para un video o una foto.
pub fn miniatura(ruta: &str, lado: i32) -> Option<Imagen> {
    pedir(ruta, lado, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK)
}

fn pedir(que: &str, lado: i32, como: SIIGBF) -> Option<Imagen> {
    unsafe {
        let fabrica: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(que), None).ok()?;
        let mapa = fabrica.GetImage(SIZE { cx: lado, cy: lado }, como).ok()?;
        let imagen = de_mapa(mapa);
        let _ = DeleteObject(mapa.into());
        imagen
    }
}

fn de_mapa(mapa: HBITMAP) -> Option<Imagen> {
    unsafe {
        let mut medidas = BITMAP::default();
        GetObjectW(mapa.into(), size_of::<BITMAP>() as i32, Some((&raw mut medidas).cast()));
        let (ancho, alto) = (medidas.bmWidth, medidas.bmHeight.abs());
        if ancho <= 0 || alto <= 0 || ancho > 4096 || alto > 4096 {
            return None;
        }
        let lector = Lienzo::nuevo(1, 1).ok()?;
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: ancho,
                biHeight: -alto,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut px = vec![0u32; (ancho * alto) as usize];
        let filas = GetDIBits(lector.dc(), mapa, 0, alto as u32, Some(px.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
        // Una imagen vacía es que no había ícono: mejor probar con otro candidato.
        (filas != 0 && px.iter().any(|p| *p != 0)).then(|| Imagen { ancho, alto, px: preparar(px) })
    }
}

/// Deja los colores multiplicados por su opacidad, si todavía no lo estaban.
fn preparar(mut px: Vec<u32>) -> Vec<u32> {
    if px.iter().all(|p| p >> 24 == 0) {
        px.iter_mut().for_each(|p| *p |= 0xFF00_0000); // no trae transparencia: es opaca
        return px;
    }
    let sin_multiplicar = px.iter().any(|p| (0..3).any(|i| (p >> (i * 8) & 255) > p >> 24));
    if sin_multiplicar {
        for p in &mut px {
            let a = *p >> 24;
            let c = |i: u32| (((*p >> i & 255) * a + 127) / 255) << i;
            *p = a << 24 | c(16) | c(8) | c(0);
        }
    }
    px
}

/// Convierte un ícono en una imagen con transparencia.
///
/// Los íconos antiguos no traen transparencia por punto. Dibujándolos sobre negro y sobre
/// blanco, la diferencia entre ambos dice cuánto se ve el fondo en cada punto.
pub fn de_icono(icono: HICON) -> Option<Imagen> {
    let lado = lado_natural(icono);
    let mut negro = Lienzo::nuevo(lado, lado).ok()?;
    let mut blanco = Lienzo::nuevo(lado, lado).ok()?;
    negro.llenar(0);
    blanco.llenar(0x00FF_FFFF);
    unsafe {
        DrawIconEx(negro.dc(), 0, 0, icono, lado, lado, 0, None, DI_NORMAL).ok()?;
        DrawIconEx(blanco.dc(), 0, 0, icono, lado, lado, 0, None, DI_NORMAL).ok()?;
        let _ = GdiFlush();
    }
    let px = negro
        .pixeles()
        .iter()
        .zip(blanco.pixeles().iter())
        .map(|(&n, &b)| {
            let canal = |v: u32, i: u32| v >> i & 255;
            let diferencia = (0..3).map(|i| canal(b, i * 8).saturating_sub(canal(n, i * 8))).max().unwrap_or(0);
            let alfa = 255 - diferencia;
            let c = |i: u32| canal(n, i).min(alfa) << i;
            alfa << 24 | c(16) | c(8) | c(0)
        })
        .collect();
    Some(Imagen { ancho: lado, alto: lado, px })
}

/// Tamaño con que fue creado el ícono.
fn lado_natural(icono: HICON) -> i32 {
    unsafe {
        let mut partes = ICONINFO::default();
        if GetIconInfo(icono, &mut partes).is_err() {
            return 32;
        }
        let cual = if partes.hbmColor.is_invalid() { partes.hbmMask } else { partes.hbmColor };
        let mut medidas = BITMAP::default();
        GetObjectW(cual.into(), size_of::<BITMAP>() as i32, Some((&raw mut medidas).cast()));
        let _ = DeleteObject(partes.hbmColor.into());
        let _ = DeleteObject(partes.hbmMask.into());
        if medidas.bmWidth > 0 { medidas.bmWidth.min(256) } else { 32 }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::IDI_INFORMATION;

    #[test]
    fn el_icono_conserva_su_transparencia() {
        let img = de_icono(unsafe { LoadIconW(None, IDI_INFORMATION) }.unwrap()).unwrap();
        let opacos = img.px.iter().filter(|p| **p >> 24 > 200).count();
        let vacios = img.px.iter().filter(|p| **p == 0).count();
        assert!(opacos * 5 > img.px.len(), "se ve el dibujo ({opacos})");
        assert!(vacios > 50, "las esquinas quedan transparentes ({vacios})");
        // Ningún color puede superar su propia opacidad, tampoco al cambiar de tamaño.
        for i in [&img, &img.a_lado(16), &img.a_lado(24), &img.a_lado(80)] {
            assert_eq!(i.px.len(), (i.ancho * i.alto) as usize);
            assert!(i.px.iter().all(|p| (0..3).all(|c| (p >> (c * 8) & 255) <= p >> 24)));
        }
    }

    /// Un cuadrado de color de `lado`, al centro de una imagen transparente de `total`.
    fn cuadrado(total: i32, lado: i32) -> Imagen {
        let desde = (total - lado) / 2;
        let dentro = |n: i32| n >= desde && n < desde + lado;
        let px = (0..total * total).map(|i| if dentro(i % total) && dentro(i / total) { 0xFF20_60E0 } else { 0 }).collect();
        Imagen { ancho: total, alto: total, px }
    }

    fn punto(i: &Imagen, x: i32, y: i32) -> u32 {
        i.px[(y * i.ancho + x) as usize]
    }

    /// Un disco de un color parejo que toca los cuatro lados.
    fn disco(lado: i32, color: u32) -> Imagen {
        let c = lado as f32 / 2.0;
        let dentro = |n: i32| ((n % lado) as f32 + 0.5 - c).hypot((n / lado) as f32 + 0.5 - c) <= c;
        Imagen { ancho: lado, alto: lado, px: (0..lado * lado).map(|n| if dentro(n) { color } else { 0 }).collect() }
    }

    #[test]
    fn quita_el_aire_de_sobra() {
        // Uno de 48 perdido en 256 queda llenando su lugar.
        let i = vestir(&cuadrado(256, 48), 56, 56);
        assert_eq!((i.ancho, i.alto), (56, 56));
        assert_eq!((punto(&i, 28, 0), punto(&i, 0, 28)), (0xFF20_60E0, 0xFF20_60E0));
        // También si Windows le puso un marco alrededor.
        let mut con_marco = cuadrado(256, 48);
        for n in 0..256 {
            for p in [n, 255 * 256 + n, n * 256, n * 256 + 255] {
                con_marco.px[p as usize] = 0x6040_4040;
            }
        }
        assert_eq!(vestir(&con_marco, 56, 56), i);
        // Pero no si el marco es parte del dibujo: aquí adentro hay algo que lo toca.
        for y in 0..256 {
            con_marco.px[y * 256 + 128] = 0xFF20_60E0;
        }
        assert_eq!(sin_aire(&con_marco), con_marco);
        // Con un margen normal no se toca.
        let i = vestir(&cuadrado(256, 200), 56, 56);
        assert_eq!(punto(&i, 1, 1), 0);
        assert_eq!(punto(&i, 28, 28), 0xFF20_60E0);
    }

    #[test]
    fn los_diminutos_van_en_una_placa() {
        const AZUL: u32 = 0xFF20_60E0;
        let i = vestir(&disco(16, AZUL), 56, 56);
        assert_eq!(punto(&i, 28, 28), AZUL, "el ícono, al centro");
        assert_eq!(punto(&i, 28, 5), 0xFFF0_F1F6, "la placa, alrededor");
        assert_eq!(punto(&i, 0, 0), 0, "con las esquinas redondas");
        // Al crecer con el mouse sigue igual, solo que más grande.
        let grande = vestir(&disco(16, AZUL), 112, 56);
        assert_eq!((punto(&grande, 56, 56), punto(&grande, 56, 10)), (AZUL, 0xFFF0_F1F6));
        // A uno de 32 le basta con agrandarse.
        assert_eq!((punto(&vestir(&disco(32, AZUL), 56, 56), 28, 5), punto(&vestir(&disco(32, AZUL), 56, 56), 3, 3)), (AZUL, 0));
        // Si llena su cuadrado de un color parejo, la placa lo continúa.
        let i = vestir(&cuadrado(16, 16), 56, 56);
        assert_eq!((punto(&i, 28, 28), punto(&i, 28, 2), punto(&i, 2, 28), punto(&i, 0, 0)), (AZUL, AZUL, AZUL, 0));
        // Y si es blanco, va sobre una oscura.
        assert_eq!(punto(&vestir(&disco(16, 0xFFFF_FFFF), 56, 56), 28, 4), 0xFF26_272F);
    }

    #[test]
    fn sabe_si_dos_iconos_son_el_mismo() {
        let azul = disco(64, 0xFF20_60E0);
        // Más grande, con más margen o con un adorno en una esquina, sigue siendo el mismo.
        let mut con_margen = cuadrado(256, 0);
        let mayor = azul.cubrir(160, 160);
        for y in 0..160 {
            con_margen.px[(y + 48) * 256 + 48..][..160].copy_from_slice(&mayor.px[y * 160..][..160]);
        }
        let mut con_adorno = azul.clone();
        for n in (0..64 * 64).filter(|n| (n % 64 - 48i32).pow(2) + (n / 64 - 16i32).pow(2) < 12 * 12) {
            con_adorno.px[n as usize] = 0xFF10_7040;
        }
        assert!(se_parecen(&azul, &con_margen) && se_parecen(&azul, &con_adorno));
        // De otro color o con otra forma, no.
        assert!(!se_parecen(&azul, &disco(64, 0xFFE0_4020)));
        assert!(!se_parecen(&azul, &de_icono(unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap()).unwrap()));
        assert!(es_uno_cualquiera(&de_icono(unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap()).unwrap()));
    }

    #[test]
    fn los_cuadrados_llevan_las_esquinas_redondas() {
        // Igual que los de las demás apps, aunque el suyo no las traiga.
        let i = vestir(&cuadrado(256, 256), 80, 80);
        assert_eq!((punto(&i, 0, 0), punto(&i, 2, 2), punto(&i, 40, 0), punto(&i, 79, 40)), (0, 0, 0xFF20_60E0, 0xFF20_60E0));
        // Los que tienen otra forma quedan como son.
        assert_eq!(punto(&vestir(&disco(256, 0xFF20_60E0), 80, 80), 0, 0), 0);
        let casi = vestir(&cuadrado(256, 236), 80, 80);
        assert_eq!((punto(&casi, 40, 0), punto(&casi, 5, 5)), (0, 0xFF20_60E0));
    }

    #[test]
    fn aguanta_imagenes_de_cualquier_medida() {
        let medidas = [1, 2, 3, 8, 9, 25, 60, 64];
        for (ancho, alto) in medidas.into_iter().flat_map(|a| medidas.map(|b| (a, b))) {
            for color in [0, 0xFF10_1010, 0xFFFF_FFFF, 0x0101_0101, 0xC820_6080] {
                let i = Imagen { ancho, alto, px: vec![color; (ancho * alto) as usize] };
                for lado in [1, 2, 16, 40] {
                    for r in [vestir(&i, lado, lado), vestir(&i, lado, 0), vestir(&i, lado, 96), lamina(&i, lado)] {
                        assert_eq!((r.ancho, r.alto, r.px.len()), (lado, lado, (lado * lado) as usize), "{ancho}x{alto} en {lado}");
                    }
                }
                assert!(se_parecen(&i, &i) || color >> 24 == 0);
            }
        }
    }

    #[test]
    fn los_logos_se_distinguen_de_cualquier_fondo() {
        // Uno casi negro o azul marino, en una placa clara. Uno blanco, en una oscura. Uno de color, tal cual.
        assert_eq!(punto(&lamina(&disco(180, 0xFF20_2020), 96), 48, 4), 0xFFF0_F1F6);
        assert_eq!(punto(&lamina(&disco(180, 0xFF03_3D7A), 96), 48, 4), 0xFFF0_F1F6);
        assert_eq!(punto(&lamina(&disco(180, 0xFFFF_0033), 96), 48, 4), 0xFFFF_0033);
        assert_eq!(punto(&lamina(&disco(180, 0xFFFF_FFFF), 96), 48, 4), 0xFF26_272F);
        assert_eq!(punto(&lamina(&disco(180, 0xFFE0_2020), 96), 48, 4), 0xFFE0_2020);
        // Si adentro tiene algo blanco, como el de TikTok, ya se distingue solo.
        let mut con_blanco = disco(180, 0xFF10_1010);
        con_blanco.px.iter_mut().skip(180 * 80).take(180 * 24).filter(|p| **p != 0).for_each(|p| *p = 0xFFFF_FFFF);
        assert_eq!(punto(&lamina(&con_blanco, 96), 48, 4), 0xFF10_1010);
        // Uno que llena su cuadrado casi por completo también se redondea.
        let mut lleno = cuadrado(180, 180);
        lleno.px[..6].fill(0);
        assert_eq!((punto(&lamina(&lleno, 96), 2, 2), punto(&lamina(&lleno, 96), 48, 0)), (0, 0xFF20_60E0));
    }

    #[test]
    fn reconoce_los_que_vienen_agrandados() {
        // Con el borde suave, como cualquier ícono.
        let disco = |lado: i32| {
            let (c, r) = (lado as f32 / 2.0, lado as f32 * 0.45);
            let alfa = |p: i32| (r + 0.5 - ((p % lado) as f32 + 0.5 - c).hypot((p / lado) as f32 + 0.5 - c)).clamp(0.0, 1.0);
            let px = (0..lado * lado).map(|p| (255.0 * alfa(p)) as u32).map(|a| a << 24 | ((a / 2) << 16) | (a / 4)).collect();
            Imagen { ancho: lado, alto: lado, px }
        };
        assert_eq!((detalle(&disco(16)), detalle(&disco(64)), detalle(&disco(256))), (16.0, 64.0, 256.0));
        let agrandado = disco(16).cubrir(64, 64);
        assert!((14.0..26.0).contains(&detalle(&agrandado)), "mide 64, pero su detalle es de uno de 16: {}", detalle(&agrandado));
        // Por eso va sobre una placa, y el de 64 de verdad no.
        let en_una_placa = |i: &Imagen| vestir(i, 48, 48).px[3 * 48 + 24] == 0xFFF0_F1F6;
        assert!(en_una_placa(&agrandado) && !en_una_placa(&disco(64)));
    }

    #[test]
    fn las_fotos_quedan_redondeadas() {
        let foto = Imagen { ancho: 300, alto: 200, px: vec![0xFF80_4020; 60_000] };
        let i = lamina(&foto, 64);
        assert_eq!((i.ancho, i.alto, i.px[0], i.px[32 * 64 + 32]), (64, 64, 0, 0xFF80_4020));
    }

    #[test]
    fn reconoce_los_enlaces() {
        assert!(es_enlace("https://www.youtube.com") && es_enlace("steam://rungameid/730"));
        assert!(!es_enlace("C:\\Windows\\explorer.exe") && !es_enlace("shell:AppsFolder\\Chrome") && !es_enlace("shell:AppsFolder\\steam://rungameid/730"));
    }

    #[test]
    fn multiplica_solo_si_hace_falta() {
        assert_eq!(preparar(vec![0x80FF_FFFF, 0]), [0x8080_8080, 0]);
        assert_eq!(preparar(vec![0x8040_4040, 0]), [0x8040_4040, 0]);
        assert_eq!(preparar(vec![0x0011_2233]), [0xFF11_2233]);
    }
}
