//! Adaptador de GitHub del puerto `Plataforma` (F2-6, ADR F1-13 decisiones
//! 1 y 4; F1-6 decision 1 para la identidad de cada operacion).
//!
//! Cada endpoint es una variante de [`Endpoint`], que construye el metodo y
//! la ruta: no hay llamadas con una URL libre. Las respuestas son dato no
//! confiable (F1-8, Z2): se leen con structs que solo tienen los campos que
//! se usan y un campo ausente da `error motivo=respuesta-invalida`. El
//! transporte es el comun de [`super::conexion`].

use std::collections::BTreeMap;

use serde::Deserialize;

use super::conexion::{Conexion, rama_valida, uso};
use super::credenciales::{Credenciales, Rol};
use super::errores::{self, es_aviso_de_plan};
use super::http::{Base, Metodo, codificar};
use super::operaciones::{
    self, ABRIR_PR, AbrePr, Creado, ESPEJO_TABLERO, EnLote, EscribeEspejo, FIRMA_COMMIT, IDENTIDAD,
    INTEGRAR_EN_LOTE, IssueLeido, LEER_PERMISOS_CI, LEER_PLAN, LEER_PUERTAS, MERGE_PR,
    PRS_ABIERTOS, PrLeido, base_de_lote, entrada_estado, entrada_integrar, entrada_merge,
    mensaje_integracion, merge_fallido, mismo_head, segun_estado, sin_revisor,
};
use super::puertas::{self, EstadoCheck, Lecturas, Origenes, Puerta};
use super::{
    Creada, EstadoPuerta, FalloLectura, Firma, LEER_REVISION, ModeloPuertas, PR_MERGEADO, Paso,
    Personas, PlanObservado, Plataforma, PrAbierto, Proveedor, PuertasLeidas, ReglasLeidas,
    RevisionPublicada, Usuario, VERIFICACION_DE_RAMA, aplicar_en_lote,
};
use crate::contrato::{Informe, Resultado, corto};
use crate::git::es_sha;
use crate::hallazgos::ronda;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::plataforma as t;

/// Permiso de `leer-puertas` (lo nombra `doctor` en `permiso=`).
pub const PERMISO_LEER_PUERTAS: &str = "metadata:read";

/// Permiso de los check-runs que lee `leer-puertas` (GitHub App:
/// «Repository permissions for "Checks"» read,
/// <https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps>,
/// 2026-11-17).
pub const PERMISO_CHECKS: &str = "checks:read";

/// Permiso de `aplicar-puertas`: leer y crear rulesets (GitHub App:
/// «Administration» write).
pub const PERMISO_APLICAR_PUERTAS: &str = "administration:write";

/// Permiso de `leer-permisos-ci`.
pub const PERMISO_PERMISOS_CI: &str = "administration:read";

/// Garantias que en GitHub dan los rulesets (tier «Free publico;
/// Pro/Team/Enterprise» de la tabla de F1-13): sin ellos, el 403 de plan.
const GARANTIAS_DE_RULESETS: [&str; 10] = [
    "G01", "G02", "G03", "G04", "G05", "G06", "G07", "G08", "G09", "G11",
];

/// Endpoints de la API que usa el adaptador (lista cerrada).
enum Endpoint<'a> {
    Usuario,
    Repo,
    Pr(u64),
    PrsAbiertos {
        cabeza: &'a str,
        base: &'a str,
    },
    /// PRs de `cabeza` en cualquier estado (abierto o cerrado), mas reciente primero.
    PrsDeCabeza {
        cabeza: &'a str,
    },
    TodosLosPrsAbiertos,
    CrearPr,
    Merge(u64),
    ReglasRama(&'a str),
    /// La API GraphQL (TASK-173: la merge queue solo existe ahi).
    Graphql,
    Rulesets,
    CrearRuleset,
    CheckRuns(&'a str),
    Anotaciones(u64),
    Reviews(u64),
    CommitsDelPr(u64),
    PermisosWorkflow,
    Commit(&'a str),
    /// Issues abiertos del repo (la API mezcla los PR: se quitan al leer).
    IssuesAbiertos,
    CrearIssue,
    EditarIssue(u64),
}

impl Endpoint<'_> {
    fn metodo_y_ruta(&self, repo: &str) -> (Metodo, String) {
        let r = format!("/repos/{repo}");
        match self {
            Self::Usuario => (Metodo::Get, "/user".into()),
            Self::Repo => (Metodo::Get, r),
            Self::Pr(n) => (Metodo::Get, format!("{r}/pulls/{n}")),
            Self::PrsAbiertos { cabeza, base } => (
                Metodo::Get,
                format!(
                    "{r}/pulls?head={}&base={}&state=open&per_page=100",
                    codificar(cabeza),
                    codificar(base)
                ),
            ),
            Self::PrsDeCabeza { cabeza } => (
                Metodo::Get,
                format!(
                    "{r}/pulls?head={}&state=all&per_page=100",
                    codificar(cabeza)
                ),
            ),
            Self::TodosLosPrsAbiertos => {
                (Metodo::Get, format!("{r}/pulls?state=open&per_page=100"))
            }
            Self::CrearPr => (Metodo::Post, format!("{r}/pulls")),
            Self::Merge(n) => (Metodo::Put, format!("{r}/pulls/{n}/merge")),
            Self::ReglasRama(rama) => (Metodo::Get, format!("{r}/rules/branches/{rama}")),
            Self::Graphql => (Metodo::Post, "/graphql".into()),
            Self::Rulesets => (Metodo::Get, format!("{r}/rulesets?per_page=100")),
            Self::CrearRuleset => (Metodo::Post, format!("{r}/rulesets")),
            Self::CheckRuns(sha) => (
                Metodo::Get,
                format!("{r}/commits/{sha}/check-runs?per_page=100"),
            ),
            Self::Anotaciones(id) => (
                Metodo::Get,
                format!("{r}/check-runs/{id}/annotations?per_page=100"),
            ),
            Self::Reviews(n) => (Metodo::Get, format!("{r}/pulls/{n}/reviews?per_page=100")),
            Self::CommitsDelPr(n) => (Metodo::Get, format!("{r}/pulls/{n}/commits?per_page=100")),
            Self::PermisosWorkflow => (Metodo::Get, format!("{r}/actions/permissions/workflow")),
            Self::Commit(sha) => (Metodo::Get, format!("{r}/commits/{sha}")),
            Self::IssuesAbiertos => (Metodo::Get, format!("{r}/issues?state=open&per_page=100")),
            Self::CrearIssue => (Metodo::Post, format!("{r}/issues")),
            Self::EditarIssue(n) => (Metodo::Patch, format!("{r}/issues/{n}")),
        }
    }
}

/// Un issue de la lista (`GET /repos/{o}/{r}/issues`,
/// <https://docs.github.com/en/rest/issues/issues>, 2026-12-08): la lista
/// trae tambien los PR, con la clave `pull_request`.
#[derive(Deserialize)]
struct IssueApi {
    number: u64,
    #[serde(default)]
    body: Option<String>,
    /// `null` si la cuenta se borro.
    #[serde(default)]
    user: Option<UsuarioApi>,
    #[serde(default)]
    pull_request: Option<serde::de::IgnoredAny>,
}

/// La respuesta de crear un issue: solo el numero.
#[derive(Deserialize)]
struct IssueCreadoApi {
    number: u64,
}

#[derive(Deserialize)]
struct CommitDePrApi {
    #[serde(default)]
    sha: String,
}

#[derive(Deserialize)]
struct UsuarioApi {
    #[serde(default)]
    login: String,
    id: u64,
    #[serde(rename = "type")]
    tipo: String,
}

impl From<UsuarioApi> for Usuario {
    fn from(u: UsuarioApi) -> Self {
        Self {
            login: u.login,
            id: u.id,
            tipo: u.tipo,
        }
    }
}

#[derive(Deserialize)]
struct RefApi {
    #[serde(rename = "ref")]
    nombre: String,
    #[serde(default)]
    sha: String,
}

#[derive(Deserialize)]
struct PrApi {
    number: u64,
    state: String,
    #[serde(default)]
    merged: bool,
    #[serde(default)]
    mergeable_state: Option<String>,
    head: RefApi,
    base: RefApi,
}

/// Un PR de una lista (abiertos o de una cabeza): la cabeza con su repo,
/// para no contar los de forks.
#[derive(Deserialize)]
struct PrListaApi {
    number: u64,
    #[serde(default)]
    draft: bool,
    head: CabezaApi,
    base: CabezaApi,
    /// `null` si no se mergeo (TASK-209d, `pr-mergeado`).
    #[serde(default)]
    merged_at: Option<String>,
    /// El commit del merge de un PR mergeado (TASK-209d).
    #[serde(default)]
    merge_commit_sha: Option<String>,
}

impl PrListaApi {
    /// Del propio repo: cabeza y base en el mismo repo (un fork, o un fork
    /// borrado, no).
    fn propio(&self) -> bool {
        matches!((&self.head.repo, &self.base.repo), (Some(h), Some(b)) if h.id == b.id)
    }
}

#[derive(Deserialize)]
struct CabezaApi {
    #[serde(rename = "ref")]
    nombre: String,
    #[serde(default)]
    sha: String,
    /// `null` si el repo de un fork se borro.
    #[serde(default)]
    repo: Option<RepoApi>,
}

#[derive(Deserialize)]
struct RepoApi {
    id: u64,
}

#[derive(Deserialize)]
struct CheckRunsApi {
    check_runs: Vec<CheckRunApi>,
}

/// Los check-runs de un commit para `leer-revision`, con la forma que
/// comparte con la ronda siguiente (F6-6).
#[derive(Deserialize)]
struct CheckRunsRevision {
    check_runs: Vec<ronda::CheckRun>,
}

#[derive(Deserialize)]
struct CheckRunApi {
    name: String,
    status: String,
    #[serde(default)]
    conclusion: Option<String>,
    #[serde(default)]
    app: Option<AppApi>,
}

/// Una anotacion de un check-run: solo su `raw_details` (F6-5).
#[derive(Deserialize)]
struct AnotacionApi {
    #[serde(default)]
    raw_details: Option<String>,
}

#[derive(Deserialize)]
struct AppApi {
    id: u64,
}

#[derive(Deserialize)]
struct ReviewApi {
    state: String,
    #[serde(default)]
    user: Option<UsuarioApi>,
    /// El commit sobre el que se hizo la review (D6a de `tc2 carril`,
    /// TASK-237: solo cuenta la aprobacion sobre el head del PR).
    #[serde(default)]
    commit_id: Option<String>,
}

#[derive(Deserialize)]
struct MergeApi {
    merged: bool,
    #[serde(default)]
    sha: Option<String>,
}

#[derive(Deserialize)]
struct PermisosApi {
    can_approve_pull_request_reviews: bool,
    default_workflow_permissions: String,
}

#[derive(Deserialize)]
struct CommitApi {
    /// El SHA del commit: `tc2 carril` cruza con el un fichero de firmas
    /// (TASK-235, criterio 1).
    #[serde(default)]
    sha: Option<String>,
    commit: CommitInternoApi,
    #[serde(default)]
    committer: Option<UsuarioApi>,
    /// Los padres del commit (TASK-254: el segundo padre de un merge commit
    /// es la cabeza del PR integrado, donde publican sus checks los carriles).
    #[serde(default)]
    parents: Vec<PadreApi>,
}

#[derive(Deserialize)]
struct PadreApi {
    sha: String,
}

#[derive(Deserialize)]
struct CommitInternoApi {
    verification: VerificacionApi,
}

#[derive(Deserialize)]
struct VerificacionApi {
    verified: bool,
    #[serde(default)]
    reason: String,
}

/// El mapeo de un commit de la API a su [`Firma`]; lo comparten
/// `firma_commit` y [`firmas_de_json`] (TASK-235, criterio 1: un solo
/// deserializador).
fn firma_de(c: CommitApi) -> Firma {
    Firma {
        verificada: c.commit.verification.verified,
        motivo: errores::sanear(&c.commit.verification.reason),
        committer: c.committer.map(Usuario::from),
        clave: None,
    }
}

/// Las firmas de un fichero con un array JSON de `GET repos/{r}/commits/{sha}`
/// (lo que el workflow da a `tc2 carril --firma`): `(sha, firma)` de cada
/// objeto, con `sha` `None` si no lo trae. `Err` si no se parsea.
pub(crate) fn firmas_de_json(texto: &str) -> Result<Vec<(Option<String>, Firma)>, String> {
    let v: Vec<CommitApi> = serde_json::from_str(texto).map_err(|e| e.to_string())?;
    Ok(v.into_iter()
        .map(|c| (c.sha.clone(), firma_de(c)))
        .collect())
}

/// Una cuenta que aprueba un PR y el commit (`commit_id`) de su aprobacion.
pub(crate) type Aprobador = (Usuario, Option<String>);

/// Las cuentas que aprueban un PR, con el commit de su aprobacion: la
/// ultima review que decide de cada cuenta, por id, y solo si es `APPROVED`
/// (F1-6, regla 6). Las reviews vienen de la mas vieja a la mas nueva; un
/// comentario o una review pendiente no retiran una aprobacion anterior
/// (como en GitHub). La comparten `estado-puertas` y [`aprobadores_de_json`]
/// (TASK-237: un solo sitio para la regla).
fn aprobadores(reviews: Vec<ReviewApi>) -> Vec<Aprobador> {
    let mut ultima: BTreeMap<u64, (String, Usuario, Option<String>)> = BTreeMap::new();
    for rv in reviews {
        let decide = matches!(
            rv.state.as_str(),
            "APPROVED" | "CHANGES_REQUESTED" | "DISMISSED"
        );
        if let Some(u) = rv.user.filter(|_| decide) {
            ultima.insert(u.id, (rv.state, u.into(), rv.commit_id));
        }
    }
    ultima
        .into_values()
        .filter(|(s, _, _)| s == "APPROVED")
        .map(|(_, u, c)| (u, c))
        .collect()
}

/// Los aprobadores ([`aprobadores`]) de un fichero con un array JSON de
/// `GET repos/{r}/pulls/{n}/reviews` (lo que el workflow da a `tc2 carril
/// --reviews`, TASK-237), con cuantas reviews traia el fichero (para el tope
/// de una pagina). `Err` si no se parsea.
pub(crate) fn aprobadores_de_json(texto: &str) -> Result<(usize, Vec<Aprobador>), String> {
    let v: Vec<ReviewApi> = serde_json::from_str(texto).map_err(|e| e.to_string())?;
    Ok((v.len(), aprobadores(v)))
}

/// Lo que se lee del repo para el plan (GH-01 de F1-13).
#[derive(Deserialize)]
struct RepoPlanApi {
    private: bool,
    #[serde(default)]
    visibility: Option<String>,
    owner: DuenoApi,
}

#[derive(Deserialize)]
struct DuenoApi {
    #[serde(rename = "type")]
    tipo: String,
}

#[derive(Deserialize)]
struct RulesetApi {
    name: String,
}

#[derive(Deserialize)]
struct ReglaApi {
    #[serde(rename = "type")]
    tipo: String,
    /// Los de `pull_request` y `required_status_checks`; los demas tipos
    /// traen otros campos (o ninguno) y se ignoran.
    #[serde(default)]
    parameters: Option<ParametrosApi>,
}

/// Los `parameters` de las reglas `pull_request` y
/// `required_status_checks` (esquema de rulesets,
/// <https://docs.github.com/en/rest/repos/rules>, 2026-11-17: los cinco
/// booleanos y el contador de `pull_request` son obligatorios, pero un
/// `null` no tumba la lectura: H5 de TASK-035).
#[derive(Deserialize, Default)]
struct ParametrosApi {
    #[serde(default)]
    required_approving_review_count: Option<u64>,
    #[serde(default, deserialize_with = "super::nulo_por_defecto")]
    required_status_checks: Vec<CheckRequeridoApi>,
    #[serde(default)]
    dismiss_stale_reviews_on_push: Option<bool>,
    #[serde(default)]
    require_last_push_approval: Option<bool>,
}

#[derive(Deserialize)]
struct CheckRequeridoApi {
    context: String,
}

/// Adaptador de GitHub para un repo.
pub struct GitHub {
    con: Conexion,
    repo: String,
}

impl std::fmt::Debug for GitHub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GitHub")
            .field("con", &self.con)
            .field("repo", &self.repo)
            .finish_non_exhaustive()
    }
}

/// `dueno/repo` de GitHub: dos partes no vacias, ni `.` ni `..`, con
/// alfanumericos, `-`, `.` y `_`. Una sola regla para el adaptador y para la
/// GitHub App ([`super::app_github`]), que asi no divergen.
pub(crate) fn repo_valido(repo: &str) -> bool {
    let partes: Vec<&str> = repo.split('/').collect();
    partes.len() == 2
        && partes.iter().all(|p| {
            !p.is_empty()
                && *p != "."
                && *p != ".."
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
        })
}

impl GitHub {
    /// Adaptador para `dueno/repo` en la API `base`.
    pub fn nuevo(
        base: Base,
        repo: &str,
        credenciales: Box<dyn Credenciales>,
        personas: Personas,
    ) -> Result<Self, Informe> {
        if !repo_valido(repo) {
            return Err(Informe::nuevo("plataforma", Resultado::Uso)
                .con("motivo", "repo-invalido")
                .diagnostico(&t::REPO_GITHUB));
        }
        // Una GitHub App necesita el repo para pedir su instalacion (F6-1).
        let mut credenciales = credenciales;
        credenciales.atar_github(&base, repo);
        Ok(Self {
            con: Conexion::nueva(base, Proveedor::GitHub, credenciales, personas),
            repo: repo.to_owned(),
        })
    }

    /// Llamadas hechas, `METODO ruta` (para medir el coste por operacion).
    pub fn registro(&self) -> Vec<String> {
        self.con.registro()
    }

    fn ep(&self, ep: &Endpoint<'_>) -> (Metodo, String) {
        ep.metodo_y_ruta(&self.repo)
    }

    /// La identidad de persona tiene que estar en la lista de personas.
    fn exigir_persona(&self, op: &str) -> Paso<()> {
        self.con.exigir_persona(op, self.identidad(Rol::Persona))
    }

    fn dueno(&self) -> &str {
        self.repo.split('/').next().unwrap_or_default()
    }
}

impl AbrePr for GitHub {
    fn abierto(&self, rama: &str, base: &str) -> Paso<Option<u64>> {
        let cabeza = format!("{}:{rama}", self.dueno());
        let (_, ruta) = self.ep(&Endpoint::PrsAbiertos {
            cabeza: &cabeza,
            base,
        });
        let prs: Vec<PrApi> =
            self.con
                .leer_paginas(ABRIR_PR, Rol::Agente, "pull_requests:read", ruta, |c| {
                    self.con.parsear(ABRIR_PR, c)
                })?;
        Ok(prs
            .into_iter()
            .find(|p| p.head.nombre == rama && p.base.nombre == base)
            .map(|p| p.number))
    }

    fn crear(&self, rama: &str, base: &str, titulo: &str, cuerpo: &str) -> Creado {
        let datos = serde_json::json!({
            "title": titulo, "head": rama, "base": base, "body": cuerpo,
        })
        .to_string();
        let r = match self.con.pedir(
            ABRIR_PR,
            Rol::Agente,
            self.ep(&Endpoint::CrearPr),
            Some(&datos),
        ) {
            Ok(r) => r,
            Err(i) => return Creado::Fallo(i),
        };
        if r.estado == 422 && r.cuerpo.contains("already exists") {
            return Creado::YaExiste(
                Mensaje::nuevo(&t::PR_EXISTENTE).con("api", errores::mensaje_api(&r)),
            );
        }
        if !r.exito() {
            return Creado::Fallo(self.con.traducir(
                ABRIR_PR,
                Rol::Agente,
                "pull_requests:write",
                &r,
            ));
        }
        match self.con.parsear::<PrApi>(ABRIR_PR, &r.cuerpo) {
            Ok(p) => Creado::Pr(p.number),
            Err(i) => Creado::Fallo(i),
        }
    }
}

/// Permisos de `espejo-tablero` (token de persona de grano fino:
/// «Issues» read y write).
const PERMISO_LEER_ISSUES: &str = "issues:read";
const PERMISO_ESCRIBIR_ISSUES: &str = "issues:write";

impl EscribeEspejo for GitHub {
    fn persona(&self) -> Paso<()> {
        self.exigir_persona(ESPEJO_TABLERO)
    }

    fn abiertos(&self) -> Paso<Vec<IssueLeido>> {
        let (_, ruta) = self.ep(&Endpoint::IssuesAbiertos);
        let v: Vec<IssueApi> = self.con.leer_paginas(
            ESPEJO_TABLERO,
            Rol::Persona,
            PERMISO_LEER_ISSUES,
            ruta,
            |c| self.con.parsear(ESPEJO_TABLERO, c),
        )?;
        Ok(v.into_iter()
            .filter(|i| i.pull_request.is_none())
            .map(|i| IssueLeido {
                numero: i.number,
                autor: i.user.map(Usuario::from),
                cuerpo: i.body.unwrap_or_default(),
            })
            .collect())
    }

    fn crear(&self, titulo: &str, cuerpo: &str) -> Paso<u64> {
        let datos = serde_json::json!({ "title": titulo, "body": cuerpo }).to_string();
        let r = self.con.pedir(
            ESPEJO_TABLERO,
            Rol::Persona,
            self.ep(&Endpoint::CrearIssue),
            Some(&datos),
        )?;
        if !r.exito() {
            return Err(self.con.traducir(
                ESPEJO_TABLERO,
                Rol::Persona,
                PERMISO_ESCRIBIR_ISSUES,
                &r,
            ));
        }
        Ok(self
            .con
            .parsear::<IssueCreadoApi>(ESPEJO_TABLERO, &r.cuerpo)?
            .number)
    }

    fn actualizar(&self, n: u64, cuerpo: &str) -> Paso<()> {
        let datos = serde_json::json!({ "body": cuerpo }).to_string();
        let r = self.con.pedir(
            ESPEJO_TABLERO,
            Rol::Persona,
            self.ep(&Endpoint::EditarIssue(n)),
            Some(&datos),
        )?;
        if r.exito() {
            Ok(())
        } else {
            Err(self
                .con
                .traducir(ESPEJO_TABLERO, Rol::Persona, PERMISO_ESCRIBIR_ISSUES, &r))
        }
    }
}

impl GitHub {
    /// El merge commit por API del PR `pr` si su head sigue siendo `sha`
    /// (CAS), con el rol `rol`: el cuerpo comun de `merge-pr` (persona) y de
    /// `integrar-en-lote` (agente, con `lote`: solo contra su `lote/<nombre>` y con
    /// el trailer `Tarea:` en el mensaje). La entrada ya esta validada.
    fn merge_con(
        &self,
        op: &str,
        rol: Rol,
        pr: u64,
        sha: &str,
        lote: Option<EnLote<'_>>,
    ) -> Informe {
        let permiso = "contents:write";
        let p: PrApi = match self.con.leer(op, rol, permiso, self.ep(&Endpoint::Pr(pr))) {
            Ok(p) => p,
            Err(i) => return i,
        };
        if let Err(i) = segun_estado(op, pr, p.merged, p.state == "open", &t::PR_CERRADO) {
            return i;
        }
        if let Some(l) = lote
            && let Err(i) = base_de_lote(pr, &p.base.nombre, l.base)
        {
            return i;
        }
        if let Err(i) = mismo_head(op, pr, Some(&p.head.sha), sha) {
            return i;
        }
        // TASK-173: con la merge queue activa en la base, se encola en vez
        // de mergear (no en un lote: su base es `lote/<nombre>`).
        if lote.is_none() {
            match self.cola_activa(op, rol, &p.base.nombre) {
                Ok(false) => {}
                Ok(true) => return self.encolar(op, rol, pr, sha),
                Err(i) => return i,
            }
        }
        let mut datos = serde_json::json!({ "merge_method": "merge", "sha": sha });
        if let Some(l) = lote {
            let (titulo, cuerpo) = mensaje_integracion(l.tarea, pr);
            datos["commit_title"] = titulo.into();
            datos["commit_message"] = cuerpo.into();
        }
        let datos = datos.to_string();
        let r = match self
            .con
            .pedir(op, rol, self.ep(&Endpoint::Merge(pr)), Some(&datos))
        {
            Ok(r) => r,
            Err(i) => return i,
        };
        if !r.exito() {
            return merge_fallido(pr, self.con.traducir(op, rol, permiso, &r));
        }
        match self.con.parsear::<MergeApi>(op, &r.cuerpo) {
            Ok(MergeApi {
                merged: true,
                sha: Some(s),
            }) if es_sha(&s) => Informe::nuevo(op, Resultado::Ok)
                .con("pr", pr.to_string())
                .con("commit", corto(&s)),
            // Mergeado aunque la respuesta no traiga un sha legible: se dice
            // que esta hecho, sin inventar el commit.
            Ok(m) if m.merged => Informe::nuevo(op, Resultado::Ok).con("pr", pr.to_string()),
            Ok(_) => self.con.invalida(op, "merged"),
            Err(i) => i,
        }
    }
}

impl GitHub {
    /// Los PR del propio repo ([`PrListaApi::propio`]) de `rama`, abiertos o
    /// cerrados, del mas reciente al mas viejo (`PrsDeCabeza`), leidos por la
    /// operacion `op` con `rol`. Lo comun de `verificacion-de-rama` y
    /// `pr-mergeado` (TASK-209d).
    fn prs_propios_de_rama(&self, op: &str, rol: Rol, rama: &str) -> Paso<Vec<PrListaApi>> {
        let cabeza = format!("{}:{rama}", self.dueno());
        let (_, ruta) = self.ep(&Endpoint::PrsDeCabeza { cabeza: &cabeza });
        let prs: Vec<PrListaApi> =
            self.con
                .leer_paginas(op, rol, &t::PERMISO_PR_Y_CHECKS, ruta, |c| {
                    self.con.parsear(op, c)
                })?;
        Ok(prs.into_iter().filter(PrListaApi::propio).collect())
    }

    /// Si la rama `base` tiene la merge queue activa: una regla de tipo
    /// `merge_queue` entre las suyas (TASK-173). Sin reglas que leer (404)
    /// o con el aviso de plan, no; otro fallo, el informe traducido.
    fn cola_activa(&self, op: &str, rol: Rol, base: &str) -> Paso<bool> {
        let r = self
            .con
            .pedir(op, rol, self.ep(&Endpoint::ReglasRama(base)), None)?;
        if r.estado == 404 || es_aviso_de_plan(&r) {
            return Ok(false);
        }
        if !r.exito() {
            return Err(self.con.traducir(op, rol, "contents:read", &r));
        }
        let reglas: Vec<ReglaApi> = self.con.parsear(op, &r.cuerpo)?;
        Ok(reglas.iter().any(|g| g.tipo == "merge_queue"))
    }

    /// Una llamada GraphQL con `consulta` y `variables`: su `data` con la
    /// forma `T`. Con `errors`, `rechazada motivo=cola-rechazada` del PR
    /// `pr` (sin copiar el texto que da GitHub).
    fn graphql<T: serde::de::DeserializeOwned>(
        &self,
        (op, rol, pr): (&str, Rol, u64),
        consulta: &str,
        variables: serde_json::Value,
    ) -> Paso<T> {
        let datos = serde_json::json!({ "query": consulta, "variables": variables }).to_string();
        let r = self
            .con
            .pedir(op, rol, self.ep(&Endpoint::Graphql), Some(&datos))?;
        if !r.exito() {
            return Err(merge_fallido(
                pr,
                self.con.traducir(op, rol, "pull_requests:write", &r),
            ));
        }
        let g: GraphqlApi<T> = self.con.parsear(op, &r.cuerpo)?;
        match (g.data, g.errors.is_empty()) {
            (Some(d), true) => Ok(d),
            (_, false) => Err(Informe::nuevo(op, Resultado::Rechazada)
                .con("pr", pr.to_string())
                .con("motivo", "cola-rechazada")
                .diagnostico(Mensaje::nuevo(&t::COLA_RECHAZADA).con("pr", pr.to_string()))),
            (None, true) => Err(self.con.invalida(op, "data")),
        }
    }

    /// Encola el PR `pr` con el head `sha` (TASK-173): si ya esta en la
    /// cola, no lo vuelve a encolar. En los dos casos `esperando
    /// motivo=en-cola` con la posicion, si GitHub la da: el merge lo hace la
    /// cola y el siguiente `finish` lo encuentra hecho.
    fn encolar(&self, op: &str, rol: Rol, pr: u64, sha: &str) -> Informe {
        let (dueno, nombre) = self.repo.split_once('/').unwrap_or_default();
        let leido: Paso<DatosPrGraphql> = self.graphql(
            (op, rol, pr),
            CONSULTA_COLA,
            serde_json::json!({ "dueno": dueno, "nombre": nombre, "numero": pr }),
        );
        let p = match leido.map(|d| d.repository.and_then(|r| r.pull_request)) {
            Ok(Some(p)) => p,
            Ok(None) => return self.con.invalida(op, "pullRequest"),
            Err(i) => return i,
        };
        let posicion = if p.is_in_merge_queue {
            p.merge_queue_entry.and_then(|e| e.position)
        } else {
            let encolado: Paso<DatosEncolar> = self.graphql(
                (op, rol, pr),
                MUTACION_ENCOLAR,
                serde_json::json!({ "id": p.id, "sha": sha }),
            );
            match encolado {
                Ok(d) => d
                    .enqueue_pull_request
                    .and_then(|e| e.merge_queue_entry)
                    .and_then(|e| e.position),
                Err(i) => return i,
            }
        };
        let i = Informe::nuevo(op, Resultado::Esperando)
            .con("pr", pr.to_string())
            .con("motivo", "en-cola");
        let i = match posicion {
            Some(n) => i.con("posicion", n.to_string()),
            None => i,
        };
        i.diagnostico(Mensaje::nuevo(&t::EN_COLA).con("pr", pr.to_string()))
    }
}

/// Lee si el PR esta en la merge queue y su id de nodo (TASK-173).
const CONSULTA_COLA: &str = "query($dueno:String!,$nombre:String!,$numero:Int!){repository(owner:$dueno,name:$nombre){pullRequest(number:$numero){id isInMergeQueue mergeQueueEntry{position}}}}";

/// Encola el PR con el head evaluado (TASK-173).
const MUTACION_ENCOLAR: &str = "mutation($id:ID!,$sha:GitObjectID!){enqueuePullRequest(input:{pullRequestId:$id,expectedHeadOid:$sha}){mergeQueueEntry{position}}}";

/// Respuesta GraphQL: `data` y `errors`.
#[derive(Deserialize)]
struct GraphqlApi<T> {
    data: Option<T>,
    #[serde(default)]
    errors: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct DatosPrGraphql {
    repository: Option<RepoGraphql>,
}

#[derive(Deserialize)]
struct RepoGraphql {
    #[serde(rename = "pullRequest")]
    pull_request: Option<PrGraphql>,
}

#[derive(Deserialize)]
struct PrGraphql {
    id: String,
    #[serde(rename = "isInMergeQueue", default)]
    is_in_merge_queue: bool,
    #[serde(rename = "mergeQueueEntry")]
    merge_queue_entry: Option<EntradaColaGraphql>,
}

#[derive(Deserialize)]
struct EntradaColaGraphql {
    position: Option<u64>,
}

#[derive(Deserialize)]
struct DatosEncolar {
    #[serde(rename = "enqueuePullRequest")]
    enqueue_pull_request: Option<EncoladoGraphql>,
}

#[derive(Deserialize)]
struct EncoladoGraphql {
    #[serde(rename = "mergeQueueEntry")]
    merge_queue_entry: Option<EntradaColaGraphql>,
}

impl Plataforma for GitHub {
    fn url_pr(&self, pr: u64) -> Option<String> {
        // Solo la API publica: GitHub Enterprise tiene otro host web.
        (*self.con.base() == Base::github())
            .then(|| format!("https://github.com/{}/pull/{pr}", self.repo))
    }

    fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
        let leer = || {
            let (_, ruta) = self.ep(&Endpoint::TodosLosPrsAbiertos);
            let prs: Vec<PrListaApi> =
                self.con
                    .leer_paginas(PRS_ABIERTOS, rol, "pull_requests:read", ruta, |c| {
                        self.con.parsear(PRS_ABIERTOS, c)
                    })?;
            Ok(prs
                .into_iter()
                .map(|p| PrLeido {
                    propio: p.propio(),
                    numero: p.number,
                    rama: p.head.nombre,
                    base: p.base.nombre,
                    sha: p.head.sha,
                    borrador: p.draft,
                })
                .collect())
        };
        operaciones::prs_abiertos(rol, leer, || {
            self.con.invalida_por(PRS_ABIERTOS, &t::SHA_DE_PR_ABIERTO)
        })
    }

    fn abrir_pr(&self, rama: &str, base: &str, titulo: &str, cuerpo: &str) -> Informe {
        operaciones::abrir_pr(self, rama, base, titulo, cuerpo)
    }

    fn estado_puertas(&self, rol: Rol, pr: u64, modelo: &ModeloPuertas) -> Informe {
        let op = puertas::ESTADO_PUERTAS;
        if let Err(i) = entrada_estado(rol, || self.exigir_persona(op)) {
            return i;
        }
        // Dos alcances unidos por una conjuncion: se traduce (IMP-1 de F2-8).
        let permiso = &t::PERMISO_PR_Y_CHECKS;
        let p: PrApi = match self.con.leer(op, rol, permiso, self.ep(&Endpoint::Pr(pr))) {
            Ok(p) => p,
            Err(i) => return i,
        };
        if let Err(i) = segun_estado(op, pr, p.merged, p.state == "open", &t::PR_CERRADO_REABRE) {
            return i;
        }
        if !rama_valida(&p.base.nombre) || !es_sha(&p.head.sha) {
            return self.con.invalida_por(op, &t::RAMA_BASE_O_SHA);
        }
        let r = match self.con.pedir(
            op,
            rol,
            self.ep(&Endpoint::ReglasRama(&p.base.nombre)),
            None,
        ) {
            Ok(r) => r,
            Err(i) => return i,
        };
        let plan_da_reglas = !es_aviso_de_plan(&r);
        if plan_da_reglas && !r.exito() {
            return self.con.traducir(op, rol, permiso, &r);
        }
        if !plan_da_reglas
            && let Some(g) = modelo
                .exigir_impuestas
                .iter()
                .find(|g| GARANTIAS_DE_RULESETS.contains(&g.as_str()))
        {
            return puertas::rechazada_por_plan(pr, g);
        }
        let (_, ruta) = self.ep(&Endpoint::CheckRuns(&p.head.sha));
        let runs: Vec<CheckRunApi> = match self.con.leer_paginas(op, rol, permiso, ruta, |c| {
            self.con
                .parsear::<CheckRunsApi>(op, c)
                .map(|x| x.check_runs)
        }) {
            Ok(v) => v,
            Err(i) => return i,
        };
        // La API da los check-runs del mas nuevo al mas viejo: cuenta el
        // primero de cada nombre que publico su origen (integration_id).
        let checks = modelo
            .checks
            .iter()
            .map(|(nombre, origen)| {
                let estado = runs
                    .iter()
                    .find(|r| &r.name == nombre && r.app.as_ref().is_some_and(|a| a.id == *origen))
                    .map_or(EstadoCheck::Pendiente, |r| {
                        if r.status != "completed" {
                            EstadoCheck::Pendiente
                        } else if matches!(
                            r.conclusion.as_deref(),
                            Some("success" | "neutral" | "skipped")
                        ) {
                            // GitHub da por cumplido un check obligatorio
                            // que acaba neutral o saltado.
                            EstadoCheck::Ok
                        } else {
                            EstadoCheck::Fallo
                        }
                    });
                (nombre.clone(), estado)
            })
            .collect();
        let (_, ruta) = self.ep(&Endpoint::Reviews(pr));
        let reviews: Vec<ReviewApi> = match self
            .con
            .leer_paginas(op, rol, permiso, ruta, |c| self.con.parsear(op, c))
        {
            Ok(v) => v,
            Err(i) => return i,
        };
        let aprobadas: Vec<Usuario> = aprobadores(reviews).into_iter().map(|(u, _)| u).collect();
        let aprobaciones = aprobadas
            .iter()
            .filter(|u| u.es_persona(self.con.personas()))
            .count();
        puertas::evaluar(&Lecturas {
            pr,
            checks,
            aprobaciones,
            ignoradas: aprobadas.len() - aprobaciones,
            al_dia: p.mergeable_state.as_deref() != Some("behind"),
            // `unknown` (GitHub aun calculando) no se da por conflicto:
            // `merge-pr` lo vuelve a comprobar en la plataforma (405).
            sin_conflictos: p.mergeable_state.as_deref() != Some("dirty"),
        })
    }

    fn leer_revision(&self, rol: Rol, pr: u64, origen: u64) -> Paso<RevisionPublicada> {
        let op = LEER_REVISION;
        sin_revisor(op, rol)?;
        let permiso = &t::PERMISO_PR_Y_CHECKS;
        let p: PrApi = self
            .con
            .leer(op, rol, permiso, self.ep(&Endpoint::Pr(pr)))?;
        if !es_sha(&p.head.sha) {
            return Err(self.con.invalida_por(op, &t::RAMA_BASE_O_SHA));
        }
        let (_, ruta) = self.ep(&Endpoint::CheckRuns(&p.head.sha));
        let runs: Vec<ronda::CheckRun> = self.con.leer_paginas(op, rol, permiso, ruta, |c| {
            self.con
                .parsear::<CheckRunsRevision>(op, c)
                .map(|x| x.check_runs)
        })?;
        // Como `estado-puertas`: el mas nuevo de ese nombre que publico su
        // origen, y solo si ya termino (la misma regla que la ronda
        // siguiente, F6-6).
        let Some(check) = ronda::revision_de_origen(runs, origen) else {
            return Err(Informe::nuevo(op, Resultado::Esperando)
                .con("pr", pr.to_string())
                .con("motivo", "sin-check")
                .diagnostico(
                    Mensaje::nuevo(&t::REVISION_SIN_CHECK)
                        .con("pr", pr.to_string())
                        .con("origen", origen.to_string())
                        .con("sha", corto(&p.head.sha)),
                ));
        };
        let (_, ruta) = self.ep(&Endpoint::Anotaciones(check.id));
        let crudos: Vec<Option<String>> = self.con.leer_paginas(op, rol, permiso, ruta, |c| {
            self.con
                .parsear::<Vec<AnotacionApi>>(op, c)
                .map(|v| v.into_iter().map(|a| a.raw_details).collect())
        })?;
        let salida = check.output.unwrap_or_default();
        let conclusion = check.conclusion.unwrap_or_default();
        let titulo = salida.title.unwrap_or_default();
        // Cada `raw_details` es un aceptado que escribio `tc2 hallazgos
        // veredicto` y el titulo casa con la conclusion y con ellos: un lote
        // de anotaciones que no llego, o un check alterado, falla cerrado en
        // vez de dar un informe incoherente (la misma lectura que la
        // revision local, TASK-209a).
        let crudos: Vec<Option<&str>> = crudos.iter().map(Option::as_deref).collect();
        let aceptados = crate::hallazgos::aceptados_de_check(&titulo, &conclusion, &crudos)
            .map_err(|_| self.con.invalida_por(op, &t::RAW_DETAILS_REVISION))?;
        Ok(RevisionPublicada {
            sha: p.head.sha,
            conclusion,
            titulo,
            resumen: salida.summary.unwrap_or_default(),
            aceptados,
        })
    }

    fn verificacion_de_rama(&self, rol: Rol, rama: &str) -> Paso<Option<(u64, Vec<String>)>> {
        let op = VERIFICACION_DE_RAMA;
        sin_revisor(op, rol)?;
        if !rama_valida(rama) {
            return Err(self.con.invalida_por(op, &t::RAMA_NO_VALIDA));
        }
        let permiso = &t::PERMISO_PR_Y_CHECKS;
        // El mas reciente del propio repo (API: created desc).
        let Some(pr) = self.prs_propios_de_rama(op, rol, rama)?.into_iter().next() else {
            return Ok(None);
        };
        let (_, ruta) = self.ep(&Endpoint::CommitsDelPr(pr.number));
        let commits: Vec<CommitDePrApi> = self
            .con
            .leer_paginas(op, rol, permiso, ruta, |c| self.con.parsear(op, c))?;
        let mut resumenes = Vec::new();
        for c in &commits {
            if !es_sha(&c.sha) {
                return Err(self.con.invalida_por(op, &t::SHA_DE_PR_ABIERTO));
            }
            let (_, ruta) = self.ep(&Endpoint::CheckRuns(&c.sha));
            let runs: Vec<ronda::CheckRun> =
                self.con.leer_paginas(op, rol, permiso, ruta, |cuerpo| {
                    self.con
                        .parsear::<CheckRunsRevision>(op, cuerpo)
                        .map(|x| x.check_runs)
                })?;
            for run in runs {
                let app = run.app.as_ref().map(|a| a.id);
                if run.name != "verificacion"
                    || app != Some(puertas::ID_ACTIONS)
                    || run.status != "completed"
                    || run.conclusion.as_deref() != Some("success")
                {
                    continue;
                }
                if let Some(s) = run.output.and_then(|o| o.summary) {
                    resumenes.push(s);
                }
            }
        }
        Ok(Some((pr.number, resumenes)))
    }

    fn pr_mergeado(&self, rol: Rol, rama: &str, base: &str, merge: &str) -> Paso<u64> {
        let op = PR_MERGEADO;
        sin_revisor(op, rol)?;
        if !rama_valida(rama) || !rama_valida(base) {
            return Err(self.con.invalida_por(op, &t::RAMA_NO_VALIDA));
        }
        let candidatos: Vec<u64> = self
            .prs_propios_de_rama(op, rol, rama)?
            .into_iter()
            .filter(|p| {
                p.merged_at.is_some()
                    && p.head.nombre == rama
                    && p.base.nombre == base
                    && p.merge_commit_sha.as_deref() == Some(merge)
            })
            .map(|p| p.number)
            .collect();
        let diag = |texto| {
            Mensaje::nuevo(texto)
                .con("rama", rama)
                .con("base", base)
                .con("merge", corto(merge))
        };
        match candidatos.as_slice() {
            [n] => Ok(*n),
            [] => Err(Informe::nuevo(op, Resultado::Rechazada)
                .con("motivo", "sin-pr-mergeado")
                .diagnostico(diag(&t::SIN_PR_MERGEADO))),
            varios => {
                let prs: Vec<String> = varios.iter().map(u64::to_string).collect();
                Err(Informe::nuevo(op, Resultado::Rechazada)
                    .con("motivo", "pr-mergeado-ambiguo")
                    .con_lista("prs", prs.clone())
                    .diagnostico(diag(&t::PR_MERGEADO_AMBIGUO).con("prs", prs.join(","))))
            }
        }
    }

    fn espejo_tablero(&self, titulo: &str, cuerpo: &str) -> Informe {
        operaciones::espejo(self, self.con.personas(), titulo, cuerpo)
    }

    fn merge_pr(&self, pr: u64, sha: &str) -> Informe {
        if let Err(i) = entrada_merge(sha, || self.exigir_persona(MERGE_PR)) {
            return i;
        }
        self.merge_con(MERGE_PR, Rol::Persona, pr, sha, None)
    }

    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str, base: &str) -> Informe {
        let lote = EnLote { tarea, base };
        if let Err(i) = entrada_integrar(sha, lote) {
            return i;
        }
        self.merge_con(INTEGRAR_EN_LOTE, Rol::Agente, pr, sha, Some(lote))
    }

    fn leer_puertas(&self, rol: Rol, rama: &str) -> Paso<ReglasLeidas> {
        operaciones::leer_puertas(
            rol,
            rama,
            || self.rulesets(rol),
            |rs, rama, checks| self.puertas_de_rama(rol, rama, rs.as_deref(), checks),
        )
    }

    fn leer_puertas_de(
        &self,
        rol: Rol,
        ramas: &[&str],
        checks_de: &str,
    ) -> Vec<Paso<ReglasLeidas>> {
        // Los rulesets son del repo: valen para todas las ramas.
        operaciones::leer_en_lote(
            rol,
            ramas,
            checks_de,
            || self.rulesets(rol),
            |rs, rama, checks| self.puertas_de_rama(rol, rama, rs.as_deref(), checks),
        )
    }

    fn leer_permisos_ci(&self) -> Informe {
        if let Err(i) = self.exigir_persona(LEER_PERMISOS_CI) {
            return i;
        }
        let p: PermisosApi = match self.con.leer(
            LEER_PERMISOS_CI,
            Rol::Persona,
            PERMISO_PERMISOS_CI,
            self.ep(&Endpoint::PermisosWorkflow),
        ) {
            Ok(p) => p,
            Err(i) => return i,
        };
        let permisos = errores::sanear(&p.default_workflow_permissions);
        if p.can_approve_pull_request_reviews {
            Informe::nuevo(LEER_PERMISOS_CI, Resultado::Rechazada)
                .con("motivo", "ci-puede-aprobar")
                .con("permisos", permisos)
                .diagnostico(&t::CI_PUEDE_APROBAR)
        } else {
            Informe::nuevo(LEER_PERMISOS_CI, Resultado::Ok)
                .con("ci-aprueba", "false")
                .con("permisos", permisos)
        }
    }

    fn firma_commit(&self, sha: &str) -> Paso<Firma> {
        if !es_sha(sha) {
            return Err(uso(FIRMA_COMMIT, "sha-invalido", &t::SHA_COMPLETO));
        }
        let c: CommitApi = self.con.leer(
            FIRMA_COMMIT,
            Rol::Agente,
            "contents:read",
            self.ep(&Endpoint::Commit(sha)),
        )?;
        Ok(firma_de(c))
    }

    fn identidad(&self, rol: Rol) -> Paso<Usuario> {
        self.con.identidad(rol, || {
            self.con
                .leer::<UsuarioApi>(
                    IDENTIDAD,
                    rol,
                    &t::PERMISO_NINGUNO,
                    self.ep(&Endpoint::Usuario),
                )
                .map(Usuario::from)
        })
    }

    fn proveedor(&self) -> Option<Proveedor> {
        Some(Proveedor::GitHub)
    }

    fn entorno_push(
        &self,
        url_remoto: &str,
    ) -> Paso<Vec<(std::ffi::OsString, std::ffi::OsString)>> {
        super::entorno_git::entorno_push(&self.con, url_remoto)
    }

    fn leer_plan(&self, rol: Rol) -> Paso<PlanObservado> {
        sin_revisor(LEER_PLAN, rol)?;
        let r: RepoPlanApi = self.con.leer(
            LEER_PLAN,
            rol,
            PERMISO_LEER_PUERTAS,
            self.ep(&Endpoint::Repo),
        )?;
        Ok(PlanObservado::GitHub {
            // `internal` (Enterprise) cuenta como privado.
            publico: !r.private && r.visibility.as_deref().is_none_or(|v| v == "public"),
            organizacion: r.owner.tipo == "Organization",
        })
    }

    fn preparar_puertas(&self, ps: &[Puerta], origenes: &Origenes) -> Paso<PuertasLeidas> {
        let op = puertas::APLICAR_PUERTAS;
        self.exigir_persona(op)?;
        // Sin rulesets en el plan (403 con aviso), `rechazada motivo=plan`.
        let existentes = self.rulesets_de(op, Rol::Persona, PERMISO_APLICAR_PUERTAS)?;
        // D2: cada check, ya publicado por su App en la cabeza de `develop`.
        let runs = self.checks_de_cabeza(op, Rol::Persona, "develop")?;
        let vistos: Vec<(String, u64)> = runs
            .into_iter()
            .filter_map(|r| r.app.map(|a| (r.name, a.id)))
            .collect();
        let faltan = puertas::no_vistos(origenes, &vistos);
        if !faltan.is_empty() {
            return Err(puertas::sin_origen_visto(faltan));
        }
        // Lo existente se reconoce por el nombre y no se compara: no se
        // toca (D3), asi que da igual si difiere.
        Ok(PuertasLeidas {
            puertas: ps
                .iter()
                .map(|p| {
                    let n = p.nombre_completo();
                    let e = if existentes.contains(&n) {
                        EstadoPuerta::Existe
                    } else {
                        EstadoPuerta::Falta
                    };
                    (n, e)
                })
                .collect(),
            notas: Vec::new(),
        })
    }

    fn aplicar_puertas(&self, ps: &[Puerta], origenes: &Origenes) -> Informe {
        let op = puertas::APLICAR_PUERTAS;
        let leidas = match self.preparar_puertas(ps, origenes) {
            Ok(l) => l,
            Err(i) => return i,
        };
        aplicar_en_lote(ps, &leidas, |p, _escrito| {
            let cuerpo = puertas::ruleset_github(p, Some(origenes));
            if cuerpo.get("_nota").is_some() {
                // Nunca se envia un check sin su `integration_id`.
                return Err(puertas::sin_origen_visto(
                    p.checks
                        .iter()
                        .filter(|c| origenes.de(c).is_none())
                        .map(|c| (*c).to_owned())
                        .collect(),
                ));
            }
            let r = self.con.pedir(
                op,
                Rol::Persona,
                self.ep(&Endpoint::CrearRuleset),
                Some(&cuerpo.to_string()),
            )?;
            if r.exito() {
                return Ok(Creada::Nueva);
            }
            // 422: el nombre ya existe si otro llego antes; se relee.
            if r.estado == 422
                && self
                    .rulesets_de(op, Rol::Persona, PERMISO_APLICAR_PUERTAS)
                    .is_ok_and(|v| v.contains(&p.nombre_completo()))
            {
                return Ok(Creada::YaExistia);
            }
            Err(self
                .con
                .traducir(op, Rol::Persona, PERMISO_APLICAR_PUERTAS, &r))
        })
    }
}

impl GitHub {
    /// Los check-runs de la cabeza de `rama` (TASK-254): los de su SHA y, si
    /// la cabeza es un merge commit (exactamente dos padres), los de su
    /// segundo padre directo, la cabeza del PR integrado. GitHub no copia al
    /// merge commit los checks del PR. Nunca se mira el primer padre ni se
    /// baja por la historia: un carril viejo no vale como visto.
    fn checks_de_cabeza(&self, op: &str, rol: Rol, rama: &str) -> Paso<Vec<CheckRunApi>> {
        let c: CommitApi =
            self.con
                .leer(op, rol, "contents:read", self.ep(&Endpoint::Commit(rama)))?;
        let por_sha = |sha: &str| -> Paso<Vec<CheckRunApi>> {
            let (_, ruta) = self.ep(&Endpoint::CheckRuns(sha));
            self.con.leer_paginas(op, rol, PERMISO_CHECKS, ruta, |p| {
                self.con
                    .parsear::<CheckRunsApi>(op, p)
                    .map(|x| x.check_runs)
            })
        };
        let mut runs = match c.sha.as_deref() {
            Some(sha) => por_sha(sha)?,
            None => Vec::new(),
        };
        if let [_, segundo] = c.parents.as_slice() {
            runs.extend(por_sha(&segundo.sha)?);
        }
        Ok(runs)
    }

    /// Los nombres de todos los rulesets del repo para `leer-puertas`,
    /// paginados ([`GitHub::rulesets_de`]); `None` si el plan no los da (el
    /// 403 de plan, que en `leer-puertas` no es un fallo). Un 403 que ademas
    /// es limite de peticiones es `agotada`.
    fn rulesets(&self, rol: Rol) -> Paso<Option<Vec<String>>> {
        match self.rulesets_de(LEER_PUERTAS, rol, PERMISO_LEER_PUERTAS) {
            Err(i) if i.resultado == Resultado::Rechazada && i.valor("motivo") == Some("plan") => {
                Ok(None)
            }
            r => r.map(Some),
        }
    }

    /// Los nombres de todos los rulesets del repo para `op`, paginados; el
    /// 403 de plan es su `rechazada motivo=plan` (`errores::traducir`).
    fn rulesets_de(&self, op: &str, rol: Rol, permiso: &'static str) -> Paso<Vec<String>> {
        let (_, ruta) = self.ep(&Endpoint::Rulesets);
        let rulesets: Vec<RulesetApi> = self
            .con
            .leer_paginas(op, rol, permiso, ruta, |c| self.con.parsear(op, c))?;
        Ok(rulesets.into_iter().map(|r| r.name).collect())
    }

    /// Las reglas de `rama` con los `rulesets` ya leidos (`None`: el plan no
    /// los da, 403 con aviso, y no se sigue leyendo); los check-runs de su
    /// cabeza solo `con_checks`.
    fn puertas_de_rama(
        &self,
        rol: Rol,
        rama: &str,
        rulesets: Option<&[String]>,
        con_checks: bool,
    ) -> Paso<ReglasLeidas> {
        let Some(rulesets) = rulesets else {
            return Ok(ReglasLeidas {
                plan_da_reglas: false,
                ..ReglasLeidas::default()
            });
        };
        let reglas: Vec<ReglaApi> = self.con.leer(
            LEER_PUERTAS,
            rol,
            PERMISO_LEER_PUERTAS,
            self.ep(&Endpoint::ReglasRama(rama)),
        )?;
        let parametros = |tipo: &'static str| {
            reglas
                .iter()
                .filter(move |r| r.tipo == tipo)
                .filter_map(|r| r.parameters.as_ref())
        };
        let aprobaciones = parametros("pull_request")
            .filter_map(|p| p.required_approving_review_count)
            .max()
            .unwrap_or(0);
        let descartar_viejas =
            parametros("pull_request").any(|p| p.dismiss_stale_reviews_on_push == Some(true));
        let ultimo_push =
            parametros("pull_request").any(|p| p.require_last_push_approval == Some(true));
        let requeridos: Vec<String> = parametros("required_status_checks")
            .flat_map(|p| p.required_status_checks.iter().map(|c| c.context.clone()))
            .collect();
        // Los check-runs de la cabeza de la rama y, si es un merge commit, de
        // su segundo padre (`checks_de_cabeza`). Si no se pueden leer, no se
        // supone nada y se dice por que (H3 de TASK-035).
        let (publicados, fallo_checks) = if con_checks {
            match self.checks_de_cabeza(LEER_PUERTAS, rol, rama) {
                Ok(v) => (Some(v.into_iter().map(|r| r.name).collect()), None),
                Err(i) => (None, Some(FalloLectura::de(&i, PERMISO_CHECKS))),
            }
        } else {
            (None, None)
        };
        Ok(ReglasLeidas {
            plan_da_reglas: true,
            rulesets: rulesets.to_vec(),
            reglas_rama: reglas.into_iter().map(|r| r.tipo).collect(),
            aprobaciones,
            checks_requeridos: Some(requeridos),
            todos_los_checks: false,
            checks_publicados: publicados,
            fallo_checks,
            descartar_viejas,
            ultimo_push,
        })
    }
}

/// El doble HTTP de los tests de integracion, el mismo fichero. Fuera de
/// `mod tests`: alli la ruta pasaria por `src/plataforma/github/tests/`, que
/// no existe, y en Linux y macOS `cargo fmt` no la resuelve (TASK-114).
#[cfg(test)]
#[path = "../../tests/comun/http_mock.rs"]
#[allow(dead_code, clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod http_mock;

#[cfg(test)]
mod tests {
    use super::*;

    /// TASK-198: la URL web del PR de GitHub sale de la ruta guardada en el
    /// adaptador (/pull/N, sin .git); fuera de la API publica, None.
    #[test]
    #[allow(clippy::panic)]
    fn url_pr_de_github_sale_del_repo_guardado() {
        let adaptador = |base: Base| {
            GitHub::nuevo(
                base,
                "dueno/repo.js",
                Box::new(super::super::CredencialesFijas::nuevas()),
                Personas::default(),
            )
            .unwrap_or_else(|i| panic!("{}", i.linea()))
        };
        assert_eq!(
            adaptador(Base::github()).url_pr(7).as_deref(),
            Some("https://github.com/dueno/repo.js/pull/7")
        );
        for otra in [
            "https://ghe.empresa.com/api/v3",
            "https://api.github.com:8443",
            "http://127.0.0.1:9",
        ] {
            let base = Base::nueva(otra).unwrap_or_else(|_| panic!("base"));
            assert_eq!(adaptador(base).url_pr(7), None, "{otra}");
        }
    }

    #[test]
    fn repo_invalido_es_uso() {
        for repo in ["o", "o/r/s", "o/..", "o/r?x", "/r"] {
            let r = GitHub::nuevo(
                Base::github(),
                repo,
                Box::new(super::super::CredencialesFijas::nuevas()),
                Personas::default(),
            );
            assert!(r.is_err_and(|i| i.resultado == Resultado::Uso), "{repo}");
        }
    }

    use super::http_mock;

    const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn importante(id: &str) -> String {
        let raw = serde_json::json!({
            "revisora": "rev:a",
            "hallazgo": {
                "id": id, "severidad": "IMPORTANTE", "clase": "contrato",
                "fichero": "src/a.rs", "linea": 3, "descripcion": "d",
                "evidencia": {"tipo": "borde", "entrada": "x", "esperado": "1", "obtenido": "2"}
            }
        })
        .to_string();
        serde_json::json!({"path": "src/a.rs", "start_line": 3, "raw_details": raw}).to_string()
    }

    /// `leer-revision` con un check `revision-ia` de conclusion
    /// `conclusion`, titulo `titulo` y esas anotaciones.
    #[allow(clippy::panic)]
    fn leer(conclusion: &str, titulo: &str, anotaciones: &[String]) -> Paso<RevisionPublicada> {
        use http_mock::{Mock, Simulada};
        let mock = Mock::nuevo();
        mock.responder(
            "GET",
            "/repos/o/r/pulls/12",
            Simulada::json(
                200,
                &format!(
                    "{{\"number\":12,\"state\":\"open\",\"merged\":false,\"mergeable_state\":\"clean\",\"head\":{{\"ref\":\"feature/x\",\"sha\":\"{SHA}\"}},\"base\":{{\"ref\":\"develop\",\"sha\":\"{SHA}\"}}}}"
                ),
            ),
        );
        let run = serde_json::json!({
            "id": 5, "name": "revision-ia", "app": {"id": 99001}, "status": "completed",
            "conclusion": conclusion, "output": {"title": titulo, "summary": "resumen"}
        });
        mock.responder(
            "GET",
            &format!("/repos/o/r/commits/{SHA}/check-runs"),
            Simulada::json(200, &format!("{{\"check_runs\":[{run}]}}")),
        );
        mock.responder(
            "GET",
            "/repos/o/r/check-runs/5/annotations",
            Simulada::json(200, &format!("[{}]", anotaciones.join(","))),
        );
        let gh = GitHub::nuevo(
            Base::nueva(&mock.base()).unwrap_or_else(|_| panic!("base")),
            "o/r",
            Box::new(
                super::super::CredencialesFijas::nuevas()
                    .con(Rol::Agente, super::super::Secreto::nuevo("ghp_prueba")),
            ),
            Personas::default(),
        )
        .unwrap_or_else(|i| panic!("{}", i.linea()));
        gh.leer_revision(Rol::Agente, 12, 99001)
    }

    /// MEN-1 de la ronda 1 de TASK-051: el titulo del check tiene que casar
    /// con su conclusion y con los aceptados de sus anotaciones; si no,
    /// `respuesta-invalida` (falla cerrado) en vez de un informe incoherente.
    #[test]
    #[allow(clippy::panic)]
    fn leer_revision_exige_que_el_titulo_case_con_las_anotaciones() {
        let _serie = http_mock::serie();
        let una = [importante("I1")];
        let r = leer(
            "failure",
            "revision-ia: rojo (criticos=0 importantes=1 menores=0)",
            &una,
        )
        .unwrap_or_else(|i| panic!("{}", i.linea()));
        assert_eq!(r.aceptados.len(), 1);
        // El fallback de `publicar` sin veredicto: incompleta sin anotaciones.
        let r = leer(
            "failure",
            "revision-ia: incompleta (sin veredicto de validar)",
            &[],
        );
        assert!(r.is_ok(), "{:?}", r.err().map(|i| i.linea()));
        let malos: [(&str, &str, &[String]); 5] = [
            // El titulo dice mas de lo que llego (un lote perdido).
            (
                "success",
                "revision-ia: rojo (criticos=3 importantes=2 menores=0)",
                &[],
            ),
            (
                "failure",
                "revision-ia: rojo (criticos=3 importantes=2 menores=0)",
                &[],
            ),
            // Recuentos que no son los de las anotaciones.
            (
                "failure",
                "revision-ia: rojo (criticos=0 importantes=2 menores=0)",
                &una,
            ),
            // Conclusion que no es la del dictamen.
            (
                "success",
                "revision-ia: rojo (criticos=0 importantes=1 menores=0)",
                &una,
            ),
            // Verde con un IMPORTANTE abierto.
            (
                "success",
                "revision-ia: verde (criticos=0 importantes=1 menores=0)",
                &una,
            ),
        ];
        for (conclusion, titulo, anotaciones) in malos {
            let i = leer(conclusion, titulo, anotaciones)
                .err()
                .unwrap_or_else(|| panic!("aceptado: {conclusion} {titulo}"));
            assert_eq!(
                i.linea(),
                "leer-revision error motivo=respuesta-invalida",
                "{conclusion} {titulo}"
            );
        }
    }
}
