//! `tc2 actualizar --simular` (F9-1, TASK-063a; ADR F1-12 decision 1, PL1):
//! el plan de migracion de un proyecto de la 0.16 a la 2.0 como dato.
//!
//! [`planificar`] lee el commit de `HEAD` (con un `ls-tree` y un `cat-file
//! --batch`, por [`Vista`]), el estado de la rama de estado y del marcador,
//! y el arbol (el puerto lanza `git` con `GIT_OPTIONAL_LOCKS=0`): no escribe
//! nada, ni el indice.
//! Devuelve las acciones en un orden fijo y su hash (sha256 de sus lineas
//! JSON): dos llamadas seguidas dan el mismo, y F9-2 aplicara solo el plan
//! que tenga ese hash.
//!
//! Bloques de esta parte: movimientos de tareas (cada `tareas/NN-estado/
//! TASK-NNN` a `TASK-NNN`, las archivadas a `descartada` con el motivo de
//! `## Descartada`), la config antes y despues, las precondiciones (tareas
//! en diseno, en curso o en revision; arbol sucio) y el estado real. Con
//! `formato: 2` el plan sale vacio. Los bloques de adopcion (uso de campos,
//! hecho a mano con `--inventario` y lo que nombra TaskCode sin clasificar)
//! estan en [`adopcion`] (TASK-063b). La conversion a formato 2 esta en
//! [`formato2`] (TASK-064a): cada tarea lleva el `hash` del `tarea.md` que
//! se escribira y `formato`, el de la config de la 2.0 que sale de la de la
//! 0.16 y de la que declara el proyecto con `--config` (`a-declarar` sin
//! ella). El legado de ficheros (TASK-212b) da una accion por fichero que
//! va a `legado/` de la rama de estado, con su `blob=` o su `hash=`. El
//! informe de `--informe --desde <sha>` (TASK-212c), que compara el origen
//! con lo escrito sin escribir nada, esta en [`informe`]. La recuperacion del
//! legado de las tareas de un proyecto ya migrado (`--simular --desde <sha>`
//! y `--plan <hash> --desde <sha>`, TASK-212d) esta en [`recuperar`].
//!
//! La orden la despacha `actualizar` sin `--cli` (`--cli` es la
//! autoactualizacion de F2-12, [`crate::actualizar_cli`]).

pub mod adopcion;
mod aplicar;
mod cadena;
mod cadena_aplicar;
mod criterio;
mod deshacer;
pub mod formato2;
pub mod historia;
mod informe;
pub mod legado;
mod marcador;
mod recuperar;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::Salida;
use crate::contrato::{Informe, LineaAccion, Resultado};
use crate::estado::{Estado, Fallo, Vista};
use crate::git::{self, Git, Subcomando};
use crate::i18n::Idioma;
use crate::i18n::catalogo::actualizar as txt;
use crate::presencia::{Confirmacion, Verbo};
use crate::tarea::{Documento, id_de_carpeta};

/// Nombre de la orden (la de [`crate::actualizar_cli`]).
pub const NOMBRE: &str = crate::actualizar_cli::NOMBRE;

/// Las carpetas de estado de la 0.16 y el estado de la 2.0 que dan
/// (ADR F1-12 decision 2; `05-archivadas` es `descartada`).
const CARPETAS: [(&str, &str); 6] = [
    ("00-planificadas", "planificada"),
    ("01-en-diseno", "en-diseno"),
    ("02-en-curso", "en-curso"),
    ("03-en-revision", "en-revision"),
    ("04-terminadas", "terminada"),
    ("05-archivadas", "descartada"),
];

/// Estados de la 0.16 con trabajo a medias: bloquean la migracion.
const A_MEDIAS: [&str; 3] = ["en-diseno", "en-curso", "en-revision"];

/// Ruta de la config.
const CONFIG: &str = crate::config::RUTA;

/// El marcador de una migracion a medias, bajo la carpeta comun de git.
const MARCADOR: &str = "actualizar/previo.json";

/// Clases de [`estado_real`]: fuera del hash del plan ([`Plan::hash`]).
const ESTADO_REAL: [&str; 2] = ["rama-de-estado", "marcador"];

/// Dueno de lo que se migra.
const DUENO: &str = "taskcode-0.16";

/// Una accion del plan: una linea `accion ...` (la forma de `init` y
/// `desinstalar`, [`LineaAccion`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accion {
    pub ruta: String,
    pub clase: &'static str,
    pub decision: &'static str,
    /// Claves opcionales, en orden.
    pub extra: Vec<(&'static str, String)>,
    /// Quien es dueno de lo que se toca: [`DUENO`] salvo en la cadena de
    /// formatos 2.x, que es del propio `tc2` (TASK-226).
    dueno: &'static str,
}

impl Accion {
    fn nueva(ruta: impl Into<String>, clase: &'static str, decision: &'static str) -> Self {
        Self {
            ruta: ruta.into(),
            clase,
            decision,
            extra: Vec::new(),
            dueno: DUENO,
        }
    }

    /// Una accion de la cadena de formatos: dueno `taskcodetwo`, no la 0.16.
    fn de_la_cadena(clase: &'static str, decision: &'static str) -> Self {
        Self {
            dueno: crate::huella::NOMBRE,
            ..Self::nueva(CONFIG, clase, decision)
        }
    }

    fn con(mut self, clave: &'static str, valor: impl Into<String>) -> Self {
        self.extra.push((clave, valor.into()));
        self
    }

    /// El valor de la clave opcional `clave`, si la lleva.
    pub fn valor(&self, clave: &str) -> Option<&str> {
        self.extra
            .iter()
            .find(|(k, _)| *k == clave)
            .map(|(_, v)| v.as_str())
    }

    /// La linea de la accion, en texto o en JSON.
    pub fn escribir(&self, json: bool) -> String {
        let extra: Vec<(&str, Option<&str>)> = self
            .extra
            .iter()
            .map(|(k, v)| (*k, Some(v.as_str())))
            .collect();
        let l = LineaAccion {
            ruta: &self.ruta,
            clase: self.clase,
            dueno: self.dueno,
            decision: self.decision,
            extra: &extra,
        };
        if json { l.json() } else { l.texto() }
    }
}

/// El plan y lo que resume la linea final.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub acciones: Vec<Accion>,
    /// `formato: 2`: nada que migrar.
    pub ya_migrado: bool,
    pub tareas: usize,
    pub descartadas: usize,
    /// Claves del frontmatter que van al legado de su tarea
    /// ([`legado::de_v1`]).
    pub claves_legado: usize,
    pub precondiciones: usize,
    /// Uso de los campos de las tareas de formato 1 (F1-9).
    pub uso: adopcion::Uso,
    /// Totales de lo hecho a mano; `None` sin inventario.
    pub hecho_a_mano: Option<adopcion::Totales>,
    /// Ficheros fuera de `tareas/` que nombran TaskCode, y de ellos los que
    /// no estan clasificados.
    pub nombran: usize,
    pub sin_clasificar: usize,
    /// El commit de `HEAD` que se planifico y la config de la 2.0 ya
    /// convertida (con `--config`): lo que aplica `--plan` sin volver a
    /// leerlo. Fuera del hash.
    pub base: Option<String>,
    pub config_2: Option<String>,
    /// Los bytes de cada fichero de `.git/taskcode/` que va al legado, por
    /// su ruta de origen: la misma lectura que dio el `hash=` de su accion,
    /// la que copia `historia::construir` (TASK-212b). Fuera del hash (el
    /// hash ya lleva el suyo).
    pub locales: BTreeMap<String, Vec<u8>>,
    /// El formato en el que queda el proyecto con este plan (`formato=` de
    /// la salida); 0 en un `Plan::default()` que no lo fija.
    pub formato: u8,
    /// El plan de la cadena de formatos 2.x, si el proyecto es de un formato
    /// anterior: lo que aplicara la parte b sin releer la config (TASK-227).
    /// Fuera del hash, como `config_2` (el hash ya lleva el de la config).
    pub cadena: Option<PlanCadena>,
}

/// El plan de la cadena de formatos 2.x ([`cadena`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanCadena {
    pub desde: u8,
    pub hasta: u8,
    /// Cuantos pasos componen la cadena.
    pub pasos: usize,
    /// La config ya convertida al formato `hasta`.
    pub config: String,
}

impl Plan {
    /// sha256 de las lineas JSON de las acciones: el plan canonico. Sin
    /// las del estado real ([`ESTADO_REAL`]): la migracion escribe el
    /// marcador y la rama de estado, y el plan que se reanuda tiene que dar
    /// el mismo hash (decision de Carlos en TASK-064b). `--simular` las
    /// sigue listando.
    pub fn hash(&self) -> String {
        let lineas: Vec<String> = self
            .acciones
            .iter()
            .filter(|a| !ESTADO_REAL.contains(&a.clase))
            .map(|a| a.escribir(true))
            .collect();
        crate::plan_dato::hash_de_lineas(&lineas)
    }
}

fn error_de(f: Fallo) -> Informe {
    let m = match f {
        Fallo::Error(m) | Fallo::Rechazada { diagnostico: m, .. } => m,
    };
    Informe::nuevo(NOMBRE, Resultado::Error)
        .con("motivo", "lectura")
        .diagnostico(m)
}

/// El motivo de una tarea archivada: el primer parrafo de su seccion
/// `## Descartada...` (ADR F1-12 decision 2); `None` si no lo hay.
fn motivo(doc: &Documento) -> Option<String> {
    let (Documento::Formato1(_, c) | Documento::Formato2(_, c)) = doc;
    let s = c
        .secciones
        .iter()
        .find(|s| s.titulo.starts_with("Descartada"))?;
    let parrafo: Vec<&str> = s
        .texto
        .lines()
        .skip(1)
        .skip_while(|l| l.trim().is_empty())
        .take_while(|l| !l.trim().is_empty())
        .map(str::trim)
        .collect();
    (!parrafo.is_empty()).then(|| parrafo.join(" "))
}

/// El `tarea.md` de formato 2 de una tarea de formato 1 ya leida, o el
/// motivo por el que bloquea si la 2.0 no lo lee (`sin-motivo`, una
/// archivada sin `## Descartada`; `no-convertible`, cualquier otro caso);
/// `None` si la tarea no es de formato 1. El hash del plan y la historia
/// (TASK-186) salen de aqui, asi que no pueden discrepar.
fn convertida(
    doc: &Documento,
    partes: &crate::tarea::yaml::Partes<'_>,
    estado: &str,
    motivo: Option<String>,
) -> Option<Result<String, &'static str>> {
    let Documento::Formato1(v1, _) = doc else {
        return None;
    };
    let sin_motivo = estado == "descartada" && motivo.is_none();
    let nuevo = formato2::tarea(v1, partes.cuerpo, estado, motivo);
    Some(if crate::tarea::leer(&nuevo).is_ok() {
        Ok(nuevo)
    } else if sin_motivo {
        Err("sin-motivo")
    } else {
        Err("no-convertible")
    })
}

/// [`convertida`] desde el texto de un `tarea.md` de la 0.16 en `estado`.
pub(crate) fn tarea_2(texto: &str, estado: &str) -> Option<Result<String, &'static str>> {
    let doc = crate::tarea::leer(texto).ok()?;
    let partes = crate::tarea::yaml::partir(texto).ok()?;
    let m = (estado == "descartada").then(|| motivo(&doc)).flatten();
    convertida(&doc, &partes, estado, m)
}

/// Una ruta `tareas/<carpeta de estado>/<carpeta de tarea>/<resto>` de la
/// 0.16, partida: el unico analizador de esas rutas (TASK-064c), que usan
/// [`tareas_016`] y las metricas de un repo de la 0.16
/// ([`crate::metricas::fuente::mapear`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ruta016<'a> {
    /// La carpeta de estado (`04-terminadas`).
    pub carpeta: &'a str,
    /// El estado de la 2.0 que da ([`CARPETAS`]).
    pub estado: &'static str,
    /// La carpeta de la tarea, tal cual (`TASK-001-slug`).
    pub tarea: &'a str,
    /// Su ID canonico ([`id_de_carpeta`]).
    pub id: String,
    /// Lo que va tras la carpeta de la tarea (`tarea.md`, `revision/x.md`).
    pub resto: &'a str,
}

/// [`Ruta016`] de `ruta`, o `None` si no es de una carpeta de tarea de una
/// carpeta de estado de la 0.16.
pub(crate) fn ruta_016(ruta: &str) -> Option<Ruta016<'_>> {
    let mut partes = ruta.strip_prefix("tareas/")?.splitn(3, '/');
    let (carpeta, tarea, resto) = (partes.next()?, partes.next()?, partes.next()?);
    let (_, estado) = CARPETAS.iter().find(|(c, _)| *c == carpeta)?;
    let id = id_de_carpeta(tarea)?;
    (!resto.is_empty()).then_some(Ruta016 {
        carpeta,
        estado,
        tarea,
        id,
        resto,
    })
}

/// Una tarea de la 0.16 de una vista: su `tarea.md`, el estado de su
/// carpeta, su ID canonico y su texto (`None` si no se pudo leer).
#[derive(Debug, Clone)]
pub(crate) struct Tarea016 {
    /// `tareas/<carpeta>/<tarea>/tarea.md`.
    pub ruta: String,
    /// `tareas/<carpeta>/<tarea>`, la ruta de la accion del plan.
    pub dir: String,
    pub estado: &'static str,
    pub id: String,
    pub texto: Option<String>,
}

/// Las tareas de las carpetas de la 0.16 de `vista`, en orden de ruta y
/// leidas en un solo proceso ([`Vista::leer_varios`]): la lectura que
/// comparten [`movimientos`] y el criterio de salida
/// ([`criterio::evaluar`], TASK-064c).
pub(crate) fn tareas_016(vista: &Vista<'_>) -> Result<Vec<Tarea016>, Informe> {
    let mut tareas: Vec<Tarea016> = vista
        .rutas()
        .iter()
        .filter_map(|ruta| {
            let r = ruta_016(ruta).filter(|r| r.resto == "tarea.md")?;
            Some(Tarea016 {
                ruta: ruta.clone(),
                dir: format!("tareas/{}/{}", r.carpeta, r.tarea),
                estado: r.estado,
                id: r.id,
                texto: None,
            })
        })
        .collect();
    let rutas: Vec<String> = tareas.iter().map(|t| t.ruta.clone()).collect();
    let textos = vista.leer_varios(&rutas).map_err(error_de)?;
    for (t, texto) in tareas.iter_mut().zip(textos) {
        t.texto = texto;
    }
    Ok(tareas)
}

/// El origen de `--desde <sha>`: el commit de la 0.16 del que salio una
/// migracion, leido de sus bytes. Lo comparten el informe (TASK-212c) y la
/// recuperacion del legado (TASK-212d).
pub(crate) struct Origen {
    pub principal: PathBuf,
    /// `desde` resuelto a su SHA.
    pub base: String,
    /// Sus tareas de la 0.16 ([`tareas_016`]).
    pub tareas: Vec<Tarea016>,
    /// Su `.taskcode/config.yml`, si lo tiene.
    pub texto_config: Option<String>,
}

/// [`Origen`] de `desde` en el repo de `dir`; si `desde` no es un commit,
/// `rechazada motivo=desde`. Solo lee. Que el origen sirva (tareas, config,
/// migracion) lo decide quien lo pide.
pub(crate) fn origen(g: &Git, dir: &Path, desde: &str) -> Result<Origen, Informe> {
    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
    let Some(base) = git::commit_de(g, &principal, NOMBRE, desde)? else {
        return Err(historia::rechazada(
            "desde",
            crate::i18n::Mensaje::nuevo(&txt::DESDE_NO_ES_COMMIT).con("desde", desde),
        ));
    };
    let vista =
        Vista::nueva(g, &principal, Some(base.clone())).map_err(|i| i.renombrado(NOMBRE))?;
    let tareas = tareas_016(&vista)?;
    let texto_config = texto_config(&vista)?;
    Ok(Origen {
        principal,
        base,
        tareas,
        texto_config,
    })
}

/// Un fichero local de [`Veredicto::locales`] (para construirlo en tests).
#[cfg(test)]
pub(crate) use informe::Local as LocalComparado;
pub(crate) use informe::Veredicto;

/// El informe sin perdida de `actualizar --informe --desde <desde>`
/// (TASK-212c, TASK-216) como dato, sin presentarlo: lo consume `desinstalar
/// --taskcode` (TASK-093a). `Err` con la misma linea que daria el informe
/// (`sin-origen`, `sin-migracion`, `desde`, `config-016` o un error).
pub(crate) fn sin_perdida(g: &Git, dir: &Path, desde: &str) -> Result<Veredicto, Informe> {
    informe::evaluar(g, dir, desde)
}

/// Los movimientos de las tareas de la vista: una accion por tarea, en
/// orden de carpeta e ID. Devuelve tambien las precondiciones (tareas a
/// medias) y los totales.
fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Informe> {
    let mut acciones = Vec::new();
    let mut vistos = std::collections::BTreeSet::new();
    for t in tareas_016(vista)? {
        let (estado, carpeta, id, texto) = (t.estado, t.dir, t.id, t.texto);
        // MEN-3 de la ronda 1: el mismo ID en dos carpetas chocaria en el
        // destino; el plan lo dice (F9-2 no podra aplicarlo asi).
        let repetido = !vistos.insert(id.clone());
        let doc = texto.as_deref().map(crate::tarea::leer);
        let partes = texto
            .as_deref()
            .and_then(|t| crate::tarea::yaml::partir(t).ok());
        let a_legado = match (&doc, &partes) {
            (Some(Ok(Documento::Formato1(v1, _))), Some(p)) => {
                plan.uso.sumar(&p.yaml());
                legado::de_v1(v1, estado).len()
            }
            _ => 0,
        };
        plan.claves_legado += a_legado;
        plan.tareas += 1;
        let decision = if estado == "descartada" {
            plan.descartadas += 1;
            "descartar"
        } else {
            "mover"
        };
        let mut a = Accion::nueva(carpeta.clone(), "tarea", decision)
            .con("a", id.clone())
            .con("estado", estado)
            .con("claves-legado", a_legado.to_string());
        let mut avisos = Vec::new();
        let m = match &doc {
            Some(Ok(d)) if estado == "descartada" => {
                let m = motivo(d);
                a = a.con("motivo", m.clone().unwrap_or_else(|| "a-pedir".to_owned()));
                m
            }
            Some(Ok(_)) => None,
            // Una tarea que no se lee se mueve igual; el plan lo dice.
            _ => {
                avisos.push("ilegible");
                None
            }
        };
        if repetido {
            avisos.push("id-repetido");
        }
        // Una sola clave `aviso` (MEN-6 de la ronda 2: dos claves iguales
        // en el JSON pierden una).
        if !avisos.is_empty() {
            a = a.con("aviso", avisos.join(","));
        }
        // El hash del `tarea.md` que se escribira, al final (TASK-064a): el
        // plan describe el contenido, no solo el movimiento. Solo si la 2.0
        // lo lee; si no, bloquea (IMP-1 de la ronda 1): una archivada sin
        // `## Descartada` no tiene motivo y el ADR dice «a pedir» (decision
        // de Carlos: la persona lo escribe en la 0.16 antes de aplicar).
        let mut bloquea = None;
        if let (Some(Ok(d)), Some(p)) = (&doc, &partes) {
            match convertida(d, p, estado, m) {
                Some(Ok(nuevo)) => {
                    a = a.con("hash", distribucion::sha256::hex(nuevo.as_bytes()));
                }
                Some(Err(motivo)) => bloquea = Some(motivo),
                None => {}
            }
        }
        acciones.push(a);
        if let Some(motivo) = bloquea {
            plan.precondiciones += 1;
            acciones.push(
                Accion::nueva(carpeta.clone(), "precondicion", "bloquea").con("motivo", motivo),
            );
        }
        // Dos tareas con el mismo ID chocarian en el destino: bloquea
        // (TASK-187b), ademas del aviso de la accion.
        if repetido {
            plan.precondiciones += 1;
            acciones.push(
                Accion::nueva(carpeta.clone(), "precondicion", "bloquea")
                    .con("motivo", "id-repetido")
                    .con("a", id.clone()),
            );
        }
        if A_MEDIAS.contains(&estado) {
            plan.precondiciones += 1;
            acciones.push(
                Accion::nueva(carpeta, "precondicion", "bloquea")
                    .con("motivo", "tarea-a-medias")
                    .con("estado", estado),
            );
        }
    }
    Ok(acciones)
}

/// La config antes y despues: una accion por clave de la 0.16 (renombrar,
/// conservar o legado, [`legado::destino`]; la que no tiene fila, con
/// `motivo=no-inventariado`) y la de `formato: 2`, con el hash de la config
/// que se escribira (`convertida`) o `a-declarar` si el proyecto no ha dado
/// la suya (`--config`, TASK-064a).
fn config(plana: &[(String, serde_json::Value)], convertida: Option<&str>) -> Vec<Accion> {
    let mut v: Vec<Accion> = plana
        .iter()
        .map(|(k, _)| {
            let ruta = format!("{CONFIG}#{k}");
            match legado::destino(k) {
                legado::Destino::Renombrar(a) => {
                    Accion::nueva(ruta, "config", "renombrar").con("a", a.join("."))
                }
                legado::Destino::Conservar => Accion::nueva(ruta, "config", "conservar"),
                legado::Destino::Legado { inventariada: true } => {
                    Accion::nueva(ruta, "config", "legado")
                }
                legado::Destino::Legado {
                    inventariada: false,
                } => Accion::nueva(ruta, "config", "legado").con("motivo", legado::NO_INVENTARIADO),
            }
        })
        .collect();
    let ruta = format!("{CONFIG}#formato");
    v.push(match convertida {
        Some(c) => Accion::nueva(ruta, "config", "anadir")
            .con("valor", "2")
            .con("hash", distribucion::sha256::hex(c.as_bytes())),
        None => Accion::nueva(ruta, "config", "a-declarar").con("valor", "2"),
    });
    v
}

/// Un fichero de `.git/taskcode/` leido del disco: su ruta
/// (`.git/taskcode/<rel>`, con `/`), sus bytes y si todo su nombre es UTF-8.
struct Local {
    ruta: String,
    bytes: Vec<u8>,
    utf8: bool,
}

/// Un error de E/S en `ruta`: para la orden, nunca es «0 ficheros».
fn error_de_io(ruta: &Path, e: &std::io::Error) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(git::rama::error_de_fichero(ruta, e))
}

/// Una entrada de `.git/taskcode/` sin leer: su ruta (`.git/taskcode/<rel>`,
/// con `/`), donde esta y si todo su nombre es UTF-8.
pub(crate) struct EntradaLocal {
    pub ruta: String,
    pub path: PathBuf,
    pub utf8: bool,
}

/// Los ficheros y las carpetas de `.git/taskcode/`, en ese orden.
pub(crate) type Recorrido = (Vec<EntradaLocal>, Vec<EntradaLocal>);

/// Lo que hay en `.git/taskcode/` de la carpeta comun `comun`: los ficheros,
/// en orden de ruta, y las carpetas (la raiz incluida), de la mas honda a la
/// menos; `None` si la carpeta no existe. El unico recorrido: lo usan el
/// legado (TASK-212b) y `desinstalar --taskcode` (TASK-093a).
pub(crate) fn recorrer_git_taskcode(comun: &Path) -> Result<Option<Recorrido>, Informe> {
    let raiz = comun.join(legado::GIT_TASKCODE.trim_start_matches(".git/"));
    match std::fs::symlink_metadata(&raiz) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(error_de_io(&raiz, &e)),
        Ok(_) => {}
    }
    let (mut ficheros, mut carpetas) = (Vec::new(), Vec::new());
    let mut pila = vec![(raiz, legado::GIT_TASKCODE.to_owned(), true)];
    while let Some((dir, rel, utf8)) = pila.pop() {
        for e in std::fs::read_dir(&dir).map_err(|e| error_de_io(&dir, &e))? {
            let e = e.map_err(|e| error_de_io(&dir, &e))?;
            let (p, nombre) = (e.path(), e.file_name());
            let ruta = format!("{rel}/{}", nombre.to_string_lossy());
            let utf8 = utf8 && nombre.to_str().is_some();
            if e.file_type().map_err(|e| error_de_io(&p, &e))?.is_dir() {
                pila.push((p, ruta, utf8));
            } else {
                ficheros.push(EntradaLocal {
                    ruta,
                    path: p,
                    utf8,
                });
            }
        }
        carpetas.push(EntradaLocal {
            ruta: rel,
            path: dir,
            utf8,
        });
    }
    ficheros.sort_by(|a, b| a.ruta.cmp(&b.ruta));
    // Las de dentro detras de su carpeta en orden de ruta: al reves, antes.
    carpetas.sort_by(|a, b| b.ruta.cmp(&a.ruta));
    Ok(Some((ficheros, carpetas)))
}

/// Los ficheros de `.git/taskcode/` de la carpeta comun `comun`, en orden de
/// ruta, leidos una vez; `None` si la carpeta no existe (TASK-212b).
fn leer_git_taskcode(comun: &Path) -> Result<Option<Vec<Local>>, Informe> {
    let Some((ficheros, _)) = recorrer_git_taskcode(comun)? else {
        return Ok(None);
    };
    let mut v = Vec::new();
    // Solo se lee lo que va al legado: un fichero que no va (`cadena.lock`,
    // fila 77) y desaparece no rompe la orden.
    for e in ficheros
        .into_iter()
        .filter(|e| legado::al_legado(&e.ruta).is_some())
    {
        match std::fs::read(&e.path) {
            Ok(bytes) => v.push(Local {
                ruta: e.ruta,
                bytes,
                utf8: e.utf8,
            }),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(error_de_io(&e.path, &err)),
        }
    }
    Ok(Some(v))
}

/// El legado de ficheros (TASK-212b; ADR F1-12, adenda TASK-211): una accion
/// por fichero que va al legado ([`legado::al_legado`]), con `a=` su
/// destino en la rama de estado y su hash: `blob=`, el objeto de `base` (lo
/// versionado se copia sin leerlo), o `hash=`, el sha256 de los bytes de
/// `.git/taskcode/` (que guarda `plan.locales`); con la regla por defecto,
/// `motivo=no-inventariado`. Sin `.git/taskcode/`, una linea `ausente`.
/// Bloquean antes de escribir nada (decisiones de Carlos): un fichero con
/// un token ([`legado::tiene_token`]; el plan no lo muestra) y un destino que
/// la rama de estado no admite (`ruta-invalida`).
fn legado_de_ficheros(
    base: &[git::estado::Entrada],
    textos: &BTreeMap<String, String>,
    locales: Option<Vec<Local>>,
    plan: &mut Plan,
) -> Vec<Accion> {
    /// La accion `a` del fichero que va a `al` y, detras, sus precondiciones.
    fn anadir(
        acciones: &mut Vec<Accion>,
        plan: &mut Plan,
        a: Accion,
        al: &legado::AlLegado,
        valida: bool,
        token: bool,
    ) {
        let ruta = a.ruta.clone();
        acciones.push(if al.inventariado {
            a
        } else {
            a.con("motivo", legado::NO_INVENTARIADO)
        });
        let valida = valida && git::estado::ruta_valida(&al.destino);
        for (motivo, si) in [("ruta-invalida", !valida), ("token", token)] {
            if si {
                plan.precondiciones += 1;
                acciones.push(
                    Accion::nueva(ruta.clone(), "precondicion", "bloquea").con("motivo", motivo),
                );
            }
        }
    }
    let mut acciones = Vec::new();
    for e in base {
        let Some(al) = legado::al_legado(&e.ruta) else {
            continue;
        };
        let token = textos
            .get(&e.ruta)
            .is_some_and(|t| legado::tiene_token(t.as_bytes()));
        let a = Accion::nueva(e.ruta.clone(), "legado", "legado")
            .con("a", al.destino.clone())
            .con("blob", e.sha.clone());
        anadir(&mut acciones, plan, a, &al, true, token);
    }
    let Some(locales) = locales else {
        acciones.push(Accion::nueva(legado::GIT_TASKCODE, "legado", "ausente"));
        return acciones;
    };
    for l in locales {
        let Some(al) = legado::al_legado(&l.ruta) else {
            continue;
        };
        let a = Accion::nueva(l.ruta.clone(), "legado", "legado")
            .con("a", al.destino.clone())
            .con("hash", distribucion::sha256::hex(&l.bytes))
            .con("bytes", l.bytes.len().to_string());
        let token = legado::tiene_token(&l.bytes);
        anadir(&mut acciones, plan, a, &al, l.utf8, token);
        plan.locales.insert(l.ruta, l.bytes);
    }
    acciones
}

/// La rama de estado y el marcador de una migracion a medias.
fn estado_real(g: &Git, dir: &Path) -> Result<Vec<Accion>, Informe> {
    let rama = crate::huella::RAMA_ESTADO;
    let existe = git::commit_de(g, dir, NOMBRE, &format!("refs/heads/{rama}"))?.is_some();
    let comun = git::exigir(g, dir, NOMBRE, Subcomando::RevParse, &["--git-common-dir"])?;
    let marcador = marcador::ruta(&dir.join(comun.trim()));
    Ok(vec![
        Accion::nueva(
            rama,
            ESTADO_REAL[0],
            if existe { "reutilizar" } else { "crear" },
        ),
        Accion::nueva(
            format!(".git/{}/{MARCADOR}", crate::huella::CARPETA_COMUN),
            ESTADO_REAL[1],
            if marcador.exists() {
                "presente"
            } else {
                "ausente"
            },
        ),
    ])
}

/// El arbol sucio, sin tocar el indice (el puerto ya lanza `git` con
/// `GIT_OPTIONAL_LOCKS=0`, F1-4).
fn arbol_sucio(g: &Git, dir: &Path) -> Result<usize, Informe> {
    let s = git::exigir(g, dir, NOMBRE, Subcomando::Status, &["--porcelain"])?;
    Ok(s.lines().filter(|l| !l.trim().is_empty()).count())
}

/// Los ficheros ignorados o no versionados dentro de `tareas/`, con su
/// motivo (`ignorado`, `no-versionado`): la migracion mueve solo lo
/// versionado y los dejaria atras (TASK-187b, decision de Carlos). Con
/// pathspec, para no listar los ignorados de todo el repo (`target/`).
fn sueltos_en_tareas(g: &Git, dir: &Path) -> Result<Vec<(String, &'static str)>, Informe> {
    let s = git::exigir(
        g,
        dir,
        NOMBRE,
        Subcomando::Status,
        &[
            "--porcelain",
            "-z",
            "--ignored=matching",
            "--untracked-files=all",
            "--",
            "tareas",
        ],
    )?;
    Ok(s.split('\0')
        .filter_map(|e| {
            if let Some(r) = e.strip_prefix("?? ") {
                Some((r.to_owned(), "no-versionado"))
            } else {
                e.strip_prefix("!! ").map(|r| (r.to_owned(), "ignorado"))
            }
        })
        .collect())
}

/// Un fichero declarado que no vale: `error motivo=<motivo>` con `texto`
/// y el error (MEN-3 de rust-wasm y MEN-2 de code-quality, ronda 1).
fn declarado_invalido(
    motivo: &str,
    texto: &'static crate::i18n::Texto,
    error: crate::i18n::Mensaje,
) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Error)
        .con("motivo", motivo)
        .diagnostico(crate::i18n::Mensaje::nuevo(texto).con_mensaje("error", error))
}

/// La config declarada que no vale: `error motivo=config`.
fn config_invalida(error: crate::i18n::Mensaje) -> Informe {
    declarado_invalido("config", &txt::CONFIG_INVALIDA, error)
}

/// La config de la 0.16 que la 0.16 rechaza: `rechazada motivo=config-016`
/// (la del plan y la del origen de `--informe`, TASK-212c).
fn config_016(error: crate::i18n::Mensaje) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Rechazada)
        .con("motivo", "config-016")
        .diagnostico(crate::i18n::Mensaje::nuevo(&txt::CONFIG_016).con_mensaje("error", error))
}

/// Un inventario que no vale: `error motivo=inventario`.
fn inventario_invalido(error: crate::i18n::Mensaje) -> Informe {
    declarado_invalido("inventario", &txt::INVENTARIO_INVALIDO, error)
}

/// Los ficheros de la vista fuera de `tareas/` con su texto, leidos de una
/// vez: los que leen la adopcion y el legado (TASK-212b).
fn textos_fuera_de_tareas(vista: &Vista<'_>) -> Result<BTreeMap<String, String>, Informe> {
    let rutas: Vec<String> = vista
        .rutas()
        .into_iter()
        .filter(|r| r != "tareas" && !r.starts_with("tareas/"))
        .collect();
    let leidos = vista.leer_varios(&rutas).map_err(error_de)?;
    Ok(rutas
        .into_iter()
        .zip(leidos)
        .filter_map(|(r, t)| t.map(|t| (r, t)))
        .collect())
}

/// Los bloques de adopcion (TASK-063b): uso, hecho a mano y lo que nombra
/// TaskCode sin clasificar, sobre `textos` ([`textos_fuera_de_tareas`]).
/// Lo que va al legado ya esta clasificado por el catalogo (TASK-212b).
fn adopcion(
    textos: &BTreeMap<String, String>,
    inventario: Option<&[adopcion::Practica]>,
    plan: &mut Plan,
) -> Result<Vec<Accion>, Informe> {
    let mut acciones = plan.uso.acciones();
    let mut clasificados: BTreeSet<&str> = BTreeSet::from([CONFIG]);
    clasificados.extend(
        textos
            .keys()
            .filter(|r| legado::al_legado(r).is_some())
            .map(String::as_str),
    );
    match inventario {
        Some(inv) => {
            let (a, t) = adopcion::hecho_a_mano(inv, textos).map_err(inventario_invalido)?;
            acciones.extend(a);
            plan.hecho_a_mano = Some(t);
            clasificados.extend(inv.iter().map(|p| p.fichero.as_str()));
        }
        None => acciones.push(Accion::nueva("-", "hecho-a-mano", "sin-inventario")),
    }
    let (nombran, sin) = adopcion::sin_clasificar(textos, &clasificados);
    plan.nombran = nombran;
    plan.sin_clasificar = sin.len();
    acciones.extend(sin);
    Ok(acciones)
}

/// El texto de la config de `vista`, si la tiene: la que lee el plan y el
/// origen de `--informe` (TASK-212c).
fn texto_config(vista: &Vista<'_>) -> Result<Option<String>, Informe> {
    Ok(vista
        .leer_varios(&[CONFIG.to_owned()])
        .map_err(error_de)?
        .into_iter()
        .next()
        .flatten())
}

/// El plan de migracion del repo de `dir`, sin escribir nada. Con
/// `inventario`, el bloque «hecho a mano» (F1-11).
pub fn planificar(
    g: &Git,
    dir: &Path,
    inventario: Option<&[adopcion::Practica]>,
    declarada: Option<&str>,
) -> Result<Plan, Informe> {
    planificar_con(g, dir, inventario, declarada, &cadena::REAL)
}

/// [`planificar`] con la cadena de formatos que se le inyecta (la real, o la
/// de prueba).
fn planificar_con(
    g: &Git,
    dir: &Path,
    inventario: Option<&[adopcion::Practica]>,
    declarada: Option<&str>,
    cadena: &cadena::Cadena<'_>,
) -> Result<Plan, Informe> {
    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
    let Some(c) = git::commit_de(g, &principal, NOMBRE, "HEAD")? else {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "sin-commit"));
    };
    planificar_sobre(g, &principal, c, true, inventario, declarada, cadena)
}

/// El plan sobre el commit `c` del repo `principal`. Con `comprobar_arbol`,
/// las precondiciones del arbol de trabajo (sucio, sueltos en `tareas/`,
/// HEAD desacoplado); sin el, al reanudar con HEAD ya en
/// `actualizar/formato-2` (TASK-187e): ese arbol ya es el de la migracion,
/// no el de la base, y un plan que se aplico las tenia a cero, asi que el
/// hash es el mismo. Una config 2.x de un formato anterior al de `cadena`
/// se planifica con sus pasos ([`planificar_cadena`], TASK-226).
fn planificar_sobre(
    g: &Git,
    principal: &Path,
    c: String,
    comprobar_arbol: bool,
    inventario: Option<&[adopcion::Practica]>,
    declarada: Option<&str>,
    cadena: &cadena::Cadena<'_>,
) -> Result<Plan, Informe> {
    let vista = Vista::nueva(g, principal, Some(c.clone())).map_err(|i| i.renombrado(NOMBRE))?;
    let texto_config = texto_config(&vista)?;
    let mut plan = Plan {
        base: Some(c.clone()),
        formato: crate::config::FORMATO_ACTUAL,
        ..Plan::default()
    };
    // El numero de `formato` decide antes que la validacion del esquema, que
    // es la del binario: una 2.x anterior va por la cadena; la que ya esta en
    // el formato de una cadena que no es la real (la de prueba) no tiene
    // esquema que `leer` conozca.
    let formato = formato_del_texto(texto_config.as_deref());
    match (formato, texto_config.as_deref()) {
        (Some(n), Some(texto)) if cadena.anterior(n) => {
            return planificar_cadena(g, principal, comprobar_arbol, cadena, n, texto, plan);
        }
        (Some(n), _) if n == cadena.actual && cadena.actual != crate::config::FORMATO_ACTUAL => {
            plan.ya_migrado = true;
            plan.formato = n;
            return Ok(plan);
        }
        _ => {}
    }
    // IMP-1 de la ronda 1: solo una config sin `---` o sin `formato: 2` es de
    // la 0.16; una de la 2.0 invalida, de un formato mas nuevo o con YAML roto
    // no se migra (el plan la pisaria).
    match texto_config.as_deref().map(crate::config::leer) {
        Some(Ok(_)) => {
            plan.ya_migrado = true;
            return Ok(plan);
        }
        Some(Err(e)) if e.motivo != crate::config::Motivo::Formato => {
            let mut i = Informe::nuevo(NOMBRE, Resultado::Rechazada)
                // El motivo de `config` tal cual, como las demas ordenes
                // (MEN-7 de la ronda 2).
                .con("motivo", e.motivo.nombre());
            if let Some(err) = e.errores.into_iter().next() {
                i = i.diagnostico(err.mensaje);
            }
            return Err(i);
        }
        _ => {}
    }
    // La 0.16 rechaza su config si una linea no vale (TASK-064b): migrarla
    // tal cual inventaria claves que la 0.16 nunca leyo.
    let plana =
        formato2::plana_016(texto_config.as_deref().unwrap_or_default()).map_err(config_016)?;
    let convertida = declarada
        .map(|d| formato2::config(texto_config.as_deref().unwrap_or_default(), d))
        .transpose()
        .map_err(config_invalida)?;
    let mut acciones = movimientos(&vista, &mut plan)?;
    acciones.extend(config(&plana, convertida.as_deref()));
    plan.config_2 = convertida;
    let textos = textos_fuera_de_tareas(&vista)?;
    let base = git::estado::entradas_de_arbol(g, principal, NOMBRE, &c)?;
    let locales = leer_git_taskcode(&git::estado::dir_comun(g, principal, NOMBRE)?)?;
    acciones.extend(legado_de_ficheros(&base, &textos, locales, &mut plan));
    if comprobar_arbol {
        precondiciones_del_arbol(g, principal, &mut plan, &mut acciones)?;
    }
    acciones.extend(estado_real(g, principal)?);
    acciones.extend(adopcion(&textos, inventario, &mut plan)?);
    plan.acciones = acciones;
    Ok(plan)
}

/// El numero de `formato` del texto de la config, si lo tiene y se lee.
fn formato_del_texto(texto: Option<&str>) -> Option<u8> {
    texto.and_then(|t| crate::config::formato_de(t).ok())
}

/// Si la config de `HEAD` es de un formato 2.x anterior al de `cadena`: el
/// plan de `--plan` es entonces de cadena ([`cadena_aplicar`]) y no de la
/// migracion de la 0.16.
fn es_de_cadena(g: &Git, principal: &Path, cadena: &cadena::Cadena<'_>) -> Result<bool, Informe> {
    let Some(c) = git::commit_de(g, principal, NOMBRE, "HEAD")? else {
        return Ok(false);
    };
    let vista = Vista::nueva(g, principal, Some(c)).map_err(|i| i.renombrado(NOMBRE))?;
    let texto = texto_config(&vista)?;
    Ok(formato_del_texto(texto.as_deref()).is_some_and(|n| cadena.anterior(n)))
}

/// El plan de la cadena de formatos 2.x: una accion `paso-formato` por paso,
/// la `config-formato` final con el hash de la config resultante (dentro del
/// hash del plan, como el `hash=` por tarea de la ruta 0.16) y las
/// precondiciones del arbol. No escribe nada. Un hueco es
/// `rechazada motivo=salto-no-soportado` y un paso que falla,
/// `rechazada motivo=paso-fallido`, ambos sin acciones.
fn planificar_cadena(
    g: &Git,
    principal: &Path,
    comprobar_arbol: bool,
    cadena: &cadena::Cadena<'_>,
    desde: u8,
    texto: &str,
    mut plan: Plan,
) -> Result<Plan, Informe> {
    let pasos = cadena
        .ruta(desde)
        .map_err(|e| rechazo_de_cadena(&e, desde, cadena.actual))?;
    let nueva = cadena
        .convertir(desde, texto)
        .map_err(|e| rechazo_de_cadena(&e, desde, cadena.actual))?;
    let mut acciones: Vec<Accion> = pasos
        .iter()
        .map(|p| {
            Accion::de_la_cadena("paso-formato", "aplicar")
                .con("desde", p.desde.to_string())
                .con("hasta", p.hasta.to_string())
        })
        .collect();
    acciones.push(
        Accion::de_la_cadena("config-formato", "escribir")
            .con("formato", cadena.actual.to_string())
            .con("hash", distribucion::sha256::hex(nueva.as_bytes())),
    );
    if comprobar_arbol {
        precondiciones_del_arbol(g, principal, &mut plan, &mut acciones)?;
    }
    plan.formato = cadena.actual;
    plan.cadena = Some(PlanCadena {
        desde,
        hasta: cadena.actual,
        pasos: pasos.len(),
        config: nueva,
    });
    plan.acciones = acciones;
    Ok(plan)
}

/// El rechazo de la cadena `e` de un proyecto en el formato `desde`.
fn rechazo_de_cadena(e: &cadena::ErrorCadena, desde: u8, actual: u8) -> Informe {
    use cadena::ErrorCadena as E;
    let rechazada = || Informe::nuevo(NOMBRE, Resultado::Rechazada);
    match e {
        // H3 de la revision de TASK-226: una tabla mal formada es un error
        // del propio tc2, no un salto que falte.
        E::Mal { desde: falta } => rechazada()
            .con("motivo", "tabla-mal-formada")
            .con("desde", desde.to_string())
            .con("falta", falta.to_string())
            .diagnostico(
                crate::i18n::Mensaje::nuevo(&txt::TABLA_MAL_FORMADA)
                    .con("falta", falta.to_string()),
            ),
        E::Hueco { falta } => rechazada()
            .con("motivo", "salto-no-soportado")
            .con("desde", desde.to_string())
            .con("falta", falta.to_string())
            .diagnostico(
                crate::i18n::Mensaje::nuevo(&txt::SALTO_NO_SOPORTADO)
                    .con("falta", falta.to_string())
                    .con("desde", desde.to_string())
                    .con("actual", actual.to_string()),
            ),
        E::Paso {
            desde: paso,
            mensaje,
        } => rechazada()
            .con("motivo", "paso-fallido")
            .con("desde", paso.to_string())
            .diagnostico(
                crate::i18n::Mensaje::nuevo(&txt::PASO_FALLIDO)
                    .con("desde", paso.to_string())
                    .con_mensaje("error", mensaje.clone()),
            ),
        E::Config(i) => {
            let r = rechazada().con("motivo", "config-invalida");
            match i.errores.first() {
                Some(err) => r.diagnostico(err.mensaje.clone()),
                None => r,
            }
        }
    }
}

/// Las precondiciones del arbol de trabajo de `principal`.
fn precondiciones_del_arbol(
    g: &Git,
    principal: &Path,
    plan: &mut Plan,
    acciones: &mut Vec<Accion>,
) -> Result<(), Informe> {
    let sucio = arbol_sucio(g, principal)?;
    if sucio > 0 {
        plan.precondiciones += 1;
        acciones.push(
            Accion::nueva(".", "precondicion", "bloquea")
                .con("motivo", "arbol-sucio")
                .con("ficheros", sucio.to_string()),
        );
    }
    for (ruta, motivo) in sueltos_en_tareas(g, principal)? {
        plan.precondiciones += 1;
        acciones.push(Accion::nueva(ruta, "precondicion", "bloquea").con("motivo", motivo));
    }
    // Sin rama no hay a donde volver si la migracion falla.
    if git::rama_actual(g, principal, NOMBRE)?.is_none() {
        plan.precondiciones += 1;
        acciones.push(
            Accion::nueva("HEAD", "precondicion", "bloquea").con("motivo", "head-desacoplado"),
        );
    }
    Ok(())
}

/// Lo que pide la orden: simular, validar el plan de un hash, deshacer
/// la migracion ya mergeada (TASK-200) o el informe de lo que conserva
/// (TASK-212c).
enum Modo {
    Simular,
    Plan(String),
    Deshacer,
    Informe,
}

/// El modo, las rutas de `--inventario` y `--config` y el commit de
/// `--desde` (el de la 0.16 de la migracion; decision de Carlos en
/// TASK-212c: en `Opciones` y no en el modo, porque TASK-212d lo usa tambien
/// con `--plan`).
#[derive(Default)]
struct Opciones {
    modo: Option<Modo>,
    inventario: Option<PathBuf>,
    config: Option<PathBuf>,
    desde: Option<String>,
}

/// Si `h` tiene la forma de un hash de plan: sha256 en hexadecimal (el de
/// `actualizar` y, desde TASK-292, el de `init`).
pub(crate) fn es_hash(h: &str) -> bool {
    h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Lee `--simular`, `--plan <hash>`, `--deshacer` o `--informe` (uno de los
/// cuatro), y `--inventario <ruta>`, `--config <ruta>` y `--desde <sha>`, en
/// cualquier orden y cada una una vez (sin `--json`). `--deshacer` va solo:
/// no planifica, asi que `--inventario` y `--config` no le dicen nada
/// (TASK-200). `--informe` exige `--desde` y tampoco planifica (TASK-212c).
/// `--desde` con `--simular` o `--plan` es la recuperacion del legado
/// (TASK-212d), sin `--inventario` ni `--config`; con `--deshacer`, nunca.
fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
    // La ayuda completa de la migracion solo sale a quien pide algo de ella;
    // a los demas se les da la publica (TASK-218).
    let de_migracion = args.iter().any(|a| {
        matches!(
            a.as_str(),
            "--simular" | "--plan" | "--deshacer" | "--informe" | "--desde"
        )
    });
    let uso = || {
        Informe::nuevo(NOMBRE, Resultado::Uso)
            .con(
                "motivo",
                if args.is_empty() {
                    "sin-simular"
                } else {
                    "argumentos"
                },
            )
            .diagnostico(if de_migracion {
                &txt::MIGRACION_USO_ACTUALIZAR
            } else {
                &txt::USO_ACTUALIZAR
            })
    };
    let mut o = Opciones::default();
    let mut resto = args.iter();
    while let Some(a) = resto.next() {
        let hueco = match a.as_str() {
            "--simular" if o.modo.is_none() => {
                o.modo = Some(Modo::Simular);
                continue;
            }
            "--deshacer" if o.modo.is_none() => {
                o.modo = Some(Modo::Deshacer);
                continue;
            }
            "--informe" if o.modo.is_none() => {
                o.modo = Some(Modo::Informe);
                continue;
            }
            "--desde" if o.desde.is_none() => match resto.next() {
                Some(d) if !d.is_empty() && !d.starts_with('-') => {
                    o.desde = Some(d.clone());
                    continue;
                }
                _ => return Err(uso()),
            },
            "--plan" if o.modo.is_none() => match resto.next() {
                Some(h) if es_hash(h) => {
                    o.modo = Some(Modo::Plan(h.to_ascii_lowercase()));
                    continue;
                }
                _ => return Err(uso()),
            },
            "--inventario" => &mut o.inventario,
            "--config" => &mut o.config,
            _ => return Err(uso()),
        };
        match (hueco.is_none(), resto.next()) {
            (true, Some(r)) => *hueco = Some(PathBuf::from(r)),
            _ => return Err(uso()),
        }
    }
    let planifica = o.inventario.is_some() || o.config.is_some();
    match o.modo {
        None => Err(uso()),
        Some(Modo::Deshacer) if planifica || o.desde.is_some() => Err(uso()),
        Some(Modo::Informe) if planifica || o.desde.is_none() => Err(uso()),
        // `--simular`/`--plan` con `--desde` es la recuperacion del legado
        // (TASK-212d): no planifica la migracion.
        Some(_) if o.desde.is_some() && planifica => Err(uso()),
        Some(_) => Ok(o),
    }
}

/// El texto del fichero `r` (relativo a `dir`) o el error con `ilegible`.
fn leer_fichero(dir: &Path, r: &Path) -> Result<String, crate::i18n::Mensaje> {
    std::fs::read_to_string(dir.join(r)).map_err(|e| {
        crate::i18n::Mensaje::nuevo(&txt::FICHERO_ILEGIBLE)
            .con("ruta", r.display().to_string())
            .con("error", e.to_string())
    })
}

/// La orden `actualizar --simular`, `actualizar --plan <hash>` o
/// `actualizar --deshacer` en `dir`. `--deshacer` no pasa por
/// [`preparar_aplicacion`] ni por [`planificar`]: lo lleva entero
/// [`deshacer::orden`].
pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -> Salida {
    orden_con(args, g, dir, json, idioma, &cadena::REAL)
}

/// [`orden`] con la cadena de formatos 2.x inyectada: las pruebas y la
/// parte b (TASK-227) usan la sintetica.
fn orden_con(
    args: &[String],
    g: &Git,
    dir: &Path,
    json: bool,
    idioma: Idioma,
    cadena: &cadena::Cadena<'_>,
) -> Salida {
    let o = match leer_opciones(args) {
        Ok(o) => o,
        Err(i) => return i.salida_en(json, idioma),
    };
    if matches!(o.modo, Some(Modo::Deshacer)) {
        return deshacer::orden(g, dir).salida_en(json, idioma);
    }
    // Ni `preparar_aplicacion` (cerrojo, marcador) ni `planificar`: el
    // informe solo lee y la recuperacion escribe por la transaccion, que es
    // la unica que toma el cerrojo (TASK-212d).
    match (&o.modo, &o.desde) {
        (Some(Modo::Informe), Some(desde)) => {
            return informe::orden(g, dir, desde).salida_en(json, idioma);
        }
        (Some(Modo::Simular), Some(desde)) => {
            return recuperar::orden(g, dir, desde, None, json, idioma);
        }
        (Some(Modo::Plan(h)), Some(desde)) => {
            return recuperar::orden(g, dir, desde, Some(h), json, idioma);
        }
        _ => {}
    }
    let (modo, plan, aplicacion) = match planificar_orden(g, dir, o, cadena) {
        Ok(r) => r,
        Err(i) => return i.salida_en(json, idioma),
    };
    if let (Some(Modo::Plan(esperado)), Some(a)) = (modo, &aplicacion) {
        return orden_plan(g, a, &plan, &esperado, json, idioma);
    }
    simulado(&plan, json, idioma)
}

/// El modo, el plan y, con `--plan`, la [`Aplicacion`] preparada, de las
/// opciones `o` de `--simular` o `--plan`.
fn planificar_orden(
    g: &Git,
    dir: &Path,
    o: Opciones,
    cadena: &cadena::Cadena<'_>,
) -> Result<(Option<Modo>, Plan, Option<Aplicacion>), Informe> {
    let aplicacion = match o.modo {
        Some(Modo::Plan(_)) => Some(preparar_aplicacion(g, dir, cadena)?),
        _ => None,
    };
    let plan = plan_de(g, dir, &o, aplicacion.as_ref(), cadena)?;
    Ok((o.modo, plan, aplicacion))
}

/// El plan de las opciones `o` (`--inventario`, `--config`), sin tomar el
/// cerrojo: con una `aplicacion` que reanuda, sobre el SHA de su marcador;
/// si no, sobre `HEAD`. Lo usan [`planificar_orden`] y, otra vez tras el
/// gesto con el mismo cerrojo, [`orden_confirmada`] (TASK-292, R3).
fn plan_de(
    g: &Git,
    dir: &Path,
    o: &Opciones,
    aplicacion: Option<&Aplicacion>,
    cadena: &cadena::Cadena<'_>,
) -> Result<Plan, Informe> {
    let inventario = match &o.inventario {
        Some(r) => Some(
            leer_fichero(dir, r)
                .and_then(|t| adopcion::leer_inventario(&t))
                .map_err(inventario_invalido)?,
        ),
        None => None,
    };
    let declarada = match &o.config {
        Some(r) => Some(leer_fichero(dir, r).map_err(config_invalida)?),
        None => None,
    };
    let (inventario, declarada) = (inventario.as_deref(), declarada.as_deref());
    // Al reanudar, el plan se recalcula sobre el SHA del marcador, no
    // sobre HEAD (TASK-187e).
    let reanudable = aplicacion.and_then(|a| a.reanudable.as_ref().map(|(m, _)| (a, m)));
    Ok(match reanudable {
        Some((a, m)) => {
            // Con HEAD aun fuera de `actualizar/formato-2` el arbol es el
            // de la base: sus precondiciones cuentan (MEN-1 de rust-wasm
            // en la ronda 1).
            let formato2 = crate::git::RamaPropia::Formato2.nombre();
            let cambiada = git::rama_actual(g, &a.principal, NOMBRE)?.as_deref() == Some(formato2);
            planificar_sobre(
                g,
                &a.principal,
                m.sha.clone(),
                !cambiada,
                inventario,
                declarada,
                cadena,
            )?
        }
        None => planificar_con(g, dir, inventario, declarada, cadena)?,
    })
}

/// La salida de `--simular`: las acciones de `plan` y la linea final.
fn simulado(plan: &Plan, json: bool, idioma: Idioma) -> Salida {
    let hash = plan.hash();
    let fin = if plan.ya_migrado {
        Informe::nuevo(NOMBRE, Resultado::SinCambios)
            .con("simulado", "si")
            .con("formato", plan.formato.to_string())
            .con("plan", hash)
    } else if let Some(c) = &plan.cadena {
        Informe::nuevo(NOMBRE, Resultado::Ok)
            .con("simulado", "si")
            .con("desde", c.desde.to_string())
            .con("hasta", c.hasta.to_string())
            .con("pasos", c.pasos.to_string())
            .con("precondiciones", plan.precondiciones.to_string())
            .con("plan", hash)
    } else {
        let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
            .con("simulado", "si")
            .con("tareas", plan.tareas.to_string())
            .con("descartadas", plan.descartadas.to_string())
            .con("claves-legado", plan.claves_legado.to_string())
            .con("precondiciones", plan.precondiciones.to_string());
        if let Some(t) = &plan.hecho_a_mano {
            i = i
                .con("retiran", t.retiran.to_string())
                .con("quedan", t.quedan.to_string())
                .con("retiran-2.0", t.retiran_2_0.to_string())
                .con("quedan-2.0", t.quedan_2_0.to_string())
                .con("huecos-bloqueantes", t.huecos_bloqueantes.to_string());
        }
        i.con("nombran", plan.nombran.to_string())
            .con("sin-clasificar", plan.sin_clasificar.to_string())
            .con("plan", hash)
    }
    .salida_en(json, idioma);
    con_acciones(&plan.acciones.iter().collect::<Vec<_>>(), fin, json)
}

/// La salida `fin` con las lineas de `acciones` delante.
fn con_acciones(acciones: &[&Accion], fin: Salida, json: bool) -> Salida {
    let mut stdout: String = acciones
        .iter()
        .map(|a| format!("{}\n", a.escribir(json)))
        .collect();
    stdout.push_str(&fin.stdout);
    Salida {
        codigo: fin.codigo,
        stdout,
        stderr: fin.stderr,
    }
}

/// Lo que `--plan` prepara antes de planificar: el principal, la carpeta
/// comun, el cerrojo del clon, tomado hasta el final de la orden, y la
/// migracion a medias que se reanuda, si hay (TASK-187e).
struct Aplicacion {
    principal: PathBuf,
    comun: PathBuf,
    cerrojo: crate::estado::Cerrojo,
    reanudable: Option<(marcador::Marcador, historia::Historia)>,
}

/// Antes de planificar, en este orden: fuera de un repo, el mismo rechazo
/// que `--simular` (MEN-3 de la ronda 1 de TASK-187b); desde un worktree
/// enlazado, `worktree-enlazado` (`planificar` lee desde el principal y lo
/// taparia, MEN-4 de F9-1); el cerrojo del clon, sin esperar (`cerrojo`); y
/// el marcador, leido ya con el cerrojo tomado y [`aplicar::clasificar`]
/// (TASK-187e): uno reanudable viaja en la [`Aplicacion`]; uno de una
/// migracion terminada solo reintenta el push ([`aplicar::reintentar`],
/// TASK-199) y sale `sin-cambios motivo=terminada` si no queda nada que
/// publicar; otro se deshace y sale `rechazada motivo=no-reanudable` (el `Err` es la
/// salida de la orden). Con una config 2.x de un formato anterior al de
/// `cadena` (TASK-227) el marcador no se lee ni se clasifica: si hay uno de
/// la 0.16, `rechazada motivo=migracion-pendiente` sin tocarlo; si no, la
/// aplicacion no tiene nada que reanudar.
fn preparar_aplicacion(
    g: &Git,
    dir: &Path,
    cadena: &cadena::Cadena<'_>,
) -> Result<Aplicacion, Informe> {
    let (principal, comun, cerrojo) = abrir_clon(g, dir)?;
    if es_de_cadena(g, &principal, cadena)? {
        if marcador::pendiente(&comun)? {
            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                .con("motivo", "migracion-pendiente")
                .diagnostico(
                    crate::i18n::Mensaje::nuevo(&txt::MIGRACION_PENDIENTE)
                        .con("ruta", marcador::ruta(&comun).display().to_string()),
                ));
        }
        return Ok(Aplicacion {
            principal,
            comun,
            cerrojo,
            reanudable: None,
        });
    }
    let reanudable = match marcador::leer(&comun)? {
        None => None,
        Some(m) => match aplicar::clasificar(g, &principal, m)? {
            aplicar::Previo::Reanudable(m, h) => Some((m, h)),
            aplicar::Previo::Terminada(m) => {
                return Err(aplicar::reintentar(g, &principal, &comun, &m));
            }
            aplicar::Previo::NoReanudable(m) => {
                return Err(aplicar::deshacer_no_reanudable(g, &principal, &comun, &m));
            }
        },
    };
    Ok(Aplicacion {
        principal,
        comun,
        cerrojo,
        reanudable,
    })
}

/// La primera mitad de [`preparar_aplicacion`], que tambien abre
/// `--deshacer` (TASK-200): el principal (fuera de un repo, el mismo
/// rechazo que `--simular`), `rechazada motivo=worktree-enlazado` desde un
/// worktree enlazado, la carpeta comun y el cerrojo del clon, sin esperar
/// (`rechazada motivo=cerrojo`). No lee el marcador.
fn abrir_clon(g: &Git, dir: &Path) -> Result<(PathBuf, PathBuf, crate::estado::Cerrojo), Informe> {
    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
    if git::estado::es_worktree_enlazado(g, dir, NOMBRE)? {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "worktree-enlazado")
            .diagnostico(&txt::WORKTREE_ENLAZADO));
    }
    let comun = git::estado::dir_comun(g, &principal, NOMBRE)?;
    let cerrojo = match crate::estado::Cerrojo::tomar(&comun, std::time::Duration::ZERO) {
        Ok(c) => c,
        Err(crate::estado::ErrorCerrojo::Ocupado) => {
            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                .con("motivo", "cerrojo")
                .diagnostico(&crate::i18n::catalogo::desinstalar::CERROJO_OCUPADO));
        }
        Err(crate::estado::ErrorCerrojo::Io(e)) => {
            return Err(Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
                git::rama::error_de_fichero(&crate::huella::en_comun(&comun), &e),
            ));
        }
    };
    Ok((principal, comun, cerrojo))
}

/// `--plan <hash>` con el plan ya calculado y el cerrojo tomado. Un rechazo
/// de [`aplicar::validar`] lleva delante las lineas de sus causas y no
/// escribe nada; sin `origin`, `rechazada motivo=sin-remoto` (3), tampoco
/// sin escribir nada (decision de Carlos en TASK-199). Si nada lo impide,
/// [`aplicar::ejecutar`] escribe hasta `fijar`, cambia y monta, evalua el
/// criterio y publica las dos ramas: `esperando motivo=pr` (7). Con una
/// migracion a medias, el hash tiene que ser el del marcador y
/// [`aplicar::reanudar`] sigue desde `fijar`, con `reanudada=si`
/// (TASK-187e). Ya en formato 2 no hay nada que aplicar.
fn orden_plan(
    g: &Git,
    a: &Aplicacion,
    plan: &Plan,
    esperado: &str,
    json: bool,
    idioma: Idioma,
) -> Salida {
    let (causas, fin) = if plan.ya_migrado {
        (
            Vec::new(),
            Informe::nuevo(NOMBRE, Resultado::SinCambios)
                .con("formato", plan.formato.to_string())
                .con("plan", plan.hash()),
        )
    } else {
        let aplicado = comprobar(g, a, plan, esperado).and_then(|()| match &plan.cadena {
            Some(c) => cadena_aplicar::ejecutar(g, &a.principal, plan, c),
            None => match &a.reanudable {
                None => aplicar::ejecutar(g, &a.principal, &a.comun, &a.cerrojo, plan),
                Some((m, h)) => aplicar::reanudar(g, &a.principal, &a.comun, &a.cerrojo, m, h),
            },
        });
        match aplicado {
            Err(i) => (aplicar::causas(plan, &i), i),
            Ok(i) if a.reanudable.is_some() => (Vec::new(), i.con("reanudada", "si")),
            Ok(i) => (Vec::new(), i),
        }
    };
    con_acciones(&causas, fin.salida_en(json, idioma), json)
}

/// Lo que `--plan <hash>` comprueba antes de escribir nada, sin escribir:
/// [`aplicar::validar`] (`plan-distinto`, `precondicion`,
/// `hueco-bloqueante`) y, salvo en la cadena de formatos, que no publica,
/// `origin` ([`con_remoto`]) y que la migracion a medias que se reanuda sea
/// la de `esperado`. Lo usan [`orden_plan`] y, antes del gesto,
/// [`orden_confirmada`] (TASK-292).
fn comprobar(g: &Git, a: &Aplicacion, plan: &Plan, esperado: &str) -> Result<(), Informe> {
    aplicar::validar(plan, esperado)?;
    if plan.cadena.is_some() {
        return Ok(());
    }
    con_remoto(g, &a.principal)?;
    match &a.reanudable {
        Some((m, _)) if m.plan != esperado => Err(plan_distinto(&m.plan, esperado)),
        _ => Ok(()),
    }
}

/// `actualizar --plan <hash> --confirmar so` en `dir` (TASK-292; `lib.rs`
/// quita `--json` y `--confirmar so`), con la cadena real.
pub fn orden_confirmada(
    args: &[String],
    g: &Git,
    dir: &Path,
    (json, idioma): (bool, Idioma),
    c: &Confirmacion<'_>,
) -> Salida {
    orden_confirmada_con(args, (g, dir), (json, idioma), c, &cadena::REAL)
}

/// [`orden_confirmada`] con la cadena de formatos inyectada. Solo `--plan
/// <hash>` (con `--inventario` o `--config`, sin `--desde`; si no, `uso
/// motivo=confirmar-solo-plan`). Antes del gesto, todo lo previsible (D3):
/// [`preparar_aplicacion`] (el cerrojo del clon, hasta el final), el plan,
/// `sin-cambios` si ya esta migrado y [`comprobar`] (con las lineas de sus
/// causas). Despues, la persona confirma `objeto=repo version=<hash>`
/// ([`crate::presencia::previo_de_repo`], con la lista de la base, D7) y,
/// tras el gesto, el plan otra vez con el mismo cerrojo (R3) y
/// [`orden_plan`], que lo vuelve a validar contra el hash confirmado antes
/// de escribir (D4).
fn orden_confirmada_con(
    args: &[String],
    (g, dir): (&Git, &Path),
    (json, idioma): (bool, Idioma),
    c: &Confirmacion<'_>,
    cadena: &cadena::Cadena<'_>,
) -> Salida {
    let o = match leer_opciones(args) {
        Ok(o) => o,
        Err(i) => return i.salida_en(json, idioma),
    };
    let esperado = match (&o.modo, &o.desde) {
        (Some(Modo::Plan(h)), None) => h.clone(),
        _ => return crate::presencia::uso(NOMBRE, "confirmar-solo-plan").salida_en(json, idioma),
    };
    let a = match preparar_aplicacion(g, dir, cadena) {
        Ok(a) => a,
        Err(i) => return i.salida_en(json, idioma),
    };
    let plan = match plan_de(g, dir, &o, Some(&a), cadena) {
        Ok(p) => p,
        Err(i) => return i.salida_en(json, idioma),
    };
    if plan.ya_migrado {
        return orden_plan(g, &a, &plan, &esperado, json, idioma);
    }
    if let Err(i) = comprobar(g, &a, &plan, &esperado) {
        let causas = aplicar::causas(&plan, &i);
        return con_acciones(&causas, i.salida_en(json, idioma), json);
    }
    // El cerrojo de la confirmacion se tiene hasta escribir.
    let _previo = match crate::presencia::previo_de_repo(
        c,
        (NOMBRE, Verbo::Actualizar, crate::presencia::REPO),
        &txt::ACTUALIZAR_SIN_PERSONA,
        (g, &a.principal),
        &esperado,
    ) {
        Ok(p) => p,
        Err(i) => return i.salida_en(json, idioma),
    };
    match plan_de(g, dir, &o, Some(&a), cadena) {
        Ok(ahora) => orden_plan(g, &a, &ahora, &esperado, json, idioma),
        Err(i) => i.salida_en(json, idioma),
    }
}

/// `rechazada motivo=plan-distinto plan=<plan> esperado=<esperado>`: el plan
/// recalculado (`plan`) ya no es el de `--simular` (`esperado`). El de
/// `--plan` (al validar y al reanudar) y el de la recuperacion (TASK-212d).
fn plan_distinto(plan: &str, esperado: &str) -> Informe {
    crate::plan_dato::plan_distinto(NOMBRE, plan, esperado)
}

/// `rechazada motivo=sin-remoto` si el clon no tiene `origin` (sin hablar
/// con el remoto): la migracion publica sus ramas.
fn con_remoto(g: &Git, principal: &Path) -> Result<(), Informe> {
    if git::estado::hay_remoto(g, principal, NOMBRE)? {
        Ok(())
    } else {
        Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "sin-remoto")
            .diagnostico(&txt::SIN_REMOTO))
    }
}

/// Lo que `actualizar` sin `--cli` hace: este modulo; con `--cli`, la
/// autoactualizacion.
pub fn es_de_proyecto(args: &[String]) -> bool {
    !args.iter().any(|a| a == "--cli")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    /// `leer_git_taskcode` solo lee lo que va al legado: `cadena.lock`
    /// (fila 77) ni se lee ni entra en el plan (revision ronda 2 de TASK-212b).
    #[test]
    fn git_taskcode_solo_lee_lo_que_va_al_legado() {
        let comun = crate::git::prueba::carpeta("migrar-git-taskcode").unwrap();
        let dir = comun.join("taskcode");
        std::fs::create_dir_all(dir.join("gitflow")).unwrap();
        std::fs::write(dir.join("cadena.lock"), b"pid 1\n").unwrap();
        std::fs::write(dir.join("gitflow").join("x.log"), b"merge\n").unwrap();
        assert!(legado::al_legado(".git/taskcode/cadena.lock").is_none());
        let rutas: Vec<String> = leer_git_taskcode(&comun)
            .unwrap()
            .unwrap()
            .into_iter()
            .map(|l| l.ruta)
            .collect();
        assert_eq!(rutas, [".git/taskcode/gitflow/x.log"]);
    }

    /// MEN-2 de la ronda 1 de TASK-187b: el hash de `--plan` son 64 cifras
    /// hexadecimales, ni una mas ni una menos, ni otra letra.
    #[test]
    fn forma_del_hash() {
        let bueno = "ab".repeat(32);
        assert!(es_hash(&bueno));
        assert!(es_hash(&bueno.to_ascii_uppercase()));
        for malo in [
            "z".repeat(64),
            format!("{}g", &bueno[..63]),
            bueno[..63].to_owned(),
            format!("{bueno}0"),
            String::new(),
        ] {
            assert!(!es_hash(&malo), "{malo}");
        }
    }

    /// C1 de TASK-200a: `--deshacer` va solo; con `--plan`, `--simular`,
    /// `--config`, `--inventario` o repetido, `uso`. C1 de TASK-212c:
    /// `--informe` va con `--desde <sha>` y nada mas que planifique o sea
    /// otro modo; `--desde` sin valor o repetido, `uso`. C1 de TASK-212d:
    /// `--desde` va tambien con `--simular` y `--plan` (la recuperacion),
    /// pero no con `--config`, `--inventario` ni `--deshacer`.
    #[test]
    fn deshacer_excluyente() {
        let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let hash = "ab".repeat(32);
        assert!(matches!(
            leer_opciones(&args(&["--deshacer"])).map(|o| o.modo),
            Ok(Some(Modo::Deshacer))
        ));
        for buenas in [
            ["--informe", "--desde", "abc1234"],
            ["--desde", "abc1234", "--informe"],
        ] {
            assert!(
                matches!(
                    leer_opciones(&args(&buenas)).map(|o| (o.modo, o.desde)),
                    Ok((Some(Modo::Informe), Some(d))) if d == "abc1234"
                ),
                "{buenas:?}"
            );
        }
        // C1 de TASK-212d: `--desde` con `--simular` o `--plan` (en
        // cualquier orden) es la recuperacion del legado.
        let recuperacion = |a: &[&str]| match leer_opciones(&args(a)) {
            Ok(Opciones {
                modo: Some(Modo::Simular),
                desde: Some(d),
                ..
            }) => Some(("simular".to_owned(), d)),
            Ok(Opciones {
                modo: Some(Modo::Plan(h)),
                desde: Some(d),
                ..
            }) => Some((h, d)),
            _ => None,
        };
        assert_eq!(
            recuperacion(&["--simular", "--desde", "abc1234"]),
            Some(("simular".to_owned(), "abc1234".to_owned()))
        );
        assert_eq!(
            recuperacion(&["--desde", "abc1234", "--plan", hash.as_str()]),
            Some((hash.clone(), "abc1234".to_owned()))
        );
        for malas in [
            vec!["--informe"],
            vec!["--informe", "--desde"],
            vec!["--informe", "--desde", "--simular"],
            vec!["--informe", "--desde", "a", "--desde", "b"],
            vec!["--informe", "--desde", "a", "--plan", hash.as_str()],
            vec!["--plan", hash.as_str(), "--informe", "--desde", "a"],
            vec!["--informe", "--desde", "a", "--simular"],
            vec!["--informe", "--desde", "a", "--deshacer"],
            vec!["--deshacer", "--informe", "--desde", "a"],
            vec!["--informe", "--desde", "a", "--config", "c.yml"],
            vec!["--informe", "--desde", "a", "--inventario", "i.yml"],
            vec!["--informe", "--informe", "--desde", "a"],
            vec!["--deshacer", "--desde", "a"],
            vec!["--desde", "a", "--deshacer"],
            // C1 de TASK-212d: la recuperacion no planifica la migracion.
            vec!["--simular", "--desde", "a", "--config", "c.yml"],
            vec![
                "--plan",
                hash.as_str(),
                "--desde",
                "a",
                "--inventario",
                "i.yml",
            ],
            vec!["--simular", "--desde", "a", "--desde", "b"],
        ] {
            let i = leer_opciones(&args(&malas)).err();
            assert_eq!(
                i.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
                Some((Resultado::Uso, Some("argumentos"))),
                "{malas:?}"
            );
        }
        for malas in [
            vec!["--deshacer", "--plan", hash.as_str()],
            vec!["--plan", hash.as_str(), "--deshacer"],
            vec!["--deshacer", "--simular"],
            vec!["--simular", "--deshacer"],
            vec!["--deshacer", "--config", "c.yml"],
            vec!["--config", "c.yml", "--deshacer"],
            vec!["--deshacer", "--inventario", "i.yml"],
            vec!["--deshacer", "--deshacer"],
        ] {
            let i = leer_opciones(&args(&malas)).err();
            assert_eq!(
                i.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
                Some((Resultado::Uso, Some("argumentos"))),
                "{malas:?}"
            );
        }
    }

    /// C3 de TASK-212a: toda clave de la config de la 0.16 que no se
    /// traduce sale `decision=legado` en el plan y nunca llega a la config
    /// de formato 2; la que no tiene fila en el catalogo, ademas, con
    /// `motivo=no-inventariado`.
    #[test]
    fn config_016_que_no_se_traduce_va_a_legado() {
        let valor = |k: &str| {
            if k == "timeout_verificacion" {
                "60".to_owned()
            } else {
                format!("v.{k}.")
            }
        };
        let mut texto: String = crate::config::CLAVES_016
            .iter()
            .map(|k| format!("{k}: {}\n", valor(k)))
            .collect();
        texto.push_str("modo_flujo: manual\nclave_inventada: v.clave_inventada.\n");
        let declarada = "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";
        let convertida = formato2::config(&texto, declarada).unwrap();
        let plana = formato2::plana_016(&texto).unwrap();
        let lineas: Vec<String> = config(&plana, Some(&convertida))
            .iter()
            .map(|a| a.escribir(false))
            .collect();
        let linea = |k: &str, resto: &str| {
            format!(
                "accion ruta=.taskcode/config.yml#{k} clase=config dueno=taskcode-0.16 decision={resto}"
            )
        };
        let mut a_legado = 0;
        for k in crate::config::CLAVES_016 {
            match legado::destino(k) {
                legado::Destino::Renombrar(a) => {
                    assert!(lineas.contains(&linea(k, &format!("renombrar a={}", a.join(".")))));
                }
                legado::Destino::Legado { .. } => {
                    a_legado += 1;
                    assert!(lineas.contains(&linea(k, "legado")), "{k}: {lineas:?}");
                    assert!(!convertida.contains(&valor(k)), "{k}: {convertida}");
                }
                legado::Destino::Conservar => panic!("{k} pasaria a la config de formato 2"),
            }
        }
        assert_eq!(a_legado, 28);
        assert!(
            lineas.contains(&linea("modo_flujo", "conservar")),
            "{lineas:?}"
        );
        assert!(
            lineas.contains(&linea("clave_inventada", "legado motivo=no-inventariado")),
            "{lineas:?}"
        );
        assert!(!convertida.contains("clave_inventada"), "{convertida}");
        assert!(crate::config::leer(&convertida).is_ok());
    }

    /// Un repo con un solo commit que lleva `.taskcode/config.yml` con
    /// `config`, en `develop` y con el arbol limpio (TASK-226).
    fn repo_con_config(nombre: &str, config: &str) -> (crate::git::prueba::Carpeta, Git, PathBuf) {
        use crate::git::prueba::{aislar, carpeta, entorno, sh};
        let d = carpeta(&format!("migrar-cadena-{nombre}")).unwrap();
        aislar(&d).unwrap();
        let r = d.join("repo");
        sh(&d, &d, &["init", "-q", "-b", "develop", "repo"]).unwrap();
        std::fs::create_dir_all(r.join(".taskcode")).unwrap();
        std::fs::write(r.join(CONFIG), config).unwrap();
        sh(&d, &r, &["add", "-A"]).unwrap();
        sh(&d, &r, &["commit", "-q", "-m", "config"]).unwrap();
        let g = Git::nuevo().con_entorno(entorno(&d));
        (d, g, r)
    }

    /// `actualizar <args>` sobre `r` con la cadena `c`.
    fn correr(g: &Git, r: &Path, args: &[&str], c: &cadena::Cadena<'_>) -> Salida {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        orden_con(&args, g, r, false, Idioma::Es, c)
    }

    /// Lo que cambiaria una escritura: el estado, las refs, HEAD y la config.
    fn huella_del_repo(d: &Path, r: &Path) -> Vec<String> {
        use crate::git::prueba::sh;
        vec![
            sh(d, r, &["status", "--porcelain"]).unwrap(),
            sh(d, r, &["for-each-ref"]).unwrap(),
            sh(d, r, &["rev-parse", "HEAD"]).unwrap(),
            std::fs::read_to_string(r.join(CONFIG)).unwrap(),
        ]
    }

    /// C2 de TASK-226: `--simular` de un proyecto 2.x anterior lista el paso
    /// y la config final, da la misma salida (y el mismo hash) dos veces y
    /// no escribe nada (la aplicacion con `--plan`, en los tests de
    /// TASK-227 de mas abajo).
    #[test]
    fn simular_cadena_sin_escribir() {
        let (d, g, r) = repo_con_config("simular", "---\nformato: 2\n");
        let antes = huella_del_repo(&d, &r);
        let a = correr(&g, &r, &["--simular"], &cadena::prueba::SINTETICA);
        let b = correr(&g, &r, &["--simular"], &cadena::prueba::SINTETICA);
        assert_eq!(a.stdout, b.stdout);
        assert_eq!(a.codigo, Resultado::Ok.codigo(), "{}", a.stdout);
        assert!(
            a.stdout.contains(
                "accion ruta=.taskcode/config.yml clase=paso-formato dueno=taskcodetwo decision=aplicar desde=2 hasta=3\n"
            ),
            "{}",
            a.stdout
        );
        assert!(a.stdout.contains("clase=config-formato"), "{}", a.stdout);
        let fin = a.stdout.lines().last().unwrap();
        assert!(
            fin.starts_with(
                "actualizar ok simulado=si desde=2 hasta=3 pasos=1 precondiciones=0 plan="
            ),
            "{fin}"
        );
        assert_eq!(huella_del_repo(&d, &r), antes);
    }

    /// C2: un paso que falla es `paso-fallido` y no da acciones; un hueco en
    /// la tabla, `salto-no-soportado`; ninguno escribe.
    #[test]
    fn paso_fallido_y_hueco_no_dan_plan() {
        let (d, g, r) = repo_con_config("fallido", "---\nformato: 2\n");
        let antes = huella_del_repo(&d, &r);
        let s = correr(&g, &r, &["--simular"], &cadena::prueba::ROTA);
        assert_eq!(s.codigo, Resultado::Rechazada.codigo(), "{}", s.stdout);
        assert!(
            s.stdout
                .starts_with("actualizar rechazada motivo=paso-fallido desde=2"),
            "{}",
            s.stdout
        );
        assert!(!s.stdout.contains("accion "), "{}", s.stdout);
        let hueco = cadena::Cadena {
            pasos: &[],
            actual: 3,
        };
        let s = correr(&g, &r, &["--simular"], &hueco);
        assert!(
            s.stdout
                .starts_with("actualizar rechazada motivo=salto-no-soportado desde=2 falta=2"),
            "{}",
            s.stdout
        );
        assert!(!s.stdout.contains("accion "), "{}", s.stdout);
        assert_eq!(huella_del_repo(&d, &r), antes);
    }

    /// C3: en la version actual de la cadena dice `sin-cambios` con ese
    /// formato y no escribe. C4: uno mayor se rechaza como `formato-nuevo`.
    #[test]
    fn cadena_al_dia_sin_cambios_y_formato_mayor_rechazado() {
        let (d, g, r) = repo_con_config("aldia", "---\nformato: 3\n");
        let antes = huella_del_repo(&d, &r);
        let s = correr(&g, &r, &["--simular"], &cadena::prueba::SINTETICA);
        assert_eq!(s.codigo, Resultado::SinCambios.codigo(), "{}", s.stdout);
        assert!(
            s.stdout
                .starts_with("actualizar sin-cambios simulado=si formato=3 plan="),
            "{}",
            s.stdout
        );
        assert_eq!(huella_del_repo(&d, &r), antes);
        let (d, g, r) = repo_con_config("mayor", "---\nformato: 4\n");
        let antes = huella_del_repo(&d, &r);
        let s = correr(&g, &r, &["--simular"], &cadena::prueba::SINTETICA);
        assert_eq!(s.codigo, Resultado::Rechazada.codigo(), "{}", s.stdout);
        assert!(s.stdout.contains("motivo=formato-nuevo"), "{}", s.stdout);
        assert_eq!(huella_del_repo(&d, &r), antes);
    }

    /// MEN-1 de la ronda 1 de TASK-187b: ya en formato 2 no hay nada que
    /// aplicar, sea cual sea el hash (la migracion es idempotente, ADR
    /// F1-12 punto 1): `sin-cambios` con el hash del plan vacio y sin
    /// lineas de causas.
    #[test]
    fn plan_ya_migrado_no_mira_el_hash() {
        let plan = Plan {
            ya_migrado: true,
            formato: crate::config::FORMATO_ACTUAL,
            ..Plan::default()
        };
        let comun = crate::git::prueba::carpeta("migrar-ya-migrado").unwrap();
        let a = Aplicacion {
            principal: comun.to_path_buf(),
            comun: comun.to_path_buf(),
            cerrojo: crate::estado::Cerrojo::tomar(&comun, std::time::Duration::ZERO).unwrap(),
            reanudable: None,
        };
        let s = orden_plan(&Git::nuevo(), &a, &plan, &"0".repeat(64), false, Idioma::Es);
        assert_eq!(s.codigo, Resultado::SinCambios.codigo(), "{}", s.stdout);
        assert_eq!(
            s.stdout,
            format!("actualizar sin-cambios formato=2 plan={}\n", plan.hash())
        );
    }

    // ---- TASK-227: aplicar y deshacer la cadena 2.x (cadena sintetica 2 a 3).

    const SINT: &cadena::Cadena<'static> = &cadena::prueba::SINTETICA;

    /// [`repo_con_config`] en formato 2 y una rama `taskcodetwo/tareas` con
    /// un `TASK-001/tarea.md`, de vuelta en `develop`.
    fn repo_con_tareas(nombre: &str) -> (crate::git::prueba::Carpeta, Git, PathBuf) {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_config(nombre, "---\nformato: 2\n");
        sh(&d, &r, &["switch", "-q", "--orphan", "taskcodetwo/tareas"]).unwrap();
        std::fs::create_dir_all(r.join("TASK-001")).unwrap();
        std::fs::write(
            r.join("TASK-001/tarea.md"),
            "---\nid: TASK-001\n---\ncuerpo\n",
        )
        .unwrap();
        sh(&d, &r, &["add", "-A"]).unwrap();
        sh(&d, &r, &["commit", "-q", "-m", "estado"]).unwrap();
        sh(&d, &r, &["switch", "-q", "develop"]).unwrap();
        (d, g, r)
    }

    /// El hash que da `--simular` (la ultima linea).
    fn hash_simulado(g: &Git, r: &Path) -> String {
        let s = correr(g, r, &["--simular"], SINT);
        let fin = s.stdout.lines().last().unwrap().to_owned();
        fin.rsplit("plan=").next().unwrap().to_owned()
    }

    /// `--simular` y `--plan <hash>`: la salida de la aplicacion.
    fn aplicar_cadena(g: &Git, r: &Path) -> Salida {
        let h = hash_simulado(g, r);
        correr(g, r, &["--plan", &h], SINT)
    }

    /// C1 de TASK-227: de la 2.0 a la 2.1 de prueba con `--simular` y
    /// `--plan <hash>`, sin otra intervencion: HEAD en `actualizar/cadena`,
    /// la config convertida byte a byte, solo ella cambia respecto a la base
    /// y la rama de estado (tareas e IDs) ni se toca.
    #[test]
    fn cadena_2_a_3_sin_intervencion() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-aplicar");
        let base = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
        let estado = sh(&d, &r, &["rev-parse", "taskcodetwo/tareas"]).unwrap();
        let tarea = sh(
            &d,
            &r,
            &["rev-parse", "taskcodetwo/tareas:TASK-001/tarea.md"],
        )
        .unwrap();
        let hash = hash_simulado(&g, &r);
        let s = correr(&g, &r, &["--plan", &hash], SINT);
        assert_eq!(s.codigo, Resultado::Ok.codigo(), "{}", s.stdout);
        assert_eq!(
            s.stdout.lines().last().unwrap(),
            format!("actualizar ok desde=2 hasta=3 rama=actualizar/cadena plan={hash}")
        );
        let rama = sh(&d, &r, &["symbolic-ref", "--short", "HEAD"]).unwrap();
        assert_eq!(rama, "actualizar/cadena");
        assert_eq!(std::fs::read(r.join(CONFIG)).unwrap(), b"---\nformato: 3\n");
        let cambiados = sh(&d, &r, &["diff", "--name-only", &base, "HEAD"]).unwrap();
        assert_eq!(cambiados, CONFIG);
        assert_eq!(
            sh(&d, &r, &["rev-parse", "taskcodetwo/tareas"]).unwrap(),
            estado
        );
        assert_eq!(
            sh(
                &d,
                &r,
                &["rev-parse", "taskcodetwo/tareas:TASK-001/tarea.md"]
            )
            .unwrap(),
            tarea
        );
        // `develop` sigue en la base y el commit lleva el estado en trailers.
        assert_eq!(sh(&d, &r, &["rev-parse", "develop"]).unwrap(), base);
        let msg = sh(&d, &r, &["log", "-1", "--format=%B"]).unwrap();
        assert!(msg.starts_with("taskcodetwo: formato 2 a 3\n"), "{msg}");
        for t in [
            format!("Actualizado-desde: {base}"),
            "Rama-previa: develop".to_owned(),
            format!("Plan: {hash}"),
        ] {
            assert!(msg.lines().any(|l| l == t), "{t}: {msg}");
        }
        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
    }

    /// Un marcador de la 0.16 con `completa` como se diga.
    fn escribir_marcador(r: &Path, completa: bool) -> PathBuf {
        let m = marcador::Marcador {
            version: marcador::VERSION,
            plan: "a".repeat(64),
            rama: "develop".into(),
            sha: "b".repeat(40),
            exclude_tareas: false,
            formato2: None,
            estado: None,
            completa,
            exclude_worktrees: false,
        };
        m.escribir(&r.join(".git")).unwrap();
        marcador::ruta(&r.join(".git"))
    }

    /// C1 de TASK-227 (decision de Carlos): con una migracion de la 0.16 sin
    /// terminar (marcador sin `completa`) la cadena no se aplica, sale
    /// `migracion-pendiente` y ni el marcador ni nada mas se tocan.
    #[test]
    fn marcador_016_pendiente_no_se_toca() {
        let (d, g, r) = repo_con_tareas("c227-marcador");
        let ruta = escribir_marcador(&r, false);
        let marca = std::fs::read(&ruta).unwrap();
        let antes = huella_del_repo(&d, &r);
        let s = aplicar_cadena(&g, &r);
        assert_eq!(s.codigo, Resultado::Rechazada.codigo(), "{}", s.stdout);
        assert!(
            s.stdout.contains("motivo=migracion-pendiente"),
            "{}",
            s.stdout
        );
        assert_eq!(std::fs::read(&ruta).unwrap(), marca);
        assert_eq!(huella_del_repo(&d, &r), antes);
        // `--deshacer` con ese marcador sigue siendo el de la migracion,
        // aunque haya una rama de cadena.
        crate::git::prueba::sh(&d, &r, &["branch", "actualizar/cadena"]).unwrap();
        let antes = huella_del_repo(&d, &r);
        let u = correr(&g, &r, &["--deshacer"], SINT);
        assert!(u.stdout.contains("motivo=sin-migracion"), "{}", u.stdout);
        assert_eq!(huella_del_repo(&d, &r), antes);
    }

    /// H2 de la revision 1: el marcador `completa: true` que deja toda
    /// migracion de la 0.16 terminada no bloquea la cadena: se aplica, el
    /// marcador queda como estaba y `--deshacer` es el de la cadena.
    #[test]
    fn marcador_016_terminado_no_bloquea_la_cadena() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-marcador-completo");
        let ruta = escribir_marcador(&r, true);
        let marca = std::fs::read(&ruta).unwrap();
        let antes = huella_del_repo(&d, &r);
        let a = aplicar_cadena(&g, &r);
        assert_eq!(a.codigo, Resultado::Ok.codigo(), "{}", a.stdout);
        assert_eq!(std::fs::read(&ruta).unwrap(), marca);
        let u = correr(&g, &r, &["--deshacer"], SINT);
        assert_eq!(
            u.stdout, "actualizar ok deshecha=si rama=develop\n",
            "{}",
            u.stdout
        );
        assert_eq!(std::fs::read(&ruta).unwrap(), marca);
        assert_eq!(huella_del_repo(&d, &r), antes);
        assert_eq!(
            sh(&d, &r, &["branch", "--list", "actualizar/cadena"]).unwrap(),
            ""
        );
    }

    /// C2 de TASK-227: tras `--plan` y `--deshacer` el repo vuelve a ser el
    /// de antes de `--simular` (refs, HEAD, config y estado), sin rama.
    #[test]
    fn deshacer_vuelve_byte_a_byte() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-deshacer");
        let antes = huella_del_repo(&d, &r);
        let a = aplicar_cadena(&g, &r);
        assert_eq!(a.codigo, Resultado::Ok.codigo(), "{}", a.stdout);
        assert_ne!(huella_del_repo(&d, &r), antes);
        let u = correr(&g, &r, &["--deshacer"], SINT);
        assert_eq!(u.codigo, Resultado::Ok.codigo(), "{}", u.stdout);
        assert_eq!(u.stdout, "actualizar ok deshecha=si rama=develop\n");
        assert_eq!(huella_del_repo(&d, &r), antes);
        assert_eq!(
            sh(&d, &r, &["branch", "--list", "actualizar/cadena"]).unwrap(),
            ""
        );
    }

    /// C2 de TASK-227: si el `switch` falla (aqui, con un `index.lock`
    /// ajeno), la rama se borra y el repo queda como estaba:
    /// `vuelta-atras=hecha`.
    #[test]
    fn cambio_fallido_vuelve_atras() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-fallo");
        let antes = huella_del_repo(&d, &r);
        let hash = hash_simulado(&g, &r);
        // Un `index.lock` ajeno: `commit-tree` y `branch` no usan el indice
        // del repo, pero el `switch` si, y falla sin tocar el arbol.
        let cerrojo = r.join(".git").join("index.lock");
        std::fs::write(&cerrojo, "").unwrap();
        let s = correr(&g, &r, &["--plan", &hash], SINT);
        std::fs::remove_file(&cerrojo).unwrap();
        assert_ne!(s.codigo, Resultado::Ok.codigo(), "{}", s.stdout);
        assert!(s.stdout.contains("vuelta-atras=hecha"), "{}", s.stdout);
        assert_eq!(
            sh(&d, &r, &["branch", "--list", "actualizar/cadena"]).unwrap(),
            ""
        );
        assert_eq!(huella_del_repo(&d, &r), antes);
    }

    /// C2 de TASK-227: una rama `actualizar/cadena` ya presente (un corte
    /// tras crearla) se rechaza sin escribir y `--deshacer` la limpia.
    #[test]
    fn corte_tras_crear_la_rama() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-corte");
        let inicial = huella_del_repo(&d, &r);
        // Un corte entre `branch` y `switch`: la rama esta, HEAD no.
        assert_eq!(aplicar_cadena(&g, &r).codigo, Resultado::Ok.codigo());
        sh(&d, &r, &["switch", "-q", "develop"]).unwrap();
        let cortado = huella_del_repo(&d, &r);
        let s = aplicar_cadena(&g, &r);
        assert_eq!(s.codigo, Resultado::Rechazada.codigo(), "{}", s.stdout);
        assert!(
            s.stdout.contains("motivo=rama-cadena-previa"),
            "{}",
            s.stdout
        );
        assert_eq!(huella_del_repo(&d, &r), cortado);
        let u = correr(&g, &r, &["--deshacer"], SINT);
        assert_eq!(u.codigo, Resultado::Ok.codigo(), "{}", u.stdout);
        assert_eq!(huella_del_repo(&d, &r), inicial);
    }

    /// C2 de TASK-227 (riesgo de perdida de trabajo): `--deshacer` no borra
    /// una cadena con cambios, mergeada, sacada en otro worktree o con el
    /// arbol sucio, y no toca nada; con la rama limpia de nuevo, la borra.
    #[test]
    fn deshacer_no_borra_trabajo() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-trabajo");
        let base = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
        assert_eq!(aplicar_cadena(&g, &r).codigo, Resultado::Ok.codigo());
        let punta = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
        let rechaza = |motivo: &str| {
            let antes = huella_del_repo(&d, &r);
            let u = correr(&g, &r, &["--deshacer"], SINT);
            assert_eq!(
                u.codigo,
                Resultado::Rechazada.codigo(),
                "{motivo}: {}",
                u.stdout
            );
            assert!(
                u.stdout.contains(&format!("motivo={motivo}")),
                "{motivo}: {}",
                u.stdout
            );
            assert_eq!(huella_del_repo(&d, &r), antes, "{motivo}");
        };
        // Arbol sucio.
        std::fs::write(r.join("suelto.txt"), "a medias\n").unwrap();
        rechaza("arbol-sucio");
        std::fs::remove_file(r.join("suelto.txt")).unwrap();
        // Un commit encima de la cadena.
        std::fs::write(r.join("nuevo.txt"), "trabajo\n").unwrap();
        sh(&d, &r, &["add", "-A"]).unwrap();
        sh(&d, &r, &["commit", "-q", "-m", "trabajo"]).unwrap();
        rechaza("cadena-con-cambios");
        sh(&d, &r, &["reset", "-q", "--hard", &punta]).unwrap();
        // Sacada en otro worktree.
        sh(&d, &r, &["switch", "-q", "develop"]).unwrap();
        let otro = d.join("otro");
        sh(
            &d,
            &r,
            &[
                "worktree",
                "add",
                "-q",
                otro.to_str().unwrap(),
                "actualizar/cadena",
            ],
        )
        .unwrap();
        rechaza("rama-en-uso");
        sh(&d, &r, &["worktree", "remove", otro.to_str().unwrap()]).unwrap();
        // Ya en `origin/develop`.
        sh(
            &d,
            &r,
            &["update-ref", "refs/remotes/origin/develop", &punta],
        )
        .unwrap();
        rechaza("cadena-mergeada");
        sh(&d, &r, &["update-ref", "-d", "refs/remotes/origin/develop"]).unwrap();
        // Ya en la rama previa.
        sh(&d, &r, &["merge", "-q", "--ff-only", "actualizar/cadena"]).unwrap();
        rechaza("cadena-mergeada");
        sh(&d, &r, &["reset", "-q", "--hard", &base]).unwrap();
        // Una rama a la que le falta algun trailer de tc2 (o todos) no es la
        // que dejo la cadena, aunque su padre sea la base.
        let arbol = format!("{punta}^{{tree}}");
        let sha = distribucion::sha256::hex(b"---\nformato: 3\n");
        let sin_plan =
            format!("x\n\nActualizado-desde: {base}\nRama-previa: develop\nConfig-sha256: {sha}\n");
        for mensaje in ["x\n", sin_plan.as_str()] {
            let falsa = sh(&d, &r, &["commit-tree", &arbol, "-p", &base, "-m", mensaje]).unwrap();
            sh(
                &d,
                &r,
                &["update-ref", "-d", "refs/heads/actualizar/cadena"],
            )
            .unwrap();
            sh(&d, &r, &["branch", "actualizar/cadena", &falsa]).unwrap();
            rechaza("cadena-con-cambios");
        }
        // Con los tres trailers, pero con otro padre que la base.
        let completo = format!(
            "x\n\nActualizado-desde: {base}\nRama-previa: develop\nPlan: {}\nConfig-sha256: {sha}\n",
            "a".repeat(64)
        );
        let falsa = sh(
            &d,
            &r,
            &["commit-tree", &arbol, "-p", &punta, "-m", &completo],
        )
        .unwrap();
        sh(
            &d,
            &r,
            &["update-ref", "-d", "refs/heads/actualizar/cadena"],
        )
        .unwrap();
        sh(&d, &r, &["branch", "actualizar/cadena", &falsa]).unwrap();
        rechaza("cadena-con-cambios");
        // Con la cadena de verdad y todo en orden, se borra.
        sh(
            &d,
            &r,
            &["update-ref", "-d", "refs/heads/actualizar/cadena"],
        )
        .unwrap();
        sh(&d, &r, &["branch", "actualizar/cadena", &punta]).unwrap();
        let u = correr(&g, &r, &["--deshacer"], SINT);
        assert_eq!(u.codigo, Resultado::Ok.codigo(), "{}", u.stdout);
        assert_eq!(
            sh(&d, &r, &["branch", "--list", "actualizar/cadena"]).unwrap(),
            ""
        );
    }

    /// H1 de la revision 1: un `commit --amend` con un fichero mas conserva
    /// padre y trailers, pero su contenido ya no es solo la config:
    /// `--deshacer` no lo borra (no se pierde el trabajo enmendado).
    #[test]
    fn deshacer_no_borra_una_cadena_enmendada() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-amend");
        assert_eq!(aplicar_cadena(&g, &r).codigo, Resultado::Ok.codigo());
        std::fs::write(r.join("trabajo.txt"), "mio\n").unwrap();
        sh(&d, &r, &["add", "-A"]).unwrap();
        sh(&d, &r, &["commit", "-q", "--amend", "--no-edit"]).unwrap();
        let antes = huella_del_repo(&d, &r);
        let u = correr(&g, &r, &["--deshacer"], SINT);
        assert_eq!(u.codigo, Resultado::Rechazada.codigo(), "{}", u.stdout);
        assert!(
            u.stdout.contains("motivo=cadena-con-cambios"),
            "{}",
            u.stdout
        );
        assert_eq!(huella_del_repo(&d, &r), antes);
        assert!(r.join("trabajo.txt").exists());
    }

    /// H5 de la revision 2: un `commit --amend` que solo retoca la propia
    /// config conserva padre, trailers y la lista de ficheros, pero no su
    /// contenido: `--deshacer` no lo borra.
    #[test]
    fn deshacer_no_borra_una_config_enmendada() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-amend-config");
        assert_eq!(aplicar_cadena(&g, &r).codigo, Resultado::Ok.codigo());
        std::fs::write(r.join(CONFIG), "---\nformato: 3\nmia: si\n").unwrap();
        sh(&d, &r, &["add", "-A"]).unwrap();
        sh(&d, &r, &["commit", "-q", "--amend", "--no-edit"]).unwrap();
        let antes = huella_del_repo(&d, &r);
        let u = correr(&g, &r, &["--deshacer"], SINT);
        assert_eq!(u.codigo, Resultado::Rechazada.codigo(), "{}", u.stdout);
        assert!(
            u.stdout.contains("motivo=cadena-con-cambios"),
            "{}",
            u.stdout
        );
        assert_eq!(huella_del_repo(&d, &r), antes);
        assert!(
            std::fs::read_to_string(r.join(CONFIG))
                .unwrap()
                .contains("mia: si")
        );
    }

    /// H3 de la revision 1: si el `switch` falla tras tocar el arbol (un
    /// filtro `smudge` que falla al sacar la config la deja borrada), la
    /// vuelta atras borra la rama pero no dice `hecha`: sale `parada` en el
    /// paso `arbol`, con lo que restaurar.
    #[test]
    fn cambio_a_medias_no_dice_hecha() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-a-medias");
        let hash = hash_simulado(&g, &r);
        let atributos = d.join("atributos");
        std::fs::write(&atributos, ".taskcode/config.yml filter=falla\n").unwrap();
        let atributos = atributos.to_str().unwrap().replace('\\', "/");
        for (k, v) in [
            ("filter.falla.smudge", "exit 1"),
            ("filter.falla.clean", "cat"),
            ("filter.falla.required", "true"),
            ("core.attributesFile", atributos.as_str()),
        ] {
            sh(&d, &r, &["config", k, v]).unwrap();
        }
        let s = correr(&g, &r, &["--plan", &hash], SINT);
        assert_ne!(s.codigo, Resultado::Ok.codigo(), "{}", s.stdout);
        assert!(s.stdout.contains("vuelta-atras=parada"), "{}", s.stdout);
        assert!(s.stdout.contains("paso=arbol"), "{}", s.stdout);
        assert!(!s.stdout.contains("vuelta-atras=hecha"), "{}", s.stdout);
        assert!(
            s.stderr.contains("git restore .taskcode/config.yml"),
            "{}",
            s.stderr
        );
        assert_eq!(
            sh(&d, &r, &["branch", "--list", "actualizar/cadena"]).unwrap(),
            ""
        );
        assert_eq!(
            sh(&d, &r, &["symbolic-ref", "--short", "HEAD"]).unwrap(),
            "develop"
        );
    }

    /// C2 de TASK-227: con `HEAD` en la cadena y la rama previa borrada no
    /// hay a donde volver: `rama-previa-ausente`, sin tocar nada.
    #[test]
    fn deshacer_sin_rama_previa() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-sin-previa");
        assert_eq!(aplicar_cadena(&g, &r).codigo, Resultado::Ok.codigo());
        sh(&d, &r, &["branch", "-D", "develop"]).unwrap();
        let antes = huella_del_repo(&d, &r);
        let u = correr(&g, &r, &["--deshacer"], SINT);
        assert_eq!(u.codigo, Resultado::Rechazada.codigo(), "{}", u.stdout);
        assert!(
            u.stdout.contains("motivo=rama-previa-ausente"),
            "{}",
            u.stdout
        );
        assert_eq!(huella_del_repo(&d, &r), antes);
    }

    /// C2 de TASK-227: con el arbol sucio, `--plan` rechaza por
    /// `precondicion` sin escribir (la cadena pasa por `validar`).
    #[test]
    fn cadena_con_arbol_sucio_no_aplica() {
        let (d, g, r) = repo_con_tareas("c227-sucio");
        std::fs::write(r.join("suelto.txt"), "a medias\n").unwrap();
        let antes = huella_del_repo(&d, &r);
        let s = aplicar_cadena(&g, &r);
        assert_eq!(s.codigo, Resultado::Rechazada.codigo(), "{}", s.stdout);
        assert!(s.stdout.contains("motivo=precondicion"), "{}", s.stdout);
        assert_eq!(huella_del_repo(&d, &r), antes);
    }

    /// C3 de TASK-227: una segunda aplicacion dice `sin-cambios` y no crea
    /// commits ni mueve refs.
    #[test]
    fn segunda_aplicacion_sin_cambios() {
        use crate::git::prueba::sh;
        let (d, g, r) = repo_con_tareas("c227-segunda");
        let hash = hash_simulado(&g, &r);
        assert_eq!(
            correr(&g, &r, &["--plan", &hash], SINT).codigo,
            Resultado::Ok.codigo()
        );
        let commits = sh(&d, &r, &["rev-list", "--all", "--count"]).unwrap();
        let antes = huella_del_repo(&d, &r);
        let nuevo = hash_simulado(&g, &r);
        for h in [&hash, &nuevo] {
            let s = correr(&g, &r, &["--plan", h], SINT);
            assert_eq!(s.codigo, Resultado::SinCambios.codigo(), "{}", s.stdout);
            assert!(
                s.stdout
                    .starts_with("actualizar sin-cambios formato=3 plan="),
                "{}",
                s.stdout
            );
        }
        assert_eq!(
            sh(&d, &r, &["rev-list", "--all", "--count"]).unwrap(),
            commits
        );
        assert_eq!(huella_del_repo(&d, &r), antes);
    }

    /// H1 de la revision de TASK-226: la accion `config-formato` lleva el
    /// formato final y el hash de la config convertida (no el de la de
    /// partida), que es lo que ata el plan a lo que se escribe.
    #[test]
    fn config_formato_lleva_hash_y_formato() {
        let (_d, g, r) = repo_con_config("c227-hash", "---\nformato: 2\n");
        let s = correr(&g, &r, &["--simular"], SINT);
        let hash = distribucion::sha256::hex(b"---\nformato: 3\n");
        let linea = format!(
            "accion ruta=.taskcode/config.yml clase=config-formato dueno=taskcodetwo decision=escribir formato=3 hash={hash}\n"
        );
        assert!(s.stdout.contains(&linea), "{}", s.stdout);
    }

    /// H2 de la revision de TASK-226: una config `formato: 1` es de la 0.16
    /// y sigue su ruta; no entra en la cadena (`FORMATO_PRIMERO`).
    #[test]
    fn formato_1_sigue_la_ruta_016() {
        let (_d, g, r) = repo_con_config("c227-f1", "---\nformato: 1\n");
        let s = correr(&g, &r, &["--simular"], SINT);
        assert!(!s.stdout.contains("salto-no-soportado"), "{}", s.stdout);
        assert!(!s.stdout.contains("paso-formato"), "{}", s.stdout);
        assert!(s.stdout.contains("motivo=config-016"), "{}", s.stdout);
    }

    /// H3 de la revision de TASK-226: una tabla mal formada es
    /// `tabla-mal-formada`, no un `salto-no-soportado` que dice que falta un
    /// paso que si esta.
    #[test]
    fn tabla_mal_formada_tiene_su_motivo() {
        let (d, g, r) = repo_con_config("c227-mal", "---\nformato: 2\n");
        let antes = huella_del_repo(&d, &r);
        let doble = [cadena::prueba::PASO_2_3, cadena::prueba::PASO_2_3];
        let c = cadena::Cadena {
            pasos: &doble,
            actual: 3,
        };
        let s = correr(&g, &r, &["--simular"], &c);
        assert_eq!(s.codigo, Resultado::Rechazada.codigo(), "{}", s.stdout);
        assert!(
            s.stdout
                .starts_with("actualizar rechazada motivo=tabla-mal-formada desde=2 falta=2"),
            "{}",
            s.stdout
        );
        assert_eq!(huella_del_repo(&d, &r), antes);
    }
}
