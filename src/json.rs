// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lector de JSON, lo justo para los archivos de Seelen UI y de Wallpaper Engine, y para los datos de internet.

#[derive(Debug, PartialEq)]
pub enum Json {
    Nulo,
    Logico(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Json>),
    Objeto(Vec<(String, Json)>),
}

impl Json {
    pub fn leer(texto: &str) -> Option<Self> {
        let mut l = Lector { letras: texto.trim_start_matches('\u{feff}').as_bytes(), i: 0 };
        let v = l.valor(0)?;
        l.espacios();
        (l.i == l.letras.len()).then_some(v)
    }

    /// Lo que hay en una clave, o `Nulo` si no está.
    pub fn en(&self, clave: &str) -> &Json {
        match self {
            Json::Objeto(c) => c.iter().find(|(k, _)| k == clave).map_or(&Json::Nulo, |(_, v)| v),
            _ => &Json::Nulo,
        }
    }

    /// Lo que hay en un lugar de una lista, contando desde 0, o `Nulo` si no está.
    pub fn elemento(&self, i: usize) -> &Json {
        if let Json::Lista(l) = self { l.get(i).unwrap_or(&Json::Nulo) } else { &Json::Nulo }
    }

    pub fn largo(&self) -> usize {
        if let Json::Lista(l) = self { l.len() } else { 0 }
    }

    /// Sigue un camino como `rates.CLP` o `serie.0.valor`.
    pub fn camino(&self, ruta: &str) -> &Json {
        ruta.split('.').filter(|p| !p.is_empty()).fold(self, |j, p| match (j, p.parse()) {
            (Json::Lista(_), Ok(i)) => j.elemento(i),
            _ => j.en(p),
        })
    }

    pub fn texto(&self) -> Option<&str> {
        if let Json::Texto(t) = self { Some(t) } else { None }
    }

    pub fn numero(&self) -> Option<f32> {
        if let Json::Numero(n) = self { Some(*n as f32) } else { None }
    }
}

struct Lector<'a> {
    letras: &'a [u8],
    i: usize,
}

impl Lector<'_> {
    fn espacios(&mut self) {
        while self.letras.get(self.i).is_some_and(u8::is_ascii_whitespace) {
            self.i += 1;
        }
    }

    /// Avanza si lo que sigue es `que`.
    fn sigue(&mut self, que: &str) -> bool {
        let si = self.letras[self.i..].starts_with(que.as_bytes());
        self.i += if si { que.len() } else { 0 };
        si
    }

    fn valor(&mut self, hondura: u32) -> Option<Json> {
        if hondura > 64 {
            return None;
        }
        self.espacios();
        match self.letras.get(self.i)? {
            b'{' => {
                self.i += 1;
                let mut campos = Vec::new();
                loop {
                    self.espacios();
                    if self.sigue("}") {
                        return Some(Json::Objeto(campos));
                    }
                    if !campos.is_empty() && !self.sigue(",") {
                        return None;
                    }
                    self.espacios();
                    let clave = self.cadena()?;
                    self.espacios();
                    if !self.sigue(":") {
                        return None;
                    }
                    campos.push((clave, self.valor(hondura + 1)?));
                }
            }
            b'[' => {
                self.i += 1;
                let mut lista = Vec::new();
                loop {
                    self.espacios();
                    if self.sigue("]") {
                        return Some(Json::Lista(lista));
                    }
                    if !lista.is_empty() && !self.sigue(",") {
                        return None;
                    }
                    lista.push(self.valor(hondura + 1)?);
                }
            }
            b'"' => self.cadena().map(Json::Texto),
            _ if self.sigue("true") => Some(Json::Logico(true)),
            _ if self.sigue("false") => Some(Json::Logico(false)),
            _ if self.sigue("null") => Some(Json::Nulo),
            _ => {
                let desde = self.i;
                while self.letras.get(self.i).is_some_and(|c| b"+-.eE0123456789".contains(c)) {
                    self.i += 1;
                }
                std::str::from_utf8(&self.letras[desde..self.i]).ok()?.parse().ok().map(Json::Numero)
            }
        }
    }

    fn cadena(&mut self) -> Option<String> {
        if !self.sigue("\"") {
            return None;
        }
        let mut bytes = Vec::new();
        loop {
            let c = *self.letras.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(bytes).ok(),
                b'\\' => {
                    let e = *self.letras.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'n' => bytes.push(b'\n'),
                        b't' => bytes.push(b'\t'),
                        b'r' => bytes.push(b'\r'),
                        b'b' | b'f' => bytes.push(b' '),
                        b'u' => {
                            let letra = self.unicode()?;
                            bytes.extend(letra.encode_utf8(&mut [0; 4]).as_bytes());
                        }
                        otra => bytes.push(otra),
                    }
                }
                c => bytes.push(c),
            }
        }
    }

    /// Lo que sigue a `\u`. Los emojis vienen en dos partes.
    fn unicode(&mut self) -> Option<char> {
        let a = self.cuatro_digitos()?;
        if !(0xD800..0xDC00).contains(&a) {
            return Some(char::from_u32(a).unwrap_or('?'));
        }
        if !self.sigue("\\u") {
            return Some('?');
        }
        let b = self.cuatro_digitos()?;
        Some(char::from_u32(0x10000 + ((a - 0xD800) << 10) + (b.wrapping_sub(0xDC00) & 0x3FF)).unwrap_or('?'))
    }

    fn cuatro_digitos(&mut self) -> Option<u32> {
        let n = std::str::from_utf8(self.letras.get(self.i..self.i + 4)?).ok()?;
        self.i += 4;
        u32::from_str_radix(n, 16).ok()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_lo_que_corresponde() {
        let j = Json::leer(
            r#" { "general": { "properties": { "x": { "type": "color", "value": "0.1 0.2 1" } } },
            "title": "Caf\u00e9 \ud83c\udfae \"lindo\"", "type": "video", "n": [1, -2.5e1, true, null, {}], "vacio": [] } "#,
        )
        .unwrap();
        assert_eq!(j.en("type").texto(), Some("video"), "no se confunde con el de adentro");
        assert_eq!(j.en("title").texto(), Some("Café 🎮 \"lindo\""));
        assert_eq!(j.en("general").en("properties").en("x").en("value").texto(), Some("0.1 0.2 1"));
        let esperada = Json::Lista(vec![Json::Numero(1.0), Json::Numero(-25.0), Json::Logico(true), Json::Nulo, Json::Objeto(vec![])]);
        assert_eq!(j.en("n"), &esperada);
        assert_eq!(j.en("nada").en("tampoco"), &Json::Nulo);
    }

    #[test]
    fn lo_roto_no_se_cae() {
        for malo in ["", "{", "[1,", "{\"a\" 1}", "\"sin cerrar", "{\"a\":1} x", "\"\\u12\"", "nul"] {
            assert_eq!(Json::leer(malo), None, "{malo}");
        }
        assert_eq!(Json::leer(&"[".repeat(10_000)), None);
    }
}
