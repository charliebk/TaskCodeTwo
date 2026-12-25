//! F4-4 (TASK-039): `tc2 auto` con repos git reales (remoto bare y clon de
//! la fixture, nunca TaskCodeTwo), una plataforma doble y un agente doble
//! determinista (sin modelo: RR-14, sin gasto).
//!
//! - Criterio 1: un bucle sobre `auto` que solo hace lo que dice la linea
//!   (`delegar=` al agente doble; la CI doble termina el check) lleva una
//!   tarea fix de `planificada` a `detener motivo=merge-pr` con el PR
//!   abierto y una ronda rojo -> verde. Las filas de `plan`, `start` y
//!   `review` quedan con `automatico | agente`.
//! - `sin-revisor` y un fallo del entorno paran sin gastar ronda.
//! - TASK-209b: sin puertas (`modo_revision: local`) el bucle llega a
//!   `merge-pr` con la revision local delegada (`delegar=local`).
//!
//! No verificado con el modelo real: el agente y el revisor son dobles.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use comun::plataforma::{Doble, Parcial};
use comun::{Fixture, escribir};
use tc2::contrato::{Informe, Resultado};
use tc2::estado::{self, Operacion};
use tc2::git::Git;
use tc2::identidad::Quien;
use tc2::plataforma::{
    LEER_REVISION, ModeloPuertas, Paso, Plataforma, PrAbierto, RevisionPublicada, Rol, puertas,
};
use tc2::{auto, plan, revision, toma};

const ID: &str = "TASK-001";

/// Base con modo automatico y el origen del check `revision-ia`.
const CONFIG: &str = "---\nformato: 2\nmodo_flujo: automatico\nplataforma:\n  proveedor: \"github\"\n  api: \"https://api.github.com\"\n  revisor_id: 99001\n";

/// Sin el origen del check: `revision-ia=sin-revisor`.
const CONFIG_SIN_REVISOR: &str = "---\nformato: 2\nmodo_flujo: automatico\n";

/// Sin puertas (TASK-209b): `revision-ia=local`, la revision la delega
/// `auto` y la guarda `review --informe`.
const CONFIG_LOCAL: &str = "---\nformato: 2\nmodo_flujo: automatico\nmodo_revision: local\n";

/// La plataforma doble: abre el PR 12 y da lo que diga la CI doble.
#[derive(Default)]
struct Ci {
    prs: RefCell<Vec<String>>,
    puertas: RefCell<Option<Informe>>,
    revision: RefCell<Option<RevisionPublicada>>,
}

impl Parcial for Rc<Ci> {
    fn prs_abiertos(&self, _: Rol) -> Paso<Vec<PrAbierto>> {
        Err(Informe::nuevo("prs-abiertos", Resultado::Error))
    }
    fn entorno_push(&self, _: &str) -> Paso<Vec<(std::ffi::OsString, std::ffi::OsString)>> {
        Ok(Vec::new())
    }
    fn abrir_pr(&self, rama: &str, _: &str, _: &str, _: &str) -> Informe {
        let mut prs = self.prs.borrow_mut();
        let r = if prs.is_empty() {
            Resultado::Ok
        } else {
            Resultado::SinCambios
        };
        prs.push(rama.to_owned());
        Informe::nuevo("abrir-pr", r).con("pr", "12")
    }
    fn url_pr(&self, pr: u64) -> Option<String> {
        Some(format!("https://github.com/o/r/pull/{pr}"))
    }
    fn estado_puertas(&self, _: Rol, _: u64, _: &ModeloPuertas) -> Informe {
        self.puertas
            .borrow()
            .clone()
            .unwrap_or_else(|| Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Error))
    }
    fn leer_revision(&self, _: Rol, _: u64, _: u64) -> Paso<RevisionPublicada> {
        self.revision
            .borrow()
            .clone()
            .ok_or_else(|| Informe::nuevo(LEER_REVISION, Resultado::Error))
    }
}

fn catalogo(a: &str) -> Option<Box<dyn Operacion>> {
    toma::desde_anotacion(a).or_else(|| revision::desde_anotacion(a))
}

fn ana() -> Result<Quien, Informe> {
    Ok(Quien::Agente(comun::remoto::cuenta(7, "ana")))
}

fn pendiente() -> Informe {
    Informe::nuevo("estado-puertas", Resultado::Esperando)
        .con_lista("falta", vec!["revision-ia".to_owned()])
}

fn rojo() -> Informe {
    Informe::nuevo("estado-puertas", Resultado::Rechazada)
        .con("motivo", "check-rojo")
        .con_lista("checks", vec!["revision-ia".to_owned()])
}

/// El informe del revisor doble para `sha` en la ronda `ronda`.
fn informe(sha: &str, ronda: u32, verde: bool) -> RevisionPublicada {
    let (veredicto, importantes, estado) = if verde {
        ("verde", 0, "cerrado")
    } else {
        ("rojo", 1, "abierto")
    };
    let aceptado: tc2::hallazgos::AceptadoDe = serde_json::from_str(&format!(
        r#"{{"revisora":"rev:a","hallazgo":{{"id":"I1","severidad":"IMPORTANTE","clase":"contrato","fichero":"src/arreglo.txt","linea":1,"descripcion":"d","evidencia":{{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}}}},"ronda":1,"estado":"{estado}"}}"#
    ))
    .unwrap();
    RevisionPublicada {
        sha: sha.to_owned(),
        conclusion: if verde { "success" } else { "failure" }.to_owned(),
        titulo: format!(
            "revision-ia: {veredicto} (ronda={ronda} criticos=0 importantes={importantes} menores=0)"
        ),
        resumen: format!("ronda {ronda}"),
        aceptados: vec![aceptado],
    }
}

/// Remoto bare y clon con la configuracion `config` en `develop` y una
/// tarea fix con enunciado, planificada.
fn repo(f: &Fixture, g: &Git, config: &str) -> (PathBuf, PathBuf) {
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", config)], "config");
    let args: Vec<String> = [
        "Arreglo",
        "--tipo",
        "fix",
        "--objetivo",
        "Que no falle",
        "--criterio",
        "no falla",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let alta = tc2::alta::Alta::con_entrada(tc2::alta::entrada_de_args(&args).unwrap());
    let ctx = estado::Contexto::nuevo(g, &clon, &catalogo, None);
    let i = estado::transaccion(&ctx, &alta);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    (bare, clon)
}

/// Lo que hace quien llama a `auto` (la skill del plugin): repite mientras
/// la linea diga `accion=continuar`, lanza el agente doble con `delegar=` y,
/// con `revision-ia` pendiente, la CI doble termina el check (rojo en la
/// primera ronda, verde en la segunda). Devuelve las lineas.
struct Bucle<'a> {
    f: &'a Fixture,
    g: &'a Git,
    clon: &'a Path,
    ci: Rc<Ci>,
    sin_plataforma: bool,
    /// El fichero que cambia el agente doble.
    fichero: &'a str,
    /// El agente doble anota la autorrevision 4D tras implementar.
    autorrevision: bool,
}

impl Bucle<'_> {
    fn wt(&self) -> PathBuf {
        self.clon.join(".taskcodetwo/worktrees").join(ID)
    }

    fn cabeza(&self) -> String {
        self.f
            .crudo(&self.wt(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned()
    }

    fn commit(&self, texto: &str) {
        let wt = self.wt();
        escribir(&wt, self.fichero, texto);
        self.f.crudo(&wt, &["add", self.fichero]);
        self.f
            .crudo(&wt, &["commit", "-q", "-m", "fix(TASK-001): arreglo"]);
    }

    fn correr(&self, maximo: usize) -> Vec<Informe> {
        let base = toma::Entorno {
            dir: self.clon,
            git: self.g,
            quien: &ana,
            catalogo: &catalogo,
            ahora: tc2::fecha::ahora(),
        };
        let ci = Rc::clone(&self.ci);
        let sin = self.sin_plataforma;
        let conectar = move || -> Paso<Box<dyn Plataforma>> {
            if sin {
                return Err(Informe::nuevo("estado-puertas", Resultado::Sinred));
            }
            Ok(Box::new(Doble(Rc::clone(&ci))))
        };
        let e = revision::Entorno {
            base: &base,
            conectar: &conectar,
            esperas: &[],
            claude: None,
        };
        let mut lineas = Vec::new();
        let mut rondas = 0;
        let mut locales = 0;
        for _ in 0..maximo {
            let i = auto::auto_en(&e, ID);
            eprintln!("  {}", i.linea());
            lineas.push(i.clone());
            if i.valor("accion") != Some("continuar") {
                break;
            }
            match (i.valor("delegar"), i.valor("motivo")) {
                (Some("diseno"), _) => {
                    let g = plan::guardar_en(
                        &base,
                        ID,
                        "plan-final.md",
                        "# Plan\n\nArreglar `src/arreglo.txt`.\n",
                    );
                    assert!(g.resultado.es_exito(), "{}", g.linea());
                }
                (Some("implementacion"), _) => {
                    assert_eq!(i.valor("worktree"), Some(".taskcodetwo/worktrees/TASK-001"));
                    self.commit("primera version\n");
                    // TASK-231: `auto` no abre el PR sin la autorrevision 4D.
                    if self.autorrevision {
                        let ar = tc2::ciclo::orden_autorrevision(
                            &[
                                ID.to_owned(),
                                "- 4D — e4dd026f: usos buscados, 1 test mutado".to_owned(),
                            ],
                            &base,
                        );
                        assert!(ar.resultado.es_exito(), "{}", ar.linea());
                    }
                    *self.ci.puertas.borrow_mut() = Some(pendiente());
                }
                (Some("correccion"), _) => {
                    assert!(i.valor("informe").is_some(), "{}", i.linea());
                    self.commit("version corregida\n");
                    *self.ci.puertas.borrow_mut() = Some(pendiente());
                }
                (Some("local"), _) => {
                    // La revision local (sin puertas): rojo la primera vez,
                    // verde despues, guardada con `review --informe`.
                    for k in ["plan", "worktree", "modelo"] {
                        assert!(i.valor(k).is_some(), "{k}: {}", i.linea());
                    }
                    assert!(
                        i.claves.iter().any(|(k, _)| k == "revisoras"),
                        "{}",
                        i.linea()
                    );
                    locales += 1;
                    let respuesta = if locales > 1 {
                        "respuesta-menor.md"
                    } else {
                        "respuesta-importante.md"
                    };
                    // TASK-232: la segunda ronda sale de la primera
                    // (`hallazgos ronda --local`), o `review --informe` la
                    // rechaza como `ronda-repetida`.
                    let ronda = {
                        let carpeta = self.f.raiz.join(format!("ronda-{locales}"));
                        let o = comun::orden_tc2()
                            .envs(self.f.entorno())
                            .current_dir(self.wt())
                            .args(["hallazgos", "ronda", "--tarea", ID, "--local", "--salida"])
                            .arg(&carpeta)
                            .output()
                            .unwrap();
                        assert_eq!(o.status.code(), Some(0), "{}", comun::volcado(&o));
                        // Sin informe anterior, ronda 1: la respuesta de siempre.
                        let json = carpeta.join("ronda.json");
                        let r: serde_json::Value =
                            serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
                        (r["ronda"].as_u64() > Some(1)).then_some(json)
                    };
                    let dir = comun::veredicto_local_con(self.f, respuesta, ronda.as_deref());
                    let r = revision::revision_en(&e, ID, Some(&dir));
                    assert!(r.resultado.es_exito(), "{}", r.linea());
                }
                (None, Some("revision-ia-pendiente")) => {
                    // La CI doble termina el check del head publicado.
                    rondas += 1;
                    let verde = rondas > 1;
                    *self.ci.puertas.borrow_mut() = Some(if verde {
                        Informe::nuevo("estado-puertas", Resultado::Ok)
                    } else {
                        rojo()
                    });
                    *self.ci.revision.borrow_mut() = Some(informe(&self.cabeza(), rondas, verde));
                }
                (None, _) => {}
                (Some(otro), _) => panic!("delegar desconocido: {otro}"),
            }
        }
        lineas
    }
}

fn fases(lineas: &[Informe]) -> Vec<String> {
    lineas
        .iter()
        .map(|i| {
            format!(
                "{}:{}:{}",
                i.valor("fase").unwrap_or("-"),
                i.valor("delegar").or(i.valor("ejecutado")).unwrap_or("-"),
                i.valor("motivo").unwrap_or("-")
            )
        })
        .collect()
}

/// Criterio 1 de TASK-039 (E2E con agente y revisor dobles): una tarea fix
/// va de `planificada` a PR listo (`detener motivo=merge-pr`) sin
/// intervencion, con una ronda rojo -> verde.
#[test]
fn una_fix_de_planificada_a_pr_listo() {
    let f = Fixture::nueva("auto-c1");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG);
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: false,
        fichero: "src/arreglo.txt",
        autorrevision: true,
    };
    let lineas = b.correr(20);
    assert_eq!(
        fases(&lineas),
        [
            "plan:plan:-",
            "plan:diseno:-",
            "start:start:-",
            "start:implementacion:-",
            "review:review:revision-ia-pendiente",
            "review:correccion:-",
            "review:review:revision-ia-pendiente",
            "merge-pr:review:merge-pr",
        ]
    );
    let fin = lineas.last().unwrap();
    assert_eq!(fin.resultado, Resultado::Esperando, "{}", fin.linea());
    assert_eq!(fin.valor("accion"), Some("detener"));
    assert_eq!(fin.valor("pr"), Some("12"));
    // TASK-198: uto copia la url= de la linea de eview.
    assert_eq!(fin.valor("url"), Some("https://github.com/o/r/pull/12"));
    assert_eq!(fin.valor("hallazgos"), Some("verde"));
    assert_eq!(fin.valor("carril"), Some("fix"));
    // La correccion se delego con la ronda 1 en rojo y el informe guardado.
    let corr = &lineas[5];
    assert_eq!(
        (corr.valor("hallazgos"), corr.valor("ronda")),
        (Some("rojo"), Some("1"))
    );
    assert_eq!(corr.resultado, Resultado::Esperando);
    assert!(
        corr.valor("modelo").is_some_and(|m| m != "-"),
        "{}",
        corr.linea()
    );
    // PR abierto una vez y la rama del remoto en el head corregido.
    assert_eq!(b.ci.prs.borrow()[0], "fix/task-001-arreglo");
    assert_eq!(
        f.crudo(&bare, &["rev-parse", "fix/task-001-arreglo"])
            .trim(),
        b.cabeza()
    );
    // Criterio 2: las filas con el modo congelado y quien decidio.
    let t = f.publicado(&bare, "TASK-001/tarea.md");
    for fase in ["plan", "start", "review"] {
        assert!(
            t.contains(&format!("| {fase} | automatico | agente |")),
            "{fase}: {t}"
        );
    }
    assert!(!t.contains("| manual |"), "{t}");
    // Repetir en la puerta no cambia nada: sigue parado en merge-pr.
    let otra = b.correr(1);
    assert_eq!(otra[0].valor("motivo"), Some("merge-pr"));
}

/// IMP-1 (rust) de la ronda 1: una fix cuya rama toca `.github/` sube por
/// ficheros al carril de riesgo alto (ficheros de la rama ->
/// `carril::minimo` -> `efectivo`) y para antes de `review` con
/// `vuelve-a-plan`: ni abre PR ni encadena.
#[test]
fn una_fix_que_toca_github_vuelve_a_plan() {
    let f = Fixture::nueva("auto-subida");
    let g = f.git();
    let (_bare, clon) = repo(&f, &g, CONFIG);
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: false,
        fichero: ".github/workflows/ci.yml",
        autorrevision: true,
    };
    let lineas = b.correr(20);
    assert_eq!(
        fases(&lineas),
        [
            "plan:plan:-",
            "plan:diseno:-",
            "start:start:-",
            "start:implementacion:-",
            "review:-:vuelve-a-plan",
        ]
    );
    let fin = lineas.last().unwrap();
    assert_eq!(
        (
            fin.resultado,
            fin.valor("accion"),
            fin.valor("carril"),
            fin.valor("carril-minimo")
        ),
        (
            Resultado::Esperando,
            Some("detener"),
            Some("riesgo-alto"),
            Some("riesgo-alto")
        ),
        "{}",
        fin.linea()
    );
    assert!(b.ci.prs.borrow().is_empty());
}

/// TASK-209b (E2E con agente y revisor locales dobles, `veredicto` real):
/// sin puertas, una fix va de `planificada` a `merge-pr` sin pararse en
/// `sin-revisor`: `auto` delega la revision local del head sin informe
/// (`delegar=local`) y lee el guardado por `review --informe` como un
/// check, rojo -> correccion -> verde. Repetir en la puerta sigue en
/// `merge-pr`; un commit nuevo tras el verde no es verde: vuelve a delegar
/// la revision local.
#[test]
fn una_fix_en_local_de_planificada_a_pr_listo_sin_parar() {
    let f = Fixture::nueva("auto-local");
    let g = f.git();
    let (_bare, clon) = repo(&f, &g, CONFIG_LOCAL);
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: false,
        fichero: "src/arreglo.txt",
        autorrevision: true,
    };
    let lineas = b.correr(20);
    assert_eq!(
        fases(&lineas),
        [
            "plan:plan:-",
            "plan:diseno:-",
            "start:start:-",
            "start:implementacion:-",
            "review:local:-",
            "review:correccion:-",
            "review:local:-",
            "merge-pr:review:merge-pr",
        ]
    );
    let fin = lineas.last().unwrap();
    assert_eq!(fin.resultado, Resultado::Esperando, "{}", fin.linea());
    assert_eq!(
        (
            fin.valor(revision::REVISION_IA),
            fin.valor("hallazgos"),
            fin.valor("sha")
        ),
        (Some("local"), Some("verde"), Some(b.cabeza().as_str())),
        "{}",
        fin.linea()
    );
    // La correccion, con el informe local en rojo de la ronda 1.
    let corr = &lineas[5];
    assert_eq!(
        (corr.valor("hallazgos"), corr.valor("ronda")),
        (Some("rojo"), Some("1")),
        "{}",
        corr.linea()
    );
    assert!(corr.valor("informe").is_some(), "{}", corr.linea());
    // Nunca se para en `sin-revisor`.
    assert!(
        lineas
            .iter()
            .all(|l| l.valor("motivo") != Some("sin-revisor"))
    );
    // Repetir en la puerta: el head ya revisado, sigue en `merge-pr`.
    let otra = b.correr(1);
    assert_eq!(
        otra[0].valor("motivo"),
        Some("merge-pr"),
        "{}",
        otra[0].linea()
    );
    // Un commit nuevo tras el verde: su head no tiene informe.
    b.commit("cambio tras el verde\n");
    let otra = b.correr(1);
    assert_eq!(
        (otra[0].valor("delegar"), otra[0].valor("hallazgos")),
        (Some("local"), None),
        "{}",
        otra[0].linea()
    );
}

/// Criterio 1 de TASK-039: sin el origen del check (`sin-revisor`) el
/// orquestador para, nunca lo lee como verde. TASK-209b: solo en modo `ci`
/// (sin `modo_revision: local`), con la misma asercion.
#[test]
fn sin_revisor_para_en_ci() {
    let f = Fixture::nueva("auto-sin-revisor");
    let g = f.git();
    let (_bare, clon) = repo(&f, &g, CONFIG_SIN_REVISOR);
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: false,
        fichero: "src/arreglo.txt",
        autorrevision: true,
    };
    let lineas = b.correr(20);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.resultado, fin.valor("accion"), fin.valor("motivo")),
        (Resultado::Rechazada, Some("detener"), Some("sin-revisor")),
        "{}",
        fin.linea()
    );
    assert_eq!(fin.valor(revision::REVISION_IA), Some("sin-revisor"));
}

/// Criterio 1 de TASK-039: un fallo del entorno (la plataforma no
/// responde) para con `entorno-no-responde`, sin pasar a revision ni
/// guardar informe: no gasta ronda.
#[test]
fn un_fallo_del_entorno_para_sin_gastar_ronda() {
    let f = Fixture::nueva("auto-entorno");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG);
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: true,
        fichero: "src/arreglo.txt",
        autorrevision: true,
    };
    let lineas = b.correr(20);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.resultado, fin.valor("motivo"), fin.valor("paso")),
        (
            Resultado::Sinred,
            Some("entorno-no-responde"),
            Some("review")
        ),
        "{}",
        fin.linea()
    );
    let t = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(t.contains("estado: \"en-curso\""), "{t}");
    let revision = f.crudo(
        &bare,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            estado::RAMA,
            "--",
            "TASK-001/revision",
        ],
    );
    assert_eq!(revision.trim(), "");
}

/// TASK-231 (friccion 14): sin la linea 4D en `## Autorrevision`, `auto` no
/// llega a `review`: para con `sin-autorrevision-4d` y el arreglo, sin abrir
/// el PR (la puerta de `review` solo la exige desde la 2.0.0).
#[test]
fn sin_autorrevision_4d_auto_no_abre_el_pr() {
    let f = Fixture::nueva("auto-sin-autorrevision");
    let g = f.git();
    let (_bare, clon) = repo(&f, &g, CONFIG);
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: false,
        fichero: "src/arreglo.txt",
        autorrevision: false,
    };
    let lineas = b.correr(20);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (
            fin.resultado,
            fin.valor("fase"),
            fin.valor("accion"),
            fin.valor("motivo"),
            fin.valor("arreglo")
        ),
        (
            Resultado::Rechazada,
            Some("review"),
            Some("detener"),
            Some("sin-autorrevision-4d"),
            Some("tc2 autorrevision TASK-001")
        ),
        "{}",
        fin.linea()
    );
    assert!(b.ci.prs.borrow().is_empty(), "no se abrio el PR");
    // Anotada la linea, el mismo `auto` sigue a `review`.
    let base = toma::Entorno {
        dir: &clon,
        git: &g,
        quien: &ana,
        catalogo: &catalogo,
        ahora: tc2::fecha::ahora(),
    };
    let ar = tc2::ciclo::orden_autorrevision(
        &[
            ID.to_owned(),
            "- 4D — e4dd026f: usos buscados, 1 test mutado".to_owned(),
        ],
        &base,
    );
    assert!(ar.resultado.es_exito(), "{}", ar.linea());
    let otra = b.correr(1);
    assert_ne!(
        otra[0].valor("motivo"),
        Some("sin-autorrevision-4d"),
        "{}",
        otra[0].linea()
    );
}

/// TASK-231 (criterio 2): `auto` sobre una tarea terminada es `sin-cambios`
/// (codigo 0) con `motivo=terminada`, sin diagnostico de fallo ni `motivo=`
/// vacio en ningun canal, aunque no tenga worktree.
#[test]
fn auto_sobre_una_terminada_es_sin_cambios_sin_diagnostico() {
    let f = Fixture::nueva("auto-terminada");
    let g = f.git();
    let (_bare, clon) = repo(&f, &g, CONFIG);
    f.cambiar_estado(&clon, "TASK-001/tarea.md", |md| {
        let md = md.unwrap_or_default();
        let nuevo = md.replacen("estado: \"planificada\"", "estado: \"terminada\"", 1);
        assert_ne!(md, nuevo, "{md}");
        nuevo
    });
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: false,
        fichero: "src/arreglo.txt",
        autorrevision: true,
    };
    let lineas = b.correr(1);
    let i = &lineas[0];
    assert_eq!(
        (i.resultado, i.valor("accion"), i.valor("motivo")),
        (Resultado::SinCambios, Some("detener"), Some("terminada")),
        "{}",
        i.linea()
    );
    let s = i.salida(false);
    assert_eq!((s.codigo, s.stderr.as_str()), (0, ""), "{}", s.stdout);
    assert!(!s.stdout.contains("motivo=)"), "{}", s.stdout);
}

/// TASK-231 (I2 de la revision 1): una terminada con la carpeta del worktree
/// y sin rama no mira nada de eso: sin el atajo, `ficheros_de_rama` falla y
/// `auto` da `entorno-no-responde`; con el, `sin-cambios motivo=terminada`.
#[test]
fn auto_sobre_una_terminada_con_worktree_sin_rama_es_sin_cambios() {
    let f = Fixture::nueva("auto-terminada-worktree");
    let g = f.git();
    let (_bare, clon) = repo(&f, &g, CONFIG);
    f.cambiar_estado(&clon, "TASK-001/tarea.md", |md| {
        let md = md.unwrap_or_default();
        let nuevo = md.replacen("estado: \"planificada\"", "estado: \"terminada\"", 1);
        assert_ne!(md, nuevo, "{md}");
        nuevo
    });
    std::fs::create_dir_all(clon.join(".taskcodetwo/worktrees").join(ID)).unwrap();
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: false,
        fichero: "src/arreglo.txt",
        autorrevision: true,
    };
    let lineas = b.correr(1);
    let i = &lineas[0];
    assert_eq!(
        (i.resultado, i.valor("accion"), i.valor("motivo")),
        (Resultado::SinCambios, Some("detener"), Some("terminada")),
        "{}",
        i.linea()
    );
    assert_eq!(i.valor("paso"), None, "{}", i.linea());
}

/// TASK-231 (M2 de la revision 1): una linea 4D mal formada tampoco vale:
/// `auto` sigue parando con `sin-autorrevision-4d` y no abre el PR.
#[test]
fn una_linea_4d_mal_formada_tampoco_deja_pasar_a_review() {
    let f = Fixture::nueva("auto-4d-rota");
    let g = f.git();
    let (_bare, clon) = repo(&f, &g, CONFIG);
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: false,
        fichero: "src/arreglo.txt",
        autorrevision: false,
    };
    let lineas = b.correr(20);
    assert_eq!(
        lineas.last().unwrap().valor("motivo"),
        Some("sin-autorrevision-4d")
    );
    f.cambiar_estado(&clon, "TASK-001/tarea.md", |md| {
        let md = md.unwrap_or_default();
        let nuevo = md.replacen(
            "## Transiciones",
            "## Autorrevision\n\n- 4D — nosha: roto\n\n## Transiciones",
            1,
        );
        assert_ne!(md, nuevo, "{md}");
        nuevo
    });
    let otra = b.correr(1);
    assert_eq!(
        (otra[0].resultado, otra[0].valor("motivo")),
        (Resultado::Rechazada, Some("sin-autorrevision-4d")),
        "{}",
        otra[0].linea()
    );
    assert!(b.ci.prs.borrow().is_empty(), "no se abrio el PR");
}

/// TASK-256 C1: `auto` usa la misma regla que `start`. Una fix en diseno
/// con el plan redactado y sin replanificar se empieza sin `approve` (F1-10);
/// replanificada y sin aprobar, para en la puerta `approve` en vez de
/// ordenar un `start` que se rechazaria con `plan-sin-firmar`.
#[test]
fn una_fix_replanificada_sin_aprobar_para_en_approve() {
    let f = Fixture::nueva("auto-replanificada");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG);
    let b = Bucle {
        f: &f,
        g: &g,
        clon: &clon,
        ci: Rc::new(Ci::default()),
        sin_plataforma: false,
        fichero: "src/arreglo.txt",
        autorrevision: true,
    };
    // `plan` y el plan redactado: queda en diseno, sin aprobar.
    assert_eq!(fases(&b.correr(2)), ["plan:plan:-", "plan:diseno:-"]);
    f.cambiar_estado(&clon, "TASK-001/tarea.md", |t| {
        t.unwrap_or_default()
            + "| 2026-12-24T10:00:00Z | replanificar | automatico | agente | 0.1 |\n"
    });
    let lineas = b.correr(1);
    let i = &lineas[0];
    assert_eq!(
        (i.valor("fase"), i.valor("accion")),
        (Some("approve"), Some("detener")),
        "{}",
        i.linea()
    );
    let t = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(t.contains("estado: \"en-diseno\""), "{t}");
}
