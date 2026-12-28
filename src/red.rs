// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Si hay internet o no.

use windows::Win32::Networking::NetworkListManager::{
    INetworkListManager, NLM_CONNECTIVITY_IPV4_INTERNET, NLM_CONNECTIVITY_IPV6_INTERNET, NLM_ENUM_NETWORK_CONNECTED, NetworkListManager,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};

pub struct Red(Option<INetworkListManager>);

impl Red {
    pub fn nueva() -> Self {
        Self(unsafe { CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL) }.ok())
    }

    /// Cómo se llama la red a la que está conectado, si hay una.
    pub fn nombre(&self) -> Option<String> {
        unsafe {
            let redes = self.0.as_ref()?.GetNetworks(NLM_ENUM_NETWORK_CONNECTED).ok()?;
            let mut una = [None];
            redes.Next(&mut una, None).ok()?;
            let nombre = una[0].as_ref()?.GetName().ok()?.to_string();
            (!nombre.trim().is_empty()).then_some(nombre)
        }
    }

    pub fn hay_internet(&self) -> bool {
        let Some(red) = &self.0 else { return true };
        let con = NLM_CONNECTIVITY_IPV4_INTERNET.0 | NLM_CONNECTIVITY_IPV6_INTERNET.0;
        unsafe { red.GetConnectivity() }.map_or(true, |c| c.0 & con != 0)
    }
}
