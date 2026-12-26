// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lo mínimo para leer las etiquetas de una página o de un dibujo en SVG.

pub enum Pieza<'a> {
    Abre { nombre: &'a str, atributos: Vec<(&'a str, &'a str)>, y_cierra: bool },
    Cierra,
    Texto(&'a str),
}

/// Las etiquetas y los textos, en orden. Se salta los comentarios y los encabezados.
pub fn piezas(texto: &str) -> Vec<Pieza<'_>> {
    let mut lista = Vec::new();
    let mut resto = texto;
    while let Some(i) = resto.find('<') {
        if !resto[..i].trim().is_empty() {
            lista.push(Pieza::Texto(&resto[..i]));
        }
        resto = &resto[i..];
        let hasta = |fin: &str| resto.find(fin).map_or(resto.len(), |f| f + fin.len());
        if resto.starts_with("<!--") {
            resto = &resto[hasta("-->")..];
        } else if resto.starts_with("<![CDATA[") {
            let fin = hasta("]]>");
            lista.push(Pieza::Texto(resto[9..fin].trim_end_matches("]]>")));
            resto = &resto[fin..];
        } else if resto.starts_with("<?") {
            resto = &resto[hasta("?>")..];
        } else if resto.starts_with("<!") {
            // Un DOCTYPE puede traer otras declaraciones adentro, entre corchetes.
            let con_adentro = resto[..hasta(">")].contains('[');
            resto = &resto[if con_adentro { hasta("]>") } else { hasta(">") }..];
        } else {
            let fin = fin_de_etiqueta(resto);
            let dentro = resto[1..fin].trim();
            resto = &resto[(fin + 1).min(resto.len())..];
            if dentro.starts_with('/') {
                lista.push(Pieza::Cierra);
                continue;
            }
            let y_cierra = dentro.ends_with('/');
            let dentro = dentro.trim_end_matches('/');
            let (nombre, demas) = dentro.split_once(char::is_whitespace).unwrap_or((dentro, ""));
            lista.push(Pieza::Abre { nombre, atributos: atributos(demas), y_cierra });
        }
    }
    lista
}

/// Dónde termina la etiqueta con que empieza el texto. Un ">" entre comillas no cuenta.
fn fin_de_etiqueta(texto: &str) -> usize {
    let mut comilla = None;
    for (i, c) in texto.char_indices() {
        match comilla {
            Some(k) if k == c => comilla = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => comilla = Some(c),
            None if c == '>' => return i,
            None => {}
        }
    }
    texto.len()
}

/// Los atributos de una etiqueta, estén entre comillas o no, tal como están escritos.
pub fn atributos(etiqueta: &str) -> Vec<(&str, &str)> {
    let mut lista = Vec::new();
    let mut resto = etiqueta.trim_start();
    while !resto.is_empty() {
        let fin = resto.find(|c: char| c == '=' || c.is_whitespace()).unwrap_or(resto.len());
        let clave = resto[..fin].trim_matches('/');
        resto = resto[fin..].trim_start();
        let Some(valor) = resto.strip_prefix('=').map(str::trim_start) else {
            if fin == 0 {
                break; // algo raro: mejor no seguir
            }
            continue;
        };
        let comilla = valor.chars().next().filter(|c| "\"'".contains(*c));
        let (valor, sigue) = match comilla {
            Some(c) => valor[1..].split_once(c).unwrap_or((&valor[1..], "")),
            None => valor.split_once(char::is_whitespace).unwrap_or((valor, "")),
        };
        lista.push((clave, valor));
        resto = sigue.trim_start();
    }
    lista
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn separa_etiquetas_y_textos() {
        let raro = "\u{feff}<?xml version='1.0'?><!DOCTYPE svg [<!ENTITY a \"b\">]><!-- <g> --><svg a='1>2' b><style><![CDATA[.a{}]]></style><g/>ñandú</svg";
        let dice: Vec<String> = piezas(raro)
            .iter()
            .map(|p| match p {
                Pieza::Abre { nombre, atributos, y_cierra } => format!("{nombre}{atributos:?}{y_cierra}"),
                Pieza::Cierra => "/".into(),
                Pieza::Texto(t) => t.to_string(),
            })
            .collect();
        assert_eq!(dice, ["\u{feff}", "svg[(\"a\", \"1>2\")]false", "style[]false", ".a{}", "/", "g[]true", "ñandú", "/"]);
        for malo in ["", "<", "<!", "<!--", "<?", "<![CDATA[", "<a b='", "<a =>", "a<b>c</"] {
            piezas(malo);
        }
    }
}
