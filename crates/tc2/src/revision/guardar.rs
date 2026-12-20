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
//! ([`informes_de_ultima_ronda`], TASK-055c) para exigir su Regla 4D; en
//! modo sin puertas, el del commit que se mergeo ([`md_del_commit`],
//! TASK-209c). Que informe cuenta en cada modo lo dice [`admitido`].

use crate::estado::{
    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, por_estado, tarea_propia,
};
use crate::hallazgos::{InformeTarea, Origen};
use crate::i18n::catalogo::revision as txt;
use crate::identidad::Quien;
use crate::tarea::{Asignado, EN_REVISION};

use super::{Modo, NOMBRE};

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
/// ([`GuardarRevision`]) y quienes leen ([`informes_de_ultima_ronda`],
/// [`informe_del_commit`]).
fn ruta(id: &str, sha12: &str, ext: &str) -> String {
    format!("{id}/{CARPETA}/revision-ia-{sha12}.{ext}")
}

/// El JSON de un informe guardado; ilegible (un campo de mas, otra forma),
/// `None`: no cuenta.
fn de_json(texto: &str) -> Option<InformeTarea> {
    serde_json::from_str(texto).ok()
}

/// El informe guardado de la tarea `id` para el commit `sha` (40 hex) y su
/// ruta (TASK-209b: el head que revisa `review` en modo sin puertas). Solo
/// por la ruta exacta de su `sha12` y si el `sha` del JSON es ese commit:
/// el de otro commit (una ronda anterior, o el head antes de una
/// correccion) nunca vale por el del head. Sin informe o ilegible, `None`.
pub(crate) fn informe_del_commit(
    estado: &dyn Estado,
    id: &str,
    sha: &str,
) -> Result<Option<(String, InformeTarea)>, Fallo> {
    let sha12: String = sha.chars().take(12).collect();
    let r = ruta(id, &sha12, "json");
    Ok(estado
        .leer(&r)?
        .as_deref()
        .and_then(de_json)
        .filter(|i| i.sha == sha)
        .map(|i| (r, i)))
}

/// Si un informe de origen `origen` vale para la puerta de la Regla 4D de
/// `finish` con la base en `modo` (TASK-209c, criterio 3): en `Ci` solo el
/// del check de la App revisora (un `origen: local` lo escribe quien lleva
/// la tarea); en `Local`, los dos (uno de la CI del mismo commit es prueba
/// mas fuerte). El origen sale siempre del JSON, nunca del `.md`.
pub(crate) fn admitido(modo: Modo, origen: Origen) -> bool {
    match (modo, origen) {
        (Modo::Ci { .. }, Origen::Ci) | (Modo::Local, Origen::Ci | Origen::Local) => true,
        (Modo::Ci { .. }, Origen::Local) => false,
    }
}

/// El `.md` del informe guardado de la tarea `id` para el commit `sha`
/// ([`informe_del_commit`]) si es [`admitido`] en `modo`; un `.md` ausente
/// cuenta como `""`. Sin informe de ese commit, `None` (TASK-209c: la
/// puerta 4D de `finish` sin puertas, atada al commit que se mergeo).
pub(crate) fn md_del_commit(
    estado: &dyn Estado,
    id: &str,
    sha: &str,
    modo: Modo,
) -> Result<Option<String>, Fallo> {
    let Some((json, i)) = informe_del_commit(estado, id, sha)? else {
        return Ok(None);
    };
    if !admitido(modo, i.origen) {
        return Ok(None);
    }
    let md = format!("{}.md", json.trim_end_matches(".json"));
    Ok(Some(estado.leer(&md)?.unwrap_or_default()))
}

/// Los informes guardados de la tarea `id` que son [`admitido`] en `modo`,
/// con la ruta de su JSON, en el orden de las rutas (TASK-232: el recorrido
/// que comparten [`informes_de_ultima_ronda`] y `tc2 hallazgos ronda
/// --local`). La ronda sale del JSON, no del nombre: un JSON ilegible no
/// cuenta.
pub(crate) fn informes_de_la_tarea(
    estado: &dyn Estado,
    id: &str,
    modo: Modo,
) -> Result<Vec<(String, InformeTarea)>, Fallo> {
    // El molde sin sha ni extension: `{id}/revision/revision-ia-`.
    let molde = ruta(id, "", "");
    let inicio = molde.trim_end_matches('.');
    let rutas = estado.rutas();
    let jsons: Vec<String> = rutas
        .iter()
        .filter(|r| r.strip_prefix(inicio).is_some_and(|s| s.ends_with(".json")))
        .cloned()
        .collect();
    Ok(estado
        .leer_varios(&jsons)?
        .into_iter()
        .zip(jsons)
        .filter_map(|(texto, ruta)| {
            let i = de_json(texto.as_deref()?)?;
            admitido(modo, i.origen).then_some((ruta, i))
        })
        .collect())
}

/// Los `.md` de los informes guardados de la tarea `id` en su ronda mas alta
/// (TASK-055c): todos los empatados en ella (una ronda `ligera` no sube la
/// ronda), en el orden de sus rutas. La ronda sale del JSON, no del nombre:
/// un JSON ilegible no cuenta y un `.md` ausente cuenta como `""`. Sin
/// ninguno legible, vacio. Solo cuentan los [`admitido`] en `modo`, y se
/// filtran antes de buscar la ronda mas alta (TASK-209c): un `origen: local`
/// de ronda mayor no tapa en `Ci` al de la CI.
pub(crate) fn informes_de_ultima_ronda(
    estado: &dyn Estado,
    id: &str,
    modo: Modo,
) -> Result<Vec<String>, Fallo> {
    let informes = informes_de_la_tarea(estado, id, modo)?;
    let Some(alta) = informes.iter().map(|(_, i)| i.ronda).max() else {
        return Ok(Vec::new());
    };
    let mds: Vec<String> = informes
        .iter()
        .filter(|(_, i)| i.ronda == alta)
        .map(|(j, _)| format!("{}.md", j.trim_end_matches(".json")))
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
        let ci = Modo::Ci { origen: None };
        assert_eq!(
            informes_de_ultima_ronda(&s, "TASK-001", ci),
            Ok(vec![md_a, String::new()])
        );
        assert_eq!(informes_de_ultima_ronda(&s, "TASK-002", ci), Ok(Vec::new()));
    }

    /// TASK-232 (criterio 2, unitario): `informes_de_la_tarea` da los
    /// informes [`admitido`] en el modo, con su ronda y en el orden de las
    /// rutas: un `origen: local` entra en `Local` y no en `Ci`; uno ilegible
    /// o de otra tarea, nunca.
    #[test]
    fn informes_de_la_tarea_filtra_por_modo_y_ordena() {
        let mut ficheros: Vec<(String, String)> = Vec::new();
        for (c, ronda) in [('b', 2), ('a', 1)] {
            ficheros.extend(guardado("TASK-001", c, ronda));
        }
        ficheros.extend(guardado("TASK-002", 'c', 7));
        for (r, t) in &mut ficheros {
            if r.contains("revision-ia-bbbbbbbbbbbb.json") {
                *t = t.replacen('{', "{\n  \"origen\": \"local\",", 1);
            }
        }
        let s = EnMemoria(ficheros.into_iter().collect());
        let rondas = |modo| {
            informes_de_la_tarea(&s, "TASK-001", modo)
                .map(|v| v.into_iter().map(|(r, i)| (r, i.ronda)).collect::<Vec<_>>())
        };
        assert_eq!(
            rondas(Modo::Local),
            Ok(vec![
                (
                    "TASK-001/revision/revision-ia-aaaaaaaaaaaa.json".to_owned(),
                    1
                ),
                (
                    "TASK-001/revision/revision-ia-bbbbbbbbbbbb.json".to_owned(),
                    2
                ),
            ])
        );
        assert_eq!(
            rondas(Modo::Ci { origen: None }),
            Ok(vec![(
                "TASK-001/revision/revision-ia-aaaaaaaaaaaa.json".to_owned(),
                1
            )])
        );
    }

    /// TASK-209b (unitario): el informe de un commit sale solo de la ruta de
    /// su `sha12` y si su `sha` es ese commit. Otro commit (aunque comparta
    /// los 12 primeros caracteres), uno sin informe o un JSON ilegible, nada.
    #[test]
    fn informe_del_commit_por_sha_exacto() {
        let [(ruta_a, json_a), md_a] = guardado("TASK-001", 'a', 2);
        let ilegible = guardado("TASK-001", 'e', 1)[0].clone();
        let s = EnMemoria(
            [
                (ruta_a.clone(), json_a),
                md_a,
                (
                    ilegible.0,
                    ilegible.1.replacen('{', "{\n  \"extra\": 1,", 1),
                ),
            ]
            .into_iter()
            .collect(),
        );
        let a = "a".repeat(40);
        assert_eq!(
            informe_del_commit(&s, "TASK-001", &a),
            Ok(Some((ruta_a, informe("TASK-001", 'a', 2))))
        );
        let mismo_prefijo = format!("{}b", "a".repeat(39));
        for sha in [mismo_prefijo, "f".repeat(40), "e".repeat(40)] {
            assert_eq!(informe_del_commit(&s, "TASK-001", &sha), Ok(None), "{sha}");
        }
        assert_eq!(informe_del_commit(&s, "TASK-002", &a), Ok(None));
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
