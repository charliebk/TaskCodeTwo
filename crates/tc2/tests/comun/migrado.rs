//! Un proyecto de la 0.16 que se migra de verdad con `tc2 actualizar`
//! (TASK-199, TASK-212b): el repo, su `.git/taskcode/`, lo versionado de la
//! 0.2x y el verde publicado. Salieron de `tests/actualizar_proyecto.rs` en
//! TASK-093a para usarlos tambien desde `tests/desinstalar.rs`.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{COMUN_016, Fixture, correr, escribir};

/// Un `tarea.md` de la 0.16 con todo en el defecto y `rama: null` (que la
/// 0.16 exige: hay que darla en `cambios` para que se lea), salvo
/// los valores de `cambios`.
pub fn tarea_defecto(id: &str, titulo: &str, cambios: &[(&str, &str)]) -> String {
    let mut fm = format!(
        "id: {id}
titulo: \"{titulo}\"
tipo: feature
sprint: 0
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: null
asignado_a: null
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-01
actualizado: 2026-11-01
dependencias: []
"
    );
    for (clave, valor) in cambios {
        let sep = if valor.starts_with('\n') { "" } else { " " };
        fm = fm
            .lines()
            .map(|l| match l.split_once(':') {
                Some((k, _)) if k == *clave => format!(
                    "{k}:{sep}{valor}
"
                ),
                _ => format!(
                    "{l}
"
                ),
            })
            .collect();
    }
    format!(
        "---
{fm}---
## Objetivo

Uno.
"
    )
}

/// Repo de la 0.16 para los bloques de adopcion (TASK-063b): tareas con
/// campos fuera del defecto y ficheros que nombran TaskCode.
pub fn repo_adopcion(f: &Fixture) -> PathBuf {
    let repo = f.repo_sin_remoto("repo-adopcion");
    // Todo en el defecto, salvo `rama` (la que deriva la 0.16: no cuenta).
    escribir(
        &repo,
        "tareas/04-terminadas/TASK-001/tarea.md",
        &tarea_defecto("TASK-001", "Ña año", &[("rama", "feature/task-001-na-ano")]),
    );
    // Fuera del defecto: sprint, etiquetas (en bloque), tokens, rama y
    // `actualizado`.
    escribir(
        &repo,
        "tareas/04-terminadas/TASK-002/tarea.md",
        &tarea_defecto(
            "TASK-002",
            "Dos",
            &[
                ("sprint", "3"),
                (
                    "etiquetas",
                    "
  - web",
                ),
                ("rama", "feature/otra"),
                ("tokens_diseno", "10"),
                ("actualizado", "2026-11-05"),
            ],
        ),
    );
    escribir(
        &repo,
        "tareas/04-terminadas/TASK-003/tarea.md",
        "ilegible\n",
    );
    escribir(
        &repo,
        "scripts/lector.py",
        "# lee tareas/\nimport os\nprint(1)\n",
    );
    escribir(&repo, "scripts/usa.py", "import lector.py\n");
    escribir(
        &repo,
        "scripts/verificar.bat",
        "@echo off\nrem candado de la 0.16\nset X=1\ntaskctl roadmap --comparar\nexit 0\n",
    );
    escribir(
        &repo,
        "README.md",
        "Usa taskctl.\nmitaskctl no.\nVer TaskCode.\n",
    );
    escribir(&repo, "otro.md", "mitaskctl y taskctl_x no cuentan\n");
    // Lo de `tareas/` no se busca, aunque nombre taskctl.
    escribir(&repo, "tareas/notas.md", "taskctl board\n");
    escribir(
        &repo,
        ".taskcode/config.yml",
        "modo_flujo: manual # taskctl\n",
    );
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "adopcion"]);
    repo
}

/// Lo que el proyecto declara de la config de la 2.0 (`--config`).
pub const DECLARADA: &str =
    "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";

/// El hash de `actualizar --simular` (con `extra`) en `repo`.
pub fn hash_simulado(f: &Fixture, repo: &Path, extra: &[&str]) -> String {
    let mut args = vec!["actualizar", "--simular"];
    args.extend_from_slice(extra);
    let (_, out, err) = correr(repo, f.entorno(), &args);
    out.rsplit("plan=")
        .next()
        .map(str::trim)
        .filter(|h| h.len() == 64)
        .unwrap_or_else(|| panic!("sin plan en {out}{err}"))
        .to_owned()
}

/// El remoto bare de [`repo_aplicable`] (`origin`).
pub fn bare(f: &Fixture) -> PathBuf {
    f.raiz.join("remoto.git")
}

/// El repo de adopcion con la config declarada fuera de el y un remoto bare
/// vacio como `origin` ([`bare`], TASK-199): el repo, la ruta de `--config`
/// y el hash simulado con ella.
pub fn repo_aplicable(f: &Fixture) -> (PathBuf, String, String) {
    let repo = repo_adopcion(f);
    f.crudo(
        &f.raiz,
        &["init", "-q", "--bare", "-b", "develop", "remoto.git"],
    );
    f.crudo(
        &repo,
        &["remote", "add", "origin", bare(f).to_str().unwrap()],
    );
    // Una config de la 0.16 que la declarada completa.
    escribir(
        &repo,
        ".taskcode/config.yml",
        "rama_base: develop\nmodo_flujo: automatico\ncomando_verificacion: cargo test\ntimeout_verificacion: 60\n",
    );
    // La tarea ilegible del repo de adopcion no se puede convertir
    // (`construir` la rechaza con `no-convertible`).
    f.crudo(&repo, &["rm", "-q", "-r", "tareas/04-terminadas/TASK-003"]);
    // El ROADMAP de la 0.16, que casa con las tareas: el criterio de salida
    // lo compara por estructura (TASK-064c).
    escribir(&repo, "tareas/ROADMAP.md", &roadmap_016(""));
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-am", "config"]);
    let declarada = f.raiz.join("config-2.yml");
    std::fs::write(&declarada, DECLARADA).unwrap();
    let ruta = declarada.to_str().unwrap().to_owned();
    // TASK-212b: el `.git/taskcode/` del clon va al legado, tambien al
    // reanudar y al deshacer.
    git_taskcode(&repo);
    let h = hash_simulado(f, &repo, &["--config", &ruta]);
    (repo, ruta, h)
}

/// El log de gitflow de [`git_taskcode`], con un byte que no es UTF-8.
pub const LOG_GITFLOW: &str = "gitflow/gitflow-2026-11-16.log";

/// `.git/taskcode/` de la 0.16 en `repo` (TASK-212b): [`COMUN_016`]
/// sin `cadena.lock` (es una precondicion, fila 77, fuera de TASK-212b) y
/// con un `0xF1` al final de [`LOG_GITFLOW`].
pub fn git_taskcode(repo: &Path) {
    let dir = repo.join(".git/taskcode");
    for (rel, texto) in COMUN_016.iter().filter(|(r, _)| *r != "cadena.lock") {
        escribir(&dir, rel, texto);
    }
    let log = dir.join(LOG_GITFLOW);
    let mut bytes = std::fs::read(&log).unwrap();
    bytes.extend_from_slice(&[0xF1, b'\n']);
    std::fs::write(&log, bytes).unwrap();
}

/// Los ficheros versionados de la 0.16/0.2x de las filas 34-36, 69, 70 y
/// 83-85 del ADR F1-12 (TASK-212b), y `CHANGELOG.md` (fila 71, del
/// proyecto). La config lleva un comentario con CRLF, que `plana_016` salta.
pub const VERSIONADOS_016: [(&str, &str); 10] = [
    (
        ".taskcode/config.yml",
        "# comentario de la persona: se conserva\r\nrama_base: develop\nmodo_flujo: automatico\ncomando_verificacion: cargo test\ntimeout_verificacion: 60\n",
    ),
    (
        ".taskcode/config-2.yml",
        "# declarada a mano\nverificacion:\n  shell: 'bash'\n",
    ),
    (".taskcode/doctor-deploy.yml", "desactivados: []\n"),
    (
        "docs/BOARD.md",
        "# Board\n\nNo editar a mano: lo genera taskctl finish.\n",
    ),
    ("docs/INDEX.md", "# Indice\n"),
    ("docs/METRICAS.md", "# Metricas\n"),
    ("docs/registro-puertas.md", "| puerta | resultado |\n"),
    ("docs/doctor-deploy/informe.md", "# Informe\n"),
    ("docs/doctor-deploy/sub/a.json", "{}\n"),
    ("CHANGELOG.md", "# Changelog\n"),
];

/// [`VERSIONADOS_016`] escritos y en un commit de `repo`.
pub fn con_versionados_016(f: &Fixture, repo: &Path) {
    for (r, t) in VERSIONADOS_016 {
        escribir(repo, r, t);
    }
    f.crudo(repo, &["add", "-A"]);
    f.crudo(repo, &["commit", "-q", "-m", "0.2x"]);
}

/// El objeto de `rev` en `repo`.
pub fn oid(f: &Fixture, repo: &Path, rev: &str) -> String {
    f.crudo(repo, &["rev-parse", rev]).trim().to_owned()
}

/// El `ROADMAP.md` de la 0.16 de [`repo_aplicable`], con `dependencias`
/// (las de TASK-002) en la columna `Depende de`.
pub fn roadmap_016(dependencias: &str) -> String {
    let deps = if dependencias.is_empty() {
        "\u{2014}"
    } else {
        dependencias
    };
    format!(
        "# Roadmap\n\n| Paso | Tarea | T\u{ed}tulo | Complejidad | Depende de | Estado |\n|---|---|---|---|---|---|\n| \u{2014} | TASK-001 | \u{d1}a a\u{f1}o | \u{2014} | \u{2014} | \u{2705} terminada |\n| \u{2014} | TASK-002 | Dos | \u{2014} | {deps} | \u{2705} terminada |\n"
    )
}

/// Las claves del criterio en verde sobre [`repo_aplicable`] (dos tareas),
/// detras de `base=` en la linea `esperando motivo=pr` de una migracion que
/// acaba de evaluarlo (TASK-201a); el reintento sale sin ellas.
pub const CLAVES_VERDE: &str = " tareas=2/2 formato2=2/2 diferencias=0 roadmap=iguales merge-base=ninguna historia=2/2 follow=2/2";

/// Lo que deja un verde publicado (TASK-199): la linea `esperando
/// motivo=pr` (con `extra` detras) y la orden para abrir el PR; el marcador
/// con `completa: true`; en el bare, las dos ramas en los SHA del marcador;
/// el clon en `actualizar/formato-2` con `tareas/` montada y sin cache de
/// `git subtree`. Devuelve el marcador.
pub fn publicada(
    f: &Fixture,
    repo: &Path,
    h: &str,
    extra: &str,
    salida: (Option<i32>, &str, &str),
) -> Value {
    let (c, out, err) = salida;
    assert_eq!(c, Some(7), "{out}{err}");
    assert!(
        out.contains(&format!(
            "actualizar esperando motivo=pr plan={h} rama=actualizar/formato-2 base=develop{extra}\n"
        )),
        "{out}{err}"
    );
    assert!(
        err.contains("gh pr create --base develop --head actualizar/formato-2"),
        "{out}{err}"
    );
    assert!(
        err.contains("glab mr create --target-branch develop --source-branch actualizar/formato-2"),
        "{out}{err}"
    );
    let previo = repo.join(".git/taskcodetwo/actualizar/previo.json");
    let m: Value = serde_json::from_str(&std::fs::read_to_string(previo).unwrap()).unwrap();
    assert_eq!(m["completa"], true, "{m}");
    let b = bare(f);
    for (rama, clave) in [
        ("taskcodetwo/tareas", "estado"),
        ("actualizar/formato-2", "formato2"),
    ] {
        assert_eq!(
            f.crudo(&b, &["rev-parse", &format!("refs/heads/{rama}")])
                .trim(),
            m[clave].as_str().unwrap(),
            "{rama}: {out}"
        );
    }
    assert_eq!(
        f.crudo(repo, &["rev-parse", "--abbrev-ref", "HEAD"]).trim(),
        "actualizar/formato-2"
    );
    assert!(repo.join("tareas/.git").exists(), "{out}");
    assert!(!repo.join(".git/subtree-cache").exists(), "{out}");
    m
}
