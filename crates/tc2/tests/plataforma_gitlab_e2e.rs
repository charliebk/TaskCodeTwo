//! F2-9, criterio 1: E2E del adaptador GitLab contra un proyecto de pruebas
//! real en gitlab.com.
//!
//! Ignorados por defecto (escriben en GitLab y necesitan red). Se lanzan a
//! mano con:
//!
//! ```text
//! TC2_E2E_GITLAB_PROYECTO=grupo/proyecto TC2_E2E_GITLAB_TOKEN=... cargo test -p tc2 --test plataforma_gitlab_e2e -- --ignored --nocapture --test-threads=1
//! ```
//!
//! El proyecto tiene `main` y `develop`. Una sola cuenta hace de agente y de
//! persona (decision 2 del plan). El arnes crea ramas, commits, estados de
//! commit y la proteccion de `develop` con su propio cliente (no es parte
//! del puerto: `aplicar-puertas` es de F3-1) y deja el proyecto como estaba:
//! cierra los MR que no se mergean, borra las ramas y quita la proteccion.
//! Los commits que llegan a `develop` se quedan (como en el E2E de F2-6).
//!
//! F6-1 (TASK-047), `persona_aprueba_mr_del_agente`: el agente es una cuenta
//! de servicio (o un token de proyecto) con rol Developer y la persona, la
//! cuenta de `TC2_E2E_GITLAB_TOKEN`. Variables:
//!
//! - `TC2_E2E_GITLAB_PROYECTO`: `grupo/proyecto` (puede cambiar; no se fija
//!   en el codigo).
//! - `TC2_E2E_GITLAB_TOKEN`: token de la persona (aprueba, cierra y limpia).
//! - `TC2_E2E_GITLAB_TOKEN_AGENTE`: token de la cuenta de servicio del
//!   agente.
//!
//! ```text
//! TC2_E2E_GITLAB_PROYECTO=grupo/proyecto TC2_E2E_GITLAB_TOKEN=... TC2_E2E_GITLAB_TOKEN_AGENTE=... cargo test -p tc2 --test plataforma_gitlab_e2e persona_aprueba_mr_del_agente -- --ignored --nocapture --test-threads=1
//! ```
//!
//! F6-2 (TASK-048), `review_abre_el_mr_del_agente_contra_develop`: las
//! mismas variables (la persona solo prepara y limpia; el push y el MR los
//! hace el agente con `tc2::revision::publicar`). Cierra el MR, borra la
//! rama y quita la proteccion de `develop` aunque falle a medias.
//!
//! ```text
//! TC2_E2E_GITLAB_PROYECTO=grupo/proyecto TC2_E2E_GITLAB_TOKEN=... TC2_E2E_GITLAB_TOKEN_AGENTE=... cargo test -p tc2 --test plataforma_gitlab_e2e review_abre_el_mr_del_agente_contra_develop -- --ignored --nocapture --test-threads=1
//! ```
//!
//! TASK-188 (F9-4, parte b de TASK-066d), `equipo_real_contra_gitlab`: las
//! mismas variables. Tres clones con la cuenta de servicio lanzan `tc2 new`
//! a la vez contra la rama de estado del proyecto de pruebas (al arrancar
//! se borra `taskcodetwo/tareas` y se asegura `.taskcode/personas.yml` en
//! `develop` con la persona del token, solo si falta); despues `tc2
//! identidad` con la persona y `tc2 start` del agente. Deja la rama de estado
//! para poder mirarla. Una sola persona real: F2-13 con tres usuarios de
//! plataforma queda fuera (limite aceptado).
//!
//! ```text
//! TC2_E2E_GITLAB_PROYECTO=grupo/proyecto TC2_E2E_GITLAB_TOKEN=... TC2_E2E_GITLAB_TOKEN_AGENTE=... cargo test -p tc2 --test plataforma_gitlab_e2e equipo_real_contra_gitlab -- --ignored --nocapture --test-threads=1
//! ```

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod agente_git;
mod arnes_e2e;
mod comun;

use std::cell::{Cell, RefCell};
use std::time::Duration;

use arnes_e2e::{Cliente, sufijo, ver};
use serde_json::{Value, json};
use tc2::contrato::{Informe, Resultado};
use tc2::plataforma::credenciales::de_entorno_con;
use tc2::plataforma::http::Base;
use tc2::plataforma::{
    AutorGit, CredencialesFijas, GitLab, ModeloPuertas, Personas, Plataforma, Proveedor, Rol,
    Secreto,
};

const API: &str = "https://gitlab.com/api/v4";

struct Entorno {
    proyecto: String,
    token: String,
}

fn entorno() -> Entorno {
    let proyecto = std::env::var("TC2_E2E_GITLAB_PROYECTO")
        .expect("define TC2_E2E_GITLAB_PROYECTO=grupo/proyecto");
    let token = std::env::var("TC2_E2E_GITLAB_TOKEN").expect("define TC2_E2E_GITLAB_TOKEN");
    Entorno { proyecto, token }
}

fn cod(s: &str) -> String {
    s.replace('/', "%2F")
}

/// Cliente del arnes: llamadas que el puerto no tiene (ramas, commits,
/// estados, proteccion, aprobar, cerrar), solo para preparar y limpiar.
struct Arnes {
    cliente: Cliente,
    e: Entorno,
}

impl Arnes {
    fn nuevo() -> Self {
        Self {
            cliente: Cliente::nuevo("application/json"),
            e: entorno(),
        }
    }

    fn api(&self, metodo: &str, ruta: &str, cuerpo: Option<Value>) -> (u16, Value) {
        self.intentar(metodo, ruta, cuerpo).expect("red")
    }

    /// Como `api`, sin entrar en panico: para limpiar desde `Drop`.
    fn intentar(&self, metodo: &str, ruta: &str, cuerpo: Option<Value>) -> Option<(u16, Value)> {
        let url = format!("{API}/projects/{}{ruta}", cod(&self.e.proyecto));
        self.cliente
            .intentar_con(&self.e.token, metodo, &url, cuerpo)
    }

    /// Commit en `rama` (creandola desde `desde` si se da) que escribe
    /// `fichero` con `mensaje`; devuelve su sha.
    fn commit(
        &self,
        rama: &str,
        desde: Option<&str>,
        fichero: &str,
        contenido: &str,
        mensaje: &str,
    ) -> String {
        let existe =
            self.api(
                "GET",
                &format!(
                    "/repository/files/{}?ref={}",
                    cod(fichero),
                    cod(desde.unwrap_or(rama))
                ),
                None,
            )
            .0 == 200;
        let mut c = json!({
            "branch": rama,
            "commit_message": mensaje,
            "actions": [{
                "action": if existe { "update" } else { "create" },
                "file_path": fichero,
                "content": contenido,
            }],
        });
        if let Some(d) = desde {
            c["start_branch"] = d.into();
        }
        let (e, v) = self.api("POST", "/repository/commits", Some(c));
        assert_eq!(e, 201, "{v}");
        v["id"].as_str().unwrap().to_owned()
    }

    fn rama_sin_commits(&self, rama: &str, desde: &str) {
        let (e, v) = self.api(
            "POST",
            &format!(
                "/repository/branches?branch={}&ref={}",
                cod(rama),
                cod(desde)
            ),
            Some(json!({})),
        );
        assert_eq!(e, 201, "{v}");
    }

    fn estado(&self, sha: &str, nombre: &str, estado: &str) {
        self.estado_con(sha, nombre, estado, None);
    }

    /// Como `estado`, con `descripcion` en la `description` del status (el
    /// titulo de `tc2 hallazgos veredicto` en `revision-ia`, TASK-214).
    fn estado_con(&self, sha: &str, nombre: &str, estado: &str, descripcion: Option<&str>) {
        let mut c = json!({"state": estado, "name": nombre});
        if let Some(d) = descripcion {
            c["description"] = d.into();
        }
        let (e, v) = self.api("POST", &format!("/statuses/{sha}"), Some(c));
        assert_eq!(e, 201, "{v}");
    }

    fn proteger_develop(&self) {
        let _ = self.intentar("DELETE", "/protected_branches/develop", None);
        let (e, v) = self.api(
            "POST",
            "/protected_branches",
            Some(json!({"name": "develop", "push_access_level": 40, "merge_access_level": 40})),
        );
        assert_eq!(e, 201, "{v}");
    }

    fn desproteger_develop(&self) {
        let _ = self.intentar("DELETE", "/protected_branches/develop", None);
    }

    fn borrar_rama(&self, rama: &str) {
        let _ = self.intentar(
            "DELETE",
            &format!("/repository/branches/{}", cod(rama)),
            None,
        );
    }

    fn cerrar_mr(&self, n: &str) {
        let _ = self.intentar(
            "PUT",
            &format!("/merge_requests/{n}"),
            Some(json!({"state_event": "close"})),
        );
    }

    /// Llamada con otro token (el del agente en F6-1) a una ruta de la API;
    /// un `POST` sin cuerpo manda `{}`.
    fn intentar_con(
        &self,
        token: &str,
        metodo: &str,
        ruta: &str,
        cuerpo: Option<Value>,
    ) -> Option<(u16, Value)> {
        let cuerpo = cuerpo.or_else(|| (metodo == "POST").then(|| json!({})));
        self.cliente
            .intentar_con(token, metodo, &format!("{API}{ruta}"), cuerpo)
    }

    /// La persona del token: `(id, login)` de `GET /user`.
    fn persona(&self) -> (u64, String) {
        let (e, v) = self
            .intentar_con(&self.e.token, "GET", "/user", None)
            .expect("red");
        assert_eq!(e, 200, "{v}");
        (
            v["id"].as_u64().unwrap(),
            v["username"].as_str().unwrap().to_owned(),
        )
    }

    /// `.taskcode/personas.yml` en `develop` con la persona `(id, login)`;
    /// solo se escribe si falta (commit irreversible en `develop`).
    fn asegurar_personas(&self, (id, login): (u64, &str)) {
        let ruta = format!(
            "/repository/files/{}?ref=develop",
            cod(".taskcode/personas.yml")
        );
        let (e, v) = self.api("GET", &ruta, None);
        if e == 200 {
            return;
        }
        assert_eq!(e, 404, "{v}");
        let texto = format!("---\npersonas:\n  - {{id: {id}, login: \"{login}\"}}\n");
        let mensaje = "e2e: personas de TASK-188";
        self.commit("develop", None, ".taskcode/personas.yml", &texto, mensaje);
    }
}

/// El agente, cuenta de servicio (`TC2_E2E_GITLAB_TOKEN_AGENTE`): su token y
/// su autor de git (login de `GET /user` y su correo de commits, o el
/// noreply si la API no lo da).
fn agente_servicio(arnes: &Arnes) -> (String, AutorGit) {
    let token =
        std::env::var("TC2_E2E_GITLAB_TOKEN_AGENTE").expect("define TC2_E2E_GITLAB_TOKEN_AGENTE");
    let (e, u) = arnes
        .intentar_con(&token, "GET", "/user", None)
        .expect("red");
    assert_eq!(e, 200, "{u}");
    let login = u["username"].as_str().unwrap().to_owned();
    let correo = ["commit_email", "email"]
        .iter()
        .find_map(|k| u[*k].as_str().filter(|c| !c.is_empty()))
        .map_or_else(|| format!("{login}@noreply.gitlab.com"), str::to_owned);
    let autor = AutorGit {
        nombre: login,
        correo,
    };
    (token, autor)
}

/// Deja el proyecto de pruebas como estaba aunque una asercion falle a
/// medias.
struct Limpieza<'a> {
    arnes: &'a Arnes,
    mrs: RefCell<Vec<String>>,
    ramas: RefCell<Vec<String>>,
    protegida: Cell<bool>,
}

impl<'a> Limpieza<'a> {
    fn nueva(arnes: &'a Arnes) -> Self {
        Self {
            arnes,
            mrs: RefCell::default(),
            ramas: RefCell::default(),
            protegida: Cell::new(false),
        }
    }

    fn rama(&self, r: &str) {
        self.ramas.borrow_mut().push(r.to_owned());
    }

    fn mr(&self, n: &str) {
        self.mrs.borrow_mut().push(n.to_owned());
    }

    fn proteger(&self) {
        self.arnes.proteger_develop();
        self.protegida.set(true);
    }
}

impl Drop for Limpieza<'_> {
    fn drop(&mut self) {
        for n in self.mrs.borrow().iter() {
            self.arnes.cerrar_mr(n);
        }
        for r in self.ramas.borrow().iter() {
            self.arnes.borrar_rama(r);
        }
        if self.protegida.get() {
            self.arnes.desproteger_develop();
        }
    }
}

fn adaptador(proyecto: &str, token: &str, personas: Personas) -> GitLab {
    let s = Secreto::nuevo(token);
    let c = CredencialesFijas::nuevas()
        .con(Rol::Agente, s.clone())
        .con(Rol::Persona, s);
    GitLab::nuevo(Base::nueva(API).unwrap(), proyecto, Box::new(c), personas).unwrap()
}

fn modelo(checks: &[(&str, u64)]) -> ModeloPuertas {
    ModeloPuertas {
        checks: checks.iter().map(|(n, o)| ((*n).to_owned(), *o)).collect(),
        exigir_impuestas: Vec::new(),
    }
}

/// GitLab calcula la mezclabilidad en segundo plano: se repite la lectura
/// hasta que la linea cumple `listo` (o se agota la espera).
fn esperar(mut leer: impl FnMut() -> Informe, listo: impl Fn(&str) -> bool) -> String {
    let mut l = String::new();
    for _ in 0..15 {
        l = leer().linea();
        if listo(&l) {
            break;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    eprintln!("  {l}");
    l
}

/// (a) Recorrido: abrir-pr idempotente, estado-puertas (G01, checks por
/// autor, aprobacion), merge-pr idempotente, firma del merge, identidad,
/// permisos de la CI, lectura de reglas, y errores 401, 404 y sin commits.
#[test]
#[ignore = "E2E: escribe en el proyecto de pruebas de GitLab (TC2_E2E_GITLAB_PROYECTO, TC2_E2E_GITLAB_TOKEN)"]
fn recorrido_contra_gitlab() {
    let arnes = Arnes::nuevo();
    let (proyecto, token) = (arnes.e.proyecto.clone(), arnes.e.token.clone());
    let yo = arnes.persona().0;
    let gl = adaptador(&proyecto, &token, Personas::nuevas([yo]));
    let limpieza = Limpieza::nueva(&arnes);
    let s = sufijo();
    let rama = format!("e2e/a-{s}");
    limpieza.rama(&rama);
    let sha = arnes.commit(
        &rama,
        Some("develop"),
        &format!("e2e/a-{s}.txt"),
        "prueba E2E de TASK-022\n",
        "e2e: commit de prueba de TASK-022",
    );

    eprintln!("abrir-pr:");
    let l = ver(&gl.abrir_pr(&rama, "develop", "E2E TASK-022", "MR de prueba"));
    assert!(l.starts_with("abrir-pr ok pr="), "{l}");
    let iid = l.trim_start_matches("abrir-pr ok pr=").to_owned();
    limpieza.mr(&iid);
    let n: u64 = iid.parse().unwrap();
    assert_eq!(
        ver(&gl.abrir_pr(&rama, "develop", "E2E TASK-022", "")),
        format!("abrir-pr sin-cambios pr={iid}")
    );

    eprintln!("estado-puertas:");
    let m = modelo(&[("verificacion", yo)]);
    arnes.desproteger_develop();
    assert_eq!(
        ver(&gl.estado_puertas(Rol::Agente, n, &m)),
        format!("estado-puertas rechazada pr={n} motivo=config garantia=G01")
    );
    limpieza.proteger();
    let l = esperar(
        || gl.estado_puertas(Rol::Agente, n, &m),
        |l| l.contains("falta=verificacion,aprobacion"),
    );
    assert_eq!(
        l,
        format!(
            "estado-puertas esperando pr={n} aprobaciones=0 ignoradas=0 falta=verificacion,aprobacion"
        )
    );
    arnes.estado(&sha, "verificacion", "success");
    assert_eq!(
        ver(&gl.estado_puertas(Rol::Agente, n, &m)),
        format!("estado-puertas esperando pr={n} aprobaciones=0 ignoradas=0 falta=aprobacion")
    );
    // Un estado con el nombre del revisor publicado por una cuenta que no es
    // su origen no cuenta (G09, `author.id`).
    arnes.estado(&sha, "revision-ia", "success");
    let con_revisor = modelo(&[("verificacion", yo), ("revision-ia", 999_999_999)]);
    assert!(
        ver(&gl.estado_puertas(Rol::Agente, n, &con_revisor))
            .contains("falta=revision-ia,aprobacion")
    );

    eprintln!("autoaprobacion (se observa):");
    let (e, v) = arnes.api(
        "POST",
        &format!("/merge_requests/{n}/approve"),
        Some(json!({})),
    );
    eprintln!(
        "  POST approve -> {e} {}",
        v.get("message").unwrap_or(&Value::Null)
    );
    let tras = ver(&gl.estado_puertas(Rol::Agente, n, &m));
    // GitLab Free deja aprobar al autor; la aprobacion no cuenta (RR-15).
    let esperado = if e == 201 {
        format!("estado-puertas esperando pr={n} aprobaciones=0 ignoradas=1 falta=aprobacion")
    } else {
        format!("estado-puertas esperando pr={n} aprobaciones=0 ignoradas=0 falta=aprobacion")
    };
    assert_eq!(tras, esperado);

    eprintln!("merge-pr:");
    assert_eq!(
        ver(&gl.merge_pr(n, &"0".repeat(40))),
        format!("merge-pr rechazada pr={n} motivo=head-cambiado")
    );
    let l = ver(&gl.merge_pr(n, &sha));
    assert!(l.starts_with(&format!("merge-pr ok pr={n}")), "{l}");
    assert_eq!(
        ver(&gl.merge_pr(n, &sha)),
        format!("merge-pr sin-cambios pr={n} estado=mergeado")
    );
    let (_, mr) = arnes.api("GET", &format!("/merge_requests/{n}"), None);
    let merge_sha = mr["merge_commit_sha"].as_str().unwrap_or(&sha).to_owned();

    eprintln!("firma del merge, identidad, permisos de la CI, reglas:");
    let f = gl.firma_commit(&merge_sha).unwrap();
    eprintln!(
        "  firma verificada={} motivo={} clave={:?}",
        f.verificada, f.motivo, f.clave
    );
    assert!(!f.cuenta_como_aprobacion(&Personas::nuevas([yo])));
    let u = gl.identidad(Rol::Agente).unwrap();
    eprintln!("  identidad login={} id={} tipo={}", u.login, u.id, u.tipo);
    assert_eq!((u.id, u.tipo.as_str()), (yo, "User"));
    assert_eq!(
        ver(&gl.leer_permisos_ci()),
        "leer-permisos-ci ok ci-aprueba=false fuente=plataforma"
    );
    let r = gl.leer_puertas(Rol::Agente, "develop").unwrap();
    eprintln!(
        "  leer-puertas plan_da_reglas={} reglas={:?} rama={:?}",
        r.plan_da_reglas, r.rulesets, r.reglas_rama
    );
    assert!(r.reglas_rama.contains(&"merge=40".to_owned()), "{r:?}");

    eprintln!("errores:");
    let vacia = format!("e2e/vacia-{s}");
    limpieza.rama(&vacia);
    arnes.rama_sin_commits(&vacia, "develop");
    assert_eq!(
        ver(&gl.abrir_pr(&vacia, "develop", "T", "")),
        "abrir-pr rechazada motivo=sin-commits"
    );
    let falso = adaptador(&proyecto, "glpat-token-falso", Personas::default());
    let i = falso.identidad(Rol::Agente).unwrap_err();
    assert_eq!(ver(&i), "identidad denegada motivo=credenciales rol=agente");
    assert!(!i.salida(false).stderr.contains("glpat-token-falso"));
    let otro = adaptador(
        &format!("{proyecto}-no-existe-{s}"),
        &token,
        Personas::default(),
    );
    let i = otro.abrir_pr("x", "develop", "T", "");
    assert_eq!(
        ver(&i),
        "abrir-pr denegada motivo=no-existe-o-sin-acceso rol=agente"
    );
    eprintln!("llamadas del adaptador: {}", gl.registro().len());
    assert_eq!(i.resultado, Resultado::Denegada);
}

/// TASK-214 (criterio 3): con un MR contra una base temporal (sacada de
/// `develop`) mergeado por la persona con merge commit y el status
/// `revision-ia` verde de tc2 en su head (publicado con el token de la
/// persona: una sola cuenta), `pr-mergeado` lo encuentra por su
/// `merge_commit_sha` (con otro merge, `sin-pr-mergeado`) y `leer-revision`
/// lee ese status (de otro origen, `esperando motivo=sin-check`).
///
/// ```text
/// TC2_E2E_GITLAB_PROYECTO=grupo/proyecto TC2_E2E_GITLAB_TOKEN=... cargo test -p tc2 --test plataforma_gitlab_e2e pr_mergeado_y_leer_revision_con_un_mr_mergeado -- --ignored --nocapture --test-threads=1
/// ```
#[test]
#[ignore = "E2E: escribe en el proyecto de pruebas de GitLab (TC2_E2E_GITLAB_PROYECTO, TC2_E2E_GITLAB_TOKEN)"]
fn pr_mergeado_y_leer_revision_con_un_mr_mergeado() {
    let arnes = Arnes::nuevo();
    let (proyecto, token) = (arnes.e.proyecto.clone(), arnes.e.token.clone());
    let yo = arnes.persona().0;
    let gl = adaptador(&proyecto, &token, Personas::nuevas([yo]));
    let limpieza = Limpieza::nueva(&arnes);
    let s = sufijo();
    let (rama, base) = (
        format!("e2e/mergeado-{s}"),
        format!("e2e/base-mergeado-{s}"),
    );
    limpieza.rama(&rama);
    limpieza.rama(&base);
    arnes.rama_sin_commits(&base, "develop");
    let sha = arnes.commit(
        &rama,
        Some(&base),
        &format!("e2e/mergeado-{s}.txt"),
        "prueba E2E de TASK-214\n",
        "e2e: commit de prueba de TASK-214",
    );
    let l = ver(&gl.abrir_pr(&rama, &base, "E2E TASK-214", "MR mergeado a mano"));
    assert!(l.starts_with("abrir-pr ok pr="), "{l}");
    let iid = l.trim_start_matches("abrir-pr ok pr=").to_owned();
    limpieza.mr(&iid);
    let n: u64 = iid.parse().unwrap();
    let titulo = "revision-ia: verde (ronda=1 criticos=0 importantes=0 menores=0)";
    arnes.estado_con(&sha, "revision-ia", "success", Some(titulo));
    let l = esperar(
        || gl.merge_pr(n, &sha),
        |l| l.starts_with(&format!("merge-pr ok pr={n}")),
    );
    assert!(l.starts_with(&format!("merge-pr ok pr={n}")), "{l}");
    let (_, mr) = arnes.api("GET", &format!("/merge_requests/{n}"), None);
    assert_eq!(mr["state"], "merged", "{mr}");
    let merge = mr["merge_commit_sha"]
        .as_str()
        .filter(|m| m.len() == 40 && m.bytes().all(|b| b.is_ascii_hexdigit()))
        .unwrap_or_else(|| panic!("el MR mergeado no trae un merge_commit_sha de 40 hex: {mr}"))
        .to_owned();
    assert_ne!(merge, sha, "el merge tiene que ser un merge commit");
    eprintln!("  mr={n} sha={sha} merge_commit_sha={merge}");

    let antes = gl.registro().len();
    let pr = gl
        .pr_mergeado(Rol::Persona, &rama, &base, &merge)
        .unwrap_or_else(|i| panic!("{}", ver(&i)));
    assert_eq!(pr, n);
    let i = gl
        .pr_mergeado(Rol::Persona, &rama, &base, &"0".repeat(40))
        .unwrap_err();
    assert_eq!(ver(&i), "pr-mergeado rechazada motivo=sin-pr-mergeado");

    let r = gl
        .leer_revision(Rol::Persona, n, yo)
        .unwrap_or_else(|i| panic!("{}", ver(&i)));
    eprintln!(
        "  leer-revision sha={} conclusion={} titulo={}",
        r.sha, r.conclusion, r.titulo
    );
    assert_eq!(
        (r.sha.as_str(), r.conclusion.as_str(), r.titulo.as_str()),
        (sha.as_str(), "success", titulo)
    );
    let i = gl.leer_revision(Rol::Persona, n, yo + 1).unwrap_err();
    assert_eq!(
        ver(&i),
        format!("leer-revision esperando pr={n} motivo=sin-check")
    );
    let llamadas: Vec<String> = gl.registro().into_iter().skip(antes).collect();
    eprintln!("  llamadas de pr-mergeado y leer-revision: {llamadas:#?}");
    assert_eq!(llamadas.len(), 6, "{llamadas:?}");
    drop(limpieza);
}
/// (b) Puertas reales: rama por detras (`al-dia`), conflicto
/// (`sin-conflictos`) y merge rechazado por GitLab (`no-mergeable`).
#[test]
#[ignore = "E2E: escribe en el proyecto de pruebas de GitLab (TC2_E2E_GITLAB_PROYECTO, TC2_E2E_GITLAB_TOKEN)"]
fn puertas_reales_contra_gitlab() {
    let arnes = Arnes::nuevo();
    let (proyecto, token) = (arnes.e.proyecto.clone(), arnes.e.token.clone());
    let yo = arnes.persona().0;
    let gl = adaptador(&proyecto, &token, Personas::nuevas([yo]));
    let limpieza = Limpieza::nueva(&arnes);
    let s = sufijo();
    let comun = format!("e2e/comun-{s}.txt");
    // Fichero comun en develop, y dos ramas desde ahi.
    arnes.commit(
        "develop",
        None,
        &comun,
        "base\n",
        "e2e: commit de prueba de TASK-022",
    );
    let conflicto = format!("e2e/conflicto-{s}");
    let detras = format!("e2e/detras-{s}");
    limpieza.rama(&conflicto);
    limpieza.rama(&detras);
    let sha_c = arnes.commit(
        &conflicto,
        Some("develop"),
        &comun,
        "desde la rama\n",
        "e2e: commit de prueba de TASK-022",
    );
    let sha_d = arnes.commit(
        &detras,
        Some("develop"),
        &format!("e2e/detras-{s}.txt"),
        "x\n",
        "e2e: commit de prueba de TASK-022",
    );
    let mut iids = Vec::new();
    for rama in [&conflicto, &detras] {
        let l = ver(&gl.abrir_pr(rama, "develop", "E2E TASK-022 puertas", ""));
        let iid = l.trim_start_matches("abrir-pr ok pr=").to_owned();
        limpieza.mr(&iid);
        iids.push(iid.parse::<u64>().unwrap());
    }
    // develop avanza y pisa el fichero comun.
    arnes.commit(
        "develop",
        None,
        &comun,
        "desde develop\n",
        "e2e: commit de prueba de TASK-022",
    );
    limpieza.proteger();
    arnes.estado(&sha_c, "verificacion", "success");
    arnes.estado(&sha_d, "verificacion", "success");
    let m = modelo(&[("verificacion", yo)]);

    eprintln!("conflicto:");
    let n = iids[0];
    let l = esperar(
        || gl.estado_puertas(Rol::Agente, n, &m),
        |l| l.contains("sin-conflictos"),
    );
    assert!(l.contains("al-dia") && l.contains("sin-conflictos"), "{l}");
    let i = gl.merge_pr(n, &sha_c);
    let l = ver(&i);
    assert!(
        l == format!("merge-pr rechazada pr={n} motivo=no-mergeable")
            || l.starts_with(&format!("merge-pr error pr={n}")),
        "{l}"
    );
    eprintln!("  diagnostico: {:?}", i.diagnostico);

    eprintln!("detras:");
    let n = iids[1];
    let l = esperar(
        || gl.estado_puertas(Rol::Agente, n, &m),
        |l| l.contains("al-dia"),
    );
    assert_eq!(
        l,
        format!(
            "estado-puertas esperando pr={n} aprobaciones=0 ignoradas=0 falta=aprobacion,al-dia"
        )
    );
}

/// (c) F6-1: el agente, con su cuenta de servicio, empuja una rama por git
/// con su token (fuera la configuracion de git del usuario) y abre el MR;
/// si GitLab le deja aprobarlo, esa aprobacion no cuenta; la persona lo
/// aprueba y `estado-puertas` con la persona cuenta la suya.
#[test]
#[ignore = "E2E: escribe en el proyecto de pruebas de GitLab (TC2_E2E_GITLAB_PROYECTO, TC2_E2E_GITLAB_TOKEN, TC2_E2E_GITLAB_TOKEN_AGENTE)"]
fn persona_aprueba_mr_del_agente() {
    let arnes = Arnes::nuevo();
    let (proyecto, token) = (arnes.e.proyecto.clone(), arnes.e.token.clone());
    let (token_agente, autor) = agente_servicio(&arnes);
    let yo = arnes.persona().0;
    let vars = |v: &str| match v {
        "TC2_TOKEN_AGENTE" => Some(token_agente.clone()),
        "TC2_TOKEN_PERSONA" => Some(token.clone()),
        _ => None,
    };
    let gl = GitLab::nuevo(
        Base::nueva(API).unwrap(),
        &proyecto,
        Box::new(de_entorno_con(vars, true)),
        Personas::nuevas([yo]),
    )
    .unwrap();

    // La identidad del agente es una cuenta `bot: true`, distinta de la
    // persona.
    let agente = gl.identidad(Rol::Agente).unwrap();
    eprintln!(
        "  agente: login={} id={} tipo={}",
        agente.login, agente.id, agente.tipo
    );
    assert_ne!(agente.id, yo, "el agente tiene que ser otra cuenta");
    assert_eq!(agente.tipo, "Bot", "la cuenta del agente no es bot");
    assert_eq!(autor.nombre, agente.login);

    let limpieza = Limpieza::nueva(&arnes);
    let rama = format!("e2e/agente-{}", sufijo());
    limpieza.rama(&rama);
    let (_clon, sha) = agente_git::publicar_rama(
        Proveedor::GitLab,
        &format!("https://gitlab.com/{proyecto}.git"),
        "https://gitlab.com/",
        &Secreto::nuevo(token_agente.clone()),
        &autor,
        ("main", &rama),
    );
    let (e, c) = arnes.api("GET", &format!("/repository/commits/{sha}"), None);
    assert_eq!(e, 200, "{c}");
    eprintln!("  commit {sha}: autor={}", c["author_name"]);
    assert_eq!(c["author_name"], agente.login.as_str());

    let i = gl.abrir_pr(&rama, "main", "E2E TASK-047", "MR del agente (F6-1)");
    assert_eq!(i.resultado, Resultado::Ok, "{}", ver(&i));
    ver(&i);
    let n = i.valor("pr").unwrap().to_owned();
    limpieza.mr(&n);
    let num: u64 = n.parse().unwrap();
    let (e, mr) = arnes.api("GET", &format!("/merge_requests/{n}"), None);
    assert_eq!(e, 200, "{mr}");
    assert_eq!(mr["author"]["id"], agente.id, "el MR lo abre el agente");

    // El agente intenta aprobar su propio MR: si GitLab lo deja (Free deja
    // aprobar al autor), no cuenta.
    let m = modelo(&[]);
    let (e, v) = arnes
        .intentar_con(
            &token_agente,
            "POST",
            &format!(
                "/projects/{}/merge_requests/{n}/approve",
                proyecto.replace('/', "%2F")
            ),
            None,
        )
        .expect("red");
    eprintln!(
        "  auto-aprobacion del agente: {e} {}",
        v.get("message").unwrap_or(&Value::Null)
    );
    let i = esperar(
        || gl.estado_puertas(Rol::Persona, num, &m),
        |l| l.contains("aprobaciones="),
    );
    assert!(i.contains("aprobaciones=0"), "{i}");
    if e == 201 {
        assert!(i.contains("ignoradas=1"), "{i}");
    }

    // La persona aprueba.
    let (e, v) = arnes.api(
        "POST",
        &format!("/merge_requests/{n}/approve"),
        Some(json!({})),
    );
    assert_eq!(e, 201, "{v}");
    let i = gl.estado_puertas(Rol::Persona, num, &m);
    assert_eq!(i.valor("aprobaciones"), Some("1"), "{}", ver(&i));
    ver(&i);
    let i = gl.estado_puertas(Rol::Agente, num, &m);
    assert_eq!(i.valor("aprobaciones"), Some("1"), "{}", ver(&i));

    drop(limpieza);
}

/// (d) F6-2 (TASK-048): lo que hace `review` con la plataforma, solo con el
/// token del agente: empuja la rama con el entorno de `entorno-push`, abre
/// el MR contra `develop` con el titulo y el cuerpo de la tarea (lo abre el
/// agente), repetir converge y `revision-ia` sale `pendiente` con `develop`
/// protegida (G01). No escribe en la rama de estado del proyecto: ese paso
/// lo cubre `tests/revision.rs`. Limpia el MR, la rama y la proteccion.
#[test]
#[ignore = "E2E: escribe en el proyecto de pruebas de GitLab (TC2_E2E_GITLAB_PROYECTO, TC2_E2E_GITLAB_TOKEN, TC2_E2E_GITLAB_TOKEN_AGENTE)"]
fn review_abre_el_mr_del_agente_contra_develop() {
    use tc2::git::{self, Git};
    use tc2::revision::{self, Publicado};

    let arnes = Arnes::nuevo();
    let proyecto = arnes.e.proyecto.clone();
    let (token_agente, autor) = agente_servicio(&arnes);
    let vars = |v: &str| match v {
        "TC2_TOKEN_AGENTE" => Some(token_agente.clone()),
        _ => None,
    };
    let gl = GitLab::nuevo(
        Base::nueva(API).unwrap(),
        &proyecto,
        Box::new(de_entorno_con(vars, false)),
        Personas::default(),
    )
    .unwrap();
    let agente = gl.identidad(Rol::Agente).unwrap();
    assert_eq!(autor.nombre, agente.login);

    let limpieza = Limpieza::nueva(&arnes);
    limpieza.proteger();
    let rama = format!("e2e/review-{}", sufijo());
    limpieza.rama(&rama);
    let url = format!("https://gitlab.com/{proyecto}.git");
    let (clon, sha) = agente_git::preparar_rama(
        Proveedor::GitLab,
        &url,
        "https://gitlab.com/",
        &Secreto::nuevo(token_agente.clone()),
        &autor,
        ("develop", &rama),
    );
    let g = Git::nuevo().con_entorno(clon.aislado.clone());
    let t = tc2::tarea::Tarea::nueva("TASK-999", "E2E de review (TASK-048)", "2026-11-19");
    let (titulo, cuerpo) = (revision::titulo_pr(&t), revision::cuerpo_pr(&t));
    let datos = (rama.as_str(), "develop", titulo.as_str(), cuerpo.as_str());

    let p = revision::publicar(&gl, &g, &clon.dir, &url, datos, &git::ESPERAS_PUSH)
        .unwrap_or_else(|i| panic!("{}", ver(&i)));
    limpieza.mr(&p.pr.to_string());
    eprintln!("  publicado: {p:?}");
    assert!(p.empujado && p.abierto, "{p:?}");
    let (e, c) = arnes.api("GET", &format!("/repository/branches/{}", cod(&rama)), None);
    assert_eq!(e, 200, "{c}");
    assert_eq!(c["commit"]["id"], sha.as_str(), "el push no llego");
    let (e, mr) = arnes.api("GET", &format!("/merge_requests/{}", p.pr), None);
    assert_eq!(e, 200, "{mr}");
    assert_eq!(mr["author"]["id"], agente.id, "el MR lo abre el agente");
    assert_eq!(mr["target_branch"], "develop");
    assert_eq!(mr["title"], titulo.as_str());
    // GitLab guarda la descripcion sin el salto de linea final.
    assert_eq!(mr["description"].as_str(), Some(cuerpo.trim_end()));

    // Repetir converge: nada que empujar y el MR ya abierto.
    let q = revision::publicar(&gl, &g, &clon.dir, &url, datos, &git::ESPERAS_PUSH)
        .unwrap_or_else(|i| panic!("{}", ver(&i)));
    assert_eq!(
        q,
        Publicado {
            pr: p.pr,
            empujado: false,
            abierto: false
        }
    );

    // `revision-ia` con un origen que nadie usa: pendiente.
    assert_eq!(revision::revision_ia(&gl, p.pr, None), "sin-revisor");
    let mut ria = "";
    for _ in 0..15 {
        ria = revision::revision_ia(&gl, p.pr, Some(1));
        if ria == "pendiente" {
            break;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    eprintln!("  revision-ia={ria}");
    assert_eq!(ria, "pendiente");

    drop(clon);
    drop(limpieza);
}

/// TASK-188 (F9-4): tres clones con la cuenta de servicio lanzan `tc2 new`
/// a la vez contra la rama de estado real: tres IDs distintos publicados y
/// la carrera observada en el hook. Despues la persona del token se
/// identifica por el camino de `tc2 identidad` y `tc2 start` del agente le
/// asigna la tarea: `asignado_a` con el id y login de `GET /user`, fila
/// `start` del agente y el commit de estado de la cuenta de servicio. Al
/// arrancar borra la rama de estado y asegura `personas.yml`; la deja escrita.
#[test]
#[ignore = "E2E: escribe en el proyecto de pruebas de GitLab (TC2_E2E_GITLAB_PROYECTO, TC2_E2E_GITLAB_TOKEN, TC2_E2E_GITLAB_TOKEN_AGENTE)"]
fn equipo_real_contra_gitlab() {
    let arnes = Arnes::nuevo();
    let (token_agente, autor) = agente_servicio(&arnes);
    let (id, login) = arnes.persona();
    assert_ne!(autor.nombre, login, "el agente tiene que ser otra cuenta");
    arnes.borrar_rama(tc2::estado::RAMA);
    arnes.asegurar_personas((id, &login));
    let url = format!("https://gitlab.com/{}.git", arnes.e.proyecto);
    let equipo = agente_git::equipo::EquipoReal::nuevo(
        Proveedor::GitLab,
        (&url, "https://gitlab.com/"),
        &Secreto::nuevo(token_agente),
        &autor,
        &sufijo(),
    );
    let persona = Secreto::nuevo(arnes.e.token.clone());
    let punta = agente_git::equipo::recorrido(&equipo, persona, (id, &login));
    let (e, c) = arnes.api("GET", &format!("/repository/commits/{punta}"), None);
    assert_eq!(e, 200, "{c}");
    assert_eq!(c["author_name"], autor.nombre.as_str(), "{c}");
}
