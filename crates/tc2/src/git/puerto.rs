//! Puerto `Git` (ADR F1-4, decision 1): lanza el binario `git` con un entorno
//! fijo en cada llamada y solo con los subcomandos de la lista permitida.
//!
//! La lista permitida es un `enum`: `reset`, `rebase`, `stash` o `clean` no se
//! pueden escribir (RN-05 por construccion, H9). Dentro de los permitidos, los
//! argumentos prohibidos (`--force`, refspec `+`, borrar ramas o tags...) se
//! rechazan antes de lanzar nada.

use std::cell::{Cell, RefCell};
use std::ffi::{OsStr, OsString};
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::i18n::Mensaje;
use crate::i18n::catalogo::git as txt;
use crate::plataforma::Rol;

/// Subcomandos de `git` que la capa puede lanzar (lista permitida de F1-4 B2b,
/// reducida a los que usan las operaciones de F2-2 y la rama de estado de
/// F2-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subcomando {
    /// `git add`
    Add,
    /// `git branch`
    Branch,
    /// `git cat-file` (lectura; `--batch` con la lista por stdin, F2-4b)
    CatFile,
    /// `git commit`
    Commit,
    /// `git commit-tree` (crea un objeto commit; no mueve ninguna rama)
    CommitTree,
    /// `git config` (solo `--get <clave>`, lectura: la clave de firma de la
    /// confirmacion personal, TASK-245)
    Config,
    /// `git diff`
    Diff,
    /// `git fetch`
    Fetch,
    /// `git for-each-ref`
    ForEachRef,
    /// `git hash-object`
    HashObject,
    /// `git ls-files` (lectura; los ficheros versionados del cierre de
    /// confianza, F5-6)
    LsFiles,
    /// `git ls-remote`
    LsRemote,
    /// `git log` (lectura; el historico de la estimacion, F3-13)
    Log,
    /// `git ls-tree`
    LsTree,
    /// `git merge`
    Merge,
    /// `git merge-base`
    MergeBase,
    /// `git merge-tree` (solo `--write-tree`: escribe objetos, no mueve
    /// ninguna ref ni toca el worktree ni el indice; el diff incremental de
    /// la revision IA, F6-6)
    MergeTree,
    /// `git pull`
    Pull,
    /// `git push`
    Push,
    /// `git read-tree` (solo con indice temporal)
    ReadTree,
    /// `git rev-parse`
    RevParse,
    /// `git show`
    Show,
    /// `git show-ref`
    ShowRef,
    /// `git status`
    Status,
    /// `git subtree` (solo `split -P tareas <sha>`, que crea commits y no
    /// mueve ninguna rama, y `-h`, la sonda; la historia de
    /// `tc2 actualizar`, ADR F1-12 punto 3)
    Subtree,
    /// `git switch` (solo `switch -q --no-guess <rama>`: ni crea, ni
    /// adivina una rama de `origin`, ni descarta)
    Switch,
    /// `git tag`
    Tag,
    /// `git update-index` (solo con indice temporal)
    UpdateIndex,
    /// `git update-ref` (solo bajo `refs/taskcodetwo/`)
    UpdateRef,
    /// `git version` (lectura; `tc2 doctor`, F3-8)
    Version,
    /// `git worktree`
    Worktree,
    /// `git write-tree` (solo con indice temporal)
    WriteTree,
}

impl Subcomando {
    /// Nombre del subcomando en la linea de `git`.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Branch => "branch",
            Self::CatFile => "cat-file",
            Self::Commit => "commit",
            Self::CommitTree => "commit-tree",
            Self::Config => "config",
            Self::Diff => "diff",
            Self::Fetch => "fetch",
            Self::ForEachRef => "for-each-ref",
            Self::HashObject => "hash-object",
            Self::LsFiles => "ls-files",
            Self::LsRemote => "ls-remote",
            Self::Log => "log",
            Self::LsTree => "ls-tree",
            Self::Merge => "merge",
            Self::MergeBase => "merge-base",
            Self::MergeTree => "merge-tree",
            Self::Pull => "pull",
            Self::Push => "push",
            Self::ReadTree => "read-tree",
            Self::RevParse => "rev-parse",
            Self::Show => "show",
            Self::ShowRef => "show-ref",
            Self::Status => "status",
            Self::Subtree => "subtree",
            Self::Switch => "switch",
            Self::Tag => "tag",
            Self::UpdateIndex => "update-index",
            Self::UpdateRef => "update-ref",
            Self::Version => "version",
            Self::Worktree => "worktree",
            Self::WriteTree => "write-tree",
        }
    }

    /// Los que trabajan sobre un indice: solo se lanzan con un indice
    /// temporal ([`Git::ejecutar_con_indice`]), nunca sobre el del repo.
    pub fn exige_indice_temporal(self) -> bool {
        matches!(self, Self::ReadTree | Self::UpdateIndex | Self::WriteTree)
    }
}

/// Las ramas de tc2 que [`Git::borrar_rama`] puede borrar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RamaPropia {
    /// La rama de estado ([`crate::huella::RAMA_ESTADO`]).
    Estado,
    /// La rama de `tc2 actualizar` ([`crate::huella::RAMA_FORMATO_2`]).
    Formato2,
    /// La rama de la cadena de formatos 2.x ([`crate::huella::RAMA_CADENA`]).
    Cadena,
}

impl RamaPropia {
    /// Nombre de la rama, sin `refs/heads/`.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Estado => crate::huella::RAMA_ESTADO,
            Self::Formato2 => crate::huella::RAMA_FORMATO_2,
            Self::Cadena => crate::huella::RAMA_CADENA,
        }
    }
}

/// Prefijo de las unicas refs que puede escribir `update-ref` (pendientes y
/// rechazadas de la rama de estado, F2-3). Nunca `refs/heads/*` (F1-4 D3).
pub const PREFIJO_REFS_PROPIAS: &str = crate::huella::PREFIJO_REFS;

/// Lo que devolvio una llamada a `git` que llego a ejecutarse.
#[derive(Debug, Clone)]
pub struct SalidaGit {
    /// Codigo de salida (`-1` si el proceso murio por una senal).
    pub codigo: i32,
    /// Salida estandar, tal cual.
    pub stdout: String,
    /// Salida de error, tal cual.
    pub stderr: String,
}

impl SalidaGit {
    /// Si `git` termino con 0.
    pub fn exito(&self) -> bool {
        self.codigo == 0
    }

    /// Primera linea no vacia de stderr, para un diagnostico.
    pub fn primera_linea_error(&self) -> String {
        primera_linea(&self.stderr)
    }
}

/// Primera linea no vacia de `stderr`, recortada, o `sin mensaje`.
pub(crate) fn primera_linea(stderr: &str) -> String {
    primera_linea_no_vacia(stderr)
        .unwrap_or("sin mensaje")
        .to_owned()
}

/// Primera linea no vacia de `stderr`, recortada; `None` si no hay: el caso
/// vacio lo decide quien llama.
pub(crate) fn primera_linea_no_vacia(stderr: &str) -> Option<&str> {
    stderr.lines().map(str::trim).find(|l| !l.is_empty())
}

/// Lo comun de [`SalidaGit`] y [`SalidaCruda`] para traducir un fallo.
pub(crate) trait Salida {
    /// Codigo de salida.
    fn codigo(&self) -> i32;
    /// Salida de error, tal cual.
    fn stderr(&self) -> &str;
}

impl Salida for SalidaGit {
    fn codigo(&self) -> i32 {
        self.codigo
    }
    fn stderr(&self) -> &str {
        &self.stderr
    }
}

impl Salida for SalidaCruda {
    fn codigo(&self) -> i32 {
        self.codigo
    }
    fn stderr(&self) -> &str {
        &self.stderr
    }
}

/// Lo que devolvio una llamada con entrada por stdin: stdout en bytes, sin
/// convertir (los tamanos de `cat-file --batch` son en bytes).
#[derive(Debug, Clone)]
pub struct SalidaCruda {
    /// Codigo de salida (`-1` si el proceso murio por una senal).
    pub codigo: i32,
    /// Salida estandar, en bytes.
    pub stdout: Vec<u8>,
    /// Salida de error, tal cual.
    pub stderr: String,
}

/// La llamada no llego a ejecutarse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorGit {
    /// Llamada prohibida por la capa (argumento o indice), ya como mensaje
    /// del catalogo.
    Prohibido(Mensaje),
    /// No se pudo lanzar el binario.
    Lanzar(String),
}

impl std::fmt::Display for ErrorGit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Una sola fuente del texto: el catalogo, en espanol.
        f.write_str(&self.mensaje().texto(crate::i18n::Idioma::Es))
    }
}

impl ErrorGit {
    /// El error como mensaje del catalogo (F2-8): lo que va al diagnostico
    /// se traduce; `Display` es su texto en espanol.
    pub fn mensaje(&self) -> Mensaje {
        match self {
            Self::Prohibido(m) => m.clone(),
            Self::Lanzar(e) => Mensaje::nuevo(&txt::NO_SE_PUDO_LANZAR_GIT).con("error", e),
        }
    }
}

/// Variables que, heredadas, harian que `git` mirase otro repo u otro indice.
/// Ademas se quitan las de los tokens por rol ([`Rol::variable`], TASK-245):
/// ni `git` ni sus hooks (`commit` y `push` de la persona, TASK-189) ven un
/// `TC2_TOKEN_*` del proceso, venga del panel, de la terminal o del
/// vigilante.
const ENTORNO_QUITADO: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_NAMESPACE",
];

/// Entorno fijo de cada llamada (F1-4, decision 1). `GIT_OPTIONAL_LOCKS=0`
/// (F2-14): una lectura como `status` no reescribe el indice de paso, asi
/// que `tc2 desinstalar --simular` no cambia ni un byte del repo.
const ENTORNO_FIJO: [(&str, &str); 6] = [
    ("LC_ALL", "C"),
    ("GIT_OPTIONAL_LOCKS", "0"),
    ("LANG", "C"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_PAGER", "cat"),
    ("GIT_EDITOR", "true"),
];

/// Ningun git de `tc2` ejecuta hooks (F9-5, TASK-067a): con `core.hooksPath`
/// en hooks versionados, un PR que los cambia correria con cada commit,
/// push, worktree o ref que toca `tc2` (`reference-transaction` salta en
/// cada actualizacion de ref, tambien en un `fetch`). Un `-c` gana a
/// `GIT_CONFIG_*` del entorno.
///
/// El valor es un **fichero** que ya existe: git busca `<valor>/<hook>` y
/// bajo un fichero no puede haber nada. Fuera de Windows, `/dev/null`. En
/// Windows `/dev/null` no es un fichero: `rev-parse --git-path` da
/// `/dev/null/pre-commit`, una ruta sin unidad que la auditoria externa (N3,
/// TASK-192) leyo como `C:\dev\null\pre-commit`, carpeta que puede crear
/// cualquier usuario. Git 2.56 para Windows no ejecuto un hook alli, pero no
/// se depende de eso: se usa el
/// propio ejecutable de `tc2`, que solo cambia quien ya controla `tc2` (y, si
/// no se sabe, `ntdll.dll` del sistema).
fn sin_hooks() -> &'static OsStr {
    static VALOR: OnceLock<OsString> = OnceLock::new();
    VALOR.get_or_init(|| {
        let mut v = OsString::from("core.hooksPath=");
        v.push(ruta_sin_hooks());
        v
    })
}

/// La ruta de [`sin_hooks`].
fn ruta_sin_hooks() -> OsString {
    if !cfg!(windows) {
        return OsString::from("/dev/null");
    }
    if let Ok(exe) = std::env::current_exe()
        && exe.is_file()
    {
        return exe.into_os_string();
    }
    let raiz = std::env::var_os("SystemRoot").unwrap_or_else(|| OsString::from(r"C:\Windows"));
    Path::new(&raiz)
        .join("System32")
        .join("ntdll.dll")
        .into_os_string()
}

/// Puerto `Git`: un binario `git` y un registro de cada llamada.
#[derive(Debug)]
pub struct Git {
    binario: OsString,
    entorno_extra: Vec<(OsString, OsString)>,
    /// Entradas de config de ambito «command» (`GIT_CONFIG_KEY_<n>` y
    /// `GIT_CONFIG_VALUE_<n>`) como pares `(clave, valor)`: se numeran al
    /// lanzar, a continuacion de las que ya traiga el proceso.
    config: Vec<(OsString, OsString)>,
    registro: RefCell<Vec<String>>,
    /// Si `commit` y `push` corren ahora con los hooks del proyecto (solo
    /// mientras vive un [`HooksDeLaPersona`]).
    hooks: Cell<bool>,
    /// Puerto con el entorno del agente ([`Git::derivado`]): nunca ejecuta
    /// hooks, que verian su token.
    de_agente: bool,
}

/// Guardia de [`Git::hooks_de_la_persona`]: al soltarlo, el puerto vuelve a
/// no ejecutar ningun hook.
#[must_use]
pub(crate) struct HooksDeLaPersona<'a> {
    git: &'a Git,
    antes: bool,
}

impl Drop for HooksDeLaPersona<'_> {
    fn drop(&mut self) {
        self.git.hooks.set(self.antes);
    }
}

impl Default for Git {
    fn default() -> Self {
        Self::nuevo()
    }
}

impl Git {
    /// El `git` del `PATH`, con el entorno del proceso mas el entorno fijo.
    pub fn nuevo() -> Self {
        Self {
            binario: OsString::from("git"),
            entorno_extra: Vec::new(),
            config: Vec::new(),
            registro: RefCell::new(Vec::new()),
            hooks: Cell::new(false),
            de_agente: false,
        }
    }

    /// Puerto con otro binario en lugar de `git` (solo tests: un git falso
    /// que provoca salidas que el real no da).
    #[cfg(test)]
    pub(crate) fn con_binario(binario: impl Into<OsString>) -> Self {
        Self {
            binario: binario.into(),
            ..Self::nuevo()
        }
    }

    /// Anade variables de entorno a cada llamada, a las que ya tenga el
    /// puerto, sin quitarlas (acumula, no sustituye, asi que el orden de
    /// varias llamadas no importa): los tests aislan asi la configuracion
    /// del usuario sin tocar el entorno del proceso, y el entorno del agente
    /// de F6-1 (`plataforma::entorno_git`: cabecera de autenticacion por
    /// `GIT_CONFIG_*` y autor) nunca pasa por la linea de ordenes ni por el
    /// registro. Las entradas `GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_<n>` y
    /// `GIT_CONFIG_VALUE_<n>` se acumulan: cada lote se numera a
    /// continuacion de los anteriores y de las que ya traiga el proceso, sin
    /// pisar ninguna.
    #[must_use]
    pub fn con_entorno(mut self, vars: Vec<(OsString, OsString)>) -> Self {
        let (resto, config) = separar_config(vars);
        self.entorno_extra.extend(resto);
        self.config.extend(config);
        self
    }

    /// Un puerto nuevo con el binario y el entorno de este mas `vars` (como
    /// [`Git::con_entorno`]) y el registro vacio: el entorno del agente
    /// para una sola peticion (el `push` de `review`, F6-2) sin tocar el
    /// puerto con el que corre la transaccion.
    #[must_use]
    pub fn derivado(&self, vars: Vec<(OsString, OsString)>) -> Self {
        Self {
            binario: self.binario.clone(),
            entorno_extra: self.entorno_extra.clone(),
            config: self.config.clone(),
            registro: RefCell::new(Vec::new()),
            hooks: Cell::new(false),
            de_agente: true,
        }
        .con_entorno(vars)
    }

    /// Mientras viva el guardia, `commit` y `push` ejecutan los hooks del
    /// proyecto, como el git de la persona (TASK-189, decision de Carlos):
    /// su pre-commit de lint, el pre-push de Git LFS. Solo lo usan
    /// `guardar` y el push de la rama de la tarea; el resto de subcomandos
    /// y de operaciones (estado, aprobaciones, worktrees, fetch, tags)
    /// siguen sin hooks (F9-5). Un puerto [`Git::derivado`] (entorno del
    /// agente, con su token) no los ejecuta nunca.
    pub(crate) fn hooks_de_la_persona(&self) -> HooksDeLaPersona<'_> {
        let antes = self.hooks.replace(!self.de_agente);
        HooksDeLaPersona { git: self, antes }
    }

    /// Copia del registro: una linea `git <subcomando> <args>` por llamada
    /// ejecutada.
    pub fn registro(&self) -> Vec<String> {
        self.registro.borrow().clone()
    }

    /// Lanza `git <sub> <args>` en `dir`. Devuelve `Ok` aunque `git` termine
    /// con error (lo interpreta la operacion); `Err` si no llega a lanzarse.
    pub fn ejecutar(
        &self,
        dir: &Path,
        sub: Subcomando,
        args: &[&str],
    ) -> Result<SalidaGit, ErrorGit> {
        if sub.exige_indice_temporal() {
            return Err(ErrorGit::Prohibido(
                Mensaje::nuevo(&txt::SIN_INDICE_TEMPORAL).con("sub", sub.nombre()),
            ));
        }
        self.lanzar(dir, sub, args, None)
    }

    /// Como [`Git::ejecutar`], pero con `GIT_INDEX_FILE=indice`: solo para
    /// `read-tree`, `update-index` y `write-tree`, que asi nunca tocan el
    /// indice del repo. `indice` tiene que ser una ruta absoluta.
    pub fn ejecutar_con_indice(
        &self,
        dir: &Path,
        sub: Subcomando,
        args: &[&str],
        indice: &Path,
    ) -> Result<SalidaGit, ErrorGit> {
        if !sub.exige_indice_temporal() {
            return Err(ErrorGit::Prohibido(
                Mensaje::nuevo(&txt::CON_INDICE_TEMPORAL).con("sub", sub.nombre()),
            ));
        }
        if !indice.is_absolute() {
            return Err(ErrorGit::Prohibido(
                Mensaje::nuevo(&txt::INDICE_RELATIVO).con("sub", sub.nombre()),
            ));
        }
        self.lanzar(dir, sub, args, Some(indice))
    }

    /// Lanza `git <sub> <args>` en `dir` con `entrada` por stdin. Solo dos
    /// formas: `cat-file` (lectura en lote, F2-4b) y exactamente
    /// `hash-object -w --no-filters --stdin-paths` (escritura de blobs de la
    /// rama de estado sin rutas en la linea de ordenes, TASK-127).
    pub fn ejecutar_con_entrada(
        &self,
        dir: &Path,
        sub: Subcomando,
        args: &[&str],
        entrada: &[u8],
    ) -> Result<SalidaCruda, ErrorGit> {
        let permitida = match sub {
            Subcomando::CatFile => true,
            Subcomando::HashObject => args == HASH_OBJECT_STDIN,
            _ => false,
        };
        if !permitida {
            return Err(ErrorGit::Prohibido(
                Mensaje::nuevo(&txt::SIN_ENTRADA).con("sub", sub.nombre()),
            ));
        }
        self.lanzar_con_entrada(dir, sub, args, None, entrada)
    }

    /// Como [`Git::ejecutar_con_entrada`], con `GIT_INDEX_FILE=indice`: solo
    /// exactamente `update-index --add -z --index-info` y con `indice`
    /// absoluto (TASK-127). Las entradas van por stdin, no por argumentos.
    pub fn ejecutar_con_indice_y_entrada(
        &self,
        dir: &Path,
        sub: Subcomando,
        args: &[&str],
        indice: &Path,
        entrada: &[u8],
    ) -> Result<SalidaCruda, ErrorGit> {
        if sub != Subcomando::UpdateIndex || args != UPDATE_INDEX_STDIN {
            return Err(ErrorGit::Prohibido(
                Mensaje::nuevo(&txt::SIN_ENTRADA).con("sub", sub.nombre()),
            ));
        }
        if !indice.is_absolute() {
            return Err(ErrorGit::Prohibido(
                Mensaje::nuevo(&txt::INDICE_RELATIVO).con("sub", sub.nombre()),
            ));
        }
        self.lanzar_con_entrada(dir, sub, args, Some(indice), entrada)
    }

    /// Como [`Git::ejecutar`], con stdout en bytes, sin convertir: solo
    /// `ls-tree`, cuyas rutas pueden no ser UTF-8 y se miran tal cual
    /// (R2-1 de la ronda 2 de TASK-186; el texto con perdida confunde una
    /// ruta con un U+FFFD de verdad con una que no es UTF-8).
    pub fn ejecutar_crudo(
        &self,
        dir: &Path,
        sub: Subcomando,
        args: &[&str],
    ) -> Result<SalidaCruda, ErrorGit> {
        if sub != Subcomando::LsTree {
            return Err(ErrorGit::Prohibido(
                Mensaje::nuevo(&txt::SIN_SALIDA_CRUDA).con("sub", sub.nombre()),
            ));
        }
        comprobar_argumentos(sub, args)?;
        salida_cruda(self.comando(dir, sub, args, None).output())
    }

    /// `git commit-tree -S <args>` en `dir`: la unica forma firmada (F4-2,
    /// `approve`). `args` son los de un `commit-tree` normal (sin `-S`, que
    /// pone esta funcion): fuera de aqui la capa no pide ninguna firma
    /// (`commit` y `commit-tree` con `-S` o `--gpg-sign`, y `tag` con `-s`,
    /// `--sign`, `-u` o `--local-user`, se rechazan sin lanzar git; lo que
    /// firme la configuracion de la persona en un `commit` o un `tag -a`,
    /// como `commit.gpgSign` o `tag.gpgSign`, no lo controla el puerto).
    /// La entrada estandar se hereda para que `ssh-keygen` (o
    /// `gpg`) pueda pedir la frase de paso por el terminal de la persona;
    /// stdout (el sha) y stderr (el fallo de la firma) se capturan.
    pub fn ejecutar_firmado(&self, dir: &Path, args: &[&str]) -> Result<SalidaGit, ErrorGit> {
        comprobar_argumentos(Subcomando::CommitTree, args)?;
        let mut firmados = Vec::with_capacity(args.len() + 1);
        firmados.push(FIRMA);
        firmados.extend_from_slice(args);
        let mut cmd = self.comando(dir, Subcomando::CommitTree, &firmados, None);
        cmd.stdin(Stdio::inherit())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        salida(cmd.spawn().and_then(std::process::Child::wait_with_output))
    }

    fn lanzar_con_entrada(
        &self,
        dir: &Path,
        sub: Subcomando,
        args: &[&str],
        indice: Option<&Path>,
        entrada: &[u8],
    ) -> Result<SalidaCruda, ErrorGit> {
        comprobar_argumentos(sub, args)?;
        let mut cmd = self.comando(dir, sub, args, indice);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut hijo = cmd.spawn().map_err(|e| ErrorGit::Lanzar(e.to_string()))?;
        let stdin = hijo.stdin.take();
        // La entrada se escribe en otro hilo mientras se lee la salida: si
        // no, con muchas rutas se llenarian las dos tuberias y se bloquearia.
        // Un fallo al escribir (git ya termino) se ve en su codigo y stderr.
        let salida = std::thread::scope(|s| {
            s.spawn(move || {
                if let Some(mut e) = stdin {
                    let _ = e.write_all(entrada);
                }
            });
            hijo.wait_with_output()
        });
        salida_cruda(salida)
    }

    /// Borra una rama propia de tc2 si sigue en `viejo`:
    /// `git update-ref -d refs/heads/<rama> <viejo>`. Es la unica excepcion a
    /// «nunca `refs/heads/*`» (F1-4 D3): la rama la fija [`RamaPropia`], no
    /// quien llama, y con el valor viejo no se borra un commit que no se ha
    /// visto. La usan `tc2 desinstalar --borrar-tareas` (F2-14, C7) y la
    /// vuelta atras de `tc2 actualizar` (ADR F1-12 punto 4).
    pub fn borrar_rama(
        &self,
        dir: &Path,
        rama: RamaPropia,
        viejo: &str,
    ) -> Result<SalidaGit, ErrorGit> {
        if !super::es_sha(viejo) {
            return Err(ErrorGit::Prohibido(
                Mensaje::nuevo(&txt::ARGUMENTO_PROHIBIDO)
                    .con("argumento", format!("update-ref -d {viejo}")),
            ));
        }
        let r = format!("refs/heads/{}", rama.nombre());
        salida(
            self.comando(dir, Subcomando::UpdateRef, &["-d", &r, viejo], None)
                .output(),
        )
    }

    /// `git -c ... <sub> <args>` en `dir` con el entorno fijo, y su linea en
    /// el registro.
    fn comando(
        &self,
        dir: &Path,
        sub: Subcomando,
        args: &[&str],
        indice: Option<&Path>,
    ) -> Command {
        let mut cmd = Command::new(&self.binario);
        cmd.current_dir(dir)
            .args(["-c", "color.ui=never", "-c", "core.quotepath=false"]);
        if !(self.hooks.get() && matches!(sub, Subcomando::Commit | Subcomando::Push)) {
            cmd.arg("-c").arg(sin_hooks());
        }
        cmd.arg(sub.nombre()).args(args);
        for v in ENTORNO_QUITADO {
            cmd.env_remove(v);
        }
        for rol in Rol::TODOS {
            cmd.env_remove(rol.variable());
        }
        for (k, v) in ENTORNO_FIJO {
            cmd.env(k, v);
        }
        for (k, v) in &self.entorno_extra {
            cmd.env(k, v);
        }
        if !self.config.is_empty() {
            let previas = std::env::var("GIT_CONFIG_COUNT")
                .ok()
                .and_then(|n| n.trim().parse::<usize>().ok())
                .unwrap_or(0);
            for (k, v) in numerar_config(previas, &self.config) {
                cmd.env(k, v);
            }
        }
        if let Some(i) = indice {
            cmd.env("GIT_INDEX_FILE", i);
        }
        self.registro
            .borrow_mut()
            .push(format!("git {} {}", sub.nombre(), args.join(" ")));
        cmd
    }

    /// Como [`Git::ejecutar`] con `push`, y ademas el codigo con el que
    /// salio el pre-push del proyecto si corrio y fallo (TASK-189). Solo con
    /// [`Git::hooks_de_la_persona`]: git lo deja en su traza trace2
    /// (`child_start` con `hook_name` y su `child_exit`), que se escribe en
    /// una carpeta propia recien creada y se borra despues. Sin hooks, o si
    /// esa carpeta no se puede crear, `None`.
    pub(crate) fn push_con_traza(
        &self,
        dir: &Path,
        args: &[&str],
    ) -> Result<(SalidaGit, Option<i64>), ErrorGit> {
        comprobar_argumentos(Subcomando::Push, args)?;
        let mut cmd = self.comando(dir, Subcomando::Push, args, None);
        static N: AtomicU64 = AtomicU64::new(0);
        let carpeta = std::env::temp_dir().join(format!(
            "tc2-traza-push-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        // `create_dir` falla si ya existe: nadie mas puede haber dejado alli
        // un enlace hacia otro fichero.
        let traza = (self.hooks.get() && std::fs::create_dir(&carpeta).is_ok())
            .then(|| carpeta.join("traza.json"));
        if let Some(t) = &traza {
            cmd.env("GIT_TRACE2_EVENT", t);
        }
        let s = salida(cmd.output());
        let hook = traza
            .and_then(|t| std::fs::read_to_string(t).ok())
            .and_then(|t| pre_push_fallido(&t));
        let _ = std::fs::remove_dir_all(&carpeta);
        Ok((s?, hook))
    }

    fn lanzar(
        &self,
        dir: &Path,
        sub: Subcomando,
        args: &[&str],
        indice: Option<&Path>,
    ) -> Result<SalidaGit, ErrorGit> {
        comprobar_argumentos(sub, args)?;
        salida(self.comando(dir, sub, args, indice).output())
    }
}

/// El codigo distinto de 0 del pre-push en una traza trace2 de git (un
/// evento JSON por linea), o `None` si no corrio o salio bien. Solo cuentan
/// los eventos del git del push (el `sid` del primer evento): un git que
/// lance el propio hook hereda la traza y escribe en ella sus hijos, con
/// otro `sid` (ronda 3 de revision de TASK-189).
fn pre_push_fallido(traza: &str) -> Option<i64> {
    let todos: Vec<serde_json::Value> = traza
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let sid = todos.first()?["sid"].as_str()?.to_owned();
    let eventos: Vec<&serde_json::Value> =
        todos.iter().filter(|e| e["sid"] == sid.as_str()).collect();
    let id = eventos
        .iter()
        .find(|e| e["event"] == "child_start" && e["hook_name"] == "pre-push")?["child_id"]
        .as_i64()?;
    let codigo = eventos
        .iter()
        .find(|e| e["event"] == "child_exit" && e["child_id"].as_i64() == Some(id))?["code"]
        .as_i64()?;
    (codigo != 0).then_some(codigo)
}

/// La [`SalidaGit`] de un proceso terminado: codigo (`-1` si lo mato una
/// senal), stdout y stderr en UTF-8 con perdida. Si no llego a lanzarse,
/// [`ErrorGit::Lanzar`].
fn salida(r: std::io::Result<std::process::Output>) -> Result<SalidaGit, ErrorGit> {
    let s = salida_cruda(r)?;
    Ok(SalidaGit {
        codigo: s.codigo,
        stdout: texto_de(&s.stdout),
        stderr: s.stderr,
    })
}

/// Como [`salida`], con stdout en bytes: la [`SalidaCruda`].
fn salida_cruda(r: std::io::Result<std::process::Output>) -> Result<SalidaCruda, ErrorGit> {
    let s = r.map_err(|e| ErrorGit::Lanzar(e.to_string()))?;
    Ok(SalidaCruda {
        codigo: s.status.code().unwrap_or(-1),
        stderr: texto_de(&s.stderr),
        stdout: s.stdout,
    })
}

/// Bytes de una tuberia de git como texto UTF-8 con perdida.
fn texto_de(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Unica forma de `hash-object` con entrada por stdin: una ruta por linea.
pub const HASH_OBJECT_STDIN: &[&str] = &["-w", "--no-filters", "--stdin-paths"];

/// Unica forma de `update-index` con entrada por stdin: entradas
/// `<modo> <sha>\t<ruta>` terminadas en NUL, siempre contra un indice temporal.
pub const UPDATE_INDEX_STDIN: &[&str] = &["--add", "-z", "--index-info"];

/// La opcion de firma de `commit-tree`: solo la pone
/// [`Git::ejecutar_firmado`].
const FIRMA: &str = "-S";

/// Argumentos prohibidos dentro de los subcomandos permitidos (F1-4,
/// decision 3). Se mira cada argumento entero, no subcadenas (H9), y cada
/// letra de un grupo de opciones cortas (`-qf` es `-q -f`). No se
/// miran el texto de un mensaje (`-m <texto>` en `commit` y `tag`) ni las
/// rutas tras `--` en los subcomandos que las aceptan (`add`, `commit`,
/// `status`, `diff`): ahi una palabra como `--force` es dato, no opcion.
fn comprobar_argumentos(sub: Subcomando, args: &[&str]) -> Result<(), ErrorGit> {
    let prohibido = |a: &str| {
        Err(ErrorGit::Prohibido(
            Mensaje::nuevo(&txt::ARGUMENTO_PROHIBIDO)
                .con("argumento", format!("{} {a}", sub.nombre())),
        ))
    };
    let con_rutas = matches!(
        sub,
        Subcomando::Add | Subcomando::Commit | Subcomando::Status | Subcomando::Diff
    );
    let con_mensaje = matches!(
        sub,
        Subcomando::Commit | Subcomando::Tag | Subcomando::CommitTree
    );
    let mut iter = args.iter().copied();
    while let Some(a) = iter.next() {
        if a == "--" && con_rutas {
            break;
        }
        if a == "-m" && con_mensaje {
            iter.next();
            continue;
        }
        if es_prohibido(sub, a) {
            return prohibido(a);
        }
    }
    if sub == Subcomando::Pull && !args.contains(&"--ff-only") {
        return prohibido("sin --ff-only");
    }
    if sub == Subcomando::UpdateRef && !forma_de_update_ref(args) {
        return prohibido(&args.join(" "));
    }
    // `-h` es la sonda de que `git subtree` esta instalado (TASK-186).
    if sub == Subcomando::Subtree
        && !matches!(args, ["-h"])
        && !matches!(args, ["split", "-P", "tareas", sha] if super::es_sha(sha))
    {
        return prohibido(&args.join(" "));
    }
    // TASK-245: `config` solo lee una clave; nunca escribe ni lista.
    if sub == Subcomando::Config
        && !matches!(args, ["--get", clave] if !clave.is_empty() && !clave.starts_with('-'))
    {
        return prohibido(&args.join(" "));
    }
    // `--no-guess`: sin la rama local, `switch` no la crea desde
    // `origin/<rama>` (MEN-2 de la ronda 1 de TASK-064b).
    if sub == Subcomando::Switch
        && !matches!(args, ["-q", "--no-guess", rama] if !rama.is_empty() && !rama.starts_with('-'))
    {
        return prohibido(&args.join(" "));
    }
    Ok(())
}

/// `update-ref` solo con `<ref> <nuevo> [<viejo>]` o `-d <ref> <viejo>`, y la
/// ref bajo [`PREFIJO_REFS_PROPIAS`]: nunca una rama, nunca `--stdin`.
fn forma_de_update_ref(args: &[&str]) -> bool {
    let propia = |r: &str| {
        r.strip_prefix(PREFIJO_REFS_PROPIAS)
            .is_some_and(|resto| !resto.is_empty() && !resto.contains(".."))
    };
    let valor = |v: &str| !v.is_empty() && !v.starts_with('-');
    match args {
        ["-d", r, viejo] => propia(r) && valor(viejo),
        [r, nuevo] => propia(r) && valor(nuevo),
        [r, nuevo, viejo] => propia(r) && valor(nuevo) && valor(viejo),
        _ => false,
    }
}

/// Si `a` esta prohibido en `sub`, entero o, si es un grupo de opciones
/// cortas (`-xyz`, un solo guion), por cualquiera de sus letras (`-x`, `-y`,
/// `-z`): git acepta `push -qf` como `push -q -f`. Cierra ante la duda: un
/// valor pegado (`-mfoo`) tambien se despliega.
fn es_prohibido(sub: Subcomando, a: &str) -> bool {
    let grupo = a
        .strip_prefix('-')
        .filter(|r| !r.starts_with('-') && r.chars().count() > 1)
        .unwrap_or_default();
    es_prohibido_solo(sub, a)
        || grupo
            .chars()
            .any(|c| es_prohibido_solo(sub, &format!("-{c}")))
}

fn es_prohibido_solo(sub: Subcomando, a: &str) -> bool {
    if a.starts_with("--force") {
        return true;
    }
    match sub {
        Subcomando::Push => {
            matches!(
                a,
                "-f" | "-d" | "--delete" | "--mirror" | "--prune" | "--all"
            ) || a.starts_with('+')
                || a.starts_with(':')
        }
        Subcomando::Branch => matches!(
            a,
            "-f" | "-d" | "-D" | "-m" | "-M" | "-c" | "-C" | "--delete" | "--move" | "--copy"
        ),
        Subcomando::Worktree => a == "-f",
        // Ningun tag firmado lo pide la capa (F4-2): ni `-s`, ni `--sign`,
        // ni `-u<clave>`/`--local-user`.
        Subcomando::Tag => {
            matches!(a, "-d" | "-f" | "--delete" | "-s" | "--sign")
                || a.starts_with("-u")
                || a.starts_with("--local-user")
        }
        Subcomando::Merge => a == "--abort",
        // La firma solo por `ejecutar_firmado` (F4-2): ni `-S`, ni
        // `-S<clave>`, ni `--gpg-sign[=<clave>]` en un `commit` o un
        // `commit-tree` normal.
        Subcomando::Commit => a == "--amend" || a.starts_with(FIRMA) || a.starts_with("--gpg-sign"),
        Subcomando::CommitTree => a.starts_with(FIRMA) || a.starts_with("--gpg-sign"),
        Subcomando::ReadTree => matches!(a, "-u" | "-m" | "--reset") || a.starts_with("--prefix"),
        _ => false,
    }
}

/// Variable de entorno (o entrada de config) `(nombre, valor)`.
type Par = (OsString, OsString);

/// Separa de `vars` las entradas de config de ambito «command»: devuelve las
/// demas variables y los pares `(clave, valor)` de `GIT_CONFIG_KEY_<n>` y
/// `GIT_CONFIG_VALUE_<n>` para `n` menor que `GIT_CONFIG_COUNT`, en orden
/// (las que git no leeria, por encima de la cuenta o sin pareja, se
/// descartan).
fn separar_config(vars: Vec<Par>) -> (Vec<Par>, Vec<Par>) {
    let mut resto = Vec::new();
    let mut cuenta = 0usize;
    let mut claves = std::collections::BTreeMap::new();
    let mut valores = std::collections::BTreeMap::new();
    for (k, v) in vars {
        let nombre = k.to_str().unwrap_or_default();
        if nombre == "GIT_CONFIG_COUNT" {
            cuenta = v.to_str().and_then(|n| n.trim().parse().ok()).unwrap_or(0);
        } else if let Some(n) = nombre
            .strip_prefix("GIT_CONFIG_KEY_")
            .and_then(|n| n.parse::<usize>().ok())
        {
            claves.insert(n, v);
        } else if let Some(n) = nombre
            .strip_prefix("GIT_CONFIG_VALUE_")
            .and_then(|n| n.parse::<usize>().ok())
        {
            valores.insert(n, v);
        } else {
            resto.push((k, v));
        }
    }
    let config = (0..cuenta)
        .filter_map(|n| Some((claves.remove(&n)?, valores.remove(&n)?)))
        .collect();
    (resto, config)
}

/// Variables `GIT_CONFIG_*` de `config` numeradas tras las `previas` que ya
/// trae el proceso, con la cuenta total.
fn numerar_config(previas: usize, config: &[(OsString, OsString)]) -> Vec<(OsString, OsString)> {
    let mut vars = vec![(
        OsString::from("GIT_CONFIG_COUNT"),
        OsString::from((previas + config.len()).to_string()),
    )];
    for (i, (k, v)) in config.iter().enumerate() {
        let n = previas + i;
        vars.push((OsString::from(format!("GIT_CONFIG_KEY_{n}")), k.clone()));
        vars.push((OsString::from(format!("GIT_CONFIG_VALUE_{n}")), v.clone()));
    }
    vars
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TASK-189 (decision de Carlos): con el guardia, solo `commit` y `push`
    /// pierden el `-c core.hooksPath`; el resto de subcomandos, un puerto
    /// sin guardia (o con el guardia ya soltado) y un puerto derivado con el
    /// entorno del agente lo llevan siempre.
    #[test]
    fn los_hooks_de_la_persona_solo_en_commit_y_push() {
        let sin_hooks_en = |g: &Git, sub| {
            g.comando(Path::new("."), sub, &[], None)
                .get_args()
                .any(|a| a == sin_hooks())
        };
        let g = Git::nuevo();
        let agente = g.derivado(vec![]);
        for sub in [Subcomando::Commit, Subcomando::Push, Subcomando::Fetch] {
            assert!(sin_hooks_en(&g, sub), "{}", sub.nombre());
        }
        {
            let _h = g.hooks_de_la_persona();
            let _a = agente.hooks_de_la_persona();
            assert!(!sin_hooks_en(&g, Subcomando::Commit));
            assert!(!sin_hooks_en(&g, Subcomando::Push));
            for sub in [
                Subcomando::Fetch,
                Subcomando::Add,
                Subcomando::UpdateRef,
                Subcomando::Tag,
            ] {
                assert!(sin_hooks_en(&g, sub), "{}", sub.nombre());
            }
            for sub in [Subcomando::Commit, Subcomando::Push] {
                assert!(sin_hooks_en(&agente, sub), "agente: {}", sub.nombre());
            }
            // Un guardia anidado devuelve, al soltarse, el estado de antes.
            {
                let _otro = g.hooks_de_la_persona();
            }
            assert!(!sin_hooks_en(&g, Subcomando::Commit), "anidado");
        }
        assert!(sin_hooks_en(&g, Subcomando::Commit));
        assert!(sin_hooks_en(&g, Subcomando::Push));
    }

    /// Ronda 3 de revision de TASK-189: un git que lanza el propio pre-push
    /// escribe en la misma traza, con otro `sid` y sus propios `child_id`;
    /// solo cuentan los del git del push.
    #[test]
    fn el_pre_push_fallido_se_lee_solo_del_git_del_push() {
        let ev = |sid: &str, resto: &str| format!("{{\"sid\":\"{sid}\",{resto}}}");
        let traza = |hijo_codigo: i64, hook_codigo: i64| {
            [
                ev("P", r#""event":"version""#),
                ev("P", r#""event":"child_start","child_id":0,"child_class":"transport/file""#),
                ev("P", r#""event":"child_start","child_id":1,"child_class":"hook","hook_name":"pre-push""#),
                ev("P/H", r#""event":"version""#),
                ev("P/H", r#""event":"child_start","child_id":1,"child_class":"?""#),
                ev("P/H", &format!(r#""event":"child_exit","child_id":1,"code":{hijo_codigo}"#)),
                ev("P", &format!(r#""event":"child_exit","child_id":1,"code":{hook_codigo}"#)),
                ev("P", r#""event":"child_exit","child_id":0,"code":0"#),
            ]
            .join("\n")
        };
        assert_eq!(pre_push_fallido(&traza(0, 1)), Some(1));
        assert_eq!(pre_push_fallido(&traza(5, 0)), None);
        assert_eq!(pre_push_fallido(&ev("P", r#""event":"version""#)), None);
    }

    /// TASK-192 (N3 de la auditoria externa): el `core.hooksPath` que pone
    /// el puerto hace que git busque cada hook bajo algo que existe y no es
    /// una carpeta, donde no se puede crear nada. Con `/dev/null` en Windows
    /// el padre no existe: es una ruta sin unidad (`\dev\null`).
    #[test]
    fn los_hooks_se_buscan_bajo_un_fichero() -> crate::git::prueba::R<()> {
        let raiz = crate::git::prueba::carpeta("puerto-sin-hooks")?;
        crate::git::prueba::aislar(&raiz)?;
        crate::git::prueba::sh(&raiz, &raiz, &["init", "-q", "r"])?;
        let g = Git::nuevo().con_entorno(crate::git::prueba::entorno(&raiz));
        let s = g
            .ejecutar(
                &raiz.join("r"),
                Subcomando::RevParse,
                &["--git-path", "hooks/pre-commit"],
            )
            .map_err(|e| format!("{e:?}"))?;
        let hook = Path::new(s.stdout.trim());
        let padre = hook.parent().ok_or("sin padre")?;
        // Existe y no es una carpeta: un fichero en Windows, el dispositivo
        // `/dev/null` fuera (ronda 1 de revision: no es `is_file`).
        assert!(
            padre.exists() && !padre.is_dir(),
            "{}: el padre no existe o es una carpeta",
            hook.display()
        );
        assert_eq!(padre.as_os_str(), ruta_sin_hooks().as_os_str());
        Ok(())
    }

    /// Puerto con un binario inexistente: si una llamada llegara a lanzarse,
    /// el error seria `Lanzar`, no `Prohibido`.
    fn git_sin_binario() -> Git {
        Git::con_binario("no-existe-este-git")
    }

    fn par(k: &str, v: &str) -> (OsString, OsString) {
        (OsString::from(k), OsString::from(v))
    }

    /// 4D-11 (TASK-154): una sola conversion de `Output` a `SalidaGit`:
    /// codigo, stdout y stderr lossy en su campo, `-1` si lo mato una senal
    /// (solo observable en Unix) y `Lanzar` si no llego a lanzarse.
    #[test]
    fn salida_convierte_el_output_y_el_fallo_al_lanzar() -> Result<(), ErrorGit> {
        #[cfg(unix)]
        use std::os::unix::process::ExitStatusExt;
        #[cfg(windows)]
        use std::os::windows::process::ExitStatusExt;
        let output = |status| std::process::Output {
            status,
            stdout: b"sha\xff".to_vec(),
            stderr: b"fatal".to_vec(),
        };
        // Codigo 3: en Unix el estado crudo lleva el codigo en el segundo byte.
        #[cfg(unix)]
        let crudo = 3 << 8;
        #[cfg(windows)]
        let crudo = 3;
        let s = salida(Ok(output(std::process::ExitStatus::from_raw(crudo))))?;
        assert_eq!(s.codigo, 3);
        assert_eq!(s.stdout, "sha\u{fffd}");
        assert_eq!(s.stderr, "fatal");
        #[cfg(unix)]
        {
            // Senal 9: sin codigo de salida.
            let s = salida(Ok(output(std::process::ExitStatus::from_raw(9))))?;
            assert_eq!(s.codigo, -1);
        }
        let e = salida(Err(std::io::Error::other("sin binario"))).err();
        assert_eq!(e, Some(ErrorGit::Lanzar("sin binario".into())));
        Ok(())
    }

    /// MEN-4 / MENOR-5 de la ronda 1 de TASK-047: los lotes de
    /// `GIT_CONFIG_*` se acumulan en cualquier orden y se numeran tras los
    /// que ya trae el proceso, sin pisar ninguno.
    #[test]
    fn las_entradas_de_config_se_acumulan_y_se_numeran_tras_las_previas() {
        let g = Git::nuevo()
            .con_entorno(vec![
                par("GIT_CONFIG_COUNT", "1"),
                par("GIT_CONFIG_KEY_0", "a.b"),
                par("GIT_CONFIG_VALUE_0", "1"),
                par("OTRA", "x"),
            ])
            .con_entorno(vec![
                par("GIT_CONFIG_COUNT", "2"),
                par("GIT_CONFIG_KEY_0", "c.d"),
                par("GIT_CONFIG_VALUE_0", "2"),
                par("GIT_CONFIG_KEY_1", "e.f"),
                par("GIT_CONFIG_VALUE_1", "3"),
                // Fuera de la cuenta: git no la leeria.
                par("GIT_CONFIG_KEY_5", "no.vale"),
            ]);
        assert_eq!(g.entorno_extra, vec![par("OTRA", "x")]);
        assert_eq!(
            g.config,
            vec![par("a.b", "1"), par("c.d", "2"), par("e.f", "3")]
        );
        assert_eq!(
            numerar_config(2, &g.config),
            vec![
                par("GIT_CONFIG_COUNT", "5"),
                par("GIT_CONFIG_KEY_2", "a.b"),
                par("GIT_CONFIG_VALUE_2", "1"),
                par("GIT_CONFIG_KEY_3", "c.d"),
                par("GIT_CONFIG_VALUE_3", "2"),
                par("GIT_CONFIG_KEY_4", "e.f"),
                par("GIT_CONFIG_VALUE_4", "3"),
            ]
        );
    }

    #[test]
    fn rechaza_cada_argumento_prohibido_sin_lanzar_git() {
        let git = git_sin_binario();
        // Una fila por regla de `es_prohibido` y de la decision 3 de F1-4,
        // formas cortas y largas.
        let casos: &[(Subcomando, &[&str])] = &[
            (Subcomando::Push, &["--force", "origin", "r"]),
            (Subcomando::Push, &["--force-with-lease", "origin", "r"]),
            (Subcomando::Push, &["-f", "origin", "r"]),
            (Subcomando::Push, &["-d", "origin", "r"]),
            (Subcomando::Push, &["--delete", "origin", "r"]),
            (Subcomando::Push, &["--mirror", "origin"]),
            (Subcomando::Push, &["--prune", "origin"]),
            (Subcomando::Push, &["--all", "origin"]),
            (Subcomando::Push, &["origin", "+r:r"]),
            (Subcomando::Push, &["origin", ":r"]),
            (Subcomando::Branch, &["-f", "r", "HEAD"]),
            (Subcomando::Branch, &["--force", "r", "HEAD"]),
            (Subcomando::Branch, &["-d", "r"]),
            (Subcomando::Branch, &["-D", "r"]),
            (Subcomando::Branch, &["--delete", "r"]),
            (Subcomando::Branch, &["-m", "r", "s"]),
            (Subcomando::Branch, &["-M", "r", "s"]),
            (Subcomando::Branch, &["--move", "r", "s"]),
            (Subcomando::Branch, &["-c", "r", "s"]),
            (Subcomando::Branch, &["-C", "r", "s"]),
            (Subcomando::Branch, &["--copy", "r", "s"]),
            (Subcomando::Worktree, &["remove", "-f", "w"]),
            (Subcomando::Worktree, &["remove", "--force", "w"]),
            (Subcomando::Tag, &["-d", "v1"]),
            (Subcomando::Tag, &["--delete", "v1"]),
            (Subcomando::Tag, &["-f", "v1"]),
            (Subcomando::Tag, &["--force", "v1"]),
            (Subcomando::Merge, &["--abort"]),
            (Subcomando::Commit, &["--amend", "-m", "x"]),
            (Subcomando::CommitTree, &["-S", "abc", "-m", "x"]),
            (Subcomando::CommitTree, &["abc", "-Sclave", "-m", "x"]),
            (Subcomando::CommitTree, &["--gpg-sign", "abc", "-m", "x"]),
            (
                Subcomando::CommitTree,
                &["--gpg-sign=clave", "abc", "-m", "x"],
            ),
            (Subcomando::Commit, &["-q", "-S", "-m", "x"]),
            (Subcomando::Commit, &["-Sclave", "-m", "x"]),
            (Subcomando::Commit, &["--gpg-sign", "-m", "x"]),
            (Subcomando::Tag, &["-s", "-m", "m", "--", "v1", "abc"]),
            (Subcomando::Tag, &["--sign", "-m", "m", "v1"]),
            (Subcomando::Tag, &["-u", "clave", "-m", "m", "v1"]),
            (Subcomando::Tag, &["-uclave", "-m", "m", "v1"]),
            (Subcomando::Tag, &["--local-user=clave", "-m", "m", "v1"]),
            (Subcomando::Pull, &["origin", "develop"]),
            (Subcomando::UpdateRef, &["refs/heads/develop", "abc"]),
            (Subcomando::UpdateRef, &["refs/remotes/origin/x", "abc"]),
            (Subcomando::UpdateRef, &["-d", "refs/heads/develop", "abc"]),
            (Subcomando::UpdateRef, &["--stdin"]),
            (Subcomando::UpdateRef, &["-d", "refs/taskcodetwo/p/1"]),
            (Subcomando::UpdateRef, &["refs/taskcodetwo/", "abc"]),
            // El prefijo viejo ya no es propio (TASK-116).
            (
                Subcomando::UpdateRef,
                // intencionado: caso de rechazo del nombre viejo
                &["refs/taskcode/pendientes/000001", "abc"],
            ),
            (
                Subcomando::UpdateRef,
                &["refs/taskcodetwo/../heads/x", "abc"],
            ),
            (
                Subcomando::UpdateRef,
                &["--no-deref", "refs/taskcodetwo/p/1", "abc"],
            ),
            (
                Subcomando::UpdateRef,
                &["refs/taskcodetwo/p/1", "abc", "def", "x"],
            ),
            (Subcomando::ReadTree, &["abc"]),
            (Subcomando::UpdateIndex, &["--add", "a"]),
            (Subcomando::WriteTree, &[]),
            // Opciones cortas agrupadas que contienen una prohibida: git las
            // acepta (A4-10 de la auditoria 4D).
            (Subcomando::Push, &["-qf", "origin", "r"]),
            (Subcomando::Branch, &["-qD", "x"]),
            (Subcomando::Worktree, &["remove", "-ff", "w"]),
        ];
        for (sub, args) in casos {
            let r = git.ejecutar(Path::new("."), *sub, args);
            assert!(
                matches!(r, Err(ErrorGit::Prohibido(_))),
                "{sub:?} {args:?}: {r:?}"
            );
        }
        assert!(git.registro().is_empty());
    }

    #[test]
    fn mensajes_y_rutas_no_son_opciones() {
        let git = git_sin_binario();
        let permitidos: &[(Subcomando, &[&str])] = &[
            (Subcomando::Push, &["--porcelain", "origin", "a:b"]),
            // Agrupadas sin ninguna prohibida.
            (Subcomando::Push, &["-qv", "--porcelain", "origin", "a:b"]),
            (
                Subcomando::Commit,
                &["-q", "-m", "--force no se usa", "--only", "--", "a.txt"],
            ),
            (Subcomando::Add, &["--", "--force-x.txt"]),
            (Subcomando::Status, &["--porcelain", "--", "--amend"]),
            (Subcomando::Tag, &["-a", "-m", "-d", "--", "v1", "abc"]),
            // El texto del mensaje no es una opcion de firma; tras `--` en
            // `commit` hay rutas.
            (Subcomando::Tag, &["-a", "-m", "-s", "--", "v1", "abc"]),
            (
                Subcomando::Commit,
                &["-q", "-m", "-S", "--only", "--", "-S.txt"],
            ),
            (Subcomando::Pull, &["-q", "--ff-only", "origin", "develop"]),
        ];
        for (sub, args) in permitidos {
            let r = git.ejecutar(Path::new("."), *sub, args);
            assert!(
                matches!(r, Err(ErrorGit::Lanzar(_))),
                "{sub:?} {args:?}: {r:?}"
            );
        }
        // Con indice temporal solo los tres de indice, con ruta absoluta y
        // sin las formas que tocarian el worktree.
        let indice = std::env::temp_dir().join("indice-de-prueba");
        let r = git.ejecutar_con_indice(Path::new("."), Subcomando::Commit, &[], &indice);
        assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{r:?}");
        let r = git.ejecutar_con_indice(
            Path::new("."),
            Subcomando::WriteTree,
            &[],
            Path::new("relativo"),
        );
        assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{r:?}");
        for malo in ["-u", "-m", "--reset", "--prefix=x/"] {
            let r = git.ejecutar_con_indice(
                Path::new("."),
                Subcomando::ReadTree,
                &[malo, "abc"],
                &indice,
            );
            assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{malo}: {r:?}");
        }
        let r = git.ejecutar_con_indice(
            Path::new("."),
            Subcomando::UpdateIndex,
            &["--force-remove", "a"],
            &indice,
        );
        assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{r:?}");
        let r = git.ejecutar_con_indice(Path::new("."), Subcomando::ReadTree, &["abc"], &indice);
        assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
        for ok in [
            &["refs/taskcodetwo/pendientes/000001", "abc"][..],
            &["refs/taskcodetwo/pendientes/000001", "abc", "0000"][..],
            &["-d", "refs/taskcodetwo/pendientes/000001", "abc"][..],
        ] {
            let r = git.ejecutar(Path::new("."), Subcomando::UpdateRef, ok);
            assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{ok:?}: {r:?}");
        }
        // Entrada por stdin: `cat-file`, y `hash-object` y `update-index`
        // solo en su forma exacta (TASK-127).
        for sub in [Subcomando::UpdateRef, Subcomando::Push, Subcomando::Show] {
            let r = git.ejecutar_con_entrada(Path::new("."), sub, &["--stdin"], b"x\n");
            assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{sub:?}: {r:?}");
        }
        for malo in [
            &["--stdin"][..],
            &["-w", "--stdin-paths"][..],
            &["-w", "--no-filters", "--stdin-paths", "x"][..],
        ] {
            let r = git.ejecutar_con_entrada(Path::new("."), Subcomando::HashObject, malo, b"x\n");
            assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{malo:?}: {r:?}");
        }
        let r = git.ejecutar_con_entrada(Path::new("."), Subcomando::CatFile, &["--batch"], b"");
        assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
        let r = git.ejecutar_con_entrada(
            Path::new("."),
            Subcomando::HashObject,
            HASH_OBJECT_STDIN,
            b"",
        );
        assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
        // `update-index` por stdin: nunca sin indice temporal, ni relativo,
        // ni con otra forma; `update-ref --stdin` sigue prohibido.
        let r = git.ejecutar_con_entrada(
            Path::new("."),
            Subcomando::UpdateIndex,
            UPDATE_INDEX_STDIN,
            b"",
        );
        assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{r:?}");
        let casos: &[(Subcomando, &[&str], &Path)] = &[
            (
                Subcomando::UpdateIndex,
                UPDATE_INDEX_STDIN,
                Path::new("relativo"),
            ),
            (Subcomando::UpdateIndex, &["--index-info"], &indice),
            (Subcomando::UpdateIndex, &["--add", "--index-info"], &indice),
            (Subcomando::UpdateRef, &["--stdin"], &indice),
            (Subcomando::HashObject, HASH_OBJECT_STDIN, &indice),
        ];
        for (sub, args, ind) in casos {
            let r = git.ejecutar_con_indice_y_entrada(Path::new("."), *sub, args, ind, b"");
            assert!(
                matches!(r, Err(ErrorGit::Prohibido(_))),
                "{sub:?} {args:?}: {r:?}"
            );
        }
        let r = git.ejecutar_con_indice_y_entrada(
            Path::new("."),
            Subcomando::UpdateIndex,
            UPDATE_INDEX_STDIN,
            &indice,
            b"",
        );
        assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
        // Tras `--` en push no hay rutas: se sigue mirando.
        let r = git.ejecutar(Path::new("."), Subcomando::Push, &["origin", "--", "+r:r"]);
        assert!(matches!(r, Err(ErrorGit::Prohibido(_))));
    }

    /// F4-2: la unica forma firmada es `ejecutar_firmado`, que pone el `-S`
    /// ella misma; un `-S` o `--gpg-sign` de mas se rechaza sin lanzar git.
    /// El texto del mensaje no es una opcion.
    #[test]
    fn la_firma_solo_por_ejecutar_firmado() {
        let git = git_sin_binario();
        for malo in [
            &["-S", "abc", "-m", "x"][..],
            &["abc", "-Sclave", "-m", "x"][..],
            &["--gpg-sign=clave", "abc", "-m", "x"][..],
        ] {
            let r = git.ejecutar_firmado(Path::new("."), malo);
            assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{malo:?}: {r:?}");
        }
        assert!(git.registro().is_empty());
        let r = git.ejecutar_firmado(Path::new("."), &["abc", "-p", "def", "-m", "-S de texto"]);
        assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
        assert_eq!(
            git.registro(),
            ["git commit-tree -S abc -p def -m -S de texto"]
        );
        let r = git.ejecutar(Path::new("."), Subcomando::CommitTree, &["abc", "-m", "-S"]);
        assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
    }

    /// TASK-153 (MEN-3 de la revision 1): el borrado de una rama propia
    /// solo sale con un SHA completo; con otro valor ni se lanza git.
    #[test]
    fn borrar_rama_exige_un_sha() {
        let git = git_sin_binario();
        for rama in [RamaPropia::Estado, RamaPropia::Formato2, RamaPropia::Cadena] {
            for malo in ["", "abc", "HEAD", &"A".repeat(40), &"a".repeat(41)] {
                let r = git.borrar_rama(Path::new("."), rama, malo);
                assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{malo}: {r:?}");
            }
            let r = git.borrar_rama(Path::new("."), rama, &"a".repeat(40));
            assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
        }
        assert_eq!(RamaPropia::Estado.nombre(), "taskcodetwo/tareas");
        assert_eq!(RamaPropia::Formato2.nombre(), "actualizar/formato-2");
        assert_eq!(RamaPropia::Cadena.nombre(), "actualizar/cadena");
    }

    /// TASK-064b: `subtree` solo como `split -P tareas <sha>` y `switch`
    /// solo como `switch -q --no-guess <rama>`; cualquier otra forma no
    /// lanza git.
    #[test]
    fn subtree_y_switch_solo_en_su_forma() {
        let git = git_sin_binario();
        let sha = "a".repeat(40);
        let malos: [(Subcomando, Vec<&str>); 17] = [
            (Subcomando::Subtree, vec!["split", "-P", "tareas"]),
            (Subcomando::Subtree, vec!["split", "-P", "otra", &sha]),
            (Subcomando::Subtree, vec!["split", "-P", "tareas", "HEAD"]),
            (
                Subcomando::Subtree,
                vec!["split", "-P", "tareas", &sha, "--rejoin"],
            ),
            (Subcomando::Subtree, vec!["add", "-P", "tareas", &sha]),
            (Subcomando::Subtree, vec!["-h", "x"]),
            (Subcomando::Subtree, vec!["--help"]),
            (
                Subcomando::Subtree,
                vec!["push", "-P", "tareas", "origin", "x"],
            ),
            (Subcomando::Switch, vec!["-c", "x"]),
            (Subcomando::Switch, vec!["-q", "-C"]),
            (Subcomando::Switch, vec!["-q", "x", "--discard-changes"]),
            (Subcomando::Switch, vec!["-f", "x"]),
            (Subcomando::Switch, vec!["x"]),
            (Subcomando::Switch, vec!["-q", ""]),
            (Subcomando::Switch, vec!["-q", "develop"]),
            (Subcomando::Switch, vec!["-q", "--no-guess", "-c"]),
            (Subcomando::Switch, vec!["-q", "--guess", "develop"]),
        ];
        for (sub, args) in malos {
            let r = git.ejecutar(Path::new("."), sub, &args);
            assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{args:?}: {r:?}");
        }
        // Salida en bytes solo para `ls-tree` (MEN-1 de la ronda 1 de
        // TASK-187a).
        for sub in [Subcomando::Tag, Subcomando::CatFile, Subcomando::Show] {
            let r = git.ejecutar_crudo(Path::new("."), sub, &[]);
            assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{sub:?}: {r:?}");
        }
        let r = git.ejecutar_crudo(Path::new("."), Subcomando::LsTree, &["HEAD"]);
        assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
        for (sub, args) in [
            (Subcomando::Subtree, vec!["split", "-P", "tareas", &sha]),
            (Subcomando::Subtree, vec!["-h"]),
            (Subcomando::Switch, vec!["-q", "--no-guess", "develop"]),
        ] {
            let r = git.ejecutar(Path::new("."), sub, &args);
            assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{args:?}: {r:?}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests_repo {
    use super::*;
    use crate::git::prueba::{aislar, carpeta, entorno, sh};

    /// MEN-2 de la ronda 1 de TASK-064b: con `origin/actualizar/formato-2`
    /// y sin la rama local, `switch` falla y no la crea desde `origin`.
    #[test]
    fn switch_sin_rama_local_no_la_adivina() {
        let d = carpeta("puerto-no-guess").unwrap();
        aislar(&d).unwrap();
        let origen = d.join("origen");
        sh(&d, &d, &["init", "-q", "-b", "develop", "origen"]).unwrap();
        sh(&d, &origen, &["commit", "-q", "--allow-empty", "-m", "uno"]).unwrap();
        sh(&d, &origen, &["branch", "actualizar/formato-2"]).unwrap();
        sh(&d, &d, &["clone", "-q", "origen", "clon"]).unwrap();
        let clon = d.join("clon");
        let g = Git::nuevo().con_entorno(entorno(&d));
        let s = g
            .ejecutar(
                &clon,
                Subcomando::Switch,
                &["-q", "--no-guess", RamaPropia::Formato2.nombre()],
            )
            .unwrap();
        assert!(!s.exito(), "{s:?}");
        assert!(
            sh(
                &d,
                &clon,
                &[
                    "rev-parse",
                    "--verify",
                    "-q",
                    "refs/heads/actualizar/formato-2"
                ]
            )
            .is_err()
        );
        assert_eq!(
            sh(&d, &clon, &["branch", "--show-current"]).unwrap(),
            "develop"
        );
    }
}
