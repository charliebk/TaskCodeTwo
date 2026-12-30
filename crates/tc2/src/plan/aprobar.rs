//! `tc2 approve` como operaciones de la rama de estado (F4-2, RR-04).
//!
//! - [`Aprobar`]: solo existe para una persona ([`Aprobar::nueva`] con
//!   [`Quien::Agente`] es `None`). Exige la tarea `en-diseno`, sin pausa, con
//!   un `plan-final.md` que no sea el esqueleto; la de otra persona se
//!   rechaza (`de-otra-persona`). Escribe `plan_aprobado: true`,
//!   `actualizado` y la fila `approve | <modo congelado> | persona`. Con el
//!   plan ya aprobado no cambia nada (`sin-cambios`, sin firmar otra vez).
//!   Su commit va firmado y con el trailer `Plan-Blob` del `plan-final.md`
//!   de ese mismo commit ([`Sello::Firmado`], F1-6 decision 3).
//! - [`PedirCambios`]: publica `brainstorm/cambios-pedidos-<n>.md` en la
//!   ronda mayor, que asi queda cerrada: el siguiente `plan` abre la `n+1`
//!   (D1a). No concede nada: la puede lanzar tambien el agente. No toca
//!   `tarea.md` (como `plan guardar`, no es una fase). Por `--confirmar so`
//!   (TASK-291) solo escribe con la version confirmada: la del `tarea.md`
//!   con [`pedido_cambios`] (el plan y el contenido de ahora).
//!
//! - [`AprobarHito`] (F4-3): `approve --hito <n>`, los planes de todas las
//!   tareas abiertas del sprint `n` aun sin aprobar, con las mismas
//!   comprobaciones que [`Aprobar`] ([`aprobable`]), en un unico commit
//!   firmado con un `Plan-Blob` por tarea. Todo o nada y con tope
//!   ([`MAX_HITO`]).
//!
//! Las tres exigen red y nunca quedan pendientes (no tienen catalogo).

use std::cell::RefCell;

use super::operacion::{modo_congelado, ronda_mayor};
use super::plantillas as p;
use super::roles::{self, Rol};
use crate::config::Config;
use crate::estado::{
    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, Sello, cambio_de_fase,
    de_otra_persona, por_estado, tarea_propia, tareas,
};
use crate::fecha::instante;
use crate::i18n::catalogo::plan as txt;
use crate::i18n::{Mensaje, Texto};
use crate::identidad::Quien;
use crate::tarea::{Asignado, CERRADOS, Cuerpo, Documento, EN_DISENO, Tarea};

/// Nombre de la orden, de la operacion y de su fila.
pub const NOMBRE: &str = "approve";

/// Nombre de la operacion de `--pedir-cambios` (en el commit).
pub const NOMBRE_CAMBIOS: &str = "approve-pedir-cambios";

/// Clave del trailer que ata la aprobacion al plan (F1-5, F1-6).
pub const PLAN_BLOB: &str = "Plan-Blob";

/// Clave del trailer con quien lanzo un lote de `approve` (TASK-259):
/// declarativo, no prueba nada.
pub const ORIGEN: &str = "Origen";

/// Clave del trailer `Lote: <id> <k>/<N>` de cada commit de un lote de
/// `approve` (TASK-259).
pub const LOTE: &str = "Lote";

/// Desde donde se lanzo un lote de `approve` (TASK-259, D3): `panel` solo
/// con `--origen panel` (lo pasa el panel); `cli` en los demas casos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrigenLote {
    /// El panel web.
    Panel,
    /// La terminal.
    Cli,
}

impl OrigenLote {
    /// El valor del trailer y de `--origen`.
    pub fn texto(self) -> &'static str {
        match self {
            Self::Panel => "panel",
            Self::Cli => "cli",
        }
    }

    /// El origen de `texto`; `None` si no es uno del conjunto cerrado.
    pub fn desde(texto: &str) -> Option<Self> {
        [Self::Panel, Self::Cli]
            .into_iter()
            .find(|o| o.texto() == texto)
    }
}

/// Lo que marca cada commit de un lote de `approve` confirmado (TASK-259):
/// el `nonce` del desafio que firmo la persona (32 hex) como `id`, la
/// posicion `k` (desde 1) de las `n` del lote y el origen. Unica definicion
/// del formato de los trailers `Origen` y `Lote`: los escribe
/// [`MarcaLote::trailers`] y los lee [`MarcaLote::leer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarcaLote {
    /// El `nonce` del desafio.
    pub id: String,
    /// Posicion en el lote, desde 1.
    pub k: usize,
    /// Tareas del lote.
    pub n: usize,
    /// Desde donde se lanzo.
    pub origen: OrigenLote,
}

impl MarcaLote {
    /// Los trailers `Origen: <origen>` y `Lote: <id> <k>/<n>`, en ese orden.
    pub fn trailers(&self) -> Vec<(&'static str, String)> {
        vec![
            (ORIGEN, self.origen.texto().to_owned()),
            (LOTE, format!("{} {}/{}", self.id, self.k, self.n)),
        ]
    }

    /// La marca de `mensaje`, si lleva los dos trailers bien formados: id de
    /// 32 hex en minusculas y `1 <= k <= n`. Una linea `Lote:` ilegible se
    /// ignora (D8): `None`.
    pub fn leer(mensaje: &str) -> Option<Self> {
        use crate::git::estado::trailer_de;
        let origen = OrigenLote::desde(trailer_de(mensaje, ORIGEN)?)?;
        let (id, kn) = trailer_de(mensaje, LOTE)?.split_once(' ')?;
        let (k, n) = kn.split_once('/')?;
        let (k, n): (usize, usize) = (k.parse().ok()?, n.parse().ok()?);
        let id_vale = id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        (id_vale && (1..=n).contains(&k)).then(|| Self {
            id: id.to_owned(),
            k,
            n,
            origen,
        })
    }
}

/// Fase de la fila que se escribe: la orden.
const FASE: &str = NOMBRE;

/// Decidido por: solo una persona aprueba.
const PERSONA: &str = "persona";

/// Aprobar el plan de la tarea `id`.
#[derive(Debug)]
pub struct Aprobar {
    id: String,
    asignado: Asignado,
    ahora: u64,
    modo: &'static str,
    pub(crate) dueno: Dueno,
    roles: RefCell<Option<crate::tarea::Roles>>,
    /// La version del plan que confirmo la persona (TASK-245, camino
    /// `--confirmar so`): si el `plan-final.md` que se va a sellar es otro,
    /// `rechazada motivo=version-cambiada` sin commit.
    version: Option<String>,
    /// La marca del lote confirmado (TASK-259): sus trailers van tras el
    /// `Plan-Blob`, dentro de lo firmado.
    lote: Option<MarcaLote>,
}

impl Aprobar {
    /// `approve` de `id` por `quien` en `ahora`; `None` si no es una
    /// persona (RR-04: el agente no aprueba nunca). El modo de la fila es el
    /// congelado por `plan`; sin el, el `modo_flujo` del suelo hasta que se
    /// de la configuracion con [`Aprobar::con_config`].
    pub fn nueva(id: &str, quien: &Quien, ahora: u64) -> Option<Self> {
        let Quien::Persona(_) = quien else {
            return None;
        };
        Some(Self {
            id: id.to_owned(),
            asignado: quien.asignado(),
            ahora,
            modo: Config::suelo().modo_flujo.nombre(),
            dueno: Dueno::default(),
            roles: RefCell::new(None),
            version: None,
            lote: None,
        })
    }

    /// El commit lleva los trailers de `marca` (TASK-259): es la tarea
    /// `k` de `n` del lote confirmado `marca.id`.
    #[must_use]
    pub fn con_lote(mut self, marca: MarcaLote) -> Self {
        self.lote = Some(marca);
        self
    }

    /// Solo se aprueba el plan cuya version
    /// ([`crate::presencia::version_de`], el `Plan-Blob`) es `version`: la
    /// que se confirmo (TASK-245).
    #[must_use]
    pub fn con_version(mut self, version: &str) -> Self {
        self.version = Some(version.to_owned());
        self
    }

    /// `roles` de la tarea leida en el ultimo intento: la seleccion que
    /// firma la persona (F4-6, F1-15 decision 3).
    pub fn roles(&self) -> Option<crate::tarea::Roles> {
        self.roles.borrow().clone()
    }

    /// El `modo_flujo` de la configuracion de la base, para la fila si la
    /// tarea no tiene ninguna `plan`.
    #[must_use]
    pub fn con_config(mut self, config: &Config) -> Self {
        self.modo = config.modo_flujo.nombre();
        self
    }
}

/// Si `plan` es el esqueleto de `plan-final.md` que dejo `plan`: se compara
/// con el de cada juego de roles posible (de 0 a 5 roles, con las etiquetas
/// de la tarea y sin ellas) y con el de los roles de cada ronda con
/// unificador, como `planEsPlantilla` de la 0.16. Vale el esqueleto de
/// ahora y el de antes de TASK-170a (sin [`p::REUTILIZACION`]), que ya esta
/// publicado en tareas abiertas.
pub(crate) fn es_esqueleto(plan: &str, t: &Tarea, rutas: &[String]) -> bool {
    let plan = plan.replace("\r\n", "\n");
    let mut juegos: Vec<Vec<Rol>> = Vec::new();
    for n in 0..=5u8 {
        juegos.push(roles::seleccionar(n, &t.etiquetas));
        juegos.push(roles::seleccionar(n, &[]));
    }
    juegos.extend(juegos_de_rondas(rutas, &t.id));
    let reutilizacion = p::seccion_reutilizacion();
    juegos.iter().any(|r| {
        let nuevo = p::plan_final(&t.id, &t.titulo, r);
        nuevo == plan || nuevo.replacen(&reutilizacion, "", 1) == plan
    })
}

/// Si `plan` trae [`p::REUTILIZACION`] rellena (TASK-170a, Regla 4D): con
/// texto que no es el hueco del esqueleto. La regla es la de
/// [`Cuerpo::seccion_rellena`].
pub(crate) fn reutilizacion_rellena(plan: &str) -> bool {
    Cuerpo::leer(plan).seccion_rellena(p::REUTILIZACION, p::HUECO_REUTILIZACION)
}

/// Los roles de cada ronda, por los nombres de sus peticiones
/// (`peticion-brainstorm-<rol>-<n>.md`), en el orden de [`roles::todos`].
fn juegos_de_rondas(rutas: &[String], id: &str) -> Vec<Vec<Rol>> {
    let prefijo = p::ruta_brainstorm(id, "");
    let mut por_ronda: std::collections::BTreeMap<u32, Vec<&str>> =
        std::collections::BTreeMap::new();
    for nombre in rutas.iter().filter_map(|r| r.strip_prefix(&prefijo)) {
        if let Some(n) = p::ronda_de_peticion(nombre) {
            por_ronda.entry(n).or_default().push(nombre);
        }
    }
    por_ronda
        .iter()
        .map(|(&n, nombres)| {
            roles::todos()
                .filter(|r| nombres.contains(&p::nombre_peticion_rol(r, n).as_str()))
                .copied()
                .collect()
        })
        .collect()
}

impl Operacion for Aprobar {
    fn nombre(&self) -> &str {
        NOMBRE
    }

    fn anotacion(&self) -> String {
        AnotacionConDueno {
            orden: NOMBRE,
            id: &self.id,
            asignado: self.asignado.clone(),
            resto: None,
        }
        .escribir()
    }

    fn exige_red(&self) -> bool {
        // La firma es de ahora y de la persona: nunca queda pendiente.
        true
    }

    fn sello(&self) -> Sello {
        Sello::Firmado {
            trailers: vec![(PLAN_BLOB, p::ruta_plan_final(&self.id))],
            fijos: self
                .lote
                .as_ref()
                .map(MarcaLote::trailers)
                .unwrap_or_default(),
        }
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let (t, cuerpo) = tarea_propia(
            estado,
            &self.id,
            &self.asignado,
            NOMBRE,
            ("de-otra-persona", &txt::APROBAR_DE_OTRA_PERSONA),
            &self.dueno,
        )?;
        *self.roles.borrow_mut() = Some(t.roles.clone());
        let plan = estado.leer(&p::ruta_plan_final(&self.id))?;
        if let Some(confirmada) = self.version.as_deref().filter(|_| !t.plan_aprobado) {
            let actual = crate::presencia::version_de(plan.as_deref());
            if actual != confirmada {
                return Err(Fallo::de_tarea(
                    "version-cambiada",
                    Mensaje::nuevo(&crate::i18n::catalogo::presencia::VERSION_CAMBIADA)
                        .con("confirmada", confirmada)
                        .con("actual", actual),
                    &self.id,
                ));
            }
        }
        let instante = instante(self.ahora);
        let quien = Aprobacion {
            instante: &instante,
            modo: self.modo,
        };
        let cambio = aprobable(
            &self.id,
            t,
            cuerpo,
            plan.as_deref(),
            &estado.rutas(),
            &quien,
        )?;
        Ok(cambio.into_iter().collect())
    }
}

/// Cuando y con que modo por defecto: lo comun a todas las tareas de una
/// aprobacion (una o un hito).
struct Aprobacion<'a> {
    instante: &'a str,
    modo: &'a str,
}

/// La aprobacion de la tarea `id` ya leida (`t`, `cuerpo`) con su
/// `plan-final.md` (`None` si no existe): `Ok(None)` si ya estaba aprobada
/// (nada que escribir), `Ok(Some)` con el `tarea.md` aprobado, o el rechazo.
/// Las comprobaciones y su orden son las de F4-2: otra persona (la hace
/// antes quien llama: [`tarea_propia`] en una tarea, [`de_otra_persona`] en
/// cada una del hito), ya aprobada, estado, pausa, sin plan, esqueleto y
/// sin reutilizacion (TASK-170a).
fn aprobable(
    id: &str,
    mut t: Tarea,
    mut cuerpo: Cuerpo,
    plan: Option<&str>,
    rutas: &[String],
    a: &Aprobacion<'_>,
) -> Result<Option<Cambio>, Fallo> {
    // Ya aprobado: nada que escribir ni que firmar otra vez.
    if t.plan_aprobado {
        return Ok(None);
    }
    if t.estado != EN_DISENO {
        return Err(por_estado(id, &t.estado, NOMBRE, &[EN_DISENO]));
    }
    if cuerpo.en_pausa() {
        return Err(Fallo::de_tarea(
            "pausada",
            Mensaje::nuevo(&txt::APROBAR_PAUSADA),
            id,
        ));
    }
    let Some(plan) = plan else {
        return Err(Fallo::de_tarea(
            "sin-plan",
            Mensaje::nuevo(&txt::SIN_PLAN),
            id,
        ));
    };
    if es_esqueleto(plan, &t, rutas) {
        return Err(Fallo::de_tarea(
            "plan-esqueleto",
            Mensaje::nuevo(&txt::PLAN_ESQUELETO),
            id,
        ));
    }
    if !reutilizacion_rellena(plan) {
        return Err(Fallo::de_tarea(
            "plan-sin-reutilizacion-4d",
            Mensaje::nuevo(&txt::PLAN_SIN_REUTILIZACION)
                .con_mensaje("despues", &txt::DESPUES_DE_APROBAR),
            id,
        ));
    }
    let modo = modo_congelado(&cuerpo).unwrap_or_else(|| a.modo.to_owned());
    t.plan_aprobado = true;
    Ok(Some(cambio_de_fase(
        id,
        &mut t,
        &mut cuerpo,
        a.instante,
        FASE,
        &modo,
        PERSONA,
    )))
}

/// Tope de planes que aprueba un `approve --hito` (D5a de TASK-038): solo
/// cuentan los que cambiarian.
pub const MAX_HITO: usize = 20;

/// Nombre de la operacion de `--hito` (en el commit).
pub const NOMBRE_HITO: &str = "approve-hito";

/// `approve --hito <n>` (F4-3): aprobar de una vez los planes de las tareas
/// abiertas (ni `terminada` ni `descartada`) del sprint `n` que aun no lo
/// estan, en un unico commit firmado con un `Plan-Blob` por tarea. Todo o
/// nada: si alguna no se puede aprobar no se escribe ni se firma nada y
/// [`AprobarHito::fallos`] dice cuales y por que.
#[derive(Debug)]
pub struct AprobarHito {
    hito: u32,
    asignado: Asignado,
    ahora: u64,
    modo: &'static str,
    lote: RefCell<Vec<String>>,
    fallos: RefCell<Vec<(String, String)>>,
}

impl AprobarHito {
    /// `approve --hito <hito>` por `quien` en `ahora`; `None` si no es una
    /// persona (RR-04). El modo por defecto es el de [`Aprobar::nueva`].
    pub fn nueva(hito: u32, quien: &Quien, ahora: u64) -> Option<Self> {
        let Quien::Persona(_) = quien else {
            return None;
        };
        Some(Self {
            hito,
            asignado: quien.asignado(),
            ahora,
            modo: Config::suelo().modo_flujo.nombre(),
            lote: RefCell::new(Vec::new()),
            fallos: RefCell::new(Vec::new()),
        })
    }

    /// El `modo_flujo` de la configuracion de la base (como
    /// [`Aprobar::con_config`]).
    #[must_use]
    pub fn con_config(mut self, config: &Config) -> Self {
        self.modo = config.modo_flujo.nombre();
        self
    }

    /// Los IDs que aprobo el ultimo intento, en orden.
    pub fn aprobadas(&self) -> Vec<String> {
        self.lote.borrow().clone()
    }

    /// `(ID, motivo)` de las tareas que impidieron el ultimo intento
    /// (`no-listas`), en orden.
    pub fn fallos(&self) -> Vec<(String, String)> {
        self.fallos.borrow().clone()
    }

    /// Rechazo del hito entero con `n` tareas (las que fallan o las que se
    /// pasan del tope).
    fn rechazo(&self, motivo: &str, m: &'static Texto, n: usize) -> Fallo {
        Fallo::rechazada(
            motivo,
            Mensaje::nuevo(m)
                .con("hito", self.hito.to_string())
                .con("n", n.to_string())
                .con("max", MAX_HITO.to_string()),
        )
    }
}

/// Lo que importa de un `tarea.md` para el lote: su sprint, si esta abierta
/// y si ya esta aprobada. `None` si no se entiende (no se sabe su sprint):
/// entonces cuenta como fallo `ilegible` del hito.
fn del_hito(d: &Result<Documento, crate::tarea::ErrorTarea>) -> Option<(u32, bool, bool)> {
    let abierta = |e: &str| !CERRADOS.contains(&e);
    match d.as_ref().ok()? {
        Documento::Formato2(t, _) => Some((t.sprint, abierta(&t.estado), t.plan_aprobado)),
        Documento::Formato1(t, _) => Some((t.sprint, abierta(&t.estado), t.plan_aprobado)),
    }
}

impl Operacion for AprobarHito {
    fn nombre(&self) -> &str {
        NOMBRE_HITO
    }

    fn anotacion(&self) -> String {
        AnotacionConDueno {
            orden: NOMBRE_HITO,
            id: &self.hito.to_string(),
            asignado: self.asignado.clone(),
            resto: None,
        }
        .escribir()
    }

    fn exige_red(&self) -> bool {
        true
    }

    /// Un `Plan-Blob` por tarea del lote, en orden de ID. El lote lo fija
    /// [`AprobarHito::aplicar`]: la transaccion vuelve a pedir el sello
    /// despues de aplicar en cada intento.
    fn sello(&self) -> Sello {
        Sello::Firmado {
            trailers: self
                .lote
                .borrow()
                .iter()
                .map(|id| (PLAN_BLOB, p::ruta_plan_final(id)))
                .collect(),
            fijos: Vec::new(),
        }
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        self.lote.borrow_mut().clear();
        self.fallos.borrow_mut().clear();
        let rutas = estado.rutas();
        let mut abiertas = 0usize;
        let mut candidatas = Vec::new();
        // Fallar cerrado (MEN-1 de la revision): un `tarea.md` que no se
        // entiende puede ser del hito, asi que impide aprobarlo (`ilegible`).
        // `tareas` ya deja fuera las rutas que no son de una tarea.
        let mut fallos = Vec::new();
        for (ruta, doc) in tareas(estado, &rutas)? {
            let id = ruta.split_once('/').map_or("", |(c, _)| c).to_owned();
            let Some((sprint, abierta, aprobada)) = del_hito(&doc) else {
                fallos.push((id, "ilegible".to_owned()));
                continue;
            };
            if sprint != self.hito || !abierta {
                continue;
            }
            abiertas += 1;
            if !aprobada {
                candidatas.push((id, doc));
            }
        }
        if abiertas == 0 && fallos.is_empty() {
            return Err(self.rechazo("hito-vacio", &txt::HITO_VACIO, 0));
        }
        if candidatas.len() > MAX_HITO {
            return Err(self.rechazo("demasiadas", &txt::HITO_DEMASIADAS, candidatas.len()));
        }
        let planes: Vec<String> = candidatas
            .iter()
            .map(|(id, _)| p::ruta_plan_final(id))
            .collect();
        let planes = estado.leer_varios(&planes)?;
        let instante = instante(self.ahora);
        let quien = Aprobacion {
            instante: &instante,
            modo: self.modo,
        };
        let mut cambios = Vec::new();
        let mut lote = Vec::new();
        for ((id, doc), plan) in candidatas.into_iter().zip(planes) {
            // `del_hito` solo deja pasar las que se entienden: la otra es
            // una de la 0.16, que se convierte con `tc2 actualizar`.
            let Ok(Documento::Formato2(t, c)) = doc else {
                fallos.push((id, "formato-1".to_owned()));
                continue;
            };
            let ajena = de_otra_persona(
                &id,
                t.asignado_a.as_ref(),
                &self.asignado,
                NOMBRE,
                ("de-otra-persona", &txt::APROBAR_DE_OTRA_PERSONA),
            );
            let r = match ajena {
                Some((f, _)) => Err(f),
                None => aprobable(&id, t, c, plan.as_deref(), &rutas, &quien),
            };
            match r {
                Ok(Some(c)) => {
                    cambios.push(c);
                    lote.push(id);
                }
                Ok(None) => {}
                Err(Fallo::Rechazada { motivo, .. }) => fallos.push((id, motivo)),
                Err(e @ Fallo::Error(_)) => return Err(e),
            }
        }
        if !fallos.is_empty() {
            // En orden de ID, las ilegibles junto a las demas.
            fallos.sort();
            let n = fallos.len();
            *self.fallos.borrow_mut() = fallos;
            return Err(self.rechazo("no-listas", &txt::HITO_NO_LISTAS, n));
        }
        *self.lote.borrow_mut() = lote;
        Ok(cambios)
    }
}

/// `approve --pedir-cambios`: cerrar la ronda mayor con lo que hay que
/// cambiar del plan.
#[derive(Debug)]
pub struct PedirCambios {
    id: String,
    asignado: Asignado,
    contenido: String,
    ronda: RefCell<Option<u32>>,
    pub(crate) dueno: Dueno,
    /// La version que confirmo la persona (`--confirmar so`, TASK-291); por
    /// terminal, ninguna.
    version: Option<String>,
}

/// Lo que se confirma de `approve --pedir-cambios` junto con la version de
/// la tarea (TASK-291, D1 del plan): `plan=<version del plan>` (el blob de
/// su `plan-final.md`, [`crate::presencia::version_de`]) y el contenido
/// pedido con CRLF pasado a LF, como se escribe.
pub fn pedido_cambios(plan: Option<&str>, contenido: &str) -> String {
    format!(
        "plan={}\n{}",
        crate::presencia::version_de(plan),
        contenido.replace("\r\n", "\n")
    )
}

impl PedirCambios {
    /// Los cambios de `contenido` (CRLF pasa a LF) para la tarea `id`, por
    /// `quien` (persona o agente).
    pub fn nueva(id: &str, quien: &Quien, contenido: &str) -> Self {
        Self {
            id: id.to_owned(),
            asignado: quien.asignado(),
            contenido: contenido.replace("\r\n", "\n"),
            ronda: RefCell::new(None),
            dueno: Dueno::default(),
            version: None,
        }
    }

    /// Solo se escribe si la version de la tarea con [`pedido_cambios`] del
    /// plan de ahora es `version`, la que confirmo la persona (TASK-291).
    #[must_use]
    pub fn con_version(mut self, version: Option<&str>) -> Self {
        self.version = version.map(str::to_owned);
        self
    }

    /// La ronda que cerro (o ya estaba cerrada con lo mismo) el ultimo
    /// intento.
    pub fn ronda(&self) -> Option<u32> {
        *self.ronda.borrow()
    }
}

impl Operacion for PedirCambios {
    fn nombre(&self) -> &str {
        NOMBRE_CAMBIOS
    }

    fn anotacion(&self) -> String {
        AnotacionConDueno {
            orden: NOMBRE_CAMBIOS,
            id: &self.id,
            asignado: self.asignado.clone(),
            resto: None,
        }
        .escribir()
    }

    fn exige_red(&self) -> bool {
        // El contenido no cabe en la anotacion (como `plan guardar`).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        *self.ronda.borrow_mut() = None;
        let (t, _) = tarea_propia(
            estado,
            &self.id,
            &self.asignado,
            NOMBRE,
            ("de-otra-persona", &txt::APROBAR_DE_OTRA_PERSONA),
            &self.dueno,
        )?;
        if t.estado != EN_DISENO {
            return Err(por_estado(&self.id, &t.estado, NOMBRE, &[EN_DISENO]));
        }
        if t.plan_aprobado {
            return Err(Fallo::de_tarea(
                "plan-aprobado",
                Mensaje::nuevo(&txt::PLAN_APROBADO),
                &self.id,
            ));
        }
        if self.version.is_some() {
            let plan = estado.leer(&p::ruta_plan_final(&self.id))?;
            crate::ciclo::operacion::exigir_version(
                estado,
                (&self.id, NOMBRE),
                self.version.as_deref(),
                &pedido_cambios(plan.as_deref(), &self.contenido),
            )?;
        }
        let (ronda, _, cerrada) = ronda_mayor(&estado.rutas(), &self.id);
        if ronda == 0 {
            return Err(Fallo::de_tarea(
                "sin-ronda",
                Mensaje::nuevo(&txt::SIN_RONDA),
                &self.id,
            ));
        }
        let ruta = p::ruta_brainstorm(&self.id, &p::nombre_cambios_pedidos(ronda));
        if cerrada {
            // Lo mismo otra vez: nada que escribir; otra cosa, a la
            // siguiente ronda.
            if estado.leer(&ruta)?.as_deref() == Some(self.contenido.as_str()) {
                *self.ronda.borrow_mut() = Some(ronda);
                return Ok(Vec::new());
            }
            return Err(Fallo::de_tarea(
                "ronda-cerrada",
                Mensaje::nuevo(&txt::RONDA_CERRADA).con("ronda", ronda.to_string()),
                &self.id,
            ));
        }
        *self.ronda.borrow_mut() = Some(ronda);
        Ok(vec![Cambio::nuevo(ruta, self.contenido.clone())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{EnMemoria, ana, cuenta, motivo};
    use crate::tarea::{Cuerpo, DESCARTADA, Transicion};
    use std::collections::BTreeMap;

    /// 2026-11-19T10:20:30Z.
    const AHORA: u64 = 1_795_083_630;

    /// Ana en un terminal.
    fn persona() -> Quien {
        Quien::Persona(cuenta(7, "ana"))
    }

    fn md(id: &str, estado: &str) -> String {
        let mut t = Tarea::nueva(id, "Uno", "2026-11-01");
        t.estado = estado.to_owned();
        let mut c = Cuerpo::con_enunciado("Que haga algo", &["a".to_owned()]);
        c.anadir_transicion(&Transicion {
            fecha: "2026-11-18T09:00:00Z",
            fase: "plan",
            modo: "semiautomatico",
            decidido_por: "agente",
            version: crate::VERSION,
        });
        t.escribir(&c)
    }

    /// Un plan redactado con `titulo` y `## Reutilizacion (Regla 4D)`
    /// rellena (TASK-170a).
    fn plan_ok(titulo: &str) -> String {
        format!(
            "{titulo}\n\n## Reutilizacion (Regla 4D)\n\n- `Cuerpo::seccion` (tarea/cuerpo.rs)\n"
        )
    }

    /// Criterio 1: el agente no puede construir un `Aprobar` (RR-04).
    #[test]
    fn solo_una_persona_aprueba() {
        assert!(Aprobar::nueva("TASK-001", &ana(), AHORA).is_none());
        assert!(Aprobar::nueva("TASK-001", &persona(), AHORA).is_some());
    }

    /// Criterio 3 (unitario): aprueba un plan redactado con la fila de la
    /// persona y el modo congelado; el esqueleto, otra persona, el estado,
    /// la pausa y la falta de plan se rechazan; ya aprobado no cambia nada.
    #[test]
    fn aplicar_aprueba_y_rechaza() {
        let roles = roles::seleccionar(1, &[]);
        let esqueleto = p::plan_final("TASK-002", "Uno", &roles);
        let pf = |id: &str| format!("{id}/planificacion/plan-final.md");
        let otra = md("TASK-003", "en-diseno")
            .replace("asignado_a: null", "asignado_a: {id: 9, login: \"beto\"}");
        let e = EnMemoria(BTreeMap::from([
            ("TASK-001/tarea.md".to_owned(), md("TASK-001", "en-diseno")),
            (pf("TASK-001"), plan_ok("# Mi plan")),
            ("TASK-002/tarea.md".to_owned(), md("TASK-002", "en-diseno")),
            (pf("TASK-002"), esqueleto.replace('\n', "\r\n")),
            ("TASK-003/tarea.md".to_owned(), otra),
            (pf("TASK-003"), plan_ok("# Plan")),
            (
                "TASK-004/tarea.md".to_owned(),
                md("TASK-004", "planificada"),
            ),
            (pf("TASK-004"), plan_ok("# Plan")),
            (
                "TASK-005/tarea.md".to_owned(),
                md("TASK-005", "en-diseno").replace("plan_aprobado: false", "plan_aprobado: true"),
            ),
            ("TASK-006/tarea.md".to_owned(), md("TASK-006", "en-diseno")),
            (
                "TASK-007/tarea.md".to_owned(),
                md("TASK-007", "en-diseno")
                    + "| 2026-11-18T10:00:00Z | pausa | manual | agente | 0.1 |\n",
            ),
            (pf("TASK-007"), plan_ok("# Plan")),
        ]));
        let aplicar = |id: &str| {
            let op = Aprobar::nueva(id, &persona(), AHORA)
                .unwrap_or_else(|| unreachable!())
                .con_config(&Config::suelo());
            (op.aplicar(&e), op.dueno.login())
        };
        let (r, _) = aplicar("TASK-001");
        let rutas: Vec<String> = r
            .as_ref()
            .map(|c| c.iter().map(|x| x.ruta.clone()).collect())
            .unwrap_or_default();
        assert_eq!(rutas, ["TASK-001/tarea.md"], "{r:?}");
        let tarea = r
            .ok()
            .and_then(|c| c.first().map(|x| x.contenido.clone()))
            .unwrap_or_default();
        assert!(tarea.contains("\nplan_aprobado: true\n"), "{tarea}");
        assert!(tarea.contains("\nactualizado: \"2026-11-19\"\n"), "{tarea}");
        assert!(
            tarea.ends_with(&format!(
                "| 2026-11-19T10:20:30Z | approve | semiautomatico | persona | {} |\n",
                crate::VERSION
            )),
            "{tarea}"
        );
        assert_eq!(motivo(&aplicar("TASK-002").0), Some("plan-esqueleto"));
        let (r, dueno) = aplicar("TASK-003");
        assert_eq!(
            (motivo(&r), dueno.as_deref()),
            (Some("de-otra-persona"), Some("beto"))
        );
        assert_eq!(motivo(&aplicar("TASK-004").0), Some("estado-no-valido"));
        assert_eq!(aplicar("TASK-005").0, Ok(Vec::new()));
        assert_eq!(motivo(&aplicar("TASK-006").0), Some("sin-plan"));
        assert_eq!(motivo(&aplicar("TASK-007").0), Some("pausada"));
        assert_eq!(motivo(&aplicar("TASK-009").0), Some("no-existe"));
    }

    /// TASK-170a: un plan sin `## Reutilizacion (Regla 4D)`, con ella vacia
    /// o con solo el hueco del esqueleto da `plan-sin-reutilizacion-4d` y no
    /// escribe nada; con contenido se aprueba. En el hito, la tarea sin ella
    /// impide el lote con ese motivo.
    #[test]
    fn approve_exige_la_reutilizacion_4d() {
        let pf = |id: &str| format!("{id}/planificacion/plan-final.md");
        let hueco = format!(
            "# Plan\n\n## Reutilizacion (Regla 4D)\n\n{}\n\n## Riesgos\n\nninguno\n",
            p::HUECO_REUTILIZACION
        );
        let planes = [
            (
                "TASK-001",
                "# Plan\n\n## Enfoque propuesto\n\nhecho\n".to_owned(),
            ),
            (
                "TASK-002",
                "# Plan\n\n## Reutilizacion (Regla 4D)\n\n \n\n## Riesgos\n\nninguno\n".to_owned(),
            ),
            ("TASK-003", hueco),
            ("TASK-004", plan_ok("# Plan").replace('\n', "\r\n")),
        ];
        let mut m = BTreeMap::new();
        for (id, plan) in &planes {
            m.insert(format!("{id}/tarea.md"), md_sprint(id, "en-diseno", 4));
            m.insert(pf(id), plan.clone());
        }
        let e = EnMemoria(m);
        let aplicar = |id: &str| {
            Aprobar::nueva(id, &persona(), AHORA)
                .unwrap_or_else(|| unreachable!())
                .aplicar(&e)
        };
        for id in ["TASK-001", "TASK-002", "TASK-003"] {
            let r = aplicar(id);
            assert!(matches!(r, Err(Fallo::Rechazada { .. })), "{id}: {r:?}");
            assert_eq!(motivo(&r), Some("plan-sin-reutilizacion-4d"), "{id}");
            // TASK-256: el final del texto de `approve` no cambia.
            if let Err(Fallo::Rechazada { diagnostico, .. }) = &r {
                let d = diagnostico.texto(crate::i18n::Idioma::Es);
                assert!(
                    d.ends_with("publicalo con tc2 plan guardar y vuelve a aprobar"),
                    "{id}: {d}"
                );
            }
        }
        let r = aplicar("TASK-004");
        assert_eq!(
            r.map(|c| c.iter().map(|x| x.ruta.clone()).collect::<Vec<_>>()),
            Ok(vec!["TASK-004/tarea.md".to_owned()])
        );
        let op = hito(4);
        assert_eq!(motivo(&op.aplicar(&e)), Some("no-listas"));
        assert_eq!(
            op.fallos(),
            ["TASK-001", "TASK-002", "TASK-003"]
                .map(|id| (id.to_owned(), "plan-sin-reutilizacion-4d".to_owned()))
        );
    }

    /// TASK-170a: el esqueleto de antes (sin `## Reutilizacion (Regla 4D)`,
    /// guardado aqui tal cual) y el de ahora son esqueleto: `approve` dice
    /// `plan-esqueleto`, no `plan-sin-reutilizacion-4d`.
    #[test]
    fn esqueleto_viejo_y_nuevo() {
        const VIEJO: &str = "# Plan — TASK-001: Uno\n\n(Sin brainstorm: el carril y la complejidad resuelven cero roles; el plan se redacta desde el enunciado.)\n\n## Enfoque propuesto\n\nDuracion estimada: N min\n\n\n## Riesgos aceptados y que los contiene\n\n\n## Plan de pruebas\n\nTests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):\n\n\n## Lo que necesita decision de una persona\n\n\n## Troceo\n\n";
        let t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
        let nuevo = p::plan_final("TASK-001", "Uno", &[]);
        assert_ne!(nuevo, VIEJO);
        assert!(es_esqueleto(VIEJO, &t, &[]));
        assert!(es_esqueleto(&nuevo, &t, &[]));
        let e = EnMemoria(BTreeMap::from([
            ("TASK-001/tarea.md".to_owned(), md("TASK-001", "en-diseno")),
            (p::ruta_plan_final("TASK-001"), VIEJO.replace('\n', "\r\n")),
        ]));
        let op = Aprobar::nueva("TASK-001", &persona(), AHORA).unwrap_or_else(|| unreachable!());
        assert_eq!(motivo(&op.aplicar(&e)), Some("plan-esqueleto"));
    }

    /// El esqueleto de una ronda con unificador (cuatro roles) tambien se
    /// reconoce; un plan redactado, no.
    #[test]
    fn esqueleto_de_cualquier_juego_de_roles() {
        let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
        t.etiquetas = vec!["wasm".to_owned()];
        let cinco = roles::seleccionar(4, &t.etiquetas);
        let cuatro = roles::seleccionar(4, &[]);
        for r in [&cinco, &cuatro, &Vec::new()] {
            assert!(es_esqueleto(&p::plan_final("TASK-001", "Uno", r), &t, &[]));
        }
        assert!(!es_esqueleto("# Plan\n", &t, &[]));
        let b = "TASK-001/planificacion/brainstorm/";
        let rutas = vec![
            format!("{b}peticion-brainstorm-riesgos-1.md"),
            format!("{b}peticion-brainstorm-arquitectura-1.md"),
            format!("{b}peticion-unificador-1.md"),
        ];
        let dos: Vec<Rol> = roles::todos()
            .filter(|r| ["brainstorm-arquitectura", "brainstorm-riesgos"].contains(&r.id))
            .copied()
            .collect();
        assert_eq!(juegos_de_rondas(&rutas, "TASK-001"), vec![dos]);
    }

    /// 4D-66: `ronda_mayor` y `juegos_de_rondas` leen los nombres con la
    /// misma regla: una peticion con ceros delante no es de ninguna ronda.
    #[test]
    fn ronda_mayor_y_juegos_coinciden_con_ceros_delante() {
        let b = "TASK-001/planificacion/brainstorm/";
        let rutas = vec![
            format!("{b}peticion-brainstorm-arquitectura-1.md"),
            format!("{b}peticion-plan-1.md"),
            format!("{b}peticion-brainstorm-riesgos-01.md"),
            format!("{b}peticion-plan-01.md"),
            format!("{b}peticion-unificador-02.md"),
        ];
        let (ronda, peticiones, cerrada) = ronda_mayor(&rutas, "TASK-001");
        assert_eq!(
            (ronda, cerrada),
            (1, false),
            "ronda_mayor cuenta peticion-plan-01.md"
        );
        assert_eq!(
            peticiones,
            [
                "peticion-brainstorm-arquitectura-1.md",
                "peticion-plan-1.md"
            ]
        );
        let arquitectura: Vec<Rol> = roles::todos()
            .filter(|r| r.id == "brainstorm-arquitectura")
            .copied()
            .collect();
        assert_eq!(juegos_de_rondas(&rutas, "TASK-001"), vec![arquitectura]);
    }

    /// Los roles elegidos por dominio (F4-6): carril `fix` con la etiqueta
    /// `wasm` deja el esqueleto de arquitectura y rendimiento, un juego que
    /// `roles::seleccionar` no da. Solo lo reconoce la ronda de sus
    /// peticiones (A3-02); sin las rutas, no.
    #[test]
    fn esqueleto_de_los_roles_de_la_ronda() {
        let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
        t.etiquetas = vec!["wasm".to_owned()];
        let juego: Vec<Rol> = roles::todos()
            .filter(|r| ["brainstorm-arquitectura", "brainstorm-rendimiento"].contains(&r.id))
            .copied()
            .collect();
        assert_eq!(juego.len(), 2);
        let b = "TASK-001/planificacion/brainstorm/";
        let rutas = vec![
            format!("{b}peticion-brainstorm-arquitectura-1.md"),
            format!("{b}peticion-brainstorm-rendimiento-1.md"),
            format!("{b}peticion-unificador-1.md"),
        ];
        let plan = p::plan_final("TASK-001", "Uno", &juego);
        assert!(es_esqueleto(&plan, &t, &rutas));
        assert!(!es_esqueleto(&plan, &t, &[]));
    }

    /// `exige_red` y el sello firmado con `Plan-Blob` de `plan-final.md`.
    #[test]
    fn exige_red_y_firma_con_plan_blob() {
        let op = Aprobar::nueva("TASK-001", &persona(), AHORA).unwrap_or_else(|| unreachable!());
        assert!(op.exige_red());
        assert_eq!(
            op.sello(),
            Sello::Firmado {
                trailers: vec![(
                    "Plan-Blob",
                    "TASK-001/planificacion/plan-final.md".to_owned()
                )],
                fijos: vec![]
            }
        );
        assert_eq!(op.anotacion(), "approve|TASK-001|7|ana");
        let c = PedirCambios::nueva("TASK-001", &persona(), "x");
        assert!(c.exige_red());
        assert_eq!(c.sello(), Sello::Normal);
    }

    /// TASK-259: con `con_lote`, el sello lleva tras el `Plan-Blob` los
    /// trailers `Origen` y `Lote`, que [`MarcaLote::leer`] lee de vuelta; un
    /// `Lote:` ilegible (id corto, `k` fuera de `1..=n`, sin `/`) se ignora
    /// (D8), y un origen fuera del conjunto cerrado tambien.
    #[test]
    fn marca_de_lote_ida_y_vuelta() {
        let marca = MarcaLote {
            id: "0123456789abcdef".repeat(2),
            k: 2,
            n: 3,
            origen: OrigenLote::Panel,
        };
        let op = Aprobar::nueva("TASK-001", &persona(), AHORA)
            .unwrap_or_else(|| unreachable!())
            .con_lote(marca.clone());
        let Sello::Firmado { fijos, .. } = op.sello() else {
            unreachable!()
        };
        assert_eq!(
            fijos,
            [
                ("Origen", "panel".to_owned()),
                ("Lote", format!("{} 2/3", marca.id)),
            ]
        );
        let mensaje: String = fijos.iter().map(|(c, v)| format!("{c}: {v}\n")).collect();
        assert_eq!(MarcaLote::leer(&mensaje), Some(marca.clone()));
        let id = &marca.id;
        for malo in [
            format!("Origen: panel\nLote: {} 1/2\n", &id[..31]),
            format!("Origen: panel\nLote: {id} 0/2\n"),
            format!("Origen: panel\nLote: {id} 3/2\n"),
            format!("Origen: panel\nLote: {id} 1-2\n"),
            format!("Origen: web\nLote: {id} 1/2\n"),
            format!("Lote: {id} 1/2\n"),
        ] {
            assert_eq!(MarcaLote::leer(&malo), None, "{malo}");
        }
        assert_eq!(OrigenLote::desde("cli"), Some(OrigenLote::Cli));
    }

    /// D1a: los cambios pedidos van a la ronda mayor; repetirlos no cambia
    /// nada; otros, con la ronda ya cerrada, se rechazan; sin ronda o con el
    /// plan aprobado, tambien. El agente puede pedirlos.
    #[test]
    fn pedir_cambios_cierra_la_ronda_mayor() {
        let b = "TASK-001/planificacion/brainstorm/";
        let mut e = EnMemoria(BTreeMap::from([
            ("TASK-001/tarea.md".to_owned(), md("TASK-001", "en-diseno")),
            (format!("{b}peticion-plan-1.md"), "p".to_owned()),
            (format!("{b}peticion-unificador-2.md"), "u".to_owned()),
            ("TASK-002/tarea.md".to_owned(), md("TASK-002", "en-diseno")),
            (
                "TASK-003/tarea.md".to_owned(),
                md("TASK-003", "en-diseno").replace("plan_aprobado: false", "plan_aprobado: true"),
            ),
        ]));
        let agente = ana();
        let op = PedirCambios::nueva("TASK-001", &agente, "cambia a\r\n");
        let r = op.aplicar(&e);
        assert_eq!(
            r,
            Ok(vec![Cambio::nuevo(
                format!("{b}cambios-pedidos-2.md"),
                "cambia a\n"
            )])
        );
        assert_eq!(op.ronda(), Some(2));
        e.0.insert(format!("{b}cambios-pedidos-2.md"), "cambia a\n".into());
        assert_eq!(op.aplicar(&e), Ok(Vec::new()));
        let otro = PedirCambios::nueva("TASK-001", &agente, "otra cosa\n");
        assert_eq!(motivo(&otro.aplicar(&e)), Some("ronda-cerrada"));
        let sin = PedirCambios::nueva("TASK-002", &agente, "x\n");
        assert_eq!(motivo(&sin.aplicar(&e)), Some("sin-ronda"));
        let ya = PedirCambios::nueva("TASK-003", &agente, "x\n");
        assert_eq!(motivo(&ya.aplicar(&e)), Some("plan-aprobado"));
    }

    /// TASK-291, criterio 2 (unitario): con `--confirmar so`, los cambios
    /// pedidos solo se escriben con la version de la tarea, del plan y del
    /// contenido de ahora; el contenido con CRLF confirmado vale para el de
    /// LF; otro plan, otra tarea u otro contenido, `version-cambiada` (antes
    /// de `sin-ronda`); sin version, como siempre.
    #[test]
    fn con_version_solo_escribe_lo_confirmado() {
        use crate::ciclo::operacion::version_de_tarea;
        let b = "TASK-001/planificacion/brainstorm/";
        let pf = "TASK-001/planificacion/plan-final.md";
        let md1 = md("TASK-001", "en-diseno");
        let e = EnMemoria(BTreeMap::from([
            ("TASK-001/tarea.md".to_owned(), md1.clone()),
            (format!("{b}peticion-plan-1.md"), "p".to_owned()),
            (pf.to_owned(), "plan v1\n".to_owned()),
            ("TASK-002/tarea.md".to_owned(), md("TASK-002", "en-diseno")),
        ]));
        let op = |id: &str, contenido: &str, v: Option<&str>| {
            PedirCambios::nueva(id, &persona(), contenido)
                .con_version(v)
                .aplicar(&e)
        };
        let v = |plan: Option<&str>, contenido: &str| {
            version_de_tarea(Some(&md1), &pedido_cambios(plan, contenido))
        };
        let buena = v(Some("plan v1\n"), "cambia a\r\n");
        assert_eq!(buena, v(Some("plan v1\n"), "cambia a\n"));
        assert!(op("TASK-001", "cambia a\n", Some(&buena)).is_ok_and(|c| c.len() == 1));
        assert!(op("TASK-001", "cambia a\n", None).is_ok_and(|c| c.len() == 1));
        for mala in [
            v(Some("plan v2\n"), "cambia a\n"),
            v(Some("plan v1\n"), "otra cosa\n"),
            version_de_tarea(
                Some("otra"),
                &pedido_cambios(Some("plan v1\n"), "cambia a\n"),
            ),
        ] {
            assert_eq!(
                motivo(&op("TASK-001", "cambia a\n", Some(&mala))),
                Some("version-cambiada")
            );
        }
        // Sin ronda: con una version mala sale antes `version-cambiada`.
        assert_eq!(
            motivo(&op("TASK-002", "x\n", Some(&buena))),
            Some("version-cambiada")
        );
        assert_eq!(motivo(&op("TASK-002", "x\n", None)), Some("sin-ronda"));
    }

    /// `tarea.md` de `id` en `estado` y en el sprint `sprint`.
    fn md_sprint(id: &str, estado: &str, sprint: u32) -> String {
        let Ok(Documento::Formato2(mut t, c)) = crate::tarea::leer(&md(id, "en-diseno")) else {
            unreachable!()
        };
        estado.clone_into(&mut t.estado);
        if estado == DESCARTADA {
            t.motivo = Some("ya no hace falta".to_owned());
        }
        t.sprint = sprint;
        let texto = t.escribir(&c);
        assert!(crate::tarea::leer(&texto).is_ok(), "{texto}");
        texto
    }

    fn id(n: usize) -> String {
        format!("TASK-{n:03}")
    }

    fn plan_de(n: usize) -> String {
        p::ruta_plan_final(&id(n))
    }

    fn hito(n: u32) -> AprobarHito {
        AprobarHito::nueva(n, &persona(), AHORA)
            .unwrap_or_else(|| unreachable!())
            .con_config(&Config::suelo())
    }

    /// C2 de TASK-038: el agente no puede construir un `AprobarHito`
    /// (RR-04); el sello es firmado y la anotacion lleva el hito.
    #[test]
    fn solo_una_persona_aprueba_un_hito() {
        assert!(AprobarHito::nueva(4, &ana(), AHORA).is_none());
        let op = hito(4);
        assert!(op.exige_red());
        assert_eq!(op.anotacion(), "approve-hito|4|7|ana");
        assert_eq!(
            op.sello(),
            Sello::Firmado {
                trailers: vec![],
                fijos: vec![]
            }
        );
    }

    /// C1 de TASK-038 (unitario): diez planes del sprint 4 de una vez, con
    /// la misma fila e instante; la ya aprobada, la terminada y la de otro
    /// sprint no entran; el sello lleva diez `Plan-Blob` en orden de ID.
    #[test]
    fn aplicar_hito_aprueba_diez() {
        let mut m = BTreeMap::new();
        for n in 1..=10 {
            m.insert(
                format!("{}/tarea.md", id(n)),
                md_sprint(&id(n), "en-diseno", 4),
            );
            m.insert(plan_de(n), plan_ok(&format!("# Plan {n}")));
        }
        m.insert(
            "TASK-011/tarea.md".to_owned(),
            md_sprint("TASK-011", "en-diseno", 4)
                .replace("plan_aprobado: false", "plan_aprobado: true"),
        );
        m.insert(plan_de(11), plan_ok("# Plan"));
        m.insert(
            "TASK-012/tarea.md".to_owned(),
            md_sprint("TASK-012", "terminada", 4),
        );
        m.insert(
            "TASK-013/tarea.md".to_owned(),
            md_sprint("TASK-013", "en-diseno", 3),
        );
        m.insert(plan_de(13), plan_ok("# Plan"));
        let e = EnMemoria(m);
        let op = hito(4);
        let cambios = op.aplicar(&e).unwrap_or_default();
        let esperadas: Vec<String> = (1..=10).map(id).collect();
        let rutas: Vec<String> = cambios.iter().map(|c| c.ruta.clone()).collect();
        assert_eq!(
            rutas,
            esperadas
                .iter()
                .map(|i| format!("{i}/tarea.md"))
                .collect::<Vec<_>>()
        );
        let fila = format!(
            "| 2026-11-19T10:20:30Z | approve | semiautomatico | persona | {} |\n",
            crate::VERSION
        );
        for c in &cambios {
            assert!(c.contenido.contains("\nplan_aprobado: true\n"), "{c:?}");
            assert!(c.contenido.contains("\nactualizado: \"2026-11-19\"\n"));
            assert!(c.contenido.ends_with(&fila), "{}", c.contenido);
        }
        assert_eq!(op.aprobadas(), esperadas);
        assert!(op.fallos().is_empty());
        assert_eq!(
            op.sello(),
            Sello::Firmado {
                trailers: (1..=10).map(|n| (PLAN_BLOB, plan_de(n))).collect(),
                fijos: vec![]
            }
        );
    }

    /// C1 de TASK-038 (unitario): todo o nada. Una sin plan y otra en pausa
    /// rechazan el hito entero (`no-listas`, con las dos y su motivo, sin
    /// lote ni trailers); otra persona tambien; sin abiertas, `hito-vacio`;
    /// 21 por aprobar, `demasiadas`; todas aprobadas, nada que hacer.
    #[test]
    fn hito_todo_o_nada() {
        let mut m = BTreeMap::new();
        // Sprint 4: una lista, una sin plan, una en pausa.
        m.insert(
            "TASK-001/tarea.md".to_owned(),
            md_sprint("TASK-001", "en-diseno", 4),
        );
        m.insert(plan_de(1), plan_ok("# Plan"));
        m.insert(
            "TASK-002/tarea.md".to_owned(),
            md_sprint("TASK-002", "planificada", 4),
        );
        m.insert(
            "TASK-003/tarea.md".to_owned(),
            md_sprint("TASK-003", "en-diseno", 4)
                + "| 2026-11-18T10:00:00Z | pausa | manual | agente | 0.1 |\n",
        );
        m.insert(plan_de(3), plan_ok("# Plan"));
        // Sprint 5: solo terminadas o descartadas.
        m.insert(
            "TASK-004/tarea.md".to_owned(),
            md_sprint("TASK-004", "terminada", 5),
        );
        m.insert(
            "TASK-005/tarea.md".to_owned(),
            md_sprint("TASK-005", "descartada", 5),
        );
        // Sprint 7: todas aprobadas.
        m.insert(
            "TASK-006/tarea.md".to_owned(),
            md_sprint("TASK-006", "en-diseno", 7)
                .replace("plan_aprobado: false", "plan_aprobado: true"),
        );
        // Sprint 8: la de otra persona.
        m.insert(
            "TASK-007/tarea.md".to_owned(),
            md_sprint("TASK-007", "en-diseno", 8)
                .replace("asignado_a: null", "asignado_a: {id: 9, login: \"beto\"}"),
        );
        m.insert(plan_de(7), plan_ok("# Plan"));
        // Sprint 6: 21 por aprobar.
        for n in 100..121 {
            m.insert(
                format!("{}/tarea.md", id(n)),
                md_sprint(&id(n), "en-diseno", 6),
            );
            m.insert(plan_de(n), plan_ok("# Plan"));
        }
        let e = EnMemoria(m);

        let op = hito(4);
        let r = op.aplicar(&e);
        assert_eq!(motivo(&r), Some("no-listas"), "{r:?}");
        assert_eq!(
            op.fallos(),
            vec![
                ("TASK-002".to_owned(), "estado-no-valido".to_owned()),
                ("TASK-003".to_owned(), "pausada".to_owned()),
            ]
        );
        assert!(op.aprobadas().is_empty());
        assert_eq!(
            op.sello(),
            Sello::Firmado {
                trailers: vec![],
                fijos: vec![]
            }
        );

        assert_eq!(motivo(&hito(5).aplicar(&e)), Some("hito-vacio"));
        assert_eq!(motivo(&hito(9).aplicar(&e)), Some("hito-vacio"));
        assert_eq!(motivo(&hito(6).aplicar(&e)), Some("demasiadas"));
        assert_eq!(hito(7).aplicar(&e), Ok(Vec::new()));
        let op = hito(8);
        assert_eq!(motivo(&op.aplicar(&e)), Some("no-listas"));
        assert_eq!(
            op.fallos(),
            vec![("TASK-007".to_owned(), "de-otra-persona".to_owned())]
        );

        // Una en `en-diseno` sin plan-final.md: `sin-plan`.
        let mut m = e.0.clone();
        m.insert(
            "TASK-002/tarea.md".to_owned(),
            md_sprint("TASK-002", "en-diseno", 4),
        );
        m.remove(&plan_de(3));
        m.insert(
            "TASK-003/tarea.md".to_owned(),
            md_sprint("TASK-003", "en-diseno", 4),
        );
        let op = hito(4);
        assert_eq!(motivo(&op.aplicar(&EnMemoria(m))), Some("no-listas"));
        assert_eq!(
            op.fallos(),
            vec![
                ("TASK-002".to_owned(), "sin-plan".to_owned()),
                ("TASK-003".to_owned(), "sin-plan".to_owned()),
            ]
        );
    }

    /// MEN-1 de la revision de TASK-038: un `tarea.md` que no se entiende
    /// (no se sabe su sprint) falla cerrado: el hito se rechaza con
    /// `no-listas` y `TASK-002:ilegible`, sin lote; tambien en lugar de
    /// `hito-vacio`. Las rutas que no son de una tarea no cuentan.
    #[test]
    fn hito_con_tarea_ilegible_falla_cerrado() {
        let mut m = BTreeMap::from([
            (
                "TASK-001/tarea.md".to_owned(),
                md_sprint("TASK-001", "en-diseno", 4),
            ),
            (plan_de(1), plan_ok("# Plan")),
            (
                "TASK-002/tarea.md".to_owned(),
                "basura sin cabecera\n".to_owned(),
            ),
            ("TASK-003/notas.md".to_owned(), "basura\n".to_owned()),
            ("ROADMAP.md".to_owned(), "basura\n".to_owned()),
        ]);
        let op = hito(4);
        let r = op.aplicar(&EnMemoria(m.clone()));
        assert_eq!(motivo(&r), Some("no-listas"), "{r:?}");
        assert_eq!(
            op.fallos(),
            vec![("TASK-002".to_owned(), "ilegible".to_owned())]
        );
        assert!(op.aprobadas().is_empty());
        assert_eq!(
            op.sello(),
            Sello::Firmado {
                trailers: vec![],
                fijos: vec![]
            }
        );
        // Sin ninguna abierta del hito, la ilegible tampoco deja decir
        // `hito-vacio`.
        assert_eq!(
            motivo(&hito(9).aplicar(&EnMemoria(m.clone()))),
            Some("no-listas")
        );
        // Sin la ilegible, las rutas que no son de una tarea no estorban.
        m.remove("TASK-002/tarea.md");
        assert_eq!(hito(4).aplicar(&EnMemoria(m)).map(|c| c.len()), Ok(1));
    }

    /// Exactamente en el tope (20) si se aprueba.
    #[test]
    fn hito_justo_en_el_tope() {
        let mut m = BTreeMap::new();
        for n in 1..=MAX_HITO {
            m.insert(
                format!("{}/tarea.md", id(n)),
                md_sprint(&id(n), "en-diseno", 4),
            );
            m.insert(plan_de(n), plan_ok("# Plan"));
        }
        // D5a: una ya aprobada del mismo sprint no cuenta para el tope.
        m.insert(
            "TASK-099/tarea.md".to_owned(),
            md_sprint("TASK-099", "en-diseno", 4)
                .replace("plan_aprobado: false", "plan_aprobado: true"),
        );
        let op = hito(4);
        assert_eq!(op.aplicar(&EnMemoria(m)).map(|c| c.len()), Ok(MAX_HITO));
    }

    /// TASK-155 (4D-15): `approve` de una tarea de otra persona pasa por el
    /// preambulo comun (`tarea_propia`): rechazo `de-otra-persona` con
    /// `asignado=` y el login, que el siguiente intento sobre una propia
    /// limpia. En el hito, la de otra persona y la heredada se rechazan por
    /// tarea antes de mirar su plan.
    #[test]
    fn approve_y_hito_de_otra_persona() {
        let beto = |id: &str, sprint: u32| {
            md_sprint(id, "en-diseno", sprint)
                .replace("asignado_a: null", "asignado_a: {id: 9, login: \"beto\"}")
        };
        let e = EnMemoria(BTreeMap::from([
            ("TASK-001/tarea.md".to_owned(), beto("TASK-001", 4)),
            (
                "TASK-002/tarea.md".to_owned(),
                md_sprint("TASK-002", "en-diseno", 4)
                    .replace("asignado_a: null", "asignado_a: \"ana@x.com\""),
            ),
            (
                "TASK-003/tarea.md".to_owned(),
                md_sprint("TASK-003", "en-diseno", 4),
            ),
            (plan_de(3), plan_ok("# Plan")),
        ]));
        let op = Aprobar::nueva("TASK-001", &persona(), AHORA).unwrap_or_else(|| unreachable!());
        let i = match op.aplicar(&e) {
            Err(f) => crate::estado::con_dueno(f.informe(NOMBRE), op.dueno.login()),
            Ok(c) => unreachable!("{c:?}"),
        };
        assert!(
            i.linea()
                .starts_with("approve rechazada motivo=de-otra-persona asignado=beto"),
            "{}",
            i.linea()
        );
        let op = Aprobar::nueva("TASK-002", &persona(), AHORA).unwrap_or_else(|| unreachable!());
        assert_eq!(motivo(&op.aplicar(&e)), Some("asignado-heredado"));
        assert_eq!(op.dueno.login(), None);
        let op = hito(4);
        assert_eq!(motivo(&op.aplicar(&e)), Some("no-listas"));
        assert_eq!(
            op.fallos(),
            vec![
                ("TASK-001".to_owned(), "de-otra-persona".to_owned()),
                ("TASK-002".to_owned(), "asignado-heredado".to_owned()),
            ]
        );
    }
}
