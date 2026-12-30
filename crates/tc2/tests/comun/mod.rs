//! Fixtures de los tests de la capa Git: repos reales en una carpeta temporal
//! (bajo `std::env::temp_dir()` o `target/tmp`, nunca en la raiz de `C:\`), un remoto bare
//! local y la configuracion del usuario aislada. Cada fixture borra su
//! carpeta al terminar.

#![allow(dead_code)] // cada fichero de tests usa una parte
#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

pub mod adaptadores;
pub mod catalogo;
pub mod git;
pub mod http_mock;
pub mod instantanea;
pub mod lanzador;
pub mod migrado;
pub mod ops;
pub mod plataforma;
pub mod presencia;
pub mod remoto;
pub mod tareas;
pub mod terminar;
pub mod toolsaweb;
pub mod verificacion;

#[allow(unused_imports)] // cada fichero de tests usa una parte
pub use instantanea::instantanea;
#[allow(unused_imports)] // cada fichero de tests usa una parte
pub use lanzador::{
    BINARIO, avisos_persona, con_pares, correr, lanzar, orden_de, orden_tc2, partes, salida,
    salida_acotada, texto, valor, volcado,
};

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Barrier;
use std::sync::atomic::{AtomicUsize, Ordering};

use tc2::contrato::{Informe, Resultado};
use tc2::git::Git;

static CONTADOR: AtomicUsize = AtomicUsize::new(0);

/// `config.yml` de la base con el origen de los checks (GitHub y el revisor
/// 99001): lo usan `review` y `finish`.
pub const CONFIG_REVISOR: &str = "---\nformato: 2\nplataforma:\n  proveedor: \"github\"\n  api: \"https://api.github.com\"\n  revisor_id: 99001\n";

/// Ficheros de la 0.16 en `.git/taskcode/` (la huella de la 0.16.1, medida
/// el 2026-11-16): los usan la convivencia (TASK-116) y el legado de
/// `actualizar` (TASK-212b).
pub const COMUN_016: [(&str, &str); 6] = [
    ("puertas.log", "2026-11-16T08:00:00Z TASK-001 verde\n"),
    ("gitflow/gitflow-2026-11-16.log", "start TASK-001\n"),
    ("cadena.lock", ""),
    (
        "progreso.json",
        "{\"tarea\":\"TASK-001\",\"fase\":\"en-curso\"}\n",
    ),
    ("progreso-contador", ""),
    ("freno-ultimo-verde.json", "{\"commit\":\"abc\"}\n"),
];

/// Gitconfig de cada fixture. Sin mantenimiento ni gc automaticos: tras un
/// `git commit`, git los lanza en segundo plano y crean y borran
/// `.git/objects/maintenance.lock` mientras el test toma una instantanea
/// (carrera vista en macOS, TASK-117).
const CONFIG: &str = "[user]\n\tname = Prueba\n\temail = prueba@example.com\n[core]\n\tautocrlf = false\n[init]\n\tdefaultBranch = develop\n[commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n[maintenance]\n\tauto = false\n[gc]\n\tauto = 0\n";

/// Una carpeta temporal con su configuracion de git aislada.
pub struct Fixture {
    pub raiz: PathBuf,
    config: PathBuf,
}

impl Fixture {
    /// Fixture bajo `std::env::temp_dir()`.
    pub fn nueva(nombre: &str) -> Self {
        Self::en(&std::env::temp_dir(), nombre)
    }

    /// Fixture bajo `target/tmp` del workspace (`CARGO_TARGET_TMPDIR`) y no
    /// en `%TEMP%`: en Windows, un antivirus retiene a veces el trafico de un
    /// `.exe` recien copiado a `%TEMP%` (conexiones repetidas y una descarga
    /// cortada a los ~19 s, visto en TASK-027).
    pub fn en_target(nombre: &str) -> Self {
        Self::en(Path::new(env!("CARGO_TARGET_TMPDIR")), nombre)
    }

    /// Carpeta `<base>/tc2-tests/<nombre>-<pid>-<n>`, vacia salvo su
    /// `gitconfig`.
    fn en(base: &Path, nombre: &str) -> Self {
        let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
        let raiz = base
            .join("tc2-tests")
            .join(format!("{nombre}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(&raiz).expect("crear la carpeta de la fixture");
        let config = raiz.join("gitconfig");
        std::fs::write(&config, CONFIG).expect("escribir gitconfig");
        Self { raiz, config }
    }

    /// Variables que aislan a git de la configuracion del usuario.
    pub fn entorno(&self) -> Vec<(OsString, OsString)> {
        vec![
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            (
                "GIT_CONFIG_GLOBAL".into(),
                self.config.clone().into_os_string(),
            ),
        ]
    }

    /// Carpeta de datos locales de la fixture: hace de `LOCALAPPDATA` y de
    /// `XDG_CACHE_HOME` (TASK-266), para no tocar el perfil real.
    pub fn datos(&self) -> PathBuf {
        self.raiz.join("datos-locales")
    }

    /// La carpeta del cerrojo de la confirmacion que usaria `tc2` con
    /// [`Fixture::entorno_datos`]: la raiz de datos del usuario calculada
    /// como en produccion (TASK-266).
    pub fn carpeta_usuario(&self) -> PathBuf {
        let datos = self.datos().to_string_lossy().into_owned();
        tc2::instalacion::Entorno::de_variables(
            tc2::instalacion::Sistema::actual(),
            PathBuf::new(),
            std::process::id(),
            |k| matches!(k, "LOCALAPPDATA" | "XDG_CACHE_HOME").then(|| datos.clone()),
        )
        .raiz_de_datos()
        .expect("raiz de datos de la fixture")
    }

    /// `LOCALAPPDATA` y `XDG_CACHE_HOME` en [`Fixture::datos`], para lanzar
    /// el binario sin tocar el perfil real (TASK-266).
    pub fn entorno_datos(&self) -> Vec<(OsString, OsString)> {
        let datos = self.datos().into_os_string();
        vec![
            ("LOCALAPPDATA".into(), datos.clone()),
            ("XDG_CACHE_HOME".into(), datos),
        ]
    }

    /// Puerto Git de la capa con la configuracion aislada.
    pub fn git(&self) -> Git {
        Git::nuevo().con_entorno(self.entorno())
    }

    /// `git` directo para preparar la fixture (no pasa por la capa).
    pub fn crudo(&self, dir: &Path, args: &[&str]) -> String {
        git::git_en(dir, &self.entorno(), args)
    }

    /// Remoto bare (`develop` y `main` en el mismo commit, sin force) y un
    /// clon que hace de worktree principal.
    pub fn remoto_y_clon(&self) -> (PathBuf, PathBuf) {
        let bare = self.raiz.join("remoto.git");
        let clon = self.raiz.join("clon");
        self.crudo(
            &self.raiz,
            &["init", "-q", "--bare", "-b", "develop", "remoto.git"],
        );
        self.crudo(&bare, &["config", "receive.denyNonFastForwards", "true"]);
        self.crudo(&self.raiz, &["init", "-q", "-b", "develop", "clon"]);
        escribir(&clon, "README.md", "linea 1\n");
        self.crudo(&clon, &["add", "README.md"]);
        self.crudo(&clon, &["commit", "-q", "-m", "inicial"]);
        self.crudo(&clon, &["branch", "main"]);
        self.crudo(&clon, &["remote", "add", "origin", bare.to_str().unwrap()]);
        self.crudo(&clon, &["push", "-q", "origin", "develop", "main"]);
        self.crudo(&clon, &["fetch", "-q", "origin"]);
        (bare, clon)
    }

    /// Escribe `ficheros` (ruta relativa y texto) en el clon `dir` y los sube
    /// a `develop` de `origin` en un commit con `mensaje`.
    pub fn subir_a_develop(&self, dir: &Path, ficheros: &[(&str, &str)], mensaje: &str) {
        for (rel, texto) in ficheros {
            escribir(dir, rel, texto);
            self.crudo(dir, &["add", rel]);
        }
        self.crudo(dir, &["commit", "-q", "-m", mensaje]);
        self.crudo(dir, &["push", "-q", "origin", "develop"]);
    }

    /// Repo `nombre` en la raiz, en `develop` con un commit y sin remoto.
    pub fn repo_sin_remoto(&self, nombre: &str) -> PathBuf {
        let repo = self.raiz.join(nombre);
        self.crudo(&self.raiz, &["init", "-q", "-b", "develop", nombre]);
        escribir(&repo, "README.md", "x\n");
        self.crudo(&repo, &["add", "README.md"]);
        self.crudo(&repo, &["commit", "-q", "-m", "inicial"]);
        repo
    }

    /// Commit de la rama de estado local de `repo` (vacio si no existe).
    pub fn rama_en(&self, repo: &Path) -> String {
        self.crudo(
            repo,
            &[
                "for-each-ref",
                "--format=%(objectname)",
                "refs/heads/taskcodetwo/tareas",
            ],
        )
    }

    /// Ficheros de la rama de estado de `repo` (`ls-tree -r --name-only`),
    /// uno por linea.
    pub fn ficheros_estado(&self, repo: &Path) -> String {
        self.crudo(
            repo,
            &["ls-tree", "-r", "--name-only", "taskcodetwo/tareas"],
        )
    }

    /// Clave SSH ed25519 desechable y sin frase en `<raiz>/clave` (la
    /// publica, en `clave.pub`); devuelve la ruta de la privada.
    pub fn clave_ssh(&self) -> PathBuf {
        let clave = self.raiz.join("clave");
        ssh_keygen(
            &["-q", "-t", "ed25519", "-N", "", "-C", "prueba", "-f"],
            &clave,
        );
        clave
    }

    /// `personas.yml` ([`remoto::PERSONAS`]) en `origin/develop` de `repo`
    /// sin remoto y sin tocar `HEAD`, el indice ni el arbol: la ref local
    /// que lee `identidad::personas_de_base` (TASK-292, D7: sin ella, los
    /// verbos de repo no piden el gesto).
    pub fn personas_en_base(&self, repo: &Path) {
        let base = self.raiz.join("base-personas");
        if !base.exists() {
            self.crudo(
                &self.raiz,
                &["init", "-q", "-b", "develop", "base-personas"],
            );
            escribir(&base, ".taskcode/personas.yml", remoto::PERSONAS);
            self.crudo(&base, &["add", "-A"]);
            self.crudo(&base, &["commit", "-q", "-m", "personas"]);
        }
        self.crudo(
            repo,
            &[
                "fetch",
                "-q",
                base.to_str().unwrap(),
                "develop:refs/remotes/origin/develop",
            ],
        );
    }

    /// Otro clon del mismo remoto (otra persona).
    pub fn otro_clon(&self, bare: &Path, nombre: &str) -> PathBuf {
        self.crudo(&self.raiz, &["clone", "-q", bare.to_str().unwrap(), nombre]);
        self.raiz.join(nombre)
    }

    /// Huella del estado: refs del remoto y del clon, worktrees y status de
    /// cada worktree. Si no cambia, la operacion no toco nada.
    pub fn huella(&self, bare: &Path, clon: &Path) -> String {
        let mut h = self.refs(bare, &[]);
        h += &self.refs(clon, &[]);
        h += &self.worktrees_con(clon, &[&["status", "--porcelain"]]);
        h
    }

    /// Refs de `dir` (`<ref> <objeto>` por linea); solo las de `patrones`
    /// si se dan (los de `for-each-ref`).
    pub fn refs(&self, dir: &Path, patrones: &[&str]) -> String {
        let mut args = vec!["for-each-ref", "--format=%(refname) %(objectname)"];
        args.extend_from_slice(patrones);
        self.crudo(dir, &args)
    }

    /// `git worktree list --porcelain` de `dir` seguido, para cada worktree,
    /// de la salida de cada una de `ordenes` lanzada en el.
    pub fn worktrees_con(&self, dir: &Path, ordenes: &[&[&str]]) -> String {
        let wts = self.crudo(dir, &["worktree", "list", "--porcelain"]);
        let mut s = wts.clone();
        for l in wts.lines() {
            if let Some(r) = l.strip_prefix("worktree ") {
                for orden in ordenes {
                    s += &self.crudo(Path::new(r), orden);
                }
            }
        }
        s
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.raiz);
    }
}

/// Hook `pre-receive` en el remoto bare `bare` que rechaza todo push (como
/// una regla del remoto); devuelve su ruta, para quitarlo borrandola.
pub fn hook_que_deniega(bare: &Path) -> PathBuf {
    let hook = bare.join("hooks").join("pre-receive");
    std::fs::write(&hook, "#!/bin/sh\necho rama protegida >&2\nexit 1\n")
        .expect("escribir el hook");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755))
            .expect("hacer ejecutable el hook");
    }
    hook
}

/// `ssh-keygen <args> <fichero>`; exige exito y devuelve la salida.
pub fn ssh_keygen(args: &[&str], fichero: &Path) -> Output {
    let o = Command::new("ssh-keygen")
        .args(args)
        .arg(fichero)
        .output()
        .expect("lanzar ssh-keygen");
    assert!(
        o.status.success(),
        "ssh-keygen {args:?} {}: {}",
        fichero.display(),
        String::from_utf8_lossy(&o.stderr)
    );
    o
}

pub fn escribir(dir: &Path, rel: &str, contenido: &str) {
    let p = dir.join(rel);
    if let Some(padre) = p.parent() {
        std::fs::create_dir_all(padre).unwrap();
    }
    std::fs::write(p, contenido).unwrap();
}

/// La salida de `tc2 hallazgos veredicto --salida <dir>` con la respuesta
/// `respuesta` de las fixtures de hallazgos validada contra su diff por `tc2
/// hallazgos validar`: la revision local de verdad, sin escribirla a mano
/// (TASK-209a; en `tests/comun` desde TASK-209b, que la usa `auto`). Cada
/// llamada en su carpeta de la fixture.
pub fn veredicto_local(f: &Fixture, respuesta: &str) -> PathBuf {
    veredicto_local_con(f, respuesta, None)
}

/// [`veredicto_local`] con `--ronda <ronda.json>` si se da (la segunda
/// ronda local, TASK-232: la que saca `tc2 hallazgos ronda --local`).
pub fn veredicto_local_con(f: &Fixture, respuesta: &str, ronda: Option<&Path>) -> PathBuf {
    let fx = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hallazgos");
    let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
    let carpeta = f.raiz.join(format!("veredicto-{n}"));
    let (dir, validados) = (carpeta.join("salida"), carpeta.join("validados.json"));
    let r = |p: &Path| p.display().to_string();
    std::fs::create_dir_all(&carpeta).unwrap();
    // Con ronda anterior: los abiertos de esa ronda a la revisora, y su
    // respuesta es la de la ronda 2 (cierra el IMPORTANTE y trae un MENOR).
    let (respuesta, abiertos) = match ronda {
        None => (respuesta, None),
        Some(ronda) => {
            let detalle = carpeta.join("detalle.json");
            std::fs::write(
                &detalle,
                r#"{"revisoras": [{"id": "rev:a", "skill": null, "rutas": ["src/calculo.rs"]}]}"#,
            )
            .unwrap();
            let sal = carpeta.join("abiertos");
            let args = [
                "abiertos",
                "--ronda",
                &r(ronda),
                "--detalle",
                &r(&detalle),
                "--salida",
                &r(&sal),
            ]
            .map(str::to_owned);
            let s = tc2::hallazgos::orden::orden(&args, false, tc2::i18n::Idioma::Es);
            assert_eq!(s.codigo, 0, "{} {}", s.stdout, s.stderr);
            ("respuesta-ronda2.md", Some(sal.join("abiertos-0.json")))
        }
    };
    let mut validar = vec![
        "validar".to_owned(),
        "--respuesta".to_owned(),
        r(&fx.join(respuesta)),
        "--diff".to_owned(),
        r(&fx.join("diff.txt")),
        "--revisora".to_owned(),
        "rev:a".to_owned(),
        "--salida".to_owned(),
        r(&validados),
    ];
    if let Some(ab) = abiertos {
        validar.extend(["--abiertos".to_owned(), r(&ab)]);
    }
    let mut veredicto = vec![
        "veredicto".to_owned(),
        "--salida".to_owned(),
        r(&dir),
        "--hallazgos".to_owned(),
        r(&validados),
    ];
    if let Some(ronda) = ronda {
        veredicto.extend(["--ronda".to_owned(), r(ronda)]);
    }
    for args in [&validar[..], &veredicto[..]] {
        let s = tc2::hallazgos::orden::orden(args, false, tc2::i18n::Idioma::Es);
        assert_eq!(s.codigo, 0, "{} {}", s.stdout, s.stderr);
    }
    dir
}

/// Si `h` es una hora UTC `AAAA-MM-DDTHH:MM:SSZ` valida (la que escribe
/// `tc2::fecha::instante`).
pub fn es_hora(h: &str) -> bool {
    tc2::fecha::segundos_de(h).is_some()
}

/// `s` con cada hora UTC `AAAA-MM-DDTHH:MM:SSZ` cambiada por `HORA`: la de
/// la ultima sincronizacion (F3-5b) es de cada clon.
pub fn sin_hora(s: &str) -> String {
    let mut o = String::new();
    let mut i = 0;
    while i < s.len() {
        if s.get(i..i + 20).is_some_and(es_hora) {
            o.push_str("HORA");
            i += 20;
        } else {
            let c = s[i..].chars().next().unwrap();
            o.push(c);
            i += c.len_utf8();
        }
    }
    o
}

/// El objeto `claves` de una salida `--json` de `tc2`.
pub fn claves_json(json: &str) -> serde_json::Value {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}: {json}"));
    v["claves"].clone()
}

/// Comprueba el contrato de salida de F1-4 (decision 4) en una salida.
pub fn contrato(i: &Informe) {
    for s in [i.salida(false), i.salida(true)] {
        assert!(
            s.stdout.lines().count() <= 5,
            "mas de 5 lineas: {}",
            s.stdout
        );
        assert!(!s.stdout.contains('\u{1b}') && !s.stderr.contains('\u{1b}'));
        assert!(
            s.stderr.lines().count() <= 1,
            "stderr de mas de una linea: {}",
            s.stderr
        );
        if i.resultado.es_exito() {
            assert!(s.stderr.is_empty(), "stderr en un exito: {}", s.stderr);
        }
    }
    let linea = i.linea();
    let mut t = linea.split(' ');
    assert_eq!(t.next(), Some(i.comando.as_str()));
    let r = t.next().unwrap();
    assert!(
        [
            "ok",
            "sin-cambios",
            "rechazada",
            "sinred",
            "agotada",
            "conflicto",
            "esperando",
            "denegada",
            "uso",
            "error"
        ]
        .contains(&r),
        "resultado fuera del contrato: {linea}"
    );
    for kv in t {
        let (k, v) = kv
            .split_once('=')
            .unwrap_or_else(|| panic!("sin '=': {linea}"));
        assert!(
            !k.is_empty() && k.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'),
            "clave fuera del contrato: {linea}"
        );
        if ["commit", "desde"].contains(&k) {
            assert!(
                v.len() == 12 && v.bytes().all(|b| b.is_ascii_hexdigit()),
                "hash no de 12: {linea}"
            );
        }
    }
}

/// Lanza la operacion dos veces: la segunda no cambia el estado y da
/// `sin-cambios` o la misma linea (idempotencia de F1-4, PoC B1).
pub fn dos_veces(f: &Fixture, bare: &Path, clon: &Path, op: impl Fn() -> Informe) -> Informe {
    let primera = op();
    contrato(&primera);
    let antes = f.huella(bare, clon);
    let segunda = op();
    contrato(&segunda);
    assert_eq!(
        antes,
        f.huella(bare, clon),
        "la 2.a vez cambio el estado: {}",
        segunda.linea()
    );
    assert!(
        segunda.resultado == Resultado::SinCambios || segunda.linea() == primera.linea(),
        "2.a vez: {} (1.a: {})",
        segunda.linea(),
        primera.linea()
    );
    primera
}

/// Detector independiente por lista permitida (F1-4 B2b): cada linea del
/// registro es un subcomando permitido sin argumentos prohibidos.
pub fn registro_permitido(registro: &[String]) {
    const PERMITIDOS: [&str; 27] = [
        "add",
        "branch",
        "cat-file",
        "commit",
        "commit-tree",
        "diff",
        "fetch",
        "for-each-ref",
        "hash-object",
        "log",
        "ls-remote",
        "ls-tree",
        "merge",
        "merge-base",
        "merge-tree",
        "pull",
        "push",
        "read-tree",
        "rev-parse",
        "show",
        "show-ref",
        "status",
        "tag",
        "update-index",
        "update-ref",
        "worktree",
        "write-tree",
    ];
    assert!(!registro.is_empty());
    for l in registro {
        let mut t = l.split(' ');
        assert_eq!(t.next(), Some("git"), "{l}");
        let sub = t.next().unwrap_or("");
        assert!(
            PERMITIDOS.contains(&sub),
            "subcomando fuera de la lista: {l}"
        );
        let args: Vec<&str> = t.collect();
        for a in &args {
            assert!(!a.starts_with("--force"), "force: {l}");
            let malo = match sub {
                "push" => {
                    a.starts_with('+')
                        || a.starts_with(':')
                        || ["-f", "--mirror", "--delete", "-d"].contains(a)
                }
                "branch" => ["-f", "-d", "-D", "-m", "-M"].contains(a),
                "tag" => ["-d", "-f"].contains(a),
                "merge" => *a == "--abort",
                "commit" => *a == "--amend",
                "add" => ["-A", "--all", "."].contains(a),
                "read-tree" => ["-u", "-m", "--reset"].contains(a),
                "update-ref" => {
                    *a == "--stdin"
                        || (a.starts_with("refs/") && !a.starts_with("refs/taskcodetwo/"))
                }
                _ => false,
            };
            assert!(!malo, "argumento prohibido: {l}");
        }
        if sub == "pull" {
            assert!(args.contains(&"--ff-only"), "pull sin --ff-only: {l}");
        }
    }
}

/// Carpeta de Claude Code falsa en `raiz` con el plugin de TaskCodeTwo (los
/// seis agentes `brainstorm-*` de `plugin/agents`, menos los de `sin`, y las
/// cinco revisoras de `plugin/skills`: TASK-202a y TASK-224) y el
/// `taskcode-plugin` (la 0.16) habilitado pero sin agentes propios, como lo
/// ve una sesion donde solo el de tc2 trae los roles. La seleccion elige
/// entre lo instalado. Devuelve la carpeta para `CLAUDE_CONFIG_DIR`.
pub fn claude_con_brainstorm(raiz: &Path, sin: &[&str]) -> PathBuf {
    let claude = raiz.join("claude");
    let cache = raiz.join("cache-plugin");
    escribir(
        &cache,
        ".claude-plugin/plugin.json",
        "{\"name\": \"taskcode-plugin\"}",
    );
    let tc2 = raiz.join("cache-taskcodetwo");
    escribir(
        &tc2,
        ".claude-plugin/plugin.json",
        "{\"name\": \"taskcodetwo\"}",
    );
    let plugin = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugin");
    for d in std::fs::read_dir(plugin.join("agents")).unwrap().flatten() {
        let fichero = d.file_name().to_string_lossy().into_owned();
        let rol = fichero
            .strip_prefix("brainstorm-")
            .and_then(|r| r.strip_suffix(".md"))
            .unwrap_or_else(|| panic!("plugin/agents/{fichero}: no es un brainstorm-<rol>.md"));
        if sin.contains(&rol) {
            continue;
        }
        let texto = std::fs::read_to_string(d.path()).unwrap();
        escribir(&tc2, &format!("agents/{fichero}"), &texto);
    }
    for d in std::fs::read_dir(plugin.join("skills")).unwrap().flatten() {
        let n = d.file_name().to_string_lossy().into_owned();
        if !n.ends_with("-reviewer") {
            continue;
        }
        let texto = std::fs::read_to_string(d.path().join("SKILL.md")).unwrap();
        escribir(&tc2, &format!("skills/{n}/SKILL.md"), &texto);
    }
    let instalados = serde_json::json!({"version": 2, "plugins": {
        "taskcode-plugin@tc": [{"scope": "user", "installPath": cache, "version": "0.16.2"}],
        "taskcodetwo@tc2": [{"scope": "user", "installPath": tc2, "version": "0.1.0"}]
    }});
    escribir(
        &claude,
        "plugins/installed_plugins.json",
        &instalados.to_string(),
    );
    escribir(
        &claude,
        "settings.json",
        "{\"enabledPlugins\": {\"taskcode-plugin@tc\": true, \"taskcodetwo@tc2\": true}}",
    );
    claude
}

/// `d` o, mientras su codigo sea 5 (`agotada`: «reintenta, nada escrito»),
/// lo que de `otra_vez`, como mucho 10 veces (TASK-066d).
pub fn hasta_no_agotada<T>(
    mut d: T,
    codigo: impl Fn(&T) -> Option<i32>,
    otra_vez: impl Fn() -> T,
) -> T {
    for _ in 0..10 {
        if codigo(&d) != Some(5) {
            break;
        }
        d = otra_vez();
    }
    d
}

/// `trabajo` sobre cada entrada en su propio hilo, soltados a la vez por una
/// barrera (TASK-066a): los resultados, en el orden de `entradas`. Un panico
/// en un hilo se propaga al test.
pub fn a_la_vez<E: Send, T: Send>(entradas: Vec<E>, trabajo: impl Fn(E) -> T + Sync) -> Vec<T> {
    let barrera = Barrier::new(entradas.len());
    let (barrera, trabajo) = (&barrera, &trabajo);
    std::thread::scope(|s| {
        let hilos: Vec<_> = entradas
            .into_iter()
            .map(|e| {
                s.spawn(move || {
                    barrera.wait();
                    trabajo(e)
                })
            })
            .collect();
        hilos.into_iter().map(|h| h.join().unwrap()).collect()
    })
}
