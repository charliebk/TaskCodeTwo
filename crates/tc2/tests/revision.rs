//! F6-2 (TASK-048): `tc2 review` con repos git reales (remoto bare y el
//! worktree de la tarea que deja `start`) y una plataforma doble que apunta
//! lo que le piden.
//!
//! - Criterio «PR enlazado»: el push llega al remoto, `abrir-pr` recibe la
//!   rama, `develop`, el titulo y el cuerpo con las rutas de la tarea, la
//!   tarea queda `en-revision` en la rama de estado y repetir sale
//!   `sin-cambios`.
//! - Requisito de F6-2 (identidad del agente): el push de `review` lleva la
//!   cabecera `Authorization: Basic` del entorno que da la plataforma
//!   (`entorno-push`); el remoto de push es el servidor simulado de
//!   `comun::http_mock` (`remote.origin.pushurl`), el de fetch el bare.
//!
//! F6-5 (TASK-051), criterio 2: con el check `revision-ia` terminado,
//! `review` guarda su informe en `TASK-NNN/revision/` de la rama de estado
//! (repetir no escribe nada); con el check pendiente, nada.
//!
//! F6-6 (TASK-052), criterio 1: `review` repetido guarda, antes de empujar,
//! el informe del head anterior del PR (la ronda anterior), con su ronda y
//! sus nuevos y cerrados.
//!
//! TASK-209a: sin puertas (`modo_revision: local`), `review --informe`
//! guarda la salida de `tc2 hallazgos veredicto` validada; lo que no lo es,
//! o el modo que no es `local` o no se lee, se rechaza sin escribir.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use comun::http_mock::{Mock, serie};
use comun::plataforma::{Doble, Parcial};
use comun::{CONFIG_REVISOR, Fixture, escribir, veredicto_local};
use tc2::contrato::{Informe, Resultado};
use tc2::estado::{self, Operacion};
use tc2::git::Git;
use tc2::identidad::Quien;
use tc2::plataforma::{
    LEER_REVISION, ModeloPuertas, Paso, Plataforma, PrAbierto, Proveedor, RevisionPublicada, Rol,
    Secreto, entorno_git, puertas,
};
use tc2::{revision, toma};

type Entorno = Vec<(OsString, OsString)>;

/// Estado de la plataforma doble (`Doble<Rc<Apuntes>>`): da `extra` como
/// entorno de push y abre un PR (el 12) la primera vez; apunta las URL y los
/// PR pedidos.
#[derive(Default)]
struct Apuntes {
    extra: Entorno,
    urls: RefCell<Vec<String>>,
    prs: RefCell<Vec<(String, String, String, String)>>,
    /// Lo que da `estado-puertas` (sin nada, un error); antes, en orden, lo
    /// de `cola_puertas` (F6-6: antes y despues del push).
    puertas: RefCell<Option<Informe>>,
    cola_puertas: RefCell<Vec<Informe>>,
    /// Lo que da `prs-abiertos` (sin nada, un error).
    abiertos: RefCell<Option<Vec<PrAbierto>>>,
    /// Lo que da `leer-revision` y cuantas veces se pidio.
    revision: RefCell<Option<RevisionPublicada>>,
    lecturas: RefCell<Vec<(u64, u64)>>,
    /// Base de la URL web que da url-pr (<base>/<pr>); sin ella, None.
    url: Option<String>,
}

/// Respuesta de una operacion sin dato en [`Apuntes`].
fn sin_dato(op: &str) -> Informe {
    Informe::nuevo(op, Resultado::Error)
}

impl Parcial for Rc<Apuntes> {
    fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
        assert_eq!(rol, Rol::Agente);
        self.abiertos
            .borrow()
            .clone()
            .ok_or_else(|| sin_dato("prs-abiertos"))
    }
    fn entorno_push(&self, url: &str) -> Paso<Entorno> {
        self.urls.borrow_mut().push(url.to_owned());
        Ok(self.extra.clone())
    }
    fn url_pr(&self, pr: u64) -> Option<String> {
        self.url.as_ref().map(|u| format!("{u}/{pr}"))
    }
    fn abrir_pr(&self, rama: &str, base: &str, titulo: &str, cuerpo: &str) -> Informe {
        let mut prs = self.prs.borrow_mut();
        let r = if prs.is_empty() {
            Resultado::Ok
        } else {
            Resultado::SinCambios
        };
        prs.push((rama.into(), base.into(), titulo.into(), cuerpo.into()));
        Informe::nuevo("abrir-pr", r).con("pr", "12")
    }
    fn estado_puertas(&self, _: Rol, _: u64, _: &ModeloPuertas) -> Informe {
        let mut cola = self.cola_puertas.borrow_mut();
        if !cola.is_empty() {
            return cola.remove(0);
        }
        self.puertas
            .borrow()
            .clone()
            .unwrap_or_else(|| sin_dato(puertas::ESTADO_PUERTAS))
    }
    fn leer_revision(&self, rol: Rol, pr: u64, origen: u64) -> Paso<RevisionPublicada> {
        assert_eq!(rol, Rol::Agente);
        self.lecturas.borrow_mut().push((pr, origen));
        self.revision
            .borrow()
            .clone()
            .ok_or_else(|| sin_dato(LEER_REVISION))
    }
}

fn catalogo(a: &str) -> Option<Box<dyn Operacion>> {
    toma::desde_anotacion(a).or_else(|| revision::desde_anotacion(a))
}

fn ana() -> Result<Quien, Informe> {
    Ok(Quien::Agente(comun::remoto::cuenta(7, "ana")))
}

const RAMA: &str = "feature/task-001-uno";

/// La seleccion de F6-3 en este repo: `a.txt` suelto va a la generica (S09),
/// que sin plugin instalado se quita con aviso (S14) y vuelve como suelo con
/// su aviso (S16: nunca queda sin revisora); sin configuracion en la base, el
/// aviso y la escala completa.
const SELECCION: &str = "revisoras=taskcodetwo:code-quality-reviewer modelo=sonnet reglas=M04,S09,S12,S14,S16 \
     avisos=config-de-base-no-leida,no-instalado:taskcodetwo:code-quality-reviewer";

/// Remoto bare y clon con TASK-001 dada de alta, empezada por ana (rama y
/// worktree de `start`) y con un commit en su worktree.
fn empezada(f: &Fixture, g: &Git) -> (PathBuf, PathBuf, PathBuf) {
    empezada_con(f, g, &["Uno"])
}

/// Como [`empezada`], con TASK-001 dada de alta con los argumentos `alta`.
fn empezada_con(f: &Fixture, g: &Git, alta: &[&str]) -> (PathBuf, PathBuf, PathBuf) {
    let (bare, clon) = f.remoto_y_clon();
    let alta: Vec<String> = alta.iter().map(|a| (*a).to_owned()).collect();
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
    let i = toma::start_en(&e, "TASK-001");
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let wt = clon.join(".taskcodetwo/worktrees/TASK-001");
    escribir(&wt, "a.txt", "trabajo de la tarea\n");
    f.crudo(&wt, &["add", "a.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "feat(TASK-001): a"]);
    (bare, clon, wt)
}

fn review(g: &Git, dir: &Path, doble: &Rc<Apuntes>, esperas: &[Duration]) -> Informe {
    review_como(g, dir, doble, esperas, &ana)
}

/// [`review`] lanzado por `quien`.
fn review_como(
    g: &Git,
    dir: &Path,
    doble: &Rc<Apuntes>,
    esperas: &[Duration],
    quien: &dyn Fn() -> Result<Quien, Informe>,
) -> Informe {
    review_con(g, dir, doble, (esperas, quien), None)
}

/// `review TASK-001 --informe <informe>` (TASK-209a), lanzado por ana.
fn review_local(g: &Git, dir: &Path, doble: &Rc<Apuntes>, informe: &Path) -> Informe {
    review_con(g, dir, doble, (&[], &ana), Some(informe))
}

/// [`review`] lanzado por `quien`, con `--informe` si se da.
fn review_con(
    g: &Git,
    dir: &Path,
    doble: &Rc<Apuntes>,
    (esperas, quien): (&[Duration], &dyn Fn() -> Result<Quien, Informe>),
    informe: Option<&Path>,
) -> Informe {
    let base = toma::Entorno {
        dir,
        git: g,
        quien,
        catalogo: &catalogo,
        ahora: tc2::fecha::ahora(),
    };
    let d = Rc::clone(doble);
    let conectar = move || -> Paso<Box<dyn Plataforma>> { Ok(Box::new(Doble(Rc::clone(&d)))) };
    let e = revision::Entorno {
        base: &base,
        conectar: &conectar,
        esperas,
        claude: None,
    };
    let i = revision::revision_en(&e, "TASK-001", informe);
    eprintln!("  {}", i.linea());
    i
}

/// Criterio «PR enlazado a la tarea» (integracion).
#[test]
fn review_empuja_abre_el_pr_y_pasa_a_en_revision() {
    let f = Fixture::nueva("review");
    let g = f.git();
    let (bare, clon, wt) = empezada(&f, &g);
    let doble = Rc::new(Apuntes::default());

    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(
        i.linea(),
        format!(
            "review ok id=TASK-001 rama={RAMA} pr=12 estado=en-revision revision-ia=sin-revisor {SELECCION}"
        )
    );
    // El push llego: la rama del remoto es la cabeza del worktree.
    let cabeza = f.crudo(&wt, &["rev-parse", "HEAD"]);
    assert_eq!(f.crudo(&bare, &["rev-parse", RAMA]), cabeza);
    // El entorno se pidio para la URL de origin (el bare).
    assert_eq!(doble.urls.borrow().len(), 1);
    assert!(
        doble.urls.borrow()[0].ends_with("remoto.git"),
        "{:?}",
        doble.urls.borrow()
    );
    // `abrir-pr`: rama, develop, titulo y cuerpo con las rutas de la tarea.
    let (rama, base, titulo, cuerpo) = doble.prs.borrow()[0].clone();
    assert_eq!((rama.as_str(), base.as_str()), (RAMA, "develop"));
    assert_eq!(titulo, "TASK-001: Uno");
    assert!(
        cuerpo.contains("`taskcodetwo/tareas:TASK-001/tarea.md"),
        "{cuerpo}"
    );
    assert!(
        cuerpo.contains("TASK-001/planificacion/plan-final.md"),
        "{cuerpo}"
    );
    // La tarea, en revision en la rama de estado, con su fila.
    let t = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(t.contains("estado: \"en-revision\""), "{t}");
    assert!(t.contains("| review | manual | agente |"), "{t}");
    // F6-3: la seleccion, anotada en `roles.revision` (con el suelo de S16).
    assert!(
        t.contains(
            "revision: {agente: \"general-purpose\", modelo: \"sonnet\", skills: [\"taskcodetwo:code-quality-reviewer\"]"
        ),
        "{t}"
    );

    // Repetir sin nada nuevo converge.
    let antes = f.crudo(&bare, &["rev-parse", estado::RAMA]);
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(
        i.linea(),
        format!(
            "review sin-cambios id=TASK-001 rama={RAMA} pr=12 estado=en-revision revision-ia=sin-revisor {SELECCION}"
        )
    );
    assert_eq!(f.crudo(&bare, &["rev-parse", estado::RAMA]), antes);
    // Desde el worktree de la tarea, lo mismo.
    let i = review(&g, &wt, &doble, &[]);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
}

/// TASK-198, criterio 2: la linea de exito de `review` termina en `url=` con
/// la URL del PR que da la plataforma, tambien al repetir (`sin-cambios`,
/// la rama del PR ya abierto) y en `--json`; el resto de claves no se mueve.
#[test]
fn review_dice_la_url_del_pr_al_final_tambien_al_repetir() {
    const URL: &str = "https://github.com/o/r/pull";
    let f = Fixture::nueva("review-url");
    let g = f.git();
    let (_bare, clon, _wt) = empezada(&f, &g);
    let doble = Rc::new(Apuntes {
        url: Some(URL.to_owned()),
        ..Apuntes::default()
    });

    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(
        i.linea(),
        format!(
            "review ok id=TASK-001 rama={RAMA} pr=12 estado=en-revision revision-ia=sin-revisor {SELECCION} url={URL}/12"
        )
    );
    assert!(
        i.json().contains(&format!("\"url\":\"{URL}/12\"")),
        "{}",
        i.json()
    );
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
    assert!(
        i.linea().ends_with(&format!(" url={URL}/12")),
        "{}",
        i.linea()
    );
}

/// TASK-198, riesgo 4: sin URL (otro host), `review` sigue en `ok` con
/// `pr=` y sin `url=`: la falta de URL nunca es un error tras abrir el PR.
#[test]
fn review_sin_url_sigue_ok_con_pr_y_sin_url() {
    let f = Fixture::nueva("review-sin-url");
    let g = f.git();
    let (_bare, clon, _wt) = empezada(&f, &g);
    let doble = Rc::new(Apuntes::default());

    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("pr"), Some("12"));
    assert_eq!(i.valor("url"), None, "{}", i.linea());
    assert!(!i.json().contains("\"url\""), "{}", i.json());
}

/// TASK-198, riesgo 1 (el unico dano irreversible): la URL sale del
/// adaptador, nunca de `origin`. Un `origin` con credenciales de verdad
/// (`https://usuario:token@host`) no se puede alcanzar sin red (`review`
/// lo lee y lo consulta), asi que `origin` es aqui una ruta local cuyo
/// nombre lleva el mismo texto (`usuario@tokensecreto`, `git@host`): si la
/// URL se copiara de `origin`, ni la linea ni `--json` estarian limpios.
/// La URL que sale es la del doble.
#[test]
fn review_no_copia_la_url_de_origin_con_credenciales() {
    for (n, nombre) in [
        ("usuario", "usuario@tokensecreto-host.git"),
        ("ssh", "git@host-ssh.git"),
    ] {
        let f = Fixture::nueva(&format!("review-url-origin-{n}"));
        let g = f.git();
        let (_bare, clon, _wt) = empezada(&f, &g);
        let actual = f.crudo(&clon, &["config", "remote.origin.url"]);
        let actual = PathBuf::from(actual.trim());
        let nueva = actual.with_file_name(nombre);
        std::fs::rename(&actual, &nueva).unwrap();
        f.crudo(
            &clon,
            &["config", "remote.origin.url", &nueva.to_string_lossy()],
        );
        let doble = Rc::new(Apuntes {
            url: Some("https://github.com/o/r/pull".to_owned()),
            ..Apuntes::default()
        });

        let i = review(&g, &clon, &doble, &[]);
        assert_eq!(i.resultado, Resultado::Ok, "{n}: {}", i.linea());
        // El doble vio `origin` con el texto sensible (el test prueba algo).
        assert!(doble.urls.borrow()[0].contains(nombre), "{n}");
        for salida in [i.linea(), i.json()] {
            for prohibido in ["tokensecreto", "usuario", "git@", "host"] {
                assert!(!salida.contains(prohibido), "{n}: {prohibido} en {salida}");
            }
        }
        assert_eq!(i.valor("url"), Some("https://github.com/o/r/pull/12"));
    }
}
/// TASK-056c T9 (CA3): `review` de un hotfix empuja su rama y abre su PR
/// contra `main`, no contra `develop`, y la tarea pasa a `en-revision`.
#[test]
fn review_de_un_hotfix_abre_el_pr_contra_main() {
    const HOTFIX: &str = "hotfix/task-001-uno";
    let f = Fixture::nueva("review-hotfix");
    let g = f.git();
    let (bare, clon, wt) = empezada_con(&f, &g, &["Uno", "--tipo", "hotfix"]);
    let doble = Rc::new(Apuntes::default());

    let i = review(&g, &clon, &doble, &[]);

    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("rama"), Some(HOTFIX));
    let cabeza = f.crudo(&wt, &["rev-parse", "HEAD"]);
    assert_eq!(f.crudo(&bare, &["rev-parse", HOTFIX]), cabeza);
    let (rama, base, titulo, _) = doble.prs.borrow()[0].clone();
    assert_eq!((rama.as_str(), base.as_str()), (HOTFIX, "main"));
    assert_eq!(titulo, "TASK-001: Uno");
    let t = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(t.contains("estado: \"en-revision\""), "{t}");
}

/// Requisito de F6-2: el push de `review` va con la identidad del agente
/// (la cabecera del entorno de la plataforma), no con la del puerto de la
/// transaccion; si falla, ni PR ni cambio de estado.
#[test]
fn el_push_de_review_lleva_la_cabecera_del_agente() {
    const TOKEN: &str = "ghs_token_del_agente_secreto";
    let _serie = serie();
    let f = Fixture::nueva("review-cabecera");
    let g = f.git();
    let (bare, clon, _wt) = empezada(&f, &g);
    let mock = Mock::nuevo();
    f.crudo(
        &clon,
        &[
            "config",
            "remote.origin.pushurl",
            &format!("{}/o/r.git", mock.base()),
        ],
    );
    let doble = Rc::new(Apuntes {
        extra: entorno_git(
            Proveedor::GitHub,
            &format!("{}/", mock.base()),
            &Secreto::nuevo(TOKEN),
            None,
        ),
        ..Apuntes::default()
    });

    let i = review(&g, &clon, &doble, &[Duration::ZERO, Duration::ZERO]);
    assert!(!i.resultado.es_exito(), "{}", i.linea());
    assert_eq!(i.comando, "review");
    assert!(doble.prs.borrow().is_empty(), "PR abierto sin push");
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("estado: \"en-curso\"")
    );

    let basica = STANDARD.encode(format!("x-access-token:{TOKEN}"));
    let recibidas = mock.recibidas();
    let refs = recibidas
        .iter()
        .find(|r| r.linea.starts_with("GET /o/r.git/info/refs"))
        .unwrap_or_else(|| panic!("git no llego al remoto: {recibidas:?}"));
    assert_eq!(
        refs.autorizacion.as_deref(),
        Some(format!("Basic {basica}").as_str())
    );
    // El puerto de la transaccion no lleva el token.
    assert!(!g.registro().join("\n").contains(TOKEN));
}

/// F6-5, criterio 2 (integracion con Git real): `review` guarda el informe
/// del check `revision-ia` ya terminado en la rama de estado; repetido sale
/// `sin-cambios`; con el check pendiente no escribe nada.
#[test]
fn review_guarda_el_informe_de_la_revision_ia() {
    let f = Fixture::nueva("review-informe");
    let g = f.git();
    let (bare, clon, wt) = empezada(&f, &g);
    // El origen del check en la configuracion de la base.
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_REVISOR)], "config");
    let cabeza = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    let sha12 = &cabeza[..12];
    let doble = Rc::new(Apuntes::default());
    let rama_estado = || f.crudo(&bare, &["rev-parse", estado::RAMA]);
    let en_estado = |ruta: &str| {
        f.crudo(
            &bare,
            &["ls-tree", "-r", "--name-only", estado::RAMA, "--", ruta],
        )
        .trim()
        .to_owned()
    };

    // Check pendiente: ni se lee la revision ni se escribe nada.
    *doble.puertas.borrow_mut() = Some(pendiente());
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert!(
        i.linea().contains(" revision-ia=pendiente revisoras="),
        "{}",
        i.linea()
    );
    assert!(!i.linea().contains("hallazgos="), "{}", i.linea());
    assert!(doble.lecturas.borrow().is_empty());
    assert_eq!(en_estado("TASK-001/revision"), "");

    // Terminado en rojo: se lee con el agente y se guarda.
    *doble.puertas.borrow_mut() = Some(rojo());
    let aceptado: tc2::hallazgos::AceptadoDe = serde_json::from_str(
        r#"{"revisora":"rev:a","hallazgo":{"id":"I1","severidad":"IMPORTANTE","clase":"contrato","fichero":"a.txt","linea":1,"descripcion":"falta | algo","evidencia":{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}}}"#,
    )
    .unwrap();
    *doble.revision.borrow_mut() = Some(RevisionPublicada {
        sha: cabeza.clone(),
        conclusion: "failure".to_owned(),
        titulo: "revision-ia: rojo (criticos=0 importantes=1 menores=0)".to_owned(),
        resumen: "**Veredicto: rojo**".to_owned(),
        aceptados: vec![aceptado.clone()],
    });
    let antes = rama_estado();
    let i = review(&g, &clon, &doble, &[]);
    let ruta = format!("TASK-001/revision/revision-ia-{sha12}.json");
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert!(
        i.linea().contains(&format!(
            " revision-ia=fallo hallazgos=rojo informe={ruta} ronda=1 nuevos=1 cerrados=0 sha={cabeza} revisoras="
        )),
        "{}",
        i.linea()
    );
    assert_eq!(*doble.lecturas.borrow(), [(12, 99001)]);
    assert_ne!(rama_estado(), antes);
    assert_eq!(
        en_estado("TASK-001/revision"),
        format!("{ruta}\nTASK-001/revision/revision-ia-{sha12}.md")
    );
    let json = f.crudo(&bare, &["show", &format!("{}:{ruta}", estado::RAMA)]);
    let leido: tc2::hallazgos::InformeTarea = serde_json::from_str(&json).unwrap();
    assert_eq!(
        (
            leido.tarea.as_str(),
            leido.pr,
            leido.sha.as_str(),
            leido.importantes
        ),
        ("TASK-001", 12, cabeza.as_str(), 1)
    );
    assert_eq!(leido.veredicto, tc2::hallazgos::Dictamen::Rojo);
    assert_eq!(leido.aceptados, [aceptado]);
    let md = f.crudo(
        &bare,
        &[
            "show",
            &format!("{}:TASK-001/revision/revision-ia-{sha12}.md", estado::RAMA),
        ],
    );
    assert!(md.contains("Veredicto: **rojo**"), "{md}");
    assert!(
        md.contains(r"| rev:a | 1 | abierto | I1 | IMPORTANTE | contrato | a.txt | 1 | borde | falta \| algo |"),
        "{md}"
    );

    // Repetir: el mismo informe, nada que escribir.
    let antes = rama_estado();
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
    assert!(
        i.linea()
            .contains(&format!("hallazgos=rojo informe={ruta}")),
        "{}",
        i.linea()
    );
    assert_eq!(rama_estado(), antes);

    // Un titulo que no es de tc2 (o una lectura que falla): sin-leer, sin
    // escribir.
    doble.revision.borrow_mut().as_mut().unwrap().titulo = "revision-ia: neutral (F6-4)".to_owned();
    let i = review(&g, &clon, &doble, &[]);
    assert!(
        i.linea()
            .contains(" revision-ia=fallo hallazgos=sin-leer revisoras="),
        "{}",
        i.linea()
    );
    assert_eq!(rama_estado(), antes);
}

fn rojo() -> Informe {
    Informe::nuevo("estado-puertas", Resultado::Rechazada)
        .con("motivo", "check-rojo")
        .con_lista("checks", vec!["revision-ia".to_owned()])
}

fn pendiente() -> Informe {
    Informe::nuevo("estado-puertas", Resultado::Esperando)
        .con_lista("falta", vec!["revision-ia".to_owned()])
}

fn aceptado(id: &str, severidad: &str, ronda: u32, estado: &str) -> tc2::hallazgos::AceptadoDe {
    serde_json::from_str(&format!(
        r#"{{"revisora":"rev:a","hallazgo":{{"id":"{id}","severidad":"{severidad}","clase":"contrato","fichero":"a.txt","linea":1,"descripcion":"d","evidencia":{{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}}}},"ronda":{ronda},"estado":"{estado}"}}"#
    ))
    .unwrap()
}

/// F6-6, criterio 1 (integracion con Git real): en cada `review` repetido,
/// antes de empujar, el informe del check del head anterior del PR (que
/// despues del push ya no se lee por el PR) queda en la rama de estado con su
/// ronda; tras dos rondas hay dos informes y la linea dice `ronda=2 nuevos=1
/// cerrados=1`.
#[test]
fn review_guarda_el_informe_del_head_anterior_antes_del_push() {
    let f = Fixture::nueva("review-rondas");
    let g = f.git();
    let (bare, clon, wt) = empezada(&f, &g);
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_REVISOR)], "config");
    let doble = Rc::new(Apuntes::default());
    let cabeza = || f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    let commit = |n: &str| {
        escribir(&wt, "a.txt", &format!("ronda {n}\n"));
        f.crudo(
            &wt,
            &["commit", "-q", "-am", &format!("feat(TASK-001): {n}")],
        );
    };
    let informe = |sha: &str| -> Option<tc2::hallazgos::InformeTarea> {
        let ruta = format!(
            "{}:TASK-001/revision/revision-ia-{}.json",
            estado::RAMA,
            &sha[..12]
        );
        let o = comun::git::git_intento(&bare, &f.entorno(), &["show", &ruta]);
        o.status
            .success()
            .then(|| serde_json::from_slice(&o.stdout).unwrap())
    };
    let pr = |sha: &str| {
        Some(vec![PrAbierto {
            numero: 12,
            rama: RAMA.to_owned(),
            base: "develop".to_owned(),
            sha: sha.to_owned(),
            borrador: false,
        }])
    };

    // Ronda 0: el primer review abre el PR; sin PR previo no hay nada que leer.
    *doble.puertas.borrow_mut() = Some(pendiente());
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let h1 = cabeza();
    assert!(doble.lecturas.borrow().is_empty());

    // El check de h1 (ronda 1) termina en rojo; se empuja h2: antes del push
    // se guarda el informe de h1; despues, el check de h2 esta pendiente.
    commit("2");
    let h2 = cabeza();
    *doble.abiertos.borrow_mut() = pr(&h1);
    *doble.cola_puertas.borrow_mut() = vec![rojo(), pendiente()];
    *doble.revision.borrow_mut() = Some(RevisionPublicada {
        sha: h1.clone(),
        conclusion: "failure".to_owned(),
        titulo: "revision-ia: rojo (ronda=1 criticos=0 importantes=1 menores=0)".to_owned(),
        resumen: "r1".to_owned(),
        aceptados: vec![aceptado("I1", "IMPORTANTE", 1, "abierto")],
    });
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert!(
        i.linea().contains(&format!(
            " revision-ia=pendiente hallazgos=rojo informe=TASK-001/revision/revision-ia-{}.json ronda=1 nuevos=1 cerrados=0 sha={h1} revisoras=",
            &h1[..12]
        )),
        "{}",
        i.linea()
    );
    assert_eq!(f.crudo(&bare, &["rev-parse", RAMA]).trim(), h2);
    let r1 = informe(&h1).unwrap_or_else(|| panic!("sin informe de h1"));
    assert_eq!((r1.ronda, r1.nuevos, r1.importantes), (1, 1, 1));

    // Ronda 2 en h2: cierra I1 y encuentra un MENOR nuevo; se empuja h3.
    commit("3");
    *doble.abiertos.borrow_mut() = pr(&h2);
    *doble.cola_puertas.borrow_mut() =
        vec![Informe::nuevo("estado-puertas", Resultado::Ok), pendiente()];
    *doble.revision.borrow_mut() = Some(RevisionPublicada {
        sha: h2.clone(),
        conclusion: "success".to_owned(),
        titulo: "revision-ia: verde (ronda=2 criticos=0 importantes=0 menores=2)".to_owned(),
        resumen: "r2".to_owned(),
        aceptados: vec![
            aceptado("I1", "IMPORTANTE", 1, "cerrado"),
            aceptado("N1", "MENOR", 2, "abierto"),
            aceptado("M0", "MENOR", 1, "abierto"),
        ],
    });
    let i = review(&g, &clon, &doble, &[]);
    assert!(
        i.linea().contains(&format!(
            " hallazgos=verde informe=TASK-001/revision/revision-ia-{}.json ronda=2 nuevos=1 cerrados=1 sha={h2} revisoras=",
            &h2[..12]
        )),
        "{}",
        i.linea()
    );
    let r2 = informe(&h2).unwrap_or_else(|| panic!("sin informe de h2"));
    assert_eq!(
        (
            r2.ronda,
            r2.nuevos,
            r2.persisten,
            r2.cerrados,
            r2.importantes
        ),
        (2, 1, 1, 1, 0)
    );
    // Los dos informes siguen en la rama de estado.
    assert!(informe(&h1).is_some());
    assert_eq!(*doble.lecturas.borrow(), [(12, 99001), (12, 99001)]);
}

/// IMP-2 de TASK-156 (A8-09): `review` de una tarea que lleva otra persona
/// se rechaza con el login de quien la lleva (`asignado=`), sin push, PR
/// ni cambio de estado.
#[test]
fn review_de_una_tarea_de_otra_persona_dice_quien_la_lleva() {
    let f = Fixture::nueva("review-otra-persona");
    let g = f.git();
    let (bare, clon, _wt) = empezada(&f, &g);
    let beto = || -> Result<Quien, Informe> { Ok(Quien::Agente(comun::remoto::cuenta(8, "beto"))) };
    let doble = Rc::new(Apuntes::default());
    let antes = f.crudo(&bare, &["rev-parse", estado::RAMA]);

    let i = review_como(&g, &clon, &doble, &[], &beto);
    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("de-otra-persona"), "{}", i.linea());
    assert_eq!(i.valor("asignado"), Some("ana"), "{}", i.linea());
    assert!(doble.prs.borrow().is_empty(), "PR abierto en un rechazo");
    assert_eq!(f.crudo(&bare, &["rev-parse", estado::RAMA]), antes);
}

/// IMP-2 de TASK-156 (A8-09): `review` de una tarea de la 0.16 (formato 1)
/// se rechaza con su arreglo, `arreglo=tc2 actualizar`.
#[test]
fn review_de_una_tarea_de_formato_1_da_su_arreglo() {
    let f = Fixture::nueva("review-formato-1");
    let g = f.git();
    let (bare, clon, _wt) = empezada(&f, &g);
    f.cambiar_estado(&clon, "TASK-001/tarea.md", |_| {
        "---\nid: TASK-001\ntitulo: \"Uno\"\ntipo: feature\nsprint: 0\netiquetas: []\n\
         complejidad: null\nmodelo_sugerido: sonnet\nestado: en-curso\nplan_aprobado: true\n\
         rama: feature/task-001-uno\nasignado_a: null\nagente_revisor: general-purpose\n\
         skills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\n\
         revision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\n\
         tokens_revision: null\ncreado: 2026-01-01\nactualizado: 2026-01-01\n\
         dependencias: []\n---\n"
            .to_owned()
    });
    let doble = Rc::new(Apuntes::default());
    let antes = f.crudo(&bare, &["rev-parse", estado::RAMA]);

    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("formato-1"), "{}", i.linea());
    assert_eq!(i.valor("arreglo"), Some("tc2 actualizar"), "{}", i.linea());
    assert!(doble.prs.borrow().is_empty(), "PR abierto en un rechazo");
    assert_eq!(f.crudo(&bare, &["rev-parse", estado::RAMA]), antes);
}

/// IMP-1 de TASK-060b (C1, integracion): con `rutas_metodo` en la config de
/// la base, una tarea aprobada con 2.0.0 cuyo diff toca una ruta del metodo
/// y sin `## Dato que lo motiva` sale `rechazada motivo=metodo-sin-dato`, sin
/// push, PR ni cambio de estado; con la seccion, `review` sigue.
#[test]
fn review_de_un_cambio_del_metodo_sin_dato_se_rechaza() {
    let f = Fixture::nueva("review-metodo-sin-dato");
    let g = f.git();
    let (bare, clon, wt) = empezada(&f, &g);
    f.subir_a_develop(
        &clon,
        &[(
            ".taskcode/config.yml",
            "---\nformato: 2\nrutas_metodo: ['a.txt']\n",
        )],
        "config",
    );
    // Aprobada con 2.0.0 (la columna de tc2 aun dice 0.0.0) y con la linea
    // 4D, que a partir de 2.0.0 tambien se exige.
    let sha = f
        .crudo(&wt, &["rev-parse", "--short=8", "HEAD"])
        .trim()
        .to_owned();
    let aprobada = |dato: &str| {
        let (dato, sha) = (dato.to_owned(), sha.clone());
        move |t: Option<String>| {
            let t = t.unwrap_or_default();
            let mut fuera = String::new();
            for l in t.split_inclusive('\n') {
                if l.starts_with("## Transiciones") {
                    fuera.push_str(&format!(
                        "## Autorrevision\n\n- 4D — {sha}: helper buscado; 1 test mutado\n\n{dato}"
                    ));
                }
                if l.contains("| start |") {
                    fuera.push_str(
                        "| 2026-12-08T00:00:00Z | approve | manual | persona | 2.0.0 |\n",
                    );
                }
                fuera.push_str(l);
            }
            fuera
        }
    };
    f.cambiar_estado(&clon, "TASK-001/tarea.md", aprobada(""));
    let doble = Rc::new(Apuntes::default());
    let antes = f.crudo(&bare, &["rev-parse", estado::RAMA]);

    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("metodo-sin-dato"), "{}", i.linea());
    assert!(doble.prs.borrow().is_empty(), "PR abierto en un rechazo");
    assert!(doble.urls.borrow().is_empty(), "push en un rechazo");
    assert_eq!(f.crudo(&bare, &["rev-parse", estado::RAMA]), antes);

    // Con el dato, sigue.
    f.cambiar_estado(&clon, "TASK-001/tarea.md", |t| {
        t.unwrap_or_default().replace(
            "## Transiciones",
            "## Dato que lo motiva\n\n- v2.0.0: rondas medias 2,4 -> 1,6\n\n## Transiciones",
        )
    });
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(doble.prs.borrow().len(), 1);
}

/// TASK-176 (C1, C2, C3): con el plan aprobado, `review` avisa de los
/// ficheros que el plan no cita y del diff que pasa de 10 lineas por minuto
/// estimado, sin rechazar: PR abierto, en revision y los avisos tambien en
/// `roles.revision`. Sin plan aprobado (las demas pruebas), ningun aviso.
#[test]
fn review_avisa_de_desviacion_y_diluvio_sin_bloquear() {
    let f = Fixture::nueva("review-4d");
    let g = f.git();
    let (bare, clon, wt) = empezada(&f, &g);
    // 12 lineas mas en un fichero que el plan no cita: 13 > 10 x 1 min.
    escribir(&wt, "b.txt", &"linea\n".repeat(12));
    f.crudo(&wt, &["add", "b.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "feat(TASK-001): b"]);
    f.cambiar_estado(&clon, "TASK-001/tarea.md", |t| {
        t.unwrap_or_default()
            .replace("plan_aprobado: false", "plan_aprobado: true")
    });
    f.cambiar_estado(&clon, "TASK-001/planificacion/plan-final.md", |_| {
        "# Plan\n\nDuracion estimada: 1 min\n\nToca `a.txt`.\n".to_owned()
    });
    let doble = Rc::new(Apuntes::default());

    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert!(
        i.linea().ends_with(
            " avisos=config-de-base-no-leida,no-instalado:taskcodetwo:code-quality-reviewer,\
             desviacion:b.txt,diluvio:13/10"
        ),
        "{}",
        i.linea()
    );
    assert_eq!(doble.prs.borrow().len(), 1);
    let t = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(t.contains("estado: \"en-revision\""), "{t}");
    assert!(t.contains("\"desviacion:b.txt\", \"diluvio:13/10\""), "{t}");
}

/// TASK-234 (friccion 7): una ruta que el plan no cita pero la tarea cita en
/// sus `## Criterios de aceptacion` no da `desviacion:` en `review`.
#[test]
fn review_cuenta_las_rutas_de_los_criterios_como_citadas() {
    let f = Fixture::nueva("review-criterios");
    let g = f.git();
    let (_bare, clon, wt) = empezada(&f, &g);
    escribir(&wt, "b.txt", &"linea\n".repeat(12));
    f.crudo(&wt, &["add", "b.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "feat(TASK-001): b"]);
    f.cambiar_estado(&clon, "TASK-001/tarea.md", |t| {
        let t = t.unwrap_or_default();
        let con = t
            .replace("plan_aprobado: false", "plan_aprobado: true")
            .replacen(
                "## Criterios de aceptacion\n",
                "## Criterios de aceptacion\n\n- [ ] `b.txt` existe\n",
                1,
            );
        assert!(con.contains("`b.txt` existe"), "sin seccion de criterios");
        con
    });
    f.cambiar_estado(&clon, "TASK-001/planificacion/plan-final.md", |_| {
        "# Plan\n\nDuracion estimada: 1 min\n\nToca `a.txt`.\n".to_owned()
    });
    let doble = Rc::new(Apuntes::default());
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert!(!i.linea().contains("desviacion:"), "{}", i.linea());
    assert!(i.linea().contains("diluvio:13/10"), "{}", i.linea());
}

/// Configuracion de la base sin puertas (TASK-209a).
const CONFIG_LOCAL: &str = "---\nformato: 2\nmodo_revision: local\n";

/// TASK-209a, criterio 1 (integracion con Git real): sin puertas
/// (`modo_revision: local`), `review --informe` guarda la salida de `tc2
/// hallazgos veredicto` en la rama de estado, en la ruta del informe de la
/// CI y con `origen: local`, sin leer ningun check; repetido sale
/// `sin-cambios`. Una salida en prosa, o con un aceptado sin evidencia o
/// con la evidencia incompleta, se rechaza sin escribir nada: ni push, ni
/// PR, ni rama de estado.
#[test]
fn review_local_guarda_el_informe_validado_y_rechaza_el_que_no_lo_es() {
    let f = Fixture::nueva("review-local");
    let g = f.git();
    let (bare, clon, wt) = empezada(&f, &g);
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_LOCAL)], "config");
    let doble = Rc::new(Apuntes::default());
    let rama_estado = || f.crudo(&bare, &["rev-parse", estado::RAMA]);
    let dir = veredicto_local(&f, "respuesta-importante.md");

    // Lo que no es la salida de `veredicto`: rechazo antes de empujar.
    let check: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("check.json")).unwrap()).unwrap();
    let raw = check["output"]["annotations"][0]["raw_details"]
        .as_str()
        .unwrap()
        .to_owned();
    let tocado = |quitar: &dyn Fn(&mut serde_json::Value)| -> String {
        let mut a: serde_json::Value = serde_json::from_str(&raw).unwrap();
        quitar(&mut a["hallazgo"]);
        let mut c = check.clone();
        c["output"]["annotations"][0]["raw_details"] = a.to_string().into();
        c.to_string()
    };
    let sin_evidencia = tocado(&|h| {
        h.as_object_mut().unwrap().remove("evidencia");
    });
    let incompleta = tocado(&|h| {
        h["evidencia"].as_object_mut().unwrap().remove("test");
    });
    let malo = f.raiz.join("malo");
    std::fs::create_dir_all(&malo).unwrap();
    let antes = rama_estado();
    for (contenido, causa) in [
        (
            "La revisora encontro un IMPORTANTE en a.txt.\n",
            "no-es-veredicto",
        ),
        (sin_evidencia.as_str(), "aceptado-invalido"),
        (incompleta.as_str(), "aceptado-invalido"),
    ] {
        std::fs::write(malo.join("check.json"), contenido).unwrap();
        let i = review_local(&g, &clon, &doble, &malo);
        assert_eq!(
            (i.resultado, i.valor("motivo"), i.valor("causa")),
            (Resultado::Rechazada, Some("informe-invalido"), Some(causa)),
            "{}",
            i.linea()
        );
    }
    assert_eq!(rama_estado(), antes);
    assert!(doble.urls.borrow().is_empty() && doble.prs.borrow().is_empty());
    assert_eq!(f.crudo(&bare, &["branch", "--list", RAMA]).trim(), "");

    // La salida de `veredicto`: guardada por el punto unico, sin check.
    let cabeza = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    let ruta = format!("TASK-001/revision/revision-ia-{}.json", &cabeza[..12]);
    let i = review_local(&g, &clon, &doble, &dir);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert!(
        i.linea().contains(&format!(
            " revision-ia=local hallazgos=rojo informe={ruta} ronda=1 nuevos=1 cerrados=0 sha={cabeza} revisoras="
        )),
        "{}",
        i.linea()
    );
    assert!(doble.lecturas.borrow().is_empty());
    let json = f.crudo(&bare, &["show", &format!("{}:{ruta}", estado::RAMA)]);
    let leido: tc2::hallazgos::InformeTarea = serde_json::from_str(&json).unwrap();
    assert_eq!(leido.origen, tc2::hallazgos::Origen::Local);
    assert_eq!(
        (leido.pr, leido.sha.as_str(), leido.importantes),
        (12, cabeza.as_str(), 1)
    );
    assert_eq!(leido.veredicto, tc2::hallazgos::Dictamen::Rojo);
    let md = f.crudo(
        &bare,
        &[
            "show",
            &format!("{}:{}", estado::RAMA, ruta.replace(".json", ".md")),
        ],
    );
    assert!(md.contains("Origen: revision local"), "{md}");

    // Repetir: el mismo informe, nada que escribir.
    let antes = rama_estado();
    let i = review_local(&g, &clon, &doble, &dir);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
    assert_eq!(rama_estado(), antes);
    // Sin `--informe`, sin puertas no hay check que leer. TASK-209b (cambio
    // de expectativa de la 209a): la linea dice el informe ya guardado del
    // head, sin escribir nada, para que `auto` sepa que esta revisado.
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
    assert!(
        i.linea().contains(&format!(
            " revision-ia=local hallazgos=rojo informe={ruta} ronda=1 nuevos=1 cerrados=0 sha={cabeza} revisoras="
        )),
        "{}",
        i.linea()
    );
    assert_eq!(rama_estado(), antes);
    assert!(doble.lecturas.borrow().is_empty());
    // Un commit nuevo en la rama: su head no tiene informe y la linea no
    // lleva `hallazgos=` (nunca el del head anterior).
    escribir(&wt, "b.txt", "otro\n");
    f.crudo(&wt, &["add", "b.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "feat(TASK-001): otro"]);
    let i = review(&g, &clon, &doble, &[]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert!(
        i.linea().contains(" revision-ia=local revisoras="),
        "{}",
        i.linea()
    );
    assert_eq!(i.valor("hallazgos"), None, "{}", i.linea());
}

/// TASK-232, criterio 2 (integracion con Git real): sin CI, `tc2 hallazgos
/// ronda --tarea TASK-001 --local` saca la ronda anterior del informe local
/// guardado (ronda 2, incremental, con el IMPORTANTE abierto, y los ficheros
/// cambiados de git); `veredicto --ronda` pone `ronda=2` y `review --informe`
/// la guarda. Una segunda revision que se olvida de ese paso (ronda 1 otra
/// vez) se rechaza con `ronda-repetida` y su arreglo, sin escribir nada.
#[test]
fn review_local_segunda_ronda_sale_de_la_primera_y_la_repetida_se_rechaza() {
    let f = Fixture::nueva("review-local-ronda");
    let g = f.git();
    let (bare, clon, wt) = empezada(&f, &g);
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_LOCAL)], "config");
    let doble = Rc::new(Apuntes::default());
    let rama_estado = || f.crudo(&bare, &["rev-parse", estado::RAMA]);
    let dir1 = veredicto_local(&f, "respuesta-importante.md");
    let i = review_local(&g, &clon, &doble, &dir1);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let cabeza1 = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();

    // Una correccion en la rama: otro commit, otra revision.
    escribir(&wt, "b.txt", "arreglo\n");
    f.crudo(&wt, &["add", "b.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "fix(TASK-001): arreglo"]);

    // Olvidar el paso de la ronda: sale ronda 1 y se rechaza.
    let dir_sin = veredicto_local(&f, "respuesta-importante.md");
    let antes = rama_estado();
    let i = review_local(&g, &clon, &doble, &dir_sin);
    assert_eq!(
        (i.resultado, i.valor("motivo")),
        (Resultado::Rechazada, Some("ronda-repetida")),
        "{}",
        i.linea()
    );
    assert_eq!(
        i.valor("arreglo"),
        Some("tc2 hallazgos ronda --tarea TASK-001 --local --salida <carpeta>")
    );
    // TASK-256 C5: el diagnostico da los pasos completos, en orden.
    let d = i.diagnostico_en(tc2::i18n::Idioma::Es).unwrap_or_default();
    let mut desde = 0;
    for paso in [
        "`tc2 hallazgos ronda --tarea TASK-001 --local --salida <carpeta>`",
        "`tc2 revisoras --rutas <rutas> --tarea TASK-001 --detalle <carpeta>/detalle.json`",
        "`tc2 hallazgos abiertos --ronda <carpeta>/ronda.json --detalle",
        "`tc2 hallazgos validar --respuesta",
        "--abiertos <carpeta>/abiertos/abiertos-<i>.json",
        "`tc2 hallazgos veredicto --salida <informe>",
        "--ronda <carpeta>/ronda.json`",
        "`tc2 review TASK-001 --informe <informe>`",
    ] {
        let pos = d[desde..].find(paso).map(|p| p + desde);
        assert!(pos.is_some(), "falta en orden {paso}: {d}");
        desde = pos.unwrap_or_default() + paso.len();
    }
    assert_eq!(rama_estado(), antes);

    // `hallazgos ronda --local`: la ronda 2 desde el informe guardado.
    let dir_ronda = f.raiz.join("ronda-local");
    let o = comun::orden_tc2()
        .envs(f.entorno())
        .current_dir(&wt)
        .args(["hallazgos", "ronda", "--tarea", "TASK-001", "--local"])
        .arg("--salida")
        .arg(&dir_ronda)
        .output()
        .unwrap();
    let (codigo, linea, err) = comun::partes(&o);
    assert_eq!(codigo, Some(0), "{linea}{err}");
    assert!(
        linea.starts_with(&format!(
            "hallazgos ok ronda=2 modo=incremental anterior={} abiertos=1",
            &cabeza1[..12]
        )),
        "{linea}"
    );
    let ronda: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir_ronda.join("ronda.json")).unwrap())
            .unwrap();
    assert_eq!(ronda["sha_anterior"], cabeza1.as_str());

    // `veredicto --ronda` pone ronda=2 en el titulo y `review --informe` la guarda.
    let validados = dir1.parent().unwrap().join("validados.json");
    let dir2 = f.raiz.join("veredicto-ronda-2");
    let s = tc2::hallazgos::orden::orden(
        &[
            "veredicto".to_owned(),
            "--salida".to_owned(),
            dir2.display().to_string(),
            "--hallazgos".to_owned(),
            validados.display().to_string(),
            "--ronda".to_owned(),
            dir_ronda.join("ronda.json").display().to_string(),
        ],
        false,
        tc2::i18n::Idioma::Es,
    );
    assert_eq!(s.codigo, 0, "{} {}", s.stdout, s.stderr);
    let cabeza2 = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    let i = review_local(&g, &clon, &doble, &dir2);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let ruta = format!("TASK-001/revision/revision-ia-{}.json", &cabeza2[..12]);
    let json = f.crudo(&bare, &["show", &format!("{}:{ruta}", estado::RAMA)]);
    let leido: tc2::hallazgos::InformeTarea = serde_json::from_str(&json).unwrap();
    assert_eq!((leido.ronda, leido.sha.as_str()), (2, cabeza2.as_str()));
}

/// TASK-232 (H2 de la revision 1, integracion con Git real): los ficheros
/// cambiados que calcula `hallazgos ronda --local` sin `--rutas` se ven en el
/// modo. Tras un verde con un MENOR abierto en `src/calculo.rs`: un commit
/// que solo toca ese fichero es una ronda `ligera` (ronda 1); si ademas
/// cambia otro, `incremental` (ronda 2); en las dos se cierra el MENOR del
/// fichero cambiado (`abiertos=0`). Con la lista vacia (`all` de nada)
/// saldria `ligera` sin mirar el codigo.
#[test]
fn ronda_local_mira_los_ficheros_cambiados_de_git() {
    let f = Fixture::nueva("review-local-cambiados");
    let g = f.git();
    let (_bare, clon, wt) = empezada(&f, &g);
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", CONFIG_LOCAL)], "config");
    let doble = Rc::new(Apuntes::default());
    let verde = veredicto_local(&f, "respuesta-menor.md");
    let i = review_local(&g, &clon, &doble, &verde);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let cabeza1 = f.crudo(&wt, &["rev-parse", "HEAD"]).trim().to_owned();
    let ronda = |n: u32| -> String {
        let salida = f.raiz.join(format!("ronda-{n}"));
        let o = comun::orden_tc2()
            .envs(f.entorno())
            .current_dir(&wt)
            .args(["hallazgos", "ronda", "--tarea", "TASK-001", "--local"])
            .arg("--salida")
            .arg(&salida)
            .output()
            .unwrap();
        let (codigo, linea, err) = comun::partes(&o);
        assert_eq!(codigo, Some(0), "{linea}{err}");
        linea
    };
    let anterior = &cabeza1[..12];

    // Solo el fichero del MENOR: ligera, la ronda no sube.
    escribir(&wt, "src/calculo.rs", "// cambio\n");
    f.crudo(&wt, &["add", "src/calculo.rs"]);
    f.crudo(&wt, &["commit", "-q", "-m", "fix(TASK-001): calculo"]);
    let linea = ronda(1);
    assert!(
        linea.starts_with(&format!(
            "hallazgos ok ronda=1 modo=ligera anterior={anterior} abiertos=0"
        )),
        "{linea}"
    );

    // Otro fichero mas desde la ronda anterior: incremental, ronda 2.
    escribir(&wt, "b.txt", "otro\n");
    f.crudo(&wt, &["add", "b.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "fix(TASK-001): otro"]);
    let linea = ronda(2);
    assert!(
        linea.starts_with(&format!(
            "hallazgos ok ronda=2 modo=incremental anterior={anterior} abiertos=0"
        )),
        "{linea}"
    );
}

/// TASK-209a, criterio 2 (integracion con Git real): `--informe` solo vale
/// sin puertas declaradas, nunca por accidente. Sin configuracion en la
/// base (el suelo, `ci`), `revision-no-local`; `local` con
/// `plataforma.revisor_id` o una configuracion que no se lee rechazan con
/// el informe de la configuracion. En ningun caso se escribe nada.
#[test]
fn review_local_sin_modo_local_o_con_la_config_rota_se_rechaza_sin_escribir() {
    let f = Fixture::nueva("review-local-config");
    let g = f.git();
    let (bare, clon, _wt) = empezada(&f, &g);
    let doble = Rc::new(Apuntes::default());
    let rama_estado = || f.crudo(&bare, &["rev-parse", estado::RAMA]);
    let dir = veredicto_local(&f, "respuesta-importante.md");
    let antes = rama_estado();

    let i = review_local(&g, &clon, &doble, &dir);
    assert_eq!(
        (i.resultado, i.valor("motivo")),
        (Resultado::Rechazada, Some("revision-no-local")),
        "{}",
        i.linea()
    );
    let con_revisor = format!("{CONFIG_REVISOR}modo_revision: local\n");
    for (config, linea) in [
        (
            con_revisor.as_str(),
            "review rechazada id=TASK-001 motivo=config-invalida errores=1 claves=modo_revision",
        ),
        (
            "---\nformato: 2\nmodo_revision: [local\n",
            "review rechazada id=TASK-001 motivo=yaml errores=1",
        ),
    ] {
        f.subir_a_develop(&clon, &[(".taskcode/config.yml", config)], "config");
        let i = review_local(&g, &clon, &doble, &dir);
        assert_eq!(i.linea(), linea);
    }
    assert_eq!(rama_estado(), antes);
    assert!(doble.urls.borrow().is_empty() && doble.prs.borrow().is_empty());
    assert!(doble.lecturas.borrow().is_empty());
}
