//! F4-6 (TASK-085), criterio 1 fuera de la muestra del ADR: `tc2 seleccion`
//! con el binario real sobre 10 tareas terminadas de TaskCodeTwo elegidas
//! por regla fija (ID mas alto por estrato, escrita en `estratos.txt` de la
//! fixture), con su `tarea.md` (formato 1 de la 0.16) y las rutas de su
//! merge en `develop` copiadas en `tests/fixtures/seleccion-taskcodetwo/`.
//! Del `tarea.md` se conserva, byte a byte, lo que la seleccion lee: el
//! frontmatter, `## Objetivo` y `## Criterios de aceptacion` (4D-113); los
//! originales enteros siguen en `tareas/04-terminadas/`.
//!
//! El inventario es una carpeta de Claude Code propia con los agentes de
//! brainstorm del plugin (nunca la de la maquina) y el repo un Git temporal
//! sin base (`sin-base`): la seleccion sale solo de las tablas del ADR. El
//! test comprueba el contrato, el determinismo y que la tabla que sale del
//! binario es la dorada `tabla.md` de la fixture (la de la evidencia de
//! TASK-085); si la propuesta coincide con la de una persona lo marca Carlos
//! sobre esa tabla (columna «Comprobado a mano (Carlos)»).
//!
//! Tienen asercion propia los estratos `fix`, `toca-github`, `solo-adr`,
//! `rust-y-workflow`, `puertas-sin-ruta` y `simple-sin-dominio`;
//! `seguimiento`, `H2`, `H6` y `sustituto-H5` son solo caracterizacion
//! (tabla dorada), y un estrato sin regla hace fallar el test.
//! `TC2_TABLA_SELECCION=1` la imprime.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::{Path, PathBuf};

use comun::Fixture;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/seleccion-taskcodetwo")
}

fn seleccion(f: &Fixture, dir: &Path, claude: &Path, id: &str) -> serde_json::Value {
    let d = fixtures().join(id);
    let o = comun::orden_tc2()
        .current_dir(dir)
        .args(["seleccion", "--json", "--tarea-fichero"])
        .arg(d.join("tarea.md"))
        .arg("--rutas")
        .arg(d.join("rutas.txt"))
        .envs(f.entorno())
        .env("GIT_CEILING_DIRECTORIES", &f.raiz)
        .env("CLAUDE_CONFIG_DIR", claude)
        .output()
        .expect("lanzar tc2");
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    assert_eq!(o.status.code(), Some(0), "{id}: {out}");
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{id}: {e}: {out}"))
}

fn lista(v: &serde_json::Value) -> String {
    let xs: Vec<String> = v
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .map(|x| {
                    x.rsplit(':')
                        .next()
                        .unwrap_or(x)
                        .trim_start_matches("brainstorm-")
                        .to_owned()
                })
                .collect()
        })
        .unwrap_or_default();
    if xs.is_empty() {
        "—".to_owned()
    } else {
        xs.join(", ")
    }
}

/// Senal de `puertas-seguridad` por una ruta de `.github/`.
const SENAL_GITHUB: &str = "puertas-seguridad:ruta:.github/**";

/// Si alguna de las `senales` de las claves `c` cumple `f`.
fn tiene_senal(c: &serde_json::Value, f: impl Fn(&str) -> bool) -> bool {
    c["senales"]
        .as_array()
        .is_some_and(|v| v.iter().filter_map(|x| x.as_str()).any(f))
}

/// Criterio 1: las 10 tareas dan una seleccion por rol, dos ejecuciones dan
/// el mismo JSON, lo que la regla garantiza por estrato se cumple (la fix
/// va por el carril fix; la que toca `.github/` tiene `puertas-seguridad`
/// por esa ruta y su aviso; la de solo ADR va a la generica; la de Rust y
/// workflow tiene `rust-wasm-reviewer` y la senal de `.github/`; la de
/// puertas sin ruta tiene `puertas-seguridad` en diseno sin senal de ruta;
/// la simple sin dominio es `simple` sin dominios) y la tabla es la dorada.
#[test]
fn diez_tareas_de_taskcodetwo() {
    let f = Fixture::nueva("seleccion-diez");
    let claude = comun::claude_con_brainstorm(&f.raiz, &[]);
    let dir = f.raiz.join("repo");
    std::fs::create_dir_all(&dir).unwrap();
    f.crudo(&dir, &["init", "-q", "-b", "develop"]);
    let estratos = std::fs::read_to_string(fixtures().join("estratos.txt")).unwrap();
    let filas: Vec<(&str, &str)> = estratos
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .collect();
    assert_eq!(filas.len(), 10, "{estratos}");
    let mut tabla = String::from(
        "| Tarea | Estrato | Carril | Complejidad | Dominios D / R | Diseño | Implementación | Revisión | Modelo D / I / R | Reglas D · I · R | Avisos | Comprobado a mano (Carlos) |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for (id, estrato) in &filas {
        let a = seleccion(&f, &dir, &claude, id);
        let b = seleccion(&f, &dir, &claude, id);
        assert_eq!(a, b, "{id}: no es determinista");
        let c = &a["claves"];
        assert_eq!(c["id"], *id, "{a}");
        for k in ["diseno-modelo", "implementacion-modelo", "revision-modelo"] {
            assert!(
                ["haiku", "sonnet", "opus", "-"].contains(&c[k].as_str().unwrap_or_default()),
                "{id} {k}: {a}"
            );
        }
        let dominios = c["dominios"].as_str().unwrap_or_default();
        match *estrato {
            "fix" => assert_eq!(c["carril"], "fix", "{a}"),
            "toca-github" => {
                assert!(dominios.contains("puertas-seguridad"), "{a}");
                // Por la ruta del diff, diga lo que diga el texto.
                assert!(tiene_senal(c, |s| s == SENAL_GITHUB), "{a}");
                assert!(lista(&c["avisos"]).contains("puertas-seguridad"), "{a}");
            }
            "solo-adr" => assert_eq!(
                lista(&c["revision-revisoras"]),
                "code-quality-reviewer",
                "{a}"
            ),
            "rust-y-workflow" => {
                assert!(
                    lista(&c["revision-revisoras"]).contains("rust-wasm-reviewer"),
                    "{a}"
                );
                assert!(tiene_senal(c, |s| s == SENAL_GITHUB), "{a}");
            }
            "puertas-sin-ruta" => {
                assert!(
                    c["dominios-diseno"]
                        .as_str()
                        .is_some_and(|d| d.contains("puertas-seguridad")),
                    "{a}"
                );
                assert!(
                    !tiene_senal(c, |s| s.starts_with("puertas-seguridad:ruta:")),
                    "{a}"
                );
            }
            "simple-sin-dominio" => {
                assert_eq!(c["complejidad"], "simple", "{a}");
                assert_eq!(c["dominios-diseno"], "ninguno", "{a}");
                assert_eq!(dominios, "ninguno", "{a}");
            }
            // Solo caracterizacion (tabla dorada): la regla del estrato no
            // garantiza nada de la seleccion.
            "seguimiento" | "H2" | "H6" | "sustituto-H5" => {}
            otro => panic!("estrato sin regla: {otro}"),
        }
        let roles = c["diseno-agentes"].as_array().map_or(0, |v| {
            v.iter()
                .filter(|x| !x.as_str().unwrap_or_default().ends_with("unificador"))
                .count()
        });
        let reglas = |k: &str| {
            c[k].as_array()
                .map(|v| {
                    v.iter()
                        .filter_map(|x| x.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default()
        };
        let avisos: Vec<&str> = c["avisos"]
            .as_array()
            .map(|v| v.iter().filter_map(|x| x.as_str()).collect())
            .unwrap_or_default();
        tabla.push_str(&format!(
            "| TaskCodeTwo/{id} | {estrato} | {} | {} | {} / {dominios} | {roles}: {} | {} | {} | {} / {} / {} | {} · {} · {} | {} | |\n",
            c["carril"].as_str().unwrap_or_default(),
            c["complejidad"].as_str().unwrap_or_default(),
            c["dominios-diseno"].as_str().unwrap_or_default(),
            lista(&c["diseno-agentes"]),
            lista(&c["implementacion-skills"]),
            lista(&c["revision-revisoras"]),
            c["diseno-modelo"].as_str().unwrap_or_default(),
            c["implementacion-modelo"].as_str().unwrap_or_default(),
            c["revision-modelo"].as_str().unwrap_or_default(),
            reglas("diseno-reglas"),
            reglas("implementacion-reglas"),
            reglas("revision-reglas"),
            if avisos.is_empty() {
                "—".to_owned()
            } else {
                avisos.join(", ")
            },
        ));
    }
    if std::env::var_os("TC2_TABLA_SELECCION").is_some_and(|v| v == "1") {
        println!("{tabla}");
    }
    let dorada = std::fs::read_to_string(fixtures().join("tabla.md")).unwrap();
    assert_eq!(tabla, dorada.replace("\r\n", "\n"));
}

/// MEN-1 de TASK-156: un `--tarea-fichero` o un `--rutas <fichero>` de
/// `TOPE_RUTAS + 1` bytes es `error` con «mas de», nunca un texto vacio.
#[test]
fn ficheros_por_encima_del_tope_fallan() -> std::io::Result<()> {
    let f = Fixture::nueva("seleccion-tope");
    let grande = f.raiz.join("grande.txt");
    std::fs::File::create(&grande)?.set_len(tc2::seleccion::orden::TOPE_RUTAS + 1)?;
    let tarea = fixtures().join("TASK-046").join("tarea.md");
    for args in [
        vec![grande.as_os_str(), "--rutas".as_ref(), grande.as_os_str()],
        vec![tarea.as_os_str(), "--rutas".as_ref(), grande.as_os_str()],
    ] {
        let o = comun::orden_tc2()
            .current_dir(&f.raiz)
            .args(["seleccion", "--tarea-fichero"])
            .args(&args)
            .envs(f.entorno())
            .env("GIT_CEILING_DIRECTORIES", &f.raiz)
            .output()?;
        let (out, err) = (
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr),
        );
        assert_ne!(o.status.code(), Some(0), "{args:?}: {out}");
        assert!(out.starts_with("seleccion error"), "{args:?}: {out}");
        assert!(err.contains("mas de"), "{args:?}: {err}");
    }
    Ok(())
}
