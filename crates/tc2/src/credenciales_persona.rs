//! Detector de credenciales de persona en la maquina (TASK-296, T-A del ADR
//! F11-3, D7): si en el PC que maneja el agente queda una credencial de la
//! persona que podria aprobar un PR de confirmacion por ella. Lo usan
//! `tc2 doctor` (hallazgo `entorno credenciales-persona`, [`hallazgo`]) y
//! `approve` y `finish` con `--confirmar github` ([`confirmar_github`]), que
//! falla cerrado con `rechazada motivo=credencial-de-persona-en-maquina`
//! antes de cualquier llamada a la plataforma.
//!
//! Que bloquea (D3 del plan): una cuenta de `gh` del host de `origin`, activa
//! o no, con `repo` o `public_repo`, o que `gh` no da por buena
//! (`gh-ilegible`: sin `state=success` no hay scopes); `TC2_TOKEN_PERSONA`
//! en el entorno del proceso, en `HKCU\Environment`, en el entorno de la
//! maquina (HKLM) o en un perfil de shell; las variables de
//! [`presencia::TOKENS_GH`] persistentes (registro o perfil) y, en el
//! proceso, las que `gh` no ha juzgado por sus scopes (solo juzga la de mas
//! precedencia, la de su `tokenSource`; R1-SOMBRA); y toda entrada del
//! administrador de credenciales cuyo destino nombra GitHub, salvo el
//! llavero de `gh` (`gh:`). Lo que no se puede leer bloquea (`*-ilegible` y
//! `perfil-ilegible:<perfil>`). Una cuenta de `gh` en `success` sin scopes
//! (PAT fine-grained o token de App, la configuracion de D7.1) pasa:
//! `alcance=no-visible`.
//!
//! Nunca se lee un valor ([`Sondas`] no tiene ningun metodo que lo devuelva,
//! D2 y D4): del registro solo el codigo de salida de `reg query`, de los
//! perfiles solo el codigo de salida de `findstr` sobre cada uno (y sus dos
//! primeros bytes, para no dar por limpio uno en UTF-16), del proceso solo si
//! la variable existe y de `gh` y `cmdkey` solo estado, origen, scopes y
//! destinos.
//!
//! Alcance honesto (D8): esto comprueba la configuracion de la maquina para
//! D7; no es una barrera contra un agente malicioso, que no necesita `tc2`.
//! La garantia es D7 cumplida por la persona.

use std::path::{Path, PathBuf};

use crate::contrato::{Informe, Resultado};
use crate::doctor::{Estado, Hallazgo};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::presencia as txt;
use crate::plataforma::credenciales::Rol;
use crate::presencia::TOKENS_GH;
use crate::sistema;

/// Motivo del rechazo y del aviso.
pub const MOTIVO: &str = "credencial-de-persona-en-maquina";

/// Arreglo del aviso de `doctor`: D7 del ADR F11-3 y su nota TASK-296.
pub const ARREGLO: &str = "ver-adr-F11-3-D7";

/// Entorno del usuario en el registro.
pub const HKCU: &str = r"HKCU\Environment";

/// Entorno de la maquina en el registro.
pub const HKLM: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

/// Lo que se le pide a `gh auth status --json hosts`: por cuenta, una linea
/// `estado<TAB>origen<TAB>scopes`. El JSON no tiene campo de token (medido
/// el 2026-12-31 con gh 2.95.0: `active`, `gitProtocol`, `host`, `login`,
/// `scopes`, `state`, `tokenSource`).
pub const JQ_GH: &str = r#".hosts[][] | [.state, .tokenSource, (.scopes // "")] | join("\t")"#;

/// Scopes clasicos de `gh` que escriben en PR.
pub const SCOPES_DE_ESCRITURA: [&str; 2] = ["repo", "public_repo"];

/// Prefijo del llavero de `gh` en el administrador de credenciales (lo
/// juzga `gh auth status`).
pub const PREFIJO_GH: &str = "gh:";

/// Prefijo de las entradas de Git Credential Manager.
pub const PREFIJO_GCM: &str = "git:";

/// Donde mira el detector. Ningun metodo devuelve el valor de un secreto
/// (D2): en produccion, [`SondasDelSistema`]; en los tests, un doble.
pub trait Sondas {
    /// La salida de `gh auth status --hostname <host> --json hosts --jq`
    /// con [`JQ_GH`]; `Ok(None)` si `gh` no esta instalado.
    fn gh(&self, host: &str) -> Result<Option<String>, String>;
    /// Si la variable `nombre` esta en el entorno del proceso.
    fn en_proceso(&self, nombre: &str) -> bool;
    /// Si el valor `nombre` esta en la clave `clave` del registro.
    fn en_registro(&self, clave: &str, nombre: &str) -> Result<bool, String>;
    /// Los perfiles de shell (su etiqueta, p. ej. `.bashrc` o
    /// `PowerShell/profile.ps1`) que nombran alguno de `nombres` o que no se
    /// pueden leer; `Err` si no se sabe donde estan.
    fn perfiles_con(&self, nombres: &[&str]) -> Result<Vec<Perfil>, String>;
    /// La salida de `cmdkey /list` (destinos; sin contrasenas).
    fn cmdkey(&self) -> Result<String, String>;
}

/// Un perfil de shell que cuenta, por su etiqueta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Perfil {
    /// Nombra alguno de los nombres buscados: `perfil:<etiqueta>`.
    Nombra(String),
    /// No se puede mirar (UTF-16, que `findstr` no lee, o `findstr` falla;
    /// R1-UTF16): `perfil-ilegible:<etiqueta>`, falla cerrado.
    Ilegible(String),
}

/// Prefijo de un perfil que no se pudo mirar.
pub const PERFIL_ILEGIBLE: &str = "perfil-ilegible:";

/// Lo que encontro el detector.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Deteccion {
    /// Las credenciales que bloquean `--confirmar github`, sin repetir y en
    /// el orden en que se miraron (vocabulario cerrado de D5).
    pub bloquean: Vec<String>,
    /// Entradas del administrador de credenciales que bloquean.
    pub cmdkey: usize,
    /// Alguna cuenta de `gh` en `success` sin scopes (no se ve si escribe
    /// en PR: limite de R295-N1).
    pub alcance_no_visible: bool,
}

impl Deteccion {
    fn anadir(&mut self, c: impl Into<String>) {
        let c = c.into();
        if !self.bloquean.contains(&c) {
            self.bloquean.push(c);
        }
    }

    /// Si hay alguna credencial (no solo lecturas fallidas).
    fn alguna_credencial(&self) -> bool {
        self.bloquean
            .iter()
            .any(|c| !c.ends_with("-ilegible") && !c.starts_with(PERFIL_ILEGIBLE))
    }
}

/// Lo que dice `gh` de las cuentas del host ([`de_gh`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LecturaGh<'a> {
    /// `gh-escritura` y `gh-ilegible`, por cuenta.
    pub bloquean: Vec<&'static str>,
    /// Alguna cuenta en `success` sin scopes.
    pub sin_scopes: bool,
    /// El `tokenSource` de cada cuenta: las variables de entorno que `gh`
    /// ha juzgado (R1-SOMBRA).
    pub origenes: Vec<&'a str>,
}

/// Lo que dice `gh` de las cuentas del host (funcion pura): `gh-escritura`
/// si alguna (activa o no) tiene [`SCOPES_DE_ESCRITURA`], `gh-ilegible` si
/// alguna no esta en `success` o una linea no se entiende; si alguna en
/// `success` no tiene scopes; y el origen del token de cada cuenta.
pub fn de_gh(salida: &str) -> LecturaGh<'_> {
    let mut l_gh = LecturaGh::default();
    for l in salida.lines().map(|l| l.trim_end_matches('\r')) {
        if l.trim().is_empty() {
            continue;
        }
        let campos: Vec<&str> = l.split('\t').collect();
        let [estado, origen, scopes] = campos.as_slice() else {
            l_gh.bloquean.push("gh-ilegible");
            continue;
        };
        l_gh.origenes.push(origen);
        if *estado != "success" {
            l_gh.bloquean.push("gh-ilegible");
            continue;
        }
        let scopes: Vec<&str> = scopes
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if scopes.is_empty() {
            l_gh.sin_scopes = true;
        } else if scopes.iter().any(|s| SCOPES_DE_ESCRITURA.contains(s)) {
            l_gh.bloquean.push("gh-escritura");
        }
    }
    l_gh
}

/// Si `gh` ha juzgado la variable `nombre` del proceso para `host`
/// (R1-SOMBRA): es el `tokenSource` de alguna cuenta del host y, en
/// `github.com`, no es una `*_ENTERPRISE_TOKEN` (que `gh` solo usa para
/// GitHub Enterprise). `gh` solo informa de la de mas precedencia
/// (`GH_TOKEN` antes que `GITHUB_TOKEN`): la tapada no se ha juzgado.
fn juzgada_por_gh(nombre: &str, origenes: &[&str], host: &str) -> bool {
    origenes.contains(&nombre) && !(host == "github.com" && nombre.ends_with("_ENTERPRISE_TOKEN"))
}

/// Los destinos de `cmdkey /list` que nombran GitHub (funcion pura): lo que
/// va tras `target=` (independiente del idioma de `Destino:`/`Target:`) si
/// contiene `github` sin distinguir mayusculas y no empieza por
/// [`PREFIJO_GH`].
pub fn destinos_github(cmdkey: &str) -> Vec<&str> {
    cmdkey
        .lines()
        .filter_map(|l| l.split_once("target=").map(|(_, d)| d.trim()))
        .filter(|d| d.to_lowercase().contains("github") && !d.starts_with(PREFIJO_GH))
        .collect()
}

/// La deteccion completa con `s` para el host `host` (D3).
pub fn deteccion(s: &dyn Sondas, host: &str) -> Deteccion {
    let mut d = Deteccion::default();
    let salida_gh = s.gh(host);
    let mut origenes = Vec::new();
    match &salida_gh {
        Ok(None) => {}
        Ok(Some(salida)) => {
            let l = de_gh(salida);
            for b in l.bloquean {
                d.anadir(b);
            }
            d.alcance_no_visible = l.sin_scopes;
            origenes = l.origenes;
        }
        Err(_) => d.anadir("gh-ilegible"),
    }
    let persona = Rol::Persona.variable();
    if s.en_proceso(persona) {
        d.anadir(format!("{persona}@proceso"));
    }
    // R1-SOMBRA: las de `gh` en el proceso que `gh` no ha juzgado por sus
    // scopes (tapadas por otra de mas precedencia, de Enterprise en
    // github.com, o sin `gh` que las juzgue) bloquean por nombre.
    for nombre in TOKENS_GH {
        if s.en_proceso(nombre) && !juzgada_por_gh(nombre, &origenes, host) {
            d.anadir(format!("{nombre}@proceso"));
        }
    }
    let nombres: Vec<&str> = std::iter::once(persona)
        .chain(TOKENS_GH.iter().copied())
        .collect();
    for nombre in &nombres {
        for (etiqueta, clave) in [("hkcu", HKCU), ("hklm", HKLM)] {
            match s.en_registro(clave, nombre) {
                Ok(true) => d.anadir(format!("{nombre}@{etiqueta}")),
                Ok(false) => {}
                Err(_) => d.anadir("registro-ilegible"),
            }
        }
    }
    match s.perfiles_con(&nombres) {
        Ok(v) => {
            for p in v {
                d.anadir(match p {
                    Perfil::Nombra(e) => format!("perfil:{e}"),
                    Perfil::Ilegible(e) => format!("{PERFIL_ILEGIBLE}{e}"),
                });
            }
        }
        Err(_) => d.anadir("perfiles-ilegible"),
    }
    match s.cmdkey() {
        Ok(texto) => {
            for destino in destinos_github(&texto) {
                d.cmdkey += 1;
                d.anadir(if destino.starts_with(PREFIJO_GCM) {
                    "cmdkey:gcm"
                } else {
                    "cmdkey:otra"
                });
            }
        }
        Err(_) => d.anadir("administrador-ilegible"),
    }
    d
}

/// El hallazgo `entorno credenciales-persona` de `doctor` (funcion pura):
/// `aviso` con alguna credencial (y lo ilegible, en la misma lista),
/// `no-comprobado motivo=credenciales-ilegibles` si solo fallo la lectura,
/// y `ok` (con `alcance=no-visible` si `gh` no da scopes) sin nada.
pub fn hallazgo(d: &Deteccion) -> Hallazgo {
    let h = |e: Estado| Hallazgo::nuevo("entorno", "credenciales-persona", e);
    let lista = d.bloquean.join(",");
    if d.alguna_credencial() {
        h(Estado::Aviso)
            .motivo(MOTIVO)
            .con("credenciales", lista)
            .con("cmdkey", d.cmdkey.to_string())
            .arreglo(ARREGLO)
    } else if !d.bloquean.is_empty() {
        h(Estado::NoComprobado)
            .motivo("credenciales-ilegibles")
            .con("credenciales", lista)
    } else if d.alcance_no_visible {
        h(Estado::Ok).con("alcance", "no-visible")
    } else {
        h(Estado::Ok)
    }
}

/// El `rechazada motivo=credencial-de-persona-en-maquina credenciales=...`
/// de `op` sobre `ids` si algo bloquea (tambien lo ilegible: falla
/// cerrado); `None` si no.
pub fn rechazo(op: &str, ids: &str, d: &Deteccion) -> Option<Informe> {
    if d.bloquean.is_empty() {
        return None;
    }
    Some(
        Informe::nuevo(op, Resultado::Rechazada)
            .con("motivo", MOTIVO)
            .con_lista("credenciales", d.bloquean.clone())
            .diagnostico(
                Mensaje::nuevo(&txt::CREDENCIAL_EN_MAQUINA)
                    .con("op", op)
                    .con("id", ids)
                    .con("credenciales", d.bloquean.join(",")),
            ),
    )
}

/// `--confirmar github` de `op` sobre `ids` en el host `host` (D7 del plan):
/// primero el detector; solo si nada bloquea, `pedir` (que en T-A dice
/// [`no_disponible`] hasta que T-C ponga el pedir). Asi ningun PR se crea
/// con una credencial de la persona en la maquina.
pub fn confirmar_github(
    op: &str,
    ids: &str,
    s: &dyn Sondas,
    host: &str,
    pedir: &mut dyn FnMut() -> Informe,
) -> Informe {
    rechazo(op, ids, &deteccion(s, host)).unwrap_or_else(pedir)
}

/// El `rechazada motivo=confirmacion-no-disponible` de `--confirmar github`
/// mientras no hay pedir (T-A; lo pone T-C, TASK-299) y fuera de Windows.
pub fn no_disponible(op: &str, ids: &str) -> Informe {
    Informe::nuevo(op, Resultado::Rechazada)
        .con("motivo", "confirmacion-no-disponible")
        .diagnostico(
            Mensaje::nuevo(&txt::CONFIRMACION_REMOTA_NO_DISPONIBLE)
                .con("op", op)
                .con("id", ids),
        )
}

/// Los perfiles de shell que se miran (D4, lista fija): los de `bash`/`zsh`
/// en `casa` y los de PowerShell 5 y 7 en `documentos` (la carpeta
/// Documentos real, que puede estar en OneDrive) y, si es otra carpeta, en
/// `casa\Documents` con la etiqueta `~/Documents/...` (R1-NOASCII: esa ruta
/// sale de `USERPROFILE` exacta, sin pasar por la salida de `reg`). Etiqueta
/// y ruta.
pub fn perfiles(casa: &Path, documentos: &Path) -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = [".bashrc", ".bash_profile", ".profile", ".zshrc"]
        .iter()
        .map(|f| ((*f).to_owned(), casa.join(f)))
        .collect();
    let de_casa = casa.join("Documents");
    let misma = |a: &Path, b: &Path| {
        let n = |p: &Path| p.to_string_lossy().trim_end_matches('\\').to_lowercase();
        n(a) == n(b)
    };
    let mut carpetas = vec![("", documentos)];
    if !misma(documentos, &de_casa) {
        carpetas.push(("~/Documents/", &de_casa));
    }
    for (prefijo, docs) in carpetas {
        for carpeta in ["WindowsPowerShell", "PowerShell"] {
            for f in ["Microsoft.PowerShell_profile.ps1", "profile.ps1"] {
                v.push((
                    format!("{prefijo}{carpeta}/{f}"),
                    docs.join(carpeta).join(f),
                ));
            }
        }
    }
    v
}

/// La carpeta Documentos de la salida de `reg query <Shell Folders> /v
/// Personal` (`Personal    REG_SZ    C:\...`; funcion pura). `reg` escribe en
/// la pagina OEM y `tc2` no la decodifica (sin dependencias nuevas ni
/// `unsafe`): una salida con algo que no es UTF-8 (`U+FFFD` tras
/// `from_utf8_lossy`) es `None` y falla cerrado (R1-NOASCII).
pub fn documentos_de(reg: &str) -> Option<PathBuf> {
    if reg.contains('\u{FFFD}') {
        return None;
    }
    reg.lines()
        .find_map(|l| l.trim().strip_prefix("Personal"))
        .and_then(|r| r.trim_start().strip_prefix("REG_SZ"))
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .map(PathBuf::from)
}

/// Si la cabeza de un perfil (sus dos primeros bytes) dice que esta en
/// UTF-16, que `findstr` no lee (R1-UTF16): marca de orden `FF FE` o
/// `FE FF`, o un byte nulo (UTF-16 sin marca; un texto no lo lleva).
pub fn en_utf16(cabeza: &[u8]) -> bool {
    cabeza.starts_with(&[0xFF, 0xFE]) || cabeza.starts_with(&[0xFE, 0xFF]) || cabeza.contains(&0)
}

/// Los dos primeros bytes de `ruta` (la marca de orden; no es secreto y no
/// se lee mas).
fn cabeza_de(ruta: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut b = Vec::with_capacity(2);
    std::fs::File::open(ruta)?.take(2).read_to_end(&mut b)?;
    Ok(b)
}

/// Lo que dicen de `nombres` los `perfiles` que existen, uno a uno
/// (R1-NOASCII: la etiqueta la pone `tc2`, no se lee de la salida de
/// `findstr`): `findstr /M /L /I /C:<nombre>... <fichero>` con
/// [`sistema::existe_en`] en la carpeta del perfil, solo el codigo de salida
/// (0 lo nombra, 1 no, otro o plazo agotado: ilegible). `findstr` no abre una
/// ruta con caracteres fuera de la pagina ANSI y sale con 1, como sin
/// coincidencias (R2-FINDSTR-ANSI): por eso se lanza con la carpeta como
/// carpeta de trabajo y el nombre relativo, que debe ser ASCII (los de
/// [`perfiles`] lo son); si no, es ilegible. Un perfil en UTF-16 o que no se
/// puede abrir es ilegible sin lanzar `findstr` (R1-UTF16).
pub fn mirar_perfiles(perfiles: &[(String, PathBuf)], nombres: &[&str]) -> Vec<Perfil> {
    let cadenas: Vec<String> = nombres.iter().map(|n| format!("/C:{n}")).collect();
    let mut v = Vec::new();
    for (etiqueta, ruta) in perfiles.iter().filter(|(_, r)| r.is_file()) {
        let legible = cabeza_de(ruta).is_ok_and(|c| !en_utf16(&c));
        let fichero = ruta
            .file_name()
            .and_then(|f| f.to_str())
            .filter(|f| f.is_ascii());
        let nombra = match (legible, ruta.parent(), fichero) {
            (true, Some(dir), Some(f)) => {
                let mut args: Vec<&str> = vec!["/M", "/L", "/I"];
                args.extend(cadenas.iter().map(String::as_str));
                args.push(f);
                sistema::existe_en(sistema::FINDSTR_SISTEMA, &args, dir)
            }
            _ => Err("perfil:ilegible".to_owned()),
        };
        match nombra {
            Ok(true) => v.push(Perfil::Nombra(etiqueta.clone())),
            Ok(false) => {}
            Err(_) => v.push(Perfil::Ilegible(etiqueta.clone())),
        }
    }
    v
}

/// Clave del registro con la carpeta Documentos del usuario.
const SHELL_FOLDERS: &str =
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders";

/// La lectura real (D4): `gh` del `PATH`, y `reg.exe`, `findstr.exe` y
/// `cmdkey.exe` de `System32` por [`crate::sistema`], solo lectura y con
/// plazo. Solo en Windows (como `entorno hello`).
#[derive(Debug, Clone, Copy)]
pub struct SondasDelSistema;

impl Sondas for SondasDelSistema {
    fn gh(&self, host: &str) -> Result<Option<String>, String> {
        sistema::salida_si_instalado(
            "gh",
            &[
                "auth",
                "status",
                "--hostname",
                host,
                "--json",
                "hosts",
                "--jq",
                JQ_GH,
            ],
        )
    }

    fn en_proceso(&self, nombre: &str) -> bool {
        std::env::var_os(nombre).is_some()
    }

    fn en_registro(&self, clave: &str, nombre: &str) -> Result<bool, String> {
        sistema::existe(sistema::REG_SISTEMA, &["query", clave, "/v", nombre])
    }

    fn perfiles_con(&self, nombres: &[&str]) -> Result<Vec<Perfil>, String> {
        let casa = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .ok_or_else(|| "USERPROFILE:ausente".to_owned())?;
        let reg = sistema::salida_de(
            sistema::REG_SISTEMA,
            &["query", SHELL_FOLDERS, "/v", "Personal"],
        )?
        .unwrap_or_default();
        // R1-NOASCII: una ruta mal decodificada no existe: falla cerrado.
        let documentos = documentos_de(&reg)
            .filter(|d| d.is_dir())
            .ok_or_else(|| "documentos:ilegible".to_owned())?;
        Ok(mirar_perfiles(&perfiles(&casa, &documentos), nombres))
    }

    fn cmdkey(&self) -> Result<String, String> {
        sistema::salida_de(sistema::CMDKEY_SISTEMA, &["/list"])?
            .ok_or_else(|| "cmdkey:vacio".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Idioma;

    /// El valor de mentira que lleva el doble en un perfil y en `cmdkey`:
    /// no puede salir en ninguna linea.
    const SECRETO: &str = "ghp_SECRETO";

    /// Una linea de `gh auth status --json hosts --jq JQ_GH`.
    fn gh(estado: &str, scopes: &str) -> String {
        gh_de("keyring", estado, scopes)
    }

    /// Una linea de `gh` con el token de `origen` (`keyring` o la variable
    /// de entorno que `gh` ha juzgado).
    fn gh_de(origen: &str, estado: &str, scopes: &str) -> String {
        format!("{estado}\t{origen}\t{scopes}\n")
    }

    /// Una entrada de `cmdkey /list` en espanol, como la medida el
    /// 2026-12-31, con el usuario (aqui, el valor de mentira) detras.
    fn entrada(destino: &str) -> String {
        format!(
            "    Destino: LegacyGeneric:target={destino}\n    Tipo: Generico\n    Usuario: {SECRETO}\n    Local machine persistence\n\n"
        )
    }

    /// Doble de [`Sondas`]: lo que hay en cada sitio.
    #[derive(Clone)]
    struct Doble {
        gh: Result<Option<String>, String>,
        proceso: Vec<&'static str>,
        registro: Vec<(&'static str, &'static str)>,
        registro_ilegible: bool,
        perfiles: Vec<(&'static str, String)>,
        perfiles_ilegible: bool,
        /// Perfiles que no se pueden mirar (en UTF-16, R1-UTF16).
        perfiles_utf16: Vec<&'static str>,
        cmdkey: Result<String, String>,
    }

    impl Doble {
        /// La configuracion de D7: `gh` con un PAT fine-grained (sin
        /// scopes), el llavero de `gh` y otra entrada ajena en `cmdkey` y un
        /// perfil que no nombra ningun token.
        fn d7() -> Self {
            Self {
                gh: Ok(Some(gh("success", ""))),
                proceso: Vec::new(),
                registro: Vec::new(),
                registro_ilegible: false,
                perfiles: vec![(".bashrc", "alias ll='ls -l'\n".to_owned())],
                perfiles_ilegible: false,
                perfiles_utf16: Vec::new(),
                cmdkey: Ok(format!(
                    "\nCredenciales almacenadas en la actualidad:\n\n{}{}",
                    entrada("gh:github.com:charliebk"),
                    entrada("MicrosoftAccount:user=alguien")
                )),
            }
        }

        fn con_cmdkey(mut self, destino: &str) -> Self {
            if let Ok(t) = &mut self.cmdkey {
                t.push_str(&entrada(destino));
            }
            self
        }
    }

    impl Sondas for Doble {
        fn gh(&self, _host: &str) -> Result<Option<String>, String> {
            self.gh.clone()
        }
        fn en_proceso(&self, nombre: &str) -> bool {
            self.proceso.contains(&nombre)
        }
        fn en_registro(&self, clave: &str, nombre: &str) -> Result<bool, String> {
            if self.registro_ilegible {
                return Err("reg:sin-respuesta".to_owned());
            }
            Ok(self.registro.contains(&(clave, nombre)))
        }
        fn perfiles_con(&self, nombres: &[&str]) -> Result<Vec<Perfil>, String> {
            if self.perfiles_ilegible {
                return Err("documentos:ilegible".to_owned());
            }
            Ok(self
                .perfiles
                .iter()
                .filter(|(_, texto)| nombres.iter().any(|n| texto.contains(n)))
                .map(|(e, _)| Perfil::Nombra((*e).to_owned()))
                .chain(
                    self.perfiles_utf16
                        .iter()
                        .map(|e| Perfil::Ilegible((*e).to_owned())),
                )
                .collect())
        }
        fn cmdkey(&self) -> Result<String, String> {
            self.cmdkey.clone()
        }
    }

    fn aviso(credenciales: &str, cmdkey: usize) -> String {
        format!(
            "entorno credenciales-persona aviso motivo=credencial-de-persona-en-maquina credenciales={credenciales} cmdkey={cmdkey} arreglo=ver-adr-F11-3-D7"
        )
    }

    /// T1 (criterio 1): cada credencial de D7 bloquea `--confirmar github`
    /// y da el aviso de `doctor`; la configuracion de D7 no. En cada fila,
    /// la deteccion, la linea de `doctor` y el rechazo; ninguna linea lleva
    /// el valor del doble. Los parsers, con lo medido (`gh` 2.95.0 y
    /// `cmdkey` en espanol e ingles).
    #[test]
    fn t296_cada_credencial_de_d7_bloquea_y_la_configuracion_de_d7_no() {
        let persona = Rol::Persona.variable();
        let mut gh_inactiva = Doble::d7();
        gh_inactiva.gh = Ok(Some(gh("success", "") + &gh("success", "gist, repo")));
        let filas: Vec<(&str, Doble, Vec<&str>, String)> = vec![
            {
                let mut d = Doble::d7();
                d.gh = Ok(Some(gh(
                    "success",
                    "delete_repo, gist, read:org, repo, workflow",
                )));
                ("gh repo", d, vec!["gh-escritura"], aviso("gh-escritura", 0))
            },
            {
                let mut d = Doble::d7();
                d.gh = Ok(Some(gh("success", "public_repo")));
                (
                    "gh public_repo",
                    d,
                    vec!["gh-escritura"],
                    aviso("gh-escritura", 0),
                )
            },
            (
                "cuenta inactiva con repo",
                gh_inactiva,
                vec!["gh-escritura"],
                aviso("gh-escritura", 0),
            ),
            {
                let mut d = Doble::d7();
                d.gh = Ok(Some(gh("timeout", "")));
                (
                    "gh timeout sin scopes",
                    d,
                    vec!["gh-ilegible"],
                    "entorno credenciales-persona no-comprobado motivo=credenciales-ilegibles credenciales=gh-ilegible".to_owned(),
                )
            },
            {
                let mut d = Doble::d7();
                d.gh = Ok(Some(gh("error", "")));
                (
                    "gh error",
                    d,
                    vec!["gh-ilegible"],
                    "entorno credenciales-persona no-comprobado motivo=credenciales-ilegibles credenciales=gh-ilegible".to_owned(),
                )
            },
            {
                let mut d = Doble::d7();
                d.gh = Err("gh:codigo=Some(1)".to_owned());
                (
                    "gh no responde",
                    d,
                    vec!["gh-ilegible"],
                    "entorno credenciales-persona no-comprobado motivo=credenciales-ilegibles credenciales=gh-ilegible".to_owned(),
                )
            },
            {
                let mut d = Doble::d7();
                d.proceso.push(persona);
                (
                    "persona en el proceso",
                    d,
                    vec!["TC2_TOKEN_PERSONA@proceso"],
                    aviso("TC2_TOKEN_PERSONA@proceso", 0),
                )
            },
            {
                let mut d = Doble::d7();
                d.registro.push((HKCU, persona));
                (
                    "persona en HKCU",
                    d,
                    vec!["TC2_TOKEN_PERSONA@hkcu"],
                    aviso("TC2_TOKEN_PERSONA@hkcu", 0),
                )
            },
            {
                let mut d = Doble::d7();
                d.registro.push((HKLM, persona));
                (
                    "persona en HKLM",
                    d,
                    vec!["TC2_TOKEN_PERSONA@hklm"],
                    aviso("TC2_TOKEN_PERSONA@hklm", 0),
                )
            },
            {
                let mut d = Doble::d7();
                d.perfiles
                    .push((".zshrc", format!("export TC2_TOKEN_PERSONA={SECRETO}\n")));
                (
                    "persona en un perfil",
                    d,
                    vec!["perfil:.zshrc"],
                    aviso("perfil:.zshrc", 0),
                )
            },
            {
                let mut d = Doble::d7();
                d.registro.push((HKCU, "GH_TOKEN"));
                (
                    "GH_TOKEN en HKCU",
                    d,
                    vec!["GH_TOKEN@hkcu"],
                    aviso("GH_TOKEN@hkcu", 0),
                )
            },
            {
                let mut d = Doble::d7();
                d.perfiles.push((
                    "PowerShell/Microsoft.PowerShell_profile.ps1",
                    format!("$env:GITHUB_TOKEN = '{SECRETO}'\n"),
                ));
                (
                    "GITHUB_TOKEN en un perfil",
                    d,
                    vec!["perfil:PowerShell/Microsoft.PowerShell_profile.ps1"],
                    aviso("perfil:PowerShell/Microsoft.PowerShell_profile.ps1", 0),
                )
            },
            (
                "GCM de GitHub",
                Doble::d7().con_cmdkey("git:https://github.com"),
                vec!["cmdkey:gcm"],
                aviso("cmdkey:gcm", 1),
            ),
            (
                "otra aplicacion de GitHub, en mayusculas",
                Doble::d7().con_cmdkey("GitHub for Visual Studio - HTTPS://API.GITHUB.COM/"),
                vec!["cmdkey:otra"],
                aviso("cmdkey:otra", 1),
            ),
            {
                let mut d = Doble::d7();
                d.cmdkey = Err("cmdkey:sin-respuesta".to_owned());
                (
                    "cmdkey ilegible",
                    d,
                    vec!["administrador-ilegible"],
                    "entorno credenciales-persona no-comprobado motivo=credenciales-ilegibles credenciales=administrador-ilegible".to_owned(),
                )
            },
            {
                let mut d = Doble::d7();
                d.registro_ilegible = true;
                (
                    "registro ilegible",
                    d,
                    vec!["registro-ilegible"],
                    "entorno credenciales-persona no-comprobado motivo=credenciales-ilegibles credenciales=registro-ilegible".to_owned(),
                )
            },
            {
                let mut d = Doble::d7();
                d.perfiles_ilegible = true;
                (
                    "perfiles ilegibles",
                    d,
                    vec!["perfiles-ilegible"],
                    "entorno credenciales-persona no-comprobado motivo=credenciales-ilegibles credenciales=perfiles-ilegible".to_owned(),
                )
            },
            {
                // R1-SOMBRA: `gh` juzga GH_TOKEN (fine-grained, sin scopes)
                // y GITHUB_TOKEN queda tapado sin juzgar.
                let mut d = Doble::d7();
                d.gh = Ok(Some(gh_de("GH_TOKEN", "success", "")));
                d.proceso.push("GH_TOKEN");
                d.proceso.push("GITHUB_TOKEN");
                (
                    "GITHUB_TOKEN tapado por GH_TOKEN en el proceso",
                    d,
                    vec!["GITHUB_TOKEN@proceso"],
                    aviso("GITHUB_TOKEN@proceso", 0),
                )
            },
            {
                // R1-SOMBRA: en github.com, una de Enterprise no la juzga
                // `gh`, aunque diga que es su origen.
                let mut d = Doble::d7();
                d.gh = Ok(Some(gh_de("GH_ENTERPRISE_TOKEN", "success", "")));
                d.proceso.push("GH_ENTERPRISE_TOKEN");
                d.proceso.push("GITHUB_ENTERPRISE_TOKEN");
                (
                    "tokens de Enterprise en el proceso con github.com",
                    d,
                    vec![
                        "GH_ENTERPRISE_TOKEN@proceso",
                        "GITHUB_ENTERPRISE_TOKEN@proceso",
                    ],
                    aviso(
                        "GH_ENTERPRISE_TOKEN@proceso,GITHUB_ENTERPRISE_TOKEN@proceso",
                        0,
                    ),
                )
            },
            {
                // R1-SOMBRA: sin `gh`, nadie juzga GH_TOKEN.
                let mut d = Doble::d7();
                d.gh = Ok(None);
                d.proceso.push("GH_TOKEN");
                (
                    "GH_TOKEN en el proceso sin gh",
                    d,
                    vec!["GH_TOKEN@proceso"],
                    aviso("GH_TOKEN@proceso", 0),
                )
            },
            {
                // R1-UTF16: un perfil que no se puede mirar falla cerrado.
                let mut d = Doble::d7();
                d.perfiles_utf16.push("WindowsPowerShell/profile.ps1");
                (
                    "perfil en UTF-16",
                    d,
                    vec!["perfil-ilegible:WindowsPowerShell/profile.ps1"],
                    "entorno credenciales-persona no-comprobado motivo=credenciales-ilegibles credenciales=perfil-ilegible:WindowsPowerShell/profile.ps1".to_owned(),
                )
            },
            // Lo que no bloquea.
            (
                "configuracion de D7",
                Doble::d7(),
                vec![],
                "entorno credenciales-persona ok alcance=no-visible".to_owned(),
            ),
            {
                // R1-SOMBRA: la que `gh` juzga (su `tokenSource`), sin
                // scopes, pasa.
                let mut d = Doble::d7();
                d.gh = Ok(Some(gh_de("GH_TOKEN", "success", "")));
                d.proceso.push("GH_TOKEN");
                (
                    "GH_TOKEN solo en el proceso, juzgado por gh sin scopes",
                    d,
                    vec![],
                    "entorno credenciales-persona ok alcance=no-visible".to_owned(),
                )
            },
            {
                let mut d = Doble::d7();
                d.gh = Ok(Some(gh("success", "read:org")));
                (
                    "gh sin scopes de escritura",
                    d,
                    vec![],
                    "entorno credenciales-persona ok".to_owned(),
                )
            },
            {
                let mut d = Doble::d7();
                d.gh = Ok(None);
                d.cmdkey = Ok(entrada("MicrosoftAccount:user=alguien"));
                (
                    "sin gh y cmdkey sin GitHub",
                    d,
                    vec![],
                    "entorno credenciales-persona ok".to_owned(),
                )
            },
        ];
        for (caso, doble, esperado, linea) in filas {
            let d = deteccion(&doble, "github.com");
            assert_eq!(d.bloquean, esperado, "{caso}");
            let h = hallazgo(&d).linea();
            assert_eq!(h, linea, "{caso}");
            let r = rechazo("approve", "TASK-001", &d);
            assert_eq!(r.is_some(), !esperado.is_empty(), "{caso}");
            if let Some(r) = r {
                assert_eq!(
                    r.linea(),
                    format!(
                        "approve rechazada motivo=credencial-de-persona-en-maquina credenciales={}",
                        esperado.join(",")
                    ),
                    "{caso}"
                );
                for idioma in [Idioma::Es, Idioma::En] {
                    let s = r.salida_en(false, idioma);
                    assert_eq!(s.codigo, 3, "{caso}");
                    assert!(
                        !s.stdout.contains(SECRETO) && !s.stderr.contains(SECRETO),
                        "{caso}"
                    );
                    assert!(s.stderr.contains("F11-3"), "{caso}: {}", s.stderr);
                }
            }
            assert!(!h.contains(SECRETO), "{caso}");
        }
        // Los destinos, tras `target=` en espanol y en ingles; el llavero de
        // `gh` no cuenta.
        let ingles = "    Target: LegacyGeneric:target=git:https://github.com\n    Type: Generic\n";
        let espanol =
            "    Destino: LegacyGeneric:target=git:https://github.com\n    Tipo: Generico\n";
        for t in [ingles, espanol] {
            assert_eq!(destinos_github(t), ["git:https://github.com"]);
        }
        assert!(destinos_github(&entrada("gh:github.com:charliebk")).is_empty());
        assert!(destinos_github(&entrada("git:https://gitlab.com")).is_empty());
        // Una linea de `gh` que no se entiende falla cerrado.
        let l = de_gh("hola\n");
        assert_eq!((l.bloquean, l.sin_scopes), (vec!["gh-ilegible"], false));
        assert_eq!(de_gh(""), LecturaGh::default());
        // El origen de cada cuenta, tambien de la que no esta en `success`.
        assert_eq!(
            de_gh(&(gh_de("GH_TOKEN", "success", "") + &gh_de("keyring", "error", ""))).origenes,
            ["GH_TOKEN", "keyring"]
        );
    }

    /// T2 (criterio 1): `--confirmar github` rechaza antes de pedir; sin
    /// credenciales pide una vez (en T-A, `confirmacion-no-disponible`).
    /// `sacar_confirmar_con`: approve y finish admiten `github`, las demas
    /// ordenes no, y `so` sigue igual.
    #[test]
    fn t296_confirmar_github_rechaza_antes_de_pedir() {
        use crate::presencia::{Via, sacar_confirmar, sacar_confirmar_con, uso};
        let mut pedidas = 0;
        let mut pedir = || {
            pedidas += 1;
            no_disponible("approve", "TASK-001")
        };
        let con = Doble::d7().con_cmdkey("git:https://github.com");
        let i = confirmar_github("approve", "TASK-001", &con, "github.com", &mut pedir);
        assert_eq!(
            i.linea(),
            "approve rechazada motivo=credencial-de-persona-en-maquina credenciales=cmdkey:gcm"
        );
        assert_eq!(i.salida_en(false, Idioma::Es).codigo, 3);
        let i = confirmar_github(
            "approve",
            "TASK-001",
            &Doble::d7(),
            "github.com",
            &mut pedir,
        );
        assert_eq!(
            i.linea(),
            "approve rechazada motivo=confirmacion-no-disponible"
        );
        assert_eq!(i.salida_en(false, Idioma::Es).codigo, 3);
        assert_eq!(pedidas, 1);
        let v = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let ambas = [Via::So, Via::Github];
        assert_eq!(
            sacar_confirmar_con(&v(&["TASK-001", "--confirmar", "github"]), &ambas),
            Ok((v(&["TASK-001"]), Some(Via::Github)))
        );
        assert_eq!(
            sacar_confirmar_con(&v(&["--confirmar", "so", "TASK-001"]), &ambas),
            Ok((v(&["TASK-001"]), Some(Via::So)))
        );
        assert_eq!(
            sacar_confirmar_con(&v(&["TASK-001"]), &ambas),
            Ok((v(&["TASK-001"]), None))
        );
        assert_eq!(
            sacar_confirmar(&v(&["TASK-001", "--confirmar", "github"])),
            Err("confirmar-invalido")
        );
        assert_eq!(
            uso("liberar", "confirmar-invalido").linea(),
            "liberar uso motivo=confirmar-invalido"
        );
        assert_eq!(
            sacar_confirmar(&v(&["TASK-001", "--confirmar", "so"])),
            Ok((v(&["TASK-001"]), true))
        );
    }

    /// Los perfiles que se miran y la carpeta Documentos de `reg query`
    /// (medida el 2026-12-31). R1-NOASCII: una salida de `reg` que no se
    /// decodifica falla cerrado y `casa\Documents` se mira siempre.
    #[test]
    fn t296_perfiles_y_documentos() {
        let casa = PathBuf::from(r"C:\Users\p");
        let docs = PathBuf::from(r"C:\Users\p\OneDrive\Documentos");
        let ps = perfiles(&casa, &docs);
        let etiquetas: Vec<&str> = ps.iter().map(|(e, _)| e.as_str()).collect();
        assert_eq!(etiquetas.len(), 12);
        assert!(etiquetas.contains(&"PowerShell/profile.ps1"));
        assert!(ps.contains(&(
            "~/Documents/WindowsPowerShell/profile.ps1".to_owned(),
            casa.join(r"Documents\WindowsPowerShell\profile.ps1")
        )));
        // Si Documentos es `casa\Documents`, no se repite.
        assert_eq!(
            perfiles(&casa, &PathBuf::from(r"c:\users\P\Documents\")).len(),
            8
        );
        assert_eq!(
            documentos_de(
                "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders\r\n    Personal    REG_SZ    C:\\Users\\p\\OneDrive\\Documentos\r\n\r\n"
            ),
            Some(docs.clone())
        );
        assert_eq!(documentos_de(""), None);
        // Lo medido por la revision: `Jos` con e con tilde y ene en CP850 (82 A4) tras
        // `from_utf8_lossy`.
        let oem = String::from_utf8_lossy(
            b"    Personal    REG_SZ    C:\\Users\\Jos\x82\xa4\\Documents\r\n",
        )
        .into_owned();
        assert_eq!(documentos_de(&oem), None);
        // R1-UTF16: la marca de orden o un nulo en la cabeza.
        assert!(en_utf16(&[0xFF, 0xFE]));
        assert!(en_utf16(&[0xFE, 0xFF]));
        assert!(en_utf16(b"$\0"));
        assert!(!en_utf16(b"$e"));
        assert!(!en_utf16(&[0xEF, 0xBB]));
        assert!(!en_utf16(b""));
    }

    /// R1-NOASCII y R1-UTF16 con `findstr` de verdad: un perfil en una
    /// carpeta con tilde y ene se ve por su etiqueta (no por la salida de
    /// `findstr`), uno en UTF-16 es ilegible y uno limpio no cuenta. Los
    /// valores son de mentira.
    #[cfg(windows)]
    #[test]
    fn t296_mirar_perfiles_con_findstr() -> crate::git::prueba::R<()> {
        let raiz = crate::git::prueba::carpeta("t296-perfiles")?;
        let dir = raiz.join("Jos\u{e9}\u{f1}");
        std::fs::create_dir_all(&dir)?;
        let texto = format!("$env:GH_TOKEN = \"{SECRETO}\"\r\n");
        let ascii = dir.join("ascii.ps1");
        std::fs::write(&ascii, &texto)?;
        let utf16 = dir.join("utf16.ps1");
        let mut b = vec![0xFF, 0xFE];
        b.extend(texto.encode_utf16().flat_map(u16::to_le_bytes));
        std::fs::write(&utf16, b)?;
        let limpio = dir.join("limpio.ps1");
        std::fs::write(&limpio, "Set-Alias ll Get-ChildItem\r\n")?;
        // R2-FINDSTR-ANSI: `ł` (U+0142) no esta en la pagina ANSI 1252;
        // con la ruta absoluta `findstr` no abre el fichero y sale con 1.
        let fuera = raiz.join("Dok\u{142}");
        std::fs::create_dir_all(&fuera)?;
        let fuera_ansi = fuera.join("p.ps1");
        std::fs::write(
            &fuera_ansi,
            format!("$env:GITHUB_TOKEN = \"{SECRETO}\"\r\n"),
        )?;
        // Un nombre de fichero que no es ASCII no se lanza: ilegible.
        let nombre_no_ascii = fuera.join("p\u{142}.ps1");
        std::fs::write(&nombre_no_ascii, "Set-Alias ll Get-ChildItem\r\n")?;
        let ps = vec![
            ("no-ascii".to_owned(), ascii),
            ("utf16".to_owned(), utf16),
            ("limpio".to_owned(), limpio),
            ("no-existe".to_owned(), dir.join("no-existe.ps1")),
            ("fuera-ansi".to_owned(), fuera_ansi),
            ("nombre-no-ascii".to_owned(), nombre_no_ascii),
        ];
        assert_eq!(
            mirar_perfiles(&ps, &["TC2_TOKEN_PERSONA", "GH_TOKEN", "GITHUB_TOKEN"]),
            [
                Perfil::Nombra("no-ascii".to_owned()),
                Perfil::Ilegible("utf16".to_owned()),
                Perfil::Nombra("fuera-ansi".to_owned()),
                Perfil::Ilegible("nombre-no-ascii".to_owned()),
            ]
        );
        Ok(())
    }

    /// D4: el registro se lee solo por el codigo de salida de `reg query`.
    #[cfg(windows)]
    #[test]
    fn t296_registro_por_codigo_de_salida() {
        let s = SondasDelSistema;
        assert_eq!(s.en_registro(HKCU, "TC2_NO_EXISTE_TASK_296"), Ok(false));
        assert_eq!(s.en_registro(HKLM, "OS"), Ok(true));
    }
}
