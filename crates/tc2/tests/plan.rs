//! F4-1 (TASK-036): `tc2 plan` y `tc2 plan guardar` con el binario real,
//! como los lanza el agente (sin terminal: quien los lanza sale de la cache
//! de identidad), contra un remoto bare de verdad.
//!
//! Como en `tests/ciclo.rs`: `origin` apunta a `ssh://git@github.com/o/r.git`
//! y el transporte ssh se sustituye con `GIT_SSH_COMMAND`, que sirve el
//! remoto bare de la fixture.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::Path;

use comun::{
    Fixture, lanzar,
    remoto::{CONFIG_AUTOMATICO, Preparar, REUTILIZACION, editar},
    salida, texto, valor,
};

/// `tc2 <args>` en `dir` con el remoto: (codigo, la unica linea de stdout).
/// Un exito no escribe en stderr; un fallo, una linea.
fn tc2(f: &Fixture, dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    salida(&lanzar(dir, f.entorno_ssh(), args))
}

/// Los ficheros publicados bajo `TASK-NNN/planificacion/`, relativos a ella.
fn planificacion(f: &Fixture, bare: &Path, id: &str) -> Vec<String> {
    let dentro = format!("{id}/planificacion/");
    f.ficheros_estado(bare)
        .lines()
        .filter_map(|l| l.strip_prefix(&dentro).map(str::to_owned))
        .collect()
}

const FIX: &[&str] = &[
    "Arreglo",
    "--tipo",
    "fix",
    "--objetivo",
    "Que no falle",
    "--criterio",
    "no falla",
];
const FUNC: &[&str] = &[
    "Funcion",
    "--objetivo",
    "Una funcion nueva",
    "--criterio",
    "hace algo",
    "--criterio",
    "y algo mas",
];
const SIN_ENUNCIADO: &[&str] = &["Sin enunciado"];

/// Criterio 2 (E2E): una tarea fix publica solo `peticion-plan-1.md`
/// (un rol, arquitectura, sin unificador); con `--carril riesgo-alto`, las
/// cuatro peticiones de rol y la del unificador.
#[test]
fn c2_uno_en_fix_y_cuatro_mas_unificador_en_riesgo_alto() {
    let f = Fixture::nueva("plan-c2");
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[FIX, FUNC],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("plan ok id=TASK-001 commit="), "{out}");
    assert_eq!(valor(&out, "carril"), Some("fix"), "{out}");
    assert_eq!(valor(&out, "roles"), Some("arquitectura"), "{out}");
    assert_eq!(valor(&out, "forma"), Some("redaccion"), "{out}");
    assert_eq!(
        valor(&out, "peticiones"),
        Some("peticion-plan-1.md"),
        "{out}"
    );
    assert_eq!(
        planificacion(&f, &bare, "TASK-001"),
        ["brainstorm/peticion-plan-1.md", "plan-final.md"]
    );
    let p = f.publicado(
        &bare,
        "TASK-001/planificacion/brainstorm/peticion-plan-1.md",
    );
    assert!(p.contains("- Rol: `brainstorm-arquitectura`"), "{p}");
    assert!(p.contains("> Dado lo que ya existe, ¿donde encaja este cambio y que forma tiene?"));

    let (c, out) = tc2(
        &f,
        &a,
        &["plan", "--json", "TASK-002", "--carril", "riesgo-alto"],
    );
    assert_eq!(c, Some(0), "{out}");
    let j: serde_json::Value = serde_json::from_str(&out).unwrap();
    let v = &j["claves"];
    assert_eq!(v["carril"], "riesgo-alto", "{out}");
    assert_eq!(v["forma"], "unificador", "{out}");
    assert_eq!(
        v["roles"],
        serde_json::json!(["arquitectura", "riesgos", "testing", "dominio"])
    );
    let b = "brainstorm/";
    assert_eq!(
        planificacion(&f, &bare, "TASK-002"),
        [
            format!("{b}peticion-brainstorm-arquitectura-1.md"),
            format!("{b}peticion-brainstorm-dominio-1.md"),
            format!("{b}peticion-brainstorm-riesgos-1.md"),
            format!("{b}peticion-brainstorm-testing-1.md"),
            format!("{b}peticion-unificador-1.md"),
            "plan-final.md".to_owned(),
        ]
    );
    let u = f.publicado(
        &bare,
        "TASK-002/planificacion/brainstorm/peticion-unificador-1.md",
    );
    assert!(u.contains("- Rol: `brainstorm-unificador`"), "{u}");
}

/// `tc2 <args>` como [`tc2`], con la carpeta de Claude Code `claude`.
fn tc2_claude(f: &Fixture, dir: &Path, claude: &Path, args: &[&str]) -> (Option<i32>, String) {
    let mut e = f.entorno_ssh();
    e.push(("CLAUDE_CONFIG_DIR".into(), claude.as_os_str().to_owned()));
    let o = lanzar(dir, e, args);
    let out = texto(&o.stdout);
    assert_eq!(out.lines().count(), 1, "{out}");
    (o.status.code(), out.trim_end().to_owned())
}

/// F4-6, criterio 2 (E2E): el modelo cambia con el carril y la complejidad
/// y queda anotado por rol. Una `fix` simple: diseno e implementacion
/// `sonnet` (M02), un rol, su agente del inventario y el modelo en la
/// peticion; con `--carril riesgo-alto`: `opus` en los dos (M07), los
/// cuatro roles y el unificador, cada peticion con su agente y su modelo.
#[test]
fn plan_anota_modelos_distintos() {
    let f = Fixture::nueva("plan-modelos");
    let claude = comun::claude_con_brainstorm(&f.raiz, &[]);
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[FIX, FUNC],
        ..Default::default()
    });
    let (c, out) = tc2_claude(&f, &a, &claude, &["plan", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "modelo-diseno"), Some("sonnet"), "{out}");
    assert_eq!(
        valor(&out, "modelo-implementacion"),
        Some("sonnet"),
        "{out}"
    );
    assert_eq!(valor(&out, "dominios"), Some("ninguno"), "{out}");
    assert_eq!(valor(&out, "avisos"), Some(""), "{out}");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(
        md.contains("  diseno: {modelo: \"sonnet\", skills: [], regla: null, agentes: [\"taskcodetwo:brainstorm-arquitectura\"], reglas: [\"M02\", \"S02\"], inventario: \""),
        "{md}"
    );
    assert!(
        md.contains("  implementacion: {modelo: \"sonnet\", skills: [], regla: null, reglas: [\"M02\"], inventario: \""),
        "{md}"
    );
    let p = f.publicado(
        &bare,
        "TASK-001/planificacion/brainstorm/peticion-plan-1.md",
    );
    assert!(
        p.contains("- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `sonnet`"),
        "{p}"
    );

    let (c, out) = tc2_claude(
        &f,
        &a,
        &claude,
        &["plan", "TASK-002", "--carril", "riesgo-alto"],
    );
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "modelo-diseno"), Some("opus"), "{out}");
    assert_eq!(valor(&out, "modelo-implementacion"), Some("opus"), "{out}");
    let md = f.publicado(&bare, "TASK-002/tarea.md");
    assert!(
        md.contains("  diseno: {modelo: \"opus\", skills: [], regla: null, agentes: [\"taskcodetwo:brainstorm-arquitectura\", \"taskcodetwo:brainstorm-riesgos\", \"taskcodetwo:brainstorm-testing\", \"taskcodetwo:brainstorm-dominio\", \"taskcodetwo:brainstorm-unificador\"], reglas: [\"M07\", \"S02\", \"S05\"]"),
        "{md}"
    );
    assert!(md.contains("  implementacion: {modelo: \"opus\""), "{md}");
    let u = f.publicado(
        &bare,
        "TASK-002/planificacion/brainstorm/peticion-unificador-1.md",
    );
    assert!(
        u.contains("lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`"),
        "{u}"
    );
    let r = f.publicado(
        &bare,
        "TASK-002/planificacion/brainstorm/peticion-brainstorm-dominio-1.md",
    );
    assert!(
        r.contains("lanzalo con el agente `taskcodetwo:brainstorm-dominio` y el modelo `opus`"),
        "{r}"
    );
}

/// Criterio 3 (E2E): `plan` publica en `TASK-NNN/planificacion/`, deja la
/// tarea `en-diseno` con el carril y el modo congelados y su fila de
/// transicion; repetir da `sin-cambios` sin tocar el remoto; subir el
/// carril abre la ronda 2 sin pisar el `plan-final.md` ya guardado.
#[test]
fn c3_publica_congela_y_repetir_no_cambia_nada() {
    let f = Fixture::nueva("plan-c3");
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[FUNC],
        ..Default::default()
    });
    let antes = f.publicado(&bare, "TASK-001/tarea.md");
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "modo"), Some("automatico"), "{out}");
    assert_eq!(valor(&out, "ronda"), Some("1"), "{out}");
    let md = f.publicado(&bare, "TASK-001/tarea.md");
    assert!(
        md.contains("\ncarril: \"funcionalidad\"\nestado: \"en-diseno\"\n"),
        "{md}"
    );
    assert!(antes.contains("\ncarril: null\nestado: \"planificada\"\n"));
    let fila = md.lines().last().unwrap();
    assert!(
        fila.ends_with(&format!(
            " | plan | automatico | agente | {} |",
            tc2::VERSION
        )),
        "{fila}"
    );
    let esqueleto = f.publicado(&bare, "TASK-001/planificacion/plan-final.md");
    assert!(
        esqueleto.starts_with("# Plan — TASK-001: Funcion\n"),
        "{esqueleto}"
    );
    assert!(esqueleto.contains("\nDuracion estimada: N min\n"));

    // Repetir: sin cambios y la punta del estado igual.
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.starts_with("plan sin-cambios id=TASK-001"), "{out}");
    assert_eq!(valor(&out, "ronda"), Some("1"), "{out}");
    assert_eq!(f.punta(&bare), p);

    // Un plan guardado no se pisa al volver a planificar con mas roles.
    let fuera = f.raiz.join("plan.md");
    // Con la reutilizacion rellena: sin aviso (TASK-256), una sola linea.
    let mi_plan = format!("# Mi plan\n\n{REUTILIZACION}");
    std::fs::write(&fuera, &mi_plan).unwrap();
    let (c, out) = tc2(
        &f,
        &a,
        &[
            "plan",
            "guardar",
            "TASK-001",
            "plan-final.md",
            fuera.to_str().unwrap(),
        ],
    );
    assert_eq!(c, Some(0), "{out}");
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001", "--carril", "riesgo-alto"]);
    assert_eq!(c, Some(0), "{out}");
    assert_eq!(valor(&out, "ronda"), Some("2"), "{out}");
    assert_eq!(valor(&out, "modo"), Some("automatico"), "{out}");
    assert_eq!(
        f.publicado(&bare, "TASK-001/planificacion/plan-final.md"),
        mi_plan
    );
    let r2 = f.publicado(
        &bare,
        "TASK-001/planificacion/brainstorm/peticion-unificador-2.md",
    );
    assert!(r2.contains("re-planificacion"), "{r2}");
    // Bajar el carril se rechaza sin escribir.
    let p = f.punta(&bare);
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001", "--carril", "fix"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("carril-baja"), "{out}");
    assert_eq!(f.punta(&bare), p);
}

/// Criterio 3 (E2E): un enunciado que no vale (el de la plantilla) da
/// `rechazada` sin escribir nada.
#[test]
fn c3_enunciado_invalido_rechazada_sin_escribir() {
    let f = Fixture::nueva("plan-enunciado");
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[SIN_ENUNCIADO],
        ..Default::default()
    });
    let antes = f.huella(&bare, &a);
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(out, "plan rechazada id=TASK-001 motivo=objetivo-vacio");
    assert_eq!(f.huella(&bare, &a), antes);
    assert!(planificacion(&f, &bare, "TASK-001").is_empty());
    assert!(
        f.publicado(&bare, "TASK-001/tarea.md")
            .contains("estado: \"planificada\"")
    );
}

/// Criterio 3 (E2E): `plan guardar` publica `plan-final.md` y la salida de
/// un rol lanzado; repetir da `sin-cambios`; un destino fuera de la lista
/// es `uso` sin tocar nada.
#[test]
fn c3_plan_guardar_publica_y_rechaza_destinos_fuera_de_la_lista() {
    let f = Fixture::nueva("plan-guardar");
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[FUNC],
        ..Default::default()
    });
    let fuera = f.raiz.join("salida.md");
    std::fs::write(
        &fuera,
        format!("# Plan\n\nhecho\n\n{REUTILIZACION}").replace('\n', "\r\n"),
    )
    .unwrap();
    let ruta = fuera.to_str().unwrap();
    // Antes de planificar no esta en diseno.
    let (c, out) = tc2(
        &f,
        &a,
        &["plan", "guardar", "TASK-001", "plan-final.md", ruta],
    );
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("estado-no-valido"), "{out}");
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001", "--carril", "riesgo-alto"]);
    assert_eq!(c, Some(0), "{out}");
    let (c, out) = tc2(
        &f,
        &a,
        &["plan", "guardar", "TASK-001", "plan-final.md", ruta],
    );
    assert_eq!(c, Some(0), "{out}");
    assert!(
        out.starts_with("plan ok id=TASK-001 destino=plan-final.md commit="),
        "{out}"
    );
    assert_eq!(
        f.publicado(&bare, "TASK-001/planificacion/plan-final.md"),
        format!("# Plan\n\nhecho\n\n{REUTILIZACION}")
    );
    let (c, out) = tc2(
        &f,
        &a,
        &["plan", "guardar", "TASK-001", "plan-final.md", ruta],
    );
    assert_eq!(c, Some(0), "{out}");
    assert!(
        out.starts_with("plan sin-cambios id=TASK-001 destino=plan-final.md"),
        "{out}"
    );
    let salida = "brainstorm/salida-brainstorm-riesgos-1.md";
    let (c, out) = tc2(&f, &a, &["plan", "guardar", "TASK-001", salida, ruta]);
    assert_eq!(c, Some(0), "{out}");
    assert!(
        f.publicado(&bare, &format!("TASK-001/planificacion/{salida}"))
            .contains("hecho")
    );
    // La salida de un rol que no se lanzo en esa ronda.
    let (c, out) = tc2(
        &f,
        &a,
        &[
            "plan",
            "guardar",
            "TASK-001",
            "brainstorm/salida-brainstorm-riesgos-2.md",
            ruta,
        ],
    );
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("sin-peticion"), "{out}");
    let antes = f.huella(&bare, &a);
    for destino in [
        "tarea.md",
        "../TASK-002/tarea.md",
        "brainstorm/peticion-plan-1.md",
        "otro.md",
    ] {
        let (c, out) = tc2(&f, &a, &["plan", "guardar", "TASK-001", destino, ruta]);
        assert_eq!(c, Some(2), "{destino}: {out}");
        assert_eq!(out, "plan uso motivo=destino-invalido", "{destino}");
    }
    assert_eq!(f.huella(&bare, &a), antes);
}

/// MEN-1 y MEN-2 de la revision: la tarea de otra persona no se guarda
/// (`de-otra-persona` con su login); con el plan aprobado, ni `plan` ni
/// `plan guardar` cambian nada (`plan-aprobado`).
#[test]
fn men_otra_persona_y_plan_aprobado() {
    let f = Fixture::nueva("plan-men");
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[FUNC],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let fuera = f.raiz.join("plan.md");
    std::fs::write(&fuera, "# Plan\n").unwrap();
    let ruta = fuera.to_str().unwrap();
    editar(
        &f,
        &a,
        "TASK-001",
        "asignado_a: null",
        "asignado_a: {id: 1002, login: \"beto\"}",
    );
    let p = f.punta(&bare);
    let (c, out) = tc2(
        &f,
        &a,
        &["plan", "guardar", "TASK-001", "plan-final.md", ruta],
    );
    assert_eq!(c, Some(3), "{out}");
    assert_eq!(valor(&out, "motivo"), Some("de-otra-persona"), "{out}");
    assert_eq!(valor(&out, "asignado"), Some("beto"), "{out}");
    assert_eq!(f.punta(&bare), p);
    editar(
        &f,
        &a,
        "TASK-001",
        "asignado_a: {id: 1002, login: \"beto\"}",
        "asignado_a: {id: 1001, login: \"ana\"}",
    );
    editar(
        &f,
        &a,
        "TASK-001",
        "plan_aprobado: false",
        "plan_aprobado: true",
    );
    let p = f.punta(&bare);
    for args in [
        vec!["plan", "guardar", "TASK-001", "plan-final.md", ruta],
        vec!["plan", "TASK-001"],
        vec!["plan", "TASK-001", "--carril", "riesgo-alto"],
    ] {
        let (c, out) = tc2(&f, &a, &args);
        assert_eq!(c, Some(3), "{args:?}: {out}");
        assert_eq!(valor(&out, "motivo"), Some("plan-aprobado"), "{out}");
    }
    assert_eq!(f.punta(&bare), p);
}

// --- TASK-256: fricciones 37 a 40 ---

/// Una funcionalidad cuyo criterio cita `.github/workflows` en prosa: el
/// aviso de workflows no lee los criterios, solo el plan.
const CON_WORKFLOWS_EN_CRITERIO: &[&str] = &[
    "Funcion",
    "--objetivo",
    "Una funcion nueva",
    "--criterio",
    "no toca .github/workflows/ci.yml",
];

/// C1 (E2E): `start` de una funcionalidad en diseno sin `approve` se
/// rechaza con `plan-sin-firmar` y `arreglo=tc2 approve`, un diagnostico que
/// nombra `tc2 approve TASK-001`, y sin tocar el estado, ni crear la rama ni
/// el worktree.
#[test]
fn start_sin_plan_aprobado_se_rechaza_sin_cambiar_nada() {
    let f = Fixture::nueva("plan-start-sin-firmar");
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[FUNC],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001"]);
    assert_eq!(c, Some(0), "{out}");
    let antes = (f.huella(&bare, &a), f.publicado(&bare, "TASK-001/tarea.md"));
    let (c, out, err) = comun::correr(&a, f.entorno_ssh(), &["start", "TASK-001"]);
    assert_eq!(c, Some(3), "{out}{err}");
    assert_eq!(
        out.trim_end(),
        "start rechazada id=TASK-001 motivo=plan-sin-firmar arreglo=tc2%20approve"
    );
    assert!(err.contains("tc2 approve TASK-001"), "{err}");
    assert_eq!(
        (f.huella(&bare, &a), f.publicado(&bare, "TASK-001/tarea.md")),
        antes
    );
    assert!(!a.join(".taskcodetwo/worktrees/TASK-001").exists());
}

/// C4 y C2 (E2E): `plan guardar` de `plan-final.md` publica (codigo 0) y
/// avisa sin `## Reutilizacion (Regla 4D)` rellena (falta, con el hueco del
/// esqueleto o con el titulo con tilde; tambien si ya estaba igual) y cuando
/// el plan cita entre comillas invertidas una ruta de `.github/workflows`;
/// la de un rol nunca avisa, ni una ruta de `.github` fuera de `workflows`,
/// ni la prosa, ni el criterio de la tarea.
#[test]
fn plan_guardar_avisa_de_la_reutilizacion_y_de_workflows() {
    let f = Fixture::nueva("plan-guardar-avisos");
    let (_, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[CON_WORKFLOWS_EN_CRITERIO],
        ..Default::default()
    });
    let (c, out) = tc2(&f, &a, &["plan", "TASK-001", "--carril", "riesgo-alto"]);
    assert_eq!(c, Some(0), "{out}");
    let hueco = format!(
        "## Reutilizacion (Regla 4D)\n\n{}\n",
        tc2::plan::plantillas::HUECO_REUTILIZACION
    );
    let tilde = "## Reutilización (Regla 4D)\n\n- `Cuerpo::seccion`\n";
    let wf = "Se cambia `.github/workflows/ci.yml:12`.\n";
    let sin_wf =
        "Se cambia `.github/CODEOWNERS` y `crates/tc2/src/x.rs`; nada en .github/workflows.\n";
    let reu = "plan-sin-reutilizacion-4d";
    let wfs = "workflows-los-sube-la-persona";
    let casos: [(&str, String, &[&str]); 8] = [
        ("plan-final.md", "# Plan\n".to_owned(), &[reu]),
        ("plan-final.md", format!("# Plan\n\n{hueco}"), &[reu]),
        ("plan-final.md", format!("# Plan\n\n{tilde}"), &[reu]),
        ("plan-final.md", format!("# Plan\n\n{tilde}"), &[reu]),
        ("plan-final.md", format!("# Plan\n\n{REUTILIZACION}"), &[]),
        (
            "plan-final.md",
            format!("# Plan\n\n{sin_wf}\n{REUTILIZACION}"),
            &[],
        ),
        (
            "plan-final.md",
            format!("# Plan\n\n{wf}\n{hueco}"),
            &[reu, wfs],
        ),
        (
            "brainstorm/salida-brainstorm-riesgos-1.md",
            format!("# Salida\n\n{wf}"),
            &[],
        ),
    ];
    for (n, (destino, texto, esperados)) in casos.into_iter().enumerate() {
        let fuera = f.raiz.join(format!("plan-{n}.md"));
        std::fs::write(&fuera, &texto).unwrap();
        let args = [
            "plan",
            "guardar",
            "TASK-001",
            destino,
            fuera.to_str().unwrap(),
        ];
        let (c, out, err) = comun::correr(&a, f.entorno_ssh(), &args);
        assert_eq!(c, Some(0), "{n}: {out}{err}");
        let avisos = comun::avisos_persona(&out, &err);
        assert_eq!(
            valor(&out, "avisos"),
            (!esperados.is_empty())
                .then(|| esperados.join(","))
                .as_deref(),
            "{n}: {out}"
        );
        assert_eq!(
            avisos.contains("## Reutilizacion (Regla 4D)")
                && avisos.contains("antes de que la persona lance approve"),
            esperados.contains(&reu),
            "{n}: {avisos}"
        );
        assert_eq!(
            avisos.contains(".github/workflows/ci.yml") && avisos.contains("git push"),
            esperados.contains(&wfs),
            "{n}: {avisos}"
        );
    }
}

/// C3 (E2E): `plan` sin terminal y sin identidad guardada sigue con la
/// misma linea y su diagnostico dice como lanzar `tc2 identidad` (en el
/// terminal de la persona, no en el del agente, por clon, GitHub o GitLab),
/// sin volcar el token del entorno ni el `PATH`.
#[test]
fn plan_sin_identidad_dice_como_lanzar_identidad_sin_filtrar_el_token() {
    let f = Fixture::nueva("plan-sin-identidad");
    let (bare, _) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[FUNC],
        ..Default::default()
    });
    let b = f.clon_github(&bare, "b");
    let token = "ghp_supersecreto0256";
    for (idioma, agente, clon) in [
        ("es", "no en la del agente", "clon"),
        ("en", "not the agent's", "clone"),
    ] {
        let mut e = f.entorno_ssh();
        e.push(("TC2_TOKEN_PERSONA".into(), token.into()));
        e.push((tc2::i18n::VARIABLE.into(), idioma.into()));
        let path = std::env::var("PATH").unwrap_or_default();
        let (c, out, err) = comun::correr(&b, e, &["plan", "TASK-001"]);
        assert_eq!(c, Some(3), "{out}{err}");
        assert_eq!(
            out.trim_end(),
            "plan rechazada id=TASK-001 motivo=identidad cache=falta"
        );
        for buscado in ["tc2 identidad", "TC2_TOKEN_PERSONA", agente, clon, "GitLab"] {
            assert!(err.contains(buscado), "{idioma}: falta {buscado}: {err}");
        }
        for salida in [&out, &err] {
            assert!(!salida.contains(token), "{idioma}: token filtrado");
            assert!(path.is_empty() || !salida.contains(&path), "{idioma}: PATH");
        }
    }
}
