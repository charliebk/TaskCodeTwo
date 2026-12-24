//! De donde lee `tc2 metricas` las tareas de un repo (F8-1):
//!
//! - en un repo de la 2.0, la rama de estado ([`estado::leer`]);
//! - sin rama de estado, las carpetas de la 0.16 (`tareas/00-planificadas`
//!   .. `tareas/04-terminadas`) del commit de `develop` (o de `HEAD` si no
//!   hay `develop`), leidas en bloque como la rama de estado: [`Fuente016`]
//!   es un [`Estado`] que llama `TASK-NNN/...` a
//!   `tareas/0N-x/TASK-NNN/...`, asi que sirven [`estado::tareas`] y
//!   [`estado::es_tarea_md`] tal cual. Como taskctl, si un ID esta en dos
//!   carpetas gana la primera; `05-archivadas` no se lee.
//!
//! `Fuente016` tambien ve `tareas/ROADMAP.md` (como `ROADMAP.md` de la rama
//! de estado), para que el orden de los hitos de un proyecto 0.16 sea el
//! suyo y no el de por defecto (TASK-130).
//!
//! Solo lectura: ni `fetch`, ni worktree, ni ficheros.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::NOMBRE;
use super::fila::{Fila, con_hallazgos, fila};
use crate::contrato::{Informe, Resultado};
use crate::estado::{self, AnotacionConDueno, Estado, Fallo, Vista, anotaciones_de};
use crate::git::{self, Git, Subcomando};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::metricas as txt;
use crate::tarea::DESCARTADA;

/// Donde guarda la 0.16 el `ROADMAP.md`.
const ROADMAP_016: &str = "tareas/ROADMAP.md";

/// `TASK-NNN/...` → `tareas/0N-x/TASK-NNN/...` de las `rutas` de un commit
/// (ordenadas), y `ROADMAP.md` → `tareas/ROADMAP.md` si lo hay: solo las de las carpetas de la 0.16 que no son
/// `05-archivadas` (las partes con [`crate::migrar::ruta_016`], el unico
/// analizador de esas rutas, TASK-064c), y de cada ID solo la primera
/// carpeta en que aparece.
pub fn mapear(rutas: &[String]) -> BTreeMap<String, String> {
    let mut carpeta_de: BTreeMap<String, &str> = BTreeMap::new();
    let mut mapa = BTreeMap::new();
    for ruta in rutas {
        if ruta == ROADMAP_016 {
            mapa.insert(estado::ROADMAP.to_owned(), ruta.clone());
            continue;
        }
        let Some(r) = crate::migrar::ruta_016(ruta).filter(|r| r.estado != DESCARTADA) else {
            continue;
        };
        let primera = *carpeta_de.entry(r.tarea.to_owned()).or_insert(r.carpeta);
        if primera == r.carpeta {
            mapa.insert(format!("{}/{}", r.tarea, r.resto), ruta.clone());
        }
    }
    mapa
}

/// Las tareas de la 0.16 de un commit como un [`Estado`] de la 2.0.
#[derive(Debug)]
pub struct Fuente016<'a> {
    vista: Vista<'a>,
    mapa: BTreeMap<String, String>,
}

impl<'a> Fuente016<'a> {
    /// Sobre la vista de un commit.
    pub fn nueva(vista: Vista<'a>) -> Self {
        let mapa = mapear(&vista.rutas());
        Self { vista, mapa }
    }
}

impl Estado for Fuente016<'_> {
    fn rutas(&self) -> Vec<String> {
        self.mapa.keys().cloned().collect()
    }

    fn leer(&self, ruta: &str) -> Result<Option<String>, Fallo> {
        match self.mapa.get(ruta) {
            Some(real) => self.vista.leer(real),
            None => Ok(None),
        }
    }

    fn leer_varios(&self, rutas: &[String]) -> Result<Vec<Option<String>>, Fallo> {
        // Una ruta que no es de la 0.16 no existe aqui: `None`, sin leerla.
        let reales: Vec<String> = rutas
            .iter()
            .filter_map(|r| self.mapa.get(r).cloned())
            .collect();
        let mut leidos = self.vista.leer_varios(&reales)?.into_iter();
        Ok(rutas
            .iter()
            .map(|r| {
                if self.mapa.contains_key(r) {
                    leidos.next().flatten()
                } else {
                    None
                }
            })
            .collect())
    }
}

/// De donde salen las tareas de un [`Abierto`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origen {
    /// La rama de estado de la 2.0.
    Rama20,
    /// Las carpetas por estado de la 0.16.
    Carpetas016,
}

/// Un repo abierto: su raiz (la del worktree principal, la misma desde una
/// subcarpeta o desde un worktree de tarea) y el estado de sus tareas.
pub struct Abierto<'a> {
    /// Raiz del worktree principal.
    pub raiz: PathBuf,
    /// Sus tareas.
    pub estado: Box<dyn Estado + 'a>,
    /// De donde salen.
    pub origen: Origen,
    /// El commit fijado al abrir (la foto unica de todo lo que se lea
    /// despues: tareas, cierres y `generado`); `None` si la rama no tiene
    /// commits.
    pub sha: Option<String>,
}

/// El commit de `develop` (o de `HEAD` si no hay `develop`): de el se leen
/// las carpetas de la 0.16 y es el `develop` que publica el panel.
pub(crate) fn commit_develop(g: &Git, principal: &Path) -> Result<Option<String>, Informe> {
    for r in ["refs/heads/develop", "HEAD"] {
        if let Some(c) = git::commit_de(g, principal, NOMBRE, r)? {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

/// El repo de `dir`: la rama de estado si la hay; si no, las carpetas de la
/// 0.16 de `develop` (o `HEAD`).
pub fn abrir<'a>(g: &'a Git, dir: &Path) -> Result<Abierto<'a>, Informe> {
    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
    match estado::leer(g, &principal) {
        Ok(v) => {
            return Ok(Abierto {
                raiz: principal,
                origen: Origen::Rama20,
                sha: v.commit().map(str::to_owned),
                estado: Box::new(v),
            });
        }
        Err(i) if i.valor("motivo") == Some("sin-rama-de-estado") => {}
        Err(i) => return Err(i.renombrado(NOMBRE)),
    }
    let Some(c) = commit_develop(g, &principal)? else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "sin-commit")
            .diagnostico(
                Mensaje::nuevo(&txt::SIN_COMMIT).con("repo", principal.display().to_string()),
            ));
    };
    let vista = Vista::nueva(g, &principal, Some(c.clone())).map_err(|i| i.renombrado(NOMBRE))?;
    Ok(Abierto {
        raiz: principal,
        origen: Origen::Carpetas016,
        sha: Some(c),
        estado: Box::new(Fuente016::nueva(vista)),
    })
}

/// Quien cerro cada tarea de la rama de estado: ID → login de la anotacion
/// `finish` de su commit de cierre, leidas todas las lineas de cada commit
/// (puede llevar varias) en un solo `git log` contra el sha fijado en
/// `a`. Vale la mas antigua: es el cierre real (`finish` no se repite con
/// efecto, y una repetida no puede quitarselo a quien cerro). Nunca el autor ni el correo del commit: `finish`
/// lo lanza la persona que firma la orden y su login esta en la anotacion
/// (la identidad git local seria la del agente). En la 0.16, o sin commits,
/// vacio.
pub fn cierres(g: &Git, a: &Abierto<'_>) -> Result<BTreeMap<String, String>, Informe> {
    let mut quien = BTreeMap::new();
    let (Origen::Rama20, Some(sha)) = (a.origen, a.sha.as_deref()) else {
        return Ok(quien);
    };
    let log = git::exigir(
        g,
        &a.raiz,
        NOMBRE,
        Subcomando::Log,
        &["--format=%B%x1e", "--end-of-options", sha],
    )?;
    // Del mas reciente al mas antiguo (y, dentro de un commit, las lineas
    // de la ultima a la primera): la ultima que se lee de cada ID es la mas
    // antigua, la que vale.
    for mensaje in log.split('\u{1e}') {
        for anotacion in anotaciones_de(mensaje)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            let Some(x) = AnotacionConDueno::leer(anotacion) else {
                continue;
            };
            if x.orden != crate::ciclo::TERMINAR {
                continue;
            }
            if let Some(login) = x.asignado.login() {
                quien.insert(x.id.to_owned(), login.to_owned());
            }
        }
    }
    Ok(quien)
}

/// Si un repo con rama de estado conserva ademas carpetas `tareas/0N-*` de
/// la 0.16 en `develop` (o `HEAD`): un proyecto a medio migrar, que `abrir`
/// lee solo por la rama.
pub fn restos_016(g: &Git, a: &Abierto<'_>) -> Result<bool, Informe> {
    if a.origen != Origen::Rama20 {
        return Ok(false);
    }
    let Some(c) = commit_develop(g, &a.raiz)? else {
        return Ok(false);
    };
    let rutas = git::estado::listar_arbol(g, &a.raiz, NOMBRE, &c)?;
    Ok(mapear(&rutas).keys().any(|k| k != estado::ROADMAP))
}

/// La rama declarada en el frontmatter (`None` si falta o esta vacia).
fn rama_de(doc: &crate::tarea::Documento) -> Option<String> {
    match doc {
        crate::tarea::Documento::Formato1(t, _) => (!t.rama.is_empty()).then(|| t.rama.clone()),
        crate::tarea::Documento::Formato2(t, _) => t.rama.clone().filter(|r| !r.is_empty()),
    }
}

/// Filas, rama de cada una (paralela a las filas; no entra en [`Fila`]) e
/// ilegibles.
pub type FilasConRama = (Vec<Fila>, Vec<Option<String>>, usize);

/// Las filas de las tareas de `estado`, de `proyecto`, la rama de cada una
/// y cuantos `tarea.md` no se pudieron leer.
pub fn filas(estado: &dyn Estado, proyecto: &str) -> Result<FilasConRama, Fallo> {
    let rutas = estado.rutas();
    let leidas = estado::tareas(estado, &rutas)?;
    let mut filas = Vec::new();
    let mut ramas = Vec::new();
    let mut ilegibles = 0;
    for (ruta, doc) in &leidas {
        let Ok(doc) = doc else {
            ilegibles += 1;
            continue;
        };
        let carpeta = ruta.split_once('/').map_or("", |(c, _)| c);
        ramas.push(rama_de(doc));
        filas.push(fila_de_tarea(estado, &rutas, proyecto, carpeta, doc)?);
    }
    Ok((filas, ramas, ilegibles))
}

/// La fila de `doc`, la tarea de la carpeta `carpeta` de `estado` (cuyas
/// rutas son `rutas`), con los hallazgos de sus informes de revision: la de
/// `tc2 metricas` y la del resumen de `finish` (F8-7).
pub fn fila_de_tarea(
    estado: &dyn Estado,
    rutas: &[String],
    proyecto: &str,
    carpeta: &str,
    doc: &crate::tarea::Documento,
) -> Result<Fila, Fallo> {
    let prefijo = format!("{carpeta}/revision/");
    let archivos = revision_de(rutas, carpeta);
    let rutas_rev: Vec<String> = archivos.iter().map(|n| format!("{prefijo}{n}")).collect();
    let nombres: Vec<&str> = archivos.iter().map(String::as_str).collect();
    let leidos = estado.leer_varios(&rutas_rev)?;
    let f = fila(proyecto, doc, &nombres);
    Ok(con_hallazgos(f, doc, &nombres, &leidos))
}

/// Los nombres de los ficheros de `<carpeta>/revision/` (sin subcarpetas).
pub(crate) fn revision_de(rutas: &[String], carpeta: &str) -> Vec<String> {
    let prefijo = format!("{carpeta}/revision/");
    rutas
        .iter()
        .filter_map(|r| r.strip_prefix(prefijo.as_str()))
        .filter(|n| !n.contains('/'))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Criterio 2: el prefijo `tareas/0N-x/` se quita (la ruta corta es la
    /// de la rama de estado), solo de las carpetas de la 0.16, y un ID
    /// repetido se queda con la primera carpeta. `tareas/ROADMAP.md` se ve
    /// como `ROADMAP.md` (TASK-130, C3).
    #[test]
    fn fuente_016_mapea_rutas() {
        let rutas: Vec<String> = [
            "README.md",
            "tareas/00-planificadas/TASK-002/tarea.md",
            "tareas/04-terminadas/TASK-001/revision/informe-revision-2-x.md",
            "tareas/04-terminadas/TASK-001/tarea.md",
            "tareas/04-terminadas/TASK-002/tarea.md",
            "tareas/05-archivadas/TASK-003/tarea.md",
            "tareas/ROADMAP.md",
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        let m = mapear(&rutas);
        let claves: Vec<&str> = m.keys().map(String::as_str).collect();
        assert_eq!(
            claves,
            vec![
                "ROADMAP.md",
                "TASK-001/revision/informe-revision-2-x.md",
                "TASK-001/tarea.md",
                "TASK-002/tarea.md"
            ]
        );
        assert_eq!(
            m.get("TASK-002/tarea.md").map(String::as_str),
            Some("tareas/00-planificadas/TASK-002/tarea.md")
        );
        assert_eq!(
            m.get("ROADMAP.md").map(String::as_str),
            Some("tareas/ROADMAP.md")
        );
        assert!(claves.iter().all(|r| !r.starts_with("tareas/")));
    }

    /// Solo cuentan los informes de `revision/` mismo (uno en una
    /// subcarpeta no es una ronda) y un `tarea.md` que no se lee cuenta en
    /// `ilegibles`, sin fila.
    #[test]
    fn informes_en_subcarpeta_e_ilegibles() -> Result<(), Fallo> {
        let md =
            crate::metricas::fila::tests::md_016(&[("2026-11-01T10:00:00Z", "finish", "0.16.1")]);
        let e = crate::estado::prueba::EnMemoria::de_rutas(&[
            ("TASK-001/tarea.md", md),
            ("TASK-001/revision/informe-revision-1.md", "x".to_owned()),
            (
                "TASK-001/revision/rondas/informe-revision-9.md",
                "x".to_owned(),
            ),
            ("TASK-002/tarea.md", "no es un tarea.md".to_owned()),
        ]);
        let (f, ramas, ilegibles) = filas(&e, "p")?;
        assert_eq!(f.len(), 1);
        assert_eq!(ramas.len(), 1);
        assert_eq!(f.first().and_then(|x| x.rondas), Some(1));
        assert_eq!(ilegibles, 1);
        Ok(())
    }

    /// Criterio 1: `revision-ia-*.json` fija rondas y hallazgos en formato 2.
    #[test]
    fn fila_20_desde_revision_ia() -> Result<(), Fallo> {
        use crate::hallazgos::{Dictamen, InformeTarea};

        let t = "---\nformato: 2\nid: TASK-001\ntitulo: \"x\"\ntipo: feature\nsprint: 8\netiquetas: []\ncomplejidad: null\ncarril: null\nestado: terminada\nmotivo: null\nplan_aprobado: false\nrama: null\nasignado_a: null\nroles:\n  diseno: {modelo: null, skills: [], regla: null}\n  implementacion: {modelo: null, skills: [], regla: null}\n  revision: {agente: null, modelo: null, skills: [], regla: null}\nestimacion: null\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\ntokens_verificacion: null\ntokens_operaciones_git: null\ncreado: 2026-12-05\nactualizado: 2026-12-05\ndependencias: []\n---\n## Objetivo\n\nx.\n";
        let json = serde_json::to_string(&InformeTarea::nuevo(
            "TASK-001",
            (1, &"a".repeat(40), 1),
            ("success", Dictamen::Verde),
            "r",
            Vec::new(),
        ))
        .unwrap();
        let e = crate::estado::prueba::EnMemoria::de_rutas(&[
            ("TASK-001/tarea.md", t.to_owned()),
            ("TASK-001/revision/revision-ia-aaaaaaaaaaaa.json", json),
        ]);
        let (f, _, _) = filas(&e, "p")?;
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].rondas, Some(1));
        assert!(f[0].a_la_primera);
        Ok(())
    }
}
