//! Campos del frontmatter (ADR F1-9, punto 3) con esquema estricto (punto 5):
//! formato 2 ([`Tarea`], el que escribe la 2.0) y formato 1 ([`TareaV1`], el
//! de la 0.16, que se lee para migrarlo pero no se escribe).

use serde::Deserialize;
use serde::de::IgnoredAny;

use super::ErrorTarea;
use super::cuerpo::Cuerpo;
use super::yaml::{self, Partes};

/// Valores de `tipo` (los de la 0.16, que mandan en el flujo de ramas, F1-3).
pub const TIPOS: [&str; 5] = ["feature", "fix", "chore", "hotfix", "release"];
/// Valores de `complejidad` (los de la 0.16).
pub const COMPLEJIDADES: [&str; 5] = ["trivial", "simple", "media", "alta", "critica"];
/// Estado de una tarea dada de alta y sin empezar.
pub const PLANIFICADA: &str = "planificada";
/// Estado de una tarea en la fase de diseno (`plan`).
pub const EN_DISENO: &str = "en-diseno";
/// Estado de una tarea en la fase de implementacion (`start`).
pub const EN_CURSO: &str = "en-curso";
/// Estado de una tarea en la fase de rondas (`review`).
pub const EN_REVISION: &str = "en-revision";
/// Estado de una tarea cerrada con su trabajo integrado (`finish`).
pub const TERMINADA: &str = "terminada";
/// Estado de una tarea cerrada sin integrar (`descartar`).
pub const DESCARTADA: &str = "descartada";
/// Valores de `estado` del formato 2 (F1-9: gana `descartada`).
pub const ESTADOS: [&str; 6] = [
    PLANIFICADA,
    EN_DISENO,
    EN_CURSO,
    EN_REVISION,
    TERMINADA,
    DESCARTADA,
];
/// Valores de `estado` del formato 1 (0.16).
const ESTADOS_V1: [&str; 5] = [PLANIFICADA, EN_DISENO, EN_CURSO, EN_REVISION, TERMINADA];
/// Estados en los que una tarea esta abierta.
pub const ABIERTOS: [&str; 4] = [PLANIFICADA, EN_DISENO, EN_CURSO, EN_REVISION];
/// Estados en los que una tarea esta cerrada.
pub const CERRADOS: [&str; 2] = [TERMINADA, DESCARTADA];
/// Valores de la regla de seleccion de skill (0.16; el contenido es de F1-15).
pub const REGLAS: [&str; 3] = ["solape", "prioridad", "llm"];

/// Claves del formato 2 en el orden de la plantilla de F1-9 (punto 6).
pub(crate) const CLAVES: [&str; 21] = [
    "formato",
    "id",
    "titulo",
    "tipo",
    "sprint",
    "etiquetas",
    "complejidad",
    "carril",
    "estado",
    "motivo",
    "plan_aprobado",
    "rama",
    "asignado_a",
    "roles",
    "estimacion",
    "tokens_diseno",
    "tokens_implementacion",
    "tokens_revision",
    "creado",
    "actualizado",
    "dependencias",
];
/// Claves opcionales del formato 2: si faltan valen `null` y solo se
/// escriben con valor, despues de `dependencias` (adenda de TASK-029 a F1-9:
/// una tarea de antes se lee y se reescribe byte a byte igual).
/// `tokens_verificacion` y `tokens_operaciones_git` (F8-2) van aqui para no
/// romper la ida y vuelta de tareas anteriores a esa tarea; `legado`
/// (TASK-212a), lo que la 2.0 no usa de la tarea de la 0.16.
pub(crate) const OPCIONALES: [&str; 5] = [
    "lote",
    "base",
    "tokens_verificacion",
    "tokens_operaciones_git",
    LEGADO,
];

/// Clave del mapa con lo que la 2.0 no usa de una tarea de la 0.16 (ADR
/// F1-12, adenda TASK-211): cada clave con su texto crudo.
pub(crate) const LEGADO: &str = "legado";

/// Prefijo de la rama de un lote (ADR F1-3, prefijo reservado; F1-16).
pub const PREFIJO_LOTE: &str = "lote/";

/// Prefijo de la rama de un hotfix (ADR F1-3): sale del ultimo tag de
/// `main` y vuelve a `main` (F7-3).
pub const PREFIJO_HOTFIX: &str = "hotfix/";

/// `lote/<nombre>` con un nombre de letras minusculas ASCII, cifras, `-`,
/// `_` o `.`, que empieza por letra o cifra y no pasa de 64 caracteres: la
/// rama de un lote (F4-7). Es lo unico que admite la clave `base:`. Lo que
/// `git check-ref-format` rechaza con esos caracteres (`..`, acabar en `.`
/// o en `.lock`) se rechaza aqui, antes de escribir el diario.
pub fn rama_de_lote_valida(rama: &str) -> bool {
    rama.strip_prefix(PREFIJO_LOTE).is_some_and(|n| {
        n.len() <= 64
            && n.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
            && n.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_.".contains(c))
            && !n.contains("..")
            && !n.ends_with('.')
            && !n.ends_with(".lock")
    })
}

/// La rama base de una tarea (ADR F1-3; F4-7): la de su clave `base:` si la
/// tiene (la rama de su lote) y, si no, por el prefijo de su rama: `main`
/// para `hotfix/` y `develop` para el resto. El sitio unico de la base: lo
/// usan `start`, `review`, `auto`, el solape y `actualizar-rama`.
pub fn base_de<'a>(base: Option<&'a str>, rama: &str) -> &'a str {
    match base {
        Some(b) => b,
        None if rama.starts_with(PREFIJO_HOTFIX) => "main",
        None => "develop",
    }
}

// Sin `zonas` (F1-17) ni `hito` (F1-18): se conservan como claves
// desconocidas.

/// Claves del formato 1 (`TASK_FIELD_ORDER` del plugin 0.16.1).
pub(crate) const CLAVES_V1: [&str; 22] = [
    "id",
    "titulo",
    "tipo",
    "sprint",
    "etiquetas",
    "complejidad",
    "modelo_sugerido",
    "estado",
    "plan_aprobado",
    "rama",
    "asignado_a",
    "agente_revisor",
    "skills_recomendados",
    "regla_seleccion_skill",
    "ultimo_commit_revisado",
    "revision_codex",
    "tokens_diseno",
    "tokens_implementacion",
    "tokens_revision",
    "creado",
    "actualizado",
    "dependencias",
];

/// Si `titulo` vale: no vacio y sin saltos de linea ni caracteres de control
/// (tampoco los separadores U+2028 y U+2029, que YAML 1.1 lee como salto).
pub fn titulo_valido(titulo: &str) -> bool {
    !titulo.trim().is_empty() && texto_valido(titulo)
}

/// Sin caracteres de control ni separadores de linea.
fn texto_valido(texto: &str) -> bool {
    !texto
        .chars()
        .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
}

/// `TASK-NNN` (al menos tres cifras) o `TASK-NNNa` (parte de un troceo).
pub fn id_valido(id: &str) -> bool {
    let Some(resto) = id.strip_prefix("TASK-") else {
        return false;
    };
    let resto = resto
        .strip_suffix(|c: char| c.is_ascii_lowercase())
        .unwrap_or(resto);
    resto.len() >= 3 && resto.bytes().all(|b| b.is_ascii_digit())
}

/// El `[id]` de una orden que empieza por el ID de la tarea y el resto de
/// sus argumentos; el `Err` es el motivo de uso (`sin-id` o `id-invalido`)
/// (TASK-181: lo comparten review, auto, start, finish y las de ciclo).
pub fn id_primero(args: &[String]) -> Result<(&str, &[String]), &'static str> {
    match args {
        [] => Err("sin-id"),
        [id, ..] if !id_valido(id) => Err("id-invalido"),
        [id, resto @ ..] => Ok((id, resto)),
    }
}

/// Como [`id_primero`] para una orden que solo recibe el ID: con mas
/// argumentos, `argumentos-de-mas` antes de mirar el ID (IMP-1 de la ronda
/// 1 de TASK-181: es el motivo que daban esas ordenes).
pub fn id_unico(args: &[String]) -> Result<&str, &'static str> {
    if args.len() > 1 {
        return Err("argumentos-de-mas");
    }
    id_primero(args).map(|(id, _)| id)
}

/// El ID de la carpeta de tarea `carpeta`, con el prefijo `TASK-` comparado
/// sin mayusculas (una `task-013/` puesta a mano es la `TASK-013`) y el resto
/// segun [`id_valido`]. `None` si no es una carpeta de tarea.
pub fn id_de_carpeta(carpeta: &str) -> Option<String> {
    const PREFIJO: &str = "TASK-";
    let prefijo = carpeta.get(..PREFIJO.len())?;
    let id = format!("{PREFIJO}{}", carpeta.get(PREFIJO.len()..)?);
    (prefijo.eq_ignore_ascii_case(PREFIJO) && id_valido(&id)).then_some(id)
}

/// `AAAA-MM-DD` con cifras.
fn fecha_valida(f: &str) -> bool {
    let b = f.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            _ => c.is_ascii_digit(),
        })
}

/// Texto libre de un `asignado_a` de la 0.16 que no se ha convertido a una
/// persona de la plataforma. Solo lo construye el lector: la 2.0 nunca
/// asigna un texto, y al reescribir una tarea lo conserva tal cual hasta que
/// `reasignar` (F3-10) lo resuelva.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heredado(String);

impl Heredado {
    /// El texto tal como se leyo.
    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Quien lleva la tarea (F2-13): la cuenta de la plataforma por su `id`
/// numerico, con el `login` al lado para ensenarlo, o el texto heredado de la
/// 0.16.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asignado {
    /// Cuenta de la plataforma. Se compara por `id`; `login` es una copia
    /// para mostrar que refresca la lista de personas.
    Persona {
        /// Id numerico de la cuenta.
        id: u64,
        /// Login de la cuenta.
        login: String,
    },
    /// Texto libre de la 0.16 (solo lo crea el lector).
    Heredado(Heredado),
}

impl Asignado {
    /// Cuenta `id` con `login`; `None` si el id es 0 o el login esta vacio o
    /// lleva espacios o caracteres de control.
    pub fn persona(id: u64, login: &str) -> Option<Self> {
        (id > 0 && login_valido(login)).then(|| Self::Persona {
            id,
            login: login.to_owned(),
        })
    }

    /// Id de la cuenta, si es una persona.
    pub fn id(&self) -> Option<u64> {
        match self {
            Self::Persona { id, .. } => Some(*id),
            Self::Heredado(_) => None,
        }
    }

    /// Login de la cuenta, si es una persona.
    pub fn login(&self) -> Option<&str> {
        match self {
            Self::Persona { login, .. } => Some(login),
            Self::Heredado(_) => None,
        }
    }

    /// Texto heredado de la 0.16, si lo es.
    pub fn heredado(&self) -> Option<&str> {
        match self {
            Self::Persona { .. } => None,
            Self::Heredado(h) => Some(h.texto()),
        }
    }

    /// «Ya la lleva»: la cuenta `id` es la asignada. Compara solo el `id`: el
    /// mismo login con otro id es otra persona y un login renombrado con el
    /// mismo id es la misma. Un texto heredado no lo lleva nadie.
    pub fn la_lleva(&self, id: u64) -> bool {
        self.id() == Some(id)
    }

    /// Si `otro` es la misma persona (mismo `id`).
    pub fn misma_persona(&self, otro: &Self) -> bool {
        otro.id().is_some_and(|id| self.la_lleva(id))
    }

    /// Lo que se escribe en el frontmatter.
    fn yaml(&self) -> String {
        match self {
            Self::Persona { id, login } => {
                format!("{{id: {id}, login: {}}}", yaml::cadena(login))
            }
            Self::Heredado(h) => yaml::cadena(h.texto()),
        }
    }
}

/// Longitud maxima de un login, en caracteres (GitLab admite 255; GitHub,
/// 39).
pub const LOGIN_MAX: usize = 255;

/// Login de una cuenta: no vacio, de [`LOGIN_MAX`] caracteres como mucho, sin
/// espacios ni caracteres de control.
pub fn login_valido(login: &str) -> bool {
    !login.is_empty()
        && login.chars().count() <= LOGIN_MAX
        && texto_valido(login)
        && !login.chars().any(char::is_whitespace)
}

/// `asignado_a` del formato 2: `null`, `{id, login}` o un texto heredado.
fn asignado(v: Option<serde_json::Value>) -> Result<Option<Asignado>, ErrorTarea> {
    use serde_json::Value;
    const CLAVE: &str = "asignado_a";
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if !s.trim().is_empty() => {
            Ok(Some(Asignado::Heredado(Heredado(texto(CLAVE, s)?))))
        }
        Some(Value::Object(m)) => {
            if let Some(k) = m.keys().find(|k| *k != "id" && *k != "login") {
                return Err(ErrorTarea::en(
                    CLAVE,
                    format!("clave «{k}» desconocida (se espera {{id, login}})"),
                ));
            }
            let id = m.get("id").and_then(Value::as_u64);
            let login = m.get("login").and_then(Value::as_str);
            match (id, login) {
                (Some(id), Some(login)) => Asignado::persona(id, login).ok_or_else(|| {
                    ErrorTarea::en(
                        CLAVE,
                        "`id` tiene que ser mayor que 0 y `login` sin espacios ni caracteres de control",
                    )
                }),
                _ => Err(ErrorTarea::en(
                    CLAVE,
                    "se espera {id: <entero sin comillas>, login: \"<login>\"}",
                )),
            }
            .map(Some)
        }
        Some(_) => Err(ErrorTarea::en(
            CLAVE,
            "se espera null, {id, login} o el texto de la 0.16",
        )),
    }
}

/// Un rol de `roles` (diseno, implementacion o revision). `agente` y
/// `ronda` son solo de revision: en diseno e implementacion se rechazan al
/// leer y no se escriben.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rol {
    /// Agente que revisa (solo revision).
    pub agente: Option<String>,
    /// Modelo del rol (contenido de F1-15).
    pub modelo: Option<String>,
    /// Skills del rol.
    pub skills: Vec<String>,
    /// Regla que eligio la skill (vocabulario de la 0.16).
    pub regla: Option<String>,
    /// Agentes elegidos (F1-15 decision 10; F4-6).
    #[serde(default)]
    pub agentes: Vec<String>,
    /// Ids de las filas de las tablas de F1-15 que se aplicaron.
    #[serde(default)]
    pub reglas: Vec<String>,
    /// Senales de dominio (`<dominio>:<senal>:<valor>`); en diseno son las
    /// congeladas con el plan aprobado.
    #[serde(default)]
    pub senales: Vec<String>,
    /// Avisos de la seleccion.
    #[serde(default)]
    pub avisos: Vec<String>,
    /// Huella del inventario con el que se calculo.
    pub inventario: Option<String>,
    /// Huella del catalogo con el que se calculo.
    pub catalogo: Option<String>,
    /// Ronda de revision en la que se calculo (solo revision).
    pub ronda: Option<u32>,
}

/// El mapa `roles` (RR-17). Un campo que no conoce el modelo se rechaza: al
/// reescribirlo se perderia.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roles {
    /// Diseno.
    pub diseno: Rol,
    /// Implementacion.
    pub implementacion: Rol,
    /// Revision.
    pub revision: Rol,
}

/// Tarea en formato 2 (F1-9, punto 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tarea {
    pub id: String,
    pub titulo: String,
    pub tipo: String,
    pub sprint: u32,
    pub etiquetas: Vec<String>,
    pub complejidad: Option<String>,
    pub carril: Option<String>,
    pub estado: String,
    pub motivo: Option<String>,
    pub plan_aprobado: bool,
    pub rama: Option<String>,
    pub asignado_a: Option<Asignado>,
    pub roles: Roles,
    /// Entrada `estimacion:` cruda (su forma la fija F1-17); `None` es `null`.
    /// Privada: solo llega de una lectura, que la ha validado como YAML, o de
    /// [`Tarea::poner_estimacion`].
    estimacion: Option<String>,
    pub tokens_diseno: Option<u64>,
    pub tokens_implementacion: Option<u64>,
    pub tokens_revision: Option<u64>,
    /// Tokens de la fase verificacion (F8-2); opcional.
    pub tokens_verificacion: Option<u64>,
    /// Bytes de salida de operaciones Git (F8-2 / D3a cifra 2); opcional.
    pub tokens_operaciones_git: Option<u64>,
    pub creado: String,
    pub actualizado: String,
    pub dependencias: Vec<String>,
    /// `lote/clave` de la tarea importada que la creo (F3-2, D1 de TASK-029):
    /// por ella un import repetido la reconoce. Opcional.
    pub lote: Option<String>,
    /// `lote/<nombre>` de la tarea que va en un lote (F4-7): su rama sale de
    /// ahi y su PR va contra ahi. La escribe `tc2 lote`; sin ella, la base
    /// sale del prefijo de la rama ([`base_de`]). Opcional.
    pub base: Option<String>,
    /// El mapa `legado:` (TASK-212a): lo que la 2.0 no usa de la tarea de
    /// la 0.16, cada clave con su texto crudo de primer nivel, en su orden.
    /// Privado: solo llega de una lectura, que lo ha validado, o de
    /// [`Tarea::desde_v1`].
    legado: Vec<(String, String)>,
    /// Claves desconocidas con su texto crudo, en su orden (F1-9 D4a: se
    /// conservan en la ida y vuelta; `doctor` avisa). Privadas: solo llegan
    /// de una lectura, que las ha validado y comprobado sin duplicadas.
    desconocidas: Vec<(String, String)>,
}

impl Tarea {
    /// Los cinco valores de [`crate::metricas::FASES_TOKENS`] en ese orden.
    pub fn tokens_por_fase(&self) -> [Option<u64>; 5] {
        [
            self.tokens_diseno,
            self.tokens_implementacion,
            self.tokens_revision,
            self.tokens_verificacion,
            self.tokens_operaciones_git,
        ]
    }
}

#[derive(Deserialize)]
struct CrudoV2 {
    formato: Option<u32>,
    id: Option<String>,
    titulo: Option<String>,
    tipo: Option<String>,
    sprint: Option<u32>,
    etiquetas: Option<Vec<String>>,
    complejidad: Option<String>,
    carril: Option<String>,
    estado: Option<String>,
    motivo: Option<String>,
    plan_aprobado: Option<bool>,
    rama: Option<String>,
    asignado_a: Option<serde_json::Value>,
    roles: Option<Roles>,
    estimacion: Option<IgnoredAny>,
    tokens_diseno: Option<u64>,
    tokens_implementacion: Option<u64>,
    tokens_revision: Option<u64>,
    tokens_verificacion: Option<u64>,
    tokens_operaciones_git: Option<u64>,
    creado: Option<String>,
    actualizado: Option<String>,
    dependencias: Option<Vec<String>>,
    lote: Option<String>,
    base: Option<String>,
    /// Para ver sus claves: los valores van crudos ([`yaml::desanidar`]).
    legado: Option<serde_json::Value>,
}

/// Valor obligatorio (presente y no `null`).
fn exigir<T>(clave: &str, v: Option<T>) -> Result<T, ErrorTarea> {
    v.ok_or_else(|| ErrorTarea::en(clave, "falta o es null"))
}

/// Texto sin caracteres de control.
fn texto(clave: &str, s: String) -> Result<String, ErrorTarea> {
    if texto_valido(&s) {
        Ok(s)
    } else {
        Err(ErrorTarea::en(clave, "lleva caracteres de control"))
    }
}

fn texto_opcional(clave: &str, s: Option<String>) -> Result<Option<String>, ErrorTarea> {
    s.map(|s| texto(clave, s)).transpose()
}

fn textos(clave: &str, v: Vec<String>) -> Result<Vec<String>, ErrorTarea> {
    v.into_iter().map(|s| texto(clave, s)).collect()
}

/// Valor de una lista cerrada.
fn uno_de(clave: &str, s: String, permitidos: &[&str]) -> Result<String, ErrorTarea> {
    if permitidos.contains(&s.as_str()) {
        Ok(s)
    } else {
        Err(ErrorTarea::en(
            clave,
            format!("«{s}» no es uno de: {}", permitidos.join(", ")),
        ))
    }
}

fn uno_de_opcional(
    clave: &str,
    s: Option<String>,
    permitidos: &[&str],
) -> Result<Option<String>, ErrorTarea> {
    s.map(|s| uno_de(clave, s, permitidos)).transpose()
}

fn id(clave: &str, s: String) -> Result<String, ErrorTarea> {
    if id_valido(&s) {
        Ok(s)
    } else {
        Err(ErrorTarea::en(clave, format!("«{s}» no es un ID TASK-NNN")))
    }
}

/// `lote`: `<lote>/<clave>`, sin caracteres de control, o ausente/`null`.
fn lote(s: Option<String>) -> Result<Option<String>, ErrorTarea> {
    match s {
        None => Ok(None),
        Some(s)
            if texto_valido(&s)
                && s.split_once('/')
                    .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty()) =>
        {
            Ok(Some(s))
        }
        Some(s) => Err(ErrorTarea::en(
            "lote",
            format!("«{s}» no es <lote>/<clave>"),
        )),
    }
}

/// `base`: `lote/<nombre>` ([`rama_de_lote_valida`]), o ausente/`null`.
fn base(s: Option<String>) -> Result<Option<String>, ErrorTarea> {
    match s {
        None => Ok(None),
        Some(s) if rama_de_lote_valida(&s) => Ok(Some(s)),
        Some(s) => Err(ErrorTarea::en("base", format!("«{s}» no es lote/<nombre>"))),
    }
}

fn fecha(clave: &str, s: String) -> Result<String, ErrorTarea> {
    if fecha_valida(&s) {
        Ok(s)
    } else {
        Err(ErrorTarea::en(
            clave,
            format!("«{s}» no es una fecha AAAA-MM-DD"),
        ))
    }
}

/// `roles.<rol>` validado; `revision` dice si admite `agente` y `ronda`.
fn rol(clave: &str, r: Rol, revision: bool) -> Result<Rol, ErrorTarea> {
    for (k, hay) in [("agente", r.agente.is_some()), ("ronda", r.ronda.is_some())] {
        if hay && !revision {
            return Err(ErrorTarea::en(clave, format!("clave «{k}» desconocida")));
        }
    }
    Ok(Rol {
        agente: texto_opcional(clave, r.agente)?,
        modelo: texto_opcional(clave, r.modelo)?,
        skills: textos(clave, r.skills)?,
        regla: uno_de_opcional(clave, r.regla, &REGLAS)?,
        agentes: textos(clave, r.agentes)?,
        reglas: textos(clave, r.reglas)?,
        senales: textos(clave, r.senales)?,
        avisos: textos(clave, r.avisos)?,
        inventario: texto_opcional(clave, r.inventario)?,
        catalogo: texto_opcional(clave, r.catalogo)?,
        ronda: r.ronda,
    })
}

/// Las claves ampliadas de F4-6, solo las que tienen valor (una tarea de
/// antes se reescribe byte a byte igual).
fn ampliado(r: &Rol) -> String {
    let mut s = String::new();
    for (k, v) in [
        ("agentes", &r.agentes),
        ("reglas", &r.reglas),
        ("senales", &r.senales),
        ("avisos", &r.avisos),
    ] {
        if !v.is_empty() {
            s.push_str(&format!(", {k}: {}", yaml::lista(v)));
        }
    }
    for (k, v) in [("inventario", &r.inventario), ("catalogo", &r.catalogo)] {
        if let Some(v) = v {
            s.push_str(&format!(", {k}: {}", yaml::cadena(v)));
        }
    }
    s
}

/// Claves que faltan de `claves` en `partes` (todas son obligatorias).
fn faltan(partes: &Partes<'_>, claves: &[&str]) -> Result<(), ErrorTarea> {
    match claves.iter().find(|c| !partes.tiene(c)) {
        Some(c) => Err(ErrorTarea::en(c, "falta")),
        None => Ok(()),
    }
}

/// El mapa `legado:` de `partes`, con `decodificado` lo que vio el parser
/// YAML: el separador ([`yaml::desanidar`]) y el parser tienen que ver las
/// mismas claves.
fn legado(
    partes: &Partes<'_>,
    decodificado: Option<serde_json::Value>,
) -> Result<Vec<(String, String)>, ErrorTarea> {
    let Some(e) = partes.entradas.iter().find(|e| e.clave == LEGADO) else {
        return Ok(Vec::new());
    };
    let entradas = yaml::desanidar(LEGADO, &e.crudo)?;
    let mut vistas: Vec<&String> = entradas.iter().map(|(k, _)| k).collect();
    vistas.sort();
    let parser = match &decodificado {
        Some(serde_json::Value::Object(m)) => {
            let mut k: Vec<&String> = m.keys().collect();
            k.sort();
            Some(k)
        }
        _ => None,
    };
    if parser != Some(vistas) {
        return Err(ErrorTarea::en(LEGADO, yaml::FORMA_ANIDADA));
    }
    Ok(entradas)
}

/// Entradas de `partes` cuya clave no esta en `claves`.
fn desconocidas(partes: &Partes<'_>, claves: &[&str]) -> Vec<(String, String)> {
    partes
        .entradas
        .iter()
        .filter(|e| !claves.contains(&e.clave.as_str()))
        .map(|e| (e.clave.clone(), e.crudo.clone()))
        .collect()
}

impl Tarea {
    /// Tarea recien creada con los valores de la plantilla de F1-9.
    pub fn nueva(id: &str, titulo: &str, fecha: &str) -> Self {
        Self {
            id: id.to_owned(),
            titulo: titulo.to_owned(),
            tipo: "feature".to_owned(),
            sprint: 0,
            etiquetas: Vec::new(),
            complejidad: None,
            carril: None,
            estado: PLANIFICADA.to_owned(),
            motivo: None,
            plan_aprobado: false,
            // La pone el alta (F2-4b) derivada del ID y del titulo.
            rama: None,
            asignado_a: None,
            roles: Roles {
                diseno: Rol::default(),
                implementacion: Rol {
                    modelo: Some("sonnet".to_owned()),
                    ..Rol::default()
                },
                revision: Rol {
                    agente: Some("general-purpose".to_owned()),
                    ..Rol::default()
                },
            },
            estimacion: None,
            tokens_diseno: None,
            tokens_implementacion: None,
            tokens_revision: None,
            tokens_verificacion: None,
            tokens_operaciones_git: None,
            creado: fecha.to_owned(),
            actualizado: fecha.to_owned(),
            dependencias: Vec::new(),
            lote: None,
            base: None,
            legado: Vec::new(),
            desconocidas: Vec::new(),
        }
    }

    /// La tarea de la 0.16 `v1` en formato 2 (ADR F1-12 decision 2, F9-2):
    /// `modelo_sugerido`, `skills_recomendados` y `regla_seleccion_skill` van
    /// a `roles.implementacion` y `agente_revisor` a `roles.revision.agente`;
    /// `carril` y `estimacion` quedan a `null`. `legado` son las entradas de
    /// `v1` que la 2.0 no usa, crudas: las decide el catalogo de la
    /// migracion (`migrar::legado::de_v1`, adenda TASK-211 de F1-12), y no
    /// queda ninguna clave desconocida. `estado` es el de la carpeta y
    /// `motivo`, el de `## Descartada` de una archivada.
    pub fn desde_v1(
        v1: &TareaV1,
        estado: &str,
        motivo: Option<String>,
        legado: Vec<(String, String)>,
    ) -> Self {
        Self {
            id: v1.id.clone(),
            titulo: v1.titulo.clone(),
            tipo: v1.tipo.clone(),
            sprint: v1.sprint,
            etiquetas: v1.etiquetas.clone(),
            complejidad: v1.complejidad.clone(),
            carril: None,
            estado: estado.to_owned(),
            motivo,
            plan_aprobado: v1.plan_aprobado,
            rama: Some(v1.rama.clone()),
            asignado_a: v1.asignado_a.clone(),
            roles: Roles {
                diseno: Rol::default(),
                implementacion: Rol {
                    modelo: Some(v1.modelo_sugerido.clone()),
                    skills: v1.skills_recomendados.clone(),
                    regla: v1.regla_seleccion_skill.clone(),
                    ..Rol::default()
                },
                revision: Rol {
                    agente: Some(v1.agente_revisor.clone()),
                    ..Rol::default()
                },
            },
            estimacion: None,
            tokens_diseno: v1.tokens_diseno,
            tokens_implementacion: v1.tokens_implementacion,
            tokens_revision: v1.tokens_revision,
            tokens_verificacion: None,
            tokens_operaciones_git: None,
            creado: v1.creado.clone(),
            actualizado: v1.actualizado.clone(),
            dependencias: v1.dependencias.clone(),
            lote: None,
            base: None,
            legado,
            desconocidas: Vec::new(),
        }
    }

    /// La rama base de la tarea con la rama `rama` ([`base_de`]).
    pub fn base_en<'a>(&'a self, rama: &str) -> &'a str {
        base_de(self.base.as_deref(), rama)
    }

    /// Claves desconocidas conservadas (para el aviso de `doctor`).
    pub fn claves_desconocidas(&self) -> &[(String, String)] {
        &self.desconocidas
    }

    /// El mapa `legado:`: cada clave con su texto crudo de primer nivel
    /// (`clave: valor\n`, sin la sangria del mapa).
    pub fn legado(&self) -> &[(String, String)] {
        &self.legado
    }

    /// Anade a `legado:` las entradas de `entradas` (crudas, como las de
    /// [`Tarea::desde_v1`]) cuya clave aun no tiene, detras de las suyas y en
    /// su orden; las que ya tiene no se tocan, aunque su valor sea otro
    /// (TASK-212d, decision de Carlos). Devuelve las claves anadidas.
    pub fn anadir_legado(&mut self, entradas: &[(String, String)]) -> Vec<String> {
        let mut anadidas = Vec::new();
        for (k, crudo) in entradas {
            if !self.legado.iter().any(|(ya, _)| ya == k) {
                self.legado.push((k.clone(), crudo.clone()));
                anadidas.push(k.clone());
            }
        }
        anadidas
    }

    /// Entrada `estimacion:` cruda tal como se leyo; `None` si es `null`.
    pub fn estimacion(&self) -> Option<&str> {
        self.estimacion.as_deref()
    }

    /// Pone la estimacion con la forma del punto 7 de F1-17 (F3-13): el
    /// unico camino de escritura del campo. Lo escrito se vuelve a leer igual
    /// (`estimacion` en bloque, YAML valido).
    pub fn poner_estimacion(&mut self, e: &crate::estimacion::Estimacion) {
        self.estimacion = Some(e.yaml());
    }

    /// Lee el frontmatter de formato 2 con el esquema estricto.
    pub(crate) fn leer(partes: &Partes<'_>) -> Result<Self, ErrorTarea> {
        faltan(partes, &CLAVES)?;
        canonicos(
            partes,
            &[
                ("formato", Canon::Entero),
                ("sprint", Canon::Entero),
                ("plan_aprobado", Canon::Bool),
                ("tokens_diseno", Canon::EnteroONull),
                ("tokens_implementacion", Canon::EnteroONull),
                ("tokens_revision", Canon::EnteroONull),
                ("tokens_verificacion", Canon::EnteroONull),
                ("tokens_operaciones_git", Canon::EnteroONull),
            ],
        )?;
        let c: CrudoV2 = yaml::decodificar(&partes.yaml())?;
        let formato = exigir("formato", c.formato)?;
        if formato != 2 {
            return Err(ErrorTarea::en(
                "formato",
                format!(
                    "formato {formato} no soportado (se lee el 2, o sin `formato` el 1 de la 0.16)"
                ),
            ));
        }
        let titulo = exigir("titulo", c.titulo)?;
        if !titulo_valido(&titulo) {
            return Err(ErrorTarea::en(
                "titulo",
                "vacio o con caracteres de control",
            ));
        }
        let estado = uno_de("estado", exigir("estado", c.estado)?, &ESTADOS)?;
        let motivo = texto_opcional("motivo", c.motivo)?;
        if estado == DESCARTADA && motivo.as_deref().is_none_or(|m| m.trim().is_empty()) {
            return Err(ErrorTarea::en(
                "motivo",
                "obligatorio con `estado: descartada`",
            ));
        }
        let roles = exigir("roles", c.roles)?;
        let estimacion = c.estimacion.and_then(|_| {
            partes
                .entradas
                .iter()
                .find(|e| e.clave == "estimacion")
                .map(|e| e.crudo.clone())
        });
        Ok(Self {
            id: id("id", exigir("id", c.id)?)?,
            titulo,
            tipo: uno_de("tipo", exigir("tipo", c.tipo)?, &TIPOS)?,
            sprint: exigir("sprint", c.sprint)?,
            etiquetas: textos("etiquetas", exigir("etiquetas", c.etiquetas)?)?,
            complejidad: uno_de_opcional("complejidad", c.complejidad, &COMPLEJIDADES)?,
            carril: texto_opcional("carril", c.carril)?,
            estado,
            motivo,
            plan_aprobado: exigir("plan_aprobado", c.plan_aprobado)?,
            rama: texto_opcional("rama", c.rama)?,
            asignado_a: asignado(c.asignado_a)?,
            roles: Roles {
                diseno: rol("roles.diseno", roles.diseno, false)?,
                implementacion: rol("roles.implementacion", roles.implementacion, false)?,
                revision: rol("roles.revision", roles.revision, true)?,
            },
            estimacion,
            tokens_diseno: c.tokens_diseno,
            tokens_implementacion: c.tokens_implementacion,
            tokens_revision: c.tokens_revision,
            tokens_verificacion: c.tokens_verificacion,
            tokens_operaciones_git: c.tokens_operaciones_git,
            creado: fecha("creado", exigir("creado", c.creado)?)?,
            actualizado: fecha("actualizado", exigir("actualizado", c.actualizado)?)?,
            dependencias: exigir("dependencias", c.dependencias)?
                .into_iter()
                .map(|d| id("dependencias", d))
                .collect::<Result<_, _>>()?,
            lote: lote(c.lote)?,
            base: base(c.base)?,
            legado: legado(partes, c.legado)?,
            desconocidas: desconocidas(partes, &[&CLAVES[..], &OPCIONALES[..]].concat()),
        })
    }

    /// Frontmatter en la forma fija de F1-9 seguido de `cuerpo`. Las claves
    /// desconocidas van al final, en su orden y con su texto original.
    /// No valida: un texto con caracteres de control sale escapado (YAML
    /// valido) pero [`super::leer`] lo rechaza. Lo que no conserva: los
    /// comentarios del frontmatter, el BOM y los `\r\n` del frontmatter (sale
    /// con `\n`; el cuerpo, byte a byte como se leyo).
    pub fn escribir(&self, cuerpo: &Cuerpo) -> String {
        let r = &self.roles;
        // Revision lleva `agente` delante; `ronda` solo sale con valor.
        let rol = |x: &Rol, revision: bool| {
            let agente = if revision {
                format!("agente: {}, ", yaml::opcional(x.agente.as_deref()))
            } else {
                String::new()
            };
            let ronda = x.ronda.map(|n| format!(", ronda: {n}")).unwrap_or_default();
            format!(
                "{{{agente}modelo: {}, skills: {}, regla: {}{}{ronda}}}",
                yaml::opcional(x.modelo.as_deref()),
                yaml::lista(&x.skills),
                yaml::opcional(x.regla.as_deref()),
                ampliado(x)
            )
        };
        // Una linea `clave: valor` del frontmatter.
        fn linea(s: &mut String, clave: &str, valor: &str) {
            s.push_str(clave);
            s.push_str(": ");
            s.push_str(valor);
            s.push('\n');
        }
        let mut s = String::from("---\nformato: 2\n");
        linea(&mut s, "id", &yaml::cadena(&self.id));
        linea(&mut s, "titulo", &yaml::cadena(&self.titulo));
        linea(&mut s, "tipo", &yaml::cadena(&self.tipo));
        linea(&mut s, "sprint", &self.sprint.to_string());
        linea(&mut s, "etiquetas", &yaml::lista(&self.etiquetas));
        linea(
            &mut s,
            "complejidad",
            &yaml::opcional(self.complejidad.as_deref()),
        );
        linea(&mut s, "carril", &yaml::opcional(self.carril.as_deref()));
        linea(&mut s, "estado", &yaml::cadena(&self.estado));
        linea(&mut s, "motivo", &yaml::opcional(self.motivo.as_deref()));
        linea(&mut s, "plan_aprobado", &self.plan_aprobado.to_string());
        linea(&mut s, "rama", &yaml::opcional(self.rama.as_deref()));
        linea(
            &mut s,
            "asignado_a",
            &self
                .asignado_a
                .as_ref()
                .map_or_else(|| "null".to_owned(), Asignado::yaml),
        );
        let roles = format!(
            "\n  diseno: {}\n  implementacion: {}\n  revision: {}",
            rol(&r.diseno, false),
            rol(&r.implementacion, false),
            rol(&r.revision, true)
        );
        s.push_str("roles:");
        s.push_str(&roles);
        s.push('\n');
        match &self.estimacion {
            Some(crudo) => s.push_str(crudo),
            None => s.push_str("estimacion: null\n"),
        }
        linea(&mut s, "tokens_diseno", &yaml::numero(self.tokens_diseno));
        linea(
            &mut s,
            "tokens_implementacion",
            &yaml::numero(self.tokens_implementacion),
        );
        linea(
            &mut s,
            "tokens_revision",
            &yaml::numero(self.tokens_revision),
        );
        if self.tokens_verificacion.is_some() {
            linea(
                &mut s,
                "tokens_verificacion",
                &yaml::numero(self.tokens_verificacion),
            );
        }
        if self.tokens_operaciones_git.is_some() {
            linea(
                &mut s,
                "tokens_operaciones_git",
                &yaml::numero(self.tokens_operaciones_git),
            );
        }
        linea(&mut s, "creado", &yaml::cadena(&self.creado));
        linea(&mut s, "actualizado", &yaml::cadena(&self.actualizado));
        linea(&mut s, "dependencias", &yaml::lista(&self.dependencias));
        if let Some(l) = &self.lote {
            linea(&mut s, "lote", &yaml::cadena(l));
        }
        if let Some(b) = &self.base {
            linea(&mut s, "base", &yaml::cadena(b));
        }
        if !self.legado.is_empty() {
            s.push_str(&yaml::anidar(LEGADO, &self.legado));
        }
        for (_, crudo) in &self.desconocidas {
            s.push_str(crudo);
        }
        s.push_str("---\n");
        s.push_str(&cuerpo.escribir());
        s
    }
}

/// Tarea en formato 1, el de la 0.16 (los 22 campos de `TASK_FIELD_ORDER`).
/// Se lee para migrarla (F1-12); no se escribe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TareaV1 {
    pub id: String,
    pub titulo: String,
    pub tipo: String,
    pub sprint: u32,
    pub etiquetas: Vec<String>,
    pub complejidad: Option<String>,
    pub modelo_sugerido: String,
    pub estado: String,
    pub plan_aprobado: bool,
    pub rama: String,
    /// El texto libre de la 0.16, siempre [`Asignado::Heredado`].
    pub asignado_a: Option<Asignado>,
    pub agente_revisor: String,
    pub skills_recomendados: Vec<String>,
    pub regla_seleccion_skill: Option<String>,
    pub ultimo_commit_revisado: Option<String>,
    pub revision_codex: bool,
    pub tokens_diseno: Option<u64>,
    pub tokens_implementacion: Option<u64>,
    pub tokens_revision: Option<u64>,
    pub creado: String,
    pub actualizado: String,
    pub dependencias: Vec<String>,
    /// Todas las entradas del frontmatter con su texto crudo, en su orden:
    /// de aqui sale el legado de la tarea de formato 2 (TASK-212a).
    pub entradas: Vec<(String, String)>,
}

impl TareaV1 {
    /// Las entradas cuya clave no es de la 0.16 ([`CLAVES_V1`]).
    pub fn desconocidas(&self) -> Vec<&(String, String)> {
        self.entradas
            .iter()
            .filter(|(k, _)| !CLAVES_V1.contains(&k.as_str()))
            .collect()
    }
}

#[derive(Deserialize)]
struct CrudoV1 {
    id: Option<String>,
    titulo: Option<String>,
    tipo: Option<String>,
    sprint: Option<u32>,
    etiquetas: Option<Vec<String>>,
    complejidad: Option<String>,
    modelo_sugerido: Option<String>,
    estado: Option<String>,
    plan_aprobado: Option<bool>,
    rama: Option<String>,
    asignado_a: Option<String>,
    agente_revisor: Option<String>,
    skills_recomendados: Option<Vec<String>>,
    regla_seleccion_skill: Option<String>,
    ultimo_commit_revisado: Option<String>,
    revision_codex: Option<bool>,
    tokens_diseno: Option<u64>,
    tokens_implementacion: Option<u64>,
    tokens_revision: Option<u64>,
    creado: Option<String>,
    actualizado: Option<String>,
    dependencias: Option<Vec<String>>,
}

/// La 0.16 escapa `"` pero no `\` (H11): un `\` que no va seguido de `"`
/// lo leeria mal un parser estandar (`C:\ruta` daria un retorno de carro).
/// Mejor un error claro que un valor cambiado en silencio.
/// Solo mira dentro de cadenas entre comillas dobles: en una cadena plana,
/// de comilla simple o en un comentario la barra es literal tambien para un
/// parser estandar.
fn escape_ambiguo(partes: &Partes<'_>) -> Result<(), ErrorTarea> {
    for e in partes
        .entradas
        .iter()
        .filter(|e| CLAVES_V1.contains(&e.clave.as_str()))
    {
        let mut cs = e.crudo.chars().peekable();
        let mut dobles = false;
        while let Some(c) = cs.next() {
            match (dobles, c) {
                (true, '\\') if cs.next_if_eq(&'"').is_none() => {
                    return Err(ErrorTarea::en(
                        &e.clave,
                        "lleva `\\` con el escape de la 0.16, que un parser YAML estandar lee distinto (H11)",
                    ));
                }
                (true, '"') | (false, '"') => dobles = !dobles,
                (false, '\'') => {
                    // Comilla simple: hasta la siguiente (`''` es una comilla).
                    while cs.next().is_some_and(|c| c != '\'') {}
                }
                (false, '#') => {
                    // Comentario: hasta el final de la linea.
                    while cs.next().is_some_and(|c| c != '\n') {}
                }
                _ => {}
            }
        }
    }
    Ok(())
}

/// Grafia que se exige al texto crudo de un campo no textual.
#[derive(Clone, Copy)]
enum Canon {
    /// `true` o `false`.
    Bool,
    /// `0` o `[1-9][0-9]*`.
    Entero,
    /// Un [`Canon::Entero`] o `null`.
    EnteroONull,
}

/// Los campos bool y enteros llevan su grafia canonica, sin comillas: un
/// `'7'` o un `"false"` serian cadenas para un parser estandar y el crate los
/// convertiria (F1-9 punto 5: tipo incorrecto da error).
fn canonicos(partes: &Partes<'_>, campos: &[(&str, Canon)]) -> Result<(), ErrorTarea> {
    let entero = |v: &str| {
        v == "0" || (!v.starts_with('0') && !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
    };
    for (clave, canon) in campos {
        let Some(v) = partes.valor_plano(clave) else {
            // Falta (lo dice `faltan`/`exigir`) o ocupa varias lineas.
            if partes.tiene(clave) {
                return Err(ErrorTarea::en(clave, "tiene que ir en una sola linea"));
            }
            continue;
        };
        let vale = match canon {
            Canon::Bool => v == "true" || v == "false",
            Canon::Entero => entero(v),
            Canon::EnteroONull => v == "null" || entero(v),
        };
        if !vale {
            let esperado = match canon {
                Canon::Bool => "`true` o `false`",
                Canon::Entero => "un entero sin comillas",
                Canon::EnteroONull => "un entero sin comillas o `null`",
            };
            return Err(ErrorTarea::en(clave, format!("«{v}» no es {esperado}")));
        }
    }
    Ok(())
}

impl TareaV1 {
    /// Lee el frontmatter de formato 1 con las reglas de la 0.16
    /// (`validateTask`): obligatorios los que la 0.16 exige.
    pub(crate) fn leer(partes: &Partes<'_>) -> Result<Self, ErrorTarea> {
        escape_ambiguo(partes)?;
        canonicos(
            partes,
            &[
                ("sprint", Canon::Entero),
                ("plan_aprobado", Canon::Bool),
                ("revision_codex", Canon::Bool),
                ("tokens_diseno", Canon::EnteroONull),
                ("tokens_implementacion", Canon::EnteroONull),
                ("tokens_revision", Canon::EnteroONull),
            ],
        )?;
        let c: CrudoV1 = yaml::decodificar(&partes.yaml())?;
        Ok(Self {
            id: id("id", exigir("id", c.id)?)?,
            titulo: texto("titulo", exigir("titulo", c.titulo)?)?,
            tipo: uno_de("tipo", exigir("tipo", c.tipo)?, &TIPOS)?,
            sprint: exigir("sprint", c.sprint)?,
            etiquetas: textos("etiquetas", exigir("etiquetas", c.etiquetas)?)?,
            complejidad: uno_de_opcional("complejidad", c.complejidad, &COMPLEJIDADES)?,
            modelo_sugerido: texto(
                "modelo_sugerido",
                exigir("modelo_sugerido", c.modelo_sugerido)?,
            )?,
            estado: uno_de("estado", exigir("estado", c.estado)?, &ESTADOS_V1)?,
            plan_aprobado: exigir("plan_aprobado", c.plan_aprobado)?,
            rama: texto("rama", exigir("rama", c.rama)?)?,
            asignado_a: texto_opcional("asignado_a", c.asignado_a)?
                .filter(|s| !s.trim().is_empty())
                .map(|s| Asignado::Heredado(Heredado(s))),
            agente_revisor: texto(
                "agente_revisor",
                exigir("agente_revisor", c.agente_revisor)?,
            )?,
            skills_recomendados: textos(
                "skills_recomendados",
                exigir("skills_recomendados", c.skills_recomendados)?,
            )?,
            regla_seleccion_skill: uno_de_opcional(
                "regla_seleccion_skill",
                c.regla_seleccion_skill,
                &REGLAS,
            )?,
            ultimo_commit_revisado: texto_opcional(
                "ultimo_commit_revisado",
                c.ultimo_commit_revisado,
            )?,
            revision_codex: exigir("revision_codex", c.revision_codex)?,
            tokens_diseno: c.tokens_diseno,
            tokens_implementacion: c.tokens_implementacion,
            tokens_revision: c.tokens_revision,
            creado: texto("creado", exigir("creado", c.creado)?)?,
            actualizado: texto("actualizado", exigir("actualizado", c.actualizado)?)?,
            dependencias: textos("dependencias", exigir("dependencias", c.dependencias)?)?,
            // Sin clave conocida que excluir: todas.
            entradas: desconocidas(partes, &[]),
        })
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::{ABIERTOS, CERRADOS, ESTADOS, ESTADOS_V1, id_de_carpeta, id_primero, id_unico};

    /// TASK-181: el `[id]` de las ordenes, con sus motivos de uso.
    #[test]
    fn id_primero_e_id_unico() {
        let a = crate::prueba::cadenas;
        assert_eq!(id_primero(&a(&[])), Err("sin-id"));
        assert_eq!(id_primero(&a(&["TASK-1", "x"])), Err("id-invalido"));
        let resto = a(&["x"]);
        assert_eq!(
            id_primero(&a(&["TASK-001", "x"])),
            Ok(("TASK-001", resto.as_slice()))
        );
        assert_eq!(id_unico(&a(&[])), Err("sin-id"));
        assert_eq!(id_unico(&a(&["task-001"])), Err("id-invalido"));
        assert_eq!(id_unico(&a(&["TASK-001a"])), Ok("TASK-001a"));
        assert_eq!(id_unico(&a(&["TASK-001", "x"])), Err("argumentos-de-mas"));
        assert_eq!(id_unico(&a(&["TASK-1", "x"])), Err("argumentos-de-mas"));
    }

    /// 4D-62 (venia de `alta`): `ABIERTOS` y `CERRADOS` parten `ESTADOS` en
    /// dos, sin solaparse, y el formato 1 es el 2 sin `descartada`. Si el
    /// modelo gana o renombra un estado, este test obliga a decidir si esta
    /// abierto.
    #[test]
    fn estados_salen_de_sus_constantes() {
        let unidos: Vec<&str> = ABIERTOS.iter().chain(&CERRADOS).copied().collect();
        assert_eq!(unidos, ESTADOS);
        assert_eq!(CERRADOS, ["terminada", "descartada"]);
        assert_eq!(ESTADOS_V1, ESTADOS[..5]);
    }

    /// TASK-151 (4D-01): la carpeta de una tarea sigue la regla del `id:`,
    /// con el prefijo sin mayusculas. Las de menos de tres cifras (`TASK-1`,
    /// `TASK-01`) ya no son tareas: su `id:` tampoco se leia.
    #[test]
    fn id_de_carpeta_con_la_regla_del_id() {
        for (carpeta, id) in [
            ("TASK-001", "TASK-001"),
            ("TASK-1000", "TASK-1000"),
            ("TASK-012a", "TASK-012a"),
            ("task-013", "TASK-013"),
            ("Task-014b", "TASK-014b"),
        ] {
            assert_eq!(id_de_carpeta(carpeta).as_deref(), Some(id), "{carpeta}");
        }
        for carpeta in [
            "TASK-",
            "TASK-1",
            "TASK-01",
            "TASK-1a",
            "TASK-01ab",
            "TASK-00A",
            "TASK-+001",
            "TÁSK-001",
            "ñ",
            "ROADMAP.md",
        ] {
            assert_eq!(id_de_carpeta(carpeta), None, "{carpeta}");
        }
    }

    /// TASK-212a: el mapa `legado:` lo reconoce el lector de formato 2 (no
    /// es una clave desconocida), guarda cada valor crudo y se reescribe
    /// byte a byte igual; otra forma que la que escribe se rechaza.
    #[test]
    fn legado_se_lee_y_se_reescribe_igual() {
        use super::Tarea;
        use crate::tarea::{Cuerpo, Documento, leer};
        let base = Tarea::nueva("TASK-001", "Uno", "2026-12-17").escribir(&Cuerpo::plantilla());
        let bloque = "legado:\n  x: [1]   # c\n  # nota\n\n  y: |\n    t\n";
        let con = base.replacen(
            "dependencias: []\n",
            &format!("dependencias: []\n{bloque}"),
            1,
        );
        assert_ne!(con, base);
        let leida = leer(&con);
        let Ok(Documento::Formato2(t, c)) = leida else {
            panic!("{con}: {leida:?}");
        };
        assert!(t.claves_desconocidas().is_empty(), "{con}");
        let claves: Vec<(&str, &str)> = t
            .legado()
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        assert_eq!(
            claves,
            [("x", "x: [1]   # c\n# nota\n\n"), ("y", "y: |\n  t\n")]
        );
        assert_eq!(t.escribir(&c), con);
        for malo in [
            "legado: {x: 1}\n",
            "legado:\n",
            "legado: null\n",
            "legado:\n   x: 1\n",
            "legado:\n  \"x\": 1\n",
            "legado:\n  - x\n",
            "legado:\n x: 1\n",
            "legado:\n  x:y: 1\n",
        ] {
            let texto = base.replacen(
                "dependencias: []\n",
                &format!("dependencias: []\n{malo}"),
                1,
            );
            let e = leer(&texto).err();
            assert_eq!(
                e.as_ref().and_then(|e| e.clave.as_deref()),
                Some("legado"),
                "{malo:?}: {e:?}"
            );
        }
    }

    /// C1 de TASK-212d: `anadir_legado` solo anade las claves que faltan,
    /// detras de las que ya hay y sin tocar su valor; sin legado previo, el
    /// bloque sale tras `dependencias`; repetirlo no anade nada.
    #[test]
    fn anadir_legado_solo_las_que_faltan() {
        use super::Tarea;
        use crate::tarea::{Cuerpo, Documento, leer};
        let base = Tarea::nueva("TASK-001", "Uno", "2026-12-18").escribir(&Cuerpo::plantilla());
        let con = base.replacen(
            "dependencias: []\n",
            "dependencias: []\nlegado:\n  revision_codex: true\n",
            1,
        );
        let Ok(Documento::Formato2(mut t, c)) = leer(&con) else {
            panic!("{con}");
        };
        let origen = [
            ("estado".to_owned(), "estado: planificada\n".to_owned()),
            (
                "revision_codex".to_owned(),
                "revision_codex: false\n".to_owned(),
            ),
        ];
        assert_eq!(t.anadir_legado(&origen), ["estado"]);
        assert_eq!(
            t.escribir(&c),
            base.replacen(
                "dependencias: []\n",
                "dependencias: []\nlegado:\n  revision_codex: true\n  estado: planificada\n",
                1,
            )
        );
        assert!(t.anadir_legado(&origen).is_empty());
        let Ok(Documento::Formato2(mut sin, c)) = leer(&base) else {
            panic!("{base}");
        };
        assert_eq!(sin.anadir_legado(&origen), ["estado", "revision_codex"]);
        assert_eq!(
            sin.escribir(&c),
            base.replacen(
                "dependencias: []\n",
                "dependencias: []\nlegado:\n  estado: planificada\n  revision_codex: false\n",
                1,
            )
        );
    }

    /// F4-7 (D2a de TASK-086): la base de una tarea es su `base:` (solo
    /// `lote/<nombre>`) y, sin ella, la del prefijo; `base:` se escribe tras
    /// `dependencias` solo con valor y se vuelve a leer igual.
    #[test]
    fn base_de_la_tarea() {
        use super::{Tarea, base_de, rama_de_lote_valida};
        use crate::tarea::{Cuerpo, Documento, leer};
        assert_eq!(base_de(None, "hotfix/task-009-x"), "main");
        assert_eq!(base_de(None, "fix/task-009-x"), "develop");
        assert_eq!(base_de(Some("lote/noche"), "fix/task-009-x"), "lote/noche");
        for (rama, vale) in [
            ("lote/noche", true),
            ("lote/n-1_2.x", true),
            ("lote/", false),
            ("lote/Noche", false),
            ("lote/a..b", false),
            ("lote/a/b", false),
            ("develop", false),
            // MEN-1 de la ronda 1: lo que `git check-ref-format` rechaza.
            ("lote/a.", false),
            ("lote/x.lock", false),
            ("lote/x.locks", true),
            ("lote/.a", false),
            ("lote/a@{1", false),
        ] {
            assert_eq!(rama_de_lote_valida(rama), vale, "{rama}");
        }
        let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-30");
        let sin = t.escribir(&Cuerpo::plantilla());
        assert!(!sin.contains("\nbase:"), "{sin}");
        t.base = Some("lote/noche".to_owned());
        let con = t.escribir(&Cuerpo::plantilla());
        assert!(
            con.contains("dependencias: []\nbase: \"lote/noche\"\n---"),
            "{con}"
        );
        assert!(matches!(leer(&con), Ok(Documento::Formato2(l, _)) if l == t));
        let mala = con.replace("lote/noche", "develop");
        assert!(leer(&mala).is_err());
    }
}
