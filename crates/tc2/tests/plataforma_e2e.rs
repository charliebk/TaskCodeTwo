//! F2-6, criterio 1: E2E del adaptador GitHub contra un repo de pruebas real.
//!
//! Ignorados por defecto (escriben en GitHub y necesitan red). Se lanzan a
//! mano con:
//!
//! ```text
//! TC2_E2E_REPO=dueno/repo TC2_E2E_TOKEN=... cargo test -p tc2 --test plataforma_e2e -- --ignored --nocapture --test-threads=1
//! ```
//!
//! El repo tiene que ser publico (los rulesets de GitHub Free solo funcionan
//! en publicos), con `main` y `develop`. Una sola cuenta hace de agente y de
//! persona (decision 2 del plan). El arnes crea ramas, commits y el ruleset
//! con su propio cliente (no es parte del puerto: `aplicar-puertas` es de
//! F3-1) y deja el repo como estaba: cierra los PR que no se mergean, borra
//! las ramas y el ruleset.
//!
//! F6-1 (TASK-047), `persona_aprueba_pr_del_agente`: el agente es una GitHub
//! App instalada en el repo de pruebas y la persona, la cuenta de
//! `TC2_E2E_TOKEN`. Variables:
//!
//! - `TC2_E2E_REPO`: `dueno/repo` (el mismo de arriba).
//! - `TC2_E2E_TOKEN`: token de la persona (aprueba, cierra y limpia).
//! - `TC2_E2E_APP_ID`: id de la App del agente.
//! - `TC2_E2E_APP_CLAVE`: ruta al PEM de la clave privada de esa App.
//!
//! ```text
//! TC2_E2E_REPO=dueno/repo TC2_E2E_TOKEN=... TC2_E2E_APP_ID=... TC2_E2E_APP_CLAVE=/ruta/app.pem cargo test -p tc2 --test plataforma_e2e persona_aprueba_pr_del_agente -- --ignored --nocapture --test-threads=1
//! ```
//!
//! F6-2 (TASK-048), `review_abre_el_pr_del_agente_contra_develop`: las
//! mismas variables (la persona solo prepara y limpia; el push y el PR los
//! hace la App con `tc2::revision::publicar`). El repo necesita `develop`.
//! Cierra el PR y borra la rama aunque falle a medias.
//!
//! ```text
//! TC2_E2E_REPO=dueno/repo TC2_E2E_TOKEN=... TC2_E2E_APP_ID=... TC2_E2E_APP_CLAVE=/ruta/app.pem cargo test -p tc2 --test plataforma_e2e review_abre_el_pr_del_agente_contra_develop -- --ignored --nocapture --test-threads=1
//! ```

//!
//! TASK-066d (F9-4), `equipo_real_contra_github`: las mismas variables. Tres
//! clones con la App lanzan `tc2 new` a la vez contra la rama de estado del
//! repo de pruebas (al arrancar se borra `taskcodetwo/tareas` y se asegura
//! `.taskcode/personas.yml` en `develop` con la persona del token, solo si
//! falta); despues `tc2 identidad` con la persona y `tc2 start` del agente.
//! Deja la rama de estado para poder mirarla. Una sola persona real: F2-13
//! con tres usuarios de plataforma queda fuera (limite aceptado).
//!
//! ```text
//! TC2_E2E_REPO=dueno/repo TC2_E2E_TOKEN=... TC2_E2E_APP_ID=... TC2_E2E_APP_CLAVE=/ruta/app.pem cargo test -p tc2 --test plataforma_e2e equipo_real_contra_github -- --ignored --nocapture --test-threads=1
//! ```

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod agente_git;
mod arnes_e2e;
mod comun;

use std::cell::{Cell, RefCell};

use arnes_e2e::{sufijo, ver};
use serde_json::{Value, json};
use tc2::contrato::Resultado;
use tc2::plataforma::credenciales::de_entorno_con;
use tc2::plataforma::http::{Base, Cliente, Metodo};
use tc2::plataforma::{
    AutorGit, Credenciales, CredencialesApp, CredencialesFijas, GitHub, ModeloPuertas, Personas,
    Plataforma, Proveedor, Rol, Secreto,
};

struct Entorno {
    repo: String,
    token: String,
}

fn entorno() -> Entorno {
    let repo = std::env::var("TC2_E2E_REPO").expect("define TC2_E2E_REPO=dueno/repo");
    let token = std::env::var("TC2_E2E_TOKEN").expect("define TC2_E2E_TOKEN");
    Entorno { repo, token }
}

/// Cliente del arnes: llamadas que el puerto no tiene (crear ramas,
/// commits, rulesets, reviews; borrar), solo para preparar y limpiar.
struct Arnes {
    cliente: arnes_e2e::Cliente,
    e: Entorno,
}

impl Arnes {
    fn nuevo() -> Self {
        Self {
            cliente: arnes_e2e::Cliente::nuevo("application/vnd.github+json"),
            e: entorno(),
        }
    }

    fn api(&self, metodo: &str, ruta: &str, cuerpo: Option<Value>) -> (u16, Value) {
        self.intentar(metodo, ruta, cuerpo).expect("red")
    }

    /// Como `api`, sin entrar en panico: para limpiar desde `Drop`.
    fn intentar(&self, metodo: &str, ruta: &str, cuerpo: Option<Value>) -> Option<(u16, Value)> {
        let url = format!("https://api.github.com/repos/{}{ruta}", self.e.repo);
        self.cliente
            .intentar_con(&self.e.token, metodo, &url, cuerpo)
    }

    fn sha_de(&self, rama: &str) -> String {
        let (e, v) = self.api("GET", &format!("/commits/{rama}"), None);
        assert_eq!(e, 200, "{v}");
        v["sha"].as_str().unwrap().to_owned()
    }

    /// Rama nueva desde `base`, con un commit; devuelve el sha del commit.
    fn rama_con_commit(&self, rama: &str, base: &str) -> String {
        let sha = self.sha_de(base);
        let (e, v) = self.api(
            "POST",
            "/git/refs",
            Some(json!({"ref": format!("refs/heads/{rama}"), "sha": sha})),
        );
        assert_eq!(e, 201, "{v}");
        let contenido = "cHJ1ZWJhIEUyRSBkZSBUQVNLLTAyMQo="; // «prueba E2E de TASK-021»
        let (e, v) = self.api(
            "PUT",
            &format!("/contents/e2e/{rama}.txt"),
            Some(json!({"message": "e2e: commit de prueba", "content": contenido, "branch": rama})),
        );
        assert_eq!(e, 201, "{v}");
        v["commit"]["sha"].as_str().unwrap().to_owned()
    }

    /// La persona del token: `(id, login)` de `GET /user`.
    fn persona(&self) -> (u64, String) {
        let (e, yo) = self
            .cliente
            .intentar_con(&self.e.token, "GET", "https://api.github.com/user", None)
            .expect("red");
        assert_eq!(e, 200, "{yo}");
        (
            yo["id"].as_u64().unwrap(),
            yo["login"].as_str().unwrap().to_owned(),
        )
    }

    /// `.taskcode/personas.yml` en `develop` con la persona `(id, login)`;
    /// solo se escribe si falta (commit irreversible en `develop`).
    fn asegurar_personas(&self, (id, login): (u64, &str)) {
        let ruta = "/contents/.taskcode/personas.yml";
        let (e, v) = self.api("GET", &format!("{ruta}?ref=develop"), None);
        if e == 200 {
            return;
        }
        assert_eq!(e, 404, "{v}");
        let texto = format!("---\npersonas:\n  - {{id: {id}, login: \"{login}\"}}\n");
        let cuerpo = json!({
            "message": "e2e: personas de TASK-066d",
            "content": base64(&texto),
            "branch": "develop",
        });
        let (e, v) = self.api("PUT", ruta, Some(cuerpo));
        assert_eq!(e, 201, "{v}");
    }

    fn borrar_rama(&self, rama: &str) {
        let _ = self.intentar("DELETE", &format!("/git/refs/heads/{rama}"), None);
    }

    fn cerrar_pr(&self, n: &str) {
        let _ = self.intentar(
            "PATCH",
            &format!("/pulls/{n}"),
            Some(json!({"state": "closed"})),
        );
    }
}

/// Deja el repo de pruebas como estaba aunque una asercion falle a medias:
/// cierra los PR, borra las ramas y el ruleset que se hayan apuntado.
struct Limpieza<'a> {
    arnes: &'a Arnes,
    prs: RefCell<Vec<String>>,
    ramas: RefCell<Vec<String>>,
    ruleset: Cell<Option<u64>>,
}

impl<'a> Limpieza<'a> {
    fn nueva(arnes: &'a Arnes) -> Self {
        Self {
            arnes,
            prs: RefCell::default(),
            ramas: RefCell::default(),
            ruleset: Cell::new(None),
        }
    }

    fn rama(&self, r: &str) {
        self.ramas.borrow_mut().push(r.to_owned());
    }

    fn pr(&self, n: &str) {
        self.prs.borrow_mut().push(n.to_owned());
    }
}

impl Drop for Limpieza<'_> {
    fn drop(&mut self) {
        for n in self.prs.borrow().iter() {
            self.arnes.cerrar_pr(n);
        }
        for r in self.ramas.borrow().iter() {
            self.arnes.borrar_rama(r);
        }
        if let Some(id) = self.ruleset.get() {
            let _ = self
                .arnes
                .intentar("DELETE", &format!("/rulesets/{id}"), None);
        }
    }
}

/// La App del agente (`TC2_E2E_APP_ID`, `TC2_E2E_APP_CLAVE`): su token de
/// instalacion, su autor de git y su cuenta `<slug>[bot]`, que tiene que
/// existir y ser un bot.
fn agente_app(arnes: &Arnes) -> (Secreto, AutorGit, String) {
    let app_id = std::env::var("TC2_E2E_APP_ID").expect("define TC2_E2E_APP_ID");
    let clave = std::env::var("TC2_E2E_APP_CLAVE").expect("define TC2_E2E_APP_CLAVE");
    let app = CredencialesApp::desde_fichero(
        &app_id,
        std::path::Path::new(&clave),
        &Base::github(),
        &arnes.e.repo,
        Rol::Agente,
    )
    .unwrap();
    let slug = app.slug().unwrap();
    let bot = format!("{slug}[bot]");
    let (e, cuenta) = arnes
        .cliente
        .intentar_con(
            &arnes.e.token,
            "GET",
            &format!("https://api.github.com/users/{bot}"),
            None,
        )
        .expect("red");
    assert_eq!(e, 200, "{cuenta}");
    assert_eq!(cuenta["type"], "Bot", "{cuenta}");
    let token_app = app.obtener(Rol::Agente).unwrap();
    (
        token_app,
        AutorGit::bot_github(&slug, cuenta["id"].as_u64()),
        bot,
    )
}

/// `texto` en base64 (lo que pide la API de contenidos de GitHub al escribir
/// un fichero; TASK-066d).
fn base64(texto: &str) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for trozo in texto.as_bytes().chunks(3) {
        let b = [
            trozo[0],
            *trozo.get(1).unwrap_or(&0),
            *trozo.get(2).unwrap_or(&0),
        ];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        for (k, desp) in [18, 12, 6, 0].into_iter().enumerate() {
            if k <= trozo.len() {
                s.push(char::from(T[(n >> desp & 63) as usize]));
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn adaptador(repo: &str, token: &str, personas: Personas) -> GitHub {
    let s = Secreto::nuevo(token);
    let c = CredencialesFijas::nuevas()
        .con(Rol::Agente, s.clone())
        .con(Rol::Persona, s);
    GitHub::nuevo(Base::github(), repo, Box::new(c), personas).unwrap()
}

/// (a) Recorrido: abrir-pr idempotente, estado-puertas, merge-pr
/// idempotente, firma del merge (web-flow no cuenta), permisos de la CI,
/// lectura de reglas, y errores 401, 404 y sin commits dirigidos.
#[test]
#[ignore = "E2E: escribe en el repo de pruebas de GitHub (TC2_E2E_REPO, TC2_E2E_TOKEN)"]
fn recorrido_contra_github() {
    let arnes = Arnes::nuevo();
    let (repo, token) = (arnes.e.repo.clone(), arnes.e.token.clone());
    let yo = adaptador(&repo, &token, Personas::default())
        .identidad(Rol::Agente)
        .unwrap();
    eprintln!("  identidad: login={} type={}", yo.login, yo.tipo);
    assert_eq!(yo.tipo, "User");
    let gh = adaptador(&repo, &token, Personas::nuevas([yo.id]));
    let rama = format!("e2e/a-{}", sufijo());
    let limpieza = Limpieza::nueva(&arnes);
    limpieza.rama(&rama);
    let sha = arnes.rama_con_commit(&rama, "main");

    let i = gh.abrir_pr(
        &rama,
        "main",
        "E2E TASK-021 (a)",
        "PR de prueba del adaptador",
    );
    assert_eq!(i.resultado, Resultado::Ok, "{}", ver(&i));
    ver(&i);
    let n = i.valor("pr").unwrap().to_owned();
    let i = gh.abrir_pr(&rama, "main", "E2E TASK-021 (a)", "otra vez");
    assert_eq!(ver(&i), format!("abrir-pr sin-cambios pr={n}"));

    let num: u64 = n.parse().unwrap();
    let modelo = ModeloPuertas::default();
    let i = gh.estado_puertas(Rol::Agente, num, &modelo);
    assert_eq!(
        ver(&i),
        format!("estado-puertas esperando pr={num} aprobaciones=0 ignoradas=0 falta=aprobacion")
    );
    let i = gh.estado_puertas(Rol::Persona, num, &modelo);
    assert_eq!(i.resultado, Resultado::Esperando, "{}", ver(&i));

    // Head distinto del evaluado: ni siquiera se intenta.
    let i = gh.merge_pr(num, &"0".repeat(40));
    assert_eq!(
        ver(&i),
        format!("merge-pr rechazada pr={num} motivo=head-cambiado")
    );
    // main no tiene reglas: la persona puede mergear.
    let i = gh.merge_pr(num, &sha);
    assert_eq!(i.resultado, Resultado::Ok, "{}", ver(&i));
    ver(&i);
    let i = gh.merge_pr(num, &sha);
    assert_eq!(
        ver(&i),
        format!("merge-pr sin-cambios pr={num} estado=mergeado")
    );
    let i = gh.estado_puertas(Rol::Agente, num, &modelo);
    assert_eq!(
        ver(&i),
        format!("estado-puertas sin-cambios pr={num} estado=mergeado")
    );

    // El merge lo firma GitHub (web-flow): verificado, pero no es una
    // aprobacion de persona (F1-6, regla 4).
    let merge = arnes.sha_de("main");
    let f = gh.firma_commit(&merge).unwrap();
    eprintln!(
        "  firma del merge: verificada={} motivo={} committer={:?}",
        f.verificada,
        f.motivo,
        f.committer.as_ref().map(|c| (&c.login, &c.tipo))
    );
    assert!(f.verificada);
    assert_eq!(
        f.committer.as_ref().map(|c| c.login.as_str()),
        Some("web-flow")
    );
    assert!(!f.cuenta_como_aprobacion(&Personas::nuevas([yo.id])));

    let i = gh.leer_permisos_ci();
    assert_eq!(i.resultado, Resultado::Ok, "{}", ver(&i));
    assert_eq!(i.valor("ci-aprueba"), Some("false"));
    ver(&i);
    let reglas = gh.leer_puertas(Rol::Agente, "main").unwrap();
    eprintln!("  leer-puertas main: {reglas:?}");
    assert!(reglas.plan_da_reglas);

    // Sin commits nuevos respecto a la base.
    let vacia = format!("e2e/vacia-{}", sufijo());
    limpieza.rama(&vacia);
    let base_sha = arnes.sha_de("main");
    let (e, _) = arnes.api(
        "POST",
        "/git/refs",
        Some(json!({"ref": format!("refs/heads/{vacia}"), "sha": base_sha})),
    );
    assert_eq!(e, 201);
    let i = gh.abrir_pr(&vacia, "main", "E2E vacia", "");
    assert_eq!(ver(&i), "abrir-pr rechazada motivo=sin-commits");

    // Errores dirigidos: token que no vale y repo inexistente.
    let malo = adaptador(
        &repo,
        "ghp_token_que_no_existe_00000000000000",
        Personas::default(),
    );
    let s = malo.identidad(Rol::Agente).unwrap_err().salida(false);
    eprintln!(
        "  {}  [{}] {}",
        s.stdout.trim_end(),
        s.codigo,
        s.stderr.trim_end()
    );
    assert_eq!(
        (s.stdout.as_str(), s.codigo),
        ("identidad denegada motivo=credenciales rol=agente\n", 8)
    );
    assert!(s.stderr.contains("TC2_TOKEN_AGENTE"));
    let dueno = repo.split('/').next().unwrap();
    let otro = adaptador(
        &format!("{dueno}/no-existe-tc2-e2e"),
        &token,
        Personas::default(),
    );
    let s = otro.estado_puertas(Rol::Agente, 1, &modelo).salida(false);
    eprintln!(
        "  {}  [{}] {}",
        s.stdout.trim_end(),
        s.codigo,
        s.stderr.trim_end()
    );
    assert_eq!(
        (s.stdout.as_str(), s.codigo),
        (
            "estado-puertas denegada motivo=no-existe-o-sin-acceso rol=agente\n",
            8
        )
    );
    eprintln!("  llamadas del adaptador: {}", gh.registro().len());

    drop(limpieza);
}

/// (b) Puertas reales: con un ruleset en `develop` que exige 1 aprobacion,
/// GitHub bloquea el merge, el autor no puede aprobar su PR y la review
/// propia no cuenta.
#[test]
#[ignore = "E2E: escribe en el repo de pruebas de GitHub (TC2_E2E_REPO, TC2_E2E_TOKEN)"]
fn puertas_reales_contra_github() {
    let arnes = Arnes::nuevo();
    let (repo, token) = (arnes.e.repo.clone(), arnes.e.token.clone());
    let yo = adaptador(&repo, &token, Personas::default())
        .identidad(Rol::Agente)
        .unwrap();
    let gh = adaptador(&repo, &token, Personas::nuevas([yo.id]));
    let nombre = format!("tc2-e2e-{}", sufijo());
    let (e, v) = arnes.api(
        "POST",
        "/rulesets",
        Some(json!({
            "name": nombre, "target": "branch", "enforcement": "active",
            "conditions": {"ref_name": {"include": ["refs/heads/develop"], "exclude": []}},
            "rules": [{"type": "pull_request", "parameters": {
                "required_approving_review_count": 1,
                "dismiss_stale_reviews_on_push": false,
                "require_code_owner_review": false,
                "require_last_push_approval": false,
                "required_review_thread_resolution": false}}]
        })),
    );
    assert_eq!(e, 201, "{v}");
    let limpieza = Limpieza::nueva(&arnes);
    limpieza.ruleset.set(v["id"].as_u64());
    let rama = format!("e2e/b-{}", sufijo());
    limpieza.rama(&rama);
    let sha = arnes.rama_con_commit(&rama, "develop");

    let reglas = gh.leer_puertas(Rol::Agente, "develop").unwrap();
    eprintln!("  leer-puertas develop: {reglas:?}");
    assert!(reglas.rulesets.contains(&nombre));
    assert!(reglas.reglas_rama.iter().any(|t| t == "pull_request"));

    let i = gh.abrir_pr(&rama, "develop", "E2E TASK-021 (b)", "PR con puertas");
    assert_eq!(i.resultado, Resultado::Ok, "{}", ver(&i));
    ver(&i);
    let n = i.valor("pr").unwrap().to_owned();
    limpieza.pr(&n);
    let num: u64 = n.parse().unwrap();
    let modelo = ModeloPuertas {
        checks: Vec::new(),
        exigir_impuestas: vec!["G03".into()],
    };
    let i = gh.estado_puertas(Rol::Agente, num, &modelo);
    assert_eq!(
        ver(&i),
        format!("estado-puertas esperando pr={num} aprobaciones=0 ignoradas=0 falta=aprobacion")
    );

    // El autor no puede aprobar su propio PR (documental en F1-6).
    let (e, v) = arnes.api(
        "POST",
        &format!("/pulls/{n}/reviews"),
        Some(json!({"event": "APPROVE", "body": "auto-aprobacion (tiene que fallar)"})),
    );
    eprintln!("  auto-aprobacion: {e} {}", v["errors"]);
    assert_eq!(e, 422, "{v}");
    // Una review de comentario: forma real de GET /reviews, y no cuenta.
    let (e, v) = arnes.api(
        "POST",
        &format!("/pulls/{n}/reviews"),
        Some(json!({"event": "COMMENT", "body": "comentario de prueba"})),
    );
    assert_eq!(e, 200, "{v}");
    let (_, revs) = arnes.api("GET", &format!("/pulls/{n}/reviews"), None);
    let r0 = &revs[0];
    eprintln!(
        "  forma de una review: state={} user.type={} user.id presente={} claves={:?}",
        r0["state"],
        r0["user"]["type"],
        r0["user"]["id"].is_u64(),
        r0.as_object()
            .map(|o| o.keys().cloned().collect::<Vec<_>>())
    );
    assert_eq!(r0["state"], "COMMENTED");
    let i = gh.estado_puertas(Rol::Agente, num, &modelo);
    assert_eq!(i.resultado, Resultado::Esperando, "{}", ver(&i));

    // La plataforma bloquea el merge sin aprobacion (documental en F1-13).
    let i = gh.merge_pr(num, &sha);
    let s = i.salida(false);
    eprintln!(
        "  {}  [{}] {}",
        s.stdout.trim_end(),
        s.codigo,
        s.stderr.trim_end()
    );
    assert_eq!(
        s.stdout,
        format!("merge-pr rechazada pr={num} motivo=no-mergeable\n")
    );
    assert_eq!(s.codigo, 3);

    drop(limpieza);
    let (_, quedan) = arnes.api("GET", "/rulesets", None);
    assert!(
        !quedan.to_string().contains(&nombre),
        "el ruleset del E2E se ha borrado"
    );
}

/// (c) F6-1: el agente, como GitHub App, empuja una rama por git con su
/// token de instalacion (fuera la configuracion de git del usuario) y abre
/// el PR; la App no puede aprobar su propio PR; la persona lo aprueba y
/// `estado-puertas` con la persona cuenta esa aprobacion.
#[test]
#[ignore = "E2E: escribe en el repo de pruebas de GitHub (TC2_E2E_REPO, TC2_E2E_TOKEN, TC2_E2E_APP_ID, TC2_E2E_APP_CLAVE)"]
fn persona_aprueba_pr_del_agente() {
    let arnes = Arnes::nuevo();
    let (repo, token) = (arnes.e.repo.clone(), arnes.e.token.clone());
    let app_id = std::env::var("TC2_E2E_APP_ID").expect("define TC2_E2E_APP_ID");
    let clave = std::env::var("TC2_E2E_APP_CLAVE").expect("define TC2_E2E_APP_CLAVE");
    let yo = adaptador(&repo, &token, Personas::default())
        .identidad(Rol::Persona)
        .unwrap();

    let (token_app, autor, bot) = agente_app(&arnes);

    let limpieza = Limpieza::nueva(&arnes);
    let rama = format!("e2e/agente-{}", sufijo());
    limpieza.rama(&rama);
    let (_clon, sha) = agente_git::publicar_rama(
        Proveedor::GitHub,
        &format!("https://github.com/{repo}.git"),
        "https://github.com/",
        &token_app,
        &autor,
        ("main", &rama),
    );
    let (e, c) = arnes.api("GET", &format!("/commits/{sha}"), None);
    assert_eq!(e, 200, "{c}");
    eprintln!(
        "  commit {sha}: autor={} login={}",
        c["commit"]["author"]["name"], c["author"]["login"]
    );
    assert_eq!(c["commit"]["author"]["name"], bot.as_str());

    // El adaptador con la fabrica de produccion: App del agente y token de
    // persona (con terminal).
    let vars = |v: &str| match v {
        "TC2_APP_AGENTE_ID" => Some(app_id.clone()),
        "TC2_APP_AGENTE_CLAVE" => Some(clave.clone()),
        "TC2_TOKEN_PERSONA" => Some(token.clone()),
        _ => None,
    };
    let gh = GitHub::nuevo(
        Base::github(),
        &repo,
        Box::new(de_entorno_con(vars, true)),
        Personas::nuevas([yo.id]),
    )
    .unwrap();
    let i = gh.abrir_pr(&rama, "main", "E2E TASK-047", "PR del agente (F6-1)");
    assert_eq!(i.resultado, Resultado::Ok, "{}", ver(&i));
    ver(&i);
    let n = i.valor("pr").unwrap().to_owned();
    limpieza.pr(&n);
    let num: u64 = n.parse().unwrap();
    let (e, pr) = arnes.api("GET", &format!("/pulls/{n}"), None);
    assert_eq!(e, 200, "{pr}");
    assert_eq!(pr["user"]["login"], bot.as_str(), "el PR lo abre la App");
    assert_eq!(pr["user"]["type"], "Bot");

    // La App no puede aprobar su propio PR (no verificado en F1-6).
    // Con el `Cliente` de la biblioteca, que recibe el `Secreto` sin
    // exponerlo (MEN-5 de la ronda 1 de TASK-047).
    let cuerpo =
        json!({"event": "APPROVE", "body": "auto-aprobacion de la App (tiene que fallar)"})
            .to_string();
    let r = Cliente::nuevo(Base::github())
        .llamar(
            Metodo::Post,
            &format!("/repos/{repo}/pulls/{n}/reviews"),
            Some(&token_app),
            Some(&cuerpo),
        )
        .expect("red");
    let (e, v) = (r.estado, r.cuerpo);
    eprintln!("  auto-aprobacion de la App: {e} {v}");
    assert!(
        (400..500).contains(&e),
        "la App aprobo su propio PR: {e} {v}"
    );

    let modelo = ModeloPuertas::default();
    let i = gh.estado_puertas(Rol::Persona, num, &modelo);
    assert_eq!(i.valor("aprobaciones"), Some("0"), "{}", ver(&i));

    // La persona aprueba.
    let (e, v) = arnes.api(
        "POST",
        &format!("/pulls/{n}/reviews"),
        Some(json!({"event": "APPROVE", "body": "aprobado por la persona (E2E TASK-047)"})),
    );
    assert_eq!(e, 200, "{v}");
    let i = gh.estado_puertas(Rol::Persona, num, &modelo);
    assert_eq!(i.valor("aprobaciones"), Some("1"), "{}", ver(&i));
    ver(&i);
    // Y el agente ve lo mismo con su token de instalacion.
    let i = gh.estado_puertas(Rol::Agente, num, &modelo);
    assert_eq!(i.valor("aprobaciones"), Some("1"), "{}", ver(&i));

    drop(limpieza);
}

/// (d) F6-2 (TASK-048): lo que hace `review` con la plataforma, con la
/// fabrica de produccion y solo la App del agente: empuja la rama con el
/// entorno de `entorno-push` (sin la configuracion de git del usuario ni la
/// cabecera de F6-1), abre el PR contra `develop` con el titulo y el cuerpo
/// de la tarea (lo abre la App), repetir converge y `revision-ia` sale
/// `pendiente` (nadie lo publica con el origen dado). No escribe en la rama
/// de estado del repo de pruebas: ese paso lo cubre `tests/revision.rs`.
/// Limpia el PR y la rama.
#[test]
#[ignore = "E2E: escribe en el repo de pruebas de GitHub (TC2_E2E_REPO, TC2_E2E_TOKEN, TC2_E2E_APP_ID, TC2_E2E_APP_CLAVE)"]
fn review_abre_el_pr_del_agente_contra_develop() {
    use tc2::git::{self, Git};
    use tc2::revision::{self, Publicado};

    let arnes = Arnes::nuevo();
    let repo = arnes.e.repo.clone();
    let app_id = std::env::var("TC2_E2E_APP_ID").expect("define TC2_E2E_APP_ID");
    let clave = std::env::var("TC2_E2E_APP_CLAVE").expect("define TC2_E2E_APP_CLAVE");
    let (token_app, autor, bot) = agente_app(&arnes);

    let limpieza = Limpieza::nueva(&arnes);
    let rama = format!("e2e/review-{}", sufijo());
    limpieza.rama(&rama);
    let url = format!("https://github.com/{repo}.git");
    let (clon, sha) = agente_git::preparar_rama(
        Proveedor::GitHub,
        &url,
        "https://github.com/",
        &token_app,
        &autor,
        ("develop", &rama),
    );
    let vars = |v: &str| match v {
        "TC2_APP_AGENTE_ID" => Some(app_id.clone()),
        "TC2_APP_AGENTE_CLAVE" => Some(clave.clone()),
        _ => None,
    };
    let gh = GitHub::nuevo(
        Base::github(),
        &repo,
        Box::new(de_entorno_con(vars, false)),
        Personas::default(),
    )
    .unwrap();
    let g = Git::nuevo().con_entorno(clon.aislado.clone());
    let t = tc2::tarea::Tarea::nueva("TASK-999", "E2E de review (TASK-048)", "2026-11-19");
    let (titulo, cuerpo) = (revision::titulo_pr(&t), revision::cuerpo_pr(&t));
    let datos = (rama.as_str(), "develop", titulo.as_str(), cuerpo.as_str());

    let p = revision::publicar(&gh, &g, &clon.dir, &url, datos, &git::ESPERAS_PUSH)
        .unwrap_or_else(|i| panic!("{}", ver(&i)));
    limpieza.pr(&p.pr.to_string());
    eprintln!("  publicado: {p:?}");
    assert!(p.empujado && p.abierto, "{p:?}");
    assert_eq!(arnes.sha_de(&rama), sha, "el push no llego");
    let (e, pr) = arnes.api("GET", &format!("/pulls/{}", p.pr), None);
    assert_eq!(e, 200, "{pr}");
    assert_eq!(pr["user"]["login"], bot.as_str(), "el PR lo abre la App");
    assert_eq!(pr["user"]["type"], "Bot");
    assert_eq!(pr["base"]["ref"], "develop");
    assert_eq!(pr["title"], titulo.as_str());
    assert_eq!(pr["body"], cuerpo.as_str());

    // Repetir converge: nada que empujar y el PR ya abierto.
    let q = revision::publicar(&gh, &g, &clon.dir, &url, datos, &git::ESPERAS_PUSH)
        .unwrap_or_else(|i| panic!("{}", ver(&i)));
    assert_eq!(
        q,
        Publicado {
            pr: p.pr,
            empujado: false,
            abierto: false
        }
    );

    // `revision-ia` con un origen que nadie usa: pendiente (o sin-revisor
    // sin origen).
    assert_eq!(revision::revision_ia(&gh, p.pr, None), "sin-revisor");
    let mut ria = "";
    for _ in 0..10 {
        ria = revision::revision_ia(&gh, p.pr, Some(1));
        if ria == "pendiente" {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    eprintln!("  revision-ia={ria}");
    assert_eq!(ria, "pendiente");

    drop(clon);
    drop(limpieza);
}

/// El token de un `Secreto` para el arnes, sacado de la cabecera que da
/// `entorno_git` (el `Secreto` no lo expone fuera de la biblioteca). No se
/// imprime nunca.
fn token_del_arnes(s: &Secreto) -> String {
    use base64::Engine as _;
    let vars = tc2::plataforma::entorno_git(Proveedor::GitHub, "https://github.com/", s, None);
    let cabecera = vars
        .iter()
        .find_map(|(_, v)| {
            v.to_str()?
                .strip_prefix("Authorization: Basic ")
                .map(str::to_owned)
        })
        .expect("cabecera de entorno_git");
    let claro = base64::engine::general_purpose::STANDARD
        .decode(cabecera)
        .unwrap();
    String::from_utf8(claro)
        .unwrap()
        .split_once(':')
        .unwrap()
        .1
        .to_owned()
}

/// (e) F6-5 (TASK-051), criterio «el check refleja los hallazgos», sin el
/// modelo: en un PR temporal la App del revisor publica el `check.json` de
/// `tc2 hallazgos veredicto` (51 aceptados con un IMPORTANTE: rojo) y su
/// segundo lote con un PATCH, como el job `publicar`; con la App del agente,
/// `revision_ia` da `fallo` y `leer-revision` devuelve las 51 anotaciones
/// (el PATCH las suma a las del POST). TASK-209d: el PR va contra una base
/// temporal; la persona lo mergea a mano y `pr-mergeado` lo encuentra con
/// ese merge, y `leer-revision` del PR mergeado da el mismo `sha` y titulo.
/// Limpia el PR y las ramas. Variables de
/// (c) mas `TC2_E2E_APP_REVISOR_ID` y `TC2_E2E_APP_REVISOR_CLAVE` (ruta al
/// PEM de la App del revisor).
///
/// ```text
/// TC2_E2E_REPO=dueno/repo TC2_E2E_TOKEN=... TC2_E2E_APP_ID=... TC2_E2E_APP_CLAVE=/ruta/agente.pem TC2_E2E_APP_REVISOR_ID=... TC2_E2E_APP_REVISOR_CLAVE=/ruta/revisor.pem cargo test -p tc2 --test plataforma_e2e revision_ia_publica_el_veredicto -- --ignored --nocapture --test-threads=1
/// ```
#[test]
#[ignore = "E2E: escribe en el repo de pruebas de GitHub (TC2_E2E_REPO, TC2_E2E_TOKEN, TC2_E2E_APP_ID, TC2_E2E_APP_CLAVE, TC2_E2E_APP_REVISOR_ID, TC2_E2E_APP_REVISOR_CLAVE)"]
fn revision_ia_publica_el_veredicto_y_review_lo_lee() {
    use tc2::revision;

    let arnes = Arnes::nuevo();
    let repo = arnes.e.repo.clone();
    let var = |n: &str| std::env::var(n).unwrap_or_else(|_| panic!("define {n}"));
    let (app_id, clave) = (var("TC2_E2E_APP_ID"), var("TC2_E2E_APP_CLAVE"));
    let rev_id = var("TC2_E2E_APP_REVISOR_ID");
    let rev_clave = var("TC2_E2E_APP_REVISOR_CLAVE");
    let origen: u64 = rev_id.parse().unwrap();

    let limpieza = Limpieza::nueva(&arnes);
    let s = sufijo();
    let rama = format!("e2e/revision-ia-{s}");
    // TASK-209d: el PR va contra una base temporal sacada de `develop`, para
    // poder mergearlo al final sin dejar el commit en `develop`.
    let base_pr = format!("e2e/base-revision-ia-{s}");
    limpieza.rama(&rama);
    limpieza.rama(&base_pr);
    let (e, v) = arnes.api(
        "POST",
        "/git/refs",
        Some(json!({"ref": format!("refs/heads/{base_pr}"), "sha": arnes.sha_de("develop")})),
    );
    assert_eq!(e, 201, "{v}");
    let sha = arnes.rama_con_commit(&rama, &base_pr);
    let fichero = format!("e2e/{rama}.txt");
    let vars = |v: &str| match v {
        "TC2_APP_AGENTE_ID" => Some(app_id.clone()),
        "TC2_APP_AGENTE_CLAVE" => Some(clave.clone()),
        _ => None,
    };
    let gh = GitHub::nuevo(
        Base::github(),
        &repo,
        Box::new(de_entorno_con(vars, false)),
        Personas::default(),
    )
    .unwrap();
    let i = gh.abrir_pr(
        &rama,
        &base_pr,
        "E2E TASK-051",
        "check revision-ia con hallazgos (F6-5)",
    );
    assert_eq!(i.resultado, Resultado::Ok, "{}", ver(&i));
    let n = i.valor("pr").unwrap().to_owned();
    limpieza.pr(&n);
    let pr: u64 = n.parse().unwrap();

    // tc2 hallazgos veredicto sobre una salida de validar con 51 aceptados
    // (uno IMPORTANTE) anclados al fichero del PR: dos lotes.
    let fx = comun::Fixture::en_target("e2e-revision-ia");
    let dir = fx.raiz.clone();
    let aceptados: Vec<Value> = (0..51)
        .map(|k| {
            let severidad = if k == 0 { "IMPORTANTE" } else { "MENOR" };
            json!({
                "id": format!("H{k}"), "severidad": severidad,
                "clase": "correccion", "fichero": fichero, "linea": 1,
                "descripcion": format!("hallazgo {k} del E2E de TASK-051"),
                "evidencia": {"tipo": "borde", "entrada": "x", "esperado": "1", "obtenido": "2"}
            })
        })
        .collect();
    let validados = json!({"version": tc2::hallazgos::VERSION, "revisora": "rev:e2e", "aceptados": aceptados, "rechazados": []});
    std::fs::write(dir.join("hallazgos-0.json"), validados.to_string()).unwrap();
    let o = comun::orden_tc2()
        .args(["hallazgos", "veredicto", "--salida"])
        .arg(&dir)
        .arg("--hallazgos")
        .arg(dir.join("hallazgos-0.json"))
        .output()
        .unwrap();
    let linea = String::from_utf8_lossy(&o.stdout).into_owned();
    eprintln!("  {}", linea.trim_end());
    assert!(
        linea.contains("veredicto=rojo conclusion=failure"),
        "{linea}"
    );
    let leer = |p: &str| -> Value {
        serde_json::from_str(&std::fs::read_to_string(dir.join(p)).unwrap()).unwrap()
    };
    let (check, lote) = (leer("check.json"), leer("anotaciones-1.json"));

    // Publicar como el job `publicar`: la App del revisor, POST y PATCH.
    let revisor = CredencialesApp::desde_fichero(
        &rev_id,
        std::path::Path::new(&rev_clave),
        &Base::github(),
        &repo,
        Rol::Revisor,
    )
    .unwrap();
    let token = token_del_arnes(&revisor.obtener(Rol::Revisor).unwrap());
    let base = format!("https://api.github.com/repos/{repo}");
    let mut cuerpo = check.clone();
    cuerpo["name"] = json!("revision-ia");
    cuerpo["head_sha"] = json!(sha);
    cuerpo["status"] = json!("completed");
    cuerpo["output"]["text"] = json!("texto del E2E");
    let (e, v) = arnes
        .cliente
        .intentar_con(&token, "POST", &format!("{base}/check-runs"), Some(cuerpo))
        .expect("red");
    assert_eq!(e, 201, "{v}");
    assert_eq!(v["app"]["id"].as_u64(), Some(origen), "{v}");
    let id = v["id"].as_u64().unwrap();
    eprintln!(
        "  check-run {id} {} annotations_count={}",
        v["conclusion"], v["output"]["annotations_count"]
    );
    let mut parche = lote.clone();
    parche["output"]["text"] = json!("texto del E2E");
    let (e, v) = arnes
        .cliente
        .intentar_con(
            &token,
            "PATCH",
            &format!("{base}/check-runs/{id}"),
            Some(parche),
        )
        .expect("red");
    assert_eq!(e, 200, "{v}");
    eprintln!(
        "  tras el PATCH: annotations_count={}",
        v["output"]["annotations_count"]
    );
    assert_eq!(
        v["output"]["annotations_count"].as_u64(),
        Some(51),
        "el PATCH no suma: {v}"
    );
    assert_eq!(v["conclusion"], "failure");

    // El agente: revision-ia en fallo y leer-revision con las 51.
    let mut ria = "";
    for _ in 0..10 {
        ria = revision::revision_ia(&gh, pr, Some(origen));
        if ria == "fallo" {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    eprintln!("  revision-ia={ria}");
    assert_eq!(ria, "fallo");
    let r = gh
        .leer_revision(Rol::Agente, pr, origen)
        .unwrap_or_else(|i| panic!("{}", ver(&i)));
    eprintln!(
        "  leer-revision: {} {} aceptados={}",
        r.conclusion,
        r.titulo,
        r.aceptados.len()
    );
    assert_eq!(r.sha, sha);
    assert_eq!(r.conclusion, "failure");
    assert_eq!(
        tc2::hallazgos::Dictamen::de_titulo(&r.titulo),
        Some(tc2::hallazgos::Dictamen::Rojo)
    );
    assert!(r.resumen.contains("**Veredicto: rojo**"), "{}", r.resumen);
    let mut ids: Vec<String> = r.aceptados.iter().map(|a| a.hallazgo.id.clone()).collect();
    ids.sort();
    let mut esperados: Vec<String> = (0..51).map(|k| format!("H{k}")).collect();
    esperados.sort();
    assert_eq!(ids, esperados);
    assert!(r.aceptados.iter().all(|a| a.revisora == "rev:e2e"));

    // TASK-209d: la persona mergea el PR a mano (merge commit) y
    // `pr-mergeado` lo encuentra con ese merge (con otro, no); el check se
    // sigue leyendo del PR mergeado: el mismo `sha` y el mismo titulo.
    let (e, v) = arnes.api(
        "PUT",
        &format!("/pulls/{pr}/merge"),
        Some(json!({"merge_method": "merge", "sha": sha})),
    );
    assert_eq!(e, 200, "{v}");
    let merge = v["sha"].as_str().unwrap().to_owned();
    eprintln!("  merge a mano: {merge}");
    let mut hallado = None;
    for _ in 0..10 {
        match gh.pr_mergeado(Rol::Agente, &rama, &base_pr, &merge) {
            Ok(n) => {
                hallado = Some(n);
                break;
            }
            Err(i) => eprintln!("  {}", ver(&i)),
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    assert_eq!(hallado, Some(pr));
    let i = gh
        .pr_mergeado(Rol::Agente, &rama, &base_pr, &"0".repeat(40))
        .unwrap_err();
    assert_eq!(ver(&i), "pr-mergeado rechazada motivo=sin-pr-mergeado");
    let tras = gh
        .leer_revision(Rol::Agente, pr, origen)
        .unwrap_or_else(|i| panic!("{}", ver(&i)));
    assert_eq!(
        (tras.sha.as_str(), tras.titulo.as_str()),
        (sha.as_str(), r.titulo.as_str())
    );

    drop(limpieza);
}

/// (f) TASK-066d (F9-4): tres clones con la App lanzan `tc2 new` a la vez
/// contra la rama de estado real: tres IDs distintos publicados y la carrera
/// observada en el hook. Despues la persona del token se identifica por el
/// camino de `tc2 identidad` y `tc2 start` del agente le asigna la tarea:
/// `asignado_a` con el id y login de `GET /user`, fila `start` del agente y
/// el commit de estado del bot de la App. Al arrancar borra la rama de
/// estado y asegura `personas.yml`; la deja escrita al terminar.
#[test]
#[ignore = "E2E: escribe en el repo de pruebas de GitHub (TC2_E2E_REPO, TC2_E2E_TOKEN, TC2_E2E_APP_ID, TC2_E2E_APP_CLAVE)"]
fn equipo_real_contra_github() {
    let arnes = Arnes::nuevo();
    let (token_app, autor, bot) = agente_app(&arnes);
    let (id, login) = arnes.persona();
    arnes.borrar_rama(tc2::estado::RAMA);
    arnes.asegurar_personas((id, &login));
    let url = format!("https://github.com/{}.git", arnes.e.repo);
    let equipo = agente_git::equipo::EquipoReal::nuevo(
        Proveedor::GitHub,
        (&url, "https://github.com/"),
        &token_app,
        &autor,
        &sufijo(),
    );
    let persona = Secreto::nuevo(arnes.e.token.clone());
    let punta = agente_git::equipo::recorrido(&equipo, persona, (id, &login));
    let (e, c) = arnes.api("GET", &format!("/commits/{punta}"), None);
    assert_eq!(e, 200, "{c}");
    assert_eq!(c["commit"]["author"]["name"], bot.as_str(), "{c}");
}

/// Un lote real en el repo de pruebas (TASK-196b; lo reutiliza TASK-091b):
/// el clon del agente (su App, sin terminal ni `TC2_TOKEN_PERSONA`), su
/// entorno y la limpieza de los PR y ramas que abra, aunque falle a medias.
/// Las altas quedan en la rama de estado.
struct LoteReal<'a> {
    arnes: &'a Arnes,
    origen: u64,
    marca: String,
    nombre: String,
    lote: String,
    // Se suelta antes que la limpieza (orden de declaracion).
    clon: agente_git::Clon,
    entorno: Vec<(std::ffi::OsString, std::ffi::OsString)>,
    limpieza: Limpieza<'a>,
}

/// El contenido que deja el agente en cada fase de una tarea: la ruta y el
/// texto del fichero.
type Contenido<'f> = &'f dyn Fn(&str, &str) -> (String, String);

impl<'a> LoteReal<'a> {
    /// Clon de `develop` con la identidad de la persona guardada y el
    /// entorno del agente; el lote se llama `e2e-<marca>`.
    fn nuevo(arnes: &'a Arnes) -> Self {
        let var = |n: &str| std::env::var(n).unwrap_or_else(|_| panic!("define {n}"));
        let (app_id, clave) = (var("TC2_E2E_APP_ID"), var("TC2_E2E_APP_CLAVE"));
        let origen: u64 = var("TC2_E2E_APP_REVISOR_ID").parse().unwrap();
        let (token_app, autor, _) = agente_app(arnes);
        let (id, login) = arnes.persona();
        arnes.asegurar_personas((id, &login));
        let segundos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let marca = format!("{segundos}-{}", std::process::id());
        let nombre = format!("e2e-{marca}");
        let lote = format!("lote/{nombre}");
        let limpieza = Limpieza::nueva(arnes);
        limpieza.rama(&lote);
        let url = format!("https://github.com/{}.git", arnes.e.repo);
        let clon = agente_git::clonar(
            Proveedor::GitHub,
            (&url, "https://github.com/"),
            &token_app,
            &autor,
            "develop",
            &format!("e2e-lote-{marca}"),
        );
        let linea = agente_git::identificar(&clon, Secreto::nuevo(arnes.e.token.clone()));
        assert!(linea.starts_with("identidad ok "), "identidad: {linea}");
        let mut entorno = clon.entorno();
        entorno.push(("TC2_APP_AGENTE_ID".into(), app_id.into()));
        entorno.push(("TC2_APP_AGENTE_CLAVE".into(), clave.into()));
        Self {
            arnes,
            origen,
            marca,
            nombre,
            lote,
            clon,
            entorno,
            limpieza,
        }
    }

    /// `tc2 <args>` en `dir` con el entorno del agente.
    fn tc2(&self, dir: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
        let d = comun::correr(dir, self.entorno.clone(), args);
        eprintln!("  tc2 {}: {}", args[0], d.1.lines().next().unwrap_or(""));
        d
    }

    /// Alta de una tarea fix `titulo` (con `extra` detras): su id.
    fn alta(&self, titulo: &str, extra: &[&str]) -> String {
        let mut args = vec![
            "new",
            titulo,
            "--tipo",
            "fix",
            "--objetivo",
            "Dejar una nota del lote E2E",
            "--criterio",
            "existe la nota e2e/lote/<id>.md",
        ];
        args.extend_from_slice(extra);
        let dir = &self.clon.dir;
        let d = comun::hasta_no_agotada(self.tc2(dir, &args), |d| d.0, || self.tc2(dir, &args));
        assert_eq!(d.0, Some(0), "new: {} {}", d.1, d.2);
        comun::valor(&d.1, "id").unwrap().to_owned()
    }

    /// Repite `tc2 lote <ids> --nombre <n>` haciendo solo lo que dice su
    /// linea, como la skill `auto`: `delegar=diseno` guarda un plan,
    /// `delegar=implementacion|correccion` guarda lo que da `contenido` y
    /// `revision-ia-pendiente` espera a la CI. Registra cada PR en la
    /// limpieza. Da el PR final (`etapa=final motivo=merge-pr`).
    fn conducir(&self, ids: &[String], contenido: Contenido<'_>) -> String {
        use comun::valor;
        let mut orden = vec!["lote"];
        orden.extend(ids.iter().map(String::as_str));
        orden.extend(["--nombre", &self.nombre]);
        let mut vistos = std::collections::BTreeSet::new();
        let (mut anterior, mut repetidas) = (String::new(), 0);
        for _ in 0..240 {
            let (_, l, err) = self.tc2(&self.clon.dir, &orden);
            if let Some(pr) = valor(&l, "pr")
                && vistos.insert(pr.to_owned())
            {
                self.limpieza.pr(pr);
                let (e, v) = self.arnes.api("GET", &format!("/pulls/{pr}"), None);
                assert_eq!(e, 200, "{v}");
                let rama = v["head"]["ref"].as_str().unwrap();
                if rama != self.lote {
                    self.limpieza.rama(rama);
                }
            }
            let (etapa, motivo) = (valor(&l, "etapa"), valor(&l, "motivo"));
            if valor(&l, "accion") != Some("continuar") {
                assert!(
                    matches!(etapa, Some("final" | "fin")) && motivo == Some("merge-pr"),
                    "el lote paro: {l} {err}"
                );
                return valor(&l, "pr").expect("PR final sin pr=").to_owned();
            }
            let tarea = valor(&l, "tarea").unwrap_or_default().to_owned();
            match (valor(&l, "delegar"), motivo) {
                (Some("diseno"), _) => {
                    let plan = self.clon.raiz().join(format!("plan-{tarea}.md"));
                    std::fs::write(&plan, "# Plan\n\nUna nota en `e2e/lote/`.\n").unwrap();
                    let p = plan.to_str().unwrap();
                    let d = self.tc2(
                        &self.clon.dir,
                        &["plan", "guardar", &tarea, "plan-final.md", p],
                    );
                    assert_eq!(d.0, Some(0), "plan guardar: {} {}", d.1, d.2);
                }
                (Some(fase @ ("implementacion" | "correccion")), _) => {
                    // `worktree=` es relativa al clon: nunca se escribe fuera.
                    let wt = self
                        .clon
                        .dir
                        .join(valor(&l, "worktree").expect("sin worktree="));
                    assert!(wt.is_dir(), "{} no existe: {l}", wt.display());
                    let (fichero, texto) = contenido(&tarea, fase);
                    let ruta = wt.join(&fichero);
                    std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
                    std::fs::write(&ruta, texto).unwrap();
                    let mensaje = format!("fix({tarea}): {fase} del lote E2E");
                    let d = self.tc2(&wt, &["guardar", &mensaje, &fichero]);
                    assert_eq!(d.0, Some(0), "guardar: {} {}", d.1, d.2);
                    // Un agente que no deja commit haria repetir la fase sin
                    // fin (TASK-091b, primera ejecucion): que falle aqui.
                    assert!(
                        valor(&d.1, "commit").is_some(),
                        "guardar sin commit: {}",
                        d.1
                    );
                }
                (None, Some("revision-ia-pendiente" | "verificacion-pendiente")) => {
                    std::thread::sleep(std::time::Duration::from_secs(30));
                }
                (None, _) => {
                    // MEN-1 de TASK-196b: sin delegar, repite con una pausa;
                    // la misma linea muchas veces seguidas es un bucle.
                    repetidas = if anterior == l { repetidas + 1 } else { 0 };
                    assert!(repetidas < 10, "el lote no avanza: {l} {err}");
                    anterior.clone_from(&l);
                    std::thread::sleep(std::time::Duration::from_secs(5));
                }
                (Some(otro), _) => panic!("delegar desconocido: {otro}: {l}"),
            }
        }
        panic!("el lote no llego al PR final");
    }

    /// El PR final `pr` va de `lote/<n>` a `develop`: su JSON.
    fn pr_final(&self, pr: &str) -> Value {
        let (e, v) = self.arnes.api("GET", &format!("/pulls/{pr}"), None);
        assert_eq!(e, 200, "{v}");
        assert_eq!(v["base"]["ref"], "develop", "{v}");
        assert_eq!(v["head"]["ref"], self.lote.as_str(), "{v}");
        v
    }

    /// Los merges del primer padre de `lote/<n>` desde la base:
    /// `(merge, segundo padre, mensaje)`.
    fn merges(&self) -> Vec<(String, String, String)> {
        let lote = &self.lote;
        let (e, cmp) = self
            .arnes
            .api("GET", &format!("/compare/develop...{lote}"), None);
        assert_eq!(e, 200, "{cmp}");
        let base = cmp["merge_base_commit"]["sha"].as_str().unwrap().to_owned();
        let mut sha = self.arnes.sha_de(lote);
        let mut merges = Vec::new();
        for _ in 0..30 {
            if sha == base {
                break;
            }
            let (e, c) = self.arnes.api("GET", &format!("/commits/{sha}"), None);
            assert_eq!(e, 200, "{c}");
            let padres: Vec<String> = c["parents"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p["sha"].as_str().unwrap().to_owned())
                .collect();
            if let [_, segundo] = padres.as_slice() {
                let mensaje = c["commit"]["message"].as_str().unwrap().to_owned();
                merges.push((sha.clone(), segundo.clone(), mensaje));
            }
            sha = padres[0].clone();
        }
        assert_eq!(sha, base, "{lote} no llega a la base por el primer padre");
        eprintln!("  merges en el primer padre de {lote}: {}", merges.len());
        merges
    }

    /// El merge de `tarea` (trailer `Tarea:`) tiene en su segundo padre un
    /// check `revision-ia` en verde de la App del revisor.
    fn revision_verde(&self, merges: &[(String, String, String)], tarea: &str) {
        let trailer = format!("Tarea: {tarea}");
        let (merge, revisado, _) = merges
            .iter()
            .find(|(_, _, m)| m.lines().any(|x| x.trim() == trailer))
            .unwrap_or_else(|| panic!("sin merge con «{trailer}»: {merges:?}"));
        let ruta = format!("/commits/{revisado}/check-runs?check_name=revision-ia");
        let (e, v) = self.arnes.api("GET", &ruta, None);
        assert_eq!(e, 200, "{v}");
        let origen = self.origen;
        let check = v["check_runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["app"]["id"].as_u64() == Some(origen))
            .unwrap_or_else(|| panic!("{tarea}: sin check revision-ia de la App {origen}: {v}"));
        eprintln!(
            "  {tarea}: merge {merge} segundo padre {revisado} check-run {} {} «{}» {}",
            check["id"], check["conclusion"], check["output"]["title"], check["details_url"]
        );
        assert_eq!(check["head_sha"], revisado.as_str(), "{check}");
        assert_eq!(check["conclusion"], "success", "{tarea}: {check}");
        // MEN-2 de TASK-196b: una revision hecha y en verde.
        let titulo = check["output"]["title"].as_str().unwrap_or_default();
        assert!(
            titulo.starts_with("revision-ia: verde (ronda="),
            "{tarea}: {titulo}"
        );
    }

    /// El diario del lote en la rama de estado del remoto.
    fn diario(&self) -> String {
        let c = &self.clon;
        c.git(&c.dir, &["fetch", "-q", "origin", tc2::estado::RAMA]);
        c.git(
            &c.dir,
            &["show", &format!("FETCH_HEAD:lotes/{}.yml", self.nombre)],
        )
    }
}

/// La nota de una tarea verde del lote: un fichero propio en `e2e/lote/`.
fn nota(marca: &str) -> impl Fn(&str, &str) -> (String, String) + '_ {
    move |tarea, fase| {
        (
            format!("e2e/lote/{tarea}.md"),
            format!("# {tarea}\n\nNota del lote E2E ({fase}, {marca}).\n"),
        )
    }
}

/// (g) TASK-196b, parte d (D1; la reutiliza TASK-091b): un lote real de dos
/// tareas fix en el repo de pruebas, con el binario `tc2` del agente y la
/// revision IA real de la CI del repo (`verificacion` en `lote/**` y
/// `revision-ia` con la cuota de la suscripcion, sin API de pago). Al llegar
/// al PR final: `lote/<n>` tiene dos merges con trailer `Tarea:` en su
/// primer padre y el segundo padre de cada uno lleva un check `revision-ia`
/// en verde de la App del revisor (`TC2_E2E_APP_REVISOR_ID`). El PR final no
/// se mergea (es de la persona). Un fallo de la revision real se documenta;
/// no se relanza hasta verde.
///
/// ```text
/// TC2_E2E_REPO=dueno/repo TC2_E2E_TOKEN=... TC2_E2E_APP_ID=... TC2_E2E_APP_CLAVE=/ruta/agente.pem TC2_E2E_APP_REVISOR_ID=... cargo test -p tc2 --test plataforma_e2e lote_real_contra_github -- --ignored --nocapture --test-threads=1
/// ```
#[test]
#[ignore = "E2E: escribe en el repo de pruebas de GitHub y gasta cuota de la revision IA (TC2_E2E_REPO, TC2_E2E_TOKEN, TC2_E2E_APP_ID, TC2_E2E_APP_CLAVE, TC2_E2E_APP_REVISOR_ID)"]
fn lote_real_contra_github() {
    let arnes = Arnes::nuevo();
    let l = LoteReal::nuevo(&arnes);
    let ids: Vec<String> = ["a", "b"]
        .iter()
        .map(|n| l.alta(&format!("Lote E2E {n} {}", l.marca), &[]))
        .collect();
    let pr = l.conducir(&ids, &nota(&l.marca));
    l.pr_final(&pr);
    let merges = l.merges();
    assert_eq!(merges.len(), 2, "{merges:?}");
    for tarea in &ids {
        l.revision_verde(&merges, tarea);
    }
}

/// Lo que deja la tarea roja del lote: un `scripts/verificar.sh` que escribe
/// el informe F5-4 en rojo con un paso en rojo y sale con error, en todas sus
/// rondas (la correccion no lo arregla).
const VERIFICAR_ROJO: &str = r#"#!/usr/bin/env bash
# TASK-091b: verificacion rota a proposito (tarea roja del lote E2E).
set -uo pipefail
perfil="${2:-completa}"
ini=$(date -u +%Y-%m-%dT%H:%M:%SZ)
echo "verificacion de prueba ($perfil): el test e2e_lote_rojo falla"
fin=$(date -u +%Y-%m-%dT%H:%M:%SZ)
if [ -n "${TC2_INFORME:-}" ]; then
  printf '{"version":1,"perfil":"%s","resultado":"rojo","commit":"%s","inicio":"%s","fin":"%s","pasos":[{"nombre":"tests","resultado":"rojo","segundos":0}],"tests":{"total":3,"fallidos":1}}\n' \
    "$perfil" "$(git rev-parse HEAD)" "$ini" "$fin" > "$TC2_INFORME"
fi
exit 1
"#;

/// (h) C1 de TASK-091b: un lote real de cuatro tareas: A y B verdes, R con
/// la verificacion rota en todas sus rondas y D que depende de R. Al llegar
/// al PR final: solo A y B estan en el primer padre de `lote/<n>`, cada una
/// con su `revision-ia` en verde de la App del revisor; en el diario R esta
/// apartada (`tope-con-bloqueantes`, o `verificacion-en-rojo` si la IA le da verde: TASK-207) y D con `depende-de-apartada`, sin
/// `integrada`; y el cuerpo del PR final lleva el informe del lote.
///
/// ```text
/// (mismas variables que lote_real_contra_github) cargo test -p tc2 --test plataforma_e2e lote_real_aparta_roja_y_dependiente -- --ignored --nocapture --test-threads=1
/// ```
#[test]
#[ignore = "E2E: escribe en el repo de pruebas de GitHub y gasta cuota de la revision IA (TC2_E2E_REPO, TC2_E2E_TOKEN, TC2_E2E_APP_ID, TC2_E2E_APP_CLAVE, TC2_E2E_APP_REVISOR_ID)"]
fn lote_real_aparta_roja_y_dependiente() {
    let arnes = Arnes::nuevo();
    let l = LoteReal::nuevo(&arnes);
    let m = &l.marca;
    let a = l.alta(&format!("Lote E2E A {m}"), &[]);
    let b = l.alta(&format!("Lote E2E B {m}"), &[]);
    let r = l.alta(&format!("Lote E2E R roja {m}"), &[]);
    let d = l.alta(
        &format!("Lote E2E D depende de R {m}"),
        &["--dependencia", &r],
    );
    let verde = nota(m);
    let vez = Cell::new(0u32);
    let contenido = |tarea: &str, fase: &str| {
        if tarea == r {
            // Cada correccion deja un commit nuevo y sigue en rojo.
            vez.set(vez.get() + 1);
            let texto = format!("{VERIFICAR_ROJO}# {fase} {}\n", vez.get());
            ("scripts/verificar.sh".to_owned(), texto)
        } else {
            verde(tarea, fase)
        }
    };
    let ids = [a.clone(), b.clone(), r.clone(), d.clone()];
    let pr = l.conducir(&ids, &contenido);
    let v = l.pr_final(&pr);

    let merges = l.merges();
    assert_eq!(merges.len(), 2, "{merges:?}");
    for tarea in [&a, &b] {
        l.revision_verde(&merges, tarea);
    }
    for tarea in [&r, &d] {
        let trailer = format!("Tarea: {tarea}");
        assert!(
            merges
                .iter()
                .all(|(_, _, m)| m.lines().all(|x| x.trim() != trailer)),
            "{tarea} integrada: {merges:?}"
        );
    }

    let diario = l.diario();
    eprintln!("  diario de {}:\n{diario}", l.lote);
    // R se aparta por la revision (rojo hasta el tope) o, si la IA le da
    // verde, por la puerta de `verificacion` del lote (TASK-207).
    let de_r: &[&str] = &["tope-con-bloqueantes", "verificacion-en-rojo"];
    for (id, motivos) in [(&r, de_r), (&d, &["depende-de-apartada"][..])] {
        let de = |x: &&str| x.contains(&format!("\"id\":\"{id}\""));
        let apartada = diario
            .lines()
            .filter(de)
            .find(|x| x.contains("\"evento\":\"apartada\""))
            .unwrap_or_else(|| panic!("sin apartada de {id}: {diario}"));
        assert!(
            motivos
                .iter()
                .any(|m| apartada.contains(&format!("\"motivo\":\"{m}\""))),
            "{apartada}"
        );
        assert!(
            !diario
                .lines()
                .filter(de)
                .any(|x| x.contains("\"evento\":\"integrada\"")),
            "{id} integrada: {diario}"
        );
    }

    let cuerpo = v["body"].as_str().unwrap_or_default();
    eprintln!("  cuerpo del PR final #{pr}:\n{cuerpo}");
    assert!(
        cuerpo.contains("integradas: 2; apartadas: 2 (1 en cascada)"),
        "{cuerpo}"
    );
}
