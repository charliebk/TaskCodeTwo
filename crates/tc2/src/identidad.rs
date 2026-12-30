//! Identidad de la persona (F2-13, RR-12): el «quien» de una tarea es la
//! cuenta de GitHub o GitLab autenticada, no un texto libre.
//!
//! - Con terminal, la persona se identifica por la API con su token
//!   (`GET /user` por el puerto [`Plataforma`], sin `gh` ni `glab`, F1-14):
//!   tiene que ser `User`, no `web-flow` y estar en `.taskcode/personas.yml`
//!   por su `id` (F1-6, decision 3). `tc2 identidad` la guarda en la cache
//!   local.
//! - Sin terminal, quien ejecuta es el agente, en nombre de la persona de la
//!   cache (D3, RN-06): no pide nada a la red y su transicion lleva
//!   `decidido_por: agente`. Sin cache, caducada (7 dias) o de otra
//!   plataforma, se rechaza pidiendo `tc2 identidad`.
//! - Sin plataforma reconocida no hay identidad (D4): no hay vuelta a texto
//!   libre.
//!
//! La cache vive en `<git-common-dir>/taskcodetwo/identidad.yml`
//! ([`crate::huella`]): no se commitea y la
//! comparten los worktrees del clon. Editarla no aprueba nada: la aprobacion
//! sigue siendo la firma de F1-6/F4-2 (riesgo aceptado en el plan).

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::config;
use crate::contrato::{Informe, Resultado};
use crate::git::{self, Git, Paso, Subcomando};
use crate::i18n::catalogo::identidad as t;
use crate::i18n::{Mensaje, Texto};
use crate::plataforma::personas::RUTA as RUTA_PERSONAS;
use crate::plataforma::{
    Credenciales, Destino, GitHub, GitLab, Personas, Plataforma, PrAbierto, Proveedor, Rol,
    Usuario, de_entorno, detectar,
};
use crate::tarea::Asignado;

/// Nombre de la orden y de la operacion en la linea.
pub const NOMBRE: &str = "identidad";

/// Vigencia de la identidad guardada: 7 dias desde que se verifico (D2).
pub const TTL_SEGUNDOS: u64 = 7 * 24 * 60 * 60;

/// Margen para un reloj adelantado: una cache «del futuro» mas alla de esto
/// no vale.
const MARGEN_RELOJ: u64 = 5 * 60;

/// Tamano maximo de la cache que se lee (la que escribe `tc2` ocupa menos
/// de 400 bytes).
pub const LIMITE_CACHE: u64 = 64 * 1024;

/// Cuenta de la plataforma que puede llevar tareas: persona de la lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cuenta {
    /// Plataforma de la cuenta (los `id` de GitHub y GitLab no se comparan).
    pub proveedor: Proveedor,
    /// Id numerico.
    pub id: u64,
    /// Login (para ensenar).
    pub login: String,
}

/// Quien ejecuta una operacion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Quien {
    /// La persona, verificada ahora por la API con su token (terminal).
    Persona(Cuenta),
    /// El agente, sin terminal, en nombre de la persona de la cache.
    Agente(Cuenta),
}

impl Quien {
    /// La cuenta de la persona (la propia o en cuyo nombre actua el agente).
    pub fn cuenta(&self) -> &Cuenta {
        match self {
            Self::Persona(c) | Self::Agente(c) => c,
        }
    }

    /// Valor de `decidido_por` de la transicion.
    pub fn decidido_por(&self) -> &'static str {
        match self {
            Self::Persona(_) => "persona",
            Self::Agente(_) => "agente",
        }
    }

    /// El `asignado_a` que escribe una toma: siempre la persona, nunca un
    /// texto.
    pub fn asignado(&self) -> Asignado {
        let c = self.cuenta();
        Asignado::Persona {
            id: c.id,
            login: c.login.clone(),
        }
    }
}

/// Por que una cuenta no puede llevar una tarea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoAsignable {
    /// Cuenta `Bot`.
    Bot,
    /// Otro tipo que no es `User` ni `Bot` (`Organization`, `Mannequin`).
    NoPersona,
    /// `web-flow`, la cuenta de la web de GitHub.
    WebFlow,
    /// No esta en `.taskcode/personas.yml`.
    FueraDeLista,
    /// La API dio un login vacio o con espacios o controles.
    LoginNoValido,
}

impl NoAsignable {
    /// Valor de `cuenta=` en la linea.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Bot => "bot",
            Self::NoPersona => "no-persona",
            Self::WebFlow => "web-flow",
            Self::FueraDeLista => "fuera-de-lista",
            Self::LoginNoValido => "login-no-valido",
        }
    }

    /// El rechazo, con el arreglo para la persona.
    pub fn informe(self, u: &Usuario) -> Informe {
        let login = crate::plataforma::errores::sanear(&u.login);
        let m = match self {
            Self::Bot => Mensaje::nuevo(&t::CUENTA_BOT).con("login", login),
            Self::NoPersona => Mensaje::nuevo(&t::CUENTA_NO_PERSONA)
                .con("login", login)
                .con("tipo", crate::plataforma::errores::sanear(&u.tipo)),
            Self::WebFlow => Mensaje::nuevo(&t::CUENTA_WEB_FLOW),
            Self::FueraDeLista => Mensaje::nuevo(&t::CUENTA_FUERA_DE_LISTA)
                .con("login", login)
                .con("id", u.id.to_string())
                .con("ruta", RUTA_PERSONAS)
                .con("base", config::BASE),
            Self::LoginNoValido => Mensaje::nuevo(&t::LOGIN_DE_LA_API)
                .con("login", login)
                .con("id", u.id.to_string()),
        };
        Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "identidad")
            .con("rol", "persona")
            .con("cuenta", self.nombre())
            .diagnostico(m)
    }
}

/// La cuenta `u` de `proveedor`, si puede llevar tareas: `User`, no
/// `web-flow` y en la lista por su `id`. Una cuenta `Bot` nunca llega a
/// `asignado_a`.
pub fn asignable(
    u: &Usuario,
    personas: &Personas,
    proveedor: Proveedor,
) -> Result<Cuenta, NoAsignable> {
    cuenta_de_persona(u, proveedor, Some(personas))
}

/// Las comprobaciones de [`asignable`]; con `personas` a `None` no se mira
/// la lista (solo `tc2 identidad` sin `personas.yml`, que no autoriza nada:
/// RR-04, la lista se sigue exigiendo al usar la identidad).
fn cuenta_de_persona(
    u: &Usuario,
    proveedor: Proveedor,
    personas: Option<&Personas>,
) -> Result<Cuenta, NoAsignable> {
    match u.tipo.as_str() {
        "User" => {}
        "Bot" => return Err(NoAsignable::Bot),
        _ => return Err(NoAsignable::NoPersona),
    }
    if u.login == "web-flow" {
        return Err(NoAsignable::WebFlow);
    }
    if personas.is_some_and(|p| !p.contiene(u.id)) {
        return Err(NoAsignable::FueraDeLista);
    }
    // El mismo criterio de login que `asignado_a` (un login que la tarea no
    // podria guardar no se acepta aqui).
    Asignado::persona(u.id, &u.login).ok_or(NoAsignable::LoginNoValido)?;
    Ok(Cuenta {
        proveedor,
        id: u.id,
        login: u.login.clone(),
    })
}

/// Identidad guardada en la cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guardada {
    /// La cuenta.
    pub cuenta: Cuenta,
    /// Cuando se verifico por la API, en segundos desde 1970.
    pub verificado: u64,
}

impl Guardada {
    /// Si sigue valiendo en `ahora`: menos de 7 dias y no del futuro.
    pub fn vigente(&self, ahora: u64) -> bool {
        self.verificado <= ahora.saturating_add(MARGEN_RELOJ)
            && ahora.saturating_sub(self.verificado) < TTL_SEGUNDOS
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GuardadaCruda {
    proveedor: String,
    id: u64,
    login: String,
    verificado: u64,
}

/// Cache local de la identidad (`<git-common-dir>/taskcodetwo/identidad.yml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cache {
    ruta: PathBuf,
}

impl Cache {
    /// La cache del repo cuya carpeta comun es `comun`.
    pub fn en(comun: &Path) -> Self {
        Self {
            ruta: crate::huella::en_comun(comun).join(crate::huella::FICHERO_IDENTIDAD),
        }
    }

    /// Ruta del fichero.
    pub fn ruta(&self) -> &Path {
        &self.ruta
    }

    /// Lo guardado; `None` si no hay o no se entiende (se trata como si no
    /// hubiera: hay que volver a lanzar `tc2 identidad`).
    pub fn leer(&self) -> Option<Guardada> {
        // Con tope: un fichero mayor no es una cache de `tc2` (se trata como
        // corrupta, es decir, como si no hubiera).
        let texto = crate::lectura::texto_con_tope(&self.ruta, LIMITE_CACHE).ok()??;
        let c: GuardadaCruda =
            serde_saphyr::from_str_with_options(&texto, crate::yaml::opciones()).ok()?;
        let proveedor = match c.proveedor.as_str() {
            "github" => Proveedor::GitHub,
            "gitlab" => Proveedor::GitLab,
            _ => return None,
        };
        Asignado::persona(c.id, &c.login)?;
        Some(Guardada {
            cuenta: Cuenta {
                proveedor,
                id: c.id,
                login: c.login,
            },
            verificado: c.verificado,
        })
    }

    /// Guarda `cuenta` verificada en `ahora`. Escribe un temporal y lo
    /// renombra: quien lee no ve nunca un fichero a medias.
    pub fn guardar(&self, cuenta: &Cuenta, ahora: u64) -> Paso<()> {
        let error = |e: std::io::Error| {
            Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
                Mensaje::nuevo(&t::NO_SE_ESCRIBE_CACHE)
                    .con("ruta", self.ruta.display().to_string())
                    .con("error", e.to_string()),
            )
        };
        let texto = format!(
            "---\nproveedor: \"{}\"\nid: {}\nlogin: {}\nverificado: {ahora}\n",
            cuenta.proveedor.nombre(),
            cuenta.id,
            crate::tarea::yaml::cadena(&cuenta.login),
        );
        crate::escritura::atomica(&self.ruta, texto.as_bytes()).map_err(error)
    }
}

/// Rechazo por falta de una identidad guardada que valga.
fn sin_guardada(estado: &'static str, que: Mensaje) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "identidad")
        .con("cache", estado)
        .diagnostico(
            Mensaje::nuevo(&t::SIN_IDENTIDAD_GUARDADA)
                .con_mensaje("estado", que)
                .con_mensaje("como", &t::COMO_LANZAR_IDENTIDAD),
        )
}

/// Quien ejecuta: con terminal, la persona del token verificada ahora por la
/// API; sin terminal, el agente en nombre de la persona de la cache vigente,
/// sin pedir nada a la red. La persona tiene que estar en `personas` (por
/// `id`; su login sale de la lista si esta, que refresca un renombrado).
pub fn quien_ejecuta(
    plataforma: &dyn Plataforma,
    proveedor: Proveedor,
    personas: &Personas,
    cache: &Cache,
    tty: bool,
    ahora: u64,
) -> Paso<Quien> {
    if tty {
        let u = plataforma
            .identidad(Rol::Persona)
            .map_err(|i| i.renombrado(NOMBRE))?;
        return asignable(&u, personas, proveedor)
            .map(Quien::Persona)
            .map_err(|n| n.informe(&u));
    }
    let Some(g) = cache.leer() else {
        return Err(sin_guardada("falta", Mensaje::nuevo(&t::CACHE_FALTA)));
    };
    if g.cuenta.proveedor != proveedor {
        return Err(sin_guardada(
            "otra-plataforma",
            Mensaje::nuevo(&t::CACHE_OTRA_PLATAFORMA),
        ));
    }
    if !g.vigente(ahora) {
        return Err(sin_guardada("caducada", Mensaje::nuevo(&t::CACHE_CADUCADA)));
    }
    if !personas.contiene(g.cuenta.id) {
        return Err(sin_guardada(
            "fuera-de-lista",
            Mensaje::nuevo(&t::CACHE_FUERA_DE_LISTA)
                .con("login", g.cuenta.login.clone())
                .con("id", g.cuenta.id.to_string()),
        ));
    }
    let mut cuenta = g.cuenta;
    if let Some(p) = personas.por_id(cuenta.id) {
        cuenta.login.clone_from(&p.login);
    }
    Ok(Quien::Agente(cuenta))
}

/// Convierte un `asignado_a` heredado de la 0.16 si su texto es un
/// `correos:` de una persona de la lista (D5); si no casa, queda como esta
/// (`doctor` avisa y `reasignar`, F3-10, lo resuelve).
pub fn convertir_heredado(a: Asignado, personas: &Personas) -> Asignado {
    let persona = a
        .heredado()
        .and_then(|texto| personas.por_correo(texto))
        .and_then(|p| Asignado::persona(p.id, &p.login));
    persona.unwrap_or(a)
}

/// Lo que necesita la orden `tc2 identidad` del entorno, para poder
/// probarla sin terminal real ni tokens del proceso.
pub struct Entorno<'a> {
    /// Carpeta desde la que se lanza.
    pub dir: &'a Path,
    /// Puerto Git.
    pub git: &'a Git,
    /// Si la entrada estandar es un terminal.
    pub tty: bool,
    /// Tokens por rol.
    pub credenciales: Box<dyn Credenciales>,
    /// Hora, en segundos desde 1970.
    pub ahora: u64,
}

/// Lista de personas de la base (`origin/develop`), nunca del worktree:
/// cambiarla exige un PR aprobado (F1-6, decision 3).
pub fn personas_de_base(g: &Git, dir: &Path) -> Paso<Personas> {
    let falta = || {
        Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "sin-personas")
            .diagnostico(
                Mensaje::nuevo(&t::SIN_PERSONAS)
                    .con("ruta", RUTA_PERSONAS)
                    .con("base", config::BASE),
            )
    };
    if git::commit_de(g, dir, NOMBRE, config::BASE)?.is_none() {
        return Err(falta());
    }
    let listado = git::exigir(
        g,
        dir,
        NOMBRE,
        Subcomando::LsTree,
        // `--full-tree`: la ruta es desde la raiz del repo y no desde la
        // carpeta en la que se lanza (una subcarpeta del clon o del
        // worktree no la encontraria).
        &[
            "--full-tree",
            "--name-only",
            "--end-of-options",
            config::BASE,
            "--",
            RUTA_PERSONAS,
        ],
    )?;
    if listado.trim() != RUTA_PERSONAS {
        return Err(falta());
    }
    let texto = git::estado::leer_blob(g, dir, NOMBRE, config::BASE, RUTA_PERSONAS)?;
    Personas::leer(&texto).map_err(|i| i.renombrado(NOMBRE))
}

/// La clave `plataforma` de la configuracion de la base, si la hay. Sin
/// base o sin configuracion se detecta solo por el host; una configuracion
/// que no vale falla.
pub(crate) fn clave_plataforma(g: &Git, dir: &Path) -> Paso<Option<(&'static str, String)>> {
    match config::de_base(g, dir) {
        Ok(c) => Ok(c.plataforma.map(|p| (p.proveedor.nombre(), p.api))),
        Err(i) if matches!(i.valor("motivo"), Some("sin-base" | "sin-config")) => Ok(None),
        Err(i) => Err(i.renombrado(NOMBRE)),
    }
}

/// Uso de la orden.
fn uso(diag: &'static Texto) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Uso)
        .con("motivo", "argumentos-de-mas")
        .diagnostico(diag)
}

/// `tc2 identidad`: con terminal y `TC2_TOKEN_PERSONA`, verifica la persona
/// por la API y la guarda en la cache. Sale `identidad ok rol=persona id=N
/// login=L`. Si no es una persona de la lista, sin red o sin plataforma
/// reconocida, falla sin tocar la cache.
pub fn orden(args: &[String], e: Entorno<'_>) -> Informe {
    if !args.is_empty() {
        return uso(&t::USO_IDENTIDAD);
    }
    match orden_paso(e) {
        Ok(i) | Err(i) => i,
    }
}

fn orden_paso(e: Entorno<'_>) -> Paso<Informe> {
    if !e.tty {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "identidad")
            .con("rol", "persona")
            .diagnostico(
                Mensaje::nuevo(&t::NECESITA_TERMINAL)
                    .con_mensaje("como", &t::COMO_LANZAR_IDENTIDAD),
            ));
    }
    let (g, dir, ahora) = (e.git, e.dir, e.ahora);
    let (quien, sin_lista) = resolver_con(e, true)?;
    let c = quien.cuenta();
    let comun = git::estado::dir_comun(g, dir, NOMBRE)?;
    Cache::en(&comun).guardar(c, ahora)?;
    let i = Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("rol", "persona")
        .con("id", c.id.to_string())
        .con("login", c.login.clone());
    Ok(if sin_lista {
        i.con("lista", LISTA_AUSENTE)
    } else {
        i
    })
}

/// Valor de `lista=` cuando la base no tiene `personas.yml`.
const LISTA_AUSENTE: &str = "sin-personas";

/// Aviso para la persona (stdout, codigo 0) si `tc2 identidad` salio bien sin
/// `personas.yml`: la entrada exacta que hay que anadir con un PR, porque
/// hasta entonces ninguna orden acepta esta identidad.
pub fn aviso_sin_lista(i: &Informe, idioma: crate::i18n::Idioma) -> Option<String> {
    if i.valor("lista") != Some(LISTA_AUSENTE) {
        return None;
    }
    let id = i.valor("id")?;
    let login = i.valor("login")?;
    Some(
        Mensaje::nuevo(&t::AVISO_SIN_LISTA)
            .con("ruta", RUTA_PERSONAS)
            .con("base", config::BASE)
            .con(
                "entrada",
                format!(
                    "- {{id: {id}, login: {}}}",
                    crate::tarea::yaml::cadena(login)
                ),
            )
            .texto(idioma),
    )
}

/// A donde habla la plataforma de `origin`: su URL y la clave `plataforma`
/// de la configuracion de la base (F1-13, decision 7). Sin `origin` o con
/// una plataforma que no se reconoce, `rechazada motivo=plataforma`. La
/// comparten `identidad`, `start` y `board`.
pub fn destino_de(g: &Git, dir: &Path, hosts_api: &[String]) -> Paso<Destino> {
    let Some(url) = git::estado::url_origin(g, dir, NOMBRE)? else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "plataforma")
            .diagnostico(&t::SIN_ORIGIN));
    };
    destino_de_url(g, dir, &url, hosts_api)
}

fn destino_de_url(g: &Git, dir: &Path, url: &str, hosts_api: &[String]) -> Paso<Destino> {
    let clave = clave_plataforma(g, dir)?;
    detectar(
        url,
        clave.as_ref().map(|(p, a)| (*p, a.as_str())),
        hosts_api,
    )
    .map_err(|i| i.renombrado(NOMBRE))
}

/// El adaptador de `destino` con `credenciales` y la lista de `personas`.
pub fn adaptador(
    destino: Destino,
    credenciales: Box<dyn Credenciales>,
    personas: Personas,
) -> Paso<Box<dyn Plataforma>> {
    Ok(match destino.proveedor {
        Proveedor::GitHub => Box::new(GitHub::nuevo(
            destino.api,
            &destino.proyecto,
            credenciales,
            personas,
        )?),
        Proveedor::GitLab => Box::new(GitLab::nuevo(
            destino.api,
            &destino.proyecto,
            credenciales,
            personas,
        )?),
    })
}

/// Lo que se supo de la plataforma: la clave `plataforma=` de `board` y de
/// `doctor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Consulta {
    /// `--sin-plataforma`.
    NoConsultada,
    /// Sin `origin` o con una plataforma que no se reconoce.
    NoConfigurada,
    /// La API de la configuracion no esta en el host de `origin` ni en la
    /// lista local `TC2_API_HOSTS` (TASK-191, N2).
    ApiOtroHost,
    /// Sin token del rol, o con uno que la plataforma no acepta.
    SinCredenciales,
    /// No se pudo hablar con la plataforma.
    SinRed,
    /// Cualquier otro fallo (permisos, respuesta invalida, mas paginas de
    /// las que se leen...): falla cerrado.
    Error,
    /// Los PR abiertos del repo.
    Hecha(Vec<PrAbierto>),
}

impl Consulta {
    /// Valor de `plataforma=`.
    pub fn nombre(&self) -> &'static str {
        match self {
            Self::NoConsultada => "no-consultada",
            Self::NoConfigurada => "no-configurada",
            Self::ApiOtroHost => "api-otro-host",
            Self::SinCredenciales => "sin-credenciales",
            Self::SinRed => "sin-red",
            Self::Error => "error",
            Self::Hecha(_) => "ok",
        }
    }

    /// La de un fallo de una lectura de la plataforma.
    pub fn de_fallo(i: &Informe) -> Self {
        match (i.resultado, i.valor("motivo")) {
            (Resultado::Sinred, _) => Self::SinRed,
            (Resultado::Rechazada, Some("identidad"))
            | (Resultado::Denegada, Some("credenciales")) => Self::SinCredenciales,
            _ => Self::Error,
        }
    }
}

/// Un adaptador listo y el rol con el que se le pregunta.
pub struct Conectada {
    /// El adaptador.
    pub plataforma: Box<dyn Plataforma>,
    /// Rol de la consulta.
    pub rol: Rol,
}

/// Construye el adaptador con la lista de personas de la base, o dice por
/// que no ([`Consulta::NoConfigurada`] o [`Consulta::SinCredenciales`]).
pub type Conectar<'a> = dyn Fn(&Personas) -> Result<Conectada, Consulta> + 'a;

/// El adaptador de produccion: plataforma por el host de `origin` y la
/// clave `plataforma` de la configuracion de la base (F1-13, decision 7),
/// tokens de las variables `TC2_TOKEN_*`. Pregunta con el token de persona
/// si lo hay (solo con terminal, F1-6 decision 5) y si no con el de agente;
/// es una eleccion previa, no un reintento con otro rol. La usan `board` y
/// `doctor`.
pub fn conectar_produccion<'a>(
    g: &'a Git,
    dir: &'a Path,
) -> impl Fn(&Personas) -> Result<Conectada, Consulta> + 'a {
    move |personas: &Personas| {
        // La misma deteccion que `identidad` y `start` (D6 de TASK-033).
        // `tiene` no habla con la red: una App del agente cuenta como
        // identidad aunque su token se acune despues (F6-1).
        let credenciales = de_entorno();
        let destino =
            destino_de(g, dir, &credenciales.hosts_api()).map_err(|i| consulta_de_deteccion(&i))?;
        let rol = if credenciales.tiene(Rol::Persona) {
            Rol::Persona
        } else if credenciales.tiene(Rol::Agente) {
            Rol::Agente
        } else {
            return Err(Consulta::SinCredenciales);
        };
        let plataforma = adaptador(destino, credenciales, personas.clone())
            .map_err(|_| Consulta::NoConfigurada)?;
        Ok(Conectada { plataforma, rol })
    }
}

/// [`Consulta`] de un rechazo de [`detectar`]: la API en otro host (N2) se
/// distingue para que el aviso diga que declarar en `TC2_API_HOSTS`, no que
/// configurar la clave `plataforma`, que ya esta.
fn consulta_de_deteccion(i: &Informe) -> Consulta {
    let otro_host = i
        .diagnostico
        .as_ref()
        .is_some_and(|m| m.clave() == crate::i18n::catalogo::plataforma::API_OTRO_HOST.clave);
    if otro_host {
        Consulta::ApiOtroHost
    } else {
        Consulta::NoConfigurada
    }
}

/// Quien ejecuta en el repo de `e` (D6 de TASK-033): la plataforma de
/// `origin`, la lista de personas de la base y [`quien_ejecuta`] con el
/// terminal de `e`. Con terminal trae antes la rama base (hace falta red
/// para la API); sin terminal no habla con la red. No escribe la cache: eso
/// solo lo hace `tc2 identidad`.
pub fn resolver(e: Entorno<'_>) -> Paso<Quien> {
    resolver_con(e, false).map(|(q, _)| q)
}

/// [`resolver`]; con `admite_sin_lista` (solo `tc2 identidad`, con terminal),
/// una base sin `personas.yml` no rechaza: se verifica la cuenta por la API
/// sin mirar la lista y el `bool` que sale dice que faltaba.
fn resolver_con(e: Entorno<'_>, admite_sin_lista: bool) -> Paso<(Quien, bool)> {
    let comun = git::estado::dir_comun(e.git, e.dir, NOMBRE)?;
    let Some(url) = git::estado::url_origin(e.git, e.dir, NOMBRE)? else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "plataforma")
            .diagnostico(&t::SIN_ORIGIN));
    };
    if e.tty {
        // Con terminal ya hace falta red (la API): se trae antes la rama
        // base, para que la lista de personas y la configuracion sean las de
        // ahora (quien acaba de entrar en la lista por un PR fusionado). Sin
        // red, `sinred` y la cache sin tocar.
        let rama_base = config::BASE.strip_prefix("origin/").unwrap_or(config::BASE);
        git::remoto::traer_rama(e.git, e.dir, NOMBRE, rama_base)?;
    }
    let destino = destino_de_url(e.git, e.dir, &url, &e.credenciales.hosts_api())?;
    let proveedor = destino.proveedor;
    let (personas, sin_lista) = match personas_de_base(e.git, e.dir) {
        Ok(p) => (p, false),
        Err(i) if admite_sin_lista && e.tty && i.valor("motivo") == Some("sin-personas") => {
            (Personas::default(), true)
        }
        Err(i) => return Err(i),
    };
    let plataforma = adaptador(destino, e.credenciales, personas.clone())?;
    if sin_lista {
        let u = plataforma
            .identidad(Rol::Persona)
            .map_err(|i| i.renombrado(NOMBRE))?;
        return cuenta_de_persona(&u, proveedor, None)
            .map(|c| (Quien::Persona(c), true))
            .map_err(|n| n.informe(&u));
    }
    quien_ejecuta(
        plataforma.as_ref(),
        proveedor,
        &personas,
        &Cache::en(&comun),
        e.tty,
        e.ahora,
    )
    .map(|q| (q, false))
}

/// `rechazada motivo=identidad rol=persona` (RR-04) de `op`, con `mensaje`
/// como diagnostico y lo que dijera el rechazo de la identidad si lo hubo
/// (`cache=`, `cuenta=`...).
pub(crate) fn sin_persona(op: &str, mensaje: &'static Texto, rechazo: Option<Informe>) -> Informe {
    let mut i = Informe::nuevo(op, Resultado::Rechazada)
        .con("motivo", "identidad")
        .con("rol", "persona")
        .diagnostico(mensaje);
    for (k, v) in rechazo.map(|r| r.claves).unwrap_or_default() {
        if k != "motivo" && k != "rol" {
            i.claves.push((k, v));
        }
    }
    i
}

/// Antes del gesto de un verbo de repo (TASK-292, D7): sin `personas.yml`
/// en la base, [`resolver`] no admitira a nadie tras el gesto, asi que no
/// se pide: [`sin_persona`] de `op` con `mensaje` (`rechazada
/// motivo=identidad rol=persona`), sin red ni token. Otro fallo de la lista
/// se propaga como de `op`. Solo ahorra un gesto inutil: la puerta sigue
/// siendo [`resolver`] tras el gesto.
pub(crate) fn exigir_lista(op: &str, mensaje: &'static Texto, g: &Git, dir: &Path) -> Paso<()> {
    match personas_de_base(g, dir) {
        Ok(_) => Ok(()),
        Err(i) if i.valor("motivo") == Some(LISTA_AUSENTE) => {
            Err(sin_persona(op, mensaje, Some(i)))
        }
        Err(i) => Err(i.renombrado(op)),
    }
}

/// Solo pasa quien es la persona (verificada ahora, con terminal): el agente
/// y una identidad que no se resuelve (sin plataforma, sin lista de personas,
/// sin red...) se rechazan con [`sin_persona`]; los fallos que no son de
/// identidad (`error`) se propagan tal cual. Falla cerrado.
pub(crate) fn exigir_persona(op: &str, mensaje: &'static Texto, quien: Paso<Quien>) -> Paso<Quien> {
    match quien {
        Ok(q @ Quien::Persona(_)) => Ok(q),
        Ok(Quien::Agente(_)) => Err(sin_persona(op, mensaje, None)),
        Err(i) if i.resultado == Resultado::Rechazada => Err(sin_persona(op, mensaje, Some(i))),
        Err(i) => Err(i),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::cuenta;
    use crate::git::prueba::{R, carpeta};
    use crate::plataforma::prueba::{Doble, Parcial};
    use std::cell::Cell;

    /// Plataforma de prueba: solo `identidad`, contando las llamadas.
    struct Falsa {
        usuario: Usuario,
        llamadas: Cell<usize>,
    }

    impl Falsa {
        fn de(login: &str, id: u64, tipo: &str) -> Doble<Self> {
            Doble(Self {
                usuario: Usuario {
                    login: login.to_owned(),
                    id,
                    tipo: tipo.to_owned(),
                },
                llamadas: Cell::new(0),
            })
        }
    }

    impl Parcial for Falsa {
        fn identidad(&self, _: Rol) -> Paso<Usuario> {
            self.llamadas.set(self.llamadas.get() + 1);
            Ok(self.usuario.clone())
        }
    }

    const AHORA: u64 = 1_800_000_000;

    /// C2 de TASK-116: la cache se escribe en `<comun>/taskcodetwo/` y no
    /// deja nada suelto en la carpeta comun.
    #[test]
    fn la_cache_vive_en_la_carpeta_propia() -> std::io::Result<()> {
        let d = carpeta("identidad-huella")?;
        let cache = Cache::en(&d);
        assert_eq!(cache.ruta(), d.join("taskcodetwo").join("identidad.yml"));
        let ana = cuenta(7, "ana");
        assert_eq!(cache.guardar(&ana, AHORA), Ok(()));
        assert!(cache.ruta().is_file());
        let sueltos: Vec<_> = std::fs::read_dir(&d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert_eq!(sueltos, ["taskcodetwo"]);
        Ok(())
    }

    /// C6: una cuenta `Bot` (o `web-flow`, o fuera de la lista) nunca acaba
    /// en `asignado_a`: error tipado. Sin terminal, `Quien` es `Agente` y la
    /// transicion lleva `decidido_por: agente`; con terminal, `persona`.
    #[test]
    fn bot_nunca_asignado_y_sin_tty_es_agente() -> std::io::Result<()> {
        let personas = Personas::nuevas([7, 8]);
        let u = |login: &str, id, tipo: &str| Usuario {
            login: login.to_owned(),
            id,
            tipo: tipo.to_owned(),
        };
        let gh = Proveedor::GitHub;
        assert_eq!(
            asignable(&u("ci[bot]", 7, "Bot"), &personas, gh),
            Err(NoAsignable::Bot)
        );
        assert_eq!(
            asignable(&u("web-flow", 7, "User"), &personas, gh),
            Err(NoAsignable::WebFlow)
        );
        assert_eq!(
            asignable(&u("otra", 9, "User"), &personas, gh),
            Err(NoAsignable::FueraDeLista)
        );
        assert_eq!(
            asignable(&u("a b", 7, "User"), &personas, gh),
            Err(NoAsignable::LoginNoValido)
        );
        let bot = Falsa::de("ci[bot]", 7, "Bot");
        let d = carpeta("identidad-bot")?;
        let cache = Cache::en(&d);
        let r = quien_ejecuta(&bot, gh, &personas, &cache, true, AHORA);
        assert_eq!(
            r.err().map(|i| i.linea()).as_deref(),
            Some("identidad rechazada motivo=identidad rol=persona cuenta=bot")
        );
        // Con terminal: persona.
        let ana = Falsa::de("ana", 7, "User");
        let q = quien_ejecuta(&ana, gh, &personas, &cache, true, AHORA);
        assert_eq!(q.as_ref().map(Quien::decidido_por), Ok("persona"));
        assert_eq!(
            q.map(|q| q.asignado()),
            Ok(Asignado::Persona {
                id: 7,
                login: "ana".to_owned()
            })
        );
        // Sin terminal, con la cache de ana: agente en su nombre, sin
        // llamar a la plataforma.
        let cuenta = cuenta(7, "ana");
        assert_eq!(cache.guardar(&cuenta, AHORA), Ok(()));
        let antes = ana.0.llamadas.get();
        assert_eq!(antes, 1, "con terminal se pregunta a la plataforma una vez");
        let q = quien_ejecuta(&ana, gh, &personas, &cache, false, AHORA + 60);
        assert_eq!(q.as_ref().map(Quien::decidido_por), Ok("agente"));
        assert_eq!(q.map(|q| q.cuenta().clone()), Ok(cuenta));
        assert_eq!(ana.0.llamadas.get(), antes, "sin terminal no hay llamadas");
        Ok(())
    }

    /// C7 (biblioteca): cache que falta, caducada, del futuro, de otra
    /// plataforma o de alguien que ya no esta en la lista: rechazada pidiendo
    /// `tc2 identidad`. El login sale de la lista si esta (renombrado).
    #[test]
    fn cache_vigencia_y_rechazos() -> R<()> {
        let d = carpeta("identidad-cache")?;
        let cache = Cache::en(&d);
        let gh = Proveedor::GitHub;
        let personas = Personas::leer("personas:\n  - {id: 7, login: \"ana-nueva\"}\n")
            .map_err(|i| i.linea())?;
        let p = Falsa::de("x", 1, "User");
        let linea = |ahora| {
            quien_ejecuta(&p, gh, &personas, &cache, false, ahora)
                .err()
                .map(|i| i.linea())
                .unwrap_or_default()
        };
        assert_eq!(
            linea(AHORA),
            "identidad rechazada motivo=identidad cache=falta"
        );
        let ana = cuenta(7, "ana");
        assert_eq!(cache.guardar(&ana, AHORA), Ok(()));
        assert!(linea(AHORA + TTL_SEGUNDOS).ends_with("cache=caducada"));
        assert!(linea(AHORA - MARGEN_RELOJ - 1).ends_with("cache=caducada"));
        let q = quien_ejecuta(&p, gh, &personas, &cache, false, AHORA + TTL_SEGUNDOS - 1);
        assert_eq!(
            q.map(|q| q.cuenta().login.clone()).as_deref(),
            Ok("ana-nueva")
        );
        let otra = quien_ejecuta(&p, Proveedor::GitLab, &personas, &cache, false, AHORA);
        assert!(
            otra.err()
                .is_some_and(|i| i.linea().ends_with("cache=otra-plataforma"))
        );
        let fuera = quien_ejecuta(&p, gh, &Personas::nuevas([8]), &cache, false, AHORA);
        assert!(
            fuera
                .err()
                .is_some_and(|i| i.linea().ends_with("cache=fuera-de-lista"))
        );
        // Un fichero que no se entiende cuenta como si no hubiera.
        assert!(std::fs::write(cache.ruta(), "---\nid: x\n").is_ok());
        assert!(cache.leer().is_none());
        assert!(linea(AHORA).ends_with("cache=falta"));
        Ok(())
    }

    /// Un tipo que no es `User` ni `Bot` (`Organization`, `Mannequin`) no se
    /// presenta como bot: `cuenta=no-persona`.
    #[test]
    fn otro_tipo_de_cuenta_es_no_persona_y_no_bot() {
        let personas = Personas::nuevas([7]);
        for tipo in ["Organization", "Mannequin"] {
            let u = Usuario {
                login: "org".to_owned(),
                id: 7,
                tipo: tipo.to_owned(),
            };
            let r = asignable(&u, &personas, Proveedor::GitHub);
            assert_eq!(r, Err(NoAsignable::NoPersona), "{tipo}");
            let i = NoAsignable::NoPersona.informe(&u);
            assert_eq!(
                i.linea(),
                "identidad rechazada motivo=identidad rol=persona cuenta=no-persona"
            );
            for idioma in [crate::i18n::Idioma::Es, crate::i18n::Idioma::En] {
                let d = i.diagnostico_en(idioma).unwrap_or_default();
                assert!(d.contains(tipo) && !d.contains("bot"), "{d}");
            }
        }
    }

    /// La cache se lee con tope (64 KiB): mayor, cuenta como ausente. Un
    /// login de mas de 255 caracteres no vale ni en la API ni en la cache.
    #[test]
    fn cache_con_tope_y_login_con_longitud_maxima() -> std::io::Result<()> {
        let d = carpeta("identidad-tope")?;
        let cache = Cache::en(&d);
        let cuenta = |login: &str| cuenta(7, login);
        assert_eq!(cache.guardar(&cuenta("ana"), AHORA), Ok(()));
        assert!(cache.leer().is_some());
        // La misma cache con relleno de comentario hasta pasar el tope.
        let texto = std::fs::read_to_string(cache.ruta()).unwrap_or_default();
        let relleno = format!("{texto}#{}\n", "x".repeat(70 * 1024));
        assert!(std::fs::write(cache.ruta(), &relleno).is_ok());
        assert!(cache.leer().is_none(), "mayor que el tope: ausente");
        let justo = format!(
            "{texto}#{}\n",
            "x".repeat(usize::try_from(LIMITE_CACHE).unwrap_or(0) - texto.len() - 2)
        );
        assert_eq!(justo.len() as u64, LIMITE_CACHE);
        assert!(std::fs::write(cache.ruta(), &justo).is_ok());
        assert!(cache.leer().is_some(), "en el tope exacto: vale");
        // Login: 255 vale, 256 no.
        let (max, largo) = ("a".repeat(255), "a".repeat(256));
        assert!(Asignado::persona(7, &max).is_some());
        assert!(Asignado::persona(7, &largo).is_none());
        let u = Usuario {
            login: largo.clone(),
            id: 7,
            tipo: "User".to_owned(),
        };
        assert_eq!(
            asignable(&u, &Personas::nuevas([7]), Proveedor::GitHub),
            Err(NoAsignable::LoginNoValido)
        );
        assert_eq!(cache.guardar(&cuenta(&max), AHORA), Ok(()));
        assert!(cache.leer().is_some());
        assert_eq!(cache.guardar(&cuenta(&largo), AHORA), Ok(()));
        assert!(cache.leer().is_none(), "login de mas en la cache: ausente");
        Ok(())
    }

    #[test]
    fn convertir_no_toca_una_persona() -> Result<(), Informe> {
        let personas =
            Personas::leer("personas:\n  - {id: 7, login: \"ana\", correos: [\"ana@x.com\"]}\n")?;
        let p = Asignado::persona(9, "luis");
        assert_eq!(p.clone().map(|a| convertir_heredado(a, &personas)), p);
        Ok(())
    }
}
