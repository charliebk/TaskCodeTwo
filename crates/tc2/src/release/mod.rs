//! `tc2 release [--json] vX.Y.Z` (F7-3, TASK-056b): abre el PR
//! `develop` -> `main` con las notas, lo mergea por la plataforma con las
//! puertas de `main` y pone el tag anotado sobre el merge. Repetirla
//! converge.
//!
//! 1. Lo de ahora del remoto ([`git::traer`]). Un argumento que no es
//!    `vX.Y.Z` ([`git::es_tag_de_release`]) es `uso`, sin red.
//! 2. El tag ya existe sobre un merge del primer padre de `origin/main`
//!    ([`git::es_merge_del_primer_padre`]; no basta un ancestro cualquiera,
//!    como la punta de `develop`) y `develop` no trae nada nuevo desde el:
//!    [`git::tag_anotado`] sobre su propio commit (`sin-cambios`, o lo
//!    publica si faltaba), sin conectar.
//! 3. La version tiene que ser mayor que el ultimo tag de `origin/main`
//!    ([`distribucion::comparar`]; si no, `rechazada motivo=version-no-mayor`)
//!    y `develop` tiene que traer merges nuevos desde el
//!    ([`git::notas_release`]; si no, `rechazada motivo=nada-que-publicar`).
//! 4. Con `origin/develop` ya en `origin/main`, solo falta el tag: lo pone
//!    solo una persona (`rechazada motivo=requiere-persona`), sin
//!    plataforma, sobre el merge cuyo segundo padre es `origin/develop`.
//!    Si no, el merge del PR `develop` -> `main` de
//!    [`terminar::integrar_pr`]; sin PR, lo abre con las notas (idempotente)
//!    y sale `esperando pr=<n>`.
//! 5. Con el merge hecho, el tag sobre el merge de `origin/main` cuyo
//!    segundo padre es lo mergeado ([`git::merge_con_segundo_padre`]; sin
//!    el, `rechazada motivo=merge-no-encontrado`, nunca la punta a ciegas),
//!    con las notas como mensaje.
//!
//! Linea: `release ok tag=vX.Y.Z commit=<c> [pr=<n>] notas=<k>`.

use std::cmp::Ordering;
use std::path::Path;

use crate::contrato::{Informe, Resultado};
use crate::estado::{Fallo, como_orden};
use crate::git::{self, Git, Paso};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::release as txt;
use crate::identidad::Quien;
use crate::plataforma::Plataforma;
use crate::{revision, terminar};

/// Nombre de la orden.
pub const NOMBRE: &str = "release";

/// Rama de la que sale la release.
const DEVELOP: &str = "develop";

/// Rama en la que se publica.
const MAIN: &str = "main";

/// `release vX.Y.Z` (sin `--json`, que quita `lib.rs`).
pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
    let uso = |motivo: &str| {
        Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", motivo)
            .diagnostico(&txt::USO_RELEASE)
    };
    match args {
        [tag] if git::es_tag_de_release(tag) => release_en(e, tag),
        [_] => uso("version-invalida"),
        [] => uso("sin-version"),
        _ => uso("argumentos-de-mas"),
    }
}

/// `release` de `tag` (ya validado) en el repo de `e`.
pub fn release_en(e: &revision::Entorno<'_>, tag: &str) -> Informe {
    let i = match paso(e, tag) {
        Ok(i) | Err(i) => i,
    };
    como_orden(i, NOMBRE, "tag", tag)
}

fn paso(e: &revision::Entorno<'_>, tag: &str) -> Result<Informe, Informe> {
    let g = e.base.git;
    let principal = git::traer(g, e.base.dir, NOMBRE)?;
    let p = principal.as_path();
    let (main, develop) = (git::en_origin(MAIN), git::en_origin(DEVELOP));
    // 2. Ya publicada sobre un merge de `main` y sin nada nuevo en `develop`:
    // converge sin conectar.
    let propio = format!("refs/tags/{tag}");
    if let Some(c) = git::commit_de(g, p, NOMBRE, &propio)?
        && git::es_merge_del_primer_padre(g, p, NOMBRE, &main, &c)?
        && git::notas_release(g, p, NOMBRE, Some(tag), &develop)?.is_empty()
    {
        return Ok(git::tag_anotado(g, p, tag, tag, &c, e.esperas));
    }
    // 3. Version mayor que la ultima y algo que publicar.
    let ultimo = git::ultimo_tag(g, p, NOMBRE, &main)?;
    if let Some(u) = &ultimo {
        let version = |t: &str| t.trim_start_matches('v').to_owned();
        if distribucion::comparar(&version(tag), &version(u)) != Some(Ordering::Greater) {
            return Err(Fallo::rechazada(
                "version-no-mayor",
                Mensaje::nuevo(&txt::VERSION_NO_MAYOR)
                    .con("tag", tag)
                    .con("ultimo", u.as_str()),
            )
            .informe(NOMBRE)
            .con("ultimo", u.as_str()));
        }
    }
    let notas = git::notas_release(g, p, NOMBRE, ultimo.as_deref(), &develop)?;
    if notas.is_empty() {
        let desde = ultimo.clone().unwrap_or_else(|| MAIN.to_owned());
        return Err(Fallo::rechazada(
            "nada-que-publicar",
            Mensaje::nuevo(&txt::NADA_QUE_PUBLICAR)
                .con("tag", tag)
                .con("desde", desde),
        )
        .informe(NOMBRE));
    }
    // 4. El merge (o el que ya estaba hecho) y lo que se mergeo.
    let (padre, pr) = if git::es_ancestro(g, p, NOMBRE, &develop, &main)? {
        if !matches!((e.base.quien)()?, Quien::Persona(_)) {
            return Err(Fallo::rechazada(
                "requiere-persona",
                Mensaje::nuevo(&txt::REQUIERE_PERSONA).con("tag", tag),
            )
            .informe(NOMBRE));
        }
        (develop, None)
    } else {
        let titulo = format!("Release {tag}");
        let cuerpo = notas.join("\n");
        let sin_pr = |pl: &dyn Plataforma| Err(abrir(pl, tag, &titulo, &cuerpo));
        let ramas = (DEVELOP, MAIN);
        // `sin_pr` nunca da `Ok`: sin PR mergeado no hay release que seguir.
        let Some(pr) = terminar::integrar_pr(e, p, NOMBRE, ramas, sin_pr)? else {
            return Err(Informe::nuevo(NOMBRE, Resultado::Error));
        };
        git::traer(g, p, NOMBRE)?;
        (pr.sha, Some(pr.numero))
    };
    // 5. El tag sobre el merge de `main` cuyo segundo padre es lo mergeado.
    let con_pr = |i: Informe| match pr {
        Some(n) => i.con("pr", n.to_string()),
        None => i,
    };
    let (t, k) = poner_tag(g, p, (tag, &padre), ultimo.as_deref(), e.esperas).map_err(con_pr)?;
    if !t.resultado.es_exito() {
        return Err(con_pr(t));
    }
    let commit = t.valor("commit").unwrap_or_default().to_owned();
    let i = con_pr(Informe::nuevo(NOMBRE, t.resultado).con("commit", commit));
    Ok(i.con("notas", k.to_string()))
}

/// Sin PR de `develop` a `main`: lo abre (o da el que ya este abierto) con
/// `titulo` y las notas, y la release queda `esperando pr=<n>`; si no se
/// pudo abrir, el informe de `abrir-pr`.
fn abrir(pl: &dyn Plataforma, tag: &str, titulo: &str, cuerpo: &str) -> Informe {
    let a = pl.abrir_pr(DEVELOP, MAIN, titulo, cuerpo);
    match (a.resultado, a.valor("pr")) {
        (Resultado::Ok | Resultado::SinCambios, Some(n)) => {
            Informe::nuevo(NOMBRE, Resultado::Esperando)
                .con("pr", n)
                .diagnostico(
                    Mensaje::nuevo(&txt::ESPERANDO_PR)
                        .con("pr", n)
                        .con("tag", tag),
                )
        }
        _ => a,
    }
}

/// El tag anotado `tag` sobre el merge de `origin/main` cuyo segundo padre
/// es `padre`, con las notas de `ultimo..padre` como mensaje; sin ese merge,
/// `rechazada motivo=merge-no-encontrado`. Con el informe, cuantas notas.
fn poner_tag(
    g: &Git,
    p: &Path,
    (tag, padre): (&str, &str),
    ultimo: Option<&str>,
    esperas: &[std::time::Duration],
) -> Paso<(Informe, usize)> {
    let main = git::en_origin(MAIN);
    let Some(merge) = git::merge_con_segundo_padre(g, p, NOMBRE, &main, padre)? else {
        return Err(Fallo::rechazada(
            "merge-no-encontrado",
            Mensaje::nuevo(&txt::MERGE_NO_ENCONTRADO)
                .con("tag", tag)
                .con("padre", padre),
        )
        .informe(NOMBRE));
    };
    let notas = git::notas_release(g, p, NOMBRE, ultimo, padre)?;
    let t = git::tag_anotado(g, p, tag, &notas.join("\n"), &merge, esperas);
    Ok((t, notas.len()))
}
