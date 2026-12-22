//! `tc2 review [--json] TASK-NNN` (F6-2): empuja la rama de la tarea y abre
//! su PR contra su base (`develop`, su lote con `base:`, F4-7, o `main` para
//! `hotfix/*`, F7-3) con la
//! identidad del agente (ADR F1-6, decision 1;
//! adenda F6-2), pasa la tarea a `en-revision` y dice como esta el check
//! `revision-ia`.
//!
//! Une piezas que ya existen, sin capacidades de plataforma nuevas salvo
//! `entorno-push`:
//!
//! 1. `push` de la rama desde el worktree de la tarea con el token del
//!    agente: [`crate::git::push`] con el puerto
//!    [`Git::derivado`] del entorno que da
//!    [`Plataforma::entorno_push`] (cabecera limitada a la URL de `origin`;
//!    el puerto de la transaccion no se toca).
//! 2. [`Plataforma::abrir_pr`] de la rama contra `develop`, idempotente.
//! 3. `en-curso` -> `en-revision` por el punto unico de escritura
//!    ([`Revisar`]), **despues** de tener el PR: el estado nunca dice «en
//!    revision» sin PR. Si falla, la linea lleva el `pr=` y repetir converge.
//! 4. [`Plataforma::estado_puertas`] con el agente para leer `revision-ia`
//!    (D1: se lee y se informa; lo publica el revisor en F6-3).
//! 5. F6-5: si `revision-ia` ya termino (`ok` o `fallo`),
//!    [`Plataforma::leer_revision`] con el agente y el informe en la carpeta
//!    de la tarea por el punto unico de escritura ([`GuardarRevision`]:
//!    `TASK-NNN/revision/revision-ia-<sha12>.json` y `.md`). F6-6: tambien
//!    antes del push, con el PR de la rama ya abierto y la tarea en
//!    revision, el del head anterior (el de la ronda anterior), que despues
//!    del push ya no se lee por el PR.
//!
//! «PR enlazado a la tarea» sin tocar el esquema (F1-9): titulo
//! `TASK-NNN: <titulo>` y cuerpo de [`cuerpo_pr`] con las rutas de la tarea
//! y de su plan en la rama de estado; `board` ya enlaza PR y tarea por la
//! rama.
//!
//! TASK-209a (modo sin puertas, `modo_revision: local` en la configuracion
//! de la base, [`modo`]): no hay check que leer (`revision-ia=local`) y
//! `review --informe <dir>` guarda la salida de `tc2 hallazgos veredicto
//! --salida <dir>` por el mismo [`GuardarRevision`] (misma ruta, `origen:
//! local`), leida y validada antes de empujar nada. TASK-209b: sin
//! `--informe`, la linea dice el informe ya guardado del head de la rama
//! ([`guardar::informe_del_commit`]); sin el, no lleva `hallazgos=` (el head
//! esta sin revisar).
//!
//! Linea: `review ok id=TASK-NNN rama=<r> pr=<n> estado=en-revision
//! revision-ia=<ok|pendiente|fallo|sin-revisor|sin-leer|local>
//! [hallazgos=<rojo|verde|incompleta|tope|sin-leer> [informe=<ruta> ronda=R
//! nuevos=N cerrados=C sha=<head revisado>]] revisoras=<ids>
//! modelo=<m> reglas=<ids> avisos=<...> [url=<https://...>]` (la seleccion
//! de F6-3, anotada en `roles.revision`). TASK-198: `url=`, siempre la
//! ultima clave, es la direccion web del PR ([`Plataforma::url_pr`]: solo
//! github.com y gitlab.com, y nunca sale de `origin`); sin ella, no se
//! escribe. Repetirla sin nada nuevo sale `sin-cambios`.

pub mod guardar;
pub mod operacion;

use std::path::Path;
use std::time::Duration;

use crate::config;
use crate::contrato::{Informe, Resultado, Valor};
use crate::estado::{self, Fallo, Operacion, como_orden};
use crate::git::{self, Git};
use crate::hallazgos::InformeTarea;
use crate::hallazgos::ronda::{Modo as ModoRonda, anterior_local, modo_de_resumen};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::revision as txt;
use crate::plataforma::{ModeloPuertas, Paso, Plataforma, RevisionPublicada, Rol};
use crate::seleccion;
use crate::tarea::{EN_REVISION, Tarea};
use crate::toma;

pub use guardar::GuardarRevision;
pub use operacion::{AnotacionRevision, Revisar, desde_anotacion};

/// Nombre de la orden y de la operacion de la rama de estado.
pub const NOMBRE: &str = "review";

/// Nombre del check del revisor IA.
pub const REVISION_IA: &str = "revision-ia";

/// Construye el adaptador de la plataforma de `origin` con las credenciales
/// del proceso (en produccion, la deteccion de `start` y los tokens
/// `TC2_TOKEN_*` o la App del agente).
pub type Conectar<'a> = dyn Fn() -> Paso<Box<dyn Plataforma>> + 'a;

/// Lo que necesita `review` del entorno, para probarlo sin terminal ni
/// tokens: lo de `start` mas la plataforma y las esperas del push.
pub struct Entorno<'a> {
    /// Carpeta, puerto Git, quien la lanza, catalogo e instante.
    pub base: &'a toma::Entorno<'a>,
    /// El adaptador; `review` le pide siempre con el rol de agente.
    pub conectar: &'a Conectar<'a>,
    /// Reintentos del push (en produccion, [`git::ESPERAS_PUSH`]).
    pub esperas: &'a [Duration],
    /// Carpeta de Claude Code para el inventario de la seleccion (F6-3);
    /// `None`, solo lo del proyecto en la base y lo integrado.
    pub claude: Option<&'a Path>,
}

/// Opcion de la revision local (TASK-209a): la carpeta que deja `tc2
/// hallazgos veredicto --salida <dir>`.
pub const OPCION_INFORME: &str = "--informe";

/// `revision-ia=` de la linea en modo sin puertas: no hay check que leer.
pub const LOCAL: &str = "local";

/// Como se revisa una tarea (TASK-209a): la fuente unica del modo, que
/// consulta `review` (y las partes b y c de TASK-209, `auto` y `finish`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    /// El check `revision-ia` de la CI, con su origen
    /// (`plataforma.revisor_id`); sin el, `sin-revisor`.
    Ci {
        /// El `app_id` (GitHub) o `user.id` (GitLab) del revisor, nunca 0.
        origen: Option<u64>,
    },
    /// Sin puertas (`modo_revision: local`, F1-10 paradas locales): la
    /// revision local la guarda `review --informe` y la persona mergea.
    Local,
}

/// El modo de revision de la configuracion de la base `leida` (la de
/// [`config::de_base`]). Sin base o sin configuracion, `Ci` sin origen (el
/// suelo: nunca sin puertas por accidente); una que no vale o no se lee,
/// `Err` con su informe a nombre de `review` (falla cerrado). `local` con
/// `plataforma.revisor_id` no llega aqui: lo rechaza la propia lectura.
pub fn modo(leida: &Result<config::Config, Informe>) -> Result<Modo, Informe> {
    match leida {
        Ok(c) => Ok(modo_de(c)),
        Err(i) if config::falta(i) => Ok(Modo::Ci { origen: None }),
        Err(i) => Err(i.clone().renombrado(NOMBRE)),
    }
}

/// El modo de revision de una configuracion ya leida (la parte de [`modo`]
/// que no depende de la lectura): la usa tambien `tc2 lote` (TASK-209b),
/// que lee la base con su propia politica.
pub fn modo_de(c: &config::Config) -> Modo {
    if c.modo_revision == config::ModoRevision::Local {
        return Modo::Local;
    }
    Modo::Ci {
        origen: c
            .plataforma
            .as_ref()
            .and_then(|p| p.revisor_id)
            .filter(|id| *id != 0),
    }
}

/// `review TASK-NNN [--informe <dir>]` (sin `--json`, que quita `lib.rs`).
/// `<dir>` es relativo a la carpeta de la orden.
pub fn orden(args: &[String], e: &Entorno<'_>) -> Informe {
    let uso = |motivo: &str| {
        Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", motivo)
            .diagnostico(&txt::USO_REVIEW)
    };
    let (id, informe) = match crate::tarea::id_primero(args) {
        Err(motivo) => return uso(motivo),
        Ok((id, [])) => (id, None),
        Ok((_, [o])) if o == OPCION_INFORME => return uso("sin-informe"),
        Ok((id, [o, dir])) if o == OPCION_INFORME => (id, Some(e.base.dir.join(dir))),
        Ok(_) => return uso("argumentos-de-mas"),
    };
    revision_en(e, id, informe.as_deref())
}

/// `review` de la tarea `id` en el repo de `e`.
pub fn review_en(e: &Entorno<'_>, id: &str) -> Informe {
    revision_en(e, id, None)
}

/// `review` de la tarea `id`, con la revision local de la carpeta `informe`
/// si se da (TASK-209a).
pub fn revision_en(e: &Entorno<'_>, id: &str, informe: Option<&Path>) -> Informe {
    let i = match paso(e, id, informe) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, NOMBRE, "id", id)
}

/// Titulo del PR: `TASK-NNN: <titulo>`.
pub fn titulo_pr(t: &Tarea) -> String {
    format!("{}: {}", t.id, t.titulo)
}

/// Cuerpo del PR: el ID y las rutas de la tarea y de su plan en la rama de
/// estado (el enlace PR -> tarea; el de tarea -> PR lo da `board` por la
/// rama).
pub fn cuerpo_pr(t: &Tarea) -> String {
    let (id, rama) = (&t.id, estado::RAMA);
    format!(
        "Tarea {id}: {}\n\n\
         - Tarea: `{rama}:{id}/tarea.md`\n\
         - Plan: `{rama}:{id}/planificacion/plan-final.md`\n\n\
         Abierto por `tc2 review {id}` con la identidad del agente (F6-2).\n",
        t.titulo
    )
}

/// Lo que dejo [`publicar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Publicado {
    /// Numero del PR (en GitLab, el `iid` del MR).
    pub pr: u64,
    /// Si el push publico algo (`push ok`; `sin-cambios`, no).
    pub empujado: bool,
    /// Si el PR se acaba de abrir (`abrir-pr ok`; ya abierto, no).
    pub abierto: bool,
}

/// Empuja la rama actual del worktree `wt` a `url_remoto` (la de `origin`)
/// con el entorno del agente que da `p` y abre su PR de `rama` contra
/// `base` (la de la tarea, [`crate::tarea::base_de`]: `develop` o su lote)
/// con `titulo` y `cuerpo`. El puerto `g` no cambia: el push corre con un
/// [`Git::derivado`]. Lo usan `review` y su E2E.
pub fn publicar(
    p: &dyn Plataforma,
    g: &Git,
    wt: &Path,
    url_remoto: &str,
    (rama, base, titulo, cuerpo): (&str, &str, &str, &str),
    esperas: &[Duration],
) -> Result<Publicado, Informe> {
    let agente = g.derivado(p.entorno_push(url_remoto)?);
    let push = git::push(&agente, wt, esperas);
    if !push.resultado.es_exito() {
        return Err(push);
    }
    let pr = p.abrir_pr(rama, base, titulo, cuerpo);
    let numero = pr.valor("pr").and_then(|n| n.parse::<u64>().ok());
    match (pr.resultado, numero) {
        (Resultado::Ok | Resultado::SinCambios, Some(n)) => Ok(Publicado {
            pr: n,
            empujado: push.resultado == Resultado::Ok,
            abierto: pr.resultado == Resultado::Ok,
        }),
        _ => Err(pr),
    }
}

/// Como esta `revision-ia` en el PR `pr`, leido con el agente: `sin-revisor`
/// si la configuracion no da su origen (`plataforma.revisor_id`, TASK-118),
/// y si no `ok`, `pendiente` o `fallo` segun `estado-puertas` con solo ese
/// check en el modelo; `sin-leer` si la lectura falla (no cambia el
/// resultado de `review`).
pub fn revision_ia(p: &dyn Plataforma, pr: u64, revisor_id: Option<u64>) -> &'static str {
    let Some(id) = revisor_id.filter(|id| *id != 0) else {
        return "sin-revisor";
    };
    estado_de_check(p, pr, REVISION_IA, id)
}

/// Como esta el check `nombre` publicado por `origen` en el PR `pr`, leido
/// con el agente: `ok`, `pendiente` (en curso o sin publicar) o `fallo`
/// segun `estado-puertas` con solo ese check en el modelo; `sin-leer` si la
/// lectura falla. Lo usan [`revision_ia`] y la puerta de `verificacion` del
/// lote (TASK-207).
pub fn estado_de_check(p: &dyn Plataforma, pr: u64, nombre: &str, origen: u64) -> &'static str {
    let modelo = ModeloPuertas {
        checks: vec![(nombre.to_owned(), origen)],
        exigir_impuestas: Vec::new(),
    };
    let i = p.estado_puertas(Rol::Agente, pr, &modelo);
    let en = |clave: &str| {
        i.claves.iter().any(|(k, v)| {
            k == clave && matches!(v, Valor::Lista(l) if l.iter().any(|c| c == nombre))
        })
    };
    match i.resultado {
        Resultado::Rechazada if i.valor("motivo") == Some("check-rojo") && en("checks") => "fallo",
        Resultado::Esperando if en("falta") => "pendiente",
        Resultado::Ok | Resultado::Esperando => "ok",
        _ => "sin-leer",
    }
}

/// La rama de la tarea `t` y su base, si la orden `nombre` la admite: sin
/// rama, `sin-rama`; base `main` desde una rama que no es `hotfix/*` (y
/// `lote/*` si no `con_lote`), `carril-no-soportado` con `rama=` y el texto
/// `carril` de la orden. Lo usan `review` y `finish`.
pub(crate) fn rama_y_base(
    t: &Tarea,
    nombre: &str,
    carril: &'static crate::i18n::Texto,
    con_lote: bool,
) -> Result<(String, String), Informe> {
    let id = t.id.as_str();
    let Some(rama) = t.rama.clone() else {
        return Err(
            Fallo::de_tarea("sin-rama", Mensaje::nuevo(&txt::SIN_RAMA), id).informe(nombre),
        );
    };
    let base = t.base_en(&rama).to_owned();
    let main_sin_hotfix = base == "main" && !rama.starts_with(crate::tarea::PREFIJO_HOTFIX);
    if main_sin_hotfix || (!con_lote && base.starts_with(crate::tarea::PREFIJO_LOTE)) {
        return Err(Fallo::de_tarea(
            "carril-no-soportado",
            Mensaje::nuevo(carril).con("rama", rama.as_str()),
            id,
        )
        .informe(nombre)
        .con("rama", rama.as_str()));
    }
    Ok((rama, base))
}

/// TASK-170b: el commit `sha` de la linea 4D de `## Autorrevision` tiene que
/// estar en la rama local `rama` (ancestro: anotar la linea crea commits
/// detras) y no en `origin/<base>` (ya traido). Si no, `rechazada
/// motivo=autorrevision-4d-fuera-de-rama` con `commit=` y `rama=`.
fn autorrevision_en_rama(
    g: &Git,
    principal: &Path,
    id: &str,
    (rama, base): (&str, &str),
    sha: &str,
) -> Result<(), Informe> {
    let en_rama = git::contiene(g, principal, NOMBRE, sha, &format!("refs/heads/{rama}"))?;
    let base_remota = format!("refs/remotes/{}", git::en_origin(base));
    if en_rama && !git::contiene(g, principal, NOMBRE, sha, &base_remota)? {
        return Ok(());
    }
    Err(Fallo::de_tarea(
        "autorrevision-4d-fuera-de-rama",
        Mensaje::nuevo(&txt::AUTORREVISION_4D_FUERA_DE_RAMA)
            .con("commit", sha)
            .con("rama", rama)
            .con("base", base),
        id,
    )
    .informe(NOMBRE)
    .con("commit", sha)
    .con("rama", rama))
}

/// La revision local de la carpeta `dir` para la tarea `id` (TASK-209a),
/// leida y validada antes de escribir nada, con el head de `rama` como
/// commit revisado. Solo en modo [`Modo::Local`]: en `Ci`, `rechazada
/// motivo=revision-no-local`; la salida que no es la de `veredicto` (prosa,
/// un aceptado sin evidencia...), `rechazada motivo=informe-invalido
/// causa=<c>`.
fn revision_local(
    (g, principal): (&Git, &Path),
    (id, rama): (&str, &str),
    modo: Modo,
    dir: &Path,
) -> Result<RevisionPublicada, Informe> {
    if modo != Modo::Local {
        return Err(Fallo::de_tarea(
            "revision-no-local",
            Mensaje::nuevo(&txt::REVISION_NO_LOCAL),
            id,
        )
        .informe(NOMBRE));
    }
    let s = crate::hallazgos::orden::leer_salida_veredicto(dir).map_err(|causa| {
        Fallo::de_tarea(
            "informe-invalido",
            Mensaje::nuevo(&txt::INFORME_LOCAL_INVALIDO)
                .con("ruta", dir.display().to_string())
                .con("causa", causa),
            id,
        )
        .informe(NOMBRE)
        .con("causa", causa)
    })?;
    let Some(sha) = git::commit_de(g, principal, NOMBRE, &format!("refs/heads/{rama}"))? else {
        return Err(
            Fallo::de_tarea("sin-rama", Mensaje::nuevo(&txt::SIN_RAMA), id).informe(NOMBRE),
        );
    };
    Ok(RevisionPublicada {
        sha,
        conclusion: s.conclusion,
        titulo: s.titulo,
        resumen: s.resumen,
        aceptados: s.aceptados,
    })
}

/// TASK-232 (friccion 15 de TASK-225): una revision local que no sube la
/// ronda sobre la ultima guardada de otro commit (la `ligera` no la sube a
/// proposito) es que se olvido `tc2 hallazgos ronda --local` antes de
/// `veredicto`: `rechazada motivo=ronda-repetida`, con el arreglo, antes de
/// escribir nada. La ronda anterior sale de la misma regla que la de
/// `hallazgos ronda --local` ([`anterior_local`]); sin ninguna, nada que
/// comparar.
fn ronda_no_repetida(
    vista: &dyn estado::Estado,
    id: &str,
    local: &RevisionPublicada,
) -> Result<(), Informe> {
    let Some(ronda) = crate::hallazgos::ronda_de_titulo(&local.titulo) else {
        return Ok(());
    };
    if modo_de_resumen(&local.resumen) == Some(ModoRonda::Ligera) {
        return Ok(());
    }
    let otros: Vec<InformeTarea> = guardar::informes_de_la_tarea(vista, id, Modo::Local)
        .map_err(|f| f.informe(NOMBRE))?
        .into_iter()
        .map(|(_, i)| i)
        .filter(|i| i.sha != local.sha)
        .collect();
    // Solo importa la ronda: la misma en todos los empatados.
    match anterior_local(&otros, &|_, _| None).0 {
        Some(a) if ronda <= a.ronda => Err(Fallo::de_tarea(
            "ronda-repetida",
            Mensaje::nuevo(&txt::RONDA_REPETIDA)
                .con("ronda", ronda.to_string())
                .con("anterior", a.ronda.to_string())
                .con("sha", crate::contrato::corto(&a.sha)),
            id,
        )
        .informe(NOMBRE)
        .con(
            "arreglo",
            format!("tc2 hallazgos ronda --tarea {id} --local --salida <carpeta>"),
        )),
        _ => Ok(()),
    }
}

fn paso(e: &Entorno<'_>, id: &str, informe: Option<&Path>) -> Result<Informe, Informe> {
    let (g, dir, ahora) = (e.base.git, e.base.dir, e.base.ahora);
    // 1. Lo de ahora del remoto: el estado y la rama.
    let principal = git::traer(g, dir, NOMBRE)?;
    let vista = estado::leer(g, dir)?;
    let quien = (e.base.quien)()?;
    // 2. El paso a revision en seco: los rechazos, antes de empujar nada.
    let sondeo = Revisar::nueva(id, &quien, ahora);
    if let Err(f) = sondeo.aplicar(&vista) {
        let i = f.informe(NOMBRE);
        return Err(estado::con_dueno(i, sondeo.dueno.login()));
    }
    let (t, cuerpo) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
    // 3. La rama, contra `develop` (D3), su lote (F4-7) o `main` si es un
    // hotfix (F7-3), y con su worktree.
    let (rama, base) = rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, true)?;
    let wt = principal.join(git::CARPETA_WORKTREES).join(id);
    let registrado = wt.exists()
        && git::worktrees(g, &principal, NOMBRE)?
            .iter()
            .any(|w| w.rama.as_deref() == Some(rama.as_str()) && git::misma_ruta(&w.ruta, &wt));
    if !registrado {
        return Err(Fallo::de_tarea(
            "sin-worktree",
            Mensaje::nuevo(&txt::SIN_WORKTREE)
                .con("ruta", git::worktree_relativo(id))
                .con("rama", rama.as_str()),
            id,
        )
        .informe(NOMBRE)
        .con("rama", rama.as_str())
        .con("arreglo", format!("tc2 start {id}")));
    }
    let Some(url) = git::estado::url_origin(g, &wt, NOMBRE)? else {
        return Err(
            Fallo::rechazada("plataforma", Mensaje::nuevo(&txt::SIN_ORIGIN)).informe(NOMBRE),
        );
    };
    // TASK-060b: la configuracion de la base y el diff de la rama, una sola
    // vez: los usan la regla del metodo, la seleccion y `revisor_id`.
    let mut avisos_cfg = Vec::new();
    let leida = config::de_base(g, &principal);
    // TASK-209a: el modo de revision. Con `--informe`, una configuracion
    // que no vale rechaza; sin el, `Ci` sin origen como hasta ahora (el
    // aviso `config-de-base-no-leida`): nunca sin puertas por un error.
    let modo = match (modo(&leida), informe) {
        (Ok(m), _) => m,
        (Err(i), Some(_)) => return Err(i),
        (Err(_), None) => Modo::Ci { origen: None },
    };
    let cfg = config::o_suelo_con_aviso(leida, &mut avisos_cfg);
    let local = informe
        .map(|dir| revision_local((g, &principal), (id, &rama), modo, dir))
        .transpose()?;
    if let Some(l) = &local {
        ronda_no_repetida(&vista, id, l)?;
    }
    let rutas: Option<Vec<String>> =
        git::ficheros_de_rama(g, &principal, NOMBRE, &git::en_origin(&base), &rama)
            .ok()
            .map(|r| r.into_iter().collect());
    // TASK-170b: el sha de la linea 4D (la puerta de `Revisar` ya exigio que
    // se lea), de la rama y no de la base, antes de empujar.
    if operacion::aprobada_desde(&cuerpo, operacion::AUTORREVISION_4D_DESDE)
        && let Ok(Some(a)) = cuerpo.autorrevision_4d()
    {
        autorrevision_en_rama(g, &principal, id, (&rama, &base), &a.sha)?;
    }
    // TASK-060b (F8-3): ningun cambio del metodo sin dato, antes de empujar.
    operacion::metodo_con_dato(id, rutas.as_deref(), &cfg.rutas_metodo, &cuerpo)
        .map_err(|f| f.informe(NOMBRE))?;
    // 4. La seleccion de revision (F6-3), con el diff de la rama y lo de la
    // base; no cambia nada si falla: lo dice en `avisos`.
    let sel = seleccion_de(
        g,
        &principal,
        (&t, &cuerpo),
        rutas.as_deref(),
        (&cfg, avisos_cfg),
        e.claude,
    );
    // TASK-176: desviacion del plan aprobado y diluvio, solo avisos (en la
    // linea y en `roles.revision`); nunca rechazan.
    let mut sel = sel;
    if t.plan_aprobado {
        sel.avisos.extend(avisos_4d(
            g,
            &principal,
            (&vista, id),
            rutas.as_deref(),
            (&base, &rama),
        ));
    }
    // 5. Push y PR con el agente. F6-6: antes de empujar, si el PR de la rama
    // ya existe y su check `revision-ia` termino, el informe de ese head (la
    // ronda anterior): despues del push el PR apunta al commit nuevo y ese
    // check ya no se lee por el PR.
    let p = (e.conectar)()?;
    let escribir = |op: &dyn estado::Operacion| {
        crate::roadmap::transaccion_con_roadmap(g, dir, e.base.catalogo, op)
    };
    let origen = match modo {
        Modo::Ci { origen } => origen,
        Modo::Local => None,
    };
    let con_pr = |i: Informe, pr: u64| i.con("rama", rama.as_str()).con("pr", pr.to_string());
    let mut previo: Option<Guardado> = None;
    if let (Some(origen), true) = (origen, t.estado == EN_REVISION)
        && let Some(abierto) = p
            .prs_abiertos(Rol::Agente)
            .ok()
            .and_then(|l| l.into_iter().find(|x| x.rama == rama))
        && matches!(
            revision_ia(p.as_ref(), abierto.numero, Some(origen)),
            "ok" | "fallo"
        )
    {
        previo = guardar_informe(p.as_ref(), &escribir, (id, &quien), abierto.numero, origen)
            .map_err(|i| con_pr(i, abierto.numero))?;
    }
    let publicado = publicar(
        p.as_ref(),
        g,
        &wt,
        &url,
        (&rama, &base, &titulo_pr(&t), &cuerpo_pr(&t)),
        e.esperas,
    )?;
    let pr = publicado.pr.to_string();
    // 6. El estado, con el PR ya abierto (y la seleccion en `roles.revision`).
    let op = Revisar::nueva(id, &quien, ahora).con_seleccion(AnotacionRevision {
        agente: sel.agentes.first().cloned(),
        modelo: sel.modelo.clone(),
        skills: sel.revisoras.clone(),
        reglas: sel.reglas.clone(),
        senales: sel.senales.clone(),
        avisos: sel.avisos.clone(),
    });
    let tr = escribir(&op);
    match tr.resultado {
        Resultado::Ok | Resultado::SinCambios => {}
        _ => {
            return Err(estado::con_dueno(
                tr.con("rama", rama.as_str()).con("pr", pr),
                op.dueno.login(),
            ));
        }
    }
    // 7. `revision-ia`, leido con el agente (sin puertas no hay check).
    let ria = match modo {
        Modo::Ci { origen } => revision_ia(p.as_ref(), publicado.pr, origen),
        Modo::Local => LOCAL,
    };
    // 8. F6-5: con el check terminado, su informe en la carpeta de la tarea;
    // TASK-209a: sin puertas, la revision local por el mismo punto unico.
    let mut leido_tras_push: Option<Option<Guardado>> = None;
    if let (Some(origen), "ok" | "fallo") = (origen, ria) {
        leido_tras_push = Some(
            guardar_informe(p.as_ref(), &escribir, (id, &quien), publicado.pr, origen)
                .map_err(|i| con_pr(i, publicado.pr))?,
        );
    }
    if let Some(r) = &local {
        let informe = informe_de(id, publicado.pr, r).map(InformeTarea::local);
        leido_tras_push = Some(
            informe
                .map(|i| guardar(&escribir, (id, &quien), &i))
                .transpose()
                .map_err(|i| con_pr(i, publicado.pr))?,
        );
    }
    // TASK-209b: sin puertas y sin `--informe`, el informe ya guardado del
    // head de la rama, solo el de ese commit: `auto` sabe si el head esta
    // revisado (y como) sin leerlo por su cuenta; uno de otro commit no da
    // `hallazgos=`.
    if modo == Modo::Local
        && local.is_none()
        && let Some(sha) = git::commit_de(g, &principal, NOMBRE, &format!("refs/heads/{rama}"))?
        && let Some((ruta, inf)) = guardar::informe_del_commit(&vista, id, &sha)
            .map_err(|f| con_pr(f.informe(NOMBRE), publicado.pr))?
    {
        leido_tras_push = Some(Some(Guardado::de(&inf, ruta, false)));
    }
    let guardado = previo.as_ref().is_some_and(|g| g.escrito)
        || leido_tras_push
            .as_ref()
            .and_then(Option::as_ref)
            .is_some_and(|g| g.escrito);
    // La linea dice el informe del head actual si se leyo; si no, el del
    // head anterior guardado antes del push; y `sin-leer` si el check
    // termino y no se pudo leer.
    let hallazgos: Option<Guardado> = match (leido_tras_push, previo) {
        (Some(Some(g)), _) | (_, Some(g)) => Some(g),
        (Some(None), None) => Some(Guardado::sin_leer()),
        (None, None) => None,
    };
    let nada_nuevo = !publicado.empujado
        && !publicado.abierto
        && !guardado
        && tr.resultado == Resultado::SinCambios;
    let resultado = if nada_nuevo {
        Resultado::SinCambios
    } else {
        Resultado::Ok
    };
    let mut i = Informe::nuevo(NOMBRE, resultado)
        .con("rama", rama.as_str())
        .con("pr", pr)
        .con("estado", EN_REVISION)
        .con(REVISION_IA, ria);
    if let Some(g) = hallazgos {
        i = i.con("hallazgos", g.veredicto);
        if let Some((ruta, ronda, nuevos, cerrados)) = g.informe {
            i = i
                .con("informe", ruta)
                .con("ronda", ronda.to_string())
                .con("nuevos", nuevos.to_string())
                .con("cerrados", cerrados.to_string());
        }
        if let Some(sha) = g.sha {
            i = i.con("sha", sha);
        }
    }
    let i = i
        .con_lista("revisoras", sel.revisoras)
        .con("modelo", sel.modelo)
        .con_lista("reglas", sel.reglas)
        .con_lista("avisos", sel.avisos);
    // TASK-198: la URL del PR al final de la linea de exito (tambien en
    // `sin-cambios`: sale de `publicado.pr`, que es el del PR ya abierto).
    // Sin URL (otro host, id numerico), la linea sigue sin `url=`: nunca un
    // error tras abrir el PR. Sale del adaptador, no de `origin`.
    Ok(match p.url_pr(publicado.pr) {
        Some(url) => i.con("url", url),
        None => i,
    })
}

/// Lo que dejo [`guardar_informe`] para la linea de `review`.
pub(crate) struct Guardado {
    /// El veredicto del informe, o `sin-leer`.
    veredicto: &'static str,
    /// Ruta del JSON en la rama de estado, ronda, nuevos y cerrados.
    informe: Option<(String, u32, usize, usize)>,
    /// El head del PR en que se leyo el check (40 hex): lo que se revisa,
    /// el `sha` del CAS de `integrar-en-lote` (F4-7).
    sha: Option<String>,
    /// Si se escribio algo en la rama de estado.
    escrito: bool,
}

impl Guardado {
    /// Lo que dice la linea de `informe`, guardado en `ruta` (recien
    /// escrito o no): el mismo para lo que se escribe y lo que se lee.
    fn de(informe: &InformeTarea, ruta: String, escrito: bool) -> Self {
        Self {
            veredicto: informe.veredicto.texto(),
            informe: Some((ruta, informe.ronda, informe.nuevos, informe.cerrados)),
            sha: Some(informe.sha.clone()),
            escrito,
        }
    }

    fn sin_leer() -> Self {
        Self {
            veredicto: "sin-leer",
            informe: None,
            sha: None,
            escrito: false,
        }
    }
}

/// Lee con el agente el check `revision-ia` del PR `pr` (ya terminado) y
/// guarda su informe en la carpeta de la tarea (F6-5). `Ok(None)` si no se
/// pudo leer (o su titulo no es de tc2); `Err` si la escritura fallo.
fn guardar_informe(
    p: &dyn Plataforma,
    escribir: &dyn Fn(&dyn estado::Operacion) -> Informe,
    (id, quien): (&str, &crate::identidad::Quien),
    pr: u64,
    origen: u64,
) -> Result<Option<Guardado>, Informe> {
    let leido = p
        .leer_revision(Rol::Agente, pr, origen)
        .ok()
        .and_then(|r| informe_de(id, pr, &r));
    let Some(informe) = leido else {
        return Ok(None);
    };
    guardar(escribir, (id, quien), &informe).map(Some)
}

/// El informe de la tarea `id` con la revision `r` del PR `pr` (la del
/// check o, TASK-209a, la local); `None` si su titulo no es de tc2. Tambien
/// la usa `finish` con el check del PR mergeado a mano (TASK-209d).
pub(crate) fn informe_de(id: &str, pr: u64, r: &RevisionPublicada) -> Option<InformeTarea> {
    let d = crate::hallazgos::Dictamen::de_titulo(&r.titulo)?;
    let ronda = crate::hallazgos::ronda_de_titulo(&r.titulo)?;
    Some(InformeTarea::nuevo(
        id,
        (pr, &r.sha, ronda),
        (&r.conclusion, d),
        &r.resumen,
        r.aceptados.clone(),
    ))
}

/// Guarda `informe` en la carpeta de la tarea por el punto unico de
/// escritura ([`GuardarRevision`]); `Err` si la escritura fallo. Tambien lo
/// usa `finish` con el check del PR mergeado a mano (TASK-209d).
pub(crate) fn guardar(
    escribir: &dyn Fn(&dyn estado::Operacion) -> Informe,
    (id, quien): (&str, &crate::identidad::Quien),
    informe: &InformeTarea,
) -> Result<Guardado, Informe> {
    let op = GuardarRevision::nueva(id, quien, informe);
    let gr = escribir(&op);
    let escrito = match gr.resultado {
        Resultado::Ok => true,
        Resultado::SinCambios => false,
        _ => return Err(estado::con_dueno(gr, op.dueno.login())),
    };
    Ok(Guardado::de(informe, op.ruta_json(), escrito))
}

/// Los avisos de desviacion y diluvio (TASK-176) de la tarea `id` con el
/// `plan-final.md` de la vista, las `rutas` del diff y el numstat del mismo
/// rango (`origin/<base>...<rama>`): [`crate::regla4d::alcance::avisos`], o
/// `plan-no-leido` si no hay plan que leer.
fn avisos_4d(
    g: &Git,
    principal: &Path,
    (vista, id): (&estado::Vista<'_>, &str),
    rutas: Option<&[String]>,
    (base, rama): (&str, &str),
) -> Vec<String> {
    use estado::Estado as _;
    let Some(plan) = vista
        .leer(&crate::plan::plantillas::ruta_plan_final(id))
        .ok()
        .flatten()
    else {
        return vec!["plan-no-leido".to_owned()];
    };
    let rango = format!("{}...{rama}", git::en_origin(base));
    let numstat = git::numstat(g, principal, NOMBRE, &["--no-renames", &rango, "--"]).ok();
    // Las rutas que cita la propia tarea en sus criterios cuentan como citadas
    // (TASK-234, friccion 7): el plan no las repite siempre.
    let criterios = estado::tarea_de(vista, id)
        .ok()
        .and_then(|(_, c)| {
            c.seccion("Criterios de aceptacion")
                .map(|s| s.texto.clone())
        })
        .unwrap_or_default();
    crate::regla4d::alcance::avisos(
        (&plan, &criterios),
        rutas.unwrap_or_default(),
        numstat.as_deref(),
    )
}

/// La seleccion de revision de la tarea `t` (F6-3) con `rutas`, las de
/// `git diff --no-renames origin/<base>...<rama>` (`None` si no se pudo
/// leer: aviso `sin-diff`), inventario y catalogo de
/// [`seleccion::orden::fuentes`], carril y complejidad de
/// [`seleccion::orden::de_tarea`] y `modelos_permitidos` de `cfg`, la
/// configuracion de la base que ya leyo `paso` con sus avisos (`sin-base`...).
/// Lo que no se puede leer sale en `avisos`.
pub fn seleccion_de(
    g: &Git,
    principal: &Path,
    (t, cuerpo): (&Tarea, &crate::tarea::Cuerpo),
    rutas: Option<&[String]>,
    (cfg, mut avisos_cfg): (&config::Config, Vec<String>),
    claude: Option<&Path>,
) -> seleccion::Seleccion {
    let mut avisos = Vec::new();
    let rutas: &[String] = rutas.unwrap_or_else(|| {
        avisos.push("sin-diff".to_owned());
        &[]
    });
    let f = seleccion::orden::fuentes(g, principal, claude, &[]);
    avisos.extend(f.avisos.iter().cloned());
    let (carril, r) = seleccion::orden::de_tarea(t, cuerpo);
    avisos.append(&mut avisos_cfg);
    let ctx = seleccion::Contexto {
        carril,
        complejidad: Some(seleccion::orden::complejidad(&r)),
        modelos_permitidos: &cfg.seleccion.modelos_permitidos,
        ronda: 1,
    };
    // F4-6: con los dominios (texto vivo, rutas del diff y lo congelado).
    let doms = seleccion::orden::dominios_de(Some((t, cuerpo)), rutas, cfg).unwrap_or_default();
    let entrada = seleccion::Entrada {
        rutas,
        dominios: &doms,
        etiquetas: &t.etiquetas,
        roles_base: 0,
    };
    let mut s = seleccion::seleccionar(
        seleccion::Rol::Revision,
        &entrada,
        &f.catalogo,
        &f.inventario,
        &ctx,
    )
    .unwrap_or_default();
    avisos.append(&mut s.avisos);
    s.avisos = avisos;
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plataforma::prueba::{Doble, Parcial};
    use std::cell::RefCell;

    /// Plataforma de prueba: solo `estado-puertas`, con el informe fijo y
    /// el modelo recibido.
    struct Puertas {
        informe: Informe,
        modelo: RefCell<Option<ModeloPuertas>>,
    }

    impl Parcial for Puertas {
        fn estado_puertas(&self, rol: Rol, _: u64, modelo: &ModeloPuertas) -> Informe {
            assert_eq!(rol, Rol::Agente);
            *self.modelo.borrow_mut() = Some(modelo.clone());
            self.informe.clone()
        }
    }

    fn con(informe: Informe) -> Doble<Puertas> {
        Doble(Puertas {
            informe,
            modelo: RefCell::new(None),
        })
    }

    /// Criterio «check `revision-ia`» (unitario): sin `revisor_id` no se
    /// pregunta (`sin-revisor`); con el, el modelo lleva solo ese check con
    /// su origen y la linea de `estado-puertas` se traduce.
    #[test]
    fn revision_ia_de_estado_puertas() {
        let p = con(Informe::nuevo("estado-puertas", Resultado::Ok));
        assert_eq!(revision_ia(&p, 7, None), "sin-revisor");
        assert_eq!(revision_ia(&p, 7, Some(0)), "sin-revisor");
        assert!(p.0.modelo.borrow().is_none());
        assert_eq!(revision_ia(&p, 7, Some(99)), "ok");
        assert_eq!(
            p.0.modelo.borrow().as_ref().map(|m| m.checks.clone()),
            Some(vec![("revision-ia".to_owned(), 99)])
        );
        let esperando = |falta: &[&str]| {
            Informe::nuevo("estado-puertas", Resultado::Esperando)
                .con_lista("falta", falta.iter().map(|s| (*s).to_owned()).collect())
        };
        let p = con(esperando(&["revision-ia", "aprobacion"]));
        assert_eq!(revision_ia(&p, 7, Some(99)), "pendiente");
        let p = con(esperando(&["aprobacion"]));
        assert_eq!(revision_ia(&p, 7, Some(99)), "ok");
        let rojo = Informe::nuevo("estado-puertas", Resultado::Rechazada)
            .con("motivo", "check-rojo")
            .con_lista("checks", vec!["revision-ia".to_owned()]);
        assert_eq!(revision_ia(&con(rojo), 7, Some(99)), "fallo");
        let p = con(Informe::nuevo("estado-puertas", Resultado::Sinred));
        assert_eq!(revision_ia(&p, 7, Some(99)), "sin-leer");
    }

    /// TASK-209a (C2, unitario): el modo sale de la marca explicita. Sin
    /// configuracion, o sin la clave, `Ci` (con el origen si lo hay, nunca
    /// 0); `local`, `Local`; `local` con `revisor_id` o una configuracion
    /// que no se lee, `Err` a nombre de `review`: nunca `Local` por un
    /// error.
    #[test]
    fn modo_de_la_configuracion_de_la_base() {
        let leer = |t: &str| config::leer(t).map_err(|e| e.informe());
        let ci = |origen| Some(Modo::Ci { origen });
        let revisor = "---\nformato: 2\nplataforma: {proveedor: github, api: 'https://api.github.com', revisor_id: ";
        assert_eq!(modo(&leer("---\nformato: 2\n")).ok(), ci(None));
        assert_eq!(
            modo(&leer("---\nformato: 2\nmodo_revision: ci\n")).ok(),
            ci(None)
        );
        assert_eq!(modo(&leer(&format!("{revisor}99}}\n"))).ok(), ci(Some(99)));
        assert_eq!(modo(&leer(&format!("{revisor}0}}\n"))).ok(), ci(None));
        assert_eq!(
            modo(&leer("---\nformato: 2\nmodo_revision: local\n")).ok(),
            Some(Modo::Local)
        );
        let falta =
            Informe::nuevo(config::NOMBRE, Resultado::Rechazada).con("motivo", "sin-config");
        assert_eq!(modo(&Err(falta)).ok(), ci(None));
        for (texto, motivo) in [
            (
                format!("{revisor}99}}\nmodo_revision: local\n"),
                "config-invalida",
            ),
            (
                "---\nformato: 2\nmodo_revision: [local\n".to_owned(),
                "yaml",
            ),
            (
                "---\nformato: 2\nmodo_revision: remoto\n".to_owned(),
                "config-invalida",
            ),
        ] {
            let i = modo(&leer(&texto)).err();
            assert_eq!(
                i.as_ref().map(|i| (
                    i.linea().starts_with("review rechazada "),
                    i.valor("motivo")
                )),
                Some((true, Some(motivo))),
                "{texto}"
            );
        }
    }

    /// TASK-207: `estado_de_check` pide el check y el origen que se le dan
    /// (la puerta de `verificacion` del lote), no `revision-ia`.
    #[test]
    fn estado_de_check_con_nombre_y_origen() {
        let rojo = Informe::nuevo("estado-puertas", Resultado::Rechazada)
            .con("motivo", "check-rojo")
            .con_lista("checks", vec!["verificacion".to_owned()]);
        let p = con(rojo);
        assert_eq!(estado_de_check(&p, 7, "verificacion", 15368), "fallo");
        assert_eq!(
            p.0.modelo.borrow().as_ref().map(|m| m.checks.clone()),
            Some(vec![("verificacion".to_owned(), 15368)])
        );
        let p = con(Informe::nuevo("estado-puertas", Resultado::Esperando)
            .con_lista("falta", vec!["verificacion".to_owned()]));
        assert_eq!(estado_de_check(&p, 7, "verificacion", 15368), "pendiente");
    }

    /// Criterio «PR enlazado» (unitario): titulo con el ID y cuerpo con las
    /// rutas de la tarea y del plan en la rama de estado.
    #[test]
    fn titulo_y_cuerpo_del_pr() {
        let t = Tarea::nueva("TASK-048", "Review abre el PR", "2026-11-19");
        assert_eq!(titulo_pr(&t), "TASK-048: Review abre el PR");
        assert_eq!(
            cuerpo_pr(&t),
            "Tarea TASK-048: Review abre el PR\n\n\
             - Tarea: `taskcodetwo/tareas:TASK-048/tarea.md`\n\
             - Plan: `taskcodetwo/tareas:TASK-048/planificacion/plan-final.md`\n\n\
             Abierto por `tc2 review TASK-048` con la identidad del agente (F6-2).\n"
        );
    }

    /// TASK-170b (C1): el sha de la linea 4D vale si es un commit de la rama
    /// que no esta en `origin/<base>`; el de la base o uno que no existe dan
    /// `autorrevision-4d-fuera-de-rama` con `commit=` y `rama=`.
    #[test]
    fn contiene_el_sha_de_la_rama_y_no_el_de_la_base() -> crate::git::prueba::R<()> {
        use crate::git::prueba::{aislar, carpeta, entorno, sh};
        let raiz = carpeta("revision-autorrevision-4d")?;
        aislar(&raiz)?;
        sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "repo"])?;
        let repo = raiz.join("repo");
        let commit = |m: &str| -> crate::git::prueba::R<String> {
            sh(&raiz, &repo, &["commit", "-q", "--allow-empty", "-m", m])?;
            sh(&raiz, &repo, &["rev-parse", "HEAD"])
        };
        let de_base = commit("base")?;
        sh(
            &raiz,
            &repo,
            &["update-ref", "refs/remotes/origin/develop", &de_base],
        )?;
        sh(
            &raiz,
            &repo,
            &["switch", "-q", "-c", "feature/task-001-uno"],
        )?;
        let de_rama = commit("trabajo")?;
        commit("anota la autorrevision")?;
        let g = Git::nuevo().con_entorno(entorno(&raiz));
        let comprobar = |sha: &str| {
            autorrevision_en_rama(
                &g,
                &repo,
                "TASK-001",
                ("feature/task-001-uno", "develop"),
                sha,
            )
        };
        comprobar(&de_rama[..8]).map_err(|i| i.linea())?;
        for sha in [&de_base[..8], "deadbeef"] {
            let i = comprobar(sha)
                .err()
                .ok_or(format!("{sha} tenia que fallar"))?;
            assert_eq!(
                i.valor("motivo"),
                Some("autorrevision-4d-fuera-de-rama"),
                "{}",
                i.linea()
            );
            assert_eq!(i.valor("commit"), Some(sha), "{}", i.linea());
            assert_eq!(i.valor("rama"), Some("feature/task-001-uno"));
        }
        Ok(())
    }

    /// TASK-054b T8 y TASK-056c T8: la guarda de rama y base de `review` y
    /// `finish`: sin rama, `sin-rama`; `hotfix/*` contra `main`, la rama y
    /// `main` (con lote o sin el); otra rama contra `main`,
    /// `carril-no-soportado` con `rama=`; un lote solo si la orden lo admite;
    /// `develop`, la rama y su base.
    /// TASK-232 (H3 de la revision 1): `ronda_no_repetida` rechaza una
    /// revision local que no sube la ronda sobre la ultima guardada de otro
    /// commit, salvo una ronda `ligera` (no la sube a proposito); una ronda
    /// mayor, o el mismo commit otra vez, pasan.
    #[test]
    fn ronda_no_repetida_rechaza_la_repetida_y_deja_pasar_la_ligera() {
        use crate::estado::prueba::{EnMemoria, guardado};
        let vista = EnMemoria(guardado("TASK-001", 'a', 1).into_iter().collect());
        let local = |sha: char, ronda: u32, resumen: &str| RevisionPublicada {
            sha: sha.to_string().repeat(40),
            conclusion: "failure".to_owned(),
            titulo: format!("revision-ia: rojo (ronda={ronda} criticos=0 importantes=1 menores=0)"),
            resumen: resumen.to_owned(),
            aceptados: Vec::new(),
        };
        let motivo = |l: &RevisionPublicada| {
            ronda_no_repetida(&vista, "TASK-001", l)
                .err()
                .and_then(|i| i.valor("motivo").map(str::to_owned))
        };
        // Otro commit en la ronda 1 (la guardada): repetida.
        assert_eq!(
            motivo(&local('b', 1, "Ronda 1 (completa): x\n")).as_deref(),
            Some("ronda-repetida")
        );
        // La `ligera` no sube la ronda a proposito: pasa.
        assert_eq!(motivo(&local('b', 1, "Ronda 1 (ligera): x\n")), None);
        // Una ronda mayor, o el mismo commit otra vez: pasan.
        assert_eq!(motivo(&local('b', 2, "Ronda 2 (incremental): x\n")), None);
        assert_eq!(motivo(&local('a', 1, "Ronda 1 (completa): x\n")), None);
    }

    #[test]
    fn rama_y_base_de_la_tarea() {
        let txt = &txt::CARRIL_NO_SOPORTADO;
        let mut t = Tarea::nueva("TASK-001", "Uno", "2026-12-01");
        let motivo = |r: Result<(String, String), Informe>| {
            r.err().and_then(|i| i.valor("motivo").map(str::to_owned))
        };
        assert_eq!(
            motivo(rama_y_base(&t, NOMBRE, txt, true)).as_deref(),
            Some("sin-rama")
        );
        t.rama = Some("hotfix/task-001-uno".to_owned());
        let hotfix = Ok(("hotfix/task-001-uno".to_owned(), "main".to_owned()));
        assert_eq!(rama_y_base(&t, NOMBRE, txt, true), hotfix);
        assert_eq!(rama_y_base(&t, NOMBRE, txt, false), hotfix);
        // Otra rama contra `main` (solo en memoria: `base:` no admite `main`).
        t.rama = Some("feature/task-001-uno".to_owned());
        t.base = Some("main".to_owned());
        for con_lote in [true, false] {
            let main = rama_y_base(&t, NOMBRE, txt, con_lote).err();
            assert_eq!(
                main.as_ref().and_then(|i| i.valor("motivo")),
                Some("carril-no-soportado")
            );
            assert_eq!(
                main.as_ref().and_then(|i| i.valor("rama")),
                Some("feature/task-001-uno")
            );
        }
        t.base = Some("lote/uno".to_owned());
        assert_eq!(
            rama_y_base(&t, NOMBRE, txt, true),
            Ok(("feature/task-001-uno".to_owned(), "lote/uno".to_owned()))
        );
        assert_eq!(
            motivo(rama_y_base(&t, NOMBRE, txt, false)).as_deref(),
            Some("carril-no-soportado")
        );
        t.base = None;
        assert_eq!(
            rama_y_base(&t, NOMBRE, txt, false),
            Ok(("feature/task-001-uno".to_owned(), "develop".to_owned()))
        );
    }
}
