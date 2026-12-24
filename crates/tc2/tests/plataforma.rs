//! F2-6: puerto Plataforma y adaptador GitHub contra un servidor simulado en
//! 127.0.0.1 (sin red). La bateria de los 6 casos es la de la PoC M de F1-13
//! con sus fixtures (`tests/fixtures/plataforma/github`); F2-9 pasara la
//! misma con GitLab.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::adaptadores::{self, issue, issues_en, persona_en};
use comun::http_mock::{Mock, Simulada, puerto_cerrado, serie};
use tc2::plataforma::http::{Base, Cliente, FalloHttp, Metodo};
use tc2::plataforma::{GitHub, ModeloPuertas, Personas, Plataforma, Rol, Secreto};

const TOKEN: &str = "ghp_token_de_prueba_que_no_debe_salir";
const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const PERSONA: u64 = 1001;

fn modelo(exigir: &[&str]) -> ModeloPuertas {
    ModeloPuertas {
        checks: vec![
            ("verificacion".into(), 15368),
            ("carril".into(), 15368),
            ("revision-ia".into(), 99001),
        ],
        exigir_impuestas: exigir.iter().map(|g| (*g).to_owned()).collect(),
    }
}

fn adaptador(mock: &Mock, roles: &[Rol]) -> GitHub {
    con_personas(mock, roles, &[PERSONA])
}

fn pr(numero: u64, merged: bool, state: &str) -> String {
    format!(
        "{{\"number\":{numero},\"state\":\"{state}\",\"merged\":{merged},\"mergeable_state\":\"clean\",\"head\":{{\"ref\":\"feature/x\",\"sha\":\"{SHA}\"}},\"base\":{{\"ref\":\"develop\",\"sha\":\"{SHA}\"}}}}"
    )
}

/// `GET commits/develop` con `sha` `sha_cabeza` y los `padres` dados
/// (TASK-254).
fn cabeza_develop(mock: &Mock, sha_cabeza: &str, padres: &[&str]) {
    let parents: Vec<serde_json::Value> = padres
        .iter()
        .map(|p| serde_json::json!({"sha": p}))
        .collect();
    mock.responder(
        "GET",
        "/repos/o/r/commits/develop",
        Simulada::json(
            200,
            &serde_json::json!({
                "sha": sha_cabeza,
                "commit": {"verification": {"verified": true, "reason": "valid"}},
                "parents": parents,
            })
            .to_string(),
        ),
    );
}

/// `GET commits/{sha}/check-runs` con los checks `(nombre, app.id)`.
fn checks_de_sha(mock: &Mock, sha: &str, checks: &[(&str, u64)]) {
    let runs: Vec<serde_json::Value> = checks
        .iter()
        .map(|(n, app)| {
            serde_json::json!({"name": n, "status": "completed", "conclusion": "success", "app": {"id": app}})
        })
        .collect();
    mock.responder(
        "GET",
        &format!("/repos/o/r/commits/{sha}/check-runs"),
        Simulada::json(
            200,
            &serde_json::json!({"total_count": runs.len(), "check_runs": runs}).to_string(),
        ),
    );
}

const PADRE1: &str = "1111111111111111111111111111111111111111";
const PADRE2: &str = "2222222222222222222222222222222222222222";

/// TASK-254: la cabeza de `develop` es un merge commit y los checks los
/// publico el PR (segundo padre): `aplicar-puertas` los ve; un carril que
/// solo esta en el primer padre no cuenta; y `leer-puertas` lista los
/// publicados con merge commit (`checks_publicados`).
#[test]
fn checks_de_la_cabeza_con_merge_commit() {
    use tc2::plataforma::Proveedor;
    use tc2::plataforma::puertas::{modelo as puertas, origenes};
    let _serie = serie();
    let o = origenes(Proveedor::GitHub, Some(99001)).unwrap();
    let todos = [
        ("verificacion", 15368),
        ("revision-ia", 99001),
        ("carril", 15368),
    ];
    let sin_carril = [("verificacion", 15368), ("revision-ia", 99001)];

    // 1. Los tres checks en el segundo padre: preparar-puertas los ve.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder("GET", "/repos/o/r/rulesets", Simulada::json(200, "[]"));
    cabeza_develop(&mock, SHA, &[PADRE1, PADRE2]);
    checks_de_sha(&mock, SHA, &[]);
    checks_de_sha(&mock, PADRE1, &[]);
    checks_de_sha(&mock, PADRE2, &todos);
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert!(gh.preparar_puertas(&puertas(), &o).is_ok());

    // 2. El carril solo en el primer padre: no cuenta.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder("GET", "/repos/o/r/rulesets", Simulada::json(200, "[]"));
    cabeza_develop(&mock, SHA, &[PADRE1, PADRE2]);
    checks_de_sha(&mock, SHA, &[]);
    checks_de_sha(&mock, PADRE1, &[("carril", 15368)]);
    checks_de_sha(&mock, PADRE2, &sin_carril);
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.preparar_puertas(&puertas(), &o).unwrap_err();
    assert_eq!(
        i.valor("motivo"),
        Some("puertas-sin-origen"),
        "{}",
        i.linea()
    );
    assert_eq!(
        i.linea(),
        "aplicar-puertas rechazada motivo=puertas-sin-origen faltan=carril"
    );

    // 3. Un abuelo (la cabeza no es merge commit): no se baja por la
    // historia aunque tenga el carril.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder("GET", "/repos/o/r/rulesets", Simulada::json(200, "[]"));
    cabeza_develop(&mock, SHA, &[PADRE1]);
    checks_de_sha(&mock, SHA, &sin_carril);
    checks_de_sha(&mock, PADRE1, &todos);
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.preparar_puertas(&puertas(), &o).unwrap_err();
    assert_eq!(
        i.linea(),
        "aplicar-puertas rechazada motivo=puertas-sin-origen faltan=carril"
    );

    // 4. leer-puertas: los publicados incluyen los del segundo padre.
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/repos/o/r/rulesets",
        Simulada::json(200, "[{\"id\":1,\"name\":\"taskcodetwo-develop\"}]"),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(200, "[{\"type\":\"pull_request\"}]"),
    );
    cabeza_develop(&mock, SHA, &[PADRE1, PADRE2]);
    checks_de_sha(&mock, SHA, &[]);
    checks_de_sha(&mock, PADRE1, &[]);
    checks_de_sha(&mock, PADRE2, &todos);
    let gh = adaptador(&mock, &[Rol::Agente]);
    let r = gh.leer_puertas_de(Rol::Agente, &["develop"], "develop");
    let mut publicados = r[0].as_ref().unwrap().checks_publicados.clone().unwrap();
    publicados.sort();
    assert_eq!(publicados, ["carril", "revision-ia", "verificacion"]);
}

/// Criterio 2: la bateria de los 6 casos de la PoC M (misma linea y mismo
/// numero de llamadas que en F1-13), y `abrir-pr` y `merge-pr` idempotentes.
#[test]
fn bateria_de_la_poc_m_e_idempotencia() {
    let _serie = serie();
    let casos = [
        (
            "verde",
            "estado-puertas ok pr=12 aprobaciones=1 ignoradas=0",
            0,
            4,
        ),
        (
            "esperando-checks",
            "estado-puertas esperando pr=12 aprobaciones=1 ignoradas=0 falta=revision-ia",
            7,
            4,
        ),
        (
            "sin-aprobacion",
            "estado-puertas esperando pr=12 aprobaciones=0 ignoradas=0 falta=aprobacion",
            7,
            4,
        ),
        (
            "aprobacion-bot",
            "estado-puertas esperando pr=12 aprobaciones=0 ignoradas=1 falta=aprobacion",
            7,
            4,
        ),
        (
            "plan",
            "estado-puertas rechazada pr=12 motivo=plan garantia=G03",
            3,
            2,
        ),
        (
            "sin-cambios",
            "estado-puertas sin-cambios pr=12 estado=mergeado",
            0,
            1,
        ),
    ];
    for (caso, linea, codigo, llamadas) in casos {
        let f = adaptadores::fixture("github", caso);
        let mock = adaptadores::servir(&f);
        let gh = adaptador(&mock, &[Rol::Agente]);
        let i = gh.estado_puertas(Rol::Agente, 12, &modelo(&adaptadores::exigidas(&f)));
        assert_eq!(i.linea(), linea, "{caso}");
        assert_eq!(i.resultado.codigo(), codigo, "{caso}");
        assert_eq!(gh.registro().len(), llamadas, "{caso}: {:?}", gh.registro());
        let recibidas = mock.recibidas();
        assert_eq!(recibidas.len(), llamadas, "{caso}");
        assert!(
            recibidas
                .iter()
                .all(|r| r.autorizacion.as_deref() == Some(&format!("Bearer {TOKEN}")[..])),
            "{caso}: cada llamada lleva el token del rol"
        );
    }

    // abrir-pr: abre y, la segunda vez, devuelve el mismo PR sin crear otro.
    let mock = Mock::nuevo();
    let lista = "GET /repos/o/r/pulls?head=o%3Afeature%2Fx&base=develop&state=open&per_page=100";
    let (m, r) = lista.split_once(' ').unwrap();
    mock.responder(m, r, Simulada::json(200, "[]"));
    mock.responder(
        m,
        r,
        Simulada::json(200, &format!("[{}]", pr(5, false, "open"))),
    );
    mock.responder(
        "POST",
        "/repos/o/r/pulls",
        Simulada::json(201, &pr(5, false, "open")),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    assert_eq!(
        gh.abrir_pr("feature/x", "develop", "T", "c").linea(),
        "abrir-pr ok pr=5"
    );
    assert_eq!(
        gh.abrir_pr("feature/x", "develop", "T", "c").linea(),
        "abrir-pr sin-cambios pr=5"
    );
    let posts: Vec<_> = mock
        .recibidas()
        .into_iter()
        .filter(|r| r.linea.starts_with("POST"))
        .collect();
    assert_eq!(posts.len(), 1);
    let cuerpo: serde_json::Value = serde_json::from_str(&posts[0].cuerpo).unwrap();
    assert_eq!(cuerpo["head"], "feature/x");
    assert_eq!(cuerpo["base"], "develop");

    // abrir-pr: un 422 «already exists» (carrera con otro proceso) relee.
    let mock = Mock::nuevo();
    mock.responder(m, r, Simulada::json(200, "[]"));
    mock.responder(
        m,
        r,
        Simulada::json(200, &format!("[{}]", pr(6, false, "open"))),
    );
    mock.responder(
        "POST",
        "/repos/o/r/pulls",
        Simulada::json(
            422,
            "{\"message\":\"Validation Failed\",\"errors\":[{\"message\":\"A pull request already exists for o:feature/x.\"}]}",
        ),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    assert_eq!(
        gh.abrir_pr("feature/x", "develop", "T", "c").linea(),
        "abrir-pr sin-cambios pr=6"
    );

    // merge-pr: mergea con el sha evaluado y, ya mergeado, sin-cambios.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder(
        "GET",
        "/repos/o/r/pulls/5",
        Simulada::json(200, &pr(5, false, "open")),
    );
    mock.responder(
        "GET",
        "/repos/o/r/pulls/5",
        Simulada::json(200, &pr(5, true, "closed")),
    );
    mock.responder(
        "PUT",
        "/repos/o/r/pulls/5/merge",
        Simulada::json(
            200,
            &format!("{{\"merged\":true,\"sha\":\"{}\"}}", "b".repeat(40)),
        ),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert_eq!(
        gh.merge_pr(5, SHA).linea(),
        "merge-pr ok pr=5 commit=bbbbbbbbbbbb"
    );
    assert_eq!(
        gh.merge_pr(5, SHA).linea(),
        "merge-pr sin-cambios pr=5 estado=mergeado"
    );
    let put = mock
        .recibidas()
        .into_iter()
        .find(|r| r.linea.starts_with("PUT"))
        .unwrap();
    let cuerpo: serde_json::Value = serde_json::from_str(&put.cuerpo).unwrap();
    assert_eq!(
        (cuerpo["merge_method"].as_str(), cuerpo["sha"].as_str()),
        (Some("merge"), Some(SHA))
    );
    // `GET /user` una sola vez por rol y proceso.
    assert_eq!(
        mock.recibidas()
            .iter()
            .filter(|r| r.linea == "GET /user")
            .count(),
        1
    );

    // merge-pr: si el head ya no es el evaluado, no hay PUT.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder(
        "GET",
        "/repos/o/r/pulls/5",
        Simulada::json(200, &pr(5, false, "open")),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.merge_pr(5, &"c".repeat(40));
    assert_eq!(i.linea(), "merge-pr rechazada pr=5 motivo=head-cambiado");
    assert!(!mock.recibidas().iter().any(|r| r.linea.starts_with("PUT")));

    // estado-puertas sigue `Link rel=next` en la misma base y cuenta la
    // ultima review de cada persona: la aprobacion de la pagina 1 la anula
    // un cambio pedido en la pagina 2; la de un tercero fuera de la lista se
    // ignora.
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/repos/o/r/pulls/12",
        Simulada::json(200, &pr(12, false, "open")),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(200, "[]"),
    );
    mock.responder(
        "GET",
        &format!("/repos/o/r/commits/{SHA}/check-runs"),
        Simulada::json(200, "{\"check_runs\":[]}"),
    );
    let review = |estado: &str, id: u64| {
        format!(
            "{{\"state\":\"{estado}\",\"user\":{{\"login\":\"u{id}\",\"id\":{id},\"type\":\"User\"}}}}"
        )
    };
    mock.responder(
        "GET",
        "/repos/o/r/pulls/12/reviews?per_page=100",
        Simulada::json(
            200,
            &format!(
                "[{},{}]",
                review("APPROVED", PERSONA),
                review("APPROVED", 777)
            ),
        )
        .con(
            "Link",
            &format!(
                "<{}/repos/o/r/pulls/12/reviews?per_page=100&page=2>; rel=\"next\"",
                mock.base()
            ),
        ),
    );
    mock.responder(
        "GET",
        "/repos/o/r/pulls/12/reviews?per_page=100&page=2",
        Simulada::json(200, &format!("[{}]", review("CHANGES_REQUESTED", PERSONA))),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    let sin_checks = ModeloPuertas::default();
    assert_eq!(
        gh.estado_puertas(Rol::Agente, 12, &sin_checks).linea(),
        "estado-puertas esperando pr=12 aprobaciones=0 ignoradas=1 falta=aprobacion"
    );
    assert_eq!(gh.registro().len(), 5, "{:?}", gh.registro());
}

/// Criterio 2: el envoltorio rechaza antes de la red lo que no es su destino
/// (el metodo es una lista cerrada por tipo: no hay forma de pedir otro), no
/// sigue redirecciones y no lee mas de 1 MiB.
#[test]
fn el_envoltorio_rechaza_antes_de_la_red() {
    let _serie = serie();
    for b in [
        "http://api.github.com",
        "http://localhost:1",
        "http://10.0.0.1:80",
        "https://u:p@h",
    ] {
        assert!(Base::nueva(b).is_err(), "{b}");
    }
    let mock = Mock::nuevo();
    let c = Cliente::nuevo(Base::nueva(&mock.base()).unwrap());
    let token = Secreto::nuevo(TOKEN);
    for ruta in [
        "/repos/o/../x",
        "/repos/o/%2e%2e/x",
        "/repos/o/%252e%252e/x",
        "/repos/o/./x",
        "//otro.example/x",
        "https://otro.example/x",
        "/repos/o\\x",
        "/repos/o/r?q=<script>",
    ] {
        let r = c.llamar(Metodo::Get, ruta, Some(&token), None);
        assert!(matches!(r, Err(FalloHttp::Rechazada(_))), "{ruta}: {r:?}");
    }
    assert!(
        mock.recibidas().is_empty(),
        "ninguna peticion llego al servidor"
    );
    assert!(c.registro().is_empty());

    // Redireccion: no se sigue (ni siquiera a la misma base).
    mock.responder(
        "GET",
        "/user",
        Simulada::json(302, "").con("Location", &format!("{}/otro", mock.base())),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    let i = gh.identidad(Rol::Agente).unwrap_err();
    assert_eq!(i.linea(), "identidad error motivo=redireccion");
    assert_eq!(mock.recibidas().len(), 1);

    // Cuerpo de mas de 1 MiB.
    let mock = Mock::nuevo();
    let grande = format!(
        "{{\"login\":\"{}\",\"id\":1,\"type\":\"User\"}}",
        "x".repeat(1_100_000)
    );
    mock.responder("GET", "/user", Simulada::json(200, &grande));
    let gh = adaptador(&mock, &[Rol::Agente]);
    let i = gh.identidad(Rol::Agente).unwrap_err();
    assert_eq!(i.linea(), "identidad error motivo=respuesta-invalida");

    // Paginacion hacia otro host: se rechaza sin seguirla.
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/repos/o/r/pulls/12",
        Simulada::json(200, &pr(12, false, "open")),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(200, "[]"),
    );
    mock.responder(
        "GET",
        &format!("/repos/o/r/commits/{SHA}/check-runs"),
        Simulada::json(200, "{\"check_runs\":[]}").con(
            "Link",
            "<https://evil.example/repos/o/r/x?page=2>; rel=\"next\"",
        ),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    let i = gh.estado_puertas(Rol::Agente, 12, &modelo(&[]));
    assert_eq!(i.linea(), "estado-puertas rechazada motivo=destino");
    assert_eq!(mock.recibidas().len(), 3);
}

/// Criterio 2: cada fallo HTTP da su linea, su codigo y un arreglo para la
/// persona; un rol sin token falla cerrado; el token no sale en ningun sitio.
#[test]
fn errores_dirigidos_a_la_persona() {
    let _serie = serie();
    let plan = "{\"message\":\"Upgrade to GitHub Pro or make this repository public to enable this feature.\"}";
    let casos: Vec<(Simulada, &str, u8, &str)> = vec![
        (
            Simulada::json(401, "{\"message\":\"Bad credentials\"}"),
            "identidad denegada motivo=credenciales rol=agente",
            8,
            "TC2_TOKEN_AGENTE",
        ),
        (
            Simulada::json(403, plan),
            "identidad rechazada motivo=plan",
            3,
            "publico",
        ),
        (
            Simulada::json(403, "{\"message\":\"API rate limit exceeded\"}")
                .con("x-ratelimit-remaining", "0")
                .con("retry-after", "42"),
            "identidad agotada motivo=limite-peticiones reintenta-en=42",
            5,
            "espera 42",
        ),
        (
            Simulada::json(429, "{}").con("retry-after", "7"),
            "identidad agotada motivo=limite-peticiones reintenta-en=7",
            5,
            "relanza",
        ),
        // Limite secundario: 403 con `retry-after` y sin
        // `x-ratelimit-remaining` ni «rate limit» en el mensaje.
        (
            Simulada::json(403, "{}").con("retry-after", "30"),
            "identidad agotada motivo=limite-peticiones reintenta-en=30",
            5,
            "espera 30",
        ),
        (
            Simulada::json(
                403,
                "{\"message\":\"Resource not accessible by integration\"}",
            ),
            "identidad denegada motivo=permisos rol=agente",
            8,
            "necesita",
        ),
        (
            Simulada::json(404, "{\"message\":\"Not Found\"}"),
            "identidad denegada motivo=no-existe-o-sin-acceso rol=agente",
            8,
            "alcance del token",
        ),
        (
            Simulada::json(500, "{\"message\":\"boom\\u0007\"}"),
            "identidad error motivo=http estado=500",
            1,
            "reintenta",
        ),
        (
            Simulada::json(200, "{\"login\":\"x\"}"),
            "identidad error motivo=respuesta-invalida",
            1,
            "forma esperada",
        ),
    ];
    adaptadores::tabla_de_errores("/user", TOKEN, casos, |m| adaptador(m, &[Rol::Agente]));

    // Merge: 405 (no mergeable) y 409 (head cambiado en la plataforma).
    for (estado, linea) in [
        (405, "merge-pr rechazada pr=5 motivo=no-mergeable"),
        (409, "merge-pr rechazada pr=5 motivo=head-cambiado"),
    ] {
        let mock = Mock::nuevo();
        persona_en(&mock, PERSONA);
        mock.responder(
            "GET",
            "/repos/o/r/pulls/5",
            Simulada::json(200, &pr(5, false, "open")),
        );
        mock.responder(
            "PUT",
            "/repos/o/r/pulls/5/merge",
            Simulada::json(estado, "{\"message\":\"x\"}"),
        );
        let gh = adaptador(&mock, &[Rol::Persona]);
        assert_eq!(gh.merge_pr(5, SHA).linea(), linea);
    }

    // abrir-pr: 422 sin commits nuevos.
    let mock = Mock::nuevo();
    mock.responder("GET", "/repos/o/r/pulls", Simulada::json(200, "[]"));
    mock.responder(
        "POST",
        "/repos/o/r/pulls",
        Simulada::json(422, "{\"message\":\"Validation Failed\",\"errors\":[{\"message\":\"No commits between develop and feature/x\"}]}"),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    assert_eq!(
        gh.abrir_pr("feature/x", "develop", "T", "").linea(),
        "abrir-pr rechazada motivo=sin-commits"
    );

    // Sin red: un puerto cerrado.
    let gh = adaptadores::github(
        &format!("http://127.0.0.1:{}", puerto_cerrado()),
        TOKEN,
        &[Rol::Agente],
        Personas::default(),
    );
    let s = gh.identidad(Rol::Agente).unwrap_err().salida(false);
    assert_eq!((s.stdout.as_str(), s.codigo), ("identidad sinred\n", 4));

    // Identidad: falta el token del rol (nunca se prueba con otro) y persona
    // que no esta en la lista.
    let mock = Mock::nuevo();
    let gh = adaptador(&mock, &[Rol::Agente]);
    assert_eq!(
        gh.merge_pr(5, SHA).linea(),
        "merge-pr rechazada motivo=identidad falta=persona"
    );
    assert_eq!(
        gh.leer_permisos_ci().linea(),
        "leer-permisos-ci rechazada motivo=identidad falta=persona"
    );
    assert!(mock.recibidas().is_empty(), "sin token no hay peticion");
    let mock = Mock::nuevo();
    persona_en(&mock, 4242);
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert_eq!(
        gh.merge_pr(5, SHA).linea(),
        "merge-pr rechazada motivo=identidad rol=persona"
    );
    assert_eq!(
        gh.estado_puertas(Rol::Persona, 5, &modelo(&[])).linea(),
        "estado-puertas rechazada motivo=identidad rol=persona"
    );
    assert_eq!(mock.recibidas().len(), 1, "solo GET /user, una vez");
    // 4D-23: con token de revisor lo rechaza el rol (no la falta de token),
    // sin llamar.
    let mock = Mock::nuevo();
    let gh = adaptador(&mock, &[Rol::Revisor]);
    assert_eq!(
        gh.estado_puertas(Rol::Revisor, 5, &modelo(&[])).linea(),
        "estado-puertas rechazada motivo=identidad rol=revisor"
    );
    assert!(mock.recibidas().is_empty(), "el revisor no llama");
}

fn con_personas(mock: &Mock, roles: &[Rol], personas: &[u64]) -> GitHub {
    adaptadores::github(
        &mock.base(),
        TOKEN,
        roles,
        Personas::nuevas(personas.iter().copied()),
    )
}

fn pr_con_estado(mergeable: &str) -> String {
    pr(12, false, "open").replace("\"clean\"", &format!("\"{mergeable}\""))
}

/// Servidor con un PR 12 abierto, sin reglas, y los check-runs y reviews
/// dados.
fn puertas(pr_json: &str, runs: &str, reviews: &str) -> Mock {
    let mock = Mock::nuevo();
    mock.responder("GET", "/repos/o/r/pulls/12", Simulada::json(200, pr_json));
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(200, "[]"),
    );
    mock.responder(
        "GET",
        &format!("/repos/o/r/commits/{SHA}/check-runs"),
        Simulada::json(200, &format!("{{\"check_runs\":{runs}}}")),
    );
    mock.responder(
        "GET",
        "/repos/o/r/pulls/12/reviews",
        Simulada::json(200, reviews),
    );
    mock
}

fn run(nombre: &str, app: u64, status: &str, conclusion: &str) -> String {
    format!(
        "{{\"name\":\"{nombre}\",\"app\":{{\"id\":{app}}},\"status\":\"{status}\",\"conclusion\":{conclusion}}}"
    )
}

fn review(estado: &str, login: &str, id: u64, tipo: &str) -> String {
    format!(
        "{{\"state\":\"{estado}\",\"user\":{{\"login\":\"{login}\",\"id\":{id},\"type\":\"{tipo}\"}}}}"
    )
}

/// Protecciones de F1-6 y F1-13 que el E2E no ejerce, con un caso que se
/// pone rojo si se quitan: origen del check (G09), persona = `User` de la
/// lista y no `web-flow` (reglas 3, 4 y 6), contrato del firmante, la CI no
/// aprueba (G16), lectura de reglas con aviso de plan, y los bordes de
/// `estado-puertas` y `merge-pr`.
#[test]
fn protecciones_y_bordes() {
    let _serie = serie();
    let verdes = format!(
        "[{},{}]",
        run("verificacion", 15368, "completed", "\"success\""),
        run("carril", 15368, "completed", "\"neutral\"")
    );
    let modelo_ia = modelo(&[]);

    // G09: un `revision-ia` verde publicado por otra App no cuenta.
    let runs = format!(
        "[{},{},{}]",
        run("verificacion", 15368, "completed", "\"success\""),
        run("carril", 15368, "completed", "\"skipped\""),
        run("revision-ia", 55555, "completed", "\"success\"")
    );
    let aprobada = format!("[{}]", review("APPROVED", "carlos", PERSONA, "User"));
    let mock = puertas(&pr(12, false, "open"), &runs, &aprobada);
    assert_eq!(
        adaptador(&mock, &[Rol::Agente])
            .estado_puertas(Rol::Agente, 12, &modelo_ia)
            .linea(),
        "estado-puertas esperando pr=12 aprobaciones=1 ignoradas=0 falta=revision-ia"
    );
    // ... y uno de su App en rojo deja el check rojo.
    let runs = format!(
        "[{}]",
        run("revision-ia", 99001, "completed", "\"failure\"")
    );
    let mock = puertas(&pr(12, false, "open"), &runs, &aprobada);
    assert_eq!(
        adaptador(&mock, &[Rol::Agente])
            .estado_puertas(Rol::Agente, 12, &modelo_ia)
            .linea(),
        "estado-puertas rechazada pr=12 motivo=check-rojo checks=revision-ia"
    );

    // Reglas 3, 4 y 6: `web-flow` y un Bot no cuentan aunque esten en la
    // lista; un comentario posterior no retira una aprobacion.
    let reviews = format!(
        "[{},{},{},{}]",
        review("APPROVED", "web-flow", 19864447, "User"),
        review("APPROVED", "app[bot]", 2001, "Bot"),
        review("APPROVED", "carlos", PERSONA, "User"),
        review("COMMENTED", "carlos", PERSONA, "User")
    );
    let mock = puertas(&pr(12, false, "open"), &verdes, &reviews);
    let gh = con_personas(&mock, &[Rol::Agente], &[PERSONA, 19864447, 2001]);
    let sin_ia = ModeloPuertas {
        checks: vec![("verificacion".into(), 15368), ("carril".into(), 15368)],
        exigir_impuestas: Vec::new(),
    };
    assert_eq!(
        gh.estado_puertas(Rol::Agente, 12, &sin_ia).linea(),
        "estado-puertas ok pr=12 aprobaciones=1 ignoradas=2"
    );

    // Rama por detras de la base y con conflictos.
    for (estado, falta) in [("behind", "al-dia"), ("dirty", "sin-conflictos")] {
        let mock = puertas(&pr_con_estado(estado), &verdes, &aprobada);
        assert_eq!(
            adaptador(&mock, &[Rol::Agente])
                .estado_puertas(Rol::Agente, 12, &sin_ia)
                .linea(),
            format!("estado-puertas esperando pr=12 aprobaciones=1 ignoradas=0 falta={falta}")
        );
    }

    // PR cerrado sin mergear: estado-puertas y merge-pr lo dicen.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder(
        "GET",
        "/repos/o/r/pulls/12",
        Simulada::json(200, &pr(12, false, "closed")),
    );
    let gh = adaptador(&mock, &[Rol::Agente, Rol::Persona]);
    assert_eq!(
        gh.estado_puertas(Rol::Agente, 12, &sin_ia).linea(),
        "estado-puertas rechazada pr=12 motivo=pr-cerrado"
    );
    assert_eq!(
        gh.merge_pr(12, SHA).linea(),
        "merge-pr rechazada pr=12 motivo=pr-cerrado"
    );
    // sha incompleto: uso, sin llamar a la API.
    let antes = mock.recibidas().len();
    assert_eq!(
        gh.merge_pr(12, "abc").linea(),
        "merge-pr uso motivo=sha-invalido"
    );
    // MEN-2 de TASK-153: el sha en mayusculas tampoco vale (regla unica de
    // es_sha), antes de leer el head.
    assert_eq!(
        gh.merge_pr(12, &SHA.to_ascii_uppercase()).linea(),
        "merge-pr uso motivo=sha-invalido"
    );
    assert_eq!(mock.recibidas().len(), antes);
    // 4D-24: la entrada de abrir-pr y la rama de leer-puertas, uso sin llamar.
    for (rama, base, titulo, motivo) in [
        ("a..b", "develop", "t", "rama-invalida"),
        ("feature/x", "a..b", "t", "rama-invalida"),
        ("feature/x", "develop", "  ", "titulo-invalido"),
        ("feature/x", "develop", "a\tb", "titulo-invalido"),
    ] {
        assert_eq!(
            gh.abrir_pr(rama, base, titulo, "").linea(),
            format!("abrir-pr uso motivo={motivo}"),
            "{rama} {base} {titulo:?}"
        );
    }
    let i = gh
        .leer_puertas(Rol::Agente, "a..b")
        .expect_err("rama no valida");
    assert_eq!(i.linea(), "leer-puertas uso motivo=rama-invalida");
    assert_eq!(mock.recibidas().len(), antes);

    // Merge hecho cuya respuesta no trae sha: ok, sin inventar el commit.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder(
        "GET",
        "/repos/o/r/pulls/5",
        Simulada::json(200, &pr(5, false, "open")),
    );
    mock.responder(
        "PUT",
        "/repos/o/r/pulls/5/merge",
        Simulada::json(200, "{\"merged\":true,\"sha\":null}"),
    );
    assert_eq!(
        adaptador(&mock, &[Rol::Persona]).merge_pr(5, SHA).linea(),
        "merge-pr ok pr=5"
    );

    // G16: la CI no aprueba.
    for (puede, linea) in [
        (false, "leer-permisos-ci ok ci-aprueba=false permisos=read"),
        (
            true,
            "leer-permisos-ci rechazada motivo=ci-puede-aprobar permisos=read",
        ),
    ] {
        let mock = Mock::nuevo();
        persona_en(&mock, PERSONA);
        mock.responder(
            "GET",
            "/repos/o/r/actions/permissions/workflow",
            Simulada::json(
                200,
                &format!("{{\"default_workflow_permissions\":\"read\",\"can_approve_pull_request_reviews\":{puede}}}"),
            ),
        );
        assert_eq!(
            adaptador(&mock, &[Rol::Persona]).leer_permisos_ci().linea(),
            linea
        );
    }

    // Contrato del firmante (reglas 1 a 4).
    let commit = |verificado: bool, committer: &str| {
        format!(
            "{{\"commit\":{{\"verification\":{{\"verified\":{verificado},\"reason\":\"valid\"}}}},\"committer\":{committer}}}"
        )
    };
    let persona = "{\"login\":\"carlos\",\"id\":1001,\"type\":\"User\"}";
    let webflow = "{\"login\":\"web-flow\",\"id\":19864447,\"type\":\"User\"}";
    let bot = "{\"login\":\"app[bot]\",\"id\":2001,\"type\":\"Bot\"}";
    for (verificado, committer, cuenta) in [
        (true, persona, true),
        (false, persona, false),
        (true, webflow, false),
        (true, bot, false),
        (true, "null", false),
    ] {
        let mock = Mock::nuevo();
        mock.responder(
            "GET",
            &format!("/repos/o/r/commits/{SHA}"),
            Simulada::json(200, &commit(verificado, committer)),
        );
        let gh = con_personas(&mock, &[Rol::Agente], &[PERSONA, 19864447, 2001]);
        let f = gh.firma_commit(SHA).unwrap();
        assert_eq!(
            f.cuenta_como_aprobacion(&Personas::nuevas([PERSONA, 19864447, 2001])),
            cuenta,
            "{verificado} {committer}"
        );
    }

    // leer-puertas: con aviso de plan no hay reglas y no se sigue leyendo.
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/repos/o/r/rulesets",
        Simulada::json(403, "{\"message\":\"Upgrade to GitHub Pro or make this repository public to enable this feature.\"}"),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    let r = gh.leer_puertas(Rol::Agente, "develop").unwrap();
    assert!(!r.plan_da_reglas && r.rulesets.is_empty());
    assert_eq!(mock.recibidas().len(), 1);
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/repos/o/r/rulesets",
        Simulada::json(200, "[{\"id\":1,\"name\":\"taskcodetwo-develop\"}]"),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(200, "[{\"type\":\"pull_request\"}]"),
    );
    let gh = adaptador(&mock, &[Rol::Agente, Rol::Revisor]);
    let r = gh.leer_puertas(Rol::Agente, "develop").unwrap();
    assert_eq!(
        (r.plan_da_reglas, r.rulesets, r.reglas_rama),
        (
            true,
            vec!["taskcodetwo-develop".to_owned()],
            vec!["pull_request".to_owned()]
        )
    );
    // Con token de revisor: lo rechaza el rol, no la falta de token, y sin
    // llamar.
    let antes = mock.recibidas().len();
    assert_eq!(
        gh.leer_puertas(Rol::Revisor, "develop")
            .unwrap_err()
            .linea(),
        "leer-puertas rechazada motivo=identidad rol=revisor"
    );
    assert_eq!(mock.recibidas().len(), antes, "el revisor no llama");
    // 4D-22: leer-plan, igual.
    let i = gh
        .leer_plan(Rol::Revisor)
        .expect_err("el revisor no lee el plan");
    assert_eq!(
        i.linea(),
        "leer-plan rechazada motivo=identidad rol=revisor"
    );
    assert_eq!(mock.recibidas().len(), antes, "el revisor no llama");

    // Limite primario (con reinicio) y secundario (sin cabeceras).
    let reinicio = tc2::fecha::ahora() + 600;
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/user",
        Simulada::json(403, "{\"message\":\"API rate limit exceeded\"}")
            .con("x-ratelimit-remaining", "0")
            .con("x-ratelimit-reset", &reinicio.to_string()),
    );
    let i = adaptador(&mock, &[Rol::Agente])
        .identidad(Rol::Agente)
        .unwrap_err();
    let espera: u64 = i.valor("reintenta-en").unwrap().parse().unwrap();
    assert!((590..=600).contains(&espera), "{}", i.linea());
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/user",
        Simulada::json(
            403,
            "{\"message\":\"You have exceeded a secondary rate limit.\"}",
        ),
    );
    let i = adaptador(&mock, &[Rol::Agente])
        .identidad(Rol::Agente)
        .unwrap_err();
    assert_eq!(
        i.linea(),
        "identidad agotada motivo=limite-peticiones reintenta-en=60"
    );

    // Tope de paginas: una lista que no acaba no se evalua a medias.
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/repos/o/r/pulls/12",
        Simulada::json(200, &pr(12, false, "open")),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(200, "[]"),
    );
    mock.responder(
        "GET",
        &format!("/repos/o/r/commits/{SHA}/check-runs"),
        Simulada::json(200, "{\"check_runs\":[]}"),
    );
    mock.responder(
        "GET",
        "/repos/o/r/pulls/12/reviews",
        Simulada::json(200, "[]").con(
            "Link",
            &format!(
                "<{}/repos/o/r/pulls/12/reviews?page=2>; rel=\"next\"",
                mock.base()
            ),
        ),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    let i = gh.estado_puertas(Rol::Agente, 12, &sin_ia);
    assert_eq!(i.linea(), "estado-puertas error motivo=demasiadas-paginas");
    let paginas = gh
        .registro()
        .iter()
        .filter(|l| l.contains("/reviews"))
        .count();
    assert_eq!(paginas, 10);
}

/// A1-07: `leer-puertas` sigue `Link rel=next` en los rulesets. Con 100 que
/// no son de tc2 en la primera pagina y `taskcodetwo-develop` en la
/// segunda, lo devuelve; y en lote igual.
#[test]
fn leer_puertas_pagina_los_rulesets() {
    let _serie = serie();
    let mock = Mock::nuevo();
    let pagina1: Vec<String> = (1..=100)
        .map(|n| format!("{{\"id\":{n},\"name\":\"otro-{n}\"}}"))
        .collect();
    let siguiente = "/repos/o/r/rulesets?per_page=100&page=2";
    mock.responder(
        "GET",
        siguiente,
        Simulada::json(200, "[{\"id\":101,\"name\":\"taskcodetwo-develop\"}]"),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rulesets",
        Simulada::json(200, &format!("[{}]", pagina1.join(","))).con(
            "link",
            &format!("<{}{siguiente}>; rel=\"next\"", mock.base()),
        ),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(200, "[{\"type\":\"pull_request\"}]"),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    let r = gh.leer_puertas(Rol::Agente, "develop").unwrap();
    assert_eq!(r.rulesets.len(), 101);
    assert!(
        r.rulesets.iter().any(|n| n == "taskcodetwo-develop"),
        "{:?}",
        r.rulesets
    );
    let lote = gh.leer_puertas_de(Rol::Agente, &["develop"], "");
    assert!(
        lote[0]
            .as_ref()
            .is_ok_and(|r| r.rulesets.iter().any(|n| n == "taskcodetwo-develop"))
    );
}

/// TASK-118: `aplicar-puertas` en el adaptador. Un 422 al crear es «otro
/// llego antes» (se relee y cuenta como existente), un fallo a mitad corta
/// con `aplicadas=` y `faltan=`, y repetirla converge sin reescribir lo ya
/// creado. Sin rulesets en el plan, `rechazada motivo=plan` sin escribir.
#[test]
fn aplicar_puertas_carrera_corte_y_plan() {
    use tc2::plataforma::Proveedor;
    use tc2::plataforma::puertas::{modelo as puertas, origenes};
    let _serie = serie();
    let o = origenes(Proveedor::GitHub, Some(99001)).unwrap();
    let checks = r#"{"total_count":3,"check_runs":[
        {"name":"verificacion","status":"completed","conclusion":"success","app":{"id":15368}},
        {"name":"carril","status":"completed","conclusion":"success","app":{"id":15368}},
        {"name":"revision-ia","status":"completed","conclusion":"success","app":{"id":99001}}]}"#;
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    cabeza_develop(&mock, SHA, &[]);
    mock.responder(
        "GET",
        &format!("/repos/o/r/commits/{SHA}/check-runs"),
        Simulada::json(200, checks),
    );
    // Lectura previa (vacia) y la relectura tras el 422 (otro creo develop).
    mock.responder("GET", "/repos/o/r/rulesets", Simulada::json(200, "[]"));
    mock.responder(
        "GET",
        "/repos/o/r/rulesets",
        Simulada::json(200, r#"[{"id":1,"name":"taskcodetwo-develop"}]"#),
    );
    for estado in [422, 201, 500] {
        mock.responder(
            "POST",
            "/repos/o/r/rulesets",
            Simulada::json(estado, r#"{"message":"x"}"#),
        );
    }
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.aplicar_puertas(&puertas(), &o);
    assert_eq!(
        i.linea(),
        "aplicar-puertas error motivo=http estado=500 aplicadas=taskcodetwo-main faltan=taskcodetwo-ramas-de-tarea,taskcodetwo-tareas,taskcodetwo-tags-version"
    );
    assert!(i.diagnostico.is_some());

    // Repetirla: lo creado sale como existente y solo se crea lo que falta.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    cabeza_develop(&mock, SHA, &[]);
    mock.responder(
        "GET",
        &format!("/repos/o/r/commits/{SHA}/check-runs"),
        Simulada::json(200, checks),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rulesets",
        Simulada::json(
            200,
            r#"[{"id":1,"name":"taskcodetwo-develop"},{"id":2,"name":"taskcodetwo-main"}]"#,
        ),
    );
    mock.responder("POST", "/repos/o/r/rulesets", Simulada::json(201, "{}"));
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.aplicar_puertas(&puertas(), &o);
    assert_eq!(
        i.linea(),
        "aplicar-puertas ok aplicadas=taskcodetwo-ramas-de-tarea,taskcodetwo-tareas,taskcodetwo-tags-version existentes=taskcodetwo-develop,taskcodetwo-main"
    );
    let escrituras: Vec<String> = gh
        .registro()
        .into_iter()
        .filter(|l| !l.starts_with("GET "))
        .collect();
    assert_eq!(escrituras, vec!["POST /repos/o/r/rulesets".to_owned(); 3]);

    // Sin rulesets en el plan: rechazada antes de escribir.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder(
        "GET",
        "/repos/o/r/rulesets",
        Simulada::json(403, r#"{"message":"Upgrade to GitHub Pro or make this repository public to enable this feature."}"#),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.aplicar_puertas(&puertas(), &o);
    assert_eq!(i.linea(), "aplicar-puertas rechazada motivo=plan");
    assert!(gh.registro().iter().all(|l| l.starts_with("GET ")));
}

/// Un aceptado como lo deja `tc2 hallazgos veredicto` en `raw_details`.
fn crudo(id: &str) -> String {
    serde_json::json!({
        "revisora": "rev:a",
        "hallazgo": {
            "id": id, "severidad": "IMPORTANTE", "clase": "contrato",
            "fichero": "src/a.rs", "linea": 3, "descripcion": "d",
            "evidencia": {"tipo": "borde", "entrada": "x", "esperado": "1", "obtenido": "2"}
        }
    })
    .to_string()
}

fn anotacion(raw: &str) -> String {
    serde_json::json!({"path": "src/a.rs", "start_line": 3, "raw_details": raw}).to_string()
}

/// F6-5, `leer-revision` (TASK-051): el check `revision-ia` de su origen
/// (no el de otra App con el mismo nombre), sus anotaciones en dos paginas,
/// un `raw_details` que no es un aceptado falla cerrado, un check sin
/// terminar espera, y GitLab no lo soporta.
#[test]
fn leer_revision_filtra_por_origen_y_pagina() {
    let _serie = serie();
    let runs = format!(
        "[{},{},{}]",
        "{\"id\":4,\"name\":\"revision-ia\",\"app\":{\"id\":1},\"status\":\"completed\",\"conclusion\":\"success\",\"output\":{\"title\":\"impostor\",\"summary\":\"x\"}}",
        "{\"id\":5,\"name\":\"revision-ia\",\"app\":{\"id\":99001},\"status\":\"completed\",\"conclusion\":\"failure\",\"output\":{\"title\":\"revision-ia: rojo (criticos=0 importantes=2 menores=0)\",\"summary\":\"resumen\"}}",
        run("verificacion", 15368, "completed", "\"success\""),
    );
    let mock = puertas(&pr(12, false, "open"), &runs, "[]");
    let base = mock.base();
    mock.responder(
        "GET",
        "/repos/o/r/check-runs/5/annotations?per_page=100",
        Simulada::json(200, &format!("[{}]", anotacion(&crudo("I1")))).con(
            "Link",
            &format!(
                "<{base}/repos/o/r/check-runs/5/annotations?per_page=100&page=2>; rel=\"next\""
            ),
        ),
    );
    mock.responder(
        "GET",
        "/repos/o/r/check-runs/5/annotations?per_page=100&page=2",
        Simulada::json(200, &format!("[{}]", anotacion(&crudo("I2")))),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    let r = gh
        .leer_revision(Rol::Agente, 12, 99001)
        .unwrap_or_else(|i| panic!("{}", i.linea()));
    assert_eq!(r.sha, SHA);
    assert_eq!(r.conclusion, "failure");
    assert_eq!(
        r.titulo,
        "revision-ia: rojo (criticos=0 importantes=2 menores=0)"
    );
    assert_eq!(r.resumen, "resumen");
    let ids: Vec<&str> = r.aceptados.iter().map(|a| a.hallazgo.id.as_str()).collect();
    assert_eq!(ids, ["I1", "I2"]);
    assert_eq!(r.aceptados[0].revisora, "rev:a");
    // Nunca las anotaciones del impostor.
    assert!(
        !mock
            .recibidas()
            .iter()
            .any(|q| q.linea.contains("check-runs/4/")),
        "{:?}",
        mock.recibidas()
    );
    // El revisor no lee con este puerto.
    let i = gh.leer_revision(Rol::Revisor, 12, 99001).unwrap_err();
    assert_eq!(
        i.linea(),
        "leer-revision rechazada motivo=identidad rol=revisor"
    );

    // Un raw_details con una clave de mas, o sin raw_details: respuesta
    // invalida.
    for malo in [
        anotacion(&crudo("I3").replace("\"revisora\"", "\"x\":1,\"revisora\"")),
        "{\"path\":\"src/a.rs\"}".to_owned(),
    ] {
        let mock = puertas(&pr(12, false, "open"), &runs, "[]");
        mock.responder(
            "GET",
            "/repos/o/r/check-runs/5/annotations",
            Simulada::json(200, &format!("[{malo}]")),
        );
        let gh = adaptador(&mock, &[Rol::Agente]);
        let i = gh.leer_revision(Rol::Agente, 12, 99001).unwrap_err();
        assert_eq!(
            i.linea(),
            "leer-revision error motivo=respuesta-invalida",
            "{malo}"
        );
        let d = i.diagnostico_en(tc2::i18n::Idioma::Es).unwrap_or_default();
        assert!(d.contains("raw_details"), "{d}");
    }

    // Sin terminar (o de otro origen): esperando, con que hacer.
    let pendiente = runs.replacen(
        "\"status\":\"completed\",\"conclusion\":\"failure\"",
        "\"status\":\"in_progress\",\"conclusion\":null",
        1,
    );
    assert_ne!(pendiente, runs);
    let mock = puertas(&pr(12, false, "open"), &pendiente, "[]");
    let gh = adaptador(&mock, &[Rol::Agente]);
    let i = gh.leer_revision(Rol::Agente, 12, 99001).unwrap_err();
    assert_eq!(i.linea(), "leer-revision esperando pr=12 motivo=sin-check");
    let d = i.diagnostico_en(tc2::i18n::Idioma::Es).unwrap_or_default();
    assert!(d.contains("tc2 review") && d.contains("aaaaaaa"), "{d}");
    let mock = puertas(&pr(12, false, "open"), &runs, "[]");
    let gh = adaptador(&mock, &[Rol::Agente]);
    let i = gh.leer_revision(Rol::Agente, 12, 424242).unwrap_err();
    assert_eq!(i.linea(), "leer-revision esperando pr=12 motivo=sin-check");

    // GitLab no tiene revision en CI: no soportada.
    let gl = adaptadores::gitlab(&mock.base(), TOKEN, &[Rol::Agente], Personas::default());
    let i = gl.leer_revision(Rol::Agente, 12, 99001).unwrap_err();
    assert_eq!(i.linea(), "leer-revision rechazada motivo=no-soportada");
}

/// Criterio 2 de TASK-086 (`integrar-en-lote`, ADR F1-16 decision 5): con
/// el agente, solo un PR contra `lote/*` (contra `develop`, `rechazada` sin
/// PUT), con el sha revisado (otro head, `head-cambiado` sin PUT) y el
/// trailer `Tarea:` en el mensaje del merge.
#[test]
fn integrar_en_lote_solo_contra_lote_y_con_sha() {
    let _serie = serie();
    let al_lote = pr(5, false, "open").replace("\"ref\":\"develop\"", "\"ref\":\"lote/noche\"");
    let puts = |m: &Mock| {
        m.recibidas()
            .iter()
            .filter(|r| r.linea.starts_with("PUT"))
            .count()
    };
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/repos/o/r/pulls/5",
        Simulada::json(200, &pr(5, false, "open")),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    assert_eq!(
        gh.integrar_en_lote(5, SHA, "TASK-001", "lote/noche")
            .linea(),
        "integrar-en-lote rechazada pr=5 base=develop motivo=base-no-es-lote"
    );
    assert_eq!(puts(&mock), 0);
    assert_eq!(
        gh.integrar_en_lote(5, "abc", "TASK-001", "lote/noche")
            .linea(),
        "integrar-en-lote uso motivo=sha-invalido"
    );
    let mock = Mock::nuevo();
    mock.responder("GET", "/repos/o/r/pulls/5", Simulada::json(200, &al_lote));
    mock.responder(
        "PUT",
        "/repos/o/r/pulls/5/merge",
        Simulada::json(
            200,
            &format!("{{\"merged\":true,\"sha\":\"{}\"}}", "b".repeat(40)),
        ),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    assert_eq!(
        gh.integrar_en_lote(5, &"c".repeat(40), "TASK-001", "lote/noche")
            .linea(),
        "integrar-en-lote rechazada pr=5 motivo=head-cambiado"
    );
    assert_eq!(puts(&mock), 0);
    assert_eq!(
        gh.integrar_en_lote(5, SHA, "TASK-001", "lote/noche")
            .linea(),
        "integrar-en-lote ok pr=5 commit=bbbbbbbbbbbb"
    );
    let put = mock
        .recibidas()
        .into_iter()
        .find(|r| r.linea.starts_with("PUT"))
        .unwrap();
    let cuerpo: serde_json::Value = serde_json::from_str(&put.cuerpo).unwrap();
    assert_eq!(
        (cuerpo["sha"].as_str(), cuerpo["commit_message"].as_str()),
        (Some(SHA), Some("Tarea: TASK-001"))
    );
    // Con el token del agente: ni `GET /user` de la persona.
    assert!(!mock.recibidas().iter().any(|r| r.linea == "GET /user"));
}

/// MEN-2 de TASK-086 (Parte a de TASK-087a): la base del PR tiene que ser
/// exactamente la `lote/<nombre>` de su lote; contra `lote/otro`,
/// `rechazada` sin PUT. Una base pedida que no es `lote/<nombre>` es de uso
/// y no llama.
#[test]
fn integrar_en_lote_solo_contra_su_lote() {
    let _serie = serie();
    let al_otro = pr(5, false, "open").replace("\"ref\":\"develop\"", "\"ref\":\"lote/otro\"");
    let mock = Mock::nuevo();
    mock.responder("GET", "/repos/o/r/pulls/5", Simulada::json(200, &al_otro));
    let gh = adaptador(&mock, &[Rol::Agente]);
    assert_eq!(
        gh.integrar_en_lote(5, SHA, "TASK-001", "lote/noche")
            .linea(),
        "integrar-en-lote rechazada pr=5 base=lote/otro motivo=base-no-es-lote"
    );
    assert!(!mock.recibidas().iter().any(|r| r.linea.starts_with("PUT")));
    let antes = mock.recibidas().len();
    assert_eq!(
        gh.integrar_en_lote(5, SHA, "TASK-001", "develop").linea(),
        "integrar-en-lote uso motivo=base-invalida"
    );
    assert_eq!(mock.recibidas().len(), antes);
}

/// TASK-058c: `verificacion_de_rama` lee summaries verdes de `verificacion`
/// (app Actions) en todos los commits del PR (`state=all`); un `revision-ia`
/// y un check rojo no entran. Mutacion: filtrar por `revision-ia` o solo el
/// check mas nuevo del PR.
#[test]
fn github_lee_el_resumen_de_verificacion() {
    let _serie = serie();
    let sha2 = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let linea = |origen: &str, estado: &str| {
        format!(
            "arbol=abc123 perfil=rapida runner=ubuntu-latest clave=k local=h origen={origen} {estado}"
        )
    };
    let check = |id: u64, nombre: &str, app: u64, conclusion: &str, summary: &str| {
        format!(
            "{{\"id\":{id},\"name\":\"{nombre}\",\"app\":{{\"id\":{app}}},\"status\":\"completed\",\"conclusion\":\"{conclusion}\",\"head_sha\":\"{SHA}\",\"output\":{{\"title\":\"t\",\"summary\":\"{summary}\"}}}}"
        )
    };
    let prs = format!(
        "[{{\"number\":7,\"draft\":false,\"head\":{{\"ref\":\"feature/x\",\"sha\":\"{SHA}\",\"repo\":{{\"id\":1}}}},\"base\":{{\"ref\":\"develop\",\"sha\":\"{SHA}\",\"repo\":{{\"id\":1}}}}}}]"
    );
    let commits = format!("[{{\"sha\":\"{SHA}\"}},{{\"sha\":\"{sha2}\"}}]");
    let runs1 = format!(
        "{{\"check_runs\":[{},{},{}]}}",
        check(
            1,
            "verificacion",
            15368,
            "success",
            &linea(SHA, "ejecutada")
        ),
        check(2, "revision-ia", 99001, "success", "no cuenta"),
        check(
            3,
            "verificacion",
            15368,
            "failure",
            &linea(SHA, "ejecutada")
        ),
    );
    let runs2 = format!(
        "{{\"check_runs\":[{}]}}",
        check(
            4,
            "verificacion",
            15368,
            "success",
            &linea(sha2, "ejecutada")
        )
    );
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/repos/o/r/pulls?head=o%3Afeature%2Fx&state=all&per_page=100",
        Simulada::json(200, &prs),
    );
    mock.responder(
        "GET",
        "/repos/o/r/pulls/7/commits?per_page=100",
        Simulada::json(200, &commits),
    );
    mock.responder(
        "GET",
        &format!("/repos/o/r/commits/{SHA}/check-runs?per_page=100"),
        Simulada::json(200, &runs1),
    );
    mock.responder(
        "GET",
        &format!("/repos/o/r/commits/{sha2}/check-runs?per_page=100"),
        Simulada::json(200, &runs2),
    );
    let gh = adaptador(&mock, &[Rol::Agente]);
    let (pr, resumenes) = gh
        .verificacion_de_rama(Rol::Agente, "feature/x")
        .unwrap_or_else(|i| panic!("{}", i.linea()))
        .expect("con PR");
    assert_eq!(pr, 7);
    assert_eq!(resumenes.len(), 2, "{resumenes:?}");
    assert!(resumenes.iter().all(|s| s.contains("ejecutada")));
    assert!(!resumenes.iter().any(|s| s.contains("no cuenta")));

    let gl = adaptadores::gitlab(&mock.base(), TOKEN, &[Rol::Agente], Personas::default());
    let i = gl
        .verificacion_de_rama(Rol::Agente, "feature/x")
        .unwrap_err();
    assert_eq!(
        i.linea(),
        "verificacion-de-rama rechazada motivo=no-soportada"
    );
}

/// Un PR de la lista `PrsDeCabeza` de `feature/x` (TASK-209d): contra
/// `base`, con la cabeza en el repo `repo` (el propio es el 1), mergeado o
/// no y con su `merge_commit_sha` (GitHub lo da tambien en los abiertos y
/// cerrados sin merge: el del merge de prueba).
fn pr_de_cabeza(numero: u64, base: &str, repo: u64, mergeado: bool, merge: &str) -> String {
    let merged_at = if mergeado {
        "\"2026-12-17T10:00:00Z\""
    } else {
        "null"
    };
    format!(
        "{{\"number\":{numero},\"draft\":false,\"merged_at\":{merged_at},\"merge_commit_sha\":\"{merge}\",\"head\":{{\"ref\":\"feature/x\",\"sha\":\"{SHA}\",\"repo\":{{\"id\":{repo}}}}},\"base\":{{\"ref\":\"{base}\",\"sha\":\"{SHA}\",\"repo\":{{\"id\":1}}}}}}"
    )
}

/// Un mock con `prs` como lista de PR de `feature/x` en cualquier estado.
fn con_prs_de_cabeza(prs: &[String]) -> Mock {
    let mock = Mock::nuevo();
    mock.responder(
        "GET",
        "/repos/o/r/pulls?head=o%3Afeature%2Fx&state=all&per_page=100",
        Simulada::json(200, &format!("[{}]", prs.join(","))),
    );
    mock
}

/// TASK-209d, `pr-mergeado`: de los PR de la rama, solo el mergeado, contra
/// la misma base, del propio repo y con ese commit de merge; ninguno,
/// `sin-pr-mergeado`; dos, `pr-mergeado-ambiguo`. El revisor no lo lee y
/// GitLab no lo soporta (sin pedir nada). Mutacion: quitar el filtro de
/// mergeado (el cerrado sin merge con el mismo `merge_commit_sha` casa y
/// sale ambiguo).
#[test]
fn pr_mergeado_filtra_mergeado_base_repo_y_merge() {
    let _serie = serie();
    let merge = "m".repeat(40);
    let otro = "n".repeat(40);
    let validos = |n: u64| pr_de_cabeza(n, "develop", 1, true, &merge);
    let lista = [
        pr_de_cabeza(1, "develop", 1, false, &merge),
        pr_de_cabeza(2, "main", 1, true, &merge),
        pr_de_cabeza(3, "develop", 2, true, &merge),
        pr_de_cabeza(4, "develop", 1, true, &otro),
        validos(5),
    ];
    let mock = con_prs_de_cabeza(&lista);
    let gh = adaptador(&mock, &[Rol::Persona]);
    let n = gh
        .pr_mergeado(Rol::Persona, "feature/x", "develop", &merge)
        .unwrap_or_else(|i| panic!("{}", i.linea()));
    assert_eq!(n, 5);
    let i = gh
        .pr_mergeado(Rol::Revisor, "feature/x", "develop", &merge)
        .unwrap_err();
    assert_eq!(
        i.linea(),
        "pr-mergeado rechazada motivo=identidad rol=revisor"
    );

    let mock = con_prs_de_cabeza(&lista[..4]);
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh
        .pr_mergeado(Rol::Persona, "feature/x", "develop", &merge)
        .unwrap_err();
    assert_eq!(i.linea(), "pr-mergeado rechazada motivo=sin-pr-mergeado");
    let d = i.diagnostico_en(tc2::i18n::Idioma::Es).unwrap_or_default();
    assert!(d.contains("feature/x") && d.contains("mmmmmmm"), "{d}");

    let mock = con_prs_de_cabeza(&[validos(5), validos(6)]);
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh
        .pr_mergeado(Rol::Persona, "feature/x", "develop", &merge)
        .unwrap_err();
    assert_eq!(
        i.linea(),
        "pr-mergeado rechazada motivo=pr-mergeado-ambiguo prs=5,6"
    );

    let mock = Mock::nuevo();
    let gl = adaptadores::gitlab(&mock.base(), TOKEN, &[Rol::Persona], Personas::default());
    let i = gl
        .pr_mergeado(Rol::Persona, "feature/x", "develop", &merge)
        .unwrap_err();
    assert_eq!(i.linea(), "pr-mergeado rechazada motivo=no-soportada");
    assert!(mock.recibidas().is_empty(), "{:?}", mock.recibidas());
}

/// F8-4, criterio 2 de TASK-061a: el adaptador GitHub crea el espejo con el
/// token de la persona (ni un PR ni un issue de alguien de fuera de la lista
/// cuentan, aunque lleven la marca), no escribe si el cuerpo es el mismo y
/// reescribe el mismo issue con `PATCH` si cambia. El token no sale nunca.
#[test]
fn espejo_tablero_github_contra_mock() {
    let _serie = serie();
    let marca = tc2::plataforma::MARCA_ESPEJO;
    let v1 = format!("{marca}\nTASK-001 en-curso");
    let v2 = format!("{marca}\nTASK-001 en-revision");
    let falsos = [issue(3, PERSONA, &v1, true), issue(7, 4242, &v1, false)];

    // Sin espejo propio: lo crea.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    issues_en(&mock, &falsos);
    mock.responder(
        "POST",
        "/repos/o/r/issues",
        Simulada::json(201, "{\"number\":41}"),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.espejo_tablero("Tablero de TaskCode", &v1);
    assert_eq!(i.linea(), "espejo-tablero ok issue=41");
    let rec = mock.recibidas();
    let lineas: Vec<&str> = rec.iter().map(|r| r.linea.as_str()).collect();
    assert_eq!(
        lineas,
        [
            "GET /user",
            "GET /repos/o/r/issues?state=open&per_page=100",
            "POST /repos/o/r/issues"
        ]
    );
    let post: serde_json::Value = serde_json::from_str(&rec[2].cuerpo).unwrap();
    assert_eq!(post["title"], "Tablero de TaskCode");
    assert_eq!(post["body"], v1.as_str());
    assert!(
        rec.iter()
            .all(|r| r.autorizacion.as_deref() == Some(&*format!("Bearer {TOKEN}")))
    );

    // El mismo cuerpo: sin escribir.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    issues_en(&mock, &[falsos[0].clone(), issue(41, PERSONA, &v1, false)]);
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert_eq!(
        gh.espejo_tablero("Tablero de TaskCode", &v1).linea(),
        "espejo-tablero sin-cambios issue=41"
    );
    assert_eq!(mock.recibidas().len(), 2, "solo /user y la lista");

    // Cuerpo distinto: PATCH del mismo; si la plataforma lo niega, el error
    // traducido, sin el token.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    issues_en(&mock, &[issue(41, PERSONA, &v1, false)]);
    mock.responder("PATCH", "/repos/o/r/issues/41", Simulada::json(200, "{}"));
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert_eq!(
        gh.espejo_tablero("Tablero de TaskCode", &v2).linea(),
        "espejo-tablero ok issue=41 actualizado=si"
    );
    let rec = mock.recibidas();
    assert_eq!(rec[2].linea, "PATCH /repos/o/r/issues/41");
    let patch: serde_json::Value = serde_json::from_str(&rec[2].cuerpo).unwrap();
    assert_eq!(patch, serde_json::json!({"body": v2}));

    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    issues_en(&mock, &[issue(41, PERSONA, &v1, false)]);
    mock.responder(
        "PATCH",
        "/repos/o/r/issues/41",
        Simulada::json(
            403,
            "{\"message\":\"Resource not accessible by personal access token\"}",
        ),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.espejo_tablero("Tablero de TaskCode", &v2);
    assert!(
        i.linea().starts_with("espejo-tablero denegada"),
        "{}",
        i.linea()
    );
    for json in [false, true] {
        let s = i.salida(json);
        assert!(!s.stdout.contains(TOKEN) && !s.stderr.contains(TOKEN));
    }
}

/// F8-4, criterio 2 de TASK-061a: sin token de persona (solo el del
/// agente) no hay ninguna peticion, y una entrada mala tampoco llama.
#[test]
fn espejo_tablero_sin_persona_no_llama() {
    let _serie = serie();
    let mock = Mock::nuevo();
    let gh = adaptador(&mock, &[Rol::Agente]);
    let cuerpo = format!("{}\nx", tc2::plataforma::MARCA_ESPEJO);
    assert_eq!(
        gh.espejo_tablero("Tablero de TaskCode", &cuerpo).linea(),
        "espejo-tablero rechazada motivo=identidad falta=persona"
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert_eq!(
        gh.espejo_tablero("Tablero de TaskCode", "sin marca")
            .linea(),
        "espejo-tablero uso motivo=cuerpo-sin-marca"
    );
    assert!(mock.recibidas().is_empty(), "sin persona no hay peticion");
}

/// MENORES de la ronda 1 de TASK-061a: el espejo propio en la pagina 2 se
/// encuentra (sin crear otro), un issue con `user: null` no cuenta, y un
/// 403 al leer o al crear sale traducido, sin el token.
#[test]
fn espejo_tablero_pagina_y_errores() {
    let _serie = serie();
    let marca = tc2::plataforma::MARCA_ESPEJO;
    let v1 = format!("{marca}\nTASK-001 en-curso");
    let mut sin_autor = issue(2, PERSONA, &v1, false);
    sin_autor["user"] = serde_json::Value::Null;

    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    let base = mock.base();
    mock.responder(
        "GET",
        "/repos/o/r/issues?state=open&per_page=100",
        Simulada::json(200, &serde_json::json!([sin_autor]).to_string()).con(
            "Link",
            &format!("<{base}/repos/o/r/issues?state=open&per_page=100&page=2>; rel=\"next\""),
        ),
    );
    mock.responder(
        "GET",
        "/repos/o/r/issues?state=open&per_page=100&page=2",
        Simulada::json(
            200,
            &serde_json::json!([issue(41, PERSONA, &v1, false)]).to_string(),
        ),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert_eq!(
        gh.espejo_tablero("Tablero de TaskCode", &v1).linea(),
        "espejo-tablero sin-cambios issue=41"
    );
    assert_eq!(mock.recibidas().len(), 3, "/user y las dos paginas");

    let denegado = "{\"message\":\"Resource not accessible by personal access token\"}";
    for (metodo, faltan_issues) in [("GET", false), ("POST", true)] {
        let mock = Mock::nuevo();
        persona_en(&mock, PERSONA);
        if faltan_issues {
            issues_en(&mock, &[sin_autor.clone()]);
        }
        mock.responder(metodo, "/repos/o/r/issues", Simulada::json(403, denegado));
        let gh = adaptador(&mock, &[Rol::Persona]);
        let i = gh.espejo_tablero("Tablero de TaskCode", &v1);
        assert!(
            i.linea().starts_with("espejo-tablero denegada"),
            "{metodo}: {}",
            i.linea()
        );
        let s = i.salida(true);
        assert!(!s.stdout.contains(TOKEN) && !s.stderr.contains(TOKEN));
        let permiso = if faltan_issues {
            "issues:write"
        } else {
            "issues:read"
        };
        assert!(
            s.stdout.contains(permiso) || s.stderr.contains(permiso),
            "{metodo}: {}{}",
            s.stdout,
            s.stderr
        );
    }
}

/// Las reglas de `develop` con la merge queue (TASK-173) y el PR 5 abierto.
fn mock_con_cola() -> Mock {
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder(
        "GET",
        "/repos/o/r/pulls/5",
        Simulada::json(200, &pr(5, false, "open")),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(200, r#"[{"type":"pull_request"},{"type":"merge_queue"}]"#),
    );
    mock
}

fn graphql_recibidas(mock: &Mock) -> Vec<serde_json::Value> {
    mock.recibidas()
        .into_iter()
        .filter(|r| r.linea == "POST /graphql")
        .map(|r| serde_json::from_str(&r.cuerpo).unwrap())
        .collect()
}

/// C1 de TASK-173: con la merge queue en la base, `merge-pr` lee el PR por
/// GraphQL y lo encola con el head evaluado, sin `PUT .../merge`; ya en la
/// cola no lo vuelve a encolar; los `errors` de GraphQL dan
/// `cola-rechazada`.
#[test]
fn con_merge_queue_encola_en_vez_de_mergear() {
    let mock = mock_con_cola();
    mock.responder(
        "POST",
        "/graphql",
        Simulada::json(
            200,
            r#"{"data":{"repository":{"pullRequest":{"id":"PR_kw5","isInMergeQueue":false,"mergeQueueEntry":null}}}}"#,
        ),
    );
    mock.responder(
        "POST",
        "/graphql",
        Simulada::json(
            200,
            r#"{"data":{"enqueuePullRequest":{"mergeQueueEntry":{"position":2}}}}"#,
        ),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert_eq!(
        gh.merge_pr(5, SHA).linea(),
        "merge-pr esperando pr=5 motivo=en-cola posicion=2"
    );
    assert!(!mock.recibidas().iter().any(|r| r.linea.starts_with("PUT")));
    let g = graphql_recibidas(&mock);
    assert_eq!(g.len(), 2);
    assert_eq!(
        (
            g[0]["variables"]["dueno"].as_str(),
            g[0]["variables"]["numero"].as_u64()
        ),
        (Some("o"), Some(5))
    );
    assert!(
        g[1]["query"]
            .as_str()
            .unwrap()
            .contains("enqueuePullRequest")
    );
    assert_eq!(
        (
            g[1]["variables"]["id"].as_str(),
            g[1]["variables"]["sha"].as_str()
        ),
        (Some("PR_kw5"), Some(SHA))
    );

    // Ya en la cola: esperando sin mutacion.
    let mock = mock_con_cola();
    mock.responder(
        "POST",
        "/graphql",
        Simulada::json(
            200,
            r#"{"data":{"repository":{"pullRequest":{"id":"PR_kw5","isInMergeQueue":true,"mergeQueueEntry":{"position":1}}}}}"#,
        ),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert_eq!(
        gh.merge_pr(5, SHA).linea(),
        "merge-pr esperando pr=5 motivo=en-cola posicion=1"
    );
    assert_eq!(graphql_recibidas(&mock).len(), 1);

    // GraphQL con errors (y datos parciales, como suele): rechazada sin
    // copiar el texto externo.
    let mock = mock_con_cola();
    mock.responder(
        "POST",
        "/graphql",
        Simulada::json(
            200,
            r#"{"data":{"repository":{"pullRequest":null}},"errors":[{"message":"secreto externo"}]}"#,
        ),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.merge_pr(5, SHA);
    assert_eq!(i.linea(), "merge-pr rechazada pr=5 motivo=cola-rechazada");
    assert!(!format!("{i:?}").contains("secreto externo"));
}

/// C2 de TASK-173: sin `merge_queue` entre las reglas de la base (o sin
/// reglas que leer, 404), `merge-pr` mergea por la API como hasta ahora y no
/// llama a GraphQL.
#[test]
fn sin_merge_queue_mergea_por_la_api() {
    for reglas in [Some(r#"[{"type":"pull_request"}]"#), None] {
        let mock = Mock::nuevo();
        persona_en(&mock, PERSONA);
        mock.responder(
            "GET",
            "/repos/o/r/pulls/5",
            Simulada::json(200, &pr(5, false, "open")),
        );
        if let Some(r) = reglas {
            mock.responder(
                "GET",
                "/repos/o/r/rules/branches/develop",
                Simulada::json(200, r),
            );
        }
        mock.responder(
            "PUT",
            "/repos/o/r/pulls/5/merge",
            Simulada::json(
                200,
                &format!("{{\"merged\":true,\"sha\":\"{}\"}}", "b".repeat(40)),
            ),
        );
        let gh = adaptador(&mock, &[Rol::Persona]);
        assert_eq!(
            gh.merge_pr(5, SHA).linea(),
            "merge-pr ok pr=5 commit=bbbbbbbbbbbb",
            "{reglas:?}"
        );
        assert!(graphql_recibidas(&mock).is_empty(), "{reglas:?}");
        assert!(
            mock.recibidas()
                .iter()
                .any(|r| r.linea == "GET /repos/o/r/rules/branches/develop"),
            "{reglas:?}"
        );
    }
}

/// MEN-2 de la ronda 1 de TASK-173: las ramas de la cola que no ejercian
/// los otros tests. Un lote no mira la cola (sigue con su `PUT`); el aviso
/// de plan en las reglas es «sin cola»; otro 403 en las reglas, o un fallo
/// HTTP de GraphQL, no mergea ni encola; `pullRequest` nulo sin `errors`
/// es una respuesta invalida.
#[test]
fn cola_ramas_de_lote_plan_y_fallos() {
    use tc2::contrato::Resultado;
    let _serie = serie();
    let merge_ok = || {
        Simulada::json(
            200,
            &format!("{{\"merged\":true,\"sha\":\"{}\"}}", "b".repeat(40)),
        )
    };
    let llamadas = |m: &Mock, p: &str| {
        m.recibidas()
            .iter()
            .filter(|r| r.linea.starts_with(p))
            .count()
    };

    // Lote: aunque su base tuviera cola, PUT y sin GraphQL.
    let mock = Mock::nuevo();
    let al_lote = pr(5, false, "open").replace("\"ref\":\"develop\"", "\"ref\":\"lote/noche\"");
    mock.responder("GET", "/repos/o/r/pulls/5", Simulada::json(200, &al_lote));
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/lote/noche",
        Simulada::json(200, r#"[{"type":"merge_queue"}]"#),
    );
    mock.responder("PUT", "/repos/o/r/pulls/5/merge", merge_ok());
    let gh = adaptador(&mock, &[Rol::Agente]);
    let i = gh.integrar_en_lote(5, SHA, "TASK-001", "lote/noche");
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(
        (llamadas(&mock, "PUT"), llamadas(&mock, "POST /graphql")),
        (1, 0)
    );

    // Aviso de plan en las reglas: sin cola, PUT.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder(
        "GET",
        "/repos/o/r/pulls/5",
        Simulada::json(200, &pr(5, false, "open")),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(403, r#"{"message":"Upgrade to GitHub Pro or make this repository public to enable this feature."}"#),
    );
    mock.responder("PUT", "/repos/o/r/pulls/5/merge", merge_ok());
    let gh = adaptador(&mock, &[Rol::Persona]);
    assert_eq!(gh.merge_pr(5, SHA).resultado, Resultado::Ok);

    // Otro 403 en las reglas: ni PUT ni GraphQL.
    let mock = Mock::nuevo();
    persona_en(&mock, PERSONA);
    mock.responder(
        "GET",
        "/repos/o/r/pulls/5",
        Simulada::json(200, &pr(5, false, "open")),
    );
    mock.responder(
        "GET",
        "/repos/o/r/rules/branches/develop",
        Simulada::json(
            403,
            r#"{"message":"Resource not accessible by integration"}"#,
        ),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.merge_pr(5, SHA);
    assert_eq!(i.resultado, Resultado::Denegada, "{}", i.linea());
    assert_eq!(
        (llamadas(&mock, "PUT"), llamadas(&mock, "POST /graphql")),
        (0, 0)
    );

    // GraphQL con 401: denegada con el PR, sin PUT.
    let mock = mock_con_cola();
    mock.responder(
        "POST",
        "/graphql",
        Simulada::json(401, r#"{"message":"Bad credentials"}"#),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.merge_pr(5, SHA);
    assert_eq!(
        (i.resultado, i.valor("pr")),
        (Resultado::Denegada, Some("5")),
        "{}",
        i.linea()
    );
    assert_eq!(llamadas(&mock, "PUT"), 0);

    // pullRequest nulo sin errors: invalida, sin mutacion.
    let mock = mock_con_cola();
    mock.responder(
        "POST",
        "/graphql",
        Simulada::json(200, r#"{"data":{"repository":{"pullRequest":null}}}"#),
    );
    let gh = adaptador(&mock, &[Rol::Persona]);
    let i = gh.merge_pr(5, SHA);
    assert_eq!(
        (i.resultado, i.valor("motivo")),
        (Resultado::Error, Some("respuesta-invalida")),
        "{}",
        i.linea()
    );
    assert_eq!(llamadas(&mock, "POST /graphql"), 1);
}

/// C2 de TASK-180a: el check `carril` que publica `carril.yml` (con
/// `GITHUB_TOKEN`, la App de Actions 15368) en verde no deja `estado-puertas`
/// (lo que mira `finish`) en `esperando`; sin el, falta `carril`, y uno de
/// otra App no cuenta.
#[test]
fn carril_verde_de_actions_no_deja_esperando() {
    let _serie = serie();
    let aprobada = format!("[{}]", review("APPROVED", "carlos", PERSONA, "User"));
    let modelo = ModeloPuertas {
        checks: vec![("verificacion".into(), 15368), ("carril".into(), 15368)],
        exigir_impuestas: Vec::new(),
    };
    let verif = run("verificacion", 15368, "completed", "\"success\"");
    for (runs, linea) in [
        (
            format!(
                "[{verif},{}]",
                run("carril", 15368, "completed", "\"success\"")
            ),
            "estado-puertas ok pr=12 aprobaciones=1 ignoradas=0",
        ),
        (
            format!("[{verif}]"),
            "estado-puertas esperando pr=12 aprobaciones=1 ignoradas=0 falta=carril",
        ),
        (
            format!(
                "[{verif},{}]",
                run("carril", 4242, "completed", "\"success\"")
            ),
            "estado-puertas esperando pr=12 aprobaciones=1 ignoradas=0 falta=carril",
        ),
    ] {
        let mock = puertas(&pr(12, false, "open"), &runs, &aprobada);
        let gh = con_personas(&mock, &[Rol::Agente], &[PERSONA]);
        assert_eq!(
            gh.estado_puertas(Rol::Agente, 12, &modelo).linea(),
            linea,
            "{runs}"
        );
    }
}
