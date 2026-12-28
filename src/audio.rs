// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Volumen del equipo. Windows avisa cuando cambia el volumen o el parlante en uso.

use windows::Win32::Foundation::{HWND, LPARAM, PROPERTYKEY, WPARAM};
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl};
use windows::Win32::Media::Audio::{
    AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE, DEVICE_STATE_ACTIVE, EDataFlow, ERole, IMMDevice, IMMDeviceEnumerator, IMMNotificationClient,
    IMMNotificationClient_Impl, MMDeviceEnumerator, eCommunications, eConsole, eMultimedia, eRender,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, IUnknown_Vtbl, PCWSTR, PWSTR, Result, implement, interface};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Volumen {
    pub nivel: u8,
    pub silencio: bool,
}

/// Un parlante o unos audífonos por donde puede salir el sonido.
#[derive(Clone, PartialEq, Debug)]
pub struct Salida {
    pub nombre: String,
    pub en_uso: bool,
    id: String,
}

/// El nombre con que Windows muestra un parlante: `PKEY_Device_FriendlyName`.
const NOMBRE: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 14 };

const POLITICA: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

/// Lo que usa el panel de sonido de Windows para cambiar el parlante predeterminado. No tiene documentación,
/// pero es igual desde Windows 7 y es la única manera. De sus funciones solo se usa la última; las demás van
/// para que quede en su lugar.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolitica: IUnknown {
    fn a(&self) -> HRESULT;
    fn b(&self) -> HRESULT;
    fn c(&self) -> HRESULT;
    fn d(&self) -> HRESULT;
    fn e(&self) -> HRESULT;
    fn f(&self) -> HRESULT;
    fn g(&self) -> HRESULT;
    fn h(&self) -> HRESULT;
    fn i(&self) -> HRESULT;
    fn j(&self) -> HRESULT;
    fn poner_predeterminado(&self, id: PCWSTR, rol: ERole) -> HRESULT;
}

/// Solo para pruebas: parlantes de mentira, donde no hay ninguno.
#[cfg(feature = "demo")]
pub fn de_prueba() -> Vec<Salida> {
    let salida = |nombre: &str, en_uso| Salida { nombre: nombre.into(), en_uso, id: String::new() };
    vec![salida("Altavoces (Realtek Audio)", true), salida("Audífonos (WH-1000XM4)", false), salida("MAG 274CXF (NVIDIA High Definition Audio)", false)]
}

/// Toma un texto que entregó Windows y suelta su memoria.
unsafe fn tomar(p: PWSTR) -> Option<String> {
    unsafe {
        let texto = p.to_string().ok();
        CoTaskMemFree(Some(p.0.cast()));
        texto
    }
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

    /// Deja el volumen en ese nivel, de 0 a 100.
    pub fn poner(&self, nivel: f32) {
        if let Some(s) = &self.salida {
            unsafe {
                let _ = s.SetMasterVolumeLevelScalar(nivel.round().clamp(0.0, 100.0) / 100.0, &GUID::zeroed());
                if nivel >= 1.0 {
                    let _ = s.SetMute(false, &GUID::zeroed());
                }
            }
        }
    }

    /// Los parlantes y audífonos conectados.
    pub fn salidas(&self) -> Vec<Salida> {
        let id = |d: &IMMDevice| unsafe { tomar(d.GetId().ok()?) };
        let en_uso = unsafe { self.lista.GetDefaultAudioEndpoint(eRender, eConsole) }.ok().and_then(|d| id(&d));
        let Ok(todas) = (unsafe { self.lista.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) }) else { return Vec::new() };
        let cuantas = unsafe { todas.GetCount() }.unwrap_or(0);
        (0..cuantas)
            .filter_map(|i| unsafe {
                let d = todas.Item(i).ok()?;
                let valor = d.OpenPropertyStore(STGM_READ).ok()?.GetValue(&NOMBRE).ok()?;
                let nombre = tomar(PropVariantToStringAlloc(&valor).ok()?)?;
                let id = id(&d)?;
                Some(Salida { nombre, en_uso: en_uso.as_ref() == Some(&id), id })
            })
            .collect()
    }

    /// Pasa el sonido a ese parlante, para todo: música, avisos y llamadas.
    pub fn usar(&self, s: &Salida) {
        let id = HSTRING::from(&s.id);
        let politica: Result<IPolitica> = unsafe { CoCreateInstance(&POLITICA, None, CLSCTX_ALL) };
        if let Ok(p) = politica {
            for rol in [eConsole, eMultimedia, eCommunications] {
                let _ = unsafe { p.poner_predeterminado(PCWSTR(id.as_ptr()), rol) };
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
