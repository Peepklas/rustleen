// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Abre fotos y vistas previas con los decodificadores del propio Windows.

use crate::archivos;
use crate::iconos;
use crate::lienzo::Imagen;
use crate::svg;
use windows::Win32::Foundation::{E_FAIL, E_OUTOFMEMORY, GENERIC_READ};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppPBGRA, IWICBitmapDecoder, IWICBitmapFrameDecode, IWICBitmapSource,
    IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapEncoderNoCache, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear, PropVariantToUInt16WithDefault};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, STREAM_SEEK_END, STREAM_SEEK_SET};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{HSTRING, Interface, Result, w};

/// Las fotos se achican al abrirlas: basta con esto para las vistas previas y para sacar colores.
const TOPE: u32 = 640;
/// Un archivo muy chico puede decir que mide millones de puntos por lado, y abrirlo ocuparía al equipo un buen rato.
/// Ningún logo ni portada necesita tantos.
const PUNTOS_DE_BYTES: u64 = 50_000_000;
/// Las fotos propias sí pueden ser enormes: los celulares ya sacan de 200 millones.
const PUNTOS_DE_FOTO: u64 = 1_000_000_000;
/// Lo más que puede pesar un dibujo en SVG.
const PESO_DE_SVG: u64 = 8 << 20;

pub fn de_bytes(datos: &[u8]) -> Option<Imagen> {
    let leer = |datos: &[u8]| {
        abrir(PUNTOS_DE_BYTES, |f| unsafe {
            let flujo = f.CreateStream()?;
            flujo.InitializeFromMemory(datos)?;
            f.CreateDecoderFromStream(&flujo, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
        })
    };
    let i = leer(datos);
    let i = match png_del_ico(datos) {
        Some((lado, png)) if i.as_ref().is_none_or(|i| i.ancho < lado) => leer(png).or(i),
        _ => i,
    };
    i.map(sin_repetir)
}

/// Hay íconos que dicen ser grandes, pero son uno chico con cada punto repetido, y se ven a cuadritos. Los
/// devuelve a su tamaño, para agrandarlos bien después.
fn sin_repetir(i: Imagen) -> Imagen {
    let (w, h) = (i.ancho as usize, i.alto as usize);
    for veces in [16, 12, 10, 8, 6, 5, 4, 3, 2] {
        if w % veces != 0 || h % veces != 0 || w / veces < 12 || h / veces < 12 {
            continue;
        }
        let de_su_grupo = |n: usize| i.px[(n / w) / veces * veces * w + (n % w) / veces * veces];
        if !(0..w * h).all(|n| i.px[n] == de_su_grupo(n)) {
            continue;
        }
        let px: Vec<u32> = (0..h / veces).flat_map(|y| (0..w / veces).map(move |x| (x, y))).map(|(x, y)| i.px[y * veces * w + x * veces]).collect();
        // Un dibujo de pocos colores, como el de Microsoft, puede calzar justo sin ser uno chico.
        let mut colores = px.clone();
        colores.sort_unstable();
        colores.dedup();
        return if colores.len() > 24 { Imagen { ancho: (w / veces) as i32, alto: (h / veces) as i32, px } } else { i };
    }
    i
}

/// Un .ico puede traer adentro un PNG de los que Windows no abre así, como el de Trello. Suelto sí lo abre.
fn png_del_ico(datos: &[u8]) -> Option<(i32, &[u8])> {
    let cuantos = match datos {
        [0, 0, 1, 0, a, b, ..] => u16::from_le_bytes([*a, *b]) as usize,
        _ => return None,
    };
    let lugar = |f: &[u8], i: usize| u32::from_le_bytes([f[i], f[i + 1], f[i + 2], f[i + 3]]) as usize;
    let fichas = datos[6..].chunks_exact(16).take(cuantos);
    let sueltos = fichas.filter_map(|f| {
        let (largo, desde) = (lugar(f, 8), lugar(f, 12));
        let png = datos.get(desde..desde.checked_add(largo)?)?;
        png.starts_with(b"\x89PNG").then_some((if f[0] == 0 { 256 } else { f[0] as i32 }, png))
    });
    sueltos.max_by_key(|p| p.0)
}

/// Para guardar una imagen que se dibujó aquí.
pub fn a_png(i: &Imagen) -> Option<Vec<u8>> {
    let (w, h) = (i.ancho as u32, i.alto as u32);
    let guardar = || -> Result<Vec<u8>> {
        unsafe {
            let fabrica: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let bytes: Vec<u8> = i.px.iter().flat_map(|p| p.to_le_bytes()).collect();
            let mapa = fabrica.CreateBitmapFromMemory(w, h, &GUID_WICPixelFormat32bppPBGRA, w * 4, &bytes)?;
            let flujo = SHCreateMemStream(None).ok_or(E_OUTOFMEMORY)?;
            let hoja = fabrica.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
            hoja.Initialize(&flujo, WICBitmapEncoderNoCache)?;
            let mut cuadro = None;
            hoja.CreateNewFrame(&mut cuadro, std::ptr::null_mut())?;
            let cuadro = cuadro.ok_or(E_FAIL)?;
            cuadro.Initialize(None)?;
            cuadro.SetSize(w, h)?;
            cuadro.WriteSource(&mapa, std::ptr::null())?;
            cuadro.Commit()?;
            hoja.Commit()?;
            let mut largo = 0;
            flujo.Seek(0, STREAM_SEEK_END, Some(&mut largo))?;
            flujo.Seek(0, STREAM_SEEK_SET, None)?;
            let mut datos = vec![0u8; largo as usize];
            let mut leidos = 0;
            flujo.Read(datos.as_mut_ptr().cast(), largo as u32, Some(&mut leidos)).ok()?;
            datos.truncate(leidos as usize);
            Ok(datos)
        }
    };
    guardar().ok().filter(|d| !d.is_empty())
}

/// Una foto de un archivo, tal como viene.
pub fn de_foto(ruta: &str) -> Option<Imagen> {
    if ruta.to_lowercase().ends_with(".svg") {
        return svg::dibujar(&archivos::leer_hasta(ruta, PESO_DE_SVG).ok()?, 512);
    }
    let archivo = HSTRING::from(ruta);
    abrir(PUNTOS_DE_FOTO, |f| unsafe { f.CreateDecoderFromFilename(&archivo, None, GENERIC_READ, WICDecodeMetadataCacheOnDemand) })
}

/// La vista previa de una foto o un video, recortada a la medida pedida.
pub fn de_archivo(ruta: &str, ancho: i32, alto: i32) -> Option<Imagen> {
    // Los videos no los abre WIC, pero Windows sabe sacarles una miniatura.
    de_foto(ruta).or_else(|| iconos::miniatura(ruta, ancho.max(alto))).map(|i| i.cubrir(ancho, alto))
}

/// Una foto completa, tan grande como quepa en la medida.
pub fn entera(ruta: &str, ancho: i32, alto: i32) -> Option<Imagen> {
    Some(de_foto(ruta)?.dentro_de(ancho, alto))
}

fn abrir(tope: u64, decodificador: impl Fn(&IWICImagingFactory) -> Result<IWICBitmapDecoder>) -> Option<Imagen> {
    let leer = || -> Result<Imagen> {
        unsafe {
            let fabrica: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let cuadro = el_mayor(&decodificador(&fabrica)?)?;
            let (mut w, mut h) = (0, 0);
            cuadro.GetSize(&mut w, &mut h)?;
            if w as u64 * h as u64 > tope {
                return Err(E_OUTOFMEMORY.into());
            }
            // Una tira muy larga también se achica, aunque sea angosta.
            let razon = (TOPE as f32 / w.min(h).max(1) as f32).min(TOPE as f32 * 6.0 / w.max(h).max(1) as f32).min(1.0);
            let (w, h) = (((w as f32 * razon) as u32).max(1), ((h as f32 * razon) as u32).max(1));
            // El reductor mezcla los puntos vecinos aunque la medida no cambie: se usa solo si hace falta.
            let mut fuente: IWICBitmapSource = cuadro.cast()?;
            if razon < 1.0 {
                let achicada = fabrica.CreateBitmapScaler()?;
                achicada.Initialize(&cuadro, w, h, WICBitmapInterpolationModeFant)?;
                fuente = achicada.cast()?;
            }
            let lista = fabrica.CreateFormatConverter()?;
            lista.Initialize(&fuente, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            let mut bytes = vec![0u8; (w * h * 4) as usize];
            lista.CopyPixels(std::ptr::null(), w * 4, &mut bytes)?;
            let px = bytes.chunks_exact(4).map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]])).collect();
            Ok(derecha(Imagen { ancho: w as i32, alto: h as i32, px }, orientacion(&cuadro)))
        }
    };
    leer().ok()
}

/// Los celulares guardan la foto como sale de la cámara, y anotan aparte cómo hay que girarla.
fn orientacion(cuadro: &IWICBitmapFrameDecode) -> u16 {
    unsafe {
        let mut v = PROPVARIANT::default();
        let leida = cuadro.GetMetadataQueryReader().and_then(|r| r.GetMetadataByName(w!("/app1/ifd/{ushort=274}"), &mut v));
        let n = if leida.is_ok() { PropVariantToUInt16WithDefault(&v, 1) } else { 1 };
        let _ = PropVariantClear(&mut v);
        n
    }
}

/// Deja derecha una foto, según lo anotado. Los números son los del estándar EXIF.
fn derecha(i: Imagen, orientacion: u16) -> Imagen {
    let (w, h) = (i.ancho, i.alto);
    let de: fn(i32, i32, i32, i32) -> (i32, i32) = match orientacion {
        2 => |x, y, w, _| (w - 1 - x, y),
        3 => |x, y, w, h| (w - 1 - x, h - 1 - y),
        4 => |x, y, _, h| (x, h - 1 - y),
        5 => |x, y, _, _| (y, x),
        6 => |x, y, _, h| (y, h - 1 - x),
        7 => |x, y, w, h| (w - 1 - y, h - 1 - x),
        8 => |x, y, w, _| (w - 1 - y, x),
        _ => return i,
    };
    let (ancho, alto) = if orientacion > 4 { (h, w) } else { (w, h) };
    let punto = |n: i32| {
        let (x, y) = de(n % ancho, n / ancho, w, h);
        i.px[(y * w + x) as usize]
    };
    Imagen { ancho, alto, px: (0..ancho * alto).map(punto).collect() }
}

/// Un archivo .ico trae el mismo dibujo en varios tamaños: se usa el más grande.
fn el_mayor(d: &IWICBitmapDecoder) -> Result<IWICBitmapFrameDecode> {
    unsafe {
        let mut mejor = (0, d.GetFrame(0)?);
        for i in 0..d.GetFrameCount()?.min(24) {
            let Ok(cuadro) = d.GetFrame(i) else { continue };
            let (mut w, mut h) = (0, 0);
            let puntos = |w: u32, h: u32| w as u64 * h as u64;
            if cuadro.GetSize(&mut w, &mut h).is_ok() && puntos(w, h) > mejor.0 {
                mejor = (puntos(w, h), cuadro);
            }
        }
        Ok(mejor.1)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

    #[test]
    fn abre_un_bmp() {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        // Un BMP de 2×2: abajo rojo y verde, arriba azul y blanco.
        let mut bmp = b"BM\x46\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0\x02\0\0\0\x02\0\0\0\x01\0\x18\0\0\0\0\0\x10\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0".to_vec();
        bmp.extend([0, 0, 255, 0, 255, 0, 0, 0, 255, 0, 0, 255, 255, 255, 0, 0]);
        let i = de_bytes(&bmp).expect("lo abre");
        assert_eq!((i.ancho, i.alto), (2, 2));
        assert_eq!(i.px, [0xFF00_00FF, 0xFFFF_FFFF, 0xFFFF_0000, 0xFF00_FF00]);
        assert_eq!(de_bytes(b"esto no es una imagen"), None);
    }

    #[test]
    fn guarda_y_vuelve_a_abrir() {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let i = Imagen { ancho: 3, alto: 2, px: vec![0xFFFF_0000, 0x8000_8000, 0, 0xFF12_3456, 0xFFFF_FFFF, 0x4040_4040] };
        let png = a_png(&i).expect("la guarda");
        assert!(png.starts_with(b"\x89PNG"));
        assert_eq!(de_bytes(&png), Some(i.clone()));
        // El mismo PNG, dentro de un .ico que dice medir 256.
        let ico = |lado: u8, png: &[u8]| {
            let mut ico = vec![0, 0, 1, 0, 1, 0, lado, lado, 0, 0, 1, 0, 32, 0];
            ico.extend((png.len() as u32).to_le_bytes());
            ico.extend(22u32.to_le_bytes());
            ico.extend(png);
            ico
        };
        let con_png = ico(0, &png);
        assert_eq!(png_del_ico(&con_png), Some((256, &png[..])));
        assert_eq!(de_bytes(&con_png), Some(i));
        for largo in 0..con_png.len().min(40) {
            assert_eq!(png_del_ico(&con_png[..largo]), None, "cortado en {largo}");
        }
        assert_eq!(png_del_ico(&ico(16, b"BM")), None);
    }

    #[test]
    fn devuelve_a_su_tamano_los_que_repiten_puntos() {
        let chico = Imagen { ancho: 16, alto: 16, px: (0..256).map(|n| 0xFF00_0000 | (n * 0x1_0305)).collect() };
        let repetido = |veces: i32| {
            let lado = 16 * veces;
            Imagen { ancho: lado, alto: lado, px: (0..lado * lado).map(|n| chico.px[(n / lado / veces * 16 + n % lado / veces) as usize]).collect() }
        };
        for veces in [1, 2, 3, 8, 16] {
            assert_eq!(sin_repetir(repetido(veces)), chico, "{veces} veces");
        }
        // Agrandado con suavidad no se toca, ni tampoco uno de pocos colores.
        let suave = chico.cubrir(64, 64);
        assert_eq!(sin_repetir(suave.clone()), suave);
        let cuadros = Imagen { ancho: 128, alto: 128, px: (0..128 * 128).map(|n| if n % 128 < 64 { 0xFFF2_5022 } else { 0xFF7F_BA00 }).collect() };
        assert_eq!(sin_repetir(cuadros.clone()), cuadros);
    }

    #[test]
    fn endereza_las_fotos() {
        // Derecha se ve así:  1 2 3
        //                     4 5 6
        let foto = |ancho, px: &[u32]| Imagen { ancho, alto: px.len() as i32 / ancho, px: px.to_vec() };
        let buena = foto(3, &[1, 2, 3, 4, 5, 6]);
        let guardadas = [
            (1, foto(3, &[1, 2, 3, 4, 5, 6])),
            (2, foto(3, &[3, 2, 1, 6, 5, 4])),
            (3, foto(3, &[6, 5, 4, 3, 2, 1])),
            (4, foto(3, &[4, 5, 6, 1, 2, 3])),
            (5, foto(2, &[1, 4, 2, 5, 3, 6])),
            (6, foto(2, &[3, 6, 2, 5, 1, 4])),
            (7, foto(2, &[6, 3, 5, 2, 4, 1])),
            (8, foto(2, &[4, 1, 5, 2, 6, 3])),
        ];
        for (n, g) in guardadas {
            assert_eq!(derecha(g, n), buena, "orientación {n}");
        }
    }

    #[test]
    fn de_un_ico_usa_el_mas_grande() {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        // Uno de 2×2 rojo y otro de 4×4 verde, en el formato de siempre: 32 bits y su máscara.
        let cuadro = |lado: u8, color: [u8; 4]| {
            let mut d = vec![40, 0, 0, 0, lado, 0, 0, 0, lado * 2, 0, 0, 0, 1, 0, 32, 0];
            d.extend([0; 24]);
            d.extend(color.repeat(lado as usize * lado as usize));
            d.extend(vec![0; 4 * lado as usize]);
            d
        };
        let (chico, grande) = (cuadro(2, [0, 0, 255, 255]), cuadro(4, [0, 255, 0, 255]));
        let mut ico = vec![0, 0, 1, 0, 2, 0];
        for (lado, largo, desde) in [(2, chico.len(), 38), (4, grande.len(), 38 + chico.len())] {
            ico.extend([lado, lado, 0, 0, 1, 0, 32, 0, largo as u8, 0, 0, 0, desde as u8, 0, 0, 0]);
        }
        ico.extend(chico.iter().chain(&grande));
        let i = de_bytes(&ico).expect("lo abre");
        assert_eq!((i.ancho, i.alto, i.px[5]), (4, 4, 0xFF00_FF00));
    }
}
