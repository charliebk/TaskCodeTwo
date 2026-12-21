//! `tc2 carril [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN]
//! [--base <rama> --rama <rama> [--firma <fichero>]]` (TASK-180a y 235): el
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
//! es informativa: `puertas=sin-evaluar`. Las puertas que aun no se imponen
//! (revision IA del hotfix, D6a con dos o mas personas) salen en rojo con
//! su motivo literal.

use std::path::Path;

use crate::carril::{self, Carril};
use crate::contrato::{Informe, Resultado, valor_de};
use crate::git::Git;
use crate::git::estado::aprobacion_vigente;
use crate::i18n::catalogo::seleccion as txt;
use crate::plataforma::github::firmas_de_json;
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

#[derive(Default)]
struct Args {
    rutas: Option<String>,
    nul: bool,
    tarea: Option<String>,
    base: Option<String>,
    rama: Option<String>,
    firma: Option<String>,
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
            _ => return Err(uso("argumento-desconocido")),
        }
    }
    // Las puertas se evaluan contra una base y una rama reales: `--rama` y
    // `--firma` sin `--base` no tienen contra que, y `--base` sin `--rama`
    // no elige fila (TASK-235, criterio 1).
    match (&r.base, &r.rama, &r.firma) {
        (Some(_), None, _) => Err(uso("sin-rama")),
        (None, Some(_), _) | (None, _, Some(_)) => Err(uso("sin-base")),
        _ => Ok(r),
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
    if p.faltas.is_empty() {
        return Ok(i.con("puertas", "ok"));
    }
    i.resultado = Resultado::Rechazada;
    i = i.con("motivo", "puerta").con_lista("puertas", p.faltas);
    if !p.aprobaciones.is_empty() && p.sin_leer {
        i = i.con_lista("aprobaciones", p.aprobaciones);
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
}

impl Puertas {
    fn falta(&mut self, motivo: &str) {
        if !self.faltas.iter().any(|f| f == motivo) {
            self.faltas.push(motivo.to_owned());
        }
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
/// [`carril::politica`] y, si exige plan, el `approve` vigente de cada
/// tarea avalado por la firma de plataforma (criterios 1 y 2). Lo que aun
/// no se impone (revision IA del hotfix, D6a) sale en rojo con su motivo.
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
        p.falta("falta:revision-ia-sin-imponer");
    }
    if !politica.plan && efectivo != Carril::RiesgoAlto {
        return Ok(p);
    }
    let personas =
        crate::identidad::personas_de_base(e.git, e.dir).map_err(|i| i.renombrado(NOMBRE))?;
    if efectivo == Carril::RiesgoAlto && personas.entradas().len() >= 2 {
        p.falta("falta:d6a-sin-imponer");
    }
    if politica.plan {
        puerta_del_plan(e, a.firma.as_deref(), tareas, &personas, &mut p)?;
    }
    Ok(p)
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
    for sha in p.aprobaciones.clone() {
        match firmas.iter().find(|(s, _)| s.as_deref() == Some(&sha)) {
            None => p.falta("firma-de-otro-commit"),
            Some((_, f)) if !f.cuenta_como_aprobacion(personas) => p.falta("falta:firma-no-vale"),
            Some(_) => {}
        }
    }
    Ok(())
}

/// Las firmas del fichero `--firma`, o `no-se-pudo-comprobar` si no se lee,
/// pasa del tope o no es un array de commits de la API.
fn leer_firmas(fichero: &str) -> Result<Vec<(Option<String>, Firma)>, &'static str> {
    const NO: &str = "no-se-pudo-comprobar";
    let texto = crate::lectura::texto_con_tope_lossy(Path::new(fichero), TOPE_FIRMAS)
        .ok()
        .flatten()
        .ok_or(NO)?;
    firmas_de_json(&texto).map_err(|_| NO)
}
