//! Presupuesto de tokens por carril (F8-2): gasto frente a tope.
//!
//! Puro. No lee config ni ficheros: quien llama pasa el gasto
//! ([`crate::metricas::Fila::tokens_total`] o la suma que corresponda) y el
//! tope de `politica_carriles.<carril>.presupuesto_tokens`. Distinto del
//! tope del lote (`lote.presupuesto_tokens`): este es por tarea y carril.

/// Resultado de comparar el gasto con el tope del carril.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dictamen {
    /// Sin tope en el carril: no se juzga.
    SinTope,
    /// Hay tope y el gasto no lo supera (gasto ausente cuenta como 0).
    Dentro {
        /// Tokens gastados (0 si no habia dato).
        gasto: u64,
        /// Tope del carril.
        tope: u64,
    },
    /// Hay tope y el gasto lo supera.
    Excede {
        /// Tokens gastados.
        gasto: u64,
        /// Tope del carril.
        tope: u64,
    },
}

impl Dictamen {
    /// Si el gasto supera el tope.
    pub fn excede(self) -> bool {
        matches!(self, Self::Excede { .. })
    }
}

/// Compara `gasto` (`None` = sin registrar, cuenta 0 frente al tope) con
/// `tope` (`None` = sin presupuesto en el carril).
pub fn dictamen(gasto: Option<u64>, tope: Option<u64>) -> Dictamen {
    let Some(tope) = tope else {
        return Dictamen::SinTope;
    };
    let gasto = gasto.unwrap_or(0);
    if gasto > tope {
        Dictamen::Excede { gasto, tope }
    } else {
        Dictamen::Dentro { gasto, tope }
    }
}

/// Motivo cerrado cuando no hay fuente de tokens del host (Grok Build u
/// otro sin JSONL). No es 0: quien mide no inventa.
pub const SIN_FUENTE: &str = "sin-fuente";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sin_tope_no_juzga() {
        assert_eq!(dictamen(Some(9_000_000), None), Dictamen::SinTope);
        assert!(!dictamen(Some(1), None).excede());
    }

    #[test]
    fn dentro_y_excede() {
        assert_eq!(
            dictamen(Some(100), Some(100)),
            Dictamen::Dentro {
                gasto: 100,
                tope: 100
            }
        );
        assert_eq!(
            dictamen(Some(101), Some(100)),
            Dictamen::Excede {
                gasto: 101,
                tope: 100
            }
        );
        assert_eq!(
            dictamen(None, Some(100)),
            Dictamen::Dentro {
                gasto: 0,
                tope: 100
            }
        );
    }

    /// Mutacion: tratar ausencia de gasto como tope (siempre dentro) o como
    /// exceder; la regla es 0.
    #[test]
    fn sin_gasto_cuenta_cero() {
        assert!(!dictamen(None, Some(1)).excede());
        assert!(!dictamen(None, Some(0)).excede());
        assert_eq!(
            dictamen(None, Some(0)),
            Dictamen::Dentro { gasto: 0, tope: 0 }
        );
    }
}
