//! `tc2 doctor --recursos` (F3-9; ADR F1-14 punto 8): el inventario de
//! skills y agentes de la maquina y del proyecto y el manifiesto de recursos,
//! como hallazgos del area `recursos`.
//!
//! Lee, sin escribir nada: la carpeta de Claude Code (la que da
//! `CLAUDE_CONFIG_DIR` o `~/.claude`), `.claude/` del proyecto, `recursos:`
//! de la configuracion de la base (`origin/develop`) y `roles.*` de las
//! tareas no terminadas de la rama de estado (lo ultimo traido, sin
//! `fetch`). Los ejecutables se buscan en el PATH.
//!
//! [`hallazgo`] adapta un [`Recurso`] de [`crate::recursos`] a un
//! [`Hallazgo`]: `recursos <id> <estado> [motivo=] tipo= [tarea=] [nivel=]
//! [version=] [arreglo=]`. `nivel=` solo se escribe si no es `necesario`
//! (el de lo que declara el proyecto o la tarea).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{Entorno, Estado, Hallazgo, NOMBRE, entorno};
use crate::contrato::Informe;
use crate::estado::Estado as _;
use crate::git::{Subcomando, correr};
use crate::inventario::{self, Inventario};
use crate::recursos::{
    self, Fuente, Manifiesto, Momento, NO_INSTALADO, Nivel, Recomendado, Recurso, TipoRecurso,
};
use crate::tarea::{CERRADOS, Documento, Roles};

/// Area de los hallazgos.
pub const AREA: &str = "recursos";

/// Arreglo del hallazgo agregado del `doctor` normal.
pub const ARREGLO: &str = "tc2 doctor --recursos";

/// Ejecutables convenientes que se buscan siempre (F1-14, punto 8).
const CONVENIENTES: [&str; 1] = ["rtk"];

/// El hallazgo de un recurso evaluado (funcion pura).
pub fn hallazgo(x: &Recurso) -> Hallazgo {
    let mut h = Hallazgo::nuevo(AREA, x.id.clone(), x.estado);
    if let Some(c) = x.comprobacion {
        h = h.motivo(c);
    }
    h = h.con("tipo", x.tipo);
    if let Some(t) = &x.tarea {
        h = h.con("tarea", t.clone());
    }
    if x.nivel != Nivel::Necesario {
        h = h.con("nivel", x.nivel.texto());
    }
    if let Some(v) = &x.version {
        h = h.con("version", v.clone());
    }
    if let Some(a) = &x.arreglo {
        h = h.arreglo(a.clone());
    }
    h
}

/// La raiz del worktree desde el que se lanza (donde esta `.claude/` del
/// proyecto). Fuera de un repo, el rechazo de `doctor`.
fn raiz(e: &Entorno<'_>) -> Result<PathBuf, Informe> {
    entorno::repo(e.git, e.dir)?;
    let s = correr(
        e.git,
        e.dir,
        NOMBRE,
        Subcomando::RevParse,
        &["--show-toplevel"],
    )?;
    let t = s.stdout.trim();
    Ok(if s.exito() && !t.is_empty() {
        PathBuf::from(t)
    } else {
        e.dir.to_path_buf()
    })
}

/// Un hallazgo `no-comprobado` de una fuente de recomendaciones.
fn sin_leer(id: &str, i: &Informe) -> Hallazgo {
    Hallazgo::nuevo(AREA, id, Estado::NoComprobado).motivo(
        i.valor("motivo")
            .map_or_else(|| i.resultado.texto().to_owned(), str::to_owned),
    )
}

/// Si las recomendaciones de una tarea en `estado` cuentan (D1a): las de
/// una tarea terminada o descartada no.
fn cuenta_la_tarea(estado: &str) -> bool {
    !CERRADOS.contains(&estado)
}

/// Un elemento de `recursos:` de la configuracion como recomendado. Un
/// `tipo` que este binario no reconoce (p. ej. uno nuevo que ya acepte la
/// validacion de la configuracion) no se descarta en silencio: sale
/// `no-comprobado motivo=tipo-desconocido` (C8: nunca `ok` sin mirar).
fn de_config(id: String, tipo: &str) -> Result<Recomendado, Hallazgo> {
    match TipoRecurso::de_texto(tipo) {
        Some(tipo) => Ok(Recomendado {
            id,
            tipo,
            fuente: Fuente::Config,
        }),
        None => Err(Hallazgo::nuevo(AREA, id, Estado::NoComprobado)
            .motivo("tipo-desconocido")
            .con("tipo", tipo.to_owned())),
    }
}

/// Lo que recomiendan `recursos:` de la configuracion y `roles.*` de las
/// tareas no terminadas (D1a), con lo que no se pudo leer.
fn recomendados(e: &Entorno<'_>) -> (Vec<Recomendado>, Vec<Hallazgo>) {
    let mut v = Vec::new();
    let mut hs = Vec::new();
    match crate::config::de_base(e.git, e.dir) {
        Ok(c) => {
            for r in c.recursos {
                match de_config(r.id, &r.tipo) {
                    Ok(x) => v.push(x),
                    Err(h) => hs.push(h),
                }
            }
        }
        // Sin configuracion no hay `recursos:` que comprobar.
        Err(i) if i.valor("motivo") == Some("sin-config") => {}
        Err(i) => hs.push(sin_leer("config", &i)),
    }
    let vista = match crate::estado::leer(e.git, e.dir) {
        Ok(v) => v,
        Err(i) => {
            hs.push(sin_leer("tareas", &i));
            return (v, hs);
        }
    };
    let leidas = match crate::estado::tareas(&vista, &vista.rutas()) {
        Ok(l) => l,
        Err(_) => {
            hs.push(
                Hallazgo::nuevo(AREA, "tareas", Estado::NoComprobado).motivo("estado-ilegible"),
            );
            return (v, hs);
        }
    };
    for (_, l) in leidas {
        // Las ilegibles ya las cuenta `doctor` en `estado tareas`; las de la
        // 0.16 no tienen `roles`.
        let Ok(Documento::Formato2(t, _)) = l else {
            continue;
        };
        if !cuenta_la_tarea(&t.estado) {
            continue;
        }
        v.extend(de_roles(&Fuente::Tarea(t.id.clone()), &t.roles));
    }
    (v, hs)
}

/// Lo que recomiendan los `roles` de una tarea: primero las skills de las
/// tres fases, despues los agentes que anoto la seleccion (F4-6) y por
/// ultimo el lanzador de la revision.
fn de_roles<'a>(fuente: &'a Fuente, r: &'a Roles) -> impl Iterator<Item = Recomendado> + 'a {
    let fases = [&r.diseno, &r.implementacion, &r.revision];
    let skills = fases
        .into_iter()
        .flat_map(|f| &f.skills)
        .map(|id| (id, TipoRecurso::Skill));
    let agentes = fases
        .into_iter()
        .flat_map(|f| &f.agentes)
        .chain(&r.revision.agente)
        .map(|id| (id, TipoRecurso::Agente));
    skills.chain(agentes).map(|(id, tipo)| Recomendado {
        id: id.clone(),
        tipo,
        fuente: fuente.clone(),
    })
}

/// Si hay un ejecutable `nombre` en alguna carpeta del PATH (en Windows,
/// con las extensiones de `PATHEXT`).
fn en_path(nombre: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_owned())
            .split(';')
            .filter(|x| !x.is_empty())
            .map(str::to_owned)
            .collect()
    } else {
        vec![String::new()]
    };
    std::env::split_paths(&path).any(|d| {
        exts.iter()
            .any(|x| d.join(format!("{nombre}{x}")).is_file())
    })
}

/// Todos los hallazgos de recursos y el inventario. `Err` fuera de un repo.
pub fn comprobar(e: &Entorno<'_>) -> Result<(Vec<Hallazgo>, Inventario), Informe> {
    let raiz = raiz(e)?;
    comprobar_en(e, &raiz)
}

fn comprobar_en(e: &Entorno<'_>, raiz: &Path) -> Result<(Vec<Hallazgo>, Inventario), Informe> {
    let mut hs = Vec::new();
    let lectura = inventario::leer(e.claude, raiz);
    if e.claude.is_none() {
        hs.push(
            Hallazgo::nuevo(AREA, "maquina", Estado::NoComprobado)
                .motivo("sin-carpeta-de-claude")
                .arreglo("definir-CLAUDE_CONFIG_DIR-o-HOME"),
        );
    }
    for i in &lectura.ilegibles {
        hs.push(
            Hallazgo::nuevo(AREA, i.id.clone(), Estado::NoComprobado)
                .motivo(i.motivo)
                .con("ruta", i.ruta.clone()),
        );
    }
    for i in &lectura.avisos {
        hs.push(
            Hallazgo::nuevo(AREA, i.id.clone(), Estado::Aviso)
                .motivo(i.motivo)
                .con("ruta", i.ruta.clone()),
        );
    }
    let (rec, h) = recomendados(e);
    hs.extend(h);
    let buscar: BTreeSet<String> = rec
        .iter()
        .filter(|r| r.tipo == TipoRecurso::Ejecutable)
        .map(|r| r.id.clone())
        .chain(CONVENIENTES.iter().map(|x| (*x).to_owned()))
        .collect();
    let m = Manifiesto {
        recomendados: rec,
        ejecutables: buscar.into_iter().filter(|n| en_path(n)).collect(),
        mcp: lectura.mcp.clone(),
        completo: e.claude.is_some() && lectura.ilegibles.is_empty(),
    };
    let informe = recursos::evaluar_recursos(&lectura.inventario, &m, &Momento::Doctor);
    hs.extend(informe.recursos.iter().map(hallazgo));
    Ok((hs, lectura.inventario))
}

/// El hallazgo agregado del `doctor` normal: `falla ids=N` con lo que no
/// esta instalado, `no-comprobado` si algo no se pudo leer, `ok` si no.
pub fn agregado(e: &Entorno<'_>) -> Hallazgo {
    let h = |x: Estado| Hallazgo::nuevo(AREA, "no-instalados", x);
    match comprobar(e) {
        Ok((hs, _)) => {
            let n = hs
                .iter()
                .filter(|h| h.estado == Estado::Falla && h.motivo.as_deref() == Some(NO_INSTALADO))
                .count();
            if n > 0 {
                h(Estado::Falla).con("ids", n.to_string()).arreglo(ARREGLO)
            } else if hs.iter().any(|h| h.estado == Estado::NoComprobado) {
                h(Estado::NoComprobado)
                    .motivo("recursos-sin-comprobar")
                    .arreglo(ARREGLO)
            } else {
                h(Estado::Ok)
            }
        }
        Err(i) => sin_leer("no-instalados", &i),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tarea::{DESCARTADA, Rol, TERMINADA};

    /// C2 (parte pura): la linea de un recomendado que falta.
    #[test]
    fn la_linea_de_un_recurso() {
        let r = Recurso {
            id: "fantasma".to_owned(),
            tipo: "skill",
            nivel: Nivel::Necesario,
            estado: recursos::Estado::Falla,
            comprobacion: Some(NO_INSTALADO),
            tarea: None,
            version: None,
            arreglo: Some("instalar-skill-o-quitarla-de-recursos".to_owned()),
        };
        assert_eq!(
            hallazgo(&r).linea(),
            "recursos fantasma falla motivo=no-instalado tipo=skill arreglo=instalar-skill-o-quitarla-de-recursos"
        );
        let r = Recurso {
            nivel: Nivel::Estorba,
            estado: recursos::Estado::Aviso,
            tarea: Some("TASK-001".to_owned()),
            version: Some("0.16.1".to_owned()),
            ..r
        };
        assert_eq!(
            hallazgo(&r).linea(),
            "recursos fantasma aviso motivo=no-instalado tipo=skill tarea=TASK-001 nivel=estorba version=0.16.1 arreglo=instalar-skill-o-quitarla-de-recursos"
        );
    }

    /// 4D-80: las skills de las tres fases, luego los agentes de las tres y
    /// por ultimo el lanzador de la revision, cada uno con su tipo.
    #[test]
    fn de_roles_ordena_skills_agentes_y_lanzador() {
        let rol = |skills: &[&str], agentes: &[&str]| Rol {
            skills: skills.iter().map(|s| (*s).to_owned()).collect(),
            agentes: agentes.iter().map(|s| (*s).to_owned()).collect(),
            ..Rol::default()
        };
        let r = Roles {
            diseno: rol(&["s1"], &["a1"]),
            implementacion: rol(&["s2"], &[]),
            revision: Rol {
                agente: Some("lanzador".to_owned()),
                ..rol(&["s3"], &["a2"])
            },
        };
        let fuente = Fuente::Tarea("TASK-001".to_owned());
        let v: Vec<(String, TipoRecurso)> = de_roles(&fuente, &r).map(|x| (x.id, x.tipo)).collect();
        let (s, a) = (TipoRecurso::Skill, TipoRecurso::Agente);
        let esperado = [
            ("s1", s),
            ("s2", s),
            ("s3", s),
            ("a1", a),
            ("a2", a),
            ("lanzador", a),
        ]
        .map(|(id, t)| (id.to_owned(), t));
        assert_eq!(v, esperado);
    }

    /// H5 (ronda 1): las recomendaciones de una tarea terminada o
    /// descartada no cuentan; las de cualquier otro estado, si.
    #[test]
    fn una_tarea_cerrada_no_recomienda() {
        assert!(!cuenta_la_tarea(TERMINADA));
        assert!(!cuenta_la_tarea(DESCARTADA));
        for e in ["planificada", "en-diseno", "en-curso", "en-revision"] {
            assert!(cuenta_la_tarea(e), "{e}");
        }
    }

    /// MEN-5 (ronda 1): un `tipo` de `recursos:` que el binario no reconoce
    /// sale `no-comprobado` con el tipo, no se descarta (ni sale `ok`).
    #[test]
    fn un_tipo_desconocido_no_se_descarta() {
        let r = de_config("x".to_owned(), "skill");
        assert!(
            r.as_ref().is_ok_and(|r| r.tipo == TipoRecurso::Skill
                && r.id == "x"
                && r.fuente == Fuente::Config),
            "{r:?}"
        );
        assert_eq!(
            de_config("mi-plantilla".to_owned(), "plantilla")
                .map_err(|h| h.linea())
                .err()
                .as_deref(),
            Some("recursos mi-plantilla no-comprobado motivo=tipo-desconocido tipo=plantilla")
        );
    }
}
