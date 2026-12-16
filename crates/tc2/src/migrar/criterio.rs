//! El criterio de salida de `tc2 actualizar --plan` (TASK-064c; ADR F1-12
//! punto 4): con la base y la rama de estado ya fijadas, ¿la migracion
//! conserva lo que tenia la 0.16? Es la `criterio()` de la PoC
//! (`tareas/04-terminadas/TASK-013/poc/poc-f1-12.py`) en Rust:
//!
//! - la instantanea `{id -> titulo, estado, dependencias, sprint,
//!   etiquetas}` de la base (las carpetas de la 0.16, [`super::tareas_016`])
//!   es la de la rama de estado, y cada `tarea.md` de esta es de formato 2;
//! - el `ROADMAP.md` de la rama de estado casa por estructura con sus
//!   tareas: las mismas filas, con las mismas dependencias y terminada si o
//!   no; las descartadas no cuentan ([`roadmap`]);
//! - la base y la rama de estado no tienen `merge-base`;
//! - cada tarea tiene en la rama de estado al menos tantos commits por ruta
//!   (un `git log --name-only` por lado: 2 procesos) y tantos por
//!   `git log --follow` (uno por tarea y lado) como en la base.
//!
//! Solo lee: ni refs, ni indice, ni arbol de trabajo.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{NOMBRE, error_de, ruta_016, tareas_016};
use crate::contrato::{Informe, Resultado};
use crate::estado::{Estado, Vista};
use crate::estado::{es_tarea_md, tareas};
use crate::git::{self, Git, Subcomando};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;
use crate::tarea::{DESCARTADA, Documento, TERMINADA, id_de_carpeta};

/// El `ROADMAP.md` de la rama de estado (el de `tareas/`, en la raiz).
const ROADMAP: &str = "ROADMAP.md";

/// Cuantos problemas nombra el diagnostico, como mucho.
const NOMBRADOS: usize = 5;

/// Lo que la instantanea compara de cada tarea.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Foto {
    pub titulo: String,
    pub estado: String,
    pub dependencias: Vec<String>,
    pub sprint: u32,
    pub etiquetas: Vec<String>,
}

impl Foto {
    /// La foto de un `tarea.md` ya leido. En la 0.16 el estado es el de la
    /// carpeta (`estado_016`); en formato 2, el del frontmatter.
    fn de(doc: &Documento, estado_016: Option<&str>) -> Self {
        match doc {
            Documento::Formato1(t, _) => Self {
                titulo: t.titulo.clone(),
                estado: estado_016.unwrap_or(&t.estado).to_owned(),
                dependencias: t.dependencias.clone(),
                sprint: t.sprint,
                etiquetas: t.etiquetas.clone(),
            },
            Documento::Formato2(t, _) => Self {
                titulo: t.titulo.clone(),
                estado: t.estado.clone(),
                dependencias: t.dependencias.clone(),
                sprint: t.sprint,
                etiquetas: t.etiquetas.clone(),
            },
        }
    }
}

/// Una instantanea: la foto de cada ID (`None` si su `tarea.md` no se lee).
pub(super) type Instantanea = BTreeMap<String, Option<Foto>>;

/// `id: campo` por cada campo que difiere entre `antes` y `despues`
/// (tambien una tarea que falta en un lado o no se lee), ordenado.
pub(super) fn diferencias(antes: &Instantanea, despues: &Instantanea) -> Vec<String> {
    let ids: BTreeSet<&String> = antes.keys().chain(despues.keys()).collect();
    let mut v = Vec::new();
    for id in ids {
        let (a, d) = (
            antes.get(id).cloned().flatten(),
            despues.get(id).cloned().flatten(),
        );
        let (Some(a), Some(d)) = (a, d) else {
            v.push(format!("{id}: tarea"));
            continue;
        };
        let campos = [
            ("titulo", a.titulo != d.titulo),
            ("estado", a.estado != d.estado),
            ("dependencias", a.dependencias != d.dependencias),
            ("sprint", a.sprint != d.sprint),
            ("etiquetas", a.etiquetas != d.etiquetas),
        ];
        v.extend(
            campos
                .iter()
                .filter(|(_, distinto)| *distinto)
                .map(|(c, _)| format!("{id}: {c}")),
        );
    }
    v
}

/// Una fila del ROADMAP por estructura: dependencias ordenadas y si esta
/// terminada.
type Fila = (Vec<String>, bool);

/// `{id -> (dependencias, terminada)}` de las tablas del `ROADMAP.md` de la
/// 0.16 (`roadmap_estructura()` de la PoC): cada bloque de lineas `|` es
/// una tabla ([`crate::tabla_md::tabla`]) con las columnas `Tarea`,
/// `Depende de` y `Estado`. `—`, `-` o nada son ninguna dependencia; la
/// columna `Estado` es derivada («✅ terminada», «lista para empezar»...):
/// solo cuenta si dice `terminada`.
pub(super) fn roadmap(texto: &str) -> BTreeMap<String, Fila> {
    let mut filas = BTreeMap::new();
    let mut bloque = String::new();
    for l in texto.lines().chain(std::iter::once("")) {
        if l.trim_start().starts_with('|') {
            bloque.push_str(l);
            bloque.push('\n');
            continue;
        }
        for f in crate::tabla_md::tabla(&bloque) {
            let celda = |c: &str| crate::tabla_md::celda(&f, c).unwrap_or_default();
            let Some(id) = id_de_carpeta(celda("Tarea")) else {
                continue;
            };
            let mut deps: Vec<String> = match celda("Depende de") {
                "" | "-" | "—" => Vec::new(),
                d => d.split(',').map(|x| x.trim().to_owned()).collect(),
            };
            deps.sort();
            filas.insert(id, (deps, celda("Estado").contains(TERMINADA)));
        }
        bloque.clear();
    }
    filas
}

/// Las filas que el ROADMAP deberia tener segun `despues`: las tareas que
/// no estan descartadas.
pub(super) fn vivas(despues: &Instantanea) -> BTreeMap<String, Fila> {
    despues
        .iter()
        .filter_map(|(id, f)| {
            let f = f.as_ref()?;
            (f.estado != DESCARTADA).then(|| {
                let mut deps = f.dependencias.clone();
                deps.sort();
                (id.clone(), (deps, f.estado == TERMINADA))
            })
        })
        .collect()
}

/// Los IDs cuya fila difiere entre `roadmap` y `vivas` (o falta en uno).
fn filas_distintas(
    roadmap: &BTreeMap<String, Fila>,
    vivas: &BTreeMap<String, Fila>,
) -> Vec<String> {
    let ids: BTreeSet<&String> = roadmap.keys().chain(vivas.keys()).collect();
    ids.into_iter()
        .filter(|id| roadmap.get(*id) != vivas.get(*id))
        .cloned()
        .collect()
}

/// Lo que mide el criterio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Criterio {
    /// Tareas en la base y en la rama de estado.
    pub antes: usize,
    pub despues: usize,
    /// `tarea.md` de la rama de estado en formato 2.
    pub formato2: usize,
    /// [`diferencias`] de las instantaneas.
    pub diferencias: Vec<String>,
    /// IDs cuya fila del ROADMAP no casa ([`filas_distintas`]).
    pub roadmap: Vec<String>,
    /// El `merge-base` de la base y la rama de estado, si lo hay.
    pub merge_base: Option<String>,
    /// Tareas de la base con al menos tantos commits por ruta, y por
    /// `--follow`, en la rama de estado.
    pub historia: usize,
    pub follow: usize,
    /// Las tareas con menos historia: `id ruta e/b follow e/b`.
    pub cortas: Vec<String>,
}

impl Criterio {
    /// Todo se conserva.
    pub fn verde(&self) -> bool {
        self.diferencias.is_empty()
            && self.despues == self.antes
            && self.formato2 == self.antes
            && self.roadmap.is_empty()
            && self.merge_base.is_none()
            && self.historia == self.antes
            && self.follow == self.antes
    }

    /// `informe` con las claves del criterio.
    pub fn claves(&self, informe: Informe) -> Informe {
        let de = |n: usize| format!("{n}/{}", self.antes);
        informe
            .con("tareas", format!("{}/{}", self.despues, self.antes))
            .con("formato2", de(self.formato2))
            .con("diferencias", self.diferencias.len().to_string())
            .con(
                "roadmap",
                if self.roadmap.is_empty() {
                    "iguales"
                } else {
                    "distinto"
                },
            )
            .con(
                "merge-base",
                self.merge_base.clone().unwrap_or_else(|| "ninguna".into()),
            )
            .con("historia", de(self.historia))
            .con("follow", de(self.follow))
    }

    /// En rojo, `rechazada motivo=criterio` con sus claves y un diagnostico
    /// que nombra los primeros problemas; en verde, `Ok`.
    pub fn exigir(&self) -> Result<(), Informe> {
        if self.verde() {
            return Ok(());
        }
        let problemas: Vec<String> = self
            .diferencias
            .iter()
            .cloned()
            .chain(self.roadmap.iter().map(|id| format!("{id}: {ROADMAP}")))
            .chain(self.cortas.iter().cloned())
            .take(NOMBRADOS)
            .collect();
        let i = Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "criterio");
        Err(self.claves(i).diagnostico(
            Mensaje::nuevo(&txt::CRITERIO_ROJO).con("problemas", problemas.join("; ")),
        ))
    }
}

/// El criterio de la migracion de `base` (el commit de la 0.16) a la rama
/// de estado en `estado` (su SHA), leyendo desde `principal`.
pub(super) fn evaluar(
    g: &Git,
    principal: &Path,
    base: &str,
    estado: &str,
) -> Result<Criterio, Informe> {
    let vista_base =
        Vista::nueva(g, principal, Some(base.to_owned())).map_err(|i| i.renombrado(NOMBRE))?;
    let de_la_base = tareas_016(&vista_base)?;
    let antes: Instantanea = de_la_base
        .iter()
        .map(|t| {
            let foto = t
                .texto
                .as_deref()
                .and_then(|x| crate::tarea::leer(x).ok())
                .map(|d| Foto::de(&d, Some(t.estado)));
            (t.id.clone(), foto)
        })
        .collect();

    let vista_estado =
        Vista::nueva(g, principal, Some(estado.to_owned())).map_err(|i| i.renombrado(NOMBRE))?;
    let leidas = tareas(&vista_estado, &vista_estado.rutas()).map_err(error_de)?;
    let mut despues = Instantanea::new();
    let mut formato2 = 0;
    for (ruta, leida) in &leidas {
        let Some(id) = ruta.split_once('/').and_then(|(c, _)| id_de_carpeta(c)) else {
            continue;
        };
        formato2 += usize::from(matches!(leida, Ok(Documento::Formato2(..))));
        despues.insert(id, leida.as_ref().ok().map(|d| Foto::de(d, None)));
    }
    let texto_roadmap = vista_estado
        .leer(ROADMAP)
        .map_err(error_de)?
        .unwrap_or_default();

    let merge_base = git::correr(g, principal, NOMBRE, Subcomando::MergeBase, &[base, estado])?;
    let merge_base = match merge_base.codigo {
        0 => Some(merge_base.stdout.trim().to_owned()),
        1 if merge_base.stdout.trim().is_empty() => None,
        _ => {
            return Err(Informe::nuevo(NOMBRE, Resultado::Error)
                .diagnostico(git::git_fallo(Subcomando::MergeBase, &merge_base)));
        }
    };

    let por_ruta_base = commits_por_tarea(g, principal, base, &["tareas/"], |f| {
        ruta_016(f).filter(|r| r.resto == "tarea.md").map(|r| r.id)
    })?;
    let por_ruta_estado = commits_por_tarea(g, principal, estado, &[], id_en_la_rama_de_estado)?;
    let (mut historia, mut follow, mut cortas) = (0, 0, Vec::new());
    for t in &de_la_base {
        let (n_base, n_estado) = (
            por_ruta_base.get(&t.id).copied().unwrap_or(0),
            por_ruta_estado.get(&t.id).copied().unwrap_or(0),
        );
        let f_base = seguidos(g, principal, base, &t.ruta)?;
        let f_estado = seguidos(g, principal, estado, &format!("{}/tarea.md", t.id))?;
        historia += usize::from(n_estado >= n_base);
        follow += usize::from(f_estado >= f_base);
        if n_estado < n_base || f_estado < f_base {
            cortas.push(format!(
                "{}: ruta {n_estado}/{n_base} follow {f_estado}/{f_base}",
                t.id
            ));
        }
    }

    let vivas = vivas(&despues);
    Ok(Criterio {
        antes: antes.len(),
        despues: despues.len(),
        formato2,
        diferencias: diferencias(&antes, &despues),
        roadmap: filas_distintas(&roadmap(&texto_roadmap), &vivas),
        merge_base,
        historia,
        follow,
        cortas,
    })
}

/// El ID de un `tarea.md` de la historia de la rama de estado: en la raiz
/// (`TASK-001/tarea.md`, tras el aplanado) o en su carpeta de la 0.16
/// (`04-terminadas/TASK-001/tarea.md`, los commits del split).
fn id_en_la_rama_de_estado(ruta: &str) -> Option<String> {
    if es_tarea_md(ruta) {
        return ruta.split_once('/').and_then(|(c, _)| id_de_carpeta(c));
    }
    ruta_016(&format!("tareas/{ruta}"))
        .filter(|r| r.resto == "tarea.md")
        .map(|r| r.id)
}

/// Cuantos commits de `desde` tocan el `tarea.md` de cada tarea, con un
/// solo `git log --name-only` (limitado a `rutas`): `id_de` da la tarea de
/// cada fichero. Un commit de merge no lista ficheros sin `-m`, asi que no
/// cuenta en ningun lado.
fn commits_por_tarea(
    g: &Git,
    principal: &Path,
    desde: &str,
    rutas: &[&str],
    id_de: impl Fn(&str) -> Option<String>,
) -> Result<BTreeMap<String, usize>, Informe> {
    let mut args = vec!["--format=%x00%H", "--name-only", desde, "--"];
    args.extend_from_slice(rutas);
    let log = git::exigir(g, principal, NOMBRE, Subcomando::Log, &args)?;
    let mut cuenta = BTreeMap::new();
    for commit in log.split('\0').filter(|c| !c.trim().is_empty()) {
        let ids: BTreeSet<String> = commit.lines().skip(1).filter_map(&id_de).collect();
        for id in ids {
            *cuenta.entry(id).or_insert(0) += 1;
        }
    }
    Ok(cuenta)
}

/// Cuantos commits de `desde` da `git log --follow` sobre `ruta`.
fn seguidos(g: &Git, principal: &Path, desde: &str, ruta: &str) -> Result<usize, Informe> {
    let log = git::exigir(
        g,
        principal,
        NOMBRE,
        Subcomando::Log,
        &["--follow", "--format=%H", desde, "--", ruta],
    )?;
    Ok(log.lines().filter(|l| !l.trim().is_empty()).count())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::git::prueba::sh;
    use crate::migrar::historia::{
        self,
        tests::{preparar, repo_016},
    };

    /// Un `tarea.md` de la 0.16 con `dependencias`.
    fn tarea_016(id: &str, dependencias: &str) -> String {
        format!(
            "---\nid: {id}\ntitulo: \"Uno\"\ntipo: feature\nsprint: 2\netiquetas: [web]\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: planificada\nplan_aprobado: false\nrama: feature/x\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: {dependencias}\n---\n## Objetivo\n\nUno.\n"
        )
    }

    fn foto(texto: &str, estado_016: Option<&str>) -> Option<Foto> {
        Some(Foto::de(&crate::tarea::leer(texto).unwrap(), estado_016))
    }

    /// C1: la tarea convertida a formato 2 tiene la misma foto que la de la
    /// 0.16; si en la rama de estado le falta una dependencia, la
    /// instantanea lo dice (y solo eso). Mutacion: comparar solo titulo y
    /// estado.
    #[test]
    fn instantanea_detecta_una_dependencia_borrada() {
        let v1 = tarea_016("TASK-002", "[TASK-001]");
        let v2 = crate::migrar::tarea_2(&v1, "planificada").unwrap().unwrap();
        assert!(v2.contains("TASK-001"), "{v2}");
        let antes = Instantanea::from([("TASK-002".to_owned(), foto(&v1, Some("planificada")))]);
        let igual = Instantanea::from([("TASK-002".to_owned(), foto(&v2, None))]);
        assert_eq!(diferencias(&antes, &igual), Vec::<String>::new());

        let sin_dep = v2.replace("dependencias: [\"TASK-001\"]", "dependencias: []");
        assert_ne!(sin_dep, v2, "el formato 2 escribe las dependencias asi");
        let borrada = Instantanea::from([("TASK-002".to_owned(), foto(&sin_dep, None))]);
        assert_eq!(diferencias(&antes, &borrada), ["TASK-002: dependencias"]);

        // Una tarea que falta o no se lee tambien es una diferencia.
        let falta = Instantanea::from([("TASK-003".to_owned(), None)]);
        assert_eq!(
            diferencias(&antes, &falta),
            ["TASK-002: tarea", "TASK-003: tarea"]
        );
    }

    /// C1: el ROADMAP casa por estructura (tablas por hito, columnas con
    /// otros espacios, dependencias en otro orden) y las descartadas no
    /// cuentan; una dependencia o un estado distintos, o una fila de mas,
    /// no casan. Mutaciones: contar descartadas, comparar byte a byte.
    #[test]
    fn roadmap_por_estructura_sin_descartadas() {
        let texto = "# Roadmap\n\n## H1\n\n| Paso | Tarea | Título | Complejidad | Depende de | Estado |\n|---|---|---|---|---|---|\n| — | TASK-001 | Uno | — | — | ✅ terminada |\n| 1 |TASK-003| Tres | — | TASK-002 ,  TASK-001 | espera a TASK-002 |\n\n- **En marcha:** TASK-002\n\n## H2\n\n| Paso | Tarea | Título | Complejidad | Depende de | Estado |\n|---|---|---|---|---|---|\n| 1 | TASK-002 | Dos | — | TASK-001 | lista para empezar |\n";
        let f = |estado: &str, deps: &[&str]| {
            Some(Foto {
                titulo: "x".into(),
                estado: estado.into(),
                dependencias: deps.iter().map(|d| (*d).to_owned()).collect(),
                sprint: 1,
                etiquetas: Vec::new(),
            })
        };
        let despues = Instantanea::from([
            ("TASK-001".to_owned(), f("terminada", &[])),
            ("TASK-002".to_owned(), f("planificada", &["TASK-001"])),
            (
                "TASK-003".to_owned(),
                f("planificada", &["TASK-001", "TASK-002"]),
            ),
            ("TASK-004".to_owned(), f("descartada", &[])),
        ]);
        let rm = roadmap(texto);
        assert_eq!(rm.len(), 3, "{rm:?}");
        assert_eq!(filas_distintas(&rm, &vivas(&despues)), Vec::<String>::new());

        let mut otra = despues.clone();
        otra.insert("TASK-003".into(), f("planificada", &["TASK-001"]));
        otra.insert("TASK-001".into(), f("en-curso", &[]));
        assert_eq!(
            filas_distintas(&rm, &vivas(&otra)),
            ["TASK-001", "TASK-003"]
        );
        let con_fila_de_mas = texto.replace(
            "| 1 | TASK-002 |",
            "| 2 | TASK-004 | Cuatro | — | — | descartada |\n| 1 | TASK-002 |",
        );
        assert_eq!(
            filas_distintas(&roadmap(&con_fila_de_mas), &vivas(&despues)),
            ["TASK-004"]
        );
    }

    /// C1 y C4: sobre una migracion real (`repo_016`), el criterio esta en
    /// verde con todas sus claves; una rama de estado con el mismo arbol
    /// pero colgada de la base tiene `merge-base` y lo pone en rojo, sin
    /// mover ninguna ref. Mutacion: aceptar `merge-base` no vacio.
    #[test]
    fn evaluar_en_un_repo_real() {
        let (d, g) = repo_016("criterio-real");
        let (r, base, plan, config_2) = preparar(&d, &g);
        let h = historia::construir(&g, &r, &base, &plan, &config_2).unwrap();
        let refs = sh(&d, &r, &["for-each-ref"]).unwrap();
        let c = evaluar(&g, &r, &base, &h.formato2).unwrap();
        assert!(c.verde(), "{c:?}");
        assert_eq!((c.antes, c.historia, c.follow), (2, 2, 2), "{c:?}");
        assert!(c.exigir().is_ok());
        let i = c.claves(Informe::nuevo(NOMBRE, Resultado::Ok));
        assert_eq!(
            i.linea(),
            "actualizar ok tareas=2/2 formato2=2/2 diferencias=0 roadmap=iguales merge-base=ninguna historia=2/2 follow=2/2"
        );

        let arbol = format!("{}^{{tree}}", h.formato2);
        let colgada = sh(&d, &r, &["commit-tree", &arbol, "-p", &base, "-m", "x"]).unwrap();
        let c = evaluar(&g, &r, &base, &colgada).unwrap();
        assert_eq!(c.merge_base.as_deref(), Some(base.as_str()), "{c:?}");
        assert!(c.diferencias.is_empty() && c.roadmap.is_empty(), "{c:?}");
        assert!(!c.verde());
        let e = c.exigir().unwrap_err();
        assert_eq!(e.valor("motivo"), Some("criterio"));
        assert_eq!(e.valor("merge-base"), Some(base.as_str()));
        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), refs);
    }
}
