// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

// Le pone al programa su ícono, su nombre visible en Windows y su manifiesto.
fn main() {
    println!("cargo:rerun-if-changed=recursos");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        embed_resource::compile("recursos/app.rc", embed_resource::NONE).manifest_required().unwrap();
    }
}
