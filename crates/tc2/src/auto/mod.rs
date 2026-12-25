//! `tc2 auto [--json] TASK-NNN` (F4-4, RF-21): el orquestador del modo
//! automatico. Un paso por llamada y sin estado propio: lee la tarea como
//! esta (rama de estado, `plan-final.md`, worktree y rama), deduce que toca
//! ([`fase::paso_de`]) y pregunta a [`carril::accion`], la unica fuente de
//! las paradas (F1-10 decision 6). Entonces:
//!
//! - **ejecuta** la orden determinista de la fase (`plan`, `start` o
//!   `review`, las mismas funciones que las ordenes sueltas): `auto ok
//!   ... accion=continuar ejecutado=<orden>`;
//! - **delega** el trabajo de un agente (D3 de TASK-039: `esperando` con la
//!   clave `delegar=`, sin codigo de salida nuevo): `auto esperando ...
//!   delegar=diseno|implementacion|correccion agente= modelo=` con el rol y
//!   el modelo que anoto `plan` en `roles.*` (RR-17, sin recalcular) y que
//!   leer (`peticion=`, `plan=` o `informe=`); TASK-209b: sin puertas
//!   (`revision-ia=local`) y el head sin informe guardado, `delegar=local
//!   plan= worktree= modelo= revisoras=` (la revision local, que se guarda
//!   con `tc2 review --informe`); su informe vale despues como el del check;
//! - **espera** el check `revision-ia` (`esperando
//!   motivo=revision-ia-pendiente`);
//! - o **para**: en una puerta de la persona (`approve`, `merge-pr`, `tag`,
//!   tope de rondas, subida de carril, `paradas_extra` o el modo) sale
//!   `esperando accion=detener|preguntar`; si falta un dato o algo fallo
//!   (sin carril, sin modo congelado por tc2, sin `roles.*`, worktree con
//!   cambios sin guardar, `revision-ia` sin revisor o sin leer), con el
//!   resultado de lo que fallo o `rechazada`. Ninguna guarda devuelve
//!   `continuar`.
//!
//! Quien llama (la skill `auto` del plugin, o un doble en los tests) repite
//! `tc2 auto` mientras la linea diga `accion=continuar`, lanzando el agente
//! que diga `delegar=`. El fin del trabajo delegado se deduce de los hechos
//! (D2): commits en la rama frente a su base ([`crate::tarea::base_de`]:
//! `develop`, `main` para `hotfix/*` o su lote); un worktree con cambios sin
//! guardar para (`worktree-sucio`), nunca se hace `git add` (RF-23). Un
//! fallo del entorno (git, red, plataforma) para con
//! `motivo=entorno-no-responde` sin gastar ronda. El lote (F4-7) reutiliza
//! este paso: una tarea suelta es un lote de uno.
//!
//! Linea: `auto <resultado> id= fase= accion= [motivo=] [carril=
//! carril-minimo= paradas=] [ejecutado=] [delegar= agente= modelo=
//! peticion=|plan=|informe=] [pr= revision-ia= hallazgos= ronda= sha= url=]
//! [modelo= revisoras=]` (las dos ultimas, solo con `delegar=local`;
//! `url=`, TASK-198, la copia tal cual de la linea de `review`).

pub mod fase;

use crate::carril::{self, Accion, Carril, Fase, Politica, Situacion};
use crate::config::{self, ModoFlujo};
use crate::contrato::{Informe, Resultado};
use crate::estado::{self, Estado, como_orden};
use crate::git;
use crate::i18n::catalogo::auto as txt;
use crate::plan::plantillas as p;
use crate::revision;
use crate::tarea::{Cuerpo, PLANIFICADA, TERMINADA, Tarea};
use crate::toma;

pub use fase::{Delegado, Observado, Paso, congelado, paso_de, puerta_de};

/// Nombre de la orden.
pub const NOMBRE: &str = "auto";

/// Motivos de parada que esperan a una persona (`esperando`); el resto son
/// guardas que fallan cerrado (`rechazada`).
const DE_PERSONA: [&str; 9] = [
    "approve",
    "merge-pr",
    "tag",
    "tope-de-rondas",
    "vuelve-a-plan",
    "subida-de-carril",
    "parada-extra",
    "modo-manual",
    "modo-semiautomatico",
];

/// Motivo de `paso_de` para una tarea terminada: `auto` responde
/// `sin-cambios`, sin diagnostico (TASK-231).
const MOTIVO_TERMINADA: &str = "terminada";

/// Motivo de la parada de `review` sin la linea de autorrevision 4D en la
/// tarea (TASK-231).
const MOTIVO_SIN_AUTORREVISION: &str = "sin-autorrevision-4d";

/// `auto TASK-NNN` (sin `--json`, que quita `lib.rs`). El entorno es el de
/// `review` (el de `start` mas la plataforma).
pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
    let uso = |motivo: &str| {
        Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", motivo)
            .diagnostico(&txt::USO_AUTO)
    };
    match crate::tarea::id_unico(args) {
        Ok(id) => auto_en(e, id),
        Err(motivo) => uso(motivo),
    }
}

/// Un paso del orquestador sobre la tarea `id` en el repo de `e`.
pub fn auto_en(e: &revision::Entorno<'_>, id: &str) -> Informe {
    auto_con(e, id, false)
}

/// Como [`auto_en`], y con `en_lote` el paso de una tarea de un lote
/// (F4-7): el modo es `automatico` aunque la tarea congelara otro (D4a de
/// TASK-086). Las paradas son las mismas: las traduce `tc2 lote`.
pub fn auto_con(e: &revision::Entorno<'_>, id: &str, en_lote: bool) -> Informe {
    let i = match paso(e, id, en_lote) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, NOMBRE, "id", id)
}

/// Lo que la linea dice del carril.
struct Carriles {
    efectivo: Carril,
    minimo: Option<Carril>,
    politica: Politica,
}

/// La linea de una decision.
fn linea(fase: Fase, (a, motivo): (Accion, &str), c: Option<&Carriles>) -> Informe {
    let resultado = match a {
        Accion::Continuar => Resultado::Ok,
        // Una tarea terminada ya esta hecha: no es una guarda que falle.
        _ if motivo == MOTIVO_TERMINADA => Resultado::SinCambios,
        _ if DE_PERSONA.contains(&motivo) => Resultado::Esperando,
        _ => Resultado::Rechazada,
    };
    let mut i = Informe::nuevo(NOMBRE, resultado)
        .con("fase", fase.nombre())
        .con("accion", a.nombre());
    if !motivo.is_empty() {
        i = i.con("motivo", motivo);
    }
    if resultado == Resultado::Rechazada {
        i = i.diagnostico(crate::i18n::Mensaje::nuevo(&txt::GUARDA).con("motivo", motivo));
    }
    if let Some(c) = c {
        i = i
            .con("carril", c.efectivo.nombre())
            .con("carril-minimo", c.minimo.map_or("-", Carril::nombre))
            .con_lista(
                "paradas",
                c.politica
                    .paradas
                    .iter()
                    .map(|f| f.nombre().to_owned())
                    .collect(),
            );
    }
    i
}

/// Una orden interna que no salio bien: su resultado y diagnostico, con
/// `accion=detener`; un fallo del entorno (git, red, reintentos agotados)
/// es `motivo=entorno-no-responde` y no gasta ronda.
fn fallo(fase: Fase, i: Informe) -> Informe {
    let motivo = match i.resultado {
        Resultado::Error | Resultado::Sinred | Resultado::Agotada => "entorno-no-responde",
        _ => i.valor("motivo").unwrap_or("fallo-del-paso"),
    }
    .to_owned();
    let mut s = Informe::nuevo(NOMBRE, i.resultado)
        .con("fase", fase.nombre())
        .con("accion", Accion::Detener.nombre())
        .con("motivo", motivo)
        .con("paso", i.comando.as_str());
    s.diagnostico = i.diagnostico;
    s
}

/// Las claves de la seleccion de un rol (`roles.*`, RR-17).
fn con_rol(i: Informe, d: Delegado, r: &crate::tarea::Rol) -> Informe {
    let agentes = if r.agentes.is_empty() {
        vec!["-".to_owned()]
    } else {
        r.agentes.clone()
    };
    i.con("delegar", d.nombre())
        .con_lista("agente", agentes)
        .con("modelo", r.modelo.as_deref().unwrap_or("-"))
}

/// La rama de la tarea: la declarada o la que derivaria su alta. La usan
/// `tc2 auto` y `tc2 panel`, para que clasifiquen igual.
pub(crate) fn rama_de_tarea(t: &Tarea) -> String {
    t.rama
        .clone()
        .unwrap_or_else(|| crate::alta::rama_de(&t.id, &t.tipo, &t.titulo))
}

/// Si el `plan-final.md` de la tarea esta redactado (existe y no es el
/// esqueleto). `rutas` son las del estado. Lo usan `tc2 auto` y `tc2 panel`.
pub(crate) fn plan_redactado(estado: &(impl Estado + ?Sized), t: &Tarea, rutas: &[String]) -> bool {
    estado
        .leer(&p::ruta_plan_final(&t.id))
        .ok()
        .flatten()
        .is_some_and(|plan| !crate::plan::aprobar::es_esqueleto(&plan, t, rutas))
}

fn paso(e: &revision::Entorno<'_>, id: &str, en_lote: bool) -> Result<Informe, Informe> {
    let b = e.base;
    let g = b.git;
    // 1. Lo de ahora del remoto y la tarea.
    let principal = git::traer(g, b.dir, NOMBRE)?;
    let vista = estado::leer(g, b.dir)?;
    let (t, cuerpo) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
    // Una terminada no mira worktree, rama ni carril (que pueden no existir
    // ya): `paso_de` la para con `terminada` y `linea` la da por hecha.
    if t.estado == TERMINADA {
        let f = fase::fase_de(Paso::Parar(MOTIVO_TERMINADA), &t.estado);
        return Ok(linea(f, (Accion::Detener, MOTIVO_TERMINADA), None));
    }
    let config = config::de_base_o_suelo(g, &principal, NOMBRE)?;
    let rama = rama_de_tarea(&t);
    // 2. Lo observado: plan, worktree y ficheros de la rama.
    let rutas = vista.rutas();
    let plan_redactado = plan_redactado(&vista, &t, &rutas);
    let con_worktree = principal.join(git::CARPETA_WORKTREES).join(id).exists();
    // Sin los ficheros de la rama no se sabe si hay commits ni el carril
    // minimo: un fallo de git para (falla cerrado), no se lee como «sin
    // cambios».
    let de_estado = fase::fase_de(Paso::Parar(""), &t.estado);
    // La base de la tarea: `develop`, `main` o su lote (F4-7).
    let base = t.base_en(&rama);
    let (worktree, ficheros): (_, Vec<String>) = if con_worktree {
        (
            git::worktree_publicado(g, &principal, NOMBRE, id)?,
            git::ficheros_de_rama(g, &principal, NOMBRE, &git::en_origin(base), &rama)
                .map_err(|i| fallo(de_estado, i))?
                .into_iter()
                .collect(),
        )
    } else {
        (None, Vec::new())
    };
    // 3. Carril y modo: los de la configuracion antes de `plan`; despues,
    // los congelados (falla cerrado si faltan).
    let declarado_por_tipo = Carril::declarado(&t.tipo);
    let congelado = if t.estado == PLANIFICADA {
        Ok((declarado_por_tipo, config.modo_flujo))
    } else {
        fase::congelado(&t, &cuerpo)
    };
    // En un lote se aceptan las recomendaciones: el modo es `automatico`
    // (D4a de TASK-086, RR-18).
    let congelado = congelado.map(|(c, m)| (c, if en_lote { ModoFlujo::Automatico } else { m }));
    // Sin ficheros no hay minimo; otro error (una ruta con `..`) para.
    let minimo = match carril::minimo(&ficheros, &config) {
        Ok((c, _)) => Some(c),
        Err("sin-ficheros") => None,
        Err(motivo) => return Ok(linea(de_estado, (Accion::Detener, motivo), None)),
    };
    // Sin fila (o un carril que no admite su lote, F4-7), el motivo.
    let carriles = congelado.and_then(|(declarado, _)| {
        carril::politica_efectiva(declarado, minimo, &t.tipo, (base, &rama), &config).map(
            |(efectivo, politica)| Carriles {
                efectivo,
                minimo,
                politica,
            },
        )
    });
    let obs = Observado {
        estado: &t.estado,
        en_pausa: cuerpo.en_pausa(),
        plan_redactado,
        plan_aprobado: t.plan_aprobado,
        // Una replanificada exige `approve` como la exige `start` (TASK-256):
        // sin esto `auto` ordenaria un `start` que se rechaza.
        exige_plan: carriles.as_ref().is_ok_and(|c| c.politica.plan)
            || crate::ciclo::liberar::replanificada(&cuerpo),
        con_worktree,
        worktree,
        con_commits: !ficheros.is_empty(),
    };
    let que = paso_de(&obs);
    let f = fase::fase_de(que, &t.estado);
    if let Paso::Parar(motivo) = que {
        return Ok(linea(f, (Accion::Detener, motivo), carriles.as_ref().ok()));
    }
    let (declarado, modo) = match congelado {
        Ok(x) => x,
        Err(motivo) => return Ok(linea(f, (Accion::Detener, motivo), None)),
    };
    let c = match carriles {
        Ok(c) => c,
        Err(motivo) => return Ok(linea(f, (Accion::Detener, motivo), None)),
    };
    // F8-2: tope por carril; sin gasto registrado no se finge 0 (SinFuente).
    let gasto = crate::metricas::fila(
        "",
        &crate::tarea::Documento::Formato2(t.clone(), cuerpo.clone()),
        &[],
    )
    .tokens_total();
    if crate::metricas::dictamen(gasto, c.politica.presupuesto_tokens).excede() {
        return Ok(linea(f, (Accion::Detener, "presupuesto-tokens"), Some(&c)));
    }
    let tope = crate::hallazgos::ronda::tope_efectivo(&config, Some(&cuerpo));
    let situacion = |ronda: u32| Situacion {
        declarado,
        efectivo: c.efectivo,
        ronda,
        tope,
    };
    let decide =
        |fase: Fase, ronda: u32| carril::accion(fase, &situacion(ronda), &c.politica, modo);
    // 4. Lo que toca.
    let ctx = Ctx {
        e,
        id,
        t: &t,
        cuerpo: &cuerpo,
        carriles: &c,
        decide: &decide,
        tope,
    };
    Ok(match que {
        Paso::Delegar(d) => ctx.delegar(d, &rutas),
        Paso::Puerta(fase) | Paso::Orden(fase) => ctx.fase(fase),
        Paso::Parar(_) => linea(f, (Accion::Detener, "estado-no-valido"), Some(&c)),
    })
}

/// Lo que comparten los pasos de una llamada.
struct Ctx<'a> {
    e: &'a revision::Entorno<'a>,
    id: &'a str,
    t: &'a Tarea,
    cuerpo: &'a Cuerpo,
    carriles: &'a Carriles,
    decide: &'a dyn Fn(Fase, u32) -> (Accion, &'static str),
    tope: u32,
}

impl Ctx<'_> {
    /// El trabajo de un agente (`esperando delegar=`).
    fn delegar(&self, d: Delegado, rutas: &[String]) -> Informe {
        let base = linea(d.fase(), (Accion::Continuar, ""), Some(self.carriles));
        let mut i = Informe::nuevo(NOMBRE, Resultado::Esperando);
        i.claves = base.claves;
        match d {
            Delegado::Diseno => {
                let (_, peticiones, _) = crate::plan::operacion::ronda_mayor(rutas, self.id);
                con_rol(i, d, &self.t.roles.diseno)
                    .con_lista(
                        "peticion",
                        peticiones
                            .iter()
                            .map(|n| p::ruta_brainstorm(self.id, n))
                            .collect(),
                    )
                    .con("destino", "plan-final.md")
            }
            Delegado::Implementacion | Delegado::Correccion => {
                con_rol(i, d, &self.t.roles.implementacion)
                    .con("plan", p::ruta_plan_final(self.id))
                    .con("worktree", git::worktree_relativo(self.id))
            }
            // La seleccion de revision (`modelo=`, `revisoras=`) la pone
            // `review` con la de esta misma llamada: `roles.revision` de
            // `self.t` es la de antes de `review`.
            Delegado::Local => i
                .con("delegar", d.nombre())
                .con("plan", p::ruta_plan_final(self.id))
                .con("worktree", git::worktree_relativo(self.id)),
        }
    }

    /// La fase `fase`: lo que diga `accion`; si encadena, su orden.
    fn fase(&self, fase: Fase) -> Informe {
        let a = (self.decide)(fase, 0);
        if a.0 != Accion::Continuar {
            return linea(fase, a, Some(self.carriles));
        }
        let b = self.e.base;
        let i = match fase {
            Fase::Plan => crate::plan::plan_en(b, self.id, None),
            Fase::Start => toma::start_en(b, self.id),
            Fase::Review => return self.review(),
            // `accion` nunca encadena las otras.
            Fase::Approve | Fase::MergePr | Fase::Tag => {
                return linea(fase, (Accion::Detener, fase.nombre()), Some(self.carriles));
            }
        };
        if !i.resultado.es_exito() {
            return fallo(fase, i);
        }
        linea(fase, a, Some(self.carriles)).con("ejecutado", fase.nombre())
    }

    /// `review` (empuja lo nuevo, abre el PR y lee `revision-ia`) y lo que
    /// toca con lo que diga: esperar, corregir o la puerta `merge-pr`.
    /// `sin-revisor` y lo que no se pudo leer paran: nunca son verde.
    fn review(&self) -> Informe {
        // TASK-231 (friccion 14): la puerta de `review` solo exige la linea 4D
        // a las aprobadas desde `AUTORREVISION_4D_DESDE`; `auto` no abre el PR
        // sin ella, falla cerrado (la misma lectura, `autorrevision_4d`).
        if !matches!(self.cuerpo.autorrevision_4d(), Ok(Some(_))) {
            return linea(
                Fase::Review,
                (Accion::Detener, MOTIVO_SIN_AUTORREVISION),
                Some(self.carriles),
            )
            .con("arreglo", format!("tc2 autorrevision {}", self.id));
        }
        let r = revision::review_en(self.e, self.id);
        if !r.resultado.es_exito() {
            return fallo(Fase::Review, r);
        }
        let ronda: u32 = r.valor("ronda").and_then(|n| n.parse().ok()).unwrap_or(0);
        let ria = r.valor(revision::REVISION_IA).unwrap_or("sin-leer");
        let decision = tras_review((ria, r.valor("hallazgos")), ronda, self.tope, self.decide);
        let local = decision == Ok(Delegado::Local);
        let mut i = match decision {
            Ok(d) => {
                let mut i = self.delegar(d, &[]);
                if let Some(inf) = r.valor("informe") {
                    i = i.con("informe", inf);
                }
                i
            }
            // Espera el check: ni delega ni para.
            Err((f, (Accion::Continuar, motivo))) => {
                let mut i = linea(f, (Accion::Continuar, ""), Some(self.carriles));
                i.resultado = Resultado::Esperando;
                i.con("motivo", motivo)
            }
            Err((f, a)) => linea(f, a, Some(self.carriles)),
        };
        i = i.con("ejecutado", Fase::Review.nombre());
        for k in [
            "pr",
            revision::REVISION_IA,
            "hallazgos",
            "ronda",
            "sha",
            "url",
        ] {
            if let Some(v) = r.valor(k) {
                i = i.con(k, v);
            }
        }
        // La revision local, con la seleccion de revision que acaba de
        // anotar `review` (las claves tal cual, lista incluida).
        if local {
            let sel = r
                .claves
                .iter()
                .filter(|(k, _)| k == "modelo" || k == "revisoras");
            i.claves.extend(sel.cloned());
        }
        i
    }
}

/// Lo que sale de [`tras_review`]: la correccion que se delega, o la fase y
/// la decision de la parada (o de la espera, con `continuar`).
type TrasReview = Result<Delegado, (Fase, (Accion, &'static str))>;

/// Lo que toca tras `review` con `revision-ia` (`ria`) y el dictamen de
/// los hallazgos de la ronda `ronda` (pura). `decide` es [`carril::accion`]
/// con la situacion de la tarea en la ronda dada; `tope`, el de la tarea.
/// `sin-revisor` y lo que no se pudo leer paran: nunca son verde. Sin
/// puertas (`local`), sin informe del head se delega la revision local, y
/// con el se trata como un check terminado (TASK-209b).
fn tras_review(
    (ria, hallazgos): (&str, Option<&str>),
    ronda: u32,
    tope: u32,
    decide: &dyn Fn(Fase, u32) -> (Accion, &'static str),
) -> TrasReview {
    let rev = Fase::Review;
    match (ria, hallazgos) {
        ("sin-revisor", _) => Err((rev, (Accion::Detener, "sin-revisor"))),
        ("pendiente", _) => Err((rev, (Accion::Continuar, "revision-ia-pendiente"))),
        // TASK-209b: sin puertas y el head sin informe guardado, la revision
        // local se delega; con el, el informe vale como el del check.
        (revision::LOCAL, None) => Ok(Delegado::Local),
        // PR listo: la puerta `merge-pr` de la persona.
        ("ok" | "fallo" | revision::LOCAL, Some("verde")) => {
            Err((Fase::MergePr, decide(Fase::MergePr, ronda)))
        }
        // La correccion entra en la ronda siguiente: `accion` mira su tope.
        ("ok" | "fallo" | revision::LOCAL, Some("rojo")) => {
            match decide(rev, ronda.saturating_add(1)) {
                (Accion::Continuar, _) => Ok(Delegado::Correccion),
                otra => Err((rev, otra)),
            }
        }
        // El revisor ya dice que se paso del tope: la misma parada.
        ("ok" | "fallo" | revision::LOCAL, Some("tope")) => {
            Err((rev, decide(rev, tope.saturating_add(1))))
        }
        ("ok" | "fallo" | revision::LOCAL, Some("incompleta")) => {
            Err((rev, (Accion::Detener, "hallazgos-incompleta")))
        }
        ("ok" | "fallo" | revision::LOCAL, _) => {
            Err((rev, (Accion::Detener, "hallazgos-sin-leer")))
        }
        _ => Err((rev, (Accion::Detener, "revision-ia-sin-leer"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TASK-055a: la vineta `delegar=implementacion|correccion` de la skill
    /// `auto` (quien lanza al implementador) exige, antes de la revision y
    /// anotado en `## Autorrevision`, las tres comprobaciones de la Regla 4D.
    /// TASK-170a: y antes de crear, buscar todos los usos y el helper que ya
    /// existe, sin copiarlo con pequenas diferencias.
    #[test]
    fn skill_auto_pide_la_autorrevision_al_implementador() {
        const SKILL: &str = include_str!("../../../../plugin/skills/auto/SKILL.md");
        let vineta = SKILL
            .split("\n   - ")
            .find(|v| v.contains("`delegar=implementacion` o `delegar=correccion`"))
            .map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        for exigencia in [
            "busca todos los usos de lo que vas a hacer y el helper existente",
            "`## Reutilizacion (Regla 4D)` del plan",
            "prohibido copiarlo con pequenas diferencias",
            "Antes de pedir la revision",
            "anotala en `## Autorrevision` de `tarea.md`",
            "busca el helper existente antes de crear uno",
            "cita el criterio de aceptacion que motiva cada cambio",
            "comprueba por mutacion cada test nuevo",
        ] {
            assert!(vineta.contains(exigencia), "{exigencia}: {vineta}");
        }
    }

    /// TASK-209b: la vineta `delegar=local` de la skill `auto` dice como se
    /// hace y se guarda la revision local (`veredicto` y `review
    /// --informe`), que la hace un agente distinto del que implemento y que
    /// nunca se mergea; no se confunde con la de implementar o corregir.
    #[test]
    fn skill_auto_delega_la_revision_local() {
        const SKILL: &str = include_str!("../../../../plugin/skills/auto/SKILL.md");
        let vineta = SKILL
            .split("\n   - ")
            .find(|v| v.contains("`delegar=local`"))
            .map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        for exigencia in [
            "`tc2 hallazgos veredicto",
            "`tc2 review TASK-NNN --informe",
            // TASK-232: la segunda ronda local lleva la ronda y los abiertos.
            "`tc2 hallazgos ronda --tarea TASK-NNN --local",
            "`tc2 hallazgos abiertos --ronda",
            "prompt --abiertos`",
            "`validar --abiertos`",
            "`--ronda <ronda>/ronda.json`",
            "distinto del que implemento",
            "nunca merges",
        ] {
            assert!(vineta.contains(exigencia), "{exigencia}: {vineta}");
        }
        for ajena in ["delegar=implementacion", "delegar=correccion"] {
            assert!(!vineta.contains(ajena), "{ajena}: {vineta}");
        }
    }

    /// F8-2: el dictamen de presupuesto por carril para el ciclo.
    #[test]
    fn dictamen_presupuesto_tokens_en_politica() {
        let mut cfg = config::Config::suelo();
        cfg.politica_carriles.insert(
            Carril::Fix,
            config::PoliticaCarril {
                presupuesto_tokens: Some(100),
                roles_diseno: None,
                plan_aprobado: None,
                paradas_extra: vec![],
                lote: None,
                perfil: None,
                revisoras_extra: vec![],
            },
        );
        let Ok(p) = carril::politica(Carril::Fix, "fix", ("develop", "fix/x"), &cfg) else {
            return;
        };
        assert!(crate::metricas::dictamen(Some(101), p.presupuesto_tokens).excede());
        assert!(!crate::metricas::dictamen(Some(100), p.presupuesto_tokens).excede());
        // Sin gasto no se finge 0: no excede.
        assert!(!crate::metricas::dictamen(None, p.presupuesto_tokens).excede());
        assert_eq!(
            crate::metricas::dictamen(None, p.presupuesto_tokens),
            crate::metricas::Dictamen::SinFuente { tope: 100 }
        );
    }

    /// La linea: continuar es `ok`; una puerta de la persona, `esperando`;
    /// una guarda, `rechazada` con diagnostico.
    #[test]
    fn resultado_por_accion_y_motivo() {
        let p = carril::politica(
            Carril::Fix,
            "fix",
            ("develop", "fix/x"),
            &config::Config::suelo(),
        );
        assert!(p.is_ok(), "{p:?}");
        let Ok(politica) = p else {
            return;
        };
        let c = Carriles {
            efectivo: Carril::Fix,
            minimo: None,
            politica,
        };
        let l = linea(Fase::Start, (Accion::Continuar, ""), Some(&c));
        assert_eq!(
            l.linea(),
            "auto ok fase=start accion=continuar carril=fix carril-minimo=- paradas=merge-pr"
        );
        let l = linea(Fase::MergePr, (Accion::Detener, "merge-pr"), None);
        assert_eq!(l.resultado, Resultado::Esperando);
        assert_eq!(l.diagnostico, None);
        let l = linea(Fase::Plan, (Accion::Detener, "sin-carril"), None);
        assert_eq!(l.resultado, Resultado::Rechazada);
        assert!(l.diagnostico.is_some());
        // TASK-231: el diagnostico lleva el motivo real, nunca `motivo=)`.
        let texto = l.mensaje().texto(crate::i18n::Idioma::Es);
        assert!(texto.contains("(motivo=sin-carril)"), "{texto}");
        // Una terminada ya esta hecha: `sin-cambios`, sin diagnostico.
        let l = linea(Fase::MergePr, (Accion::Detener, "terminada"), None);
        assert_eq!(
            (l.resultado, &l.diagnostico),
            (Resultado::SinCambios, &None)
        );
        let f = fallo(
            Fase::Review,
            Informe::nuevo("review", Resultado::Sinred).con("motivo", "red"),
        );
        assert_eq!(
            f.linea(),
            "auto sinred fase=review accion=detener motivo=entorno-no-responde paso=review"
        );
        let f = fallo(
            Fase::Start,
            Informe::nuevo("start", Resultado::Rechazada).con("motivo", "dependencias-pendientes"),
        );
        assert_eq!(f.valor("motivo"), Some("dependencias-pendientes"));
    }

    /// IMP-1 (calidad), MEN-1 y MEN-2 (rust) de la ronda 1: la tabla de
    /// [`tras_review`], `revision-ia` x hallazgos x ronda x tope. El rojo
    /// entra en la ronda siguiente (frontera `ronda + 1` frente al tope) y
    /// consulta `accion`; `incompleta`, `sin-revisor` y lo que no se pudo
    /// leer paran, nunca son verde.
    #[test]
    fn tabla_tras_review() {
        use crate::config::ModoFlujo;
        let p = carril::politica(
            Carril::Fix,
            "fix",
            ("develop", "fix/x"),
            &config::Config::suelo(),
        );
        assert!(p.is_ok(), "{p:?}");
        let Ok(politica) = p else {
            return;
        };
        let politica = &politica;
        let tope = 2;
        let con_modo = |modo: ModoFlujo| {
            move |fase: Fase, ronda: u32| {
                let s = Situacion {
                    declarado: Carril::Fix,
                    efectivo: Carril::Fix,
                    ronda,
                    tope,
                };
                carril::accion(fase, &s, politica, modo)
            }
        };
        let auto = con_modo(ModoFlujo::Automatico);
        let t = |ria: &str, h: Option<&str>, ronda: u32| tras_review((ria, h), ronda, tope, &auto);
        let rev = Fase::Review;
        let para = |f: Fase, a: Accion, m: &'static str| -> TrasReview { Err((f, (a, m))) };
        // Espera del check y guardas de `revision-ia`.
        assert_eq!(
            t("pendiente", None, 0),
            para(rev, Accion::Continuar, "revision-ia-pendiente")
        );
        for h in [Some("verde"), None] {
            assert_eq!(
                t("sin-revisor", h, 1),
                para(rev, Accion::Detener, "sin-revisor")
            );
        }
        for ria in ["sin-leer", "otro"] {
            assert_eq!(
                t(ria, Some("verde"), 1),
                para(rev, Accion::Detener, "revision-ia-sin-leer")
            );
        }
        // TASK-209b: sin puertas y el head sin informe, la revision local
        // se delega (nunca verde); con informe, como un check terminado.
        assert_eq!(t("local", None, 0), Ok(Delegado::Local));
        for ria in ["ok", "fallo"] {
            assert_eq!(
                t(ria, None, 1),
                para(rev, Accion::Detener, "hallazgos-sin-leer")
            );
        }
        for ria in ["ok", "fallo", "local"] {
            assert_eq!(
                t(ria, Some("verde"), 1),
                para(Fase::MergePr, Accion::Detener, "merge-pr")
            );
            // Rojo en la ronda 1 de 2: la correccion (ronda 2) cabe.
            assert_eq!(t(ria, Some("rojo"), 1), Ok(Delegado::Correccion));
            // Rojo en la ronda 2 de 2: la correccion seria la 3, sobre el tope.
            assert_eq!(
                t(ria, Some("rojo"), tope),
                para(rev, Accion::Preguntar, "tope-de-rondas")
            );
            assert_eq!(
                t(ria, Some("tope"), 1),
                para(rev, Accion::Preguntar, "tope-de-rondas")
            );
            assert_eq!(
                t(ria, Some("incompleta"), 1),
                para(rev, Accion::Detener, "hallazgos-incompleta")
            );
            for h in ["raro", "sin-leer"] {
                assert_eq!(
                    t(ria, Some(h), 1),
                    para(rev, Accion::Detener, "hallazgos-sin-leer")
                );
            }
        }
        // El rojo consulta `accion`: fuera de `automatico` no delega.
        let manual = con_modo(ModoFlujo::Manual);
        assert_eq!(
            tras_review(("fallo", Some("rojo")), 1, tope, &manual),
            para(rev, Accion::Detener, "modo-manual")
        );
        let semi = con_modo(ModoFlujo::Semiautomatico);
        assert_eq!(
            tras_review(("fallo", Some("rojo")), 1, tope, &semi),
            para(rev, Accion::Preguntar, "modo-semiautomatico")
        );
    }
}
