// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reproduce un video en silencio y sin fin, con el decodificador de la tarjeta de video.

use crate::gpu::{Cadena, Gpu, funcion};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::core::{BSTR, Error, HRESULT, Result, implement, s};

pub struct Video {
    motor: IMFMediaEngine,
    fallo: Arc<AtomicBool>,
    ultimo: i64,
    pausado: bool,
}

/// Recibe los avisos del reproductor. Solo interesa saber si no pudo con el archivo.
#[implement(IMFMediaEngineNotify)]
struct Avisos(Arc<AtomicBool>);

impl IMFMediaEngineNotify_Impl for Avisos_Impl {
    fn EventNotify(&self, evento: u32, _: usize, _: u32) -> Result<()> {
        if evento == MF_MEDIA_ENGINE_EVENT_ERROR.0 as u32 {
            self.0.store(true, Ordering::Relaxed);
        }
        Ok(())
    }
}

type Partir = unsafe extern "system" fn(u32, u32) -> HRESULT;
type CrearAtributos = unsafe extern "system" fn(*mut Option<IMFAttributes>, u32) -> HRESULT;
type CrearGestor = unsafe extern "system" fn(*mut u32, *mut Option<IMFDXGIDeviceManager>) -> HRESULT;

impl Video {
    pub fn abrir(gpu: &Gpu, ruta: &str, con_sonido: bool) -> Result<Self> {
        unsafe {
            let partir: Partir = funcion("mfplat.dll", s!("MFStartup"))?;
            let crear_atributos: CrearAtributos = funcion("mfplat.dll", s!("MFCreateAttributes"))?;
            let crear_gestor: CrearGestor = funcion("mfplat.dll", s!("MFCreateDXGIDeviceManager"))?;
            partir(MF_VERSION, MFSTARTUP_FULL).ok()?;

            let (mut ficha, mut gestor, mut atributos) = (0, None, None);
            crear_gestor(&mut ficha, &mut gestor).ok()?;
            let gestor = gestor.ok_or_else(Error::empty)?;
            gestor.ResetDevice(&gpu.dispositivo, ficha)?;
            crear_atributos(&mut atributos, 3).ok()?;
            let atributos = atributos.ok_or_else(Error::empty)?;
            let fallo = Arc::new(AtomicBool::new(false));
            let avisos: IMFMediaEngineNotify = Avisos(fallo.clone()).into();
            atributos.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &avisos)?;
            atributos.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &gestor)?;
            atributos.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32)?;

            let fabrica: IMFMediaEngineClassFactory = CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_ALL)?;
            let motor = fabrica.CreateInstance(0, &atributos)?;
            motor.SetLoop(true)?;
            motor.SetMuted(!con_sonido)?;
            motor.SetAutoPlay(true)?;
            motor.SetSource(&BSTR::from(ruta))?;
            motor.Play()?;
            Ok(Self { motor, fallo, ultimo: -1, pausado: false })
        }
    }

    pub fn fallo(&self) -> bool {
        self.fallo.load(Ordering::Relaxed)
    }

    pub fn pausar(&mut self, si: bool) {
        if self.pausado != si {
            self.pausado = si;
            let _ = unsafe { if si { self.motor.Pause() } else { self.motor.Play() } };
        }
    }

    /// ¿Hay un cuadro nuevo que mostrar?
    pub fn hay_cuadro(&mut self) -> bool {
        match unsafe { self.motor.OnVideoStreamTick() } {
            Ok(cuando) if cuando != self.ultimo && cuando >= 0 => {
                self.ultimo = cuando;
                true
            }
            _ => false,
        }
    }

    /// Copia el cuadro actual llenando la pantalla: lo que sobra a los lados se recorta.
    pub fn copiar(&self, c: &Cadena) -> Result<()> {
        unsafe {
            let (mut w, mut h) = (0, 0);
            self.motor.GetNativeVideoSize(Some(&mut w), Some(&mut h))?;
            let r = recorte((w.max(1) as f32, h.max(1) as f32), (c.ancho as f32, c.alto as f32));
            let destino = RECT { left: 0, top: 0, right: c.ancho as i32, bottom: c.alto as i32 };
            self.motor.TransferVideoFrame(&c.textura, Some(&r), &destino, Some(&MFARGB { rgbAlpha: 255, ..Default::default() }))
        }
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        let _ = unsafe { self.motor.Shutdown() };
    }
}

/// Qué parte del video se ve, de 0 a 1, para llenar la pantalla sin deformarlo.
fn recorte(video: (f32, f32), pantalla: (f32, f32)) -> MFVideoNormalizedRect {
    let razon = (video.0 / video.1) / (pantalla.0 / pantalla.1);
    let (w, h) = if razon > 1.0 { (1.0 / razon, 1.0) } else { (1.0, razon) };
    MFVideoNormalizedRect { left: (1.0 - w) / 2.0, top: (1.0 - h) / 2.0, right: (1.0 + w) / 2.0, bottom: (1.0 + h) / 2.0 }
}

#[cfg(test)]
mod pruebas {
    use super::recorte;

    #[test]
    fn llena_sin_deformar() {
        let igual = recorte((1920.0, 1080.0), (2560.0, 1440.0));
        assert!(igual.left.abs() < 1e-4 && (igual.bottom - 1.0).abs() < 1e-4);
        let ancho = recorte((3840.0, 1080.0), (1920.0, 1080.0)); // sobran los lados
        assert!((ancho.left - 0.25).abs() < 1e-4 && (ancho.right - 0.75).abs() < 1e-4 && ancho.top == 0.0);
        let alto = recorte((1080.0, 1920.0), (1080.0, 960.0)); // sobra arriba y abajo
        assert!((alto.top - 0.25).abs() < 1e-4 && alto.left == 0.0);
    }
}
