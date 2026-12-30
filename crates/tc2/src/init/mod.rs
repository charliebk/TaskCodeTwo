//! `tc2 init` (F3-1): deja un repo listo para TaskCodeTwo.
//!
//! Sigue el patron de `tc2 desinstalar` («plan como dato», F1-12 PL1): un
//! inventario de solo lectura calcula el plan (una [`Accion`] por artefacto,
//! con su decision) y la ejecucion aplica ese mismo plan; `--simular` lo
//! imprime y para. Lo que se crea sale de los nombres de [`crate::huella`],
//! los mismos que lee `desinstalar`, asi que se reconocen sin mas.
//!
//! Que crea, solo si falta: la configuracion minima, las lineas de
//! `.gitignore` y de `info/exclude`, `main` y `develop` con un commit raiz
//! (solo en un repo sin commits; con historia lo hace la persona), la rama
//! de estado montada en `tareas/` y `personas.yml` con la persona del token.
//! El workflow de CI queda como ranura `pendiente` hasta F5-1 y los rulesets
//! `taskcodetwo-*` solo se proponen (`persona`); con `--aplicar-puertas`
//! (TASK-118) los que faltan se crean en la plataforma (`crea`), y lo que
//! ya esta no se toca. La opcion exige antes de escribir nada, ni en el
//! disco ni en la plataforma: el token y la lista de la persona
//! (`personas.yml` ya existente), `develop` y `main` en `origin` sin nada
//! local por delante, el origen de cada check (`plataforma.revisor_id`) y
//! que cada check ya se haya visto publicado por su origen en `develop`; si
//! algo falta, `init rechazada motivo=... [faltan=...]`.
//! La status line de Claude Code (F3-12) tambien se propone, como
//! `pendiente motivo=pegar-a-mano` con la orden exacta: `init` nunca lee ni
//! escribe un `settings.json`.
//!
//! Nunca pisa la 0.16 ni una configuracion que no vale: `rechazada` sin
//! escribir nada. Con `origin` y sin red, `sinred pendiente=no` sin escribir.
//!
//! Salida: una linea `accion ruta=... clase=... dueno=... decision=...` por
//! accion y al final `init <resultado> [simular=si] crea=N existe=N
//! persona=N pendiente=N`; `--simular` (sin `--aplicar-puertas`) anade
//! `plan=<hash>` ([`hash_del_plan`], TASK-292), el que pide `init --plan
//! <hash> --confirmar so` ([`init_confirmado`]).

mod aplicar;
mod inventario;

use std::path::{Path, PathBuf};

use crate::Salida;
use crate::contrato::{Informe, Resultado, Valor};
use crate::git::Git;
use crate::i18n::catalogo::init as txt;
use crate::i18n::{Idioma, Mensaje};
use crate::instalacion::Shell;
use crate::plan_dato::{self, t};
use crate::plataforma::Credenciales;
use crate::plataforma::puertas::Origenes;
use crate::presencia::{Confirmacion, Verbo};

/// Nombre de la orden.
pub const NOMBRE: &str = "init";

/// Orden que aplica las puertas (TASK-118).
pub const ORDEN_PUERTAS: &str = "tc2 init --aplicar-puertas";

/// Arreglo para un proyecto de la 0.16.
pub const ARREGLO_016: &str = "tc2 actualizar --simular";

/// Opciones de la orden.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Opciones {
    /// Solo imprimir el plan.
    pub simular: bool,
    /// Crear en la plataforma los rulesets `taskcodetwo-*` que falten
    /// (TASK-118).
    pub aplicar_puertas: bool,
}

/// Lee las opciones (sin `--json`).
pub fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
    let mut op = Opciones::default();
    for a in args {
        match a.as_str() {
            "--simular" if !op.simular => op.simular = true,
            "--aplicar-puertas" if !op.aplicar_puertas => op.aplicar_puertas = true,
            _ => {
                return Err(Informe::nuevo(NOMBRE, Resultado::Uso)
                    .con("motivo", "argumentos")
                    .diagnostico(&txt::USO_INIT));
            }
        }
    }
    Ok(op)
}

/// Que se decide hacer con un artefacto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Falta y lo crea `init`.
    Crea,
    /// Ya esta: no se toca.
    Existe,
    /// Lo hace la persona con la orden de la linea.
    Persona,
    /// No se puede hacer ahora (sin remoto, sin token, sin plantilla...).
    Pendiente,
    /// Impide aplicar el plan: `rechazada` sin tocar nada.
    Rechaza,
}

impl Decision {
    /// Valor de `decision=`.
    pub fn texto(self) -> &'static str {
        match self {
            Self::Crea => "crea",
            Self::Existe => "existe",
            Self::Persona => "persona",
            Self::Pendiente => "pendiente",
            Self::Rechaza => "rechaza",
        }
    }
}

impl plan_dato::Decision for Decision {
    const APLICA: Self = Self::Crea;
    const PENDIENTE: Self = Self::Pendiente;

    fn texto(self) -> &'static str {
        Self::texto(self)
    }
}

/// Lo que hace una accion `crea` al aplicarse.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Efecto {
    /// Nada (la hace otra linea, o es informativa).
    #[default]
    Ninguno,
    /// Crear un fichero que no existe.
    Escribir {
        /// El fichero.
        ruta: PathBuf,
        /// Su contenido.
        contenido: String,
    },
    /// Anadir a un fichero las lineas que le falten.
    Anadir {
        /// El fichero.
        ruta: PathBuf,
        /// Las lineas.
        lineas: Vec<String>,
    },
    /// Anadir lineas a `info/exclude` (`git::rama::excluir`).
    Excluir {
        /// Worktree principal.
        principal: PathBuf,
    },
    /// Commit raiz con `ficheros` y las ramas `ramas` en el (repo vacio).
    RamasRaiz {
        /// Worktree principal.
        principal: PathBuf,
        /// Rutas relativas que lleva el commit, leidas del disco al aplicar.
        ficheros: Vec<String>,
        /// Ramas que se crean.
        ramas: Vec<String>,
        /// HEAD esta sin nacer en una de ellas: se pone el indice al dia.
        head: bool,
        /// Se publican en `origin`.
        publicar: bool,
    },
    /// `estado::montar`.
    MontarEstado {
        /// Worktree principal.
        principal: PathBuf,
    },
    /// `aplicar-puertas` en la plataforma (TASK-118): todas las puertas que
    /// falten, en lote; va en la primera linea `ruleset` que se crea.
    AplicarPuertas {
        /// El origen de cada check.
        origenes: Origenes,
        /// Claves que se anaden a la linea final (`sin-aprobaciones=si`).
        notas: Vec<(&'static str, String)>,
    },
}

/// Lo propio de una accion de `init`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Extra {
    /// Propuesta para la plataforma (el ruleset), solo en JSON.
    pub(crate) propuesta: Option<serde_json::Value>,
    /// Que decir a la persona si bloquea.
    pub(crate) diagnostico: Option<Mensaje>,
    /// Si bloquea, lo que falta (`faltan=` de la linea final).
    pub(crate) faltan: Vec<String>,
}

/// Una linea del plan.
pub type Accion = plan_dato::Accion<Decision, Efecto, Extra>;

impl Accion {
    /// Linea `accion ruta=... clase=... dueno=... decision=...`.
    pub fn linea(&self) -> String {
        self.comun(&[], |l| l.texto())
    }

    /// La misma linea en JSON, con la propuesta si la hay.
    pub fn json(&self) -> String {
        let mut s = self.comun(&[], |l| l.json());
        if let Some(p) = &self.extra.propuesta
            && let Some(sin_cierre) = s.strip_suffix("}}")
        {
            s = format!("{sin_cierre},\"propuesta\":{p}}}}}");
        }
        s
    }
}

/// Lo que necesita `init`, inyectable en los tests.
pub struct Contexto<'a> {
    /// Carpeta del proyecto.
    pub dir: &'a Path,
    /// Puerto Git.
    pub git: &'a Git,
    /// Tokens por rol (se piden al construir el adaptador de la plataforma).
    pub credenciales: &'a dyn Fn() -> Box<dyn Credenciales>,
    /// Shell de la persona: comillas y encadenado de las ordenes que se le
    /// dan (TASK-119).
    pub shell: Shell,
}

/// Resultado: las acciones (ya aplicadas, salvo con `--simular`) y la linea
/// final.
pub type Hecho = plan_dato::Hecho<Accion>;

impl Hecho {
    /// La salida del proceso: las lineas de accion y la final; en stderr, el
    /// diagnostico si fallo; los avisos (acciones de la persona...) van tras
    /// la linea final ([`Salida::con_avisos`]).
    pub fn salida_en(&self, json: bool, idioma: Idioma) -> Salida {
        let fin = self.informe.salida_en(json, idioma);
        let mut stdout = String::new();
        for a in &self.acciones {
            stdout.push_str(&if json { a.json() } else { a.linea() });
            stdout.push('\n');
        }
        stdout.push_str(&fin.stdout);
        let ia = crate::idioma_de_avisos(json, idioma);
        let mut avisos = Vec::new();
        let personas = self
            .acciones
            .iter()
            .filter(|a| a.decision == Decision::Persona)
            .count();
        if personas > 0 && self.informe.resultado.es_exito() {
            avisos.push(
                Mensaje::nuevo(&txt::AVISO_PERSONA)
                    .con("n", personas.to_string())
                    .texto(ia),
            );
        }
        for (motivo, aviso) in [
            (inventario::MOTIVO_SIN_RELACION, &txt::AVISO_SIN_RELACION),
            (inventario::MOTIVO_NO_COMPROBADO, &txt::AVISO_NO_COMPROBADO),
        ] {
            if self
                .acciones
                .iter()
                .any(|a| a.motivo.as_deref() == Some(motivo))
            {
                avisos.push(
                    Mensaje::nuevo(aviso)
                        .con("rama", crate::huella::RAMA_ESTADO)
                        .texto(ia),
                );
            }
        }
        Salida {
            codigo: fin.codigo,
            stdout,
            stderr: fin.stderr,
        }
        .con_avisos(&avisos, json)
    }
}

/// El plan, sin aplicar nada (sin `--aplicar-puertas`).
pub fn plan(c: &Contexto<'_>) -> Result<Vec<Accion>, Informe> {
    inventario::plan(c, false).map(|(v, _)| v)
}

/// Valores de la clave de lista `k` de un informe.
fn lista(i: &Informe, k: &str) -> Vec<String> {
    i.claves
        .iter()
        .find_map(|(x, v)| match v {
            Valor::Lista(l) if x == k => Some(l.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// El hash del plan de `init` (TASK-292): [`plan_dato::hash_de_lineas`] de
/// las lineas JSON de sus acciones, la misma formula que el de
/// `actualizar`. Lo pinta `--simular` (`plan=`) y lo exige `--plan <hash>
/// --confirmar so`.
pub fn hash_del_plan(acciones: &[Accion]) -> String {
    let lineas: Vec<String> = acciones.iter().map(Accion::json).collect();
    plan_dato::hash_de_lineas(&lineas)
}

/// `init` con las opciones ya leidas.
pub fn init(op: Opciones, c: &Contexto<'_>) -> Hecho {
    match inventario::plan(c, op.aplicar_puertas) {
        Ok((acciones, conexion)) => ejecutar(op, c, acciones, &conexion),
        Err(i) => Hecho::solo(i),
    }
}

/// Lee `--plan <hash>` de `init --confirmar so` (TASK-292; sin `--json` ni
/// `--confirmar so`): exactamente eso, con un hash de la forma de
/// `--simular`; otra cosa (`--simular`, `--aplicar-puertas`, nada...), `uso
/// motivo=confirmar-solo-plan`.
pub fn leer_plan_confirmado(args: &[String]) -> Result<String, Informe> {
    match args {
        [p, h] if p == "--plan" && crate::migrar::es_hash(h) => Ok(h.to_ascii_lowercase()),
        _ => Err(crate::presencia::uso(NOMBRE, "confirmar-solo-plan")),
    }
}

/// `init --plan <hash> --confirmar so` (TASK-292) con el contexto `c`. Antes
/// del gesto, todo lo previsible (D3): el inventario y su hash, que tiene
/// que ser `esperado`, el de `--simular` (si no, `rechazada
/// motivo=plan-distinto`); un plan que se rechaza sale igual que sin
/// confirmar, y uno sin nada que crear sale `sin-cambios`, los dos sin
/// gesto. Despues, la persona confirma `objeto=repo version=<hash>`
/// ([`crate::presencia::previo_de_repo`], con la lista de la base, D7) y,
/// tras el gesto, el inventario otra vez: si su hash ya no es el confirmado,
/// `plan-distinto` sin escribir (D4); si lo es, se aplica.
pub fn init_confirmado(esperado: &str, c: &Contexto<'_>, conf: &Confirmacion<'_>) -> Hecho {
    let op = Opciones::default();
    let (acciones, conexion) = match inventario::plan(c, false) {
        Ok(v) => v,
        Err(i) => return Hecho::solo(i),
    };
    let hash = hash_del_plan(&acciones);
    if hash != esperado {
        return Hecho::solo(plan_dato::plan_distinto(NOMBRE, &hash, esperado));
    }
    let decide = |d: Decision| acciones.iter().any(|a| a.decision == d);
    if decide(Decision::Rechaza) || !decide(Decision::Crea) {
        return ejecutar(op, c, acciones, &conexion);
    }
    // El cerrojo de la confirmacion se tiene hasta aplicar.
    let _previo = match crate::presencia::previo_de_repo(
        conf,
        (NOMBRE, Verbo::Init, crate::presencia::REPO),
        &txt::INIT_SIN_PERSONA,
        (c.git, c.dir),
        &hash,
    ) {
        Ok(p) => p,
        Err(i) => return Hecho::solo(i),
    };
    let (acciones, conexion) = match inventario::plan(c, false) {
        Ok(v) => v,
        Err(i) => return Hecho::solo(i),
    };
    let ahora = hash_del_plan(&acciones);
    if ahora != hash {
        return Hecho::solo(plan_dato::plan_distinto(NOMBRE, &ahora, &hash));
    }
    ejecutar(op, c, acciones, &conexion)
}

/// Lo que hace `init` con el plan ya calculado (`acciones` y la conexion con
/// la plataforma): el rechazo si alguna linea rechaza, `--simular` o la
/// aplicacion en orden, y la linea final.
fn ejecutar(
    op: Opciones,
    c: &Contexto<'_>,
    mut acciones: Vec<Accion>,
    conexion: &inventario::Conexion,
) -> Hecho {
    // El hash de lo que se pinta, antes de rechazar o aplicar (TASK-292);
    // con `--aplicar-puertas` no se pinta: `--plan` no la admite.
    let plan = (op.simular && !op.aplicar_puertas).then(|| hash_del_plan(&acciones));
    // Claves de las puertas para la linea final (`sin-aprobaciones=si`).
    let notas: Vec<(&'static str, String)> = acciones
        .iter()
        .find_map(|a| match &a.efecto {
            Efecto::AplicarPuertas { notas, .. } => Some(notas.clone()),
            _ => None,
        })
        .unwrap_or_default();
    let cuenta = |r: Resultado, acciones: &[Accion], cabeza: &[(&str, Valor)]| {
        let n = |d: Decision| acciones.iter().filter(|a| a.decision == d).count();
        let mut i = Informe::nuevo(NOMBRE, r);
        for (k, v) in cabeza {
            i.claves.push(((*k).to_owned(), v.clone()));
        }
        if op.simular {
            i = i.con("simular", "si");
        }
        let mut i = i
            .con("crea", n(Decision::Crea).to_string())
            .con("existe", n(Decision::Existe).to_string())
            .con("persona", n(Decision::Persona).to_string())
            .con("pendiente", n(Decision::Pendiente).to_string());
        if r.es_exito() {
            for (k, v) in &notas {
                i = i.con(k, v.clone());
            }
        }
        i
    };
    let texto = |s: &str| Valor::Texto(s.to_owned());
    if let Some(b) = acciones
        .iter()
        .find(|a| a.decision == Decision::Rechaza)
        .cloned()
    {
        // No se toca nada: lo que se habria creado queda pendiente.
        plan_dato::rechazar(&mut acciones);
        let motivo = b.motivo.clone().unwrap_or_default();
        let mut cabeza = vec![("motivo", texto(&motivo))];
        if let Some(o) = &b.orden {
            cabeza.push(("arreglo", texto(o)));
        }
        if !b.extra.faltan.is_empty() {
            cabeza.push(("faltan", Valor::Lista(b.extra.faltan.clone())));
        }
        cabeza.push(("ruta", texto(&b.ruta)));
        let diag = b.extra.diagnostico.clone().unwrap_or_else(|| {
            Mensaje::nuevo(&txt::BLOQUEADA)
                .con("ruta", b.ruta.clone())
                .con("motivo", motivo)
        });
        let informe = cuenta(Resultado::Rechazada, &acciones, &cabeza).diagnostico(diag);
        return Hecho { acciones, informe };
    }
    if !op.simular {
        // El informe de `aplicar-puertas`, si se lanzo.
        let mut puertas: Option<Informe> = None;
        // (ruta, error) del primer fallo; lo que venia detras no se aplica.
        let mut fallo = plan_dato::aplicar_en_orden(&mut acciones, |a| match &a.efecto {
            Efecto::AplicarPuertas { origenes, .. } => {
                let i = aplicar::puertas(conexion, origenes);
                let r = if i.resultado.es_exito() {
                    Ok(())
                } else {
                    Err(i.mensaje())
                };
                puertas = Some(i);
                r
            }
            e => aplicar::aplicar(e, c),
        });
        let mut cabeza = Vec::new();
        if let Some(i) = &puertas {
            // Cada linea `ruleset` dice lo que de verdad paso: creada,
            // existente (otro llego antes) o sin aplicar.
            let (aplicadas, existentes, a_medias, faltan) = (
                lista(i, "aplicadas"),
                lista(i, "existentes"),
                lista(i, "a-medias"),
                lista(i, "faltan"),
            );
            for a in acciones.iter_mut().filter(|a| a.clase == "ruleset") {
                if aplicadas.contains(&a.ruta) {
                    a.decision = Decision::Crea;
                    a.motivo = None;
                } else if existentes.contains(&a.ruta) && a.decision != Decision::Existe {
                    a.decision = Decision::Existe;
                    a.motivo = None;
                } else if faltan.contains(&a.ruta) {
                    // La que fallo dice si quedo escrita en parte; las de
                    // detras no se intentaron.
                    a.decision = Decision::Pendiente;
                    a.motivo = Some(
                        if a_medias.contains(&a.ruta) {
                            "a-medias"
                        } else if faltan.first() == Some(&a.ruta) {
                            "error"
                        } else {
                            "no-aplicada"
                        }
                        .to_owned(),
                    );
                }
            }
            if !i.resultado.es_exito() {
                cabeza.push(("aplicadas", Valor::Lista(aplicadas)));
                if !a_medias.is_empty() {
                    cabeza.push(("a-medias", Valor::Lista(a_medias)));
                }
                cabeza.push(("faltan", Valor::Lista(faltan.clone())));
                if let (Some(f), Some(primera)) = (fallo.as_mut(), faltan.first()) {
                    f.0.clone_from(primera);
                }
            }
        }
        if let Some((ruta, e)) = fallo {
            cabeza.insert(0, ("ruta", texto(&ruta)));
            let informe = cuenta(Resultado::Error, &acciones, &cabeza).diagnostico(
                Mensaje::nuevo(&txt::FALLO_AL_APLICAR)
                    .con("ruta", ruta)
                    .con_mensaje("error", e),
            );
            return Hecho { acciones, informe };
        }
    }
    let r = if acciones.iter().any(|a| a.decision == Decision::Crea) {
        Resultado::Ok
    } else {
        Resultado::SinCambios
    };
    let mut informe = cuenta(r, &acciones, &[]);
    if let Some(h) = plan {
        informe = informe.con("plan", h);
    }
    Hecho { acciones, informe }
}

/// La orden completa desde la linea de ordenes, en la carpeta actual y con
/// los tokens del proceso.
pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
    let op = match leer_opciones(args) {
        Ok(o) => o,
        Err(i) => return i.salida_en(json, idioma),
    };
    let dir = match crate::tablero::carpeta_actual(NOMBRE) {
        Ok(d) => d,
        Err(i) => return i.salida_en(json, idioma),
    };
    con_contexto(&dir, &Git::nuevo(), |c| init(op, c)).salida_en(json, idioma)
}

/// `init --plan <hash> --confirmar so` desde la linea de ordenes (TASK-292;
/// `lib.rs` quita `--json` y `--confirmar so`) en `dir`, con los tokens del
/// proceso: [`leer_plan_confirmado`] y [`init_confirmado`].
pub fn orden_confirmada(args: &[String], dir: &Path, g: &Git, conf: &Confirmacion<'_>) -> Hecho {
    match leer_plan_confirmado(args) {
        Ok(h) => con_contexto(dir, g, |c| init_confirmado(&h, c, conf)),
        Err(i) => Hecho::solo(i),
    }
}

/// `f` con el [`Contexto`] de la orden en `dir`: los tokens y la shell del
/// proceso.
fn con_contexto<T>(dir: &Path, git: &Git, f: impl FnOnce(&Contexto<'_>) -> T) -> T {
    let credenciales = || -> Box<dyn Credenciales> { crate::plataforma::de_entorno() };
    f(&Contexto {
        dir,
        git,
        credenciales: &credenciales,
        shell: Shell::del_proceso(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opciones() {
        let v = crate::prueba::cadenas;
        assert_eq!(leer_opciones(&v(&[])), Ok(Opciones::default()));
        assert_eq!(
            leer_opciones(&v(&["--simular"])),
            Ok(Opciones {
                simular: true,
                aplicar_puertas: false
            })
        );
        assert_eq!(
            leer_opciones(&v(&["--aplicar-puertas", "--simular"])),
            Ok(Opciones {
                simular: true,
                aplicar_puertas: true
            })
        );
        for args in [
            v(&["--simular", "--simular"]),
            v(&["--aplicar-puertas", "--aplicar-puertas"]),
            v(&["--dry-run"]),
            v(&["x"]),
        ] {
            let i = leer_opciones(&args).err();
            assert_eq!(
                i.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
                Some((Resultado::Uso, Some("argumentos"))),
                "{args:?}"
            );
        }
    }

    /// TASK-292 (D8): `init --confirmar so` solo admite `--plan <hash>`.
    #[test]
    fn leer_plan_confirmado_solo_admite_plan_y_hash() {
        let v = crate::prueba::cadenas;
        let h = "A".repeat(64);
        assert_eq!(
            leer_plan_confirmado(&v(&["--plan", &h])),
            Ok("a".repeat(64))
        );
        for args in [
            v(&[]),
            v(&["--simular"]),
            v(&["--plan"]),
            v(&["--plan", &h[..63]]),
            v(&["--plan", &h, "--simular"]),
            v(&["--aplicar-puertas", "--plan", &h]),
        ] {
            assert_eq!(
                leer_plan_confirmado(&args)
                    .err()
                    .map(|i| i.linea())
                    .as_deref(),
                Some("init uso motivo=confirmar-solo-plan"),
                "{args:?}"
            );
        }
    }

    #[test]
    fn linea_y_json_con_propuesta() {
        let mut a = Accion::nueva(
            "taskcodetwo-main",
            "ruleset",
            "taskcodetwo",
            Decision::Persona,
        )
        .motivo("aplicar-con-task-118")
        .orden(ORDEN_PUERTAS);
        assert_eq!(
            a.linea(),
            "accion ruta=taskcodetwo-main clase=ruleset dueno=taskcodetwo decision=persona motivo=aplicar-con-task-118 orden=tc2%20init%20--aplicar-puertas"
        );
        a.extra.propuesta = Some(serde_json::json!({"name": "taskcodetwo-main"}));
        let v: serde_json::Value = serde_json::from_str(&a.json()).unwrap_or_default();
        assert_eq!(v["accion"]["propuesta"]["name"], "taskcodetwo-main");
        assert_eq!(v["accion"]["orden"], ORDEN_PUERTAS);
    }
}
