//! Escenario «remoto bare servido por un ssh falso» de los tests de
//! integracion (A8-01, A8-16): personas, identidad y operaciones de la
//! biblioteca lanzadas por una persona.
//!
//! `origin` apunta a `ssh://git@github.com/o/r.git` (GitHub por el host) y
//! el transporte ssh se sustituye con `GIT_SSH_COMMAND`, que sirve el remoto
//! bare de la fixture; sin red, un «ssh» que responde «Connection refused».

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use tc2::contrato::{Informe, Resultado};
use tc2::estado::{self, Contexto, Operacion};
use tc2::git::Git;
use tc2::identidad::{Cache, Cuenta, Quien};
use tc2::plataforma::Proveedor;
use tc2::toma::Entorno;

use super::git::{git_en, git_salida};
use super::ops::{Escribir, Poner, sin_catalogo};
use super::{Fixture, con_pares, correr, escribir, lanzar, volcado};

/// `origin` de los clones: GitHub por el host, servido por el «ssh» falso.
pub const ORIGIN: &str = "ssh://git@github.com/o/r.git";
/// `personas.yml` con ana (1001) y beto (1002).
pub const PERSONAS: &str =
    "---\npersonas:\n  - {id: 1001, login: \"ana\"}\n  - {id: 1002, login: \"beto\"}\n";
/// `config.yml` minima de formato 2 (la de `tc2 init`): un proyecto de
/// `tc2`, donde la status line habla (TASK-217b; sin config, o con la de la
/// 0.16, la linea queda vacia).
pub const CONFIG_FORMATO_2: &str = "---\nformato: 2\n";

/// `config.yml` de la base con el modo que `plan` congela.
pub const CONFIG_AUTOMATICO: &str = "---\nformato: 2\nmodo_flujo: automatico\n";

impl Fixture {
    /// Entorno de git cuyo «ssh» es `guion` (variante simple: solo el host y
    /// la orden remota).
    pub fn entorno_con_ssh(&self, guion: &str) -> Vec<(OsString, OsString)> {
        let mut e = self.entorno();
        e.push(("GIT_SSH_COMMAND".into(), guion.into()));
        e.push(("GIT_SSH_VARIANT".into(), "simple".into()));
        e
    }

    /// Entorno de git con el «ssh» que sirve el remoto bare de la fixture
    /// (`upload-pack` para leer, `receive-pack` para publicar).
    pub fn entorno_ssh(&self) -> Vec<(OsString, OsString)> {
        self.entorno_con_ssh(&self.guion_ssh(""))
    }

    /// [`Fixture::entorno_ssh`] que apunta una linea en `registro` por cada
    /// intento de publicar (`receive-pack`) y espera 1 s antes de servirlo,
    /// para que publicaciones lanzadas a la vez se solapen (TASK-066b).
    pub fn entorno_ssh_con_registro(&self, registro: &Path) -> Vec<(OsString, OsString)> {
        let r = registro.to_string_lossy().replace('\\', "/");
        self.entorno_con_ssh(&self.guion_ssh(&format!("echo push >> \"{r}\"; sleep 1; ")))
    }

    /// Guion del «ssh» que sirve el remoto bare de la fixture; `antes` va
    /// delante de servir cada `receive-pack`.
    fn guion_ssh(&self, antes: &str) -> String {
        let bare = self
            .raiz
            .join("remoto.git")
            .to_string_lossy()
            .replace('\\', "/");
        format!(
            "sh -c 'case \"$2\" in *receive-pack*) {antes}exec git receive-pack \"$0\";; *) exec git upload-pack \"$0\";; esac' '{bare}'"
        )
    }

    /// Entorno de git cuyo «ssh» no llega al host, como sin red.
    pub fn entorno_sin_red(&self) -> Vec<(OsString, OsString)> {
        self.entorno_con_ssh(
            "sh -c 'echo \"ssh: connect to host github.com port 22: Connection refused\" >&2; exit 255'",
        )
    }

    /// Puerto Git de la capa con el remoto de la fixture ([`Fixture::entorno_ssh`]).
    pub fn git_remoto(&self) -> Git {
        Git::nuevo().con_entorno(self.entorno_ssh())
    }

    /// Puerto Git de la capa sin red ([`Fixture::entorno_sin_red`]).
    pub fn git_sin_red(&self) -> Git {
        Git::nuevo().con_entorno(self.entorno_sin_red())
    }

    /// `git <args>` en `dir` con el remoto de la fixture.
    pub fn git_ssh(&self, dir: &Path, args: &[&str]) -> String {
        self.git_ssh_con(dir, args, &[])
    }

    /// Como [`Fixture::git_ssh`], con variables de mas (fechas de un commit).
    pub fn git_ssh_con(&self, dir: &Path, args: &[&str], vars: &[(&str, &str)]) -> String {
        git_en(dir, &con_pares(self.entorno_ssh(), vars), args)
    }

    /// Remoto con `personas.yml` (y `config.yml`, si se da) en `develop` y
    /// las tareas de `altas` (cada una, los argumentos de `tc2 new`) creadas
    /// desde un clon de preparacion; devuelve el bare y el clon `a`, con
    /// `origin` en GitHub y la identidad de ana.
    pub fn preparar(&self, p: &Preparar<'_>) -> (PathBuf, PathBuf) {
        let (bare, prep) = self.remoto_y_clon();
        let mut ficheros = vec![(".taskcode/personas.yml", p.personas)];
        if let Some(c) = p.config {
            ficheros.push((".taskcode/config.yml", c));
        }
        self.subir_a_develop(&prep, &ficheros, "personas y config");
        for alta in p.altas {
            let mut args = vec!["new"];
            args.extend_from_slice(alta);
            let o = lanzar(&prep, self.entorno(), &args);
            assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
        }
        let a = self.clon_github(&bare, "a");
        identificar(&a, 1001, "ana");
        (bare, a)
    }

    /// `op` por la transaccion desde `dir`, con el remoto de la fixture;
    /// tiene que salir `ok`.
    pub fn transaccion(&self, dir: &Path, op: &dyn Operacion) {
        let g = self.git_remoto();
        let i = estado::transaccion(&Contexto::nuevo(&g, dir, &sin_catalogo, None), op);
        assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    }

    /// Cambia `ruta` en la rama de estado por la transaccion (como otra
    /// fase): `cambiar` recibe su texto (si existe) y da el nuevo.
    pub fn cambiar_estado(
        &self,
        dir: &Path,
        ruta: &str,
        cambiar: impl Fn(Option<String>) -> String + 'static,
    ) {
        let op = Escribir {
            ruta: ruta.to_owned(),
            cambiar: Box::new(cambiar),
        };
        self.transaccion(dir, &op);
    }

    /// Escribe `ficheros` (ruta y texto) en la rama de estado por la
    /// transaccion desde `dir`.
    pub fn poner(&self, dir: &Path, ficheros: &[(String, String)]) {
        self.transaccion(dir, &Poner(ficheros.to_vec()));
    }

    /// Publica en `bare` la rama de estado con `ficheros` (ruta y texto)
    /// desde el repo aparte `estado` de la raiz, sin pasar por `tc2`;
    /// devuelve el commit publicado.
    pub fn publicar_estado(
        &self,
        bare: &Path,
        ficheros: &[(impl AsRef<str>, impl AsRef<str>)],
    ) -> String {
        let dir = self.raiz.join("estado");
        self.crudo(&self.raiz, &["init", "-q", "-b", estado::RAMA, "estado"]);
        for (ruta, texto) in ficheros {
            escribir(&dir, ruta.as_ref(), texto.as_ref());
        }
        self.crudo(&dir, &["add", "-A"]);
        self.crudo(&dir, &["commit", "-q", "-m", "estado"]);
        self.crudo(&dir, &["push", "-q", bare.to_str().unwrap(), estado::RAMA]);
        self.crudo(&dir, &["rev-parse", "HEAD"]).trim().to_owned()
    }

    /// Punta de la rama de estado en `bare`.
    pub fn punta(&self, bare: &Path) -> String {
        self.crudo(bare, &["rev-parse", estado::RAMA])
            .trim()
            .to_owned()
    }

    /// `ruta` publicada en la rama de estado de `bare`.
    pub fn publicado(&self, bare: &Path, ruta: &str) -> String {
        String::from_utf8_lossy(&self.publicado_bytes(bare, ruta)).into_owned()
    }

    /// Como [`Fixture::publicado`], con los bytes tal cual.
    pub fn publicado_bytes(&self, bare: &Path, ruta: &str) -> Vec<u8> {
        let show = format!("{}:{ruta}", estado::RAMA);
        git_salida(bare, &self.entorno(), &["show", &show]).stdout
    }

    /// Otro clon del remoto con `origin` en GitHub.
    pub fn clon_github(&self, bare: &Path, nombre: &str) -> PathBuf {
        let d = self.otro_clon(bare, nombre);
        self.crudo(&d, &["remote", "set-url", "origin", ORIGIN]);
        d
    }

    /// Otro clon del remoto con `origin` en GitHub, identificado como la
    /// persona `id`/`login`.
    pub fn clon_de(&self, bare: &Path, nombre: &str, id: u64, login: &str) -> PathBuf {
        let d = self.clon_github(bare, nombre);
        identificar(&d, id, login);
        d
    }

    /// [`Fixture::preparar`] (clon `a`, de ana) y un clon por cada persona
    /// de `otros` (`b`, `c`...), cada uno con su identidad (TASK-066a).
    pub fn equipo<const N: usize>(
        &self,
        p: &Preparar<'_>,
        otros: [(u64, &str); N],
    ) -> (PathBuf, PathBuf, [PathBuf; N]) {
        let (bare, a) = self.preparar(p);
        let clones = std::array::from_fn(|i| {
            let (id, login) = otros[i];
            let nombre = char::from(b'b' + u8::try_from(i).unwrap()).to_string();
            self.clon_de(&bare, &nombre, id, login)
        });
        (bare, a, clones)
    }
}

/// Escenario de [`Fixture::preparar`]: `personas.yml`, `config.yml` y las
/// altas. Por defecto, ana y beto, sin configuracion y sin tareas.
pub struct Preparar<'a> {
    pub personas: &'a str,
    pub config: Option<&'a str>,
    pub altas: &'a [&'a [&'a str]],
}

impl Default for Preparar<'_> {
    fn default() -> Self {
        Self {
            personas: PERSONAS,
            config: None,
            altas: &[],
        }
    }
}

/// La seccion que `approve` exige rellena (TASK-170a).
pub const REUTILIZACION: &str = "## Reutilizacion (Regla 4D)\n\n- `guardar_plan` de este fichero\n";

/// Un plan redactado que se puede aprobar.
pub fn plan_redactado() -> String {
    format!("# Plan\n\nhecho\n\n{REUTILIZACION}")
}

/// Alta de una funcionalidad (los argumentos de `tc2 new`).
pub const FUNC: &[&str] = &[
    "Funcion",
    "--objetivo",
    "Una funcion nueva",
    "--criterio",
    "hace algo",
];

/// Configuracion de firma por variables (`git -c` sin tocar ficheros):
/// `gpg.format=ssh`, `user.signingkey=<clave>` y, para ver que ninguna otra
/// operacion empieza a firmar, `commit.gpgSign=true`.
pub fn con_firma(mut e: Vec<(OsString, OsString)>, clave: &Path) -> Vec<(OsString, OsString)> {
    let clave = clave.to_string_lossy().replace('\\', "/");
    let pares = [
        ("gpg.format", "ssh".to_owned()),
        ("user.signingkey", clave),
        ("commit.gpgSign", "true".to_owned()),
    ];
    e.push(("GIT_CONFIG_COUNT".into(), pares.len().to_string().into()));
    for (n, (k, v)) in pares.into_iter().enumerate() {
        e.push((format!("GIT_CONFIG_KEY_{n}").into(), k.into()));
        e.push((format!("GIT_CONFIG_VALUE_{n}").into(), v.into()));
    }
    e
}

/// `sha` verifica en `bare` con `allowed_signers` y la clave publica de
/// `clave` (firma SSH buena de `prueba@example.com`): la firma de
/// [`con_firma`] (la de `approve`, F4-2, y la de `criterios`, TASK-261).
pub fn verificar_firma(f: &Fixture, bare: &Path, clave: &Path, sha: &str) {
    let publica = std::fs::read_to_string(format!("{}.pub", clave.display())).unwrap();
    let permitidos = f.raiz.join("allowed_signers");
    std::fs::write(&permitidos, format!("prueba@example.com {publica}")).unwrap();
    let permitidos = permitidos.to_string_lossy().replace('\\', "/");
    let opcion = format!("gpg.ssh.allowedSignersFile={permitidos}");
    let v = git_salida(bare, &f.entorno(), &["-c", &opcion, "verify-commit", sha]);
    assert!(super::texto(&v.stderr).contains("Good \"git\" signature"));
}

/// Remoto con personas y configuracion, la tarea de [`FUNC`] planificada por
/// el agente; el clon `a` tiene `origin` en GitHub y la identidad (cache) de
/// ana.
pub fn planificada(f: &Fixture) -> (PathBuf, PathBuf) {
    planificada_con(f, PERSONAS)
}

/// Como [`planificada`], con `personas` como `personas.yml` de la base.
pub fn planificada_con(f: &Fixture, personas: &str) -> (PathBuf, PathBuf) {
    planificada_de(
        f,
        &Preparar {
            personas,
            config: Some(CONFIG_AUTOMATICO),
            altas: &[FUNC],
        },
    )
}

/// Como [`planificada`], con el escenario `p` (su primera alta es TASK-001).
pub fn planificada_de(f: &Fixture, p: &Preparar<'_>) -> (PathBuf, PathBuf) {
    let (bare, a) = f.preparar(p);
    let (c, out, err) = correr(&a, f.entorno_ssh(), &["plan", "TASK-001"]);
    assert_eq!(c, Some(0), "{out} {err}");
    (bare, a)
}

/// Publica `contenido` como `plan-final.md` de TASK-001 con `plan guardar`
/// (el agente).
pub fn guardar_plan(f: &Fixture, a: &Path, entorno: Vec<(OsString, OsString)>, contenido: &str) {
    guardar_plan_de(f, a, entorno, "TASK-001", contenido);
}

/// [`guardar_plan`] de la tarea `id` (TASK-246: el v2 de la del medio de un
/// lote).
pub fn guardar_plan_de(
    f: &Fixture,
    a: &Path,
    entorno: Vec<(OsString, OsString)>,
    id: &str,
    contenido: &str,
) {
    let fuera = f.raiz.join("plan.md");
    std::fs::write(&fuera, contenido).unwrap();
    let (c, out, err) = correr(
        a,
        entorno,
        &[
            "plan",
            "guardar",
            id,
            "plan-final.md",
            fuera.to_str().unwrap(),
        ],
    );
    assert_eq!(c, Some(0), "{out} {err}");
}

/// Remoto con personas y configuracion y `n` tareas del sprint 4
/// (`TASK-001`...), cada una planificada por el agente y con su plan propio
/// guardado; mas `TASK-<n+1>` en el sprint 3, planificada y con plan. El
/// clon `a` tiene `origin` en GitHub y la identidad (cache) de ana.
pub fn preparar_hito(f: &Fixture, n: usize) -> (PathBuf, PathBuf) {
    preparar_hito_con(f, n, |_| true)
}

/// [`preparar_hito`] en el que solo las tareas `i` (desde 1) con
/// `con_plan(i)` guardan su plan; las demas se quedan con el esqueleto que
/// deja `plan` (TASK-246: una tarea del lote que falla de verdad).
pub fn preparar_hito_con(
    f: &Fixture,
    n: usize,
    con_plan: impl Fn(usize) -> bool,
) -> (PathBuf, PathBuf) {
    let titulos: Vec<String> = (1..=n + 1).map(|i| format!("Funcion {i}")).collect();
    let altas: Vec<Vec<&str>> = titulos
        .iter()
        .enumerate()
        .map(|(i, titulo)| {
            let sprint = if i < n { "4" } else { "3" };
            let objetivo = ["--objetivo", "Una funcion nueva", "--criterio", "hace algo"];
            let mut v = vec![titulo.as_str()];
            v.extend(objetivo);
            v.extend(["--sprint", sprint]);
            v
        })
        .collect();
    let altas: Vec<&[&str]> = altas.iter().map(Vec::as_slice).collect();
    let (bare, a) = f.preparar(&Preparar {
        config: Some(CONFIG_AUTOMATICO),
        altas: &altas,
        ..Default::default()
    });
    for i in 1..=n + 1 {
        let id = format!("TASK-{i:03}");
        let (c, out, err) = correr(&a, f.entorno_ssh(), &["plan", &id]);
        assert_eq!(c, Some(0), "{out} {err}");
        if !con_plan(i) {
            continue;
        }
        let fuera = f.raiz.join(format!("plan-{i}.md"));
        std::fs::write(&fuera, format!("# Plan {i}\n\n{REUTILIZACION}")).unwrap();
        let (c, out, err) = correr(
            &a,
            f.entorno_ssh(),
            &[
                "plan",
                "guardar",
                &id,
                "plan-final.md",
                fuera.to_str().unwrap(),
            ],
        );
        assert_eq!(c, Some(0), "{out} {err}");
    }
    (bare, a)
}

/// Cambia `de` por `a` (tiene que estar) en el `tarea.md` publicado de `id`.
pub fn editar(f: &Fixture, dir: &Path, id: &str, de: &str, a: &str) {
    let (de, a) = (de.to_owned(), a.to_owned());
    f.cambiar_estado(dir, &format!("{id}/tarea.md"), move |t| {
        let t = t.unwrap_or_default();
        assert!(t.contains(&de), "{t}");
        t.replacen(&de, &a, 1)
    });
}

/// Lo que `tarea.md` gana con una fila: `antes` con `actualizado` de hoy y
/// la fila `fase` de `por` (la ultima linea de `despues`).
pub fn con_fila(antes: &str, despues: &str, fase: &str, por: &str) -> String {
    let hoy = tc2::fecha::instante(tc2::fecha::ahora());
    let actualizado = antes
        .lines()
        .find_map(|l| l.strip_prefix("actualizado: "))
        .unwrap()
        .to_owned();
    let fila = despues.lines().last().unwrap();
    assert!(fila.starts_with(&format!("| {}T", &hoy[..10])), "{fila}");
    assert!(
        fila.ends_with(&format!(" | {fase} | manual | {por} | {} |", tc2::VERSION)),
        "{fila}"
    );
    format!(
        "{}{fila}\n",
        antes.replacen(
            &format!("actualizado: {actualizado}"),
            &format!("actualizado: \"{}\"", &hoy[..10]),
            1
        )
    )
}

/// Escribe `ficheros` en el worktree de `id` del clon `dir`, los guarda en
/// un commit y, si `publicar`, empuja `rama`.
pub fn tocar(f: &Fixture, dir: &Path, id: &str, rama: &str, ficheros: &[&str], publicar: bool) {
    let wt = worktree(dir, id);
    for r in ficheros {
        escribir(&wt, r, &format!("de {id}\n"));
        f.crudo(&wt, &["add", "--", r]);
    }
    f.crudo(&wt, &["commit", "-q", "-m", &format!("trabajo de {id}")]);
    if publicar {
        f.git_ssh(&wt, &["push", "-q", "origin", rama]);
    }
}

/// Worktree de la tarea `id` en el clon `dir`.
pub fn worktree(dir: &Path, id: &str) -> PathBuf {
    dir.join(".taskcodetwo").join("worktrees").join(id)
}

/// La cuenta de GitHub `id`/`login`. Gemela de `estado::prueba::cuenta`
/// (`src/estado/prueba.rs`), que es `pub(crate)` y no se ve desde aqui.
pub fn cuenta(id: u64, login: &str) -> Cuenta {
    Cuenta {
        proveedor: Proveedor::GitHub,
        id,
        login: login.to_owned(),
    }
}

/// Identifica el clon `dir` como la persona `id`/`login` (cache vigente).
pub fn identificar(dir: &Path, id: u64, login: &str) {
    Cache::en(&dir.join(".git"))
        .guardar(&cuenta(id, login), tc2::fecha::ahora())
        .unwrap();
}

/// `op` con la biblioteca, lanzada por la persona `cuenta` en un terminal
/// (`Quien::Persona`, que el binario solo da con un token real): la linea de
/// contrato.
pub fn como_persona(
    dir: &Path,
    entorno: Vec<(OsString, OsString)>,
    cuenta: Cuenta,
    op: impl FnOnce(&Entorno<'_>) -> Informe,
) -> String {
    como_persona_en(dir, entorno, cuenta, tc2::fecha::ahora(), op)
}

/// [`como_persona`] con el reloj en `ahora` (segundos): p. ej. pasado el
/// umbral de dias sin actividad, sin reescribir nada publicado (TASK-066c).
pub fn como_persona_en(
    dir: &Path,
    entorno: Vec<(OsString, OsString)>,
    cuenta: Cuenta,
    ahora: u64,
    op: impl FnOnce(&Entorno<'_>) -> Informe,
) -> String {
    let q = move || -> Result<Quien, Informe> { Ok(Quien::Persona(cuenta.clone())) };
    con_quien(dir, entorno, &q, ahora, op)
}

/// `op` con la biblioteca, con `quien` como quien la lanza: la linea de
/// contrato (el camino confirmado de TASK-245 no lo usa: lo pasa como el
/// agente para ver que no cuenta).
pub fn con_quien(
    dir: &Path,
    entorno: Vec<(OsString, OsString)>,
    quien: &dyn Fn() -> Result<Quien, Informe>,
    ahora: u64,
    op: impl FnOnce(&Entorno<'_>) -> Informe,
) -> String {
    con_quien_de(dir, entorno, quien, ahora, op).linea()
}

/// [`con_quien`] de una operacion que da otra cosa que un informe (el lote
/// confirmado de TASK-246 da una linea por tarea).
pub fn con_quien_de<T>(
    dir: &Path,
    entorno: Vec<(OsString, OsString)>,
    quien: &dyn Fn() -> Result<Quien, Informe>,
    ahora: u64,
    op: impl FnOnce(&Entorno<'_>) -> T,
) -> T {
    let g = Git::nuevo().con_entorno(entorno);
    let e = Entorno {
        dir,
        git: &g,
        quien,
        catalogo: &sin_catalogo,
        ahora,
    };
    op(&e)
}
