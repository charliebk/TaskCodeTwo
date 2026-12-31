//! Puerto `Plataforma` (ADR F1-4 decision 1, F1-13 D1a) y sus adaptadores
//! de GitHub (F2-6) y GitLab (F2-9).
//!
//! El puerto es la unica parte del CLI que habla con la plataforma, por su
//! API HTTP y sin `gh` (F1-14). Sus operaciones forman una lista cerrada y
//! devuelven el contrato de salida de [`crate::contrato`]; cada una corre con
//! la identidad que le da F1-6 y falla cerrada sin ella. Los dos adaptadores
//! comparten el transporte ([`conexion`]), el flujo neutral de cada
//! operacion ([`operaciones`]) y la evaluacion ([`puertas`]), y dan la misma
//! linea byte a byte (RR-15).
//!
//! Se usa desde la biblioteca: el binario no gana subcomandos hasta que los
//! comandos de fase (F6-2 `review`, F7 `finish`, F3-8 `doctor`) lo llamen.

pub mod app_github;
pub mod conexion;
pub mod credenciales;
pub mod deteccion;
pub mod entorno_git;
pub mod errores;
pub mod github;
pub mod gitlab;
pub mod http;
pub(crate) mod operaciones;
pub mod personas;
#[cfg(test)]
pub(crate) mod prueba;
pub mod puertas;

pub use app_github::CredencialesApp;
pub use credenciales::{
    Credenciales, CredencialesDeEntorno, CredencialesFijas, FalloCredencial, Rol, Secreto,
    de_entorno,
};
pub use deteccion::{Destino, detectar};
pub use entorno_git::{AutorGit, entorno_git};
pub use github::GitHub;
pub use gitlab::GitLab;
pub use operaciones::{ESPEJO_TABLERO, MARCA_ESPEJO};
pub use personas::{Clave, Persona, Personas};
pub use puertas::{EstadoCheck, Lecturas, evaluar};

use crate::contrato::Informe;

/// Resultado de una lectura tipada: el `Err` ya es el informe que se
/// devuelve.
pub type Paso<T> = Result<T, Informe>;

/// Plataforma soportada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proveedor {
    /// GitHub.
    GitHub,
    /// GitLab.
    GitLab,
}

impl Proveedor {
    /// Nombre en la configuracion y en la linea.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::GitHub => "github",
            Self::GitLab => "gitlab",
        }
    }

    /// Nombre para la persona, en los diagnosticos.
    pub fn titulo(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::GitLab => "GitLab",
        }
    }
}

/// Cuenta de la plataforma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Usuario {
    /// Nombre de usuario.
    pub login: String,
    /// Id numerico (el que se compara, no el login).
    pub id: u64,
    /// `User` o `Bot` (en GitLab, `Bot` si la cuenta es `bot: true`).
    pub tipo: String,
}

impl Usuario {
    /// Persona que cuenta: `User`, en la lista y no `web-flow` (F1-6,
    /// decision 3, reglas 2, 3, 4 y 6).
    pub fn es_persona(&self, personas: &Personas) -> bool {
        self.tipo == "User" && self.login != "web-flow" && personas.contiene(self.id)
    }
}

/// Una cuenta que aprueba un PR (su ultima review que decide es
/// `APPROVED`), el commit (`commit_id`) de esa aprobacion y cuando se envio
/// (`submitted_at`, tal como lo da la plataforma). Struct y no tupla desde
/// TASK-297 (D5 del plan): la confirmacion remota (D4 del ADR F11-3) lee
/// ademas la fecha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aprobador {
    /// La cuenta.
    pub usuario: Usuario,
    /// El commit sobre el que aprobo.
    pub commit: Option<String>,
    /// `submitted_at` de la review, sin interpretar.
    pub enviada: Option<String>,
}

/// Checks obligatorios con su origen y garantias que la politica exige
/// impuestas por la plataforma (F1-13, decision 5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModeloPuertas {
    /// `(nombre, origen)`: un check solo cuenta si lo publico su origen
    /// (G09). En GitHub el origen es el `integration_id` de la App; en
    /// GitLab, el `author.id` del estado del commit (F1-13, decision 6).
    pub checks: Vec<(String, u64)>,
    /// Ids de garantia (`G03`...) que tienen que estar impuestas.
    pub exigir_impuestas: Vec<String>,
}

/// Firma de un commit (contrato del firmante, F1-6 decision 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Firma {
    /// Firma verificada por la plataforma.
    pub verificada: bool,
    /// Motivo o estado que da la plataforma.
    pub motivo: String,
    /// La cuenta `committer`, si la plataforma la asocia (GitHub).
    pub committer: Option<Usuario>,
    /// Id de la clave que firmo, si la plataforma lo da (GitLab).
    pub clave: Option<Clave>,
}

impl Firma {
    /// Si el commit cuenta como aprobacion de una persona: firma verificada
    /// y committer persona de la lista o clave de una persona de la lista
    /// (reglas 1 a 4; la 5, `Plan-Blob`, es de quien llama).
    pub fn cuenta_como_aprobacion(&self, personas: &Personas) -> bool {
        self.verificada
            && (self
                .committer
                .as_ref()
                .is_some_and(|c| c.es_persona(personas))
                || self.clave.is_some_and(|k| personas.contiene_clave(k)))
    }
}

/// Reglas leidas de la plataforma (F1-5, `leer-puertas`). La comparacion con
/// el modelo es de F3-8.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReglasLeidas {
    /// `false` si el plan no da las reglas (GitHub: 403 con aviso de plan
    /// en los rulesets; GitLab: 403 en las reglas de aprobacion). En GitLab
    /// Free el endpoint da 200 con la lista vacia (observado en el E2E de
    /// F2-9), asi que `true` no prueba que el plan sea Premium: lo afina
    /// F3-8.
    pub plan_da_reglas: bool,
    /// Nombres de los rulesets (GitHub) o de las reglas de aprobacion
    /// (GitLab).
    pub rulesets: Vec<String>,
    /// Reglas que aplican a la rama: tipos de regla (GitHub) o la
    /// proteccion de la rama (GitLab: `push=N`, `merge=N`, `force-push`,
    /// `code-owner`).
    pub reglas_rama: Vec<String>,
    /// Aprobaciones que pide la plataforma (F3-8): GitHub, el
    /// `required_approving_review_count` de la regla `pull_request` de la
    /// rama; GitLab, el mayor `approvals_required` de las reglas de
    /// aprobacion. 0 si no pide ninguna.
    pub aprobaciones: u64,
    /// Checks que la rama exige por nombre (F3-8; GitHub: los `context` de
    /// `required_status_checks`). `None` si no se pudo leer.
    pub checks_requeridos: Option<Vec<String>>,
    /// GitLab con «Pipelines must succeed»: cuenta todo el pipeline, asi
    /// que cualquier check publicado en el es obligatorio (sin origen: G09
    /// sustituido por `autor-del-estado`).
    pub todos_los_checks: bool,
    /// Nombres de los checks publicados en la cabeza de la rama (GitHub,
    /// check-runs; GitLab, estados del commit). `None` si no se pudieron
    /// leer (rama inexistente, permisos...: el motivo, en
    /// [`ReglasLeidas::fallo_checks`]) o no se pidieron
    /// ([`Plataforma::leer_puertas_de`]).
    pub checks_publicados: Option<Vec<String>>,
    /// Por que no se leyeron los checks publicados, si se pidieron y fallo
    /// la lectura (F3-8, H3 de TASK-035): un 403 da su permiso.
    pub fallo_checks: Option<FalloLectura>,
    /// GitHub: alguna regla `pull_request` de la rama tiene
    /// `dismiss_stale_reviews_on_push` (G04). En GitLab no se lee.
    pub descartar_viejas: bool,
    /// GitHub: alguna regla `pull_request` de la rama tiene
    /// `require_last_push_approval` (G05). En GitLab no se lee.
    pub ultimo_push: bool,
}

/// Por que fallo una lectura secundaria que no tumba la operacion (los
/// checks publicados de `leer-puertas`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FalloLectura {
    /// `permiso-insuficiente` en un 403; si no, el `motivo` del informe (o
    /// su resultado).
    pub motivo: String,
    /// El permiso que falta, en un 403.
    pub permiso: Option<&'static str>,
}

impl FalloLectura {
    /// El fallo de `i`, con `permiso` si es un 403 de permisos.
    pub fn de(i: &Informe, permiso: &'static str) -> Self {
        let denegada = i.resultado == crate::contrato::Resultado::Denegada
            && i.valor("motivo") == Some("permisos");
        if denegada {
            Self {
                motivo: "permiso-insuficiente".to_owned(),
                permiso: Some(permiso),
            }
        } else {
            Self {
                motivo: i
                    .valor("motivo")
                    .unwrap_or_else(|| i.resultado.texto())
                    .to_owned(),
                permiso: None,
            }
        }
    }

    /// Un fallo sin informe (respuesta que no se entiende).
    pub fn motivo(m: &str) -> Self {
        Self {
            motivo: m.to_owned(),
            permiso: None,
        }
    }
}

/// `null` como el valor por defecto (H5 de TASK-035): `#[serde(default)]`
/// solo cubre el campo ausente.
pub(crate) fn nulo_por_defecto<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Default + serde::Deserialize<'de>,
{
    use serde::Deserialize;
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

/// Tier de GitLab (F1-13, decision 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TierGitLab {
    /// Free.
    Free,
    /// Premium.
    Premium,
    /// Ultimate.
    Ultimate,
}

impl TierGitLab {
    /// El tier del `plan` de un namespace (`free`, `premium`, `ultimate`);
    /// cualquier otro valor (`default`, nombres antiguos) no se reconoce.
    pub fn de_plan(plan: &str) -> Option<Self> {
        match plan {
            "free" => Some(Self::Free),
            "premium" => Some(Self::Premium),
            "ultimate" => Some(Self::Ultimate),
            _ => None,
        }
    }

    /// Nombre en la linea.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Premium => "premium",
            Self::Ultimate => "ultimate",
        }
    }
}

/// Lo que se observa del plan (F1-13 decision 3: «el plan se observa, no se
/// declara»). En GitHub, la visibilidad y el tipo de cuenta del repo (el
/// 403 de plan de los rulesets lo aporta `leer-puertas`); en GitLab, el
/// `plan` del namespace, si se lee y se reconoce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanObservado {
    /// Repo de GitHub.
    GitHub {
        /// Publico (ni privado ni interno).
        publico: bool,
        /// De una organizacion.
        organizacion: bool,
    },
    /// Proyecto de GitLab, con el tier si se reconoce.
    GitLab(Option<TierGitLab>),
}

/// Nombre de la operacion `leer-revision` (adenda F6-5 a F1-4 y F1-13).
pub const LEER_REVISION: &str = "leer-revision";

/// Nombre de la operacion `verificacion-de-rama` (F8-1 parte c, TASK-058c).
pub const VERIFICACION_DE_RAMA: &str = "verificacion-de-rama";

/// Nombre de la operacion `pr-mergeado` (adenda de TASK-209d a F1-13).
pub const PR_MERGEADO: &str = "pr-mergeado";

/// Lo que `leer-revision` lee del check `revision-ia` terminado (F6-5): la
/// conclusion, el titulo y el resumen del check, y los aceptados de sus
/// anotaciones (`raw_details`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionPublicada {
    /// Sha de la cabeza del PR en la que esta el check (40 hex).
    pub sha: String,
    /// `success` o `failure` (o lo que diga la plataforma).
    pub conclusion: String,
    /// `output.title`.
    pub titulo: String,
    /// `output.summary`.
    pub resumen: String,
    /// Uno por anotacion, en el orden de la plataforma.
    pub aceptados: Vec<crate::hallazgos::AceptadoDe>,
}

/// Un PR (o MR) abierto del propio repo, con lo minimo que necesita `board`
/// (F3-5, D3 de TASK-032: sin checks ni aprobaciones).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrAbierto {
    /// Numero del PR (en GitLab, el `iid` del MR).
    pub numero: u64,
    /// Rama de origen.
    pub rama: String,
    /// Rama base (destino) del PR (TASK-174).
    pub base: String,
    /// Sha de la cabeza (40 hex).
    pub sha: String,
    /// Si es borrador.
    pub borrador: bool,
}

/// Como esta una puerta del modelo en la plataforma (`aplicar-puertas`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoPuerta {
    /// No esta: se crea.
    Falta,
    /// Ya esta: no se toca.
    Existe,
    /// Ya esta, distinta del modelo: no se toca y se informa (TASK-118 D3/D4:
    /// lo existente nunca se reescribe ni se borra).
    Difiere,
}

/// Lo leido antes de aplicar las puertas: el estado de cada una, en el orden
/// del modelo, y notas para la linea (`sin-aprobaciones=si`...).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PuertasLeidas {
    /// `(nombre completo, estado)`.
    pub puertas: Vec<(String, EstadoPuerta)>,
    /// Claves que se anaden a la linea.
    pub notas: Vec<(&'static str, String)>,
}

impl PuertasLeidas {
    /// Nombres con ese estado.
    pub fn con_estado(&self, e: EstadoPuerta) -> Vec<String> {
        self.puertas
            .iter()
            .filter(|(_, x)| *x == e)
            .map(|(n, _)| n.clone())
            .collect()
    }
}

/// Lo que dio la creacion de una puerta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Creada {
    /// Creada ahora.
    Nueva,
    /// Otro llego antes (422 de GitHub, 409 de GitLab): ya existe.
    YaExistia,
}

/// Escribe las puertas que faltan de `leidas`, una a una, con `crear`, que
/// marca en su `bool` si ya escribio algo de esa puerta (en GitLab una
/// puerta son varias escrituras). Un fallo corta: la linea dice
/// `aplicadas=` (las completas), `a-medias=` (la que quedo escrita en
/// parte, si la hay) y `faltan=` (las que no estan completas, con esa), y
/// repetirla converge: lo creado sale como existente y lo que le falta a
/// una puerta a medias se completa. Nunca reescribe ni borra.
pub(crate) fn aplicar_en_lote(
    puertas: &[puertas::Puerta],
    leidas: &PuertasLeidas,
    mut crear: impl FnMut(&puertas::Puerta, &mut bool) -> Paso<Creada>,
) -> Informe {
    let mut aplicadas = Vec::new();
    let mut existentes = leidas.con_estado(EstadoPuerta::Existe);
    let difieren = leidas.con_estado(EstadoPuerta::Difiere);
    let faltan: Vec<&puertas::Puerta> = puertas
        .iter()
        .filter(|p| {
            leidas
                .puertas
                .iter()
                .any(|(n, e)| *n == p.nombre_completo() && *e == EstadoPuerta::Falta)
        })
        .collect();
    for (k, p) in faltan.iter().enumerate() {
        let mut escrito = false;
        match crear(p, &mut escrito) {
            Ok(Creada::Nueva) => aplicadas.push(p.nombre_completo()),
            Ok(Creada::YaExistia) => existentes.push(p.nombre_completo()),
            Err(i) => {
                let mut i = i.renombrado(puertas::APLICAR_PUERTAS);
                let resto = faltan[k..].iter().map(|p| p.nombre_completo()).collect();
                i = i.con_lista("aplicadas", aplicadas);
                if escrito {
                    i = i.con_lista("a-medias", vec![p.nombre_completo()]);
                }
                return i.con_lista("faltan", resto);
            }
        }
    }
    let r = if aplicadas.is_empty() {
        crate::contrato::Resultado::SinCambios
    } else {
        crate::contrato::Resultado::Ok
    };
    let mut i = Informe::nuevo(puertas::APLICAR_PUERTAS, r)
        .con_lista("aplicadas", aplicadas)
        .con_lista("existentes", existentes);
    if !difieren.is_empty() {
        i = i.con_lista("difieren", difieren);
    }
    for (k, v) in &leidas.notas {
        i = i.con(k, v.clone());
    }
    i
}

/// Puerto `Plataforma`: lista cerrada de operaciones (F1-4, F1-5, F1-6,
/// F1-13). La unica escritura de puertas es `aplicar-puertas` (TASK-118),
/// que lanza la persona con `tc2 init --aplicar-puertas`.
pub trait Plataforma {
    /// `prs-abiertos` (agente o persona; adenda de TASK-032 a F1-4 y F1-13):
    /// los PR abiertos cuya rama de origen es del propio repo (los de forks
    /// no cuentan), ordenados por numero. Pagina hasta
    /// [`conexion::MAX_PAGINAS`]; con mas, falla cerrado.
    fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>>;

    /// `abrir-pr` (agente): abre el PR de `rama` contra `base`, o devuelve
    /// el que ya haya abierto (`sin-cambios`).
    fn abrir_pr(&self, rama: &str, base: &str, titulo: &str, cuerpo: &str) -> Informe;

    /// `url-pr` (TASK-198): la direccion web del PR `pr` para que la persona
    /// lo abra. Se construye solo con el host y la ruta que guarda el
    /// adaptador, nunca con `origin` (podria llevar usuario:token). Solo
    /// para `github.com` y `gitlab.com`; en cualquier otro host, o si el
    /// proyecto no tiene ruta (id numerico de GitLab), `None`: antes sin URL
    /// que adivinarla.
    fn url_pr(&self, pr: u64) -> Option<String>;

    /// `entorno-push` (agente; adenda F6-2 a F1-4 y F1-6): las variables de
    /// entorno para que `git` empuje a `url_remoto` con el token del agente
    /// ([`entorno_git::entorno_push`]: cabecera limitada a esa URL, sin
    /// autor). El token no sale del adaptador mas que en esa cabecera. Por
    /// defecto, `rechazada motivo=no-soportada`.
    fn entorno_push(
        &self,
        url_remoto: &str,
    ) -> Paso<Vec<(std::ffi::OsString, std::ffi::OsString)>> {
        let _ = url_remoto;
        Err(Informe::nuevo(
            entorno_git::ENTORNO_PUSH,
            crate::contrato::Resultado::Rechazada,
        )
        .con("motivo", "no-soportada")
        .diagnostico(&crate::i18n::catalogo::plataforma::ENTORNO_PUSH_NO_SOPORTADO))
    }

    /// `leer-revision` (agente o persona; adenda F6-5 a F1-4 y F1-13): el
    /// check `revision-ia` que publico `origen` en la cabeza del PR `pr`, ya
    /// terminado, con los aceptados de sus anotaciones. Si aun no esta,
    /// `esperando motivo=sin-check`. En GitLab (adenda de TASK-214 a F1-13)
    /// es el status `revision-ia` del head del MR, con el titulo en
    /// `description` y sin aceptados. Por defecto (una plataforma que no la
    /// implementa), `rechazada motivo=no-soportada`.
    fn leer_revision(&self, rol: Rol, pr: u64, origen: u64) -> Paso<RevisionPublicada> {
        let _ = (rol, pr, origen);
        Err(
            Informe::nuevo(LEER_REVISION, crate::contrato::Resultado::Rechazada)
                .con("motivo", "no-soportada")
                .diagnostico(&crate::i18n::catalogo::plataforma::LEER_REVISION_NO_SOPORTADA),
        )
    }

    /// `pr-mergeado` (agente o persona; adenda de TASK-209d a F1-13): el
    /// numero del unico PR del propio repo de `rama` contra `base` ya
    /// mergeado con `merge` (40 hex) como commit de merge (los de forks, los
    /// cerrados sin merge y los de otra base no cuentan). Sin ninguno,
    /// `rechazada motivo=sin-pr-mergeado`; con mas de uno, `rechazada
    /// motivo=pr-mergeado-ambiguo prs=<n,...>`. Lo usa `finish` tras un merge
    /// a mano en modo `ci`, para leer despues el check de ese PR con
    /// [`Plataforma::leer_revision`]. GitHub y GitLab la implementan (TASK-214);
    /// por defecto (una plataforma que no la implementa), `rechazada
    /// motivo=no-soportada`.
    fn pr_mergeado(&self, rol: Rol, rama: &str, base: &str, merge: &str) -> Paso<u64> {
        let _ = (rol, rama, base, merge);
        Err(
            Informe::nuevo(PR_MERGEADO, crate::contrato::Resultado::Rechazada)
                .con("motivo", "no-soportada")
                .diagnostico(&crate::i18n::catalogo::plataforma::PR_MERGEADO_NO_SOPORTADA),
        )
    }

    /// `verificacion-de-rama` (agente o persona; F8-1 parte c): el numero del
    /// PR mas reciente de `rama` en el propio repo (`state=all`) y los
    /// resumenes de los check-run verdes `verificacion` de Actions en sus
    /// commits. Sin PR, `Ok(None)`. Por defecto (GitLab, donde la linea vive
    /// en un artefacto que nadie lee), `rechazada motivo=no-soportada`.
    fn verificacion_de_rama(&self, rol: Rol, rama: &str) -> Paso<Option<(u64, Vec<String>)>> {
        let _ = (rol, rama);
        Err(
            Informe::nuevo(VERIFICACION_DE_RAMA, crate::contrato::Resultado::Rechazada)
                .con("motivo", "no-soportada")
                .diagnostico(&crate::i18n::catalogo::plataforma::VERIFICACION_DE_RAMA_NO_SOPORTADA),
        )
    }

    /// `espejo-tablero` (persona; F8-4, adenda de TASK-061 a F1-13): un
    /// unico issue con `titulo` y `cuerpo` (que lleva
    /// [`operaciones::MARCA_ESPEJO`]), creado o reescrito con el token de la
    /// persona de la lista. Nada de lo leido del issue vuelve al estado
    /// (RR-10, F1-1 alternativa C). Por defecto, `rechazada
    /// motivo=no-soportada`.
    fn espejo_tablero(&self, titulo: &str, cuerpo: &str) -> Informe {
        let _ = (titulo, cuerpo);
        Informe::nuevo(
            operaciones::ESPEJO_TABLERO,
            crate::contrato::Resultado::Rechazada,
        )
        .con("motivo", "no-soportada")
        .diagnostico(&crate::i18n::catalogo::plataforma::ESPEJO_NO_SOPORTADO)
    }

    /// `estado-puertas` (agente o persona): checks con su origen,
    /// aprobaciones de personas y rama al dia.
    fn estado_puertas(&self, rol: Rol, pr: u64, modelo: &ModeloPuertas) -> Informe;

    /// `merge-pr` (persona): merge commit del PR si su head sigue siendo
    /// `sha` (el evaluado).
    fn merge_pr(&self, pr: u64, sha: &str) -> Informe;

    /// `integrar-en-lote` (agente; F4-7, ADR F1-16 decision 5): merge commit
    /// del PR `pr` de la tarea `tarea` en su rama de lote si su head sigue
    /// siendo `sha` (el revisado, CAS). Solo si la base del PR es
    /// exactamente `base`, la `lote/<nombre>` del lote (se lee antes de
    /// escribir; otro `lote/*` tampoco vale); el mensaje lleva el trailer
    /// `Tarea: <tarea>`. Por defecto, `rechazada motivo=no-soportada`.
    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str, base: &str) -> Informe {
        let _ = (pr, sha, tarea, base);
        Informe::nuevo(
            operaciones::INTEGRAR_EN_LOTE,
            crate::contrato::Resultado::Rechazada,
        )
        .con("motivo", "no-soportada")
    }

    /// `leer-puertas` (agente o persona).
    fn leer_puertas(&self, rol: Rol, rama: &str) -> Paso<ReglasLeidas>;

    /// `leer-puertas` de varias `ramas` a la vez (F3-8, R1-06 de
    /// TASK-035): lo comun al repo se lee una vez y los checks publicados
    /// solo en `checks_de` (en las demas, `checks_publicados: None`). Un
    /// resultado por rama, en el mismo orden. Por defecto, una a una.
    fn leer_puertas_de(
        &self,
        rol: Rol,
        ramas: &[&str],
        checks_de: &str,
    ) -> Vec<Paso<ReglasLeidas>> {
        let _ = checks_de;
        ramas.iter().map(|r| self.leer_puertas(rol, r)).collect()
    }

    /// `leer-permisos-ci` (persona): que el token de la CI no pueda aprobar.
    fn leer_permisos_ci(&self) -> Informe;

    /// Firma del commit de `approve` (agente).
    fn firma_commit(&self, sha: &str) -> Paso<Firma>;

    /// Usuario autenticado con el token de ese rol.
    fn identidad(&self, rol: Rol) -> Paso<Usuario>;

    /// La plataforma del adaptador (F3-8: `doctor` traduce lo leido con la
    /// tabla de su plataforma). `None` en los adaptadores de prueba.
    fn proveedor(&self) -> Option<Proveedor> {
        None
    }

    /// `leer-plan` (agente o persona; F3-8): lo que se observa del plan
    /// para `capacidades`. Por defecto no se sabe (adaptadores de prueba).
    fn leer_plan(&self, _rol: Rol) -> Paso<PlanObservado> {
        Err(
            Informe::nuevo(operaciones::LEER_PLAN, crate::contrato::Resultado::Error)
                .con("motivo", "no-soportada"),
        )
    }

    /// Lecturas de `aplicar-puertas` (persona; TASK-118): comprueba todo lo
    /// que la escritura exige (la persona de la lista, el plan y que cada
    /// check del modelo ya se haya visto publicado por su origen en la
    /// cabeza de `develop`) y dice como esta cada puerta. No escribe nada.
    /// Por defecto, no soportada.
    fn preparar_puertas(
        &self,
        _puertas: &[puertas::Puerta],
        _origenes: &puertas::Origenes,
    ) -> Paso<PuertasLeidas> {
        Err(no_soportada())
    }

    /// `aplicar-puertas` (persona; F1-5, TASK-118): primero
    /// [`Plataforma::preparar_puertas`] y, solo si pasa, crea las puertas
    /// que faltan. Lo que ya existe no se toca (nunca `PUT` de un ruleset
    /// ni `DELETE`). Por defecto, `rechazada motivo=no-soportada`.
    fn aplicar_puertas(
        &self,
        _puertas: &[puertas::Puerta],
        _origenes: &puertas::Origenes,
    ) -> Informe {
        no_soportada()
    }
}

/// `aplicar-puertas rechazada motivo=no-soportada` (adaptadores de prueba).
fn no_soportada() -> Informe {
    Informe::nuevo(
        puertas::APLICAR_PUERTAS,
        crate::contrato::Resultado::Rechazada,
    )
    .con("motivo", "no-soportada")
    .diagnostico(&crate::i18n::catalogo::plataforma::APLICAR_NO_SOPORTADA)
}
