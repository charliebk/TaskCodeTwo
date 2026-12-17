//! El hotfix de `finish` (F7-3, TASK-056c): una tarea `hotfix/*` contra
//! `main` se integra en tres etapas antes de pasar a `terminada`, y cada
//! etapa la decide el estado de Git (repetir converge):
//!
//! a. La rama aun no esta en `origin/main`: sin ningun tag de release en
//!    `origin/main`, `rechazada motivo=sin-release-previa` sin conectar; si
//!    lo hay, el merge de su PR en `main` ([`super::integrar_pr`]; sin PR,
//!    `rechazada motivo=sin-pr`).
//! b. El tag de parche ([`distribucion::siguiente_parche`] del ultimo tag de
//!    antes del merge, el del primer padre del merge) sobre el merge de
//!    `main` cuyo segundo padre es la rama, con su nota como mensaje, y su
//!    seccion con esa nota en el `CHANGELOG.md` de la rama de estado
//!    ([`changelog::publicar`], F7-4, TASK-057; repetir no la cambia). Si
//!    esa transaccion falla, sale su informe antes de la vuelta y repetir
//!    rehace la etapa.
//! c. La rama aun no esta en `origin/develop`: el merge de su PR de vuelta a
//!    `develop` ([`super::integrar_pr`]); sin PR, lo abre y sale `esperando
//!    vuelta=<n> tag=<t>`, con la tarea aun `en-revision`.

use std::path::Path;

use super::{DEVELOP, MAIN, NOMBRE};
use crate::contrato::{Informe, Resultado};
use crate::estado::Fallo;
use crate::git;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::terminar as txt;
use crate::plataforma::Plataforma;
use crate::release::changelog;
use crate::revision;
use crate::tarea::Tarea;

/// Las claves de la linea de `finish` que deja el hotfix de la tarea `t`
/// en la rama `rama`: `pr=` (el merge en `main`, si se hizo ahora), `tag=`,
/// `changelog=` y `vuelta=` (el merge en `develop`, si se hizo ahora). `Err` con el
/// rechazo, la espera o el fallo, con las claves que ya hubiera.
pub(super) fn integrar(
    e: &revision::Entorno<'_>,
    principal: &Path,
    t: &Tarea,
    rama: &str,
) -> Result<Vec<(&'static str, String)>, Informe> {
    let g = e.base.git;
    let id = t.id.as_str();
    let en_rama = git::en_origin(rama);
    let sin_release = || {
        Fallo::de_tarea(
            "sin-release-previa",
            Mensaje::nuevo(&txt::SIN_RELEASE_PREVIA).con("rama", rama),
            id,
        )
        .informe(NOMBRE)
        .con("rama", rama)
    };
    let mut claves: Vec<(&'static str, String)> = Vec::new();
    // a. El merge en `main`, solo con una release que parchear.
    let padre = if git::es_ancestro(g, principal, NOMBRE, &en_rama, &git::en_origin(MAIN))? {
        en_rama.clone()
    } else {
        if git::ultimo_tag(g, principal, NOMBRE, &git::en_origin(MAIN))?.is_none() {
            return Err(sin_release());
        }
        // La rama no esta en `origin/main` (se acaba de ver): sin PR, `sin-pr`.
        let sin_pr = |_: &dyn Plataforma| Err(super::rechazo_sin_pr(id, rama));
        let pr = super::integrar_pr(e, principal, NOMBRE, (rama, MAIN), sin_pr)?;
        git::traer(g, principal, NOMBRE)?;
        match pr {
            Some(pr) => {
                claves.push(("pr", pr.numero.to_string()));
                pr.sha
            }
            None => en_rama.clone(),
        }
    };
    // Los `Err` llevan `rama=` y las claves de lo ya hecho, sin repetir las
    // que traiga (los de `integrar_pr` ya llevan `rama=`, y `pr=` si es el de
    // la vuelta).
    let con = |i: Informe, claves: &[(&str, String)]| {
        let rama = ("rama", rama.to_owned());
        std::iter::once(&rama)
            .chain(claves)
            .fold(i, |i, (k, v)| match i.valor(k) {
                Some(_) => i,
                None => i.con(k, v.as_str()),
            })
    };
    // b. El tag de parche sobre el merge, desde el ultimo tag de antes de el.
    let merge = super::merge_en_main(g, principal, NOMBRE, &padre).map_err(|i| con(i, &claves))?;
    let Some(ultimo) = git::ultimo_tag(g, principal, NOMBRE, &format!("{merge}^1"))? else {
        return Err(con(sin_release(), &claves));
    };
    let Some(tag) = distribucion::siguiente_parche(ultimo.trim_start_matches('v')) else {
        return Err(con(Informe::nuevo(NOMBRE, Resultado::Error), &claves));
    };
    let tag = format!("v{tag}");
    let notas = (Some(ultimo.as_str()), merge.as_str());
    let (ti, notas) =
        super::tag_sobre_merge(g, principal, NOMBRE, (&tag, &merge), notas, e.esperas)
            .map_err(|i| con(i, &claves))?;
    if !ti.resultado.es_exito() {
        return Err(con(ti, &claves));
    }
    claves.push(("tag", tag.clone()));
    // La seccion del parche en el `CHANGELOG.md`, antes de la vuelta.
    let c = changelog::publicar(g, principal, e.base.catalogo, &tag, &notas)
        .map_err(|i| con(i, &claves))?;
    claves.push(("changelog", c.to_owned()));
    // c. La vuelta a `develop`: sin PR, lo abre y espera.
    if !git::es_ancestro(g, principal, NOMBRE, &en_rama, &git::en_origin(DEVELOP))? {
        let (titulo, cuerpo) = (revision::titulo_pr(t), revision::cuerpo_pr(t));
        let sin_pr = |pl: &dyn Plataforma| {
            let pr = (rama, DEVELOP, titulo.as_str(), cuerpo.as_str());
            let diag = Mensaje::nuevo(&txt::ESPERANDO_VUELTA)
                .con("rama", rama)
                .con("id", id)
                .con("tag", tag.as_str());
            Err(super::abrir_esperando(pl, NOMBRE, pr, ("vuelta", diag)))
        };
        let vuelta = super::integrar_pr(e, principal, NOMBRE, (rama, DEVELOP), sin_pr)
            .map_err(|i| con(i, &claves))?;
        git::traer(g, principal, NOMBRE)?;
        if let Some(v) = vuelta {
            claves.push(("vuelta", v.numero.to_string()));
        }
    }
    Ok(claves)
}
