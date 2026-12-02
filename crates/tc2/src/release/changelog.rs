//! `CHANGELOG.md` de la rama de estado (F7-4, TASK-057): lo escribe quien
//! publica una release, con las mismas lineas que el mensaje del tag, por el
//! punto unico de escritura ([`estado::transaccion`]). Vive junto a
//! `ROADMAP.md` y nunca en una rama de codigo: ninguna tarea lo toca y el
//! arbol de `main` sigue siendo el de `develop`.
//!
//! - [`con_seccion`] (pura) pone la seccion `## vX.Y.Z (AAAA-MM-DD)` con sus
//!   `- <nota>` encima de la primera seccion; si la de ese tag ya esta, nada.
//! - [`PublicarChangelog`] es la operacion de estado; exige red: se calcula
//!   sobre el estado fresco y nunca queda pendiente.
//! - [`publicar`] la ejecuta con la fecha de hoy (UTC).

use std::path::Path;

use crate::contrato::{Informe, Resultado};
use crate::estado::{self, Cambio, Catalogo, Contexto, Estado, Fallo, Operacion};
use crate::git::Git;

/// Nombre de la operacion de la rama de estado.
pub const NOMBRE: &str = "changelog";

/// Cabecera fija de un `CHANGELOG.md` nuevo.
const CABECERA: &str = "# Changelog\n\nLo genera tc2 al publicar (`tc2 release` y el `finish` de un hotfix) con las notas del tag; no se edita a mano.\n\n";

/// Prefijo de la linea de encabezado de una seccion.
const SECCION: &str = "## ";

/// Si `linea` es el encabezado de la seccion de `tag` (con cualquier fecha:
/// repetir otro dia tampoco la duplica).
fn es_de(linea: &str, tag: &str) -> bool {
    linea
        .strip_prefix(SECCION)
        .and_then(|r| r.split(' ').next())
        .is_some_and(|t| t == tag)
}

/// El `CHANGELOG.md` `actual` (`None`: no existe) con la seccion de `tag`
/// del dia `fecha` y sus `notas` delante de la primera seccion; sin
/// secciones, al final. `None` si la seccion de `tag` ya esta.
pub fn con_seccion(
    actual: Option<&str>,
    tag: &str,
    fecha: &str,
    notas: &[String],
) -> Option<String> {
    let actual = actual.unwrap_or_default();
    if actual.lines().any(|l| es_de(l, tag)) {
        return None;
    }
    let mut seccion = format!("{SECCION}{tag} ({fecha})\n");
    for n in notas {
        seccion.push_str("- ");
        seccion.push_str(n);
        seccion.push('\n');
    }
    if actual.is_empty() {
        return Some(format!("{CABECERA}{seccion}"));
    }
    // Primer encabezado al principio de una linea.
    let primera = actual.match_indices(SECCION).map(|(i, _)| i).find(|i| {
        actual
            .get(..*i)
            .is_some_and(|a| a.is_empty() || a.ends_with('\n'))
    });
    Some(match primera.and_then(|i| actual.split_at_checked(i)) {
        Some((antes, despues)) => format!("{antes}{seccion}\n{despues}"),
        None => {
            let mut t = actual.to_owned();
            if !t.ends_with('\n') {
                t.push('\n');
            }
            if !t.ends_with("\n\n") {
                t.push('\n');
            }
            t.push_str(&seccion);
            t
        }
    })
}

/// Escribe en la rama de estado la seccion de una release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicarChangelog {
    tag: String,
    fecha: String,
    notas: Vec<String>,
}

impl PublicarChangelog {
    /// La seccion de `tag` del dia `fecha` (`AAAA-MM-DD`) con `notas`.
    pub fn nueva(tag: &str, fecha: &str, notas: &[String]) -> Self {
        Self {
            tag: tag.to_owned(),
            fecha: fecha.to_owned(),
            notas: notas.to_vec(),
        }
    }
}

impl Operacion for PublicarChangelog {
    fn nombre(&self) -> &str {
        NOMBRE
    }
    fn anotacion(&self) -> String {
        format!("{NOMBRE} {}", self.tag)
    }
    fn exige_red(&self) -> bool {
        // Se calcula sobre el estado fresco: sin red falla y la release se
        // repite; nunca queda pendiente (no esta en el catalogo).
        true
    }
    fn aplicar(&self, e: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let actual = e.leer(estado::CHANGELOG)?;
        Ok(
            con_seccion(actual.as_deref(), &self.tag, &self.fecha, &self.notas)
                .map(|t| Cambio::nuevo(estado::CHANGELOG, t))
                .into_iter()
                .collect(),
        )
    }
}

/// Valor de la clave `changelog=` cuando la transaccion escribio la seccion.
pub(crate) const ESCRITO: &str = "escrito";

/// Valor de la clave `changelog=` cuando la seccion ya estaba.
const SIN_CAMBIOS: &str = "sin-cambios";

/// La seccion de `tag` con `notas` y la fecha de hoy (UTC) en el
/// `CHANGELOG.md` de la rama de estado, por la transaccion lanzada desde
/// `dir` (sin regenerar `ROADMAP.md`). El valor de la clave `changelog=`:
/// [`ESCRITO`] si la escribio, `sin-cambios` si ya estaba; con otro
/// resultado, `Err` con el informe de la transaccion (repetir lo rehace).
pub(crate) fn publicar(
    g: &Git,
    dir: &Path,
    catalogo: Catalogo<'_>,
    tag: &str,
    notas: &[String],
) -> Result<&'static str, Informe> {
    let op = PublicarChangelog::nueva(tag, &crate::fecha::hoy(), notas);
    let c = estado::transaccion(&Contexto::nuevo(g, dir, catalogo, None), &op);
    match c.resultado {
        Resultado::Ok => Ok(ESCRITO),
        Resultado::SinCambios => Ok(SIN_CAMBIOS),
        _ => Err(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notas(n: &[&str]) -> Vec<String> {
        n.iter().map(|x| (*x).to_owned()).collect()
    }

    /// Sin fichero: la cabecera fija y la seccion, byte a byte.
    #[test]
    fn sin_fichero_cabecera_y_seccion_exactas() {
        let t = con_seccion(
            None,
            "v0.2.0",
            "2026-12-02",
            &notas(&["TASK-010 informes (#4)"]),
        );
        assert_eq!(
            t.as_deref(),
            Some(
                "# Changelog\n\nLo genera tc2 al publicar (`tc2 release` y el `finish` de un hotfix) con las notas del tag; no se edita a mano.\n\n## v0.2.0 (2026-12-02)\n- TASK-010 informes (#4)\n"
            )
        );
    }

    /// Con secciones: la nueva encima de la primera y el resto identico.
    #[test]
    fn con_secciones_la_nueva_va_encima_y_el_resto_queda() {
        let antes = con_seccion(None, "v0.1.0", "2026-11-30", &notas(&["a (#1)", "b (#2)"]));
        let antes = antes.unwrap_or_default();
        let t = con_seccion(Some(&antes), "v0.1.1", "2026-12-01", &notas(&["c (#3)"]));
        let t = t.unwrap_or_default();
        let (cabecera, resto) = antes.split_at(CABECERA.len());
        assert_eq!(
            t,
            format!("{cabecera}## v0.1.1 (2026-12-01)\n- c (#3)\n\n{resto}")
        );
        assert!(
            t.ends_with("## v0.1.0 (2026-11-30)\n- a (#1)\n- b (#2)\n"),
            "{t}"
        );
    }

    /// La seccion del tag ya presente (aun con otra fecha): `None`.
    #[test]
    fn seccion_presente_no_cambia_nada() {
        let t = con_seccion(None, "v0.1.0", "2026-11-30", &notas(&["a (#1)"]));
        let t = t.unwrap_or_default();
        assert_eq!(
            con_seccion(Some(&t), "v0.1.0", "2026-11-30", &notas(&["a (#1)"])),
            None
        );
        assert_eq!(con_seccion(Some(&t), "v0.1.0", "2026-12-24", &[]), None);
        // Un tag que empieza igual no es el mismo.
        assert!(con_seccion(Some(&t), "v0.1.0-rc", "2026-12-24", &[]).is_some());
    }

    /// Exige red: sin red no queda pendiente (no esta en el catalogo).
    #[test]
    fn exige_red() {
        assert!(PublicarChangelog::nueva("v0.1.0", "2026-12-02", &[]).exige_red());
    }
}
