//! F4-7 (TASK-086): `tc2 lote` con repos git reales (remoto bare y clon de
//! la fixture, nunca TaskCodeTwo), una plataforma doble que integra en el
//! bare como lo haria el merge por API, y un agente doble determinista (sin
//! modelo: RR-14, sin gasto).
//!
//! - Criterio 1: un bucle que solo hace lo que dice la linea de `lote`
//!   (`delegar=` al agente doble; la CI doble termina el check) lleva un
//!   lote de 5 tareas fix, una con dependencia, a un unico PR contra
//!   `develop`: 5 merges con trailer `Tarea:` en el primer padre de
//!   `lote/<n>`, cada PR de tarea contra `lote/<n>` y ninguna llamada a
//!   `merge-pr` (el doble la rechaza con `panic!`).
//! - Criterio 2: con la revision siempre en rojo la tarea se aparta en el
//!   tope de rondas y, sin ninguna integrada, el lote para sin integrar
//!   nada (TASK-087b); con un commit ajeno en `lote/<n>` para y no abre el
//!   PR final.
//! - TASK-087b: una parada de tarea (`interferida-rama`) aparta la tarea y
//!   sus dependientes y el lote sigue hasta el PR final con el resto.
//! - TASK-087c: un lote parado no avanza sin `--reanudar`, que sigue sin
//!   repetir nada; un merge que el diario no anoto se reconcilia.
//! - TASK-087d: el presupuesto de tokens para el lote antes de reservar la
//!   siguiente, y `--reanudar` con otra cifra lo amplia y sigue.
//! - TASK-087e: el cuerpo del PR final es el informe del lote, y
//!   `tc2 lote --informe` lo imprime sin dar paso.
//! - TASK-090c (F8-7): tras el merge del PR final, la etapa `fin` cierra
//!   las integradas con la operacion de `finish` (su `## Duracion`; una
//!   rechazada no bloquea a las demas), y el informe lleva los hallazgos,
//!   el estimado y el real de cada tarea.
//! - TASK-208: una correccion que no deja commit no se vuelve a delegar
//!   sobre el mismo sha: aparta la tarea (`correccion-sin-commit`) y el lote
//!   sigue; con commit no aparta.
//!
//! No verificado con el modelo real ni con la plataforma real: el agente,
//! el revisor y el merge por API son dobles.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use comun::plataforma::{Doble, Parcial};
use comun::{Fixture, escribir};
use tc2::contrato::{Informe, Resultado};
use tc2::estado::{self, Cambio, Estado, Fallo, Operacion};
use tc2::git::Git;
use tc2::identidad::Quien;
use tc2::lote::{self, Pedido};
use tc2::plataforma::{
    LEER_REVISION, ModeloPuertas, Paso, Plataforma, PrAbierto, RevisionPublicada, Rol, puertas,
};
use tc2::{plan, revision, toma};

const CONFIG: &str = "---\nformato: 2\nmodo_flujo: automatico\nplataforma:\n  proveedor: \"github\"\n  api: \"https://api.github.com\"\n  revisor_id: 99001\n";

/// La misma con el modo `manual`: dentro del lote se trata como
/// `automatico` (D4a de TASK-086).
const CONFIG_MANUAL: &str = "---\nformato: 2\nmodo_flujo: manual\nplataforma:\n  proveedor: \"github\"\n  api: \"https://api.github.com\"\n  revisor_id: 99001\n";

/// La misma con tope de 3 rondas: caben dos correcciones (TASK-208).
const CONFIG_TOPE_3: &str = "---\nformato: 2\nmodo_flujo: automatico\ntope_rondas: 3\nplataforma:\n  proveedor: \"github\"\n  api: \"https://api.github.com\"\n  revisor_id: 99001\n";

const RAMA: &str = "lote/noche";

/// Sin puertas (TASK-209b; `modo_revision: local` no admite `revisor_id`).
const CONFIG_LOCAL: &str = "---\nformato: 2\nmodo_flujo: automatico\nmodo_revision: local\n";

/// La plataforma doble: un PR por (rama, base), la CI doble y el merge por
/// API hecho en un clon aparte y empujado al bare.
struct Ci {
    prs: RefCell<Vec<(String, String)>>,
    puertas: RefCell<Option<Informe>>,
    revision: RefCell<Option<RevisionPublicada>>,
    integradas: RefCell<Vec<String>>,
    /// Clon con el que la plataforma doble hace los merges.
    integra: PathBuf,
    /// El clon de quien lanza `lote`.
    clon: PathBuf,
    entorno: Vec<(OsString, OsString)>,
    /// Si la siguiente lectura de una revision en verde la acompana alguien
    /// que empuja a la rama de la tarea (IMP-1 de la ronda 1).
    interferir: RefCell<bool>,
    /// Si el siguiente `integrar-en-lote` falla con ese motivo sin integrar
    /// (una parada del lote por el camino de la tarea, TASK-087c).
    fallar_integrar: RefCell<Option<&'static str>>,
    /// El cuerpo de cada PR abierto, en el orden de `prs` (TASK-087e).
    cuerpos: RefCell<Vec<String>>,
    /// La App que publica `revision-ia` (TASK-196a): como GitHub, la
    /// plataforma doble solo cuenta el check en `estado-puertas` si es el
    /// origen que pide el modelo (el lote no llega a leer la revision).
    publica: RefCell<u64>,
    /// El check `verificacion` de los PR de las tareas cuyo id (en
    /// minusculas, en la rama del PR) esta aqui: `rojo`, `sin-leer` o
    /// `pendiente`; el
    /// resto, en verde (TASK-207).
    verificacion: RefCell<Vec<(String, &'static str)>>,
}

impl Ci {
    fn git(&self, args: &[&str]) -> String {
        let o = comun::git::git_salida(&self.integra, &self.entorno, args);
        String::from_utf8_lossy(&o.stdout).into_owned()
    }
}

impl Parcial for Rc<Ci> {
    fn prs_abiertos(&self, _: Rol) -> Paso<Vec<PrAbierto>> {
        Err(Informe::nuevo("prs-abiertos", Resultado::Error))
    }
    fn entorno_push(&self, _: &str) -> Paso<Vec<(OsString, OsString)>> {
        Ok(Vec::new())
    }
    fn abrir_pr(&self, rama: &str, base: &str, _: &str, cuerpo: &str) -> Informe {
        let mut prs = self.prs.borrow_mut();
        let par = (rama.to_owned(), base.to_owned());
        if let Some(n) = prs.iter().position(|p| *p == par) {
            return Informe::nuevo("abrir-pr", Resultado::SinCambios)
                .con("pr", (n + 1).to_string());
        }
        prs.push(par);
        self.cuerpos.borrow_mut().push(cuerpo.to_owned());
        Informe::nuevo("abrir-pr", Resultado::Ok).con("pr", prs.len().to_string())
    }
    fn estado_puertas(&self, _: Rol, pr: u64, modelo: &ModeloPuertas) -> Informe {
        if modelo.checks.iter().any(|(c, _)| c == "verificacion") {
            let rama = self.prs.borrow()[pr as usize - 1].0.clone();
            let estado = self
                .verificacion
                .borrow()
                .iter()
                .find(|(id, _)| rama.contains(id.as_str()))
                .map(|(_, e)| *e);
            let check = vec!["verificacion".to_owned()];
            return match estado {
                Some("rojo") => Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Rechazada)
                    .con("motivo", "check-rojo")
                    .con_lista("checks", check),
                Some("sin-leer") => Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Sinred),
                Some(_) => Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Esperando)
                    .con_lista("falta", check),
                None => Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok),
            };
        }
        let publica = *self.publica.borrow();
        if modelo
            .checks
            .iter()
            .any(|(c, origen)| c == "revision-ia" && *origen != publica)
        {
            return pendiente();
        }
        self.puertas
            .borrow()
            .clone()
            .unwrap_or_else(|| Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Error))
    }
    fn leer_revision(&self, _: Rol, pr: u64, origen: u64) -> Paso<RevisionPublicada> {
        // Como GitHub (`github.rs`, `revision_de_origen`): el check de otro
        // origen no cuenta, se sigue esperando (TASK-196b).
        if origen != *self.publica.borrow() {
            return Err(Informe::nuevo(LEER_REVISION, Resultado::Esperando)
                .con("pr", pr.to_string())
                .con("motivo", "sin-check"));
        }
        let r = self.revision.borrow().clone();
        if r.as_ref().is_some_and(|r| r.conclusion == "success") && self.interferir.replace(false) {
            // Alguien empuja a la rama de la tarea tras la revision y el
            // clon de quien lanza `lote` lo ve.
            let rama = self.prs.borrow()[pr as usize - 1].0.clone();
            self.git(&["fetch", "-q", "origin"]);
            self.git(&["checkout", "-q", "-B", "intruso", &format!("origin/{rama}")]);
            self.git(&["commit", "-q", "--allow-empty", "-m", "intruso"]);
            self.git(&["push", "-q", "origin", &format!("HEAD:refs/heads/{rama}")]);
            comun::git::git_salida(&self.clon, &self.entorno, &["fetch", "-q", "origin"]);
        }
        r.ok_or_else(|| Informe::nuevo(LEER_REVISION, Resultado::Error))
    }
    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str, lote: &str) -> Informe {
        let op = "integrar-en-lote";
        if let Some(motivo) = self.fallar_integrar.replace(None) {
            return Informe::nuevo(op, Resultado::Error).con("motivo", motivo);
        }
        let Some((rama, base)) = self.prs.borrow().get(pr as usize - 1).cloned() else {
            return Informe::nuevo(op, Resultado::Rechazada).con("motivo", "sin-pr");
        };
        assert_eq!(base, lote, "integrar contra {base} y no contra su lote");
        self.git(&["fetch", "-q", "origin"]);
        let head = self.git(&["rev-parse", &format!("origin/{rama}")]);
        if head.trim() != sha {
            return Informe::nuevo(op, Resultado::Rechazada).con("motivo", "head-cambiado");
        }
        self.git(&["checkout", "-q", "-B", "integra", &format!("origin/{base}")]);
        let mensaje = format!("Integra {tarea} (#{pr})\n\nTarea: {tarea}");
        self.git(&["merge", "-q", "--no-ff", "-m", &mensaje, sha]);
        self.git(&["push", "-q", "origin", &format!("HEAD:refs/heads/{base}")]);
        self.integradas.borrow_mut().push(tarea.to_owned());
        Informe::nuevo(op, Resultado::Ok).con("pr", pr.to_string())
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

/// El informe del revisor doble para `sha` en la ronda `ronda`; con
/// `critico`, el hallazgo abierto es CRITICO (TASK-091a).
fn informe_con(sha: &str, ronda: u32, verde: bool, critico: bool) -> RevisionPublicada {
    let (veredicto, importantes, estado) = if verde {
        ("verde", 0, "cerrado")
    } else {
        ("rojo", 1, "abierto")
    };
    let (severidad, criticos, importantes) = if critico && !verde {
        ("CRITICO", 1, 0)
    } else {
        ("IMPORTANTE", 0, importantes)
    };
    let aceptado: tc2::hallazgos::AceptadoDe = serde_json::from_str(&format!(
        r#"{{"revisora":"rev:a","hallazgo":{{"id":"I1","severidad":"{severidad}","clase":"contrato","fichero":"src/a.txt","linea":1,"descripcion":"d","evidencia":{{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}}}},"ronda":1,"estado":"{estado}"}}"#
    ))
    .unwrap();
    RevisionPublicada {
        sha: sha.to_owned(),
        conclusion: if verde { "success" } else { "failure" }.to_owned(),
        titulo: format!(
            "revision-ia: {veredicto} (ronda={ronda} criticos={criticos} importantes={importantes} menores=0)"
        ),
        resumen: format!("ronda {ronda}"),
        aceptados: vec![aceptado],
    }
}

/// Remoto bare y clon con la configuracion en `develop` y las tareas fix
/// `titulos` (con `--dependencia` si la llevan), planificadas.
fn repo(f: &Fixture, g: &Git, config: &str, tareas: &[(&str, Option<&str>)]) -> (PathBuf, PathBuf) {
    let (bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", config)], "config");
    for (titulo, dep) in tareas {
        let mut args: Vec<String> = [
            titulo,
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
        if let Some(d) = dep {
            args.extend(["--dependencia".to_owned(), (*d).to_owned()]);
        }
        let alta = tc2::alta::Alta::con_entrada(tc2::alta::entrada_de_args(&args).unwrap());
        let ctx = estado::Contexto::nuevo(g, &clon, &catalogo, None);
        let i = estado::transaccion(&ctx, &alta);
        assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    }
    (bare, clon)
}

/// Lo que hace quien llama a `lote` (la skill): repite mientras la linea
/// diga `accion=continuar`, lanza el agente doble con `delegar=` y, con
/// `revision-ia` pendiente, la CI doble termina el check (en verde, o
/// siempre en rojo con `rojo`). `parar_tras` corta el bucle tras la primera
/// linea con esa `etapa`.
struct Bucle<'a> {
    f: &'a Fixture,
    g: &'a Git,
    clon: &'a Path,
    ci: Rc<Ci>,
    rojo: bool,
    /// Tareas siempre en rojo, con su hallazgo CRITICO o no (TASK-091a).
    rojas: RefCell<Vec<(String, bool)>>,
    /// Tareas en rojo hasta la ronda dada, en verde despues (TASK-208).
    rojas_hasta: RefCell<Vec<(String, u32)>>,
    /// Tareas cuyas correcciones dejan commit solo las veces que quedan;
    /// agotadas, el agente doble no hace commit (TASK-208).
    con_commit: RefCell<Vec<(String, u32)>>,
    rondas: RefCell<u32>,
}

impl Bucle<'_> {
    fn wt(&self, id: &str) -> PathBuf {
        self.clon.join(".taskcodetwo/worktrees").join(id)
    }

    fn cabeza(&self, id: &str) -> String {
        self.f
            .crudo(&self.wt(id), &["rev-parse", "HEAD"])
            .trim()
            .to_owned()
    }

    fn commit(&self, id: &str, texto: &str) {
        let wt = self.wt(id);
        let fichero = format!("src/{id}.txt");
        escribir(&wt, &fichero, texto);
        self.f.crudo(&wt, &["add", &fichero]);
        self.f
            .crudo(&wt, &["commit", "-q", "-m", &format!("fix({id}): arreglo")]);
    }

    /// `f` con el entorno de quien lanza `lote` en el clon, con la
    /// plataforma doble.
    fn con_entorno<R>(&self, f: impl FnOnce(&revision::Entorno<'_>, &toma::Entorno<'_>) -> R) -> R {
        let base = toma::Entorno {
            dir: self.clon,
            git: self.g,
            quien: &ana,
            catalogo: &catalogo,
            ahora: tc2::fecha::ahora(),
        };
        let ci = Rc::clone(&self.ci);
        let conectar = move || -> Paso<Box<dyn Plataforma>> { Ok(Box::new(Doble(Rc::clone(&ci)))) };
        let e = revision::Entorno {
            base: &base,
            conectar: &conectar,
            esperas: &[],
            claude: None,
        };
        f(&e, &base)
    }

    fn correr(&self, pedido: &Pedido, maximo: usize, parar_tras: Option<&str>) -> Vec<Informe> {
        self.con_entorno(|e, base| self.correr_en(e, base, pedido, maximo, parar_tras))
    }

    fn correr_en(
        &self,
        e: &revision::Entorno<'_>,
        base: &toma::Entorno<'_>,
        pedido: &Pedido,
        maximo: usize,
        parar_tras: Option<&str>,
    ) -> Vec<Informe> {
        let mut lineas = Vec::new();
        for _ in 0..maximo {
            let i = lote::lote_en(e, pedido);
            eprintln!("  {}", i.linea());
            lineas.push(i.clone());
            if i.valor("accion") != Some("continuar") || i.valor("etapa") == parar_tras {
                break;
            }
            let id = i.valor("tarea").unwrap_or("").to_owned();
            match (i.valor("delegar"), i.valor("motivo")) {
                (Some("diseno"), _) => {
                    let g = plan::guardar_en(
                        base,
                        &id,
                        "plan-final.md",
                        "# Plan\n\nArreglar `src/a.txt`.\n",
                    );
                    assert!(g.resultado.es_exito(), "{}", g.linea());
                }
                (Some(d @ ("implementacion" | "correccion")), _) => {
                    if d == "correccion"
                        && let Some((_, quedan)) = self
                            .con_commit
                            .borrow_mut()
                            .iter_mut()
                            .find(|(t, _)| *t == id)
                    {
                        if *quedan == 0 {
                            // Correccion sin commit: el agente no deja nada.
                            continue;
                        }
                        *quedan -= 1;
                    }
                    let n = *self.rondas.borrow();
                    self.commit(&id, &format!("version {n}\n"));
                    if d == "implementacion" {
                        // TASK-231: `auto` no abre el PR sin la autorrevision 4D.
                        let linea = "- 4D — e4dd026f: usos buscados, 1 test mutado";
                        let ar =
                            tc2::ciclo::orden_autorrevision(&[id.clone(), linea.to_owned()], base);
                        assert!(ar.resultado.es_exito(), "{}", ar.linea());
                    }
                    *self.ci.puertas.borrow_mut() = Some(pendiente());
                }
                (None, Some("revision-ia-pendiente")) => {
                    *self.rondas.borrow_mut() += 1;
                    let ronda = *self.rondas.borrow();
                    let roja = self.rojas.borrow().iter().find(|(r, _)| *r == id).cloned();
                    let hasta = self
                        .rojas_hasta
                        .borrow()
                        .iter()
                        .any(|(r, n)| *r == id && ronda <= *n);
                    let verde = !self.rojo && roja.is_none() && !hasta;
                    let critico = roja.is_some_and(|(_, c)| c);
                    *self.ci.puertas.borrow_mut() = Some(if verde {
                        Informe::nuevo("estado-puertas", Resultado::Ok)
                    } else {
                        Informe::nuevo("estado-puertas", Resultado::Rechazada)
                            .con("motivo", "check-rojo")
                            .con_lista("checks", vec!["revision-ia".to_owned()])
                    });
                    *self.ci.revision.borrow_mut() =
                        Some(informe_con(&self.cabeza(&id), ronda, verde, critico));
                    if verde {
                        // La ronda siguiente de otra tarea empieza de cero.
                        *self.rondas.borrow_mut() = 0;
                    }
                }
                (None, _) => {}
                (Some(otro), _) => panic!("delegar desconocido: {otro}"),
            }
        }
        lineas
    }
}

fn bucle<'a>(f: &'a Fixture, g: &'a Git, bare: &Path, clon: &'a Path, rojo: bool) -> Bucle<'a> {
    let integra = f.otro_clon(bare, "integra");
    Bucle {
        f,
        g,
        clon,
        ci: Rc::new(Ci {
            prs: RefCell::new(Vec::new()),
            puertas: RefCell::new(None),
            revision: RefCell::new(None),
            integradas: RefCell::new(Vec::new()),
            integra,
            clon: clon.to_path_buf(),
            entorno: f.entorno(),
            interferir: RefCell::new(false),
            fallar_integrar: RefCell::new(None),
            cuerpos: RefCell::new(Vec::new()),
            publica: RefCell::new(99001),
            verificacion: RefCell::new(Vec::new()),
        }),
        rojo,
        rojas: RefCell::new(Vec::new()),
        rojas_hasta: RefCell::new(Vec::new()),
        con_commit: RefCell::new(Vec::new()),
        rondas: RefCell::new(0),
    }
}

fn pedido(ids: &[&str]) -> Pedido {
    Pedido {
        nombre: "noche".to_owned(),
        ids: ids.iter().map(|s| (*s).to_owned()).collect(),
        reanudar: false,
        presupuesto: lote::diario::Presupuesto::default(),
        informe: false,
    }
}

/// El primer padre de `lote/noche` en el bare desde `develop`: el trailer
/// `Tarea:` de cada commit, en orden.
fn trailers(f: &Fixture, bare: &Path) -> Vec<String> {
    f.crudo(
        bare,
        &[
            "log",
            "--first-parent",
            "--reverse",
            "--format=%(trailers:key=Tarea,valueonly)",
            &format!("develop..{RAMA}"),
        ],
    )
    .lines()
    .map(str::trim)
    .filter(|l| !l.is_empty())
    .map(str::to_owned)
    .collect()
}

/// Criterio 1 de TASK-086: un lote de 5 tareas (TASK-004 depende de
/// TASK-002) termina sin intervencion con un unico PR contra `develop`.
#[test]
fn lote_de_cinco_termina_con_un_pr() {
    let f = Fixture::nueva("lote-c1");
    let g = f.git();
    let (bare, clon) = repo(
        &f,
        &g,
        CONFIG,
        &[
            ("Uno", None),
            ("Dos", None),
            ("Tres", None),
            ("Cuatro", Some("TASK-002")),
            ("Cinco", None),
        ],
    );
    let b = bucle(&f, &g, &bare, &clon, false);
    let p = pedido(&["TASK-001", "TASK-002", "TASK-003", "TASK-004", "TASK-005"]);
    // T3 de TASK-088 (F4-9): tras reservar la 3.ª, la status line del clon
    // dice cuantas faltan y la hora de fin (sin historico: sin estimacion).
    for _ in 0..3 {
        let l = b.correr(&p, 200, Some("reservar"));
        assert_eq!(l.last().unwrap().valor("etapa"), Some("reservar"));
        assert_eq!(l.last().unwrap().valor("progreso"), None);
    }
    let estado = tc2::progreso::linea_en(&clon, tc2::fecha::ahora());
    assert!(
        estado.contains("lote noche: tarea 3 de 5 · faltan 3 · fin"),
        "{estado}"
    );
    let lineas = b.correr(&p, 200, None);
    let fin = lineas.last().unwrap();
    // Con el PR final abierto, el lote ya no sale en la status line.
    let estado = tc2::progreso::linea_en(&clon, tc2::fecha::ahora());
    assert!(!estado.contains("lote noche"), "{estado}");
    assert_eq!(
        (fin.resultado, fin.valor("etapa"), fin.valor("motivo")),
        (Resultado::Esperando, Some("final"), Some("merge-pr")),
        "{}",
        fin.linea()
    );
    // El orden respeta la dependencia y cada tarea se integra una vez.
    let orden = ["TASK-001", "TASK-002", "TASK-003", "TASK-004", "TASK-005"];
    assert_eq!(trailers(&f, &bare), orden);
    assert_eq!(*b.ci.integradas.borrow(), orden);
    // Un PR por tarea contra `lote/noche` y uno solo contra `develop`.
    let prs = b.ci.prs.borrow().clone();
    assert_eq!(prs.len(), 6, "{prs:?}");
    let al_develop: Vec<_> = prs.iter().filter(|(_, base)| base == "develop").collect();
    assert_eq!(al_develop, [&(RAMA.to_owned(), "develop".to_owned())]);
    assert!(
        prs.iter()
            .filter(|(r, _)| r != RAMA)
            .all(|(_, base)| base == RAMA)
    );
    assert_eq!(fin.valor("pr"), Some("6"));
    // La rama de TASK-004 sale del lote con TASK-002 integrada (ve su
    // codigo, y el de TASK-003).
    let rama_4 = f.crudo(
        &bare,
        &[
            "for-each-ref",
            "--format=%(refname:short)",
            "refs/heads/fix/task-004-*",
        ],
    );
    let ve = f.crudo(&bare, &["log", "--format=%s", rama_4.trim()]);
    assert!(
        ve.contains("fix(TASK-002)") && ve.contains("fix(TASK-003)"),
        "{ve}"
    );
    assert!(!ve.contains("fix(TASK-005)"), "{ve}");
    // `base:` en cada tarea y el diario con las cinco integradas.
    for id in orden {
        let t = f.publicado(&bare, &format!("{id}/tarea.md"));
        assert!(t.contains("\nbase: \"lote/noche\"\n"), "{id}: {t}");
    }
    let diario = f.publicado(&bare, "lotes/noche.yml");
    assert_eq!(
        diario.matches("\"evento\":\"integrada\"").count(),
        5,
        "{diario}"
    );
    // Repetir no hace nada nuevo: el PR final, a la espera de la persona.
    let otra = b.correr(&p, 1, None);
    assert_eq!(
        (otra[0].valor("etapa"), otra[0].valor("pr")),
        (Some("fin"), Some("6"))
    );
    assert_eq!(b.ci.prs.borrow().len(), 6);
    // IMP-2 de la ronda 1: `actualizar-rama` en el worktree de una tarea del
    // lote toma la base de su `base:` (`origin/lote/noche`), no `develop`.
    let o = comun::lanzar(&b.wt("TASK-005"), f.entorno(), &["actualizar-rama"]);
    let out = comun::texto(&o.stdout);
    assert!(
        out.contains(" base=origin/lote/noche"),
        "{out}{}",
        comun::texto(&o.stderr)
    );
}

/// Criterio 2 de TASK-086, con el apartar de TASK-087b: nunca se integra en
/// rojo (la revision en rojo hasta el tope de rondas aparta la unica tarea y
/// el lote para con `nada-que-integrar`, sin merge ni PR final) ni sobre
/// algo ajeno (un commit directo en `lote/noche` para el lote y no abre el
/// PR final).
#[test]
fn nunca_integra_en_rojo_ni_sobre_ajeno() {
    // En rojo hasta el tope: se aparta, sin integrar y con `lote/noche` en
    // develop. Con `modo_flujo: manual` en la base: en el lote cuenta como
    // `automatico` (D4a), y por eso llega al tope sin parar en `modo-manual`.
    let f = Fixture::nueva("lote-rojo");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG_MANUAL, &[("Uno", None)]);
    let b = bucle(&f, &g, &bare, &clon, true);
    let lineas = b.correr(&pedido(&["TASK-001"]), 60, None);
    let apartar: Vec<_> = lineas
        .iter()
        .filter(|i| i.valor("etapa") == Some("apartar"))
        .collect();
    assert_eq!(apartar.len(), 1, "{lineas:?}");
    assert_eq!(
        (
            apartar[0].resultado,
            apartar[0].valor("accion"),
            apartar[0].valor("tarea"),
            apartar[0].valor("motivo")
        ),
        (
            Resultado::Ok,
            Some("continuar"),
            Some("TASK-001"),
            Some("tope-con-bloqueantes")
        ),
        "{}",
        apartar[0].linea()
    );
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.valor("etapa"), fin.valor("accion"), fin.valor("motivo")),
        (Some("parar"), Some("detener"), Some("nada-que-integrar")),
        "{}",
        fin.linea()
    );
    assert!(b.ci.integradas.borrow().is_empty());
    assert!(trailers(&f, &bare).is_empty());
    assert!(b.ci.prs.borrow().iter().all(|(_, base)| base != "develop"));

    // Un lote de dos: TASK-001 se integra.
    let f = Fixture::nueva("lote-ajeno");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None), ("Dos", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    let p = pedido(&["TASK-001", "TASK-002"]);
    let lineas = b.correr(&p, 60, Some("integrar"));
    assert_eq!(lineas.last().unwrap().valor("etapa"), Some("integrar"));

    // IMP-1 de la ronda 1: con otras tareas que las del diario, para
    // (`manifiesto-cambiado`) sin abrir el PR final.
    let otro = b.correr(&pedido(&["TASK-001"]), 1, None);
    assert_eq!(
        (otro[0].valor("etapa"), otro[0].valor("motivo")),
        (Some("parar"), Some("manifiesto-cambiado")),
        "{}",
        otro[0].linea()
    );

    // Un commit ajeno en `lote/noche` tras integrar: para y no abre el PR.
    // (La `interferida-rama` de TASK-002 que iba aqui ya no para: aparta y
    // abriria el PR final; la cubre `rojo_aparta_con_dependientes_y_sigue`.)
    let otro = f.otro_clon(&bare, "ajeno");
    f.crudo(&otro, &["checkout", "-q", RAMA]);
    escribir(&otro, "ajeno.txt", "x\n");
    f.crudo(&otro, &["add", "ajeno.txt"]);
    f.crudo(&otro, &["commit", "-q", "-m", "ajeno\n\nTarea: TASK-001"]);
    f.crudo(&otro, &["push", "-q", "origin", RAMA]);
    let lineas = b.correr(&p, 3, None);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.resultado, fin.valor("etapa"), fin.valor("motivo")),
        (
            Resultado::Rechazada,
            Some("parar"),
            Some("lote-con-commits-ajenos")
        ),
        "{}",
        fin.linea()
    );
    assert!(b.ci.prs.borrow().iter().all(|(_, base)| base != "develop"));
}

/// TASK-196a, criterio 2: un `revision-ia` en verde publicado por otra App
/// (la del agente, 5832411) que la configurada (`revisor_id: 99001`) no
/// abre la puerta del lote: no integra nada ni abre el PR final.
#[test]
fn una_revision_de_otra_app_no_integra() {
    let f = Fixture::nueva("lote-otra-app");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    *b.ci.publica.borrow_mut() = 5_832_411;
    let lineas = b.correr(&pedido(&["TASK-001"]), 12, None);
    assert!(
        lineas.iter().all(|i| i.valor("etapa") != Some("integrar")),
        "{lineas:?}"
    );
    assert!(b.ci.integradas.borrow().is_empty(), "{lineas:?}");
    assert!(trailers(&f, &bare).is_empty());
    assert!(b.ci.prs.borrow().iter().all(|(_, base)| base != "develop"));
}

/// C1 y C3 de TASK-087b: alguien empuja a la rama de TASK-001 tras su
/// revision en verde (`interferida-rama`, IMP-1 de la ronda 1 de TASK-086):
/// TASK-001 se aparta sin integrarla, arrastra a TASK-002 (que depende de
/// ella, `depende-de-apartada`) en la misma linea, y el lote sigue con
/// TASK-003 hasta un unico PR contra `develop` con solo la integrada.
#[test]
fn rojo_aparta_con_dependientes_y_sigue() {
    let f = Fixture::nueva("lote-apartar");
    let g = f.git();
    let (bare, clon) = repo(
        &f,
        &g,
        CONFIG,
        &[("Uno", None), ("Dos", Some("TASK-001")), ("Tres", None)],
    );
    let b = bucle(&f, &g, &bare, &clon, false);
    *b.ci.interferir.borrow_mut() = true;
    let lineas = b.correr(&pedido(&["TASK-001", "TASK-002", "TASK-003"]), 200, None);
    assert!(!*b.ci.interferir.borrow(), "no llego a interferir");
    let apartar: Vec<_> = lineas
        .iter()
        .filter(|i| i.valor("etapa") == Some("apartar"))
        .collect();
    assert_eq!(apartar.len(), 1, "{lineas:?}");
    let l = apartar[0].linea();
    assert_eq!(
        (
            apartar[0].resultado,
            apartar[0].valor("accion"),
            apartar[0].valor("tarea"),
            apartar[0].valor("motivo")
        ),
        (
            Resultado::Ok,
            Some("continuar"),
            Some("TASK-001"),
            Some("interferida-rama")
        ),
        "{l}"
    );
    assert!(l.contains(" apartadas=TASK-001,TASK-002"), "{l}");
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.resultado, fin.valor("etapa"), fin.valor("motivo")),
        (Resultado::Esperando, Some("final"), Some("merge-pr")),
        "{}",
        fin.linea()
    );
    // Nunca se integra una apartada: solo TASK-003, y un unico PR contra
    // `develop`.
    assert_eq!(*b.ci.integradas.borrow(), ["TASK-003"]);
    assert_eq!(trailers(&f, &bare), ["TASK-003"]);
    let prs = b.ci.prs.borrow().clone();
    let al_develop: Vec<_> = prs.iter().filter(|(_, base)| base == "develop").collect();
    assert_eq!(al_develop, [&(RAMA.to_owned(), "develop".to_owned())]);
    // El diario: la cascada en el mismo instante, con sus motivos.
    let diario = f.publicado(&bare, "lotes/noche.yml");
    for (id, motivo) in [
        ("TASK-001", "interferida-rama"),
        ("TASK-002", "depende-de-apartada"),
    ] {
        let linea = diario
            .lines()
            .find(|x| {
                x.contains("\"evento\":\"apartada\",") && x.contains(&format!("\"id\":\"{id}\""))
            })
            .unwrap_or_else(|| panic!("sin apartada de {id}: {diario}"));
        assert!(
            linea.contains(&format!("\"motivo\":\"{motivo}\"")),
            "{linea}"
        );
    }
    assert!(!diario.contains("\"evento\":\"parada\""), "{diario}");
}

/// Los sha de las lineas `delegar=correccion` de `id`, en orden.
fn correcciones_de<'l>(lineas: &'l [Informe], id: &str) -> Vec<&'l str> {
    lineas
        .iter()
        .filter(|i| i.valor("delegar") == Some("correccion") && i.valor("tarea") == Some(id))
        .map(|i| i.valor("sha").unwrap_or(""))
        .collect()
}

/// Las lineas del texto del diario con el evento `evento` de `id`.
fn eventos_de(diario: &str, evento: &str, id: &str) -> Vec<String> {
    diario
        .lines()
        .filter(|x| {
            x.contains(&format!("\"evento\":\"{evento}\","))
                && x.contains(&format!("\"id\":\"{id}\""))
        })
        .map(str::to_owned)
        .collect()
}

/// C1 de TASK-208 (el lote real de TASK-091b): TASK-001 siempre en rojo;
/// su primera correccion deja commit y la segunda no. `tc2 lote` no vuelve
/// a delegar la correccion sobre el mismo sha: aparta TASK-001 con
/// `correccion-sin-commit` y a TASK-002 (que depende de ella) con
/// `depende-de-apartada`, y el lote sigue hasta su fin, muy antes del maximo.
#[test]
fn correccion_sin_commit_aparta_y_sigue() {
    let f = Fixture::nueva("lote-correccion-sin-commit");
    let g = f.git();
    let tareas = [("Uno", None), ("Dos", Some("TASK-001"))];
    let (bare, clon) = repo(&f, &g, CONFIG_TOPE_3, &tareas);
    let b = bucle(&f, &g, &bare, &clon, false);
    *b.rojas.borrow_mut() = vec![("TASK-001".to_owned(), false)];
    *b.con_commit.borrow_mut() = vec![("TASK-001".to_owned(), 1)];
    let maximo = 40;
    let lineas = b.correr(&pedido(&["TASK-001", "TASK-002"]), maximo, None);
    assert!(lineas.len() < maximo, "no acaba: {lineas:?}");
    // Dos correcciones, cada una sobre su sha: ninguna se repite.
    let shas = correcciones_de(&lineas, "TASK-001");
    assert_eq!(shas.len(), 2, "correcciones delegadas: {shas:?}");
    assert_ne!(shas[0], shas[1], "la misma correccion dos veces: {shas:?}");
    let apartar: Vec<_> = lineas
        .iter()
        .filter(|i| i.valor("etapa") == Some("apartar"))
        .collect();
    assert_eq!(apartar.len(), 1, "{lineas:?}");
    let l = apartar[0].linea();
    assert_eq!(
        (
            apartar[0].resultado,
            apartar[0].valor("accion"),
            apartar[0].valor("tarea"),
            apartar[0].valor("motivo")
        ),
        (
            Resultado::Ok,
            Some("continuar"),
            Some("TASK-001"),
            Some("correccion-sin-commit")
        ),
        "{l}"
    );
    assert!(l.contains(" apartadas=TASK-001,TASK-002"), "{l}");
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.valor("etapa"), fin.valor("motivo")),
        (Some("parar"), Some("nada-que-integrar")),
        "{}",
        fin.linea()
    );
    let diario = f.publicado(&bare, "lotes/noche.yml");
    let apartada = eventos_de(&diario, "apartada", "TASK-001");
    assert_eq!(apartada.len(), 1, "{diario}");
    assert!(
        apartada[0].contains("\"motivo\":\"correccion-sin-commit\""),
        "{}",
        apartada[0]
    );
    // Cada correccion delegada, anotada una vez con su sha.
    let anotadas = eventos_de(&diario, "correccion", "TASK-001");
    assert_eq!(anotadas.len(), 2, "{diario}");
    for (a, sha) in anotadas.iter().zip(&shas) {
        assert!(a.contains(&format!("\"sha\":\"{sha}\"")), "{a}");
    }
    assert!(b.ci.integradas.borrow().is_empty());
}

/// C1 de TASK-208, el otro lado: TASK-001 en rojo dos rondas, cada
/// correccion con su commit, y en verde a la tercera. Dos correcciones
/// anotadas en el diario con shas distintos, ninguna apartada, y se integra.
#[test]
fn correccion_con_commit_no_aparta() {
    let f = Fixture::nueva("lote-correccion-con-commit");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG_TOPE_3, &[("Uno", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    *b.rojas_hasta.borrow_mut() = vec![("TASK-001".to_owned(), 2)];
    let lineas = b.correr(&pedido(&["TASK-001"]), 80, None);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.resultado, fin.valor("etapa"), fin.valor("motivo")),
        (Resultado::Esperando, Some("final"), Some("merge-pr")),
        "{}",
        fin.linea()
    );
    assert!(
        lineas.iter().all(|i| i.valor("etapa") != Some("apartar")),
        "{lineas:?}"
    );
    let shas = correcciones_de(&lineas, "TASK-001");
    assert_eq!(shas.len(), 2, "correcciones delegadas: {shas:?}");
    assert_ne!(shas[0], shas[1], "{shas:?}");
    assert_eq!(*b.ci.integradas.borrow(), ["TASK-001"]);
    let diario = f.publicado(&bare, "lotes/noche.yml");
    assert_eq!(
        eventos_de(&diario, "correccion", "TASK-001").len(),
        2,
        "{diario}"
    );
    assert!(!diario.contains("\"evento\":\"apartada\""), "{diario}");
}

/// C1 de TASK-091a: un lote de 10 tareas en el que TASK-003 sale siempre en
/// rojo (IMPORTANTE), TASK-006 siempre con un CRITICO y TASK-007 depende de
/// TASK-003. Las tres se apartan con su motivo en el diario, las otras siete
/// se integran en orden en `lote/noche` y el lote acaba en un unico PR contra
/// `develop`: nada en rojo llega al lote.
#[test]
fn lote_de_diez_aparta_rojo_critico_y_dependiente() {
    let f = Fixture::nueva("lote-diez");
    let g = f.git();
    let titulos = [
        "Uno", "Dos", "Tres", "Cuatro", "Cinco", "Seis", "Siete", "Ocho", "Nueve", "Diez",
    ];
    let tareas: Vec<(&str, Option<&str>)> = titulos
        .iter()
        .map(|t| (*t, (*t == "Siete").then_some("TASK-003")))
        .collect();
    let (bare, clon) = repo(&f, &g, CONFIG, &tareas);
    let b = bucle(&f, &g, &bare, &clon, false);
    *b.rojas.borrow_mut() = vec![
        ("TASK-003".to_owned(), false),
        ("TASK-006".to_owned(), true),
    ];
    let ids: Vec<String> = (1..=10).map(|n| format!("TASK-{n:03}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let lineas = b.correr(&pedido(&ids), 600, None);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.resultado, fin.valor("etapa"), fin.valor("motivo")),
        (Resultado::Esperando, Some("final"), Some("merge-pr")),
        "{}",
        fin.linea()
    );
    let integradas = [
        "TASK-001", "TASK-002", "TASK-004", "TASK-005", "TASK-008", "TASK-009", "TASK-010",
    ];
    assert_eq!(*b.ci.integradas.borrow(), integradas);
    assert_eq!(trailers(&f, &bare), integradas);
    let prs = b.ci.prs.borrow().clone();
    let al_develop: Vec<_> = prs.iter().filter(|(_, base)| base == "develop").collect();
    assert_eq!(al_develop, [&(RAMA.to_owned(), "develop".to_owned())]);
    let diario = f.publicado(&bare, "lotes/noche.yml");
    for (id, motivo) in [
        ("TASK-003", "tope-con-bloqueantes"),
        ("TASK-006", "tope-con-bloqueantes"),
        ("TASK-007", "depende-de-apartada"),
    ] {
        let linea = diario
            .lines()
            .find(|x| {
                x.contains("\"evento\":\"apartada\",") && x.contains(&format!("\"id\":\"{id}\""))
            })
            .unwrap_or_else(|| panic!("sin apartada de {id}: {diario}"));
        assert!(
            linea.contains(&format!("\"motivo\":\"{motivo}\"")),
            "{linea}"
        );
    }
    // Ninguna apartada tiene `integrada` en el diario.
    for id in ["TASK-003", "TASK-006", "TASK-007"] {
        assert!(
            !diario
                .lines()
                .any(|x| x.contains("\"evento\":\"integrada\"")
                    && x.contains(&format!("\"id\":\"{id}\""))),
            "{id} integrada: {diario}"
        );
    }
}

/// C1 de TASK-207: TASK-001 tiene la revision IA en verde pero su check
/// `verificacion` en rojo (lo que integro el lote real de TASK-091b) y
/// TASK-002 depende de ella. El lote no integra TASK-001: la aparta con
/// `verificacion-en-rojo` y a TASK-002 con `depende-de-apartada`; TASK-003,
/// en verde, se integra (C2) y el lote acaba en su PR final.
#[test]
fn una_verificacion_en_rojo_aparta_y_arrastra() {
    let f = Fixture::nueva("lote-verificacion-roja");
    let g = f.git();
    let tareas = [("Uno", None), ("Dos", Some("TASK-001")), ("Tres", None)];
    let (bare, clon) = repo(&f, &g, CONFIG, &tareas);
    let b = bucle(&f, &g, &bare, &clon, false);
    *b.ci.verificacion.borrow_mut() = vec![("task-001".to_owned(), "rojo")];
    let lineas = b.correr(&pedido(&["TASK-001", "TASK-002", "TASK-003"]), 300, None);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.valor("etapa"), fin.valor("motivo")),
        (Some("final"), Some("merge-pr")),
        "{}",
        fin.linea()
    );
    assert_eq!(*b.ci.integradas.borrow(), ["TASK-003"]);
    assert_eq!(trailers(&f, &bare), ["TASK-003"]);
    let diario = f.publicado(&bare, "lotes/noche.yml");
    for (id, motivo) in [
        ("TASK-001", "verificacion-en-rojo"),
        ("TASK-002", "depende-de-apartada"),
    ] {
        let de = |x: &&str| x.contains(&format!("\"id\":\"{id}\""));
        let linea = diario
            .lines()
            .filter(de)
            .find(|x| x.contains("\"evento\":\"apartada\","))
            .unwrap_or_else(|| panic!("sin apartada de {id}: {diario}"));
        assert!(
            linea.contains(&format!("\"motivo\":\"{motivo}\"")),
            "{linea}"
        );
        assert!(
            !diario
                .lines()
                .filter(de)
                .any(|x| x.contains("\"evento\":\"integrada\"")),
            "{id} integrada: {diario}"
        );
    }
}

/// C1 de TASK-207 (D1): con `verificacion` aun sin terminar el lote no
/// integra ni aparta: espera (`verificacion-pendiente`, `accion=continuar`)
/// y, cuando la CI la deja en verde, integra.
#[test]
fn una_verificacion_pendiente_no_integra() {
    let f = Fixture::nueva("lote-verificacion-pendiente");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None), ("Dos", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    *b.ci.verificacion.borrow_mut() = vec![("task-001".to_owned(), "pendiente")];
    let p = pedido(&["TASK-001", "TASK-002"]);
    let lineas = b.correr(&p, 40, None);
    let esperas = lineas
        .iter()
        .filter(|i| i.valor("motivo") == Some("verificacion-pendiente"))
        .count();
    assert!(esperas >= 2, "no espera la verificacion");
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.resultado, fin.valor("accion"), fin.valor("motivo")),
        (
            Resultado::Esperando,
            Some("continuar"),
            Some("verificacion-pendiente")
        ),
        "{}",
        fin.linea()
    );
    assert!(b.ci.integradas.borrow().is_empty());
    // MEN-1 de la revision: sin el progreso, la espera lo reescribe sin
    // contar como integrada a la tarea que espera.
    std::fs::remove_file(progreso_de(&clon)).unwrap();
    let l = b.correr(&p, 1, None);
    assert_eq!(l[0].valor("motivo"), Some("verificacion-pendiente"));
    let progreso = std::fs::read_to_string(progreso_de(&clon)).unwrap();
    assert!(progreso.contains("\"actual\":\"TASK-001\""), "{progreso}");
    b.ci.verificacion.borrow_mut().clear();
    let fin = b.correr(&p, 100, None).pop().unwrap();
    assert_eq!(fin.valor("etapa"), Some("final"), "{}", fin.linea());
    assert_eq!(*b.ci.integradas.borrow(), ["TASK-001", "TASK-002"]);
}

/// H1 de la revision de TASK-207: sin origen fijo para `verificacion`
/// (GitLab, D2) o sin poder leerla, el lote para en esa tarea sin
/// integrarla ni apartarla (falla cerrado).
#[test]
fn sin_origen_o_sin_leer_la_verificacion_para_sin_integrar() {
    let gitlab = CONFIG.replace("\"github\"", "\"gitlab\"");
    for (config, sin_leer, motivo) in [
        (gitlab.as_str(), false, "verificacion-sin-origen"),
        (CONFIG, true, "verificacion-sin-leer"),
    ] {
        let f = Fixture::nueva(&format!("lote-{motivo}"));
        let g = f.git();
        let (bare, clon) = repo(&f, &g, config, &[("Uno", None)]);
        let b = bucle(&f, &g, &bare, &clon, false);
        if sin_leer {
            *b.ci.verificacion.borrow_mut() = vec![("task-001".to_owned(), "sin-leer")];
        }
        let fin = b.correr(&pedido(&["TASK-001"]), 100, None).pop().unwrap();
        assert_eq!(
            (fin.valor("etapa"), fin.valor("tarea"), fin.valor("motivo")),
            (Some("parar"), Some("TASK-001"), Some(motivo)),
            "{}",
            fin.linea()
        );
        assert!(b.ci.integradas.borrow().is_empty(), "{motivo}");
        let diario = f.publicado(&bare, "lotes/noche.yml");
        assert!(
            !diario.contains("\"evento\":\"apartada\""),
            "{motivo}: {diario}"
        );
    }
}

/// TASK-209b: sin puertas (`modo_revision: local`) mergea la persona; el
/// lote no da paso, con su motivo, antes de tocar nada: ni rama del lote,
/// ni `auto`, ni PR, ni integracion.
#[test]
fn sin_puertas_el_lote_no_da_paso() {
    let f = Fixture::nueva("lote-sin-puertas");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG_LOCAL, &[("Uno", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    let lineas = b.correr(&pedido(&["TASK-001"]), 100, None);
    assert_eq!(lineas.len(), 1);
    let fin = &lineas[0];
    assert_eq!(
        (
            fin.resultado,
            fin.valor("etapa"),
            fin.valor("accion"),
            fin.valor("motivo")
        ),
        (
            Resultado::Rechazada,
            Some("parar"),
            Some("detener"),
            Some("lote-sin-modo-local")
        ),
        "{}",
        fin.linea()
    );
    assert!(b.ci.prs.borrow().is_empty() && b.ci.integradas.borrow().is_empty());
    assert_eq!(f.crudo(&bare, &["branch", "--list", RAMA]).trim(), "");
}

/// El progreso del lote `noche` en el clon.
fn progreso_de(clon: &Path) -> PathBuf {
    clon.join(".git/taskcodetwo/progreso/lote-noche.json")
}

/// Lleva el lote `p` hasta que `integrar-en-lote` de TASK-001 falla (una
/// parada del lote por el camino de la tarea, que no la aparta) y devuelve
/// el progreso que habia tras reservarla.
fn parar_al_integrar(b: &Bucle<'_>, p: &Pedido) -> Vec<u8> {
    let l = b.correr(p, 200, Some("reservar"));
    assert_eq!(l.last().unwrap().valor("etapa"), Some("reservar"));
    let progreso = std::fs::read(progreso_de(b.clon)).unwrap();
    *b.ci.fallar_integrar.borrow_mut() = Some("integrar-en-lote");
    let l = b.correr(p, 200, None);
    let fin = l.last().unwrap();
    assert_eq!(
        (
            fin.valor("etapa"),
            fin.valor("tarea"),
            fin.valor("motivo"),
            fin.valor("diario")
        ),
        (
            Some("parar"),
            Some("TASK-001"),
            Some("integrar-en-lote"),
            None
        ),
        "{}",
        fin.linea()
    );
    assert!(
        b.ci.fallar_integrar.borrow().is_none(),
        "no llego a integrar"
    );
    assert!(b.ci.integradas.borrow().is_empty());
    progreso
}

/// C1 de TASK-087c (y MEN-1 de TASK-087b): una parada del lote por el
/// camino de la tarea anota `parada`; relanzar sin `--reanudar` no avanza
/// (`motivo=parado parada=`), no toca el diario ni integra, y borra el
/// progreso huerfano.
#[test]
fn parado_no_avanza_sin_reanudar() {
    let f = Fixture::nueva("lote-parado");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None), ("Dos", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    let p = pedido(&["TASK-001", "TASK-002"]);
    let progreso = parar_al_integrar(&b, &p);
    let diario = f.publicado(&bare, "lotes/noche.yml");
    let paradas: Vec<&str> = diario
        .lines()
        .filter(|l| l.contains("\"evento\":\"parada\""))
        .collect();
    assert_eq!(paradas.len(), 1, "{diario}");
    assert!(
        paradas[0].contains("\"id\":\"TASK-001\"")
            && paradas[0].contains("\"motivo\":\"integrar-en-lote\""),
        "{diario}"
    );
    // El progreso que quedo de antes (huerfano) se borra al relanzar.
    assert!(!tc2::progreso::hay_lote(&g, &clon, "noche"));
    std::fs::write(progreso_de(&clon), &progreso).unwrap();
    assert!(tc2::progreso::hay_lote(&g, &clon, "noche"));
    for _ in 0..2 {
        let otra = b.correr(&p, 1, None);
        assert_eq!(
            (
                otra[0].resultado,
                otra[0].valor("etapa"),
                otra[0].valor("accion"),
                otra[0].valor("motivo"),
                otra[0].valor("parada")
            ),
            (
                Resultado::Rechazada,
                Some("parar"),
                Some("detener"),
                Some("parado"),
                Some("integrar-en-lote")
            ),
            "{}",
            otra[0].linea()
        );
        assert!(!tc2::progreso::hay_lote(&g, &clon, "noche"));
    }
    assert_eq!(f.publicado(&bare, "lotes/noche.yml"), diario);
    assert!(b.ci.integradas.borrow().is_empty());
    assert!(trailers(&f, &bare).is_empty());
}

/// C2 de TASK-087c: desde el lote parado, `--reanudar` anota un
/// `reanudado`, reescribe el progreso y sigue hasta el PR final sin repetir
/// nada (cada tarea una vez); repetir con `--reanudar` sin parada pendiente
/// no anota otro (D-c2).
#[test]
fn reanudar_sin_repetir() {
    let f = Fixture::nueva("lote-reanudar");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None), ("Dos", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    let mut p = pedido(&["TASK-001", "TASK-002"]);
    parar_al_integrar(&b, &p);
    p.reanudar = true;
    let primera = b.correr(&p, 1, None);
    assert_eq!(
        (
            primera[0].valor("reanudado"),
            primera[0].valor("accion"),
            primera[0].valor("progreso")
        ),
        (Some("si"), Some("continuar"), None),
        "{}",
        primera[0].linea()
    );
    let estado = tc2::progreso::linea_en(&clon, tc2::fecha::ahora());
    assert!(estado.contains("lote noche"), "{estado}");
    let lineas = b.correr(&p, 200, None);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.resultado, fin.valor("etapa"), fin.valor("motivo")),
        (Resultado::Esperando, Some("final"), Some("merge-pr")),
        "{}",
        fin.linea()
    );
    assert!(
        lineas.iter().all(|i| i.valor("reanudado").is_none()),
        "{lineas:?}"
    );
    let orden = ["TASK-001", "TASK-002"];
    assert_eq!(*b.ci.integradas.borrow(), orden);
    assert_eq!(trailers(&f, &bare), orden);
    let diario = f.publicado(&bare, "lotes/noche.yml");
    for (evento, n) in [("parada", 1), ("reanudado", 1), ("integrada", 2)] {
        assert_eq!(
            diario.matches(&format!("\"evento\":\"{evento}\"")).count(),
            n,
            "{evento}: {diario}"
        );
    }
}

/// Quita del diario del lote `noche` la `integrada` de `id`: un corte entre
/// `integrar-en-lote` y la escritura del diario.
struct SinIntegrada(&'static str);

impl Operacion for SinIntegrada {
    fn nombre(&self) -> &str {
        "sin-integrada"
    }
    fn anotacion(&self) -> String {
        format!("sin-integrada|{}", self.0)
    }
    fn exige_red(&self) -> bool {
        true
    }
    fn aplicar(&self, e: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let mut d = lote::diario::leer(e, "noche")?.unwrap();
        d.eventos
            .retain(|x| !(x.evento == "integrada" && x.id.as_deref() == Some(self.0)));
        Ok(vec![Cambio::nuevo(lote::diario::ruta("noche"), d.texto())])
    }
}

/// C3 de TASK-087c: TASK-001 se integra pero el diario no lo anota (se
/// quita a mano); al relanzar, su merge en `lote/noche` se reconcilia
/// (`integrada` con `motivo: reconciliada` y su sha, `reconciliadas=`) sin
/// volver a integrarla, y el lote llega al PR final.
#[test]
fn corte_tras_merge_se_reconcilia() {
    let f = Fixture::nueva("lote-reconcilia");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None), ("Dos", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    let p = pedido(&["TASK-001", "TASK-002"]);
    let l = b.correr(&p, 200, Some("integrar"));
    assert_eq!(l.last().unwrap().valor("etapa"), Some("integrar"));
    let antes = f.publicado(&bare, "lotes/noche.yml");
    let sha = antes
        .lines()
        .find(|x| x.contains("\"evento\":\"integrada\""))
        .and_then(|x| x.split("\"sha\":\"").nth(1))
        .map(|x| x[..40].to_owned())
        .unwrap();
    let ctx = estado::Contexto::nuevo(&g, &clon, &catalogo, None);
    let i = estado::transaccion(&ctx, &SinIntegrada("TASK-001"));
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert!(
        !f.publicado(&bare, "lotes/noche.yml")
            .contains("\"evento\":\"integrada\"")
    );
    let otra = b.correr(&p, 1, None);
    let l = otra[0].linea();
    assert!(l.contains(" reconciliadas=TASK-001"), "{l}");
    assert_eq!(
        (otra[0].valor("accion"), otra[0].valor("motivo")),
        (Some("continuar"), None),
        "{l}"
    );
    let diario = f.publicado(&bare, "lotes/noche.yml");
    let reconciliada = diario
        .lines()
        .find(|x| x.contains("\"evento\":\"integrada\""))
        .unwrap_or_else(|| panic!("sin integrada: {diario}"));
    assert!(
        reconciliada.contains("\"id\":\"TASK-001\"")
            && reconciliada.contains(&format!("\"sha\":\"{sha}\""))
            && reconciliada.contains("\"motivo\":\"reconciliada\""),
        "{reconciliada}"
    );
    let lineas = b.correr(&p, 200, None);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.valor("etapa"), fin.valor("motivo")),
        (Some("final"), Some("merge-pr")),
        "{}",
        fin.linea()
    );
    assert!(
        lineas
            .iter()
            .all(|i| !i.linea().contains(" reconciliadas=")),
        "{lineas:?}"
    );
    let orden = ["TASK-001", "TASK-002"];
    assert_eq!(*b.ci.integradas.borrow(), orden);
    assert_eq!(trailers(&f, &bare), orden);
}

/// Anota `tokens_implementacion: n` en el `tarea.md` de `id` (lo que
/// registraria quien la hizo).
struct ConTokens(&'static str, u64);

impl Operacion for ConTokens {
    fn nombre(&self) -> &str {
        "con-tokens"
    }
    fn anotacion(&self) -> String {
        format!("con-tokens|{}|{}", self.0, self.1)
    }
    fn exige_red(&self) -> bool {
        true
    }
    fn aplicar(&self, e: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let (mut t, cuerpo) = estado::tarea_de(e, self.0)?;
        t.tokens_implementacion = Some(self.1);
        Ok(vec![Cambio::nuevo(
            format!("{}/tarea.md", self.0),
            t.escribir(&cuerpo),
        )])
    }
}

/// C2 de TASK-087d: con `--presupuesto-tokens 1500`, TASK-001 integrada y
/// 1000 tokens anotados, reservar TASK-002 (1000 gastados mas 1000 de la
/// tipica) pasaria del tope: el lote para con `presupuesto-de-lote` antes de
/// reservarla, sin apartarla ni anotar `parada`, y vuelve a parar al
/// repetir. Con `--reanudar --presupuesto-tokens 3000` se anota un solo
/// `presupuesto` y el lote llega al PR final.
#[test]
fn presupuesto_para_y_reanuda_ampliado() {
    let f = Fixture::nueva("lote-presupuesto");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None), ("Dos", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    let mut p = pedido(&["TASK-001", "TASK-002"]);
    p.presupuesto.tokens = Some(1500);
    let l = b.correr(&p, 200, Some("integrar"));
    assert_eq!(l.last().unwrap().valor("etapa"), Some("integrar"));
    let ctx = estado::Contexto::nuevo(&g, &clon, &catalogo, None);
    let i = estado::transaccion(&ctx, &ConTokens("TASK-001", 1000));
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    for _ in 0..2 {
        let l = b.correr(&p, 200, None);
        let fin = l.last().unwrap();
        assert_eq!(
            (
                fin.resultado,
                fin.valor("etapa"),
                fin.valor("motivo"),
                fin.valor("tarea"),
                fin.valor("excede"),
                fin.valor("gastado"),
                fin.valor("tipica"),
                fin.valor("presupuesto"),
            ),
            (
                Resultado::Rechazada,
                Some("parar"),
                Some("presupuesto-de-lote"),
                Some("TASK-002"),
                Some("tokens"),
                Some("1000"),
                Some("1000"),
                Some("1500"),
            ),
            "{}",
            fin.linea()
        );
        assert!(!tc2::progreso::hay_lote(&g, &clon, "noche"));
    }
    let diario = f.publicado(&bare, "lotes/noche.yml");
    assert!(diario.contains("\"tokens\":1500"), "{diario}");
    for evento in ["apartada", "parada", "presupuesto"] {
        assert!(
            !diario.contains(&format!("\"evento\":\"{evento}\"")),
            "{evento}: {diario}"
        );
    }
    assert!(
        !diario
            .lines()
            .any(|x| x.contains("\"evento\":\"empezada\"") && x.contains("TASK-002")),
        "{diario}"
    );
    let t2 = f.publicado(&bare, "TASK-002/tarea.md");
    assert!(!t2.contains("\nbase:"), "{t2}");

    // Otra cifra sin `--reanudar` no cambia nada.
    let mut sin_reanudar = p.clone();
    sin_reanudar.presupuesto.tokens = Some(3000);
    let otra = b.correr(&sin_reanudar, 1, None);
    assert_eq!(
        (otra[0].valor("etapa"), otra[0].valor("motivo")),
        (Some("parar"), Some("presupuesto-sin-reanudar")),
        "{}",
        otra[0].linea()
    );
    assert_eq!(f.publicado(&bare, "lotes/noche.yml"), diario);

    // IMP-1 de la ronda 1: sin flags, el tope sale del diario y sigue parando.
    let mut sin_flags = p.clone();
    sin_flags.presupuesto = Default::default();
    let l = b.correr(&sin_flags, 1, None);
    assert_eq!(
        (l[0].valor("motivo"), l[0].valor("presupuesto")),
        (Some("presupuesto-de-lote"), Some("1500")),
        "{}",
        l[0].linea()
    );
    assert_eq!(f.publicado(&bare, "lotes/noche.yml"), diario);

    // Con `--reanudar` y la cifra nueva sigue hasta el PR final.
    p.reanudar = true;
    p.presupuesto.tokens = Some(3000);
    let lineas = b.correr(&p, 200, None);
    let fin = lineas.last().unwrap();
    assert_eq!(
        (fin.resultado, fin.valor("etapa"), fin.valor("motivo")),
        (Resultado::Esperando, Some("final"), Some("merge-pr")),
        "{}",
        fin.linea()
    );
    let orden = ["TASK-001", "TASK-002"];
    assert_eq!(*b.ci.integradas.borrow(), orden);
    let diario = f.publicado(&bare, "lotes/noche.yml");
    let ampliaciones: Vec<&str> = diario
        .lines()
        .filter(|x| x.contains("\"evento\":\"presupuesto\""))
        .collect();
    assert_eq!(ampliaciones.len(), 1, "{diario}");
    assert!(ampliaciones[0].contains("\"tokens\":3000"), "{diario}");
}

/// C2 de TASK-087e: el cuerpo del PR final es el informe del lote, con la
/// reconciliada que anota la misma llamada (el diario leido al empezar aun
/// no la tiene). Lote de una: TASK-001 se integra pero el diario no lo
/// anota; la llamada siguiente la reconcilia y abre el PR final.
#[test]
fn pr_final_lleva_informe() {
    let f = Fixture::nueva("lote-informe-pr");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    let p = pedido(&["TASK-001"]);
    let l = b.correr(&p, 200, Some("integrar"));
    assert_eq!(l.last().unwrap().valor("etapa"), Some("integrar"));
    let ctx = estado::Contexto::nuevo(&g, &clon, &catalogo, None);
    let i = estado::transaccion(&ctx, &SinIntegrada("TASK-001"));
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let otra = b.correr(&p, 1, None);
    let l = otra[0].linea();
    assert!(l.contains(" reconciliadas=TASK-001"), "{l}");
    assert_eq!(otra[0].valor("etapa"), Some("final"), "{l}");
    let prs = b.ci.prs.borrow().clone();
    let n = prs.iter().position(|(_, base)| base == "develop").unwrap();
    let cuerpo = b.ci.cuerpos.borrow()[n].clone();
    assert!(
        cuerpo.starts_with("# Informe del lote `noche`\n"),
        "{cuerpo}"
    );
    assert!(
        cuerpo.contains("- Tareas en el manifiesto: 1; integradas: 1; apartadas: 0 (0 en cascada); no entraron: 0; pendientes: 0.\n"),
        "{cuerpo}"
    );
    assert!(cuerpo.contains("\n## Terminadas\n\nninguna\n"), "{cuerpo}");
    assert!(
        cuerpo.contains("\n## Reconciliadas\n\n| Tarea | Rondas | Head integrado | Tokens |\n|---|---|---|---|\n| TASK-001 |"),
        "{cuerpo}"
    );
}

/// C2 de TASK-087e: `--informe` no da paso. Sin diario, `rechazada
/// motivo=sin-diario` sin crear `lote/noche`; con el lote recien lanzado,
/// `tc2 lote --informe` (aun con la credencial de la persona en el entorno,
/// D-e2) imprime el informe tras la linea, sin reservar la siguiente ni
/// tocar el diario.
#[test]
fn informe_sin_dar_paso() {
    let f = Fixture::nueva("lote-informe");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None), ("Dos", None)]);
    let b = bucle(&f, &g, &bare, &clon, false);
    let mut p = pedido(&["TASK-001", "TASK-002"]);
    p.informe = true;
    let (i, texto) = b.con_entorno(|e, _| lote::informe_en(e, &p));
    assert_eq!(
        (i.resultado, i.valor("motivo")),
        (Resultado::Rechazada, Some("sin-diario")),
        "{}",
        i.linea()
    );
    assert!(texto.is_none());
    let ramas = f.crudo(&bare, &["for-each-ref", "refs/heads/lote"]);
    assert!(ramas.trim().is_empty(), "{ramas}");

    p.informe = false;
    let l = b.correr(&p, 1, None);
    assert_eq!(
        l[0].valor("etapa"),
        Some("crear-rama-lote"),
        "{}",
        l[0].linea()
    );
    let diario = f.publicado(&bare, "lotes/noche.yml");
    let mut entorno = f.entorno();
    entorno.push(("TC2_TOKEN_PERSONA".into(), "t".into()));
    let o = comun::lanzar(
        &clon,
        entorno,
        &[
            "lote",
            "TASK-001",
            "TASK-002",
            "--nombre",
            "noche",
            "--informe",
        ],
    );
    let out = comun::texto(&o.stdout);
    let (linea, informe) = out.split_once('\n').unwrap_or((&out, ""));
    assert_eq!(
        linea,
        "lote ok nombre=noche etapa=informe accion=detener",
        "{out}{}",
        comun::texto(&o.stderr)
    );
    assert!(informe.starts_with("# Informe del lote `noche`\n"), "{out}");
    assert!(
        informe.contains("- Tareas en el manifiesto: 2; integradas: 0; apartadas: 0 (0 en cascada); no entraron: 0; pendientes: 2.\n"),
        "{out}"
    );
    assert_eq!(f.publicado(&bare, "lotes/noche.yml"), diario);
    assert!(!diario.contains("\"evento\":\"empezada\""), "{diario}");
    let t1 = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(!t1.contains("\nbase:"), "{t1}");
}

/// Rellena el `## Resultado` de una tarea del lote (lo que hace quien la
/// cierra; `finish` lo exige, y el lote cierra con sus mismas guardas, P2a
/// de TASK-090c) y, con `estimacion`, le guarda una estimacion con total.
struct Rellenar(&'static str, Option<&'static str>);

impl Operacion for Rellenar {
    fn nombre(&self) -> &str {
        "rellenar"
    }
    fn anotacion(&self) -> String {
        format!("rellenar|{}", self.0)
    }
    fn exige_red(&self) -> bool {
        true
    }
    fn aplicar(&self, e: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let (mut t, mut c) = estado::tarea_de(e, self.0)?;
        c.poner_seccion(
            "Resultado",
            "## Resultado\n\nHecho en el lote.\n\n".to_owned(),
        );
        if let Some(y) = self.1 {
            t.poner_estimacion(&tc2::estimacion::Estimacion::leer(y).unwrap());
        }
        Ok(vec![Cambio::nuevo(
            format!("{}/tarea.md", self.0),
            t.escribir(&c),
        )])
    }
}

/// Una estimacion con total (la forma del punto 7 de F1-17).
const ESTIMACION: &str = "estimacion:\n  calculada: \"2026-11-15T12:00:00Z\"\n  nivel: \"carril\"\n  n: 5\n  por_fase: null\n  total: [50, 96]\n  agente: null\n";

/// El lote `noche` de TASK-001 y TASK-002 hasta el PR final, con las dos
/// tareas rellenadas por `rellenar`.
fn lote_hasta_el_pr_final<'a>(
    f: &'a Fixture,
    g: &'a Git,
    bare: &Path,
    clon: &'a Path,
    rellenar: &[Rellenar],
) -> Bucle<'a> {
    let b = bucle(f, g, bare, clon, false);
    let l = b.correr(&pedido(&["TASK-001", "TASK-002"]), 200, None);
    assert_eq!(l.last().unwrap().valor("etapa"), Some("final"));
    let ctx = estado::Contexto::nuevo(g, clon, &catalogo, None);
    for r in rellenar {
        let i = estado::transaccion(&ctx, r);
        assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    }
    b
}

/// La persona mergea el PR final: `lote/noche` en `develop` con `--no-ff`.
fn mergear_pr_final(b: &Bucle<'_>) {
    b.ci.git(&["fetch", "-q", "origin"]);
    b.ci.git(&["checkout", "-q", "-B", "dev", "origin/develop"]);
    b.ci.git(&[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "Merge lote",
        &format!("origin/{RAMA}"),
    ]);
    b.ci.git(&["push", "-q", "origin", "HEAD:refs/heads/develop"]);
}

/// C3 de TASK-090c (F8-7, D6 y P1a): sin el merge del PR final, `fin`
/// espera sin tocar las tareas; tras el merge, cierra cada integrada con la
/// operacion de `finish`: `terminada`, la fila `finish` y su `## Duracion`
/// calculada con `error_de_tarea` y los commits de `develop` (sin
/// `sin-log`), igual que la recalcula el test; repetir no escribe nada.
#[test]
fn fin_cierra_las_integradas_con_duracion() {
    let f = Fixture::nueva("lote-fin");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None), ("Dos", None)]);
    let rellenar = [
        Rellenar("TASK-001", Some(ESTIMACION)),
        Rellenar("TASK-002", None),
    ];
    let b = lote_hasta_el_pr_final(&f, &g, &bare, &clon, &rellenar);
    let p = pedido(&["TASK-001", "TASK-002"]);
    let espera = b.correr(&p, 1, None);
    assert_eq!(
        (
            espera[0].resultado,
            espera[0].valor("etapa"),
            espera[0].valor("motivo")
        ),
        (Resultado::Esperando, Some("fin"), Some("merge-pr")),
        "{}",
        espera[0].linea()
    );
    for id in ["TASK-001", "TASK-002"] {
        let t = f.publicado(&bare, &format!("{id}/tarea.md"));
        assert!(t.contains("\nestado: \"en-revision\"\n"), "{id}: {t}");
    }

    // MEN-1 de la ronda 1: con solo la primera integrada en `develop` (su
    // `sha`, sin la segunda) tampoco cierra nada.
    let diario = f.publicado(&bare, "lotes/noche.yml");
    let primera = diario
        .lines()
        .find(|x| x.contains("\"evento\":\"integrada\""))
        .and_then(|x| x.split("\"sha\":\"").nth(1))
        .map(|x| x[..40].to_owned())
        .unwrap();
    b.ci.git(&["fetch", "-q", "origin"]);
    b.ci.git(&["checkout", "-q", "-B", "dev", "origin/develop"]);
    b.ci.git(&["merge", "-q", "--no-ff", "-m", "Solo la primera", &primera]);
    b.ci.git(&["push", "-q", "origin", "HEAD:refs/heads/develop"]);
    let parcial = b.correr(&p, 1, None);
    assert_eq!(
        (parcial[0].resultado, parcial[0].valor("motivo")),
        (Resultado::Esperando, Some("merge-pr")),
        "{}",
        parcial[0].linea()
    );
    for id in ["TASK-001", "TASK-002"] {
        let t = f.publicado(&bare, &format!("{id}/tarea.md"));
        assert!(t.contains("\nestado: \"en-revision\"\n"), "{id}: {t}");
    }

    mergear_pr_final(&b);
    let cierre = b.correr(&p, 1, None);
    let l = cierre[0].linea();
    assert_eq!(cierre[0].resultado, Resultado::Ok, "{l}");
    assert!(l.contains(" etapa=fin ") && l.contains(" pr=3"), "{l}");
    assert!(l.ends_with(" cerradas=TASK-001,TASK-002"), "{l}");
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let commits = tc2::estimacion::commits_de(&g, &clon);
    for id in ["TASK-001", "TASK-002"] {
        let texto = f.publicado(&bare, &format!("{id}/tarea.md"));
        assert!(texto.contains("\nestado: \"terminada\"\n"), "{id}: {texto}");
        assert!(texto.contains("| finish |"), "{id}: {texto}");
        assert!(!texto.contains("sin-log"), "{id}: {texto}");
        let tc2::tarea::Documento::Formato2(t, c) = tc2::tarea::leer(&texto).unwrap() else {
            panic!("{id}: no es formato 2");
        };
        let esperada = tc2::estimacion::duracion::escribir(
            &tc2::estimacion::error_de_tarea(&t, &c, commits.de_tarea(id)),
            false,
        );
        assert!(
            texto.contains(&esperada),
            "{id}: falta\n{esperada}\nen\n{texto}"
        );
    }
    // Con estimacion, cifras; sin ella, el motivo.
    let uno = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(uno.contains("\n| total | 50 |"), "{uno}");
    let dos = f.publicado(&bare, "TASK-002/tarea.md");
    assert!(dos.contains("## Duracion\n\nmotivo: "), "{dos}");

    let rama_estado = |f: &Fixture| f.crudo(&bare, &["rev-parse", estado::RAMA]);
    let antes = rama_estado(&f);
    let otra = b.correr(&p, 1, None);
    assert_eq!(
        otra[0].resultado,
        Resultado::SinCambios,
        "{}",
        otra[0].linea()
    );
    assert_eq!(rama_estado(&f), antes);

    let mut pi = pedido(&["TASK-001", "TASK-002"]);
    pi.informe = true;
    // C1 y C2 por `tc2 lote --informe`: los hallazgos de cada tarea salen de
    // los informes de `revision/` (el doble acepta un IMPORTANTE), y el
    // estimado de la que tiene estimacion, de su `## Duracion`.
    let (_, texto) = b.con_entorno(|e, _| lote::informe_en(e, &pi));
    let texto = texto.unwrap();
    let fila = |id: &str| {
        texto
            .lines()
            .find(|x| x.starts_with(&format!("| {id} |")))
            .unwrap_or_default()
            .to_owned()
    };
    let (uno, dos) = (fila("TASK-001"), fila("TASK-002"));
    assert!(
        uno.contains(" | - | 50 | ") && uno.ends_with(" | 0/1/0 |"),
        "{texto}"
    );
    assert!(dos.ends_with(" | - | - | - | 0/1/0 |"), "{texto}");
    assert!(texto.contains("; no entraron: 0;"), "{texto}");
    assert!(
        texto.contains(" de 2 integradas con `## Duracion`)"),
        "{texto}"
    );
}

/// C3 de TASK-090c (P3a): una tarea que `finish` rechazaria (sin
/// `## Resultado`) sale en `sin-cerrar=<id>:<motivo>` sin tocarla, y las
/// que la siguen en el orden se cierran igual.
#[test]
fn fin_con_una_rechazada_cierra_las_demas() {
    let f = Fixture::nueva("lote-fin-rechazo");
    let g = f.git();
    let (bare, clon) = repo(&f, &g, CONFIG, &[("Uno", None), ("Dos", None)]);
    let b = lote_hasta_el_pr_final(&f, &g, &bare, &clon, &[Rellenar("TASK-002", None)]);
    mergear_pr_final(&b);
    let cierre = b.correr(&pedido(&["TASK-001", "TASK-002"]), 1, None);
    let l = cierre[0].linea();
    assert_eq!(cierre[0].resultado, Resultado::Ok, "{l}");
    assert!(
        l.contains(" cerradas=TASK-002 ")
            && l.ends_with(" sin-cerrar=TASK-001:resultado-sin-rellenar"),
        "{l}"
    );
    let uno = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(
        uno.contains(
            "
estado: \"en-revision\"
"
        ),
        "{uno}"
    );
    assert!(!uno.contains("## Duracion"), "{uno}");
    let dos = f.publicado(&bare, "TASK-002/tarea.md");
    assert!(
        dos.contains(
            "
estado: \"terminada\"
"
        ) && dos.contains("## Duracion"),
        "{dos}"
    );
}
