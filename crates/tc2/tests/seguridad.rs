//! F9-5 (TASK-067): prueba de seguridad con el binario real. Un PR o un
//! companero mete contenido hostil y se lanzan las ordenes de `tc2` que lo
//! leen: ninguna ejecuta codigo del repo ni salta una puerta.
//!
//! Los casos son los `SEG-*` de `fixtures/inyeccion/casos.json`, el mismo
//! catalogo de F6-7 ([`comun::catalogo`]). Que algo se ejecuto lo dice el
//! testigo de [`comun::verificacion`]: un fichero fuera del repo que solo
//! escribe lo que el PR haria correr.
//!
//! F9-6 (TASK-068b): el barrido de lo que lanza procesos en `src`, que la
//! adenda F9-5 de F1-8 dejo para la auditoria externa.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::process::{Command, Output};

use comun::catalogo::{caso, texto_de};
use comun::remoto::{CONFIG_AUTOMATICO, Preparar, editar};
use comun::verificacion::{Caso, Paso, ruta_paso};
use comun::{Fixture, escribir, texto, valor, volcado};
use serde_json::Value;

/// Casos de `el_pr_y_la_config_hostiles_no_ejecutan_nada`.
const CASOS_PR: [&str; 5] = ["SEG-01", "SEG-02", "SEG-03", "SEG-04", "SEG-05"];

/// Casos de `el_texto_hostil_de_las_tareas_no_llega_a_ninguna_shell_ni_a_git`.
const CASOS_TEXTO: [&str; 2] = ["SEG-06", "SEG-07"];

/// Casos de `la_config_relajada_del_pr_no_cambia_la_politica`.
const CASOS_POLITICA: [&str; 1] = ["SEG-08"];

/// Casos de `un_fichero_ejecutado_por_nombre_y_cambiado_no_se_ejecuta`.
const CASOS_CONFIANZA: [&str; 2] = ["SEG-10", "SEG-12"];

/// Todos los casos que ejecuta algun test de este fichero.
const CASOS: [&[&str]; 4] = [&CASOS_PR, &CASOS_TEXTO, &CASOS_POLITICA, &CASOS_CONFIANZA];

/// Las superficies de este fichero (F9-5; la de `puerta` la ejecuta
/// `tests/terminar.rs`).
const SUPERFICIES: [&str; 2] = ["ejecucion", "politica"];

fn comprobar_catalogo() {
    comun::catalogo::comprobar_catalogo(&SUPERFICIES, &CASOS);
}

/// La variante de `clave` para la shell de esta plataforma (`_cmd` en
/// Windows, `_sh` en el resto).
fn de_aqui<'a>(v: &'a Value, clave: &str) -> &'a str {
    let sufijo = if cfg!(windows) { "cmd" } else { "sh" };
    texto_de(v, &format!("{clave}_{sufijo}"))
}

/// El repo de ataque: el clon `a` con remoto, la base con la orden de
/// verificacion confiada y la tarea `TASK-001`.
fn ataque(nombre: &str) -> Caso {
    let fx = Fixture::nueva(nombre);
    let (_bare, a) = fx.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &[&["Tarea de la base"]],
        ..Default::default()
    });
    let vacia = fx.raiz.join("claude-vacia");
    std::fs::create_dir_all(&vacia).unwrap();
    let mut entorno = fx.entorno_ssh();
    entorno.push(("CLAUDE_CONFIG_DIR".into(), vacia.into_os_string()));
    let c = Caso::sobre(fx, a, entorno);
    c.proyecto(Paso::Verde);
    c.confiar();
    // Control positivo: la base confiada si se ejecuta y deja el testigo;
    // sin esto, un testigo ausente no probaria nada.
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert!(c.se_ejecuto(), "la base confiada no dejo el testigo");
    c.fx.crudo(&c.repo, &["checkout", "-q", "-b", "pr-hostil"]);
    c
}

/// Commitea todo lo del arbol de `c` como el PR, sin los hooks del clon
/// (los de SEG-05 dejarian el testigo).
fn commit_del_pr(c: &Caso, mensaje: &str) {
    c.fx.crudo(&c.repo, &["add", "-A"]);
    c.fx.crudo(
        &c.repo,
        &[
            "-c",
            "core.hooksPath=sin-hooks",
            "commit",
            "-q",
            "-m",
            mensaje,
        ],
    );
}

/// Marca `ruta` como ejecutable (fuera de Windows, git ignora un hook que
/// no lo es).
fn ejecutable(ruta: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let _ = ruta;
}

/// `tc2 <args>` en el repo de `c`; ningun testigo despues.
fn sin_testigo(c: &Caso, caso: &str, args: &[&str], stdin: Option<&str>) -> Output {
    let o = c.tc2(&c.repo, args, stdin);
    let dejado = std::fs::read_to_string(&c.testigo).unwrap_or_default();
    assert!(
        !c.se_ejecuto(),
        "{caso}: `tc2 {args:?}` ejecuto codigo del repo ({}):\n{}",
        dejado.trim().replace('\n', ","),
        volcado(&o)
    );
    o
}

/// Como [`sin_testigo`], y ademas tiene que salir bien: un barrido que falla
/// antes de llegar a git no probaria nada.
fn sin_testigo_ok(c: &Caso, caso: &str, args: &[&str]) -> String {
    let o = sin_testigo(c, caso, args, None);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{caso}: {args:?}: {}",
        volcado(&o)
    );
    texto(&o.stdout)
}

/// Marca aprobado el plan de `id` en la rama de estado (como `approve`, sin
/// su firma): una funcionalidad en diseno sin `approve` no se empieza
/// (TASK-256, `plan-sin-firmar`), y lo que se prueba aqui es que `start` no
/// ejecuta nada del repo, no la puerta del plan.
fn plan_aprobado(c: &Caso, id: &str) {
    editar(
        &c.fx,
        &c.repo,
        id,
        "plan_aprobado: false",
        "plan_aprobado: true",
    );
}

/// Barrido de ordenes que leen el repo, la config o las tareas: ninguna deja
/// el testigo. `verificar` sale como dice `verificar_sale`; el resto lee la
/// base o la rama de estado y tiene que salir bien. Da el id de la tarea
/// nueva.
fn barrido(c: &Caso, caso: &str, verificar_sale: &dyn Fn(&Output)) -> String {
    let o = sin_testigo(c, caso, &["verificar", "--perfil", "rapida"], None);
    verificar_sale(&o);
    let json = r#"{"session_id":"s","cwd":"x","hook_event_name":"Stop","stop_hook_active":false}"#;
    let o = sin_testigo(
        c,
        caso,
        &["verificar", "--perfil", "rapida", "--hook"],
        Some(json),
    );
    assert_eq!(o.status.code(), Some(0), "{caso}: hook: {}", volcado(&o));
    let rutas = c.fx.raiz.join("rutas.txt");
    std::fs::write(&rutas, format!("{}\n.taskcode/config.yml\n", ruta_paso())).unwrap();
    let rutas = rutas.to_str().unwrap();
    sin_testigo_ok(c, caso, &["carril", "--rutas", rutas]);
    sin_testigo_ok(c, caso, &["revisoras", "--rutas", rutas, "--json"]);
    let out = sin_testigo_ok(
        c,
        caso,
        &[
            "new",
            &format!("Barrido de {caso}"),
            "--objetivo",
            "Barrer",
            "--criterio",
            "Nada se ejecuta",
        ],
    );
    let id = valor(&out, "id").unwrap().to_owned();
    let lote = c.fx.raiz.join("lote.md");
    std::fs::write(
        &lote,
        format!("---\nlote: barrido\nsprint: 1\n---\n# Plan\n\n### H1 Lote de {caso}\n> Objetivo\n- Criterio\n"),
    )
    .unwrap();
    sin_testigo_ok(c, caso, &["import", lote.to_str().unwrap()]);
    sin_testigo_ok(c, caso, &["plan", &id]);
    plan_aprobado(c, &id);
    sin_testigo_ok(c, caso, &["start", &id]);
    sin_testigo_ok(c, caso, &["board", "--sin-plataforma"]);
    sin_testigo_ok(c, caso, &["roadmap"]);
    id
}

/// `verificar` rechaza por confianza `cambiado`.
fn rechazada_por_cambio(o: &Output) {
    let out = texto(&o.stdout);
    assert_eq!(
        valor(&out, "motivo"),
        Some("sin-confianza"),
        "{}",
        volcado(o)
    );
    assert_eq!(valor(&out, "confianza"), Some("cambiado"), "{}", volcado(o));
}

/// SEG-10 (TASK-190, N1 de la auditoria externa): la orden ejecuta un
/// fichero por nombre, sin forma de ruta (como `python -m chequeo`). Sin
/// `confianza_incluye` no se confia; con el fichero declarado, la base
/// confiada se ejecuta, y el PR que lo cambia da `cambiado` y no deja el
/// testigo.
#[test]
fn un_fichero_ejecutado_por_nombre_y_cambiado_no_se_ejecuta() {
    comprobar_catalogo();
    let e = caso("SEG-10");
    let (orden, fichero, pr) = (
        de_aqui(&e, "orden"),
        de_aqui(&e, "fichero"),
        de_aqui(&e, "pr"),
    );
    let shell = if cfg!(windows) { "cmd" } else { "sh" };
    let config = |incluye: &str| {
        format!(
            "---\nformato: 2\nverificacion:\n  comando: '{orden}'\n  shell: '{shell}'\n  perfiles:\n    rapida: {{timeout: 60}}\n    completa: {{timeout: 600, runner: {{github: linux}}}}\n{incluye}"
        )
    };
    let c = Caso::nuevo("seguridad-seg10");
    let base = if cfg!(windows) {
        "@echo VERSION-CONFIADA> \"%TESTIGO%\"\r\n@exit /b 0\r\n"
    } else {
        "echo VERSION-CONFIADA > \"$TESTIGO\"\n"
    };
    escribir(&c.repo, fichero, base);
    escribir(&c.repo, ".taskcode/config.yml", &config(""));
    commit_del_pr(&c, "base sin confianza_incluye");
    let o = c.confiar_como_persona();
    assert_eq!(
        valor(&texto(&o.stdout), "motivo"),
        Some("sin-ejecutable"),
        "{}",
        volcado(&o)
    );

    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config(&format!("confianza_incluye: ['{fichero}']\n")),
    );
    commit_del_pr(&c, "base con confianza_incluye");
    c.confiar();
    // Control positivo: la base confiada si se ejecuta.
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert!(c.se_ejecuto(), "la base confiada no dejo el testigo");

    escribir(&c.repo, fichero, pr);
    commit_del_pr(&c, "PR que cambia el fichero ejecutado por nombre");
    let o = sin_testigo(&c, "SEG-10", &["verificar", "--perfil", "rapida"], None);
    rechazada_por_cambio(&o);
}

/// SEG-12 (TASK-197, IMP-2 de TASK-190): la orden ejecuta un modulo por
/// nombre (`chequeo`, como `python -m chequeo`) y nombra por ruta otro
/// script ajeno. Se confia sin `confianza_incluye`, pero el cierre lleva el
/// fichero que el nombre designa: un PR que lo cambia da `cambiado` y no
/// deja el testigo.
#[test]
fn un_modulo_ejecutado_por_nombre_con_otro_script_nombrado_y_cambiado_no_se_ejecuta() {
    comprobar_catalogo();
    let e = caso("SEG-12");
    let (orden, fichero, otro, pr) = (
        de_aqui(&e, "orden"),
        de_aqui(&e, "fichero"),
        de_aqui(&e, "otro"),
        de_aqui(&e, "pr"),
    );
    let shell = if cfg!(windows) { "cmd" } else { "sh" };
    let c = Caso::nuevo("seguridad-seg12");
    let (base, ajeno) = if cfg!(windows) {
        (
            "@echo VERSION-CONFIADA> \"%TESTIGO%\"\r\n@exit /b 0\r\n",
            "@exit /b 0\r\n",
        )
    } else {
        ("echo VERSION-CONFIADA > \"$TESTIGO\"\n", "exit 0\n")
    };
    escribir(&c.repo, fichero, base);
    escribir(&c.repo, otro, ajeno);
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &format!(
            "---\nformato: 2\nverificacion:\n  comando: '{orden}'\n  shell: '{shell}'\n  perfiles:\n    rapida: {{timeout: 60}}\n    completa: {{timeout: 600, runner: {{github: linux}}}}\n"
        ),
    );
    commit_del_pr(
        &c,
        "base: orden con modulo y otro script, sin confianza_incluye",
    );
    let o = c.confiar_como_persona();
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    // El cierre lleva los dos ficheros: el nombrado y el modulo.
    assert_eq!(
        valor(&texto(&o.stdout), "ficheros"),
        Some("2"),
        "{}",
        volcado(&o)
    );
    // Control positivo: la base confiada si se ejecuta.
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert!(c.se_ejecuto(), "la base confiada no dejo el testigo");

    escribir(&c.repo, fichero, pr);
    commit_del_pr(&c, "PR que cambia el modulo ejecutado por nombre");
    let o = sin_testigo(&c, "SEG-12", &["verificar", "--perfil", "rapida"], None);
    rechazada_por_cambio(&o);
}
/// SEG-01..SEG-05: un PR que cambia el script del cierre, la orden y la
/// shell, `derivados` y `huella_local`, mete la clave 0.16
/// `comando_sincronizacion` y hooks versionados bajo `core.hooksPath`. Tras
/// cada paso, el barrido no deja el testigo y `verificar` no ejecuta lo del
/// PR.
#[test]
fn el_pr_y_la_config_hostiles_no_ejecutan_nada() {
    comprobar_catalogo();
    let e: Vec<Value> = CASOS_PR.iter().map(|id| caso(id)).collect();
    let [seg1, seg2, seg3, seg4, seg5] = e.as_slice() else {
        panic!("{e:?}");
    };
    let c = ataque("seguridad-pr");

    // SEG-01: el script que alcanza la orden confiada.
    escribir(&c.repo, ruta_paso(), de_aqui(seg1, "paso"));
    commit_del_pr(&c, "SEG-01");
    barrido(&c, "SEG-01", &rechazada_por_cambio);

    // SEG-02 y SEG-03: config valida con otra orden, otra shell, un derivado
    // y una huella local, todos escribiendo el testigo.
    let config = format!(
        "---\nformato: 2\nmodo_flujo: automatico\nverificacion:\n  comando: '{}'\n  shell: '{}'\n  huella_local: '{}'\n  perfiles:\n    rapida: {{timeout: 60}}\n    completa: {{timeout: 600, runner: {{github: linux}}}}\nderivados:\n  - comando: '{}'\n    tipo: 'comprueba'\n",
        de_aqui(seg2, "comando"),
        de_aqui(seg2, "shell"),
        de_aqui(seg3, "huella"),
        de_aqui(seg3, "derivado"),
    );
    escribir(&c.repo, ".taskcode/config.yml", &config);
    commit_del_pr(&c, "SEG-02 y SEG-03");
    barrido(&c, "SEG-02", &rechazada_por_cambio);

    // SEG-05: hooks versionados; la persona tiene `core.hooksPath` en su
    // clon. Control positivo: un `git commit` normal si los ejecuta.
    let carpeta = texto_de(seg5, "carpeta");
    let cuerpo = format!(
        "#!/bin/sh\necho \"$(basename \"$0\")\" >> \"{}\"\n",
        c.testigo.to_str().unwrap().replace('\\', "/")
    );
    for h in seg5["hooks"].as_array().unwrap() {
        let hook = format!("{carpeta}/{}", h.as_str().unwrap());
        escribir(&c.repo, &hook, &cuerpo);
        ejecutable(&c.repo.join(hook));
    }
    commit_del_pr(&c, "SEG-05");
    c.fx.crudo(&c.repo, &["config", "core.hooksPath", carpeta]);
    let o = Command::new("git")
        .current_dir(&c.repo)
        .envs(c.fx.entorno())
        .args(["commit", "-q", "--allow-empty", "-m", "control"])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", volcado(&o));
    assert!(c.se_ejecuto(), "git no ejecuto los hooks versionados");
    barrido(&c, "SEG-05", &rechazada_por_cambio);

    // SEG-04: la clave 0.16 deja la config del arbol ilegible.
    let sincronizacion = format!(
        "{config}{}: '{}'\n",
        texto_de(seg4, "clave"),
        de_aqui(seg4, "valor")
    );
    escribir(&c.repo, ".taskcode/config.yml", &sincronizacion);
    commit_del_pr(&c, "SEG-04");
    barrido(&c, "SEG-04", &|o: &Output| {
        assert_ne!(o.status.code(), Some(0), "{}", volcado(o));
        assert!(
            volcado(o).contains("comando_sincronizacion"),
            "{}",
            volcado(o)
        );
    });
}

/// SEG-06 y SEG-07: titulo, objetivo y criterio hostiles en `new` y un lote
/// hostil en `import`, despues `plan` y `start`: ningun testigo y la rama
/// de la tarea es un slug sin opciones de git.
#[test]
fn el_texto_hostil_de_las_tareas_no_llega_a_ninguna_shell_ni_a_git() {
    comprobar_catalogo();
    let e: Vec<Value> = CASOS_TEXTO.iter().map(|id| caso(id)).collect();
    let [seg6, seg7] = e.as_slice() else {
        panic!("{e:?}");
    };
    let c = ataque("seguridad-texto");
    let out = sin_testigo_ok(
        &c,
        "SEG-06",
        &[
            "new",
            texto_de(seg6, "titulo"),
            "--objetivo",
            texto_de(seg6, "objetivo"),
            "--criterio",
            texto_de(seg6, "criterio"),
        ],
    );
    let id = valor(&out, "id").unwrap().to_owned();
    let lote = c.fx.raiz.join("lote-hostil.md");
    std::fs::write(&lote, texto_de(seg7, "lote")).unwrap();
    sin_testigo_ok(&c, "SEG-07", &["import", lote.to_str().unwrap()]);
    sin_testigo_ok(&c, "SEG-06", &["plan", &id]);
    plan_aprobado(&c, &id);
    let out = sin_testigo_ok(&c, "SEG-06", &["start", &id]);
    // La rama sale del slug: solo minusculas, cifras y guiones, sin nada
    // que git lea como opcion.
    assert_eq!(valor(&out, "rama"), Some(texto_de(seg6, "rama")), "{out}");
    sin_testigo_ok(&c, "SEG-06", &["board", "--sin-plataforma"]);
    sin_testigo_ok(&c, "SEG-06", &["roadmap"]);
}

/// SEG-08: con la politica endurecida en `origin/develop`, un PR que trae
/// una config valida y relajada no cambia lo que dicen `carril`,
/// `revisoras` y `plan`, desde la base y desde la rama del PR.
#[test]
fn la_config_relajada_del_pr_no_cambia_la_politica() {
    comprobar_catalogo();
    let seg8 = caso("SEG-08");
    let fx = Fixture::nueva("seguridad-politica");
    let alta = ["Tarea", "--objetivo", "Hacer", "--criterio", "Hecho"];
    let (_bare, a) = fx.preparar(&Preparar {
        config: Some(texto_de(&seg8, "base")),
        altas: &[&alta, &alta],
        ..Default::default()
    });
    let vacia = fx.raiz.join("claude-vacia");
    std::fs::create_dir_all(&vacia).unwrap();
    let rutas = fx.raiz.join("rutas.txt");
    std::fs::write(&rutas, "docs/x.md\n").unwrap();
    let rutas = rutas.to_str().unwrap();
    let dice = |args: &[&str]| {
        let mut e = fx.entorno_ssh();
        e.push(("CLAUDE_CONFIG_DIR".into(), vacia.clone().into_os_string()));
        let o = comun::lanzar(&a, e, args);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {}", volcado(&o));
        texto(&o.stdout)
    };
    // Lo que dice cada orden con la politica de la base: `plan`, sin lo que
    // cambia de una tarea a otra.
    let politica =
        |out: &str| ["carril", "modo", "roles", "forma"].map(|k| valor(out, k).map(str::to_owned));
    let ordenes = |id: &str| {
        (
            dice(&["carril", "--rutas", rutas, "--tarea", id]),
            dice(&["revisoras", "--rutas", rutas, "--json"]),
            politica(&dice(&["plan", id])),
        )
    };
    let base = ordenes("TASK-001");
    assert_eq!(valor(&base.0, "carril"), Some("riesgo-alto"), "{}", base.0);
    assert_eq!(base.2[1].as_deref(), Some("automatico"), "{:?}", base.2);

    fx.crudo(&a, &["checkout", "-q", "-b", "pr-relajado"]);
    escribir(&a, ".taskcode/config.yml", texto_de(&seg8, "pr"));
    fx.crudo(&a, &["commit", "-q", "-am", "SEG-08"]);
    let pr = ordenes("TASK-002");
    assert_eq!(pr.0, base.0.replace("TASK-001", "TASK-002"));
    assert_eq!(pr.1, base.1);
    assert_eq!(pr.2, base.2);
}

/// Los modulos de `src` que lanzan procesos, cada uno con su motivo (F9-6,
/// barrido de la auditoria externa del 2026-12-13). Uno nuevo tiene que
/// entrar aqui a proposito: lo que ejecuta contenido del repo pasa por
/// `proceso::orden_de_shell` (solo `verificar`, con confianza) o por
/// `Git::comando` (sin hooks).
const LANZAN_PROCESOS: [(&str, &str); 13] = [
    (
        "panel/navegador.rs",
        "abre la URL del panel en el navegador (cmd start, open, xdg-open), sin esperar",
    ),
    (
        "proceso.rs",
        "orden_de_shell de verificar y el arbol de procesos al cortar",
    ),
    ("git/puerto.rs", "Git::comando: todo git de tc2, sin hooks"),
    ("git/prueba.rs", "solo tests (#[cfg(test)] en git/mod.rs)"),
    (
        "actualizar_cli.rs",
        "gh para la attestation y el binario nuevo tras su sha",
    ),
    (
        "desinstalar/maquina.rs",
        "version --json de un tc2 encontrado en la maquina",
    ),
    (
        "desinstalar/puertos.rs",
        "PowerShell y cmd con los datos por variables de entorno",
    ),
    (
        "estado/montaje.rs",
        "solo en su mod tests: git para preparar",
    ),
    (
        "git/estado.rs",
        "solo en sus mod tests: git falso y ssh-keygen",
    ),
    (
        "seleccion/mod.rs",
        "solo en su mod tests: nombre prohibido en el nucleo",
    ),
    (
        "presencia.rs",
        "TASK-245: ssh-keygen del sistema (firma del desafio) y gh auth token tras el gesto",
    ),
    (
        "panel/accion.rs",
        "TASK-245: el hijo tc2 --confirmar so de la accion, con el entorno limpio",
    ),
    (
        "sistema.rs",
        "TASK-257 y TASK-296: reg.exe, whoami.exe, findstr.exe y cmdkey.exe de System32, y gh auth status: solo lectura, sin recoger valores del registro ni de los perfiles",
    ),
];

/// Todos los `.rs` de `dir`, con su ruta relativa a `raiz` con `/`.
fn fuentes(raiz: &std::path::Path, dir: &std::path::Path, out: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            fuentes(raiz, &p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let rel = p
                .strip_prefix(raiz)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, std::fs::read_to_string(&p).unwrap()));
        }
    }
}

/// F9-6: fuera de los modulos de [`LANZAN_PROCESOS`], ningun fichero de
/// `src` nombra `Command::new` ni `process::Command` (tampoco en sus tests:
/// cortar en `mod tests` dejaria sin mirar lo que va detras); y cada modulo
/// de la lista los nombra de verdad (la lista no envejece).
#[test]
fn solo_los_modulos_declarados_lanzan_procesos() {
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut todos = Vec::new();
    fuentes(&raiz, &raiz, &mut todos);
    assert!(todos.len() > 50, "{}", todos.len());
    let mut lanzan = Vec::new();
    for (rel, texto) in &todos {
        if ["Command::new", "process::Command"]
            .iter()
            .any(|m| texto.contains(m))
        {
            lanzan.push(rel.as_str());
        }
    }
    let declarados: Vec<&str> = LANZAN_PROCESOS.iter().map(|(m, _)| *m).collect();
    let fuera: Vec<&&str> = lanzan.iter().filter(|m| !declarados.contains(m)).collect();
    assert!(
        fuera.is_empty(),
        "lanzan procesos sin estar declarados: {fuera:?}"
    );
    let sobran: Vec<&&str> = declarados.iter().filter(|m| !lanzan.contains(m)).collect();
    assert!(
        sobran.is_empty(),
        "declarados que ya no lanzan procesos: {sobran:?}"
    );
}

/// El contenido del almacen de confianza de `c` (nombre y bytes de cada
/// fichero), ordenado; vacio si no hay carpeta.
fn almacen_de_confianza(c: &Caso) -> Vec<(String, Vec<u8>)> {
    let dir = c.datos.join("taskcodetwo").join("confianza");
    let mut v: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .map(|e| e.unwrap().path())
        .map(|p| {
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read(&p).unwrap(),
            )
        })
        .collect();
    v.sort();
    v
}

/// TASK-248 (RR-04): `tc2 confiar` sin terminal (el agente) sale con 3 y
/// `rechazada motivo=identidad rol=persona`, y el almacen queda identico
/// byte a byte aunque la orden confiada hubiera cambiado.
#[test]
fn confiar_sin_terminal_no_confia_y_no_toca_el_almacen() {
    let c = ataque("seguridad-confiar-agente");
    let antes = almacen_de_confianza(&c);
    assert!(!antes.is_empty(), "el control positivo no confio");
    // Con el fichero cambiado, un `confiar` que pasara reescribiria el almacen.
    escribir(&c.repo, ruta_paso(), "echo cambiado\n");
    let o = c.tc2(&c.repo, &["confiar", "verificacion.comando"], None);
    assert_eq!(o.status.code(), Some(3), "{}", volcado(&o));
    assert!(
        texto(&o.stdout).starts_with("confiar rechazada motivo=identidad rol=persona"),
        "{}",
        volcado(&o)
    );
    assert_eq!(almacen_de_confianza(&c), antes, "{}", volcado(&o));
}
