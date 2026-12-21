//! Metricas de las tareas (F8-1): tiempo por fase, rondas, hallazgos,
//! «a la primera», tokens y CI repetidos por tarea y por version de cierre
//! (TASK-058a/b/c), con las cifras de la medicion de la 0.16
//! (`docs/auditoria/EFECTO-016-2026-11-13.md`).
//!
//! - [`fila`](mod@fila): la fila de una tarea, pura.
//! - [`agregado`]: [`por_version`], puro.
//! - [`fuente`]: de donde se leen las tareas (la rama de estado o, sin ella,
//!   las carpetas de la 0.16 de `develop`).
//! - [`ci`]: pares `(arbol, perfil)` con mas de una `ejecutada` (F5-2).
//! - `tc2 metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo
//!   DIR]...`: la linea `metricas ok proyectos=... tareas=N terminadas=M
//!   ilegibles=K` y, detras, la tabla por tarea o, con `--por-version`, la
//!   de cada proyecto y version, mas la tabla de CI y la nota de TASK-403.
//!   `--hasta` deja las tareas cuyo ultimo `finish` es de ese dia o anterior
//!   (una sin `finish` fechado no entra). Con `--json`, la linea en JSON con
//!   `filas` o `por_version` y el hermano `ci`.
//! - `--informe X.Y.Z` (F8-3, [`informe`](mod@informe)): en vez de las tablas,
//!   la version frente a la anterior, con `version=`, `anterior=` y las dos
//!   auditorias en la linea y una tabla por proyecto; con `--json`, el
//!   hermano `informe`. Incompatible con `--por-version`. Lleva el bloque de
//!   acierto de las tareas de esa version (TASK-089c).
//! - `--acierto` (F8-6, [`acierto`]): `peor=` y `escapados=` en la linea y,
//!   detras, que skill, agente, modelo o revisora rinde peor para su coste;
//!   con `--json`, el hermano `acierto`. Incompatible con `--por-version` y
//!   `--informe`.

pub mod acierto;
pub mod agregado;
pub mod ci;
pub mod coste;
pub mod fila;
pub mod fuente;
pub mod hallazgos;
pub mod informe;
pub mod presupuesto;
pub mod resumen;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Salida;
use crate::contrato::{Informe, Resultado, valor_de};
use crate::git::Git;
use crate::i18n::catalogo::metricas as txt;
use crate::i18n::{Idioma, Mensaje};
use crate::plataforma::{Paso, Personas};

pub use agregado::{CifraTokens, GrupoVersion, por_version};
pub use ci::{Linea, NOTA_TASK_403, lineas_de_resumen, parsear_linea, repetidas};
pub use fila::{FASES_TOKENS, Fila, con_hallazgos, fila};
pub use hallazgos::{
    Informe016, ResumenHallazgos, SEVERIDADES, VeredictoInforme, aprobada_a_la_primera_016,
    aprobada_a_la_primera_20, leer_tabla_016, resumir_016, resumir_20, veredicto_informe,
    veredicto_ronda,
};
pub use presupuesto::{Dictamen, SIN_FUENTE, dictamen, motivo_sin_fuente};

/// Una tarea en la tabla de CI: `None` en `repetidas` es «no se leyo» (`—`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct CiTarea {
    proyecto: String,
    id: String,
    pr: Option<u64>,
    repetidas: Option<u64>,
}

/// Agregado por repo (no es la suma de las tareas).
#[derive(Debug, Clone, PartialEq, Eq)]
struct CiRepo {
    proyecto: String,
    repetidas: Option<u64>,
}

/// Nombre de la orden.
pub const NOMBRE: &str = "metricas";

/// Lo que pide la linea de ordenes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Opciones {
    por_version: bool,
    acierto: bool,
    informe: Option<String>,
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
            "--acierto" if !o.acierto => o.acierto = true,
            "--hasta" if o.hasta.is_none() => {
                let v = valor_de(&mut it, uso)?;
                if !es_dia(&v) {
                    return Err(uso("hasta-invalida"));
                }
                o.hasta = Some(v);
            }
            "--informe" if o.informe.is_none() => {
                let v = valor_de(&mut it, uso)?;
                let v = v.strip_prefix('v').unwrap_or(&v).to_owned();
                if !distribucion::version_valida(&v) {
                    return Err(uso("informe-invalido"));
                }
                o.informe = Some(v);
            }
            "--repo" => o.repos.push(PathBuf::from(valor_de(&mut it, uso)?)),
            _ => return Err(uso("argumento-desconocido")),
        }
    }
    if o.por_version && o.informe.is_some() {
        return Err(uso("informe-y-por-version"));
    }
    if o.acierto && o.por_version {
        return Err(uso("acierto-y-por-version"));
    }
    if o.acierto && o.informe.is_some() {
        return Err(uso("acierto-e-informe"));
    }
    Ok(o)
}

/// La etiqueta de cada raiz de repo: el nombre de su carpeta o, si otra
/// raiz distinta se llama igual, su ruta entera (las tareas de dos repos
/// homonimos no se juntan en un proyecto).
fn etiquetas(raices: &[PathBuf]) -> Vec<String> {
    let nombre = |r: &PathBuf| {
        r.file_name().map_or_else(
            || r.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        )
    };
    raices
        .iter()
        .map(|r| {
            let n = nombre(r);
            if raices.iter().filter(|o| nombre(o) == n).count() > 1 {
                r.display().to_string()
            } else {
                n
            }
        })
        .collect()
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
    // Un repo por raiz (canonica): dos `--repo` que son el mismo repo, o
    // una subcarpeta suya, se leen una vez.
    let mut abiertos: Vec<fuente::Abierto<'_>> = Vec::new();
    let mut vistos: Vec<PathBuf> = Vec::new();
    for r in &repos {
        if !r.is_dir() {
            return Informe::nuevo(NOMBRE, Resultado::Rechazada)
                .con("motivo", "repo-inexistente")
                .diagnostico(
                    Mensaje::nuevo(&txt::REPO_INEXISTENTE).con("repo", r.display().to_string()),
                )
                .salida_en(json, idioma);
        }
        match fuente::abrir(g, r) {
            Ok(a) => {
                let clave = std::fs::canonicalize(&a.raiz).unwrap_or_else(|_| a.raiz.clone());
                if !vistos.contains(&clave) {
                    vistos.push(clave);
                    abiertos.push(a);
                }
            }
            Err(i) => {
                return i
                    .con("repo", r.display().to_string())
                    .salida_en(json, idioma);
            }
        }
    }
    let raices: Vec<PathBuf> = abiertos.iter().map(|a| a.raiz.clone()).collect();
    let proyectos = etiquetas(&raices);
    let mut filas = Vec::new();
    let mut ramas = Vec::new();
    let mut ilegibles = 0;
    for ((a, p), raiz) in abiertos.iter().zip(&proyectos).zip(&raices) {
        match fuente::filas(a.estado.as_ref(), p) {
            Ok((f, r, n)) => {
                filas.extend(f);
                ramas.extend(r);
                ilegibles += n;
            }
            Err(e) => {
                return e
                    .informe(NOMBRE)
                    .con("repo", raiz.display().to_string())
                    .salida_en(json, idioma);
            }
        }
    }
    // `hasta` filtra filas; las ramas van en paralelo hasta aqui.
    let (filas, ramas) = hasta_con_ramas(filas, ramas, o.hasta.as_deref());
    let terminadas = filas
        .iter()
        .filter(|f| f.estado == crate::tarea::TERMINADA)
        .count();
    let (ci_tareas, ci_repos, sin_leer) = ci_de_filas(&filas, &ramas, &raices, &proyectos, g);
    let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
        .con_lista("proyectos", proyectos.clone())
        .con("tareas", filas.len().to_string())
        .con("terminadas", terminadas.to_string())
        .con("ilegibles", ilegibles.to_string());
    if !sin_leer.is_empty() {
        i = i.con_lista("ci-sin-leer", sin_leer.clone());
    }
    if let Some(v) = o.informe.as_deref() {
        let informes = informes_de(&filas, &proyectos, &raices, v, &ci_tareas, &sin_leer);
        return salida_informe(i, v, &informes, &filas, json, idioma);
    }
    if o.acierto {
        return salida_acierto(i, &filas, &ci_tareas, &ci_repos, json, idioma);
    }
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
    let ci_json = ci_json(&ci_tareas, &ci_repos);
    if json {
        let datos = if o.por_version {
            (
                "por_version",
                Value::Array(grupos.iter().map(grupos_json).collect()),
            )
        } else {
            ("filas", Value::Array(filas.iter().map(fila_json).collect()))
        };
        return con_datos_y_ci(&i, idioma, datos, ci_json);
    }
    let mut s = i.salida_en(false, idioma);
    let tabla = if o.por_version {
        tabla_versiones(&grupos, idioma)
    } else {
        tabla_filas(&filas, idioma)
    };
    s.stdout.push_str(&tabla);
    s.stdout.push_str(&tabla_ci(&ci_tareas, &ci_repos, idioma));
    s
}

/// El informe de `version` de cada proyecto que la tiene, con su CI y los
/// nombres de su `docs/auditoria/` (sin carpeta, ninguno).
fn informes_de(
    filas: &[Fila],
    proyectos: &[String],
    raices: &[PathBuf],
    version: &str,
    ci: &[CiTarea],
    sin_leer: &[String],
) -> Vec<(String, informe::InformeVersion)> {
    proyectos
        .iter()
        .zip(raices)
        .filter_map(|(p, raiz)| {
            let de: Vec<Fila> = filas.iter().filter(|f| &f.proyecto == p).cloned().collect();
            let ci_p: Vec<informe::CiDeTarea> = ci
                .iter()
                .filter(|c| &c.proyecto == p)
                .map(|c| informe::CiDeTarea {
                    id: c.id.clone(),
                    pr: c.pr,
                    repetidas: c.repetidas,
                })
                .collect();
            let mut nombres: Vec<String> = std::fs::read_dir(raiz.join("docs").join("auditoria"))
                .map(|d| {
                    d.flatten()
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            nombres.sort();
            informe::informe(&de, version, &ci_p, sin_leer.contains(p), &nombres)
                .map(|i| (p.clone(), i))
        })
        .collect()
}

/// Las filas que cierran en `version`: el bloque de acierto del informe no
/// ve las de otras versiones (TASK-089c).
fn de_version(filas: &[Fila], version: &str) -> Vec<Fila> {
    filas
        .iter()
        .filter(|f| f.version_cierre.as_deref() == Some(version))
        .cloned()
        .collect()
}

/// La salida de `--informe`: rechazada si ningun proyecto tiene la version.
/// Lleva el bloque de acierto (TASK-089c) de las tareas de `filas` que
/// cierran en esa version.
fn salida_informe(
    i: Informe,
    version: &str,
    informes: &[(String, informe::InformeVersion)],
    filas: &[Fila],
    json: bool,
    idioma: Idioma,
) -> Salida {
    if informes.is_empty() {
        return Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "version-sin-tareas")
            .con("version", version)
            .diagnostico(Mensaje::nuevo(&txt::VERSION_SIN_TAREAS).con("version", version))
            .salida_en(json, idioma);
    }
    let lista = |f: &dyn Fn(&informe::InformeVersion) -> String| -> Vec<String> {
        informes.iter().map(|(_, x)| f(x)).collect()
    };
    let ninguna = "ninguna".to_owned();
    let i = i
        .con("version", version)
        .con_lista(
            "anterior",
            lista(&|x| x.anterior.clone().unwrap_or_else(|| ninguna.clone())),
        )
        .con_lista(
            "auditoria-interna",
            lista(&|x| x.auditorias.interna.clave().to_owned()),
        )
        .con_lista(
            "auditoria-externa",
            lista(&|x| x.auditorias.externa.clave().to_owned()),
        );
    let (i, acierto, tabla_acierto) = bloque_acierto(i, &de_version(filas, version), idioma);
    if json {
        let mut s = i.salida_en(true, idioma);
        if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(&i.json_en(idioma)) {
            raiz.insert(
                "informe".to_owned(),
                Value::Array(informes.iter().map(informe_json).collect()),
            );
            raiz.insert("acierto".to_owned(), acierto);
            s.stdout = format!("{}\n", Value::Object(raiz));
        }
        return s;
    }
    let mut s = i.salida_en(false, idioma);
    s.stdout.push_str(&tabla_informe(informes, idioma));
    s.stdout.push('\n');
    s.stdout.push_str(&tabla_acierto);
    s
}

fn auditoria_json(a: &informe::Auditoria) -> Value {
    match a {
        informe::Auditoria::Presente(f) => json!({"estado": a.clave(), "fichero": f}),
        _ => json!({"estado": a.clave()}),
    }
}

fn informe_json((proyecto, x): &(String, informe::InformeVersion)) -> Value {
    json!({
        "proyecto": proyecto,
        "version": x.version,
        "anterior": x.anterior,
        "auditorias": {
            "interna": auditoria_json(&x.auditorias.interna),
            "externa": auditoria_json(&x.auditorias.externa),
        },
        "cifras": x.cifras.iter().map(|c| json!({
            "nombre": c.nombre,
            "anterior": c.anterior,
            "actual": c.actual,
            "delta": c.delta(),
        })).collect::<Vec<_>>(),
    })
}

fn tabla_informe(informes: &[(String, informe::InformeVersion)], idioma: Idioma) -> String {
    let num = |x: f64| decimal(agregado::redondeo(x, 2));
    let mut t = String::new();
    for (p, x) in informes {
        // Una linea en blanco separa cada tabla de lo anterior: GFM pegaria
        // dos tablas seguidas, o la nota a la ultima fila.
        t.push_str(&format!(
            "\n{}\n|{}\n",
            Mensaje::nuevo(&txt::CABECERA_INFORME).texto(idioma),
            "---|".repeat(5)
        ));
        for c in &x.cifras {
            t.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                p,
                c.nombre,
                celda(c.anterior, num),
                celda(c.actual, num),
                celda(c.delta(), |d| format!(
                    "{}{}",
                    if d > 0.0 { "+" } else { "" },
                    num(d)
                )),
            ));
        }
    }
    t.push('\n');
    t.push_str(&Mensaje::nuevo(&txt::NOTA_INFORME).texto(idioma));
    t.push('\n');
    t
}

/// Filtra por `--hasta` manteniendo las ramas alineadas con las filas.
fn hasta_con_ramas(
    filas: Vec<Fila>,
    ramas: Vec<Option<String>>,
    hasta: Option<&str>,
) -> (Vec<Fila>, Vec<Option<String>>) {
    let Some(h) = hasta else {
        return (filas, ramas);
    };
    let mut f2 = Vec::new();
    let mut r2 = Vec::new();
    for (f, r) in filas.into_iter().zip(ramas) {
        if f.dia_cierre.as_deref().is_some_and(|d| d <= h) {
            f2.push(f);
            r2.push(r);
        }
    }
    (f2, r2)
}

/// Lee CI por tarea y por repo via el puerto; un fallo no tumba la tabla local.
fn ci_de_filas(
    filas: &[Fila],
    ramas: &[Option<String>],
    raices: &[PathBuf],
    proyectos: &[String],
    g: &Git,
) -> (Vec<CiTarea>, Vec<CiRepo>, Vec<String>) {
    let mut por_proyecto: Vec<(String, PathBuf)> = proyectos
        .iter()
        .cloned()
        .zip(raices.iter().cloned())
        .collect();
    por_proyecto.sort_by(|a, b| a.0.cmp(&b.0));
    por_proyecto.dedup_by(|a, b| a.0 == b.0);

    let mut ci_tareas = Vec::new();
    let mut ci_repos = Vec::new();
    let mut sin_leer = Vec::new();
    let vacias = Personas::nuevas([]);

    for (proyecto, raiz) in &por_proyecto {
        let indices: Vec<usize> = filas
            .iter()
            .enumerate()
            .filter(|(_, f)| &f.proyecto == proyecto)
            .map(|(i, _)| i)
            .collect();

        let conectar = crate::identidad::conectar_produccion(g, raiz);
        let conectada = match conectar(&vacias) {
            Ok(c) => c,
            Err(_) => {
                // Sin token / sin origin: todas `—`, la nota sigue.
                for &i in &indices {
                    ci_tareas.push(CiTarea {
                        proyecto: proyecto.clone(),
                        id: filas[i].id.clone(),
                        pr: None,
                        repetidas: None,
                    });
                }
                ci_repos.push(CiRepo {
                    proyecto: proyecto.clone(),
                    repetidas: None,
                });
                continue;
            }
        };

        let tareas: Vec<(&str, Option<&str>)> = indices
            .iter()
            .map(|&i| (filas[i].id.as_str(), ramas[i].as_deref()))
            .collect();
        let (p, rol) = (conectada.plataforma.as_ref(), conectada.rol);
        let (tareas_ci, repo, fallo) =
            ci_de_proyecto(proyecto, &tareas, |r| p.verificacion_de_rama(rol, r));
        if fallo {
            sin_leer.push(proyecto.clone());
        }
        ci_tareas.extend(tareas_ci);
        ci_repos.push(repo);
    }

    (ci_tareas, ci_repos, sin_leer)
}

/// Lo leido de una rama: `None` = fallo de la API; `Some(None)` = sin PR;
/// `Some(Some((pr, repetidas)))` = PR con su conteo.
type LecturaRama = Option<Option<(u64, u64)>>;

/// CI de un proyecto. Cada rama se lee una sola vez: las tareas de un lote
/// comparten rama y PR, y sus lineas entran una vez en el agregado del repo.
/// El repo queda en `None` si alguna lectura fallo (dato parcial) o si
/// ninguna tarea tiene PR; el `bool` dice si hubo fallo.
fn ci_de_proyecto(
    proyecto: &str,
    tareas: &[(&str, Option<&str>)],
    mut leer: impl FnMut(&str) -> Paso<Option<(u64, Vec<String>)>>,
) -> (Vec<CiTarea>, CiRepo, bool) {
    let mut leidas: BTreeMap<&str, LecturaRama> = BTreeMap::new();
    let mut lineas_repo: Vec<ci::Linea> = Vec::new();
    let mut ci_tareas = Vec::new();
    for &(id, rama) in tareas {
        let lectura = match rama {
            None => Some(None),
            Some(r) => *leidas.entry(r).or_insert_with(|| match leer(r) {
                Err(_) => None,
                Ok(None) => Some(None),
                Ok(Some((pr, resumenes))) => {
                    let lineas: Vec<ci::Linea> = resumenes
                        .iter()
                        .flat_map(|s| lineas_de_resumen(s))
                        .collect();
                    let n = repetidas(&lineas);
                    lineas_repo.extend(lineas);
                    Some(Some((pr, n)))
                }
            }),
        };
        let (pr, n) = lectura.flatten().unzip();
        ci_tareas.push(CiTarea {
            proyecto: proyecto.to_owned(),
            id: id.to_owned(),
            pr,
            repetidas: n,
        });
    }
    let fallo = leidas.values().any(Option::is_none);
    let con_pr = leidas.values().any(|l| matches!(l, Some(Some(_))));
    let repetidas_repo = (!fallo && con_pr).then(|| repetidas(&lineas_repo));
    (
        ci_tareas,
        CiRepo {
            proyecto: proyecto.to_owned(),
            repetidas: repetidas_repo,
        },
        fallo,
    )
}

fn ci_json(tareas: &[CiTarea], repos: &[CiRepo]) -> Value {
    json!({
        "por_tarea": tareas.iter().map(|t| json!({
            "proyecto": t.proyecto,
            "id": t.id,
            "pr": t.pr,
            "repetidas": t.repetidas,
        })).collect::<Vec<_>>(),
        "por_repo": repos.iter().map(|r| json!({
            "proyecto": r.proyecto,
            "repetidas": r.repetidas,
        })).collect::<Vec<_>>(),
        "nota_task_403": NOTA_TASK_403,
    })
}

/// La linea `peor=` de `--acierto`: los culpables con diferencia clara o,
/// sin ninguno, por que no se nombra (nunca se inventa un culpable).
fn peor_de(conjuntos: &[acierto::Conjunto]) -> Vec<String> {
    let culpables: Vec<String> = conjuntos
        .iter()
        .filter_map(acierto::Conjunto::culpable)
        .collect();
    if !culpables.is_empty() {
        return culpables;
    }
    let comparados = conjuntos.iter().any(|c| c.veredicto.peor().is_some());
    vec![
        if comparados {
            "sin-diferencia-clara"
        } else {
            "sin-datos-suficientes"
        }
        .to_owned(),
    ]
}

/// El bloque de acierto (F8-6) de `filas`, comun a `--acierto` y a
/// `--informe`: la linea gana `peor=` y `escapados=`, y se devuelven el JSON
/// (`conjuntos`, `escapados`, `nota`) y las tablas con la nota.
fn bloque_acierto(i: Informe, filas: &[Fila], idioma: Idioma) -> (Informe, Value, String) {
    let conjuntos = acierto::medir(filas);
    let (total, tareas) = acierto::escapados_de(filas);
    let i = i
        .con_lista("peor", peor_de(&conjuntos))
        .con("escapados", total.to_string());
    let nota = Mensaje::nuevo(&txt::NOTA_ACIERTO).texto(idioma);
    let datos = json!({
        "conjuntos": conjuntos.iter().map(|c| json!({
            "dimension": c.dimension,
            "rol": c.rol,
            "estrato": c.estrato,
            "veredicto": c.veredicto.texto(),
            "peor": c.veredicto.peor(),
            "grupos": c.grupos.iter().map(|g| {
                let mut v = json!({
                    "valor": g.valor,
                    "n": g.n,
                    "tokens_medios": g.tokens_medios,
                    "puntos_medios": g.puntos_medios,
                    "indice": g.indice,
                });
                // TASK-185b: de donde sale el modelo, solo en su dimension.
                if c.dimension == acierto::DIMENSIONES[0] {
                    v["fuente_modelo"] =
                        json!({"usado": g.n_usado, "anotado": g.n - g.n_usado});
                }
                v
            }).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "escapados": {
            "total": total,
            "tareas": tareas.iter().map(|(p, id, n)| json!({"proyecto": p, "id": id, "escapados": n})).collect::<Vec<_>>(),
        },
        "nota": nota,
    });
    let mut t = format!(
        "{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_ACIERTO).texto(idioma),
        "---|".repeat(8)
    );
    for c in &conjuntos {
        for g in &c.grupos {
            t.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
                c.dimension,
                c.rol,
                c.estrato,
                g.valor,
                g.n,
                millones(g.tokens_medios),
                decimal(agregado::redondeo(g.puntos_medios, 2)),
                millones(g.indice),
            ));
        }
    }
    // TASK-185b: de donde sale el modelo de cada grupo (linea aparte, para
    // no cambiar las columnas de la tabla).
    let modelos: Vec<String> = conjuntos
        .iter()
        .filter(|c| c.dimension == acierto::DIMENSIONES[0])
        .flat_map(|c| {
            c.grupos.iter().map(move |g| {
                format!(
                    "- {} {} {}: usado={} anotado={}\n",
                    c.rol,
                    c.estrato,
                    g.valor,
                    g.n_usado,
                    g.n - g.n_usado
                )
            })
        })
        .collect();
    if !modelos.is_empty() {
        t.push_str(&format!(
            "\n{}\n{}",
            Mensaje::nuevo(&txt::FUENTE_MODELO).texto(idioma),
            modelos.concat()
        ));
    }
    t.push_str(&format!(
        "\n{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_VEREDICTO).texto(idioma),
        "---|".repeat(5)
    ));
    for c in &conjuntos {
        t.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            c.dimension,
            c.rol,
            c.estrato,
            c.veredicto.peor().unwrap_or("—"),
            c.veredicto.texto(),
        ));
    }
    t.push_str(&format!(
        "\n{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_ESCAPADOS).texto(idioma),
        "---|".repeat(3)
    ));
    for (p, id, n) in &tareas {
        t.push_str(&format!("| {p} | {id} | {n} |\n"));
    }
    t.push_str(&nota);
    t.push('\n');
    (i, datos, t)
}

/// La salida de `--acierto` (F8-6).
fn salida_acierto(
    i: Informe,
    filas: &[Fila],
    ci_tareas: &[CiTarea],
    ci_repos: &[CiRepo],
    json: bool,
    idioma: Idioma,
) -> Salida {
    let (i, datos, tabla) = bloque_acierto(i, filas, idioma);
    if json {
        return con_datos_y_ci(&i, idioma, ("acierto", datos), ci_json(ci_tareas, ci_repos));
    }
    let mut s = i.salida_en(false, idioma);
    s.stdout.push_str(&tabla);
    s
}

/// La linea en JSON con `datos` y el hermano `ci`.
fn con_datos_y_ci(i: &Informe, idioma: Idioma, (clave, datos): (&str, Value), ci: Value) -> Salida {
    let mut s = i.salida_en(true, idioma);
    if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(&i.json_en(idioma)) {
        raiz.insert(clave.to_owned(), datos);
        raiz.insert("ci".to_owned(), ci);
        s.stdout = format!("{}\n", Value::Object(raiz));
    }
    s
}

fn tabla_ci(tareas: &[CiTarea], repos: &[CiRepo], idioma: Idioma) -> String {
    let mut t = format!(
        "\n{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_CI).texto(idioma),
        "---|".repeat(4)
    );
    for x in tareas {
        t.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            x.proyecto,
            x.id,
            celda(x.pr, |n| n.to_string()),
            celda(x.repetidas, |n| n.to_string()),
        ));
    }
    t.push_str(&format!(
        "{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_CI_REPO).texto(idioma),
        "---|".repeat(2)
    ));
    for r in repos {
        t.push_str(&format!(
            "| {} | {} |\n",
            r.proyecto,
            celda(r.repetidas, |n| n.to_string()),
        ));
    }
    t.push_str(&Mensaje::nuevo(&txt::NOTA_CI).texto(idioma));
    t.push('\n');
    t.push_str(NOTA_TASK_403);
    t.push('\n');
    t
}

fn severidad_json(c: [u32; 4]) -> Value {
    Value::Object(
        SEVERIDADES
            .iter()
            .zip(c)
            .map(|(k, v)| ((*k).to_owned(), json!(v)))
            .collect(),
    )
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
        "a_la_primera": f.a_la_primera,
        "hallazgos_por_severidad": f.hallazgos.por_severidad.map(severidad_json),
        "sin_tabla_hallazgos": f.hallazgos.sin_tabla,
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
            "aprobadas_primera": g.aprobadas_primera,
            "pct_aprobada_primera": g.pct_aprobada_primera,
            "con_hallazgos": g.con_hallazgos,
            "sin_tabla_hallazgos": g.sin_tabla_hallazgos,
            "hallazgos_por_severidad": severidad_json(g.hallazgos_por_severidad),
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

fn pct_primera(g: &GrupoVersion) -> String {
    celda(g.pct_aprobada_primera, |p| {
        format!("{}% ({})", decimal(p), g.aprobadas_primera)
    })
}

fn tabla_filas(filas: &[Fila], idioma: Idioma) -> String {
    let mut t = format!(
        "{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_FILAS).texto(idioma),
        "---|".repeat(14)
    );
    for f in filas {
        let hall = f
            .hallazgos
            .por_severidad
            .map(|c| format!("C{} I{} M{}", c[0], c[1], c[2]))
            .unwrap_or_else(|| {
                if f.hallazgos.sin_tabla {
                    "sin tabla".to_owned()
                } else {
                    "—".to_owned()
                }
            });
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
        c.push(if f.a_la_primera {
            "si".to_owned()
        } else {
            "no".to_owned()
        });
        c.push(hall);
        c.extend(f.tokens.iter().map(|x| celda(*x, |v| v.to_string())));
        t.push_str(&format!("| {} |\n", c.join(" | ")));
    }
    t
}

fn tabla_versiones(grupos: &[(String, Vec<GrupoVersion>)], idioma: Idioma) -> String {
    let mut t = format!(
        "{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_VERSIONES).texto(idioma),
        "---|".repeat(10)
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
                pct_primera(g),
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
    t.push_str(&format!(
        "{}\n|{}\n",
        Mensaje::nuevo(&txt::CABECERA_HALLAZGOS_VERSIONES).texto(idioma),
        "---|".repeat(8)
    ));
    for (p, gs) in grupos {
        for g in gs {
            let s = g.hallazgos_por_severidad;
            let c = [
                p.clone(),
                g.version.clone().unwrap_or_else(|| sin.clone()),
                g.con_hallazgos.to_string(),
                g.sin_tabla_hallazgos.to_string(),
                s[0].to_string(),
                s[1].to_string(),
                s[2].to_string(),
                s[3].to_string(),
            ];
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

    /// IMP-2 de la ronda 1 de TASK-089b: `peor=` nombra los culpables con
    /// diferencia clara; si no hay, `sin-diferencia-clara` cuando algo se
    /// comparo y `sin-datos-suficientes` si nada.
    #[test]
    fn peor_de_nombra_solo_diferencias_claras() {
        let conjunto = |v: acierto::Veredicto| acierto::Conjunto {
            dimension: "agente",
            rol: "diseno",
            estrato: "M02".to_owned(),
            grupos: Vec::new(),
            veredicto: v,
        };
        let falta = conjunto(acierto::Veredicto::SinDatosSuficientes);
        let tibio = conjunto(acierto::Veredicto::SinDiferenciaClara("a".to_owned()));
        let claro = conjunto(acierto::Veredicto::Clara("x:y".to_owned()));
        assert_eq!(
            peor_de(std::slice::from_ref(&falta)),
            ["sin-datos-suficientes"]
        );
        assert_eq!(
            peor_de(&[falta.clone(), tibio.clone()]),
            ["sin-diferencia-clara"]
        );
        assert_eq!(peor_de(&[falta, tibio, claro]), ["agente:x:y:diseno:M02"]);
    }

    use crate::prueba::cadenas as a;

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
            (&["--informe", "x.y"][..], "informe-invalido"),
            (
                &["--informe", "1.0.0", "--por-version"][..],
                "informe-y-por-version",
            ),
        ] {
            let r = opciones(&a(args));
            let e = r.as_ref().err().map(|i| (i.resultado, i.valor("motivo")));
            assert_eq!(e, Some((Resultado::Uso, Some(motivo))), "{args:?}");
        }
        assert_eq!(
            opciones(&a(&["--informe", "v2.0.0"]))?.informe.as_deref(),
            Some("2.0.0")
        );
        assert_eq!(
            opciones(&a(&["--hasta", "2026-11-13"]))?.hasta.as_deref(),
            Some("2026-11-13")
        );
        Ok(())
    }

    /// `--hasta`: entra la tarea cuyo ultimo `finish` es del mismo dia; no
    /// la que lo tiene al dia siguiente (aunque el ultimo `finish` del
    /// fichero sea anterior: cuenta el ultimo en el tiempo) ni la que no
    /// tiene `finish` fechado. Sin `--hasta`, todas.
    #[test]
    fn hasta_por_el_ultimo_finish_en_el_tiempo() -> Result<(), crate::tarea::ErrorTarea> {
        use fila::tests::doc_016;
        let mismo_dia = doc_016(&[
            ("2026-11-13T09:00:00Z", "plan", "0.16.0"),
            ("2026-11-13T23:59:59Z", "finish", "0.16.0"),
        ])?;
        let dia_siguiente = doc_016(&[
            ("2026-11-14T00:00:01Z", "finish", "0.16.0"),
            ("2026-11-13T10:00:00Z", "finish", "0.16.0"),
        ])?;
        let sin_finish = doc_016(&[("2026-11-10T09:00:00Z", "plan", "0.16.0")])?;
        let filas = vec![
            fila("mismo-dia", &mismo_dia, &[]),
            fila("dia-siguiente", &dia_siguiente, &[]),
            fila("sin-finish", &sin_finish, &[]),
        ];
        let quedan = |h: Option<&str>| -> Vec<String> {
            let n = filas.len();
            hasta_con_ramas(filas.clone(), vec![None; n], h)
                .0
                .into_iter()
                .map(|f| f.proyecto)
                .collect()
        };
        assert_eq!(quedan(Some("2026-11-13")), vec!["mismo-dia"]);
        assert_eq!(quedan(None).len(), 3);
        Ok(())
    }

    /// Dos raices distintas con la misma carpeta se rotulan con su ruta (no
    /// se juntan); las demas, con el nombre de la carpeta.
    #[test]
    fn etiquetas_de_repos_homonimos() {
        let r = |s: &str| PathBuf::from(s);
        assert_eq!(
            etiquetas(&[r("C:/a/app"), r("C:/b/app"), r("C:/c/otro")]),
            vec!["C:/a/app", "C:/b/app", "otro"]
        );
        assert_eq!(etiquetas(&[r("C:/a/app")]), vec!["app"]);
    }

    /// IMP-3 de la ronda 1: `--informe` de punta a punta sin red. Lee
    /// `docs/auditoria/` de la raiz (M9: otra carpeta deja todo pendiente),
    /// pinta anterior y actual en su columna (M8), separa la nota de la
    /// tabla, da el hermano `informe` en JSON y rechaza una version sin
    /// tareas.
    #[test]
    fn informe_de_punta_a_punta() -> crate::git::prueba::R<()> {
        let raiz = crate::git::prueba::carpeta("metricas-informe")?;
        let aud = raiz.join("docs").join("auditoria");
        std::fs::create_dir_all(&aud)?;
        std::fs::write(aud.join("AUDITORIA-v1.1.0-2026-12-07.md"), "x")?;
        let fila_de = |id: &str, v: &str, total: f64| -> crate::git::prueba::R<Fila> {
            let d = fila::tests::doc_016(&[
                ("2026-11-01T10:00:00Z", "plan", v),
                ("2026-11-01T11:00:00Z", "finish", v),
            ])?;
            let mut f = fila("p", &d, &[]);
            f.id = id.to_owned();
            f.total_min = Some(total);
            Ok(f)
        };
        let filas = vec![
            fila_de("T-1", "1.0.0", 10.0)?,
            fila_de("T-2", "1.1.0", 25.0)?,
        ];
        let proyectos = vec!["p".to_owned()];
        let raices = vec![raiz.to_path_buf()];
        let informes = informes_de(&filas, &proyectos, &raices, "1.1.0", &[], &[]);
        assert_eq!(informes.len(), 1);
        assert_eq!(
            informes[0].1.auditorias.interna,
            informe::Auditoria::Presente("AUDITORIA-v1.1.0-2026-12-07.md".to_owned())
        );
        let base = || Informe::nuevo(NOMBRE, Resultado::Ok);
        let texto = salida_informe(base(), "1.1.0", &informes, &filas, false, Idioma::Es).stdout;
        for esperado in [
            // TASK-089c: el bloque de acierto, con una sola tarea sin culpable.
            "peor=sin-datos-suficientes escapados=0",
            "| dimension | rol | estrato | peor | veredicto |",
            "el usado (## Modelos",
            "anterior=1.0.0",
            "auditoria-interna=presente",
            "auditoria-externa=no-aplica",
            "| p | plan_a_finish_mediana_min | 10 | 25 | +15 |\n",
            "| p | ci_repetidas | — | — | — |\n\n",
        ] {
            assert!(texto.contains(esperado), "{esperado:?} en {texto}");
        }
        let json = salida_informe(base(), "1.1.0", &informes, &filas, true, Idioma::Es).stdout;
        let v: Value = serde_json::from_str(&json)?;
        assert_eq!(v["claves"]["peor"], json!(["sin-datos-suficientes"]));
        assert!(v["acierto"]["conjuntos"].is_array(), "{json}");
        assert_eq!(v["acierto"]["escapados"]["total"], 0);
        let plan = v["informe"][0]["cifras"]
            .as_array()
            .and_then(|a| {
                a.iter()
                    .find(|x| x["nombre"] == "plan_a_finish_mediana_min")
            })
            .map(|x| {
                (
                    x["anterior"].clone(),
                    x["actual"].clone(),
                    x["delta"].clone(),
                )
            });
        assert_eq!(plan, Some((json!(10.0), json!(25.0), json!(15.0))));
        assert_eq!(
            v["informe"][0]["auditorias"]["interna"]["estado"],
            "presente"
        );
        let ninguno = salida_informe(base(), "9.9.9", &[], &[], false, Idioma::Es);
        assert!(
            ninguno.stdout.contains("motivo=version-sin-tareas"),
            "{}",
            ninguno.stdout
        );
        Ok(())
    }

    /// TASK-090b, criterio 3: el JSON de `--informe` lleva las cifras de
    /// calibracion en `cifras` (`null` sin dato, como el agente aqui), y la
    /// tabla pinta `—` donde no hay dato.
    #[test]
    fn informe_json_lleva_la_calibracion() -> Result<(), serde_json::Error> {
        use crate::estimacion::duracion::{Duracion, FilaDuracion};
        let tarea = |id: &str, relativo: Option<f64>| {
            let mut f = fila::fila_vacia("p", id, "terminada", [None; 5]);
            f.version_cierre = Some("1.1.0".to_owned());
            f.duracion = relativo.map(|relativo| Duracion {
                filas: vec![FilaDuracion {
                    fase: "total".to_owned(),
                    estimado: 0,
                    real: 0,
                    error: 0,
                    relativo,
                    razon: 0.0,
                }],
                ..Duracion::default()
            });
            f
        };
        let filas = vec![
            tarea("A", Some(0.2)),
            tarea("B", Some(0.4)),
            tarea("C", None),
        ];
        let informes = informes_de(
            &filas,
            &["p".to_owned()],
            &[PathBuf::from("no-existe")],
            "1.1.0",
            &[],
            &[],
        );
        let base = || Informe::nuevo(NOMBRE, Resultado::Ok);
        let json = salida_informe(base(), "1.1.0", &informes, &filas, true, Idioma::Es).stdout;
        let v: Value = serde_json::from_str(&json)?;
        let actual = |nombre: &str| {
            v["informe"][0]["cifras"]
                .as_array()
                .and_then(|c| c.iter().find(|x| x["nombre"] == nombre))
                .map(|x| x["actual"].clone())
        };
        assert_eq!(actual("estimacion_n"), Some(json!(2.0)), "{v}");
        assert_eq!(
            actual("estimacion_error_medio_relativo"),
            Some(json!(0.3)),
            "{v}"
        );
        assert_eq!(
            actual("estimacion_agente_error_p90_relativo"),
            Some(Value::Null),
            "{v}"
        );
        let texto = salida_informe(base(), "1.1.0", &informes, &filas, false, Idioma::Es).stdout;
        assert!(
            texto.contains("| p | estimacion_agente_error_medio_relativo | — | — | — |\n"),
            "{texto}"
        );
        assert!(
            texto.contains("| p | estimacion_error_medio_relativo | — | 0,3 | — |\n"),
            "{texto}"
        );
        Ok(())
    }

    /// TASK-089c, criterio 1 (IMP-1 y MEN-1 de la ronda 1): `salida_informe`
    /// recibe las tareas de todas las versiones y su bloque de acierto solo
    /// ve las de la del informe. En 1.1.0 sonnet rinde peor con diferencia
    /// clara; las de 1.0.0, que lo darian al reves, no cuentan, ni sus
    /// escapados.
    #[test]
    fn acierto_del_informe_solo_con_su_version() -> Result<(), serde_json::Error> {
        let tarea = |id: String, v: &str, modelo: &str, t: u64, escapados: u32| {
            let mut f = fila::fila_vacia("p", &id, "terminada", [None, None, Some(t), None, None]);
            f.version_cierre = Some(v.to_owned());
            f.acierto.eleccion[2].modelo = Some(modelo.to_owned());
            f.acierto.eleccion[2].agentes = vec!["rev".to_owned()];
            f.acierto.hallazgos = Some(Vec::new());
            f.acierto.escapados = Some(escapados);
            f
        };
        let mut filas = Vec::new();
        for k in 0..3 {
            filas.push(tarea(format!("A{k}"), "1.1.0", "opus", 100, 0));
            filas.push(tarea(format!("B{k}"), "1.1.0", "sonnet", 400, k));
            filas.push(tarea(format!("C{k}"), "1.0.0", "opus", 9_000, 5));
        }
        // TASK-185b: una de las tres de opus con el modelo usado.
        filas[0].acierto.eleccion[2].modelo_usado = true;
        let informes = informes_de(
            &filas,
            &["p".to_owned()],
            &[PathBuf::from("no-existe")],
            "1.1.0",
            &[],
            &[],
        );
        let base = || Informe::nuevo(NOMBRE, Resultado::Ok);
        let texto = salida_informe(base(), "1.1.0", &informes, &filas, false, Idioma::Es).stdout;
        assert!(
            texto.contains("peor=modelo:sonnet:revision:- escapados=3"),
            "{texto}"
        );
        assert!(
            texto.contains(
                "- revision - opus: usado=1 anotado=2
"
            ),
            "{texto}"
        );
        let json = salida_informe(base(), "1.1.0", &informes, &filas, true, Idioma::Es).stdout;
        let v: Value = serde_json::from_str(&json)?;
        let opus = v["acierto"]["conjuntos"][0]["grupos"]
            .as_array()
            .and_then(|g| g.iter().find(|x| x["valor"] == "opus"))
            .map(|x| {
                (
                    x["n"].clone(),
                    x["tokens_medios"].clone(),
                    x["fuente_modelo"].clone(),
                )
            });
        assert_eq!(
            opus,
            Some((json!(3), json!(100.0), json!({"usado": 1, "anotado": 2})))
        );
        assert_eq!(v["acierto"]["escapados"]["total"], 3);
        // MEN-2 de la ronda 1: `fuente_modelo` solo en la dimension modelo.
        let agente = v["acierto"]["conjuntos"]
            .as_array()
            .and_then(|c| c.iter().find(|x| x["dimension"] == "agente"))
            .map(|x| x["grupos"][0].get("fuente_modelo").is_none());
        assert_eq!(agente, Some(true));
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

    const EJECUTADA: &str =
        "arbol=aaa perfil=rapida runner=r clave=k local=h origen=deadbeef ejecutada";

    /// IMP-1 (ronda 1): tres tareas de un lote comparten rama y PR; la rama
    /// se lee una vez y su unica `ejecutada` no cuenta como repetida en el repo.
    #[test]
    fn rama_compartida_se_lee_una_vez() {
        let mut llamadas = 0;
        let tareas = [
            ("T-1", Some("lote")),
            ("T-2", Some("lote")),
            ("T-3", Some("lote")),
        ];
        let (t, repo, fallo) = ci_de_proyecto("p", &tareas, |_| {
            llamadas += 1;
            Ok(Some((7, vec![EJECUTADA.to_owned()])))
        });
        assert_eq!(llamadas, 1);
        assert!(!fallo);
        assert_eq!(repo.repetidas, Some(0));
        assert!(t.iter().all(|x| x.pr == Some(7) && x.repetidas == Some(0)));
    }

    /// MEN-1 (ronda 1): sin ningun PR el repo es `—`, no 0; con una lectura
    /// fallida el repo es `—` (dato parcial) y se avisa, y la tarea leida conserva su cifra.
    #[test]
    fn repo_sin_dato_si_no_hay_pr_o_falla_una_rama() {
        let (_, repo, fallo) =
            ci_de_proyecto("p", &[("T-1", Some("a")), ("T-2", None)], |_| Ok(None));
        assert_eq!((repo.repetidas, fallo), (None, false));

        let tareas = [("T-1", Some("a")), ("T-2", Some("b"))];
        let (t, repo, fallo) = ci_de_proyecto("p", &tareas, |r| {
            if r == "a" {
                Ok(Some((
                    1,
                    vec![format!(
                        "{EJECUTADA}
{EJECUTADA}"
                    )],
                )))
            } else {
                Err(Informe::nuevo(NOMBRE, Resultado::Error))
            }
        });
        assert_eq!((repo.repetidas, fallo), (None, true));
        assert_eq!((t[0].pr, t[0].repetidas), (Some(1), Some(1)));
        assert_eq!((t[1].pr, t[1].repetidas), (None, None));
    }
}
