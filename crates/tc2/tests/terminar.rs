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

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use comun::plataforma::{Doble, Parcial};
use comun::{CONFIG_REVISOR, Fixture, escribir};
use tc2::contrato::{Informe, Resultado};
use tc2::estado::{self, Operacion};
use tc2::git::Git;
use tc2::hallazgos::{Dictamen, InformeTarea};
use tc2::identidad::Quien;
use tc2::plataforma::{ModeloPuertas, Paso, Plataforma, PrAbierto, Rol, puertas};
use tc2::tarea::Documento;
use tc2::{ciclo, revision, terminar, toma};

const RAMA: &str = "feature/task-001-uno";

/// Estado de la plataforma doble: da `abiertos` y `puertas`, apunta los
/// roles, los modelos y los merges pedidos y, al mergear, corre `mergear`
/// (el merge de verdad en el remoto).
#[derive(Default)]
struct Apuntes {
    abiertos: Vec<PrAbierto>,
    puertas: Option<Informe>,
    roles: RefCell<Vec<Rol>>,
    modelos: RefCell<Vec<ModeloPuertas>>,
    merges: RefCell<Vec<(u64, String)>>,
    mergear: Option<Box<dyn Fn()>>,
}

impl Parcial for Rc<Apuntes> {
    fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
        self.roles.borrow_mut().push(rol);
        Ok(self.abiertos.clone())
    }
    fn estado_puertas(&self, rol: Rol, _: u64, modelo: &ModeloPuertas) -> Informe {
        self.roles.borrow_mut().push(rol);
        self.modelos.borrow_mut().push(modelo.clone());
        self.puertas
            .clone()
            .unwrap_or_else(|| Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Error))
    }
    fn merge_pr(&self, pr: u64, sha: &str) -> Informe {
        self.merges.borrow_mut().push((pr, sha.to_owned()));
        if let Some(m) = &self.mergear {
            m();
        }
        Informe::nuevo("merge-pr", Resultado::Ok)
    }
}

/// Plataforma a la que no se le puede pedir nada (cualquier operacion es
/// `panic!`).
#[derive(Clone)]
struct Nada;

impl Parcial for Nada {}

fn catalogo(a: &str) -> Option<Box<dyn Operacion>> {
    toma::desde_anotacion(a)
        .or_else(|| revision::desde_anotacion(a))
        .or_else(|| ciclo::desde_anotacion(a))
}

fn ana() -> Result<Quien, Informe> {
    Ok(Quien::Agente(comun::remoto::cuenta(7, "ana")))
}

/// Como [`en_revision_sin_informe`], con el informe en verde de la revision
/// IA de la cabeza de su rama guardado por `GuardarRevision` (lo que deja
/// `tc2 review`, con la seccion de la Regla 4D que exige `finish`,
/// TASK-055c).
fn en_revision(f: &Fixture, g: &Git) -> (PathBuf, PathBuf, PathBuf) {
    let (bare, clon, wt) = en_revision_sin_informe(f, g);
    let sha = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    let informe = InformeTarea::nuevo(
        "TASK-001",
        (12, &sha, 1),
        ("success", Dictamen::Verde),
        "r",
        Vec::new(),
    );
    let op = revision::GuardarRevision::nueva("TASK-001", &ana().unwrap(), &informe);
    let ctx = estado::Contexto::nuevo(g, &clon, &catalogo, None);
    let i = estado::transaccion(&ctx, &op);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    (bare, clon, wt)
}

/// Como [`en_revision_con_hueco`], con `## Resultado` relleno en la rama de
/// estado (lo que exige `finish`, F7-2), sin informe de la revision IA.
fn en_revision_sin_informe(f: &Fixture, g: &Git) -> (PathBuf, PathBuf, PathBuf) {
    let (bare, clon, wt) = en_revision_con_hueco(f, g);
    f.cambiar_estado(&clon, "TASK-001/tarea.md", |md| {
        let md = md.expect("TASK-001/tarea.md en la rama de estado");
        let Ok(Documento::Formato2(t, mut cuerpo)) = tc2::tarea::leer(&md) else {
            panic!("tarea.md sin leer: {md}");
        };
        let resultado = cuerpo
            .secciones
            .iter_mut()
            .find(|s| s.titulo == "Resultado");
        let resultado = resultado.expect("plantilla con ## Resultado");
        resultado.texto = "## Resultado\n\nHecho.\n\n".to_owned();
        t.escribir(&cuerpo)
    });
    (bare, clon, wt)
}

/// Remoto bare y clon con la configuracion del revisor en `develop` y
/// TASK-001 dada de alta, empezada por ana, con un commit publicado en su
/// rama y en `en-revision`, con `## Resultado` como en la plantilla.
fn en_revision_con_hueco(f: &Fixture, g: &Git) -> (PathBuf, PathBuf, PathBuf) {
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_REVISOR)], "config");
    let entrada = tc2::alta::entrada_de_args(&["Uno".to_owned()]).unwrap();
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
    let i = toma::start_en(&e, "TASK-001");
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let wt = clon.join(".taskcodetwo/worktrees/TASK-001");
    escribir(&wt, "a.txt", "trabajo de la tarea\n");
    f.crudo(&wt, &["add", "a.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "feat(TASK-001): a"]);
    f.crudo(&wt, &["push", "-q", "origin", RAMA]);
    let quien = ana().unwrap();
    let op = revision::Revisar::nueva("TASK-001", &quien, tc2::fecha::ahora());
    let i = estado::transaccion(&ctx, &op);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    (bare, clon, wt)
}

/// `finish TASK-001` en `dir` con la plataforma `p`.
fn finish<P: Parcial + Clone + 'static>(g: &Git, dir: &Path, p: &P) -> Informe {
    let base = toma::Entorno {
        dir,
        git: g,
        quien: &ana,
        catalogo: &catalogo,
        ahora: tc2::fecha::ahora(),
    };
    let p = p.clone();
    let conectar = move || -> Paso<Box<dyn Plataforma>> { Ok(Box::new(Doble(p.clone()))) };
    let e = revision::Entorno {
        base: &base,
        conectar: &conectar,
        esperas: &[],
        claude: None,
    };
    let i = terminar::terminar_en(&e, "TASK-001");
    eprintln!("  {}", i.linea());
    i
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

/// El PR 12 de la rama de la tarea con la cabeza de su worktree.
fn pr_de(f: &Fixture, wt: &Path) -> PrAbierto {
    PrAbierto {
        numero: 12,
        rama: RAMA.to_owned(),
        sha: f.crudo(wt, &["rev-parse", "HEAD"]).trim().to_owned(),
        borrador: false,
    }
}

/// T1 (CA1) y T1b: con un check en rojo, `rechazada` sin `merge-pr` ni
/// escritura y con el worktree en su sitio; `prs-abiertos` y
/// `estado-puertas` van con la persona y el modelo de `develop`.
#[test]
fn finish_con_check_rojo_sale_rechazada_sin_merge() {
    let f = Fixture::nueva("finish-rojo");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g);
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
    let (bare, clon, wt) = en_revision(&f, &g);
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

/// T4 (CA3) y T5 (CA4): en verde, `merge-pr` con el `sha` del PR, la tarea
/// `terminada` con su fila `finish` y el `ROADMAP.md` en el mismo commit, el
/// worktree quitado, la rama en `origin` y `develop` al dia; repetir sale
/// `sin-cambios` sin pedir nada a la plataforma.
#[test]
fn finish_en_verde_mergea_termina_y_repetir_converge() {
    let f = Fixture::nueva("finish-verde");
    let g = f.git();
    let (bare, clon, wt) = en_revision(&f, &g);
    let otro = f.otro_clon(&bare, "otro");
    let entorno = f.entorno();
    let pr = pr_de(&f, &wt);
    let sha = pr.sha.clone();
    let doble = Rc::new(Apuntes {
        abiertos: vec![pr],
        puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
        mergear: Some(Box::new(move || {
            let git = |args: &[&str]| comun::git::git_en(&otro, &entorno, args);
            git(&["fetch", "-q", "origin"]);
            let rama = format!("origin/{RAMA}");
            git(&["merge", "-q", "--no-ff", "-m", "merge TASK-001", &rama]);
            git(&["push", "-q", "origin", "develop"]);
        })),
        ..Apuntes::default()
    });

    let i = finish(&g, &clon, &doble);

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
    let worktrees = f.crudo(&clon, &["worktree", "list", "--porcelain"]);
    assert!(!worktrees.contains("TASK-001"), "{worktrees}");
    let rama = format!("refs/heads/{RAMA}");
    assert!(!f.refs(&bare, &[rama.as_str()]).is_empty());
    assert_eq!(
        f.crudo(&clon, &["rev-parse", "develop"]),
        f.crudo(&bare, &["rev-parse", "develop"])
    );

    // T5: repetir no pide nada a la plataforma (`Nada` hace `panic!`).
    let i = finish(&g, &clon, &Nada);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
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
    let (bare, clon, wt) = en_revision(&f, &g);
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
    let (bare, clon, _wt) = en_revision(&f, &g);
    let otro = f.otro_clon(&bare, "otro");
    f.crudo(
        &otro,
        &[
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "merge",
            &format!("origin/{RAMA}"),
        ],
    );
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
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
    let (bare, clon, wt) = en_revision_con_hueco(&f, &g);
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
    let (bare, clon, wt) = en_revision_sin_informe(&f, &g);
    let antes = rama_estado(&f, &bare);

    let i = finish(&g, &clon, &Nada);

    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("regla-4d-sin-informe"));
    assert_eq!(i.valor("arreglo"), Some("tc2 review TASK-001"));
    assert_eq!(estado_en(&f, &bare), "en-revision");
    assert_eq!(rama_estado(&f, &bare), antes);
    assert!(wt.exists());
}
