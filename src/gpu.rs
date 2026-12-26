// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lo mínimo de Direct3D 11 para llenar una ventana con un dibujo o un cuadro de video.
//!
//! Las bibliotecas se cargan recién aquí. Así las barras, que no usan la tarjeta de video,
//! nunca cargan sus controladores.

use crate::fondos::Efecto;
use std::ffi::c_void;
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{Error, HRESULT, HSTRING, Interface, PCSTR, Result, s};

/// Busca una función en una biblioteca de Windows. `T` debe ser su tipo exacto.
pub unsafe fn funcion<T: Copy>(biblioteca: &str, nombre: PCSTR) -> Result<T> {
    const { assert!(size_of::<T>() == size_of::<usize>()) };
    unsafe {
        let b = LoadLibraryExW(&HSTRING::from(biblioteca), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let f = GetProcAddress(b, nombre).ok_or_else(Error::from_thread)?;
        Ok(std::mem::transmute_copy(&f))
    }
}

type CrearDispositivo = unsafe extern "system" fn(
    *mut c_void,
    D3D_DRIVER_TYPE,
    HMODULE,
    D3D11_CREATE_DEVICE_FLAG,
    *const D3D_FEATURE_LEVEL,
    u32,
    u32,
    *mut Option<ID3D11Device>,
    *mut D3D_FEATURE_LEVEL,
    *mut Option<ID3D11DeviceContext>,
) -> HRESULT;

type Compilar = unsafe extern "system" fn(
    *const c_void,
    usize,
    PCSTR,
    *const D3D_SHADER_MACRO,
    *mut c_void,
    PCSTR,
    PCSTR,
    u32,
    u32,
    *mut Option<ID3DBlob>,
    *mut Option<ID3DBlob>,
) -> HRESULT;

/// Cuántas son. En `fondos.hlsl` está el mismo número.
const BURBUJAS: usize = 26;

/// Lo que recibe `fondos.hlsl`, en su mismo orden.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Datos {
    medida: [f32; 2],
    tiempo: f32,
    musica: f32,
    colores: [[f32; 4]; 3],
    /// Dónde va cada burbuja, y su color. Es lo mismo para todos los puntos de la pantalla, así que se calcula una sola
    /// vez aquí y no en la tarjeta de video.
    lugares: [[f32; 4]; BURBUJAS],
    tonos: [[f32; 4]; BURBUJAS],
}

impl Datos {
    pub fn nuevos(c: &Cadena, tiempo: f32, musica: f32, colores: [[f32; 4]; 3]) -> Self {
        let medida = [c.ancho as f32, c.alto as f32];
        let (mut lugares, mut tonos) = ([[0.0; 4]; BURBUJAS], [[0.0; 4]; BURBUJAS]);
        for (i, (lugar, tono)) in lugares.iter_mut().zip(&mut tonos).enumerate() {
            (*lugar, *tono) = burbuja(i as f32, medida[0] / medida[1], tiempo, musica);
        }
        Self { medida, tiempo, musica, colores, lugares, tonos }
    }
}

/// Dónde va y de qué color es una burbuja en ese momento. `ancho` es el de la pantalla, contado en altos.
fn burbuja(k: f32, ancho: f32, t: f32, musica: f32) -> ([f32; 4], [f32; 4]) {
    let parte = |v: f32| v - v.floor();
    let azar = |y: f32| {
        let (x, y) = (parte(k * 123.34), parte(y * 456.21));
        let mas = x * (x + 45.32) + y * (y + 45.32);
        parte((x + mas) * (y + mas))
    };
    let suave = |a: f32, b: f32, v: f32| {
        let v = ((v - a) / (b - a)).clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };
    let (n, m) = (azar(3.7), azar(9.1));
    let radio = (0.03 + 0.15 * n * n) * (1.0 + 0.16 * musica * (k + t * 5.0).sin());
    let sube = parte(m + t * (0.008 + 0.014 * (1.0 - n)));
    let x = (azar(5.3) - 0.5) * (ancho + 0.2) + 0.03 * (t * 0.35 + k * 2.0).sin();
    let y = -0.5 - radio + (1.0 + 2.0 * radio) * sube;
    let borroso = 0.06 + 0.44 * parte(n * 7.3);
    let se_ve = (0.75 + 0.7 * musica) * suave(0.0, 0.12, sube) * suave(1.0, 0.88, sube);
    ([x, y, 1.0 / radio, 1.0 - borroso], [m * 0.75 + 0.225, se_ve, 0.0, 0.0])
}

pub struct Gpu {
    pub dispositivo: ID3D11Device,
    /// No hay tarjeta de video, o le falta su controlador: Windows la imita con el procesador, que se cansa mucho más.
    pub emulada: bool,
    contexto: ID3D11DeviceContext,
    /// El último que se usó, y cuál es.
    dibujo: Option<(Efecto, Dibujo)>,
}

/// El programa de la tarjeta de video, ya compilado.
struct Dibujo {
    vertices: ID3D11VertexShader,
    puntos: ID3D11PixelShader,
    datos: ID3D11Buffer,
}

/// Las imágenes que se van mostrando en una ventana.
pub struct Cadena {
    cadena: IDXGISwapChain1,
    vista: ID3D11RenderTargetView,
    pub textura: ID3D11Texture2D,
    pub ancho: u32,
    pub alto: u32,
}

impl Gpu {
    pub fn nueva() -> Result<Self> {
        unsafe {
            let crear: CrearDispositivo = funcion("d3d11.dll", s!("D3D11CreateDevice"))?;
            let base = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
            let mut ultimo = Error::empty();
            // Con apoyo para video si se puede, y si no hay tarjeta, con la emulación de Windows.
            for (tipo, opciones) in
                [(D3D_DRIVER_TYPE_HARDWARE, base | D3D11_CREATE_DEVICE_VIDEO_SUPPORT), (D3D_DRIVER_TYPE_HARDWARE, base), (D3D_DRIVER_TYPE_WARP, base)]
            {
                let (mut d, mut c, mut nivel) = (None, None, D3D_FEATURE_LEVEL_10_0);
                let r = crear(std::ptr::null_mut(), tipo, HMODULE::default(), opciones, std::ptr::null(), 0, D3D11_SDK_VERSION, &mut d, &mut nivel, &mut c);
                match (r.ok(), d, c) {
                    (Ok(()), Some(dispositivo), Some(contexto)) => {
                        // El video se decodifica en otros hilos y usa el mismo dispositivo.
                        if let Ok(m) = contexto.cast::<ID3D11Multithread>() {
                            let _ = m.SetMultithreadProtected(true);
                        }
                        return Ok(Self { emulada: es_emulada(&dispositivo), dispositivo, contexto, dibujo: None });
                    }
                    (Err(e), ..) => ultimo = e,
                    _ => {}
                }
            }
            Err(ultimo)
        }
    }

    pub fn cadena(&self, ventana: HWND, ancho: u32, alto: u32) -> Result<Cadena> {
        unsafe {
            let adaptador = self.dispositivo.cast::<IDXGIDevice>()?.GetAdapter()?;
            let fabrica: IDXGIFactory2 = adaptador.GetParent()?;
            let forma = DXGI_SWAP_CHAIN_DESC1 {
                Width: ancho,
                Height: alto,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 1,
                Scaling: DXGI_SCALING_STRETCH,
                // Copia directa a la ventana: es lo que pide Microsoft para las que van tras los íconos.
                SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
                ..Default::default()
            };
            let cadena = fabrica.CreateSwapChainForHwnd(&self.dispositivo, ventana, &forma, None, None)?;
            let _ = fabrica.MakeWindowAssociation(ventana, DXGI_MWA_NO_WINDOW_CHANGES | DXGI_MWA_NO_ALT_ENTER);
            let textura: ID3D11Texture2D = cadena.GetBuffer(0)?;
            let mut vista = None;
            self.dispositivo.CreateRenderTargetView(&textura, None, Some(&mut vista))?;
            let vista = vista.ok_or_else(Error::empty)?;
            Ok(Cadena { cadena, vista, textura, ancho, alto })
        }
    }

    /// Dibuja uno de los fondos animados. Se ve recién con `mostrar`.
    pub fn dibujar(&mut self, c: &Cadena, efecto: Efecto, datos: &Datos) -> Result<()> {
        if self.dibujo.as_ref().is_none_or(|d| d.0 != efecto) {
            self.dibujo = Some((efecto, Dibujo::nuevo(&self.dispositivo, efecto)?));
        }
        let Some((_, d)) = &self.dibujo else { return Ok(()) };
        unsafe {
            let k = &self.contexto;
            k.UpdateSubresource(&d.datos, 0, None, (&raw const *datos).cast(), 0, 0);
            k.OMSetRenderTargets(Some(&[Some(c.vista.clone())]), None);
            let zona = D3D11_VIEWPORT { Width: c.ancho as f32, Height: c.alto as f32, MaxDepth: 1.0, ..Default::default() };
            k.RSSetViewports(Some(&[zona]));
            k.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            k.VSSetShader(&d.vertices, None);
            k.PSSetShader(&d.puntos, None);
            k.PSSetConstantBuffers(0, Some(&[Some(d.datos.clone())]));
            k.Draw(3, 0);
        }
        Ok(())
    }

    pub fn mostrar(&self, c: &Cadena) -> Result<()> {
        unsafe { c.cadena.Present(0, DXGI_PRESENT(0)) }.ok()
    }

    /// Para una captura, en las pruebas.
    #[cfg(test)]
    pub fn leer(&self, c: &Cadena) -> Result<Vec<u32>> {
        unsafe {
            let mut forma = D3D11_TEXTURE2D_DESC::default();
            c.textura.GetDesc(&mut forma);
            forma.Usage = D3D11_USAGE_STAGING;
            forma.BindFlags = 0;
            forma.MiscFlags = 0;
            forma.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            let mut copia = None;
            self.dispositivo.CreateTexture2D(&forma, None, Some(&mut copia))?;
            let copia = copia.ok_or_else(Error::empty)?;
            self.contexto.CopyResource(&copia, &c.textura);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.contexto.Map(&copia, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let filas = (0..c.alto as usize)
                .flat_map(|y| std::slice::from_raw_parts(m.pData.byte_add(y * m.RowPitch as usize).cast::<u32>(), c.ancho as usize).to_vec());
            let px = filas.collect();
            self.contexto.Unmap(&copia, 0);
            Ok(px)
        }
    }
}

fn es_emulada(d: &ID3D11Device) -> bool {
    #[cfg(feature = "demo")]
    if std::env::var_os("DEMO_EMULADA").is_some() {
        return true;
    }
    let adaptador = d.cast::<IDXGIDevice>().and_then(|d| unsafe { d.GetAdapter()?.GetDesc() });
    adaptador.is_ok_and(|a| (a.VendorId, a.DeviceId) == (0x1414, 0x8C)) // el «Basic Render Driver» de Microsoft
}

impl Dibujo {
    fn nuevo(d: &ID3D11Device, efecto: Efecto) -> Result<Self> {
        unsafe {
            let (v, p) = (compilar(s!("vertices"), s!("vs_4_0"), efecto)?, compilar(s!("main"), s!("ps_4_0"), efecto)?);
            let bytes = |b: &ID3DBlob| std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize());
            let (mut vertices, mut puntos, mut datos) = (None, None, None);
            d.CreateVertexShader(bytes(&v), None, Some(&mut vertices))?;
            d.CreatePixelShader(bytes(&p), None, Some(&mut puntos))?;
            let forma = D3D11_BUFFER_DESC {
                ByteWidth: size_of::<Datos>() as u32,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                ..Default::default()
            };
            d.CreateBuffer(&forma, None, Some(&mut datos))?;
            match (vertices, puntos, datos) {
                (Some(vertices), Some(puntos), Some(datos)) => Ok(Self { vertices, puntos, datos }),
                _ => Err(Error::empty()),
            }
        }
    }
}

/// Compila la parte de `fondos.hlsl` que dibuja ese fondo, con el compilador que trae Windows.
fn compilar(entrada: PCSTR, perfil: PCSTR, efecto: Efecto) -> Result<ID3DBlob> {
    const FUENTE: &str = include_str!("fondos.hlsl");
    const OPTIMIZAR: u32 = 1 << 15;
    unsafe {
        let compilar: Compilar = funcion("d3dcompiler_47.dll", s!("D3DCompile"))?;
        let (mut listo, mut errores) = (None, None);
        let cual = [b'0' + efecto as u8, 0];
        let macros = [D3D_SHADER_MACRO { Name: s!("EFECTO"), Definition: PCSTR(cual.as_ptr()) }, D3D_SHADER_MACRO::default()];
        let r = compilar(
            FUENTE.as_ptr().cast(),
            FUENTE.len(),
            PCSTR::null(),
            macros.as_ptr(),
            std::ptr::null_mut(),
            entrada,
            perfil,
            OPTIMIZAR,
            0,
            &mut listo,
            &mut errores,
        );
        #[cfg(test)]
        if let Some(b) = &errores {
            eprintln!("{}", String::from_utf8_lossy(std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize())));
        }
        r.ok()?;
        listo.ok_or_else(Error::empty)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    /// Dibuja cada fondo con la tarjeta de video y mira los puntos que quedaron.
    /// Con `GUARDAR` (una carpeta) deja además cada dibujo en un archivo.
    #[test]
    fn dibuja_todos_los_fondos() {
        let (w, h) = (480, 300);
        unsafe {
            let v = CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), None, WS_POPUP, 0, 0, w, h, None, None, None, None).unwrap();
            let mut gpu = Gpu::nueva().unwrap();
            let c = gpu.cadena(v, w as u32, h as u32).unwrap();
            for (efecto, cual) in crate::fondos::EFECTOS.iter().map(|e| e.cual).enumerate() {
                let colores = [[0.05, 0.06, 0.16, 1.0], [0.2, 0.75, 0.6, 1.0], [0.6, 0.45, 1.0, 1.0]];
                if let Err(e) = gpu.dibujar(&c, cual, &Datos::nuevos(&c, 40.0, 0.3, colores)) {
                    panic!("fondo {efecto}: {e}");
                }
                let px = gpu.leer(&c).unwrap();
                if let Ok(carpeta) = std::env::var("GUARDAR") {
                    let bytes: Vec<u8> = px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
                    let _ = std::fs::write(format!("{carpeta}\\fondo{efecto}.rgb"), bytes);
                }
                let mut tonos: Vec<u32> = px.iter().map(|p| p & 0xF0F0F0).collect();
                tonos.sort_unstable();
                tonos.dedup();
                assert!(tonos.len() > 20, "el fondo {efecto} salió casi de un solo color ({} tonos)", tonos.len());
            }
            let _ = DestroyWindow(v);
        }
    }
}
