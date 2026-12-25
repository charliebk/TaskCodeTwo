//! Accion de una tarea desde el panel (TASK-245, F11-9b; adenda TASK-245 del
//! ADR F11-1). Sin POST ni modo trabajo: eso es la parte c (F11-9c).
//!
//! [`ejecutar`] lanza `tc2 <approve|finish> TASK-NNN --confirmar so` como un
//! hijo: el propio ejecutable ([`std::env::current_exe`], nunca un `tc2` del
//! `PATH`), sin entrada estandar y con un entorno sin tokens ni agentes de
//! SSH ([`presencia::TOKENS_GH`], [`presencia::SSH_QUITADAS`] y los
//! `TC2_TOKEN_*` de [`Rol::TODOS`]). El gesto de la
//! persona, el token y la identidad los pide y resuelve el hijo
//! ([`crate::presencia`]); el panel no guarda ni hereda identidad ni
//! secretos. Antes de lanzar se comprueba que hay confirmacion del SO
//! ([`presencia::disponible`]), que el ID es uno solo y valido, y que la
//! clave de firma es FIDO ([`presencia::admite`], decision 1): si
//! no, nada se lanza. Vuelve solo la linea de contrato del hijo; su stderr
//! (rutas de la clave, URL del remoto) no se reenvia.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::Duration;

use crate::contrato::{Informe, Resultado};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::presencia as txt;
use crate::plataforma::Rol;
use crate::presencia::{self, Proteccion, Veredicto};

/// Tope de espera del hijo: el gesto (o dos, en `approve`) y la operacion.
/// Al cumplirse se mata el arbol del hijo
/// ([`crate::actualizar_cli::ejecutar_con_limite`]).
pub const PLAZO: Duration = Duration::from_secs(600);

/// Las acciones del panel sobre una tarea. Cerrado: los tests recorren
/// [`Verbo::TODOS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verbo {
    /// `tc2 approve TASK-NNN --confirmar so`.
    Approve,
    /// `tc2 finish TASK-NNN --confirmar so` (solo con `modo_revision:
    /// local`, lo exige el hijo).
    Finish,
}

impl Verbo {
    /// Todas.
    pub const TODOS: [Verbo; 2] = [Verbo::Approve, Verbo::Finish];

    /// La orden de `tc2`.
    pub fn orden(self) -> &'static str {
        match self {
            Self::Approve => crate::plan::aprobar::NOMBRE,
            Self::Finish => crate::terminar::NOMBRE,
        }
    }
}

/// Lo que se lanza: programa, argumentos (cada uno uno solo) y el entorno
/// entero del hijo (sin heredar nada mas).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Orden {
    /// El ejecutable.
    pub programa: PathBuf,
    /// Sus argumentos.
    pub args: Vec<String>,
    /// Su entorno completo.
    pub entorno: Vec<(OsString, OsString)>,
}

/// Quien lanza el hijo.
pub trait Lanzador {
    /// Lanza `o` sin entrada estandar y espera como mucho `plazo`:
    /// `Ok(None)` si no acabo a tiempo (y se mato).
    fn lanzar(&self, o: &Orden, plazo: Duration) -> std::io::Result<Option<Output>>;
}

/// El lanzador real: `std::process::Command` con el entorno vaciado y el de
/// [`Orden`], por [`crate::actualizar_cli::ejecutar_con_limite`] (stdin
/// nulo, tope y el arbol del hijo muerto al cumplirse).
#[derive(Debug, Clone, Copy, Default)]
pub struct LanzadorReal;

impl Lanzador for LanzadorReal {
    fn lanzar(&self, o: &Orden, plazo: Duration) -> std::io::Result<Option<Output>> {
        let mut c = Command::new(&o.programa);
        c.args(&o.args).env_clear().envs(o.entorno.iter().cloned());
        crate::actualizar_cli::ejecutar_con_limite(c, plazo)
    }
}

/// Lo que necesita [`ejecutar`]; en los tests, dobles.
pub struct Entorno<'a> {
    /// Si corre en Windows (`cfg!(windows)` en el real).
    pub es_windows: bool,
    /// La proteccion de la clave de firma (la de
    /// [`presencia::FirmaSsh::proteccion`] en el real); `None` si no se sabe.
    pub proteccion: &'a dyn Fn() -> Option<Proteccion>,
    /// El ejecutable de `tc2` ([`std::env::current_exe`] en el real).
    pub programa: PathBuf,
    /// El entorno del panel, del que sale el del hijo.
    pub entorno: Vec<(OsString, OsString)>,
    /// Quien lanza.
    pub lanzador: &'a dyn Lanzador,
}

/// Si la variable `k` no llega al hijo: los `TC2_TOKEN_*`, los tokens de
/// `gh` y lo que dejaria contestar a SSH sin la persona, con las listas de
/// [`presencia`] (una sola fuente).
fn quitada(k: &OsString) -> bool {
    let k = k.to_string_lossy();
    // En Windows el nombre de una variable no distingue mayusculas.
    let igual = |v: &str| k.eq_ignore_ascii_case(v);
    presencia::TOKENS_GH
        .iter()
        .chain(presencia::SSH_QUITADAS.iter())
        .any(|v| igual(v))
        || Rol::TODOS.iter().any(|r| igual(r.variable()))
}

/// La accion `verbo` sobre `id`: la linea de contrato del hijo, o el
/// rechazo sin lanzar nada (`uso motivo=id-invalido`,
/// `rechazada motivo=confirmacion-no-disponible`,
/// `rechazada motivo=clave-sin-proteger`, `rechazada motivo=confirmacion`)
/// o el `error` del lanzamiento.
pub fn ejecutar(verbo: Verbo, id: &str, e: &Entorno<'_>) -> Result<String, Informe> {
    let op = verbo.orden();
    if !crate::tarea::id_valido(id) {
        return Err(Informe::nuevo(op, Resultado::Uso)
            .con("motivo", "id-invalido")
            .diagnostico(&txt::ACCION_ID_INVALIDO));
    }
    if !presencia::disponible(e.es_windows) {
        return Err(presencia::rechazo_de(op, id, &Veredicto::NoDisponible));
    }
    if let Some(v) = presencia::veredicto_de_proteccion((e.proteccion)()) {
        return Err(presencia::rechazo_de(op, id, &v));
    }
    let orden = Orden {
        programa: e.programa.clone(),
        args: vec![
            op.to_owned(),
            id.to_owned(),
            presencia::OPCION.to_owned(),
            presencia::SO.to_owned(),
        ],
        entorno: e
            .entorno
            .iter()
            .filter(|(k, _)| !quitada(k))
            .cloned()
            .collect(),
    };
    let fallo = |motivo: &str, m: Mensaje| {
        Informe::nuevo(op, Resultado::Error)
            .con("motivo", motivo)
            .diagnostico(m.con("orden", op).con("id", id))
    };
    match e.lanzador.lanzar(&orden, PLAZO) {
        Ok(Some(s)) => String::from_utf8_lossy(&s.stdout)
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| {
                fallo(
                    "sin-linea",
                    Mensaje::nuevo(&txt::ACCION_NO_SE_LANZA).con("error", "sin-linea"),
                )
            }),
        Ok(None) => Err(fallo(
            "sin-respuesta",
            Mensaje::nuevo(&txt::ACCION_SIN_RESPUESTA).con("segundos", PLAZO.as_secs().to_string()),
        )),
        Err(err) => Err(fallo(
            "no-se-lanza",
            Mensaje::nuevo(&txt::ACCION_NO_SE_LANZA).con("error", err.to_string()),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Doble de [`Lanzador`]: apunta cada orden y contesta con una linea.
    struct Apunta {
        ordenes: RefCell<Vec<Orden>>,
        linea: &'static str,
    }

    impl Lanzador for Apunta {
        fn lanzar(&self, o: &Orden, _: Duration) -> std::io::Result<Option<Output>> {
            self.ordenes.borrow_mut().push(o.clone());
            Ok(Some(Output {
                status: ok(),
                stdout: format!("{}\n", self.linea).into_bytes(),
                stderr: b"C:/Users/ana/.ssh/id_ecdsa_sk_firma ssh://git@github.com/o/r\n".to_vec(),
            }))
        }
    }

    /// Un `ExitStatus` de exito sin lanzar nada.
    fn ok() -> std::process::ExitStatus {
        #[cfg(windows)]
        {
            use std::os::windows::process::ExitStatusExt;
            std::process::ExitStatus::from_raw(0)
        }
        #[cfg(not(windows))]
        {
            use std::os::unix::process::ExitStatusExt;
            std::process::ExitStatus::from_raw(0)
        }
    }

    fn par(k: &str, v: &str) -> (OsString, OsString) {
        (OsString::from(k), OsString::from(v))
    }

    /// El entorno del panel con todo lo que no debe pasar, sin `set_var`.
    fn entorno_del_panel() -> Vec<(OsString, OsString)> {
        vec![
            par("PATH", "C:/bin"),
            par("TC2_TOKEN_PERSONA", "secreto-persona"),
            par("tc2_token_agente", "secreto-agente"),
            par("TC2_TOKEN_REVISOR", "secreto-revisor"),
            par("GH_TOKEN", "secreto-gh"),
            par("GITHUB_TOKEN", "secreto-github"),
            par("SSH_ASKPASS", "C:/agente/contesta.exe"),
            par("SSH_ASKPASS_REQUIRE", "force"),
            par("SSH_AUTH_SOCK", "\\\\.\\pipe\\agente"),
            par("SSH_SK_PROVIDER", "C:/agente/falso-fido.dll"),
            par("DISPLAY", ":0"),
            par("GH_ENTERPRISE_TOKEN", "secreto-ghe"),
            par("USERPROFILE", "C:/Users/ana"),
        ]
    }

    fn entorno<'a>(
        es_windows: bool,
        proteccion: &'a dyn Fn() -> Option<Proteccion>,
        lanzador: &'a dyn Lanzador,
    ) -> Entorno<'a> {
        Entorno {
            es_windows,
            proteccion,
            programa: PathBuf::from("C:/instalado/tc2.exe"),
            entorno: entorno_del_panel(),
            lanzador,
        }
    }

    fn apunta() -> Apunta {
        Apunta {
            ordenes: RefCell::new(Vec::new()),
            linea: "approve ok id=TASK-001 commit=abc",
        }
    }

    /// T2.3 (C2, decision 2): la accion lanza un hijo limpio. Programa el de
    /// `tc2` que se le da (no el del `PATH`), argumentos
    /// `[verbo, id, --confirmar, so]` cada uno suelto, y ningun token ni
    /// agente de SSH aunque esten en el entorno del panel. Vuelve solo la
    /// linea de contrato (el stderr con rutas no). Con un ID que no es uno
    /// solo y valido, sin Windows o con una clave que no es FIDO: nada se
    /// lanza y sale su motivo.
    #[test]
    fn accion_lanza_un_hijo_limpio() {
        let fido = || Some(Proteccion::Fido);
        for verbo in Verbo::TODOS {
            let orden = match verbo {
                Verbo::Approve => "approve",
                Verbo::Finish => "finish",
            };
            let l = apunta();
            let r = ejecutar(verbo, "TASK-001", &entorno(true, &fido, &l));
            assert_eq!(r, Ok("approve ok id=TASK-001 commit=abc".to_owned()));
            let o = l.ordenes.borrow();
            assert_eq!(o.len(), 1, "{verbo:?}");
            assert_eq!(o[0].programa, PathBuf::from("C:/instalado/tc2.exe"));
            assert_eq!(o[0].args, [orden, "TASK-001", "--confirmar", "so"]);
            let nombres: Vec<String> = o[0]
                .entorno
                .iter()
                .map(|(k, _)| k.to_string_lossy().into_owned())
                .collect();
            assert_eq!(nombres, ["PATH", "USERPROFILE"], "{verbo:?}");
            let valores = format!("{:?}", o[0].entorno);
            assert!(!valores.contains("secreto"), "{valores}");

            // ID raro: nada se lanza.
            for malo in ["--algo", "TASK-1 TASK-2", "", "TASK-001 --hito 4"] {
                let l = apunta();
                let r = ejecutar(verbo, malo, &entorno(true, &fido, &l));
                let linea = r.err().map(|i| i.linea());
                assert_eq!(
                    linea,
                    Some(format!("{orden} uso motivo=id-invalido")),
                    "{malo}"
                );
                assert!(l.ordenes.borrow().is_empty(), "{malo}");
            }
            // Sin Windows, o con la clave sin proteger o ilegible.
            let sin = || Some(Proteccion::SinProteger);
            let frase = || Some(Proteccion::Frase);
            let nada = || None;
            for (es_windows, p, motivo) in [
                (
                    false,
                    &fido as &dyn Fn() -> Option<Proteccion>,
                    "confirmacion-no-disponible",
                ),
                (true, &sin, "clave-sin-proteger"),
                // H1 de la ronda 1: con frase no vale (solo FIDO/Hello).
                (true, &frase, "clave-sin-proteger"),
                (true, &nada, "confirmacion"),
            ] {
                let l = apunta();
                let r = ejecutar(verbo, "TASK-001", &entorno(es_windows, p, &l));
                assert_eq!(
                    r.err().map(|i| i.linea()),
                    Some(format!("{orden} rechazada motivo={motivo}")),
                );
                assert!(l.ordenes.borrow().is_empty(), "{motivo}");
            }
        }
    }

    /// T3.3 (ii) (C3, testing E3): ninguna variable de entorno elige el
    /// confirmador ni la fuente del token. En `presencia.rs` y `panel/` las
    /// unicas lecturas de entorno son las conocidas (el navegador y la
    /// prueba del panel, el entorno base del hijo de la accion, la lista
    /// local de hosts de API y la carpeta de la persona para `~/`), y no
    /// aparece `TC2_GH` ni otra puerta.
    #[test]
    fn ninguna_variable_elige_el_confirmador() {
        let fuentes = [
            ("presencia.rs", include_str!("../presencia.rs")),
            ("panel/mod.rs", include_str!("mod.rs")),
            ("panel/accion.rs", include_str!("accion.rs")),
            ("panel/datos.rs", include_str!("datos.rs")),
            ("panel/navegador.rs", include_str!("navegador.rs")),
            ("panel/servidor.rs", include_str!("servidor.rs")),
            ("panel/vivo.rs", include_str!("vivo.rs")),
            ("panel/web.rs", include_str!("web.rs")),
        ];
        let lectura = concat!("env", "::var");
        let permitidas = [
            "std::env::var_os(VARIABLE)",
            "std::env::var(VARIABLE_PRUEBA)",
            "std::env::var(hosts)",
            "orden_ssh_con(programa, std::env::vars_os())",
            "std::env::var_os(\"USERPROFILE\")",
            ".or_else(|| std::env::var_os(\"HOME\"))",
        ];
        let prohibidas = [
            concat!("TC2_", "GH"),
            concat!("VARIABLE", "_GH"),
            concat!("gh_de_", "variable"),
            concat!("TC2_", "CONFIRM"),
        ];
        for (nombre, fuente) in fuentes {
            let codigo = fuente.split("#[cfg(test)]").next().unwrap_or_default();
            for l in codigo
                .lines()
                .map(str::trim)
                .filter(|l| !l.starts_with("//"))
            {
                if l.contains(lectura) {
                    assert!(
                        permitidas.iter().any(|p| l.contains(p)),
                        "{nombre}: lectura de entorno nueva: {l}"
                    );
                }
                for p in prohibidas {
                    assert!(!l.contains(p), "{nombre}: {p} en {l}");
                }
            }
        }
    }
}
