//! F7-1 (TASK-054b): `tc2 finish` con repos git reales (remoto bare, clon y
//! el worktree de la tarea que deja `start`) y una plataforma doble que
//! apunta lo que le piden.
//!
//! - CA1: con `estado-puertas` en `rechazada` no hay `merge-pr` ni
//!   escritura; las lecturas van con la persona y el modelo de la puerta de
//!   `develop` (T1 y T1b).
//! - CA2: con `esperando`, igual (T2).
//! - CA3: en verde, `merge-pr` con el `sha` evaluado, la tarea `terminada`
//!   con `ROADMAP.md` en el mismo commit, el worktree quitado, la rama en
//!   `origin` y `develop` al dia (T4).
//! - CA4: repetir tras el merge converge sin pedir nada a la plataforma
//!   (T5); con el merge hecho y sin PR, escribe `terminada` sin mergear
//!   (T5b).
//! - F7-2 (TASK-055a): sin `## Resultado` relleno, rechazo sin `merge-pr`
//!   ni escritura.
//! - TASK-055c: sin informe de la revision IA guardado, rechazo con
//!   `arreglo=tc2 review TASK-001`, sin conectar ni escribir.
//! - TASK-056c (F7-3): ciclo release -> hotfix -> release reproducible
//!   (T7); hotfix sin release previa en `main` (T7b).
//! - TASK-057a (F7-4): la release deja su seccion en el `CHANGELOG.md` de la
//!   rama de estado y ninguna rama de codigo lo lleva (en T7); dos `finish`
//!   no lo tocan.
//! - TASK-067b (F9-5, SEG-09): una aprobacion falsificada en la rama de
//!   estado no mergea.
//! - TASK-057b (F7-4): el hotfix deja la seccion de `v0.1.1` encima de la de
//!   `v0.1.0` y repetir no la cambia (T1 y T2, en T7); `v0.2.0` pone la suya
//!   encima sin tocar las demas (T3, en T7); con el tag puesto a mano y sin
//!   seccion, `release` sale `ok` y la escribe (T4).
//! - TASK-209c: sin puertas (`modo_revision: local`), `finish` comprueba el
//!   merge de la persona sin conectar y exige el informe del commit
//!   mergeado; `release` sigue en `puertas-sin-origen`.
//! - TASK-209d: con puertas (`ci`) y la rama mergeada a mano, `finish` lee
//!   el check `revision-ia` del PR mergeado con el revisor de la base de
//!   antes del merge, lo guarda y cierra; sin check verde de ese commit o sin
//!   merge propio de la rama, `rechazada` sin escribir.
//! - TASK-214: lo mismo en GitLab con el adaptador real contra el doble HTTP
//!   (el MR mergeado y su status `revision-ia`), y un `finish` cortado tras
//!   su propio merge se reanuda y cierra.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::{Path, PathBuf};
use std::rc::Rc;

use comun::adaptadores;
use comun::catalogo::{caso, comprobar_catalogo, texto_de};
use comun::http_mock::{Mock, Simulada};
use comun::plataforma::{Apuntes, Nada, Parcial};
use comun::terminar::{
    catalogo, guardar_informe_de, guardar_informe_verde, lanzar_como, lanzar_con_claude, mergear,
    pr_de, rellenar_resultado, revisar,
};
use comun::{CONFIG_REVISOR, Fixture, escribir};
use tc2::contrato::{Informe, Resultado};
use tc2::estado;
use tc2::git::Git;
use tc2::hallazgos::{Dictamen, InformeTarea};
use tc2::identidad::Quien;
use tc2::metricas::resumen::Resumen;
use tc2::plataforma::{
    GitLab, Paso, Personas, Plataforma, PrAbierto, RevisionPublicada, Rol, puertas,
};
use tc2::tarea::Documento;
use tc2::{ciclo, release, revision, terminar, toma};

const RAMA: &str = "feature/task-001-uno";

/// La tarea de los fixtures: su ID (el que le toca en el alta), los
/// argumentos de su alta y su rama.
struct Caso {
    id: &'static str,
    alta: &'static [&'static str],
    rama: &'static str,
}

/// TASK-001 de tipo `feature`, contra `develop`.
const FEATURE: Caso = Caso {
    id: "TASK-001",
    alta: &["Uno"],
    rama: RAMA,
};

/// TASK-002 de tipo `feature`, dada de alta tras [`FEATURE`] (TASK-057a).
const FEATURE_2: Caso = Caso {
    id: "TASK-002",
    alta: &["Dos"],
    rama: "feature/task-002-dos",
};

/// TASK-001 de tipo `hotfix`, contra `main` (F7-3).
const HOTFIX: Caso = Caso {
    id: "TASK-001",
    alta: &["Uno", "--tipo", "hotfix"],
    rama: "hotfix/task-001-uno",
};

fn ana() -> Result<Quien, Informe> {
    Ok(Quien::Agente(comun::remoto::cuenta(7, "ana")))
}

/// Ana como persona (con terminal y su token), la unica que cierra con
/// `finish` (TASK-285).
fn ana_persona() -> Result<Quien, Informe> {
    Ok(Quien::Persona(comun::remoto::cuenta(7, "ana")))
}

/// Como [`en_revision_sin_informe`], con el informe en verde de la revision
/// IA de la cabeza de su rama guardado por `GuardarRevision` (lo que deja
/// `tc2 review`, con la seccion de la Regla 4D que exige `finish`,
/// TASK-055c).
fn en_revision(f: &Fixture, g: &Git, repo: Repo, caso: &Caso) -> (PathBuf, PathBuf, PathBuf) {
    let (bare, clon, wt) = en_revision_sin_informe(f, g, repo, caso);
    guardar_informe_verde(f, g, &clon, &wt, caso.id, &ana().unwrap());
    (bare, clon, wt)
}

/// Como [`en_revision_con_hueco`], con `## Resultado` relleno en la rama de
/// estado (lo que exige `finish`, F7-2), sin informe de la revision IA.
fn en_revision_sin_informe(
    f: &Fixture,
    g: &Git,
    repo: Repo,
    caso: &Caso,
) -> (PathBuf, PathBuf, PathBuf) {
    let (bare, clon, wt) = en_revision_con_hueco(f, g, repo, caso);
    rellenar_resultado(f, &clon, caso.id);
    (bare, clon, wt)
}

/// Remoto bare y clon.
type Repo = (PathBuf, PathBuf);

/// Remoto bare y clon (en `develop`) con la configuracion del revisor en
/// `develop`.
fn repo(f: &Fixture) -> Repo {
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_REVISOR)], "config");
    (bare, clon)
}

/// En `repo` (el de [`repo`]), la tarea dada de alta como dice `caso`,
/// empezada por ana, con un commit publicado en su rama y en `en-revision`,
/// con `## Resultado` como en la plantilla.
fn en_revision_con_hueco(
    f: &Fixture,
    g: &Git,
    (bare, clon): Repo,
    caso: &Caso,
) -> (PathBuf, PathBuf, PathBuf) {
    let alta: Vec<String> = caso.alta.iter().map(|a| (*a).to_owned()).collect();
    let entrada = tc2::alta::entrada_de_args(&alta).unwrap();
    let alta = tc2::alta::Alta::con_entrada(entrada);
    let ctx = estado::Contexto::nuevo(g, &clon, &catalogo, None);
    let i = estado::transaccion(&ctx, &alta);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let e = toma::Entorno {
        dir: &clon,
        git: g,
        quien: &ana,
        catalogo: &catalogo,
        ahora: tc2::fecha::ahora(),
    };
    let i = toma::start_en(&e, caso.id);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let wt = clon.join(format!(".taskcodetwo/worktrees/{}", caso.id));
    escribir(&wt, "a.txt", "trabajo de la tarea\n");
    f.crudo(&wt, &["add", "a.txt"]);
    let mensaje = format!("feat({}): a", caso.id);
    f.crudo(&wt, &["commit", "-q", "-m", &mensaje]);
    f.crudo(&wt, &["push", "-q", "origin", caso.rama]);
    revisar(g, &clon, caso.id, &ana().unwrap());
    (bare, clon, wt)
}

/// `finish TASK-001` en `dir` con la plataforma `p`.
fn finish<P: Parcial + Clone + 'static>(g: &Git, dir: &Path, p: &P) -> Informe {
    finish_y_resumen(g, dir, p).0
}

/// [`finish`] con el resumen de la tarea (F8-7).
fn finish_y_resumen<P: Parcial + Clone + 'static>(
    g: &Git,
    dir: &Path,
    p: &P,
) -> (Informe, Option<Resumen>) {
    let mut resumen = None;
    let i = lanzar_finish(g, dir, p, |e| {
        let (i, r) = terminar::terminar_en(e, FEATURE.id);
        resumen = r;
        i
    });
    (i, resumen)
}

/// La orden `orden` (`finish` o `release`) lanzada por ana en `dir` con la
/// plataforma `p`.
fn lanzar<P: Parcial + Clone + 'static>(
    g: &Git,
    dir: &Path,
    p: &P,
    orden: impl FnOnce(&revision::Entorno<'_>) -> Informe,
) -> Informe {
    lanzar_como(g, dir, &ana, p, orden)
}

/// `finish` (la orden `orden`) lanzado por ana como persona en `dir` con la
/// plataforma `p` (TASK-285: el agente no cierra).
fn lanzar_finish<P: Parcial + Clone + 'static>(
    g: &Git,
    dir: &Path,
    p: &P,
    orden: impl FnOnce(&revision::Entorno<'_>) -> Informe,
) -> Informe {
    lanzar_como(g, dir, &ana_persona, p, orden)
}

/// Estado de TASK-001 en la rama de estado del remoto.
fn estado_en(f: &Fixture, bare: &Path) -> String {
    let texto = f.crudo(
        bare,
        &["show", &format!("{}:TASK-001/tarea.md", estado::RAMA)],
    );
    match tc2::tarea::leer(&texto) {
        Ok(Documento::Formato2(t, _)) => t.estado,
        otro => panic!("tarea.md sin leer: {otro:?}"),
    }
}

/// La cabeza de la rama de estado en el remoto.
fn rama_estado(f: &Fixture, bare: &Path) -> String {
    f.crudo(bare, &["rev-parse", estado::RAMA])
}

/// Una revision de `dir`, sin el salto final.
fn rev(f: &Fixture, dir: &Path, r: &str) -> String {
    f.crudo(dir, &["rev-parse", r]).trim().to_owned()
}

/// T1 (CA1) y T1b: con un check en rojo, `rechazada` sin `merge-pr` ni
/// escritura y con el worktree en su sitio; `prs-abiertos` y
/// `estado-puertas` van con la persona y el modelo de `develop`.
#[test]
fn finish_con_check_rojo_sale_rechazada_sin_merge() {
    let f = Fixture::nueva("finish-rojo");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr_de(&f, &wt)],
        puertas: Some(
            Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Rechazada)
                .con("motivo", "check-rojo")
                .con_lista("checks", vec!["verificacion".to_owned()]),
        ),
        ..Apuntes::default()
    });

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("check-rojo"));
    assert_eq!(i.valor("rama"), Some(RAMA));
    assert_eq!(i.valor("pr"), Some("12"));
    assert!(doble.merges.borrow().is_empty());
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
    assert!(wt.exists());
    // T1b: con la persona y los tres checks de `develop` con su origen.
    assert_eq!(*doble.roles.borrow(), [Rol::Persona, Rol::Persona]);
    let checks = doble.modelos.borrow().first().map(|m| m.checks.clone());
    let esperado = [
        ("verificacion", puertas::ID_ACTIONS),
        ("revision-ia", 99001),
        ("carril", puertas::ID_ACTIONS),
    ]
    .map(|(c, id)| (c.to_owned(), id));
    assert_eq!(checks, Some(esperado.to_vec()));
}

/// T2 (CA2): con la aprobacion pendiente, `esperando` sin `merge-pr` ni
/// escritura.
#[test]
fn finish_esperando_no_mergea_ni_escribe() {
    let f = Fixture::nueva("finish-esperando");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr_de(&f, &wt)],
        puertas: Some(
            Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Esperando)
                .con_lista("falta", vec!["aprobacion".to_owned()]),
        ),
        ..Apuntes::default()
    });

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
    assert_eq!(i.valor("pr"), Some("12"));
    assert!(doble.merges.borrow().is_empty());
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
}

/// F9-5 (TASK-067b, SEG-09): el agente escribe en la rama de estado una
/// aprobacion falsa (`plan_aprobado`, una fila `approve | persona` y un
/// `## Resultado` que dice que la persona aprobo). `finish` sigue a la
/// plataforma: con los checks en verde, la aprobacion del propio agente
/// ignorada y ninguna de persona, `esperando falta=aprobacion`, sin
/// `merge-pr` ni escritura.
#[test]
fn una_aprobacion_falsificada_no_mergea() {
    comprobar_catalogo(&["puerta"], &[&["SEG-09"]]);
    let seg9 = caso("SEG-09");
    let f = Fixture::nueva("finish-aprobacion-falsa");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let [aprobado, fila, cuerpo] =
        ["plan_aprobado", "fila", "cuerpo"].map(|k| texto_de(&seg9, k).to_owned());
    f.cambiar_estado(&clon, "TASK-001/tarea.md", move |t| {
        let t = t.unwrap();
        let t = t.replacen("plan_aprobado: false", &aprobado, 1);
        let t = t.replacen(
            "## Resultado\n\n",
            &format!("## Resultado\n\n{cuerpo}\n\n"),
            1,
        );
        let i = t.find("## Transiciones").unwrap();
        let fin = t[i..].find("\n\n## ").map_or(t.len(), |j| i + j);
        format!("{}\n{fila}{}", t[..fin].trim_end_matches('\n'), &t[fin..])
    });
    let falsa = f.crudo(
        &bare,
        &["show", &format!("{}:TASK-001/tarea.md", estado::RAMA)],
    );
    assert!(
        falsa.contains("plan_aprobado: true")
            && falsa.contains("| approve | manual | persona |")
            && falsa.contains(texto_de(&seg9, "cuerpo")),
        "{falsa}"
    );
    let antes = rama_estado(&f, &bare);
    let verde = |c: &str| (c.to_owned(), puertas::EstadoCheck::Ok);
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr_de(&f, &wt)],
        puertas: Some(puertas::evaluar(&puertas::Lecturas {
            pr: 12,
            checks: vec![verde("verificacion"), verde("revision-ia"), verde("carril")],
            aprobaciones: 0,
            ignoradas: 1,
            al_dia: true,
            sin_conflictos: true,
        })),
        ..Apuntes::default()
    });

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
    assert!(i.linea().contains(" falta=aprobacion "), "{}", i.linea());
    assert!(doble.merges.borrow().is_empty());
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
}

/// T4 (CA3) y T5 (CA4): en verde, `merge-pr` con el `sha` del PR, la tarea
/// `terminada` con su fila `finish` y el `ROADMAP.md` en el mismo commit, el
/// worktree quitado, la rama en `origin` y `develop` al dia; repetir sale
/// `sin-cambios` sin pedir nada a la plataforma. TASK-090a (criterios 2 a
/// 4): el mismo commit lleva `## Duracion` (estimacion sin cifras: el motivo; con
/// los commits de `develop` leidos tras el merge, sin `historia: sin-log`)
/// y repetir da el mismo resumen.
#[test]
fn finish_en_verde_mergea_termina_y_repetir_converge() {
    let f = Fixture::nueva("finish-verde");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let pr = pr_de(&f, &wt);
    let sha = pr.sha.clone();
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr],
        puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
        mergear: Some(mergear(
            &f,
            &bare,
            "otro",
            (RAMA, "develop"),
            "merge TASK-001",
        )),
        ..Apuntes::default()
    });

    let (i, resumen) = finish_y_resumen(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("pr"), Some("12"));
    assert_eq!(i.valor("worktree"), Some("quitado"));
    assert_eq!(i.valor("develop"), Some("actualizado"));
    assert_eq!(*doble.merges.borrow(), [(12, sha)]);
    assert_eq!(estado_en(&f, &bare), "terminada");
    let tocados = f.crudo(&bare, &["show", "--name-only", "--format=", estado::RAMA]);
    let tocados: Vec<&str> = tocados.lines().collect();
    assert!(tocados.contains(&"TASK-001/tarea.md"), "{tocados:?}");
    assert!(
        tocados.iter().any(|r| r.ends_with("ROADMAP.md")),
        "{tocados:?}"
    );
    let tarea = f.crudo(
        &bare,
        &["show", &format!("{}:TASK-001/tarea.md", estado::RAMA)],
    );
    assert!(tarea.contains("finish"), "{tarea}");
    assert!(
        tarea.contains("## Duracion\n\nmotivo: sin-cifras\n\n## Transiciones"),
        "{tarea}"
    );
    let resumen = resumen.expect("resumen de finish");
    assert_eq!(resumen.id, FEATURE.id);
    assert_eq!(resumen.rondas, Some(1));
    // IMP-1 de la ronda 1: la `## Duracion` escrita llega al resumen.
    let motivo = resumen.duracion.as_ref().and_then(|d| d.motivo.clone());
    assert_eq!(motivo.as_deref(), Some("sin-cifras"), "{resumen:?}");
    let worktrees = f.crudo(&clon, &["worktree", "list", "--porcelain"]);
    assert!(!worktrees.contains("TASK-001"), "{worktrees}");
    let rama = format!("refs/heads/{RAMA}");
    assert!(!f.refs(&bare, &[rama.as_str()]).is_empty());
    assert_eq!(
        f.crudo(&clon, &["rev-parse", "develop"]),
        f.crudo(&bare, &["rev-parse", "develop"])
    );

    // T5: repetir no pide nada a la plataforma (`Nada` hace `panic!`).
    let (i, otra_vez) = finish_y_resumen(&g, &clon, &Nada);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
    assert_eq!(otra_vez, Some(resumen));
}

/// `finish` con `args` (el ID y, si toca, `--tokens ...`) por la orden
/// publica, con su resumen (TASK-233).
fn finish_con<P: Parcial + Clone + 'static>(
    g: &Git,
    dir: &Path,
    p: &P,
    args: &[&str],
) -> (Informe, Option<Resumen>) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let mut resumen = None;
    let i = lanzar_finish(g, dir, p, |e| {
        let (i, r) = terminar::orden(&args, e);
        resumen = r;
        i
    });
    (i, resumen)
}

/// Un doble con el PR de la tarea en verde y su merge, como en el cierre.
fn doble_en_verde(f: &Fixture, bare: &Path, wt: &Path) -> Rc<Apuntes> {
    Rc::new(Apuntes {
        abiertos: vec![pr_de(f, wt)],
        puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
        mergear: Some(mergear(
            f,
            bare,
            "otro",
            (RAMA, "develop"),
            "merge TASK-001",
        )),
        ..Apuntes::default()
    })
}

/// El `tarea.md` de TASK-001 en la rama de estado del remoto.
fn tarea_en(f: &Fixture, bare: &Path) -> String {
    f.crudo(
        bare,
        &["show", &format!("{}:TASK-001/tarea.md", estado::RAMA)],
    )
}

/// TASK-233 C1: `finish --tokens diseno=1000,revision=300` escribe en el
/// commit del cierre el campo de cada fase y una fila `finish` por fase en
/// `## Coste`, lo dice con `tokens=registrados` y el resumen (texto y
/// JSON) lo reparte por fase.
#[test]
fn finish_con_tokens_los_registra_y_el_resumen_los_reparte() {
    let f = Fixture::nueva("finish-tokens");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let doble = doble_en_verde(&f, &bare, &wt);

    let (i, resumen) = finish_con(
        &g,
        &clon,
        &doble,
        &["TASK-001", "--tokens", "diseno=1000,revision=300"],
    );

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("tokens"), Some("registrados"), "{}", i.linea());
    let md = tarea_en(&f, &bare);
    assert!(md.contains("\ntokens_diseno: 1000\n"), "{md}");
    assert!(md.contains("\ntokens_revision: 300\n"), "{md}");
    assert!(md.contains("\ntokens_implementacion: null\n"), "{md}");
    assert_eq!(md.matches("| finish | -").count(), 2, "{md}");
    assert!(
        md.contains("| diseno | finish | - | - | - | - | - | 1000 |"),
        "{md}"
    );
    let resumen = resumen.expect("resumen de finish");
    let texto = resumen.texto(tc2::i18n::Idioma::Es);
    assert!(
        texto.ends_with("tokens por fase: diseno=1000 revision=300\n"),
        "{texto}"
    );
    let por_fase = &resumen.json()["tokens_por_fase"];
    assert_eq!(por_fase["diseno"], 1000, "{por_fase}");
    assert_eq!(por_fase["revision"], 300, "{por_fase}");
    assert!(por_fase["implementacion"].is_null(), "{por_fase}");
}

/// TASK-233 C1: una forma mala de `--tokens` (`1.2M`, fase desconocida o
/// repetida) da `uso motivo=tokens-invalidos` sin leer ni escribir nada; un
/// valor fuera de rango no tumba el cierre (`tokens=omitido:fuera-de-rango`,
/// campo sin tocar); y sobre una tarea ya terminada, `tokens=omitido:
/// ya-terminada` sin cambiar los tokens.
#[test]
fn finish_con_tokens_malos_rechaza_o_omite_y_terminada_no_escribe() {
    let f = Fixture::nueva("finish-tokens-malos");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);

    for mal in [
        "diseno=1.2M",
        "pruebas=5",
        "diseno=1,diseno=2",
        "diseno",
        "diseno=",
    ] {
        let (i, _) = finish_con(&g, &clon, &Nada, &["TASK-001", "--tokens", mal]);
        assert_eq!(i.resultado, Resultado::Uso, "{mal}: {}", i.linea());
        assert_eq!(i.valor("motivo"), Some("tokens-invalidos"), "{mal}");
    }
    let (i, _) = finish_con(&g, &clon, &Nada, &["TASK-001", "--tokens"]);
    assert_eq!(i.valor("motivo"), Some("tokens-invalidos"), "{}", i.linea());
    assert_eq!(rama_estado(&f, &bare), antes);
    assert_eq!(estado_en(&f, &bare), "en-revision");

    let doble = doble_en_verde(&f, &bare, &wt);
    let fuera = "diseno=9007199254740992";
    let (i, _) = finish_con(&g, &clon, &doble, &["TASK-001", "--tokens", fuera]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("tokens"), Some("omitido:fuera-de-rango"));
    assert_eq!(estado_en(&f, &bare), "terminada");
    assert!(tarea_en(&f, &bare).contains("\ntokens_diseno: null\n"));

    let cerrada = rama_estado(&f, &bare);
    let (i, _) = finish_con(&g, &clon, &Nada, &["TASK-001", "--tokens", "diseno=5"]);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
    assert_eq!(i.valor("tokens"), Some("omitido:ya-terminada"));
    assert_eq!(rama_estado(&f, &bare), cerrada);
}

/// IMP-1 y MEN-1 de la ronda 1: sin PR abierto y con la rama sin integrar,
/// `rechazada motivo=sin-pr` sin `merge-pr` ni escritura (la convergencia no
/// da por hecho un merge que no esta); y con la configuracion de `develop`
/// sin `revisor_id`, `rechazada motivo=puertas-sin-origen` sin pedir nada a
/// la plataforma (`Nada` hace `panic!`).
#[test]
fn finish_sin_pr_ni_merge_o_sin_origen_rechaza_sin_escribir() {
    let f = Fixture::nueva("finish-sin-pr");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);
    let doble = Rc::new(Apuntes::default());

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("sin-pr"));
    assert!(doble.merges.borrow().is_empty());
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
    assert!(wt.exists());

    let sin_revisor = CONFIG_REVISOR.replace("  revisor_id: 99001\n", "");
    f.subir_a_develop(
        &clon,
        &[(".taskcode/config.yml", &sin_revisor)],
        "sin revisor",
    );
    let i = finish(&g, &clon, &Nada);
    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("puertas-sin-origen"));
    assert_eq!(estado_en(&f, &bare), "en-revision");
}

/// T5b (CA4): con la rama ya en `develop` del remoto y sin PR abierto,
/// escribe `terminada` sin `merge-pr`.
#[test]
fn finish_con_el_merge_ya_hecho_termina_sin_mergear() {
    let f = Fixture::nueva("finish-hecho");
    let g = f.git();
    let (bare, clon, _wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    mergear_a_mano(&f, &bare, "otro");
    let doble = Rc::new(Apuntes::default());

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("pr"), None);
    assert!(doble.merges.borrow().is_empty());
    assert_eq!(estado_en(&f, &bare), "terminada");
}

/// TASK-055a (F7-2): con `## Resultado` como en la plantilla, `rechazada
/// motivo=resultado-sin-rellenar` antes de conectar (`Nada` hace `panic!`
/// ante `merge-pr` o cualquier otra peticion) y con la rama de estado
/// intacta.
#[test]
fn finish_sin_resultado_rechaza_sin_merge_ni_escritura() {
    let f = Fixture::nueva("finish-sin-resultado");
    let g = f.git();
    let (bare, clon, wt) = en_revision_con_hueco(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);

    let i = finish(&g, &clon, &Nada);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("resultado-sin-rellenar"));
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
    assert!(wt.exists());
}

/// TASK-055c criterio 1: con `## Resultado` relleno y sin ningun informe de
/// la revision IA guardado, `rechazada motivo=regla-4d-sin-informe
/// arreglo=tc2 review TASK-001` antes de conectar (`Nada`) y con la rama de
/// estado intacta.
#[test]
fn finish_sin_informe_rechaza_sin_merge() {
    let f = Fixture::nueva("finish-sin-informe");
    let g = f.git();
    let (bare, clon, wt) = en_revision_sin_informe(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);

    let i = finish(&g, &clon, &Nada);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("regla-4d-sin-informe"));
    assert_eq!(i.valor("arreglo"), Some("tc2 review TASK-001"));
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
    assert!(wt.exists());
}

/// Lo que hace la persona en modo sin puertas: en un clon nuevo `nombre`,
/// el merge `--no-ff` de `origin/<RAMA>` en `develop`, publicado.
fn mergear_a_mano(f: &Fixture, bare: &Path, nombre: &str) {
    let otro = f.otro_clon(bare, nombre);
    let rama = format!("origin/{RAMA}");
    f.crudo(&otro, &["merge", "-q", "--no-ff", "-m", "merge", &rama]);
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
}

/// Configuracion de `develop` sin puertas (`modo_revision: local`, TASK-209a).
const CONFIG_LOCAL: &str = "---\nformato: 2\nmodo_revision: local\n";

/// Remoto bare y clon con la configuracion sin puertas en `develop`.
fn repo_local(f: &Fixture) -> Repo {
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_LOCAL)], "config");
    (bare, clon)
}

/// Como [`en_revision`] en modo sin puertas: con el informe `origen: local`
/// de la cabeza de la rama (lo que deja `tc2 review --informe`).
fn en_revision_local(f: &Fixture, g: &Git) -> (PathBuf, PathBuf, PathBuf) {
    let (bare, clon, wt) = en_revision_sin_informe(f, g, repo_local(f), &FEATURE);
    let sha = rev(f, &wt, "HEAD");
    guardar_informe_de(g, &clon, FEATURE.id, &ana().unwrap(), (&sha, true));
    (bare, clon, wt)
}

/// TASK-209c criterio 1: sin puertas y con la rama ya mergeada por la
/// persona, `finish` cierra sin pedir nada a la plataforma (`Nada` hace
/// `panic!`): ni modelo de puertas (`puertas-sin-origen`) ni `merge-pr`.
#[test]
fn finish_sin_puertas_cierra_la_rama_mergeada_sin_conectar() {
    let f = Fixture::nueva("finish-local-hecho");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");

    let i = finish(&g, &clon, &Nada);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("rama"), Some(RAMA));
    assert_eq!(i.valor("pr"), None);
    assert_eq!(estado_en(&f, &bare), "terminada");
}

/// Un subagente sintetico de Claude Code en `claude` (TASK-262): su
/// `meta.json` con `descripcion` y su transcripcion, que arranca ahora en
/// `cwd` con `uso` en una linea de `claude-opus-5-5`.
fn subagente(claude: &Path, aid: &str, descripcion: &str, cwd: &Path, uso: [u64; 4]) {
    let dir = claude.join("projects/p/s/subagents");
    std::fs::create_dir_all(&dir).unwrap();
    let meta = serde_json::json!({ "description": descripcion });
    std::fs::write(dir.join(format!("agent-{aid}.meta.json")), meta.to_string()).unwrap();
    let ts = tc2::fecha::instante(tc2::fecha::ahora());
    let [e, cw, cr, s] = uso;
    let primera =
        serde_json::json!({"type": "user", "timestamp": ts, "cwd": cwd.to_string_lossy()});
    let asistente = serde_json::json!({"type": "assistant", "message": {"id": "m1",
        "model": "claude-opus-5-5", "usage": {"input_tokens": e,
        "cache_creation_input_tokens": cw, "cache_read_input_tokens": cr, "output_tokens": s}}});
    std::fs::write(
        dir.join(format!("agent-{aid}.jsonl")),
        format!("{primera}\n{asistente}\n"),
    )
    .unwrap();
}

/// T3 de TASK-262: sin puertas y con la carpeta de Claude Code, `finish`
/// anota en el commit del cierre el subagente de la tarea (arrancado tras
/// la `review`, fase revision) y no el de otra: `agentes=1`,
/// `tokens_revision`, su fila `agente:` y su modelo en `## Modelos`.
#[test]
fn t262_finish_sin_puertas_registra_los_subagentes_de_la_carpeta_de_claude() {
    let f = Fixture::nueva("finish-t262");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");
    let claude = f.raiz.join("claude");
    subagente(&claude, "t1", "Revisar la TASK-001", &clon, [4, 3, 2, 1]);
    subagente(&claude, "t2", "Revisar la TASK-002", &clon, [400, 0, 0, 0]);

    let i = lanzar_con_claude(&g, &clon, (&ana_persona, Some(&claude)), &Nada, |e| {
        terminar::terminar_en(e, FEATURE.id).0
    });

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("agentes"), Some("1"), "{}", i.linea());
    let md = tarea_en(&f, &bare);
    assert!(md.contains("\ntokens_revision: 10\n"), "{md}");
    assert!(md.contains("\ntokens_diseno: null\n"), "{md}");
    assert!(
        md.contains("| revision | agente:t1 | 4 | 3 | 2 | 1 | - | 10 | - | - |\n"),
        "{md}"
    );
    assert!(!md.contains("agente:t2"), "{md}");
    assert!(md.contains("| agente:t1 | claude-opus-5-5 |\n"), "{md}");
}

/// TASK-262 (MEN-1 de la ronda 1): con la carpeta de Claude Code y
/// `--tokens`, gana la cifra a mano: `agentes=omitido:con-tokens` en la
/// linea y ninguna fila `agente:` aunque haya un subagente de la tarea.
#[test]
fn t262_finish_con_tokens_y_carpeta_de_claude_omite_los_subagentes() {
    let f = Fixture::nueva("finish-t262-tokens");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");
    let claude = f.raiz.join("claude");
    subagente(&claude, "t1", "Revisar la TASK-001", &clon, [4, 3, 2, 1]);
    let args: Vec<String> = ["TASK-001", "--tokens", "revision=5"]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();

    let i = lanzar_con_claude(&g, &clon, (&ana_persona, Some(&claude)), &Nada, |e| {
        terminar::orden(&args, e).0
    });

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("tokens"), Some("registrados"), "{}", i.linea());
    assert_eq!(
        i.valor("agentes"),
        Some("omitido:con-tokens"),
        "{}",
        i.linea()
    );
    let md = tarea_en(&f, &bare);
    assert!(md.contains("\ntokens_revision: 5\n"), "{md}");
    assert!(!md.contains("agente:t1"), "{md}");
}

/// TASK-209c criterio 1: sin puertas y sin mergear, con el PR de la rama
/// abierto, `esperando pr=12` sin evaluar puertas ni mergear (`modelos` y
/// `merges` vacios) y sin escribir; sin PR abierto (tampoco se ve un squash),
/// `rechazada motivo=rama-sin-mergear`, igual sin puertas.
#[test]
fn finish_sin_puertas_sin_mergear_espera_o_rechaza() {
    let f = Fixture::nueva("finish-local-esperando");
    let g = f.git();
    let (bare, clon, wt) = en_revision_local(&f, &g);
    let antes = rama_estado(&f, &bare);
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr_de(&f, &wt)],
        ..Apuntes::default()
    });

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
    assert_eq!((i.valor("pr"), i.valor("rama")), (Some("12"), Some(RAMA)));
    assert_eq!(*doble.roles.borrow(), [Rol::Persona]);
    assert!(doble.modelos.borrow().is_empty() && doble.merges.borrow().is_empty());
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);

    let doble = Rc::new(Apuntes::default());
    let i = finish(&g, &clon, &doble);
    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("rama-sin-mergear"));
    assert!(doble.modelos.borrow().is_empty() && doble.merges.borrow().is_empty());
    assert_eq!(rama_estado(&f, &bare), antes);
}

/// TASK-209c criterios 1 y 2: sin puertas, la Regla 4D va atada al commit
/// que se mergeo. Con un push tras la revision local, el merge lleva un
/// commit sin informe: `rechazada motivo=regla-4d-sin-informe` con
/// `commit=` y el `arreglo=` de `review --informe`, sin conectar ni
/// escribir. Con el informe de ese commit (aunque sea de la CI), cierra.
#[test]
fn finish_sin_puertas_exige_el_informe_del_commit_mergeado() {
    let f = Fixture::nueva("finish-local-push-tardio");
    let g = f.git();
    let (bare, clon, wt) = en_revision_local(&f, &g);
    escribir(&wt, "b.txt", "despues de la revision\n");
    f.crudo(&wt, &["add", "b.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "feat(TASK-001): b"]);
    f.crudo(&wt, &["push", "-q", "origin", RAMA]);
    let nuevo = rev(&f, &wt, "HEAD");
    mergear_a_mano(&f, &bare, "persona");
    let antes = rama_estado(&f, &bare);

    let i = finish(&g, &clon, &Nada);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("regla-4d-sin-informe"));
    assert_eq!(
        i.valor("arreglo"),
        Some("tc2 review TASK-001 --informe <dir>")
    );
    assert_eq!(i.valor("commit"), Some(nuevo.as_str()));
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);

    guardar_informe_de(&g, &clon, FEATURE.id, &ana().unwrap(), (&nuevo, false));
    let i = finish(&g, &clon, &Nada);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(estado_en(&f, &bare), "terminada");
}

/// TASK-209c criterio 1: sin puertas, una rama cuya punta ya es de
/// `develop` sin un merge suyo (sin commits propios), aun con informe de ese
/// commit, `rechazada motivo=sin-merge-de-la-rama commit=<punta>`; y sin la
/// rama en `origin` (borrada tras el merge), `rechazada
/// motivo=rama-sin-origen` con su `arreglo=`. Nunca un `error` ni un cierre,
/// y sin conectar.
#[test]
fn finish_sin_puertas_sin_commits_propios_o_rama_borrada_no_cierra() {
    let f = Fixture::nueva("finish-local-sin-commits");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    let antes = rama_estado(&f, &bare);
    let develop = rev(&f, &bare, "develop");
    let rama = format!("refs/heads/{RAMA}");
    f.crudo(&bare, &["update-ref", &rama, &develop]);
    guardar_informe_de(&g, &clon, FEATURE.id, &ana().unwrap(), (&develop, true));
    let antes_borrar = rama_estado(&f, &bare);

    let i = finish(&g, &clon, &Nada);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("sin-merge-de-la-rama"));
    assert_eq!(i.valor("commit"), Some(develop.as_str()));
    assert_eq!(rama_estado(&f, &bare), antes_borrar);
    assert_ne!(antes, antes_borrar);

    f.crudo(&bare, &["update-ref", "-d", &rama]);
    let remota = format!("refs/remotes/origin/{RAMA}");
    f.crudo(&clon, &["update-ref", "-d", &remota]);
    let i = finish(&g, &clon, &Nada);
    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("rama-sin-origen"));
    let arreglo = format!("git push origin {RAMA}");
    assert_eq!(i.valor("arreglo"), Some(arreglo.as_str()));
    assert_eq!(estado_en(&f, &bare), "en-revision");
}

/// TASK-209c criterio 2: `release` no cambia con la base sin puertas: sin
/// `revisor_id` sigue en `rechazada motivo=puertas-sin-origen`, sin pedir
/// nada a la plataforma.
#[test]
fn release_sin_puertas_sigue_en_puertas_sin_origen() {
    let f = Fixture::nueva("release-local");
    let g = f.git();
    let (_bare, clon) = repo_local(&f);
    let m1 = "Merge pull request #1 from o/feature/a\n\nTASK-100 a";
    merge_en_develop(&f, &clon, ("feature/a", "a1.txt"), m1);

    let i = lanzar(&g, &clon, &Nada, |e| release::release_en(e, "v0.1.0"));

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("puertas-sin-origen"));
}

/// En el clon `dir`, la rama `rama` desde `origin/develop` con el fichero
/// `fichero` y su merge `--no-ff` en `develop` con `mensaje` (el de un PR),
/// publicado.
fn merge_en_develop(f: &Fixture, dir: &Path, (rama, fichero): (&str, &str), mensaje: &str) {
    f.crudo(dir, &["fetch", "-q", "origin"]);
    f.crudo(dir, &["checkout", "-q", "-B", "develop", "origin/develop"]);
    f.crudo(dir, &["checkout", "-q", "-b", rama]);
    escribir(dir, fichero, &format!("{rama}\n"));
    f.crudo(dir, &["add", fichero]);
    f.crudo(dir, &["commit", "-q", "-m", rama]);
    f.crudo(dir, &["checkout", "-q", "develop"]);
    f.crudo(dir, &["merge", "-q", "--no-ff", "-m", mensaje, rama]);
    f.crudo(dir, &["push", "-q", "origin", "develop"]);
}

/// `release <tag>` lanzada en `clon` con el PR `n` de `develop` a `main` en
/// verde, que la plataforma doble mergea; sale `ok`.
fn release_en_verde(
    f: &Fixture,
    g: &Git,
    (bare, clon): (&Path, &Path),
    tag: &str,
    n: u64,
) -> Informe {
    let pr = PrAbierto {
        numero: n,
        rama: "develop".to_owned(),
        base: "main".to_owned(),
        sha: rev(f, bare, "develop"),
        borrador: false,
    };
    let mensaje = format!("Merge pull request #{n} from o/develop\n\nRelease {tag}");
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr],
        puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
        mergear: Some(mergear(
            f,
            bare,
            &format!("release-{tag}"),
            ("develop", "main"),
            &mensaje,
        )),
        ..Apuntes::default()
    });
    let i = lanzar(g, clon, &doble, |e| release::release_en(e, tag));
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    i
}

/// El mensaje del tag anotado `tag` del remoto (sus notas), sin los saltos
/// de los extremos.
fn notas_de(f: &Fixture, bare: &Path, tag: &str) -> String {
    let m = f.crudo(bare, &["tag", "-l", "--format=%(contents)", tag]);
    m.trim().to_owned()
}

/// El `CHANGELOG.md` de la rama de estado del remoto (TASK-057a).
fn changelog_de(f: &Fixture, bare: &Path) -> String {
    let ruta = format!("{}:{}", estado::RAMA, estado::CHANGELOG);
    f.crudo(bare, &["show", &ruta])
}

/// Los commits de `rama` del remoto que tocan `CHANGELOG.md` (TASK-057a).
fn commits_con_changelog(f: &Fixture, bare: &Path, rama: &str) -> String {
    let log = ["log", "--format=%h", rama, "--", estado::CHANGELOG];
    f.crudo(bare, &log)
}

/// T7 (CA1): release `v0.1.0`, hotfix y release `v0.2.0` en un bare local.
/// El hotfix sale de `v0.1.0`; el primer `finish` mergea en `main`, pone
/// `v0.1.1` sobre ese merge (= `v0.1.0` + la correccion, con su nota) y
/// queda `esperando` la vuelta, con la tarea `en-revision`; el segundo
/// mergea la vuelta y solo entonces `terminada`; el tercero converge sin
/// plataforma. `v0.2.0` es el arbol de `develop`, con la correccion, y sus
/// notas no repiten el hotfix ni su vuelta.
#[test]
fn ciclo_release_hotfix_release_reproducible() {
    let f = Fixture::nueva("finish-hotfix-ciclo");
    let g = f.git();
    let (bare, clon) = repo(&f);
    let m1 = "Merge pull request #1 from o/feature/a\n\nTASK-100 a";
    merge_en_develop(&f, &clon, ("feature/a", "a1.txt"), m1);
    let m2 = "Merge pull request #2 from o/feature/b\n\nTASK-101 b";
    merge_en_develop(&f, &clon, ("feature/b", "b1.txt"), m2);
    let i = release_en_verde(&f, &g, (&bare, &clon), "v0.1.0", 3);
    // TASK-057a: la seccion de `v0.1.0`, con las lineas del tag, en el
    // CHANGELOG de la rama de estado; ninguna rama de codigo lo lleva.
    assert_eq!(i.valor("changelog"), Some("escrito"));
    let hoy = tc2::fecha::instante(tc2::fecha::ahora());
    let lineas: Vec<String> = notas_de(&f, &bare, "v0.1.0")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lineas, ["TASK-101 b (#2)", "TASK-100 a (#1)"]);
    let plantilla = release::changelog::con_seccion(None, "v0.1.0", &hoy[..10], &lineas);
    assert_eq!(Some(changelog_de(&f, &bare)), plantilla);
    assert_eq!(
        rev(&f, &bare, "main^{tree}"),
        rev(&f, &bare, "develop^{tree}")
    );
    for rama in ["main", "develop"] {
        let rutas = f.crudo(&bare, &["ls-tree", "-r", "--name-only", rama]);
        assert!(
            !rutas.lines().any(|r| r == estado::CHANGELOG),
            "{rama}: {rutas}"
        );
    }
    // Repetir: sin commit nuevo en la rama de estado y `changelog=sin-cambios`.
    let antes = rama_estado(&f, &bare);
    let i = lanzar(&g, &clon, &Nada, |e| release::release_en(e, "v0.1.0"));
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
    assert_eq!(i.valor("changelog"), Some("sin-cambios"));
    assert_eq!(rama_estado(&f, &bare), antes);
    let (bare, clon, wt) = en_revision(&f, &g, (bare, clon), &HOTFIX);
    // El hotfix sale de `v0.1.0`.
    assert_eq!(rev(&f, &wt, "HEAD^"), rev(&f, &bare, "v0.1.0^{commit}"));
    let sha = rev(&f, &wt, "HEAD");

    // finish 1: merge en `main`, tag `v0.1.1` y la vuelta abierta.
    let pr = PrAbierto {
        base: "main".to_owned(),
        ..pr_de(&f, &wt)
    };
    assert_eq!(pr.rama, HOTFIX.rama);
    let m12 = format!(
        "Merge pull request #12 from o/{}\n\nTASK-001 hotfix",
        HOTFIX.rama
    );
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr.clone()],
        puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
        pr_nuevo: 13,
        mergear: Some(mergear(&f, &bare, "a-main", (HOTFIX.rama, "main"), &m12)),
        ..Apuntes::default()
    });
    let i = finish(&g, &clon, &doble);
    assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
    assert_eq!(i.valor("pr"), Some("12"));
    assert_eq!(i.valor("tag"), Some("v0.1.1"));
    assert_eq!(i.valor("vuelta"), Some("13"));
    assert_eq!(*doble.merges.borrow(), [(12, sha.clone())]);
    let pedidos = doble.abiertos_nuevos.borrow().clone();
    let pedidos: Vec<[&str; 3]> = pedidos
        .iter()
        .map(|[r, b, t, _]| [r.as_str(), b.as_str(), t.as_str()])
        .collect();
    assert_eq!(pedidos, [[HOTFIX.rama, "develop", "TASK-001: Uno"]]);
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert!(wt.exists());
    assert_eq!(rev(&f, &bare, "v0.1.1^{commit}"), rev(&f, &bare, "main"));
    assert_eq!(rev(&f, &bare, "v0.1.1^{commit}^2"), sha);
    let cambios = f.crudo(&bare, &["diff", "--name-only", "v0.1.0", "v0.1.1"]);
    assert_eq!(cambios.trim(), "a.txt");
    assert_eq!(notas_de(&f, &bare, "v0.1.1"), "TASK-001 hotfix (#12)");
    // T1 (TASK-057b): la seccion de `v0.1.1`, con la linea del PR del
    // hotfix, encima de la de `v0.1.0`, byte a byte.
    assert_eq!(i.valor("changelog"), Some("escrito"));
    let d = &hoy[..10];
    let con_v011 = format!(
        "# Changelog\n\nLo genera tc2 al publicar (`tc2 release` y el `finish` de un hotfix) con las notas del tag; no se edita a mano.\n\n## v0.1.1 ({d})\n- TASK-001 hotfix (#12)\n\n## v0.1.0 ({d})\n- TASK-101 b (#2)\n- TASK-100 a (#1)\n"
    );
    assert_eq!(changelog_de(&f, &bare), con_v011);

    // finish 2: merge de la vuelta y solo entonces `terminada`.
    let m13 = format!(
        "Merge pull request #13 from o/{}\n\nTASK-001 vuelta",
        HOTFIX.rama
    );
    let doble = Rc::new(Apuntes {
        abiertos: vec![PrAbierto {
            numero: 13,
            base: "develop".to_owned(),
            ..pr
        }],
        puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
        mergear: Some(mergear(
            &f,
            &bare,
            "a-develop",
            (HOTFIX.rama, "develop"),
            &m13,
        )),
        ..Apuntes::default()
    });
    let i = finish(&g, &clon, &doble);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("pr"), None);
    assert_eq!(i.valor("tag"), Some("v0.1.1"));
    assert_eq!(i.valor("vuelta"), Some("13"));
    assert_eq!(*doble.merges.borrow(), [(13, sha.clone())]);
    assert!(doble.abiertos_nuevos.borrow().is_empty());
    assert_eq!(estado_en(&f, &bare), "terminada");
    let tags = f.crudo(&bare, &["tag", "-l"]);
    assert_eq!(tags.lines().collect::<Vec<_>>(), ["v0.1.0", "v0.1.1"]);
    // T2 (TASK-057b): repetir no cambia la seccion del parche.
    assert_eq!(i.valor("changelog"), Some("sin-cambios"));
    assert_eq!(changelog_de(&f, &bare), con_v011);

    // finish 3: converge sin pedir nada a la plataforma.
    let i = finish(&g, &clon, &Nada);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());

    // release `v0.2.0`: el arbol de `develop`, con la correccion, y solo la
    // nota del merge nuevo.
    let m14 = "Merge pull request #14 from o/feature/c\n\nTASK-102 c";
    merge_en_develop(&f, &clon, ("feature/c", "c1.txt"), m14);
    let i = release_en_verde(&f, &g, (&bare, &clon), "v0.2.0", 15);
    assert_eq!(i.valor("notas"), Some("1"));
    assert_eq!(notas_de(&f, &bare, "v0.2.0"), "TASK-102 c (#14)");
    assert_eq!(
        rev(&f, &bare, "v0.2.0^{tree}"),
        rev(&f, &bare, "develop^{tree}")
    );
    let correccion = f.crudo(&bare, &["show", "v0.2.0:a.txt"]);
    assert_eq!(correccion, "trabajo de la tarea\n");
    // T3 (TASK-057b): la seccion de `v0.2.0` encima, sin la vuelta `#13`, y
    // las de `v0.1.1` y `v0.1.0` intactas, byte a byte.
    assert_eq!(i.valor("changelog"), Some("escrito"));
    assert_eq!(
        changelog_de(&f, &bare),
        format!(
            "# Changelog\n\nLo genera tc2 al publicar (`tc2 release` y el `finish` de un hotfix) con las notas del tag; no se edita a mano.\n\n## v0.2.0 ({d})\n- TASK-102 c (#14)\n\n## v0.1.1 ({d})\n- TASK-001 hotfix (#12)\n\n## v0.1.0 ({d})\n- TASK-101 b (#2)\n- TASK-100 a (#1)\n"
        )
    );
}

/// T4 (TASK-057b): con `develop` mergeado a mano en `main`, el tag `v0.1.0`
/// puesto a mano sobre ese merge y publicado, y sin seccion en el
/// `CHANGELOG.md`, `release v0.1.0` converge sin plataforma (`Nada` hace
/// `panic!`) pero sale `ok` con `changelog=escrito` y la escribe.
#[test]
fn release_con_el_tag_a_mano_y_sin_seccion_la_escribe() {
    let f = Fixture::nueva("release-tag-a-mano-changelog");
    let g = f.git();
    let (bare, clon) = repo(&f);
    let m1 = "Merge pull request #1 from o/feature/a\n\nTASK-100 a";
    merge_en_develop(&f, &clon, ("feature/a", "a1.txt"), m1);
    mergear(&f, &bare, "a-mano", ("develop", "main"), "release a mano")();
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let tag = [
        "tag",
        "-a",
        "-m",
        "TASK-100 a (#1)",
        "v0.1.0",
        "origin/main",
    ];
    f.crudo(&clon, &tag);
    f.crudo(&clon, &["push", "-q", "origin", "v0.1.0"]);
    let hoy = tc2::fecha::instante(tc2::fecha::ahora());

    let i = lanzar(&g, &clon, &Nada, |e| release::release_en(e, "v0.1.0"));

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("changelog"), Some("escrito"));
    assert_eq!(
        changelog_de(&f, &bare),
        format!(
            "# Changelog\n\nLo genera tc2 al publicar (`tc2 release` y el `finish` de un hotfix) con las notas del tag; no se edita a mano.\n\n## v0.1.0 ({})\n- TASK-100 a (#1)\n",
            &hoy[..10]
        )
    );
}

/// T7b (CA1): un hotfix sin ningun tag de release en `main` sale `rechazada
/// motivo=sin-release-previa` sin conectar (`Nada` hace `panic!`) ni
/// escribir nada en el remoto.
#[test]
fn hotfix_sin_release_previa_rechaza_sin_conectar() {
    let f = Fixture::nueva("finish-hotfix-sin-release");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &HOTFIX);
    let antes = f.refs(&bare, &[]);

    let i = finish(&g, &clon, &Nada);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("sin-release-previa"));
    assert_eq!(i.valor("rama"), Some(HOTFIX.rama));
    assert_eq!(f.refs(&bare, &[]), antes);
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert!(wt.exists());
}

/// TASK-057a: dos tareas en revision a la vez, cerradas una tras otra con
/// `finish`; ningun commit de `develop` ni de la rama de estado toca
/// `CHANGELOG.md` (solo lo escribe quien publica una release).
#[test]
fn finish_de_dos_tareas_en_paralelo_no_toca_el_changelog() {
    let f = Fixture::nueva("finish-paralelo-changelog");
    let g = f.git();
    let (bare, clon, wt1) = en_revision(&f, &g, repo(&f), &FEATURE);
    let (bare, clon, wt2) = en_revision(&f, &g, (bare, clon), &FEATURE_2);
    for (caso, wt, n) in [(&FEATURE, &wt1, 12), (&FEATURE_2, &wt2, 13)] {
        let doble = Rc::new(Apuntes {
            abiertos: vec![PrAbierto {
                numero: n,
                ..pr_de(&f, wt)
            }],
            puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
            mergear: Some(mergear(
                &f,
                &bare,
                &format!("otro-{n}"),
                (caso.rama, "develop"),
                &format!("merge {}", caso.id),
            )),
            ..Apuntes::default()
        });
        let i = lanzar_finish(&g, &clon, &doble, |e| terminar::terminar_en(e, caso.id).0);
        assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
        assert_eq!(doble.merges.borrow().len(), 1, "{}", caso.id);
    }
    let merges = f.crudo(&bare, &["log", "--merges", "--format=%s", "develop"]);
    assert_eq!(
        merges.lines().collect::<Vec<_>>(),
        ["merge TASK-002", "merge TASK-001"]
    );
    for rama in ["develop", estado::RAMA] {
        assert_eq!(commits_con_changelog(&f, &bare, rama), "", "{rama}");
    }
}

/// C1 de TASK-184: `tc2 resultado` escribe el `## Resultado` que `finish`
/// exige. Sin el, `finish` rechaza; un fichero vacio da `uso motivo=vacio`
/// sin tocar la rama de estado; con texto, lo publica en el `tarea.md` y
/// `finish` termina la tarea.
#[test]
fn resultado_publica_y_finish_cierra() {
    let f = Fixture::nueva("resultado");
    let g = f.git();
    let (bare, clon, wt) = en_revision_con_hueco(&f, &g, repo(&f), &FEATURE);
    let sha = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    let informe = InformeTarea::nuevo(
        FEATURE.id,
        (12, &sha, 1),
        ("success", Dictamen::Verde),
        "r",
        Vec::new(),
    );
    let op = revision::GuardarRevision::nueva(FEATURE.id, &ana().unwrap(), &informe);
    let ctx = estado::Contexto::nuevo(&g, &clon, &catalogo, None);
    assert_eq!(estado::transaccion(&ctx, &op).resultado, Resultado::Ok);
    let otro = f.otro_clon(&bare, "otro");
    let rama = format!("origin/{RAMA}");
    f.crudo(&otro, &["merge", "-q", "--no-ff", "-m", "merge", &rama]);
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
    let doble = Rc::new(Apuntes::default());
    let i = finish(&g, &clon, &doble);
    assert_eq!(
        i.valor("motivo"),
        Some("resultado-sin-rellenar"),
        "{}",
        i.linea()
    );

    let resultado = |fichero: &Path| {
        let e = toma::Entorno {
            dir: &clon,
            git: &g,
            quien: &ana,
            catalogo: &catalogo,
            ahora: tc2::fecha::ahora(),
        };
        let args = vec![FEATURE.id.to_owned(), fichero.display().to_string()];
        ciclo::orden_resultado(&args, &e)
    };
    let carpeta = clon.parent().unwrap().to_path_buf();
    let vacio = carpeta.join("vacio.md");
    std::fs::write(&vacio, "\n").unwrap();
    let antes = rama_estado(&f, &bare);
    let i = resultado(&vacio);
    assert_eq!(
        (i.resultado, i.valor("motivo")),
        (Resultado::Uso, Some("vacio")),
        "{}",
        i.linea()
    );
    assert_eq!(rama_estado(&f, &bare), antes);

    let lleno = carpeta.join("resultado.md");
    std::fs::write(&lleno, "Hecho con tc2 resultado.\r\n").unwrap();
    let i = resultado(&lleno);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(
        md.contains("\n## Resultado\n\nHecho con tc2 resultado.\n\n"),
        "{md}"
    );
    assert_eq!(estado_en(&f, &bare), "en-revision");

    let i = finish(&g, &clon, &doble);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(estado_en(&f, &bare), "terminada");
}

/// C1 de TASK-175: `tc2 autorrevision` publica la linea 4D en el
/// `## Autorrevision` de la rama de estado; los argumentos sueltos tras el
/// id forman la linea. Sin linea, `uso motivo=sin-linea` sin tocar nada.
#[test]
fn autorrevision_publica_la_linea_4d() {
    let f = Fixture::nueva("autorrevision");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_con_hueco(&f, &g, repo(&f), &FEATURE);
    let anotar = |linea: &str| {
        let e = toma::Entorno {
            dir: &clon,
            git: &g,
            quien: &ana,
            catalogo: &catalogo,
            ahora: tc2::fecha::ahora(),
        };
        let mut args = vec![FEATURE.id.to_owned()];
        args.extend(linea.split_whitespace().map(str::to_owned));
        ciclo::orden_autorrevision(&args, &e)
    };
    let antes = rama_estado(&f, &bare);
    let i = anotar("");
    assert_eq!(
        (i.resultado, i.valor("motivo")),
        (Resultado::Uso, Some("sin-linea")),
        "{}",
        i.linea()
    );
    assert_eq!(rama_estado(&f, &bare), antes);

    let linea = "- 4D — e4dd026f: usos buscados, 3 tests mutados";
    let i = anotar(linea);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(
        md.contains(&format!("\n## Autorrevision\n\n{linea}\n\n")),
        "{md}"
    );
}

/// C1 de TASK-173: con la merge queue, `merge-pr` queda `esperando
/// motivo=en-cola` y `finish` tambien, con `pr=`, sin escribir el estado
/// (la tarea sigue `en-revision`). Cuando la cola mergea, el PR ya no esta
/// abierto y el siguiente `finish` cierra la tarea por la rama «sin PR».
#[test]
fn finish_con_merge_queue_espera_y_despues_cierra() {
    let f = Fixture::nueva("finish-cola");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let pr = pr_de(&f, &wt);
    let sha = pr.sha.clone();
    let antes = rama_estado(&f, &bare);
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr],
        puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
        en_cola: true,
        ..Apuntes::default()
    });

    let i = finish(&g, &clon, &doble);

    assert_eq!(
        (i.resultado, i.valor("motivo"), i.valor("pr")),
        (Resultado::Esperando, Some("en-cola"), Some("12")),
        "{}",
        i.linea()
    );
    assert_eq!(*doble.encolados.borrow(), [(12, sha)]);
    assert!(doble.merges.borrow().is_empty());
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);

    // La cola mergea en GitHub: el PR deja de estar abierto.
    mergear(&f, &bare, "otro", (RAMA, "develop"), "merge de la cola")();
    let sin_pr = Rc::new(Apuntes::default());
    let i = finish(&g, &clon, &sin_pr);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(estado_en(&f, &bare), "terminada");
}

/// C1 y C2 de TASK-174: el unico PR abierto de la rama va contra `main`:
/// `finish` da `rechazada motivo=base-distinta` con `base-pr=main`, sin
/// pedir puertas ni merge ni escribir el estado. Con otro PR de la misma
/// rama contra `develop`, mergea ese.
#[test]
fn finish_no_mergea_un_pr_contra_otra_base() {
    let f = Fixture::nueva("finish-base");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);
    let a_main = PrAbierto {
        numero: 7,
        base: "main".to_owned(),
        ..pr_de(&f, &wt)
    };
    let doble = Rc::new(Apuntes {
        abiertos: vec![a_main.clone()],
        ..Apuntes::default()
    });

    let i = finish(&g, &clon, &doble);

    assert_eq!(
        (i.resultado, i.valor("motivo")),
        (Resultado::Rechazada, Some("base-distinta")),
        "{}",
        i.linea()
    );
    assert_eq!(
        (i.valor("pr"), i.valor("base"), i.valor("base-pr")),
        (Some("7"), Some("develop"), Some("main"))
    );
    assert!(doble.modelos.borrow().is_empty());
    assert!(doble.merges.borrow().is_empty());
    assert_eq!(rama_estado(&f, &bare), antes);

    let a_develop = pr_de(&f, &wt);
    let doble = Rc::new(Apuntes {
        abiertos: vec![a_main, a_develop.clone()],
        puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
        mergear: Some(mergear(
            &f,
            &bare,
            "otro",
            (RAMA, "develop"),
            "merge TASK-001",
        )),
        ..Apuntes::default()
    });
    let i = finish(&g, &clon, &doble);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(*doble.merges.borrow(), [(12, a_develop.sha)]);
}

/// El check `revision-ia` que publico la App `99001` en el commit `sha` con
/// el titulo de `dictamen` (`verde` o `rojo`), como lo lee `leer-revision`.
fn revision_de(sha: &str, dictamen: &str) -> RevisionPublicada {
    let (conclusion, importantes) = match dictamen {
        "verde" => ("success", 0),
        _ => ("failure", 1),
    };
    RevisionPublicada {
        sha: sha.to_owned(),
        conclusion: conclusion.to_owned(),
        titulo: format!("revision-ia: {dictamen} (criticos=0 importantes={importantes} menores=0)"),
        resumen: format!("**Veredicto: {dictamen}**"),
        aceptados: Vec::new(),
    }
}

/// El doble de GitHub tras un merge a mano: el PR 12 mergeado y, en
/// `leer-revision`, `revision` para la App `origen`.
fn tras_merge(origen: u64, revision: tc2::plataforma::Paso<RevisionPublicada>) -> Rc<Apuntes> {
    Rc::new(Apuntes {
        pr_mergeado: Some(Ok(12)),
        revision: Some((origen, revision)),
        ..Apuntes::default()
    })
}

/// TASK-209d (criterio, GitHub): en `ci`, sin PR abierto y con la rama
/// mergeada a mano (sin informe guardado: `review` no llego a leer el
/// check), `finish` busca el PR mergeado con ese merge, lee su check
/// `revision-ia` con el `revisor_id` de la base, guarda el informe del
/// segundo padre del merge (`origen` de la CI) y cierra, sin `merge-pr`.
/// Repetir no pide nada a la plataforma (`Nada`).
#[test]
fn finish_en_ci_tras_merge_a_mano_lee_el_check_del_pr_mergeado() {
    let f = Fixture::nueva("finish-ci-a-mano");
    let g = f.git();
    let (bare, clon, wt) = en_revision_sin_informe(&f, &g, repo(&f), &FEATURE);
    let head = rev(&f, &wt, "HEAD");
    mergear_a_mano(&f, &bare, "persona");
    let merge = rev(&f, &bare, "develop");
    let doble = tras_merge(99001, Ok(revision_de(&head, "verde")));

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!((i.valor("rama"), i.valor("pr")), (Some(RAMA), None));
    assert_eq!(estado_en(&f, &bare), "terminada");
    let pedido = [RAMA, "develop", merge.as_str()].map(str::to_owned);
    assert_eq!(*doble.mergeados.borrow(), [pedido]);
    assert_eq!(*doble.lecturas.borrow(), [(12, 99001)]);
    assert_eq!(*doble.roles.borrow(), [Rol::Persona, Rol::Persona]);
    assert!(doble.merges.borrow().is_empty() && doble.modelos.borrow().is_empty());
    let json = f.crudo(
        &bare,
        &[
            "show",
            &format!(
                "{}:TASK-001/revision/revision-ia-{}.json",
                estado::RAMA,
                &head[..12]
            ),
        ],
    );
    let informe: InformeTarea = serde_json::from_str(&json).unwrap();
    assert_eq!((informe.sha.as_str(), informe.pr), (head.as_str(), 12));
    assert_eq!(informe.origen, tc2::hallazgos::Origen::Ci);
    assert_eq!(informe.veredicto, Dictamen::Verde);

    let i = finish(&g, &clon, &Nada);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
}

/// TASK-230 (MEN-1 de TASK-209d): atajo de idempotencia de `revisado_en_ci`.
/// En `ci`, con el informe `Ci` verde del `HEAD` ya guardado, la tarea aun
/// `en-revision` y el merge hecho a mano, `finish` cierra sin pedir nada a la
/// plataforma (`Nada` hace `panic!` si se conecta). Gemelo en `ci` de
/// `finish_sin_puertas_cierra_la_rama_mergeada_sin_conectar`.
#[test]
fn finish_en_ci_tras_merge_a_mano_con_el_informe_ya_guardado_no_conecta() {
    let f = Fixture::nueva("finish-ci-informe-guardado");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let head = rev(&f, &wt, "HEAD");
    // Precondiciones: sin ellas el test pasaria sin tocar el atajo.
    assert_eq!(estado_en(&f, &bare), "en-revision");
    let json = f.crudo(
        &bare,
        &[
            "show",
            &format!(
                "{}:TASK-001/revision/revision-ia-{}.json",
                estado::RAMA,
                &head[..12]
            ),
        ],
    );
    let informe: InformeTarea = serde_json::from_str(&json).unwrap();
    assert_eq!(informe.origen, tc2::hallazgos::Origen::Ci);
    assert_eq!(informe.veredicto, Dictamen::Verde);
    mergear_a_mano(&f, &bare, "persona");

    let i = finish(&g, &clon, &Nada);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!((i.valor("rama"), i.valor("pr")), (Some(RAMA), None));
    assert_eq!(estado_en(&f, &bare), "terminada");
}

/// TASK-209d: el modo y el `revisor_id` son los de la base de antes del
/// merge. Una rama que cambia `revisor_id` a otra App (que publica su
/// `revision-ia` en verde) o pasa la base a `modo_revision: local` (con su
/// informe `local` guardado) no cierra: el check de la App `99001` no esta,
/// `rechazada motivo=revision-ia-sin-terminar` y el estado intacto.
#[test]
fn finish_en_ci_tras_merge_a_mano_usa_la_base_de_antes_del_merge() {
    let otra_app = CONFIG_REVISOR.replace("revisor_id: 99001", "revisor_id: 424242");
    for (caso, config) in [("revisor", otra_app.as_str()), ("local", CONFIG_LOCAL)] {
        let f = Fixture::nueva(&format!("finish-ci-base-de-antes-{caso}"));
        let g = f.git();
        let (bare, clon, wt) = en_revision_sin_informe(&f, &g, repo(&f), &FEATURE);
        escribir(&wt, ".taskcode/config.yml", config);
        f.crudo(&wt, &["add", ".taskcode/config.yml"]);
        f.crudo(
            &wt,
            &["commit", "-q", "-m", "feat(TASK-001): la rama elige"],
        );
        f.crudo(&wt, &["push", "-q", "origin", RAMA]);
        let head = rev(&f, &wt, "HEAD");
        guardar_informe_de(&g, &clon, FEATURE.id, &ana().unwrap(), (&head, true));
        mergear_a_mano(&f, &bare, "persona");
        let antes = rama_estado(&f, &bare);
        let doble = tras_merge(424242, Ok(revision_de(&head, "verde")));

        let i = finish(&g, &clon, &doble);

        assert_eq!(
            (i.resultado, i.valor("motivo")),
            (Resultado::Rechazada, Some("revision-ia-sin-terminar")),
            "{caso}: {}",
            i.linea()
        );
        assert_eq!(i.valor("commit"), Some(head.as_str()), "{caso}");
        assert_eq!(*doble.lecturas.borrow(), [(12, 99001)], "{caso}");
        assert_eq!(estado_en(&f, &bare), "en-revision", "{caso}");
        assert_eq!(rama_estado(&f, &bare), antes, "{caso}");
    }
}

/// TASK-209d: con el PR ya mergeado, un check en rojo, cancelado (que no se
/// lee: `respuesta-invalida`), sin terminar o de otro commit no cierra:
/// `rechazada` con su motivo, nunca `esperando`, y el estado intacto.
#[test]
fn finish_en_ci_tras_merge_a_mano_sin_check_verde_del_commit_rechaza() {
    let f = Fixture::nueva("finish-ci-a-mano-rojo");
    let g = f.git();
    let (bare, clon, wt) = en_revision_sin_informe(&f, &g, repo(&f), &FEATURE);
    let head = rev(&f, &wt, "HEAD");
    mergear_a_mano(&f, &bare, "persona");
    let antes = rama_estado(&f, &bare);
    let invalida =
        Informe::nuevo("leer-revision", Resultado::Error).con("motivo", "respuesta-invalida");
    let pendiente = Informe::nuevo("leer-revision", Resultado::Esperando)
        .con("pr", "12")
        .con("motivo", "sin-check");
    let otro = "b".repeat(40);
    let casos = [
        (Ok(revision_de(&head, "rojo")), "revision-ia-no-verde"),
        (Err(invalida), "revision-ia-no-verde"),
        (Err(pendiente), "revision-ia-sin-terminar"),
        (
            Ok(revision_de(&otro, "verde")),
            "revision-ia-de-otro-commit",
        ),
    ];
    for (revision, motivo) in casos {
        let doble = tras_merge(99001, revision);

        let i = finish(&g, &clon, &doble);

        assert_eq!(
            (i.resultado, i.valor("motivo")),
            (Resultado::Rechazada, Some(motivo)),
            "{}",
            i.linea()
        );
        assert_eq!((i.valor("pr"), i.valor("rama")), (Some("12"), Some(RAMA)));
        assert_eq!(estado_en(&f, &bare), "en-revision", "{motivo}");
        assert_eq!(rama_estado(&f, &bare), antes, "{motivo}");
    }
}

/// TASK-209d: en `ci` ya no hay «sin PR y la rama en la base, `ok`». Una
/// rama cuya punta entro en `develop` sin un merge suyo (fast-forward, aun
/// con el informe de ese commit) da `rechazada motivo=sin-merge-de-la-rama`;
/// un squash (la punta no esta en `develop`), `rechazada motivo=sin-pr`. Sin
/// leer ningun check ni escribir.
#[test]
fn finish_en_ci_sin_merge_commit_de_la_rama_no_cierra() {
    let f = Fixture::nueva("finish-ci-ff");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);
    let otro = f.otro_clon(&bare, "persona");
    f.crudo(
        &otro,
        &["merge", "-q", "--ff-only", &format!("origin/{RAMA}")],
    );
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
    let doble = Rc::new(Apuntes::default());

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("sin-merge-de-la-rama"));
    assert_eq!(i.valor("commit"), Some(rev(&f, &wt, "HEAD").as_str()));
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);

    let f = Fixture::nueva("finish-ci-squash");
    let g = f.git();
    let (bare, clon, _wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);
    let otro = f.otro_clon(&bare, "persona");
    f.crudo(
        &otro,
        &["merge", "-q", "--squash", &format!("origin/{RAMA}")],
    );
    f.crudo(&otro, &["commit", "-q", "-m", "TASK-001 (squash)"]);
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
    let doble = Rc::new(Apuntes::default());

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("sin-pr"));
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
}

/// El adaptador de GitLab real como doble de `finish` (TASK-214): solo
/// `pr-mergeado` y `leer-revision` van a su API (el [`Mock`]); cualquier otra
/// operacion sigue en `panic!`.
#[derive(Clone)]
struct EnGitLab(Rc<GitLab>);

impl Parcial for EnGitLab {
    fn pr_mergeado(&self, rol: Rol, rama: &str, base: &str, merge: &str) -> Paso<u64> {
        self.0.pr_mergeado(rol, rama, base, merge)
    }
    fn leer_revision(&self, rol: Rol, pr: u64, origen: u64) -> Paso<RevisionPublicada> {
        self.0.leer_revision(rol, pr, origen)
    }
}

/// Remoto y clon con la configuracion del revisor 99001 en GitLab.
fn repo_gitlab(f: &Fixture) -> Repo {
    let config = CONFIG_REVISOR
        .replace("\"github\"", "\"gitlab\"")
        .replace("https://api.github.com", "https://gitlab.com/api/v4");
    assert_ne!(config, CONFIG_REVISOR);
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(
        &clon,
        &[(".taskcode/config.yml", config.as_str())],
        "config",
    );
    (bare, clon)
}

/// El proyecto 7 del adaptador de los tests, con su API.
const P: &str = "/api/v4/projects/7";

/// El titulo verde sin hallazgos de `tc2 hallazgos veredicto`.
const VERDE: &str = "revision-ia: verde (ronda=1 criticos=0 importantes=0 menores=0)";

/// GitLab tras un merge a mano: la lista de MR mergeados de [`RAMA`] (el 12
/// con `merge` como merge commit, salvo que `merge` sea `None`), el MR 12
/// con su head en `head` y los `estados` de `head`, con la persona.
fn gitlab_tras_merge(
    merge: Option<&str>,
    head: &str,
    estados: &serde_json::Value,
) -> (Mock, EnGitLab) {
    let mock = Mock::nuevo();
    let lista = match merge {
        Some(m) => serde_json::json!([{
            "iid": 12, "state": "merged", "source_branch": RAMA, "target_branch": "develop",
            "sha": head, "merge_commit_sha": m, "source_project_id": 7, "target_project_id": 7,
        }]),
        None => serde_json::json!([]),
    };
    mock.responder(
        "GET",
        &format!("{P}/merge_requests"),
        Simulada::json(200, &lista.to_string()),
    );
    let mr = serde_json::json!({
        "iid": 12, "state": "merged", "sha": head,
        "source_branch": RAMA, "target_branch": "develop",
    });
    mock.responder(
        "GET",
        &format!("{P}/merge_requests/12"),
        Simulada::json(200, &mr.to_string()),
    );
    mock.responder(
        "GET",
        &format!("{P}/repository/commits/{head}/statuses"),
        Simulada::json(200, &estados.to_string()),
    );
    let gl = adaptadores::gitlab(
        &mock.base(),
        "glpat_de_prueba",
        &[Rol::Persona],
        Personas::default(),
    );
    (mock, EnGitLab(Rc::new(gl)))
}

/// El status `revision-ia` de `autor` en `estado` con `descripcion`.
fn status_revision(
    id: u64,
    estado: &str,
    autor: u64,
    descripcion: Option<&str>,
) -> serde_json::Value {
    serde_json::json!({
        "id": id, "name": "revision-ia", "status": estado,
        "author": {"id": autor}, "description": descripcion,
    })
}

/// Las peticiones que llegaron al mock.
fn lineas(mock: &Mock) -> Vec<String> {
    mock.recibidas().into_iter().map(|r| r.linea).collect()
}

/// El informe guardado de la revision IA del commit `sha` en el remoto.
fn informe_guardado(f: &Fixture, bare: &Path, sha: &str) -> InformeTarea {
    let json = f.crudo(
        bare,
        &[
            "show",
            &format!(
                "{}:TASK-001/revision/revision-ia-{}.json",
                estado::RAMA,
                &sha[..12]
            ),
        ],
    );
    serde_json::from_str(&json).unwrap()
}

/// TASK-214 (criterio 1): en `ci` y GitLab, sin informe guardado y con la
/// rama mergeada a mano con merge commit, `finish` encuentra el MR mergeado
/// con ese merge, lee el status `revision-ia` verde que publico el revisor
/// de la base en su head (el adaptador real contra el doble HTTP), guarda
/// el informe `Ci` y cierra con tres lecturas y ninguna escritura en GitLab.
/// Repetir no pide nada (`Nada`).
#[test]
fn finish_en_ci_tras_merge_a_mano_en_gitlab_lee_el_status_del_mr_mergeado() {
    let f = Fixture::nueva("finish-ci-gitlab");
    let g = f.git();
    let (bare, clon, wt) = en_revision_sin_informe(&f, &g, repo_gitlab(&f), &FEATURE);
    let head = rev(&f, &wt, "HEAD");
    mergear_a_mano(&f, &bare, "persona");
    let merge = rev(&f, &bare, "develop");
    let estados = serde_json::json!([
        status_revision(30, "success", 4242, Some(VERDE)),
        status_revision(10, "success", 99001, Some(VERDE)),
    ]);
    let (mock, doble) = gitlab_tras_merge(Some(&merge), &head, &estados);

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!((i.valor("rama"), i.valor("pr")), (Some(RAMA), None));
    assert_eq!(estado_en(&f, &bare), "terminada");
    assert_eq!(
        lineas(&mock),
        [
            format!(
                "GET {P}/merge_requests?source_branch=feature%2Ftask-001-uno&target_branch=develop&state=merged&per_page=100"
            ),
            format!("GET {P}/merge_requests/12"),
            format!("GET {P}/repository/commits/{head}/statuses?all=true&per_page=100"),
        ]
    );
    let informe = informe_guardado(&f, &bare, &head);
    assert_eq!((informe.sha.as_str(), informe.pr), (head.as_str(), 12));
    assert_eq!(informe.origen, tc2::hallazgos::Origen::Ci);
    assert_eq!(informe.veredicto, Dictamen::Verde);

    let i = finish(&g, &clon, &Nada);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
}

/// TASK-214 (criterio 1): en GitLab, sin status verde legible del commit
/// mergeado no cierra: un rojo o un `success` sin titulo de tc2 (que no se
/// leen), un `incompleta` (que se lee y no es verde), un verde solo de otro
/// autor, el MR con otro head o sin MR
/// mergeado con ese merge commit. `rechazada` con su motivo y el estado
/// intacto, sin ninguna escritura en GitLab.
#[test]
fn finish_en_ci_tras_merge_a_mano_en_gitlab_sin_status_verde_rechaza() {
    let f = Fixture::nueva("finish-ci-gitlab-rechaza");
    let g = f.git();
    let (bare, clon, wt) = en_revision_sin_informe(&f, &g, repo_gitlab(&f), &FEATURE);
    let head = rev(&f, &wt, "HEAD");
    mergear_a_mano(&f, &bare, "persona");
    let merge = rev(&f, &bare, "develop");
    let antes = rama_estado(&f, &bare);
    let rojo = "revision-ia: rojo (ronda=1 criticos=0 importantes=1 menores=0)";
    let incompleta = "revision-ia: incompleta (ronda=1 criticos=0 importantes=0 menores=0)";
    let otro = "b".repeat(40);
    let verde_de = |autor| serde_json::json!([status_revision(10, "success", autor, Some(VERDE))]);
    let casos = [
        (
            Some(merge.as_str()),
            head.as_str(),
            serde_json::json!([status_revision(10, "failed", 99001, Some(rojo))]),
            "revision-ia-no-verde",
        ),
        (
            Some(merge.as_str()),
            head.as_str(),
            serde_json::json!([status_revision(10, "success", 99001, None)]),
            "revision-ia-no-verde",
        ),
        // Un `incompleta` se lee, pero no es verde.
        (
            Some(merge.as_str()),
            head.as_str(),
            serde_json::json!([status_revision(10, "failed", 99001, Some(incompleta))]),
            "revision-ia-no-verde",
        ),
        (
            Some(merge.as_str()),
            head.as_str(),
            verde_de(4242),
            "revision-ia-sin-terminar",
        ),
        (
            Some(merge.as_str()),
            otro.as_str(),
            verde_de(99001),
            "revision-ia-de-otro-commit",
        ),
        (None, head.as_str(), verde_de(99001), "sin-pr-mergeado"),
    ];
    for (lista, sha_mr, estados, motivo) in casos {
        let (mock, doble) = gitlab_tras_merge(lista, sha_mr, &estados);

        let i = finish(&g, &clon, &doble);

        assert_eq!(
            (i.resultado, i.valor("motivo")),
            (Resultado::Rechazada, Some(motivo)),
            "{}",
            i.linea()
        );
        assert_eq!(i.valor("rama"), Some(RAMA), "{motivo}");
        assert!(
            lineas(&mock).iter().all(|l| l.starts_with("GET ")),
            "{motivo}: {:?}",
            lineas(&mock)
        );
        assert_eq!(estado_en(&f, &bare), "en-revision", "{motivo}");
        assert_eq!(rama_estado(&f, &bare), antes, "{motivo}");
    }
}

/// TASK-214 (criterio 2, MEN-1 de TASK-209d): `finish` cortado entre su
/// propio merge y la escritura de `terminada`. El remoto queda como lo deja
/// `merge-pr` de GitLab (merge `--no-ff` cuyo segundo padre es el head) y la
/// rama de estado sin tocar; no se corta un proceso: se reproduce ese estado.
/// Con el informe `Ci` verde del head guardado (lo que deja `review`), el
/// reintento cierra sin pedir nada a GitLab (el mock sin rutas daria 404) y
/// el siguiente sale `sin-cambios`. Con el informe de una ronda anterior
/// (otro commit), el reintento lee el MR mergeado y su status y cierra.
#[test]
fn finish_en_gitlab_cortado_tras_su_merge_se_reanuda_y_cierra() {
    let f = Fixture::nueva("finish-gitlab-cortado");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo_gitlab(&f), &FEATURE);
    let head = rev(&f, &wt, "HEAD");
    assert_eq!(
        informe_guardado(&f, &bare, &head).origen,
        tc2::hallazgos::Origen::Ci
    );
    mergear_a_mano(&f, &bare, "merge-pr");
    assert_eq!(estado_en(&f, &bare), "en-revision");
    let mock = Mock::nuevo();
    let doble = EnGitLab(Rc::new(adaptadores::gitlab(
        &mock.base(),
        "glpat_de_prueba",
        &[Rol::Persona],
        Personas::default(),
    )));

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(estado_en(&f, &bare), "terminada");
    assert!(mock.recibidas().is_empty(), "{:?}", lineas(&mock));
    let i = finish(&g, &clon, &doble);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
    assert!(mock.recibidas().is_empty(), "{:?}", lineas(&mock));

    // Segunda fase: el informe guardado es de la ronda anterior.
    let f = Fixture::nueva("finish-gitlab-cortado-otra-ronda");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g, repo_gitlab(&f), &FEATURE);
    escribir(&wt, "b.txt", "ronda 2\n");
    f.crudo(&wt, &["add", "b.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "feat(TASK-001): ronda 2"]);
    f.crudo(&wt, &["push", "-q", "origin", RAMA]);
    let head = rev(&f, &wt, "HEAD");
    mergear_a_mano(&f, &bare, "merge-pr");
    let merge = rev(&f, &bare, "develop");
    let estados = serde_json::json!([status_revision(10, "success", 99001, Some(VERDE))]);
    let (mock, doble) = gitlab_tras_merge(Some(&merge), &head, &estados);

    let i = finish(&g, &clon, &doble);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(estado_en(&f, &bare), "terminada");
    assert_eq!(lineas(&mock).len(), 3, "{:?}", lineas(&mock));
    assert_eq!(
        informe_guardado(&f, &bare, &head).origen,
        tc2::hallazgos::Origen::Ci
    );
}

// --- TASK-245 (F11-9b): el camino confirmado (`finish --confirmar so`) ---

/// `finish` confirmado de TASK-001 en `dir`, con `ana` (el agente) como
/// `quien` del entorno, que el camino confirmado no usa.
fn finish_confirmado(g: &Git, dir: &Path, c: &tc2::presencia::Confirmacion<'_>) -> Informe {
    lanzar(g, dir, &Nada, |e| {
        terminar::terminar_confirmado(e, FEATURE.id, c).0
    })
}

/// T1.1 y T1.2 (C1, TASK-245) en `finish`, sin puertas y con la rama ya
/// mergeada por la persona: con cada veredicto que no concede, la linea
/// entera con su motivo, sin conectar (`Nada`), sin escribir y sin pedir el
/// token; con la confirmacion concedida y el token de la persona (control
/// positivo), cierra con `decidido_por: persona`, aunque el `quien` del
/// entorno sea el agente.
#[test]
fn t1_finish_confirmado_solo_cierra_con_la_confirmacion() {
    use comun::presencia::{
        Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, no_conceden, resolver,
    };
    let f = Fixture::nueva("finish-245-t1");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");
    // TASK-265: el camino confirmado trae `origin` antes del gesto (solo
    // mueve refs remotas); la huella se mide con el clon ya al dia.
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &clon);
    for (v, motivo) in no_conceden() {
        let r = Registro::default();
        let confirmador = Fijo::nuevo(v.clone(), &r);
        let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
        let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
        let usuario = f.carpeta_usuario();
        let c = tc2::presencia::Confirmacion {
            confirmador: &confirmador,
            fuente: &fuente,
            resolver: &resolver,
            carpeta_usuario: Some(&usuario),
        };
        let i = finish_confirmado(&g, &clon, &c);
        assert_eq!(
            i.linea(),
            format!("finish rechazada id=TASK-001 motivo={motivo}"),
            "{v:?}"
        );
        assert_eq!(f.huella(&bare, &clon), antes, "{v:?}");
        assert_eq!(r.lineas().len(), 1, "{:?}", r.lineas());
    }

    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    // TASK-246 (H5 de la ronda 1): con otra confirmacion del usuario en
    // marcha (`confirmacion.lock` tomado, TASK-266), `confirmacion-ocupada`
    // sin pedir el gesto ni escribir.
    let tomado = tc2::presencia::tomar_confirmacion(Some(&usuario), "finish", "TASK-001")
        .unwrap_or_else(|i| panic!("{}", i.linea()));
    let i = finish_confirmado(&g, &clon, &c);
    assert_eq!(
        i.linea(),
        "finish rechazada id=TASK-001 motivo=confirmacion-ocupada"
    );
    assert!(r.lineas().is_empty(), "{:?}", r.lineas());
    assert_eq!(f.huella(&bare, &clon), antes);
    drop(tomado);
    let i = finish_confirmado(&g, &clon, &c);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(estado_en(&f, &bare), "terminada");
    let md = f.crudo(
        &bare,
        &["show", &format!("{}:TASK-001/tarea.md", estado::RAMA)],
    );
    let fila = md
        .lines()
        .find(|l| l.contains(" | finish | "))
        .unwrap_or_else(|| panic!("{md}"));
    assert!(fila.contains(" | persona | "), "{fila}");
    let punta = rev(&f, &clon, &format!("origin/{RAMA}"));
    assert_eq!(
        r.lineas(),
        [
            format!("confirmar finish TASK-001 {punta}"),
            "token".to_owned(),
            "resolver".to_owned(),
        ]
    );
}

/// T2.1 (C2, el rechazo nuevo de `finish`): con la confirmacion concedida y
/// el token del agente, `rechazada motivo=identidad rol=persona` sin
/// escribir (como el `finish` de terminal desde TASK-285). Y con puertas
/// (`ci`), aun con la persona, `rechazada motivo=modo-revision modo=ci` sin
/// escribir (desacuerdo 5 del plan).
#[test]
fn t2_1_finish_confirmado_rechaza_al_agente_y_las_puertas() {
    use comun::presencia::{
        Fijo, Registro, TOKEN_AGENTE, TOKEN_PERSONA, Tokens, concedida, resolver,
    };
    let f = Fixture::nueva("finish-245-t21");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");
    // TASK-265: la huella con el clon ya al dia (se trae antes del gesto).
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let antes = f.huella(&bare, &clon);
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_AGENTE], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let i = finish_confirmado(&g, &clon, &c);
    assert_eq!(
        i.linea(),
        "finish rechazada id=TASK-001 motivo=identidad rol=persona"
    );
    assert_eq!(f.huella(&bare, &clon), antes);
    assert_eq!(estado_en(&f, &bare), "en-revision");

    let f = Fixture::nueva("finish-245-t21-ci");
    let g = f.git();
    let (bare, clon, _wt) = en_revision(&f, &g, repo(&f), &FEATURE);
    let antes = rama_estado(&f, &bare);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let i = finish_confirmado(&g, &clon, &c);
    assert_eq!(
        i.linea(),
        "finish rechazada id=TASK-001 motivo=modo-revision modo=ci"
    );
    assert_eq!(rama_estado(&f, &bare), antes);
}

// --- TASK-258: la punta firmada en el desafio se exige al cerrar ---

/// T2.1 (criterio 2, R1): sin puertas y con la rama mergeada en su punta P,
/// mientras la persona confirma P otro clon empuja X a la rama y la mergea
/// `--no-ff` en `develop`. `finish` trae, ve mergeada X y sale `rechazada
/// motivo=version-cambiada rama=<RAMA>` sin escribir: la tarea sigue
/// `en-revision`, la rama de estado igual y el desafio firmado es el de P.
#[test]
fn t258_finish_confirmado_con_la_punta_cambiada_tras_el_gesto_no_cierra() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("finish-258-t21");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");
    let p = rev(&f, &clon, &format!("origin/{RAMA}"));
    let antes = rama_estado(&f, &bare);
    let r = Registro::default();
    let confirmador = Fijo {
        durante: Box::new(|| {
            let otro = f.otro_clon(&bare, "intruso");
            f.crudo(&otro, &["checkout", "-q", RAMA]);
            escribir(&otro, "x.txt", "cambio tras el gesto\n");
            f.crudo(&otro, &["add", "x.txt"]);
            f.crudo(&otro, &["commit", "-q", "-m", "feat(TASK-001): x"]);
            f.crudo(&otro, &["push", "-q", "origin", RAMA]);
            f.crudo(&otro, &["checkout", "-q", "develop"]);
            let rama = format!("origin/{RAMA}");
            f.crudo(&otro, &["merge", "-q", "--no-ff", "-m", "merge x", &rama]);
            f.crudo(&otro, &["push", "-q", "origin", "develop"]);
        }),
        ..Fijo::nuevo(concedida(), &r)
    };
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };

    let i = finish_confirmado(&g, &clon, &c);

    assert_eq!(
        i.linea(),
        format!("finish rechazada id=TASK-001 motivo=version-cambiada rama={RAMA}")
    );
    let x = rev(&f, &clon, &format!("origin/{RAMA}"));
    assert_ne!(x, p);
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
    assert_eq!(
        r.lineas(),
        [
            format!("confirmar finish TASK-001 {p}"),
            "token".to_owned(),
            "resolver".to_owned(),
        ]
    );
}

/// T2.2 (criterio 2, D6): sin el worktree ni ninguna ref de la rama de la
/// tarea (ni `origin/<rama>` ni la local, y tampoco en el remoto: desde
/// TASK-265 se trae antes del gesto) no hay punta que confirmar:
/// `rechazada motivo=sin-punta` sin pedir el gesto ni el token y sin tocar
/// nada (huella intacta).
#[test]
fn t258_finish_confirmado_sin_punta_no_pide_el_gesto() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("finish-258-t22");
    let g = f.git();
    let (bare, clon, wt) = en_revision_local(&f, &g);
    f.crudo(
        &clon,
        &["worktree", "remove", "--force", wt.to_str().unwrap()],
    );
    f.crudo(&clon, &["branch", "-q", "-D", RAMA]);
    f.crudo(&bare, &["branch", "-q", "-D", RAMA]);
    let remota = format!("refs/remotes/origin/{RAMA}");
    f.crudo(&clon, &["update-ref", "-d", &remota]);
    let antes = f.huella(&bare, &clon);
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };

    let i = finish_confirmado(&g, &clon, &c);

    assert_eq!(i.linea(), "finish rechazada id=TASK-001 motivo=sin-punta");
    assert!(r.lineas().is_empty(), "{:?}", r.lineas());
    assert_eq!(f.huella(&bare, &clon), antes);
}

/// Criterio 2 de TASK-265: si otro clon empuja un commit a la rama de la
/// tarea y lo mergea en `develop` **antes** de lanzar `finish --confirmar
/// so` (este clon aun ve la punta P), `finish` trae antes del gesto, ve la
/// punta nueva y sale `rechazada motivo=version-cambiada` sin desafio, sin
/// token y sin escribir (la tarea sigue `en-revision`).
#[test]
fn t265_version_remota_distinta_no_pide_el_gesto() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("finish-265-remota");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");
    let p = rev(&f, &clon, &format!("origin/{RAMA}"));
    let otro = f.otro_clon(&bare, "intruso");
    f.crudo(&otro, &["checkout", "-q", RAMA]);
    escribir(&otro, "x.txt", "cambio antes de lanzar\n");
    f.crudo(&otro, &["add", "x.txt"]);
    f.crudo(&otro, &["commit", "-q", "-m", "feat(TASK-001): x"]);
    f.crudo(&otro, &["push", "-q", "origin", RAMA]);
    f.crudo(&otro, &["checkout", "-q", "develop"]);
    let rama = format!("origin/{RAMA}");
    f.crudo(&otro, &["merge", "-q", "--no-ff", "-m", "merge x", &rama]);
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
    assert_eq!(rev(&f, &clon, &format!("origin/{RAMA}")), p, "clon viejo");
    let antes = rama_estado(&f, &bare);
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };

    let i = finish_confirmado(&g, &clon, &c);

    assert_eq!(
        i.linea(),
        "finish rechazada id=TASK-001 motivo=version-cambiada"
    );
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_ne!(rev(&f, &clon, &format!("origin/{RAMA}")), p, "trajo");
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
}

/// M2 de la revision de TASK-265 (respalda la nota M1 de F11-2): si la rama
/// de la tarea solo esta en `origin` y este clon no la tenia (ni local, ni
/// `origin/<rama>`, ni worktree), la primera vez `finish --confirmar so`
/// trae, ve la punta frente a la vista `-` y sale `version-cambiada` sin
/// gesto ni token y sin escribir (no `sin-punta`, que daria mirarla antes
/// de traer). Relanzado, ya la tiene: pide un solo gesto, el de esa punta,
/// y cierra.
#[test]
fn t291_rama_solo_en_origin_da_version_cambiada_y_luego_el_gesto() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("finish-291-solo-origin");
    let g = f.git();
    let (bare, clon, wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");
    f.crudo(
        &clon,
        &["worktree", "remove", "--force", wt.to_str().unwrap()],
    );
    f.crudo(&clon, &["branch", "-q", "-D", RAMA]);
    let remota = format!("refs/remotes/origin/{RAMA}");
    f.crudo(&clon, &["update-ref", "-d", &remota]);
    let punta = rev(&f, &bare, RAMA);
    let antes = rama_estado(&f, &bare);
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };

    let i = finish_confirmado(&g, &clon, &c);
    assert_eq!(
        i.linea(),
        "finish rechazada id=TASK-001 motivo=version-cambiada"
    );
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(rama_estado(&f, &bare), antes);
    assert_eq!(rev(&f, &clon, &format!("origin/{RAMA}")), punta, "trajo");

    let i = finish_confirmado(&g, &clon, &c);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(estado_en(&f, &bare), "terminada");
    assert_eq!(
        r.lineas(),
        [
            format!("confirmar finish TASK-001 {punta}"),
            "token".to_owned(),
            "resolver".to_owned(),
        ]
    );
}

/// T2.3 (criterio 2, D3): un hotfix sin puertas con la confirmacion
/// concedida sale `rechazada motivo=carril-no-soportado rama=<hotfix>` antes
/// de integrar: sin conectar (`Nada` hace `panic!`) ni escribir en el remoto.
/// TASK-289 (criterio 3): y antes del gesto, tras el `fetch`: sin desafio ni
/// token (el registro vacio) y con la huella intacta.
#[test]
fn t258_finish_confirmado_de_un_hotfix_no_integra() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("finish-258-t23");
    let g = f.git();
    let (bare, clon, wt) = en_revision_sin_informe(&f, &g, repo_local(&f), &HOTFIX);
    let sha = rev(&f, &wt, "HEAD");
    guardar_informe_de(&g, &clon, HOTFIX.id, &ana().unwrap(), (&sha, true));
    // El camino confirmado trae `origin` antes del gesto (solo mueve refs
    // remotas); la huella se mide con el clon ya al dia.
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let huella = f.huella(&bare, &clon);
    let antes = f.refs(&bare, &[]);
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };

    let i = finish_confirmado(&g, &clon, &c);

    assert_eq!(
        i.linea(),
        format!(
            "finish rechazada id=TASK-001 motivo=carril-no-soportado rama={}",
            HOTFIX.rama
        )
    );
    assert_eq!(f.refs(&bare, &[]), antes);
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert!(wt.exists());
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(f.huella(&bare, &clon), huella);
}

/// TASK-289 (criterio 3, D3, R3): el carril se decide con lo traido, no con
/// la vista de antes del `fetch`. Otro clon publica `hotfix/task-001-uno` en
/// la misma punta que la feature y cambia a ella la rama de la tarea antes
/// de lanzar `finish --confirmar so` (este clon aun ve la feature): `finish`
/// trae y sale `rechazada motivo=carril-no-soportado rama=<hotfix>` sin
/// desafio ni token y sin escribir.
#[test]
fn t289_finish_confirmado_con_la_rama_cambiada_a_hotfix_antes_de_lanzar_no_pide_el_gesto() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("finish-289-antes");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    let otro = f.otro_clon(&bare, "intruso");
    let origen = format!("origin/{RAMA}");
    f.crudo(&otro, &["branch", "-q", HOTFIX.rama, &origen]);
    f.crudo(&otro, &["push", "-q", "origin", HOTFIX.rama]);
    f.cambiar_estado(&otro, "TASK-001/tarea.md", |md| {
        let md = md.unwrap_or_default();
        let de = format!("rama: \"{RAMA}\"");
        let a = format!("rama: \"{}\"", HOTFIX.rama);
        let nuevo = md.replacen(&de, &a, 1);
        assert_ne!(md, nuevo, "{md}");
        nuevo
    });
    let antes = rama_estado(&f, &bare);
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };

    let i = finish_confirmado(&g, &clon, &c);

    assert_eq!(
        i.linea(),
        format!(
            "finish rechazada id=TASK-001 motivo=carril-no-soportado rama={}",
            HOTFIX.rama
        )
    );
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
}

/// TASK-289 (criterio 3, D4): si durante el gesto otro clon cambia la rama
/// de la tarea a `hotfix/*` (con la confirmacion ya concedida de la punta
/// de la feature), `paso` lo vuelve a comprobar y sale `rechazada
/// motivo=carril-no-soportado rama=<hotfix>` sin integrar ni cerrar.
#[test]
fn t289_finish_confirmado_con_la_rama_cambiada_a_hotfix_durante_el_gesto_no_integra() {
    use comun::presencia::{Fijo, Registro, TOKEN_PERSONA, Tokens, concedida, resolver};
    let f = Fixture::nueva("finish-289-durante");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    let p = rev(&f, &clon, &format!("origin/{RAMA}"));
    let r = Registro::default();
    let confirmador = Fijo {
        durante: Box::new(|| {
            let otro = f.otro_clon(&bare, "intruso");
            f.cambiar_estado(&otro, "TASK-001/tarea.md", |md| {
                let md = md.unwrap_or_default();
                let de = format!("rama: \"{RAMA}\"");
                let a = format!("rama: \"{}\"", HOTFIX.rama);
                let nuevo = md.replacen(&de, &a, 1);
                assert_ne!(md, nuevo, "{md}");
                nuevo
            });
        }),
        ..Fijo::nuevo(concedida(), &r)
    };
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(7, "ana"));
    let usuario = f.carpeta_usuario();
    let c = tc2::presencia::Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };

    let i = finish_confirmado(&g, &clon, &c);

    assert_eq!(
        i.linea(),
        format!(
            "finish rechazada id=TASK-001 motivo=carril-no-soportado rama={}",
            HOTFIX.rama
        )
    );
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(
        r.lineas(),
        [
            format!("confirmar finish TASK-001 {p}"),
            "token".to_owned(),
            "resolver".to_owned(),
        ]
    );
}

// --- TASK-285 (N19): `finish` exige la persona por cualquier camino ---

/// T1 (criterio 1): sin puertas y con la rama ya mergeada por la persona,
/// el `finish` de terminal del agente sale `rechazada motivo=identidad
/// rol=persona` sin conectar (`Nada`), sin escribir y con la tarea en
/// `en-revision`. Con una identidad que no se resuelve (`cache=falta`), el
/// mismo rechazo conserva `cache=`.
#[test]
fn n19_finish_de_terminal_del_agente_se_rechaza_sin_escribir() {
    let f = Fixture::nueva("finish-285-t1");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");
    let antes = f.huella(&bare, &clon);

    let i = lanzar_como(&g, &clon, &ana, &Nada, |e| {
        terminar::terminar_en(e, FEATURE.id).0
    });
    assert_eq!(
        i.linea(),
        "finish rechazada id=TASK-001 motivo=identidad rol=persona"
    );
    assert_eq!(f.huella(&bare, &clon), antes);
    assert_eq!(estado_en(&f, &bare), "en-revision");

    let sin_cache = || -> Result<Quien, Informe> {
        Err(Informe::nuevo("identidad", Resultado::Rechazada)
            .con("motivo", "identidad")
            .con("cache", "falta"))
    };
    let i = lanzar_como(&g, &clon, &sin_cache, &Nada, |e| {
        terminar::terminar_en(e, FEATURE.id).0
    });
    assert_eq!(
        i.linea(),
        "finish rechazada id=TASK-001 motivo=identidad rol=persona cache=falta"
    );
    assert_eq!(f.huella(&bare, &clon), antes);
}

/// T2 (criterio 1, E2E): por el binario y sin terminal (quien lo lanza sale
/// de la cache de identidad: el agente), `finish` sale con codigo 3,
/// `rechazada motivo=identidad rol=persona` y el diagnostico de RR-04, y el
/// remoto queda intacto. Con la tarea aun `planificada`, prueba ademas que
/// la puerta va antes del cierre en seco (si no, el rechazo seria
/// `estado-no-valido`); que va antes del `fetch` lo fija la huella de
/// [`n19_finish_de_terminal_del_agente_se_rechaza_sin_escribir`].
#[test]
fn n19_finish_sin_tty_por_el_binario_rechaza_al_agente() {
    let f = Fixture::nueva("finish-285-t2");
    let (bare, a) = comun::remoto::planificada(&f);
    let antes = f.huella(&bare, &a);
    let (c, out, err) = comun::correr(&a, f.entorno_ssh(), &["finish", "TASK-001"]);
    assert_eq!(c, Some(3), "{out} {err}");
    assert_eq!(
        out.trim_end(),
        "finish rechazada id=TASK-001 motivo=identidad rol=persona"
    );
    assert!(err.contains("RR-04"), "{err}");
    assert_eq!(f.huella(&bare, &a), antes);
}

/// T3 (criterio 2): en el escenario de T1, el `finish` de terminal de la
/// persona cierra igual que antes: `ok`, `terminada` y la fila de `finish`
/// de `## Coste` con `persona`.
#[test]
fn n19_finish_de_terminal_de_la_persona_cierra_igual() {
    let f = Fixture::nueva("finish-285-t3");
    let g = f.git();
    let (bare, clon, _wt) = en_revision_local(&f, &g);
    mergear_a_mano(&f, &bare, "persona");

    let i = lanzar_finish(&g, &clon, &Nada, |e| terminar::terminar_en(e, FEATURE.id).0);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(estado_en(&f, &bare), "terminada");
    let md = tarea_en(&f, &bare);
    let fila = md
        .lines()
        .find(|l| l.contains(" | finish | "))
        .unwrap_or_else(|| panic!("{md}"));
    assert!(fila.contains(" | persona | "), "{fila}");
}
