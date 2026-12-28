//! Hallazgos del área `personas` (TASK-274, ADR F11-2 pieza 8): si la lista
//! `.taskcode/personas.yml` de la base vale y si CODEOWNERS deja
//! `.taskcode/` solo en manos de responsables (F1-5 decisión 6). Se lee de
//! la base (`origin/develop`), nunca del worktree: lo que cuenta es lo
//! publicado. Sin red ni escritura.
//!
//! - `personas lista`: `ok`; `falla motivo=personas-no-valen
//!   arreglo=.taskcode/personas.yml` (también sin ningún responsable);
//!   `no-comprobado motivo=sin-personas`.
//! - `personas codeowners`, siempre `aviso` como mucho, el más grave de
//!   todos los ficheros CODEOWNERS de la base: `no-comprobado` si la lista
//!   no se pudo leer; `aviso motivo=sin-codeowners`; `aviso
//!   motivo=taskcode-sin-dueno ruta=<fichero>`; `aviso
//!   motivo=sin-responsables ruta=... duenos=...`; `aviso
//!   motivo=dueno-no-responsable ...`; `aviso motivo=dueno-no-verificable
//!   ...` (equipos y correos: resolverlos pide una operación fuera del
//!   puerto, F1-4); `aviso motivo=patron-no-valido ruta=...`; `ok`.
//!
//! El lector de CODEOWNERS es mínimo: comentarios, secciones de GitLab
//! (`[Nombre]`, `^[Nombre]`, `[Nombre][2]` con dueños por defecto) y la
//! última regla que casa en cada sección; los dueños efectivos son la unión
//! de las secciones. No entiende `\ `, `!` ni el número de aprobaciones:
//! puede dar un aviso de más, nunca un `ok` falso.

use super::{Entorno, Estado, Hallazgo};
use crate::glob::{Mayusculas, compilar};
use crate::plataforma::Personas;
use crate::plataforma::personas::{Persona, RUTA};

/// Área de los hallazgos.
pub const AREA: &str = "personas";

/// Los ficheros CODEOWNERS que se buscan en la base (GitHub y GitLab).
pub const CANDIDATOS: [&str; 4] = [
    ".github/CODEOWNERS",
    "CODEOWNERS",
    "docs/CODEOWNERS",
    ".gitlab/CODEOWNERS",
];

/// Las rutas de `.taskcode/` cuyos dueños se comprueban (D4).
pub const RUTAS_TASKCODE: [&str; 2] = [RUTA, ".taskcode/config.yml"];

/// Dueños como mucho en `duenos=`.
const MAX_DUENOS: usize = 10;

/// Lo que encontró un fichero, del más grave al menos grave (el orden de
/// las variantes es el de gravedad).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Veredicto {
    SinDueno,
    SinResponsables,
    NoResponsable,
    NoVerificable,
    PatronNoValido,
    Ok,
}

impl Veredicto {
    fn motivo(self) -> Option<&'static str> {
        Some(match self {
            Veredicto::SinDueno => "taskcode-sin-dueno",
            Veredicto::SinResponsables => "sin-responsables",
            Veredicto::NoResponsable => "dueno-no-responsable",
            Veredicto::NoVerificable => "dueno-no-verificable",
            Veredicto::PatronNoValido => "patron-no-valido",
            Veredicto::Ok => return None,
        })
    }
}

/// Una regla: sus comparadores (`None` si el patrón no compiló) y sus
/// dueños (vacíos: los de la sección).
struct Regla {
    comparadores: Option<Vec<globset::GlobMatcher>>,
    duenos: Vec<String>,
}

/// Una sección de CODEOWNERS (la primera, sin nombre).
#[derive(Default)]
struct Seccion {
    por_defecto: Vec<String>,
    reglas: Vec<Regla>,
}

/// Los tokens de una línea hasta el primer comentario.
fn tokens(linea: &str) -> Vec<&str> {
    linea
        .split_whitespace()
        .take_while(|t| !t.starts_with('#'))
        .collect()
}

/// Cabecera de sección de GitLab (`[Nombre]`, `^[Nombre]`, `[Nombre][2]`):
/// sus dueños por defecto, o `None` si la línea no es una cabecera.
fn cabecera(linea: &str) -> Option<Vec<String>> {
    let l = linea.trim_start();
    let l = l.strip_prefix('^').unwrap_or(l);
    let resto = l.strip_prefix('[')?;
    let (_, mut resto) = resto.split_once(']')?;
    if let Some(r) = resto.strip_prefix('[') {
        let (n, r) = r.split_once(']')?;
        if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        resto = r;
    }
    Some(tokens(resto).into_iter().map(str::to_owned).collect())
}

/// Los globs de un patrón de CODEOWNERS: `/` inicial o intermedia ancla a
/// la raíz, si no casa a cualquier profundidad; con `/` final, todo lo de
/// dentro; sin ella, el patrón y lo de dentro.
fn globs_de(patron: &str) -> Vec<String> {
    let (cuerpo, carpeta) = match patron.strip_suffix('/') {
        Some(c) => (c, true),
        None => (patron, false),
    };
    let anclado = cuerpo.starts_with('/') || cuerpo.contains('/');
    let cuerpo = cuerpo.trim_start_matches('/');
    let base = if anclado {
        cuerpo.to_owned()
    } else {
        format!("**/{cuerpo}")
    };
    if carpeta {
        vec![format!("{base}/**")]
    } else {
        vec![format!("{base}/**"), base]
    }
}

/// Las secciones de un fichero CODEOWNERS.
fn secciones(texto: &str) -> Vec<Seccion> {
    let mut v = vec![Seccion::default()];
    for linea in texto.trim_start_matches('\u{feff}').lines() {
        if let Some(por_defecto) = cabecera(linea) {
            v.push(Seccion {
                por_defecto,
                reglas: Vec::new(),
            });
            continue;
        }
        let ts = tokens(linea);
        let Some((patron, duenos)) = ts.split_first() else {
            continue;
        };
        // Una exclusión `!` de GitLab no se entiende: patrón no válido, así
        // da un aviso de más y nunca un `ok` falso.
        let comparadores = (!patron.starts_with('!'))
            .then(|| {
                globs_de(patron)
                    .iter()
                    .map(|g| compilar(g, Mayusculas::Distintas))
                    .collect::<Result<Vec<_>, _>>()
                    .ok()
            })
            .flatten();
        if let Some(s) = v.last_mut() {
            s.reglas.push(Regla {
                comparadores,
                duenos: duenos.iter().map(|d| (*d).to_owned()).collect(),
            });
        }
    }
    v
}

/// Los dueños efectivos de `ruta`: en cada sección, los de la última regla
/// que casa (o los de la sección si la regla no trae); unidos, sin repetir.
fn duenos_de(secciones: &[Seccion], ruta: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for s in secciones {
        let ultima = s.reglas.iter().rev().find(|r| {
            r.comparadores
                .as_ref()
                .is_some_and(|cs| cs.iter().any(|c| c.is_match(ruta)))
        });
        if let Some(r) = ultima {
            let duenos = if r.duenos.is_empty() {
                &s.por_defecto
            } else {
                &r.duenos
            };
            for d in duenos {
                if !v.contains(d) {
                    v.push(d.clone());
                }
            }
        }
    }
    v
}

/// El login de un dueño `@login`; `None` si es un equipo, un correo o algo
/// que no se puede comprobar contra la lista.
fn login_de(dueno: &str) -> Option<&str> {
    dueno
        .strip_prefix('@')
        .filter(|l| !l.starts_with('@') && !l.contains('/') && crate::tarea::login_valido(l))
}

/// Lo que dicen unos dueños de una ruta de `.taskcode/`.
fn veredicto_de(duenos: &[String], lista: &Personas) -> Veredicto {
    if duenos.is_empty() {
        return Veredicto::SinDueno;
    }
    let es_responsable = |l: &str| lista.por_login(l).is_some_and(Persona::es_responsable);
    let logins: Vec<&str> = duenos.iter().filter_map(|d| login_de(d)).collect();
    let responsables = logins.iter().filter(|l| es_responsable(l)).count();
    if responsables < logins.len() {
        if responsables == 0 {
            Veredicto::SinResponsables
        } else {
            Veredicto::NoResponsable
        }
    } else if logins.len() < duenos.len() {
        Veredicto::NoVerificable
    } else {
        Veredicto::Ok
    }
}

/// El hallazgo `codeowners` de unos ficheros `(ruta, texto)` y una lista
/// que vale: el peor veredicto (el primero entre iguales).
fn codeowners(lista: &Personas, ficheros: &[(&str, &str)]) -> Hallazgo {
    let h = |e: Estado| Hallazgo::nuevo(AREA, "codeowners", e);
    if ficheros.is_empty() {
        return h(Estado::Aviso).motivo("sin-codeowners");
    }
    let mut peor: Option<(Veredicto, &str, Vec<String>)> = None;
    for (ruta, texto) in ficheros {
        let ss = secciones(texto);
        let mut candidatos: Vec<(Veredicto, Vec<String>)> = RUTAS_TASKCODE
            .iter()
            .map(|r| {
                let d = duenos_de(&ss, r);
                (veredicto_de(&d, lista), d)
            })
            .collect();
        if ss
            .iter()
            .flat_map(|s| &s.reglas)
            .any(|r| r.comparadores.is_none())
        {
            candidatos.push((Veredicto::PatronNoValido, Vec::new()));
        }
        for (v, d) in candidatos {
            if peor.as_ref().is_none_or(|(p, _, _)| v < *p) {
                peor = Some((v, ruta, d));
            }
        }
    }
    match peor {
        Some((v, ruta, duenos)) => match v.motivo() {
            None => h(Estado::Ok),
            Some(m) => {
                let mut x = h(Estado::Aviso).motivo(m).con("ruta", ruta);
                if !duenos.is_empty() {
                    let corte: Vec<&str> =
                        duenos.iter().take(MAX_DUENOS).map(String::as_str).collect();
                    x = x.con("duenos", corte.join(","));
                }
                x
            }
        },
        None => h(Estado::Ok),
    }
}

/// Los hallazgos `personas` (función pura): `lista` es la lista de la base
/// o el motivo por el que no se leyó (`sin-personas`, `personas-no-valen`
/// u otro); `ficheros`, los CODEOWNERS de la base que existen.
pub fn de_textos(lista: Result<&Personas, &str>, ficheros: &[(&str, &str)]) -> Vec<Hallazgo> {
    match lista {
        Ok(l) => vec![
            Hallazgo::nuevo(AREA, "lista", Estado::Ok),
            codeowners(l, ficheros),
        ],
        Err(m) => {
            let lista = if m == "personas-no-valen" {
                Hallazgo::nuevo(AREA, "lista", Estado::Falla)
                    .motivo(m)
                    .arreglo(RUTA)
            } else {
                Hallazgo::nuevo(AREA, "lista", Estado::NoComprobado).motivo(m)
            };
            vec![
                lista,
                Hallazgo::nuevo(AREA, "codeowners", Estado::NoComprobado).motivo(m),
            ]
        }
    }
}

/// Los dos hallazgos con el mismo `no-comprobado`.
fn sin_comprobar(motivo: &str) -> Vec<Hallazgo> {
    ["lista", "codeowners"]
        .into_iter()
        .map(|id| Hallazgo::nuevo(AREA, id, Estado::NoComprobado).motivo(motivo.to_owned()))
        .collect()
}

/// Los hallazgos `personas` del proyecto de `e` (solo se llama en uno de
/// formato 2): la lista y los CODEOWNERS de la base.
pub fn comprobar(e: &Entorno<'_>) -> Vec<Hallazgo> {
    let motivo = |i: &crate::contrato::Informe| i.valor("motivo").unwrap_or("error").to_owned();
    match crate::git::commit_de(e.git, e.dir, super::NOMBRE, crate::config::BASE) {
        Ok(Some(_)) => {}
        Ok(None) => return sin_comprobar("sin-base"),
        Err(i) => return sin_comprobar(&motivo(&i)),
    }
    let lista = crate::identidad::personas_de_base(e.git, e.dir);
    let lista = match &lista {
        Ok(l) => Ok(l),
        Err(i) if i.valor("motivo") == Some("personas") => Err("personas-no-valen".to_owned()),
        Err(i) => Err(motivo(i)),
    };
    let textos = match crate::git::estado::leer_blobs(
        e.git,
        e.dir,
        super::NOMBRE,
        crate::config::BASE,
        &CANDIDATOS,
    ) {
        Ok(t) => t,
        Err(i) => {
            let m = motivo(&i);
            let mut hs = de_textos(lista.as_ref().map(|l| *l).map_err(String::as_str), &[]);
            hs.truncate(1);
            hs.push(Hallazgo::nuevo(AREA, "codeowners", Estado::NoComprobado).motivo(m));
            return hs;
        }
    };
    let ficheros: Vec<(&str, &str)> = CANDIDATOS
        .iter()
        .zip(&textos)
        .filter_map(|(r, t)| t.as_deref().map(|t| (*r, t)))
        .collect();
    de_textos(
        lista.as_ref().map(|l| *l).map_err(String::as_str),
        &ficheros,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lista() -> Personas {
        Personas::leer(
            "personas:\n  - {id: 1, login: \"ana\"}\n  - {id: 2, login: \"luis\", papel: \"miembro\"}\n",
        )
        .unwrap_or_default()
    }

    fn linea(ficheros: &[(&str, &str)]) -> String {
        codeowners(&lista(), ficheros).linea()
    }

    fn uno(texto: &str) -> String {
        linea(&[(".github/CODEOWNERS", texto)])
    }

    /// Criterio 2: los dueños efectivos de `.taskcode/` con la última regla
    /// que casa, patrones con mayúsculas distintas y logins sin ellas.
    #[test]
    fn duenos_efectivos_de_taskcode() {
        assert_eq!(
            linea(&[]),
            "personas codeowners aviso motivo=sin-codeowners"
        );
        let r = "ruta=.github/CODEOWNERS";
        for (texto, esperado) in [
            (
                "/.taskcode/ @luis\n",
                format!("aviso motivo=sin-responsables {r} duenos=@luis"),
            ),
            (
                "/.taskcode/ @ana\n* @luis\n",
                format!("aviso motivo=sin-responsables {r} duenos=@luis"),
            ),
            ("* @luis\n/.taskcode/ @ana # dueña\n", "ok".to_owned()),
            ("# todo\n/.taskcode/ @ANA\n", "ok".to_owned()),
            (".taskcode/ @ana\n", "ok".to_owned()),
            // Sin `/`, a cualquier profundidad: `personas.yml` es de luis.
            (
                "/.taskcode/ @ana\npersonas.yml @luis\n",
                format!("aviso motivo=sin-responsables {r} duenos=@luis"),
            ),
            (
                "/.TASKCODE/ @ana\n",
                format!("aviso motivo=taskcode-sin-dueno {r}"),
            ),
            (
                "/.taskcode/ @ana @luis\n",
                format!("aviso motivo=dueno-no-responsable {r} duenos=@ana,@luis"),
            ),
            (
                "/.taskcode/ @org/equipo\n",
                format!("aviso motivo=dueno-no-verificable {r} duenos=@org/equipo"),
            ),
            (
                "docs/ @ana\n",
                format!("aviso motivo=taskcode-sin-dueno {r}"),
            ),
            (
                "/.taskcode/ @ana\nsrc/[ @ana\n",
                format!("aviso motivo=patron-no-valido {r}"),
            ),
            (
                "/.taskcode/personas.yml @ana\n",
                format!("aviso motivo=taskcode-sin-dueno {r}"),
            ),
            // Ronda 1: la exclusión `!` de GitLab no da un `ok` falso.
            (
                "/.taskcode/ @ana\n!/.taskcode/personas.yml\n",
                format!("aviso motivo=patron-no-valido {r}"),
            ),
            // Ronda 1: un rol `@@maintainer` no se puede comprobar.
            (
                "/.taskcode/ @@maintainer\n",
                format!("aviso motivo=dueno-no-verificable {r} duenos=@@maintainer"),
            ),
            // Ronda 1: el BOM inicial no rompe la primera regla.
            ("\u{feff}/.taskcode/ @ana\n", "ok".to_owned()),
        ] {
            assert_eq!(
                uno(texto),
                format!("personas codeowners {esperado}"),
                "{texto:?}"
            );
        }
    }

    /// Criterio 2: en GitLab la regla sin dueños hereda los de su sección y
    /// las secciones se unen; con varios ficheros gana el peor, con su ruta.
    #[test]
    fn secciones_de_gitlab_unen_duenos() {
        let gitlab = "[Base] @ana\n/.taskcode/\n^[Otra][2] @luis\n/.taskcode/\n";
        assert_eq!(
            linea(&[(".gitlab/CODEOWNERS", gitlab)]),
            "personas codeowners aviso motivo=dueno-no-responsable ruta=.gitlab/CODEOWNERS duenos=@ana,@luis"
        );
        assert_eq!(
            linea(&[(".gitlab/CODEOWNERS", "[Base] @ana\n/.taskcode/\n")]),
            "personas codeowners ok"
        );
        assert_eq!(
            linea(&[
                (".github/CODEOWNERS", "/.taskcode/ @ana\n"),
                ("CODEOWNERS", "/.taskcode/ @luis\n"),
            ]),
            "personas codeowners aviso motivo=sin-responsables ruta=CODEOWNERS duenos=@luis"
        );
    }

    /// La lista que no vale falla con su arreglo; sin lista, no se comprueba.
    #[test]
    fn lista_que_no_vale_o_que_falta() {
        let lineas = |r: Result<&Personas, &str>| -> Vec<String> {
            de_textos(r, &[]).iter().map(Hallazgo::linea).collect()
        };
        assert_eq!(
            lineas(Err("personas-no-valen")),
            [
                "personas lista falla motivo=personas-no-valen arreglo=.taskcode/personas.yml",
                "personas codeowners no-comprobado motivo=personas-no-valen",
            ]
        );
        assert_eq!(
            lineas(Err("sin-personas")),
            [
                "personas lista no-comprobado motivo=sin-personas",
                "personas codeowners no-comprobado motivo=sin-personas",
            ]
        );
        let l = lista();
        assert_eq!(
            lineas(Ok(&l)),
            [
                "personas lista ok",
                "personas codeowners aviso motivo=sin-codeowners"
            ]
        );
    }
}
