// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

//! Deshacer y rehacer. Cada vez que termina un cambio se guarda cómo estaba todo antes, así que da lo
//! mismo si se cambió un color, se quitó un widget o se movió algo en el escritorio.

use crate::ajustes::Ajustes;
use crate::widgets::Widget;
use std::rc::Rc;

/// Cuántos cambios se pueden deshacer.
const CUANTOS: usize = 40;

/// Cómo estaba todo en un momento. Lo que no cambió se comparte con el momento anterior.
#[derive(Clone)]
pub struct Momento {
    pub ajustes: Rc<Ajustes>,
    pub widgets: Rc<Vec<Widget>>,
}

pub struct Historial {
    ahora: Momento,
    antes: Vec<Momento>,
    despues: Vec<Momento>,
}

impl Historial {
    pub fn nuevo(a: &Ajustes, w: &[Widget]) -> Self {
        Self { ahora: Momento { ajustes: Rc::new(a.clone()), widgets: Rc::new(w.to_vec()) }, antes: Vec::new(), despues: Vec::new() }
    }

    /// Terminó un cambio. Si no cambió nada de verdad, no se anota.
    pub fn anotar(&mut self, a: &Ajustes, w: &[Widget]) {
        let (iguales, mismos) = (*self.ahora.ajustes == *a, *self.ahora.widgets == *w);
        if iguales && mismos {
            return;
        }
        let nuevo = Momento {
            ajustes: if iguales { self.ahora.ajustes.clone() } else { Rc::new(a.clone()) },
            widgets: if mismos { self.ahora.widgets.clone() } else { Rc::new(w.to_vec()) },
        };
        self.antes.push(std::mem::replace(&mut self.ahora, nuevo));
        if self.antes.len() > CUANTOS {
            self.antes.remove(0);
        }
        self.despues.clear();
    }

    /// Un paso hacia atrás, o hacia adelante. Devuelve cómo tiene que quedar todo.
    pub fn mover(&mut self, atras: bool) -> Option<Momento> {
        let (de, a) = if atras { (&mut self.antes, &mut self.despues) } else { (&mut self.despues, &mut self.antes) };
        let m = de.pop()?;
        a.push(std::mem::replace(&mut self.ahora, m));
        Some(self.ahora.clone())
    }

    /// Al volver atrás, algo pudo quedar distinto de lo anotado: se toma como quedó, sin contarlo
    /// como un cambio.
    pub fn quedo(&mut self, a: &Ajustes) {
        if *self.ahora.ajustes != *a {
            self.ahora.ajustes = Rc::new(a.clone());
        }
    }

    /// Si hay algo que deshacer, y algo que rehacer.
    pub fn hay(&self) -> (bool, bool) {
        (!self.antes.is_empty(), !self.despues.is_empty())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::ajustes::Num;

    #[test]
    fn va_y_vuelve() {
        let (mut a, mut w) = (Ajustes::default(), Vec::new());
        let mut h = Historial::nuevo(&a, &w);
        h.anotar(&a, &w);
        assert_eq!(h.hay(), (false, false), "nada cambió");
        a.poner_num(Num::Letra, 120.0);
        h.anotar(&a, &w);
        w.push(Widget::en_blanco());
        h.anotar(&a, &w);
        assert_eq!(h.hay(), (true, false));
        let m = h.mover(true).unwrap();
        assert!(m.widgets.is_empty() && m.ajustes.num(Num::Letra) == 120.0);
        // Volver a anotar lo mismo no borra lo que se puede rehacer.
        h.anotar(&m.ajustes, &m.widgets);
        assert_eq!(h.hay(), (true, true));
        assert_eq!(h.mover(true).unwrap().ajustes.num(Num::Letra), 100.0);
        assert!(h.mover(true).is_none());
        assert_eq!(h.mover(false).unwrap().ajustes.num(Num::Letra), 120.0);
        // Un cambio nuevo deja atrás lo deshecho.
        a.poner_num(Num::Letra, 90.0);
        h.anotar(&a, &[]);
        assert_eq!(h.hay(), (true, false));
    }

    #[test]
    fn no_crece_para_siempre() {
        let (mut a, w) = (Ajustes::default(), Vec::new());
        let mut h = Historial::nuevo(&a, &w);
        for i in 0..200 {
            a.poner_num(Num::Letra, if i % 2 == 0 { 90.0 } else { 110.0 });
            h.anotar(&a, &w);
        }
        assert_eq!((0..200).filter(|_| h.mover(true).is_some()).count(), CUANTOS);
    }
}
