//! `tc2 hallazgos [--json] validar --respuesta <md> --diff <txt>
//! --revisora <id> [--informe <json>] [--salida <json>] [--resumen <md>]` y
//! `tc2 hallazgos [--json] instrucciones` (F6-4).
//!
//! `validar` lee la respuesta de una revisora (con un tope de
//! [`TOPE_RESPUESTA`] bytes), el diff que vio (tope [`TOPE_DIFF`]) y, si se
//! da, el informe de verificacion de F5-4 (tope [`TOPE_INFORME`]; si no se
//! lee, `paso_rojo` no se acepta), y escribe la linea `hallazgos ok
//! revisora=<id> aceptados=N rechazados=M motivos=<quien:motivo,...>
//! [informe=leido|sin-informe|grande|invalido]`. Con `--salida`, el JSON del
//! esquema `hallazgos.schema.json`; con `--resumen`, la seccion en Markdown
//! para el check `revision-ia`. Que haya rechazos no es un fallo de la
//! orden: sale `ok` y el rojo lo decide F6-5.
//!
//! `instrucciones` escribe en stdout el texto que va al prompt
//! ([`super::instrucciones`]); con `--json`, en la clave `instrucciones` del
//! contrato.
//!
//! `veredicto --salida <dir> [--hallazgos <json>]... [--extra <txt>]` (F6-5)
//! junta las salidas de `validar` de todas las revisoras ([`super::veredicto`];
//! una que no se lee, pasa de [`TOPE_VALIDADOS`] o no es del contrato cuenta
//! como revisora sin respuesta valida) y escribe en `<dir>` el `check.json`
//! que publica el workflow (`conclusion`, `output.title`, `output.summary` y
//! las primeras 50 anotaciones) y un `anotaciones-<k>.json` por cada lote
//! siguiente. `--extra` son lineas que van al final del resumen (la
//! seleccion y el estado de cada revisora). Linea: `hallazgos ok
//! veredicto=<rojo|verde|incompleta|tope> conclusion=<success|failure>
//! criticos=N importantes=M menores=K revisoras=R incompletas=I lotes=L`.
//! Un veredicto rojo no es un fallo de la orden: sale `ok`.
//!
//! F6-6 (rondas incrementales):
//! - `anterior --check-runs <json>... [--origen <id>]`: de los volcados de
//!   check-runs de los commits del PR (del mas nuevo al mas viejo, sin el
//!   head), el check que sirve de ronda anterior; la App del revisor sale de
//!   `--origen` o de `plataforma.revisor_id` de la configuracion de la base.
//!   Linea: `hallazgos ok anterior=<check-id>|ninguno [sha=<sha>]
//!   avisos=<...>`.
//! - `ronda ... --salida <dir>`: con las anotaciones de ese check y los
//!   ficheros cambiados desde su commit, escribe `ronda.json`
//!   (`$defs/ronda`). Linea: `hallazgos ok ronda=R modo=<m>
//!   anterior=<sha12|ninguno> abiertos=N tope=T avisos=<...>`.
//! - `abiertos --ronda <json> --detalle <json> --salida <dir>`: los abiertos
//!   CRITICO e IMPORTANTE de cada revisora (`abiertos-<i>.json` y `.md`).
//! - `desde --anterior <sha> --head <sha> --base <ref>`: desde donde se
//!   saca el diff incremental, sin lo que entro de la base por un merge
//!   ([`desde_incremental`]). Linea: `hallazgos ok desde=<oid>|base
//!   motivo=<...>`.
//! - `validar --abiertos <json>` valida tambien los cierres; `veredicto
//!   --ronda <json>` cuenta nuevos, persisten y cerrados (la linea gana
//!   `ronda=R modo=<m> nuevos=N persisten=P cerrados=C`).
//!
//! F6-7 (prompt injection):
//! - `validar --prosa <md>`: la prosa del modelo para el check, inerte
//!   ([`super::prosa`]); el workflow la concatena en vez de la respuesta.
//! - `prompt --revisora <id> --contexto <txt> [--skill <md>] [--seccion <md>]
//!   [--abiertos <md>] --diff <txt> --bytes <n> --tope <n> --salida <md>`:
//!   escribe el prompt de la revisora ([`super::prompt::componer`]); el
//!   workflow ya no lo arma. Linea: `hallazgos ok revisora=<id> bytes=<n>
//!   cortado=<si|no> abiertos=<si|no>`.
//!
//! TASK-170c (Candidatos 4D): `candidatos --base <ref>` compara el diff de
//! la rama desde su `merge-base` con `<ref>` contra el arbol de ese
//! `merge-base` ([`crate::regla4d::duplicacion`]). Sin `--json` escribe la
//! seccion `## Candidatos 4D` en Markdown (o `hallazgos ok total=0 ...` si no
//! hay); con `--json`, `total`, `mostrados` y la lista `candidatos`. Son
//! pistas: un fallo de git sale `hallazgos ok candidatos=0 aviso=<motivo>`
//! con codigo 0.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::Salida;
use crate::contrato::{Informe, Resultado, valor_de};
use crate::git::es_sha;
use crate::i18n::catalogo::hallazgos as txt;
use crate::i18n::{Idioma, Mensaje};
use crate::lectura::no_se_lee;
use crate::verificacion::informe;

/// Nombre de la orden.
pub const NOMBRE: &str = "hallazgos";

/// Bytes que se leen como mucho de la respuesta del modelo (el workflow la
/// corta antes a 64 KiB).
pub const TOPE_RESPUESTA: u64 = 256 * 1024;

/// Bytes que se leen como mucho del diff.
pub const TOPE_DIFF: u64 = 4 * 1024 * 1024;

/// Bytes que se leen como mucho del informe de verificacion (el mismo tope
/// que `tc2 revisoras`).
pub const TOPE_INFORME: u64 = crate::seleccion::orden::TOPE_INFORME;

/// Bytes que se leen como mucho de cada salida de `validar` (F6-5).
pub const TOPE_VALIDADOS: u64 = 4 * 1024 * 1024;

/// Bytes que se leen como mucho de `--extra`.
pub const TOPE_EXTRA: u64 = 64 * 1024;

struct Args {
    respuesta: Option<PathBuf>,
    diff: Option<PathBuf>,
    revisora: Option<String>,
    informe: Option<PathBuf>,
    salida: Option<PathBuf>,
    resumen: Option<PathBuf>,
    abiertos: Option<PathBuf>,
    prosa: Option<PathBuf>,
}

fn uso(motivo: &str) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(&txt::USO_HALLAZGOS)
}

/// Un id de revisora: el de `tc2 revisoras` (`plugin:skill`), sin espacios
/// ni comas, para que la linea no cambie de forma.
fn es_revisora(t: &str) -> bool {
    !t.is_empty()
        && t.len() <= 200
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '.' | '_' | '-' | '/'))
}

/// Las opciones de una suborden, por nombre, con sus valores en orden.
struct Opciones(BTreeMap<&'static str, Vec<String>>);

impl Opciones {
    /// El valor de una opcion que va como mucho una vez.
    fn una(&self, nombre: &str) -> Option<String> {
        self.0.get(nombre).and_then(|v| v.first()).cloned()
    }

    /// El valor de una opcion unica, como ruta.
    fn ruta(&self, nombre: &str) -> Option<PathBuf> {
        self.una(nombre).map(PathBuf::from)
    }

    /// Los valores de una opcion repetible, como rutas, en el orden dado.
    fn rutas(&self, nombre: &str) -> Vec<PathBuf> {
        self.0
            .get(nombre)
            .map(|v| v.iter().map(PathBuf::from).collect())
            .unwrap_or_default()
    }
}

/// Analiza `--opcion valor` de una suborden: cada opcion lleva un valor; las
/// de `unicas` van como mucho una vez y las de `repetibles`, las que se
/// quiera. Una opcion que no es de ninguna, o una unica repetida (antes de
/// leer su valor), es `argumento-desconocido`; una sin valor al final,
/// `falta-valor`. Que el valor valga lo mira cada suborden despues.
fn opciones(
    a: &[String],
    unicas: &[&'static str],
    repetibles: &[&'static str],
) -> Result<Opciones, Informe> {
    let mut o: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    let mut it = a.iter();
    while let Some(x) = it.next() {
        let Some(nombre) = unicas.iter().chain(repetibles).find(|n| **n == x.as_str()) else {
            return Err(uso("argumento-desconocido"));
        };
        let valores = o.entry(nombre).or_default();
        if unicas.contains(nombre) && !valores.is_empty() {
            return Err(uso("argumento-desconocido"));
        }
        valores.push(valor_de(&mut it, uso)?);
    }
    Ok(Opciones(o))
}

/// `Err(motivo)` de uso si el valor de `nombre` esta y no cumple `vale`.
fn comprobar(
    o: &Opciones,
    nombre: &str,
    vale: fn(&str) -> bool,
    motivo: &str,
) -> Result<(), Informe> {
    match o.una(nombre) {
        Some(v) if !vale(&v) => Err(uso(motivo)),
        _ => Ok(()),
    }
}

fn args(a: &[String]) -> Result<Args, Informe> {
    let o = opciones(
        a,
        &[
            "--respuesta",
            "--diff",
            "--revisora",
            "--informe",
            "--salida",
            "--resumen",
            "--abiertos",
            "--prosa",
        ],
        &[],
    )?;
    comprobar(&o, "--revisora", es_revisora, "revisora-invalida")?;
    let r = Args {
        respuesta: o.ruta("--respuesta"),
        diff: o.ruta("--diff"),
        revisora: o.una("--revisora"),
        informe: o.ruta("--informe"),
        salida: o.ruta("--salida"),
        resumen: o.ruta("--resumen"),
        abiertos: o.ruta("--abiertos"),
        prosa: o.ruta("--prosa"),
    };
    for (falta, motivo) in [
        (r.respuesta.is_none(), "sin-respuesta"),
        (r.diff.is_none(), "sin-diff"),
        (r.revisora.is_none(), "sin-revisora"),
    ] {
        if falta {
            return Err(uso(motivo));
        }
    }
    Ok(r)
}

/// Una entrada que no es el informe (respuesta, diff, contexto, JSON,
/// rutas): con tope y `U+FFFD`, como antes de TASK-150 (IMP-1).
fn leer_entrada(p: &Path, tope: u64) -> Result<String, Informe> {
    crate::lectura::texto_con_tope_lossy(p, tope)
        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?
        .ok_or_else(|| {
            Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
                Mensaje::nuevo(&txt::DEMASIADO_GRANDE)
                    .con("ruta", p.display().to_string())
                    .con("tope", tope.to_string()),
            )
        })
}

/// `hallazgos ...` (sin `--json`, que quita `lib.rs`).
pub fn orden(a: &[String], json: bool, idioma: Idioma) -> Salida {
    match a {
        [s] if s == "instrucciones" => {
            let texto = super::instrucciones();
            if json {
                Informe::nuevo(NOMBRE, Resultado::Ok)
                    .con("instrucciones", texto)
                    .salida_en(true, idioma)
            } else {
                Salida {
                    codigo: 0,
                    stdout: texto,
                    stderr: String::new(),
                }
            }
        }
        [s, ..] if s == "instrucciones" => uso("argumentos-de-mas").salida_en(json, idioma),
        [s, resto @ ..] if s == "candidatos" => candidatos(resto, json, idioma),
        [] => uso("sin-suborden").salida_en(json, idioma),
        [s, resto @ ..] => match SUBORDENES.iter().find(|(n, _)| n == s) {
            Some((_, f)) => match f(resto) {
                Ok(i) | Err(i) => i.salida_en(json, idioma),
            },
            None => uso("suborden-desconocida").salida_en(json, idioma),
        },
    }
}

/// Una suborden: lee sus opciones y devuelve el informe (o el de uso).
type Suborden = fn(&[String]) -> Result<Informe, Informe>;

/// Las subordenes que leen sus opciones y devuelven un [`Informe`] (todas
/// menos `instrucciones`, que escribe texto plano sin `--json`).
const SUBORDENES: [(&str, Suborden); 8] = [
    ("validar", validar),
    ("veredicto", veredicto),
    ("anterior", anterior),
    ("ronda", ronda),
    ("abiertos", abiertos),
    ("desde", desde),
    ("prompt", prompt),
    ("auditorias", auditorias),
];

fn validar(a: &[String]) -> Result<Informe, Informe> {
    let a = args(a)?;
    let (Some(pr), Some(pd), Some(revisora)) = (&a.respuesta, &a.diff, &a.revisora) else {
        return Err(uso("sin-respuesta"));
    };
    let respuesta = leer_entrada(pr, TOPE_RESPUESTA)?;
    let diff = super::Diff::leer(&leer_entrada(pd, TOPE_DIFF)?);
    let (estado, inf) = match &a.informe {
        None => (None, None),
        Some(p) => match crate::lectura::texto_con_tope(p, TOPE_INFORME) {
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => (Some("invalido"), None),
            Err(_) => (Some("sin-informe"), None),
            Ok(None) => (Some("grande"), None),
            Ok(Some(t)) => match informe::leer(&t) {
                Ok(i) => (Some("leido"), Some(i)),
                Err(_) => (Some("invalido"), None),
            },
        },
    };
    let abiertos: Vec<super::AceptadoDe> = match &a.abiertos {
        Some(p) => leer_json(p, "una lista de abiertos de tc2 hallazgos abiertos")?,
        None => Vec::new(),
    };
    let v = super::validar_con(revisora, &respuesta, &diff, inf.as_ref(), &abiertos);
    if let Some(p) = &a.salida {
        let texto = serde_json::to_string_pretty(&v)
            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
        std::fs::write(p, texto + "\n")
            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
    }
    if let Some(p) = &a.resumen {
        std::fs::write(p, super::resumen_markdown(&v))
            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
    }
    if let Some(p) = &a.prosa {
        std::fs::write(p, super::prosa(revisora, &respuesta))
            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
    }
    let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("revisora", revisora.as_str())
        .con("aceptados", v.aceptados.len().to_string())
        .con("rechazados", v.rechazados.len().to_string())
        .con_lista("motivos", v.motivos());
    if a.abiertos.is_some() {
        i = i.con("cierres", v.cierres.len().to_string());
    }
    if let Some(e) = estado {
        i = i.con("informe", e);
    }
    Ok(i)
}

/// Una salida de `validar` del contrato vigente, o `None`.
fn leer_validados(p: &Path) -> Option<super::Validados> {
    let t = crate::lectura::texto_con_tope_lossy(p, TOPE_VALIDADOS).ok()??;
    serde_json::from_str::<super::Validados>(&t)
        .ok()
        .filter(|v| v.version == super::VERSION)
}

fn escribir_json(p: &Path, v: &serde_json::Value) -> Result<(), Informe> {
    let texto = serde_json::to_string_pretty(v)
        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
    std::fs::write(p, texto + "\n").map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))
}

fn veredicto(a: &[String]) -> Result<Informe, Informe> {
    let o = opciones(a, &["--salida", "--extra", "--ronda"], &["--hallazgos"])?;
    let (extra, decision, entradas) =
        (o.ruta("--extra"), o.ruta("--ronda"), o.rutas("--hallazgos"));
    let Some(dir) = o.ruta("--salida") else {
        return Err(uso("sin-salida"));
    };
    let extra = match &extra {
        Some(p) => leer_entrada(p, TOPE_EXTRA)?,
        None => String::new(),
    };
    let revisoras: Vec<Option<super::Validados>> =
        entradas.iter().map(|p| leer_validados(p)).collect();
    let decision = decision.as_deref().map(leer_decision).transpose()?;
    let v = super::veredicto_ronda(&revisoras, decision.as_ref());
    let lotes = super::anotaciones(&v);
    let (titulo, resumen) = (v.titulo(), super::resumen_veredicto(&v, &extra));
    std::fs::create_dir_all(&dir)
        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir, e, false))?;
    let salida_de = |anotaciones: &[super::Anotacion]| {
        serde_json::json!({
            "title": titulo,
            "summary": resumen,
            "annotations": anotaciones,
        })
    };
    let primero = lotes.first().map(Vec::as_slice).unwrap_or_default();
    escribir_json(
        &dir.join(CHECK_JSON),
        &serde_json::json!({
            "conclusion": v.dictamen.conclusion(),
            "output": salida_de(primero),
        }),
    )?;
    for (k, lote) in lotes.iter().enumerate().skip(1) {
        escribir_json(
            &dir.join(format!("anotaciones-{k}.json")),
            &serde_json::json!({ "output": salida_de(lote) }),
        )?;
    }
    Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("veredicto", v.dictamen.texto())
        .con("conclusion", v.dictamen.conclusion())
        .con("criticos", v.criticos.to_string())
        .con("importantes", v.importantes.to_string())
        .con("menores", v.menores.to_string())
        .con("revisoras", v.filas.len().to_string())
        .con("incompletas", v.incompletas().to_string())
        .con("lotes", lotes.len().max(1).to_string())
        .con("ronda", v.ronda.to_string())
        .con("modo", v.modo.texto())
        .con("nuevos", v.nuevos.to_string())
        .con("persisten", v.persisten.to_string())
        .con("cerrados", v.cerrados.to_string()))
}

/// Fichero del check que escribe `veredicto --salida <dir>`.
pub const CHECK_JSON: &str = "check.json";

/// La salida de `veredicto --salida <dir>` leida de vuelta (TASK-209a: la
/// revision local que guarda `tc2 review --informe <dir>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalidaVeredicto {
    /// `success` o `failure`.
    pub conclusion: String,
    /// `output.title`.
    pub titulo: String,
    /// `output.summary`.
    pub resumen: String,
    /// Los de las anotaciones de `check.json` y de cada `anotaciones-<k>.json`.
    pub aceptados: Vec<super::AceptadoDe>,
}

/// `output` de `check.json` y de cada `anotaciones-<k>.json`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SalidaCheck {
    title: String,
    summary: String,
    annotations: Vec<super::Anotacion>,
}

/// `check.json` ([`veredicto`]).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckEscrito {
    conclusion: String,
    output: SalidaCheck,
}

/// Cada `anotaciones-<k>.json` ([`veredicto`]).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LoteEscrito {
    output: SalidaCheck,
}

/// Lee la salida de [`veredicto`] en `dir` (`check.json` y los
/// `anotaciones-<k>.json` seguidos desde 1) con la misma lectura que el
/// check publicado ([`super::aceptados_de_check`]). `Err` con la causa:
/// `sin-check` (no se lee), `grande` (pasa de [`TOPE_JSON`]),
/// `no-es-veredicto` (no es JSON del contrato: prosa, por ejemplo),
/// `aceptado-invalido` o `no-casa`.
pub fn leer_salida_veredicto(dir: &Path) -> Result<SalidaVeredicto, &'static str> {
    fn leer<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T, &'static str> {
        let texto = crate::lectura::texto_con_tope(p, TOPE_JSON)
            .map_err(|_| "sin-check")?
            .ok_or("grande")?;
        serde_json::from_str(&texto).map_err(|_| "no-es-veredicto")
    }
    let check: CheckEscrito = leer(&dir.join(CHECK_JSON))?;
    let mut anotaciones = check.output.annotations;
    for k in 1.. {
        let p = dir.join(format!("anotaciones-{k}.json"));
        if !p.exists() {
            break;
        }
        let lote: LoteEscrito = leer(&p)?;
        anotaciones.extend(lote.output.annotations);
    }
    let crudos: Vec<Option<&str>> = anotaciones
        .iter()
        .map(|a| Some(a.raw_details.as_str()))
        .collect();
    let aceptados = super::aceptados_de_check(&check.output.title, &check.conclusion, &crudos)
        .map_err(super::CheckInvalido::texto)?;
    // Un `incompleta` sin anotaciones casa con cualquier titulo: sin ronda
    // legible tampoco es de `veredicto`.
    super::ronda_de_titulo(&check.output.title).ok_or("no-casa")?;
    Ok(SalidaVeredicto {
        conclusion: check.conclusion,
        titulo: check.output.title,
        resumen: check.output.summary,
        aceptados,
    })
}

// --- Rondas (F6-6) ------------------------------------------------------------

/// Bytes que se leen como mucho de cada volcado de check-runs, pagina de
/// anotaciones, `ronda.json`, abiertos o detalle (F6-6).
pub const TOPE_JSON: u64 = 4 * 1024 * 1024;

fn no_es(p: &Path, que: &str, error: String) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
        Mensaje::nuevo(&txt::NO_ES_DEL_CONTRATO)
            .con("ruta", p.display().to_string())
            .con("que", que)
            .con("error", error),
    )
}

/// Lee `p` (con tope) como `T`; si no, el error dice que se esperaba `que`.
fn leer_json<T: serde::de::DeserializeOwned>(p: &Path, que: &str) -> Result<T, Informe> {
    let texto = leer_entrada(p, TOPE_JSON)?;
    serde_json::from_str(&texto).map_err(|e| no_es(p, que, e.to_string()))
}

/// Un volcado de `GET .../commits/<sha>/check-runs`; tambien el de
/// `--revision` de `tc2 carril` (TASK-237), que mira `total_count` para no
/// dar por leida una pagina a la que le faltan checks.
#[derive(serde::Deserialize)]
pub(crate) struct PaginaChecks {
    #[serde(default)]
    pub(crate) total_count: u64,
    pub(crate) check_runs: Vec<super::ronda::CheckRun>,
}

/// Una anotacion de `GET .../check-runs/<id>/annotations`: su `raw_details`.
#[derive(serde::Deserialize)]
struct AnotacionLeida {
    #[serde(default)]
    raw_details: Option<String>,
}

/// La App del revisor: `--origen` o `plataforma.revisor_id` de la
/// configuracion de la base; con la configuracion (para el tope) y los
/// avisos.
fn origen_y_config(
    origen: Option<u64>,
    g: &crate::git::Git,
    dir: &Path,
) -> (Option<u64>, crate::config::Config, Vec<String>) {
    let mut avisos = Vec::new();
    let config = crate::config::de_base_o_suelo_con_aviso(g, dir, &mut avisos);
    let origen = origen
        .or_else(|| config.plataforma.as_ref().and_then(|p| p.revisor_id))
        .filter(|id| *id != 0);
    if origen.is_none() {
        avisos.push("sin-origen".to_owned());
    }
    (origen, config, avisos)
}

fn carpeta_actual() -> Result<PathBuf, Informe> {
    std::env::current_dir()
        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, Path::new("."), e, false))
}

fn id_de_app(v: &str) -> Result<u64, Informe> {
    v.parse::<u64>()
        .ok()
        .filter(|n| *n != 0)
        .ok_or_else(|| uso("origen-invalido"))
}

/// Los check-runs de cada `--check-runs`, en el orden dado (del commit mas
/// nuevo al mas viejo).
fn leer_checks(ficheros: &[PathBuf]) -> Result<Vec<Vec<super::ronda::CheckRun>>, Informe> {
    ficheros
        .iter()
        .map(|p| {
            leer_json::<PaginaChecks>(p, "un volcado de check-runs de la API").map(|x| x.check_runs)
        })
        .collect()
}

/// `anterior --check-runs <json>... [--origen <id>]`: el check que sirve de
/// ronda anterior ([`super::ronda::elegir`]). Linea: `hallazgos ok
/// anterior=<id>|ninguno [sha=<sha>] [avisos=...]`.
fn anterior(a: &[String]) -> Result<Informe, Informe> {
    let o = opciones(a, &["--origen"], &["--check-runs"])?;
    let origen = o.una("--origen").as_deref().map(id_de_app).transpose()?;
    let checks = o.rutas("--check-runs");
    let dir = carpeta_actual()?;
    let (origen, _, avisos) = origen_y_config(origen, &crate::git::Git::nuevo(), &dir);
    let commits = leer_checks(&checks)?;
    let elegido = origen.and_then(|o| super::ronda::elegir(commits, o).check);
    let mut i = Informe::nuevo(NOMBRE, Resultado::Ok);
    i = match &elegido {
        Some(c) => i
            .con("anterior", c.id.to_string())
            .con("sha", c.head_sha.as_str()),
        None => i.con("anterior", "ninguno"),
    };
    Ok(i.con_lista("avisos", avisos))
}

/// Rutas separadas por NUL (la salida de `git diff --name-only -z`).
fn rutas_nul(p: &Path) -> Result<Vec<String>, Informe> {
    let texto = leer_entrada(p, crate::seleccion::orden::TOPE_RUTAS)?;
    Ok(texto
        .split('\0')
        .filter(|r| !r.trim().is_empty())
        .map(str::to_owned)
        .collect())
}

/// La tarea `id` en la rama de estado (con la vista, para leer sus informes),
/// o el aviso.
fn leer_tarea<'a>(
    g: &'a crate::git::Git,
    dir: &Path,
    id: &str,
) -> Result<
    (
        crate::estado::Vista<'a>,
        crate::tarea::Tarea,
        crate::tarea::Cuerpo,
    ),
    String,
> {
    let v = crate::estado::leer(g, dir)
        .map_err(|i| format!("tarea-no-leida:{}", i.valor("motivo").unwrap_or("estado")))?;
    let (t, cuerpo) = crate::estado::tarea_de(&v, id).map_err(|f| match f {
        crate::estado::Fallo::Rechazada { motivo, .. } => format!("tarea-no-leida:{motivo}"),
        crate::estado::Fallo::Error(_) => "tarea-no-leida:error".to_owned(),
    })?;
    Ok((v, t, cuerpo))
}

/// Un rechazo de `ronda --local` con su `motivo` y el diagnostico `m`.
fn rechazo_local(motivo: &str, m: Mensaje) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", motivo)
        .diagnostico(m)
}

/// Los ficheros que cambian en la rama de `t` desde `anterior` (TASK-232:
/// la ronda local sin `--rutas`), como los calcula la CI: sin lo que entro de
/// la base despues de la ronda anterior ([`desde_incremental`]). Si git no
/// puede, el rechazo que pide `--rutas` (nunca una lista vacia: con todo
/// MENOR y verde saldria una ronda `ligera` sin mirar nada).
fn cambiados_locales(
    g: &crate::git::Git,
    dir: &Path,
    t: &crate::tarea::Tarea,
    anterior: &str,
) -> Result<Vec<String>, Informe> {
    let Some(rama) = t.rama.as_deref() else {
        return Err(rechazo_local(
            "sin-rama",
            Mensaje::nuevo(&txt::RONDA_LOCAL_SIN_RAMA).con("id", t.id.as_str()),
        ));
    };
    let base = crate::git::en_origin(t.base_en(rama));
    let head = format!("refs/heads/{rama}");
    let (desde, _) = desde_incremental(g, dir, &base, anterior, &head);
    let cambiados = match desde {
        Some(d) => crate::git::ficheros_entre(g, dir, NOMBRE, &d, &head),
        None => crate::git::ficheros_de_rama(g, dir, NOMBRE, &base, &head),
    };
    cambiados.map(|s| s.into_iter().collect()).map_err(|_| {
        rechazo_local(
            "diff-no-leido",
            Mensaje::nuevo(&txt::RONDA_LOCAL_SIN_DIFF)
                .con("sha", crate::contrato::corto(anterior))
                .con("rama", rama),
        )
    })
}

/// `ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul>
/// [--tarea TASK-NNN] [--origen <id>] --salida <dir>`: escribe
/// `<dir>/ronda.json` ([`super::ronda::decidir`]). El tope efectivo es
/// `tope_rondas` de la base mas los elementos de `## Rondas extra` de la
/// tarea. Linea: `hallazgos ok ronda=R modo=<m> anterior=<sha12|ninguno>
/// abiertos=N tope=T avisos=<...>`.
///
/// TASK-232: `--tarea TASK-NNN --local [--rutas <nul>] --salida <dir>` (sin
/// `--check-runs`) saca la ronda anterior de los informes guardados de la
/// tarea en la rama de estado ([`super::ronda::anterior_local`]), para la
/// revision local sin CI; sin `--rutas`, los ficheros cambiados salen de
/// git ([`cambiados_locales`]).
fn ronda(a: &[String]) -> Result<Informe, Informe> {
    // `--local` es la unica opcion sin valor.
    let local = a.iter().any(|x| x == "--local");
    let sin_local: Vec<String> = a.iter().filter(|x| *x != "--local").cloned().collect();
    let o = opciones(
        &sin_local,
        &["--rutas", "--tarea", "--origen", "--salida"],
        &["--check-runs", "--anotaciones"],
    )?;
    comprobar(&o, "--tarea", crate::tarea::id_valido, "id-invalido")?;
    let origen = o.una("--origen").as_deref().map(id_de_app).transpose()?;
    let (checks, anotaciones, tarea) = (
        o.rutas("--check-runs"),
        o.rutas("--anotaciones"),
        o.una("--tarea"),
    );
    if local && (tarea.is_none() || !checks.is_empty() || !anotaciones.is_empty()) {
        return Err(uso("local-con-tarea-sin-check-runs"));
    }
    let rutas = o.ruta("--rutas");
    if rutas.is_none() && !local {
        return Err(uso("sin-rutas"));
    }
    let Some(dir_salida) = o.ruta("--salida") else {
        return Err(uso("sin-salida"));
    };
    let dir = carpeta_actual()?;
    let g = crate::git::Git::nuevo();
    let (origen, config, mut avisos) = origen_y_config(origen, &g, &dir);
    let leida = tarea.as_deref().map(|id| leer_tarea(&g, &dir, id));
    if let Some(Err(aviso)) = &leida {
        if local {
            return Err(rechazo_local(
                "tarea-no-leida",
                Mensaje::nuevo(&txt::RONDA_LOCAL_SIN_TAREA).con("aviso", aviso.as_str()),
            ));
        }
        avisos.push(aviso.clone());
    }
    let leida = leida.and_then(Result::ok);
    let tope = super::ronda::tope_efectivo(&config, leida.as_ref().map(|(_, _, c)| c));
    let (previa, ligera_pendiente, cambiados) = if let (true, Some((vista, t, _))) = (local, &leida)
    {
        let informes = crate::revision::guardar::informes_de_la_tarea(
            vista,
            &t.id,
            crate::revision::Modo::Local,
        )
        .map_err(|f| f.informe(NOMBRE))?;
        let informes: Vec<super::InformeTarea> = informes.into_iter().map(|(_, i)| i).collect();
        let (previa, ligera_pendiente) = super::ronda::anterior_local(&informes, &|a, b| {
            crate::git::es_ancestro(&g, &dir, NOMBRE, a, b).ok()
        });
        let cambiados = match (&rutas, &previa) {
            (Some(r), _) => rutas_nul(r)?,
            (None, None) => Vec::new(),
            (None, Some(p)) => cambiados_locales(&g, &dir, t, &p.sha)?,
        };
        (previa, ligera_pendiente, cambiados)
    } else {
        let cambiados = match &rutas {
            Some(r) => rutas_nul(r)?,
            None => Vec::new(),
        };
        let commits = leer_checks(&checks)?;
        let eleccion = origen
            .map(|o| super::ronda::elegir(commits, o))
            .unwrap_or_default();
        let previa = match &eleccion.check {
            None => None,
            Some(c) => {
                let mut aceptados = Vec::new();
                for p in &anotaciones {
                    let pagina: Vec<AnotacionLeida> =
                        leer_json(p, "una pagina de anotaciones de la API")?;
                    for n in pagina {
                        let a = n
                            .raw_details
                            .as_deref()
                            .and_then(|r| serde_json::from_str::<super::AceptadoDe>(r).ok())
                            .ok_or_else(|| {
                                no_es(
                                    p,
                                    "una pagina de anotaciones de tc2 hallazgos veredicto",
                                    "una anotacion sin raw_details de tc2".to_owned(),
                                )
                            })?;
                        aceptados.push(a);
                    }
                }
                let previa = super::ronda::anterior(c, aceptados).ok_or_else(|| {
                    Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
                        Mensaje::nuevo(&txt::ANTERIOR_INCOHERENTE)
                            .con("check", c.id.to_string())
                            .con("sha", crate::contrato::corto(&c.head_sha)),
                    )
                })?;
                Some(previa)
            }
        };
        (previa, eleccion.ligera_pendiente, cambiados)
    };
    let d = super::ronda::decidir(previa.as_ref(), &cambiados, tope, ligera_pendiente);
    std::fs::create_dir_all(&dir_salida)
        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir_salida, e, false))?;
    let v = serde_json::to_value(&d)
        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir_salida, e, false))?;
    escribir_json(&dir_salida.join("ronda.json"), &v)?;
    Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("ronda", d.ronda.to_string())
        .con("modo", d.modo.texto())
        .con(
            "anterior",
            d.sha_anterior
                .as_deref()
                .map_or("ninguno".to_owned(), |s| s.chars().take(12).collect()),
        )
        .con("abiertos", d.abiertos.len().to_string())
        .con("tope", d.tope.to_string())
        .con_lista("avisos", avisos))
}
/// Una ref de la base (`origin/develop`): sin opciones ni rangos.
fn es_ref(t: &str) -> bool {
    !t.is_empty()
        && t.len() <= 200
        && !t.starts_with('-')
        && !t.contains("..")
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-'))
}

/// Desde donde se saca el diff incremental de `anterior` a `head` (F6-6):
/// sin lo que entro de la base en la rama (un merge de `base` o «Update
/// branch») despues de la ronda anterior, que no es del PR.
///
/// - `anterior` no es ancestro de `head` (rebase): `None`, el diff vuelve a
///   `base...head`;
/// - el `merge-base` de `base` y `head` ya estaba en `anterior` (no entro
///   nada de la base desde entonces): `anterior`;
/// - si no, el arbol de `anterior` con lo que trajo la base
///   (`git merge-tree --write-tree anterior <merge-base>`): el diff de ese
///   arbol a `head` es solo lo del PR. Si esa mezcla tiene conflictos, o git
///   falla, `None` (falla en cerrado: se revisa todo el PR).
///
/// Da tambien el motivo para la linea.
pub fn desde_incremental(
    g: &crate::git::Git,
    dir: &Path,
    base: &str,
    anterior: &str,
    head: &str,
) -> (Option<String>, &'static str) {
    use crate::git::Subcomando;
    match crate::git::es_ancestro(g, dir, NOMBRE, anterior, head) {
        Ok(true) => {}
        Ok(false) => return (None, "no-ancestro"),
        Err(_) => return (None, "git"),
    }
    let Ok(mb) = crate::git::exigir(g, dir, NOMBRE, Subcomando::MergeBase, &[base, head]) else {
        return (None, "sin-merge-base");
    };
    let mb = mb.trim().to_owned();
    if !es_sha(&mb) {
        return (None, "sin-merge-base");
    }
    match crate::git::es_ancestro(g, dir, NOMBRE, &mb, anterior) {
        Ok(true) => return (Some(anterior.to_owned()), "directo"),
        Ok(false) => {}
        Err(_) => return (None, "git"),
    }
    match crate::git::arbol_de_fusion(g, dir, NOMBRE, &["--no-messages", anterior, &mb]) {
        Ok(Some(arbol)) => (Some(arbol), "merge"),
        Ok(None) => (None, "conflicto"),
        Err(_) => (None, "git"),
    }
}

/// `desde --anterior <sha> --head <sha> --base <ref>`
/// ([`desde_incremental`]). Linea: `hallazgos ok desde=<oid>|base
/// motivo=<directo|merge|no-ancestro|sin-merge-base|conflicto|git>`.
fn desde(a: &[String]) -> Result<Informe, Informe> {
    let o = opciones(a, &["--anterior", "--head", "--base"], &[])?;
    let (Some(anterior), Some(head), Some(base)) =
        (o.una("--anterior"), o.una("--head"), o.una("--base"))
    else {
        return Err(uso("faltan-argumentos"));
    };
    if !es_sha(&anterior) || !es_sha(&head) {
        return Err(uso("sha-invalido"));
    }
    if !es_ref(&base) {
        return Err(uso("base-invalida"));
    }
    let dir = carpeta_actual()?;
    let (desde, motivo) =
        desde_incremental(&crate::git::Git::nuevo(), &dir, &base, &anterior, &head);
    Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("desde", desde.unwrap_or_else(|| "base".to_owned()))
        .con("motivo", motivo))
}

// --- Evolucion entre auditorias 4D (TASK-177) ----------------------------------

/// `auditorias --anterior <md> --nueva <md>`: por D, los hallazgos nuevos,
/// cerrados y abiertos ([`crate::regla4d::auditoria::comparar`]). Linea:
/// `hallazgos ok anterior=<n> nueva=<n> nuevos= cerrados= abiertos=` y, por
/// cada D, `<d>-nuevos= <d>-cerrados= <d>-abiertos=`. Un fichero sin tabla
/// de hallazgos: `rechazada motivo=sin-tabla fichero=anterior|nueva`.
fn auditorias(a: &[String]) -> Result<Informe, Informe> {
    use crate::regla4d::auditoria::{DS, comparar, leer};
    let o = opciones(a, &["--anterior", "--nueva"], &[])?;
    let (Some(pa), Some(pn)) = (o.ruta("--anterior"), o.ruta("--nueva")) else {
        return Err(uso("sin-auditorias"));
    };
    let mut tablas = Vec::new();
    for (nombre, p) in [("anterior", &pa), ("nueva", &pn)] {
        let h = leer(&leer_entrada(p, TOPE_VALIDADOS)?);
        if h.is_empty() {
            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                .con("motivo", "sin-tabla")
                .con("fichero", nombre)
                .diagnostico(&txt::AUDITORIA_SIN_TABLA));
        }
        tablas.push(h);
    }
    let c = comparar(&tablas[0], &tablas[1]);
    let total = |v: &[usize; 4]| v.iter().sum::<usize>().to_string();
    let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("anterior", tablas[0].len().to_string())
        .con("nueva", tablas[1].len().to_string())
        .con("nuevos", total(&c.nuevos))
        .con("cerrados", total(&c.cerrados))
        .con("abiertos", total(&c.abiertos));
    for (k, d) in DS.iter().enumerate() {
        i = i
            .con(&format!("{d}-nuevos"), c.nuevos[k].to_string())
            .con(&format!("{d}-cerrados"), c.cerrados[k].to_string())
            .con(&format!("{d}-abiertos"), c.abiertos[k].to_string());
    }
    Ok(i)
}

// --- Candidatos 4D (TASK-170c) -------------------------------------------------

/// `candidatos --base <ref> [--head <ref>]`: los candidatos de duplicacion
/// de la rama (del worktree, o del commit `--head` sin checkout: el head del
/// PR en el revisor IA de CI, TASK-178) frente a `base` ([`candidatos_en`]).
/// Solo un error de argumentos da `uso`.
fn candidatos(a: &[String], json: bool, idioma: Idioma) -> Salida {
    let refs = opciones(a, &["--base", "--head"], &[]).and_then(|o| {
        let base = match o.una("--base") {
            None => return Err(uso("sin-base")),
            Some(b) if !es_ref(&b) => return Err(uso("base-invalida")),
            Some(b) => b,
        };
        match o.una("--head") {
            Some(h) if !es_ref(&h) => Err(uso("head-invalida")),
            h => Ok((base, h)),
        }
    });
    let r = refs.and_then(|(b, h)| Ok((b, h, carpeta_actual()?)));
    match r {
        Ok((base, head, dir)) => candidatos_en(
            &crate::git::Git::nuevo(),
            &dir,
            &base,
            head.as_deref(),
            json,
            idioma,
        ),
        Err(i) => i.salida_en(json, idioma),
    }
}

/// Los candidatos de `dir` frente a `base`: sin `--json`, la seccion
/// Markdown (o la linea si no hay ninguno); con `--json`, `total`,
/// `mostrados` y la lista `candidatos`. Un fallo de git no hace fallar la
/// orden: `hallazgos ok candidatos=0 aviso=<motivo>`, codigo 0.
fn candidatos_en(
    g: &crate::git::Git,
    dir: &Path,
    base: &str,
    head: Option<&str>,
    json: bool,
    idioma: Idioma,
) -> Salida {
    use crate::regla4d::duplicacion::{TOPE, markdown};
    let lista = match leer_candidatos(g, dir, base, head) {
        Ok(l) => l,
        Err(aviso) => {
            return Informe::nuevo(NOMBRE, Resultado::Ok)
                .con("candidatos", "0")
                .con("aviso", aviso)
                .salida_en(json, idioma);
        }
    };
    if !json && !lista.is_empty() {
        return Salida {
            codigo: 0,
            stdout: markdown(&lista, TOPE),
            stderr: String::new(),
        };
    }
    let mostrados: Vec<String> = lista.iter().take(TOPE).map(|c| c.texto()).collect();
    Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("total", lista.len().to_string())
        .con("mostrados", mostrados.len().to_string())
        .con_lista("candidatos", mostrados)
        .salida_en(json, idioma)
}

/// El diff desde el `merge-base` con `base` frente al arbol de ese
/// `merge-base` (sin `tareas/`), leido con un `ls-tree` y un `cat-file
/// --batch`; el `Err` es el motivo del aviso.
fn leer_candidatos(
    g: &crate::git::Git,
    dir: &Path,
    base: &str,
    head: Option<&str>,
) -> Result<Vec<crate::regla4d::duplicacion::Candidato>, &'static str> {
    use crate::git::estado::{leer_blobs, listar_arbol_hasta};
    use crate::regla4d::duplicacion::{TOPE_BLOB, candidatos, fuera};
    let (desde, texto) =
        crate::git::texto_de_rama(g, dir, NOMBRE, base, head).map_err(|_| "sin-diff")?;
    // El tope se mira en el arbol, antes de leer: un binario grande de la
    // base no llega a memoria (IMP-1 de la ronda 1).
    let mut rutas =
        listar_arbol_hasta(g, dir, NOMBRE, &desde, TOPE_BLOB as u64).map_err(|_| "sin-arbol")?;
    rutas.retain(|r| !fuera(r));
    let refs: Vec<&str> = rutas.iter().map(String::as_str).collect();
    let blobs = leer_blobs(g, dir, NOMBRE, &desde, &refs).map_err(|_| "sin-blobs")?;
    let corpus: Vec<(String, String)> = rutas
        .into_iter()
        .zip(blobs)
        .filter_map(|(r, b)| b.map(|b| (r, b)))
        .collect();
    let lista = candidatos(super::Diff::leer(&texto).ficheros(), &corpus);
    // Un fichero movido no es copia de su ruta vieja: se descarta solo ese
    // par (MEN-1 de la ronda 1); la ruta vieja sigue en el corpus para las
    // copias reales de lo movido (IMP-3 de la ronda 2). El destino lo elige
    // `sin_movidos` entre las rutas borradas, no el `-M` de git (TASK-179).
    let borrados = crate::git::borrados(g, dir, NOMBRE, &desde, head).map_err(|_| "sin-diff")?;
    Ok(crate::regla4d::duplicacion::sin_movidos(lista, &borrados))
}

/// Una `ronda.json` del contrato vigente.
fn leer_decision(p: &Path) -> Result<super::ronda::Decision, Informe> {
    let d: super::ronda::Decision = leer_json(p, "una ronda.json de tc2 hallazgos ronda")?;
    if d.version != super::VERSION {
        return Err(no_es(
            p,
            "una ronda.json de tc2 hallazgos ronda",
            format!("version {} y no {}", d.version, super::VERSION),
        ));
    }
    Ok(d)
}

/// El detalle de `tc2 revisoras --detalle`.
#[derive(serde::Deserialize)]
struct Detalle {
    revisoras: Vec<super::ronda::RevisoraDetalle>,
}

/// `abiertos --ronda <json> --detalle <json> --salida <dir>`: por revisora
/// del detalle (en su orden), `abiertos-<i>.json` y `abiertos-<i>.md`
/// ([`super::ronda::repartir`]). Linea: `hallazgos ok revisoras=N
/// abiertos=M sin-revisora=K`.
fn abiertos(a: &[String]) -> Result<Informe, Informe> {
    let o = opciones(a, &["--ronda", "--detalle", "--salida"], &[])?;
    let (Some(r), Some(detalle), Some(dir)) =
        (o.ruta("--ronda"), o.ruta("--detalle"), o.ruta("--salida"))
    else {
        return Err(uso("faltan-argumentos"));
    };
    let d = leer_decision(&r)?;
    let det: Detalle = leer_json(&detalle, "un detalle de tc2 revisoras")?;
    let reparto = super::ronda::repartir(&d.abiertos, &det.revisoras);
    std::fs::create_dir_all(&dir)
        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir, e, false))?;
    let mut dados = 0;
    for (i, lista) in reparto.iter().enumerate() {
        dados += lista.len();
        let v = serde_json::to_value(lista)
            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir, e, false))?;
        escribir_json(&dir.join(format!("abiertos-{i}.json")), &v)?;
        let md = dir.join(format!("abiertos-{i}.md"));
        std::fs::write(&md, super::ronda::abiertos_markdown(lista))
            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &md, e, false))?;
    }
    let graves = d.abiertos.iter().filter(|a| a.grave()).count();
    Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("revisoras", reparto.len().to_string())
        .con("abiertos", dados.to_string())
        .con("sin-revisora", (graves - dados.min(graves)).to_string()))
}

// --- Prompt (F6-7) ------------------------------------------------------------

/// Bytes que se leen como mucho del `SKILL.md` (al prompt van
/// [`super::prompt::TOPE_SKILL`]).
pub const TOPE_SKILL: u64 = 4 * 1024 * 1024;

/// `prompt ...`: el prompt de una revisora ([`super::prompt::componer`]).
fn prompt(a: &[String]) -> Result<Informe, Informe> {
    let o = opciones(
        a,
        &[
            "--contexto",
            "--skill",
            "--seccion",
            "--abiertos",
            "--candidatos",
            "--diff",
            "--salida",
            "--revisora",
            "--bytes",
            "--tope",
        ],
        &[],
    )?;
    comprobar(&o, "--revisora", es_revisora, "revisora-invalida")?;
    let numero = |n: &str| {
        o.una(n)
            .map(|v| v.parse::<u64>().map_err(|_| uso("numero-invalido")))
            .transpose()
    };
    let (bytes, tope) = (numero("--bytes")?, numero("--tope")?);
    let (skill, seccion, abiertos) = (o.ruta("--skill"), o.ruta("--seccion"), o.ruta("--abiertos"));
    let candidatos = o.ruta("--candidatos");
    let (Some(revisora), Some(contexto), Some(diff), Some(bytes), Some(tope), Some(salida)) = (
        o.una("--revisora"),
        o.ruta("--contexto"),
        o.ruta("--diff"),
        bytes,
        tope,
        o.ruta("--salida"),
    ) else {
        return Err(uso("faltan-argumentos"));
    };
    let opcional =
        |p: &Option<PathBuf>, t: u64| p.as_deref().map(|p| leer_entrada(p, t)).transpose();
    let contexto = leer_entrada(&contexto, TOPE_EXTRA)?;
    let skill = opcional(&skill, TOPE_SKILL)?;
    let seccion = opcional(&seccion, TOPE_JSON)?;
    let abiertos = opcional(&abiertos, TOPE_JSON)?;
    let candidatos = opcional(&candidatos, TOPE_JSON)?;
    let diff = leer_entrada(&diff, TOPE_DIFF)?;
    let partes = super::prompt::Partes {
        revisora: &revisora,
        contexto: &contexto,
        skill: skill.as_deref(),
        seccion: seccion.as_deref(),
        abiertos: abiertos.as_deref(),
        candidatos: candidatos.as_deref(),
        diff: &diff,
        bytes,
        tope,
    };
    let texto = super::prompt::componer(&partes);
    std::fs::write(&salida, &texto)
        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &salida, e, false))?;
    let si = |b: bool| if b { "si" } else { "no" };
    Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("revisora", revisora.as_str())
        .con("bytes", texto.len().to_string())
        .con("cortado", si(partes.cortado()))
        .con("abiertos", si(partes.abiertos.is_some()))
        .con("candidatos", si(partes.candidatos().is_some())))
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used)]
mod tests {
    use super::super::Dictamen;
    use crate::git::Git;
    use crate::git::prueba::{Carpeta, R, aislar, carpeta, entorno, sh};
    use crate::i18n::Idioma;

    /// 4D-97: cada suborden de la tabla despacha a la suya. Con unos
    /// argumentos que cada una rechaza con un motivo propio, sale ese motivo
    /// y nunca `suborden-desconocida`.
    #[test]
    fn cada_suborden_despacha_a_la_suya() {
        let casos: [(&str, &[&str], &str); 8] = [
            ("validar", &[], "sin-respuesta"),
            ("veredicto", &[], "sin-salida"),
            ("anterior", &["--origen", "x"], "origen-invalido"),
            ("ronda", &[], "sin-rutas"),
            ("abiertos", &[], "faltan-argumentos"),
            (
                "desde",
                &["--anterior", "x", "--head", "y", "--base", "z"],
                "sha-invalido",
            ),
            ("prompt", &["--bytes", "x"], "numero-invalido"),
            ("auditorias", &[], "sin-auditorias"),
        ];
        assert_eq!(casos.len(), super::SUBORDENES.len());
        for (s, resto, motivo) in casos {
            let a: Vec<String> = std::iter::once(s)
                .chain(resto.iter().copied())
                .map(String::from)
                .collect();
            let salida = super::orden(&a, true, Idioma::Es);
            let v: serde_json::Value = serde_json::from_str(&salida.stdout)
                .unwrap_or_else(|e| panic!("{s}: {e}: {}", salida.stdout));
            assert_eq!(v["claves"]["motivo"], motivo, "{s}: {}", salida.stdout);
        }
    }

    /// TASK-209c criterio 3 (de la revision de TASK-209a): un `incompleta`
    /// sin anotaciones casa con cualquier titulo de su dictamen
    /// (`aceptados_de_check` lo da por bueno), pero con una ronda que no se
    /// lee (`ronda=0`) no es salida de `veredicto`: `no-casa` por
    /// `ronda_de_titulo`. Con una ronda valida, se lee.
    #[test]
    fn salida_sin_ronda_en_el_titulo_no_casa() -> R<()> {
        let dir = carpeta("hallazgos-salida-sin-ronda")?;
        let escribir = |titulo: &str| {
            let check = serde_json::json!({
                "conclusion": "failure",
                "output": {"title": titulo, "summary": "s", "annotations": []}
            });
            std::fs::write(dir.join(super::CHECK_JSON), check.to_string())
        };
        let sin_ronda = "revision-ia: incompleta (ronda=0 criticos=0 importantes=0 menores=0)";
        assert_eq!(
            super::super::aceptados_de_check(sin_ronda, "failure", &[]),
            Ok(Vec::new())
        );
        escribir(sin_ronda)?;
        assert_eq!(
            super::leer_salida_veredicto(&dir).map(|s| s.titulo),
            Err("no-casa")
        );
        let con_ronda = "revision-ia: incompleta (ronda=2 criticos=0 importantes=0 menores=0)";
        escribir(con_ronda)?;
        assert_eq!(
            super::leer_salida_veredicto(&dir).map(|s| s.titulo),
            Ok(con_ronda.to_owned())
        );
        Ok(())
    }

    /// Repo con `src/a.rs` y `scripts/b.sh` en `develop` y una rama `feat`
    /// que los copia en `src/c.rs` y `scripts/d.sh`; da la raiz y el repo.
    fn repo_con_copias(nombre: &str) -> R<(Carpeta, std::path::PathBuf)> {
        use crate::regla4d::duplicacion::ejemplo::{A_RS, B_SH, C_RS, D_SH};
        let raiz = carpeta(nombre)?;
        aislar(&raiz)?;
        let r = raiz.join("repo");
        std::fs::create_dir_all(r.join("src"))?;
        std::fs::create_dir_all(r.join("scripts"))?;
        sh(&raiz, &r, &["init", "-q"])?;
        std::fs::write(r.join("src/a.rs"), A_RS)?;
        std::fs::write(r.join("scripts/b.sh"), B_SH)?;
        sh(&raiz, &r, &["add", "-A"])?;
        sh(&raiz, &r, &["commit", "-q", "-m", "base"])?;
        sh(&raiz, &r, &["checkout", "-q", "-b", "feat"])?;
        std::fs::write(r.join("src/c.rs"), C_RS)?;
        std::fs::write(r.join("scripts/d.sh"), D_SH)?;
        sh(&raiz, &r, &["add", "-A"])?;
        sh(&raiz, &r, &["commit", "-q", "-m", "copias"])?;
        Ok((raiz, r))
    }

    /// C1: `candidatos --base develop` en un repo real sale con codigo 0, la
    /// seccion Candidatos 4D y las dos copias con la linea del original.
    #[test]
    fn candidatos_de_la_rama_salen_en_markdown() -> R<()> {
        let (raiz, r) = repo_con_copias("hallazgos-candidatos")?;
        let g = Git::nuevo().con_entorno(entorno(&raiz));
        let s = super::candidatos_en(&g, &r, "develop", None, false, Idioma::Es);
        assert_eq!(s.codigo, 0, "{}", s.stderr);
        assert!(s.stdout.starts_with("## Candidatos 4D\n"), "{}", s.stdout);
        let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
        assert_eq!(
            vinetas,
            [
                "- `scripts/d.sh:2` ~ `scripts/b.sh:2`",
                "- `src/c.rs:3` ~ `src/a.rs:3`"
            ],
            "{}",
            s.stdout
        );
        Ok(())
    }

    /// IMP-2 y MEN-1 de la ronda 1, IMP-3 de la ronda 2: con
    /// `diff.mnemonicPrefix` (el diff contra el worktree usaria `w/`) las
    /// rutas salen sin prefijo; un fichero movido sin commitear no sale como
    /// copia de su ruta vieja, pero la copia real de lo movido si.
    #[test]
    fn candidatos_con_prefijos_mnemonicos_y_fichero_movido() -> R<()> {
        let (raiz, r) = repo_con_copias("hallazgos-candidatos-movido")?;
        sh(&raiz, &r, &["config", "diff.mnemonicPrefix", "true"])?;
        std::fs::create_dir_all(r.join("src/nuevo"))?;
        sh(&raiz, &r, &["mv", "scripts/b.sh", "src/nuevo/b.sh"])?;
        let g = Git::nuevo().con_entorno(entorno(&raiz));
        let s = super::candidatos_en(&g, &r, "develop", None, false, Idioma::Es);
        assert_eq!(s.codigo, 0, "{}", s.stderr);
        let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
        assert_eq!(
            vinetas,
            [
                "- `scripts/d.sh:2` ~ `scripts/b.sh:2`",
                "- `src/c.rs:3` ~ `src/a.rs:3`"
            ],
            "{}",
            s.stdout
        );
        Ok(())
    }

    /// TASK-178: con `--head`, los candidatos son los de ese commit y no los
    /// del worktree (el revisor IA de CI no hace checkout del PR). El
    /// fichero movido en ese commit tampoco sale como copia de su ruta vieja.
    #[test]
    fn candidatos_del_head_sin_checkout() -> R<()> {
        let (raiz, r) = repo_con_copias("hallazgos-candidatos-head")?;
        std::fs::create_dir_all(r.join("src/nuevo"))?;
        sh(&raiz, &r, &["mv", "scripts/b.sh", "src/nuevo/b.sh"])?;
        sh(&raiz, &r, &["commit", "-q", "-m", "mueve"])?;
        let head = sh(&raiz, &r, &["rev-parse", "HEAD"])?;
        // El worktree, en una rama sin historia comun con `develop`: el
        // merge-base sale de `--head`, no de `HEAD`.
        sh(&raiz, &r, &["checkout", "-q", "--orphan", "suelta"])?;
        sh(&raiz, &r, &["rm", "-rq", "--cached", "."])?;
        sh(
            &raiz,
            &r,
            &["commit", "-q", "--allow-empty", "-m", "suelta"],
        )?;
        let g = Git::nuevo().con_entorno(entorno(&raiz));
        let s = super::candidatos_en(&g, &r, "develop", None, false, Idioma::Es);
        assert!(!s.stdout.contains("## Candidatos 4D"), "{}", s.stdout);
        let s = super::candidatos_en(&g, &r, "develop", Some(head.trim()), false, Idioma::Es);
        assert_eq!(s.codigo, 0, "{}", s.stderr);
        let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
        assert_eq!(
            vinetas,
            [
                "- `scripts/d.sh:2` ~ `scripts/b.sh:2`",
                "- `src/c.rs:3` ~ `src/a.rs:3`"
            ],
            "{}",
            s.stdout
        );
        Ok(())
    }

    /// TASK-179 en un repo real: `scripts/b.sh` se mueve a `src/nuevo/b.sh`
    /// y se reescribe mas de la mitad (git no lo da por renombrado), y hay
    /// una copia exacta `a/copia.sh` que ordena antes. Salen la copia y las
    /// de siempre, no el movido.
    #[test]
    fn movido_reescrito_con_copia_exacta_que_ordena_antes() -> R<()> {
        use crate::regla4d::duplicacion::ejemplo::B_SH;
        let (raiz, r) = repo_con_copias("hallazgos-candidatos-179")?;
        std::fs::create_dir_all(r.join("src/nuevo"))?;
        std::fs::create_dir_all(r.join("a"))?;
        sh(&raiz, &r, &["mv", "scripts/b.sh", "src/nuevo/b.sh"])?;
        let extra: String = (1..=30)
            .map(|n| format!("echo paso {n} de la copia\n"))
            .collect();
        std::fs::write(r.join("src/nuevo/b.sh"), format!("{B_SH}{extra}"))?;
        std::fs::write(r.join("a/copia.sh"), B_SH)?;
        // Un fichero modificado no es un borrado: su copia sigue saliendo.
        let a_rs = std::fs::read_to_string(r.join("src/a.rs"))?;
        std::fs::write(r.join("src/a.rs"), format!("{a_rs}// cambio\n"))?;
        sh(&raiz, &r, &["add", "-A"])?;
        sh(&raiz, &r, &["commit", "-q", "-m", "mueve y copia"])?;
        let g = Git::nuevo().con_entorno(entorno(&raiz));
        let s = super::candidatos_en(&g, &r, "develop", Some("HEAD"), false, Idioma::Es);
        assert_eq!(s.codigo, 0, "{}", s.stderr);
        let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
        assert_eq!(
            vinetas,
            [
                "- `a/copia.sh:1` ~ `scripts/b.sh:1`",
                "- `scripts/d.sh:2` ~ `scripts/b.sh:2`",
                "- `src/c.rs:3` ~ `src/a.rs:3`"
            ],
            "{}",
            s.stdout
        );
        Ok(())
    }

    /// TASK-178: `prompt --candidatos` pone la seccion y `candidatos=si`;
    /// sin la opcion, o con un fichero vacio (sin candidatos o con fallo de
    /// git en el workflow), el prompt sale igual con `candidatos=no`.
    #[test]
    fn prompt_con_y_sin_candidatos() -> R<()> {
        let d = carpeta("hallazgos-prompt-candidatos")?;
        let f = |n: &str, t: &str| -> R<String> {
            let p = d.join(n);
            std::fs::write(&p, t)?;
            Ok(p.to_str().ok_or("ruta no UTF-8")?.to_owned())
        };
        let (ctx, diff, vacio) = (
            f("ctx.txt", "\n## Candidatos 4D de la rama\n")?,
            f("diff.txt", "d")?,
            f("vacio.md", "")?,
        );
        let cand = f("cand.md", "## Candidatos 4D\n\n- `a.rs:1` ~ `b.rs:1`\n")?;
        let salida = d.join("p.md").to_str().ok_or("ruta no UTF-8")?.to_owned();
        for (extra, si) in [(Some(&cand), "si"), (Some(&vacio), "no"), (None, "no")] {
            let mut a: Vec<String> = [
                "--revisora",
                "r",
                "--contexto",
                &ctx,
                "--diff",
                &diff,
                "--bytes",
                "1",
                "--tope",
                "9",
                "--salida",
                &salida,
            ]
            .map(String::from)
            .to_vec();
            if let Some(c) = extra {
                a.extend(["--candidatos".to_owned(), c.clone()]);
            }
            let i = super::prompt(&a).map_err(|i| format!("{i:?}"))?;
            assert_eq!(i.valor("candidatos"), Some(si), "{extra:?}");
            let p = std::fs::read_to_string(&salida)?;
            assert_eq!(p.contains("`a.rs:1` ~ `b.rs:1`"), si == "si", "{p}");
        }
        Ok(())
    }

    /// C4: con una `--base` que no existe, git falla y la orden sale `ok`
    /// con codigo 0, `candidatos=0` y el aviso.
    #[test]
    fn candidatos_con_base_inexistente_no_falla() -> R<()> {
        let (raiz, r) = repo_con_copias("hallazgos-candidatos-sin-base")?;
        let g = Git::nuevo().con_entorno(entorno(&raiz));
        let s = super::candidatos_en(&g, &r, "no-existe", None, false, Idioma::Es);
        assert_eq!(
            (s.codigo, s.stdout.as_str()),
            (0, "hallazgos ok candidatos=0 aviso=sin-diff\n"),
            "{}",
            s.stderr
        );
        Ok(())
    }

    /// 4D-95: la linea de `veredicto` de la cabecera nombra todos los
    /// dictamenes que puede escribir (sin lista de variantes, se enumeran).
    #[test]
    fn cabecera_nombra_todos_los_dictamenes() {
        let fuente = include_str!("orden.rs");
        let inicio = fuente.find("veredicto=<").expect("linea de veredicto") + "veredicto=<".len();
        let fin = inicio + fuente[inicio..].find('>').expect("cierre de veredicto");
        let nombrados: Vec<&str> = fuente[inicio..fin].split('|').collect();
        for d in [
            Dictamen::Rojo,
            Dictamen::Verde,
            Dictamen::Incompleta,
            Dictamen::Tope,
        ] {
            assert!(
                nombrados.contains(&d.texto()),
                "falta {} en veredicto=<{}>",
                d.texto(),
                nombrados.join("|")
            );
        }
    }
}
