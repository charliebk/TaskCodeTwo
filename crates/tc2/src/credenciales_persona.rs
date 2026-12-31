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
//! [`presencia::TOKENS_GH`] persistentes (registro o perfil; en el proceso
//! las juzga `gh` por sus scopes); y toda entrada del administrador de
//! credenciales cuyo destino nombra GitHub, salvo el llavero de `gh`
//! (`gh:`). Lo que no se puede leer bloquea (`*-ilegible`). Una cuenta de
//! `gh` en `success` sin scopes (PAT fine-grained o token de App, la
//! configuracion de D7.1) pasa: `alcance=no-visible`.
//!
//! Nunca se lee un valor ([`Sondas`] no tiene ningun metodo que lo devuelva,
//! D2 y D4): del registro solo el codigo de salida de `reg query`, de los
//! perfiles solo los nombres de fichero de `findstr /M`, del proceso solo si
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
    /// `PowerShell/profile.ps1`) que nombran alguno de `nombres`.
    fn perfiles_con(&self, nombres: &[&str]) -> Result<Vec<String>, String>;
    /// La salida de `cmdkey /list` (destinos; sin contrasenas).
    fn cmdkey(&self) -> Result<String, String>;
}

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
        self.bloquean.iter().any(|c| !c.ends_with("-ilegible"))
    }
}

/// Lo que dice `gh` de las cuentas del host (funcion pura): `gh-escritura`
/// si alguna (activa o no) tiene [`SCOPES_DE_ESCRITURA`], `gh-ilegible` si
/// alguna no esta en `success` o una linea no se entiende; y si alguna en
/// `success` no tiene scopes.
pub fn de_gh(salida: &str) -> (Vec<&'static str>, bool) {
    let mut bloquean = Vec::new();
    let mut sin_scopes = false;
    for l in salida.lines().map(|l| l.trim_end_matches('\r')) {
        if l.trim().is_empty() {
            continue;
        }
        let campos: Vec<&str> = l.split('\t').collect();
        let [estado, _origen, scopes] = campos.as_slice() else {
            bloquean.push("gh-ilegible");
            continue;
        };
        if *estado != "success" {
            bloquean.push("gh-ilegible");
            continue;
        }
        let scopes: Vec<&str> = scopes
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if scopes.is_empty() {
            sin_scopes = true;
        } else if scopes.iter().any(|s| SCOPES_DE_ESCRITURA.contains(s)) {
            bloquean.push("gh-escritura");
        }
    }
    (bloquean, sin_scopes)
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
    match s.gh(host) {
        Ok(None) => {}
        Ok(Some(salida)) => {
            let (bloquean, sin_scopes) = de_gh(&salida);
            for b in bloquean {
                d.anadir(b);
            }
            d.alcance_no_visible = sin_scopes;
        }
        Err(_) => d.anadir("gh-ilegible"),
    }
    let persona = Rol::Persona.variable();
    if s.en_proceso(persona) {
        d.anadir(format!("{persona}@proceso"));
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
                d.anadir(format!("perfil:{p}"));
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
/// Documentos real, que puede estar en OneDrive). Etiqueta y ruta.
pub fn perfiles(casa: &Path, documentos: &Path) -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = [".bashrc", ".bash_profile", ".profile", ".zshrc"]
        .iter()
        .map(|f| ((*f).to_owned(), casa.join(f)))
        .collect();
    for carpeta in ["WindowsPowerShell", "PowerShell"] {
        for f in ["Microsoft.PowerShell_profile.ps1", "profile.ps1"] {
            v.push((format!("{carpeta}/{f}"), documentos.join(carpeta).join(f)));
        }
    }
    v
}

/// La carpeta Documentos de la salida de `reg query <Shell Folders> /v
/// Personal` (`Personal    REG_SZ    C:\...`; funcion pura).
pub fn documentos_de(reg: &str) -> Option<PathBuf> {
    reg.lines()
        .find_map(|l| l.trim().strip_prefix("Personal"))
        .and_then(|r| r.trim_start().strip_prefix("REG_SZ"))
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .map(PathBuf::from)
}

/// Las etiquetas de `perfiles` cuyas rutas nombra la salida de `findstr /M`
/// (una ruta por linea; funcion pura).
pub fn etiquetas_de(findstr: &str, perfiles: &[(String, PathBuf)]) -> Vec<String> {
    let vistas: Vec<String> = findstr
        .lines()
        .map(|l| l.trim().to_lowercase())
        .filter(|l| !l.is_empty())
        .collect();
    perfiles
        .iter()
        .filter(|(_, r)| vistas.contains(&r.to_string_lossy().to_lowercase()))
        .map(|(e, _)| e.clone())
        .collect()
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

    fn perfiles_con(&self, nombres: &[&str]) -> Result<Vec<String>, String> {
        let casa = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .ok_or_else(|| "USERPROFILE:ausente".to_owned())?;
        let reg = sistema::salida_de(
            sistema::REG_SISTEMA,
            &["query", SHELL_FOLDERS, "/v", "Personal"],
        )?
        .unwrap_or_default();
        let documentos = documentos_de(&reg).ok_or_else(|| "documentos:ilegible".to_owned())?;
        let todos = perfiles(&casa, &documentos);
        let existen: Vec<(String, PathBuf)> =
            todos.into_iter().filter(|(_, r)| r.is_file()).collect();
        if existen.is_empty() {
            return Ok(Vec::new());
        }
        let cadenas: Vec<String> = nombres.iter().map(|n| format!("/C:{n}")).collect();
        let rutas: Vec<String> = existen
            .iter()
            .map(|(_, r)| r.to_string_lossy().into_owned())
            .collect();
        let mut args: Vec<&str> = vec!["/M", "/L", "/I"];
        args.extend(cadenas.iter().map(String::as_str));
        args.extend(rutas.iter().map(String::as_str));
        let salida = sistema::salida_de(sistema::FINDSTR_SISTEMA, &args)?.unwrap_or_default();
        Ok(etiquetas_de(&salida, &existen))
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
        format!("{estado}\tkeyring\t{scopes}\n")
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
        fn perfiles_con(&self, nombres: &[&str]) -> Result<Vec<String>, String> {
            if self.perfiles_ilegible {
                return Err("findstr:sin-respuesta".to_owned());
            }
            Ok(self
                .perfiles
                .iter()
                .filter(|(_, texto)| nombres.iter().any(|n| texto.contains(n)))
                .map(|(e, _)| (*e).to_owned())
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
            // Lo que no bloquea.
            (
                "configuracion de D7",
                Doble::d7(),
                vec![],
                "entorno credenciales-persona ok alcance=no-visible".to_owned(),
            ),
            {
                let mut d = Doble::d7();
                d.proceso.push("GH_TOKEN");
                d.proceso.push("GITHUB_TOKEN");
                (
                    "GH_TOKEN solo en el proceso con gh sin scopes",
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
        assert_eq!(de_gh("hola\n"), (vec!["gh-ilegible"], false));
        assert_eq!(de_gh(""), (vec![], false));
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

    /// Los perfiles que se miran, la carpeta Documentos de `reg query`
    /// (medida el 2026-12-31) y las etiquetas de la salida de `findstr /M`.
    #[test]
    fn t296_perfiles_documentos_y_etiquetas() {
        let casa = PathBuf::from(r"C:\Users\p");
        let docs = PathBuf::from(r"C:\Users\p\OneDrive\Documentos");
        let ps = perfiles(&casa, &docs);
        assert_eq!(ps.len(), 8);
        assert_eq!(
            documentos_de(
                "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders\r\n    Personal    REG_SZ    C:\\Users\\p\\OneDrive\\Documentos\r\n\r\n"
            ),
            Some(docs.clone())
        );
        assert_eq!(documentos_de(""), None);
        let salida = format!(
            "{}\r\n{}\r\n",
            casa.join(".bashrc").display(),
            docs.join("PowerShell").join("profile.ps1").display()
        )
        .to_uppercase();
        assert_eq!(
            etiquetas_de(&salida, &ps),
            [".bashrc", "PowerShell/profile.ps1"]
        );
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
