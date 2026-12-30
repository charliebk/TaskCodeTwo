//! `tc2 finish [--json] TASK-NNN` (F7-1, TASK-054): mergea en `develop` el
//! PR de la rama de la tarea si sus puertas estan en verde, la pasa a
//! `terminada`, quita su worktree y pone `develop` al dia.
//!
//! Une piezas que ya existen (las de `review` y `descartar`):
//!
//! 1. Quien la lanza: solo la persona, por terminal o con `--confirmar so`
//!    (TASK-285, RR-04); el agente sale `rechazada motivo=identidad
//!    rol=persona` sin conectar. Despues `fetch`, el estado y
//!    [`Terminar`] en seco: sus
//!    rechazos (de otra persona, no `en-revision`, `## Resultado` sin
//!    rellenar, sin la Regla 4D en el ultimo informe de la revision IA con
//!    `arreglo=tc2 review TASK-NNN`) salen sin conectar. Ya
//!    `terminada`, salta al paso 5 (repetir converge a `sin-cambios`).
//! 2. La rama y su base con la guarda de `review`
//!    ([`revision::rama_y_base`]); `lote/*` y `main` desde una rama que no
//!    es `hotfix/*`, `carril-no-soportado`. Un `hotfix/*` contra `main` sigue
//!    el flujo de [`hotfix`] (merge en `main`, tag de parche y vuelta a
//!    `develop`) antes del paso 4. El modelo de la puerta de la base con su origen
//!    de la configuracion ([`puertas::modelo_de_base`]); sin el,
//!    `rechazada motivo=puertas-sin-origen` antes de conectar.
//! 3. El PR abierto de la rama ([`Plataforma::prs_abiertos`] con la
//!    persona): [`Plataforma::estado_puertas`] con la persona, solo `ok`
//!    sigue (`rechazada` y `esperando` salen tal cual, sin escribir), y
//!    despues [`Plataforma::merge_pr`] con el `sha` evaluado. Sin PR,
//!    `rechazada motivo=sin-pr`.
//!
//!    TASK-209d: con la rama ya mergeada a mano en `origin/<base>` (por un
//!    merge suyo, [`merge_de_la_rama`], sin conectar), nada de lo anterior:
//!    el modo y el `revisor_id` salen de la configuracion de la base de
//!    antes del merge ([`tras_el_merge`]) y, en `Ci`, se cierra solo con el
//!    check `revision-ia` en verde de ese commit, leido del PR mergeado y
//!    guardado como en `review` ([`revisado_en_ci`]). La Regla 4D se exige
//!    despues en el informe de ese commit, asi que su rechazo en seco del
//!    paso 1 no para ([`mergeada_en_ci`]).
//!
//!    TASK-209c: el modo de revision de la base ([`revision::modo`]) se lee
//!    una vez en el paso 1 y lo usan [`Terminar`] (que informes cuentan para
//!    la Regla 4D, y el `arreglo=` de su rechazo, [`arreglo_4d`]) y
//!    [`integrar`]. En `Local` (sin puertas) no hay modelo de puertas ni
//!    merge de `tc2`: la persona mergea y `finish` lo comprueba
//!    ([`merge_de_la_rama`]), y la Regla 4D se exige en el informe del
//!    commit que se mergeo. `release` y el hotfix siguen en
//!    [`integrar_pr`], sin cambios.
//! 4. `en-revision` -> `terminada` por el punto unico de escritura, con el
//!    `ROADMAP.md` y el `## Duracion` de la tarea en el mismo commit (F8-7:
//!    la estimacion guardada frente al real, con los commits de `develop`
//!    leidos tras el merge).
//! 5. El worktree de la tarea como en `descartar` (la rama se conserva) y
//!    `develop` del principal al dia (`develop=`).
//!
//! Linea: `finish ok id=TASK-NNN rama=<r> [pr=<n>] [tag=vX.Y.Z
//! changelog=<escrito|sin-cambios> [vuelta=<n>]] [tokens=<...>]
//! [agentes=<n>|omitido:<motivo>] worktree=<...>
//! develop=<actualizado|al-dia|no-actualizado develop-motivo=<m>>`. `agentes=` sale
//! cuando cierra con la carpeta de Claude Code (TASK-262): los subagentes
//! de la tarea que leyo en sus transcripciones
//! ([`crate::transcripcion::agentes_de_tarea`]) y anoto en el commit del
//! cierre. Detras, el resumen de la tarea
//! ([`Resumen`]: estimado frente a real por fase, tokens, rondas y
//! hallazgos); con `--json`, en el hermano `resumen`.

mod hotfix;

use std::path::Path;
use std::time::Duration;

use crate::ciclo::{self, Terminar};
use crate::config;
use crate::contrato::{Informe, Resultado};
use crate::estado::{self, Fallo, Operacion, como_orden};
use crate::estimacion;
use crate::git::{self, Git, Paso};
use crate::hallazgos::{Dictamen, Origen};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::presencia as txt_presencia;
use crate::i18n::catalogo::terminar as txt;
use crate::identidad::{self, Quien};
use crate::metricas::FASES_TOKENS;
use crate::metricas::fuente::fila_de_tarea;
use crate::metricas::resumen::Resumen;
use crate::plataforma::{Plataforma, PrAbierto, Rol, puertas};
use crate::presencia;
use crate::revision::{self, Modo};

/// Nombre de la orden y de la operacion de la rama de estado.
pub const NOMBRE: &str = ciclo::TERMINAR;

/// Rama del principal que se pone al dia tras el merge, de la que sale una
/// release y a la que vuelve un hotfix.
pub(crate) const DEVELOP: &str = "develop";

/// Rama en la que se publican las releases y los hotfix.
pub(crate) const MAIN: &str = "main";

/// `finish TASK-NNN` (sin `--json`, que quita `lib.rs`) y, si cerro, el
/// resumen de la tarea (F8-7), que `lib.rs` pone detras de la linea.
pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> (Informe, Option<Resumen>) {
    let uso = |motivo: &str| {
        Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", motivo)
            .diagnostico(&txt::USO_FINISH)
    };
    // TASK-233: la forma de `--tokens` se rechaza antes de leer nada.
    let (resto, tokens) = match sacar_tokens(args) {
        Ok(x) => x,
        Err(motivo) => return (uso(motivo), None),
    };
    match crate::tarea::id_unico(&resto) {
        Ok(id) => terminar_con_tokens(e, id, tokens),
        Err(motivo) => (uso(motivo), None),
    }
}

/// `finish TASK-NNN --confirmar so` (TASK-245; `lib.rs` ya quito la
/// opcion): los mismos argumentos que [`orden`] y el cierre por
/// [`terminar_confirmado`].
pub fn orden_confirmada(
    args: &[String],
    e: &revision::Entorno<'_>,
    c: &presencia::Confirmacion<'_>,
) -> (Informe, Option<Resumen>) {
    let uso = |motivo: &str| {
        Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", motivo)
            .diagnostico(&txt::USO_FINISH)
    };
    let (resto, tokens) = match sacar_tokens(args) {
        Ok(x) => x,
        Err(motivo) => return (uso(motivo), None),
    };
    match crate::tarea::id_unico(&resto) {
        Ok(id) => terminar_confirmado_con_tokens(e, id, tokens, c),
        Err(motivo) => (uso(motivo), None),
    }
}

/// `finish` de `id` por el camino confirmado (TASK-245): antes de escribir
/// nada, lo comun del camino confirmado ([`presencia::previo_confirmado`],
/// TASK-265: la punta de la rama de la tarea,
/// [`presencia::version_de_la_rama`], antes y despues de traer el remoto; si
/// cambio, `version-cambiada` sin gesto; tras traer, sin punta, `sin-punta`,
/// y un hotfix o una rama que `finish` no integra, `carril-no-soportado`,
/// los dos sin gesto, TASK-289), el desafio y quien es tras el gesto
/// ([`presencia::quien_confirmado`]: el agente se rechaza con
/// `motivo=identidad rol=persona`, igual que en el `finish` de terminal,
/// TASK-285); despues, el `finish` de siempre, solo con `modo_revision: local`
/// (en `ci`, `rechazada motivo=modo-revision modo=ci` sin escribir).
pub fn terminar_confirmado(
    e: &revision::Entorno<'_>,
    id: &str,
    c: &presencia::Confirmacion<'_>,
) -> (Informe, Option<Resumen>) {
    terminar_confirmado_con_tokens(e, id, Vec::new(), c)
}

fn terminar_confirmado_con_tokens(
    e: &revision::Entorno<'_>,
    id: &str,
    tokens: TokensPorFase,
    c: &presencia::Confirmacion<'_>,
) -> (Informe, Option<Resumen>) {
    let (g, dir) = (e.base.git, e.base.dir);
    // La punta de la rama de la tarea; tras traer el remoto (`tras`), sin
    // punta no hay nada que confirmar (TASK-258, D6): `sin-punta` sin gesto.
    // TASK-289 (D3): tambien tras el `fetch`, y despues de `sin-punta`, el
    // carril: el hotfix (o una rama que `finish` no integra) sale
    // `carril-no-soportado` sin gesto ni token.
    let leer = |tras: bool| -> Result<Vec<Result<String, Informe>>, Informe> {
        let vista = estado::leer(g, dir)?;
        let version = presencia::version_de_la_rama(g, dir, &vista, id);
        if tras && version == "-" {
            let m = Mensaje::nuevo(&txt_presencia::SIN_PUNTA);
            return Ok(vec![Err(
                Fallo::de_tarea("sin-punta", m, id).informe(NOMBRE)
            )]);
        }
        if tras {
            let carril = estado::tarea_de(&vista, id)
                .map_err(|f| f.informe(NOMBRE))
                .and_then(|(t, _)| {
                    revision::rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, false)
                })
                .and_then(|(rama, base)| carril_confirmado(id, (&rama, &base)));
            if let Err(i) = carril {
                return Ok(vec![Err(i)]);
            }
        }
        Ok(vec![Ok(version)])
    };
    let traer = || git::traer(g, dir, NOMBRE).map(|_| ());
    // TASK-265: lo comun del camino confirmado, con el cerrojo de la
    // confirmacion (TASK-246 y TASK-266) hasta el final y el `fetch` antes
    // del gesto (adenda TASK-265 del ADR F11-2, D2).
    let previo = presencia::previo_confirmado(
        c,
        (NOMBRE, presencia::Verbo::Finish, &[id]),
        &txt_presencia::FINISH_SIN_PERSONA,
        &leer,
        &traer,
        &[],
    );
    let (quien, _cerrojo, version) = match previo {
        Ok(presencia::Previo {
            cerrojo,
            quien,
            mut versiones,
            ..
        }) => match versiones.pop() {
            Some((_, v)) => (quien, cerrojo, v),
            None => {
                let i = Informe::nuevo(NOMBRE, Resultado::Error);
                return (como_orden(i, NOMBRE, "id", id), None);
            }
        },
        Err((_, i)) => return (como_orden(i, NOMBRE, "id", id), None),
    };
    let confirmado = move || Ok(quien.clone());
    let base = crate::toma::Entorno {
        quien: &confirmado,
        ..*e.base
    };
    let e = revision::Entorno { base: &base, ..*e };
    let (i, r) = match paso(&e, id, tokens, Some(&version)) {
        Ok((i, r)) => (i, r),
        Err(i) => (i, None),
    };
    (como_orden(i, NOMBRE, "id", id), r)
}

/// Tokens por fase de `--tokens`, en el orden dado.
type TokensPorFase = Vec<(&'static str, u64)>;

/// Opcion de `finish` con los tokens de los subagentes por fase.
const OPCION_TOKENS: &str = "--tokens";

/// Separa `--tokens diseno=N,implementacion=N,revision=N` de `args`: el
/// resto y las fases (en el orden de [`FASES_TOKENS`]). Solo esas tres
/// fases, una vez cada una y con cifras (`1.2M` o un signo no valen):
/// `tokens-invalidos`. Un valor con cifras que no cabe en `u64` se satura y
/// lo omite el cierre por `fuera-de-rango`.
fn sacar_tokens(args: &[String]) -> Result<(Vec<String>, TokensPorFase), &'static str> {
    const INVALIDOS: &str = "tokens-invalidos";
    let Some(pos) = args.iter().position(|a| a == OPCION_TOKENS) else {
        return Ok((args.to_vec(), Vec::new()));
    };
    let valor = args.get(pos + 1).ok_or(INVALIDOS)?;
    let mut fases = TokensPorFase::new();
    for par in valor.split(',') {
        let (clave, cifras) = par.split_once('=').ok_or(INVALIDOS)?;
        let fase = FASES_TOKENS[..3]
            .iter()
            .find(|f| **f == clave)
            .ok_or(INVALIDOS)?;
        let cifras_ok = !cifras.is_empty() && cifras.bytes().all(|b| b.is_ascii_digit());
        if !cifras_ok || fases.iter().any(|(f, _)| f == fase) {
            return Err(INVALIDOS);
        }
        fases.push((fase, cifras.parse().unwrap_or(u64::MAX)));
    }
    let resto = args
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != pos && *i != pos + 1)
        .map(|(_, a)| a.clone())
        .collect();
    Ok((resto, fases))
}

/// `finish` de la tarea `id` en el repo de `e`, con su resumen si cerro.
pub fn terminar_en(e: &revision::Entorno<'_>, id: &str) -> (Informe, Option<Resumen>) {
    terminar_con_tokens(e, id, Vec::new())
}

/// Como [`terminar_en`] con los `tokens` por fase de `--tokens` (vacios sin
/// la opcion).
fn terminar_con_tokens(
    e: &revision::Entorno<'_>,
    id: &str,
    tokens: TokensPorFase,
) -> (Informe, Option<Resumen>) {
    let (i, r) = match paso(e, id, tokens, None) {
        Ok((i, r)) => (i, r),
        Err(i) => (i, None),
    };
    (como_orden(i, NOMBRE, "id", id), r)
}

/// El resumen de `id` (F8-7) como quedo escrita por `op` o, si ya estaba
/// terminada, como esta en `vista`. Sin poder leerla, ninguno: el cierre
/// ya esta hecho y no se tumba por el resumen.
fn resumen_de(vista: &dyn estado::Estado, op: &Terminar, id: &str) -> Option<Resumen> {
    let (t, c) = match op.escrito() {
        Some(x) => x,
        None => estado::tarea_de(vista, id).ok()?,
    };
    let doc = crate::tarea::Documento::Formato2(t, c);
    let fila = fila_de_tarea(vista, &vista.rutas(), "", id, &doc).ok()?;
    Some(Resumen::de(&fila))
}

/// Como arreglar un rechazo de la Regla 4D de `finish` con la base en
/// `modo` (TASK-209c, criterio 2): en `Ci`, relanzar `review` lee el check y
/// guarda su informe; en `Local` no hay check: se guarda la revision local
/// con [`revision::OPCION_INFORME`].
fn arreglo_4d(modo: Modo, id: &str) -> String {
    match modo {
        Modo::Local => format!("tc2 review {id} {} <dir>", revision::OPCION_INFORME),
        Modo::Ci { .. } => format!("tc2 review {id}"),
    }
}

/// [`Terminar`] en seco sobre `vista`: sus cambios o su rechazo como de
/// `finish`, con quien lleva la tarea y, si es de la Regla 4D, el
/// [`arreglo_4d`] de `modo`.
fn en_seco(
    op: &Terminar,
    vista: &dyn estado::Estado,
    id: &str,
    modo: Modo,
) -> Result<Vec<estado::Cambio>, Informe> {
    op.aplicar(vista).map_err(|f| {
        let i = estado::con_dueno(f.informe(NOMBRE), op.dueno().login());
        if es_regla_4d(&i) {
            i.con("arreglo", arreglo_4d(modo, id))
        } else {
            i
        }
    })
}

/// Si el rechazo `i` de [`Terminar`] es de la Regla 4D (TASK-055c).
fn es_regla_4d(i: &Informe) -> bool {
    matches!(
        i.valor("motivo"),
        Some(ciclo::REGLA_4D_SIN_INFORME | ciclo::REGLA_4D_SIN_SECCION)
    )
}

/// TASK-209d: si con la base en `modo` `Ci` la rama de la tarea `id` (de
/// `vista`) ya esta mergeada a mano en su base, sin conectar
/// ([`merge_de_la_rama`]). Un hotfix, una tarea sin rama o lo que no se
/// pueda leer, no: su rechazo sale como hasta ahora.
fn mergeada_en_ci(
    e: &revision::Entorno<'_>,
    principal: &Path,
    vista: &dyn estado::Estado,
    id: &str,
    modo: Modo,
) -> bool {
    if !matches!(modo, Modo::Ci { .. }) {
        return false;
    }
    let Ok((t, _)) = estado::tarea_de(vista, id) else {
        return false;
    };
    let Ok((rama, base)) = revision::rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, false)
    else {
        return false;
    };
    base != MAIN
        && matches!(
            merge_de_la_rama(e, principal, id, (&rama, &base)),
            Ok(Some(_))
        )
}

/// `confirmada`: `None` por terminal; `Some(punta)` por el camino
/// `--confirmar so` (TASK-245), con la punta de la rama firmada en el
/// desafio, que solo cierra con `modo_revision: local`, nunca un hotfix
/// (`carril-no-soportado`, [`carril_confirmado`]: ya rechazado antes del
/// gesto, TASK-289, y otra vez aqui por si la rama cambio durante el gesto)
/// y solo si la rama mergeada es esa punta
/// (`version-cambiada`, TASK-258). Por los dos caminos, lo primero es exigir
/// a la persona (TASK-285): el agente sale `rechazada motivo=identidad
/// rol=persona` sin traer ni leer nada.
fn paso(
    e: &revision::Entorno<'_>,
    id: &str,
    tokens: TokensPorFase,
    confirmada: Option<&str>,
) -> Result<(Informe, Option<Resumen>), Informe> {
    // TASK-285: solo la persona cierra, por terminal y por `--confirmar so`
    // (RR-04), antes de traer ni leer nada, como `approve`.
    let quien =
        identidad::exigir_persona(NOMBRE, &txt_presencia::FINISH_SIN_PERSONA, (e.base.quien)())?;
    let (g, dir) = (e.base.git, e.base.dir);
    // 1. Lo de ahora del remoto, el modo de la base (una vez; si no se lee,
    // el suelo `Ci`, que solo cambia el `arreglo=` y despues para en
    // `puertas-sin-origen`) y el cierre en seco. TASK-209d: en `Ci` con la
    // rama ya mergeada a mano, la Regla 4D se exige despues, en el informe
    // del check del commit mergeado (que aun puede no estar guardado).
    let principal = git::traer(g, dir, NOMBRE)?;
    let modo = revision::modo(&config::de_base(g, &principal)).unwrap_or(Modo::Ci { origen: None });
    // TASK-245 (desacuerdo 5 del plan): desde el panel solo sin puertas; en
    // `Ci`, `finish` espera la CI y mergea en `develop`, sin vuelta atras.
    if confirmada.is_some() && matches!(modo, Modo::Ci { .. }) {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "modo-revision")
            .con("modo", "ci")
            .diagnostico(&txt_presencia::MODO_REVISION_CI));
    }
    let vista = estado::leer(g, dir)?;
    let con_tokens = !tokens.is_empty();
    let mut op = Terminar::nueva(id, &quien, e.base.ahora)
        .con_modo(modo)
        .con_tokens(tokens);
    let pendiente = match en_seco(&op, &vista, id, modo) {
        Ok(cambios) => !cambios.is_empty(),
        Err(i) if es_regla_4d(&i) && mergeada_en_ci(e, &principal, &vista, id, modo) => true,
        Err(i) => return Err(i),
    };
    // 2 y 3. Si falta terminarla, el merge (o el que ya hizo la persona).
    let mut claves: Vec<(&str, String)> = Vec::new();
    let mut cuerpo = None;
    if pendiente {
        let (t, c) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
        cuerpo = Some(c);
        let (rama, base) = revision::rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, false)?;
        // TASK-258 (D3): el hotfix no se integra por `--confirmar so`. Ya se
        // rechazo antes del gesto (TASK-289); aqui otra vez por si la rama
        // cambio a `hotfix/*` durante el gesto (D4).
        if confirmada.is_some() {
            carril_confirmado(id, (&rama, &base))?;
        }
        let de_la_rama = if base == MAIN {
            hotfix::integrar(e, &principal, &t, &rama)?
        } else {
            let ctx = (principal.as_path(), &vista as &dyn estado::Estado, &quien);
            match integrar(e, ctx, id, (&rama, &base), (modo, confirmada))? {
                Integrado::Pr(pr) => vec![("pr", pr.numero.to_string())],
                // TASK-209c y TASK-209d: la Regla 4D, otra vez en seco y con
                // el modo de la base de antes del merge, en el informe del
                // commit que se mergeo. En `Ci` ese informe se acaba de
                // guardar: la vista de antes no lo tiene.
                Integrado::Commit(sha, antes) => {
                    op = op.con_modo(antes).con_merge(&sha);
                    let releida;
                    let ahora: &dyn estado::Estado = match antes {
                        Modo::Ci { .. } => {
                            releida = estado::leer(g, dir)?;
                            &releida
                        }
                        Modo::Local => &vista,
                    };
                    en_seco(&op, ahora, id, antes)
                        .map_err(|i| i.con("rama", rama.as_str()).con("commit", sha.as_str()))?;
                    Vec::new()
                }
            }
        };
        claves.push(("rama", rama));
        claves.extend(de_la_rama);
    }
    // El real de `## Duracion` (F8-7) con los commits de la tarea, que se
    // reconocen por el asunto: ya mergeada, despues de traer `develop`.
    let op = if !pendiente {
        op
    } else {
        let commits = match git::traer(g, dir, NOMBRE) {
            Ok(_) => estimacion::commits_de(g, dir),
            Err(_) => estimacion::Commits::sin_log(),
        };
        op.con_commits(commits)
    };
    // TASK-262: los subagentes de la tarea en las transcripciones de Claude
    // Code de esta maquina, leidos antes de la transaccion (R10). Con
    // `--tokens` gana la cifra a mano y no se leen (D5): `Terminar` lo dice.
    let op = match (e.claude, &cuerpo) {
        (Some(_), Some(_)) if con_tokens => op.con_agentes(Vec::new()),
        (Some(claude), Some(c)) => {
            let hasta_ms = i64::try_from(e.base.ahora)
                .unwrap_or(i64::MAX)
                .saturating_mul(1000);
            op.con_agentes(crate::transcripcion::agentes_de_tarea(
                claude, &principal, id, c, hasta_ms,
            ))
        }
        _ => op,
    };
    let con_claves = |mut i: Informe| {
        for (k, v) in &claves {
            i = i.con(k, v.as_str());
        }
        i
    };
    // 4. El estado, despues del merge.
    let tr = crate::roadmap::transaccion_con_roadmap(g, dir, e.base.catalogo, &op);
    if !matches!(tr.resultado, Resultado::Ok | Resultado::SinCambios) {
        return Err(estado::con_dueno(con_claves(tr), op.dueno().login()));
    }
    // 5. El worktree (la rama sigue) y `develop` al dia.
    let resumen = resumen_de(&vista, &op, id);
    let mut i = con_claves(tr);
    if let Some(t) = op.tokens_resultado() {
        i = i.con("tokens", t);
    }
    if let Some(r) = op.agentes_resultado() {
        let valor = match r {
            Ok(n) => n.to_string(),
            Err(motivo) => format!("omitido:{motivo}"),
        };
        i = i.con("agentes", valor);
    }
    let i = ciclo::con_worktree(i, g, &principal, dir, id);
    let d = git::actualizar_principal(g, dir, DEVELOP);
    let i = match d.resultado {
        Resultado::Ok => i.con("develop", "actualizado"),
        Resultado::SinCambios => i.con("develop", "al-dia"),
        _ => {
            let motivo = d.valor("motivo").unwrap_or("error").to_owned();
            i.con("develop", "no-actualizado")
                .con("develop-motivo", motivo)
        }
    };
    Ok((i, resumen))
}

/// Lo que deja [`integrar`].
enum Integrado {
    /// `Ci`: el PR que acaba de mergear `finish`.
    Pr(PrAbierto),
    /// La rama que ya mergeo la persona: su commit (el segundo padre del
    /// merge) y el modo de la base de antes del merge, que decide que
    /// informe vale para la Regla 4D (TASK-209c y TASK-209d).
    Commit(String, Modo),
}

/// La rama de la tarea `id` en su base segun `modo`, con el principal, la
/// `vista` del estado y quien lanza `finish`. Si ya la mergeo la persona
/// ([`merge_de_la_rama`], sin conectar), [`tras_el_merge`] en los dos
/// modos. Si no: en `Local`, [`sin_mergear`]; en `Ci`, el merge del PR
/// abierto con sus puertas ([`integrar_pr`]) y, sin PR, `rechazada
/// motivo=sin-pr` (o el rechazo de [`merge_de_la_rama`]: la rama borrada o
/// que entro sin merge commit). TASK-209d: en `Ci` ya no hay «sin PR y la
/// rama en la base, `Ok`». TASK-258: con `confirmada` (la punta firmada por
/// `--confirmar so`), la rama mergeada tiene que ser esa punta; si no,
/// `rechazada motivo=version-cambiada rama=<r>` sin escribir nada.
fn integrar(
    e: &revision::Entorno<'_>,
    ctx: (&Path, &dyn estado::Estado, &Quien),
    id: &str,
    ramas: (&str, &str),
    (modo, confirmada): (Modo, Option<&str>),
) -> Result<Integrado, Informe> {
    let ya = merge_de_la_rama(e, ctx.0, id, ramas);
    match (modo, ya) {
        (_, Ok(Some((head, _)))) if confirmada.is_some_and(|c| c != head) => {
            let m = Mensaje::nuevo(&txt_presencia::PUNTA_CAMBIADA)
                .con("rama", ramas.0)
                .con("confirmada", confirmada.unwrap_or_default())
                .con("actual", head.as_str());
            Err(Fallo::de_tarea("version-cambiada", m, id)
                .informe(NOMBRE)
                .con("rama", ramas.0))
        }
        (_, Ok(Some(merge))) => tras_el_merge(e, ctx, id, ramas, merge),
        (Modo::Local, Ok(None)) => Err(sin_mergear(e, id, ramas)),
        (Modo::Local, Err(i)) => Err(i),
        (Modo::Ci { .. }, ya) => {
            let sin_pr =
                |_: &dyn Plataforma| Err(ya.err().unwrap_or_else(|| rechazo_sin_pr(id, ramas.0)));
            integrar_pr(e, ctx.0, NOMBRE, ramas, sin_pr)?
                .map(Integrado::Pr)
                .ok_or_else(|| rechazo_sin_pr(id, ramas.0))
        }
    }
}

/// `rechazada motivo=sin-pr` de la tarea `id` con la rama `rama`: sin PR
/// abierto y sin la rama mergeada (lo comun de `finish` y su hotfix).
fn rechazo_sin_pr(id: &str, rama: &str) -> Informe {
    Fallo::de_tarea("sin-pr", Mensaje::nuevo(&txt::SIN_PR).con("rama", rama), id).informe(NOMBRE)
}

/// El carril de la tarea `id` por `--confirmar so` (TASK-258, D3; TASK-289
/// lo comparte entre el `leer` de antes del gesto y [`paso`]): el hotfix
/// (base `main`) mergea en `main` el sha del PR, no la punta firmada, y no
/// se integra: `rechazada motivo=carril-no-soportado rama=<r>`.
fn carril_confirmado(id: &str, (rama, base): (&str, &str)) -> Result<(), Informe> {
    if base == MAIN {
        return Err(rechazo_de_rama(
            ("carril-no-soportado", &txt_presencia::HOTFIX_CONFIRMADO),
            id,
            (rama, base),
        ));
    }
    Ok(())
}

/// Un rechazo de `finish` de la tarea `id` con su `motivo`, el diagnostico
/// `texto` con `rama` y `base`, y `rama=` en la linea.
fn rechazo_de_rama(
    (motivo, texto): (&str, &'static crate::i18n::Texto),
    id: &str,
    (rama, base): (&str, &str),
) -> Informe {
    Fallo::de_tarea(
        motivo,
        Mensaje::nuevo(texto).con("rama", rama).con("base", base),
        id,
    )
    .informe(NOMBRE)
    .con("rama", rama)
}

/// Si la persona ya mergeo la rama de la tarea `id` en su base, sin conectar
/// (TASK-209c, criterio 1; TASK-209d lo comparte con `Ci`): el commit de
/// `origin/<rama>` esta en `origin/<base>` por un merge suyo (el de primer
/// padre cuyo segundo padre es el, [`git::merge_con_segundo_padre`]): ese
/// commit y el del merge. Si esta pero no por un merge suyo (la rama no
/// tiene commits propios o entro sin merge commit: un fast-forward),
/// `rechazada motivo=sin-merge-de-la-rama commit=<sha>`; sin
/// `origin/<rama>` (borrada tras el merge), `rechazada
/// motivo=rama-sin-origen`. Sin mergear (tampoco se ve un squash o un
/// rebase), `None`.
fn merge_de_la_rama(
    e: &revision::Entorno<'_>,
    principal: &Path,
    id: &str,
    (rama, base): (&str, &str),
) -> Result<Option<(String, String)>, Informe> {
    let g = e.base.git;
    let remota = format!("refs/remotes/{}", git::en_origin(rama));
    let Some(head) = git::commit_de(g, principal, NOMBRE, &remota)? else {
        return Err(
            rechazo_de_rama(("rama-sin-origen", &txt::RAMA_SIN_ORIGEN), id, (rama, base))
                .con("arreglo", format!("git push origin {rama}")),
        );
    };
    let en_base = git::en_origin(base);
    if !git::es_ancestro(g, principal, NOMBRE, &head, &en_base)? {
        return Ok(None);
    }
    match git::merge_con_segundo_padre(g, principal, NOMBRE, &en_base, &head)? {
        Some(merge) => Ok(Some((head, merge))),
        None => Err(rechazo_de_rama(
            ("sin-merge-de-la-rama", &txt::SIN_MERGE_DE_LA_RAMA),
            id,
            (rama, base),
        )
        .con("commit", head)),
    }
}

/// En modo sin puertas (TASK-209c) y sin la rama mergeada: con un PR de la
/// rama contra `base` abierto, `esperando pr=<n>`; sin el, `rechazada
/// motivo=rama-sin-mergear`. Nunca el modelo de puertas.
fn sin_mergear(e: &revision::Entorno<'_>, id: &str, (rama, base): (&str, &str)) -> Informe {
    let abierto = (e.conectar)()
        .and_then(|p| p.prs_abiertos(Rol::Persona))
        .map(|l| l.into_iter().find(|x| x.rama == rama && x.base == base));
    match abierto {
        Err(i) => i.con("rama", rama),
        Ok(Some(pr)) => {
            let n = pr.numero.to_string();
            Informe::nuevo(NOMBRE, Resultado::Esperando)
                .con("rama", rama)
                .con("pr", n.as_str())
                .diagnostico(
                    Mensaje::nuevo(&txt::ESPERANDO_MERGE_SIN_PUERTAS)
                        .con("id", id)
                        .con("rama", rama)
                        .con("pr", n.as_str()),
                )
        }
        Ok(None) => rechazo_de_rama(
            ("rama-sin-mergear", &txt::RAMA_SIN_MERGEAR),
            id,
            (rama, base),
        ),
    }
}

/// TASK-209d: la rama de la tarea `id` ya mergeada a mano (`head`, segundo
/// padre del merge `merge` de primer padre de `origin/<base>`). El modo y el
/// `revisor_id` salen de la configuracion de la base de antes del merge (su
/// primer padre, [`config::de_commit`]), nunca de la de despues: la rama no
/// elige su modo ni su revisor. En `Local`, nada mas (TASK-209c); en `Ci`,
/// sin `revisor_id`, `rechazada motivo=puertas-sin-origen`, y con el, el
/// check de ese commit ([`revisado_en_ci`]). Los `Err` llevan `rama=` y
/// `commit=`.
fn tras_el_merge(
    e: &revision::Entorno<'_>,
    (principal, vista, quien): (&Path, &dyn estado::Estado, &Quien),
    id: &str,
    (rama, base): (&str, &str),
    (head, merge): (String, String),
) -> Result<Integrado, Informe> {
    let con = |i: Informe| i.con("rama", rama).con("commit", head.as_str());
    let antes_del_merge = config::de_commit(e.base.git, principal, &format!("{merge}^1"));
    let antes = revision::modo(&antes_del_merge).map_err(|i| con(i.renombrado(NOMBRE)))?;
    if let Modo::Ci { origen } = antes {
        let origen = origen.ok_or_else(|| con(puertas_sin_origen(base, NOMBRE)))?;
        revisado_en_ci(e, (vista, quien), id, (rama, base), (&head, &merge), origen)
            .map_err(con)?;
    }
    Ok(Integrado::Commit(head, antes))
}

/// TASK-209d: en `Ci`, la rama de la tarea `id` mergeada a mano (su commit
/// `head`, segundo padre de `merge`) solo cierra con el check
/// `revision-ia` en verde que publico `origen` (el revisor de la base de
/// antes del merge) en ese commit: el del PR mergeado
/// ([`Plataforma::pr_mergeado`]), leido con [`Plataforma::leer_revision`]
/// sin tocarla y guardado como lo guarda `review` ([`revision::guardar`]).
/// Con el informe verde de la CI de ese commit ya guardado (repetir tras un
/// corte), sin conectar. Un check sin terminar (o de otro origen),
/// `rechazada motivo=revision-ia-sin-terminar`; rojo, cancelado o
/// ilegible, `revision-ia-no-verde`; de otro commit,
/// `revision-ia-de-otro-commit`: nunca `esperando`, el merge ya esta hecho.
/// En GitLab (TASK-214), el MR mergeado con ese merge commit y el status
/// `revision-ia` de su head, que solo se lee si es un verde sin hallazgos.
fn revisado_en_ci(
    e: &revision::Entorno<'_>,
    (vista, quien): (&dyn estado::Estado, &Quien),
    id: &str,
    (rama, base): (&str, &str),
    (head, merge): (&str, &str),
    origen: u64,
) -> Result<(), Informe> {
    let guardado =
        revision::guardar::informe_del_commit(vista, id, head).map_err(|f| f.informe(NOMBRE))?;
    if guardado.is_some_and(|(_, i)| i.origen == Origen::Ci && i.veredicto == Dictamen::Verde) {
        return Ok(());
    }
    let p = (e.conectar)()?;
    let pr = p.pr_mergeado(Rol::Persona, rama, base, merge)?;
    let n = pr.to_string();
    let rechazo = |motivo: &str, texto: &'static crate::i18n::Texto| {
        let m = Mensaje::nuevo(texto)
            .con("rama", rama)
            .con("base", base)
            .con("pr", n.as_str())
            .con("commit", head);
        Fallo::de_tarea(motivo, m, id)
            .informe(NOMBRE)
            .con("pr", n.as_str())
    };
    let no_verde = || rechazo("revision-ia-no-verde", &txt::REVISION_IA_NO_VERDE);
    let leida = match p.leer_revision(Rol::Persona, pr, origen) {
        Ok(r) => r,
        Err(i) if i.resultado == Resultado::Esperando => {
            return Err(rechazo(
                "revision-ia-sin-terminar",
                &txt::REVISION_IA_SIN_TERMINAR,
            ));
        }
        Err(i) if i.valor("motivo") == Some("respuesta-invalida") => return Err(no_verde()),
        Err(i) if i.valor("pr").is_some() => return Err(i),
        Err(i) => return Err(i.con("pr", n.as_str())),
    };
    if leida.sha != head {
        let m = Mensaje::nuevo(&txt::REVISION_IA_DE_OTRO_COMMIT)
            .con("rama", rama)
            .con("pr", n.as_str())
            .con("commit", head)
            .con("sha", leida.sha.as_str());
        return Err(Fallo::de_tarea("revision-ia-de-otro-commit", m, id)
            .informe(NOMBRE)
            .con("pr", n.as_str())
            .con("sha", leida.sha.as_str()));
    }
    let informe = revision::informe_de(id, pr, &leida)
        .filter(|i| i.veredicto == Dictamen::Verde)
        .ok_or_else(no_verde)?;
    let escribir = |op: &dyn estado::Operacion| {
        crate::roadmap::transaccion_con_roadmap(e.base.git, e.base.dir, e.base.catalogo, op)
    };
    revision::guardar(&escribir, (id, quien), &informe)
        .map(|_| ())
        .map_err(|i| i.con("pr", n.as_str()))
}

/// `rechazada motivo=puertas-sin-origen` de la orden `op`: la configuracion
/// de la base no da el origen de los checks de la puerta de `base`.
fn puertas_sin_origen(base: &str, op: &str) -> Informe {
    Fallo::rechazada(
        "puertas-sin-origen",
        Mensaje::nuevo(&txt::PUERTAS_SIN_ORIGEN)
            .con("base", base)
            .con("orden", op),
    )
    .informe(op)
}

/// Sin PR de `rama` a `base`: lo abre (o da el que ya este abierto) con
/// `titulo` y `cuerpo`, y la orden `op` queda `esperando` con el numero en
/// la clave `clave` y el diagnostico `diag` con su `pr`; si no se pudo
/// abrir, el informe de `abrir-pr`. Lo comun de `release` (el PR
/// `develop` -> `main`) y del hotfix de `finish` (la vuelta a `develop`).
pub(crate) fn abrir_esperando(
    pl: &dyn Plataforma,
    op: &str,
    (rama, base, titulo, cuerpo): (&str, &str, &str, &str),
    (clave, diag): (&str, Mensaje),
) -> Informe {
    let a = pl.abrir_pr(rama, base, titulo, cuerpo);
    match (a.resultado, a.valor("pr")) {
        (Resultado::Ok | Resultado::SinCambios, Some(n)) => {
            Informe::nuevo(op, Resultado::Esperando)
                .con(clave, n)
                .diagnostico(diag.con("pr", n))
        }
        _ => a,
    }
}

/// El merge del primer padre de `origin/main` cuyo segundo padre es `padre`
/// ([`git::merge_con_segundo_padre`]): el unico sitio del tag de una release
/// o de un hotfix. Sin el, `rechazada motivo=merge-no-encontrado` de la
/// orden `op`, nunca la punta a ciegas.
pub(crate) fn merge_en_main(g: &Git, p: &Path, op: &str, padre: &str) -> Paso<String> {
    let main = git::en_origin(MAIN);
    git::merge_con_segundo_padre(g, p, op, &main, padre)?.ok_or_else(|| {
        Fallo::rechazada(
            "merge-no-encontrado",
            Mensaje::nuevo(&txt::MERGE_NO_ENCONTRADO)
                .con("padre", padre)
                .con("orden", op),
        )
        .informe(op)
    })
}

/// El tag anotado `tag` sobre `merge` (el de [`merge_en_main`]) con las
/// notas de `ultimo..hasta` ([`git::notas_release`]) como mensaje; repetirlo
/// sobre el mismo commit converge. Con el informe, las notas (las lineas
/// del mensaje, las mismas que lleva el `CHANGELOG.md`).
pub(crate) fn tag_sobre_merge(
    g: &Git,
    p: &Path,
    op: &str,
    (tag, merge): (&str, &str),
    (ultimo, hasta): (Option<&str>, &str),
    esperas: &[Duration],
) -> Paso<(Informe, Vec<String>)> {
    let notas = git::notas_release(g, p, op, ultimo, hasta)?;
    let t = git::tag_anotado(g, p, tag, &notas.join("\n"), merge, esperas);
    Ok((t, notas))
}

/// El merge del PR abierto de `rama` contra `base` si sus puertas estan en
/// verde (lo comun de `finish` y `release`), contra esa base (TASK-174: un
/// PR de la rama contra otra base da `rechazada motivo=base-distinta`): el
/// modelo de la puerta de
/// `base` con su origen de la configuracion (sin el, `rechazada
/// motivo=puertas-sin-origen` antes de conectar), el PR de la rama leido con
/// la persona, sus puertas y `merge-pr` con el `sha` evaluado.
/// `Ok(Some(pr))` mergeado; sin PR abierto, lo que diga `sin_pr` (con la
/// plataforma ya conectada); `Err` con el rechazo, la espera o el fallo, sin
/// escribir. Los `Err` llevan `rama=` (y `pr=` si lo hay); `op` es la orden.
pub(crate) fn integrar_pr(
    e: &revision::Entorno<'_>,
    principal: &Path,
    op: &str,
    (rama, base): (&str, &str),
    sin_pr: impl FnOnce(&dyn Plataforma) -> Result<Option<PrAbierto>, Informe>,
) -> Result<Option<PrAbierto>, Informe> {
    // Sin repetir `rama=` si ya la trae (el rechazo de `sin_pr` de `finish`
    // con la rama borrada o sin merge suyo, TASK-209d).
    let con_rama = |i: Informe| match i.valor("rama") {
        Some(_) => i,
        None => i.con("rama", rama),
    };
    let modelo = config::de_base(e.base.git, principal)
        .ok()
        .and_then(|c| c.plataforma)
        .and_then(|p| puertas::modelo_de_base(p.proveedor, p.revisor_id, base).ok());
    let Some(modelo) = modelo else {
        return Err(con_rama(puertas_sin_origen(base, op)));
    };
    let p = (e.conectar)().map_err(con_rama)?;
    let de_la_rama: Vec<PrAbierto> = p
        .prs_abiertos(Rol::Persona)
        .map_err(con_rama)?
        .into_iter()
        .filter(|x| x.rama == rama)
        .collect();
    // TASK-174: solo el PR contra `base`; si la rama solo tiene PR contra
    // otra base, no se mergea.
    let Some(abierto) = de_la_rama.iter().find(|x| x.base == base).cloned() else {
        return match de_la_rama.first() {
            None => sin_pr(p.as_ref()).map_err(con_rama),
            Some(otro) => Err(con_rama(
                Fallo::rechazada(
                    "base-distinta",
                    Mensaje::nuevo(&txt::BASE_DISTINTA)
                        .con("pr", otro.numero.to_string())
                        .con("rama", rama)
                        .con("base", base)
                        .con("base-pr", otro.base.as_str())
                        .con("orden", op),
                )
                .informe(op),
            )
            .con("pr", otro.numero.to_string())
            .con("base", base)
            .con("base-pr", otro.base.as_str())),
        };
    };
    let con_pr = |i: Informe| con_rama(i).con("pr", abierto.numero.to_string());
    let puertas = p.estado_puertas(Rol::Persona, abierto.numero, &modelo);
    if puertas.resultado != Resultado::Ok {
        return Err(con_pr(puertas));
    }
    let m = p.merge_pr(abierto.numero, &abierto.sha);
    if m.resultado != Resultado::Ok {
        return Err(con_pr(m));
    }
    Ok(Some(abierto))
}
