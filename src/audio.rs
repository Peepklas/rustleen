// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Volumen del equipo. Windows avisa cuando cambia el volumen o el parlante en uso.

use windows::Win32::Foundation::{HWND, LPARAM, PROPERTYKEY, WPARAM};
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl};
use windows::Win32::Media::Audio::{
    AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient, IMMNotificationClient_Impl, MMDeviceEnumerator,
    eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{GUID, PCWSTR, Result, implement};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Volumen {
    pub nivel: u8,
    pub silencio: bool,
}

pub struct Audio {
    lista: IMMDeviceEnumerator,
    salida: Option<IAudioEndpointVolume>,
    aviso_volumen: IAudioEndpointVolumeCallback,
    aviso_equipos: IMMNotificationClient,
}

impl Audio {
    /// `ventana` recibe `msg_volumen` o `msg_equipo` cada vez que algo cambia.
    pub fn nuevo(ventana: HWND, msg_volumen: u32, msg_equipo: u32) -> Result<Self> {
        let destino = ventana.0 as isize;
        let lista: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
        let aviso_equipos: IMMNotificationClient = AvisoEquipos { ventana: destino, mensaje: msg_equipo }.into();
        unsafe { lista.RegisterEndpointNotificationCallback(&aviso_equipos)? };
        let aviso_volumen = AvisoVolumen { ventana: destino, mensaje: msg_volumen }.into();
        let mut audio = Self { lista, salida: None, aviso_volumen, aviso_equipos };
        audio.conectar();
        Ok(audio)
    }

    /// Se engancha al parlante predeterminado (de nuevo, si cambió).
    pub fn conectar(&mut self) {
        self.soltar();
        self.salida = unsafe { self.lista.GetDefaultAudioEndpoint(eRender, eConsole).and_then(|e| e.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)).ok() };
        if let Some(s) = &self.salida {
            let _ = unsafe { s.RegisterControlChangeNotify(&self.aviso_volumen) };
        }
    }

    fn soltar(&mut self) {
        if let Some(s) = self.salida.take() {
            let _ = unsafe { s.UnregisterControlChangeNotify(&self.aviso_volumen) };
        }
    }

    pub fn leer(&self) -> Option<Volumen> {
        let s = self.salida.as_ref()?;
        unsafe {
            let nivel = s.GetMasterVolumeLevelScalar().ok()?;
            let silencio = s.GetMute().ok()?.as_bool();
            Some(Volumen { nivel: (nivel * 100.0).round() as u8, silencio })
        }
    }

    /// Sube o baja el volumen en puntos porcentuales.
    pub fn mover(&self, puntos: f32) {
        if let Some(s) = &self.salida {
            unsafe {
                if let Ok(actual) = s.GetMasterVolumeLevelScalar() {
                    let nuevo = ((actual * 100.0).round() + puntos).clamp(0.0, 100.0) / 100.0;
                    let _ = s.SetMasterVolumeLevelScalar(nuevo, &GUID::zeroed());
                    if puntos > 0.0 {
                        let _ = s.SetMute(false, &GUID::zeroed());
                    }
                }
            }
        }
    }

    pub fn alternar_silencio(&self) {
        if let Some(s) = &self.salida {
            unsafe {
                if let Ok(m) = s.GetMute() {
                    let _ = s.SetMute(!m.as_bool(), &GUID::zeroed());
                }
            }
        }
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.soltar();
        let _ = unsafe { self.lista.UnregisterEndpointNotificationCallback(&self.aviso_equipos) };
    }
}

// Los avisos llegan desde otro hilo: solo dejan un mensaje y la ventana hace el resto.
fn avisar(ventana: isize, mensaje: u32) {
    let _ = unsafe { PostMessageW(Some(HWND(ventana as _)), mensaje, WPARAM(0), LPARAM(0)) };
}

#[implement(IAudioEndpointVolumeCallback)]
struct AvisoVolumen {
    ventana: isize,
    mensaje: u32,
}

impl IAudioEndpointVolumeCallback_Impl for AvisoVolumen_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        avisar(self.ventana, self.mensaje);
        Ok(())
    }
}

#[implement(IMMNotificationClient)]
struct AvisoEquipos {
    ventana: isize,
    mensaje: u32,
}

impl IMMNotificationClient_Impl for AvisoEquipos_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        Ok(())
    }

    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }

    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }

    fn OnDefaultDeviceChanged(&self, flujo: EDataFlow, rol: ERole, _: &PCWSTR) -> Result<()> {
        if flujo == eRender && rol == eConsole {
            avisar(self.ventana, self.mensaje);
        }
        Ok(())
    }

    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}
