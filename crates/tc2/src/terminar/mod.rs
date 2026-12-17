//! `tc2 finish [--json] TASK-NNN` (F7-1, TASK-054): mergea en `develop` el
//! PR de la rama de la tarea si sus puertas estan en verde, la pasa a
//! `terminada`, quita su worktree y pone `develop` al dia.
//!
//! Une piezas que ya existen (las de `review` y `descartar`):
//!
//! 1. `fetch`, el estado y quien la lanza; [`Terminar`] en seco: sus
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
//!    persona). Sin PR y con la rama ya en `origin/<base>`, el merge ya esta
//!    hecho (se sigue en el paso 4); si no, `rechazada motivo=sin-pr`. Con
//!    PR, [`Plataforma::estado_puertas`] con la persona: solo `ok` sigue
//!    (`rechazada` y `esperando` salen tal cual, sin escribir); despues
//!    [`Plataforma::merge_pr`] con el `sha` evaluado.
//!
//!    TASK-209c: el modo de revision de la base ([`revision::modo`]) se lee
//!    una vez en el paso 1 y lo usan [`Terminar`] (que informes cuentan para
//!    la Regla 4D, y el `arreglo=` de su rechazo, [`arreglo_4d`]) y
//!    [`integrar`]. En `Local` (sin puertas) no hay modelo de puertas ni
//!    merge de `tc2`: la persona mergea y `finish` lo comprueba
//!    ([`mergeado_sin_puertas`]), y la Regla 4D se exige en el informe del
//!    commit que se mergeo. `release` y la vuelta del hotfix siguen en
//!    [`integrar_pr`], sin cambios.
//! 4. `en-revision` -> `terminada` por el punto unico de escritura, con el
//!    `ROADMAP.md` y el `## Duracion` de la tarea en el mismo commit (F8-7:
//!    la estimacion guardada frente al real, con los commits de `develop`
//!    leidos tras el merge).
//! 5. El worktree de la tarea como en `descartar` (la rama se conserva) y
//!    `develop` del principal al dia (`develop=`).
//!
//! Linea: `finish ok id=TASK-NNN rama=<r> [pr=<n>] [tag=vX.Y.Z
//! changelog=<escrito|sin-cambios> [vuelta=<n>]]
//! worktree=<...> develop=<actualizado|al-dia|no-actualizado
//! develop-motivo=<m>>`. Detras, el resumen de la tarea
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
use crate::i18n::Mensaje;
use crate::i18n::catalogo::terminar as txt;
use crate::metricas::fuente::fila_de_tarea;
use crate::metricas::resumen::Resumen;
use crate::plataforma::{Plataforma, PrAbierto, Rol, puertas};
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
    match crate::tarea::id_unico(args) {
        Ok(id) => terminar_en(e, id),
        Err(motivo) => (uso(motivo), None),
    }
}

/// `finish` de la tarea `id` en el repo de `e`, con su resumen si cerro.
pub fn terminar_en(e: &revision::Entorno<'_>, id: &str) -> (Informe, Option<Resumen>) {
    let (i, r) = match paso(e, id) {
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
        let regla_4d = matches!(
            i.valor("motivo"),
            Some(ciclo::REGLA_4D_SIN_INFORME | ciclo::REGLA_4D_SIN_SECCION)
        );
        if regla_4d {
            i.con("arreglo", arreglo_4d(modo, id))
        } else {
            i
        }
    })
}

fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>), Informe> {
    let (g, dir) = (e.base.git, e.base.dir);
    // 1. Lo de ahora del remoto, el modo de la base (una vez; si no se lee,
    // el suelo `Ci`, que solo cambia el `arreglo=` y despues para en
    // `puertas-sin-origen`) y el cierre en seco.
    let principal = git::traer(g, dir, NOMBRE)?;
    let modo = revision::modo(&config::de_base(g, &principal)).unwrap_or(Modo::Ci { origen: None });
    let vista = estado::leer(g, dir)?;
    let quien = (e.base.quien)()?;
    let mut op = Terminar::nueva(id, &quien, e.base.ahora).con_modo(modo);
    let cambios = en_seco(&op, &vista, id, modo)?;
    // 2 y 3. Si falta terminarla, el merge (o el que ya estaba hecho).
    let mut claves: Vec<(&str, String)> = Vec::new();
    if !cambios.is_empty() {
        let (t, _) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
        let (rama, base) = revision::rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, false)?;
        let de_la_rama = if base == MAIN {
            hotfix::integrar(e, &principal, &t, &rama)?
        } else {
            match integrar(e, &principal, id, (&rama, &base), modo)? {
                Integrado::Pr(pr) => pr
                    .map(|p| ("pr", p.numero.to_string()))
                    .into_iter()
                    .collect(),
                // TASK-209c: la Regla 4D, otra vez en seco, en el informe del
                // commit que se mergeo.
                Integrado::Commit(sha) => {
                    op = op.con_merge(&sha);
                    en_seco(&op, &vista, id, modo)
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
    let op = if cambios.is_empty() {
        op
    } else {
        let commits = match git::traer(g, dir, NOMBRE) {
            Ok(_) => estimacion::commits_de(g, dir),
            Err(_) => estimacion::Commits::sin_log(),
        };
        op.con_commits(commits)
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
    let i = ciclo::con_worktree(con_claves(tr), g, &principal, dir, id);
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

/// Lo que deja [`integrar`] segun el modo de la base.
enum Integrado {
    /// `Ci`: el PR mergeado, o `None` si el merge ya estaba hecho.
    Pr(Option<PrAbierto>),
    /// `Local`: el commit de la rama que la persona mergeo.
    Commit(String),
}

/// La rama de la tarea `id` en su base segun `modo`: en `Ci`, el merge de
/// [`integrar_con_puertas`]; en `Local`, el que ya hizo la persona
/// ([`mergeado_sin_puertas`], TASK-209c).
fn integrar(
    e: &revision::Entorno<'_>,
    principal: &Path,
    id: &str,
    ramas: (&str, &str),
    modo: Modo,
) -> Result<Integrado, Informe> {
    match modo {
        Modo::Ci { .. } => integrar_con_puertas(e, principal, id, ramas).map(Integrado::Pr),
        Modo::Local => mergeado_sin_puertas(e, principal, id, ramas).map(Integrado::Commit),
    }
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

/// En modo sin puertas (TASK-209c, criterio 1) la persona mergea y `finish`
/// solo lo comprueba. Primero, sin conectar: el commit de `origin/<rama>`
/// esta en `origin/<base>` por un merge suyo (el de primer padre cuyo
/// segundo padre es el, [`git::merge_con_segundo_padre`]), y se devuelve.
/// Si esta pero no por un merge suyo (la rama no tiene commits propios o
/// entro sin merge commit), `rechazada motivo=sin-merge-de-la-rama
/// commit=<sha>`; sin `origin/<rama>` (borrada tras el merge), `rechazada
/// motivo=rama-sin-origen`. Sin mergear: con un PR de la rama contra `base`
/// abierto, `esperando pr=<n>`; sin el (tampoco se ve un squash o un
/// rebase), `rechazada motivo=rama-sin-mergear`. Nunca el modelo de puertas.
fn mergeado_sin_puertas(
    e: &revision::Entorno<'_>,
    principal: &Path,
    id: &str,
    (rama, base): (&str, &str),
) -> Result<String, Informe> {
    let g = e.base.git;
    let con_rama = |i: Informe| i.con("rama", rama);
    let remota = format!("refs/remotes/{}", git::en_origin(rama));
    let Some(head) = git::commit_de(g, principal, NOMBRE, &remota)? else {
        return Err(
            rechazo_de_rama(("rama-sin-origen", &txt::RAMA_SIN_ORIGEN), id, (rama, base))
                .con("arreglo", format!("git push origin {rama}")),
        );
    };
    let en_base = git::en_origin(base);
    if git::es_ancestro(g, principal, NOMBRE, &head, &en_base)? {
        if git::merge_con_segundo_padre(g, principal, NOMBRE, &en_base, &head)?.is_some() {
            return Ok(head);
        }
        return Err(rechazo_de_rama(
            ("sin-merge-de-la-rama", &txt::SIN_MERGE_DE_LA_RAMA),
            id,
            (rama, base),
        )
        .con("commit", head));
    }
    let p = (e.conectar)().map_err(con_rama)?;
    let abierto = p
        .prs_abiertos(Rol::Persona)
        .map_err(con_rama)?
        .into_iter()
        .find(|x| x.rama == rama && x.base == base);
    match abierto {
        Some(pr) => {
            let n = pr.numero.to_string();
            Err(Informe::nuevo(NOMBRE, Resultado::Esperando)
                .con("rama", rama)
                .con("pr", n.as_str())
                .diagnostico(
                    Mensaje::nuevo(&txt::ESPERANDO_MERGE_SIN_PUERTAS)
                        .con("id", id)
                        .con("rama", rama)
                        .con("pr", n.as_str()),
                ))
        }
        None => Err(rechazo_de_rama(
            ("rama-sin-mergear", &txt::RAMA_SIN_MERGEAR),
            id,
            (rama, base),
        )),
    }
}

/// El merge del PR de la tarea `id`: el de [`integrar_pr`] con la rama
/// «sin PR» de `finish`: si la rama ya esta en `origin/<base>`, el merge ya
/// esta hecho (`Ok(None)`); si no, `rechazada motivo=sin-pr`.
fn integrar_con_puertas(
    e: &revision::Entorno<'_>,
    principal: &Path,
    id: &str,
    (rama, base): (&str, &str),
) -> Result<Option<PrAbierto>, Informe> {
    let g = e.base.git;
    let sin_pr = |_: &dyn Plataforma| {
        let (r, b) = (git::en_origin(rama), git::en_origin(base));
        if git::es_ancestro(g, principal, NOMBRE, &r, &b)? {
            return Ok(None);
        }
        Err(
            Fallo::de_tarea("sin-pr", Mensaje::nuevo(&txt::SIN_PR).con("rama", rama), id)
                .informe(NOMBRE),
        )
    };
    integrar_pr(e, principal, NOMBRE, (rama, base), sin_pr)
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
    let con_rama = |i: Informe| i.con("rama", rama);
    let modelo = config::de_base(e.base.git, principal)
        .ok()
        .and_then(|c| c.plataforma)
        .and_then(|p| puertas::modelo_de_base(p.proveedor, p.revisor_id, base).ok());
    let Some(modelo) = modelo else {
        return Err(con_rama(
            Fallo::rechazada(
                "puertas-sin-origen",
                Mensaje::nuevo(&txt::PUERTAS_SIN_ORIGEN)
                    .con("base", base)
                    .con("orden", op),
            )
            .informe(op),
        ));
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
