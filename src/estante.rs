//! El orden de las apps y cuáles están ocultas.

#[derive(Default)]
pub struct Estante {
    /// Paquete y nombre, como los dio Android
    pub hay: Vec<(String, String)>,
    /// El paquete de cada ficha. La que junta las ocultas no tiene.
    pub paquetes: Vec<String>,
    pub orden: Vec<String>,
    pub ocultas: Vec<String>,
    /// Si las ocultas se están viendo
    pub ver: bool,
}

impl Estante {
    pub fn oculta(&self, paquete: &str) -> bool {
        self.ocultas.iter().any(|o| o == paquete)
    }

    /// Las que se ven, en su orden. Las recién instaladas van al final.
    fn a_la_vista(&self) -> Vec<usize> {
        let mut r: Vec<usize> = (0..self.paquetes.len())
            .filter(|i| !self.paquetes[*i].is_empty() && !self.oculta(&self.paquetes[*i]))
            .collect();
        r.sort_by_key(|i| {
            let p = &self.paquetes[*i];
            self.orden.iter().position(|o| o == p).unwrap_or(usize::MAX)
        });
        r
    }

    pub fn cuantas_ocultas(&self) -> usize {
        self.paquetes.iter().filter(|p| self.oculta(p)).count()
    }

    /// Qué ficha va en cada lugar
    pub fn lugares(&self) -> Vec<usize> {
        let mut r = self.a_la_vista();
        if self.cuantas_ocultas() > 0 {
            r.extend(self.paquetes.iter().position(|p| p.is_empty()));
            if self.ver {
                r.extend((0..self.paquetes.len()).filter(|i| self.oculta(&self.paquetes[*i])));
            }
        }
        r
    }

    pub fn paquete_en(&self, lugar: i32) -> Option<String> {
        let i = *self.lugares().get(usize::try_from(lugar).ok()?)?;
        Some(self.paquetes[i].clone()).filter(|p| !p.is_empty())
    }

    /// Saca la app de un lugar y la pone en otro; las del medio se corren. Dice dónde quedó.
    pub fn mover(&mut self, desde: i32, hasta: i32) -> i32 {
        let mut v = self.a_la_vista();
        let d = desde as usize;
        if d >= v.len() {
            return desde;
        }
        let h = hasta.clamp(0, v.len() as i32 - 1);
        let una = v.remove(d);
        v.insert(h as usize, una);
        let nuevo: Vec<String> = v.into_iter().map(|i| self.paquetes[i].clone()).collect();
        // Las que ahora no están (ocultas o desinstaladas) quedan anotadas atrás
        let resto: Vec<String> = self
            .orden
            .drain(..)
            .filter(|o| !nuevo.contains(o))
            .collect();
        self.orden = nuevo;
        self.orden.extend(resto);
        h
    }

    /// Oculta la app, o la vuelve a mostrar
    pub fn alternar(&mut self, paquete: &str) {
        if self.oculta(paquete) {
            self.ocultas.retain(|o| o != paquete);
        } else {
            self.ocultas.push(paquete.to_string());
        }
        self.ver &= self.cuantas_ocultas() > 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con(p: &[&str]) -> Estante {
        Estante {
            paquetes: p.iter().chain(&[""]).map(|x| x.to_string()).collect(),
            ..Default::default()
        }
    }

    fn se_ven(e: &Estante) -> String {
        e.lugares()
            .iter()
            .map(|i| {
                if e.paquetes[*i].is_empty() {
                    "+"
                } else {
                    &e.paquetes[*i]
                }
            })
            .collect()
    }

    #[test]
    fn mover_corre_a_las_del_medio() {
        let mut e = con(&["a", "b", "c", "d"]);
        assert_eq!(e.mover(0, 2), 2);
        assert_eq!(se_ven(&e), "bcad");
        // Más allá del final queda última
        assert_eq!(e.mover(0, 9), 3);
        assert_eq!(se_ven(&e), "cadb");
    }

    #[test]
    fn ocultar_y_volver_a_mostrar() {
        let mut e = con(&["a", "b", "c"]);
        e.alternar("b");
        assert_eq!(se_ven(&e), "ac+");
        assert_eq!(e.paquete_en(2), None);
        // No se la puede mover más allá de las que se ven
        assert_eq!(e.mover(0, 2), 1);
        e.ver = true;
        assert_eq!(se_ven(&e), "ca+b");
        e.alternar("b");
        assert_eq!(se_ven(&e), "cab");
        assert!(!e.ver);
    }

    #[test]
    fn una_nueva_va_al_final_y_una_oculta_que_se_desinstala_no_deja_rastro() {
        let mut e = con(&["a", "b"]);
        e.mover(0, 1);
        e.alternar("a");
        e.paquetes = ["n", "b", ""].map(String::from).to_vec();
        assert_eq!(se_ven(&e), "bn");
    }
}
