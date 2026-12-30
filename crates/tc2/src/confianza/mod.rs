//! Confianza local (F1-8 decision 5): la unica interfaz que decide si `tc2`
//! puede ejecutar una orden de la configuracion del repo.
//!
//! `estado(repo, clave, orden, incluye) -> confiado | cambiado | nunca`, con
//! `clave` la ruta de la clave en la configuracion (`verificacion.comando`) y
//! la orden leida del arbol de trabajo. Generica por clave: no sabe de hooks
//! ni de perfiles.
//!
//! - **Huella**: sha256 de la orden, de los globs de `confianza_incluye` y
//!   del contenido de su cierre ([`cierre`]).
//! - **Almacen fuera del arbol**: `<cache>/taskcodetwo/confianza/<sha>.json`
//!   (`%LOCALAPPDATA%` en Windows, `$XDG_CACHE_HOME` o `~/.cache` en el
//!   resto), un fichero por repo con nombre el sha256 de la ruta canonica del
//!   directorio comun de Git: los worktrees comparten confianza y otro clon
//!   no. Nada del repo cuenta. Si el almacen se borra o no se lee, todo
//!   vuelve a `nunca` (falla cerrado).
//! - **Estados**: `nunca` (sin entrada), `confiado` (misma huella),
//!   `cambiado` (otra huella). Por contenido: volver al contenido confiado
//!   vuelve a dar `confiado`.

pub mod cierre;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::contrato::{Informe, Resultado};
use crate::git::{self, Git, Paso, Subcomando};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::verificacion as t;
use crate::identidad::{self, Quien};
use crate::instalacion;
use crate::presencia::{Confirmacion, Verbo};

pub use cierre::Fichero;

/// Nombre de la orden `tc2 confiar`.
pub const NOMBRE: &str = "confiar";

/// Claves de la configuracion cuya orden se puede confiar hoy.
pub const CLAVES: [&str; 1] = ["verificacion.comando"];

/// Version del fichero del almacen. La 2 (ronda 1 de TASK-046) cambia los
/// `candidatos` (comillas y no ASCII): un almacen de la 1 se lee vacio y todo
/// vuelve a `nunca` (falla cerrado).
const VERSION_ALMACEN: u32 = 2;

/// Estado de confianza de una orden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    /// Misma huella que la confiada.
    Confiado,
    /// Hay confianza para la clave, pero con otra huella.
    Cambiado,
    /// Sin confianza para la clave en este repo.
    Nunca,
}

impl Estado {
    /// Nombre en la linea de contrato.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Confiado => "confiado",
            Self::Cambiado => "cambiado",
            Self::Nunca => "nunca",
        }
    }
}

/// Lo que se sabe de una orden tras calcular su huella.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluacion {
    /// Estado.
    pub estado: Estado,
    /// Huella actual.
    pub huella: String,
    /// Ficheros del cierre.
    pub ficheros: usize,
    /// Bytes leidos para hashear (0 en caliente y sin cambios).
    pub hasheados: u64,
    /// Globs de `confianza_incluye` que no casan con ningun fichero.
    pub globs_vacios: Vec<String>,
}

/// Un repo abierto para la confianza: su arbol de trabajo, el nombre de su
/// fichero en el almacen y sus ficheros versionados.
pub struct Repo {
    /// Raiz del arbol de trabajo (`--show-toplevel`).
    pub raiz: PathBuf,
    /// sha256 de la ruta canonica del directorio comun de Git.
    pub id: String,
    indice: cierre::Indice,
}

/// Abre el repo de `dir`.
pub fn abrir(git: &Git, dir: &Path, op: &str) -> Result<Repo, Informe> {
    let raiz = git::exigir(
        git,
        dir,
        op,
        Subcomando::RevParse,
        &["--path-format=absolute", "--show-toplevel"],
    )?;
    let raiz = PathBuf::from(raiz.trim());
    let comun = git::estado::dir_comun(git, dir, op)?;
    let comun = std::fs::canonicalize(&comun).unwrap_or(comun);
    let ls = git::exigir(git, &raiz, op, Subcomando::LsFiles, &["-z"])?;
    Ok(Repo {
        raiz,
        id: distribucion::sha256::hex(comun.to_string_lossy().as_bytes()),
        indice: cierre::Indice::de_ls_files(&ls),
    })
}

/// Carpeta del almacen de confianza de esta maquina: la subcarpeta
/// `confianza` de la carpeta `taskcodetwo` de datos locales
/// (`%LOCALAPPDATA%\taskcodetwo` o `$XDG_CACHE_HOME/taskcodetwo`, la misma
/// que la cache del lanzador, F1-14).
pub fn almacen(e: &instalacion::Entorno) -> Option<PathBuf> {
    e.raiz_de_datos().map(|r| r.join("confianza"))
}

/// La orden de `clave` en `config`, tal como se hashea. En
/// `verificacion.comando` entra la shell: cambiarla cambia lo que se ejecuta.
pub fn orden_configurada(config: &Config, clave: &str) -> Option<String> {
    match clave {
        "verificacion.comando" => config
            .verificacion
            .as_ref()
            .map(|v| format!("{}\n{}", v.shell, v.comando)),
        _ => None,
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Almacen {
    version: u32,
    claves: BTreeMap<String, Entrada>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entrada {
    huella: String,
    ficheros: Vec<Fichero>,
}

fn ruta_almacen(almacen: &Path, repo: &Repo) -> PathBuf {
    almacen.join(format!("{}.json", repo.id))
}

/// El almacen del repo; vacio si no existe o no se lee (falla cerrado).
fn leer_almacen(ruta: &Path) -> Almacen {
    std::fs::read_to_string(ruta)
        .ok()
        .and_then(|s| serde_json::from_str::<Almacen>(&s).ok())
        .filter(|a| a.version == VERSION_ALMACEN)
        .unwrap_or_default()
}

fn escribir_almacen(ruta: &Path, a: &Almacen, op: &str) -> Result<(), Informe> {
    let error = |e: &dyn std::fmt::Display| {
        Informe::nuevo(op, Resultado::Error).diagnostico(
            Mensaje::nuevo(&t::ALMACEN_NO_ESCRITO)
                .con("ruta", ruta.display().to_string())
                .con("error", e.to_string()),
        )
    };
    let texto = serde_json::to_string_pretty(a).map_err(|e| error(&e))?;
    crate::escritura::atomica(ruta, texto.as_bytes()).map_err(|e| error(&e))
}

fn error_de_cierre(op: &str, e: &cierre::ErrorCierre) -> Informe {
    match e {
        cierre::ErrorCierre::Lectura(e) => Informe::nuevo(op, Resultado::Error)
            .diagnostico(Mensaje::nuevo(&t::CIERRE_NO_LEIDO).con("error", e.to_string())),
        cierre::ErrorCierre::Glob { glob, error } => Informe::nuevo(op, Resultado::Rechazada)
            .con("motivo", "glob-invalido")
            .diagnostico(
                Mensaje::nuevo(&t::GLOB_INVALIDO)
                    .con("glob", glob.as_str())
                    .con("error", error.as_str())
                    .con("ruta", crate::config::RUTA),
            ),
    }
}

/// Estado de confianza de `orden` (la de `clave`) en `repo`. En caliente
/// reutiliza el sha de los ficheros con el mismo `(tamano, mtime)`; si sigue
/// confiada y algun fichero se volvio a leer, refresca la cache.
pub fn estado(
    repo: &Repo,
    almacen: &Path,
    clave: &str,
    orden: &str,
    incluye: &[String],
    op: &str,
) -> Result<Evaluacion, Informe> {
    let mut c = Calculo::nuevo(repo, almacen, clave, orden, incluye, op, true)?;
    let estado = match &c.anterior {
        None => Estado::Nunca,
        // Un cierre que no cubre lo que se ejecuta no protege nada
        // (TASK-190, N1): una entrada que guardo una version anterior asi ya
        // no vale aunque la huella case.
        Some(_) if insuficiente(repo, orden, incluye, &c.cierre).is_some() => Estado::Cambiado,
        Some(e) if e.huella == c.huella => Estado::Confiado,
        Some(_) => Estado::Cambiado,
    };
    if estado == Estado::Confiado && c.cierre.hasheados > 0 {
        // Solo la cache: misma huella. Si no se puede escribir, la proxima
        // vez se vuelve a leer, nada mas: el fallo no se propaga.
        let _ = c.guardar(clave, op);
    }
    Ok(c.evaluacion(estado))
}

/// Confia en `orden` tal como esta ahora en el arbol: rehashea todo el
/// cierre, sin cache, y lo guarda en el almacen. Con `confirmada` (la
/// huella que firmo la persona por `--confirmar so`, TASK-292), la huella
/// de ahora tiene que ser esa: si no, `rechazada motivo=version-cambiada`
/// sin guardar nada.
pub fn confiar(
    repo: &Repo,
    almacen: &Path,
    (clave, orden, incluye): (&str, &str, &[String]),
    op: &str,
    confirmada: Option<&str>,
) -> Result<Evaluacion, Informe> {
    let mut c = calcular_confiable(repo, almacen, (clave, orden, incluye), op)?;
    if let Some(v) = confirmada {
        crate::presencia::exigir_misma(op, clave, v, &c.huella, &t::CONFIANZA_CAMBIADA)?;
    }
    c.guardar(clave, op)?;
    Ok(c.evaluacion(Estado::Confiado))
}

/// El [`Calculo`] sin cache de `orden` (la de `clave`), si su cierre cubre
/// lo que ejecuta. Falla cerrado (TASK-190, N1 de la auditoria externa): si
/// no lo cubre, la huella solo cubre su texto y un cambio de ese codigo
/// (`python -m x`, `cargo xtask`, `npm test`) seguiria confiado:
/// `rechazada motivo=sin-ejecutable|cierre-vacio`. Lo usan [`confiar`] y,
/// antes del gesto, [`confiar_confirmado`].
fn calcular_confiable(
    repo: &Repo,
    almacen: &Path,
    (clave, orden, incluye): (&str, &str, &[String]),
    op: &str,
) -> Result<Calculo, Informe> {
    let c = Calculo::nuevo(repo, almacen, clave, orden, incluye, op, false)?;
    let Some(motivo) = insuficiente(repo, orden, incluye, &c.cierre) else {
        return Ok(c);
    };
    let i = Informe::nuevo(op, Resultado::Rechazada)
        .con("motivo", motivo)
        .con("clave", clave)
        .diagnostico(
            Mensaje::nuevo(&t::CIERRE_VACIO)
                .con("clave", clave)
                .con("ruta", crate::config::RUTA),
        );
    let vacios = &c.cierre.globs_vacios;
    Err(if vacios.is_empty() {
        i
    } else {
        i.con_lista("globs-sin-ficheros", vacios.clone())
    })
}

/// Por que el cierre de `orden` no cubre lo que ejecuta (TASK-190, N1):
/// `sin-ejecutable` si no hay `confianza_incluye` y la orden no nombra por
/// ruta ningun fichero versionado que no sea de datos; `cierre-vacio` si, con
/// `confianza_incluye`, no entra ningun fichero sin contar los que casa por\n/// nombre de modulo (`Cierre::vacio_sin_modulos`, TASK-197). `None` si lo cubre (con el
/// limite de F1-8: lo que se llega por herramientas se declara aparte).
fn insuficiente(
    repo: &Repo,
    orden: &str,
    incluye: &[String],
    cierre: &cierre::Cierre,
) -> Option<&'static str> {
    if incluye.is_empty() && !cierre::nombra_ejecutable(&repo.indice, orden) {
        Some("sin-ejecutable")
    } else if cierre.vacio_sin_modulos {
        Some("cierre-vacio")
    } else {
        None
    }
}

/// Lo que comparten [`estado`] y [`confiar`]: el almacen leido, la entrada
/// anterior de la clave, el cierre calculado y su huella.
struct Calculo {
    ruta: PathBuf,
    almacen: Almacen,
    anterior: Option<Entrada>,
    cierre: cierre::Cierre,
    huella: String,
}

impl Calculo {
    /// Lee el almacen y calcula el cierre de `orden`; con `cache`, reutiliza
    /// el sha de los ficheros de la entrada anterior que no cambiaron.
    fn nuevo(
        repo: &Repo,
        almacen: &Path,
        clave: &str,
        orden: &str,
        incluye: &[String],
        op: &str,
        cache: bool,
    ) -> Result<Self, Informe> {
        let ruta = ruta_almacen(almacen, repo);
        let almacen = leer_almacen(&ruta);
        let anterior = almacen.claves.get(clave).cloned();
        let previos = anterior
            .as_ref()
            .filter(|_| cache)
            .map(|e| e.ficheros.as_slice());
        let cierre = cierre::calcular(&repo.raiz, &repo.indice, orden, incluye, previos)
            .map_err(|e| error_de_cierre(op, &e))?;
        let huella = cierre::huella(orden, incluye, &cierre.ficheros);
        Ok(Self {
            ruta,
            almacen,
            anterior,
            cierre,
            huella,
        })
    }

    /// Guarda en el almacen la huella y los ficheros de `clave`.
    fn guardar(&mut self, clave: &str, op: &str) -> Result<(), Informe> {
        self.almacen.version = VERSION_ALMACEN;
        self.almacen.claves.insert(
            clave.to_owned(),
            Entrada {
                huella: self.huella.clone(),
                ficheros: self.cierre.ficheros.clone(),
            },
        );
        escribir_almacen(&self.ruta, &self.almacen, op)
    }

    fn evaluacion(self, estado: Estado) -> Evaluacion {
        Evaluacion {
            estado,
            ficheros: self.cierre.ficheros.len(),
            hasheados: self.cierre.hasheados,
            globs_vacios: self.cierre.globs_vacios,
            huella: self.huella,
        }
    }
}

/// `tc2 confiar <clave>` en la carpeta actual: confia en la orden de `clave`
/// tal como esta en el arbol de trabajo y en lo que ejecuta. Solo si
/// `persona` resuelve a [`Quien::Persona`] (RR-04, TASK-248): con el agente o
/// con una identidad que no se resuelve rechaza (`motivo=identidad
/// rol=persona`) sin tocar el almacen.
pub fn orden(args: &[String], persona: impl FnOnce() -> Paso<Quien>) -> Informe {
    orden_con(args, persona, confiar_en_carpeta_actual)
}

/// [`orden`] con la accion de confiar inyectada, para probar la puerta sin
/// tocar el almacen real.
fn orden_con(
    args: &[String],
    persona: impl FnOnce() -> Paso<Quien>,
    confiar: impl FnOnce(&str) -> Result<Informe, Informe>,
) -> Informe {
    let hecho = clave_de(args).and_then(|clave| {
        identidad::exigir_persona(NOMBRE, &t::CONFIAR_SIN_PERSONA, persona())
            .and_then(|_| confiar(clave))
    });
    match hecho {
        Ok(i) | Err(i) => i,
    }
}

/// La unica clave de `args` (sin `--json` ni `--confirmar so`): otra cosa,
/// `uso motivo=argumentos`; una que no se puede confiar, `uso
/// motivo=clave-desconocida`. La de los dos caminos de `confiar`.
fn clave_de(args: &[String]) -> Result<&str, Informe> {
    let uso = || {
        Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", "argumentos")
            .diagnostico(
                Mensaje::nuevo(&t::CLAVES_CONFIABLES)
                    .con_mensaje("uso", &t::USO_CONFIAR)
                    .con("claves", CLAVES.join(", ")),
            )
    };
    let [clave] = args else {
        return Err(uso());
    };
    if clave.starts_with('-') {
        return Err(uso());
    }
    if !CLAVES.contains(&clave.as_str()) {
        return Err(Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", "clave-desconocida")
            .diagnostico(
                Mensaje::nuevo(&t::CLAVE_DESCONOCIDA)
                    .con("clave", clave.as_str())
                    .con("claves", CLAVES.join(", ")),
            ));
    }
    Ok(clave)
}

fn confiar_en_carpeta_actual(clave: &str) -> Result<Informe, Informe> {
    let dir = std::env::current_dir().map_err(|e| {
        Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
            Mensaje::nuevo(&crate::i18n::catalogo::cli::CARPETA_ACTUAL).con("error", e.to_string()),
        )
    })?;
    let almacen = almacen_del_proceso(NOMBRE)?;
    confiar_clave(&dir, &almacen, clave)
}

/// `tc2 confiar <clave> --confirmar so` en `dir` (TASK-292; `lib.rs` quita
/// `--json` y `--confirmar so`): la clave ([`clave_de`]), el almacen del
/// proceso y [`confiar_confirmado`].
pub fn orden_confirmada(args: &[String], dir: &Path, c: &Confirmacion<'_>) -> Informe {
    let hecho = clave_de(args).and_then(|clave| {
        let almacen = almacen_del_proceso(NOMBRE)?;
        Ok(confiar_confirmado(dir, &almacen, clave, c))
    });
    match hecho {
        Ok(i) | Err(i) => i,
    }
}

/// `confiar` por el camino confirmado (TASK-292). Antes del gesto, todo lo
/// previsible (D3): la orden configurada (`sin-orden`), el cierre sin cache
/// y que cubra lo que ejecuta (`sin-ejecutable`, `cierre-vacio`); su huella
/// completa es la version que se firma con `objeto=<clave>`
/// ([`crate::presencia::previo_de_repo`], solo la persona, con la lista de
/// la base). Tras el gesto, [`confiar_clave_con`] vuelve a calcularla y
/// solo guarda si es la confirmada (D4: `version-cambiada`).
pub fn confiar_confirmado(
    dir: &Path,
    almacen: &Path,
    clave: &str,
    c: &Confirmacion<'_>,
) -> Informe {
    match confiar_confirmado_paso(dir, almacen, clave, c) {
        Ok(i) | Err(i) => i,
    }
}

fn confiar_confirmado_paso(
    dir: &Path,
    almacen: &Path,
    clave: &str,
    c: &Confirmacion<'_>,
) -> Result<Informe, Informe> {
    let g = Git::nuevo();
    let (repo, config, orden) = configurada(&g, dir, clave)?;
    let calculo = calcular_confiable(
        &repo,
        almacen,
        (clave, &orden, &config.confianza_incluye),
        NOMBRE,
    )?;
    // El cerrojo de la confirmacion se tiene hasta guardar.
    let _previo = crate::presencia::previo_de_repo(
        c,
        (NOMBRE, Verbo::Confiar, clave),
        &t::CONFIAR_SIN_PERSONA,
        (&g, dir),
        &calculo.huella,
    )?;
    confiar_clave_con(dir, almacen, clave, Some(&calculo.huella))
}

/// El repo de `dir`, su configuracion del arbol y la orden de `clave` en
/// ella; sin orden, `rechazada motivo=sin-orden`.
fn configurada(g: &Git, dir: &Path, clave: &str) -> Result<(Repo, Config, String), Informe> {
    let repo = abrir(g, dir, NOMBRE)?;
    let config = crate::config::del_arbol(&repo.raiz).map_err(|i| i.renombrado(NOMBRE))?;
    let Some(orden) = orden_configurada(&config, clave) else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "sin-orden")
            .con("clave", clave)
            .diagnostico(
                Mensaje::nuevo(&t::SIN_ORDEN)
                    .con("ruta", crate::config::RUTA)
                    .con("clave", clave),
            ));
    };
    Ok((repo, config, orden))
}

/// Confia en la orden de `clave` del repo de `dir` y la guarda en `almacen`,
/// sin mirar quien lo pide: la puerta de persona esta en [`orden`]. Publica
/// para el arnes de tests, que confia en el proceso, nunca por una variable
/// de escape del binario.
pub fn confiar_clave(dir: &Path, almacen: &Path, clave: &str) -> Result<Informe, Informe> {
    confiar_clave_con(dir, almacen, clave, None)
}

/// [`confiar_clave`]; con `confirmada`, solo si la huella de ahora es esa
/// (la que firmo la persona, TASK-292).
fn confiar_clave_con(
    dir: &Path,
    almacen: &Path,
    clave: &str,
    confirmada: Option<&str>,
) -> Result<Informe, Informe> {
    let (repo, config, orden) = configurada(&Git::nuevo(), dir, clave)?;
    let ev = confiar(
        &repo,
        almacen,
        (clave, &orden, &config.confianza_incluye),
        NOMBRE,
        confirmada,
    )?;
    let i = Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("clave", clave)
        .con("huella", crate::contrato::corto(&ev.huella))
        .con("ficheros", ev.ficheros.to_string())
        .con("hasheados", ev.hasheados.to_string());
    Ok(if ev.globs_vacios.is_empty() {
        i
    } else {
        i.con_lista("globs-sin-ficheros", ev.globs_vacios)
    })
}

/// Aviso para la persona (stderr, codigo 0) si `tc2 confiar` salio bien con
/// globs de `confianza_incluye` que no casan con nada: lo que declaro no
/// entra en la confianza.
pub fn aviso_globs(i: &Informe, idioma: crate::i18n::Idioma) -> Option<String> {
    let globs = i.claves.iter().find_map(|(k, v)| match v {
        crate::contrato::Valor::Lista(l) if k == "globs-sin-ficheros" => Some(l.join(", ")),
        _ => None,
    })?;
    Some(
        Mensaje::nuevo(&t::GLOBS_SIN_FICHEROS)
            .con("globs", globs)
            .con("ruta", crate::config::RUTA)
            .texto(idioma),
    )
}

/// El almacen del entorno de este proceso, o el informe que dice que hacer.
pub fn almacen_del_proceso(op: &str) -> Result<PathBuf, Informe> {
    instalacion::Entorno::del_proceso()
        .ok()
        .as_ref()
        .and_then(almacen)
        .ok_or_else(|| {
            Informe::nuevo(op, Resultado::Error)
                .con("motivo", "sin-almacen")
                .diagnostico(&t::SIN_ALMACEN)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Idioma;

    /// TASK-163 (MEN-1 de la revision 1): el uso de `confiar`, compuesto de
    /// `USO_CONFIAR` y `CLAVES_CONFIABLES`, dice las claves que se pueden
    /// confiar.
    #[test]
    fn el_uso_de_confiar_nombra_las_claves() {
        let i = orden(&[], || Err(Informe::nuevo("identidad", Resultado::Error)));
        assert_eq!(i.linea(), "confiar uso motivo=argumentos");
        let texto = i
            .diagnostico
            .map(|m| m.texto(Idioma::Es))
            .unwrap_or_default();
        assert_eq!(
            texto,
            "uso: confiar [--json] <clave> [--confirmar so] (se pueden confiar: verificacion.comando)"
        );
    }

    /// Lanza `orden_con` con `quien` y dice si llego a confiar.
    fn lanzar(quien: Paso<Quien>) -> (Informe, bool) {
        let llamado = std::cell::Cell::new(false);
        let i = orden_con(
            &[CLAVES[0].to_owned()],
            || quien,
            |_| {
                llamado.set(true);
                Ok(Informe::nuevo(NOMBRE, Resultado::Ok))
            },
        );
        (i, llamado.get())
    }

    /// TASK-248 (C1): solo la persona confia. El agente se rechaza con
    /// `motivo=identidad rol=persona` (codigo 3, `rechazada`) y no llega a confiar.
    #[test]
    fn el_agente_no_confia_y_no_se_toca_el_almacen() {
        use crate::estado::prueba::cuenta;
        let (i, llamado) = lanzar(Ok(Quien::Agente(cuenta(1, "ana"))));
        assert_eq!(i.linea(), "confiar rechazada motivo=identidad rol=persona");
        assert_eq!(i.resultado.codigo(), 3);
        assert!(!llamado, "el agente llego a confiar");
    }

    /// TASK-248 (C1): sin plataforma o identidad que no se resuelve, rojo
    /// cerrado (con lo que diga el rechazo) y sin confiar; un `error` que no
    /// es de identidad se propaga sin disfrazarlo.
    #[test]
    fn sin_identidad_resoluble_falla_cerrado_y_no_confia() {
        let sin_origin =
            Informe::nuevo("identidad", Resultado::Rechazada).con("motivo", "plataforma");
        let (i, llamado) = lanzar(Err(sin_origin));
        assert_eq!(i.resultado, Resultado::Rechazada);
        assert_eq!(i.valor("motivo"), Some("identidad"));
        assert_eq!(i.valor("rol"), Some("persona"));
        assert!(!llamado);
        let (i, llamado) = lanzar(Err(Informe::nuevo("identidad", Resultado::Error)));
        assert_eq!(i.resultado, Resultado::Error);
        assert!(!llamado);
    }

    /// TASK-248 (C1): la persona si confia.
    #[test]
    fn la_persona_confia() {
        use crate::estado::prueba::cuenta;
        let (i, llamado) = lanzar(Ok(Quien::Persona(cuenta(1, "ana"))));
        assert_eq!(i.resultado, Resultado::Ok);
        assert!(llamado);
    }
}
