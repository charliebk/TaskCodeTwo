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
use tc2::estado::{self, Operacion};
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

const RAMA: &str = "lote/noche";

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
    fn abrir_pr(&self, rama: &str, base: &str, _: &str, _: &str) -> Informe {
        let mut prs = self.prs.borrow_mut();
        let par = (rama.to_owned(), base.to_owned());
        if let Some(n) = prs.iter().position(|p| *p == par) {
            return Informe::nuevo("abrir-pr", Resultado::SinCambios)
                .con("pr", (n + 1).to_string());
        }
        prs.push(par);
        Informe::nuevo("abrir-pr", Resultado::Ok).con("pr", prs.len().to_string())
    }
    fn estado_puertas(&self, _: Rol, _: u64, _: &ModeloPuertas) -> Informe {
        self.puertas
            .borrow()
            .clone()
            .unwrap_or_else(|| Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Error))
    }
    fn leer_revision(&self, _: Rol, pr: u64, _: u64) -> Paso<RevisionPublicada> {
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

/// El informe del revisor doble para `sha` en la ronda `ronda`.
fn informe(sha: &str, ronda: u32, verde: bool) -> RevisionPublicada {
    let (veredicto, importantes, estado) = if verde {
        ("verde", 0, "cerrado")
    } else {
        ("rojo", 1, "abierto")
    };
    let aceptado: tc2::hallazgos::AceptadoDe = serde_json::from_str(&format!(
        r#"{{"revisora":"rev:a","hallazgo":{{"id":"I1","severidad":"IMPORTANTE","clase":"contrato","fichero":"src/a.txt","linea":1,"descripcion":"d","evidencia":{{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}}}},"ronda":1,"estado":"{estado}"}}"#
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

    fn correr(&self, pedido: &Pedido, maximo: usize, parar_tras: Option<&str>) -> Vec<Informe> {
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
        let mut lineas = Vec::new();
        for _ in 0..maximo {
            let i = lote::lote_en(&e, pedido);
            eprintln!("  {}", i.linea());
            lineas.push(i.clone());
            if i.valor("accion") != Some("continuar") || i.valor("etapa") == parar_tras {
                break;
            }
            let id = i.valor("tarea").unwrap_or("").to_owned();
            match (i.valor("delegar"), i.valor("motivo")) {
                (Some("diseno"), _) => {
                    let g = plan::guardar_en(
                        &base,
                        &id,
                        "plan-final.md",
                        "# Plan\n\nArreglar `src/a.txt`.\n",
                    );
                    assert!(g.resultado.es_exito(), "{}", g.linea());
                }
                (Some("implementacion" | "correccion"), _) => {
                    let n = *self.rondas.borrow();
                    self.commit(&id, &format!("version {n}\n"));
                    *self.ci.puertas.borrow_mut() = Some(pendiente());
                }
                (None, Some("revision-ia-pendiente")) => {
                    *self.rondas.borrow_mut() += 1;
                    let ronda = *self.rondas.borrow();
                    let verde = !self.rojo;
                    *self.ci.puertas.borrow_mut() = Some(if verde {
                        Informe::nuevo("estado-puertas", Resultado::Ok)
                    } else {
                        Informe::nuevo("estado-puertas", Resultado::Rechazada)
                            .con("motivo", "check-rojo")
                            .con_lista("checks", vec!["revision-ia".to_owned()])
                    });
                    *self.ci.revision.borrow_mut() = Some(informe(&self.cabeza(&id), ronda, verde));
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
        }),
        rojo,
        rondas: RefCell::new(0),
    }
}

fn pedido(ids: &[&str]) -> Pedido {
    Pedido {
        nombre: "noche".to_owned(),
        ids: ids.iter().map(|s| (*s).to_owned()).collect(),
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
