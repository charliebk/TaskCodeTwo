//! `tag-anotado`: tag anotado sobre un commit y publicado, idempotente.

use std::path::Path;
use std::time::Duration;

use super::remoto::{consultar_remoto, informe_publicacion, publicar};
use super::{Git, Paso, REMOTO, Subcomando, commit_de, exigir};
use crate::contrato::{Informe, Resultado, corto};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::git as txt;

/// Pone `tag` sobre `referencia` con `mensaje` y lo publica. Compara con el
/// tag local (aunque no este publicado) y con el del remoto: en otro commit →
/// `rechazada` sin publicar nada; en el mismo y publicado → `sin-cambios`
/// (el mensaje de un tag que ya existe no se compara ni se reescribe).
pub fn tag_anotado(
    git: &Git,
    dir: &Path,
    tag: &str,
    mensaje: &str,
    referencia: &str,
    esperas: &[Duration],
) -> Informe {
    tag_paso(git, dir, tag, mensaje, referencia, esperas).unwrap_or_else(|i| i)
}

fn tag_paso(
    git: &Git,
    dir: &Path,
    tag: &str,
    mensaje: &str,
    referencia: &str,
    esperas: &[Duration],
) -> Paso<Informe> {
    const OP: &str = "tag-anotado";
    let valido = |t: &str| {
        !t.is_empty()
            && !t.starts_with('-')
            && !t.chars().any(|c| c.is_whitespace() || c.is_control())
    };
    if !valido(tag) || !valido(referencia) || mensaje.trim().is_empty() {
        return Err(Informe::nuevo(OP, Resultado::Uso).con("motivo", "argumento-invalido"));
    }
    let Some(commit) = commit_de(git, dir, OP, referencia)? else {
        return Ok(Informe::nuevo(OP, Resultado::Rechazada)
            .con("tag", tag)
            .con("motivo", "ref-no-existe")
            .diagnostico(
                Mensaje::nuevo(&txt::REFERENCIA_NO_EXISTE).con("referencia", referencia),
            ));
    };
    let otro_commit = |donde: &str| {
        Informe::nuevo(OP, Resultado::Rechazada)
            .con("tag", tag)
            .con("motivo", "existe-en-otro-commit")
            .con("donde", donde)
            .diagnostico(Mensaje::nuevo(&txt::TAG_EN_OTRO_COMMIT).con("tag", tag))
    };
    let local = commit_de(git, dir, OP, &format!("refs/tags/{tag}"))?;
    if local.as_ref().is_some_and(|l| *l != commit) {
        return Ok(otro_commit("local"));
    }
    let remoto = commit_remoto(git, dir, OP, tag)?;
    if remoto.as_ref().is_some_and(|r| *r != commit) {
        return Ok(otro_commit("remoto"));
    }
    if local.is_some() && remoto.is_some() {
        return Ok(Informe::nuevo(OP, Resultado::SinCambios)
            .con("tag", tag)
            .con("commit", corto(&commit)));
    }
    if local.is_none() {
        exigir(
            git,
            dir,
            OP,
            Subcomando::Tag,
            &["-a", "-m", mensaje, "--", tag, &commit],
        )?;
    }
    if remoto.is_none() {
        let refspec = format!("refs/tags/{tag}:refs/tags/{tag}");
        let p = publicar(git, dir, OP, &refspec, esperas)?;
        if !p.resultado.es_exito() {
            return Ok(informe_publicacion(
                OP,
                p,
                ("tag", tag),
                &txt::TAG_SIN_PUBLICAR,
            ));
        }
    }
    Ok(Informe::nuevo(OP, Resultado::Ok)
        .con("tag", tag)
        .con("commit", corto(&commit)))
}

/// Commit del tag en el remoto (anotado: su `^{}`; ligero: el propio).
fn commit_remoto(git: &Git, dir: &Path, op: &str, tag: &str) -> Paso<Option<String>> {
    let r = format!("refs/tags/{tag}");
    let pelado = format!("{r}^{{}}");
    let salida = consultar_remoto(git, dir, op, &["--tags", REMOTO, &r, &pelado])?;
    let mut directo = None;
    for l in salida.lines() {
        let mut c = l.split('\t');
        let (Some(sha), Some(nombre)) = (c.next(), c.next()) else {
            continue;
        };
        if nombre == pelado {
            return Ok(Some(sha.to_owned()));
        }
        if nombre == r {
            directo = Some(sha.to_owned());
        }
    }
    Ok(directo)
}

/// El ultimo tag (por version, `-v:refname`) de `refs/tags/` contenido en
/// `referencia` (p. ej. `origin/main`), por su nombre corto, o `None` sin
/// tags. `referencia` tiene que existir: quien llama lo comprueba antes.
pub fn ultimo_tag(git: &Git, dir: &Path, op: &str, referencia: &str) -> Paso<Option<String>> {
    let tags = exigir(
        git,
        dir,
        op,
        Subcomando::ForEachRef,
        &[
            "--merged",
            referencia,
            "--sort=-v:refname",
            "--count=1",
            "--format=%(refname:strip=2)",
            "refs/tags/",
        ],
    )?;
    Ok(tags
        .lines()
        .map(str::trim)
        .find(|t| !t.is_empty())
        .map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::prueba;

    /// T1: el ultimo tag es el de mayor version (no el mas reciente ni el
    /// mayor por orden de texto) contenido en la referencia; un tag fuera de
    /// ella no cuenta, y sin tags, `None`.
    #[test]
    fn ultimo_tag_por_version_y_contenido_en_la_referencia() -> prueba::R<()> {
        let raiz = prueba::carpeta("git-ultimo-tag")?;
        prueba::aislar(&raiz)?;
        prueba::sh(&raiz, &raiz, &["init", "-q", "-b", "main", "repo"])?;
        let r = raiz.join("repo");
        let sh = |args: &[&str]| prueba::sh(&raiz, &r, args);
        let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
        sh(&["commit", "-q", "--allow-empty", "-m", "inicial"])?;
        assert_eq!(
            ultimo_tag(&git, &r, "start", "main").map_err(|i| i.linea())?,
            None
        );
        for v in ["v0.1.0", "v0.10.0", "v0.9.0"] {
            sh(&["commit", "-q", "--allow-empty", "-m", v])?;
            sh(&["tag", "-a", "-m", v, v])?;
        }
        sh(&["checkout", "-q", "-b", "fuera"])?;
        sh(&["commit", "-q", "--allow-empty", "-m", "fuera"])?;
        sh(&["tag", "-a", "-m", "v9.9.9", "v9.9.9"])?;
        assert_eq!(
            ultimo_tag(&git, &r, "start", "main").map_err(|i| i.linea())?,
            Some("v0.10.0".to_owned())
        );
        Ok(())
    }

    /// T5: el tag anotado lleva el mensaje pedido, no su nombre; repetirlo
    /// sobre el mismo commit con otro mensaje da `sin-cambios` y no lo
    /// reescribe.
    #[test]
    fn tag_anotado_lleva_el_mensaje_y_repetir_da_sin_cambios() -> prueba::R<()> {
        let raiz = prueba::carpeta("git-tag-mensaje")?;
        prueba::aislar(&raiz)?;
        prueba::sh(&raiz, &raiz, &["init", "-q", "--bare", "remoto.git"])?;
        prueba::sh(&raiz, &raiz, &["clone", "-q", "remoto.git", "clon"])?;
        let clon = raiz.join("clon");
        prueba::sh(
            &raiz,
            &clon,
            &["commit", "-q", "--allow-empty", "-m", "uno"],
        )?;
        prueba::sh(&raiz, &clon, &["push", "-q", "origin", "HEAD:develop"])?;
        let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
        let esperas = [Duration::ZERO; 2];
        let notas = "TASK-010 informes (#4)\nTASK-011 export (#5)";
        let i = tag_anotado(&git, &clon, "v0.2.0", notas, "HEAD", &esperas);
        assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
        let contenido =
            |dir: &Path| prueba::sh(&raiz, dir, &["tag", "-l", "--format=%(contents)", "v0.2.0"]);
        assert_eq!(contenido(&clon)?, notas);
        let i = tag_anotado(&git, &clon, "v0.2.0", "otro mensaje", "HEAD", &esperas);
        assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
        assert_eq!(contenido(&clon)?, notas);
        assert_eq!(contenido(&raiz.join("remoto.git"))?, notas);
        Ok(())
    }
}
