//! La cadena de pasos de formato de la config 2.x (TASK-226, F9-3 parte a):
//! un registro ordenado de pasos puros `N -> N+1`, sin E/S, que
//! `tc2 actualizar` compone para llevar un proyecto 2.x anterior al
//! [`FORMATO_ACTUAL`].
//!
//! No es la migracion 0.16 -> 2.0 ([`super::formato2`], [`super::historia`]):
//! esa es un salto unico con `git subtree` y no se encadena. Aqui solo se
//! transforma el texto de `.taskcode/config.yml`; el formato del `tarea.md`
//! es otro numero y queda fuera (una 2.x que lo cambie ampliara [`Paso`]).
//!
//! Con la tabla real vacia y la constante en 2 nada de esto se ejerce en
//! produccion; las pruebas inyectan una [`Cadena`] sintetica.

use crate::config::{self, FORMATO_ACTUAL, Invalida};
use crate::i18n::Mensaje;

/// Un paso de `desde` a `hasta` (siempre `desde + 1`): transforma el texto de
/// la config, sin tocar nada fuera de el.
#[derive(Debug, Clone, Copy)]
pub struct Paso {
    pub desde: u8,
    pub hasta: u8,
    pub config: fn(&str) -> Result<String, Mensaje>,
}

/// Una tabla de pasos y el formato al que lleva.
#[derive(Debug, Clone, Copy)]
pub struct Cadena<'a> {
    pub pasos: &'a [Paso],
    pub actual: u8,
}

/// La cadena de este `tc2`: sin pasos mientras [`FORMATO_ACTUAL`] sea el
/// primero de la 2.x. Una prueba falla si se sube la constante sin añadir su
/// paso.
pub const REAL: Cadena<'static> = Cadena {
    pasos: &[],
    actual: FORMATO_ACTUAL,
};

/// Por que no sale una cadena.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorCadena {
    /// No hay paso que salga del formato `falta`.
    Hueco { falta: u8 },
    /// La tabla esta mal: un paso que no es `N -> N+1` o dos con el mismo
    /// `desde` (en el paso que sale de `desde`).
    Mal { desde: u8 },
    /// El paso que sale de `desde` fallo, o dejo la config fuera del formato
    /// final.
    Paso { desde: u8, mensaje: Mensaje },
    /// La config resultante no pasa [`config::leer`].
    Config(Invalida),
}

impl Cadena<'_> {
    /// Si `n` es un formato 2.x anterior al de esta cadena: va por sus pasos y
    /// no por la migracion de la 0.16 (por debajo de [`config::FORMATO_PRIMERO`]).
    pub fn anterior(&self, n: u8) -> bool {
        (config::FORMATO_PRIMERO..self.actual).contains(&n)
    }

    /// Los pasos de `desde` hasta `actual`, en orden. Vacia si `desde` ya es
    /// el actual (o mayor). Una tabla mal formada es error aunque el hueco no
    /// caiga en esta ruta: un registro con un paso torcido no se fia.
    pub fn ruta(&self, desde: u8) -> Result<Vec<&Paso>, ErrorCadena> {
        for (i, p) in self.pasos.iter().enumerate() {
            let repetido = self.pasos[..i].iter().any(|q| q.desde == p.desde);
            if p.desde.checked_add(1) != Some(p.hasta) || repetido {
                return Err(ErrorCadena::Mal { desde: p.desde });
            }
        }
        let mut ruta = Vec::new();
        let mut k = desde;
        while k < self.actual {
            let Some(p) = self.pasos.iter().find(|p| p.desde == k) else {
                return Err(ErrorCadena::Hueco { falta: k });
            };
            ruta.push(p);
            k = p.hasta;
        }
        Ok(ruta)
    }

    /// El texto de la config tras componer en memoria los pasos de `desde`
    /// hasta `actual`. Exige que el resultado quede en `actual`; con
    /// `actual == FORMATO_ACTUAL` exige ademas que pase [`config::leer`]
    /// completo, para no perder el rechazo `config-invalida`.
    pub fn convertir(&self, desde: u8, texto: &str) -> Result<String, ErrorCadena> {
        let mut texto = texto.to_owned();
        let mut ultimo = desde;
        for p in self.ruta(desde)? {
            texto = (p.config)(&texto).map_err(|mensaje| ErrorCadena::Paso {
                desde: p.desde,
                mensaje,
            })?;
            ultimo = p.desde;
        }
        if config::formato_de(&texto) != Ok(self.actual) {
            return Err(ErrorCadena::Paso {
                desde: ultimo,
                mensaje: Mensaje::nuevo(&crate::i18n::catalogo::actualizar::PASO_FORMATO_FINAL)
                    .con("actual", self.actual.to_string()),
            });
        }
        if self.actual == FORMATO_ACTUAL {
            config::leer(&texto).map_err(ErrorCadena::Config)?;
        }
        Ok(texto)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
pub(crate) mod prueba {
    use super::*;

    /// Cambia la linea `formato: de` por `formato: a`.
    fn subir(texto: &str, de: u8, a: u8) -> Result<String, Mensaje> {
        let viejo = format!("formato: {de}\n");
        if texto.contains(&viejo) {
            Ok(texto.replacen(&viejo, &format!("formato: {a}\n"), 1))
        } else {
            Err(sin_formato(de))
        }
    }

    /// El error de un paso de prueba: reutiliza un texto del catalogo (los
    /// literales van al catalogo, `i18n::guarda`).
    fn sin_formato(de: u8) -> Mensaje {
        Mensaje::nuevo(&crate::i18n::catalogo::actualizar::PASO_FORMATO_FINAL)
            .con("actual", de.to_string())
    }

    fn p23(t: &str) -> Result<String, Mensaje> {
        subir(t, 2, 3)
    }

    fn p34(t: &str) -> Result<String, Mensaje> {
        subir(t, 3, 4)
    }

    fn roto(_: &str) -> Result<String, Mensaje> {
        Err(sin_formato(0))
    }

    pub(crate) const PASO_2_3: Paso = Paso {
        desde: 2,
        hasta: 3,
        config: p23,
    };

    /// La «2.1 de prueba»: una cadena sintetica 2 -> 3 (decision de Carlos,
    /// TASK-226), que la parte b y las pruebas de `migrar` inyectan.
    pub(crate) const SINTETICA: Cadena<'static> = Cadena {
        pasos: &[PASO_2_3],
        actual: 3,
    };

    /// Una cadena sintetica cuyo unico paso falla.
    pub(crate) const ROTA: Cadena<'static> = Cadena {
        pasos: &[Paso {
            desde: 2,
            hasta: 3,
            config: roto,
        }],
        actual: 3,
    };

    /// C1 de TASK-226: desde el formato N salen todos los pasos en orden
    /// hasta el actual, aunque la tabla venga desordenada.
    #[test]
    fn ruta_encadena_en_orden() {
        let pasos = [
            Paso {
                desde: 3,
                hasta: 4,
                config: p34,
            },
            PASO_2_3,
        ];
        let c = Cadena {
            pasos: &pasos,
            actual: 4,
        };
        let r: Vec<(u8, u8)> = c
            .ruta(2)
            .unwrap()
            .iter()
            .map(|p| (p.desde, p.hasta))
            .collect();
        assert_eq!(r, [(2, 3), (3, 4)]);
        assert_eq!(c.ruta(3).unwrap().len(), 1);
        assert!(c.ruta(4).unwrap().is_empty());
        assert_eq!(
            c.convertir(2, "---\nformato: 2\n").unwrap(),
            "---\nformato: 4\n"
        );
    }

    /// C1: un hueco en la tabla, un paso que no es `N -> N+1` y dos pasos
    /// con el mismo `desde` son error.
    #[test]
    fn hueco_y_paso_mal_formado_son_error() {
        let paso = |desde, hasta| Paso {
            desde,
            hasta,
            config: p23,
        };
        let huecos = [paso(2, 3), paso(4, 5)];
        let c = Cadena {
            pasos: &huecos,
            actual: 5,
        };
        assert_eq!(c.ruta(2).err(), Some(ErrorCadena::Hueco { falta: 3 }));
        assert_eq!(c.ruta(1).err(), Some(ErrorCadena::Hueco { falta: 1 }));
        let salto = [paso(2, 4)];
        let c = Cadena {
            pasos: &salto,
            actual: 4,
        };
        assert_eq!(c.ruta(2).err(), Some(ErrorCadena::Mal { desde: 2 }));
        let doble = [paso(2, 3), paso(2, 3)];
        let c = Cadena {
            pasos: &doble,
            actual: 3,
        };
        assert_eq!(c.ruta(2).err(), Some(ErrorCadena::Mal { desde: 2 }));
    }

    /// C4 de TASK-227: la tabla real queda vacia (el paso 2 a 3 y `PRUEBA`
    /// solo existen bajo `cfg(test)`): ningun formato real sube todavia.
    #[test]
    fn tabla_real_vacia() {
        assert!(REAL.pasos.is_empty());
        assert_eq!(REAL.actual, FORMATO_ACTUAL);
        assert!(!REAL.anterior(FORMATO_ACTUAL));
    }

    /// C1: la tabla real lleva desde la primera 2.x hasta el formato actual;
    /// falla si alguien sube la constante sin añadir su paso.
    #[test]
    fn tabla_real_cubre_formato_actual() {
        assert_eq!(REAL.actual, FORMATO_ACTUAL);
        assert!(REAL.ruta(2).is_ok());
    }

    /// Un paso que falla, o que no deja la config en el formato final, no
    /// da texto; el resultado con el formato bueno si.
    #[test]
    fn convertir_exige_el_formato_final() {
        let texto = "---\nformato: 2\n";
        assert_eq!(SINTETICA.convertir(2, texto).unwrap(), "---\nformato: 3\n");
        assert!(matches!(
            ROTA.convertir(2, texto),
            Err(ErrorCadena::Paso { desde: 2, .. })
        ));
        // Un paso que no cambia el formato queda fuera del actual.
        let quieto = [Paso {
            desde: 2,
            hasta: 3,
            config: |t| Ok(t.to_owned()),
        }];
        let c = Cadena {
            pasos: &quieto,
            actual: 3,
        };
        assert!(matches!(
            c.convertir(2, texto),
            Err(ErrorCadena::Paso { desde: 2, .. })
        ));
    }

    /// Con la cadena real (`actual == FORMATO_ACTUAL`) la config resultante
    /// pasa `config::leer` completo: una invalida es `Config`.
    #[test]
    fn convertir_con_la_real_valida_el_esquema() {
        assert_eq!(
            REAL.convertir(2, "---\nformato: 2\n").unwrap(),
            "---\nformato: 2\n"
        );
        let r = REAL.convertir(2, "---\nformato: 2\nclave_inventada: 1\n");
        assert!(matches!(r, Err(ErrorCadena::Config(_))), "{r:?}");
    }
}
