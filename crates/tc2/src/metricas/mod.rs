//! Metricas de las tareas (F8-1, parte a: TASK-058a): tiempo por fase,
//! rondas y tokens por tarea y por version de cierre, con las cifras de la
//! medicion de la 0.16 (`docs/auditoria/EFECTO-016-2026-11-13.md`).
//!
//! - [`fila`](mod@fila): la fila de una tarea, pura.
//! - [`agregado`]: [`por_version`], puro.
//! - [`fuente`]: de donde se leen las tareas (la rama de estado o, sin ella,
//!   las carpetas de la 0.16 de `develop`).
//! - `tc2 metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo
//!   DIR]...`: la linea `metricas ok proyectos=... tareas=N terminadas=M
//!   ilegibles=K` y, detras, la tabla por tarea o, con `--por-version`, la
//!   de cada proyecto y version. `--hasta` deja las tareas cuyo ultimo
//!   `finish` es de ese dia o anterior (una sin `finish` fechado no entra).
//!   Con `--json`, la linea en JSON con `filas` o `por_version` al lado.
//!
//! Hallazgos y «a la primera» (parte b) y los minutos de CI repetidos
//! (parte c) no estan aqui todavia.

pub mod agregado;
pub mod fila;
pub mod fuente;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Salida;
use crate::contrato::{Informe, Resultado, valor_de};
use crate::git::Git;
use crate::i18n::catalogo::metricas as txt;
use crate::i18n::{Idioma, Mensaje};

pub use agregado::{CifraTokens, GrupoVersion, por_version};
pub use fila::{FASES_TOKENS, Fila, fila};

/// Nombre de la orden.
pub const NOMBRE: &str = "metricas";

/// Lo que pide la linea de ordenes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Opciones {
    por_version: bool,
    hasta: Option<String>,
    repos: Vec<PathBuf>,
}

fn uso(motivo: &str) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(&txt::USO_METRICAS)
}

/// `AAAA-MM-DD` que es un dia.
fn es_dia(t: &str) -> bool {
    t.len() == 10 && crate::fecha::ms_de_iso(t).is_some() && !t.contains(['T', 't', ' '])
}

fn opciones(args: &[String]) -> Result<Opciones, Informe> {
    let mut o = Opciones::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--por-version" if !o.por_version => o.por_version = true,
            "--hasta" if o.hasta.is_none() => {
                let v = valor_de(&mut it, uso)?;
                if !es_dia(&v) {
                    return Err(uso("hasta-invalida"));
                }
                o.hasta = Some(v);
            }
            "--repo" => o.repos.push(PathBuf::from(valor_de(&mut it, uso)?)),
            _ => return Err(uso("argumento-desconocido")),
        }
    }
    Ok(o)
}

/// El nombre del proyecto de `dir`: su carpeta.
fn proyecto_de(dir: &Path) -> String {
    let real = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    real.file_name().map_or_else(
        || real.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// Las filas del repo de `dir`.
fn filas_de(g: &Git, dir: &Path) -> Result<(String, Vec<Fila>, usize), Informe> {
    let estado = fuente::abrir(g, dir)?;
    let proyecto = proyecto_de(dir);
    let (filas, ilegibles) =
        fuente::filas(estado.as_ref(), &proyecto).map_err(|f| f.informe(NOMBRE))?;
    Ok((proyecto, filas, ilegibles))
}

/// `tc2 metricas` (sin `--json`, que quita `lib.rs`) en `dir`.
pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -> Salida {
    let o = match opciones(args) {
        Ok(o) => o,
        Err(i) => return i.salida_en(json, idioma),
    };
    let repos = if o.repos.is_empty() {
        vec![dir.to_path_buf()]
    } else {
        o.repos.clone()
    };
    let mut proyectos = Vec::new();
    let mut filas = Vec::new();
    let mut ilegibles = 0;
    for r in &repos {
        if !r.is_dir() {
            return Informe::nuevo(NOMBRE, Resultado::Rechazada)
                .con("motivo", "repo-inexistente")
                .diagnostico(
                    Mensaje::nuevo(&txt::REPO_INEXISTENTE).con("repo", r.display().to_string()),
                )
                .salida_en(json, idioma);
        }
        match filas_de(g, r) {
            Ok((p, f, n)) => {
                proyectos.push(p);
                filas.extend(f);
                ilegibles += n;
            }
            Err(i) => {
                return i
                    .con("repo", r.display().to_string())
                    .salida_en(json, idioma);
            }
        }
    }
    if let Some(h) = &o.hasta {
        filas.retain(|f| f.dia_cierre.as_deref().is_some_and(|d| d <= h.as_str()));
    }
    let terminadas = filas
        .iter()
        .filter(|f| f.estado == crate::tarea::TERMINADA)
        .count();
    let i = Informe::nuevo(NOMBRE, Resultado::Ok)
        .con_lista("proyectos", proyectos.clone())
        .con("tareas", filas.len().to_string())
        .con("terminadas", terminadas.to_string())
        .con("ilegibles", ilegibles.to_string());
    let grupos: Vec<(String, Vec<GrupoVersion>)> = if o.por_version {
        proyectos
            .iter()
            .map(|p| {
                let de: Vec<Fila> = filas.iter().filter(|f| &f.proyecto == p).cloned().collect();
                (p.clone(), por_version(&de))
            })
            .collect()
    } else {
        Vec::new()
    };
    if json {
        let datos = if o.por_version {
            (
                "por_version",
                Value::Array(grupos.iter().map(grupos_json).collect()),
            )
        } else {
            ("filas", Value::Array(filas.iter().map(fila_json).collect()))
        };
        return con_datos(&i, idioma, datos);
    }
    let mut s = i.salida_en(false, idioma);
    let tabla = if o.por_version {
        tabla_versiones(&grupos, idioma)
    } else {
        tabla_filas(&filas, idioma)
    };
    s.stdout.push_str(&tabla);
    s
}

/// La linea en JSON con `datos` como una clave mas de la raiz.
fn con_datos(i: &Informe, idioma: Idioma, (clave, datos): (&str, Value)) -> Salida {
    let mut s = i.salida_en(true, idioma);
    if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(&i.json_en(idioma)) {
        raiz.insert(clave.to_owned(), datos);
        s.stdout = format!("{}\n", Value::Object(raiz));
    }
    s
}

fn fila_json(f: &Fila) -> Value {
    json!({
        "proyecto": f.proyecto,
        "id": f.id,
        "estado": f.estado,
        "version_cierre": f.version_cierre,
        "dia_cierre": f.dia_cierre,
        "total_min": f.total_min,
        "diseno_min": f.diseno_min,
        "curso_min": f.curso_min,
        "revision_min": f.revision_min,
        "rondas": f.rondas,
        "tokens": tokens_json(FASES_TOKENS.iter().zip(f.tokens).map(|(k, v)| (*k, json!(v)))),
    })
}

fn tokens_json<'a>(pares: impl Iterator<Item = (&'a str, Value)>) -> Value {
    Value::Object(pares.map(|(k, v)| (k.to_owned(), v)).collect())
}

fn grupos_json((proyecto, grupos): &(String, Vec<GrupoVersion>)) -> Value {
    let grupo = |g: &GrupoVersion| {
        json!({
            "version": g.version,
            "n": g.n,
            "con_total": g.con_total,
            "mediana_total_min": g.mediana_total_min,
            "con_revision": g.con_revision,
            "rondas_media": g.rondas_media,
            "tokens": tokens_json(FASES_TOKENS.iter().zip(g.tokens).map(|(k, c)| {
                (*k, json!({"suma": c.suma, "con_dato": c.con_dato, "media": c.media}))
            })),
        })
    };
    json!({"proyecto": proyecto, "grupos": grupos.iter().map(grupo).collect::<Vec<_>>()})
}

/// Un numero con coma decimal y sin ceros de mas (`2,62`, `2`).
fn decimal(x: f64) -> String {
    format!("{x}").replace('.', ",")
}

fn celda<T>(v: Option<T>, f: impl Fn(T) -> String) -> String {
    v.map_or_else(|| "—".to_owned(), f)
}

fn minutos(x: f64) -> String {
    format!("{}", x.round())
}

/// Tokens en millones con un decimal (`47,6 M`), como la tabla de EFECTO.
fn millones(x: f64) -> String {
    format!("{:.1} M", (x / 1e5).round() / 10.0).replace('.', ",")
}

fn tabla_filas(filas: &[Fila], idioma: Idioma) -> String {
    let mut t = format!(
        "{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_FILAS).texto(idioma),
        "---|".repeat(12)
    );
    for f in filas {
        let mut c = vec![
            f.proyecto.clone(),
            f.id.clone(),
            f.estado.clone(),
            celda(f.version_cierre.clone(), |v| v),
        ];
        for m in [f.total_min, f.diseno_min, f.curso_min, f.revision_min] {
            c.push(celda(m, minutos));
        }
        c.push(celda(f.rondas, |r| r.to_string()));
        c.extend(f.tokens.iter().map(|x| celda(*x, |v| v.to_string())));
        t.push_str(&format!("| {} |\n", c.join(" | ")));
    }
    t
}

fn tabla_versiones(grupos: &[(String, Vec<GrupoVersion>)], idioma: Idioma) -> String {
    let mut t = format!(
        "{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_VERSIONES).texto(idioma),
        "---|".repeat(9)
    );
    let sin = Mensaje::nuevo(&txt::SIN_VERSION).texto(idioma);
    for (p, gs) in grupos {
        for g in gs {
            let mut c = vec![
                p.clone(),
                g.version.clone().unwrap_or_else(|| sin.clone()),
                g.n.to_string(),
                celda(g.mediana_total_min, |m| {
                    format!("{} (n={})", minutos(m), g.con_total)
                }),
                g.con_revision.to_string(),
                celda(g.rondas_media, decimal),
            ];
            c.extend(
                g.tokens
                    .iter()
                    .map(|x| celda(x.media, |m| format!("{} (n={})", millones(m), x.con_dato))),
            );
            t.push_str(&format!("| {} |\n", c.join(" | ")));
        }
    }
    t.push_str(&Mensaje::nuevo(&txt::NOTA_VERSIONES).texto(idioma));
    t.push('\n');
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    /// Criterio 2: argumentos de mas o mal formados son `uso` (2), con el
    /// uso en los dos idiomas; `--repo` se repite y `--hasta` exige un dia.
    #[test]
    fn opciones_y_uso() -> Result<(), Informe> {
        let o = opciones(&a(&["--repo", "x", "--por-version", "--repo", "y"]))?;
        assert_eq!(o.repos, vec![PathBuf::from("x"), PathBuf::from("y")]);
        assert!(o.por_version);
        for (args, motivo) in [
            (&["sobra"][..], "argumento-desconocido"),
            (
                &["--por-version", "--por-version"][..],
                "argumento-desconocido",
            ),
            (&["--hasta", "2026-13-01"][..], "hasta-invalida"),
            (&["--hasta", "2026-11-13T10:00"][..], "hasta-invalida"),
            (&["--repo"][..], "falta-valor"),
        ] {
            let r = opciones(&a(args));
            let e = r.as_ref().err().map(|i| (i.resultado, i.valor("motivo")));
            assert_eq!(e, Some((Resultado::Uso, Some(motivo))), "{args:?}");
        }
        assert_eq!(
            opciones(&a(&["--hasta", "2026-11-13"]))?.hasta.as_deref(),
            Some("2026-11-13")
        );
        Ok(())
    }

    #[test]
    fn formatos_de_celda() {
        assert_eq!(decimal(2.62), "2,62");
        assert_eq!(decimal(2.0), "2");
        assert_eq!(millones(47_612_345.0), "47,6 M");
        assert_eq!(millones(10_004_888.0), "10,0 M");
        assert_eq!(minutos(171.5), "172");
    }
}
