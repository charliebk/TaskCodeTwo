//! `tc2 carril [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN]
//! [--base <rama> --rama <rama> [--firma <fichero>] [--revision <fichero>]
//! [--reviews <fichero> --head <sha>]]` (TASK-180a, 235 y 237): el
//! carril efectivo de un cambio y, con `--base`, las puertas de su carril;
//! lo que publica el check `carril` en CI (ADR F1-5 y F1-10, decision 1).
//!
//! Las rutas se leen como en `tc2 revisoras` ([`super::orden::rutas_de`]);
//! en CI, del `git diff --name-only -z --no-renames base...head` sobre el
//! checkout de la base. La politica (`rutas_carril`) es siempre la de
//! `origin/develop` ([`crate::config::BASE`]), tambien en un PR contra `main`: sin base o sin configuracion, el suelo; una
//! configuracion que no vale **falla cerrado** con su informe (F1-10,
//! decision 2), y el check sale en rojo.
//!
//! El carril efectivo es el mayor entre el minimo por las rutas
//! ([`crate::carril::minimo`]) y, con `--tarea`, el de la tarea en la rama de
//! estado ([`super::orden::de_tarea`]: el declarado por el tipo y el
//! congelado; de una tarea troceada, el mayor de sus partes, que comparten
//! su rama). Sin rutas ni tarea, funcionalidad. Una tarea que no se lee no
//! para la orden: sale el aviso `tarea-no-leida:<motivo>`.
//!
//! Linea: `carril ok carril=<c> minimo=<c|ninguno> declarado=<c|ninguno>
//! [ruta=<la que da el minimo>] avisos=<...> puertas=<ok|sin-evaluar>`.
//!
//! Puertas (TASK-235, solo con `--base`): la fila de [`carril::politica`] con
//! la base y la rama reales; si exige plan, cada tarea (o parte) tiene que
//! tener su `approve` vigente en la rama de estado (el commit con el
//! `Plan-Blob` del `plan-final.md` actual, [`aprobacion_vigente`]) y la
//! firma de plataforma de ese commit (`--firma`, un array JSON de
//! `GET commits/{sha}` cruzado por `sha`) tiene que valer como aprobacion de
//! una persona de la lista de la base. Si falta algo: `carril rechazada
//! motivo=puerta puertas=<faltas>`, con las claves del carril. Sin `--base`
//! es informativa: `puertas=sin-evaluar`.
//!
//! TASK-237: un hotfix a `main` exige el check `revision-ia` de la App del
//! revisor en verde (`--revision`, la pagina de check-runs `revision-ia` del
//! head), y riesgo alto con dos o mas personas, D6a (`--reviews`, las
//! reviews del PR, y `--head`, su head). Lo que falta por leer sale en la
//! clave `pide` (`revision`, `reviews`) con su `falta:*-sin-leer`: el
//! workflow lo lee y repite. Con un `revision-ia` que cuenta, las claves
//! `revision` (su id) y `revisor` (la App) para que `publicar` lo relea.

use std::path::Path;

use crate::carril::{self, Carril};
use crate::contrato::{Informe, Resultado, valor_de};
use crate::git::Git;
use crate::git::estado::aprobacion_vigente;
use crate::i18n::catalogo::seleccion as txt;
use crate::plataforma::github::{aprobadores_de_json, firmas_de_json};
use crate::plataforma::{Firma, Personas};
use crate::tarea::{Cuerpo, Tarea};

/// Nombre de la orden.
pub const NOMBRE: &str = "carril";

/// Tope de bytes del fichero de `--firma` (un array de commits de la API).
const TOPE_FIRMAS: u64 = 4 * 1024 * 1024;

/// Lo que no se sabe (sin minimo o sin tarea) en la linea.
const NINGUNO: &str = "ninguno";

/// Puertos de la orden.
pub struct Entorno<'a> {
    /// Carpeta del repo (el checkout de la base en CI).
    pub dir: &'a Path,
    /// Puerto Git.
    pub git: &'a Git,
    /// Lee la entrada estandar (para `--rutas -`) con tope.
    pub stdin: &'a dyn Fn() -> std::io::Result<Option<String>>,
}

/// Tope de bytes de los ficheros de `--revision` y `--reviews` (una pagina
/// de 100 de la API).
const TOPE_PAGINA: u64 = 8 * 1024 * 1024;

/// Elementos de una pagina de la API (`per_page=100`): con tantos o mas, el
/// volcado puede no traerlos todos y no se da por leido.
const POR_PAGINA: usize = 100;

/// Lo que se da cuando un fichero de la plataforma no se lee o no tiene la
/// forma esperada.
const NO_SE_PUDO: &str = "no-se-pudo-comprobar";

#[derive(Default)]
struct Args {
    rutas: Option<String>,
    nul: bool,
    tarea: Option<String>,
    base: Option<String>,
    rama: Option<String>,
    firma: Option<String>,
    revision: Option<String>,
    reviews: Option<String>,
    head: Option<String>,
}

fn uso(motivo: &str) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(&txt::USO_CARRIL)
}

fn args(a: &[String]) -> Result<Args, Informe> {
    let mut r = Args::default();
    let mut it = a.iter();
    while let Some(x) = it.next() {
        match x.as_str() {
            "--rutas" if r.rutas.is_none() => r.rutas = Some(valor_de(&mut it, uso)?),
            "--nul" if !r.nul => r.nul = true,
            "--tarea" if r.tarea.is_none() => {
                let v = valor_de(&mut it, uso)?;
                if !crate::tarea::id_valido(&v) {
                    return Err(uso("id-invalido"));
                }
                r.tarea = Some(v);
            }
            "--base" if r.base.is_none() => r.base = Some(valor_de(&mut it, uso)?),
            "--rama" if r.rama.is_none() => r.rama = Some(valor_de(&mut it, uso)?),
            "--firma" if r.firma.is_none() => r.firma = Some(valor_de(&mut it, uso)?),
            "--revision" if r.revision.is_none() => r.revision = Some(valor_de(&mut it, uso)?),
            "--reviews" if r.reviews.is_none() => r.reviews = Some(valor_de(&mut it, uso)?),
            "--head" if r.head.is_none() => {
                let v = valor_de(&mut it, uso)?;
                if !crate::git::es_sha(&v) {
                    return Err(uso("head-invalido"));
                }
                r.head = Some(v);
            }
            _ => return Err(uso("argumento-desconocido")),
        }
    }
    // Las puertas se evaluan contra una base y una rama reales: `--rama` y
    // los datos de la plataforma sin `--base` no tienen contra que, y
    // `--base` sin `--rama` no elige fila (TASK-235, criterio 1). Las
    // reviews se cruzan con el head del PR y `--head` solo sirve para eso
    // (TASK-237).
    let datos = r.firma.is_some() || r.revision.is_some() || r.reviews.is_some();
    match (&r.base, &r.rama) {
        (Some(_), None) => Err(uso("sin-rama")),
        (None, Some(_)) => Err(uso("sin-base")),
        (None, _) if datos => Err(uso("sin-base")),
        _ => match (&r.reviews, &r.head) {
            (Some(_), None) => Err(uso("reviews-sin-head")),
            (None, Some(_)) => Err(uso("head-sin-reviews")),
            _ => Ok(r),
        },
    }
}

/// `carril ...` (sin `--json`, que quita `lib.rs`).
pub fn orden(a: &[String], e: &Entorno<'_>) -> Informe {
    match paso(a, e) {
        Ok(i) | Err(i) => i,
    }
}

fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
    let a = args(a)?;
    let Some(r) = a.rutas.as_deref() else {
        return Err(uso("sin-rutas"));
    };
    let rutas = super::orden::rutas_de(NOMBRE, r, a.nul, e.stdin)?;
    let config = crate::config::de_base_o_suelo(e.git, e.dir, NOMBRE)?;
    let minimo = match carril::minimo(&rutas, &config) {
        Ok(m) => Some(m),
        Err("sin-ficheros") => None,
        Err(motivo) => {
            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                .con("motivo", motivo)
                .diagnostico(&txt::CARRIL_RUTA_INVALIDA));
        }
    };
    let mut avisos = Vec::new();
    let mut no_leida = false;
    let leidas = match a.tarea.as_deref().map(|id| tareas_de(e, id)) {
        Some(Ok(v)) => v,
        Some(Err(m)) => {
            avisos.push(format!("tarea-no-leida:{m}"));
            no_leida = true;
            Vec::new()
        }
        None => Vec::new(),
    };
    let declarado = leidas.iter().map(declarado_de).max();
    let efectivo = match (declarado, minimo.as_ref().map(|m| m.0)) {
        (Some(d), Some(m)) => carril::efectivo(d, m),
        (Some(c), None) | (None, Some(c)) => c,
        (None, None) => Carril::Funcionalidad,
    };
    let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("carril", efectivo.nombre())
        .con("minimo", minimo.as_ref().map_or(NINGUNO, |m| m.0.nombre()))
        .con("declarado", declarado.map_or(NINGUNO, Carril::nombre));
    if let Some((_, ruta)) = &minimo {
        i = i.con("ruta", ruta.as_str());
    }
    i = i.con_lista("avisos", avisos);
    let Some(base) = a.base.as_deref() else {
        return Ok(i.con("puertas", "sin-evaluar"));
    };
    let rama = a.rama.as_deref().unwrap_or_default();
    // Con puertas, una tarea pedida que no se lee no baja a un carril menor:
    // falla cerrado (el aviso de la 180a no basta, TASK-235 ronda 1, H2).
    let p = if no_leida {
        let mut p = Puertas::default();
        p.falta("tarea-no-leida");
        p
    } else {
        puertas(e, &a, (base, rama), efectivo, &leidas, &config)?
    };
    // El check `revision-ia` que conto (TASK-237): `publicar` lo relee antes
    // de dar verde por si aparecio uno mas nuevo de esa App.
    if let Some((id, revisor)) = p.revision {
        i = i
            .con("revision", id.to_string())
            .con("revisor", revisor.to_string());
    }
    if p.faltas.is_empty() {
        return Ok(i.con("puertas", "ok"));
    }
    i.resultado = Resultado::Rechazada;
    i = i.con("motivo", "puerta").con_lista("puertas", p.faltas);
    if !p.aprobaciones.is_empty() && p.sin_leer {
        i = i.con_lista("aprobaciones", p.aprobaciones);
    }
    if !p.pide.is_empty() {
        i = i.con_lista("pide", p.pide);
    }
    Err(i.diagnostico(&txt::CARRIL_PUERTA))
}

/// Una tarea leida de la rama de estado: su id, la tarea y su cuerpo.
type Leida = (String, Tarea, Cuerpo);

/// Las tareas de `id` en la rama de estado. Una tarea troceada ya no esta y
/// sus partes (`TASK-NNNa`, `TASK-NNNb`...) comparten su rama, que es de la
/// que sale el id en CI: entonces, todas las partes (se miran las 26 letras,
/// sin cortar en un hueco). Una parte que existe y no se lee es un error, no
/// una parte menos (ronda 1, H7). Sin tarea ni partes, el motivo de no leer
/// `id`.
fn tareas_de(e: &Entorno<'_>, id: &str) -> Result<Vec<Leida>, String> {
    let de = |id: String| super::orden::tarea_de_estado(e.git, e.dir, &id).map(|(t, c)| (id, t, c));
    let motivo = match de(id.to_owned()) {
        Ok(t) => return Ok(vec![t]),
        Err(m) => m,
    };
    if id.ends_with(|c: char| c.is_ascii_lowercase()) {
        return Err(motivo);
    }
    let mut partes: Vec<Leida> = Vec::new();
    for l in 'a'..='z' {
        match de(format!("{id}{l}")) {
            Ok(t) => partes.push(t),
            Err(m) if m == "no-existe" => {}
            Err(m) => return Err(m),
        }
    }
    if partes.is_empty() {
        Err(motivo)
    } else {
        Ok(partes)
    }
}

/// El carril declarado de una tarea leida (el del tipo y el congelado).
fn declarado_de((_, t, c): &Leida) -> Carril {
    super::orden::de_tarea(t, c).0
}

/// Lo que dicen las puertas de un cambio contra su base (TASK-235).
#[derive(Default)]
struct Puertas {
    /// Lo que falta, con su motivo literal; vacio si todo se cumple.
    faltas: Vec<String>,
    /// Commits `approve` vigentes de las tareas (los que la firma tiene que
    /// avalar).
    aprobaciones: Vec<String>,
    /// Si la firma de plataforma no se dio (`falta:firma-sin-leer`).
    sin_leer: bool,
    /// Los datos de la plataforma que faltan por leer (`revision`,
    /// `reviews`): lo que el workflow lee antes de la segunda pasada
    /// (TASK-237).
    pide: Vec<String>,
    /// El check `revision-ia` que conto: `(id, app)`.
    revision: Option<(u64, u64)>,
    /// Los `committer.id` de las firmas que avalan los `approve` (D6a), si
    /// la firma se leyo y avala a todos.
    firmantes: Option<Vec<u64>>,
}

impl Puertas {
    fn falta(&mut self, motivo: &str) {
        if !self.faltas.iter().any(|f| f == motivo) {
            self.faltas.push(motivo.to_owned());
        }
    }

    /// Falta `motivo` porque no se dio el dato `que` de la plataforma.
    fn sin_leer(&mut self, motivo: &str, que: &str) {
        self.falta(motivo);
        self.pide.push(que.to_owned());
    }
}

/// El `tipo` que elige la fila de la politica: `release` o `hotfix` si una
/// tarea lo es; si no, el de la primera. Sin tarea, `release` solo en
/// `develop` hacia `main` (la unica release que existe); si no, vacio.
fn tipo_de<'t>(tareas: &'t [Leida], (base, rama): (&str, &str)) -> &'t str {
    let de_fila = tareas
        .iter()
        .map(|(_, t, _)| t.tipo.as_str())
        .find(|t| ["release", "hotfix"].contains(t));
    de_fila
        .or_else(|| tareas.first().map(|(_, t, _)| t.tipo.as_str()))
        .unwrap_or(if base == "main" && rama == "develop" {
            "release"
        } else {
            ""
        })
}

/// Las puertas del carril contra `(base, rama)`: la fila de
/// [`carril::politica`]; en un hotfix a `main`, el check `revision-ia` de la
/// App del revisor en verde ([`puerta_de_revision`]); si exige plan, el
/// `approve` vigente de cada tarea avalado por la firma de plataforma
/// (criterios 1 y 2 de TASK-235); y en riesgo alto con dos o mas personas,
/// D6a ([`puerta_d6a`], TASK-237).
fn puertas(
    e: &Entorno<'_>,
    a: &Args,
    (base, rama): (&str, &str),
    efectivo: Carril,
    tareas: &[Leida],
    config: &crate::config::Config,
) -> Result<Puertas, Informe> {
    let mut p = Puertas::default();
    let tipo = tipo_de(tareas, (base, rama));
    let politica = match carril::politica(efectivo, tipo, (base, rama), config) {
        Ok(x) => x,
        Err(motivo) => {
            p.falta(motivo);
            return Ok(p);
        }
    };
    if base == "main" && tipo == "hotfix" {
        puerta_de_revision(a.revision.as_deref(), config, &mut p);
    }
    if !politica.plan && efectivo != Carril::RiesgoAlto {
        return Ok(p);
    }
    let personas =
        crate::identidad::personas_de_base(e.git, e.dir).map_err(|i| i.renombrado(NOMBRE))?;
    let d6a = efectivo == Carril::RiesgoAlto && personas.entradas().len() >= 2;
    if d6a && a.reviews.is_none() {
        p.sin_leer("falta:d6a-sin-leer", "reviews");
    }
    if politica.plan {
        puerta_del_plan(e, a.firma.as_deref(), tareas, &personas, &mut p)?;
    } else {
        p.firmantes = Some(Vec::new());
    }
    if let (true, Some(fichero), Some(head)) = (d6a, a.reviews.as_deref(), a.head.as_deref()) {
        puerta_d6a(leer_texto(fichero).as_deref(), head, &personas, &mut p);
    }
    Ok(p)
}

/// La revision IA de un hotfix a `main` (TASK-237): el check `revision-ia`
/// mas nuevo de la App `plataforma.revisor_id` de la base (0 o ausente: no
/// hay, y la puerta no se apaga) sobre el head, terminado y en `success`.
/// `fichero` es una pagina de `GET commits/<head>/check-runs?check_name=
/// revision-ia&filter=all&per_page=100`. Un `neutral` o un `skipped` no
/// valen: no es la regla de `estado-puertas`.
fn puerta_de_revision(fichero: Option<&str>, config: &crate::config::Config, p: &mut Puertas) {
    let Some(revisor) = config
        .plataforma
        .as_ref()
        .and_then(|x| x.revisor_id)
        .filter(|id| *id != 0)
    else {
        p.falta("falta:revision-ia-sin-origen");
        return;
    };
    let Some(fichero) = fichero else {
        p.sin_leer("falta:revision-ia-sin-leer", "revision");
        return;
    };
    let pagina = match leer_pagina::<crate::hallazgos::orden::PaginaChecks>(fichero) {
        Some(x) if usize::try_from(x.total_count).is_ok_and(|n| n <= x.check_runs.len()) => x,
        _ => {
            p.falta(NO_SE_PUDO);
            return;
        }
    };
    match crate::hallazgos::ronda::revision_de_origen(pagina.check_runs, revisor) {
        None => p.falta("falta:revision-ia"),
        Some(c) if c.conclusion.as_deref() != Some("success") => p.falta("falta:revision-ia-roja"),
        Some(c) => p.revision = Some((c.id, revisor)),
    }
}

/// D6a (TASK-237): en riesgo alto con dos o mas personas, al menos una
/// persona de la lista de la base aprueba el PR sobre su head (su ultima
/// review que decide es `APPROVED` y su `commit_id` es `head`) y no es
/// ninguna de las que firmaron los `approve` del plan. `fichero` es una
/// pagina de `GET pulls/<n>/reviews?per_page=100` (`texto`, `None` si no se
/// leyo). Sin los firmantes (la firma no se leyo o no avala) no se decide:
/// esa puerta ya esta en rojo.
fn puerta_d6a(texto: Option<&str>, head: &str, personas: &Personas, p: &mut Puertas) {
    let Some(firmantes) = p.firmantes.clone() else {
        return;
    };
    let aprobadores = match texto.map(aprobadores_de_json) {
        Some(Ok((leidas, a))) if leidas < POR_PAGINA => a,
        _ => {
            p.falta(NO_SE_PUDO);
            return;
        }
    };
    let otro = aprobadores.iter().any(|a| {
        a.usuario.es_persona(personas)
            && a.commit.as_deref() == Some(head)
            && !firmantes.contains(&a.usuario.id)
    });
    if !otro {
        p.falta("falta:d6a");
    }
}

/// La puerta del plan: cada tarea (o parte) con su `approve` vigente en la
/// rama de estado y cada uno de esos commits con su firma de plataforma
/// verificada y de una persona de la lista de la base.
fn puerta_del_plan(
    e: &Entorno<'_>,
    firma: Option<&str>,
    tareas: &[Leida],
    personas: &Personas,
    p: &mut Puertas,
) -> Result<(), Informe> {
    if tareas.is_empty() {
        p.falta("sin-tarea");
        return Ok(());
    }
    let (principal, referencia) =
        crate::estado::referencia_de_lectura(e.git, e.dir).map_err(|i| i.renombrado(NOMBRE))?;
    for (id, t, _) in tareas {
        match aprobacion_vigente(e.git, &principal, &referencia, id, t.sprint)
            .map_err(|i| i.renombrado(NOMBRE))?
        {
            None => p.falta("falta:sin-aprobacion"),
            Some(sha) if !p.aprobaciones.contains(&sha) => p.aprobaciones.push(sha),
            Some(_) => {}
        }
    }
    if p.aprobaciones.is_empty() {
        return Ok(());
    }
    let Some(fichero) = firma else {
        p.falta("falta:firma-sin-leer");
        p.sin_leer = true;
        return Ok(());
    };
    let firmas = match leer_firmas(fichero) {
        Ok(f) => f,
        Err(motivo) => {
            p.falta(motivo);
            return Ok(());
        }
    };
    // `sha` obligatorio en cada objeto: un JSON de otro commit no avala.
    if firmas.iter().any(|(s, _)| s.is_none()) {
        p.falta("firma-de-otro-commit");
        return Ok(());
    }
    // Los firmantes solo valen si la firma avala a todas las tareas (D6a).
    let mut firmantes = Some(Vec::new());
    for sha in p.aprobaciones.clone() {
        match firmas.iter().find(|(s, _)| s.as_deref() == Some(&sha)) {
            None => {
                p.falta("firma-de-otro-commit");
                firmantes = None;
            }
            Some((_, f)) if !f.cuenta_como_aprobacion(personas) => {
                p.falta("falta:firma-no-vale");
                firmantes = None;
            }
            Some((_, f)) => {
                if let Some(v) = firmantes.as_mut() {
                    v.extend(f.committer.as_ref().map(|c| c.id));
                }
            }
        }
    }
    if p.faltas.iter().all(|f| f != "falta:sin-aprobacion") {
        p.firmantes = firmantes;
    }
    Ok(())
}

/// Las firmas del fichero `--firma`, o `no-se-pudo-comprobar` si no se lee,
/// pasa del tope o no es un array de commits de la API.
fn leer_firmas(fichero: &str) -> Result<Vec<(Option<String>, Firma)>, &'static str> {
    let texto = crate::lectura::texto_con_tope_lossy(Path::new(fichero), TOPE_FIRMAS)
        .ok()
        .flatten()
        .ok_or(NO_SE_PUDO)?;
    firmas_de_json(&texto).map_err(|_| NO_SE_PUDO)
}

/// El texto de un fichero de la plataforma (`--revision`, `--reviews`), o
/// `None` si no se lee o pasa del tope.
fn leer_texto(fichero: &str) -> Option<String> {
    crate::lectura::texto_con_tope_lossy(Path::new(fichero), TOPE_PAGINA)
        .ok()
        .flatten()
}

/// El fichero `fichero` leido como `T`, o `None`.
fn leer_pagina<T: serde::de::DeserializeOwned>(fichero: &str) -> Option<T> {
    serde_json::from_str(&leer_texto(fichero)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D6a de TASK-237 con una tarea troceada: si ana y beto firmaron los
    /// `approve` de sus partes, la aprobacion de beto sobre el head no vale
    /// (tiene que ser distinta de todos los firmantes); la de carla, si.
    #[test]
    fn d6a_exige_un_aprobador_distinto_de_todos_los_firmantes() {
        let head = "a".repeat(40);
        let personas = Personas::nuevas([1001, 1002, 1003]);
        let reviews = |id: u64| {
            format!(
                r#"[{{"state":"APPROVED","commit_id":"{head}","user":{{"login":"x","id":{id},"type":"User"}}}}]"#
            )
        };
        for (aprobador, vale) in [(1002, false), (1001, false), (1003, true)] {
            let mut p = Puertas {
                firmantes: Some(vec![1001, 1002]),
                ..Puertas::default()
            };
            puerta_d6a(Some(&reviews(aprobador)), &head, &personas, &mut p);
            assert_eq!(p.faltas.is_empty(), vale, "{aprobador}: {:?}", p.faltas);
        }
        // Sin firmantes conocidos no se decide (la puerta del plan ya falta).
        let mut p = Puertas::default();
        puerta_d6a(Some(&reviews(1003)), &head, &personas, &mut p);
        assert!(p.faltas.is_empty(), "{:?}", p.faltas);
    }
}
