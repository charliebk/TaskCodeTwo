//! TASK-180a: `tc2 carril` lanzado como binario sobre un repo git real, con
//! las rutas por la entrada estandar (como lo llama el workflow
//! `carril.yml`).
//!
//! - C1: el carril efectivo sale de las rutas (el minimo con la politica de
//!   la base) y de la tarea; una politica de la base que no vale falla
//!   cerrado y el check sale en rojo.
//!
//! TASK-235 (puertas de `--base`, con approve firmado con clave SSH de
//! fixture y la firma de plataforma como JSON de fixture):
//! - C1: rojo sin el approve vigente del plan o sin firma que valga.
//! - C2: verde con las puertas cumplidas; sin plan o sin `--base`, tambien.
//!
//! TASK-238: lint de los regex de rama de tarea de los workflows y de
//! `docs/ci/carril.md` contra `tc2::tarea::TIPOS`.
//!
//! TASK-237 (check-runs y reviews de la API como JSON de fixture):
//! - C1: un hotfix a `main` sin el `revision-ia` de la App del revisor en
//!   verde es rojo; D6a en riesgo alto con dos o mas personas.
//! - C3: la guia describe la via de escape de un hotfix bloqueado.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use comun::Fixture;
use comun::remoto::{
    PERSONAS, Preparar, como_persona, con_firma, cuenta, editar, guardar_plan, plan_redactado,
    planificada, planificada_con, planificada_de, preparar_hito,
};
use serde_json::{Value, json};
use tc2::plan::{aprobar_en, aprobar_hito_en};

/// Lanza `tc2 carril --json <args>` en `dir` con `entrada` por stdin; da
/// (codigo, JSON).
fn carril(
    f: &Fixture,
    dir: &Path,
    args: &[&str],
    entrada: &str,
) -> (Option<i32>, serde_json::Value) {
    let mut c = comun::orden_tc2()
        .args(["carril", "--json", "--rutas", "-"])
        .args(args)
        .current_dir(dir)
        .envs(f.entorno())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("no se pudo lanzar tc2: {e}"));
    c.stdin
        .take()
        .unwrap()
        .write_all(entrada.as_bytes())
        .unwrap();
    let o = c.wait_with_output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    let v = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"));
    (o.status.code(), v)
}

/// (carril, minimo, declarado) de un JSON de `carril ok`.
fn tres(v: &serde_json::Value) -> (&str, &str, &str) {
    let c = &v["claves"];
    (
        c["carril"].as_str().unwrap(),
        c["minimo"].as_str().unwrap(),
        c["declarado"].as_str().unwrap(),
    )
}

/// C1: sin configuracion en la base rige el suelo: codigo da fix (con la
/// ruta que lo da), `.github/` da riesgo alto y, con la tarea de `tc2 new`
/// (una feature), docs sube a funcionalidad y `.taskcode/` la pasa a riesgo
/// alto (el mayor de los dos); sin nada, funcionalidad. Una tarea que no
/// existe solo avisa.
#[test]
fn carril_por_rutas_y_por_tarea() {
    let f = Fixture::nueva("carril-c1");
    let (_bare, clon) = f.remoto_y_clon();

    let (codigo, v) = carril(&f, &clon, &["--nul"], "docs/x.md\0crates/a.rs\0");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(v["comando"], "carril");
    assert_eq!(tres(&v), ("fix", "fix", "ninguno"), "{v}");
    assert_eq!(v["claves"]["ruta"], "crates/a.rs", "{v}");

    let (_, v) = carril(&f, &clon, &[], ".github/workflows/ci.yml\ndocs/x.md\n");
    assert_eq!(tres(&v), ("riesgo-alto", "riesgo-alto", "ninguno"), "{v}");

    let (c, out, err) = comun::correr(&clon, f.entorno_ssh(), &["new", "Una"]);
    assert_eq!(c, Some(0), "{out} {err}");
    let (codigo, v) = carril(&f, &clon, &["--tarea", "TASK-001"], "docs/x.md\n");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(
        tres(&v),
        ("funcionalidad", "errata", "funcionalidad"),
        "{v}"
    );
    // ... y las rutas suben por encima de la tarea: el mayor de los dos.
    let (_, v) = carril(&f, &clon, &["--tarea", "TASK-001"], ".taskcode/x.yml\n");
    assert_eq!(
        tres(&v),
        ("riesgo-alto", "riesgo-alto", "funcionalidad"),
        "{v}"
    );
    // Sin rutas ni tarea: funcionalidad.
    let (_, v) = carril(&f, &clon, &[], "");
    assert_eq!(tres(&v), ("funcionalidad", "ninguno", "ninguno"), "{v}");

    let (codigo, v) = carril(&f, &clon, &["--tarea", "TASK-009"], "docs/x.md\n");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(tres(&v), ("errata", "errata", "ninguno"), "{v}");
    let avisos = v["claves"]["avisos"].to_string();
    assert!(avisos.contains("tarea-no-leida:"), "{v}");
}

/// C1: una configuracion de la base que no vale falla cerrado (rechazada,
/// codigo 3, a nombre de `carril`), aunque el arbol de trabajo tenga otra;
/// una ruta con `..` tampoco da carril.
#[test]
fn politica_de_la_base_invalida_falla_cerrado() {
    let f = Fixture::nueva("carril-cerrado");
    let (_bare, clon) = f.remoto_y_clon();
    let (codigo, v) = carril(&f, &clon, &[], "../fuera.rs\n");
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(
        (&v["resultado"], &v["claves"]["motivo"]),
        (&"rechazada".into(), &"ruta-invalida".into()),
        "{v}"
    );

    f.subir_a_develop(
        &clon,
        &[(
            ".taskcode/config.yml",
            "---\nrutas_carril: {errata: ['docs/**']}\n",
        )],
        "config que no vale",
    );
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let (codigo, v) = carril(&f, &clon, &[], "crates/a.rs\n");
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(
        (&v["comando"], &v["resultado"]),
        (&"carril".into(), &"rechazada".into()),
        "{v}"
    );
    assert!(v["claves"].get("carril").is_none(), "{v}");
}

/// Usos de `tc2 carril` (MEN-1 de la ronda 1): sin `--rutas`, un id de tarea
/// que no vale, un argumento desconocido o repetido dan `uso` con su motivo.
#[test]
fn usos_de_carril() {
    let f = Fixture::nueva("carril-usos");
    let (_bare, clon) = f.remoto_y_clon();
    let h = "a".repeat(40);
    for (args, motivo) in [
        (&["carril"][..], "sin-rutas"),
        (
            &["carril", "--rutas", "-", "--tarea", "tarea-1"],
            "id-invalido",
        ),
        (
            &["carril", "--rutas", "-", "--otra"],
            "argumento-desconocido",
        ),
        (
            &["carril", "--rutas", "-", "--rutas", "-"],
            "argumento-desconocido",
        ),
        // TASK-235: las puertas piden base y rama juntas.
        (&["carril", "--rutas", "-", "--base", "develop"], "sin-rama"),
        (&["carril", "--rutas", "-", "--rama", "x"], "sin-base"),
        (&["carril", "--rutas", "-", "--firma", "f.json"], "sin-base"),
        // TASK-237: los datos de la plataforma piden base; las reviews, el
        // head del PR (un SHA), y el head solo sirve con ellas.
        (
            &["carril", "--rutas", "-", "--revision", "r.json"],
            "sin-base",
        ),
        (
            &["carril", "--rutas", "-", "--reviews", "r.json"],
            "sin-base",
        ),
        (
            &[
                "carril",
                "--rutas",
                "-",
                "--base",
                "main",
                "--rama",
                "x",
                "--reviews",
                "r.json",
            ],
            "reviews-sin-head",
        ),
        (
            &[
                "carril",
                "--rutas",
                "-",
                "--base",
                "main",
                "--rama",
                "x",
                "--head",
                h.as_str(),
            ],
            "head-sin-reviews",
        ),
        (
            &[
                "carril",
                "--rutas",
                "-",
                "--base",
                "main",
                "--rama",
                "x",
                "--reviews",
                "r.json",
                "--head",
                "HEAD",
            ],
            "head-invalido",
        ),
    ] {
        let (codigo, out, err) = comun::correr(&clon, f.entorno(), args);
        assert_eq!(codigo, Some(2), "{args:?}: {out} {err}");
        assert!(
            out.starts_with(&format!("carril uso motivo={motivo}")),
            "{args:?}: {out}"
        );
    }
}

/// Nota 1 de la ronda 2: las partes de un troceo comparten la rama del
/// padre, asi que el id que sale de la rama (`TASK-007`) ya no existe. El
/// carril declarado es el mayor de sus partes, y no hay aviso. Sin padre ni
/// partes, el aviso sigue.
#[test]
fn tarea_troceada_toma_el_carril_de_sus_partes() {
    let f = Fixture::nueva("carril-troceo");
    let (_bare, clon) = f.remoto_y_clon();
    let (c, out, err) = comun::correr(&clon, f.entorno_ssh(), &["new", "Una"]);
    assert_eq!(c, Some(0), "{out} {err}");
    // TASK-001 pasa a ser TASK-007a y TASK-007b en la rama de estado.
    let wt = f.raiz.join("estado");
    let wt_s = wt.to_str().unwrap();
    f.crudo(
        &clon,
        &["worktree", "add", "-q", wt_s, "taskcodetwo/tareas"],
    );
    let ficheros = f.ficheros_estado(&clon);
    let de_la_tarea: Vec<&str> = ficheros
        .lines()
        .filter(|l| l.starts_with("TASK-001/"))
        .collect();
    assert!(!de_la_tarea.is_empty(), "{ficheros}");
    // La parte a es un fix y la b una feature: el mayor es funcionalidad.
    for (parte, tipo) in [("TASK-007a", "fix"), ("TASK-007b", "feature")] {
        for rel in &de_la_tarea {
            let texto = std::fs::read_to_string(wt.join(rel)).unwrap();
            assert!(texto.contains("\ntipo: \"feature\"\n"), "{texto}");
            let nuevo = wt.join(rel.replace("TASK-001", parte));
            std::fs::create_dir_all(nuevo.parent().unwrap()).unwrap();
            let texto = texto
                .replace("TASK-001", parte)
                .replace("\ntipo: \"feature\"\n", &format!("\ntipo: \"{tipo}\"\n"));
            std::fs::write(nuevo, texto).unwrap();
        }
    }
    f.crudo(&wt, &["rm", "-rq", "TASK-001"]);
    f.crudo(&wt, &["add", "-A"]);
    f.crudo(&wt, &["commit", "-qm", "troceo"]);
    f.crudo(&wt, &["push", "-q", "origin", "taskcodetwo/tareas"]);

    let (codigo, v) = carril(&f, &clon, &["--tarea", "TASK-007"], "docs/x.md\n");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(
        tres(&v),
        ("funcionalidad", "errata", "funcionalidad"),
        "{v}"
    );
    assert_eq!(v["claves"]["avisos"], serde_json::json!([]), "{v}");
    let (_, v) = carril(&f, &clon, &["--tarea", "TASK-008"], "docs/x.md\n");
    assert_eq!(tres(&v), ("errata", "errata", "ninguno"), "{v}");
}

// --- TASK-235: las puertas del carril (`--base`) ---

/// `carril` contra `develop` desde `feature/x` para la tarea `tarea`, con
/// `extra` detras (p. ej. `--firma <fichero>`).
fn con_puertas(
    f: &Fixture,
    a: &Path,
    tarea: &str,
    rutas: &str,
    extra: &[&str],
) -> (Option<i32>, Value) {
    let mut args = vec!["--tarea", tarea, "--base", "develop", "--rama", "feature/x"];
    args.extend_from_slice(extra);
    carril(f, a, &args, rutas)
}

/// Las faltas de la clave `puertas` de un `carril rechazada motivo=puerta`.
fn faltas(v: &Value) -> Vec<&str> {
    v["claves"]["puertas"]
        .as_array()
        .unwrap_or_else(|| panic!("puertas no es una lista: {v}"))
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect()
}

/// Un commit tal como lo da `GET repos/{r}/commits/{sha}` de GitHub. El `gh`
/// de pega de `el_check_carril_falla_cerrado` (`xtask/src/workflows.rs`)
/// responde con esta misma forma: si cambia, cambian los dos.
fn commit_api(sha: &str, verificada: bool, login: &str, id: u64, tipo: &str) -> Value {
    json!({
        "sha": sha,
        "commit": {"verification": {"verified": verificada, "reason": "valid"}},
        "committer": {"login": login, "id": id, "type": tipo},
    })
}

/// La firma buena de ana (1001, de la lista de la base) sobre `sha`.
fn de_ana(sha: &str) -> Value {
    commit_api(sha, true, "ana", 1001, "User")
}

/// Escribe `contenido` en `<raiz>/<nombre>` y da la ruta.
fn fichero(f: &Fixture, nombre: &str, contenido: &str) -> String {
    let ruta = f.raiz.join(nombre);
    std::fs::write(&ruta, contenido).unwrap();
    ruta.to_string_lossy().into_owned()
}

/// El array JSON de `commits` en el fichero `nombre`.
fn firmas(f: &Fixture, nombre: &str, commits: &[Value]) -> String {
    fichero(f, nombre, &Value::from(commits.to_vec()).to_string())
}

/// TASK-001 (funcionalidad) con su plan aprobado por ana con firma SSH real
/// en la rama de estado: (bare, clon `a`, sha del approve).
fn aprobada(f: &Fixture) -> (PathBuf, PathBuf, String) {
    aprobada_con(f, comun::remoto::PERSONAS)
}

/// Como [`aprobada`], con `personas` como lista de la base.
fn aprobada_con(f: &Fixture, personas: &str) -> (PathBuf, PathBuf, String) {
    aprobada_tras(f, planificada_con(f, personas))
}

/// TASK-001 del escenario `p` con su plan aprobado por ana (TASK-237: un
/// hotfix con la configuracion que da `revisor_id`).
fn aprobada_de(f: &Fixture, p: &Preparar<'_>) -> (PathBuf, PathBuf, String) {
    aprobada_tras(f, planificada_de(f, p))
}

/// Guarda el plan de TASK-001 ya planificada en `(bare, a)` y lo aprueba
/// ana con firma SSH real: (bare, a, sha del approve).
fn aprobada_tras(f: &Fixture, (bare, a): (PathBuf, PathBuf)) -> (PathBuf, PathBuf, String) {
    let firma = con_firma(f.entorno_ssh(), &f.clave_ssh());
    guardar_plan(f, &a, firma.clone(), &plan_redactado());
    let out = como_persona(&a, firma, cuenta(1001, "ana"), |e| {
        aprobar_en(e, "TASK-001")
    });
    assert!(out.starts_with("approve ok id=TASK-001"), "{out}");
    let sha = f.punta(&bare);
    (bare, a, sha)
}

/// C1 de TASK-235: una funcionalidad sin el commit `approve` de su plan es
/// rojo (`falta:sin-aprobacion`), tambien si `tarea.md` dice
/// `plan_aprobado: true`: la puerta lee el commit, no el texto.
#[test]
fn sin_aprobacion_del_plan_da_rojo() {
    let f = Fixture::nueva("carril-sin-aprobar");
    let (_bare, a) = planificada(&f);
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &[]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(v["claves"]["motivo"], "puerta", "{v}");
    assert_eq!(faltas(&v), ["falta:sin-aprobacion"], "{v}");
    // Las claves del carril siguen en el rojo (el resumen del check).
    assert_eq!(tres(&v), ("funcionalidad", "fix", "funcionalidad"), "{v}");

    editar(
        &f,
        &a,
        "TASK-001",
        "plan_aprobado: false",
        "plan_aprobado: true",
    );
    let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &[]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["falta:sin-aprobacion"], "{v}");
}

/// Una review tal como la da `GET repos/{r}/pulls/{n}/reviews` de GitHub. El
/// `gh` de pega de `el_check_carril_falla_cerrado` (`xtask/src/workflows.rs`)
/// responde con esta misma forma: si cambia, cambian los dos.
fn review_api(login: &str, id: u64, estado: &str, commit: &str) -> Value {
    json!({
        "id": 1,
        "user": {"login": login, "id": id, "type": "User"},
        "state": estado,
        "commit_id": commit,
    })
}

/// D6a de TASK-237: riesgo alto con dos personas en la lista (ana, que
/// firmo el approve, y beto) exige la aprobacion de otra persona de la
/// lista sobre el head del PR: su ultima review que decide, por id. Sin
/// `--reviews`, `falta:d6a-sin-leer` y `pide=[reviews]`.
#[test]
fn riesgo_alto_con_dos_personas_exige_d6a() {
    let f = Fixture::nueva("carril-d6a");
    let (_bare, a, sha) = aprobada(&f);
    let firma = firmas(&f, "firma.json", &[de_ana(&sha)]);
    let head = "c".repeat(40);
    let otro = "d".repeat(40);
    let alto = |extra: &[&str]| {
        let mut args = vec!["--firma", firma.as_str()];
        args.extend_from_slice(extra);
        con_puertas(&f, &a, "TASK-001", ".github/x.yml\n", &args)
    };
    let (codigo, v) = alto(&[]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(tres(&v).0, "riesgo-alto", "{v}");
    assert_eq!(faltas(&v), ["falta:d6a-sin-leer"], "{v}");
    assert_eq!(v["claves"]["pide"], json!(["reviews"]), "{v}");

    let casos: [(&str, Vec<Value>, bool); 7] = [
        (
            "beto aprueba",
            vec![review_api("beto", 1002, "APPROVED", &head)],
            true,
        ),
        (
            "beto con otro login",
            vec![review_api("roberto", 1002, "APPROVED", &head)],
            true,
        ),
        (
            "solo ana",
            vec![review_api("ana", 1001, "APPROVED", &head)],
            false,
        ),
        (
            "fuera de la lista",
            vec![review_api("intruso", 9999, "APPROVED", &head)],
            false,
        ),
        (
            "beto pide cambios despues",
            vec![
                review_api("beto", 1002, "APPROVED", &head),
                review_api("beto", 1002, "CHANGES_REQUESTED", &head),
            ],
            false,
        ),
        (
            "beto descartado",
            vec![
                review_api("beto", 1002, "APPROVED", &head),
                review_api("beto", 1002, "DISMISSED", &head),
            ],
            false,
        ),
        (
            "beto sobre otro commit",
            vec![review_api("beto", 1002, "APPROVED", &otro)],
            false,
        ),
    ];
    for (n, (caso, reviews, vale)) in casos.into_iter().enumerate() {
        let r = fichero(
            &f,
            &format!("reviews-{n}.json"),
            &Value::from(reviews).to_string(),
        );
        let (codigo, v) = alto(&["--reviews", &r, "--head", &head]);
        if vale {
            assert_eq!(codigo, Some(0), "{caso}: {v}");
            assert_eq!(v["claves"]["puertas"], "ok", "{caso}: {v}");
        } else {
            assert_eq!(codigo, Some(3), "{caso}: {v}");
            assert_eq!(faltas(&v), ["falta:d6a"], "{caso}: {v}");
        }
    }
    // Una pagina llena (100 reviews) o un fichero que no es un array de
    // reviews no se dan por leidos.
    let llena: Vec<Value> = (0..100)
        .map(|_| review_api("beto", 1002, "APPROVED", &head))
        .collect();
    for (nombre, texto) in [
        ("llena.json", Value::from(llena).to_string()),
        ("roto.json", "{}".to_owned()),
    ] {
        let r = fichero(&f, nombre, &texto);
        let (codigo, v) = alto(&["--reviews", &r, "--head", &head]);
        assert_eq!(codigo, Some(3), "{nombre}: {v}");
        assert_eq!(faltas(&v), ["no-se-pudo-comprobar"], "{nombre}: {v}");
    }
}

/// `config.yml` de la base con la App del revisor (la del E2E).
const CONFIG_REVISOR: &str = "---\nformato: 2\nmodo_flujo: automatico\nplataforma:\n  proveedor: \"github\"\n  api: \"https://api.github.com\"\n  revisor_id: 5846307\n";

/// Alta de un hotfix (los argumentos de `tc2 new`).
const HOTFIX: &[&str] = &[
    "Arreglo",
    "--tipo",
    "hotfix",
    "--objetivo",
    "Un arreglo urgente",
    "--criterio",
    "arregla algo",
];

/// Un check-run `revision-ia` tal como lo da `GET repos/{r}/commits/{sha}/
/// check-runs`. El `gh` de pega de `el_check_carril_falla_cerrado`
/// (`xtask/src/workflows.rs`) responde con esta misma forma.
fn check_run(id: u64, app: u64, conclusion: &str) -> Value {
    json!({
        "id": id,
        "name": "revision-ia",
        "status": "completed",
        "conclusion": conclusion,
        "head_sha": "c".repeat(40),
        "app": {"id": app},
    })
}

/// La pagina de check-runs con `checks`, con su `total_count`.
fn pagina(checks: &[Value]) -> String {
    json!({"total_count": checks.len(), "check_runs": checks}).to_string()
}

/// C1 de TASK-237: un hotfix a `main` con el plan aprobado y su firma solo
/// sale en verde con el check `revision-ia` mas nuevo de la App del
/// revisor (`revisor_id` de la base) en `success`, y da su id y su App para
/// la relectura de `publicar`. Otra App, un `neutral` o un `skipped` no
/// valen; el orden del array no decide; un volcado que no se lee o al que
/// le faltan checks no se da por leido; sin `--revision`, se pide.
#[test]
fn hotfix_exige_la_revision_ia_de_la_app_en_verde() {
    let f = Fixture::nueva("carril-hotfix");
    let (_bare, a, sha) = aprobada_de(
        &f,
        &Preparar {
            personas: PERSONAS,
            config: Some(CONFIG_REVISOR),
            altas: &[HOTFIX],
        },
    );
    let firma = firmas(&f, "firma.json", &[de_ana(&sha)]);
    let hotfix = |extra: &[&str]| {
        let mut args = vec![
            "--tarea",
            "TASK-001",
            "--base",
            "main",
            "--rama",
            "hotfix/task-001-x",
            "--firma",
            firma.as_str(),
        ];
        args.extend_from_slice(extra);
        carril(&f, &a, &args, "crates/a.rs\n")
    };
    let (codigo, v) = hotfix(&[]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["falta:revision-ia-sin-leer"], "{v}");
    assert_eq!(v["claves"]["pide"], json!(["revision"]), "{v}");

    let r = fichero(
        &f,
        "verde.json",
        &pagina(&[check_run(10, 5_846_307, "success")]),
    );
    let (codigo, v) = hotfix(&["--revision", &r]);
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(v["claves"]["puertas"], "ok", "{v}");
    assert_eq!(v["claves"]["revision"], "10", "{v}");
    assert_eq!(v["claves"]["revisor"], "5846307", "{v}");

    let otro_rojo = check_run(20, 5_846_307, "failure");
    let verde = check_run(10, 5_846_307, "success");
    let casos = [
        (
            "otra app",
            pagina(&[check_run(10, 15_368, "success")]),
            "falta:revision-ia",
        ),
        (
            "app del agente",
            pagina(&[check_run(10, 5_832_411, "success")]),
            "falta:revision-ia",
        ),
        ("sin checks", pagina(&[]), "falta:revision-ia"),
        (
            "failure",
            pagina(&[check_run(10, 5_846_307, "failure")]),
            "falta:revision-ia-roja",
        ),
        (
            "neutral",
            pagina(&[check_run(10, 5_846_307, "neutral")]),
            "falta:revision-ia-roja",
        ),
        (
            "skipped",
            pagina(&[check_run(10, 5_846_307, "skipped")]),
            "falta:revision-ia-roja",
        ),
        (
            "rojo nuevo delante",
            pagina(&[otro_rojo.clone(), verde.clone()]),
            "falta:revision-ia-roja",
        ),
        (
            "rojo nuevo detras",
            pagina(&[verde.clone(), otro_rojo]),
            "falta:revision-ia-roja",
        ),
        (
            "ilegible",
            "esto no es json".to_owned(),
            "no-se-pudo-comprobar",
        ),
        (
            "sin check_runs",
            json!({"total_count": 1}).to_string(),
            "no-se-pudo-comprobar",
        ),
        (
            "pagina incompleta",
            json!({"total_count": 150, "check_runs": [verde]}).to_string(),
            "no-se-pudo-comprobar",
        ),
    ];
    for (n, (caso, texto, motivo)) in casos.into_iter().enumerate() {
        let r = fichero(&f, &format!("revision-{n}.json"), &texto);
        let (codigo, v) = hotfix(&["--revision", &r]);
        assert_eq!(codigo, Some(3), "{caso}: {v}");
        assert_eq!(faltas(&v), [motivo], "{caso}: {v}");
        assert!(v["claves"].get("revision").is_none(), "{caso}: {v}");
    }
}

/// C1 de TASK-237: sin `revisor_id` en la base (o con 0) un hotfix a `main`
/// no tiene revision que mirar y sale en rojo `falta:revision-ia-sin-origen`,
/// sin pedir el volcado: la configuracion no apaga la puerta.
#[test]
fn hotfix_sin_revisor_id_da_sin_origen() {
    let f = Fixture::nueva("carril-hotfix-sin-origen");
    let cero = CONFIG_REVISOR.replace("5846307", "0");
    let (_bare, a) = f.preparar(&Preparar {
        personas: PERSONAS,
        config: Some(&cero),
        altas: &[HOTFIX],
    });
    let r = fichero(&f, "verde.json", &pagina(&[check_run(10, 0, "success")]));
    let (codigo, v) = carril(
        &f,
        &a,
        &[
            "--tarea",
            "TASK-001",
            "--base",
            "main",
            "--rama",
            "hotfix/x",
            "--revision",
            &r,
        ],
        "docs/x.md\n",
    );
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v)[0], "falta:revision-ia-sin-origen", "{v}");
    assert!(v["claves"].get("pide").is_none(), "{v}");
}

/// C1 de TASK-235: una firma que no vale (sin verificar, `web-flow`, una
/// cuenta fuera de la lista o un bot) es `falta:firma-no-vale`; y un plan
/// replanificado despues del approve (otro `Plan-Blob`) deja la tarea sin
/// aprobacion vigente aunque la firma del commit viejo valga.
#[test]
fn firma_que_no_vale_y_plan_replanificado_dan_rojo() {
    let f = Fixture::nueva("carril-firma-no-vale");
    let (_bare, a, sha) = aprobada(&f);
    for (n, commit) in [
        commit_api(&sha, false, "ana", 1001, "User"),
        commit_api(&sha, true, "web-flow", 1001, "User"),
        commit_api(&sha, true, "intruso", 9999, "User"),
        commit_api(&sha, true, "ana", 1001, "Bot"),
    ]
    .into_iter()
    .enumerate()
    {
        let firma = firmas(&f, &format!("firma-{n}.json"), &[commit]);
        let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &["--firma", &firma]);
        assert_eq!(codigo, Some(3), "{n}: {v}");
        assert_eq!(faltas(&v), ["falta:firma-no-vale"], "{n}: {v}");
    }

    // `plan guardar` ya no deja tocar un plan aprobado: el cambio va directo
    // a la rama de estado, como una edicion a mano.
    f.cambiar_estado(&a, "TASK-001/planificacion/plan-final.md", |t| {
        format!("{}\nuna linea mas\n", t.unwrap_or_default())
    });
    let firma = firmas(&f, "firma-buena.json", &[de_ana(&sha)]);
    let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &["--firma", &firma]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["falta:sin-aprobacion"], "{v}");
}

/// C1 de TASK-235: sin `--firma` no se puede avalar el approve
/// (`falta:firma-sin-leer` con `aprobaciones=<sha>`); un JSON de otro commit
/// o sin `sha` es `firma-de-otro-commit`; uno que no se lee o no es un
/// array de commits, `no-se-pudo-comprobar`. Nunca verde.
#[test]
fn firma_sin_leer_de_otro_commit_o_ilegible_da_rojo() {
    let f = Fixture::nueva("carril-firma-ilegible");
    let (_bare, a, sha) = aprobada(&f);
    let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &[]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["falta:firma-sin-leer"], "{v}");
    assert_eq!(v["claves"]["aprobaciones"], json!([sha]), "{v}");

    let sin_sha = {
        let mut c = de_ana(&sha);
        c.as_object_mut().unwrap().remove("sha");
        c
    };
    let otro = "0".repeat(40);
    let casos = [
        (
            firmas(&f, "otro.json", &[de_ana(&otro)]),
            "firma-de-otro-commit",
        ),
        (
            firmas(&f, "sin-sha.json", &[sin_sha]),
            "firma-de-otro-commit",
        ),
        (
            fichero(&f, "roto.json", "esto no es json"),
            "no-se-pudo-comprobar",
        ),
        (
            fichero(&f, "objeto.json", &de_ana(&sha).to_string()),
            "no-se-pudo-comprobar",
        ),
        // H6: pasa del tope de 4 MiB aunque sea un JSON que valdria.
        (
            fichero(
                &f,
                "grande.json",
                &format!(
                    "{}{}",
                    Value::from(vec![de_ana(&sha)]),
                    " ".repeat(4 * 1024 * 1024 + 1)
                ),
            ),
            "no-se-pudo-comprobar",
        ),
        (
            f.raiz.join("no-existe.json").to_string_lossy().into_owned(),
            "no-se-pudo-comprobar",
        ),
    ];
    for (ruta, motivo) in &casos {
        let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &["--firma", ruta]);
        assert_eq!(codigo, Some(3), "{motivo}: {v}");
        assert_eq!(faltas(&v), [*motivo], "{v}");
    }
}

/// C2 de TASK-235: con el approve vigente y su firma de una persona de la
/// lista (el JSON puede traer mas commits), `carril ok puertas=ok`.
#[test]
fn puertas_cumplidas_dan_verde() {
    let f = Fixture::nueva("carril-verde");
    let (_bare, a, sha) = aprobada(&f);
    let firma = firmas(&f, "firma.json", &[de_ana(&"1".repeat(40)), de_ana(&sha)]);
    let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &["--firma", &firma]);
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(v["claves"]["puertas"], "ok", "{v}");
    assert_eq!(tres(&v), ("funcionalidad", "fix", "funcionalidad"), "{v}");
}

/// C2 de TASK-235: un `approve-hito` (un commit con un `Plan-Blob` por
/// tarea) avala a todas las tareas del lote, tambien a la que no es la
/// primera; la del otro sprint, sin aprobar, sigue en rojo.
#[test]
fn approve_de_hito_avala_a_todas_sus_tareas() {
    let f = Fixture::nueva("carril-hito");
    let (bare, a) = preparar_hito(&f, 2);
    let firma = con_firma(f.entorno_ssh(), &f.clave_ssh());
    let out = como_persona(&a, firma, cuenta(1001, "ana"), |e| aprobar_hito_en(e, 4));
    assert!(out.starts_with("approve ok hito=4"), "{out}");
    let sha = f.punta(&bare);
    let firma = firmas(&f, "firma.json", &[de_ana(&sha)]);
    for tarea in ["TASK-001", "TASK-002"] {
        let (codigo, v) = con_puertas(&f, &a, tarea, "crates/a.rs\n", &["--firma", &firma]);
        assert_eq!(codigo, Some(0), "{tarea}: {v}");
        assert_eq!(v["claves"]["puertas"], "ok", "{tarea}: {v}");
    }
    let (codigo, v) = con_puertas(&f, &a, "TASK-003", "crates/a.rs\n", &["--firma", &firma]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["falta:sin-aprobacion"], "{v}");
}

/// C2 de TASK-235: un carril que no exige plan (errata) da `puertas=ok` sin
/// approve; sin `--base` la orden es la de la 180a con `puertas=sin-evaluar`;
/// una funcionalidad sin tarea es `sin-tarea`; una release sin tarea
/// (`develop` a `main`) vale si no exige plan; un hotfix y una combinacion
/// sin fila salen en rojo con su motivo.
#[test]
fn carriles_sin_plan_sin_base_sin_tarea_y_hotfix() {
    let f = Fixture::nueva("carril-sin-plan");
    let (_bare, a) = f.preparar(&comun::remoto::Preparar::default());
    let base = |extra: &[&str], rutas: &str| {
        let mut args = vec!["--base", "develop", "--rama", "fix/x"];
        args.extend_from_slice(extra);
        carril(&f, &a, &args, rutas)
    };

    let (codigo, v) = base(&[], "docs/x.md\n");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(tres(&v).0, "errata", "{v}");
    assert_eq!(v["claves"]["puertas"], "ok", "{v}");

    let (codigo, v) = carril(&f, &a, &[], "crates/a.rs\n");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(v["claves"]["puertas"], "sin-evaluar", "{v}");

    let (codigo, v) = base(&[], "");
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["sin-tarea"], "{v}");

    // Ronda 1, H2: con puertas, una tarea pedida que no se lee no baja el
    // carril a fix: rojo, y el aviso de la 180a sigue.
    let (codigo, v) = base(&["--tarea", "TASK-999"], "crates/a.rs\n");
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["tarea-no-leida"], "{v}");
    assert!(
        v["claves"]["avisos"]
            .to_string()
            .contains("tarea-no-leida:"),
        "{v}"
    );

    let release = |rama: &str| carril(&f, &a, &["--base", "main", "--rama", rama], "docs/x.md\n");
    let (codigo, v) = release("develop");
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(v["claves"]["puertas"], "ok", "{v}");
    let (codigo, v) = release("feature/x");
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["sin-fila"], "{v}");

    let (c, out, err) = comun::correr(&a, f.entorno_ssh(), &["new", "Arreglo", "--tipo", "hotfix"]);
    assert_eq!(c, Some(0), "{out} {err}");
    let (codigo, v) = carril(
        &f,
        &a,
        &[
            "--tarea", "TASK-001", "--base", "main", "--rama", "hotfix/x",
        ],
        "docs/x.md\n",
    );
    assert_eq!(codigo, Some(3), "{v}");
    // TASK-237: sin configuracion en la base no hay `revisor_id`.
    assert!(faltas(&v).contains(&"falta:revision-ia-sin-origen"), "{v}");
}

// --- TASK-235, ronda 1 de revision ---

/// Guarda `contenido` como `plan-final.md` de `id` con `plan guardar`.
fn guardar_plan_de(f: &Fixture, a: &Path, id: &str, contenido: &str) {
    let fuera = fichero(f, &format!("plan-de-{id}.md"), contenido);
    let (c, out, err) = comun::correr(
        a,
        f.entorno_ssh(),
        &["plan", "guardar", id, "plan-final.md", &fuera],
    );
    assert_eq!(c, Some(0), "{out} {err}");
}

/// H1 (CRITICO): el blob es un hash de contenido, asi que el mismo plan
/// guardado en una tarea de otro sprint lo repite. Un `approve-hito` del
/// sprint 4 avala a las del sprint 4, no a la TASK-002 (sprint 3) que nadie
/// aprobo aunque el agente le copie el plan aprobado.
#[test]
fn approve_de_hito_no_avala_un_plan_copiado_a_otro_sprint() {
    let f = Fixture::nueva("carril-hito-ajeno");
    let (bare, a) = preparar_hito(&f, 1);
    let firma = con_firma(f.entorno_ssh(), &f.clave_ssh());
    let out = como_persona(&a, firma, cuenta(1001, "ana"), |e| aprobar_hito_en(e, 4));
    assert!(out.starts_with("approve ok hito=4"), "{out}");
    let sha = f.punta(&bare);
    let firmas = firmas(&f, "firma.json", &[de_ana(&sha)]);
    let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &["--firma", &firmas]);
    assert_eq!(codigo, Some(0), "control: {v}");

    let plan_de_001 = format!("# Plan 1\n\n{}", comun::remoto::REUTILIZACION);
    guardar_plan_de(&f, &a, "TASK-002", &plan_de_001);
    let (codigo, v) = con_puertas(&f, &a, "TASK-002", "crates/a.rs\n", &["--firma", &firmas]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["falta:sin-aprobacion"], "{v}");
}

/// H3: el `approve` de TASK-001 no avala a TASK-002 aunque esta tenga el
/// mismo `plan-final.md` (mismo blob).
#[test]
fn approve_de_otra_tarea_con_el_mismo_plan_no_avala() {
    let f = Fixture::nueva("carril-approve-ajeno");
    let (_bare, a, sha) = aprobada(&f);
    let mut alta = vec!["new"];
    alta.extend_from_slice(comun::remoto::FUNC);
    let (c, out, err) = comun::correr(&a, f.entorno_ssh(), &alta);
    assert_eq!(c, Some(0), "{out} {err}");
    let (c, out, err) = comun::correr(&a, f.entorno_ssh(), &["plan", "TASK-002"]);
    assert_eq!(c, Some(0), "{out} {err}");
    guardar_plan_de(&f, &a, "TASK-002", &plan_redactado());
    let firma = firmas(&f, "firma.json", &[de_ana(&sha)]);
    let (codigo, v) = con_puertas(&f, &a, "TASK-002", "crates/a.rs\n", &["--firma", &firma]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(faltas(&v), ["falta:sin-aprobacion"], "{v}");
}

/// Publica en la ref de estado de `a` un commit sin firmar con el
/// `Plan-Blob` actual de TASK-001 mas `sobra` (pegado al blob) y la
/// anotacion `anotacion`; da su sha. Es lo que un agente podria escribir a
/// mano en la rama de estado.
fn commit_falso(f: &Fixture, a: &Path, sobra: &str, anotacion: &str) -> String {
    let r = "refs/remotes/origin/taskcodetwo/tareas";
    let blob = f.crudo(
        a,
        &[
            "rev-parse",
            &format!("{r}:TASK-001/planificacion/plan-final.md"),
        ],
    );
    let mensaje = format!(
        "falso\n\nPlan-Blob: {}{sobra}\nOperacion: {anotacion}",
        blob.trim()
    );
    let sha = f.crudo(
        a,
        &[
            "commit-tree",
            &format!("{r}^{{tree}}"),
            "-p",
            r,
            "-m",
            &mensaje,
        ],
    );
    let sha = sha.trim().to_owned();
    f.crudo(a, &["update-ref", r, &sha]);
    sha
}

/// H4 y `approve-pedir-cambios`: el `Plan-Blob` tiene que ser una linea
/// entera del mensaje (no una subcadena que case el `grep`) y la anotacion,
/// exactamente `approve`; solo con las dos el commit avala.
#[test]
fn trailer_en_linea_entera_y_anotacion_exacta() {
    let f = Fixture::nueva("carril-commits-falsos");
    let (_bare, a) = planificada(&f);
    guardar_plan(&f, &a, f.entorno_ssh(), &plan_redactado());
    let ana = "1001|ana";
    for (sobra, anotacion, vale) in [
        ("0", format!("approve|TASK-001|{ana}"), false),
        ("", format!("approve-pedir-cambios|TASK-001|{ana}"), false),
        ("", format!("approve|TASK-001|{ana}"), true),
    ] {
        let sha = commit_falso(&f, &a, sobra, &anotacion);
        let firma = firmas(&f, "firma.json", &[de_ana(&sha)]);
        let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &["--firma", &firma]);
        if vale {
            assert_eq!(codigo, Some(0), "{anotacion}: {v}");
        } else {
            assert_eq!(codigo, Some(3), "{sobra}/{anotacion}: {v}");
            assert_eq!(faltas(&v), ["falta:sin-aprobacion"], "{anotacion}: {v}");
        }
    }
}

/// H5: con una sola persona en la lista no hay D6a (rige D4a): riesgo alto
/// con el plan aprobado y su firma sale en verde.
#[test]
fn riesgo_alto_con_una_persona_no_da_d6a() {
    let f = Fixture::nueva("carril-d6a-una");
    let una = "---\npersonas:\n  - {id: 1001, login: \"ana\"}\n";
    let (_bare, a, sha) = aprobada_con(&f, una);
    let firma = firmas(&f, "firma.json", &[de_ana(&sha)]);
    let (codigo, v) = con_puertas(&f, &a, "TASK-001", ".github/x.yml\n", &["--firma", &firma]);
    assert_eq!(codigo, Some(0), "{v}");
    assert_eq!(tres(&v).0, "riesgo-alto", "{v}");
    assert_eq!(v["claves"]["puertas"], "ok", "{v}");
}

/// H7: una tarea troceada con un hueco de letra (010a y 010c, sin 010b) se
/// evalua entera: la parte c (feature, sin aprobar) pone el carril en
/// funcionalidad y la puerta en rojo; no se corta en el hueco.
#[test]
fn tarea_troceada_con_hueco_se_evalua_entera() {
    let f = Fixture::nueva("carril-troceo-hueco");
    let (bare, a) = planificada(&f);
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    // `plan` congelo el carril de la tarea: sin cambiarlo tambien, la parte
    // `fix` seguiria en funcionalidad.
    assert!(md.contains("\ncarril: \"funcionalidad\"\n"), "{md}");
    let parte = |id: &str, tipo: &str| {
        let texto = md
            .replace("TASK-001", id)
            .replace("\ntipo: \"feature\"\n", &format!("\ntipo: \"{tipo}\"\n"))
            .replace(
                "\ncarril: \"funcionalidad\"\n",
                &format!(
                    "\ncarril: \"{}\"\n",
                    if tipo == "fix" {
                        "fix"
                    } else {
                        "funcionalidad"
                    }
                ),
            );
        (format!("{id}/tarea.md"), texto)
    };
    f.poner(
        &a,
        &[parte("TASK-010a", "fix"), parte("TASK-010c", "feature")],
    );
    let (codigo, v) = con_puertas(&f, &a, "TASK-010", "docs/x.md\n", &[]);
    assert_eq!(codigo, Some(3), "{v}");
    assert_eq!(tres(&v).0, "funcionalidad", "{v}");
    assert_eq!(faltas(&v), ["falta:sin-aprobacion"], "{v}");
}

/// H1b (CRITICO): el sprint no dice que tareas entraron en el lote. Ni una
/// tarea dada de alta en el sprint 4 despues del `approve-hito`, ni otra
/// movida al sprint 4 editando `tarea.md`, heredan el aval aunque se les
/// copie el plan aprobado: el commit del hito tiene que haber escrito su
/// `tarea.md`. La del lote sigue en verde.
#[test]
fn approve_de_hito_solo_avala_a_las_tareas_del_lote() {
    let f = Fixture::nueva("carril-hito-lote");
    let (bare, a) = preparar_hito(&f, 1);
    let firma = con_firma(f.entorno_ssh(), &f.clave_ssh());
    let out = como_persona(&a, firma, cuenta(1001, "ana"), |e| aprobar_hito_en(e, 4));
    assert!(out.starts_with("approve ok hito=4"), "{out}");
    let sha = f.punta(&bare);
    let firmas = firmas(&f, "firma.json", &[de_ana(&sha)]);
    let (codigo, v) = con_puertas(&f, &a, "TASK-001", "crates/a.rs\n", &["--firma", &firmas]);
    assert_eq!(codigo, Some(0), "control: {v}");

    let plan_de_001 = format!("# Plan 1\n\n{}", comun::remoto::REUTILIZACION);
    // (a) Alta posterior en el sprint 4.
    let (c, out, err) = comun::correr(
        &a,
        f.entorno_ssh(),
        &[
            "new",
            "Otra",
            "--objetivo",
            "x",
            "--criterio",
            "y",
            "--sprint",
            "4",
        ],
    );
    assert_eq!(c, Some(0), "{out} {err}");
    let (c, out, err) = comun::correr(&a, f.entorno_ssh(), &["plan", "TASK-003"]);
    assert_eq!(c, Some(0), "{out} {err}");
    guardar_plan_de(&f, &a, "TASK-003", &plan_de_001);
    // (b) Otra tarea movida de sprint a mano.
    editar(&f, &a, "TASK-002", "sprint: 3", "sprint: 4");
    guardar_plan_de(&f, &a, "TASK-002", &plan_de_001);
    for tarea in ["TASK-003", "TASK-002"] {
        let (codigo, v) = con_puertas(&f, &a, tarea, "crates/a.rs\n", &["--firma", &firmas]);
        assert_eq!(codigo, Some(3), "{tarea}: {v}");
        assert_eq!(faltas(&v), ["falta:sin-aprobacion"], "{tarea}: {v}");
    }
}

/// Tipos con rama de tarea: `TIPOS` sin `release`, ordenados. `release` no
/// tiene rama de tarea: `tc2 start` la rechaza con `tipo-release`
/// (`toma/mod.rs`), asi que no se copia a ciegas.
fn tipos_de_rama_de_tarea() -> Vec<&'static str> {
    let mut v: Vec<&str> = tc2::tarea::TIPOS
        .iter()
        .copied()
        .filter(|t| *t != "release")
        .collect();
    v.sort_unstable();
    v
}

/// Lee un fichero del repo, sin CRLF.
fn del_repo(ruta: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(ruta);
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        .replace("\r\n", "\n")
}

/// Alternancia de tipos de un `(a|b|...)`, ordenada.
fn alternancia(alt: &str) -> Vec<&str> {
    let mut v: Vec<&str> = alt.split('|').collect();
    v.sort_unstable();
    v
}

/// Parte una linea de extraccion rama -> tarea en `(alternancia, grupo_id)`;
/// falla si no tiene exactamente la forma esperada.
fn regex_de_rama<'a>(fichero: &str, linea: &'a str) -> (&'a str, &'a str) {
    let forma = "id=$(printf '%s' \"$RAMA\" | sed -nE 's#^(ALT)/task-(ID)-.*#TASK-\\2#p')";
    let resto = linea
        .strip_prefix("id=$(printf '%s' \"$RAMA\" | sed -nE 's#^(")
        .and_then(|r| r.strip_suffix(")-.*#TASK-\\2#p')"))
        .unwrap_or_else(|| panic!("{fichero}: linea con /task- sin la forma `{forma}`: {linea}"));
    resto
        .split_once(")/task-(")
        .unwrap_or_else(|| panic!("{fichero}: sin `)/task-(`: {linea}"))
}

/// TASK-238 C1 y C2: toda linea con `/task-` de `.github/workflows/*.yml` es
/// la extraccion rama -> tarea, esta donde se espera (1 en `carril.yml`, 2 en
/// `revision-ia.yml`, 0 en el resto), las tres son identicas, llevan el
/// sufijo de troceo y su alternancia es `TIPOS` salvo `release`.
#[test]
fn los_regex_de_rama_de_tarea_cubren_los_tipos_salvo_release() {
    let esperados = tipos_de_rama_de_tarea();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut ficheros: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap_or_else(|e| panic!("{e}")).path())
        .filter(|p| p.extension().is_some_and(|x| x == "yml"))
        .collect();
    ficheros.sort();
    assert!(!ficheros.is_empty(), "sin workflows en {}", dir.display());
    let mut lineas: Vec<String> = Vec::new();
    for p in &ficheros {
        let nombre = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let texto = std::fs::read_to_string(p)
            .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
            .replace("\r\n", "\n");
        let propias: Vec<&str> = texto
            .lines()
            .map(str::trim)
            .filter(|l| l.contains("/task-"))
            .collect();
        let esperado = match nombre.as_str() {
            "carril.yml" => 1,
            "revision-ia.yml" => 2,
            _ => 0,
        };
        assert_eq!(
            propias.len(),
            esperado,
            "{nombre}: lineas con /task- (extraccion rama -> tarea): {propias:#?}"
        );
        for l in propias {
            let (alt, id) = regex_de_rama(&nombre, l);
            assert_eq!(
                id, "[0-9]{3,}[a-z]?",
                "{nombre}: grupo del id sin el sufijo de troceo `[a-z]?`: {l}"
            );
            assert_eq!(
                alternancia(alt),
                esperados,
                "{nombre}: la alternancia de tipos no es TIPOS salvo release: {l}"
            );
            lineas.push(l.to_owned());
        }
    }
    assert_eq!(lineas.len(), 3, "{lineas:#?}");
    assert!(
        lineas.iter().all(|l| *l == lineas[0]),
        "las tres extracciones rama -> tarea no son identicas: {lineas:#?}"
    );
}

/// TASK-236 C1: `docs/ci/carril.md` explica las puertas que impone el check
/// y como salir del verde viejo: empujar (un commit vacio vale) o relanzar
/// `verificacion`, nunca «Re-run» del run de `carril`, que corre el
/// reutilizable del disparo original. Ya no deja las puertas para despues.
#[test]
fn la_doc_del_carril_explica_las_puertas_y_el_verde_viejo() {
    let doc = del_repo("docs/ci/carril.md")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for frase in [
        "## Puertas",
        "| `falta:sin-aprobacion` |",
        "**approve del plan** vigente (`tc2 approve`). No es la review del PR.",
        "**Verde viejo.**",
        "(vale `git commit --allow-empty`) o **relanzar el run de `verificacion` del PR**",
        "**No usar «Re-run» del run de `carril`**: relanza el llamador y el SHA del reutilizable del disparo original",
        "`concurrency` evita la carrera entre dos runs del mismo head; no refresca tras un approve",
    ] {
        assert!(doc.contains(frase), "la doc no dice: {frase}");
    }
    assert!(
        !doc.contains("es de TASK-180b"),
        "la doc sigue dejando las puertas para TASK-180b"
    );
}

/// C3 de TASK-237: `docs/ci/carril.md` describe la via de escape de un
/// hotfix bloqueado (reintentar relanzando `revision-ia`, no un commit vacio
/// con D6a, y que nada de configuracion ni del agente abre la puerta), las
/// puertas nuevas y ya no deja nada «hasta TASK-237».
#[test]
fn la_doc_del_carril_explica_el_hotfix_bloqueado() {
    let doc = del_repo("docs/ci/carril.md")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for frase in [
        "## Hotfix bloqueado (via de escape)",
        "Que **si** es un bloqueo: `revision-ia: incompleta (...)`",
        "**Relanzar el run de `revision-ia` del head**",
        "No empujar un commit vacio para reintentar si el PR es de riesgo alto con dos o mas personas: el push retira la aprobacion del PR y D6a vuelve a rojo.",
        "Ninguna clave de configuracion, entrada del llamador, etiqueta del PR ni accion del agente abre la puerta",
        "| `falta:revision-ia` |",
        "| `falta:revision-ia-roja` |",
        "| `falta:revision-ia-sin-origen` |",
        "| `falta:d6a` |",
        "`falta:revision-ia-sin-leer`, `falta:d6a-sin-leer`",
        "Con D6a (riesgo alto con dos o mas personas), **relanzar `verificacion`, no empujar**",
    ] {
        assert!(doc.contains(frase), "la doc no dice: {frase}");
    }
    for viejo in [
        "revision-ia-sin-imponer",
        "d6a-sin-imponer",
        "hasta TASK-237",
    ] {
        assert!(!doc.contains(viejo), "la doc sigue diciendo: {viejo}");
    }
}

/// TASK-238 C1: `docs/ci/carril.md` nombra una sola vez la lista de tipos de
/// rama de tarea, `` `(a|b|...)/task-NNN-...` ``, y es `TIPOS` salvo
/// `release`.
#[test]
fn la_doc_del_carril_nombra_los_tipos_de_rama_de_tarea() {
    let esperados = tipos_de_rama_de_tarea();
    let doc = del_repo("docs/ci/carril.md");
    let cola = ")/task-NNN-...`";
    let total = doc.matches("/task-NNN-...`").count();
    assert_eq!(total, 1, "fragmentos `.../task-NNN-...` en la doc: {total}");
    let (antes, _) = doc
        .split_once(cola)
        .unwrap_or_else(|| panic!("la doc no tiene `(...){cola}"));
    let alt = antes
        .rsplit_once("`(")
        .map(|(_, a)| a)
        .unwrap_or_else(|| panic!("la doc no abre la lista con `(`"));
    assert_eq!(
        alternancia(alt),
        esperados,
        "la lista de la doc no es TIPOS salvo release: `({alt}{cola}"
    );
}
