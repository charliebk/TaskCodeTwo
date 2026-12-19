//! F6-3 (TASK-049): `tc2 revisoras` lanzado como binario sobre un repo git
//! real, con el plugin dado por `--plugin` (el de TaskCodeTwo, `plugin/`,
//! con las revisoras desde TASK-202a) y las rutas por la entrada estandar.
//!
//! - C1: un diff Rust + Vue da las dos revisoras de dominio, linea de
//!   contrato y JSON, y el detalle por revisora.
//! - C2 y decision 2 de F1-15: las skills del proyecto salen de la base
//!   (`origin/develop`), no del worktree; el informe de verificacion se cita
//!   con tope de tamano (seguimiento de TASK-044).

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use comun::{Fixture, escribir};

fn plugin() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugin")
}

/// Lanza `tc2 revisoras <args>` en `dir` con `entrada` por stdin; da
/// (codigo, stdout).
fn revisoras(
    f: &Fixture,
    dir: &Path,
    args: &[&str],
    entrada: impl AsRef<[u8]>,
) -> (Option<i32>, String) {
    let vacia = f.raiz.join("claude-vacia");
    std::fs::create_dir_all(&vacia).unwrap();
    let mut c = comun::orden_tc2()
        .arg("revisoras")
        .args(args)
        .current_dir(dir)
        .envs(f.entorno())
        .env("CLAUDE_CONFIG_DIR", &vacia)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("no se pudo lanzar tc2: {e}"));
    c.stdin.take().unwrap().write_all(entrada.as_ref()).unwrap();
    let o = c.wait_with_output().unwrap();
    eprintln!("  {}", String::from_utf8_lossy(&o.stderr));
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

/// C1 (integracion): `src/a.rs` y `web/App.vue` por stdin lanzan las dos
/// revisoras de dominio con S08, S12 y M04; la linea cumple el contrato y el
/// JSON y el detalle dicen lo mismo.
#[test]
fn rust_y_vue_por_stdin_dan_las_dos_de_dominio() {
    let f = Fixture::nueva("revisoras-c1");
    let (_bare, clon) = f.remoto_y_clon();
    let p = format!("taskcodetwo={}", plugin().display());
    let base = ["--rutas", "-", "--complejidad", "simple", "--plugin", &p];
    let (codigo, linea) = revisoras(&f, &clon, &base, "src/a.rs\nweb/App.vue\n");
    assert_eq!(codigo, Some(0), "{linea}");
    assert_eq!(
        linea.trim_end(),
        "revisoras ok revisoras=taskcodetwo:angular-vue-reviewer,taskcodetwo:rust-wasm-reviewer \
         agentes=general-purpose modelo=sonnet modelo-api=claude-sonnet-5-5 reglas=M04,S08,S12 \
         avisos=config-de-base-no-leida carril=funcionalidad complejidad=simple"
    );
    let detalle = f.raiz.join("detalle.json");
    let d = detalle.to_str().unwrap();
    let mut con_json = base.to_vec();
    con_json.extend(["--json", "--detalle", d]);
    let (codigo, json) = revisoras(&f, &clon, &con_json, "web/App.vue\r\nsrc/a.rs\r\n");
    assert_eq!(codigo, Some(0), "{json}");
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["comando"], "revisoras");
    assert_eq!(v["resultado"], "ok");
    assert_eq!(
        v["claves"]["revisoras"],
        serde_json::json!([
            "taskcodetwo:angular-vue-reviewer",
            "taskcodetwo:rust-wasm-reviewer"
        ])
    );
    assert_eq!(
        v["claves"]["reglas"],
        serde_json::json!(["M04", "S08", "S12"])
    );
    let det: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&detalle).unwrap()).unwrap();
    assert_eq!(
        det["revisoras"][1]["rutas"],
        serde_json::json!(["src/a.rs"])
    );
    assert!(
        det["revisoras"][1]["skill"]
            .as_str()
            .unwrap()
            .ends_with("SKILL.md"),
        "{det}"
    );
    // F6-6: en la ronda 2 S13 baja el modelo un escalon; la ronda 0 es uso.
    let mut ronda2 = base.to_vec();
    ronda2.extend(["--ronda", "2"]);
    let (codigo, linea) = revisoras(&f, &clon, &ronda2, "src/a.rs\nweb/App.vue\n");
    assert_eq!(codigo, Some(0), "{linea}");
    assert!(
        linea.contains(" modelo=haiku ") && linea.contains(" reglas=M04,S08,S12,S13 "),
        "{linea}"
    );
    let mut ronda0 = base.to_vec();
    ronda0.extend(["--ronda", "0"]);
    let (codigo, linea) = revisoras(&f, &clon, &ronda0, "src/a.rs\n");
    assert_eq!(
        (codigo, linea.trim_end()),
        (Some(2), "revisoras uso motivo=ronda-invalida")
    );
    // Sin --rutas: uso, codigo 2.
    let (codigo, linea) = revisoras(&f, &clon, &["--plugin", &p], "");
    assert_eq!(
        (codigo, linea.trim_end()),
        (Some(2), "revisoras uso motivo=sin-rutas")
    );
}

/// C2: una revisora del proyecto en la base entra; una que solo esta en el
/// worktree no (F1-15 decision 2); un README suelto va a la generica. El
/// informe de verificacion se cita si vale y no si pasa del tope.
#[test]
fn skills_de_la_base_e_informe_con_tope() {
    let f = Fixture::nueva("revisoras-c2");
    let (_bare, clon) = f.remoto_y_clon();
    let sql = "---\nname: revisora-sql\n---\n\n```yaml\nrol: revisor\npatrones_archivo: [\"**/*.sql\"]\n```\n";
    f.subir_a_develop(
        &clon,
        &[(".claude/skills/revisora-sql/SKILL.md", sql)],
        "revisora del proyecto",
    );
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    // Solo en el arbol de trabajo (lo que anadiria un PR): no cuenta.
    let colada =
        "---\nname: colada\n---\n\n```yaml\nrol: revisor\npatrones_archivo: [\"**/*.md\"]\n```\n";
    escribir(&clon, ".claude/skills/colada/SKILL.md", colada);
    let p = format!("taskcodetwo={}", plugin().display());
    let informe = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/informe-verificacion/xtask.json");
    let seccion = f.raiz.join("seccion.md");
    let args = [
        "--rutas",
        "-",
        "--complejidad",
        "simple",
        "--plugin",
        &p,
        "--informe",
        informe.to_str().unwrap(),
        "--seccion",
        seccion.to_str().unwrap(),
        "--artefacto",
        "informe-verificacion-completa",
    ];
    let (codigo, linea) = revisoras(&f, &clon, &args, "db/001.sql\nREADME.md\n");
    assert_eq!(codigo, Some(0), "{linea}");
    assert!(
        linea.contains("revisoras=revisora-sql,taskcodetwo:code-quality-reviewer "),
        "{linea}"
    );
    assert!(!linea.contains("colada"), "{linea}");
    assert!(linea.contains("reglas=M04,S08,S12 "), "{linea}");
    assert!(linea.trim_end().ends_with(" informe=verde"), "{linea}");
    let s = std::fs::read_to_string(&seccion).unwrap();
    assert!(s.starts_with("## Informe de verificacion (F5-4)"), "{s}");
    assert!(s.contains("`informe-verificacion-completa`"), "{s}");
    // Un informe de mas de 64 KiB no se cita ni se escribe seccion.
    let grande = f.raiz.join("grande.json");
    std::fs::write(&grande, " ".repeat(64 * 1024 + 1)).unwrap();
    std::fs::remove_file(&seccion).unwrap();
    let mut args = args.to_vec();
    args[7] = grande.to_str().unwrap();
    let (codigo, linea) = revisoras(&f, &clon, &args, "README.md\n");
    assert_eq!(codigo, Some(0), "{linea}");
    assert!(linea.trim_end().ends_with(" informe=grande"), "{linea}");
    assert!(!seccion.exists());
}

/// Hallazgo 1 de la ronda 1: con `--nul` (la salida de `git diff
/// --name-only -z`) una ruta no ASCII llega literal y casa con su revisora;
/// el detalle la lleva tal cual.
#[test]
fn ruta_no_ascii_separada_por_nul() {
    let f = Fixture::nueva("revisoras-nul");
    let (_bare, clon) = f.remoto_y_clon();
    let p = format!("taskcodetwo={}", plugin().display());
    let detalle = f.raiz.join("detalle.json");
    let args = [
        "--rutas",
        "-",
        "--nul",
        "--complejidad",
        "simple",
        "--plugin",
        &p,
        "--detalle",
        detalle.to_str().unwrap(),
    ];
    let (codigo, linea) = revisoras(&f, &clon, &args, "é.rs\0");
    assert_eq!(codigo, Some(0), "{linea}");
    assert!(
        linea.contains(" revisoras=taskcodetwo:rust-wasm-reviewer "),
        "{linea}"
    );
    let det: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&detalle).unwrap()).unwrap();
    assert_eq!(det["revisoras"][0]["rutas"], serde_json::json!(["é.rs"]));
}

/// MENOR de rust-wasm, ronda 1: por stdin, mas de `TOPE_RUTAS` bytes es
/// error, igual que con fichero (antes se cortaba en silencio).
#[test]
fn rutas_por_stdin_por_encima_del_tope_fallan() {
    let f = Fixture::nueva("revisoras-tope");
    let (_bare, clon) = f.remoto_y_clon();
    let p = format!("taskcodetwo={}", plugin().display());
    let mut entrada = "src/a.rs\n".repeat(4 * 1024 * 1024 / 9 + 1).into_bytes();
    entrada.truncate(4 * 1024 * 1024 + 1);
    let (codigo, linea) = revisoras(&f, &clon, &["--rutas", "-", "--plugin", &p], &entrada);
    assert_ne!(codigo, Some(0), "{linea}");
    assert!(linea.starts_with("revisoras error"), "{linea}");
}

/// 4D-58: las mismas rutas con un byte que no es UTF-8 dan el mismo informe
/// por stdin (`--rutas -`) que por fichero (`--rutas <fichero>`): las dos
/// con `U+FFFD`, como promete el doc de `seleccion::orden`.
#[test]
fn rutas_no_utf8_igual_por_stdin_que_por_fichero() -> std::io::Result<()> {
    let f = Fixture::nueva("revisoras-no-utf8");
    let (_bare, clon) = f.remoto_y_clon();
    let p = format!("taskcodetwo={}", plugin().display());
    let rutas = b"src/a.rs\n\xff.rs\n";
    let fichero = f.raiz.join("rutas-no-utf8.txt");
    std::fs::write(&fichero, rutas)?;
    let fichero = fichero.display().to_string();
    let resto = ["--complejidad", "simple", "--plugin", &p];
    let por_stdin = revisoras(&f, &clon, &[&["--rutas", "-"][..], &resto].concat(), rutas);
    let por_fichero = revisoras(
        &f,
        &clon,
        &[&["--rutas", &fichero][..], &resto].concat(),
        "",
    );
    assert_eq!(por_stdin.0, Some(0), "{}", por_stdin.1);
    assert_eq!(por_stdin, por_fichero);
    Ok(())
}

/// A5-01 (TASK-143, C8): con `--plugin`, una carpeta `skills` que no se
/// puede listar (un fichero en su lugar, como sin permiso) no desaparece sin
/// rastro: sale el aviso `ilegible:no-se-lee:<plugin>:skills`; el plugin
/// legible sigue dando su revisora.
#[test]
fn plugin_con_skills_ilegible_da_aviso() {
    let f = Fixture::nueva("revisoras-ilegible");
    let (_bare, clon) = f.remoto_y_clon();
    escribir(&f.raiz, "roto/skills", "no soy una carpeta");
    let bueno = format!("taskcodetwo={}", plugin().display());
    let roto = format!("roto={}", f.raiz.join("roto").display());
    let args = [
        "--json",
        "--rutas",
        "-",
        "--complejidad",
        "simple",
        "--plugin",
        &bueno,
        "--plugin",
        &roto,
    ];
    let (codigo, json) = revisoras(&f, &clon, &args, "src/a.rs\n");
    assert_eq!(codigo, Some(0), "{json}");
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    let avisos = v["claves"]["avisos"].as_array().unwrap();
    assert!(
        avisos.contains(&serde_json::json!("ilegible:no-se-lee:roto:skills")),
        "{json}"
    );
    assert_eq!(
        v["claves"]["revisoras"],
        serde_json::json!(["taskcodetwo:rust-wasm-reviewer"])
    );
}

/// 4D-70 (A5-01, C8): sin `--plugin`, lo que `inventario::leer` no puede
/// leer tambien sale como aviso: una carpeta `skills` de Claude Code que es
/// un fichero da `ilegible:no-se-lee:skills`.
#[test]
fn sin_plugin_skills_ilegibles_dan_aviso() {
    let f = Fixture::nueva("revisoras-ilegible-sin-plugin");
    let (_bare, clon) = f.remoto_y_clon();
    escribir(&f.raiz, "claude-vacia/skills", "no soy una carpeta");
    let args = ["--json", "--rutas", "-", "--complejidad", "simple"];
    let (codigo, json) = revisoras(&f, &clon, &args, "src/a.rs\n");
    assert_eq!(codigo, Some(0), "{json}");
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    let avisos = v["claves"]["avisos"].as_array().unwrap();
    assert!(
        avisos.contains(&serde_json::json!("ilegible:no-se-lee:skills")),
        "{json}"
    );
}

/// TASK-203: sin `--plugin`, con `taskcode-plugin` y `taskcodetwo`
/// instalados y las mismas revisoras en los dos, un diff Rust + Vue da cada
/// revisora una vez, la de `taskcodetwo`; S09 cuenta dos y no cae en la
/// generica.
#[test]
fn dos_plugins_con_las_mismas_revisoras_dan_cada_una_una_vez() {
    let f = Fixture::nueva("revisoras-dos-plugins");
    let (_bare, clon) = f.remoto_y_clon();
    let v016 = f.raiz.join("cache").join("v016");
    escribir(
        &v016,
        ".claude-plugin/plugin.json",
        "{\"name\": \"taskcode-plugin\"}",
    );
    for s in [
        "rust-wasm-reviewer",
        "angular-vue-reviewer",
        "code-quality-reviewer",
    ] {
        let skill = format!("skills/{s}/SKILL.md");
        let texto = std::fs::read_to_string(plugin().join(&skill)).unwrap();
        escribir(&v016, &skill, &texto);
    }
    let entrada = |d: &Path| serde_json::json!([{"scope": "user", "installPath": d}]);
    let instalados = serde_json::json!({"version": 2, "plugins": {
        "taskcode-plugin@tc": entrada(&v016),
        "taskcodetwo@tc": entrada(&plugin()),
    }});
    escribir(
        &f.raiz,
        "claude-vacia/plugins/installed_plugins.json",
        &instalados.to_string(),
    );
    let args = ["--json", "--rutas", "-", "--complejidad", "simple"];
    let (codigo, json) = revisoras(&f, &clon, &args, "src/a.rs\nweb/App.vue\n");
    assert_eq!(codigo, Some(0), "{json}");
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        v["claves"]["revisoras"],
        serde_json::json!([
            "taskcodetwo:angular-vue-reviewer",
            "taskcodetwo:rust-wasm-reviewer"
        ]),
        "{json}"
    );
}

/// TASK-224, criterio 2: un cambio que solo toca `.taskcode/config.yml` en
/// `riesgo-alto` nunca da `revisoras=` vacia, ni con el plugin de tc2
/// instalado ni sin el (una sesion donde tc2 no esta en la cache de Claude
/// Code): sin el, la generica entra con el aviso `no-instalado`, y la
/// revision falla a la vista en vez de pasar sin revisora.
#[test]
fn config_en_riesgo_alto_nunca_da_revisoras_vacia() {
    let f = Fixture::nueva("revisoras-config-riesgo-alto");
    let (_bare, clon) = f.remoto_y_clon();
    let args = ["--json", "--rutas", "-", "--carril", "riesgo-alto"];
    let g = "taskcodetwo:code-quality-reviewer";
    // Sin el plugin de tc2 (carpeta de Claude vacia): el suelo, con aviso.
    let (codigo, json) = revisoras(&f, &clon, &args, ".taskcode/config.yml\n");
    assert_eq!(codigo, Some(0), "{json}");
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["claves"]["revisoras"], serde_json::json!([g]), "{json}");
    assert!(
        v["claves"]["avisos"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!(format!("no-instalado:{g}"))),
        "{json}"
    );
    // Con el plugin de tc2: la misma, sin aviso de no instalada.
    let p = format!("taskcodetwo={}", plugin().display());
    let con_plugin = [args.as_slice(), &["--plugin", &p]].concat();
    let (codigo, json) = revisoras(&f, &clon, &con_plugin, ".taskcode/config.yml\n");
    assert_eq!(codigo, Some(0), "{json}");
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["claves"]["revisoras"], serde_json::json!([g]), "{json}");
    assert!(!json.contains("no-instalado"), "{json}");
}

/// MEN-1 de TASK-156: un `--rutas <fichero>` de `TOPE_RUTAS + 1` bytes es
/// `error` con «mas de», igual que por stdin (nunca una lista vacia).
#[test]
fn rutas_en_fichero_por_encima_del_tope_fallan() -> std::io::Result<()> {
    let f = Fixture::nueva("revisoras-tope-fichero");
    let (_bare, clon) = f.remoto_y_clon();
    let grande = f.raiz.join("rutas.txt");
    std::fs::File::create(&grande)?.set_len(tc2::seleccion::orden::TOPE_RUTAS + 1)?;
    let o = comun::orden_tc2()
        .arg("revisoras")
        .arg("--rutas")
        .arg(&grande)
        .args(["--complejidad", "simple"])
        .current_dir(&clon)
        .envs(f.entorno())
        .env("CLAUDE_CONFIG_DIR", f.raiz.join("claude-vacia"))
        .output()?;
    let (out, err) = (
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr),
    );
    assert_ne!(o.status.code(), Some(0), "{out}");
    assert!(out.starts_with("revisoras error"), "{out}");
    assert!(err.contains("mas de"), "{err}");
    Ok(())
}

/// IMP-1 de TASK-164 (4D-71): un agente de `.claude/agents` en la base,
/// declarado revisor de `puertas-seguridad` en `recursos:`, cuenta como
/// instalado y revisa `.github/workflows`; el mismo agente solo en el arbol
/// de trabajo no cuenta (F1-15 decision 2).
#[test]
fn agente_del_proyecto_cuenta_solo_desde_la_base() {
    let config = "---
formato: 2
recursos:
  - {id: ag-puertas, tipo: agente, rol: revisor, dominios: [puertas-seguridad]}
";
    let agente = "---
name: ag-puertas
description: revisa puertas
---

Revisa.
";
    let args = ["--json", "--rutas", "-", "--complejidad", "simple"];
    let rutas = ".github/workflows/ci.yml
";
    let revisoras_de = |json: &str| -> serde_json::Value {
        let v: serde_json::Value = serde_json::from_str(json).unwrap();
        v["claves"].clone()
    };
    // En la base: entra y no hay aviso de dominio sin revisora.
    let f = Fixture::nueva("revisoras-agente-base");
    let (_bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(
        &clon,
        &[
            (".taskcode/config.yml", config),
            (".claude/agents/ag-puertas.md", agente),
        ],
        "agente del proyecto",
    );
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let (codigo, json) = revisoras(&f, &clon, &args, rutas);
    assert_eq!(codigo, Some(0), "{json}");
    let c = revisoras_de(&json);
    assert_eq!(c["revisoras"], serde_json::json!(["ag-puertas"]), "{json}");
    assert!(
        !json.contains("dominio-sin-revisora:puertas-seguridad"),
        "{json}"
    );
    // Solo en el arbol de trabajo: no cuenta.
    let f = Fixture::nueva("revisoras-agente-worktree");
    let (_bare, clon) = f.remoto_y_clon();
    f.subir_a_develop(&clon, &[(".taskcode/config.yml", config)], "config");
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    escribir(&clon, ".claude/agents/ag-puertas.md", agente);
    let (codigo, json) = revisoras(&f, &clon, &args, rutas);
    assert_eq!(codigo, Some(0), "{json}");
    let c = revisoras_de(&json);
    assert!(!c["revisoras"].to_string().contains("ag-puertas"), "{json}");
    assert!(
        json.contains("dominio-sin-revisora:puertas-seguridad"),
        "{json}"
    );
}
