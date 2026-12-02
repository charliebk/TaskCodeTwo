//! Dobles de [`super::Plataforma`] de los tests unitarios (A8-05): el mismo
//! fichero que los de integracion, `tests/comun/plataforma.rs`, incluido con
//! `#[path]` para que haya una sola copia (4D-29).

#[path = "../../tests/comun/plataforma.rs"]
// `Apuntes` y `Nada` solo los usan los tests de integracion.
#[allow(clippy::panic, dead_code)]
mod comun;

pub(crate) use comun::{Doble, Parcial};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plataforma::Plataforma;

    struct Vacio;
    impl Parcial for Vacio {}

    /// A8-05: una operacion que el doble no espera hace `panic!` con su
    /// nombre del contrato.
    #[test]
    #[should_panic(expected = "merge-pr")]
    fn un_doble_vacio_no_admite_merge_pr() {
        let _ = Doble(Vacio).merge_pr(1, "a");
    }
}
