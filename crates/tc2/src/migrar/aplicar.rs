//! `tc2 actualizar --plan <hash>` (F9-2, TASK-187b y TASK-187c; ADR F1-12
//! punto 4): aplica solo el plan que la persona simulo. [`validar`] dice si
//! se puede; [`ejecutar`] escribe el marcador, la historia y las ramas hasta
//! `fijar`, cambia a `actualizar/formato-2` y monta `tareas/` (TASK-187d) y
//! la cierra con el criterio de salida (TASK-064c): en rojo lo deshace
//! entero con [`vuelta_atras`]; en verde marca el marcador `completa` y
//! publica las dos ramas con [`publicar_ramas`] (TASK-199), y queda
//! esperando el PR. Un marcador previo se [`clasificar`]: una migracion a
//! medias que cuadra se [`reanudar`] desde `fijar`, sin volver a construir
//! la historia (TASK-187e); una terminada solo [`reintentar`] el push.

use std::path::Path;

use super::criterio;
use super::historia::{self, Historia};
use super::marcador::{self, Marcador};
use super::{Accion, NOMBRE, Plan};
use crate::contrato::{Informe, Resultado};
use crate::estado::Cerrojo;
use crate::git::remoto::{consultar_remoto, informe_publicacion, publicar};
use crate::git::{self, ESPERAS_PUSH, Git, RamaPropia, Subcomando};
use crate::i18n::catalogo::actualizar as txt;
use crate::i18n::{Mensaje, Texto};

/// Las lineas de `info/exclude` que escribe el montaje de `tareas/`: salen
/// de la lista unica de `huella` (TASK-228).
const EXCLUDE_TAREAS: &str = crate::huella::LINEAS_EXCLUDE[1];
const EXCLUDE_WORKTREES: &str = crate::huella::LINEAS_EXCLUDE[0];

/// Por que no se aplica `plan` con el hash `esperado`, en este orden:
/// `plan-distinto` (el plan recalculado ya no es el simulado: las
/// precondiciones y los huecos estan dentro de el, asi que hay que volver a
/// simular), `precondicion`, `hueco-bloqueante` y `config-a-declarar` (sin
/// `--config` no hay config de la 2.0 que escribir). Todos `Rechazada` (3),
/// con el hash recalculado en `plan` (ADR F1-12 punto 8, decision de
/// Carlos en TASK-064b). `Ok` si nada lo impide.
pub(super) fn validar(plan: &Plan, esperado: &str) -> Result<(), Informe> {
    let hash = plan.hash();
    let rechazo = |motivo: &str| {
        Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", motivo)
            .con("plan", hash.clone())
    };
    if hash != esperado {
        return Err(super::plan_distinto(&hash, esperado));
    }
    if plan.precondiciones > 0 {
        let n = plan.precondiciones.to_string();
        return Err(rechazo("precondicion")
            .con("precondiciones", n.clone())
            .diagnostico(Mensaje::nuevo(&txt::PRECONDICIONES).con("n", n)));
    }
    let huecos = plan
        .hecho_a_mano
        .as_ref()
        .map_or(0, |t| t.huecos_bloqueantes);
    if huecos > 0 {
        let n = huecos.to_string();
        return Err(rechazo("hueco-bloqueante")
            .con("huecos-bloqueantes", n.clone())
            .diagnostico(Mensaje::nuevo(&txt::HUECOS_BLOQUEANTES).con("n", n)));
    }
    // La cadena de formatos 2.x lleva su config en `plan.cadena`, no la de la
    // 2.0 que declara `--config`.
    if plan.cadena.is_none() && plan.config_2.is_none() {
        return Err(config_a_declarar(hash));
    }
    Ok(())
}

fn config_a_declarar(hash: String) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "config-a-declarar")
        .con("plan", hash)
        .diagnostico(&txt::CONFIG_A_DECLARAR)
}

/// Aplica `plan`, ya validado, con el `cerrojo` del clon tomado: marcador,
/// historia ([`historia::construir`]), segunda escritura del marcador con
/// los SHA de las ramas, [`historia::fijar`], el switch y el montaje
/// ([`cambiar_y_montar`]) y el [`cierre`]. La cache de `git subtree` se
/// borra tras `construir`, salga bien o mal (MEN-3 de TASK-186). `Ok` es
/// `esperando motivo=pr` (7); un fallo antes de publicar lanza la vuelta
/// atras y sale con su informe y `vuelta-atras=hecha`, o
/// `vuelta-atras=parada paso=<paso>` si la vuelta atras no pudo acabar (el
/// marcador se queda).
pub(super) fn ejecutar(
    g: &Git,
    principal: &Path,
    comun: &Path,
    cerrojo: &Cerrojo,
    plan: &Plan,
) -> Result<Informe, Informe> {
    // `validar` ya descarto los dos casos: sin commit no hay plan.
    let Some(config_2) = plan.config_2.as_deref() else {
        return Err(config_a_declarar(plan.hash()));
    };
    let Some(base) = plan.base.as_deref() else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "sin-commit"));
    };
    let Some(rama) = git::rama_actual(g, principal, NOMBRE)? else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "head-desacoplado"));
    };
    let mut m = Marcador {
        version: marcador::VERSION,
        plan: plan.hash(),
        rama,
        sha: base.to_owned(),
        exclude_tareas: !git::rama::esta_excluida(g, principal, NOMBRE, EXCLUDE_TAREAS)?,
        formato2: None,
        estado: None,
        completa: false,
        exclude_worktrees: !git::rama::esta_excluida(g, principal, NOMBRE, EXCLUDE_WORKTREES)?,
    };
    let hecho = hasta_fijar(g, principal, comun, plan, base, config_2, &mut m)
        .and_then(|()| cambiar_y_montar(g, principal, cerrojo, &m));
    cierre(g, principal, comun, &m, hecho)
}

/// Lo que dice un marcador previo, leido con el cerrojo tomado (TASK-187e).
#[derive(Debug)]
pub(super) enum Previo {
    /// Una migracion a medias que cuadra con el repo: se sigue desde `fijar`
    /// con su historia.
    Reanudable(Marcador, Historia),
    /// Una migracion que termino: nunca se deshace; solo se [`reintentar`]
    /// el push.
    Terminada(Marcador),
    /// Lo demas: se deshace al entrar.
    NoReanudable(Marcador),
}

/// Clasifica `m`: `Terminada` (con el marcador) si el marcador lo dice (`completa`, decision
/// de Carlos en TASK-187e); `Reanudable` si tiene los dos SHA, cada rama
/// propia falta o esta en el suyo y la historia releida con
/// [`historia::raiz`] cuadra con su base (la raiz, no la punta); si no,
/// `NoReanudable`.
pub(super) fn clasificar(g: &Git, principal: &Path, m: Marcador) -> Result<Previo, Informe> {
    if m.completa {
        return Ok(Previo::Terminada(m));
    }
    let (Some(estado), Some(formato2)) = (m.estado.clone(), m.formato2.clone()) else {
        return Ok(Previo::NoReanudable(m));
    };
    for (rama, sha) in [
        (RamaPropia::Estado, &estado),
        (RamaPropia::Formato2, &formato2),
    ] {
        let r = format!("refs/heads/{}", rama.nombre());
        match git::commit_de(g, principal, NOMBRE, &r)? {
            Some(p) if p != *sha => return Ok(Previo::NoReanudable(m)),
            _ => {}
        }
    }
    Ok(
        match historia::raiz(g, principal, &m.sha, &estado, &formato2)? {
            Some(h) => Previo::Reanudable(m, h),
            None => Previo::NoReanudable(m),
        },
    )
}

/// Sigue la migracion de `m` desde `fijar` con su historia `h`, ya
/// validado el plan: lo mismo que [`ejecutar`] tras construir, sin volver a
/// llamar a [`historia::construir`].
pub(super) fn reanudar(
    g: &Git,
    principal: &Path,
    comun: &Path,
    cerrojo: &Cerrojo,
    m: &Marcador,
    h: &Historia,
) -> Result<Informe, Informe> {
    let hecho =
        historia::fijar(g, principal, h).and_then(|()| cambiar_y_montar(g, principal, cerrojo, m));
    cierre(g, principal, comun, m, hecho)
}

/// Una migracion terminada (`m.completa`) en cada `--plan`: vuelve a
/// publicar sus dos ramas con [`publicar_ramas`], que con la ref ya al dia
/// no publica nada (corte entre los dos push, ADR F1-12). Las dos al dia, o
/// sin SHA en el marcador: `sin-cambios motivo=terminada`; alguna publicada:
/// [`migracion_pr`] con `reintento=si` y sin las claves del criterio, que
/// no se vuelve a evaluar (decision de Carlos en TASK-199); un push que
/// falla: su informe con el marcador. Nunca deshace ni toca refs locales
/// ni el marcador.
pub(super) fn reintentar(g: &Git, principal: &Path, comun: &Path, m: &Marcador) -> Informe {
    match publicar_marcador(g, principal, comun, m) {
        Ok(true) => migracion_pr(m, None).con("reintento", "si"),
        Ok(false) => Informe::nuevo(NOMBRE, Resultado::SinCambios)
            .con("motivo", "terminada")
            .diagnostico(
                Mensaje::nuevo(&txt::TERMINADA)
                    .con("ruta", marcador::ruta(comun).display().to_string()),
            ),
        Err(i) => i,
    }
}

/// Un marcador que no se puede reanudar se deshace al entrar y la orden
/// para ahi (decision de Carlos en TASK-187e): `rechazada
/// motivo=no-reanudable` con `vuelta-atras=hecha`, o con la parada.
pub(super) fn deshacer_no_reanudable(
    g: &Git,
    principal: &Path,
    comun: &Path,
    m: &Marcador,
) -> Informe {
    let i = Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "no-reanudable")
        .diagnostico(&txt::NO_REANUDABLE);
    match vuelta_atras(g, principal, comun, m) {
        Ok(()) => i.con("vuelta-atras", "hecha"),
        Err((paso, v)) => parada(i, paso, v, comun),
    }
}

/// El final de la migracion: tras `hecho`, el criterio de salida
/// ([`criterio`], TASK-064c) sobre la base y la rama de estado del
/// marcador; en rojo es un fallo, `rechazada motivo=criterio` con sus
/// claves. En verde, el marcador pasa a `completa` antes del primer push
/// (ADR F1-12, corte entre los dos push: una migracion completa nunca se
/// deshace) y se publican las dos ramas ([`publicar_ramas`]): `Ok` es
/// [`migracion_pr`] con las claves del criterio (TASK-201a), con el clon
/// en `actualizar/formato-2` y `tareas/` montada. Un fallo hasta escribir `completa` lanza la vuelta atras (lleva
/// `vuelta-atras=hecha` o la parada); un push que falla, no: sale el
/// informe de la publicacion con `marcador=<ruta>` y el siguiente `--plan`
/// lo reintenta ([`reintentar`]).
fn cierre(
    g: &Git,
    principal: &Path,
    comun: &Path,
    m: &Marcador,
    hecho: Result<(), Informe>,
) -> Result<Informe, Informe> {
    let terminado = hecho
        .and_then(|()| criterio(g, principal, m))
        .and_then(|c| {
            let t = Marcador {
                completa: true,
                ..m.clone()
            };
            t.escribir(comun).map(|()| (t, c))
        });
    match terminado {
        Ok((t, c)) => {
            publicar_marcador(g, principal, comun, &t).map(|_| migracion_pr(&t, Some(&c)))
        }
        Err(i) => Err(match vuelta_atras(g, principal, comun, m) {
            Ok(()) => i.con("vuelta-atras", "hecha"),
            Err((paso, v)) => parada(i, paso, v, comun),
        }),
    }
}

/// Las dos ramas de `m` con sus SHA, la de estado primero; sin los dos SHA
/// (una migracion que no llego a `fijar`), ninguna.
fn ramas_de(m: &Marcador) -> Option<[(&'static str, &str); 2]> {
    Some([
        (RamaPropia::Estado.nombre(), m.estado.as_deref()?),
        (RamaPropia::Formato2.nombre(), m.formato2.as_deref()?),
    ])
}

/// [`publicar_ramas`] con las ramas de `m`; el fallo lleva la ruta del
/// marcador, que se queda. `true` si se publico algo nuevo.
fn publicar_marcador(
    g: &Git,
    principal: &Path,
    comun: &Path,
    m: &Marcador,
) -> Result<bool, Informe> {
    let Some(ramas) = ramas_de(m) else {
        return Ok(false);
    };
    publicar_ramas(g, principal, &ramas, Repetir::Plan)
        .map_err(|i| i.con("marcador", marcador::ruta(comun).display().to_string()))
}

/// Publica en `origin` cada `(rama, sha)` de `ramas`, en orden, como
/// `<sha>:refs/heads/<rama>` (el SHA, no la punta local: se publica lo que
/// evaluo el criterio), sin force y con [`ESPERAS_PUSH`]; para en la
/// primera que no sale: un non-fast-forward es `rechazada
/// motivo=no-fast-forward` (la rama remota diverge, no se reintenta), salvo
/// que fuera contencion en el remoto (`rechazada motivo=ref-ocupada`:
/// repetir lo arregla); el resto, con [`informe_publicacion`]. Los
/// diagnosticos nombran la orden que hay que repetir (`repetir`, TASK-200).
/// Un `sha` rechazado que la punta real de `origin/<rama>` ya contiene
/// cuenta como al dia ([`contenido_en_origin`]). `true` si alguna se
/// publico (`false`: todas estaban ya al dia).
pub(super) fn publicar_ramas(
    g: &Git,
    principal: &Path,
    ramas: &[(&str, &str)],
    repetir: Repetir,
) -> Result<bool, Informe> {
    let orden = repetir.orden();
    let mut nuevo = false;
    for (rama, sha) in ramas {
        let refspec = format!("{sha}:refs/heads/{rama}");
        let p = publicar(g, principal, NOMBRE, &refspec, &ESPERAS_PUSH)?;
        match p.resultado {
            Resultado::Ok => nuevo = true,
            Resultado::SinCambios => {}
            // Otro push tenia la ref del remoto: repetir lo arregla.
            Resultado::Rechazada if p.contencion => {
                return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                    .con("motivo", "ref-ocupada")
                    .con("rama", *rama)
                    .diagnostico(
                        Mensaje::nuevo(&txt::REF_OCUPADA)
                            .con("rama", *rama)
                            .con("orden", orden),
                    ));
            }
            // `origin/<rama>` ya contiene `sha` (p. ej. la rama de estado
            // congelada por `--deshacer` sobre la punta del marcador): no
            // hay nada que publicar (IMP-2 de la revision de TASK-200b).
            Resultado::Rechazada if contenido_en_origin(g, principal, rama, sha)? => {}
            // La rama remota ya apunta a otro commit (otro clon, una
            // migracion anterior): reintentar no lo arregla. La rama de
            // estado nunca se borra: su texto no lo propone; en `--deshacer`
            // integrarla y repetir converge (congela sobre ella), en
            // `--plan` no (publica el SHA del marcador, IMP-4).
            Resultado::Rechazada => {
                let texto = match (*rama == RamaPropia::Estado.nombre(), repetir) {
                    (true, Repetir::Deshacer) => &txt::ESTADO_REMOTO_DIVERGE,
                    (true, Repetir::Plan) => &txt::ESTADO_PUBLICADO_DISTINTO,
                    (false, _) => &txt::RAMA_REMOTA_DIVERGE,
                };
                return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                    .con("motivo", "no-fast-forward")
                    .con("rama", *rama)
                    .diagnostico(
                        Mensaje::nuevo(texto)
                            .con("rama", *rama)
                            .con("sha", *sha)
                            .con("orden", orden),
                    ));
            }
            _ => {
                let mut i =
                    informe_publicacion(NOMBRE, p, ("rama", *rama), &txt::PUBLICACION_A_MEDIAS);
                i.diagnostico = i.diagnostico.map(|d| d.con("orden", orden));
                return Err(i);
            }
        }
    }
    Ok(nuevo)
}

/// La orden que [`publicar_ramas`] pide repetir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Repetir {
    /// `--plan`: publica las ramas del marcador.
    Plan,
    /// `--deshacer`: publica el revert y la rama de estado congelada.
    Deshacer,
}

impl Repetir {
    fn orden(self) -> &'static str {
        match self {
            Self::Plan => "--plan",
            Self::Deshacer => "--deshacer",
        }
    }
}

/// Si la punta real de `origin/<rama>` contiene `sha`: la de `ls-remote`,
/// no la de `refs/remotes/origin/` (`tc2` no hace `fetch` y otro clon pudo
/// reescribirla, IMP-3 de la revision de TASK-200b), y solo si ese commit
/// ya esta en el clon. Sin la rama en el remoto, `false`.
fn contenido_en_origin(g: &Git, principal: &Path, rama: &str, sha: &str) -> Result<bool, Informe> {
    let salida = consultar_remoto(
        g,
        principal,
        NOMBRE,
        &["origin", &format!("refs/heads/{rama}")],
    )?;
    match salida.split_whitespace().next() {
        Some(punta) => git::contiene(g, principal, NOMBRE, sha, punta),
        None => Ok(false),
    }
}

/// El PR de la migracion de `m`: [`pr_pendiente`] con el hash del plan,
/// `actualizar/formato-2` y la rama previa del marcador como base, y
/// detras las claves del criterio `c` si se acaba de evaluar
/// ([`criterio::Criterio::claves`], el mismo formateador que en rojo;
/// TASK-201a). El reintento no lo evalua y sale sin ellas.
fn migracion_pr(m: &Marcador, c: Option<&criterio::Criterio>) -> Informe {
    let i = pr_pendiente(
        Some(&m.plan),
        RamaPropia::Formato2.nombre(),
        &m.rama,
        &txt::ESPERANDO_PR,
    );
    match c {
        Some(c) => c.claves(i),
        None => i,
    }
}

/// `esperando motivo=pr` (7) con `plan=<hash>` si lo hay, `rama` y `base`
/// del PR y, en el diagnostico, `texto` con las ordenes para abrirlo con
/// `gh` y `glab` ([`txt::ABRIR_PR`] en su hueco `{abrir}`; decisiones de
/// Carlos en TASK-199). Lo usan la migracion y `--deshacer` (TASK-200).
pub(super) fn pr_pendiente(
    plan: Option<&str>,
    rama: &str,
    base: &str,
    texto: &'static Texto,
) -> Informe {
    let i = Informe::nuevo(NOMBRE, Resultado::Esperando).con("motivo", "pr");
    let i = match plan {
        Some(p) => i.con("plan", p),
        None => i,
    };
    i.con("rama", rama).con("base", base).diagnostico(
        Mensaje::nuevo(texto)
            .con("rama", rama)
            .con("base", base)
            .con("estado", RamaPropia::Estado.nombre())
            .con_mensaje(
                "abrir",
                Mensaje::nuevo(&txt::ABRIR_PR)
                    .con("rama", rama)
                    .con("base", base),
            ),
    )
}

/// [`criterio::evaluar`] sobre la base (`m.sha`) y la rama de estado del
/// marcador, y su [`criterio::Criterio::exigir`]; en verde devuelve el
/// [`criterio::Criterio`] para que [`migracion_pr`] lleve sus claves. Tras
/// `fijar` el marcador siempre la tiene; sin ella, `error
/// motivo=sin-rama-de-estado` (nunca un verde sin evaluar).
fn criterio(g: &Git, principal: &Path, m: &Marcador) -> Result<criterio::Criterio, Informe> {
    let Some(estado) = m.estado.as_deref() else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Error).con("motivo", "sin-rama-de-estado"));
    };
    let c = criterio::evaluar(g, principal, &m.sha, estado)?;
    c.exigir()?;
    Ok(c)
}

/// La vuelta atras se paro en `paso` con `v`, tras el fallo `i`: el informe
/// del fallo con `vuelta-atras=parada`, el paso, la causa de la parada (su `motivo` o el
/// subcomando de git) y la ruta del marcador que queda; el diagnostico dice
/// los dos errores y que deshacer a mano (IMP-2 y MEN-1 de la ronda 1).
fn parada(i: Informe, paso: &str, v: Informe, comun: &Path) -> Informe {
    let ruta = marcador::ruta(comun).display().to_string();
    let causa = v
        .valor("motivo")
        .or_else(|| v.valor("git"))
        .map(str::to_owned);
    let mut diag = Mensaje::nuevo(&txt::VUELTA_PARADA)
        .con("paso", paso)
        .con_mensaje("deshacer", a_mano(&ruta));
    diag = match &v.diagnostico {
        Some(d) => diag.con_mensaje("parada", d.clone()),
        None => diag.con("parada", v.linea()),
    };
    let diag = match &i.diagnostico {
        Some(d) => Mensaje::nuevo(&txt::TRAS_EL_FALLO)
            .con_mensaje("fallo", d.clone())
            .con_mensaje("resto", diag),
        None => diag,
    };
    let i = i.con("vuelta-atras", "parada").con("paso", paso);
    let i = match causa {
        Some(c) => i.con("causa", c),
        None => i,
    };
    i.con("marcador", ruta).diagnostico(diag)
}

/// Que deshacer a mano con el marcador `ruta` delante.
pub(super) fn a_mano(ruta: &str) -> Mensaje {
    Mensaje::nuevo(&txt::DESHACER_A_MANO)
        .con("ruta", ruta)
        .con("formato2", RamaPropia::Formato2.nombre())
        .con("estado", RamaPropia::Estado.nombre())
}

/// Del marcador a `fijar`. La segunda escritura va antes de `fijar` (decision
/// de Carlos en TASK-187c): si `adelantar` falla con `actualizar/formato-2` ya
/// creada (MEN-2 de TASK-186), el marcador ya tiene los SHA que borra la
/// vuelta atras.
fn hasta_fijar(
    g: &Git,
    principal: &Path,
    comun: &Path,
    plan: &Plan,
    base: &str,
    config_2: &str,
    m: &mut Marcador,
) -> Result<(), Informe> {
    m.escribir(comun)?;
    let h = historia::construir(g, principal, base, plan, config_2);
    let h = con_la_cache(h, borrar_cache_subtree(comun))?;
    m.formato2 = Some(h.rama_formato2.clone());
    m.estado = Some(h.formato2.clone());
    m.escribir(comun)?;
    historia::fijar(g, principal, &h)
}

/// El resultado de `construir` tras borrar la cache: si fallan los dos, el
/// fallo de `construir` (MEN-2 de rust-wasm en la ronda 1) con
/// `cache-subtree=sin-borrar`, para que el de la cache no se pierda (MEN-4
/// de la ronda 2).
fn con_la_cache<T>(h: Result<T, Informe>, cache: Result<(), Informe>) -> Result<T, Informe> {
    match (h, cache) {
        (Err(i), Err(_)) => Err(i.con("cache-subtree", "sin-borrar")),
        (Err(i), Ok(())) => Err(i),
        (Ok(_), Err(c)) => Err(c),
        (Ok(h), Ok(())) => Ok(h),
    }
}

/// Tras `fijar`: si HEAD ya esta en `actualizar/formato-2` en el SHA del
/// marcador (una migracion reanudada que ya cambio), sin switch; si HEAD ya
/// no es el SHA de la base (la persona hizo un commit mientras),
/// `rechazada motivo=head-movido` sin switch; si no, switch a
/// `actualizar/formato-2`. Despues [`crate::estado::montar_bajo`] con el
/// cerrojo de aplicar. Un montaje que no es exito es un fallo, con su
/// informe.
fn cambiar_y_montar(
    g: &Git,
    principal: &Path,
    cerrojo: &Cerrojo,
    m: &Marcador,
) -> Result<(), Informe> {
    let formato2 = RamaPropia::Formato2.nombre();
    let head = git::commit_de(g, principal, NOMBRE, "HEAD")?;
    let ya_cambiada = git::rama_actual(g, principal, NOMBRE)?.as_deref() == Some(formato2)
        && head.is_some()
        && head == m.formato2;
    if ya_cambiada {
        return montar(g, principal, cerrojo);
    }
    if head.as_deref() != Some(m.sha.as_str()) {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "head-movido")
            .con("rama", m.rama.as_str())
            .diagnostico(
                Mensaje::nuevo(&txt::HEAD_MOVIDO)
                    .con("rama", m.rama.as_str())
                    .con("sha", m.sha.as_str()),
            ));
    }
    cambiar(g, principal, formato2)?;
    montar(g, principal, cerrojo)
}

/// [`crate::estado::montar_bajo`]; lo que no es exito es un fallo.
fn montar(g: &Git, principal: &Path, cerrojo: &Cerrojo) -> Result<(), Informe> {
    let i = crate::estado::montar_bajo(g, principal, cerrojo);
    if i.resultado.es_exito() {
        Ok(())
    } else {
        Err(i.renombrado(NOMBRE))
    }
}

/// `git switch` a `rama`, sin crearla desde el remoto.
pub(super) fn cambiar(g: &Git, principal: &Path, rama: &str) -> Result<(), Informe> {
    git::exigir(
        g,
        principal,
        NOMBRE,
        Subcomando::Switch,
        &["-q", "--no-guess", rama],
    )
    .map(|_| ())
}

/// `<comun>/subtree-cache`, la cache que deja `git subtree split`.
fn borrar_cache_subtree(comun: &Path) -> Result<(), Informe> {
    let c = comun.join("subtree-cache");
    crate::escritura::borrar_carpeta(&c).map_err(|e| git::rama::informe_de_fichero(NOMBRE, &c, &e))
}

/// Los dos primeros pasos de [`vuelta_atras`], que tambien da `--deshacer`
/// (TASK-200): quita el worktree de la rama de estado (sin forzar) si `m`
/// la creo, y vuelve a la rama previa de `m` si HEAD esta en
/// `actualizar/formato-2`. Los dos se deducen del repo, no del marcador
/// (TASK-187d). El error lleva el nombre del paso: `worktree` o
/// `rama-previa`.
pub(super) fn desmontar(
    g: &Git,
    principal: &Path,
    m: &Marcador,
) -> Result<(), (&'static str, Informe)> {
    // La rama de estado la acaba de crear `fijar`: un worktree suyo es el
    // del montaje.
    if m.estado.is_some() {
        let estado = RamaPropia::Estado.nombre();
        let wt = git::worktrees(g, principal, NOMBRE).map_err(|i| ("worktree", i))?;
        if let Some(w) = wt.iter().find(|w| w.rama.as_deref() == Some(estado)) {
            git::quitar_en(g, principal, NOMBRE, &w.ruta).map_err(|i| ("worktree", i))?;
        }
    }
    let formato2 = RamaPropia::Formato2.nombre();
    if git::rama_actual(g, principal, NOMBRE)
        .map_err(|i| ("rama-previa", i))?
        .as_deref()
        == Some(formato2)
    {
        cambiar(g, principal, &m.rama).map_err(|i| ("rama-previa", i))?;
    }
    Ok(())
}

/// Deshace lo que dice `m`, en orden: el worktree de la rama de estado (sin
/// forzar) y la vuelta a la rama previa si HEAD esta en
/// `actualizar/formato-2` (los dos se deducen del repo, no del marcador:
/// TASK-187d), las ramas (solo por CAS con los SHA
/// del marcador: una punta que ya no coincide es `rechazada
/// motivo=rama-movida` sin borrar), la linea de `info/exclude` si la anadio,
/// la cache de `git subtree` y la carpeta del marcador, la ultima. Para en el
/// primer paso que falla, con su nombre, y el marcador se queda.
pub(super) fn vuelta_atras(
    g: &Git,
    principal: &Path,
    comun: &Path,
    m: &Marcador,
) -> Result<(), (&'static str, Informe)> {
    desmontar(g, principal, m)?;
    let ramas = [
        (RamaPropia::Estado, m.estado.as_deref()),
        (RamaPropia::Formato2, m.formato2.as_deref()),
    ];
    for (rama, sha) in ramas {
        let Some(sha) = sha else { continue };
        let punta = git::commit_de(
            g,
            principal,
            NOMBRE,
            &format!("refs/heads/{}", rama.nombre()),
        )
        .map_err(|i| ("ramas", i))?;
        match punta {
            None => {}
            Some(p) if p != sha => {
                return Err((
                    "ramas",
                    Informe::nuevo(NOMBRE, Resultado::Rechazada)
                        .con("motivo", "rama-movida")
                        .con("rama", rama.nombre())
                        .diagnostico(
                            Mensaje::nuevo(&txt::RAMA_MOVIDA)
                                .con("rama", rama.nombre())
                                .con("sha", sha),
                        ),
                ));
            }
            Some(_) => git::rama::borrar_propia(g, principal, rama, sha).map_err(|msg| {
                (
                    "ramas",
                    Informe::nuevo(NOMBRE, Resultado::Error)
                        .con("git", "update-ref")
                        .diagnostico(msg),
                )
            })?,
        }
    }
    if m.exclude_tareas {
        git::rama::quitar_exclusion(g, principal, NOMBRE, EXCLUDE_TAREAS)
            .map_err(|i| ("exclude", i))?;
    }
    if m.exclude_worktrees {
        git::rama::quitar_exclusion(g, principal, NOMBRE, EXCLUDE_WORKTREES)
            .map_err(|i| ("exclude", i))?;
    }
    borrar_cache_subtree(comun).map_err(|i| ("subtree-cache", i))?;
    marcador::borrar_carpeta(comun).map_err(|i| ("marcador", i))
}

/// Las acciones que explican un rechazo de [`validar`]: las precondiciones
/// o los huecos que bloquean; ninguna con `plan-distinto`.
pub(super) fn causas<'a>(plan: &'a Plan, rechazo: &Informe) -> Vec<&'a Accion> {
    let es_causa = |a: &&Accion| match rechazo.valor("motivo") {
        Some("precondicion") => a.clase == "precondicion",
        Some("hueco-bloqueante") => a.decision == "hueco-bloqueante",
        _ => false,
    };
    plan.acciones.iter().filter(es_causa).collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::migrar::adopcion::Totales;

    fn plan(acciones: Vec<Accion>) -> Plan {
        Plan {
            acciones,
            ..Plan::default()
        }
    }

    /// El hash va antes que las precondiciones y estas antes que los
    /// huecos; con todo en orden, `Ok`.
    #[test]
    fn orden_de_los_rechazos() {
        let mut p = plan(vec![
            Accion::nueva("tareas/02-en-curso/TASK-001", "precondicion", "bloquea")
                .con("motivo", "tarea-a-medias"),
            Accion::nueva("CLAUDE.md#x", "hecho-a-mano", "hueco-bloqueante"),
        ]);
        p.precondiciones = 1;
        p.hecho_a_mano = Some(Totales {
            huecos_bloqueantes: 1,
            ..Totales::default()
        });
        let h = p.hash();
        let e = validar(&p, &"0".repeat(64)).unwrap_err();
        assert_eq!(e.resultado, Resultado::Rechazada);
        assert_eq!(e.valor("motivo"), Some("plan-distinto"));
        assert_eq!(e.valor("plan"), Some(h.as_str()));
        assert!(causas(&p, &e).is_empty());

        let e = validar(&p, &h).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("precondicion"));
        assert_eq!(e.valor("precondiciones"), Some("1"));
        let c = causas(&p, &e);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].clase, "precondicion");

        p.precondiciones = 0;
        let e = validar(&p, &h).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("hueco-bloqueante"));
        assert_eq!(causas(&p, &e)[0].decision, "hueco-bloqueante");

        p.hecho_a_mano = None;
        let e = validar(&p, &h).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("config-a-declarar"));
        assert!(causas(&p, &e).is_empty());

        p.config_2 = Some(String::new());
        assert!(validar(&p, &h).is_ok());
    }

    use crate::git::prueba::sh;
    use crate::migrar::historia::tests::{preparar, repo_016};

    fn marcador(estado: Option<&str>, formato2: Option<&str>, exclude: bool) -> Marcador {
        Marcador {
            version: marcador::VERSION,
            plan: "a".repeat(64),
            rama: "develop".into(),
            sha: "b".repeat(40),
            exclude_tareas: exclude,
            formato2: formato2.map(str::to_owned),
            estado: estado.map(str::to_owned),
            completa: false,
            exclude_worktrees: false,
        }
    }

    /// C2: una rama que ya no esta en el SHA del marcador no se borra, la
    /// vuelta atras para ahi y el marcador y su carpeta se quedan.
    #[test]
    fn rama_movida_rechaza_sin_borrar() {
        let (d, g) = repo_016("aplicar-rama-movida");
        let (r, base, plan, config_2) = preparar(&d, &g);
        let comun = r.join(".git");
        let h = historia::construir(&g, &r, &base, &plan, &config_2).unwrap();
        historia::fijar(&g, &r, &h).unwrap();
        sh(&d, &r, &["branch", "-f", "actualizar/formato-2", &base]).unwrap();
        let m = marcador(Some(&h.formato2), Some(&h.rama_formato2), false);
        m.escribir(&comun).unwrap();
        let (paso, i) = vuelta_atras(&g, &r, &comun, &m).unwrap_err();
        assert_eq!(paso, "ramas");
        assert_eq!(i.valor("motivo"), Some("rama-movida"));
        assert_eq!(i.valor("rama"), Some("actualizar/formato-2"));
        assert_eq!(
            sh(&d, &r, &["rev-parse", "refs/heads/actualizar/formato-2"]).unwrap(),
            base
        );
        assert_eq!(marcador::leer(&comun).unwrap(), Some(m));
    }

    /// MEN-4 de la ronda 2: con los dos fallos gana el de `construir` y dice
    /// que la cache no se borro; con uno solo, ese.
    #[test]
    fn fallo_de_construir_antes_que_la_cache() {
        let construir =
            || Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "no-convertible");
        let cache = || Informe::nuevo(NOMBRE, Resultado::Error).con("ruta", "c");
        let i = con_la_cache::<()>(Err(construir()), Err(cache())).unwrap_err();
        assert_eq!(i.valor("motivo"), Some("no-convertible"));
        assert_eq!(i.valor("cache-subtree"), Some("sin-borrar"));
        let i = con_la_cache::<()>(Err(construir()), Ok(())).unwrap_err();
        assert_eq!(i.valor("cache-subtree"), None);
        let i = con_la_cache(Ok(1), Err(cache())).unwrap_err();
        assert_eq!(i.valor("ruta"), Some("c"));
        assert_eq!(con_la_cache(Ok(1), Ok(())).unwrap(), 1);
    }

    /// IMP-2 y MEN-1 de la ronda 1: con un fallo y la vuelta atras parada,
    /// el informe es el del fallo con el paso, la causa de la parada y el
    /// marcador, y el diagnostico dice los dos errores y que deshacer; sin
    /// `motivo` en la parada, la causa es su subcomando de git.
    #[test]
    fn parada_con_su_causa() {
        let comun = Path::new("c");
        let texto = |m: &Mensaje| {
            Informe::nuevo(NOMBRE, Resultado::Error)
                .diagnostico(m.clone())
                .diagnostico_en(crate::i18n::Idioma::Es)
                .unwrap()
        };
        let original = Mensaje::nuevo(&txt::CONFIG_A_DECLARAR);
        let movida = Mensaje::nuevo(&txt::RAMA_MOVIDA)
            .con("rama", "x")
            .con("sha", "y");
        let fallo = Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(original.clone());
        let v = Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "rama-movida")
            .diagnostico(movida.clone());
        let i = parada(fallo.clone(), "ramas", v, comun);
        assert_eq!(i.resultado, Resultado::Error);
        assert_eq!(i.valor("vuelta-atras"), Some("parada"));
        assert_eq!(i.valor("paso"), Some("ramas"));
        assert_eq!(i.valor("causa"), Some("rama-movida"));
        let ruta = marcador::ruta(comun).display().to_string();
        assert_eq!(i.valor("marcador"), Some(ruta.as_str()));
        let d = i.diagnostico_en(crate::i18n::Idioma::Es).unwrap();
        for trozo in [texto(&original), texto(&movida), texto(&a_mano(&ruta))] {
            assert!(d.contains(&trozo), "{trozo}: {d}");
        }
        let sin_motivo = Informe::nuevo(NOMBRE, Resultado::Error).con("git", "update-ref");
        let i = parada(fallo, "ramas", sin_motivo, comun);
        assert_eq!(i.valor("causa"), Some("update-ref"));
    }

    /// C2: la linea `/tareas/` de `info/exclude` se quita solo si el marcador
    /// dice que la anadio; el resto del fichero queda igual.
    #[test]
    fn exclude_solo_si_la_anadio() {
        let (d, g) = repo_016("aplicar-exclude");
        let r = d.join("repo");
        let comun = r.join(".git");
        let exclude = comun.join("info").join("exclude");
        for (anadio, queda) in [(false, "a\n/tareas/\nb"), (true, "a\nb")] {
            std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
            std::fs::write(&exclude, "a\n/tareas/\nb").unwrap();
            let m = marcador(None, None, anadio);
            m.escribir(&comun).unwrap();
            vuelta_atras(&g, &r, &comun, &m).unwrap();
            assert_eq!(std::fs::read_to_string(&exclude).unwrap(), queda);
            assert_eq!(marcador::leer(&comun).unwrap(), None);
            assert!(!marcador::ruta(&comun).parent().unwrap().exists());
        }
    }

    /// TASK-228: la linea de worktrees de `info/exclude` se quita solo si el
    /// marcador dice que el montaje la anadio.
    #[test]
    fn exclude_de_worktrees_solo_si_la_anadio() {
        let (d, g) = repo_016("aplicar-exclude-wt");
        let r = d.join("repo");
        let comun = r.join(".git");
        let exclude = comun.join("info").join("exclude");
        let inicial = "a\n/.taskcodetwo/worktrees/\n/tareas/\nb";
        for (anadio, queda) in [(false, "a\n/.taskcodetwo/worktrees/\nb"), (true, "a\nb")] {
            std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
            std::fs::write(&exclude, inicial).unwrap();
            let mut m = marcador(None, None, true);
            m.exclude_worktrees = anadio;
            m.escribir(&comun).unwrap();
            vuelta_atras(&g, &r, &comun, &m).unwrap();
            assert_eq!(std::fs::read_to_string(&exclude).unwrap(), queda);
        }
    }

    type Montado = (
        crate::git::prueba::Carpeta,
        Git,
        std::path::PathBuf,
        Marcador,
        Cerrojo,
        String,
    );

    fn tomar(comun: &Path) -> Cerrojo {
        Cerrojo::tomar(comun, std::time::Duration::ZERO).unwrap()
    }

    fn rama(d: &Path, r: &Path) -> String {
        sh(d, r, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap()
    }

    /// Un repo de la 0.16 hasta `fijar`, con el cerrojo tomado, y sus refs
    /// de antes.
    fn fijado(nombre: &str) -> Montado {
        let (d, g) = repo_016(nombre);
        let (r, base, plan, config_2) = preparar(&d, &g);
        let comun = r.join(".git");
        let antes = sh(&d, &r, &["for-each-ref"]).unwrap();
        let c = tomar(&comun);
        let mut m = marcador(None, None, true);
        m.sha = base.clone();
        hasta_fijar(&g, &r, &comun, &plan, &base, &config_2, &mut m).unwrap();
        (d, g, r, m, c, antes)
    }

    /// C1: un commit en la rama de la persona tras simular hace que HEAD ya
    /// no sea el SHA del marcador: `head-movido` sin switch, la vuelta atras
    /// hecha y la rama de la persona con su commit.
    #[test]
    fn head_movido_aborta_sin_switch() {
        let (d, g) = repo_016("aplicar-head-movido");
        let (r, base, mut plan, config_2) = preparar(&d, &g);
        plan.base = Some(base);
        plan.config_2 = Some(config_2);
        sh(&d, &r, &["commit", "-q", "--allow-empty", "-m", "otro"]).unwrap();
        let nuevo = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
        let antes = sh(&d, &r, &["for-each-ref"]).unwrap();
        let comun = r.join(".git");
        let c = tomar(&comun);
        let e = ejecutar(&g, &r, &comun, &c, &plan).unwrap_err();
        assert_eq!(e.resultado, Resultado::Rechazada);
        assert_eq!(e.valor("motivo"), Some("head-movido"));
        assert_eq!(e.valor("vuelta-atras"), Some("hecha"));
        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
        assert_eq!(rama(&d, &r), "develop");
        assert_eq!(sh(&d, &r, &["rev-parse", "HEAD"]).unwrap(), nuevo);
        assert_eq!(marcador::leer(&comun).unwrap(), None);
    }

    /// C2 y C3: con el cerrojo de aplicar tomado, switch a
    /// `actualizar/formato-2` y `tareas/` montada como worktree de la rama de
    /// estado; la vuelta atras quita el worktree, vuelve a `develop` y deja
    /// las refs y el arbol como estaban.
    #[test]
    fn switch_y_montaje_con_el_cerrojo_tomado() {
        let (d, g, r, m, c, antes) = fijado("aplicar-montaje");
        cambiar_y_montar(&g, &r, &c, &m).unwrap();
        assert_eq!(rama(&d, &r), RamaPropia::Formato2.nombre());
        let wt = git::worktrees(&g, &r, NOMBRE).unwrap();
        assert!(
            wt.iter()
                .any(|w| w.rama.as_deref() == Some(RamaPropia::Estado.nombre())
                    && git::misma_ruta(&w.ruta, &r.join("tareas"))),
            "{wt:?}"
        );
        vuelta_atras(&g, &r, &r.join(".git"), &m).unwrap();
        assert_eq!(rama(&d, &r), "develop");
        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
        assert_eq!(git::worktrees(&g, &r, NOMBRE).unwrap().len(), 1);
    }

    /// C2: un montaje que no es exito (`tareas/` ocupada por un fichero sin
    /// versionar) es un fallo con su motivo; la vuelta atras vuelve igual.
    #[test]
    fn montaje_que_no_es_exito_es_fallo() {
        let (d, g, r, m, c, antes) = fijado("aplicar-montaje-ocupada");
        std::fs::write(r.join("tareas").join("suelto.txt"), "x").unwrap();
        let e = cambiar_y_montar(&g, &r, &c, &m).unwrap_err();
        assert_eq!(e.valor("motivo"), Some("tareas-ocupada"));
        vuelta_atras(&g, &r, &r.join(".git"), &m).unwrap();
        assert_eq!(rama(&d, &r), "develop");
        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
    }

    /// C3: un worktree bloqueado no se quita a la fuerza: la vuelta atras se
    /// para en `worktree` y el marcador se queda.
    #[test]
    fn worktree_bloqueado_para_sin_forzar() {
        let (d, g, r, m, c, _) = fijado("aplicar-worktree-bloqueado");
        cambiar_y_montar(&g, &r, &c, &m).unwrap();
        sh(&d, &r, &["worktree", "lock", "tareas"]).unwrap();
        let comun = r.join(".git");
        let (paso, _) = vuelta_atras(&g, &r, &comun, &m).unwrap_err();
        assert_eq!(paso, "worktree");
        assert!(r.join("tareas").join(".git").exists());
        assert_eq!(marcador::leer(&comun).unwrap(), Some(m));
    }
    fn reanudable(g: &Git, r: &Path, m: &Marcador) -> Historia {
        match clasificar(g, r, m.clone()).unwrap() {
            Previo::Reanudable(otro, h) => {
                assert_eq!(&otro, m);
                h
            }
            p => panic!("{p:?}"),
        }
    }

    /// Un remoto bare vacio `<d>/remoto.git` como `origin` de `r`.
    fn con_bare(d: &Path, r: &Path) -> std::path::PathBuf {
        let bare = d.join("remoto.git");
        sh(
            d,
            d,
            &["init", "-q", "--bare", "-b", "develop", "remoto.git"],
        )
        .unwrap();
        sh(d, r, &["remote", "add", "origin", bare.to_str().unwrap()]).unwrap();
        bare
    }

    /// Las refs `refs/heads/...` de `bare` con su SHA.
    fn refs_de(d: &Path, bare: &Path) -> String {
        sh(
            d,
            bare,
            &["for-each-ref", "--format=%(refname) %(objectname)"],
        )
        .unwrap()
    }

    /// C1: una migracion cortada tras `fijar` (HEAD aun en `develop`) o
    /// tras el switch y el montaje es reanudable; reanudar no llama a
    /// `git subtree` (no vuelve a construir), no crea otra historia (las
    /// ramas siguen en los SHA del marcador) y publica esas dos (TASK-199):
    /// `esperando motivo=pr`, HEAD en `actualizar/formato-2` y el marcador
    /// `completa`.
    #[test]
    fn reanuda_sin_construir_ni_duplicar() {
        for (nombre, montada) in [
            ("aplicar-reanuda", false),
            ("aplicar-reanuda-montada", true),
        ] {
            let (d, g, r, m, c, _) = fijado(nombre);
            let bare = con_bare(&d, &r);
            if montada {
                cambiar_y_montar(&g, &r, &c, &m).unwrap();
            }
            let comun = r.join(".git");
            let g2 = Git::nuevo().con_entorno(crate::git::prueba::entorno(&d));
            let h = reanudable(&g2, &r, &m);
            assert_eq!(Some(&h.formato2), m.estado.as_ref());
            assert_eq!(Some(&h.rama_formato2), m.formato2.as_ref());
            historia::fijar(&g2, &r, &h).unwrap();
            assert_eq!(
                sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap(),
                h.formato2
            );
            let i = reanudar(&g2, &r, &comun, &c, &m, &h).unwrap();
            assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
            assert_eq!(i.valor("motivo"), Some("pr"));
            assert!(
                g2.registro().iter().all(|l| !l.contains("subtree")),
                "{:?}",
                g2.registro()
            );
            assert_eq!(rama(&d, &r), RamaPropia::Formato2.nombre());
            assert_eq!(
                refs_de(&d, &bare),
                format!(
                    "refs/heads/actualizar/formato-2 {}\nrefs/heads/taskcodetwo/tareas {}",
                    h.rama_formato2, h.formato2
                )
            );
            assert!(marcador::leer(&comun).unwrap().unwrap().completa);
        }
    }

    /// C1: un marcador sin los SHA (se corto dentro de `construir`), uno con
    /// una base que no es la de su historia o con una rama movida no es
    /// reanudable: se deshace al entrar y sale `no-reanudable`.
    #[test]
    fn no_reanudable_deshace_al_entrar() {
        let (d, g) = repo_016("aplicar-no-reanudable");
        let r = d.join("repo");
        let comun = r.join(".git");
        let antes = sh(&d, &r, &["for-each-ref"]).unwrap();
        let m = marcador(None, None, false);
        m.escribir(&comun).unwrap();
        std::fs::create_dir_all(comun.join("subtree-cache")).unwrap();
        assert!(matches!(
            clasificar(&g, &r, m.clone()).unwrap(),
            Previo::NoReanudable(_)
        ));
        let i = deshacer_no_reanudable(&g, &r, &comun, &m);
        assert_eq!(i.resultado, Resultado::Rechazada);
        assert_eq!(i.valor("motivo"), Some("no-reanudable"));
        assert_eq!(i.valor("vuelta-atras"), Some("hecha"));
        assert!(!comun.join("subtree-cache").exists());
        assert_eq!(marcador::leer(&comun).unwrap(), None);
        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);

        let (d, g, r, mut m, _c, antes) = fijado("aplicar-no-reanudable-base");
        let comun = r.join(".git");
        m.sha = sh(&d, &r, &["rev-parse", "HEAD^"]).unwrap();
        assert!(matches!(
            clasificar(&g, &r, m.clone()).unwrap(),
            Previo::NoReanudable(_)
        ));
        let i = deshacer_no_reanudable(&g, &r, &comun, &m);
        assert_eq!(i.valor("vuelta-atras"), Some("hecha"));
        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);

        let (d, g, r, m, _c, _) = fijado("aplicar-no-reanudable-movida");
        sh(&d, &r, &["branch", "-f", "actualizar/formato-2", &m.sha]).unwrap();
        assert!(matches!(
            clasificar(&g, &r, m.clone()).unwrap(),
            Previo::NoReanudable(_)
        ));
        let i = deshacer_no_reanudable(&g, &r, &r.join(".git"), &m);
        assert_eq!(i.valor("motivo"), Some("no-reanudable"));
        assert_eq!(i.valor("vuelta-atras"), Some("parada"));
        assert_eq!(i.valor("paso"), Some("ramas"));
    }

    /// C1: un marcador que dice `completa` es de una migracion terminada,
    /// tenga o no los SHA y cuadre o no.
    #[test]
    fn terminada_no_se_deshace() {
        let (d, g) = repo_016("aplicar-terminada");
        let mut m = marcador(None, None, false);
        m.completa = true;
        let r = d.join("repo");
        assert!(matches!(
            clasificar(&g, &r, m).unwrap(),
            Previo::Terminada(_)
        ));
    }

    /// C2 de TASK-199: una migracion terminada con solo la rama de estado
    /// publicada (corte entre los dos push) publica `actualizar/formato-2`
    /// con el SHA del marcador, aunque la rama local se haya movido, sin
    /// tocar refs locales ni el marcador: `esperando motivo=pr reintento=si`.
    /// La siguiente llamada ya no publica nada: `sin-cambios
    /// motivo=terminada`.
    #[test]
    fn terminada_reintenta_el_push_que_falta() {
        let (d, g, r, mut m, _c, _) = fijado("aplicar-reintenta");
        let comun = r.join(".git");
        let bare = con_bare(&d, &r);
        m.completa = true;
        m.escribir(&comun).unwrap();
        let estado = m.estado.clone().unwrap();
        let formato2 = m.formato2.clone().unwrap();
        sh(
            &d,
            &r,
            &[
                "push",
                "-q",
                "origin",
                &format!("{estado}:refs/heads/taskcodetwo/tareas"),
            ],
        )
        .unwrap();
        sh(&d, &r, &["branch", "-f", "actualizar/formato-2", &m.sha]).unwrap();
        let locales = sh(&d, &r, &["for-each-ref", "refs/heads"]).unwrap();
        let previo = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();

        let i = reintentar(&g, &r, &comun, &m);
        assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
        assert_eq!(i.valor("motivo"), Some("pr"));
        assert_eq!(i.valor("reintento"), Some("si"));
        assert_eq!(
            refs_de(&d, &bare),
            format!(
                "refs/heads/actualizar/formato-2 {formato2}\nrefs/heads/taskcodetwo/tareas {estado}"
            )
        );
        assert_eq!(
            sh(&d, &r, &["for-each-ref", "refs/heads"]).unwrap(),
            locales
        );
        assert_eq!(
            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
            previo
        );

        let i = reintentar(&g, &r, &comun, &m);
        assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
        assert_eq!(i.valor("motivo"), Some("terminada"));
        assert_eq!(i.valor("reintento"), None);
    }

    /// C2: una base con un submodulo llega al montaje con el gitlink en
    /// `actualizar/formato-2` y la vuelta atras deja el repo limpio.
    #[test]
    fn submodulo_conserva_el_gitlink() {
        use crate::migrar::historia::tests::{GITLINK, con_submodulo};
        let (d, g) = repo_016("aplicar-submodulo");
        con_submodulo(&d, &d.join("repo"));
        let (r, base, plan, config_2) = preparar(&d, &g);
        assert_eq!(plan.precondiciones, 0, "{plan:?}");
        let comun = r.join(".git");
        let antes = sh(&d, &r, &["for-each-ref"]).unwrap();
        let c = tomar(&comun);
        let mut m = marcador(None, None, true);
        m.sha = base.clone();
        hasta_fijar(&g, &r, &comun, &plan, &base, &config_2, &mut m).unwrap();
        cambiar_y_montar(&g, &r, &c, &m).unwrap();
        assert_eq!(rama(&d, &r), RamaPropia::Formato2.nombre());
        assert!(
            sh(&d, &r, &["ls-tree", "actualizar/formato-2", "vendor/sub"])
                .unwrap()
                .starts_with(&format!("160000 commit {GITLINK}"))
        );
        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
        vuelta_atras(&g, &r, &comun, &m).unwrap();
        assert_eq!(rama(&d, &r), "develop");
        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
    }
}
