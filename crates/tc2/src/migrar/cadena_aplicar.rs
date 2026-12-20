//! Aplicar y deshacer la cadena de formatos 2.x (TASK-227, F9-3 parte b):
//! `tc2 actualizar --plan <hash>` sobre un proyecto 2.x de un formato anterior
//! y `tc2 actualizar --deshacer` antes del merge.
//!
//! La config vive en la rama de codigo, no en la de estado: la cadena escribe
//! UN commit de codigo (el mismo arbol de `HEAD` con la config convertida) en
//! la rama local [`RAMA_CADENA`] y cambia a ella. No toca la rama de estado ni
//! `tareas/`, no escribe el marcador de la 0.16 (un marcador de cadena en
//! `actualizar/previo.json` lo leeria [`super::aplicar::clasificar`] como una
//! migracion a medias) y **no publica**: la persona abre el PR como con
//! cualquier cambio de codigo. El estado de la cadena son los trailers de su
//! propio commit ([`Rastro`]).
//!
//! Todo o nada: la config final se compone en memoria al planificar
//! ([`super::cadena::Cadena::convertir`]), asi que aqui solo hay un commit, una
//! rama y un `switch`; si el `switch` falla, la rama se borra con el SHA que
//! se creo (vuelta atras) y si eso tambien falla se dice que hacer a mano.

use std::path::Path;

use super::aplicar;
use super::{NOMBRE, Plan, PlanCadena, arbol_sucio};
use crate::contrato::{Informe, Resultado};
use crate::git::estado as ge;
use crate::git::{self, Cambio, Git, RamaPropia, Subcomando};
use crate::huella::RAMA_CADENA;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;

/// Los trailers del commit de la cadena: de que commit sale, a que rama
/// volver y con que plan se aplico.
const DESDE: &str = "Actualizado-desde";
const PREVIA: &str = "Rama-previa";
const PLAN: &str = "Plan";
/// El sha256 de la config que escribio tc2: lo que `--deshacer` compara con
/// la de la punta (un `--amend` que retoca la config no se pierde, H5 de la
/// revision 2).
const CONFIG: &str = "Config-sha256";

/// El mensaje del commit de la cadena `c` aplicada sobre `base`, estando
/// `previa` sacada, con el plan `hash`.
fn mensaje(c: &PlanCadena, base: &str, previa: &str, hash: &str) -> String {
    format!(
        "taskcodetwo: formato {} a {}\n\n{DESDE}: {base}\n{PREVIA}: {previa}\n{PLAN}: {hash}\n{CONFIG}: {}\n",
        c.desde,
        c.hasta,
        distribucion::sha256::hex(c.config.as_bytes())
    )
}

/// El valor del trailer `clave` de `mensaje`, si esta.
fn trailer_de<'a>(mensaje: &'a str, clave: &str) -> Option<&'a str> {
    mensaje
        .lines()
        .find_map(|l| l.strip_prefix(clave)?.strip_prefix(':'))
        .map(str::trim)
}

fn rechazada(motivo: &str, texto: Mensaje) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", motivo)
        .diagnostico(texto)
}

fn ref_de_rama(rama: &str) -> String {
    format!("refs/heads/{rama}")
}

/// Si existe la rama de la cadena.
pub(super) fn hay_cadena(g: &Git, principal: &Path) -> Result<bool, Informe> {
    Ok(git::commit_de(g, principal, NOMBRE, &ref_de_rama(RAMA_CADENA))?.is_some())
}

/// Aplica el plan de cadena `plan` (ya validado: hash, precondiciones) con
/// el cerrojo del clon tomado: commit, rama, `switch`. `Ok` es
/// `ok desde=<n> hasta=<m> rama=actualizar/cadena plan=<hash>`.
pub(super) fn ejecutar(
    g: &Git,
    principal: &Path,
    plan: &Plan,
    c: &PlanCadena,
) -> Result<Informe, Informe> {
    let Some(base) = plan.base.as_deref() else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "sin-commit"));
    };
    let Some(previa) = git::rama_actual(g, principal, NOMBRE)? else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "head-desacoplado"));
    };
    // Una rama que ya esta (un corte entre `branch` y `switch`, o ajena) no
    // se adopta: `--deshacer` la limpia y se vuelve a aplicar.
    if hay_cadena(g, principal)? {
        return Err(rechazada(
            "rama-cadena-previa",
            Mensaje::nuevo(&txt::CADENA_RAMA_PREVIA).con("rama", RAMA_CADENA),
        )
        .con("plan", plan.hash()));
    }
    let entradas = ge::entradas_de_arbol(g, principal, NOMBRE, base)?;
    let commit = ge::construir_commit_de_entradas(
        g,
        principal,
        NOMBRE,
        Some(base),
        &entradas,
        &[Cambio::nuevo(crate::config::RUTA, c.config.clone())],
        &mensaje(c, base, &previa, &plan.hash()),
    )?;
    // Sin `-f`: si la rama aparecio entretanto, `branch` falla.
    git::exigir(
        g,
        principal,
        NOMBRE,
        Subcomando::Branch,
        &[RAMA_CADENA, &commit],
    )?;
    if let Err(i) = aplicar::cambiar(g, principal, RAMA_CADENA) {
        return Err(vuelta_atras(g, principal, &commit, i));
    }
    Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("desde", c.desde.to_string())
        .con("hasta", c.hasta.to_string())
        .con("rama", RAMA_CADENA)
        .con("plan", plan.hash())
        .diagnostico(
            Mensaje::nuevo(&txt::CADENA_APLICADA)
                .con("desde", c.desde.to_string())
                .con("hasta", c.hasta.to_string())
                .con("rama", RAMA_CADENA)
                .con_mensaje(
                    "abrir",
                    Mensaje::nuevo(&txt::ABRIR_PR)
                        .con("rama", RAMA_CADENA)
                        .con("base", previa),
                ),
        ))
}

/// El `switch` fallo con `i`: se borra la rama que se creo en `commit` (solo
/// si sigue ahi). `vuelta-atras=hecha`, o `vuelta-atras=parada` si el borrado
/// tambien falla.
fn vuelta_atras(g: &Git, principal: &Path, commit: &str, i: Informe) -> Informe {
    // La vuelta atras se para en `paso` con `resto` que hacer a mano.
    let parada = |i: Informe, paso: &str, resto: Mensaje| {
        let diag = match &i.diagnostico {
            Some(d) => Mensaje::nuevo(&txt::TRAS_EL_FALLO)
                .con_mensaje("fallo", d.clone())
                .con_mensaje("resto", resto),
            None => resto,
        };
        i.con("vuelta-atras", "parada")
            .con("paso", paso)
            .diagnostico(diag)
    };
    match git::rama::borrar_propia(g, principal, RamaPropia::Cadena, commit) {
        Err(error) => {
            let resto = Mensaje::nuevo(&txt::CADENA_VUELTA_PARADA)
                .con("rama", RAMA_CADENA)
                .con("sha", commit)
                .con_mensaje("error", error);
            parada(i, "rama", resto)
        }
        // H3 de la revision 1: un `switch` que falla a mitad (p. ej. un
        // filtro `smudge`) puede dejar el arbol tocado: no es `hecha`. El
        // arbol estaba limpio (precondicion), asi que lo que haya es suyo.
        Ok(()) if !matches!(arbol_sucio(g, principal), Ok(0)) => {
            let resto = Mensaje::nuevo(&txt::CADENA_ARBOL_TOCADO)
                .con("rama", RAMA_CADENA)
                .con("ruta", crate::config::RUTA);
            parada(i, "arbol", resto)
        }
        Ok(()) => i.con("vuelta-atras", "hecha"),
    }
}

/// Deshace la cadena aplicada, con el cerrojo del clon tomado y sin
/// marcador de la 0.16, **solo antes del merge**: arbol limpio; la punta de
/// [`RAMA_CADENA`] lleva los tres trailers y su padre es `Actualizado-desde`
/// (`cadena-con-cambios` si no); no esta ya en la rama previa ni en
/// `origin/develop` (`cadena-mergeada`); ningun otro worktree la tiene
/// sacada (`rama-en-uso`). Entonces vuelve a la rama previa si `HEAD` esta
/// en la cadena y la borra con su SHA. Sale `ok deshecha=si rama=<previa>`.
pub(super) fn deshacer(g: &Git, principal: &Path) -> Result<Informe, Informe> {
    let Some(punta) = git::commit_de(g, principal, NOMBRE, &ref_de_rama(RAMA_CADENA))? else {
        return Err(Informe::nuevo(NOMBRE, Resultado::SinCambios).con("deshecha", "no"));
    };
    let sucio = arbol_sucio(g, principal)?;
    if sucio > 0 {
        return Err(rechazada(
            "arbol-sucio",
            Mensaje::nuevo(&txt::CADENA_ARBOL_SUCIO).con("n", sucio.to_string()),
        ));
    }
    let con_cambios = || {
        rechazada(
            "cadena-con-cambios",
            Mensaje::nuevo(&txt::CADENA_CON_CAMBIOS).con("rama", RAMA_CADENA),
        )
    };
    let texto = ge::mensaje_de(g, principal, NOMBRE, &punta)?;
    let (Some(desde), Some(previa), Some(_), Some(sha)) = (
        trailer_de(&texto, DESDE),
        trailer_de(&texto, PREVIA),
        trailer_de(&texto, PLAN),
        trailer_de(&texto, CONFIG),
    ) else {
        return Err(con_cambios());
    };
    let padre = git::commit_de(g, principal, NOMBRE, &format!("{punta}^"))?;
    if padre.as_deref() != Some(desde) {
        return Err(con_cambios());
    }
    // Un `commit --amend` conserva padre y trailers: lo que no se puede
    // perder es el contenido, que ha de ser solo la config (H1 de la
    // revision 1).
    let cambia = git::ficheros_de_rama(g, principal, NOMBRE, desde, &punta)?;
    if !cambia.iter().eq([crate::config::RUTA]) {
        return Err(con_cambios());
    }
    // ... y la config, la que escribio tc2 (H5 de la revision 2).
    let config = ge::leer_blobs(g, principal, NOMBRE, &punta, &[crate::config::RUTA])?
        .pop()
        .flatten();
    if config
        .map(|c| distribucion::sha256::hex(c.as_bytes()))
        .as_deref()
        != Some(sha)
    {
        return Err(con_cambios());
    }
    // Mergeada en la rama previa o en `origin/develop`: ya es historia
    // compartida y se revierte por PR.
    for destino in [
        ref_de_rama(previa),
        format!("refs/remotes/{}", crate::config::BASE),
    ] {
        if git::commit_de(g, principal, NOMBRE, &destino)?.is_some()
            && git::es_ancestro(g, principal, NOMBRE, &punta, &destino)?
        {
            return Err(rechazada(
                "cadena-mergeada",
                Mensaje::nuevo(&txt::CADENA_MERGEADA)
                    .con("rama", RAMA_CADENA)
                    .con("en", destino),
            ));
        }
    }
    // `update-ref -d` no mira los worktrees: sacada en otro, quedaria un
    // `HEAD` colgado.
    if let Some(w) = git::worktrees(g, principal, NOMBRE)?
        .into_iter()
        .find(|w| w.rama.as_deref() == Some(RAMA_CADENA) && !git::misma_ruta(&w.ruta, principal))
    {
        return Err(rechazada(
            "rama-en-uso",
            Mensaje::nuevo(&txt::CADENA_RAMA_EN_USO)
                .con("rama", RAMA_CADENA)
                .con("ruta", w.ruta.display().to_string()),
        ));
    }
    if git::rama_actual(g, principal, NOMBRE)?.as_deref() == Some(RAMA_CADENA) {
        if git::commit_de(g, principal, NOMBRE, &ref_de_rama(previa))?.is_none() {
            return Err(rechazada(
                "rama-previa-ausente",
                Mensaje::nuevo(&txt::CADENA_SIN_PREVIA)
                    .con("previa", previa)
                    .con("rama", RAMA_CADENA),
            ));
        }
        aplicar::cambiar(g, principal, previa)?;
    }
    git::rama::borrar_propia(g, principal, RamaPropia::Cadena, &punta).map_err(|msg| {
        Informe::nuevo(NOMBRE, Resultado::Error)
            .con("git", "update-ref")
            .diagnostico(msg)
    })?;
    Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("deshecha", "si")
        .con("rama", previa))
}
