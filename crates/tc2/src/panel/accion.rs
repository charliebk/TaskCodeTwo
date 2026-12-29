//! Accion del panel sobre una tarea o un lote (TASK-245, F11-9b; lote de
//! TASK-246, F11-9c; adendas TASK-245 y TASK-246 del ADR F11-1). El POST y
//! el trabajo asincrono estan en `servidor.rs` y `trabajo.rs`.
//!
//! [`ejecutar`] lanza **un** hijo por lote: `tc2 approve TASK-a TASK-b ...
//! --confirmar so --vistas TASK-a=<v>,... --origen panel` (TASK-259: cada
//! commit lleva `Origen: panel`) (o `tc2 finish TASK-NNN
//! --confirmar so`, solo de una tarea; por el POST desde la TASK-258, que
//! ya rechaza el lote, y el hijo exige la punta firmada): el propio ejecutable ([`std::env::current_exe`], nunca un `tc2` del
//! `PATH`), sin entrada estandar y con un entorno sin tokens ni agentes de
//! SSH ([`presencia::TOKENS_GH`], [`presencia::SSH_QUITADAS`] y los
//! `TC2_TOKEN_*` de [`Rol::TODOS`]). El gesto de la
//! persona, el token y la identidad los pide y resuelve el hijo
//! ([`crate::presencia`]); el panel no guarda ni hereda identidad ni
//! secretos. Antes de lanzar se comprueba que hay confirmacion del SO
//! ([`presencia::disponible`]), que los IDs son validos, sin repetir y como
//! mucho [`presencia::MAX_LOTE`], que cada version vista tiene la forma de
//! una version ([`presencia::version_valida`]) y que la clave de firma es
//! FIDO ([`presencia::admite`], decision 1): si no, nada se lanza. Vuelven
//! solo las lineas de contrato del hijo; su stderr (rutas de la clave, URL
//! del remoto) no se reenvia.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::Duration;

use crate::contrato::{Informe, Resultado};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::presencia as txt;
use crate::plataforma::Rol;
use crate::presencia::{self, Proteccion, Veredicto};

/// Parte fija del plazo del hijo: el gesto del desafio, la operacion y la
/// red. Al cumplirse el plazo se mata el arbol del hijo
/// ([`crate::actualizar_cli::ejecutar_con_limite`]).
pub const PLAZO_BASE: Duration = Duration::from_secs(420);

/// Plazo del hijo de un lote de `n` tareas: [`PLAZO_BASE`] y un gesto por
/// cada commit firmado ([`presencia::ESPERA_GESTO`]); con una tarea, los
/// 600 s de la TASK-245.
pub fn plazo(n: usize) -> Duration {
    PLAZO_BASE + presencia::ESPERA_GESTO * u32::try_from(n).unwrap_or(u32::MAX)
}

/// Una tarea de la accion: su ID y la version que vio la persona en la
/// bandeja (`pendiente_de_ti[].version`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vista {
    /// `TASK-NNN`.
    pub id: String,
    /// La version vista.
    pub version: String,
}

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

    /// Los dialogos que vera la persona con `n` tareas (D7 de la TASK-258):
    /// en `approve`, el gesto del desafio y uno por cada commit firmado
    /// (`1 + n`); en `finish`, solo el del desafio (sella sin firmar).
    pub fn dialogos(self, n: usize) -> usize {
        match self {
            Self::Approve => 1 + n,
            Self::Finish => 1,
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

/// La accion `verbo` sobre `vistas` (una tarea o un lote de `approve`): las
/// lineas de contrato del hijo, o el rechazo sin lanzar nada (`uso
/// motivo=id-invalido`, `uso motivo=demasiadas`, `uso
/// motivo=vistas-invalidas`, `rechazada motivo=confirmacion-no-disponible`,
/// `rechazada motivo=clave-sin-proteger`, `rechazada motivo=confirmacion`)
/// o el `error` del lanzamiento. `finish` solo de una tarea y sin version
/// (la confirma el hijo con la punta de la rama).
pub fn ejecutar(verbo: Verbo, vistas: &[Vista], e: &Entorno<'_>) -> Result<Vec<String>, Informe> {
    let op = verbo.orden();
    let ids: Vec<&str> = vistas.iter().map(|v| v.id.as_str()).collect();
    let id = ids.join(",");
    let uso = |motivo: &str, m: Mensaje| {
        Informe::nuevo(op, Resultado::Uso)
            .con("motivo", motivo)
            .diagnostico(m)
    };
    let mut vistos = std::collections::BTreeSet::new();
    let validos = !ids.is_empty()
        && ids
            .iter()
            .all(|id| crate::tarea::id_valido(id) && vistos.insert(*id));
    if !validos || (verbo == Verbo::Finish && ids.len() > 1) {
        return Err(uso("id-invalido", Mensaje::nuevo(&txt::ACCION_ID_INVALIDO)));
    }
    if ids.len() > presencia::MAX_LOTE {
        let max = presencia::MAX_LOTE.to_string();
        return Err(uso(
            "demasiadas",
            Mensaje::nuevo(&txt::LOTE_DEMASIADAS).con("max", max.as_str()),
        )
        .con("max", max));
    }
    if verbo == Verbo::Approve && !vistas.iter().all(|v| presencia::version_valida(&v.version)) {
        return Err(uso("vistas-invalidas", Mensaje::nuevo(&txt::LOTE_VISTAS)));
    }
    if !presencia::disponible(e.es_windows) {
        return Err(presencia::rechazo_de(op, &id, &Veredicto::NoDisponible));
    }
    if let Some(v) = presencia::veredicto_de_proteccion((e.proteccion)()) {
        return Err(presencia::rechazo_de(op, &id, &v));
    }
    let mut args = vec![op.to_owned()];
    args.extend(ids.iter().map(|id| (*id).to_owned()));
    args.extend([presencia::OPCION.to_owned(), presencia::SO.to_owned()]);
    if verbo == Verbo::Approve {
        let pares: Vec<String> = vistas
            .iter()
            .map(|v| format!("{}={}", v.id, v.version))
            .collect();
        args.extend([crate::plan::VISTAS.to_owned(), pares.join(",")]);
        // TASK-259: el commit de cada tarea dira `Origen: panel`.
        args.extend([
            crate::plan::ORIGEN.to_owned(),
            crate::plan::aprobar::OrigenLote::Panel.texto().to_owned(),
        ]);
    }
    let orden = Orden {
        programa: e.programa.clone(),
        args,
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
            .diagnostico(m.con("orden", op).con("id", id.as_str()))
    };
    let plazo = plazo(ids.len());
    match e.lanzador.lanzar(&orden, plazo) {
        Ok(Some(s)) => {
            let lineas: Vec<String> = String::from_utf8_lossy(&s.stdout)
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_owned)
                .collect();
            if lineas.is_empty() {
                Err(fallo(
                    "sin-linea",
                    Mensaje::nuevo(&txt::ACCION_NO_SE_LANZA).con("error", "sin-linea"),
                ))
            } else {
                Ok(lineas)
            }
        }
        Ok(None) => Err(fallo(
            "sin-respuesta",
            Mensaje::nuevo(&txt::ACCION_SIN_RESPUESTA).con("segundos", plazo.as_secs().to_string()),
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

    /// Una vista de `id` con una version de forma valida.
    fn vista(id: &str) -> Vista {
        Vista {
            id: id.to_owned(),
            version: "ab".repeat(20),
        }
    }

    /// T2.3 (C2, decision 2): la accion lanza un hijo limpio. Programa el de
    /// `tc2` que se le da (no el del `PATH`), argumentos cada uno suelto
    /// (`approve` con `--vistas`, TASK-246; `finish` sin ella), y ningun
    /// token ni agente de SSH aunque esten en el entorno del panel. Vuelven
    /// solo las lineas de contrato (el stderr con rutas no). Con un ID que no
    /// es valido, sin Windows o con una clave que no es FIDO: nada se lanza y
    /// sale su motivo.
    #[test]
    fn accion_lanza_un_hijo_limpio() {
        let fido = || Some(Proteccion::Fido);
        let v = "ab".repeat(20);
        for verbo in Verbo::TODOS {
            let (orden, esperados): (&str, Vec<String>) = match verbo {
                Verbo::Approve => (
                    "approve",
                    ["approve", "TASK-001", "--confirmar", "so", "--vistas"]
                        .map(str::to_owned)
                        .into_iter()
                        .chain([
                            format!("TASK-001={v}"),
                            "--origen".to_owned(),
                            "panel".to_owned(),
                        ])
                        .collect(),
                ),
                Verbo::Finish => (
                    "finish",
                    ["finish", "TASK-001", "--confirmar", "so"]
                        .map(str::to_owned)
                        .to_vec(),
                ),
            };
            let l = apunta();
            let r = ejecutar(verbo, &[vista("TASK-001")], &entorno(true, &fido, &l));
            assert_eq!(r, Ok(vec!["approve ok id=TASK-001 commit=abc".to_owned()]));
            let o = l.ordenes.borrow();
            assert_eq!(o.len(), 1, "{verbo:?}");
            assert_eq!(o[0].programa, PathBuf::from("C:/instalado/tc2.exe"));
            assert_eq!(o[0].args, esperados);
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
                let r = ejecutar(verbo, &[vista(malo)], &entorno(true, &fido, &l));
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
                let r = ejecutar(verbo, &[vista("TASK-001")], &entorno(es_windows, p, &l));
                assert_eq!(
                    r.err().map(|i| i.linea()),
                    Some(format!("{orden} rechazada motivo={motivo}")),
                );
                assert!(l.ordenes.borrow().is_empty(), "{motivo}");
            }
        }
    }

    /// TASK-246 (parte b): un lote de `approve` lanza **una** orden con todos
    /// los IDs y `--vistas` en el mismo orden, con el plazo que crece con el
    /// lote, y devuelve todas las lineas del hijo. Repetidos, mas de
    /// [`presencia::MAX_LOTE`], una version que no lo es, o `finish` con mas
    /// de una tarea: nada se lanza.
    #[test]
    fn un_lote_lanza_un_solo_hijo_con_las_vistas() {
        struct Varias(RefCell<Vec<(Orden, Duration)>>);
        impl Lanzador for Varias {
            fn lanzar(&self, o: &Orden, plazo: Duration) -> std::io::Result<Option<Output>> {
                self.0.borrow_mut().push((o.clone(), plazo));
                Ok(Some(Output {
                    status: ok(),
                    stdout: b"approve ok id=TASK-001 commit=a\n\napprove ok id=TASK-002 commit=b\napprove ok lote=2 hechas=2\n".to_vec(),
                    stderr: Vec::new(),
                }))
            }
        }
        let fido = || Some(Proteccion::Fido);
        let l = Varias(RefCell::new(Vec::new()));
        let r = ejecutar(
            Verbo::Approve,
            &[vista("TASK-001"), vista("TASK-002")],
            &entorno(true, &fido, &l),
        );
        assert_eq!(
            r,
            Ok(vec![
                "approve ok id=TASK-001 commit=a".to_owned(),
                "approve ok id=TASK-002 commit=b".to_owned(),
                "approve ok lote=2 hechas=2".to_owned(),
            ])
        );
        let o = l.0.borrow();
        assert_eq!(o.len(), 1);
        let v = "ab".repeat(20);
        assert_eq!(
            o[0].0.args,
            [
                "approve".to_owned(),
                "TASK-001".to_owned(),
                "TASK-002".to_owned(),
                "--confirmar".to_owned(),
                "so".to_owned(),
                "--vistas".to_owned(),
                format!("TASK-001={v},TASK-002={v}"),
                "--origen".to_owned(),
                "panel".to_owned(),
            ]
        );
        assert_eq!(o[0].1, plazo(2));
        assert!(plazo(2) > plazo(1));
        assert_eq!(plazo(1), Duration::from_secs(600));
        // H3 de la ronda 1: un lote de exactamente `MAX_LOTE` entra.
        let cinco: Vec<Vista> = (1..=5).map(|i| vista(&format!("TASK-00{i}"))).collect();
        let l5 = Varias(RefCell::new(Vec::new()));
        assert!(ejecutar(Verbo::Approve, &cinco, &entorno(true, &fido, &l5)).is_ok());
        assert_eq!(l5.0.borrow().len(), 1);
        let seis: Vec<Vista> = (1..=6).map(|i| vista(&format!("TASK-00{i}"))).collect();
        let mala = Vista {
            id: "TASK-001".to_owned(),
            version: "v2".to_owned(),
        };
        for (verbo, vistas, linea) in [
            (
                Verbo::Approve,
                vec![vista("TASK-001"), vista("TASK-001")],
                "approve uso motivo=id-invalido",
            ),
            (Verbo::Approve, seis, "approve uso motivo=demasiadas max=5"),
            (
                Verbo::Approve,
                vec![mala],
                "approve uso motivo=vistas-invalidas",
            ),
            (
                Verbo::Finish,
                vec![vista("TASK-001"), vista("TASK-002")],
                "finish uso motivo=id-invalido",
            ),
            (Verbo::Approve, Vec::new(), "approve uso motivo=id-invalido"),
        ] {
            let l = Varias(RefCell::new(Vec::new()));
            let r = ejecutar(verbo, &vistas, &entorno(true, &fido, &l));
            assert_eq!(r.err().map(|i| i.linea()).as_deref(), Some(linea));
            assert!(l.0.borrow().is_empty(), "{linea}");
        }
    }
    /// T3.3 (ii) (C3, testing E3): ninguna variable de entorno elige el
    /// confirmador ni la fuente del token. En `presencia.rs` y `panel/` las
    /// unicas lecturas de entorno son las conocidas (el navegador y la
    /// prueba del panel, el entorno base del hijo de la accion, la lista
    /// local de hosts de API y la carpeta de la persona para `~/`), y no
    /// aparece `TC2_GH` ni otra puerta. Los ficheros de `panel/` se recorren
    /// con `read_dir` (TASK-246): uno nuevo, como `trabajo.rs`, entra solo.
    #[test]
    fn ninguna_variable_elige_el_confirmador() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut fuentes = vec![(
            "presencia.rs".to_owned(),
            std::fs::read_to_string(src.join("presencia.rs")).unwrap_or_default(),
        )];
        let mut panel: Vec<PathBuf> = std::fs::read_dir(src.join("panel"))
            .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
            .unwrap_or_default();
        panel.retain(|p| p.extension().is_some_and(|x| x == "rs"));
        panel.sort();
        assert!(panel.len() >= 8, "{panel:?}");
        for p in panel {
            let nombre = format!(
                "panel/{}",
                p.file_name().unwrap_or_default().to_string_lossy()
            );
            fuentes.push((nombre, std::fs::read_to_string(&p).unwrap_or_default()));
        }
        assert!(fuentes.iter().all(|(_, f)| !f.is_empty()));
        let lectura = concat!("env", "::var");
        let permitidas = [
            "std::env::var_os(VARIABLE)",
            "std::env::var(VARIABLE_PRUEBA)",
            "std::env::var(hosts)",
            "orden_ssh_con(programa, std::env::vars_os())",
            "entorno: std::env::vars_os().collect(),",
            "std::env::var_os(\"USERPROFILE\")",
            ".or_else(|| std::env::var_os(\"HOME\"))",
        ];
        let prohibidas = [
            concat!("TC2_", "GH"),
            concat!("VARIABLE", "_GH"),
            concat!("gh_de_", "variable"),
            concat!("TC2_", "CONFIRM"),
        ];
        for (nombre, fuente) in &fuentes {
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
