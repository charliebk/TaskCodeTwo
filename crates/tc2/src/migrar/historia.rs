//! La historia de `tc2 actualizar` (TASK-186; ADR F1-12 punto 3): los
//! commits que pasan `tareas/` de la 0.16 a la rama de estado de la 2.0 y el
//! proyecto a formato 2, construidos con plumbing sobre el SHA `base` (no
//! sobre `HEAD`) y sin tocar ningun worktree ni el indice del repo.
//!
//! [`construir`] solo crea objetos:
//! 1. el split (`git subtree split -P tareas <base>`), huerfano y con la
//!    historia de `tareas/`;
//! 2. el aplanado: los mismos objetos, byte a byte y con su modo, en
//!    `<ID>/...` en vez de `<carpeta>/<ID-slug>/...`, sin los `.gitkeep` de
//!    las carpetas y con el trailer `Migrado-desde: <base>`;
//! 3. el commit de formato 2: cada `tarea.md` convertido por
//!    [`super::tarea_2`], el mismo camino que el `hash` del plan, y el
//!    legado de ficheros bajo `legado/`, cada uno con el `blob=` o el
//!    `hash=` de su accion (TASK-212b);
//! 4. la rama de formato 2: el arbol de `base` sin `tareas/`, con `/tareas/`
//!    en el `.gitignore` y la config de formato 2, y `base` como padre.
//!
//! [`fijar`] escribe las dos refs al final: `actualizar/formato-2` con
//! `branch` (sin `-f`) y `taskcodetwo/tareas` con
//! [`crate::estado::adelantar`], solo por fast-forward. Ni `switch` ni
//! montaje ni vuelta atras: son de TASK-187, que es quien la despacha.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{CARPETAS, NOMBRE, Plan};
use crate::contrato::{Informe, Resultado};
use crate::estado::Tareas;
use crate::git::estado::{self as ge, Entrada};
use crate::git::{self, Cambio, Git, Subcomando};
use crate::huella::{RAMA_ESTADO, RAMA_FORMATO_2};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;

/// Los SHA de los cuatro commits de la historia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Historia {
    pub split: String,
    pub aplanado: String,
    pub formato2: String,
    pub rama_formato2: String,
}

/// Una tarea del plan: su carpeta bajo `tareas/`, su destino, su estado y
/// el hash del `tarea.md` de formato 2.
pub(super) struct Movimiento<'a> {
    pub origen: &'a str,
    pub destino: &'a str,
    pub estado: &'a str,
    pub hash: Option<&'a str>,
}

/// Un rechazo de `actualizar` con su motivo y su diagnostico; lo comparten
/// la historia y el informe (TASK-212c).
pub(super) fn rechazada(motivo: &'static str, m: Mensaje) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", motivo)
        .diagnostico(m)
}

/// Si `git subtree` esta instalado (en Alpine y en Fedora/RHEL es un
/// paquete aparte): `git subtree -h` lo dice sin escribir nada. Sin el,
/// `rechazada motivo=sin-subtree`.
pub fn comprobar_subtree(g: &Git, principal: &Path) -> Result<(), Informe> {
    let s = git::correr(g, principal, NOMBRE, Subcomando::Subtree, &["-h"])?;
    if format!("{}{}", s.stdout, s.stderr).contains("git subtree") {
        Ok(())
    } else {
        Err(rechazada("sin-subtree", Mensaje::nuevo(&txt::SIN_SUBTREE)))
    }
}

/// Una rama de estado o de formato 2 que ya existe no se toca: el split es
/// huerfano y no la adelanta por fast-forward (decision de Carlos,
/// 2026-12-11).
fn sin_ramas_previas(g: &Git, principal: &Path) -> Result<(), Informe> {
    for (rama, motivo) in [
        (RAMA_ESTADO, "rama-de-estado-previa"),
        (RAMA_FORMATO_2, "rama-formato-2-previa"),
    ] {
        if git::commit_de(g, principal, NOMBRE, &format!("refs/heads/{rama}"))?.is_some() {
            return Err(rechazada(
                motivo,
                Mensaje::nuevo(&txt::RAMA_PREVIA).con("rama", rama),
            ));
        }
    }
    Ok(())
}

fn movimientos(plan: &Plan) -> Vec<Movimiento<'_>> {
    plan.acciones
        .iter()
        .filter(|a| a.clase == "tarea")
        .filter_map(|a| {
            Some(Movimiento {
                origen: a.ruta.strip_prefix("tareas/")?,
                destino: a.valor("a")?,
                estado: a.valor("estado")?,
                hash: a.valor("hash"),
            })
        })
        .collect()
}

/// Las entradas del legado de ficheros del plan (TASK-212b), en su destino
/// `a=`: lo versionado, con el objeto y el modo de `base` si su `blob=` es
/// el del plan; lo de `.git/taskcode/`, con los bytes de `plan.locales` (la
/// lectura del plan) si su sha256 es el `hash=` del plan, escritos con
/// [`ge::blobs_de_bytes`]. Si no, `rechazada motivo=plan-distinto`.
fn de_legado(
    g: &Git,
    principal: &Path,
    plan: &Plan,
    base: &[Entrada],
) -> Result<Vec<Entrada>, Informe> {
    let por_ruta: BTreeMap<&str, &Entrada> = base.iter().map(|e| (e.ruta.as_str(), e)).collect();
    let distinto = |ruta: &str| {
        rechazada(
            "plan-distinto",
            Mensaje::nuevo(&txt::HASH_DISTINTO).con("tarea", ruta),
        )
    };
    let mut v = Vec::new();
    let mut locales = Vec::new();
    for a in plan
        .acciones
        .iter()
        .filter(|a| a.clase == "legado" && a.decision == "legado")
    {
        let Some(destino) = a.valor("a") else {
            return Err(distinto(&a.ruta));
        };
        match (a.valor("blob"), a.valor("hash")) {
            (Some(blob), None) => match por_ruta.get(a.ruta.as_str()) {
                Some(e) if e.sha == blob => v.push(Entrada {
                    ruta: destino.to_owned(),
                    ..(*e).clone()
                }),
                _ => return Err(distinto(&a.ruta)),
            },
            (None, Some(hash)) => match plan.locales.get(&a.ruta) {
                Some(b) if distribucion::sha256::hex(b) == hash => {
                    locales.push((destino.to_owned(), b.clone()));
                }
                _ => return Err(distinto(&a.ruta)),
            },
            _ => return Err(distinto(&a.ruta)),
        }
    }
    v.extend(ge::blobs_de_bytes(g, principal, NOMBRE, &locales)?);
    Ok(v)
}

/// Las entradas del split en su sitio de la 2.0: lo de una carpeta de tarea
/// del plan pasa a `<destino>/...`; el `.gitkeep` de una carpeta de estado
/// se va (ADR F1-12); lo demas (`ROADMAP.md`, ficheros sueltos) se queda
/// donde esta. Dos entradas en la misma ruta son un error. El informe de
/// `--informe` nombra con ella donde busca cada fichero (TASK-212c).
pub(super) fn aplanar(
    entradas: &[Entrada],
    movs: &[Movimiento<'_>],
) -> Result<Vec<Entrada>, Informe> {
    let por_origen: BTreeMap<&str, &str> = movs.iter().map(|m| (m.origen, m.destino)).collect();
    let mut vistas = BTreeSet::new();
    let mut v = Vec::with_capacity(entradas.len());
    for e in entradas {
        let mut partes = e.ruta.splitn(3, '/');
        let (carpeta, id, resto) = (partes.next(), partes.next(), partes.next());
        let ruta = match (carpeta, id, resto) {
            (Some(c), Some(i), Some(r)) if por_origen.contains_key(format!("{c}/{i}").as_str()) => {
                format!("{}/{r}", por_origen[format!("{c}/{i}").as_str()])
            }
            (Some(c), Some(".gitkeep"), None) if CARPETAS.iter().any(|(k, _)| *k == c) => {
                continue;
            }
            _ => e.ruta.clone(),
        };
        if !vistas.insert(ruta.clone()) {
            return Err(rechazada(
                "destino-repetido",
                Mensaje::nuevo(&txt::DESTINO_REPETIDO).con("ruta", ruta),
            ));
        }
        v.push(Entrada { ruta, ..e.clone() });
    }
    Ok(v)
}

/// Los cuatro commits de la historia sobre `base`, sin escribir ninguna
/// ref. `plan` es el que dio [`super::planificar`] sobre `base` y
/// `config_2`, la config de formato 2 ya convertida (`--config`).
pub fn construir(
    g: &Git,
    principal: &Path,
    base: &str,
    plan: &Plan,
    config_2: &str,
) -> Result<Historia, Informe> {
    comprobar_subtree(g, principal)?;
    sin_ramas_previas(g, principal)?;
    let movs = movimientos(plan);
    if let Some(m) = movs.iter().find(|m| m.hash.is_none()) {
        return Err(rechazada(
            "no-convertible",
            Mensaje::nuevo(&txt::TAREA_SIN_HASH).con("tarea", m.origen),
        ));
    }
    let split = git::exigir(
        g,
        principal,
        NOMBRE,
        Subcomando::Subtree,
        &["split", "-P", "tareas", base],
    )?;
    let split = split.lines().last().unwrap_or_default().trim().to_owned();
    let aplanadas = aplanar(&ge::entradas_de_arbol(g, principal, NOMBRE, &split)?, &movs)?;
    let aplanado = ge::construir_commit_de_entradas(
        g,
        principal,
        NOMBRE,
        Some(&split),
        &aplanadas,
        &[],
        &format!("taskcodetwo: tareas/ aplanada\n\n{}\n", trailer(base)),
    )?;

    let rutas: Vec<String> = movs
        .iter()
        .map(|m| format!("tareas/{}/tarea.md", m.origen))
        .collect();
    let refs: Vec<&str> = rutas.iter().map(String::as_str).collect();
    let textos = ge::leer_blobs(g, principal, NOMBRE, base, &refs)?;
    let mut cambios = Vec::with_capacity(movs.len());
    for (m, texto) in movs.iter().zip(textos) {
        let nuevo = match texto.as_deref().and_then(|t| super::tarea_2(t, m.estado)) {
            Some(Ok(n)) => n,
            _ => {
                return Err(rechazada(
                    "no-convertible",
                    Mensaje::nuevo(&txt::TAREA_SIN_HASH).con("tarea", m.origen),
                ));
            }
        };
        if Some(distribucion::sha256::hex(nuevo.as_bytes()).as_str()) != m.hash {
            return Err(rechazada(
                "plan-distinto",
                Mensaje::nuevo(&txt::HASH_DISTINTO).con("tarea", m.origen),
            ));
        }
        cambios.push(Cambio::nuevo(format!("{}/tarea.md", m.destino), nuevo));
    }
    // El legado de ficheros va en este mismo commit, sobre el arbol del
    // aplanado (TASK-212b): sin pisar nada que ya este bajo `legado/`.
    let de_base = ge::entradas_de_arbol(g, principal, NOMBRE, base)?;
    let legado = de_legado(g, principal, plan, &de_base)?;
    let prefijo = format!("{}/", super::legado::CARPETA);
    if let Some(e) = aplanadas
        .iter()
        .find(|e| !legado.is_empty() && e.ruta.starts_with(&prefijo))
    {
        return Err(rechazada(
            "destino-repetido",
            Mensaje::nuevo(&txt::LEGADO_OCUPADO).con("ruta", e.ruta.as_str()),
        ));
    }
    let formato2 = if cambios.is_empty() && legado.is_empty() {
        aplanado.clone()
    } else {
        let mut entradas = aplanadas;
        entradas.extend(legado);
        ge::construir_commit_de_entradas(
            g,
            principal,
            NOMBRE,
            Some(&aplanado),
            &entradas,
            &cambios,
            &format!("{ASUNTO_FORMATO_2}\n"),
        )?
    };

    let codigo: Vec<Entrada> = de_base
        .into_iter()
        .filter(|e| !e.ruta.starts_with("tareas/"))
        .collect();
    let gitignore = ge::leer_blobs(g, principal, NOMBRE, base, &[".gitignore"])?
        .pop()
        .flatten()
        .unwrap_or_default();
    let rama_formato2 = ge::construir_commit_de_entradas(
        g,
        principal,
        NOMBRE,
        Some(base),
        &codigo,
        &[
            Cambio::nuevo(
                ".gitignore",
                crate::huella::con_lineas(&gitignore, &crate::huella::LINEAS_GITIGNORE),
            ),
            Cambio::nuevo(crate::config::RUTA, config_2),
        ],
        &format!("{ASUNTO_RAMA_FORMATO_2}\n"),
    )?;
    Ok(Historia {
        split,
        aplanado,
        formato2,
        rama_formato2,
    })
}

/// El asunto del commit de formato 2: por el lo localiza el informe de
/// `--informe` detras del aplanado (TASK-212c).
pub(super) const ASUNTO_FORMATO_2: &str = "taskcodetwo: tareas en formato 2";

/// El asunto del commit de la rama de formato 2, cuyo padre es la base de
/// la migracion: por el valida la recuperacion su `--desde` (TASK-212d).
pub(super) const ASUNTO_RAMA_FORMATO_2: &str = "taskcodetwo: proyecto en formato 2";

/// El trailer del aplanado, que dice de que commit sale la migracion.
pub(super) fn trailer(base: &str) -> String {
    format!("Migrado-desde: {base}")
}

/// Nombre de la operacion de la recuperacion del legado en la rama de
/// estado (TASK-212d): asunto `estado: recuperar-legado` y anotacion
/// [`anotacion_recuperacion`].
pub(super) const RECUPERAR_LEGADO: &str = "recuperar-legado";

/// La anotacion (`Operacion: ...`) del commit de la recuperacion del legado
/// de `base` con el plan `hash`: `recuperar-legado|<base>|<hash>`. La
/// escribe la recuperacion y la lee [`es_recuperacion`] (TASK-216).
pub(super) fn anotacion_recuperacion(base: &str, hash: &str) -> String {
    format!("{RECUPERAR_LEGADO}|{base}|{hash}")
}

/// Si la anotacion `a` (la ultima linea `Operacion:` de un commit, ya sin
/// el prefijo) es la de una recuperacion del legado de `base`: partida por
/// `|`, el nombre es exactamente [`RECUPERAR_LEGADO`] y la base es `base`
/// entera (una abreviatura u otra base no valen; decision de Carlos en
/// TASK-216). El hash del plan no se mira.
pub(super) fn es_recuperacion(a: &str, base: &str) -> bool {
    let mut partes = a.split('|');
    partes.next() == Some(RECUPERAR_LEGADO) && partes.next() == Some(base)
}

/// Si el mensaje del commit `c` tiene una linea que es `trailer` entera
/// (sin los espacios de los lados): `Migrado-desde:` en [`raiz`] y
/// `Deshace:` y `Congelada-por:` en `--deshacer` (TASK-200).
pub(super) fn lleva_trailer(
    g: &Git,
    principal: &Path,
    c: &str,
    trailer: &str,
) -> Result<bool, Informe> {
    Ok(ge::mensaje_de(g, principal, NOMBRE, c)?
        .lines()
        .any(|l| l.trim() == trailer))
}

/// La historia ya construida sobre `base` cuya punta de formato 2 es
/// `estado` y cuya rama de formato 2 es `rama_formato2`, releida del repo
/// sin `git subtree` (TASK-187e): el aplanado es `estado` o su padre (si
/// ninguna tarea cambio, son el mismo commit) y lleva el trailer de `base`;
/// el split es su padre y su arbol es el de `<base>:tareas` (la raiz, no la
/// punta); y el padre de `rama_formato2` es `base`. `None` si algo no
/// cuadra o falta algun objeto.
pub fn raiz(
    g: &Git,
    principal: &Path,
    base: &str,
    estado: &str,
    rama_formato2: &str,
) -> Result<Option<Historia>, Informe> {
    let commit = |r: &str| git::commit_de(g, principal, NOMBRE, r);
    let del_base = trailer(base);
    let con_trailer = |c: &str| lleva_trailer(g, principal, c, &del_base);
    let Some(formato2) = commit(estado)? else {
        return Ok(None);
    };
    let aplanado = if con_trailer(&formato2)? {
        formato2.clone()
    } else {
        match commit(&format!("{formato2}^"))? {
            Some(p) if con_trailer(&p)? => p,
            _ => return Ok(None),
        }
    };
    let Some(split) = commit(&format!("{aplanado}^"))? else {
        return Ok(None);
    };
    let arbol = |e: String| git::objeto_de(g, principal, NOMBRE, &e);
    let cuadra = match arbol(format!("{split}^{{tree}}"))? {
        Some(a) => arbol(format!("{base}:tareas"))?.as_deref() == Some(a.as_str()),
        None => false,
    };
    let Some(rama) = commit(rama_formato2)? else {
        return Ok(None);
    };
    if !cuadra || commit(&format!("{rama}^"))?.as_deref() != Some(base) {
        return Ok(None);
    }
    Ok(Some(Historia {
        split,
        aplanado,
        formato2,
        rama_formato2: rama,
    }))
}

/// Escribe las refs de `h`: `actualizar/formato-2` (si no esta ya en su
/// SHA: al reanudar, TASK-187e) y, por fast-forward, `taskcodetwo/tareas`.
/// No cambia de rama ni monta `tareas/`.
pub fn fijar(g: &Git, principal: &Path, h: &Historia) -> Result<(), Informe> {
    let actual = git::commit_de(
        g,
        principal,
        NOMBRE,
        &format!("refs/heads/{RAMA_FORMATO_2}"),
    )?;
    if actual.as_deref() != Some(h.rama_formato2.as_str()) {
        git::exigir(
            g,
            principal,
            NOMBRE,
            Subcomando::Branch,
            &[RAMA_FORMATO_2, &h.rama_formato2],
        )?;
    }
    adelantar_estado(g, principal, &h.formato2)
}

/// Lleva `taskcodetwo/tareas` (y `tareas/` si esta montada) a `sha` solo
/// por fast-forward ([`crate::estado::adelantar`]); ya en `sha`, no hace
/// nada. Si no puede (diverge, `tareas/` con cambios), `rechazada
/// motivo=rama-de-estado`. Lo usan [`fijar`] y la congelacion de
/// `--deshacer` (TASK-200).
pub(super) fn adelantar_estado(g: &Git, principal: &Path, sha: &str) -> Result<(), Informe> {
    match crate::estado::adelantar(g, principal, sha).map_err(|i| i.renombrado(NOMBRE))? {
        Tareas::SinMontar | Tareas::AlDia => Ok(()),
        otra => Err(rechazada(
            "rama-de-estado",
            Mensaje::nuevo(&txt::NO_SE_ADELANTO)
                .con("rama", RAMA_ESTADO)
                .con("estado", otra.texto()),
        )),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(super) mod tests {
    use super::*;
    use crate::git::prueba::{Carpeta, aislar, carpeta, entorno, sh};

    const DECLARADA: &str = "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";
    const CONFIG_016: &str = "rama_base: develop\nmodo_flujo: automatico\ncomando_verificacion: cargo test\ntimeout_verificacion: 60\n";

    const ROADMAP_016: &str = "# Roadmap\n\n| Paso | Tarea | T\u{ed}tulo | Complejidad | Depende de | Estado |\n|---|---|---|---|---|---|\n| 1 | TASK-001 | Uno | media | \u{2014} | lista para empezar |\n| \u{2014} | TASK-002 | Uno | media | \u{2014} | \u{2705} terminada |\n";

    fn tarea_016(id: &str, cuerpo: &str) -> String {
        format!(
            "---\nid: {id}\ntitulo: \"Uno\"\ntipo: feature\nsprint: 1\netiquetas: []\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: planificada\nplan_aprobado: false\nrama: feature/x\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: []\n---\n## Objetivo\n\nUno.\n{cuerpo}"
        )
    }

    fn entrada(modo: &str, ruta: &str) -> Entrada {
        Entrada {
            modo: modo.to_owned(),
            sha: "a".repeat(40),
            ruta: ruta.to_owned(),
        }
    }

    /// C1 (ligero): el renombre sale del plan, conserva modo y objeto, quita
    /// el `.gitkeep` de las carpetas de estado y deja lo demas; dos destinos
    /// iguales son un error.
    #[test]
    fn aplanar_desde_el_plan() {
        let movs = [
            Movimiento {
                origen: "00-planificadas/TASK-001-uno",
                destino: "TASK-001",
                estado: "planificada",
                hash: Some("x"),
            },
            Movimiento {
                origen: "04-terminadas/TASK-002",
                destino: "TASK-002",
                estado: "terminada",
                hash: Some("y"),
            },
        ];
        let entradas = [
            entrada("100644", "00-planificadas/.gitkeep"),
            entrada("100644", "00-planificadas/TASK-001-uno/tarea.md"),
            entrada("100755", "04-terminadas/TASK-002/planificacion/x.sh"),
            entrada("100644", "ROADMAP.md"),
            entrada("100644", ".gitkeep"),
            entrada("100644", "00-planificadas/LEEME.md"),
        ];
        let v = aplanar(&entradas, &movs).unwrap();
        let rutas: Vec<(&str, &str)> = v
            .iter()
            .map(|e| (e.modo.as_str(), e.ruta.as_str()))
            .collect();
        assert_eq!(
            rutas,
            [
                ("100644", "TASK-001/tarea.md"),
                ("100755", "TASK-002/planificacion/x.sh"),
                ("100644", "ROADMAP.md"),
                ("100644", ".gitkeep"),
                ("100644", "00-planificadas/LEEME.md"),
            ]
        );
        assert!(v.iter().all(|e| e.sha == "a".repeat(40)));
        let choque = [
            entrada("100644", "04-terminadas/TASK-002/tarea.md"),
            entrada("100644", "TASK-002/tarea.md"),
        ];
        let r = aplanar(&choque, &movs);
        assert!(
            matches!(&r, Err(i) if i.valor("motivo") == Some("destino-repetido")),
            "{r:?}"
        );
    }

    /// Un repo de la 0.16 con dos tareas en dos carpetas, un binario, un
    /// ejecutable, el `.gitkeep`, `ROADMAP.md` y codigo fuera de `tareas/`.
    pub(in crate::migrar) fn repo_016(nombre: &str) -> (Carpeta, Git) {
        let d = carpeta(&format!("historia-{nombre}")).unwrap();
        aislar(&d).unwrap();
        let r = d.join("repo");
        sh(&d, &d, &["init", "-q", "-b", "develop", "repo"]).unwrap();
        let escribir = |ruta: &str, bytes: &[u8]| {
            let f = r.join(ruta);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, bytes).unwrap();
        };
        escribir("tareas/00-planificadas/.gitkeep", b"");
        escribir(
            "tareas/00-planificadas/TASK-001/tarea.md",
            tarea_016("TASK-001", "").as_bytes(),
        );
        escribir(
            "tareas/04-terminadas/TASK-002/tarea.md",
            tarea_016("TASK-002", "").as_bytes(),
        );
        escribir(
            "tareas/04-terminadas/TASK-002/planificacion/dato.bin",
            &[0, 159, 146, 150, 255, 10],
        );
        escribir(
            "tareas/04-terminadas/TASK-002/planificacion/x.sh",
            b"echo hola\n",
        );
        escribir("tareas/ROADMAP.md", b"# Roadmap\n");
        escribir(".taskcode/config.yml", CONFIG_016.as_bytes());
        escribir(".gitignore", b"target/");
        escribir("src/a.rs", b"fn main() {}\n");
        sh(&d, &r, &["add", "-A"]).unwrap();
        sh(
            &d,
            &r,
            &[
                "update-index",
                "--chmod=+x",
                "tareas/04-terminadas/TASK-002/planificacion/x.sh",
            ],
        )
        .unwrap();
        sh(&d, &r, &["commit", "-q", "-m", "0.16"]).unwrap();
        // Un segundo commit sobre `tareas/`: la historia tiene que llegar
        // entera a la rama de estado (IMP-1 de la ronda 1).
        // El ROADMAP de la 0.16, que casa con las tareas (el criterio de
        // salida lo compara por estructura, TASK-064c).
        escribir("tareas/ROADMAP.md", ROADMAP_016.as_bytes());
        sh(&d, &r, &["commit", "-q", "-am", "roadmap"]).unwrap();
        let g = Git::nuevo().con_entorno(entorno(&d));
        (d, g)
    }

    pub(in crate::migrar) fn preparar(
        d: &Carpeta,
        g: &Git,
    ) -> (std::path::PathBuf, String, Plan, String) {
        let r = d.join("repo");
        let base = sh(d, &r, &["rev-parse", "HEAD"]).unwrap();
        let plan = super::super::planificar(g, &r, None, Some(DECLARADA)).unwrap();
        let config_2 = super::super::formato2::config(CONFIG_016, DECLARADA).unwrap();
        (r, base, plan, config_2)
    }

    /// C1, C2 y C3 (pesado): los cuatro commits sobre la base, dos veces con
    /// los mismos arboles y sin mover ninguna ref; despues `fijar` escribe
    /// solo las dos ramas, sin `update-ref` sobre `refs/heads/`, y una
    /// segunda migracion ve la rama de estado y se niega.
    #[test]
    fn historia_en_un_repo_real() {
        let (d, g) = repo_016("real");
        let (r, base, plan, config_2) = preparar(&d, &g);
        let refs = |r: &Path| sh(&d, r, &["for-each-ref"]).unwrap();
        let antes = refs(&r);
        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
        assert_eq!(refs(&r), antes, "construir no mueve refs");
        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
        let arbol = |c: &str| sh(&d, &r, &["rev-parse", &format!("{c}^{{tree}}")]).unwrap();

        // El split: huerfano y con el arbol de `tareas/` de la base.
        assert!(sh(&d, &r, &["merge-base", &h.split, &base]).is_err());
        assert_eq!(
            arbol(&h.split),
            sh(&d, &r, &["rev-parse", &format!("{base}:tareas")]).unwrap()
        );
        // El aplanado: solo renombres (y la `D` del `.gitkeep`), byte a byte.
        let cambios = sh(
            &d,
            &r,
            &[
                "diff-tree",
                "-r",
                "-M",
                "--name-status",
                &h.split,
                &h.aplanado,
            ],
        )
        .unwrap();
        for l in cambios.lines() {
            assert!(
                l.starts_with("R100\t") || l == "D\t00-planificadas/.gitkeep",
                "{cambios}"
            );
        }
        assert_eq!(cambios.lines().count(), 5, "{cambios}");
        // La historia, encadenada: los dos commits de `tareas/` en el split,
        // el aplanado sobre el split y el formato 2 sobre el aplanado.
        let padre = |c: &str| sh(&d, &r, &["rev-parse", &format!("{c}^")]).unwrap();
        assert_eq!(sh(&d, &r, &["rev-list", "--count", &h.split]).unwrap(), "2");
        assert_eq!(padre(&h.aplanado), h.split);
        assert_eq!(padre(&h.formato2), h.aplanado);
        assert!(
            sh(&d, &r, &["log", "-1", "--format=%B", &h.aplanado])
                .unwrap()
                .contains(&format!("Migrado-desde: {base}"))
        );
        let blob = |c: &str, p: &str| sh(&d, &r, &["rev-parse", &format!("{c}:{p}")]).unwrap();
        assert_eq!(
            blob(&h.aplanado, "TASK-002/planificacion/dato.bin"),
            blob(
                &base,
                "tareas/04-terminadas/TASK-002/planificacion/dato.bin"
            )
        );
        assert!(
            sh(
                &d,
                &r,
                &["ls-tree", &h.aplanado, "TASK-002/planificacion/x.sh"]
            )
            .unwrap()
            .starts_with("100755 ")
        );
        // El formato 2: el `tarea.md` con el hash del plan.
        let t1 = sh(
            &d,
            &r,
            &[
                "cat-file",
                "blob",
                &format!("{}:TASK-001/tarea.md", h.formato2),
            ],
        )
        .unwrap();
        let hash = plan
            .acciones
            .iter()
            .find(|a| a.ruta == "tareas/00-planificadas/TASK-001")
            .and_then(|a| a.valor("hash"))
            .map(str::to_owned)
            .unwrap();
        // `sh` recorta: el fichero acaba en salto de linea.
        assert_eq!(
            distribucion::sha256::hex(format!("{t1}\n").as_bytes()),
            hash
        );
        // La rama de formato 2: la base sin `tareas/`, con el `.gitignore`
        // y la config, y la base de padre.
        let ficheros = sh(&d, &r, &["ls-tree", "-r", "--name-only", &h.rama_formato2]).unwrap();
        assert_eq!(ficheros, ".gitignore\n.taskcode/config.yml\nsrc/a.rs");
        assert_eq!(
            sh(
                &d,
                &r,
                &["show", &format!("{}:.gitignore", h.rama_formato2)]
            )
            .unwrap(),
            "target/\n/tareas/\n/.taskcodetwo/"
        );
        assert_eq!(
            sh(
                &d,
                &r,
                &["show", &format!("{}:.taskcode/config.yml", h.rama_formato2)]
            )
            .unwrap(),
            config_2.trim_end()
        );
        assert_eq!(
            sh(&d, &r, &["rev-parse", &format!("{}^", h.rama_formato2)]).unwrap(),
            base
        );

        // Dos veces, los mismos arboles.
        let otra = construir(&g, &r, &base, &plan, &config_2).unwrap();
        for (a, b) in [
            (&h.split, &otra.split),
            (&h.aplanado, &otra.aplanado),
            (&h.formato2, &otra.formato2),
            (&h.rama_formato2, &otra.rama_formato2),
        ] {
            assert_eq!(arbol(a), arbol(b));
        }

        // `fijar`: solo las dos ramas; HEAD y el arbol, igual.
        let g2 = Git::nuevo().con_entorno(entorno(&d));
        fijar(&g2, &r, &h).unwrap();
        assert!(
            g2.registro()
                .iter()
                .all(|l| !(l.contains("update-ref") && l.contains("refs/heads/"))),
            "{:?}",
            g2.registro()
        );
        assert_eq!(
            sh(&d, &r, &["rev-parse", "refs/heads/actualizar/formato-2"]).unwrap(),
            h.rama_formato2
        );
        assert_eq!(
            sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap(),
            h.formato2
        );
        assert_eq!(sh(&d, &r, &["rev-parse", "HEAD"]).unwrap(), base);
        assert_eq!(
            sh(&d, &r, &["symbolic-ref", "HEAD"]).unwrap(),
            "refs/heads/develop"
        );
        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");

        // Con la rama de estado ya creada, se niega antes de escribir.
        let antes = refs(&r);
        let e = construir(&g, &r, &base, &plan, &config_2).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("rama-de-estado-previa"));
        assert_eq!(e.resultado, Resultado::Rechazada);
        assert_eq!(refs(&r), antes);
    }

    /// Con `actualizar/formato-2` ya creada tambien se niega antes de
    /// escribir (MEN-1 de la ronda 1).
    #[test]
    fn rama_de_formato_2_previa() {
        let (d, g) = repo_016("previa");
        let (r, base, plan, config_2) = preparar(&d, &g);
        sh(&d, &r, &["branch", "actualizar/formato-2", &base]).unwrap();
        let e = construir(&g, &r, &base, &plan, &config_2).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("rama-formato-2-previa"), "{e:?}");
        assert!(
            sh(
                &d,
                &r,
                &["rev-parse", "--verify", "-q", "taskcodetwo/tareas"]
            )
            .is_err()
        );
    }

    /// MEN-3 de la ronda 1 de TASK-064b: `borrar_rama(Formato2, ..)` borra
    /// `actualizar/formato-2` y deja `taskcodetwo/tareas` donde estaba.
    #[test]
    fn borrar_formato_2_deja_la_rama_de_estado() {
        let (d, g) = repo_016("borrar-formato-2");
        let (r, base, plan, config_2) = preparar(&d, &g);
        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
        fijar(&g, &r, &h).unwrap();
        let s = g
            .borrar_rama(&r, git::RamaPropia::Formato2, &h.rama_formato2)
            .unwrap();
        assert!(s.exito(), "{s:?}");
        assert!(
            sh(
                &d,
                &r,
                &[
                    "rev-parse",
                    "--verify",
                    "-q",
                    "refs/heads/actualizar/formato-2"
                ]
            )
            .is_err()
        );
        assert_eq!(
            sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap(),
            h.formato2
        );
    }

    /// IMP-3 de la ronda 1 de TASK-186: una base con un submodulo (gitlink
    /// 160000, cuyo commit no esta en el repo) planifica: `cat-file` lo da
    /// como `submodule` y no se lee como blob.
    #[test]
    fn base_con_submodulo_planifica() {
        let (d, g) = repo_016("submodulo");
        let r = d.join("repo");
        con_submodulo(&d, &r);
        let plan = super::super::planificar(&g, &r, None, Some(DECLARADA)).unwrap();
        assert_eq!(plan.tareas, 2, "{plan:?}");
        assert!(!plan.ya_migrado);
    }

    /// El commit de un submodulo sin inicializar en `vendor/sub`, el SHA de
    /// su gitlink, que no esta en el repo.
    pub(in crate::migrar) const GITLINK: &str = "1234567890123456789012345678901234567890";

    /// Un commit con el gitlink [`GITLINK`] en `vendor/sub` (IMP-3 de la
    /// ronda 1 de TASK-186) y su carpeta vacia, como la deja `git clone`
    /// con un submodulo sin inicializar (sin ella, `status` lo da borrado).
    pub(in crate::migrar) fn con_submodulo(d: &Carpeta, r: &Path) {
        std::fs::create_dir_all(r.join("vendor").join("sub")).unwrap();
        sh(
            d,
            r,
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("160000,{GITLINK},vendor/sub"),
            ],
        )
        .unwrap();
        sh(d, r, &["commit", "-q", "-m", "submodulo"]).unwrap();
    }

    /// C1 de TASK-187e: [`raiz`] relee la historia que dejo `construir` sin
    /// `git subtree`; con otra base (el trailer no cuadra), con la punta en
    /// el split o con una rama de formato 2 que no sale de la base, `None`.
    #[test]
    fn raiz_relee_la_historia() {
        let (d, g) = repo_016("raiz");
        let (r, base, plan, config_2) = preparar(&d, &g);
        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
        let g2 = Git::nuevo().con_entorno(entorno(&d));
        assert_eq!(
            raiz(&g2, &r, &base, &h.formato2, &h.rama_formato2).unwrap(),
            Some(h.clone())
        );
        assert!(g2.registro().iter().all(|l| !l.contains("subtree")));
        let previo = sh(&d, &r, &["rev-parse", "HEAD^"]).unwrap();
        // Con el trailer de la base pero sobre un split cuyo arbol no es el
        // de `<base>:tareas`: la raiz no cuadra.
        let otra_raiz = sh(
            &d,
            &r,
            &[
                "commit-tree",
                &format!("{}^{{tree}}", h.aplanado),
                "-p",
                &base,
                "-m",
                "x",
                "-m",
                &trailer(&base),
            ],
        )
        .unwrap();
        for (b, estado, rama) in [
            (&base, &otra_raiz, &h.rama_formato2),
            (&previo, &h.formato2, &h.rama_formato2),
            (&base, &h.split, &h.rama_formato2),
            (&base, &h.formato2, &h.formato2),
            (&base, &"0".repeat(40), &h.rama_formato2),
        ] {
            assert_eq!(raiz(&g, &r, b, estado, rama).unwrap(), None, "{estado}");
        }
    }

    /// El hash del plan no cuenta las acciones del estado real (marcador y
    /// rama de estado): dos planes que solo difieren en ellas dan el mismo
    /// hash, y uno que difiere en otra accion no; `--simular` las lista.
    #[test]
    fn hash_sin_estado_real() {
        let (d, g) = repo_016("hash");
        let (_, _, plan, _) = preparar(&d, &g);
        let mut otro = plan.clone();
        let mut cambiadas = 0;
        for a in &mut otro.acciones {
            match a.clase {
                "rama-de-estado" => a.decision = "reutilizar",
                "marcador" => a.decision = "presente",
                _ => continue,
            }
            cambiadas += 1;
        }
        assert_eq!(cambiadas, 2, "{:?}", plan.acciones);
        assert_ne!(otro.acciones, plan.acciones);
        assert_eq!(otro.hash(), plan.hash());
        let mut distinto = plan.clone();
        distinto.acciones.retain(|a| a.clase != "config");
        assert_ne!(distinto.hash(), plan.hash());
    }

    /// TASK-228: el `.gitignore` del commit de `formato-2` lleva las dos
    /// lineas de `LINEAS_GITIGNORE`, una vez cada una (con o sin barra
    /// final) y sin pegarlas a la anterior.
    #[test]
    fn gitignore_con_las_dos_lineas() {
        use crate::huella::{LINEAS_GITIGNORE as L, con_lineas};
        assert_eq!(con_lineas("", &L), "/tareas/\n/.taskcodetwo/\n");
        assert_eq!(
            con_lineas("target/", &L),
            "target/\n/tareas/\n/.taskcodetwo/\n"
        );
        for ya in [
            "/tareas\n/.taskcodetwo\n",
            "x\n /tareas/ \n/.taskcodetwo/\n",
        ] {
            assert_eq!(con_lineas(ya, &L), ya);
        }
        // Sin barra inicial no cuenta como `/tareas/`: se anade.
        assert_eq!(
            con_lineas("tareas/\n/.taskcodetwo/\n", &L),
            "tareas/\n/.taskcodetwo/\n/tareas/\n"
        );
    }

    /// TASK-216, decision 1 de Carlos: la anotacion de la recuperacion se
    /// reconoce por su nombre exacto y la base entera, de ida y vuelta con
    /// la que se escribe; otra base, una abreviatura, otro nombre o un
    /// prefijo del nombre no.
    #[test]
    fn anotacion_de_recuperacion_ida_y_vuelta() {
        let base = "0123456789abcdef0123456789abcdef01234567";
        let a = anotacion_recuperacion(base, "h");
        assert_eq!(a, format!("recuperar-legado|{base}|h"));
        assert!(es_recuperacion(&a, base));
        assert!(es_recuperacion(&format!("recuperar-legado|{base}"), base));
        for no in [
            format!("recuperar-legado|{}|h", &base[..12]),
            format!("recuperar-legado|{base}0|h"),
            format!("recuperar-legadox|{base}|h"),
            format!("x-recuperar-legado|{base}|h"),
            format!("anotar|{base}|h"),
        ] {
            assert!(!es_recuperacion(&no, base), "{no}");
        }
    }

    /// Un plan cuyo `hash` ya no es el del `tarea.md` sale `rechazada
    /// motivo=plan-distinto`; y si la rama de estado aparece entre
    /// `construir` y `fijar` sin ser antepasada (`adelantar` da `diverge`),
    /// `rechazada motivo=rama-de-estado` y la rama sigue donde estaba.
    #[test]
    fn plan_distinto_y_rama_que_diverge() {
        let (d, g) = repo_016("distinto");
        let (r, base, plan, config_2) = preparar(&d, &g);
        let mut otro = plan.clone();
        for a in otro.acciones.iter_mut().filter(|a| a.clase == "tarea") {
            for (k, v) in a.extra.iter_mut() {
                if *k == "hash" {
                    *v = "0".repeat(64);
                }
            }
        }
        let e = construir(&g, &r, &base, &otro, &config_2).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("plan-distinto"), "{e:?}");

        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
        sh(&d, &r, &["branch", "taskcodetwo/tareas", &base]).unwrap();
        let e = fijar(&g, &r, &h).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("rama-de-estado"), "{e:?}");
        assert_eq!(e.resultado, Resultado::Rechazada);
        assert_eq!(
            sh(&d, &r, &["rev-parse", "taskcodetwo/tareas"]).unwrap(),
            base
        );
    }

    /// TASK-212b: el commit de formato 2 copia los bytes de `.git/taskcode/`
    /// de la lectura del plan (no relee el disco); unos bytes que ya no dan
    /// el `hash=` o un `blob=` que no es el de la base salen `rechazada
    /// motivo=plan-distinto`; y un `tareas/legado/` previo, `destino-repetido`.
    #[test]
    fn legado_de_la_lectura_del_plan() {
        let (d, g) = repo_016("legado");
        let local = d.join("repo").join(".git/taskcode/puertas.log");
        std::fs::create_dir_all(local.parent().unwrap()).unwrap();
        std::fs::write(&local, b"verde\xF1\n").unwrap();
        let (r, base, plan, config_2) = preparar(&d, &g);
        std::fs::write(&local, b"rojo\n").unwrap();
        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
        let blob = |c: &str, p: &str| sh(&d, &r, &["rev-parse", &format!("{c}:{p}")]).unwrap();
        // Los bytes de la lectura del plan, por su objeto (`sh` da texto).
        let esperado = d.join("esperado.log");
        std::fs::write(&esperado, b"verde\xF1\n").unwrap();
        let objeto = sh(
            &d,
            &r,
            &["hash-object", "--no-filters", esperado.to_str().unwrap()],
        )
        .unwrap();
        assert_eq!(blob(&h.formato2, "legado/git-taskcode/puertas.log"), objeto);
        assert_eq!(
            blob(&h.formato2, "legado/.taskcode/config.yml"),
            blob(&base, ".taskcode/config.yml")
        );
        assert_eq!(
            sh(&d, &r, &["rev-parse", &format!("{}^", h.formato2)]).unwrap(),
            h.aplanado
        );

        let mut otro = plan.clone();
        for b in otro.locales.values_mut() {
            b.push(b'x');
        }
        let e = construir(&g, &r, &base, &otro, &config_2).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("plan-distinto"), "{e:?}");
        let mut otro = plan.clone();
        for a in otro.acciones.iter_mut().filter(|a| a.clase == "legado") {
            for (k, v) in a.extra.iter_mut() {
                if *k == "blob" {
                    *v = "0".repeat(40);
                }
            }
        }
        let e = construir(&g, &r, &base, &otro, &config_2).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("plan-distinto"), "{e:?}");

        std::fs::create_dir_all(r.join("tareas/legado")).unwrap();
        std::fs::write(r.join("tareas/legado/x.md"), b"x\n").unwrap();
        sh(&d, &r, &["add", "-A"]).unwrap();
        sh(&d, &r, &["commit", "-q", "-m", "legado previo"]).unwrap();
        let (r, base, plan, config_2) = preparar(&d, &g);
        let e = construir(&g, &r, &base, &plan, &config_2).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("destino-repetido"), "{e:?}");
    }

    /// C4 (pesado): sin `git subtree` (un `GIT_EXEC_PATH` vacio), sale
    /// `rechazada motivo=sin-subtree` sin crear refs ni objetos.
    #[test]
    fn sin_subtree_no_escribe_nada() {
        let (d, g) = repo_016("sin-subtree");
        let (r, base, plan, config_2) = preparar(&d, &g);
        let vacia = d.join("exec-vacio");
        std::fs::create_dir_all(&vacia).unwrap();
        let mut ent = entorno(&d);
        ent.push(("GIT_EXEC_PATH".into(), vacia.into_os_string()));
        let sin = Git::nuevo().con_entorno(ent);
        let objetos = || sh(&d, &r, &["count-objects", "-v"]).unwrap();
        let (refs, antes) = (sh(&d, &r, &["for-each-ref"]).unwrap(), objetos());
        let e = construir(&sin, &r, &base, &plan, &config_2).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("sin-subtree"), "{e:?}");
        assert_eq!(e.resultado, Resultado::Rechazada);
        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), refs);
        assert_eq!(objetos(), antes);
        assert!(comprobar_subtree(&g, &r).is_ok());
    }
}
