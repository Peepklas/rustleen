// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Las piezas que se pueden poner en la barra, en el orden y el lado que cada uno quiera.

use crate::idioma::tr;

#[derive(Clone, PartialEq, Debug)]
pub enum Modulo {
    Inicio,
    Ventana,
    Reloj,
    Musica,
    Clima,
    Cpu,
    Ram,
    Disco,
    Velocidad,
    Red,
    Volumen,
    Bateria,
    Avisos,
    /// Abre el buscador de apps.
    Buscar,
    /// Los escritorios virtuales de Windows.
    Escritorios,
    /// Lo que ocupa esta misma app.
    Peso,
    /// Un texto propio, que puede llevar datos: "CPU {cpu}".
    Texto(String),
}

/// Los que no llevan texto propio, con su clave y su nombre.
pub const TODOS: [(Modulo, &str, &str); 16] = [
    (Modulo::Inicio, "inicio", "Inicio"),
    (Modulo::Ventana, "ventana", "Ventana activa"),
    (Modulo::Reloj, "reloj", "Fecha y hora"),
    (Modulo::Musica, "musica", "Música"),
    (Modulo::Clima, "clima", "Clima"),
    (Modulo::Cpu, "cpu", "Procesador"),
    (Modulo::Ram, "ram", "Memoria del PC"),
    (Modulo::Disco, "disco", "Disco"),
    (Modulo::Velocidad, "velocidad", "Bajada y subida"),
    (Modulo::Red, "red", "Internet"),
    (Modulo::Volumen, "volumen", "Volumen"),
    (Modulo::Bateria, "bateria", "Batería"),
    (Modulo::Avisos, "avisos", "Notificaciones"),
    (Modulo::Escritorios, "escritorios", "Escritorios virtuales"),
    (Modulo::Buscar, "buscar", "Buscador de apps"),
    (Modulo::Peso, "peso", "RAM de esta app"),
];

impl Modulo {
    pub fn nombre(&self) -> String {
        match self {
            Modulo::Texto(t) if t.trim().is_empty() => tr("Texto propio").into(),
            Modulo::Texto(t) => format!("“{t}”"),
            m => TODOS.iter().find(|(x, ..)| x == m).map_or("", |t| tr(t.2)).into(),
        }
    }

    /// Una lista en una sola línea: `inicio | texto CPU {cpu} | reloj`.
    pub fn escribir(lista: &[Modulo]) -> String {
        let uno = |m: &Modulo| match m {
            // La barra vertical separa los módulos, así que dentro de un texto se guarda distinta.
            Modulo::Texto(t) => format!("texto {}", t.replace('|', "¦").replace(['\r', '\n'], " ")),
            m => TODOS.iter().find(|(x, ..)| x == m).map_or("", |t| t.1).into(),
        };
        lista.iter().map(uno).collect::<Vec<_>>().join(" | ")
    }

    pub fn leer(linea: &str) -> Vec<Modulo> {
        let uno = |t: &str| {
            let t = t.trim();
            match t.strip_prefix("texto ") {
                Some(texto) => Some(Modulo::Texto(texto.replace('¦', "|"))),
                None => TODOS.iter().find(|(_, clave, _)| *clave == t).map(|(m, ..)| m.clone()),
            }
        };
        linea.split('|').filter_map(uno).collect()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todos_los_nombres_estan_en_los_otros_idiomas() {
        let faltan: Vec<_> = TODOS.iter().map(|m| m.2).filter(|t| !crate::idioma::traducido(t)).collect();
        assert!(faltan.is_empty(), "faltan en en.txt o en pt.txt: {faltan:?}");
    }

    #[test]
    fn van_y_vuelven() {
        let lista = vec![Modulo::Inicio, Modulo::Texto("a | {hora}".into()), Modulo::Peso];
        assert_eq!(Modulo::escribir(&lista), "inicio | texto a ¦ {hora} | peso");
        assert_eq!(Modulo::leer(&Modulo::escribir(&lista)), lista);
        assert_eq!(Modulo::leer("reloj | inventado |  "), [Modulo::Reloj]);
        assert!(TODOS.iter().all(|(m, ..)| Modulo::leer(&Modulo::escribir(std::slice::from_ref(m))) == std::slice::from_ref(m)));
    }
}
