//! `tc2 actualizar --deshacer` (TASK-200, parte c de TASK-064c): tras el
//! merge del PR de la migracion, su revert por otro PR y la rama de estado
//! congelada, sin forzar ni borrar nada (F1-5).
//!
//! [`ejecutar`] abre el clon con el cerrojo ([`super::abrir_clon`]) y lo
//! tiene hasta el final. La orden va en dos fases y ninguna ref se escribe
//! antes de acabar la primera:
//!
//! 1. Lectura y objetos ([`leer`], [`revertir`], [`congelar`]): exige un
//!    marcador con `completa: true` (si no, `rechazada
//!    motivo=sin-migracion`), localiza el merge de `actualizar/formato-2` en
//!    la rama base ([`localizar_merge`]; si no esta, `rechazada
//!    motivo=sin-merge`), construye el revert con `merge-tree` y
//!    `commit-tree`, sin tocar arbol de trabajo ni indice (con conflictos,
//!    `rechazada motivo=conflicto`), y el commit de congelacion de la rama
//!    de estado. No pasa por `preparar_aplicacion`: con una migracion
//!    terminada reintentaria el push y con una a medias la desharia.
//! 2. Refs, primero lo local y despues la red: `actualizar/deshacer` (solo
//!    si no existia), la rama de estado por fast-forward
//!    ([`historia::adelantar_estado`]), [`aplicar::desmontar`] y
//!    [`aplicar::publicar_ramas`] de las dos; sale `esperando motivo=pr
//!    rama=actualizar/deshacer` (7).
//!
//! Repetir es idempotente por refs: una `actualizar/deshacer` con
//! `Deshace: <merge>` y una punta de estado con `Congelada-por: <revert>`
//! se reutilizan, asi que solo se republica. Una `actualizar/deshacer` sin
//! esa linea es de otro: `rechazada motivo=deshacer-existente` sin tocar
//! nada. El marcador no se toca.

use std::path::Path;

use super::historia::{adelantar_estado, lleva_trailer};
use super::marcador::{self, Marcador};
use super::{NOMBRE, abrir_clon, aplicar};
use crate::contrato::{Informe, Resultado};
use crate::git::{self, Git, Subcomando};
use crate::huella::{RAMA_DESHACER, RAMA_ESTADO};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;

/// La orden `actualizar --deshacer` en `dir`: el informe que sale.
pub(super) fn orden(g: &Git, dir: &Path) -> Informe {
    ejecutar(g, dir).unwrap_or_else(|i| i)
}

/// El merge de la migracion y la punta de la rama base en la que se
/// encontro: el revert va encima de esa punta.
struct Merge {
    sha: String,
    punta: String,
}

/// Las dos fases con el cerrojo del clon tomado hasta el final.
fn ejecutar(g: &Git, dir: &Path) -> Result<Informe, Informe> {
    let (principal, comun, _cerrojo) = abrir_clon(g, dir)?;
    // La cadena de formatos 2.x (TASK-227), salvo con una migracion de la
    // 0.16 sin terminar: con ella, `--deshacer` es el de la migracion. Un
    // marcador `completa` no cuenta: lo deja toda migracion terminada.
    if super::cadena_aplicar::hay_cadena(g, &principal)? && !marcador::pendiente(&comun)? {
        return super::cadena_aplicar::deshacer(g, &principal);
    }
    let (m, estado, merge) = leer(g, &principal, &comun)?;
    // Fase 1: solo objetos.
    let (revert, nuevo) = revertir(g, &principal, &merge)?;
    let congelada = congelar(g, &principal, &estado, &revert)?;
    // Fase 2: lo local y despues la red.
    if nuevo {
        git::exigir(
            g,
            &principal,
            NOMBRE,
            Subcomando::Branch,
            &[RAMA_DESHACER, &revert],
        )?;
    }
    adelantar_estado(g, &principal, &congelada)?;
    aplicar::desmontar(g, &principal, &m).map_err(|(paso, i)| i.con("paso", paso))?;
    aplicar::publicar_ramas(
        g,
        &principal,
        &[(RAMA_ESTADO, &congelada), (RAMA_DESHACER, &revert)],
        aplicar::Repetir::Deshacer,
    )?;
    Ok(aplicar::pr_pendiente(
        None,
        RAMA_DESHACER,
        &m.rama,
        &txt::DESHACER_PR,
    ))
}

/// La fase de lectura: el marcador de una migracion terminada (con las
/// puntas de sus dos ramas), la de la rama de estado y el merge de su
/// `actualizar/formato-2` en la rama base.
fn leer(g: &Git, principal: &Path, comun: &Path) -> Result<(Marcador, String, Merge), Informe> {
    let sin_migracion = || {
        Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "sin-migracion")
            .diagnostico(
                Mensaje::nuevo(&txt::SIN_MIGRACION)
                    .con("ruta", marcador::ruta(comun).display().to_string()),
            )
    };
    // Sin la punta de `actualizar/formato-2` no hay merge que buscar, ni
    // rama de estado que congelar sin la suya: un marcador `completa`
    // siempre las tiene (TASK-199).
    let (m, estado) = match marcador::leer(comun)? {
        Some(m) if m.completa && m.formato2.is_some() => match m.estado.clone() {
            Some(e) => (m, e),
            None => return Err(sin_migracion()),
        },
        _ => return Err(sin_migracion()),
    };
    let merge = localizar_merge(g, principal, &m)?;
    Ok((m, estado, merge))
}

/// El merge de la migracion de `m`: en `git log --first-parent --merges`
/// de `origin/<m.rama>` y despues de la `<m.rama>` local, acotado con
/// `^<m.sha>`, el primero cuyo segundo padre es `m.formato2`, con la punta
/// en la que se encontro. `tc2` no hace `fetch` (decision 2 de TASK-200).
/// Sin el (aun sin merge, `origin` desactualizado, squash o rebase):
/// `rechazada motivo=sin-merge`.
fn localizar_merge(g: &Git, principal: &Path, m: &Marcador) -> Result<Merge, Informe> {
    let formato2 = m.formato2.as_deref().unwrap_or_default();
    // `^<m.sha>` solo acota el coste del recorrido: el merge de la
    // migracion es posterior a `m.sha`, asi que no cambia el resultado.
    let acotado = format!("^{}", m.sha);
    for rama in [
        format!("refs/remotes/origin/{}", m.rama),
        format!("refs/heads/{}", m.rama),
    ] {
        let Some(punta) = git::commit_de(g, principal, NOMBRE, &rama)? else {
            continue;
        };
        let log = git::exigir(
            g,
            principal,
            NOMBRE,
            Subcomando::Log,
            &[
                "--first-parent",
                "--merges",
                "--format=%H %P",
                &punta,
                &acotado,
                "--",
            ],
        )?;
        let merge = log.lines().find_map(|l| {
            let mut campos = l.split_whitespace();
            let sha = campos.next()?;
            let _primero = campos.next()?;
            (campos.next()? == formato2).then(|| sha.to_owned())
        });
        if let Some(sha) = merge {
            return Ok(Merge { sha, punta });
        }
    }
    Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "sin-merge")
        .con("rama", m.rama.as_str())
        .diagnostico(
            Mensaje::nuevo(&txt::SIN_MERGE)
                .con("rama", m.rama.as_str())
                .con("formato2", formato2),
        ))
}

/// El trailer del revert del merge `sha`.
fn deshace(sha: &str) -> String {
    format!("Deshace: {sha}")
}

/// El trailer de la congelacion por el revert `sha`.
fn congelada_por(sha: &str) -> String {
    format!("Congelada-por: {sha}")
}

/// El revert del merge y si hay que crear su rama. Una
/// `actualizar/deshacer` local con `Deshace: <merge>` es el de una vez
/// anterior y se reutiliza; sin esa linea, `rechazada
/// motivo=deshacer-existente`. Si no existe, `git revert -m 1 <merge>`
/// sobre `merge.punta` sin tocar arbol de trabajo ni indice: el arbol de
/// `merge-tree --merge-base=<merge> <punta> <merge>^1` (con conflictos,
/// `rechazada motivo=conflicto`) en un `commit-tree` con padre la punta.
/// Solo escribe objetos.
fn revertir(g: &Git, principal: &Path, merge: &Merge) -> Result<(String, bool), Informe> {
    let trailer = deshace(&merge.sha);
    let local = format!("refs/heads/{RAMA_DESHACER}");
    if let Some(r) = git::commit_de(g, principal, NOMBRE, &local)? {
        if lleva_trailer(g, principal, &r, &trailer)? {
            return Ok((r, false));
        }
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "deshacer-existente")
            .con("rama", RAMA_DESHACER)
            .diagnostico(
                Mensaje::nuevo(&txt::DESHACER_EXISTENTE)
                    .con("rama", RAMA_DESHACER)
                    .con("merge", merge.sha.as_str()),
            ));
    }
    let base = format!("--merge-base={}", merge.sha);
    let primer_padre = format!("{}^1", merge.sha);
    let Some(arbol) =
        git::arbol_de_fusion(g, principal, NOMBRE, &[&base, &merge.punta, &primer_padre])?
    else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "conflicto")
            .con("merge", merge.sha.as_str())
            .diagnostico(
                Mensaje::nuevo(&txt::CONFLICTO_DESHACER)
                    .con("merge", merge.sha.as_str())
                    .con("punta", merge.punta.as_str()),
            ));
    };
    let mensaje = format!("taskcodetwo: deshace la migracion a formato 2\n\n{trailer}\n");
    let revert = git::exigir(
        g,
        principal,
        NOMBRE,
        Subcomando::CommitTree,
        &[&arbol, "-p", &merge.punta, "-m", &mensaje],
    )?;
    Ok((revert.trim().to_owned(), true))
}

/// El commit que congela la rama de estado, con el arbol de la punta sobre
/// la que va y `Congelada-por: <revert>`. Parte de la punta local de
/// `taskcodetwo/tareas` (o de `estado`, la del marcador, si no esta) y de
/// `origin/taskcodetwo/tareas` (IMP-1 de la revision de TASK-200b: `tc2`
/// no hace `fetch`, asi que es la que trajo el ultimo):
///
/// - sin remota, o con la remota ya en la local: sobre la local;
/// - con la remota por delante (otro clon publico estado): sobre la remota;
/// - si divergen y la local es una congelada de una vez anterior sobre algo
///   que la remota ya tiene: un commit con la remota de primer padre y esa
///   congelada de segundo, para que las dos avancen por fast-forward;
/// - si divergen de verdad: `rechazada motivo=estado-diverge`, sin tocar
///   nada (nunca se fuerza ni se borra la rama de estado, F1-5).
///
/// Una punta que ya lleva el trailer (una vez anterior) se reutiliza. Solo
/// escribe objetos; la rama la adelanta la fase 2.
fn congelar(g: &Git, principal: &Path, estado: &str, revert: &str) -> Result<String, Informe> {
    let trailer = congelada_por(revert);
    let commit = |r: &str| git::commit_de(g, principal, NOMBRE, r);
    let ancestro = |a: &str, b: &str| git::es_ancestro(g, principal, NOMBRE, a, b);
    let congelada = |c: &str| lleva_trailer(g, principal, c, &trailer);
    let nueva = |padres: &[&str]| -> Result<String, Informe> {
        let arbol = format!("{}^{{tree}}", padres[0]);
        let mensaje = format!("taskcodetwo: rama de estado congelada\n\n{trailer}\n");
        let mut args = vec![arbol.as_str()];
        for p in padres {
            args.extend(["-p", p]);
        }
        args.extend(["-m", &mensaje]);
        Ok(
            git::exigir(g, principal, NOMBRE, Subcomando::CommitTree, &args)?
                .trim()
                .to_owned(),
        )
    };
    let local = commit(&format!("refs/heads/{RAMA_ESTADO}"))?.unwrap_or_else(|| estado.to_owned());
    let remota = commit(&format!("refs/remotes/origin/{RAMA_ESTADO}"))?;
    let Some(remota) = remota.filter(|r| r != &local) else {
        return if congelada(&local)? {
            Ok(local)
        } else {
            nueva(&[&local])
        };
    };
    if ancestro(&remota, &local)? {
        return if congelada(&local)? {
            Ok(local)
        } else {
            nueva(&[&local])
        };
    }
    if ancestro(&local, &remota)? {
        return if congelada(&remota)? {
            Ok(remota)
        } else {
            nueva(&[&remota])
        };
    }
    if congelada(&local)? && ancestro(&format!("{local}^"), &remota)? {
        return nueva(&[&remota, &local]);
    }
    Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "estado-diverge")
        .con("rama", RAMA_ESTADO)
        .diagnostico(Mensaje::nuevo(&txt::ESTADO_DIVERGE).con("rama", RAMA_ESTADO)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::git::prueba::{Carpeta, sh};
    use crate::migrar::historia::tests::repo_016;
    use std::path::PathBuf;

    /// C2 de TASK-200a: sin marcador, con uno que no dice `completa` o con
    /// uno `completa` sin la punta de `actualizar/formato-2`,
    /// `rechazada motivo=sin-migracion`, y refs, `status`, worktrees y
    /// marcador quedan como estaban (un marcador a medias no se deshace,
    /// como haria `--plan`).
    #[test]
    fn sin_marcador_completo_no_toca_nada() {
        let (d, g) = repo_016("deshacer-sin-marcador");
        let r = d.join("repo");
        let comun = r.join(".git");
        let base = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
        let foto = || {
            [
                sh(&d, &r, &["for-each-ref"]).unwrap(),
                sh(&d, &r, &["status", "--porcelain"]).unwrap(),
                sh(&d, &r, &["worktree", "list", "--porcelain"]).unwrap(),
            ]
        };
        let antes = foto();
        let motivo = |i: &Informe| {
            assert_eq!(i.resultado, Resultado::Rechazada, "{i:?}");
            i.valor("motivo").map(str::to_owned)
        };
        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
        assert_eq!(foto(), antes);
        assert_eq!(marcador::leer(&comun).unwrap(), None);

        // Una migracion a medias (sin `completa` y sin SHA): `--plan` la
        // desharia; `--deshacer` no la toca.
        let mut m = Marcador {
            version: marcador::VERSION,
            plan: "a".repeat(64),
            rama: "develop".into(),
            sha: base,
            exclude_tareas: true,
            formato2: None,
            estado: None,
            completa: false,
            exclude_worktrees: false,
        };
        m.escribir(&comun).unwrap();
        let texto = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
        assert_eq!(foto(), antes);
        assert_eq!(
            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
            texto
        );

        // `completa` pero sin la punta de `actualizar/formato-2`, igual.
        m.completa = true;
        m.escribir(&comun).unwrap();
        let texto = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
        assert_eq!(foto(), antes);
        assert_eq!(
            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
            texto
        );

        // Con los SHA pero sin `completa`, igual.
        m.completa = false;
        m.formato2 = Some(m.sha.clone());
        m.estado = Some(m.sha.clone());
        m.escribir(&comun).unwrap();
        let texto = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
        assert_eq!(foto(), antes);
        assert_eq!(
            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
            texto
        );
    }

    /// `repo_016` con un bare vacio como `origin`, una rama de estado
    /// huerfana, `actualizar/formato-2` (un commit que quita `tareas/`)
    /// mergeada con `--no-ff` en `develop` y el marcador `completa` con sus
    /// SHA: la carpeta, el puerto, el repo, el bare, la punta de estado y
    /// el merge.
    fn mergeado(nombre: &str) -> (Carpeta, Git, PathBuf, PathBuf, String, String) {
        let (d, g) = repo_016(nombre);
        let r = d.join("repo");
        let comun = r.join(".git");
        let base = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
        sh(
            &d,
            &d,
            &["init", "-q", "--bare", "-b", "develop", "remoto.git"],
        )
        .unwrap();
        let b = d.join("remoto.git");
        sh(&d, &r, &["remote", "add", "origin", b.to_str().unwrap()]).unwrap();
        let estado = sh(
            &d,
            &r,
            &["commit-tree", &format!("{base}:tareas"), "-m", "estado"],
        )
        .unwrap();
        sh(&d, &r, &["branch", "taskcodetwo/tareas", &estado]).unwrap();
        sh(&d, &r, &["switch", "-q", "-c", "actualizar/formato-2"]).unwrap();
        sh(&d, &r, &["rm", "-q", "-r", "tareas"]).unwrap();
        sh(&d, &r, &["commit", "-q", "-m", "formato 2"]).unwrap();
        let formato2 = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
        sh(&d, &r, &["switch", "-q", "develop"]).unwrap();
        sh(
            &d,
            &r,
            &[
                "merge",
                "-q",
                "--no-ff",
                "-m",
                "merge",
                "actualizar/formato-2",
            ],
        )
        .unwrap();
        let merge = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
        Marcador {
            version: marcador::VERSION,
            plan: "a".repeat(64),
            rama: "develop".into(),
            sha: base,
            exclude_tareas: true,
            formato2: Some(formato2),
            estado: Some(estado.clone()),
            completa: true,
            exclude_worktrees: false,
        }
        .escribir(&comun)
        .unwrap();
        (d, g, r, b, estado, merge)
    }

    /// C3 de TASK-200b: con un merge `--no-ff` de `actualizar/formato-2` en
    /// `develop` y el marcador `completa`, dos `--deshacer` dan la misma
    /// linea `esperando motivo=pr`; las refs locales y las del bare quedan
    /// en los mismos SHA y hay un solo commit `Congelada-por:` sobre la
    /// punta de estado del marcador: repetir solo republica.
    #[test]
    fn repetir_solo_republica() {
        let (d, g, r, b, estado, _) = mergeado("deshacer-repetir");
        let ramas = ["actualizar/deshacer", "taskcodetwo/tareas"];
        let foto = || {
            ramas.map(|rama| {
                let local = sh(&d, &r, &["rev-parse", &format!("refs/heads/{rama}")]).unwrap();
                let remota = sh(&d, &b, &["rev-parse", &format!("refs/heads/{rama}")]).unwrap();
                assert_eq!(local, remota, "{rama}");
                local
            })
        };
        let primera = orden(&g, &r);
        assert_eq!(primera.resultado, Resultado::Esperando, "{primera:?}");
        let antes = foto();
        let segunda = orden(&g, &r);
        assert_eq!(segunda.linea(), primera.linea());
        assert_eq!(foto(), antes);
        let congelada = &antes[1];
        assert_eq!(
            sh(&d, &r, &["rev-parse", &format!("{congelada}^")]).unwrap(),
            estado
        );
        assert_eq!(
            sh(
                &d,
                &r,
                &["rev-list", "--count", &format!("{estado}..{congelada}")]
            )
            .unwrap(),
            "1"
        );
        assert!(
            sh(&d, &r, &["log", "-1", "--format=%B", congelada])
                .unwrap()
                .contains(&format!("Congelada-por: {}", antes[0]))
        );
    }

    /// Riesgos de TASK-200b: una `actualizar/deshacer` local sin
    /// `Deshace: <merge>` da `rechazada motivo=deshacer-existente`, y un
    /// revert con conflictos (un commit posterior vuelve a crear
    /// `tareas/ROADMAP.md` con otro contenido) `rechazada
    /// motivo=conflicto merge=<merge>`; ninguno toca refs (clon y bare),
    /// `status` ni worktrees.
    #[test]
    fn existente_y_conflicto_no_tocan_nada() {
        let (d, g, r, b, _, merge) = mergeado("deshacer-rechazos");
        let foto = || {
            [
                sh(&d, &r, &["for-each-ref"]).unwrap(),
                sh(&d, &b, &["for-each-ref"]).unwrap(),
                sh(&d, &r, &["status", "--porcelain"]).unwrap(),
                sh(&d, &r, &["worktree", "list", "--porcelain"]).unwrap(),
            ]
        };
        sh(&d, &r, &["branch", "actualizar/deshacer", "develop"]).unwrap();
        let antes = foto();
        let i = orden(&g, &r);
        assert_eq!(
            i.linea(),
            "actualizar rechazada motivo=deshacer-existente rama=actualizar/deshacer"
        );
        assert_eq!(foto(), antes);

        sh(&d, &r, &["branch", "-D", "actualizar/deshacer"]).unwrap();
        std::fs::create_dir_all(r.join("tareas")).unwrap();
        std::fs::write(r.join("tareas/ROADMAP.md"), "otro\n").unwrap();
        sh(&d, &r, &["add", "tareas/ROADMAP.md"]).unwrap();
        sh(&d, &r, &["commit", "-q", "-m", "otro roadmap"]).unwrap();
        let antes = foto();
        let i = orden(&g, &r);
        assert_eq!(
            i.linea(),
            format!("actualizar rechazada motivo=conflicto merge={merge}")
        );
        assert_eq!(foto(), antes);
    }

    /// IMP-1 de la revision de TASK-200b: la rama de estado remota recibe
    /// un commit ajeno sin que el clon lo sepa (hecho en el bare, sin
    /// `fetch`). El primer `--deshacer` congela sobre la local y el push
    /// de estado sale `no-fast-forward` sin proponer borrarla. Tras `git
    /// fetch`, el segundo congela uniendo la remota (primer padre, su
    /// arbol) con la congelada vieja, publica por fast-forward y sale
    /// `esperando`; un tercero no cambia nada.
    #[test]
    fn congelada_vieja_converge_sobre_la_remota() {
        let (d, g, r, b, estado, _) = mergeado("deshacer-congelada-vieja");
        sh(&d, &r, &["push", "-q", "origin", "taskcodetwo/tareas"]).unwrap();
        // El commit ajeno se hace en el bare: el clon no lo ve.
        let ajeno = sh(
            &d,
            &b,
            &[
                "commit-tree",
                &format!("{estado}^{{tree}}"),
                "-p",
                &estado,
                "-m",
                "ajeno",
            ],
        )
        .unwrap();
        sh(
            &d,
            &b,
            &["update-ref", "refs/heads/taskcodetwo/tareas", &ajeno],
        )
        .unwrap();
        let i = orden(&g, &r);
        assert_eq!(
            i.linea(),
            "actualizar rechazada motivo=no-fast-forward rama=taskcodetwo/tareas"
        );
        let diag = i
            .diagnostico_en(crate::i18n::Idioma::Es)
            .unwrap_or_default();
        let sin_negaciones = diag.replace("nunca se borra", "");
        assert!(!sin_negaciones.contains("borra"), "{diag}");
        assert!(diag.contains("integra origin/taskcodetwo/tareas"), "{diag}");
        assert!(diag.contains("repite --deshacer"), "{diag}");
        let vieja = sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap();
        assert_eq!(
            sh(&d, &r, &["rev-parse", &format!("{vieja}^")]).unwrap(),
            estado
        );

        sh(&d, &r, &["fetch", "-q", "origin"]).unwrap();
        let i = orden(&g, &r);
        assert_eq!(i.resultado, Resultado::Esperando, "{i:?}");
        let punta =
            |dir: &Path| sh(&d, dir, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap();
        let nueva = punta(&r);
        assert_eq!(punta(&b), nueva);
        assert_eq!(
            sh(
                &d,
                &r,
                &["rev-parse", &format!("{nueva}^1"), &format!("{nueva}^2")]
            )
            .unwrap(),
            format!("{ajeno}\n{vieja}")
        );
        assert_eq!(
            sh(&d, &r, &["rev-parse", &format!("{nueva}^{{tree}}")]).unwrap(),
            sh(&d, &r, &["rev-parse", &format!("{ajeno}^{{tree}}")]).unwrap()
        );
        let refs = sh(&d, &b, &["for-each-ref"]).unwrap();
        assert_eq!(orden(&g, &r).linea(), i.linea());
        assert_eq!(sh(&d, &b, &["for-each-ref"]).unwrap(), refs);
        assert_eq!(punta(&r), nueva);
    }
}
