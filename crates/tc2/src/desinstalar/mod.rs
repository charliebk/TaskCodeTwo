//! `tc2 desinstalar` (F2-14, RR-16): quita TaskCodeTwo de forma limpia.
//!
//! Dos ambitos explicitos, `--maquina` y `--proyecto` (sin ninguno, `uso`).
//! Cada uno hace un inventario de solo lectura con la huella encontrada y su
//! dueno, calcula el plan (una [`Accion`] por ruta) y lo aplica tal cual.
//! `--simular` imprime el plan y para (patron «plan como dato» de F1-12).
//! Ningun paso usa la red.
//!
//! Solo se borra lo que un reconocedor cerrado da por propio de la 2.0
//! (ruta exacta, marcas exactas o `command` exacto, con los nombres de
//! [`crate::huella`] y de [`distribucion`]). Lo de Claude Code, un gestor de
//! paquetes, otra herramienta o la 0.16 se lista, con la orden que lo quita
//! si la hay, y no se toca (D3, D6). En un proyecto, la config solo con
//! `--config` y la rama de estado local solo con `--borrar-tareas <rama>`;
//! la remota nunca (D1, D2).
//!
//! Lo de TaskCode (0.16 a 0.2x) solo con `--taskcode --proyecto --desde
//! <sha>` (TASK-093a): pasa por la puerta del informe sin perdida de la
//! migracion de `<sha>` y borra `.git/taskcode/` comprobando los bytes de
//! cada fichero contra su copia en el legado.
//!
//! Salida: una linea `accion ruta=... clase=... dueno=... decision=...` por
//! accion y al final la linea de contrato `desinstalar <resultado> ...`.

mod maquina;
mod proyecto;
pub mod puertos;
mod taskcode;
pub mod texto;

use std::path::{Path, PathBuf};

use crate::Salida;
use crate::contrato::{Informe, Resultado};
use crate::git::Git;
use crate::i18n::catalogo::comun::CAMBIO_DESDE_EL_PLAN;
use crate::i18n::catalogo::desinstalar as txt;
use crate::i18n::{Idioma, Mensaje};
use crate::instalacion::{Entorno, Shell, Sistema};
use crate::plan_dato::{self, externo, t};
pub use puertos::{Maquina, MaquinaEnMemoria, MaquinaReal};

/// Nombre de la orden.
pub const NOMBRE: &str = "desinstalar";

/// Opciones de la orden.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Opciones {
    /// Quitar lo de la maquina.
    pub maquina: bool,
    /// Quitar lo del proyecto de la carpeta actual.
    pub proyecto: bool,
    /// Solo imprimir el plan.
    pub simular: bool,
    /// Borrar tambien `.taskcode/config.yml` y `personas.yml`.
    pub config: bool,
    /// Borrar la rama local de estado (y las refs pendientes): el nombre
    /// exacto de la rama, como confirmacion.
    pub borrar_tareas: Option<String>,
    /// Quitar lo de TaskCode (0.16 a 0.2x) y no lo de la 2.0 (F9-10, TASK-093a).
    pub taskcode: bool,
    /// Con `--taskcode --proyecto`: la base de la migracion, la de `actualizar
    /// --informe --desde <sha>`.
    pub desde: Option<String>,
}

/// Lee las opciones (sin `--json`).
pub fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
    // La ayuda de lo de TaskCode solo sale a quien lo pide (TASK-218).
    let de_migracion = args.iter().any(|a| a == "--taskcode" || a == "--desde");
    let uso = |motivo: &str| {
        Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", motivo)
            .diagnostico(if de_migracion {
                &txt::MIGRACION_USO_DESINSTALAR
            } else {
                &txt::USO_DESINSTALAR
            })
    };
    let mut op = Opciones::default();
    let mut i = args.iter();
    while let Some(a) = i.next() {
        match a.as_str() {
            "--maquina" if !op.maquina => op.maquina = true,
            "--proyecto" if !op.proyecto => op.proyecto = true,
            "--simular" if !op.simular => op.simular = true,
            "--config" if !op.config => op.config = true,
            "--borrar-tareas" if op.borrar_tareas.is_none() => {
                let Some(r) = i.next() else {
                    return Err(uso("sin-rama"));
                };
                op.borrar_tareas = Some(r.clone());
            }
            "--taskcode" if !op.taskcode => op.taskcode = true,
            "--desde" if op.desde.is_none() => {
                let Some(d) = i.next() else {
                    return Err(uso("sin-desde"));
                };
                op.desde = Some(d.clone());
            }
            _ => return Err(uso("argumentos")),
        }
    }
    if !op.maquina && !op.proyecto {
        return Err(uso("sin-ambito"));
    }
    if (op.config || op.borrar_tareas.is_some()) && !op.proyecto {
        return Err(uso("opcion-de-proyecto"));
    }
    if op.taskcode {
        // Con --taskcode el plan solo tiene lo de TaskCode: las opciones de la
        // 2.0 no caben. La maquina la hace TASK-093b.
        if op.config || op.borrar_tareas.is_some() {
            return Err(uso("opcion-de-la-2"));
        }
        if op.maquina {
            return Err(uso("maquina-taskcode"));
        }
        if op.desde.is_none() {
            return Err(uso("sin-desde"));
        }
    } else if op.desde.is_some() {
        return Err(uso("desde-sin-taskcode"));
    }
    if let Some(r) = &op.borrar_tareas
        && r != crate::huella::RAMA_ESTADO
    {
        return Err(Informe::nuevo(NOMBRE, Resultado::Uso)
            .con("motivo", "rama-no-coincide")
            .diagnostico(
                Mensaje::nuevo(&txt::NOMBRE_NO_COINCIDE)
                    .con("rama", crate::huella::RAMA_ESTADO)
                    .con("nombre", r.as_str()),
            ));
    }
    Ok(op)
}

/// Que se decide hacer con una ruta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Es de la 2.0 y se quita.
    Borra,
    /// Se queda (de otro, o falta el permiso de la persona).
    Conserva,
    /// La quita la persona con la orden de la linea.
    Persona,
    /// Es de la 2.0 pero no se pudo quitar ahora (en uso, o un fallo).
    Pendiente,
}

impl Decision {
    /// Valor de `decision=`.
    pub fn texto(self) -> &'static str {
        match self {
            Self::Borra => "borra",
            Self::Conserva => "conserva",
            Self::Persona => "persona",
            Self::Pendiente => "pendiente",
        }
    }
}

impl plan_dato::Decision for Decision {
    const APLICA: Self = Self::Borra;
    const PENDIENTE: Self = Self::Pendiente;

    fn texto(self) -> &'static str {
        Self::texto(self)
    }
}

/// Lo que hace una accion `borra` al aplicarse.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Efecto {
    /// Nada (lineas informativas).
    #[default]
    Ninguno,
    /// Borrar un fichero.
    Fichero(PathBuf),
    /// Borrar un fichero si sus bytes siguen siendo los del plan (sha256
    /// `hash`); si cambiaron, no se toca (decision 10 de TASK-093).
    FicheroSi {
        /// El fichero.
        ruta: PathBuf,
        /// sha256 de los bytes al hacer el plan.
        hash: String,
    },
    /// Borrar una carpeta con todo lo de dentro.
    Carpeta(PathBuf),
    /// Borrar una carpeta si ha quedado vacia.
    CarpetaSiVacia(PathBuf),
    /// Reescribir un fichero (si sigue siendo `antes`).
    Reescribir {
        /// El fichero.
        ruta: PathBuf,
        /// Lo que tenia al hacer el plan.
        antes: Vec<u8>,
        /// Lo que tendra.
        despues: Vec<u8>,
    },
    /// Cambiar el PATH de usuario de Windows.
    PathUsuario {
        /// Valor al hacer el plan.
        viejo: String,
        /// Valor nuevo.
        nuevo: String,
    },
    /// Borrar el binario en marcha tras salir (Windows).
    Autoborrado {
        /// Ficheros.
        ficheros: Vec<PathBuf>,
        /// Carpetas que se borran si quedan vacias.
        dirs: Vec<PathBuf>,
    },
    /// `git worktree remove <ruta>` (sin forzar).
    QuitarWorktree {
        /// Worktree principal.
        principal: PathBuf,
        /// Ruta del worktree.
        ruta: PathBuf,
    },
    /// `git worktree prune` (registros de worktrees ya borrados).
    PodarWorktrees {
        /// Worktree principal.
        principal: PathBuf,
    },
    /// `git update-ref -d <ref> <sha>` de una ref propia.
    BorrarRef {
        /// Worktree principal.
        principal: PathBuf,
        /// La ref.
        referencia: String,
        /// Su valor al hacer el plan.
        sha: String,
    },
    /// Borrar la rama local de estado (si sigue en `sha`).
    BorrarRamaEstado {
        /// Worktree principal.
        principal: PathBuf,
        /// Su valor al hacer el plan.
        sha: String,
    },
}

/// Lo propio de una accion de `desinstalar`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Extra {
    /// Commit que se pierde si se aplica (la rama de estado adelantada).
    pub(crate) sha: Option<String>,
    /// Si impide aplicar el plan (`rechazada` sin tocar nada).
    pub(crate) bloquea: bool,
    /// Con `--taskcode`, el tipo de su dato en el catalogo de F1-12
    /// ([`crate::migrar::legado::Tipo::nombre`]): `dato=`.
    pub(crate) dato: Option<&'static str>,
    /// Con `--taskcode`, donde quedo su dato: `<commit de la migracion>:<ruta en
    /// la rama de estado>` (`a=`, el nombre del plan de `actualizar`).
    pub(crate) a: Option<String>,
}

/// Una linea del plan.
pub type Accion = plan_dato::Accion<Decision, Efecto, Extra>;

impl Accion {
    /// Las claves propias de la linea, en orden.
    fn mas(&self) -> [(&'static str, Option<&str>); 3] {
        [
            ("sha", self.extra.sha.as_deref()),
            ("dato", self.extra.dato),
            ("a", self.extra.a.as_deref()),
        ]
    }

    /// Linea `accion ruta=... clase=... dueno=... decision=...` (formato
    /// comun de [`LineaAccion`]).
    pub fn linea(&self) -> String {
        self.comun(&self.mas(), |l| l.texto())
    }

    /// La misma linea en JSON.
    pub fn json(&self) -> String {
        self.comun(&self.mas(), |l| l.json())
    }

    /// Aviso para la persona por stderr (aunque la orden salga bien): la
    /// orden que tiene que ejecutar, o el hook que nombra `tc2`.
    fn aviso(&self) -> Option<Mensaje> {
        if let (Some("adelantada-del-remoto"), Some(sha)) =
            (self.motivo.as_deref(), &self.extra.sha)
        {
            return Some(
                Mensaje::nuevo(&txt::AVISO_ADELANTADA)
                    .con("rama", crate::huella::RAMA_ESTADO)
                    .con("sha", sha.as_str()),
            );
        }
        if self.clase == "hook" {
            return Some(Mensaje::nuevo(&txt::AVISO_HOOK).con("ruta", self.ruta.as_str()));
        }
        match (&self.decision, &self.orden) {
            (Decision::Persona, Some(o)) => Some(
                Mensaje::nuevo(&txt::HAZ_TU)
                    .con("clase", self.clase)
                    .con("ruta", self.ruta.as_str())
                    .con("orden", o.as_str()),
            ),
            _ => None,
        }
    }
}

/// Lo que se necesita para desinstalar, inyectable en los tests.
pub struct Contexto<'a> {
    /// HOME, `LOCALAPPDATA`, el ejecutable...
    pub entorno: &'a Entorno,
    /// Carpeta del proyecto (para `--proyecto`).
    pub dir: &'a Path,
    /// Puerto Git.
    pub git: &'a Git,
    /// PATH de usuario, procesos y autoborrado.
    pub maquina: &'a dyn Maquina,
}

/// Resultado: las acciones (ya aplicadas, salvo con `--simular`) y la linea
/// final.
pub type Hecho = plan_dato::Hecho<Accion>;

impl Hecho {
    /// La salida del proceso: las lineas de accion y la final; en stderr, el
    /// diagnostico si fallo. Los avisos para la persona van tras la linea
    /// final (stdout o `avisos_persona`, [`Salida::con_avisos`]).
    pub fn salida_en(&self, json: bool, idioma: Idioma) -> Salida {
        let fin = self.informe.salida_en(json, idioma);
        let mut stdout = String::new();
        let mut avisos = Vec::new();
        for a in &self.acciones {
            stdout.push_str(&if json { a.json() } else { a.linea() });
            stdout.push('\n');
            avisos.extend(
                a.aviso()
                    .map(|m| m.texto(crate::idioma_de_avisos(json, idioma))),
            );
        }
        stdout.push_str(&fin.stdout);
        Salida {
            codigo: fin.codigo,
            stdout,
            stderr: fin.stderr,
        }
        .con_avisos(&avisos, json)
    }
}

/// Orden `rm` para la persona, segun el sistema (tambien el separador de la
/// ruta). La shell sale del sistema, no del entorno (TASK-119, D3): la orden
/// es `Remove-Item` o `rm` segun el sistema y las comillas van con ella.
pub(crate) fn orden_borrar(sistema: Sistema, ruta: &Path) -> String {
    let r = sistema.ruta(ruta);
    let shell = Shell::de_sistema(sistema);
    match sistema {
        Sistema::Windows => format!(
            "Remove-Item -LiteralPath {} -Recurse -Force",
            shell.comillas(&r)
        ),
        Sistema::Mac | Sistema::Linux => format!("rm -rf {}", shell.comillas(&r)),
    }
}

/// Una linea `hook ajeno conserva motivo=nombra-tc2` por cada hook de
/// `settings` que nombra `tc2`: se avisa, nunca se edita (C4).
pub(crate) fn avisos_de_hooks(settings: &Path, valor: &serde_json::Value) -> Vec<Accion> {
    texto::hooks_con_tc2(valor)
        .iter()
        .map(|_| {
            Accion::nueva(
                format!("{}#hooks", t(settings)),
                "hook",
                "ajeno",
                Decision::Conserva,
            )
            .motivo("nombra-tc2")
        })
        .collect()
}

/// El plan completo: primero el proyecto y luego la maquina (el orden
/// recomendado).
pub fn plan(op: &Opciones, c: &Contexto<'_>) -> Result<Vec<Accion>, Informe> {
    let mut v = Vec::new();
    // Con --taskcode, solo lo de TaskCode (`leer_opciones` exige --desde).
    if op.taskcode {
        if let (true, Some(desde)) = (op.proyecto, op.desde.as_deref()) {
            taskcode::plan_proyecto(desde, c, &mut v)?;
        }
        return Ok(v);
    }
    if op.proyecto {
        proyecto::plan(op, c, &mut v)?;
    }
    if op.maquina {
        maquina::plan(c, &mut v)?;
    }
    Ok(v)
}

/// `desinstalar` con las opciones ya leidas.
pub fn desinstalar(op: &Opciones, c: &Contexto<'_>) -> Hecho {
    match plan(op, c) {
        Ok(v) => con_plan(op, c, v),
        Err(i) => Hecho::solo(i),
    }
}

/// La puerta, la aplicacion y la linea final de un plan ya hecho.
fn con_plan(op: &Opciones, c: &Contexto<'_>, mut acciones: Vec<Accion>) -> Hecho {
    let ambito = match (op.proyecto, op.maquina) {
        (true, true) => "proyecto,maquina",
        (true, false) => "proyecto",
        _ => "maquina",
    };
    let base = |r: Resultado, acciones: &[Accion]| {
        let n = |d: Decision| acciones.iter().filter(|a| a.decision == d).count();
        let mut i = Informe::nuevo(NOMBRE, r).con("ambito", ambito);
        if op.simular {
            i = i.con("simular", "si");
        }
        i.con("borra", n(Decision::Borra).to_string())
            .con("conserva", n(Decision::Conserva).to_string())
            .con("persona", n(Decision::Persona).to_string())
            .con("pendiente", n(Decision::Pendiente).to_string())
    };
    if let Some(b) = acciones.iter().find(|a| a.extra.bloquea).cloned() {
        // No se toca nada: lo que se habria borrado queda pendiente, y el
        // resumen no cuenta borrados que no hay.
        plan_dato::rechazar(&mut acciones);
        let motivo = b.motivo.clone().unwrap_or_default();
        let i = base(Resultado::Rechazada, &acciones)
            .con("motivo", motivo.clone())
            .con("ruta", b.ruta.clone())
            .diagnostico(taskcode::diagnostico(&b).unwrap_or_else(|| {
                Mensaje::nuevo(&txt::BLOQUEADA)
                    .con("ruta", b.ruta.clone())
                    .con("motivo", motivo)
            }));
        return Hecho {
            acciones,
            informe: i,
        };
    }
    if !op.simular {
        if op.proyecto
            && let Err(i) = proyecto::cerrojo_libre(c)
        {
            return Hecho {
                acciones,
                informe: i,
            };
        }
        if let Some((ruta, e)) =
            plan_dato::aplicar_en_orden(&mut acciones, |a| aplicar(&a.efecto, c))
        {
            let informe = base(Resultado::Error, &acciones)
                .con("ruta", ruta.clone())
                .diagnostico(
                    Mensaje::nuevo(&txt::FALLO_AL_APLICAR)
                        .con("ruta", ruta)
                        .con_mensaje("error", e),
                );
            return Hecho { acciones, informe };
        }
    }
    // El que se nombra es el binario del grupo en uso, no su primera linea
    // (un temporal o el `.old`).
    let en_uso_de = |clase: Option<&str>| {
        acciones.iter().find(|a| {
            a.decision == Decision::Pendiente
                && a.motivo.as_deref() == Some("en-uso")
                && clase.is_none_or(|c| a.clase == c)
        })
    };
    let en_uso = en_uso_de(Some("binario")).or_else(|| en_uso_de(None));
    let informe = if let Some(a) = en_uso {
        let ruta = a.ruta.clone();
        base(Resultado::Rechazada, &acciones)
            .con("motivo", "en-uso")
            .con("ruta", ruta.clone())
            .diagnostico(Mensaje::nuevo(&txt::EN_USO).con("ruta", ruta))
    } else if acciones.iter().any(|a| a.decision == Decision::Borra) {
        base(Resultado::Ok, &acciones)
    } else {
        base(Resultado::SinCambios, &acciones)
    };
    Hecho { acciones, informe }
}

/// Aplica un efecto. `Err` con el texto del fallo.
fn aplicar(e: &Efecto, c: &Contexto<'_>) -> Result<(), Mensaje> {
    match e {
        Efecto::Ninguno => Ok(()),
        Efecto::Fichero(p) => no_existe(std::fs::remove_file(p)),
        Efecto::FicheroSi { ruta, hash } => borrar_si(ruta, hash),
        Efecto::Carpeta(p) => no_existe(std::fs::remove_dir_all(p)),
        Efecto::CarpetaSiVacia(p) => match std::fs::read_dir(p).map(|mut d| d.next().is_none()) {
            Ok(true) => no_existe(std::fs::remove_dir(p)),
            // No ha quedado vacia (algo nuevo de la persona): se queda.
            Ok(false) => Ok(()),
            Err(e) => no_existe(Err(e)),
        },
        Efecto::Reescribir {
            ruta,
            antes,
            despues,
        } => reescribir(ruta, antes, despues),
        Efecto::PathUsuario { viejo, nuevo } => c
            .maquina
            .escribir_path_usuario(viejo, nuevo)
            .map_err(externo),
        Efecto::Autoborrado { ficheros, dirs } => c
            .maquina
            .programar_borrado(c.entorno.pid, ficheros, dirs)
            .map_err(externo),
        Efecto::QuitarWorktree { principal, ruta } => {
            proyecto::quitar_worktree(c.git, principal, ruta)
        }
        Efecto::PodarWorktrees { principal } => proyecto::podar(c.git, principal),
        Efecto::BorrarRef {
            principal,
            referencia,
            sha,
        } => proyecto::borrar_ref(c.git, principal, referencia, sha),
        Efecto::BorrarRamaEstado { principal, sha } => proyecto::borrar_rama(c.git, principal, sha),
    }
}

/// Borra `ruta` si sus bytes tienen el sha256 `hash` (los del plan); si la
/// persona lo cambio despues del plan, no se borra. Si ya no esta, nada.
fn borrar_si(ruta: &Path, hash: &str) -> Result<(), Mensaje> {
    match std::fs::read(ruta) {
        Ok(b) if distribucion::sha256::hex(&b) != hash => {
            Err(Mensaje::nuevo(&CAMBIO_DESDE_EL_PLAN).con("ruta", t(ruta)))
        }
        Ok(_) => no_existe(std::fs::remove_file(ruta)),
        Err(e) => no_existe(Err(e)),
    }
}

/// Un fallo de E/S para `{error}`; que ya no exista no es un fallo.
fn no_existe(r: std::io::Result<()>) -> Result<(), Mensaje> {
    match r {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        otro => otro.map_err(externo),
    }
}

/// Cambia `ruta` de `antes` a `despues`; si la persona lo cambio despues
/// del plan, no se pisa.
fn reescribir(ruta: &Path, antes: &[u8], despues: &[u8]) -> Result<(), Mensaje> {
    let ahora = std::fs::read(ruta).map_err(externo)?;
    if ahora != antes {
        return Err(Mensaje::nuevo(&CAMBIO_DESDE_EL_PLAN).con("ruta", t(ruta)));
    }
    // De una vez: un corte no deja el perfil o el `settings.json` de la
    // persona vacio; un enlace se escribe en su destino y conserva permisos.
    crate::escritura::atomica(ruta, despues).map_err(externo)
}

/// La orden completa desde la linea de ordenes, en la carpeta actual y con
/// el entorno y la maquina de verdad.
pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
    let op = match leer_opciones(args) {
        Ok(o) => o,
        Err(i) => return i.salida_en(json, idioma),
    };
    let entorno = match Entorno::del_proceso() {
        Ok(e) => e,
        Err(e) => {
            return Informe::nuevo(NOMBRE, Resultado::Error)
                .diagnostico(Mensaje::nuevo(&txt::SIN_ENTORNO).con("error", e.to_string()))
                .salida_en(json, idioma);
        }
    };
    let dir = match crate::tablero::carpeta_actual(NOMBRE) {
        Ok(d) => d,
        Err(i) => return i.salida_en(json, idioma),
    };
    let git = Git::nuevo();
    let maquina = MaquinaReal;
    let c = Contexto {
        entorno: &entorno,
        dir: &dir,
        git: &git,
        maquina: &maquina,
    };
    desinstalar(&op, &c).salida_en(json, idioma)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un aviso por cada hook que nombra `tc2`, ninguno por los ajenos.
    #[test]
    fn avisos_de_hooks_uno_por_hook_que_nombra_tc2() {
        let valor = serde_json::json!({"hooks": {"Stop": [
            {"hooks": [{"command": "tc2 estado"}, {"command": "otra-cosa"}]},
            {"hooks": [{"command": "/x/tc2.exe guardar"}]},
        ]}});
        let v = avisos_de_hooks(Path::new("/p/settings.json"), &valor);
        let lineas: Vec<String> = v.iter().map(Accion::linea).collect();
        let esperada = format!(
            "accion ruta={} clase=hook dueno=ajeno decision=conserva motivo=nombra-tc2",
            crate::contrato::escapar_valor(
                &format!("{}#hooks", t(Path::new("/p/settings.json"))),
                false
            )
        );
        assert_eq!(lineas, [esperada.clone(), esperada]);
    }

    #[test]
    fn opciones() {
        let v = crate::prueba::cadenas;
        assert_eq!(
            leer_opciones(&v(&[
                "--taskcode",
                "--proyecto",
                "--desde",
                "abc",
                "--simular"
            ])),
            Ok(Opciones {
                proyecto: true,
                simular: true,
                taskcode: true,
                desde: Some("abc".into()),
                ..Opciones::default()
            })
        );
        assert_eq!(
            leer_opciones(&v(&["--proyecto", "--borrar-tareas", "taskcodetwo/tareas"])),
            Ok(Opciones {
                proyecto: true,
                borrar_tareas: Some("taskcodetwo/tareas".into()),
                ..Opciones::default()
            })
        );
        for (args, motivo) in [
            (v(&[]), "sin-ambito"),
            (v(&["--simular"]), "sin-ambito"),
            (v(&["--maquina", "--maquina"]), "argumentos"),
            (v(&["--maquina", "--config"]), "opcion-de-proyecto"),
            (v(&["--proyecto", "--borrar-tareas"]), "sin-rama"),
            (
                v(&["--proyecto", "--borrar-tareas", "tareas"]),
                "rama-no-coincide",
            ),
            (v(&["--proyecto", "x"]), "argumentos"),
            // TASK-093a: --taskcode con --proyecto exige --desde; no se mezcla
            // con las opciones de la 2.0 ni (hasta TASK-093b) con --maquina.
            (v(&["--taskcode", "--proyecto"]), "sin-desde"),
            (v(&["--taskcode", "--proyecto", "--desde"]), "sin-desde"),
            (v(&["--proyecto", "--desde", "abc"]), "desde-sin-taskcode"),
            (
                v(&["--taskcode", "--proyecto", "--desde", "a", "--config"]),
                "opcion-de-la-2",
            ),
            (v(&["--taskcode", "--maquina"]), "maquina-taskcode"),
            (v(&["--taskcode", "--taskcode", "--proyecto"]), "argumentos"),
        ] {
            let i = leer_opciones(&args).err();
            assert_eq!(
                i.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
                Some((Resultado::Uso, Some(motivo))),
                "{args:?}"
            );
        }
    }

    /// A7-07: un fichero que cambio desde el plan no se pisa, y el
    /// diagnostico sale entero en el idioma pedido (con `en`, sin un trozo
    /// en espanol en `{error}`).
    #[test]
    fn cambio_desde_el_plan_en_ingles() -> std::io::Result<()> {
        let dir = crate::git::prueba::carpeta("desinstalar-reescribir")?;
        let ruta = dir.join(".profile");
        std::fs::write(&ruta, "cambiado por la persona\n")?;
        let r = reescribir(&ruta, b"original\n", b"");
        let ahora = std::fs::read_to_string(&ruta);
        assert_eq!(ahora?, "cambiado por la persona\n");
        let e = r.err().map(|m| {
            Mensaje::nuevo(&txt::FALLO_AL_APLICAR)
                .con("ruta", t(&ruta))
                .con_mensaje("error", m)
                .texto(Idioma::En)
        });
        let r = t(&ruta);
        assert_eq!(
            e,
            Some(format!(
                "could not remove {r}: {r} changed after the plan was made. What the previous lines list is already removed: fix the cause and run tc2 desinstalar again"
            ))
        );
        Ok(())
    }

    /// Decision 10 de TASK-093: `FicheroSi` borra solo si los bytes siguen
    /// siendo los del plan; si cambiaron no se toca y se dice; si ya no esta,
    /// no es un fallo.
    #[test]
    fn fichero_si_no_borra_lo_cambiado() -> std::io::Result<()> {
        let dir = crate::git::prueba::carpeta("desinstalar-fichero-si")?;
        let ruta = dir.join("puertas.log");
        std::fs::write(&ruta, "verde\n")?;
        let hash = distribucion::sha256::hex(b"verde\n");
        std::fs::write(&ruta, "otra\n")?;
        let r = borrar_si(&ruta, &hash).map_err(|m| m.texto(Idioma::Es));
        assert_eq!(
            r,
            Err(format!("{} cambio despues de hacer el plan", t(&ruta)))
        );
        assert_eq!(std::fs::read_to_string(&ruta)?, "otra\n");
        std::fs::write(&ruta, "verde\n")?;
        assert_eq!(borrar_si(&ruta, &hash), Ok(()));
        assert!(!ruta.exists());
        assert_eq!(borrar_si(&ruta, &hash), Ok(()));
        Ok(())
    }

    /// Ronda 1 de TASK-093a (H1): un plan con `FicheroSi` cuyo fichero
    /// cambia antes de aplicarlo no lo borra; sale `error` con
    /// `FALLO_AL_APLICAR` y la linea queda `pendiente motivo=error`.
    #[test]
    fn fichero_si_cambiado_al_aplicar_es_error() -> std::io::Result<()> {
        let dir = crate::git::prueba::carpeta("desinstalar-fichero-si-aplicar")?;
        let ruta = dir.join("puertas.log");
        let mut a = Accion::nueva(t(&ruta), "git-taskcode", "taskcode-016", Decision::Borra);
        a.efecto = Efecto::FicheroSi {
            ruta: ruta.clone(),
            hash: distribucion::sha256::hex(b"verde\n"),
        };
        std::fs::write(&ruta, "otra\n")?;
        let entorno = Entorno {
            sistema: Sistema::actual(),
            home: Some(dir.to_path_buf()),
            local_app_data: None,
            xdg_cache_home: None,
            install_dir: None,
            claude_config_dir: None,
            exe: dir.join("tc2"),
            pid: 0,
        };
        let c = Contexto {
            entorno: &entorno,
            dir: &dir,
            git: &Git::nuevo(),
            maquina: &MaquinaEnMemoria::default(),
        };
        let op = Opciones {
            maquina: true,
            ..Opciones::default()
        };
        let h = con_plan(&op, &c, vec![a]);
        assert_eq!(std::fs::read_to_string(&ruta)?, "otra\n");
        assert_eq!(h.informe.resultado, Resultado::Error);
        let r = t(&ruta);
        assert_eq!(
            h.informe.diagnostico_en(Idioma::Es),
            Some(format!(
                "no se pudo quitar {r}: {r} cambio despues de hacer el plan. Lo de las lineas anteriores ya se quito: arregla la causa y repite tc2 desinstalar"
            ))
        );
        let motivos: Vec<_> = h.acciones.iter().map(|a| a.motivo.clone()).collect();
        assert_eq!(motivos, [Some("error".to_owned())]);
        Ok(())
    }

    /// T8 de TASK-093a: `dato=` y `a=` salen en la linea y en el JSON.
    #[test]
    fn dato_y_a_en_linea_y_json() {
        let mut a = Accion::nueva(
            "/r/.git/taskcode/puertas.log",
            "git-taskcode",
            "taskcode-016",
            Decision::Borra,
        );
        a.extra.dato = Some("legado");
        a.extra.a = Some("abc:legado/git-taskcode/puertas.log".to_owned());
        assert_eq!(
            a.linea(),
            "accion ruta=/r/.git/taskcode/puertas.log clase=git-taskcode dueno=taskcode-016 decision=borra dato=legado a=abc:legado/git-taskcode/puertas.log"
        );
        assert_eq!(
            a.json(),
            "{\"accion\":{\"ruta\":\"/r/.git/taskcode/puertas.log\",\"clase\":\"git-taskcode\",\"dueno\":\"taskcode-016\",\"decision\":\"borra\",\"dato\":\"legado\",\"a\":\"abc:legado/git-taskcode/puertas.log\"}}"
        );
    }

    #[test]
    fn linea_y_json_de_una_accion() {
        let a = Accion::nueva("C:/a b", "plugin", "claude-code", Decision::Persona)
            .orden("claude plugin uninstall taskcodetwo@m");
        assert_eq!(
            a.linea(),
            "accion ruta=C:/a%20b clase=plugin dueno=claude-code decision=persona orden=claude%20plugin%20uninstall%20taskcodetwo@m"
        );
        assert_eq!(
            a.json(),
            "{\"accion\":{\"ruta\":\"C:/a b\",\"clase\":\"plugin\",\"dueno\":\"claude-code\",\"decision\":\"persona\",\"orden\":\"claude plugin uninstall taskcodetwo@m\"}}"
        );
        assert_eq!(
            orden_borrar(Sistema::Linux, Path::new("/a'b")),
            "rm -rf '/a'\\''b'"
        );
        // TASK-152 (MEN-1 de la revision 1): la rama de PowerShell dobla la `'`.
        // TASK-117: y la ruta va con el separador de Windows, en cualquier
        // anfitrion; la de Unix queda tal cual (arriba).
        assert_eq!(
            orden_borrar(Sistema::Windows, Path::new("C:/a'b")),
            r"Remove-Item -LiteralPath 'C:\a''b' -Recurse -Force"
        );
    }
}
