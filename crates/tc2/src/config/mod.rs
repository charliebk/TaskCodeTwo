//! Configuracion del proyecto, `.taskcode/config.yml` (F2-7).
//!
//! - [`leer`]: funcion pura. Exige la primera linea `---` y `formato: 2`
//!   (F1-12), lee el YAML con las opciones estrictas de [`crate::yaml`] y lo
//!   valida contra la tabla de [`claves`]. Devuelve la [`Config`] con los
//!   valores por defecto ya aplicados o **todos** los errores con la ruta de
//!   cada clave. Una clave o un valor desconocido falla cerrado (F1-10
//!   decision 2, F1-11 decision 1).
//! - [`de_base`]: la lee de `origin/develop`, nunca del worktree de la tarea
//!   (F1-10 decision 3). No hace `fetch`: lo hace quien la llama.
//! - [`esquema_json`]: el esquema publicado en
//!   `crates/tc2/esquemas/config.schema.json`, generado de la misma tabla.
//!
//! Un fallo sale como `config rechazada motivo=<m> errores=<n> claves=...`
//! (codigo 3, F1-4): no se reintenta.

mod claves;
mod validar;

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Deserializer};
use serde_json::Value;

pub use claves::{CLAVES_016, DOMINIOS, FASES, MODELOS, TOPE_CLAVES, TOPE_TARIFA, esquema_json};

use crate::carril::{Carril, Perfil};
use crate::contrato::{Informe, Resultado};
use crate::git::{self, Git, Paso, Subcomando};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::config as t;
use crate::plataforma::Proveedor;

/// Nombre de la operacion en la linea de contrato.
pub const NOMBRE: &str = "config";

/// Ruta de la configuracion en el repo.
pub const RUTA: &str = ".taskcode/config.yml";

/// El formato de datos que escribe y lee este `tc2` (TASK-226, F9-3 parte a):
/// la unica constante del numero; `Config::formato`, el esquema de `formato`
/// y la cadena de pasos de `migrar::cadena` parten de ella. Subirla exige un
/// paso `N -> N+1` en la tabla de `migrar::cadena` (lo comprueba una prueba).
pub const FORMATO_ACTUAL: u8 = 2;

/// El primer formato de la 2.x: por debajo, la config es de la 0.16.
pub const FORMATO_PRIMERO: u8 = 2;

/// Rama de la que se lee (F1-10 decision 3).
pub const BASE: &str = "origin/develop";

/// Configuracion validada, con los valores por defecto aplicados.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Siempre 2.
    pub formato: u8,
    /// Endurecimiento por carril (F1-10 decision 2).
    pub politica_carriles: BTreeMap<Carril, PoliticaCarril>,
    /// Globs que suben el carril minimo (solo `fix` y `riesgo-alto`).
    pub rutas_carril: BTreeMap<Carril, Vec<String>>,
    /// Globs del metodo: si el diff toca alguno, `review` exige el dato que
    /// motiva el cambio (F8-3, adenda de TASK-060b en F1-11).
    pub rutas_metodo: Vec<String>,
    /// Contrato de verificacion (F1-11, F1-7); `None` si no se declara.
    pub verificacion: Option<Verificacion>,
    /// Derivados de las transiciones (F1-11).
    pub derivados: Vec<Derivado>,
    /// Ficheros que suma la huella de confianza (F1-8 decision 5).
    pub confianza_incluye: Vec<String>,
    /// Plataforma de un host propio (F1-13 decision 7).
    pub plataforma: Option<PlataformaConfig>,
    /// Recursos necesarios que anade el proyecto (F1-14 D6a).
    pub recursos: Vec<Recurso>,
    /// Seleccion de skills, agentes y modelo (F1-15).
    pub seleccion: Seleccion,
    /// Modo del flujo.
    pub modo_flujo: ModoFlujo,
    /// Como se revisa (TASK-209a): el check de la CI o sin puertas.
    pub modo_revision: ModoRevision,
    /// Rondas de revision sin preguntar.
    pub tope_rondas: u8,
    /// Presupuesto por defecto de los lotes (F1-16); `None` si no se declara.
    pub lote: Option<Lote>,
    /// Dias sin actividad tras los que otra persona puede liberar o
    /// reasignar una tarea y `status`/`board` la marcan (F3-10, D1a).
    pub dias_sin_actividad: u16,
    /// Tarifas por modelo (adenda de TASK-242 en F1-11; F11-3a): sustituyen,
    /// por id exacto de modelo, a las publicas de `metricas::coste`.
    pub tarifas: BTreeMap<String, Tarifa>,
}

/// Tarifa de un modelo, en micro-dolares (µUS$) por millon de tokens
/// (enteros: el validador no tiene nodo decimal y el coste no usa `f64`).
/// La comparten la clave `tarifas` y la tabla publica de
/// `metricas::coste::TARIFAS_PUBLICAS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tarifa {
    /// Tokens de entrada.
    pub entrada: u64,
    /// Tokens de salida.
    pub salida: u64,
    /// Lectura de cache; `None`: no se valora una fase que lee cache.
    #[serde(default)]
    pub cache_lectura: Option<u64>,
    /// Escritura de cache de 5 minutos; `None`: no se valora una fase que la
    /// escribe.
    #[serde(default)]
    pub cache_escritura: Option<u64>,
    /// Precio unico por token para una fase solo con total (sin reparto);
    /// `None`: esa fase no se valora.
    #[serde(default)]
    pub combinada: Option<u64>,
}

/// `politica_carriles.<carril>`: lo que no se declara es el suelo.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoliticaCarril {
    /// Roles de diseno minimos.
    pub roles_diseno: Option<u8>,
    /// Solo `Some(true)`.
    pub plan_aprobado: Option<bool>,
    /// Paradas que se anaden (`start`, `review`).
    pub paradas_extra: Vec<String>,
    /// Revisoras que se anaden.
    pub revisoras_extra: Vec<String>,
    /// Solo `Some(false)`.
    pub lote: Option<bool>,
    /// Perfil, nunca por debajo del suelo.
    pub perfil: Option<Perfil>,
    /// Tope de tokens (suma de fases con dato) del carril (F8-2); `None` sin tope.
    pub presupuesto_tokens: Option<u64>,
}

/// `verificacion` (F1-11, tabla `esquema`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verificacion {
    /// Comando del proyecto.
    pub comando: String,
    /// `cmd`, `bash`, `pwsh` o `sh`.
    pub shell: String,
    /// Perfiles.
    pub perfiles: Perfiles,
    /// Globs de la clave de cache.
    pub huella_arbol: Vec<String>,
    /// Orden que imprime lo que la suite lee fuera del arbol.
    pub huella_local: Option<String>,
    /// Verificacion programada.
    pub programada: Option<Programada>,
}

/// `verificacion.perfiles`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Perfiles {
    /// Atajo local.
    pub rapida: Option<PerfilVerificacion>,
    /// Tests afectados.
    pub impacto: Option<PerfilVerificacion>,
    /// Suite completa (obligatoria).
    pub completa: PerfilVerificacion,
    /// Tests pesados.
    pub pesada: Option<PerfilVerificacion>,
}

impl Perfiles {
    /// Nombre del perfil `rapida`.
    pub const RAPIDA: &'static str = "rapida";
    /// Nombre del perfil `impacto`.
    pub const IMPACTO: &'static str = "impacto";
    /// Nombre del perfil `completa`.
    pub const COMPLETA: &'static str = "completa";
    /// Nombre del perfil `pesada`.
    pub const PESADA: &'static str = "pesada";
    /// Perfiles de F1-7 (decision 4): unica lista de sus nombres.
    pub const NOMBRES: [&'static str; 4] =
        [Self::RAPIDA, Self::IMPACTO, Self::COMPLETA, Self::PESADA];

    /// El perfil de ese nombre, si esta declarado. `None` si no lo esta o
    /// si el nombre no es de F1-7.
    pub fn de(&self, nombre: &str) -> Option<&PerfilVerificacion> {
        match nombre {
            Self::RAPIDA => self.rapida.as_ref(),
            Self::IMPACTO => self.impacto.as_ref(),
            Self::COMPLETA => Some(&self.completa),
            Self::PESADA => self.pesada.as_ref(),
            _ => None,
        }
    }
}

/// Un perfil de `verificacion`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerfilVerificacion {
    /// Segundos.
    pub timeout: u32,
    /// Solo en `completa` y `pesada`.
    pub runner: Option<Runner>,
}

/// Runner de la CI (F1-7 decision 5).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Runner {
    /// `{github: windows|linux}`.
    GitHub {
        /// `windows` o `linux`.
        github: String,
    },
    /// `[self-hosted, ...]`.
    Etiquetas(Vec<String>),
}

/// `verificacion.programada`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Programada {
    /// Pasos que dependen de la red.
    pub comando: String,
    /// Cron de 5 campos.
    pub cron: String,
    /// Donde corre.
    pub runner: Runner,
}

/// Un derivado (F1-11).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Derivado {
    /// Que ejecuta.
    pub comando: String,
    /// `genera` o `comprueba`.
    pub tipo: TipoDerivado,
    /// Rutas que puede escribir, normalizadas (vacia en `comprueba`).
    #[serde(default)]
    pub escribe: Vec<String>,
    /// Fases en las que corre.
    pub fases: Vec<String>,
    /// Segundos.
    pub timeout: u16,
}

/// Tipo de un derivado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoDerivado {
    /// Escribe ficheros.
    Genera,
    /// Solo comprueba.
    Comprueba,
}

/// `plataforma` (F1-13 decision 7).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlataformaConfig {
    /// GitHub o GitLab.
    #[serde(deserialize_with = "de_proveedor")]
    pub proveedor: Proveedor,
    /// URL de la API.
    pub api: String,
    /// Origen de `revision-ia` (TASK-118): el `app_id` de la App del revisor
    /// (GitHub) o su `user.id` (GitLab). 0 o ausente: no hay.
    #[serde(default)]
    pub revisor_id: Option<u64>,
}

fn de_proveedor<'de, D: Deserializer<'de>>(d: D) -> Result<Proveedor, D::Error> {
    let s = String::deserialize(d)?;
    match s.as_str() {
        "github" => Ok(Proveedor::GitHub),
        "gitlab" => Ok(Proveedor::GitLab),
        otro => Err(serde::de::Error::custom(format!(
            "proveedor desconocido {otro}"
        ))),
    }
}

/// Un recurso declarado (F1-14 D6a).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recurso {
    /// Nombre.
    pub id: String,
    /// `skill`, `agente` o `ejecutable`.
    pub tipo: String,
    /// `revisor`, `diseno` o `ejecucion` (F1-15 decision 8): sin rol no se
    /// elige.
    pub rol: Option<String>,
    /// Dominios de F1-15 que cubre.
    pub dominios: Vec<String>,
    /// Etiquetas (solape de S07; F4-6).
    #[serde(default)]
    pub etiquetas: Vec<String>,
    /// Prioridad (desempate de S07; F4-6).
    #[serde(default)]
    pub prioridad: Option<u32>,
}

/// `seleccion` (F1-15).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seleccion {
    /// Subconjunto de la escala.
    pub modelos_permitidos: Vec<String>,
    /// Senales que se anaden por dominio.
    pub dominios_extra: BTreeMap<String, Senales>,
}

/// Senales de un dominio (F1-15 decision 3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Senales {
    /// Etiquetas.
    pub etiquetas: Vec<String>,
    /// Palabras.
    pub palabras: Vec<String>,
    /// Globs.
    pub rutas: Vec<String>,
}

/// Modo del flujo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModoFlujo {
    /// Pregunta en cada fase.
    Manual,
    /// Pregunta en algunas.
    Semiautomatico,
    /// Solo las paradas fijas.
    Automatico,
}

impl ModoFlujo {
    /// Nombre en la configuracion y en la columna `modo` de `## Transiciones`.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Semiautomatico => "semiautomatico",
            Self::Automatico => "automatico",
        }
    }

    /// El modo por su nombre (el de la columna `modo`).
    pub fn desde(nombre: &str) -> Option<Self> {
        [Self::Manual, Self::Semiautomatico, Self::Automatico]
            .into_iter()
            .find(|m| m.nombre() == nombre)
    }
}

/// `modo_revision` (TASK-209a). Las ordenes no lo leen directamente: pasan
/// por [`crate::revision::modo`], la fuente unica del modo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModoRevision {
    /// El check `revision-ia` que publica la App revisora en la CI (por
    /// defecto: sin la clave nunca se esta sin puertas).
    Ci,
    /// Sin puertas (F1-10, paradas locales): `review --informe` guarda la
    /// revision local y la persona mergea el PR.
    Local,
}

/// `lote` (F1-16): sin cifras por defecto.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lote {
    /// Tokens del lote.
    pub presupuesto_tokens: Option<u64>,
    /// Horas del lote.
    pub presupuesto_horas: Option<u64>,
    /// Tokens por tarea.
    pub tope_tokens_tarea: Option<u64>,
}

impl Config {
    /// La configuracion minima (`formato: 2` y nada mas): la politica sin
    /// endurecer. F6 la usa para evaluar el PR que arregla una configuracion
    /// invalida en la base (F1-10, caso abierto; ver [`Invalida`]).
    pub fn suelo() -> Self {
        Self {
            formato: FORMATO_ACTUAL,
            politica_carriles: BTreeMap::new(),
            rutas_carril: BTreeMap::new(),
            rutas_metodo: Vec::new(),
            verificacion: None,
            derivados: Vec::new(),
            confianza_incluye: Vec::new(),
            plataforma: None,
            recursos: Vec::new(),
            seleccion: Seleccion {
                modelos_permitidos: MODELOS.iter().map(|m| (*m).to_owned()).collect(),
                dominios_extra: BTreeMap::new(),
            },
            modo_flujo: ModoFlujo::Manual,
            modo_revision: ModoRevision::Ci,
            tope_rondas: 2,
            lote: None,
            dias_sin_actividad: 7,
            tarifas: BTreeMap::new(),
        }
    }
}

/// Por que se rechaza la configuracion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    /// No hay `.taskcode/config.yml` en la base.
    SinConfig,
    /// Falta `---` o `formato: 2` (un proyecto de la 0.16).
    Formato,
    /// `formato` mayor que [`FORMATO_ACTUAL`]: el proyecto es de un `tc2`
    /// mas nuevo.
    FormatoNuevo,
    /// `formato` de la 2.x pero menor que [`FORMATO_ACTUAL`]: el proyecto es
    /// de un `tc2` mas viejo y `tc2 actualizar` lo lleva al actual
    /// (TASK-226). Con la constante en 2 no sale nunca.
    FormatoAnterior,
    /// YAML mal formado, clave duplicada, ancla o alias.
    Yaml,
    /// No cumple el esquema.
    ConfigInvalida,
}

impl Motivo {
    /// Nombre en la linea.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::SinConfig => "sin-config",
            Self::Formato => "formato",
            Self::FormatoNuevo => "formato-nuevo",
            Self::FormatoAnterior => "formato-anterior",
            Self::Yaml => "yaml",
            Self::ConfigInvalida => "config-invalida",
        }
    }
}

/// Un error con la ruta de su clave (`politica_carriles.fix.aprobaciones`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorConfig {
    /// Ruta de la clave; vacia si el error es del documento entero.
    pub ruta: String,
    /// Que esta mal, como mensaje del catalogo (F2-8).
    pub mensaje: Mensaje,
}

impl ErrorConfig {
    pub(crate) fn nuevo(ruta: &str, mensaje: impl Into<Mensaje>) -> Self {
        Self {
            ruta: ruta.to_owned(),
            mensaje: mensaje.into(),
        }
    }
}

/// Configuracion rechazada, con todos sus errores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalida {
    /// Motivo.
    pub motivo: Motivo,
    /// Errores, en el orden en que se encontraron (al menos uno).
    pub errores: Vec<ErrorConfig>,
}

impl Invalida {
    fn una(motivo: Motivo, ruta: &str, mensaje: impl Into<Mensaje>) -> Self {
        Self {
            motivo,
            errores: vec![ErrorConfig::nuevo(ruta, mensaje)],
        }
    }

    /// Informe `config rechazada` (codigo 3) con el primer error y su arreglo
    /// en el diagnostico.
    pub fn informe(&self) -> Informe {
        let mut rutas: Vec<String> = Vec::new();
        for e in &self.errores {
            if !e.ruta.is_empty() && !rutas.contains(&e.ruta) {
                rutas.push(e.ruta.clone());
            }
        }
        let mut i = Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", self.motivo.nombre())
            .con("errores", self.errores.len().to_string());
        if !rutas.is_empty() {
            i = i.con_lista("claves", rutas);
        }
        let diag = match self.errores.first() {
            Some(e) if !e.ruta.is_empty() => Mensaje::nuevo(&t::DIAGNOSTICO_CON_CLAVE)
                .con("clave", e.ruta.clone())
                .con_mensaje("mensaje", e.mensaje.clone()),
            Some(e) => Mensaje::nuevo(&t::DIAGNOSTICO).con_mensaje("mensaje", e.mensaje.clone()),
            None => Mensaje::nuevo(&t::DIAGNOSTICO).con("mensaje", ""),
        };
        let arreglo = match self.motivo {
            Motivo::SinConfig => Mensaje::nuevo(&t::ARREGLO_SIN_CONFIG),
            Motivo::Formato => Mensaje::nuevo(&t::ARREGLO_FORMATO),
            Motivo::FormatoNuevo => Mensaje::nuevo(&t::ARREGLO_FORMATO_NUEVO),
            Motivo::FormatoAnterior => Mensaje::nuevo(&t::ARREGLO_FORMATO_ANTERIOR),
            Motivo::Yaml => Mensaje::nuevo(&t::ARREGLO_YAML).con("ruta", RUTA),
            Motivo::ConfigInvalida
                if self
                    .errores
                    .iter()
                    .any(|e| CLAVES_016.contains(&e.ruta.as_str())) =>
            {
                Mensaje::nuevo(&t::ARREGLO_CLAVES_016)
            }
            Motivo::ConfigInvalida => Mensaje::nuevo(&t::ARREGLO_ESQUEMA).con("ruta", RUTA),
        };
        let diag = match self.errores.len() {
            0 | 1 => diag.con("extra", ""),
            n => diag.con_mensaje(
                "extra",
                Mensaje::nuevo(&t::MAS_ERRORES).con("n", (n - 1).to_string()),
            ),
        };
        i.diagnostico(diag.con("ruta", RUTA).con_mensaje("arreglo", arreglo))
    }
}

/// Texto de la configuracion minima que escribe `tc2 init` (F3-1): solo
/// `formato: 2`, que [`leer`] da como [`Config::suelo`].
pub fn texto_minimo() -> &'static str {
    "---\nformato: 2\n"
}

/// El documento de `texto` y su `formato` como numero: lo comun de [`leer`]
/// y [`formato_de`], el unico lector del numero (Regla 4D). Rechaza la
/// primera linea que no es `---`, el YAML malo, la raiz que no es un mapa y
/// un `formato` ausente o que no es un entero.
fn raiz_y_formato(texto: &str) -> Result<(Value, u64), Invalida> {
    let primera = texto.split('\n').next().unwrap_or("");
    if primera.strip_suffix('\r').unwrap_or(primera) != "---" {
        let que = if primera.starts_with('\u{feff}') {
            &t::PRIMERA_LINEA_SIN_BOM
        } else {
            &t::PRIMERA_LINEA
        };
        return Err(Invalida::una(Motivo::Formato, "", que));
    }
    let raiz: Value =
        serde_saphyr::from_str_with_options(texto, crate::yaml::opciones()).map_err(|e| {
            Invalida::una(
                Motivo::Yaml,
                "",
                Mensaje::nuevo(&t::YAML_NO_VALIDO).con("error", e.to_string()),
            )
        })?;
    let formato = match &raiz {
        Value::Object(m) => m.get("formato"),
        Value::Null => None,
        _ => {
            return Err(Invalida::una(Motivo::ConfigInvalida, "", &t::RAIZ_NO_MAPA));
        }
    };
    match formato {
        Some(f) => match f.as_u64() {
            Some(n) => Ok((raiz, n)),
            None => Err(Invalida::una(
                Motivo::Formato,
                "formato",
                Mensaje::nuevo(&t::SE_ESPERABA)
                    .con("esperado", FORMATO_ACTUAL.to_string())
                    .con("valor", f.to_string()),
            )),
        },
        None => Err(Invalida::una(Motivo::Formato, "formato", &t::FALTA_CLAVE)),
    }
}

/// Lo que dice el numero `n` de `formato` frente al formato `actual`: `Ok`
/// si es el actual y, si no, el rechazo con su motivo. `FormatoAnterior`
/// para una 2.x vieja (`2 <= n < actual`, TASK-226): sin el, subir
/// [`FORMATO_ACTUAL`] haria pasar los proyectos 2.x por proyectos de la 0.16.
fn clasificar(n: u64, actual: u8) -> Result<(), Invalida> {
    if n == u64::from(actual) {
        return Ok(());
    }
    if n > u64::from(actual) {
        return Err(formato_nuevo(n, actual));
    }
    let (motivo, mensaje) = if n >= u64::from(FORMATO_PRIMERO) {
        (
            Motivo::FormatoAnterior,
            Mensaje::nuevo(&t::FORMATO_ANTERIOR)
                .con("formato", n.to_string())
                .con("actual", actual.to_string()),
        )
    } else {
        (
            Motivo::Formato,
            Mensaje::nuevo(&t::SE_ESPERABA)
                .con("esperado", actual.to_string())
                .con("valor", n.to_string()),
        )
    };
    Err(Invalida::una(motivo, "formato", mensaje))
}

/// El numero de `formato` de `texto`, sin mirar el resto del esquema: la
/// entrada de la cadena de pasos de `migrar::cadena` (TASK-226). Un numero
/// que no cabe en `u8` es de un `tc2` mas nuevo (`FormatoNuevo`).
pub fn formato_de(texto: &str) -> Result<u8, Invalida> {
    let (_, n) = raiz_y_formato(texto)?;
    u8::try_from(n).map_err(|_| formato_nuevo(n, FORMATO_ACTUAL))
}

/// El rechazo de un `formato` `n` mayor que el `actual`.
fn formato_nuevo(n: u64, actual: u8) -> Invalida {
    Invalida::una(
        Motivo::FormatoNuevo,
        "formato",
        Mensaje::nuevo(&t::FORMATO_NUEVO)
            .con("formato", n.to_string())
            .con("actual", actual.to_string()),
    )
}

/// Lee y valida el texto de `.taskcode/config.yml`. Sin E/S.
pub fn leer(texto: &str) -> Result<Config, Invalida> {
    let (raiz, n) = raiz_y_formato(texto)?;
    clasificar(n, FORMATO_ACTUAL)?;
    let tabla = claves::Nodo::Objeto(claves::tabla());
    let mut errores = Vec::new();
    validar::validar(&tabla, &raiz, "", &mut errores);
    validar::cruzadas(&raiz, &mut errores);
    if !errores.is_empty() {
        return Err(Invalida {
            motivo: Motivo::ConfigInvalida,
            errores,
        });
    }
    let mut v = raiz;
    validar::aplicar_defectos(&tabla, &mut v);
    normalizar_escribe(&mut v);
    serde_json::from_value(v).map_err(|e| {
        Invalida::una(
            Motivo::ConfigInvalida,
            "",
            Mensaje::nuevo(&t::ERROR_INTERNO).con("error", e.to_string()),
        )
    })
}

/// Las rutas de `escribe` se guardan normalizadas (F1-11: se comparan ya
/// normalizadas).
fn normalizar_escribe(v: &mut Value) {
    let Some(ds) = v.get_mut("derivados").and_then(Value::as_array_mut) else {
        return;
    };
    for d in ds {
        if let Some(es) = d.get_mut("escribe").and_then(Value::as_array_mut) {
            for e in es {
                if let Some(n) = e.as_str().and_then(|t| validar::ruta_tareas(t).ok()) {
                    *e = Value::String(n);
                }
            }
        }
    }
}

/// Lee la configuracion de `origin/develop` (F1-10 decision 3), nunca del
/// worktree. `Err` lleva el informe: `config rechazada` si falta o no
/// vale, o el de la capa git si no se pudo leer.
pub fn de_base(git: &Git, dir: &Path) -> Result<Config, Informe> {
    de_commit(git, dir, BASE)
}

/// Como [`de_base`], de la revision `rev` en vez de `origin/develop`
/// (TASK-209d: la base de antes del merge de una rama, `<merge>^1`, para
/// que la rama no elija su modo de revision ni su revisor). Sin `rev`,
/// `motivo=sin-base`; sin configuracion en ella, `motivo=sin-config`.
pub fn de_commit(git: &Git, dir: &Path, rev: &str) -> Result<Config, Informe> {
    let texto = texto_de(git, dir, rev)?;
    leer(&texto).map_err(|e| e.informe())
}

/// La politica de lectura de la base para una orden (A8-10): sin base o sin
/// configuracion, el [`Config::suelo`]; una que no vale (o que no se pudo
/// leer) falla con su informe a nombre de `orden`, sin caer en silencio al
/// suelo (M-4 de la ronda 1 de TASK-081).
pub fn de_base_o_suelo(git: &Git, dir: &Path, orden: &str) -> Result<Config, Informe> {
    match de_base(git, dir) {
        Ok(c) => Ok(c),
        Err(i) if falta(&i) => Ok(Config::suelo()),
        Err(i) => Err(i.renombrado(orden)),
    }
}

/// Si el rechazo `i` de [`de_base`] es que no hay base o configuracion (el
/// caso del suelo), no una que no vale o no se lee.
pub fn falta(i: &Informe) -> bool {
    matches!(i.valor("motivo"), Some("sin-base" | "sin-config"))
}

/// La politica de lectura de la base que nunca falla (4D-20), para las
/// ordenes que solo la consultan: la configuracion de la base o, si no se
/// lee por lo que sea, el [`Config::suelo`] con el aviso
/// `config-de-base-no-leida` en `avisos`.
pub fn de_base_o_suelo_con_aviso(git: &Git, dir: &Path, avisos: &mut Vec<String>) -> Config {
    o_suelo_con_aviso(de_base(git, dir), avisos)
}

/// La politica de [`de_base_o_suelo_con_aviso`] sobre una lectura ya hecha
/// con [`de_base`] (TASK-209a: `review` la lee una vez y el modo de
/// revision si distingue el error).
pub fn o_suelo_con_aviso(leida: Result<Config, Informe>, avisos: &mut Vec<String>) -> Config {
    leida.unwrap_or_else(|_| {
        avisos.push("config-de-base-no-leida".to_owned());
        Config::suelo()
    })
}

/// Lee la configuracion del arbol de trabajo de `raiz` (F1-8 decision 5:
/// la orden que se confia y se ejecuta es la del arbol, no la de la base).
/// `Err` lleva el informe `config rechazada` (sin fichero, `sin-config`), o
/// `config error ruta=...` si el fichero existe y no se lee (sin permiso,
/// no UTF-8: A7-09).
pub fn del_arbol(raiz: &Path) -> Result<Config, Informe> {
    match std::fs::read_to_string(raiz.join(RUTA)) {
        Ok(texto) => leer(&texto).map_err(|e| e.informe()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(Invalida::una(
            Motivo::SinConfig,
            "",
            Mensaje::nuevo(&t::NO_HAY_CONFIG_EN_ARBOL).con("ruta", RUTA),
        )
        .informe()),
        Err(e) => Err(crate::lectura::no_se_lee(
            NOMBRE,
            &crate::i18n::catalogo::comun::NO_SE_LEE,
            Path::new(RUTA),
            e,
            true,
        )),
    }
}

fn texto_de(git: &Git, dir: &Path, rev: &str) -> Paso<String> {
    if git::commit_de(git, dir, NOMBRE, rev)?.is_none() {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "sin-base")
            .diagnostico(Mensaje::nuevo(&t::SIN_BASE).con("base", rev)));
    }
    // `--full-tree`: `RUTA` es desde la raiz del repo, no desde `dir` (que
    // puede ser una subcarpeta del clon o de un worktree).
    let listado = git::exigir(
        git,
        dir,
        NOMBRE,
        Subcomando::LsTree,
        &[
            "--full-tree",
            "--name-only",
            "--end-of-options",
            rev,
            "--",
            RUTA,
        ],
    )?;
    if listado.trim() != RUTA {
        return Err(Invalida::una(
            Motivo::SinConfig,
            "",
            Mensaje::nuevo(&t::NO_HAY_CONFIG)
                .con("ruta", RUTA)
                .con("base", rev),
        )
        .informe());
    }
    git::estado::leer_blob(git, dir, NOMBRE, rev, RUTA)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4D-64: cada nombre de `NOMBRES` lleva a su campo, lo que no es de
    /// F1-7 no da perfil y el uso de `verificar` lista los mismos nombres.
    #[test]
    fn perfiles_una_sola_fuente() {
        let p = |timeout| PerfilVerificacion {
            timeout,
            runner: None,
        };
        let perfiles = Perfiles {
            rapida: Some(p(1)),
            impacto: Some(p(2)),
            completa: p(3),
            pesada: Some(p(4)),
        };
        for (i, nombre) in Perfiles::NOMBRES.into_iter().enumerate() {
            assert_eq!(
                perfiles.de(nombre).map(|p| p.timeout as usize),
                Some(i + 1),
                "{nombre}"
            );
        }
        assert_eq!(perfiles.de("x"), None);
        let lista = Perfiles::NOMBRES.join("|");
        let uso = &crate::i18n::catalogo::verificacion::USO_VERIFICAR;
        assert!(uso.es.contains(&lista), "{}", uso.es);
        assert!(uso.en.contains(&lista), "{}", uso.en);
    }

    /// C4 de TASK-226: con un formato actual de 3 (inyectado), el 1 es de la
    /// 0.16, el 2 es una 2.x anterior, el 3 vale y el 4 es de un tc2 mas
    /// nuevo; con la constante real, la config minima vale y su formato es
    /// el actual.
    #[test]
    fn clasificar_formatos() {
        let motivo = |n| clasificar(n, 3).err().map(|e| e.motivo);
        assert_eq!(motivo(1), Some(Motivo::Formato));
        assert_eq!(motivo(0), Some(Motivo::Formato));
        assert_eq!(motivo(2), Some(Motivo::FormatoAnterior));
        assert_eq!(motivo(3), None);
        assert_eq!(motivo(4), Some(Motivo::FormatoNuevo));
        assert_eq!(motivo(4_000), Some(Motivo::FormatoNuevo));
        assert_eq!(leer(texto_minimo()).map(|c| c.formato), Ok(FORMATO_ACTUAL));
    }

    /// `formato_de` lee solo el numero: no mira el resto del esquema, y
    /// rechaza lo mismo que `leer` antes de llegar a el.
    #[test]
    fn formato_de_lee_solo_el_numero() {
        assert_eq!(formato_de("---\nformato: 7\nclave_rara: 1\n"), Ok(7));
        let motivo = |t| formato_de(t).err().map(|e| e.motivo);
        assert_eq!(motivo("formato: 2\n"), Some(Motivo::Formato));
        assert_eq!(motivo("---\nlote: 1\n"), Some(Motivo::Formato));
        assert_eq!(motivo("---\nformato: x\n"), Some(Motivo::Formato));
        assert_eq!(motivo("---\nformato: 999\n"), Some(Motivo::FormatoNuevo));
        assert_eq!(motivo("---\n[\n"), Some(Motivo::Yaml));
    }

    #[test]
    fn config_minima_da_los_valores_por_defecto() {
        assert_eq!(leer("---\nformato: 2\n"), Ok(Config::suelo()));
        assert_eq!(leer("---\r\nformato: 2\r\n"), Ok(Config::suelo()));
        assert_eq!(leer(texto_minimo()), Ok(Config::suelo()));
    }

    /// A7-09: un `config.yml` que existe y no se lee (UTF-16LE con BOM, lo
    /// que deja el Bloc de notas con «Unicode») da `config error` con la
    /// ruta y la causa, no `sin-config` con el arreglo de `tc2 init`; sin
    /// fichero, `sin-config`.
    #[test]
    fn del_arbol_distingue_no_existe_de_no_se_lee() -> std::io::Result<()> {
        let raiz = crate::git::prueba::carpeta("config-del-arbol")?;
        std::fs::create_dir_all(raiz.join(".taskcode"))?;
        let sin = del_arbol(&raiz).err();
        let mut utf16 = vec![0xFF, 0xFE];
        utf16.extend(
            "---\nformato: 2\n"
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        );
        std::fs::write(raiz.join(RUTA), utf16)?;
        let ilegible = del_arbol(&raiz).err();
        assert_eq!(
            sin.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
            Some((Resultado::Rechazada, Some("sin-config")))
        );
        let i = ilegible.ok_or(std::io::ErrorKind::InvalidData)?;
        assert_eq!(i.linea(), format!("config error ruta={RUTA}"));
        let diag = i
            .diagnostico_en(crate::i18n::Idioma::Es)
            .unwrap_or_default();
        assert!(
            diag.starts_with(&format!("no se puede leer {RUTA}: ")),
            "{diag}"
        );
        assert!(!diag.contains("tc2 init"), "{diag}");
        Ok(())
    }
}
