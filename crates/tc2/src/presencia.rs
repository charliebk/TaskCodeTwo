//! Confirmacion personal (TASK-245, F11-9b; adenda TASK-245 del ADR F11-1):
//! el camino `--confirmar so` de `approve`, `finish`, `criterios` y
//! `ronda-extra`; desde TASK-291, tambien de `approve --pedir-cambios`,
//! `liberar`, `reasignar` y `dependencias` (y, con TASK-292, del resto de
//! [`Verbo`]).
//!
//! La confirmacion no es un «si» delante de la operacion: es una **firma**
//! de un [`Desafio`] (el [`Verbo`] cerrado, id, version y un `nonce`; un
//! verbo no comparte nombre con otro, asi que la firma de uno no vale para
//! otro, TASK-265) con la clave de firma
//! de la persona (`user.signingkey`), que tiene que ser FIDO
//! ([`Proteccion::Fido`], una `ecdsa-sk` con Windows Hello; con frase no
//! vale: [`admite`]). La pide el propio proceso que hace la operacion, por
//! el `ssh-keygen` del sistema, por ruta absoluta ([`SSH_KEYGEN_SISTEMA`]) y
//! con el entorno vaciado salvo una lista blanca corta ([`SSH_HEREDADAS`]:
//! ni askpass, ni ayudante FIDO `SSH_SK_HELPER`, ni `SSH_AUTH_SOCK`). Eso no
//! aparta al agente de SSH: en Windows se alcanza por la tuberia por defecto
//! `\\.\pipe\openssh-ssh-agent` aunque no haya `SSH_AUTH_SOCK`. Lo que
//! garantiza tc2 es que la firma se verifica con `ssh-keygen -Y verify` sin
//! `no-touch-required` ([`veredicto_de_firma`]): una firma sin el bit de
//! presencia no vale. Que para poner ese bit Windows Hello pida un gesto, y
//! cual (PIN, huella o cara), lo decide Windows, no tc2; con la cara basta
//! estar delante (M-R3-1 de TASK-245 y nota TASK-257 del ADR F11-1).
//!
//! Antes del gesto ([`previo_confirmado`], TASK-265, adenda TASK-265 del
//! ADR F11-2, D2): el cerrojo de la confirmacion del usuario, la version
//! vista (la del clon sin red, o la de `--vistas`), un `fetch` de `origin`
//! (sin token, con las credenciales de git de siempre, y sin escribir la
//! rama de estado) y la version de ahora; si difieren, `rechazada
//! motivo=version-cambiada` sin desafio ni gesto. La comprobacion tras el
//! gesto (la version confirmada es la que se escribe) sigue en cada
//! operacion.
//!
//! Solo con [`Veredicto::Concedida`], y despues, se lee el token de la
//! persona con `gh auth token` ([`FuenteToken`], decision 2 de Carlos), se
//! resuelve la identidad como con terminal ([`crate::identidad::resolver`])
//! y se exige a la persona ([`crate::identidad::exigir_persona`]). Cualquier
//! otro veredicto falla cerrado antes de leer el token y de escribir nada:
//! `rechazada motivo=confirmacion`,
//! `motivo=confirmacion-no-disponible` (fuera de Windows, decision 3) o
//! `motivo=clave-sin-proteger` (decision 1).
//!
//! Ninguna variable de entorno ni configuracion elige el [`Confirmador`] ni
//! la [`FuenteToken`]: los fija `lib.rs` (el real) y los tests de la
//! biblioteca (dobles en proceso). El `ssh-keygen` va por ruta absoluta;
//! `gh` no: [`GhAuthToken`] lo busca en el `PATH` (H4 de TASK-245,
//! descartado en TASK-257, ver su doc).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::contrato::{Informe, Resultado};
use crate::estado::{self, Estado};
use crate::git::{self, Git, Paso, Subcomando};
use crate::i18n::catalogo::presencia as txt;
use crate::i18n::{Mensaje, Texto};
use crate::identidad::{self, Quien};
use crate::plataforma::credenciales::{Credenciales, Rol, Secreto, de_entorno_con};

/// Opcion de `approve` y `finish` que pide el camino confirmado.
pub const OPCION: &str = "--confirmar";

/// Valor de [`OPCION`] con el que la confirmacion la emite el sistema
/// operativo (el otro, solo de `approve` y `finish`, es [`GITHUB`]).
pub const SO: &str = "so";

/// El `objeto=` que firman `init` y `actualizar --plan` (TASK-292): el
/// repo entero (`confiar` firma su clave).
pub const REPO: &str = "repo";

/// Namespace de la firma del desafio (`ssh-keygen -Y sign -n`): una firma de
/// commit (`git`) o de otro uso no vale como confirmacion.
pub const NAMESPACE: &str = "tc2-confirmacion";

/// El `ssh-keygen` del OpenSSH de Windows, el que habla con Windows Hello
/// (`webauthn.dll`). Por ruta absoluta: ni `gpg.ssh.program` ni el del
/// `PATH`, que puede ser el de Git (sin Hello) o un envoltorio del agente.
pub const SSH_KEYGEN_SISTEMA: &str = r"C:\Windows\System32\OpenSSH\ssh-keygen.exe";

/// `ProgramData` fijo de los `ssh-keygen` de la confirmacion en Windows
/// ([`orden_ssh_con`]), como [`SSH_KEYGEN_SISTEMA`]: no sale del entorno.
pub const PROGRAMDATA_SISTEMA: &str = r"C:\ProgramData";

/// Lo que se espera al gesto de la persona (Windows Hello o la frase). La
/// accion del panel suma uno por tarea a su plazo (TASK-246).
pub const ESPERA_GESTO: Duration = Duration::from_secs(180);

/// Lo que se espera a `gh auth token` y a las comprobaciones de la clave.
const ESPERA_CORTA: Duration = Duration::from_secs(30);

/// Tope de tareas de un lote de `approve --confirmar so` (TASK-246,
/// decision por defecto 3): limita lo que vale un gesto de presencia y los
/// dialogos que ve la persona (1 + N). No es [`crate::plan::aprobar::MAX_HITO`]:
/// alli es un commit todo o nada, aqui N commits firmados. El panel usa esta
/// misma constante.
pub const MAX_LOTE: usize = 5;

/// Fichero del cerrojo de la confirmacion personal (TASK-246) en la raiz de
/// datos del usuario ([`Confirmacion::carpeta_usuario`], TASK-266): uno por
/// usuario y maquina para todo `--confirmar so`, de cualquier clon. No es el
/// de la rama de estado (`estado.lock`), que bloquearia los commits del
/// propio lote.
pub const FICHERO_CONFIRMACION: &str = "confirmacion.lock";

/// Lo que se confirma por `--confirmar so` (TASK-265): una lista cerrada,
/// un nombre por verbo y ninguno repetido, que va firmado en
/// [`Desafio::texto`] (`verbo=<nombre>`). Asi la firma de un verbo no vale
/// para otro, tambien cuando comparten orden (`approve --pedir-cambios`
/// firma `pedir-cambios`, no `approve`). No es `panel::accion::Verbo`, que
/// es el contrato HTTP del panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verbo {
    /// `approve` de una tarea o un lote.
    Approve,
    /// `approve TASK-NNN --pedir-cambios` (TASK-291).
    PedirCambios,
    /// `finish`.
    Finish,
    /// `criterios`.
    Criterios,
    /// `ronda-extra`.
    RondaExtra,
    /// `reasignar` (TASK-291).
    Reasignar,
    /// `liberar` (TASK-291).
    Liberar,
    /// `dependencias` (TASK-291).
    Dependencias,
    /// `confiar` (TASK-292), de repo.
    Confiar,
    /// `init` (TASK-292), de repo.
    Init,
    /// `actualizar --plan` (TASK-292), de repo.
    Actualizar,
}

impl Verbo {
    /// Todos, en orden.
    pub const TODOS: [Self; 11] = [
        Self::Approve,
        Self::PedirCambios,
        Self::Finish,
        Self::Criterios,
        Self::RondaExtra,
        Self::Reasignar,
        Self::Liberar,
        Self::Dependencias,
        Self::Confiar,
        Self::Init,
        Self::Actualizar,
    ];

    /// El nombre que se firma (`verbo=<nombre>`).
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::PedirCambios => "pedir-cambios",
            Self::Finish => "finish",
            Self::Criterios => "criterios",
            Self::RondaExtra => "ronda-extra",
            Self::Reasignar => "reasignar",
            Self::Liberar => "liberar",
            Self::Dependencias => "dependencias",
            Self::Confiar => "confiar",
            Self::Init => "init",
            Self::Actualizar => "actualizar",
        }
    }

    /// Si el verbo es de repo (no de una tarea): sus lineas firmadas son
    /// `objeto=<clave|repo> version=<v>`.
    pub fn de_repo(self) -> bool {
        matches!(self, Self::Confiar | Self::Init | Self::Actualizar)
    }
}

/// Lo que se confirma: el [`Verbo`], las tareas (u objetos, en los verbos
/// de repo) con la version que se va a escribir de cada una (el `Plan-Blob`
/// en `approve`, la punta de la rama en `finish`) y un `nonce` de
/// [`crate::panel::aleatorio_hex`]. Lo construye el propio proceso que hace
/// la operacion, leyendo la rama de estado (regla 4 de la seccion TASK-223
/// de F11-1). Un lote de `approve` (TASK-246) es un solo desafio con la
/// lista entera; una tarea es un lote de 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desafio {
    /// Lo que se confirma.
    pub verbo: Verbo,
    /// `(id, version)` de cada tarea, en el orden del lote.
    pub tareas: Vec<(String, String)>,
    /// Azar de un solo uso.
    pub nonce: String,
}

impl Desafio {
    /// Desafio de `verbo` sobre `tareas` (`(id, version)`) de la orden `op`,
    /// con un `nonce` nuevo ([`Self::con_nonce`]).
    pub fn nuevo(op: &str, verbo: Verbo, tareas: &[(&str, &str)]) -> Paso<Self> {
        Self::con_nonce(op, verbo, tareas, crate::panel::aleatorio_hex(16))
    }

    /// [`Self::nuevo`] con el `nonce` dado. Sin el (sin azar del sistema),
    /// `error` de la orden `op` (la de `approve --pedir-cambios` es `approve`
    /// aunque su verbo sea otro, TASK-291): no se firma nada predecible.
    pub fn con_nonce(
        op: &str,
        verbo: Verbo,
        tareas: &[(&str, &str)],
        nonce: Option<String>,
    ) -> Paso<Self> {
        let tareas: Vec<(String, String)> = tareas
            .iter()
            .map(|(id, v)| ((*id).to_owned(), (*v).to_owned()))
            .collect();
        let Some(nonce) = nonce else {
            return Err(rechazo_de(
                op,
                &ids_de(&tareas),
                &Veredicto::Error("sin-azar".to_owned()),
            ));
        };
        Ok(Self {
            verbo,
            tareas,
            nonce,
        })
    }

    /// Los IDs separados por comas (para los mensajes).
    pub fn ids(&self) -> String {
        ids_de(&self.tareas)
    }

    /// El texto fijo que se firma: la cabecera [`NAMESPACE`], la linea
    /// `verbo=<nombre>` ([`Verbo::nombre`]), una linea `tarea=<id>
    /// version=<v>` por tarea (`objeto=<clave|repo> version=<v>` en los
    /// verbos de repo) y la del `nonce`. El de los verbos de antes de
    /// TASK-265 (`approve`, `finish`) es el mismo byte a byte.
    pub fn texto(&self) -> String {
        let clave = if self.verbo.de_repo() {
            "objeto"
        } else {
            "tarea"
        };
        let mut s = format!("{NAMESPACE}\nverbo={}\n", self.verbo.nombre());
        for (id, v) in &self.tareas {
            s.push_str(&format!("{clave}={id} version={v}\n"));
        }
        s.push_str(&format!("nonce={}\n", self.nonce));
        s
    }
}

fn ids_de(tareas: &[(String, String)]) -> String {
    tareas
        .iter()
        .map(|(id, _)| id.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

/// Toma el cerrojo de la confirmacion personal del usuario
/// ([`FICHERO_CONFIRMACION`] en `carpeta`, la de
/// [`Confirmacion::carpeta_usuario`]) sin esperar: lo toma todo
/// `--confirmar so` (una tarea o un lote, de cualquier clon) antes de pedir
/// ningun gesto, y lo suelta al acabar. Ocupado: `rechazada
/// motivo=confirmacion-ocupada` de `op` sobre `ids` (riesgos C1.3 y R1 del
/// plan de TASK-246, y TASK-266: un segundo dialogo no se cuela durante un
/// lote ni desde otro clon). Sin carpeta, `error` sin dialogo (falla
/// cerrado).
pub fn tomar_confirmacion(carpeta: Option<&Path>, op: &str, ids: &str) -> Paso<estado::Cerrojo> {
    let Some(carpeta) = carpeta else {
        return Err(Informe::nuevo(op, Resultado::Error).diagnostico(
            Mensaje::nuevo(&txt::CONFIRMACION_SIN_CARPETA)
                .con("op", op)
                .con("id", ids),
        ));
    };
    match estado::Cerrojo::tomar_en_carpeta(carpeta, FICHERO_CONFIRMACION, Duration::ZERO) {
        Ok(c) => Ok(c),
        Err(estado::ErrorCerrojo::Ocupado) => Err(Informe::nuevo(op, Resultado::Rechazada)
            .con("motivo", "confirmacion-ocupada")
            .diagnostico(
                Mensaje::nuevo(&txt::CONFIRMACION_OCUPADA)
                    .con("op", op)
                    .con("id", ids),
            )),
        Err(estado::ErrorCerrojo::Io(e)) => Err(Informe::nuevo(op, Resultado::Error).diagnostico(
            Mensaje::nuevo(&crate::i18n::catalogo::estado::CERROJO_ERROR)
                .con("error", e.to_string()),
        )),
    }
}

/// Firma SSH (armadura `-----BEGIN SSH SIGNATURE-----`) del desafio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Firma(pub String);

/// Lo que dio la confirmacion. Solo [`Veredicto::Concedida`] deja seguir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Veredicto {
    /// La persona hizo el gesto y la firma verifica.
    Concedida(Firma),
    /// Cancelada, denegada o con una firma que no verifica.
    Denegada,
    /// No hay confirmacion del SO aqui (fuera de Windows, o sin el OpenSSH
    /// del sistema).
    NoDisponible,
    /// La clave de firma no esta protegida (decision 1).
    ClaveSinProteger,
    /// No se pudo pedir (sin clave de firma configurada, sin azar...).
    Error(String),
}

/// Quien pide la confirmacion.
pub trait Confirmador {
    /// Pide el gesto para `d` y lo verifica.
    fn confirmar(&self, d: &Desafio) -> Veredicto;
}

/// De donde sale el token de la persona, solo tras [`Veredicto::Concedida`].
pub trait FuenteToken {
    /// El token de la persona (para la API del host de `origin`).
    fn token_persona(&self) -> Result<Secreto, Informe>;
}

/// Lo que necesita el camino confirmado: el confirmador, la fuente del token
/// y como se resuelve quien es con unas credenciales (en produccion,
/// [`crate::identidad::resolver`] con terminal; en los tests, un doble).
pub struct Confirmacion<'a> {
    /// Quien pide el gesto.
    pub confirmador: &'a dyn Confirmador,
    /// De donde sale el token tras el gesto.
    pub fuente: &'a dyn FuenteToken,
    /// Quien es, con las credenciales que llevan ese token.
    pub resolver: &'a dyn Fn(Box<dyn Credenciales>) -> Paso<Quien>,
    /// Carpeta del cerrojo de la confirmacion, una por usuario y maquina
    /// (TASK-266): la raiz de datos de `tc2` en produccion, una de prueba en
    /// los tests. `None` falla cerrado ([`tomar_confirmacion`]).
    pub carpeta_usuario: Option<&'a Path>,
}

/// Como esta protegida la clave de firma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proteccion {
    /// Clave FIDO (`-sk`): cada firma pide el gesto (Windows Hello).
    Fido,
    /// Con frase de paso, y la frase no esta en `ssh-agent`.
    Frase,
    /// Firma sin gesto: sin frase, con la frase cacheada o de un tipo que no
    /// se conoce. Falla cerrado.
    SinProteger,
}

/// La proteccion de una clave por su tipo (`sk-ecdsa-...`), si abre con una
/// frase cualquiera (`ssh-keygen -y -P <azar>` sale bien: no tiene frase) y
/// si esta en `ssh-agent` (`ssh-add -L`). La tabla decide; el firmador real
/// solo recoge los tres datos.
pub fn proteccion_de(tipo: &str, abre_sin_frase: bool, en_agente: bool) -> Proteccion {
    match tipo {
        "sk-ecdsa-sha2-nistp256@openssh.com" | "sk-ssh-ed25519@openssh.com" => Proteccion::Fido,
        "ssh-ed25519"
        | "ssh-rsa"
        | "ecdsa-sha2-nistp256"
        | "ecdsa-sha2-nistp384"
        | "ecdsa-sha2-nistp521" => {
            if abre_sin_frase || en_agente {
                Proteccion::SinProteger
            } else {
                Proteccion::Frase
            }
        }
        _ => Proteccion::SinProteger,
    }
}

/// Si hay confirmacion del SO en esta plataforma: solo Windows (decision 3:
/// macOS y Linux, solo lectura).
pub fn disponible(es_windows: bool) -> bool {
    es_windows
}

/// El `rechazada` de `op` sobre `id` para un veredicto que no es
/// [`Veredicto::Concedida`] (para esa, `None`).
fn rechazo(op: &str, id: &str, v: &Veredicto) -> Option<Informe> {
    let (motivo, mensaje) = match v {
        Veredicto::Concedida(_) => return None,
        Veredicto::Denegada => ("confirmacion", Mensaje::nuevo(&txt::CONFIRMACION_DENEGADA)),
        Veredicto::Error(e) => (
            "confirmacion",
            Mensaje::nuevo(&txt::CONFIRMACION_ERROR).con("error", e.as_str()),
        ),
        Veredicto::NoDisponible => (
            "confirmacion-no-disponible",
            Mensaje::nuevo(&txt::CONFIRMACION_NO_DISPONIBLE),
        ),
        Veredicto::ClaveSinProteger => (
            "clave-sin-proteger",
            Mensaje::nuevo(&txt::CLAVE_SIN_PROTEGER),
        ),
    };
    Some(
        Informe::nuevo(op, Resultado::Rechazada)
            .con("motivo", motivo)
            .diagnostico(mensaje.con("op", op).con("id", id)),
    )
}

/// [`rechazo`] de un veredicto que se sabe que no concede.
pub(crate) fn rechazo_de(op: &str, id: &str, v: &Veredicto) -> Informe {
    rechazo(op, id, v).unwrap_or_else(|| Informe::nuevo(op, Resultado::Error))
}

/// Quien hace `op` por el camino confirmado, en este orden: el gesto para
/// `d`; solo con [`Veredicto::Concedida`], el token de la persona; las
/// credenciales con ese token y terminal (ignorando el
/// `TC2_TOKEN_PERSONA` del entorno); quien es ([`Confirmacion::resolver`]);
/// y solo pasa la persona ([`identidad::exigir_persona`] con `mensaje`). Se
/// resuelve en cada llamada: nada se guarda entre acciones.
pub fn quien_confirmado(
    op: &str,
    mensaje: &'static Texto,
    d: &Desafio,
    c: &Confirmacion<'_>,
) -> Paso<Quien> {
    let v = c.confirmador.confirmar(d);
    if let Some(i) = rechazo(op, &d.ids(), &v) {
        return Err(i);
    }
    let quien = c
        .fuente
        .token_persona()
        .and_then(|t| (c.resolver)(Box::new(credenciales_con(t))));
    identidad::exigir_persona(op, mensaje, quien)
}

/// Un rechazo de [`previo_confirmado`]: la tarea culpable, si es de una
/// (en un lote, las demas salen `no-tocada`), y su informe.
pub type Rechazo = (Option<String>, Informe);

/// Lo que deja [`previo_confirmado`] para la operacion: el cerrojo de la
/// confirmacion (que se tiene hasta el final), quien es tras el gesto, la
/// version confirmada de cada tarea (en el orden de los IDs) y el `nonce`
/// del desafio.
pub struct Previo {
    /// Cerrojo de la confirmacion del usuario ([`tomar_confirmacion`]).
    pub cerrojo: estado::Cerrojo,
    /// La persona que confirmo.
    pub quien: Quien,
    /// `(id, version)` confirmadas.
    pub versiones: Vec<(String, String)>,
    /// `nonce` del desafio firmado.
    pub nonce: String,
}

/// Lo comun de toda orden por `--confirmar so` antes de escribir nada
/// (TASK-265; une lo que hacian aparte `approve`, `finish`, `criterios` y
/// `ronda-extra`), en este orden:
///
/// 1. El cerrojo de la confirmacion del usuario ([`tomar_confirmacion`]).
/// 2. `leer(false)`: la version de cada uno de `ids` en este clon, sin red.
/// 3. `traer()`: el `fetch` de `origin` (D2 de la adenda TASK-265 del ADR
///    F11-2: sin token y sin escribir la rama de estado).
/// 4. `leer(true)`: la version de ahora (con `true`, la operacion comprueba
///    tambien lo que solo vale tras el `fetch`: `no-pendiente`, `sin-punta`).
/// 5. Tarea a tarea, en orden: su rechazo del paso 4, si lo tiene, y si no,
///    su version de ahora contra la vista: la de `vistas` si se dio (el
///    `--vistas` de `approve`), si no la del paso 2. Si difiere, `rechazada
///    motivo=version-cambiada` de esa tarea, sin desafio ni gesto.
/// 6. El [`Desafio`] de `verbo` con las versiones de ahora y
///    [`quien_confirmado`] (solo la persona, con `sin_persona`).
///
/// `leer` da un resultado por tarea (en el orden de `ids`); su `Err` de
/// fuera no es de ninguna. `op` es la orden de las lineas (la de
/// `--pedir-cambios` es `approve` aunque su verbo sea otro).
pub fn previo_confirmado(
    c: &Confirmacion<'_>,
    (op, verbo, ids): (&str, Verbo, &[&str]),
    sin_persona: &'static Texto,
    leer: &dyn Fn(bool) -> Paso<Vec<Paso<String>>>,
    traer: &dyn Fn() -> Paso<()>,
    vistas: &[Option<String>],
) -> Result<Previo, Rechazo> {
    let sin = |i: Informe| (None, i);
    let cerrojo = tomar_confirmacion(c.carpeta_usuario, op, &ids.join(",")).map_err(sin)?;
    let antes = leer(false).map_err(sin)?;
    traer().map_err(sin)?;
    let ahora = leer(true).map_err(sin)?;
    if antes.len() != ids.len() || ahora.len() != ids.len() {
        return Err(sin(Informe::nuevo(op, Resultado::Error)));
    }
    let mut versiones = Vec::with_capacity(ids.len());
    for ((id, ahora), antes) in ids.iter().zip(ahora).zip(&antes) {
        let de = |i: Informe| (Some((*id).to_owned()), i);
        let actual = ahora.map_err(de)?;
        let (vista, dada) = match vistas.get(versiones.len()).and_then(Option::as_deref) {
            Some(v) => (v, true),
            None => (antes.as_deref().map_err(|i| de(i.clone()))?, false),
        };
        if vista != actual {
            let m = if dada {
                Mensaje::nuevo(&txt::LOTE_VERSION_VISTA)
            } else {
                Mensaje::nuevo(&txt::VERSION_REMOTA_CAMBIADA).con("op", op)
            };
            return Err(de(Informe::nuevo(op, Resultado::Rechazada)
                .con("motivo", "version-cambiada")
                .diagnostico(
                    m.con("id", *id)
                        .con("vista", vista)
                        .con("actual", actual.as_str()),
                )));
        }
        versiones.push(((*id).to_owned(), actual));
    }
    let pares: Vec<(&str, &str)> = versiones
        .iter()
        .map(|(id, v)| (id.as_str(), v.as_str()))
        .collect();
    let d = Desafio::nuevo(op, verbo, &pares).map_err(sin)?;
    let quien = quien_confirmado(op, sin_persona, &d, c).map_err(sin)?;
    Ok(Previo {
        cerrojo,
        quien,
        versiones,
        nonce: d.nonce,
    })
}

/// Lo comun del camino confirmado de los verbos de repo (TASK-292:
/// `confiar`, `init` y `actualizar --plan`), hermano de
/// `ciclo::previo_de_tarea`: antes de nada, la lista de personas de la base
/// ([`identidad::exigir_lista`], D7: sin `personas.yml` no se pide el
/// gesto); despues [`previo_confirmado`] sobre el unico `objeto` (la clave o
/// `repo`) con `version`, que la orden ya calculo y comprobo contra lo que
/// vio la persona (la huella del cierre o el hash de `--simular`). Sin
/// `fetch` (D5): la version es local. El [`Previo`] (con el cerrojo de la
/// confirmacion) se tiene hasta escribir; la segunda comprobacion tras el
/// gesto es de cada orden.
pub fn previo_de_repo(
    c: &Confirmacion<'_>,
    (op, verbo, objeto): (&str, Verbo, &str),
    sin_persona: &'static Texto,
    (g, dir): (&Git, &Path),
    version: &str,
) -> Paso<Previo> {
    debug_assert!(verbo.de_repo(), "{verbo:?} no es de repo");
    identidad::exigir_lista(op, sin_persona, g, dir)?;
    let leer = |_: bool| -> Paso<Vec<Paso<String>>> { Ok(vec![Ok(version.to_owned())]) };
    previo_confirmado(
        c,
        (op, verbo, &[objeto]),
        sin_persona,
        &leer,
        &|| Ok(()),
        &[],
    )
    .map_err(|(_, i)| i)
}

/// La segunda comprobacion de un verbo de repo tras el gesto (TASK-292,
/// D4): la version de ahora de `objeto` (`actual`) tiene que ser la
/// confirmada; si no, `rechazada motivo=version-cambiada` de `op` con
/// `mensaje` (`{objeto}`, `{confirmada}` y `{actual}`), sin escribir.
pub fn exigir_misma(
    op: &str,
    objeto: &str,
    confirmada: &str,
    actual: &str,
    mensaje: &'static Texto,
) -> Paso<()> {
    if confirmada == actual {
        return Ok(());
    }
    Err(Informe::nuevo(op, Resultado::Rechazada)
        .con("motivo", "version-cambiada")
        .diagnostico(
            Mensaje::nuevo(mensaje)
                .con("objeto", objeto)
                .con("confirmada", confirmada)
                .con("actual", actual),
        ))
}

/// Las credenciales del camino confirmado: el token de la persona es `t`
/// (nunca el `TC2_TOKEN_PERSONA` del entorno), con terminal, y del entorno
/// solo la lista local de hosts de API (`TC2_API_HOSTS`, TASK-191). Ningun
/// otro token ni App: aqui solo se resuelve a la persona.
fn credenciales_con(t: Secreto) -> impl Credenciales {
    let hosts = crate::plataforma::deteccion::VARIABLE_HOSTS;
    let leido = std::env::var(hosts).ok();
    de_entorno_con(
        move |v| {
            if v == Rol::Persona.variable() {
                Some(t.exponer().to_owned())
            } else if v == hosts {
                leido.clone()
            } else {
                None
            }
        },
        true,
    )
}

/// El host de `origin` de `dir` (al que va el token, TASK-191). Sin `origin`
/// o con una URL que no se entiende, `rechazada motivo=plataforma` de `op`.
pub fn host_de_origin(g: &Git, dir: &Path, op: &str) -> Paso<String> {
    git::estado::url_origin(g, dir, op)?
        .as_deref()
        .and_then(crate::plataforma::deteccion::partir_url)
        .map(|(host, _)| host)
        .ok_or_else(|| {
            Informe::nuevo(op, Resultado::Rechazada)
                .con("motivo", "plataforma")
                .diagnostico(&crate::i18n::catalogo::identidad::SIN_ORIGIN)
        })
}

/// El id del blob de git de `texto` (`git hash-object`): la version que
/// confirma `approve`, que es el `Plan-Blob` que sella. Sin plan, `-`.
pub fn version_de(texto: Option<&str>) -> String {
    let Some(t) = texto else {
        return "-".to_owned();
    };
    let mut datos = format!("blob {}\0", t.len()).into_bytes();
    datos.extend_from_slice(t.as_bytes());
    let d = ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, &datos);
    d.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// Si `v` tiene la forma de una version de [`version_de`]: el id de un blob
/// (40 cifras hexadecimales en minuscula) o `-` (sin plan). Lo usan
/// `--vistas` (TASK-246) y el panel antes de lanzar nada.
pub fn version_valida(v: &str) -> bool {
    v == "-"
        || (v.len() == 40
            && v.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// La version de `approve` de `id`: [`version_de`] de su `plan-final.md` en
/// la rama de estado leida sin traer nada.
pub fn version_del_plan(vista: &dyn Estado, id: &str, op: &str) -> Paso<String> {
    let plan = vista
        .leer(&crate::plan::plantillas::ruta_plan_final(id))
        .map_err(|f| f.informe(op))?;
    Ok(version_de(plan.as_deref()))
}

/// La version de `finish` de `id`: la punta de su rama en `origin` (o la
/// local), leida sin traer nada; `-` si no tiene rama o no se encuentra.
pub fn version_de_la_rama(g: &Git, dir: &Path, vista: &dyn Estado, id: &str) -> String {
    let Some(rama) = estado::tarea_de(vista, id).ok().and_then(|(t, _)| t.rama) else {
        return "-".to_owned();
    };
    for r in [
        format!("refs/remotes/origin/{rama}"),
        format!("refs/heads/{rama}"),
    ] {
        if let Ok(s) = g.ejecutar(
            dir,
            Subcomando::RevParse,
            &["--verify", "--quiet", "--end-of-options", &r],
        ) && s.exito()
        {
            return s.stdout.trim().to_owned();
        }
    }
    "-".to_owned()
}

/// Valor de [`OPCION`] de la confirmacion remota (ADR F11-3, TASK-296): solo
/// `approve` y `finish`.
pub const GITHUB: &str = "github";

/// Por donde llega la confirmacion: el valor de [`OPCION`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    /// `--confirmar so`: la firma del SO (TASK-245).
    So,
    /// `--confirmar github`: la review de un PR de confirmacion (ADR F11-3).
    Github,
}

impl Via {
    /// El valor de [`OPCION`].
    pub fn valor(self) -> &'static str {
        match self {
            Self::So => SO,
            Self::Github => GITHUB,
        }
    }
}

/// Separa `--confirmar so` de `args`: el resto y si estaba. Otro valor, sin
/// valor, `--confirmar=...` o repetida: `Err` con el motivo de uso. Es
/// [`sacar_confirmar_con`] que solo admite [`Via::So`].
pub fn sacar_confirmar(args: &[String]) -> Result<(Vec<String>, bool), &'static str> {
    sacar_confirmar_con(args, &[Via::So]).map(|(resto, via)| (resto, via.is_some()))
}

/// Separa `--confirmar <via>` de `args` si `<via>` es una de `admite`: el
/// resto y la via, si estaba. Otro valor, sin valor, `--confirmar=...` o
/// repetida: `Err` con el motivo de uso.
pub fn sacar_confirmar_con(
    args: &[String],
    admite: &[Via],
) -> Result<(Vec<String>, Option<Via>), &'static str> {
    const INVALIDO: &str = "confirmar-invalido";
    if args.iter().any(|a| a.starts_with(&format!("{OPCION}="))) {
        return Err(INVALIDO);
    }
    let posiciones: Vec<usize> = args
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == OPCION)
        .map(|(i, _)| i)
        .collect();
    let [p] = posiciones.as_slice() else {
        return if posiciones.is_empty() {
            Ok((args.to_vec(), None))
        } else {
            Err(INVALIDO)
        };
    };
    let valor = args.get(p + 1).map(String::as_str);
    let Some(via) = admite.iter().find(|v| Some(v.valor()) == valor) else {
        return Err(INVALIDO);
    };
    let resto = args
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != *p && *i != p + 1)
        .map(|(_, a)| a.clone())
        .collect();
    Ok((resto, Some(*via)))
}

/// El `uso` de `op` por [`sacar_confirmar`] (o por pedirla donde no vale).
/// Las ordenes de los verbos de repo ([`Verbo::de_repo`], TASK-292) tienen
/// su texto: no llevan `TASK-NNN`; `confirmar-solo-plan` es el de `init` y
/// `actualizar` confirmados sin `--plan <hash>`.
pub fn uso(op: &str, motivo: &str) -> Informe {
    let de_repo = Verbo::TODOS.iter().any(|v| v.de_repo() && v.nombre() == op);
    let m = match motivo {
        "confirmar-solo-tarea" => Mensaje::nuevo(&txt::CONFIRMAR_SOLO_TAREA),
        "confirmar-solo-plan" => Mensaje::nuevo(&txt::CONFIRMAR_SOLO_PLAN).con("op", op),
        _ if de_repo => Mensaje::nuevo(&txt::CONFIRMAR_INVALIDO_REPO).con("op", op),
        _ => Mensaje::nuevo(&txt::CONFIRMAR_INVALIDO).con("op", op),
    };
    Informe::nuevo(op, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(m)
}

/// `allowed_signers` de la verificacion: la publica `publica` (tipo y
/// clave, sin comentario) sin ninguna opcion; en particular sin
/// `no-touch-required`, asi que una firma `-sk` sin el bit de presencia no
/// verifica.
pub fn firmantes(publica: &str) -> String {
    let clave: Vec<&str> = publica.split_whitespace().take(2).collect();
    format!("tc2 {}\n", clave.join(" "))
}

/// Carpeta temporal propia que se borra al soltarla.
struct Temporal(PathBuf);

impl Temporal {
    fn nueva() -> Option<Self> {
        let azar = crate::panel::aleatorio_hex(8)?;
        let d = std::env::temp_dir().join(format!("tc2-confirmacion-{azar}"));
        // `create_dir` falla si ya existe: nadie ha dejado nada dentro.
        std::fs::create_dir(&d).ok()?;
        Some(Self(d))
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Variables de SSH que no llegan al hijo de la accion del panel (el `tc2`
/// que confirma): con ellas, quien lanza la orden contestaria la frase de
/// una clave suya sin gesto (`SSH_ASKPASS` con `SSH_ASKPASS_REQUIRE=force`
/// y, en Unix, `DISPLAY`), cambiaria el autenticador FIDO (`SSH_SK_PROVIDER`
/// y `SSH_SK_HELPER`, el `ssh-sk-helper.exe` con el que el OpenSSH de
/// Windows hace todo lo de las claves `-sk`; H5 de la ronda 2), el ayudante
/// PKCS#11 (`SSH_PKCS11_HELPER`) o el agente (`SSH_AUTH_SOCK`). Los
/// `ssh-keygen` de la confirmacion no heredan ni estas ni ninguna otra: ver
/// [`SSH_HEREDADAS`].
pub const SSH_QUITADAS: [&str; 7] = [
    "SSH_ASKPASS",
    "SSH_ASKPASS_REQUIRE",
    "SSH_SK_PROVIDER",
    "SSH_SK_HELPER",
    "SSH_PKCS11_HELPER",
    "SSH_AUTH_SOCK",
    "DISPLAY",
];

/// Lo unico que heredan los `ssh-keygen` y `ssh-add` de la confirmacion
/// ([`orden_ssh`], lista blanca; H5 de la ronda 2 de TASK-245): lo que
/// necesitan para arrancar en Windows (`SystemRoot`, `windir`,
/// `SystemDrive`), encontrar la carpeta de la persona (`USERPROFILE`,
/// `HOMEDRIVE`, `HOMEPATH`, `HOME`) y una carpeta temporal (`TEMP`, `TMP`);
/// en Windows, ademas, `ProgramData` fijo ([`PROGRAMDATA_SISTEMA`]).
/// `PATH` solo pasa si el programa no va por ruta absoluta (los tests y
/// fuera de Windows lo buscan por nombre); el real va por
/// [`SSH_KEYGEN_SISTEMA`] y lo pierde, asi que tampoco cambia el orden de
/// busqueda de DLL.
pub const SSH_HEREDADAS: [&str; 9] = [
    "SystemRoot",
    "windir",
    "SystemDrive",
    "USERPROFILE",
    "HOMEDRIVE",
    "HOMEPATH",
    "HOME",
    "TEMP",
    "TMP",
];

/// Variables con un token de `gh` que no llegan a `gh auth token` (leeria
/// ese token en vez de la sesion de la persona) ni al hijo de la accion del
/// panel.
pub const TOKENS_GH: [&str; 4] = [
    "GH_TOKEN",
    "GITHUB_TOKEN",
    "GH_ENTERPRISE_TOKEN",
    "GITHUB_ENTERPRISE_TOKEN",
];

/// `programa` (un `ssh-keygen` o `ssh-add`) con el entorno vaciado y solo
/// las [`SSH_HEREDADAS`] del proceso.
pub fn orden_ssh(programa: &Path) -> Command {
    orden_ssh_con(programa, std::env::vars_os())
}

/// [`orden_ssh`] con el entorno de partida `entorno` (los tests no tocan el
/// del proceso). Los nombres se comparan sin mayusculas, como en Windows.
pub fn orden_ssh_con(
    programa: &Path,
    entorno: impl IntoIterator<Item = (OsString, OsString)>,
) -> Command {
    let mut c = Command::new(programa);
    c.env_clear();
    if cfg!(windows) {
        // El OpenSSH de Windows no arranca sin `ProgramData` (medido: sin
        // ella `ssh-keygen -y` sale con 255). Se fija, no se hereda: es donde
        // busca su configuracion.
        c.env("ProgramData", PROGRAMDATA_SISTEMA);
    }
    let con_path = !programa.is_absolute();
    for (k, v) in entorno {
        let n = k.to_string_lossy();
        let hereda = SSH_HEREDADAS.iter().any(|h| n.eq_ignore_ascii_case(h))
            || (con_path && n.eq_ignore_ascii_case("PATH"));
        if hereda {
            c.env(k, v);
        }
    }
    c
}

/// Si la proteccion vale como confirmacion del SO: solo una clave FIDO
/// (`-sk`, Windows Hello). Con frase no (decision 1 de Carlos: la via D4a
/// con Hello quedo confirmada en la fase 0 y el respaldo con frase no se
/// usa; una frase la puede contestar un proceso del mismo usuario).
pub fn admite(p: Proteccion) -> bool {
    match p {
        Proteccion::Fido => true,
        Proteccion::Frase | Proteccion::SinProteger => false,
    }
}

/// El veredicto que corta antes de firmar por la proteccion `p` de la clave
/// (`None` si sigue): sin poder saberla, [`Veredicto::Error`]; si no se
/// [`admite`], [`Veredicto::ClaveSinProteger`].
pub fn veredicto_de_proteccion(p: Option<Proteccion>) -> Option<Veredicto> {
    match p {
        None => Some(Veredicto::Error("sin-clave-de-firma".to_owned())),
        Some(p) if admite(p) => None,
        Some(_) => Some(Veredicto::ClaveSinProteger),
    }
}

/// Firma `texto` con `ssh-keygen -Y sign -n <namespace>` (`programa`) y la
/// clave privada `privada`: la armadura de la firma, o el error. Con una
/// clave `-sk` esto es lo que pide Windows Hello. Sin entrada estandar.
pub fn firmar(
    programa: &Path,
    privada: &Path,
    texto: &str,
    namespace: &str,
) -> Result<String, String> {
    let tmp = Temporal::nueva().ok_or("sin-carpeta-temporal")?;
    let fichero = tmp.0.join("desafio");
    std::fs::write(&fichero, texto).map_err(|e| e.to_string())?;
    let mut c = orden_ssh(programa);
    c.args(["-Y", "sign", "-n", namespace, "-f"])
        .arg(privada)
        .arg(&fichero);
    match crate::actualizar_cli::ejecutar_con_limite(c, ESPERA_GESTO) {
        Ok(Some(s)) if s.status.success() => {
            std::fs::read_to_string(tmp.0.join("desafio.sig")).map_err(|e| e.to_string())
        }
        Ok(Some(s)) => Err(String::from_utf8_lossy(&s.stderr).trim().to_owned()),
        Ok(None) => Err("sin-respuesta".to_owned()),
        Err(e) => Err(e.to_string()),
    }
}

/// Verifica `firma` de `texto` con la publica `publica` en [`NAMESPACE`]
/// (`ssh-keygen -Y verify`, el texto por la entrada estandar desde fichero,
/// tal cual). Buena: [`Veredicto::Concedida`]; si no, [`Veredicto::Denegada`].
pub fn veredicto_de_firma(programa: &Path, publica: &str, texto: &str, firma: &str) -> Veredicto {
    let Some(tmp) = Temporal::nueva() else {
        return Veredicto::Error("sin-carpeta-temporal".to_owned());
    };
    let (datos, sig, permitidos) = (
        tmp.0.join("desafio"),
        tmp.0.join("desafio.sig"),
        tmp.0.join("firmantes"),
    );
    let escrito = std::fs::write(&datos, texto)
        .and_then(|()| std::fs::write(&sig, firma))
        .and_then(|()| std::fs::write(&permitidos, firmantes(publica)));
    if let Err(e) = escrito {
        return Veredicto::Error(e.to_string());
    }
    let Ok(entrada) = std::fs::File::open(&datos) else {
        return Veredicto::Error("desafio-ilegible".to_owned());
    };
    let s = orden_ssh(programa)
        .args(["-Y", "verify", "-I", "tc2", "-n", NAMESPACE, "-f"])
        .arg(&permitidos)
        .arg("-s")
        .arg(&sig)
        .stdin(Stdio::from(entrada))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output();
    match s {
        Ok(s) if s.status.success() => Veredicto::Concedida(Firma(firma.to_owned())),
        Ok(_) => Veredicto::Denegada,
        Err(e) => Veredicto::Error(e.to_string()),
    }
}

/// El confirmador real: firma el desafio con la clave de `user.signingkey`
/// por el `ssh-keygen` del sistema, tras comprobar que la clave esta
/// protegida, y verifica la firma. Fuera de Windows,
/// [`Veredicto::NoDisponible`] sin lanzar nada.
#[derive(Debug, Clone)]
pub struct FirmaSsh {
    /// `ssh-keygen` que firma y verifica.
    pub programa: PathBuf,
    /// Clave privada de firma (`None` si no hay `user.signingkey` que sea
    /// una ruta).
    pub privada: Option<PathBuf>,
    /// Si corre en Windows.
    pub es_windows: bool,
}

impl FirmaSsh {
    /// El de la maquina: [`SSH_KEYGEN_SISTEMA`] y la clave de
    /// `user.signingkey` de `dir` (la `.pub` o la privada, con `~/`).
    pub fn del_sistema(g: &Git, dir: &Path) -> Self {
        let clave = g
            .ejecutar(dir, Subcomando::Config, &["--get", "user.signingkey"])
            .ok()
            .filter(git::SalidaGit::exito)
            .map(|s| s.stdout.trim().to_owned())
            .filter(|k| !k.is_empty() && !k.starts_with("key::"));
        Self {
            programa: PathBuf::from(SSH_KEYGEN_SISTEMA),
            privada: clave.map(|k| privada_de(&k)),
            es_windows: cfg!(windows),
        }
    }

    /// La proteccion de su clave; `None` si no se puede saber (sin clave,
    /// sin su `.pub` o sin `ssh-keygen`).
    pub fn proteccion(&self) -> Option<Proteccion> {
        let privada = self.privada.as_deref()?;
        let publica = publica_de(privada)?;
        let tipo = publica.split_whitespace().next().unwrap_or_default();
        if proteccion_de(tipo, false, false) == Proteccion::Fido {
            return Some(Proteccion::Fido);
        }
        let abre = abre_sin_frase(&self.programa, privada)?;
        let agente = en_agente(&self.programa, &publica);
        Some(proteccion_de(tipo, abre, agente))
    }
}

/// La privada de `user.signingkey` (`~/` por la carpeta de la persona; la
/// `.pub` por la privada de al lado).
fn privada_de(clave: &str) -> PathBuf {
    let ruta = match clave.strip_prefix("~/") {
        Some(resto) => std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map_or_else(|| PathBuf::from(clave), |h| PathBuf::from(h).join(resto)),
        None => PathBuf::from(clave),
    };
    match ruta.to_str().and_then(|r| r.strip_suffix(".pub")) {
        Some(sin) => PathBuf::from(sin),
        None => ruta,
    }
}

/// El texto de la `.pub` de `privada`.
fn publica_de(privada: &Path) -> Option<String> {
    let mut p = privada.as_os_str().to_owned();
    p.push(".pub");
    std::fs::read_to_string(PathBuf::from(p))
        .ok()
        .filter(|t| !t.trim().is_empty())
}

/// Si `privada` abre con una frase al azar (`ssh-keygen -y -P`): entonces
/// no tiene frase. `None` si no se pudo lanzar.
fn abre_sin_frase(programa: &Path, privada: &Path) -> Option<bool> {
    let azar = crate::panel::aleatorio_hex(16)?;
    let mut c = orden_ssh(programa);
    c.args(["-y", "-P", &azar, "-f"]).arg(privada);
    match crate::actualizar_cli::ejecutar_con_limite(c, ESPERA_CORTA) {
        Ok(Some(s)) => Some(s.status.success()),
        _ => None,
    }
}

/// Si la clave `publica` esta en `ssh-agent` (`ssh-add -L` de al lado de
/// `programa`). Sin agente o sin `ssh-add`, no.
fn en_agente(programa: &Path, publica: &str) -> bool {
    let nombre = if cfg!(windows) {
        "ssh-add.exe"
    } else {
        "ssh-add"
    };
    let mut c = orden_ssh(&programa.with_file_name(nombre));
    c.arg("-L");
    let cuerpo = publica.split_whitespace().nth(1).unwrap_or_default();
    match crate::actualizar_cli::ejecutar_con_limite(c, ESPERA_CORTA) {
        Ok(Some(s)) if s.status.success() => {
            !cuerpo.is_empty() && String::from_utf8_lossy(&s.stdout).contains(cuerpo)
        }
        _ => false,
    }
}

impl Confirmador for FirmaSsh {
    fn confirmar(&self, d: &Desafio) -> Veredicto {
        if !disponible(self.es_windows) {
            return Veredicto::NoDisponible;
        }
        if let Some(v) = veredicto_de_proteccion(self.proteccion()) {
            return v;
        }
        let (Some(privada), Some(publica)) = (
            self.privada.as_deref(),
            self.privada.as_deref().and_then(publica_de),
        ) else {
            return Veredicto::Error("sin-clave-de-firma".to_owned());
        };
        let texto = d.texto();
        match firmar(&self.programa, privada, &texto, NAMESPACE) {
            Ok(firma) => veredicto_de_firma(&self.programa, &publica, &texto, &firma),
            Err(_) => Veredicto::Denegada,
        }
    }
}

/// La fuente real: `gh auth token --hostname <host de origin>` (TASK-191: el
/// token solo va al host de `origin`, [`host_de_origin`] de `dir`) con
/// `GH_TOKEN` y `GITHUB_TOKEN` quitados, la salida capturada y nunca a disco
/// ni a log. No honra `TC2_GH` (seria una via de escape para el agente; F1-8
/// adenda TASK-247, via D).
///
/// `gh` sale del `PATH`, no de una ruta absoluta (H4 de TASK-245, descartado
/// en TASK-257, D8): se lanza solo tras [`Veredicto::Concedida`], y el token
/// que devuelva pasa por [`crate::identidad::exigir_persona`]; quien pueda
/// poner otro `gh` en el `PATH` del usuario ya tiene su sesion (A5 del ADR
/// F11-1). Fijar la ruta romperia instalaciones legitimas (scoop, choco,
/// winget en otra carpeta) sin ganar nada.
#[derive(Debug, Clone, Copy)]
pub struct GhAuthToken<'a> {
    /// Puerto Git del repo.
    pub git: &'a Git,
    /// Carpeta del repo.
    pub dir: &'a Path,
}

impl FuenteToken for GhAuthToken<'_> {
    fn token_persona(&self) -> Result<Secreto, Informe> {
        let host = host_de_origin(self.git, self.dir, identidad::NOMBRE)?;
        let host = host.as_str();
        let mut c = Command::new("gh");
        c.args(["auth", "token", "--hostname", host]);
        for v in TOKENS_GH {
            c.env_remove(v);
        }
        let fallo = |e: String| {
            Informe::nuevo(identidad::NOMBRE, Resultado::Rechazada)
                .con("motivo", "sin-token-gh")
                .diagnostico(
                    Mensaje::nuevo(&txt::SIN_TOKEN_GH)
                        .con("host", host)
                        .con("error", e),
                )
        };
        match crate::actualizar_cli::ejecutar_con_limite(c, ESPERA_CORTA) {
            Ok(Some(s)) if s.status.success() => {
                let t = String::from_utf8_lossy(&s.stdout).trim().to_owned();
                if t.is_empty() {
                    Err(fallo("vacio".to_owned()))
                } else {
                    Ok(Secreto::nuevo(t))
                }
            }
            Ok(Some(s)) => Err(fallo(format!("codigo-{}", s.status.code().unwrap_or(-1)))),
            Ok(None) => Err(fallo("sin-respuesta".to_owned())),
            Err(e) => Err(fallo(e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T3.1 (C3): la proteccion de la clave falla cerrado. Las dos `-sk` son
    /// FIDO; una con frase fuera del agente, `Frase`; sin frase, con la
    /// frase en el agente o de un tipo desconocido, `SinProteger`.
    #[test]
    fn la_proteccion_de_la_clave_falla_cerrado() {
        for tipo in [
            "sk-ecdsa-sha2-nistp256@openssh.com",
            "sk-ssh-ed25519@openssh.com",
        ] {
            for (abre, agente) in [(false, false), (true, false), (false, true), (true, true)] {
                assert_eq!(
                    proteccion_de(tipo, abre, agente),
                    Proteccion::Fido,
                    "{tipo}"
                );
            }
        }
        assert_eq!(
            proteccion_de("ssh-ed25519", true, false),
            Proteccion::SinProteger
        );
        assert_eq!(
            proteccion_de("ssh-ed25519", false, true),
            Proteccion::SinProteger
        );
        assert_eq!(
            proteccion_de("ssh-ed25519", false, false),
            Proteccion::Frase
        );
        assert_eq!(proteccion_de("ssh-rsa", false, false), Proteccion::Frase);
        for raro in ["", "ssh-dss", "sk-otra@openssh.com", "x509v3-ssh-rsa"] {
            assert_eq!(
                proteccion_de(raro, false, false),
                Proteccion::SinProteger,
                "{raro}"
            );
        }
    }

    /// T3.3 (i) (C3, decision 3): sin Windows no hay confirmacion, y el
    /// firmador real lo dice sin lanzar nada (aqui `programa` no existe).
    #[test]
    fn sin_windows_no_hay_confirmacion() {
        assert!(!disponible(false));
        assert!(disponible(true));
        let f = FirmaSsh {
            programa: PathBuf::from("no-existe-ssh-keygen"),
            privada: None,
            es_windows: false,
        };
        let d =
            Desafio::nuevo("approve", Verbo::Approve, &[("TASK-001", "-")]).unwrap_or_else(|i| {
                unreachable!("{}", i.linea());
            });
        assert_eq!(f.confirmar(&d), Veredicto::NoDisponible);
        let i = rechazo_de("approve", "TASK-001", &Veredicto::NoDisponible);
        assert_eq!(
            i.linea(),
            "approve rechazada motivo=confirmacion-no-disponible"
        );
    }

    /// H1 de la ronda 1 y H5 de la ronda 2 de TASK-245: de un entorno con
    /// askpass, ayudante FIDO (`SSH_SK_HELPER`), proveedor, agente y una
    /// variable cualquiera, los `ssh-keygen` y `ssh-add` de la confirmacion
    /// solo reciben la lista blanca; `PATH` solo con un programa por nombre.
    /// Y solo una clave FIDO cuenta como confirmacion del SO (con frase,
    /// `ClaveSinProteger`).
    #[test]
    fn los_ssh_de_la_confirmacion_no_heredan_askpass_y_solo_vale_fido() {
        let entorno = || {
            [
                ("SSH_ASKPASS", "C:/agente/contesta.cmd"),
                ("SSH_ASKPASS_REQUIRE", "force"),
                ("SSH_SK_HELPER", "C:/agente/falso.cmd"),
                ("ssh_sk_helper", "C:/agente/falso2.cmd"),
                ("SSH_SK_PROVIDER", "C:/agente/falso.dll"),
                ("SSH_PKCS11_HELPER", "C:/agente/p11.cmd"),
                ("SSH_AUTH_SOCK", "\\\\.\\pipe\\agente"),
                ("DISPLAY", ":0"),
                ("OTRA_VARIABLE", "x"),
                ("SystemRoot", "C:\\Windows"),
                ("PATH", "C:/agente/bin"),
            ]
            .map(|(k, v)| (OsString::from(k), OsString::from(v)))
        };
        let pasan = |programa: &Path| -> Vec<String> {
            let mut v: Vec<String> = orden_ssh_con(programa, entorno())
                .get_envs()
                .filter(|(_, v)| v.is_some())
                .map(|(k, _)| k.to_string_lossy().into_owned())
                .collect();
            v.sort();
            v
        };
        // En Windows, ademas, `ProgramData` fijo (no el del entorno).
        let fijas: &[&str] = if cfg!(windows) { &["ProgramData"] } else { &[] };
        let esperadas = |con: &[&str]| {
            let mut v: Vec<String> = con.iter().chain(fijas).map(|s| (*s).to_owned()).collect();
            v.sort();
            v
        };
        assert_eq!(
            pasan(Path::new("ssh-keygen")),
            esperadas(&["PATH", "SystemRoot"])
        );
        let absoluto = std::env::temp_dir().join("ssh-keygen");
        assert_eq!(pasan(&absoluto), esperadas(&["SystemRoot"]));
        assert!(admite(Proteccion::Fido));
        assert!(!admite(Proteccion::Frase));
        assert!(!admite(Proteccion::SinProteger));
        assert_eq!(veredicto_de_proteccion(Some(Proteccion::Fido)), None);
        assert_eq!(
            veredicto_de_proteccion(Some(Proteccion::Frase)),
            Some(Veredicto::ClaveSinProteger)
        );
    }

    /// `--confirmar so` se separa del resto; otro valor, repetida o con `=`,
    /// `uso`.
    #[test]
    fn sacar_confirmar_solo_admite_so() {
        let v = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            sacar_confirmar(&v(&["TASK-001", "--confirmar", "so"])),
            Ok((v(&["TASK-001"]), true))
        );
        assert_eq!(
            sacar_confirmar(&v(&["TASK-001"])),
            Ok((v(&["TASK-001"]), false))
        );
        for malo in [
            &["TASK-001", "--confirmar"][..],
            &["TASK-001", "--confirmar", "si"],
            &["TASK-001", "--confirmar=so"],
            &["--confirmar", "so", "TASK-001", "--confirmar", "so"],
        ] {
            assert_eq!(
                sacar_confirmar(&v(malo)),
                Err("confirmar-invalido"),
                "{malo:?}"
            );
        }
    }

    /// La version de `approve` es el id del blob de git (el `Plan-Blob`):
    /// el de `git hash-object` de un texto conocido.
    #[test]
    fn version_de_es_el_blob_de_git() {
        // `printf 'hello\n' | git hash-object --stdin`
        assert_eq!(
            version_de(Some("hello\n")),
            "ce013625030ba8dba906f756967f9e9ca394464a"
        );
        assert_eq!(version_de(None), "-");
        assert_eq!(
            version_de(Some("")),
            "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"
        );
    }

    /// T3a (TASK-266, criterio 3): un `confirmacion.lock` huerfano (con lo
    /// que dejara un proceso muerto) no bloquea; con el cerrojo tomado, otro
    /// intento sale `confirmacion-ocupada`; al soltarlo el fichero se queda y
    /// otro intento lo toma.
    #[test]
    fn un_cerrojo_huerfano_no_bloquea() -> std::io::Result<()> {
        let dir = crate::git::prueba::carpeta("confirmacion-huerfano")?;
        let fichero = dir.join(FICHERO_CONFIRMACION);
        std::fs::write(&fichero, "pid=999999\n")?;
        let tomar = || tomar_confirmacion(Some(&dir), "approve", "TASK-001");
        let primero = tomar();
        assert!(
            primero.is_ok(),
            "{:?}",
            primero.as_ref().err().map(Informe::linea)
        );
        assert_eq!(
            tomar().err().map(|i| i.linea()).as_deref(),
            Some("approve rechazada motivo=confirmacion-ocupada")
        );
        drop(primero);
        assert!(fichero.is_file());
        assert!(tomar().is_ok());
        Ok(())
    }

    /// Criterio 3 de TASK-265: cada verbo firma su nombre en la linea
    /// `verbo=`, los nombres no se repiten (la firma de uno no vale para
    /// otro) y `pedir-cambios` no es `approve`; los de repo firman
    /// `objeto=`, los de tarea `tarea=`.
    #[test]
    fn cada_verbo_firma_su_nombre() {
        let mut nombres = std::collections::BTreeSet::new();
        for v in Verbo::TODOS {
            let d = Desafio::nuevo(v.nombre(), v, &[("TASK-001", "abc")]).unwrap_or_else(|i| {
                unreachable!("{}", i.linea());
            });
            assert_eq!(d.verbo, v);
            let texto = d.texto();
            let mut lineas = texto.lines();
            assert_eq!(lineas.next(), Some(NAMESPACE));
            assert_eq!(
                lineas.next(),
                Some(format!("verbo={}", v.nombre()).as_str()),
                "{v:?}"
            );
            let clave = if v.de_repo() { "objeto" } else { "tarea" };
            assert_eq!(
                lineas.next(),
                Some(format!("{clave}=TASK-001 version=abc").as_str()),
                "{v:?}"
            );
            assert!(nombres.insert(v.nombre()), "repetido: {}", v.nombre());
        }
        assert_eq!(nombres.len(), Verbo::TODOS.len());
        assert_eq!(Verbo::PedirCambios.nombre(), "pedir-cambios");
        assert_eq!(Verbo::Approve.nombre(), crate::plan::aprobar::NOMBRE);
        assert_eq!(Verbo::Finish.nombre(), crate::terminar::NOMBRE);
        assert_eq!(Verbo::Criterios.nombre(), crate::ciclo::criterios::NOMBRE);
        assert_eq!(
            Verbo::RondaExtra.nombre(),
            crate::ciclo::ronda_extra::NOMBRE
        );
        assert_eq!(
            Verbo::Dependencias.nombre(),
            crate::ciclo::dependencias::NOMBRE
        );
        assert_eq!(Verbo::Confiar.nombre(), crate::confianza::NOMBRE);
        assert_eq!(Verbo::Init.nombre(), crate::init::NOMBRE);
        assert_eq!(Verbo::Actualizar.nombre(), crate::actualizar_cli::NOMBRE);
        let de_repo: Vec<Verbo> = Verbo::TODOS.into_iter().filter(|v| v.de_repo()).collect();
        assert_eq!(de_repo, [Verbo::Confiar, Verbo::Init, Verbo::Actualizar]);
    }

    /// Criterio 3 de TASK-265 (dorado): el texto firmado de `approve` (un
    /// lote) y de `finish` es byte a byte el de antes de `Verbo`.
    #[test]
    fn el_texto_de_approve_y_finish_no_cambia() {
        let approve = Desafio {
            verbo: Verbo::Approve,
            tareas: vec![
                (
                    "TASK-001".to_owned(),
                    "ce013625030ba8dba906f756967f9e9ca394464a".to_owned(),
                ),
                ("TASK-002".to_owned(), "-".to_owned()),
            ],
            nonce: "0123456789abcdef0123456789abcdef".to_owned(),
        };
        assert_eq!(
            approve.texto(),
            "tc2-confirmacion\nverbo=approve\n\
             tarea=TASK-001 version=ce013625030ba8dba906f756967f9e9ca394464a\n\
             tarea=TASK-002 version=-\n\
             nonce=0123456789abcdef0123456789abcdef\n"
        );
        let finish = Desafio {
            verbo: Verbo::Finish,
            tareas: vec![("TASK-007".to_owned(), "a".repeat(40))],
            nonce: "ff".to_owned(),
        };
        assert_eq!(
            finish.texto(),
            format!(
                "tc2-confirmacion\nverbo=finish\ntarea=TASK-007 version={}\nnonce=ff\n",
                "a".repeat(40)
            )
        );
    }

    /// TASK-291 (detalle del azar de la 265): sin azar, el `error` es de la
    /// orden que se lanzo (`approve`), no del nombre del verbo
    /// (`pedir-cambios`); con `nonce`, el desafio lo lleva tal cual.
    #[test]
    fn sin_azar_la_linea_es_de_la_orden() {
        let sin = Desafio::con_nonce("approve", Verbo::PedirCambios, &[("TASK-001", "v")], None);
        let i = sin.err().unwrap_or_else(|| unreachable!());
        assert_eq!(i.comando, "approve");
        assert_eq!(i.linea(), "approve rechazada motivo=confirmacion");
        let d = Desafio::con_nonce(
            "approve",
            Verbo::PedirCambios,
            &[("TASK-001", "v")],
            Some("ab".to_owned()),
        );
        assert_eq!(
            d.map(|d| (d.verbo, d.nonce)),
            Ok((Verbo::PedirCambios, "ab".to_owned()))
        );
    }

    /// Criterio 2 de TASK-292 (dorado): los verbos de repo firman su nombre
    /// y `objeto=<clave|repo> version=<v>`.
    #[test]
    fn el_texto_de_los_verbos_de_repo() {
        let h = "ab".repeat(32);
        for (verbo, objeto, nombre) in [
            (Verbo::Init, REPO, "init"),
            (Verbo::Actualizar, REPO, "actualizar"),
            (Verbo::Confiar, "verificacion.comando", "confiar"),
        ] {
            let d = Desafio {
                verbo,
                tareas: vec![(objeto.to_owned(), h.clone())],
                nonce: "0f".to_owned(),
            };
            assert_eq!(
                d.texto(),
                format!(
                    "tc2-confirmacion\nverbo={nombre}\nobjeto={objeto} version={h}\nnonce=0f\n"
                )
            );
        }
        assert_eq!(REPO, "repo");
    }

    /// TASK-292: el `uso` de `--confirmar` mal escrito en una orden de repo
    /// no habla de `TASK-NNN`; `confirmar-solo-plan` tiene el suyo; los de
    /// tarea no cambian.
    #[test]
    fn el_uso_de_los_verbos_de_repo_tiene_su_texto() {
        let texto = |i: Informe| {
            (
                i.linea(),
                i.diagnostico
                    .map(|m| m.texto(crate::i18n::Idioma::Es))
                    .unwrap_or_default(),
            )
        };
        for op in ["confiar", "init", "actualizar"] {
            let (linea, t) = texto(uso(op, "confirmar-invalido"));
            assert_eq!(linea, format!("{op} uso motivo=confirmar-invalido"));
            assert!(!t.contains("TASK-NNN"), "{op}: {t}");
            assert!(t.contains("init --plan <hash> --confirmar so"), "{op}: {t}");
        }
        let (linea, t) = texto(uso("init", "confirmar-solo-plan"));
        assert_eq!(linea, "init uso motivo=confirmar-solo-plan");
        assert!(
            t.starts_with("init --confirmar so solo vale con --plan <hash>"),
            "{t}"
        );
        let (_, t) = texto(uso("approve", "confirmar-invalido"));
        assert_eq!(
            t,
            "--confirmar solo admite el valor so (approve y finish, tambien github), una vez: approve TASK-NNN --confirmar so"
        );
    }

    /// TASK-292 (D4): `exigir_misma` solo deja pasar la version confirmada.
    #[test]
    fn exigir_misma_rechaza_otra_version() {
        let m = &crate::i18n::catalogo::verificacion::CONFIANZA_CAMBIADA;
        assert!(exigir_misma("confiar", "k", "a", "a", m).is_ok());
        let i = exigir_misma("confiar", "k", "a", "b", m).err();
        assert_eq!(
            i.map(|i| i.linea()).as_deref(),
            Some("confiar rechazada motivo=version-cambiada")
        );
    }

    /// Sin carpeta de datos del usuario (TASK-266, D3): `error` sin pedir
    /// ningun gesto (falla cerrado, no vuelve al cerrojo por clon).
    #[test]
    fn sin_carpeta_de_usuario_falla_cerrado() {
        let i = tomar_confirmacion(None, "approve", "TASK-001").err();
        assert_eq!(i.map(|i| i.linea()).as_deref(), Some("approve error"));
    }
}
