//! El informe de la revision IA en la carpeta de la tarea (F6-5), como
//! operacion de la rama de estado (precedente: `plan guardar`, F4-1).
//!
//! `tc2 review` lee el check `revision-ia` ya terminado
//! ([`crate::plataforma::Plataforma::leer_revision`], con el agente) y lo
//! publica en `TASK-NNN/revision/revision-ia-<sha12>.json`
//! (`$defs/informe-tarea` de `hallazgos.schema.json`) y `.md` (generado por
//! tc2 con el veredicto y la tabla de aceptados por `plano`, sin la prosa del
//! modelo). La CI no escribe en la rama de estado: no tiene la identidad del
//! agente (F1-6, F1-8).
//!
//! - Solo con la tarea `en-revision` y de quien la lleva (la regla de
//!   `review`).
//! - El mismo contenido que ya esta publicado: `sin-cambios`. No toca
//!   `tarea.md`.
//! - Exige red: el contenido no cabe en la anotacion.
//!
//! `finish` lee aqui los informes de la ronda mas alta
//! ([`informes_de_ultima_ronda`], TASK-055c) para exigir su Regla 4D.

use crate::estado::{
    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, por_estado, tarea_propia,
};
use crate::hallazgos::InformeTarea;
use crate::i18n::catalogo::revision as txt;
use crate::identidad::Quien;
use crate::tarea::{Asignado, EN_REVISION};

use super::NOMBRE;

/// Nombre de la operacion (en el commit y en la anotacion).
pub const NOMBRE_OP: &str = "revision-guardar";

/// Carpeta de la tarea en la que se guarda.
pub const CARPETA: &str = "revision";

/// Publicar el informe de la revision IA de una tarea.
#[derive(Debug)]
pub struct GuardarRevision {
    id: String,
    asignado: Asignado,
    sha12: String,
    json: String,
    md: String,
    pub(crate) dueno: Dueno,
}

impl GuardarRevision {
    /// Guardar `informe` en la carpeta de la tarea `id`, por `quien`.
    pub fn nueva(id: &str, quien: &Quien, informe: &InformeTarea) -> Self {
        let json = serde_json::to_string_pretty(informe).unwrap_or_default() + "\n";
        Self {
            id: id.to_owned(),
            asignado: quien.asignado(),
            sha12: informe.sha.chars().take(12).collect(),
            json,
            md: informe.markdown(),
            dueno: Dueno::default(),
        }
    }

    /// Ruta del JSON en la rama de estado.
    pub fn ruta_json(&self) -> String {
        ruta(&self.id, &self.sha12, "json")
    }

    /// Los dos ficheros que publica, con su ruta: el JSON y el `.md`.
    pub(crate) fn ficheros(&self) -> [(String, &str); 2] {
        [
            (self.ruta_json(), &self.json),
            (ruta(&self.id, &self.sha12, "md"), &self.md),
        ]
    }
}

/// Ruta en la rama de estado del informe del commit `sha12` de la tarea
/// `id` con la extension `ext`: la unica, la usan quien escribe
/// ([`GuardarRevision`]) y quien lee ([`informes_de_ultima_ronda`]).
fn ruta(id: &str, sha12: &str, ext: &str) -> String {
    format!("{id}/{CARPETA}/revision-ia-{sha12}.{ext}")
}

/// Los `.md` de los informes guardados de la tarea `id` en su ronda mas alta
/// (TASK-055c): todos los empatados en ella (una ronda `ligera` no sube la
/// ronda), en el orden de sus rutas. La ronda sale del JSON, no del nombre:
/// un JSON ilegible no cuenta y un `.md` ausente cuenta como `""`. Sin
/// ninguno legible, vacio.
pub(crate) fn informes_de_ultima_ronda(
    estado: &dyn Estado,
    id: &str,
) -> Result<Vec<String>, Fallo> {
    // El molde sin sha ni extension: `{id}/revision/revision-ia-`.
    let molde = ruta(id, "", "");
    let inicio = molde.trim_end_matches('.');
    let rutas = estado.rutas();
    let shas: Vec<&str> = rutas
        .iter()
        .filter_map(|r| r.strip_prefix(inicio)?.strip_suffix(".json"))
        .collect();
    let jsons: Vec<String> = shas.iter().map(|s| ruta(id, s, "json")).collect();
    let rondas: Vec<(u32, &str)> = estado
        .leer_varios(&jsons)?
        .into_iter()
        .zip(&shas)
        .filter_map(|(texto, sha)| {
            let informe: InformeTarea = serde_json::from_str(texto.as_deref()?).ok()?;
            Some((informe.ronda, *sha))
        })
        .collect();
    let Some(alta) = rondas.iter().map(|(r, _)| *r).max() else {
        return Ok(Vec::new());
    };
    let mds: Vec<String> = rondas
        .iter()
        .filter(|(r, _)| *r == alta)
        .map(|(_, s)| ruta(id, s, "md"))
        .collect();
    Ok(estado
        .leer_varios(&mds)?
        .into_iter()
        .map(Option::unwrap_or_default)
        .collect())
}

impl Operacion for GuardarRevision {
    fn nombre(&self) -> &str {
        NOMBRE_OP
    }

    fn anotacion(&self) -> String {
        AnotacionConDueno {
            orden: NOMBRE_OP,
            id: &self.id,
            asignado: self.asignado.clone(),
            resto: Some(&self.sha12),
        }
        .escribir()
    }

    fn exige_red(&self) -> bool {
        // El informe no cabe en la anotacion: sin red falla, nunca queda
        // pendiente.
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let (t, _) = tarea_propia(
            estado,
            &self.id,
            &self.asignado,
            NOMBRE,
            ("de-otra-persona", &txt::DE_OTRA_PERSONA),
            &self.dueno,
        )?;
        if t.estado != EN_REVISION {
            return Err(por_estado(&self.id, &t.estado, NOMBRE, &[EN_REVISION]));
        }
        let mut cambios = Vec::new();
        for (ruta, contenido) in self.ficheros() {
            if estado.leer(&ruta)?.as_deref() != Some(contenido) {
                cambios.push(Cambio::nuevo(ruta, contenido.to_owned()));
            }
        }
        Ok(cambios)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{EnMemoria, Extra, ana, guardado, informe, md};

    /// TASK-055c criterio 2 (unitario): la ronda sale del JSON, no del
    /// nombre. Los sha12 van en orden contrario a sus rondas (`a` es la 3,
    /// `f` la 1); `c` empata en la 3 sin `.md` (cuenta `""`); `e` dice ronda
    /// 9 con un campo de mas (ilegible, no cuenta).
    #[test]
    fn ultima_ronda_por_ronda_no_por_nombre() {
        let mut ficheros: Vec<(String, String)> = Vec::new();
        for (c, ronda) in [('a', 3), ('f', 1), ('c', 3), ('e', 9)] {
            ficheros.extend(guardado("TASK-001", c, ronda));
        }
        let md_a = ficheros[1].1.clone();
        ficheros.retain(|(r, _)| !r.contains("revision-ia-cccccccccccc.md"));
        for (r, t) in &mut ficheros {
            if r.contains("revision-ia-eeeeeeeeeeee.json") {
                *t = t.replacen('{', "{\n  \"extra\": 1,", 1);
            }
        }
        let s = EnMemoria(ficheros.into_iter().collect());
        assert!(md_a.contains("aaaaaaaaaaaa"), "{md_a}");
        assert_eq!(
            informes_de_ultima_ronda(&s, "TASK-001"),
            Ok(vec![md_a, String::new()])
        );
        assert_eq!(informes_de_ultima_ronda(&s, "TASK-002"), Ok(Vec::new()));
    }

    /// TASK-055c criterio 3 (unitario): con el JSON ya publicado y un `.md`
    /// antiguo sin la seccion de la Regla 4D, repetir el guardado da un solo
    /// cambio, el del `.md`, con la seccion.
    #[test]
    fn aplicar_republica_md_antiguo() {
        let yo = ana().asignado();
        let [json, (ruta_md, md_nuevo)] = guardado("TASK-001", 'a', 2);
        let antiguo = md_nuevo
            .split_once("\n## Regla 4D")
            .map(|(antes, _)| antes.to_owned())
            .unwrap_or_default();
        assert!(!antiguo.is_empty() && antiguo != md_nuevo);
        let tarea = md("TASK-001", EN_REVISION, Some(yo), Extra::default());
        let s = EnMemoria::de_rutas(&[
            ("TASK-001/tarea.md", tarea),
            (json.0.as_str(), json.1.clone()),
            (ruta_md.as_str(), antiguo),
        ]);
        let r =
            GuardarRevision::nueva("TASK-001", &ana(), &informe("TASK-001", 'a', 2)).aplicar(&s);
        assert_eq!(r, Ok(vec![Cambio::nuevo(ruta_md, md_nuevo)]));
    }
}
