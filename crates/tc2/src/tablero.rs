//! `tc2 board` y `tc2 status` (F3-5): el estado del equipo, quien lleva que
//! y que espera revision.
//!
//! Las dos ordenes solo leen. Salen de la misma [`situacion::calcular`] sobre
//! [`estado::leer_fresco`] que `next` y `roadmap` (misma foto y mismo
//! `commit=`): traen antes la rama de estado (F3-5b) y dicen la hora de la
//! ultima sincronizacion (`remoto=` y `sincronizado=`; sin red, lo ultimo
//! traido con un aviso en stderr y codigo 0). No escriben nada mas que
//! `origin/taskcodetwo/tareas` y la marca de sincronizacion.
//!
//! - `status --seguir` (F3-12): la linea de progreso de la tarea en curso,
//!   repetida al cambiar; la escribe [`crate::progreso::seguir`] desde
//!   `main.rs`. Aqui solo se rechaza con `--json`.
//! - `status [--json]`: una linea de equipo; no consulta la plataforma. Con
//!   `--json`, `status ok en-diseno=... en-curso=... en-revision=... listas=...
//!   commit=... remoto=... sincronizado=... pendientes=N [tareas=...]`. En
//!   texto, `· pendientes N` al final solo si N > 0.
//! - `board [--sin-plataforma] [--json]`: la vista completa por grupos (en
//!   diseno, en curso, en revision y listas para empezar), con ID, titulo,
//!   quien y PR; terminadas y descartadas solo como recuento.
//!
//! F3-10 (TASK-081): las dos cuentan como inactivas las tareas en curso o
//! en revision con `dias_sin_actividad` dias o mas sin actividad (filas de
//! transicion y commits de `origin/<rama>` tal como los conoce el clon):
//! `status` con `inactivas=N` (en texto, `· sin actividad N` si N > 0) y
//! `board` con `inactivas=` y la fila marcada. Si este clon tiene el
//! worktree de una tarea abierta que ya no lleva la persona de su cache de
//! identidad, `ya-no-tuyas=` y un aviso en stderr con quien la lleva ahora
//! (codigo 0).
//!
//! El texto ajeno (titulos, logins, asignados heredados) se sanea al
//! imprimirlo (F1-17, decision 8): sin caracteres de control ni de formato y
//! con longitud acotada.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use crate::Salida;
use crate::contrato::{Informe, Resultado, corto};
use crate::estado::{self, Fallo, Frescura, Local, SinGuardar};
use crate::git::Git;
use crate::grafo::Fase;
use crate::i18n::catalogo::cli as txt_cli;
use crate::i18n::catalogo::roadmap as txt_roadmap;
use crate::i18n::catalogo::tablero as txt;
use crate::i18n::{Idioma, Mensaje, Texto};
use crate::instalacion::Shell;
use crate::plataforma::{Personas, PrAbierto};
use crate::situacion::{self, Ficha, Quien, Situacion};
use crate::tarea::{ABIERTOS, EN_CURSO, EN_DISENO, EN_REVISION, TERMINADA};

/// Nombre de `board`.
pub const BOARD: &str = "board";
/// Nombre de `status`.
pub const STATUS: &str = "status";
/// `status --seguir` (F3-12): la linea de progreso, repetida al cambiar
/// ([`crate::progreso::seguir`], desde `main.rs`).
pub const SEGUIR: &str = "--seguir";

/// Tareas por grupo en la linea de `status` (las demas, `+N`).
pub const K_STATUS: usize = 3;
/// Caracteres como mucho de un titulo impreso.
const MAX_TITULO: usize = 60;
/// Caracteres como mucho de un «quien» impreso.
const MAX_QUIEN: usize = 40;

/// Una tarea de un grupo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fila {
    /// ID.
    pub id: String,
    /// Titulo, tal cual (se sanea al imprimir).
    pub titulo: String,
    /// Quien la lleva.
    pub quien: Quien,
    /// Su rama, si la tiene.
    pub rama: Option<String>,
}

/// Lo que se ve del equipo sobre un estado.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tablero {
    /// Commit de la foto del estado (12 caracteres).
    pub commit: String,
    /// En diseno, en el orden de trabajo.
    pub en_diseno: Vec<Fila>,
    /// En curso, en el orden de trabajo.
    pub en_curso: Vec<Fila>,
    /// En revision, en el orden de trabajo.
    pub en_revision: Vec<Fila>,
    /// Listas para empezar, en el orden de `next`.
    pub listas: Vec<Fila>,
    /// Cuantas terminadas.
    pub terminadas: usize,
    /// Cuantas descartadas.
    pub descartadas: usize,
    /// Carpetas con un `tarea.md` que no se entiende.
    pub ilegibles: Vec<String>,
    /// Hora de la ultima sincronizacion para el texto (`None`: no se
    /// ensena, sin `origin`).
    pub sincronizado: Option<String>,
    /// En curso o en revision sin actividad desde hace el umbral o mas
    /// (F3-10, C9): ID y dias completos.
    pub inactivas: BTreeMap<String, u64>,
}

impl Tablero {
    /// Los cuatro grupos con su clave de contrato y su titulo (del
    /// catalogo: el texto sin `--json` va en el idioma de la persona).
    pub fn grupos(&self) -> [(&'static str, &'static Texto, &[Fila]); 4] {
        [
            (EN_DISENO, &txt::GRUPO_EN_DISENO, &self.en_diseno),
            (EN_CURSO, &txt::GRUPO_EN_CURSO, &self.en_curso),
            (EN_REVISION, &txt::GRUPO_EN_REVISION, &self.en_revision),
            ("listas", &txt::GRUPO_LISTAS, &self.listas),
        ]
    }

    /// Todas las filas, grupo tras grupo.
    pub fn filas(&self) -> impl Iterator<Item = &Fila> {
        self.en_diseno
            .iter()
            .chain(&self.en_curso)
            .chain(&self.en_revision)
            .chain(&self.listas)
    }
}

/// El tablero de `s` (funcion pura): las listas de `next` repartidas por
/// estado, con el «quien» de `roadmap` ([`situacion::quien`]).
pub fn tablero(s: &Situacion, personas: &Personas, commit: &str) -> Tablero {
    // Si un ID se repite, vale el primero (como en `roadmap`).
    let mut fichas: BTreeMap<&str, &Ficha> = BTreeMap::new();
    for f in &s.fichas {
        fichas.entry(f.nodo.id.as_str()).or_insert(f);
    }
    let fila = |id: &String| -> Option<Fila> {
        let f = fichas.get(id.as_str())?;
        Some(Fila {
            id: id.clone(),
            titulo: f.titulo.clone(),
            quien: situacion::quien(f.asignado.as_ref(), personas),
            rama: f.rama.clone(),
        })
    };
    let mut t = Tablero {
        commit: commit.to_owned(),
        ilegibles: s.ilegibles.clone(),
        ..Tablero::default()
    };
    for id in &s.en_marcha {
        let estado = fichas.get(id.as_str()).and_then(|f| f.nodo.estado());
        let grupo = match estado {
            Some(EN_DISENO) => &mut t.en_diseno,
            Some(EN_CURSO) => &mut t.en_curso,
            Some(EN_REVISION) => &mut t.en_revision,
            _ => continue,
        };
        grupo.extend(fila(id));
    }
    t.listas = s.listas.iter().filter_map(fila).collect();
    for f in fichas.values() {
        match &f.nodo.fase {
            Fase::Viva(e) if e == TERMINADA => t.terminadas += 1,
            Fase::Descartada => t.descartadas += 1,
            _ => {}
        }
    }
    t
}

/// Las tareas en curso o en revision de `t` sin actividad desde hace
/// `umbral` dias o mas en `ahora` (F3-10, D2a): la actividad es la de
/// [`crate::ciclo::liberar::actividad_conocida`] (la misma regla que
/// `liberar` y `reasignar`) con el commit de `origin/<rama>` de `fechas`
/// tal como la conoce el clon (sin traer: avisa de mas, nunca de menos).
/// Una tarea sin ninguna fecha no se marca: no se sabe.
pub fn inactivas(
    s: &Situacion,
    t: &Tablero,
    fechas: &BTreeMap<String, u64>,
    ahora: u64,
    umbral: u64,
) -> BTreeMap<String, u64> {
    let mut v = BTreeMap::new();
    for f in t.en_curso.iter().chain(&t.en_revision) {
        let Some(ficha) = s.fichas.iter().find(|x| x.nodo.id == f.id) else {
            continue;
        };
        let rama = ficha.rama.as_ref().and_then(|r| fechas.get(r)).copied();
        if let Some(a) =
            crate::ciclo::liberar::actividad_conocida(ficha.ultima_transicion, rama, ahora)
        {
            let d = situacion::dias_sin_actividad(a, ahora);
            if d >= umbral {
                v.insert(f.id.clone(), d);
            }
        }
    }
    v
}

/// Las tareas abiertas con worktree en este clon que ya no lleva la persona
/// de la cache de identidad (F3-10, D5a: el aviso al dueno anterior sin
/// plataforma), con quien la lleva ahora. Sin cache o sin worktrees, nada.
/// Solo lee: la cache sin comprobar su vigencia y `git worktree list`.
fn ya_no_tuyas(
    g: &Git,
    dir: &Path,
    op: &str,
    s: &Situacion,
    personas: &Personas,
) -> Vec<(String, Quien)> {
    let Ok(principal) = crate::git::localizar_principal(g, dir) else {
        return Vec::new();
    };
    let Ok(comun) = crate::git::estado::dir_comun(g, &principal, op) else {
        return Vec::new();
    };
    let Some(yo) = crate::identidad::Cache::en(&comun).leer() else {
        return Vec::new();
    };
    let Ok(wts) = crate::git::worktrees(g, &principal, op) else {
        return Vec::new();
    };
    let carpeta = principal.join(crate::git::CARPETA_WORKTREES);
    let mut v = Vec::new();
    for w in wts {
        let Some(id) = w
            .ruta
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|id| crate::git::misma_ruta(&w.ruta, &carpeta.join(id)))
        else {
            continue;
        };
        let Some(f) = s.fichas.iter().find(|f| f.nodo.id == id) else {
            continue;
        };
        if !f.nodo.estado().is_some_and(|e| ABIERTOS.contains(&e)) {
            continue;
        }
        let mia = f
            .asignado
            .clone()
            .map(|a| crate::identidad::convertir_heredado(a, personas))
            .is_some_and(|a| a.la_lleva(yo.cuenta.id));
        if !mia {
            v.push((
                id.to_owned(),
                situacion::quien(f.asignado.as_ref(), personas),
            ));
        }
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

/// El aviso de cada tarea que ya no es tuya, para stderr.
fn avisos_ya_no_tuyas(v: &[(String, Quien)]) -> Vec<Mensaje> {
    v.iter()
        .map(|(id, q)| {
            let m = match q {
                Quien::Nadie => Mensaje::nuevo(&txt::AVISO_YA_NO_TUYA_LIBRE),
                q => Mensaje::nuevo(&txt::AVISO_YA_NO_TUYA).con("quien", quien_impreso(q)),
            };
            m.con("id", id.as_str())
                .con("ruta", crate::git::worktree_relativo(id))
        })
        .collect()
}

/// Texto ajeno listo para imprimir (F1-17, decision 8): sin caracteres de
/// control ni de formato (bidi, anchura cero), espacios juntados y como
/// mucho `max` caracteres (con `…` si se corta). Los de formato son los de
/// [`crate::dato::es_de_formato`].
pub fn sanear(t: &str, max: usize) -> String {
    let limpio: String = t
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .filter(|c| !crate::dato::es_de_formato(*c))
        .collect();
    let limpio = limpio.split_whitespace().collect::<Vec<_>>().join(" ");
    if limpio.chars().count() <= max {
        return limpio;
    }
    let mut corto: String = limpio.chars().take(max.saturating_sub(1)).collect();
    corto.push('…');
    corto
}

/// El «quien» impreso de una fila.
fn quien_impreso(q: &Quien) -> String {
    sanear(&q.texto(), MAX_QUIEN)
}

/// IDs de unas filas.
fn ids(v: &[Fila]) -> Vec<String> {
    v.iter().map(|f| f.id.clone()).collect()
}

/// La linea de `status` sin `--json`, en `idioma`: los grupos con tareas,
/// `K_STATUS` por grupo como mucho y `+N` con las demas, y el commit.
pub fn linea_status(t: &Tablero, idioma: Idioma) -> String {
    let mut partes = Vec::new();
    for (_, titulo, filas) in t.grupos() {
        if filas.is_empty() {
            continue;
        }
        let mut v: Vec<String> = filas
            .iter()
            .take(K_STATUS)
            .map(|f| match f.quien {
                Quien::Nadie => f.id.clone(),
                ref q => format!("{} {}", f.id, quien_impreso(q)),
            })
            .collect();
        if filas.len() > K_STATUS {
            v.push(format!("+{}", filas.len() - K_STATUS));
        }
        partes.push(format!(
            "{}: {}",
            titulo.en_idioma(idioma).to_lowercase(),
            v.join(", ")
        ));
    }
    if partes.is_empty() {
        partes.push(txt::NADA_EN_MARCHA.en_idioma(idioma).to_owned());
    }
    // `commit` es el nombre de la clave del contrato: igual en los dos.
    partes.push(format!("commit {}", t.commit));
    if let Some(s) = &t.sincronizado {
        partes.push(
            Mensaje::nuevo(&txt::SINCRONIZADO)
                .con("hora", s.as_str())
                .texto(idioma),
        );
    }
    partes.join(" · ")
}

/// El texto de `board` en `idioma`: un apartado por grupo con ID, titulo,
/// quien y PR, y el recuento de terminadas y descartadas. `pr` da la celda
/// del PR de cada fila (`None`: sin columna).
pub fn texto_board(
    t: &Tablero,
    plataforma: &str,
    pr: Option<&dyn Fn(&Fila) -> String>,
    idioma: Idioma,
) -> String {
    let mut o = Mensaje::nuevo(&txt::CABECERA_BOARD)
        .con("commit", t.commit.as_str())
        .con("plataforma", plataforma)
        .texto(idioma);
    if let Some(s) = &t.sincronizado {
        let m = Mensaje::nuevo(&txt::SINCRONIZADO).con("hora", s.as_str());
        let _ = write!(o, " · {}", m.texto(idioma));
    }
    o.push('\n');
    for (_, titulo, filas) in t.grupos() {
        let _ = writeln!(o, "\n{} ({})", titulo.en_idioma(idioma), filas.len());
        if filas.is_empty() {
            let _ = writeln!(o, "  {}", txt::GRUPO_VACIO.en_idioma(idioma));
            continue;
        }
        let celdas: Vec<[String; 4]> = filas
            .iter()
            .map(|f| {
                [
                    f.id.clone(),
                    sanear(&f.titulo, MAX_TITULO),
                    quien_impreso(&f.quien),
                    pr.map(|p| p(f)).unwrap_or_default(),
                ]
            })
            .collect();
        let ancho = |i: usize| {
            celdas
                .iter()
                .map(|c| c[i].chars().count())
                .max()
                .unwrap_or(0)
        };
        let (a0, a1, a2) = (ancho(0), ancho(1), ancho(2));
        for c in &celdas {
            let mut l = format!(
                "  {}  {}  {}",
                rellenar(&c[0], a0),
                rellenar(&c[1], a1),
                rellenar(&c[2], a2)
            );
            if pr.is_some() {
                l.push_str("  ");
                l.push_str(&c[3]);
            }
            if let Some(d) = t.inactivas.get(&c[0]) {
                let m = Mensaje::nuevo(&txt::SIN_ACTIVIDAD_HACE).con("dias", d.to_string());
                let _ = write!(l, "  {}", m.texto(idioma));
            }
            o.push_str(l.trim_end());
            o.push('\n');
        }
    }
    let recuento = Mensaje::nuevo(&txt::RECUENTO_CERRADAS)
        .con("terminadas", t.terminadas.to_string())
        .con("descartadas", t.descartadas.to_string());
    let _ = writeln!(o, "\n{}", recuento.texto(idioma));
    if !t.ilegibles.is_empty() {
        // Son nombres de carpeta ajenos: se sanean como el resto (TASK-124).
        let v: Vec<String> = t.ilegibles.iter().map(|x| sanear(x, MAX_QUIEN)).collect();
        let m = Mensaje::nuevo(&txt::ILEGIBLES).con("ids", v.join(", "));
        let _ = writeln!(o, "{}", m.texto(idioma));
    }
    o
}

fn rellenar(t: &str, ancho: usize) -> String {
    let n = t.chars().count();
    format!("{t}{}", " ".repeat(ancho.saturating_sub(n)))
}

/// Aviso: la lista de personas existe y no se pudo leer.
const PERSONAS_ILEGIBLES: &str = "personas-ilegibles";

/// Lo leido para `status`, `board` y `espejo`.
pub(crate) struct Leido {
    /// El tablero, con la hora para el texto.
    pub(crate) tablero: Tablero,
    /// Avisos de personas.
    avisos: Vec<&'static str>,
    /// La lista de personas de la base.
    pub(crate) personas: Personas,
    /// La frescura de la lectura.
    pub(crate) frescura: Frescura,
    /// Lo del propio clon, si se pidio (solo `status`).
    local: Option<Local>,
    /// Cuando se leyo, para el «hace N».
    pub(crate) ahora: u64,
    /// Las tareas con worktree en este clon que ya no son de quien lo usa.
    ya_no_tuyas: Vec<(String, Quien)>,
    /// Lo que falta o cambio en `tareas/` respecto a su `HEAD` (TASK-229).
    sin_guardar: Option<SinGuardar>,
    /// El commit leido de la rama de estado (TASK-259: de ahi lee `board`
    /// los lotes de `approve`).
    sha: Option<String>,
}

/// Lo que `status` y `board` anaden al informe y a los avisos cuando `tareas/`
/// tiene cambios sin guardar: la clave `tareas-sin-guardar=N` y el aviso con
/// el arreglo (TASK-229).
fn anotar_sin_guardar(i: Informe, s: Option<&SinGuardar>, avisos: &mut Vec<Mensaje>) -> Informe {
    let Some(s) = s else {
        return i;
    };
    avisos.push(
        Mensaje::nuevo(&txt::AVISO_TAREAS_SIN_GUARDAR)
            .con("carpeta", estado::CARPETA)
            .con("borrados", s.borrados.len().to_string())
            .con("modificados", s.modificados.len().to_string())
            .con("arreglo", s.arreglo(Shell::del_proceso())),
    );
    i.con("tareas-sin-guardar", s.total().to_string())
}

/// Lo que `board` anade por los lotes de `approve` recientes (TASK-259,
/// D6): la clave `lotes-recientes=<id12>:<hechas>/<n>,...` y un aviso por
/// lote. Lectura auxiliar, como las fechas: si falla no se avisa ni se
/// rompe la orden (el `no-comprobado` lo da `doctor`).
fn anotar_lotes(i: Informe, e: &Entorno<'_>, l: &Leido, avisos: &mut Vec<Mensaje>) -> Informe {
    let Some(sha) = l.sha.as_deref() else {
        return i;
    };
    let lotes = crate::git::estado::lotes_recientes(e.git, e.dir, sha).unwrap_or_default();
    if lotes.is_empty() {
        return i;
    }
    avisos.extend(lotes.iter().map(|lote| {
        let ids: Vec<String> = lote.tareas.iter().map(|t| sanear(t, MAX_QUIEN)).collect();
        Mensaje::nuevo(&txt::AVISO_LOTES_RECIENTES)
            .con("lote", corto(&lote.id))
            .con("origen", lote.origen.texto())
            .con("hechas", lote.tareas.len().to_string())
            .con("n", lote.n.to_string())
            .con("cuando", crate::fecha::instante(lote.instante))
            .con("quien", sanear(&lote.login, MAX_QUIEN))
            .con("ids", ids.join(", "))
    }));
    i.con_lista(
        "lotes-recientes",
        lotes
            .iter()
            .map(crate::git::estado::LoteReciente::clave)
            .collect(),
    )
}

/// El tablero del estado que conoce el clon de `dir` tras traer la rama de
/// estado (F3-5b), con los avisos de personas. Sin rama de estado,
/// `rechazada motivo=sin-rama-de-estado`.
pub(crate) fn tablero_en(g: &Git, dir: &Path, op: &str, con_local: bool) -> Result<Leido, Informe> {
    let ahora = crate::fecha::ahora();
    let (vista, frescura) =
        estado::leer_fresco(g, dir, ahora).map_err(|i: Informe| i.renombrado(op))?;
    let local = if con_local {
        Some(estado::local_de(g, &vista).map_err(|i: Informe| i.renombrado(op))?)
    } else {
        None
    };
    let sha = vista.commit().map(str::to_owned);
    let commit = vista.commit().map(corto).unwrap_or_default();
    let s = situacion::calcular(&vista).map_err(|f: Fallo| f.informe(op))?;
    let (personas, ilegibles) = crate::roadmap::personas_y_aviso(g, dir);
    let avisos = if ilegibles {
        vec![PERSONAS_ILEGIBLES]
    } else {
        Vec::new()
    };
    let mut t = tablero(&s, &personas, &commit);
    t.sincronizado = frescura.en_texto();
    // F3-10: sin red y sin escribir nada; un fallo deja sin marcas.
    let fechas = crate::git::fechas_de_ramas(g, dir, op).unwrap_or_default();
    // Una configuracion que no vale tampoco marca (no cae al umbral de por
    // defecto); `doctor` la senala.
    if let Ok(umbral) = crate::ciclo::umbral_de_inactividad(g, dir, op) {
        t.inactivas = inactivas(&s, &t, &fechas, ahora, umbral);
    }
    let ya_no_tuyas = ya_no_tuyas(g, dir, op, &s, &personas);
    // Lectura auxiliar, como las fechas: si falla no se avisa ni se rompe la
    // orden (el `no-comprobado` lo da `doctor`).
    let sin_guardar = estado::cambios_sin_guardar(g, dir).unwrap_or_default();
    Ok(Leido {
        tablero: t,
        avisos,
        personas,
        frescura,
        local,
        ahora,
        ya_no_tuyas,
        sin_guardar,
        sha,
    })
}

// La conexion con la plataforma vive en `identidad` desde F3-8 (la usan
// `board` y `doctor`); se reexporta para no cambiar la API de `board`.
pub use crate::identidad::{Conectada, Conectar, Consulta, conectar_produccion};

/// Lo que necesitan las dos ordenes del entorno.
pub struct Entorno<'a> {
    /// Carpeta desde la que se lanza.
    pub dir: &'a Path,
    /// Puerto Git.
    pub git: &'a Git,
    /// Construye el adaptador; solo lo llama `board` (C3c: `status` no).
    pub conectar: &'a Conectar<'a>,
}

/// El PR de cada tarea y los avisos (C3b).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cruce {
    /// `ID -> (numero, borrador)` de las filas con PR abierto.
    pub pr: BTreeMap<String, (u64, bool)>,
    /// En revision sin un PR abierto listo (sin PR o solo en borrador).
    pub revision_sin_pr: Vec<String>,
    /// En diseno, en curso o lista con un PR abierto listo (no borrador).
    pub pr_sin_revision: Vec<String>,
}

/// Casa cada fila con el PR abierto de su rama (`head.ref == rama`; con
/// varios, el que no es borrador y, entre esos, el de numero menor;
/// TASK-124). Una tarea sin rama no casa.
pub fn cruzar(t: &Tablero, prs: &[PrAbierto]) -> Cruce {
    let mut c = Cruce::default();
    for f in t.filas() {
        let pr = f.rama.as_deref().and_then(|r| {
            prs.iter()
                .filter(|p| p.rama == r)
                .min_by_key(|p| (p.borrador, p.numero))
        });
        if let Some(p) = pr {
            c.pr.insert(f.id.clone(), (p.numero, p.borrador));
        }
    }
    let listo = |id: &str| c.pr.get(id).is_some_and(|(_, borrador)| !borrador);
    c.revision_sin_pr = t
        .en_revision
        .iter()
        .filter(|f| !listo(&f.id))
        .map(|f| f.id.clone())
        .collect();
    c.pr_sin_revision = t
        .en_diseno
        .iter()
        .chain(&t.en_curso)
        .chain(&t.listas)
        .filter(|f| listo(&f.id))
        .map(|f| f.id.clone())
        .collect();
    c
}

/// `status [--json]` (sin `--json`, que quita `lib.rs`). No consulta nunca
/// la plataforma.
pub fn orden_status(args: &[String], json: bool, idioma: Idioma, e: &Entorno<'_>) -> Salida {
    // F3-12: `status --seguir` lo atiende `main.rs` (escribe a trozos); aqui
    // solo llega con `--json` o desde la biblioteca, y se rechaza.
    if args.iter().any(|a| a == SEGUIR) {
        let motivo = if json {
            "seguir-con-json"
        } else {
            "seguir-sin-terminal"
        };
        return Informe::nuevo(STATUS, Resultado::Uso)
            .con("motivo", motivo)
            .diagnostico(&txt::USO_STATUS)
            .salida_en(json, idioma);
    }
    if !args.is_empty() {
        return Informe::nuevo(STATUS, Resultado::Uso)
            .con("motivo", "argumentos-de-mas")
            .diagnostico(&txt::USO_STATUS)
            .salida_en(json, idioma);
    }
    match status_en(e, idioma) {
        Ok((linea, i, avisos)) => {
            let s = if json {
                i.salida_en(true, idioma)
            } else {
                Salida {
                    codigo: 0,
                    stdout: format!("{linea}\n"),
                    stderr: String::new(),
                }
            };
            s.con_avisos(
                &textos(&avisos, crate::idioma_de_avisos(json, idioma)),
                json,
            )
        }
        Err(i) => i.salida_en(json, idioma),
    }
}

/// Los textos de unos mensajes, para [`Salida::con_avisos`].
pub fn textos(avisos: &[Mensaje], idioma: Idioma) -> Vec<String> {
    avisos.iter().map(|m| m.texto(idioma)).collect()
}

/// `status` sobre el estado recien traido: la linea de texto (en
/// `idioma`), el informe y los avisos para stderr (la frescura si no se pudo
/// traer y `tareas/`).
pub fn status_en(
    e: &Entorno<'_>,
    idioma: Idioma,
) -> Result<(String, Informe, Vec<Mensaje>), Informe> {
    let l = tablero_en(e.git, e.dir, STATUS, true)?;
    let t = &l.tablero;
    let mut i = Informe::nuevo(STATUS, Resultado::Ok);
    for (clave, _, filas) in t.grupos() {
        i = i.con_lista(clave, ids(filas));
    }
    i = i.con("commit", t.commit.clone());
    if !t.ilegibles.is_empty() {
        i = i.con_lista("ilegibles", t.ilegibles.clone());
    }
    i = l.frescura.anotar(i);
    let mut avisos: Vec<Mensaje> = l.frescura.aviso(l.ahora).into_iter().collect();
    let mut linea = linea_status(t, idioma);
    if let Some(local) = l.local {
        i = i.con("pendientes", local.pendientes.to_string());
        // En texto solo si hay alguna: es lo que falta por publicar.
        if local.pendientes > 0 {
            let m = Mensaje::nuevo(&txt::PENDIENTES).con("n", local.pendientes.to_string());
            let _ = write!(linea, " · {}", m.texto(idioma));
        }
        if let Some(tareas) = local.tareas {
            i = i.con("tareas", tareas);
            let m = if tareas == "diverge" {
                Mensaje::nuevo(&txt::AVISO_TAREAS_DIVERGE).con("rama", estado::RAMA)
            } else {
                Mensaje::nuevo(&txt::AVISO_TAREAS_CON_CAMBIOS)
            };
            avisos.push(m.con("carpeta", estado::CARPETA));
        }
    }
    // F3-10: las que llevan el umbral sin actividad (en texto, solo si hay
    // alguna) y las que ya no son de quien usa este clon.
    i = i.con("inactivas", t.inactivas.len().to_string());
    if !t.inactivas.is_empty() {
        let m = Mensaje::nuevo(&txt::SIN_ACTIVIDAD).con("n", t.inactivas.len().to_string());
        let _ = write!(linea, " · {}", m.texto(idioma));
    }
    if !l.ya_no_tuyas.is_empty() {
        i = i.con_lista(
            "ya-no-tuyas",
            l.ya_no_tuyas.iter().map(|(id, _)| id.clone()).collect(),
        );
        avisos.extend(avisos_ya_no_tuyas(&l.ya_no_tuyas));
    }
    let i = anotar_sin_guardar(i, l.sin_guardar.as_ref(), &mut avisos);
    Ok((linea, i, avisos))
}

/// Que hace `board` con la plataforma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    /// La consulta (por defecto).
    ConPlataforma,
    /// `--sin-plataforma`: no la consulta.
    SinPlataforma,
}

/// `board [--sin-plataforma] [--json]` (sin `--json`, que quita `lib.rs`).
/// El texto va a stdout y los avisos tras el, con codigo 0.
pub fn orden_board(args: &[String], json: bool, idioma: Idioma, e: &Entorno<'_>) -> Salida {
    let modo = match args {
        [] => Modo::ConPlataforma,
        [a] if a == "--sin-plataforma" => Modo::SinPlataforma,
        _ => {
            return Informe::nuevo(BOARD, Resultado::Uso)
                .con("motivo", "argumentos")
                .diagnostico(&txt::USO_BOARD)
                .salida_en(json, idioma);
        }
    };
    // El `texto=` del `--json` sigue en espanol fijo (C1 de TASK-032: el
    // JSON es el mismo en todos los idiomas); sin `--json`, el de la persona.
    let idioma_texto = if json { Idioma::Es } else { idioma };
    match board_en(e, modo, idioma_texto) {
        Ok((texto, i, de_frescura)) => {
            let ia = crate::idioma_de_avisos(json, idioma);
            let mut avisos: Vec<String> =
                texto_de_avisos(&i, ia).lines().map(str::to_owned).collect();
            avisos.extend(textos(&de_frescura, ia));
            let s = if json {
                i.con("texto", texto).salida_en(true, idioma)
            } else {
                Salida {
                    codigo: 0,
                    stdout: texto,
                    stderr: String::new(),
                }
            };
            s.con_avisos(&avisos, json)
        }
        Err(i) => i.salida_en(json, idioma),
    }
}

/// `board` sobre el estado recien traido: el texto (en `idioma`), el
/// informe (sin `texto=`, con `remoto=` y `sincronizado=`) y el aviso de
/// frescura para stderr, si lo hay.
pub fn board_en(
    e: &Entorno<'_>,
    modo: Modo,
    idioma: Idioma,
) -> Result<(String, Informe, Vec<Mensaje>), Informe> {
    // El estado primero: si no hay rama de estado, no se habla con nadie.
    let l = tablero_en(e.git, e.dir, BOARD, false)?;
    let consulta = match modo {
        Modo::SinPlataforma => Consulta::NoConsultada,
        Modo::ConPlataforma => match (e.conectar)(&l.personas) {
            Ok(c) => match c.plataforma.prs_abiertos(c.rol) {
                Ok(prs) => Consulta::Hecha(prs),
                Err(i) => Consulta::de_fallo(&i),
            },
            Err(c) => c,
        },
    };
    let (texto, mut i) = board_de(&l.tablero, &consulta, &l.avisos, idioma);
    let mut avisos: Vec<Mensaje> = l.frescura.aviso(l.ahora).into_iter().collect();
    if !l.ya_no_tuyas.is_empty() {
        i = i.con_lista(
            "ya-no-tuyas",
            l.ya_no_tuyas.iter().map(|(id, _)| id.clone()).collect(),
        );
        avisos.extend(avisos_ya_no_tuyas(&l.ya_no_tuyas));
    }
    let i = anotar_lotes(i, e, &l, &mut avisos);
    let i = anotar_sin_guardar(i, l.sin_guardar.as_ref(), &mut avisos);
    Ok((texto, l.frescura.anotar(i), avisos))
}

/// Texto (en `idioma`) e informe de `board` para un tablero y lo que se
/// supo de la plataforma (funcion pura, C3b y C3c).
pub fn board_de(
    t: &Tablero,
    consulta: &Consulta,
    avisos: &[&str],
    idioma: Idioma,
) -> (String, Informe) {
    let cruce = match consulta {
        Consulta::Hecha(prs) => Some(cruzar(t, prs)),
        _ => None,
    };
    let celda = |f: &Fila| -> String {
        match cruce.as_ref().and_then(|c| c.pr.get(&f.id)) {
            Some((n, true)) => Mensaje::nuevo(&txt::PR_BORRADOR)
                .con("numero", n.to_string())
                .texto(idioma),
            Some((n, false)) => format!("#{n}"),
            None => "—".to_owned(),
        }
    };
    let texto = texto_board(
        t,
        consulta.nombre(),
        cruce.as_ref().map(|_| &celda as &dyn Fn(&Fila) -> String),
        idioma,
    );
    (
        texto,
        informe_board(t, consulta.nombre(), cruce.as_ref(), avisos),
    )
}

/// El cuerpo del issue de `tc2 espejo` (F8-4, funcion pura): la marca, una
/// linea que dice de donde sale y el texto de `board` en `idioma`, sin la
/// hora de sincronizacion ni las marcas de inactividad (cambian sin que
/// cambie el estado y reescribirian el issue en cada ejecucion).
pub fn cuerpo_espejo(t: &Tablero, consulta: &Consulta, idioma: Idioma) -> String {
    let limpio = Tablero {
        sincronizado: None,
        inactivas: BTreeMap::new(),
        ..t.clone()
    };
    let (texto, _) = board_de(&limpio, consulta, &[], idioma);
    // La valla, mas larga que cualquier racha de comillas de un titulo: un
    // titulo con tres no cierra el bloque.
    let racha = texto.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let valla = "`".repeat(racha.max(2) + 1);
    format!(
        "{}
{}

{valla}text
{texto}{valla}
",
        crate::plataforma::MARCA_ESPEJO,
        Mensaje::nuevo(&txt::FUENTE_ESPEJO).texto(idioma),
    )
}

fn informe_board(t: &Tablero, plataforma: &str, cruce: Option<&Cruce>, avisos: &[&str]) -> Informe {
    let mut i = Informe::nuevo(BOARD, Resultado::Ok)
        .con("commit", t.commit.clone())
        .con("plataforma", plataforma);
    for (clave, _, filas) in t.grupos() {
        i = i.con_lista(clave, ids(filas));
    }
    let quien: Vec<String> = t
        .filas()
        .filter(|f| f.quien != Quien::Nadie)
        .map(|f| format!("{}:{}", f.id, quien_impreso(&f.quien)))
        .collect();
    i = i.con_lista("quien", quien);
    // Sin consulta hecha no hay pendientes que avisar (C3c).
    if let Some(c) = cruce {
        let con_pr: Vec<&Fila> = t.filas().filter(|f| c.pr.contains_key(&f.id)).collect();
        let prs = con_pr
            .iter()
            .filter_map(|f| c.pr.get(&f.id).map(|(n, _)| format!("{}#{n}", f.id)))
            .collect();
        i = i.con_lista("prs", prs);
        let borradores: Vec<String> = con_pr
            .iter()
            .filter(|f| c.pr.get(&f.id).is_some_and(|(_, b)| *b))
            .map(|f| f.id.clone())
            .collect();
        for (clave, v) in [
            ("borradores", borradores),
            ("revision-sin-pr", c.revision_sin_pr.clone()),
            ("pr-sin-revision", c.pr_sin_revision.clone()),
        ] {
            if !v.is_empty() {
                i = i.con_lista(clave, v);
            }
        }
    }
    if !t.inactivas.is_empty() {
        i = i.con_lista("inactivas", t.inactivas.keys().cloned().collect());
    }
    i = i
        .con("terminadas", t.terminadas.to_string())
        .con("descartadas", t.descartadas.to_string());
    if !t.ilegibles.is_empty() {
        i = i.con_lista("ilegibles", t.ilegibles.clone());
    }
    if !avisos.is_empty() {
        i = i.con_lista("avisos", avisos.iter().map(|a| (*a).to_owned()).collect());
    }
    i
}

/// Los avisos de un informe de `board`, una linea cada uno, para stderr.
fn texto_de_avisos(i: &Informe, idioma: Idioma) -> String {
    let mut s = String::new();
    let mut linea = |m: Mensaje| {
        s.push_str(&m.texto(idioma));
        s.push('\n');
    };
    let lista = |clave: &str| -> Vec<String> {
        i.claves
            .iter()
            .find_map(|(k, v)| match v {
                crate::contrato::Valor::Lista(l) if k == clave => Some(l.clone()),
                _ => None,
            })
            .unwrap_or_default()
    };
    let plataforma = match i.valor("plataforma") {
        Some("no-configurada") => Some(&txt::AVISO_PLATAFORMA_NO_CONFIGURADA),
        Some("api-otro-host") => Some(&txt::AVISO_PLATAFORMA_API_OTRO_HOST),
        Some("sin-credenciales") => Some(&txt::AVISO_PLATAFORMA_SIN_CREDENCIALES),
        Some("sin-red") => Some(&txt::AVISO_PLATAFORMA_SIN_RED),
        Some("error") => Some(&txt::AVISO_PLATAFORMA_ERROR),
        _ => None,
    };
    if let Some(m) = plataforma {
        linea(Mensaje::nuevo(m));
    }
    for (clave, m) in [
        ("revision-sin-pr", &txt::AVISO_REVISION_SIN_PR),
        ("pr-sin-revision", &txt::AVISO_PR_SIN_REVISION),
    ] {
        let v = lista(clave);
        if !v.is_empty() {
            linea(Mensaje::nuevo(m).con("ids", v.join(", ")));
        }
    }
    if lista("avisos").iter().any(|a| a == PERSONAS_ILEGIBLES) {
        linea(Mensaje::nuevo(&txt_roadmap::AVISO_PERSONAS_ILEGIBLES));
    }
    s
}

/// La carpeta actual, o el error de no poder leerla.
pub fn carpeta_actual(op: &str) -> Result<std::path::PathBuf, Informe> {
    std::env::current_dir().map_err(|e| {
        Informe::nuevo(op, Resultado::Error)
            .diagnostico(Mensaje::nuevo(&txt_cli::CARPETA_ACTUAL).con("error", e.to_string()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plataforma::prueba::{Doble, Parcial};
    use crate::plataforma::{Paso, Plataforma, Rol};
    use crate::roadmap::tests::{estado_de_referencia, personas, v2};

    const COMMIT: &str = "0123456789ab";

    /// Valor de lista de `clave=` en una linea de contrato.
    fn lista(linea: &str, clave: &str) -> Vec<String> {
        linea
            .split(' ')
            .find_map(|kv| kv.strip_prefix(clave)?.strip_prefix('='))
            .unwrap_or_default()
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// La celda «Con quien» de `id` en las tablas de en curso y en revision
    /// de un ROADMAP.
    fn quien_del_roadmap(roadmap: &str, id: &str) -> Option<String> {
        let prefijo = format!("| {id} | ");
        roadmap
            .lines()
            .filter(|l| l.starts_with(&prefijo))
            // Las tablas de en marcha: | Tarea | Titulo | Con quien | Hito | Depende de |
            .find(|l| l.split(" | ").nth(3).is_some_and(|h| h.starts_with('H')))
            .and_then(|l| l.split(" | ").nth(2).map(str::to_owned))
    }

    /// C3a: sobre el mismo estado, las listas de `board` son las de `next`
    /// (en diseno + en curso + en revision = `en-marcha`, en su orden;
    /// `listas` igual), el «quien» es el texto de `roadmap` y `commit=` es el
    /// mismo.
    #[test]
    fn board_next_y_roadmap_dicen_lo_mismo() {
        // TASK-124 (C3): una segunda lista, para que el orden de `listas`
        // se distinga.
        let mut e = estado_de_referencia();
        e.0.insert(
            "TASK-013/tarea.md".to_owned(),
            v2("TASK-013", "Otra lista", 2, "planificada", &[], None),
        );
        let s = situacion::calcular(&e);
        assert!(s.is_ok(), "{s:?}");
        let Ok(s) = s else { return };
        let t = tablero(&s, &personas(), COMMIT);
        let next = crate::siguiente::informe_de(&e, COMMIT).map(|i| i.linea());
        assert!(next.is_ok(), "{next:?}");
        let Ok(next) = next else { return };
        let board = board_de(&t, &Consulta::NoConsultada, &[], Idioma::Es)
            .1
            .linea();
        let mut en_marcha: Vec<(usize, String)> = Vec::new();
        for g in ["en-diseno", "en-curso", "en-revision"] {
            for id in lista(&board, g) {
                let pos = lista(&next, "en-marcha").iter().position(|x| *x == id);
                assert!(pos.is_some(), "{id} de {g} no esta en next: {next}");
                en_marcha.push((pos.unwrap_or_default(), id));
            }
        }
        // Cada grupo conserva el orden de `next`.
        for g in ["en-diseno", "en-curso", "en-revision"] {
            let v = lista(&board, g);
            let pos: Vec<usize> = v
                .iter()
                .filter_map(|id| lista(&next, "en-marcha").iter().position(|x| x == id))
                .collect();
            assert!(pos.windows(2).all(|w| w[0] < w[1]), "{g}: {board}");
        }
        en_marcha.sort();
        let ids: Vec<String> = en_marcha.into_iter().map(|(_, id)| id).collect();
        assert_eq!(ids, lista(&next, "en-marcha"));
        assert_eq!(lista(&board, "listas"), lista(&next, "listas"));
        assert!(lista(&board, "listas").len() >= 2, "{board}");
        assert_eq!(lista(&board, "commit"), lista(&next, "commit"));
        // El «quien»: el texto de la tabla del ROADMAP.
        let roadmap = crate::roadmap::de_estado(&e, &personas()).unwrap_or_default();
        let mut vistos = 0;
        for f in t.en_diseno.iter().chain(&t.en_curso).chain(&t.en_revision) {
            assert_eq!(
                Some(f.quien.texto()),
                quien_del_roadmap(&roadmap, &f.id),
                "{}",
                f.id
            );
            vistos += 1;
        }
        assert_eq!(vistos, 3, "{board}");
        // Los tres casos: login, heredado convertido por la lista y heredado
        // tal cual.
        assert_eq!(
            lista(&board, "quien"),
            [
                "TASK-008:alguien%20de%20fuera",
                "TASK-002:@ana",
                "TASK-003:@ana-x"
            ]
        );
        assert_eq!(
            (t.terminadas, t.descartadas, t.ilegibles.clone()),
            (2, 1, vec!["TASK-010".to_owned()])
        );
        // `status` da las mismas listas.
        assert!(linea_status(&t, Idioma::Es).ends_with(&format!("commit {COMMIT}")));
    }

    /// Titulos y logins ajenos se sanean al imprimir.
    #[test]
    fn el_texto_ajeno_se_sanea() {
        let fila = |id: &str, titulo: &str, quien: Quien| Fila {
            id: id.to_owned(),
            titulo: titulo.to_owned(),
            quien,
            rama: None,
        };
        let t = Tablero {
            commit: COMMIT.to_owned(),
            en_curso: vec![fila(
                "TASK-001",
                &format!("rojo \u{1b}[31m{}", "x".repeat(100)),
                Quien::Heredado("ana\u{202E}\nluis".to_owned()),
            )],
            // TASK-124 (C1): la linea `Ilegibles:` tambien se sanea.
            ilegibles: vec!["TASK-0\u{1b}[31m1\u{2060}0".into()],
            ..Tablero::default()
        };
        let texto = texto_board(&t, "no-consultada", None, Idioma::Es);
        assert!(!texto.contains('\u{1b}') && !texto.contains('\u{202E}'));
        assert!(!texto.contains('\u{2060}'), "{texto}");
        assert!(texto.contains("Ilegibles: TASK-0 [31m10\n"), "{texto}");
        assert!(texto.contains("ana luis"), "{texto}");
        assert!(texto.lines().all(|l| l.chars().count() < 120), "{texto}");
        let s = linea_status(&t, Idioma::Es);
        assert!(!s.contains('\u{1b}') && !s.contains('\n'), "{s}");
    }

    /// `status` corta en K tareas por grupo con `+N`.
    #[test]
    fn status_acota_con_mas_n() {
        let filas: Vec<Fila> = (1..=5)
            .map(|n| Fila {
                id: format!("TASK-00{n}"),
                titulo: "t".to_owned(),
                quien: Quien::Nadie,
                rama: None,
            })
            .collect();
        let t = Tablero {
            commit: COMMIT.to_owned(),
            listas: filas,
            ..Tablero::default()
        };
        assert_eq!(
            linea_status(&t, Idioma::Es),
            format!("listas para empezar: TASK-001, TASK-002, TASK-003, +2 · commit {COMMIT}")
        );
        assert_eq!(
            linea_status(
                &Tablero {
                    commit: COMMIT.to_owned(),
                    ..Tablero::default()
                },
                Idioma::Es
            ),
            format!("nada en marcha ni listo para empezar · commit {COMMIT}")
        );
    }

    #[test]
    fn sanear_quita_controles_y_formato_y_acota() {
        assert_eq!(sanear("a\u{1b}[31mb\tc\n", 60), "a [31mb c");
        assert_eq!(sanear("x\u{202E}y\u{200B}z", 60), "xyz");
        // Revision 1 de TASK-084 (R1-02): los demas de formato invisibles.
        for c in [
            '\u{00AD}', '\u{061C}', '\u{180E}', '\u{2060}', '\u{2061}', '\u{2062}', '\u{2063}',
            '\u{2064}',
        ] {
            assert_eq!(sanear(&format!("x{c}y"), 60), "xy", "U+{:04X}", c as u32);
        }
        assert_eq!(sanear("abcdef", 4), "abc…");
        assert_eq!(sanear("  dos   espacios ", 60), "dos espacios");
    }

    #[test]
    fn sanear_quita_los_de_formato_de_dato() {
        // TASK-152 (4D-04): etiqueta invisible, anclaje interlineal y bidi.
        assert_eq!(sanear("a\u{E0041}b\u{FFF9}c\u{2066}d", 60), "abcd");
    }

    /// Plataforma falsa: solo `prs-abiertos`, con la respuesta dada.
    struct Falsa(Paso<Vec<PrAbierto>>);

    impl Parcial for Falsa {
        fn prs_abiertos(&self, _: Rol) -> Paso<Vec<PrAbierto>> {
            self.0.clone()
        }
    }

    fn pr(numero: u64, rama: &str, borrador: bool) -> PrAbierto {
        PrAbierto {
            numero,
            rama: rama.to_owned(),
            base: "develop".to_owned(),
            sha: "a".repeat(40),
            borrador,
        }
    }

    fn fila(id: &str, rama: Option<&str>, quien: Quien) -> Fila {
        Fila {
            id: id.to_owned(),
            titulo: format!("Titulo de {id}"),
            quien,
            rama: rama.map(str::to_owned),
        }
    }

    /// Un tablero con cada caso de cruce.
    fn de_prueba() -> Tablero {
        Tablero {
            commit: COMMIT.to_owned(),
            en_diseno: vec![fila("TASK-001", Some("feature/a"), Quien::Nadie)],
            en_curso: vec![fila(
                "TASK-002",
                Some("feature/b"),
                Quien::Persona("ana".into()),
            )],
            en_revision: vec![
                fila("TASK-003", Some("feature/c"), Quien::Persona("luis".into())),
                fila("TASK-004", Some("feature/d"), Quien::Nadie),
                fila("TASK-005", Some("feature/e"), Quien::Nadie),
            ],
            listas: vec![fila("TASK-006", None, Quien::Nadie)],
            terminadas: 4,
            descartadas: 1,
            ilegibles: Vec::new(),
            sincronizado: None,
            inactivas: BTreeMap::new(),
        }
    }

    /// TASK-081 C9 (parte pura): en curso o en revision con el umbral o mas
    /// sin actividad se marcan; un commit reciente de la rama lo evita; sin
    /// fechas no se marca; las de otros grupos no cuentan. `board` marca la
    /// fila y `status` cuenta.
    #[test]
    fn inactivas_por_filas_y_commits_de_la_rama() {
        use crate::tarea::{Cuerpo, Documento, Tarea};
        let ahora = 1_794_910_830;
        let ficha = |id: &str, rama: &str, cuerpo: &str| {
            let mut t = Tarea::nueva(id, "t", "2026-11-01");
            t.rama = Some(rama.to_owned());
            Ficha::de(&Documento::Formato2(t, Cuerpo::leer(cuerpo)))
        };
        let vieja =
            "## Transiciones\n| fecha | fase |\n|---|---|\n| 2026-11-01T10:20:30Z | start |\n";
        let s = Situacion {
            fichas: vec![
                ficha("TASK-002", "feature/b", vieja),
                ficha("TASK-003", "feature/c", vieja),
                ficha("TASK-004", "feature/d", ""),
                ficha("TASK-001", "feature/a", vieja),
                ficha("TASK-006", "feature/f", vieja),
            ],
            ..Situacion::default()
        };
        let fechas: BTreeMap<String, u64> = [("feature/c".to_owned(), ahora - 3600)].into();
        let t = de_prueba();
        let v = inactivas(&s, &t, &fechas, ahora, 7);
        assert_eq!(
            v.into_iter().collect::<Vec<_>>(),
            [("TASK-002".to_owned(), 16)]
        );
        assert!(inactivas(&s, &t, &fechas, ahora, 17).is_empty());
        // M-1 de la ronda 1: justo el umbral ya cuenta (`d >= umbral`).
        assert_eq!(
            inactivas(&s, &t, &fechas, ahora, 16)
                .into_iter()
                .collect::<Vec<_>>(),
            [("TASK-002".to_owned(), 16)]
        );
        // H2: un commit de la rama de mas de un dia por delante no se sabe y
        // no la hace activa; dentro del margen, si.
        let mut futuro = fechas.clone();
        futuro.insert("feature/b".to_owned(), ahora + 30 * 86_400);
        assert_eq!(inactivas(&s, &t, &futuro, ahora, 7).len(), 1);
        futuro.insert("feature/b".to_owned(), ahora + 3600);
        assert!(inactivas(&s, &t, &futuro, ahora, 7).is_empty());
        let t = Tablero {
            inactivas: [("TASK-002".to_owned(), 16)].into(),
            ..de_prueba()
        };
        let texto = texto_board(&t, "no-consultada", None, Idioma::Es);
        assert!(
            texto.contains("  TASK-002  Titulo de TASK-002  @ana  · sin actividad hace 16 días\n"),
            "{texto}"
        );
        assert!(
            !texto.contains("TASK-003  Titulo de TASK-003  @luis  ·"),
            "{texto}"
        );
        let linea = board_de(&t, &Consulta::NoConsultada, &[], Idioma::Es)
            .1
            .linea();
        assert!(linea.contains(" inactivas=TASK-002 "), "{linea}");
    }

    /// C3 (parte pura): la hora va al final de la linea de `status` y de la
    /// cabecera de `board`; sin hora (sin `origin`), no sale.
    #[test]
    fn la_hora_en_la_linea_y_la_cabecera() {
        let t = Tablero {
            sincronizado: Some("2026-11-17T16:04:12Z".to_owned()),
            ..de_prueba()
        };
        assert!(
            linea_status(&t, Idioma::Es).ends_with(&format!(
                "commit {COMMIT} · sincronizado 2026-11-17T16:04:12Z"
            )),
            "{}",
            linea_status(&t, Idioma::Es)
        );
        assert!(texto_board(&t, "ok", None, Idioma::Es).starts_with(
            "Tablero · commit 0123456789ab · plataforma ok · sincronizado 2026-11-17T16:04:12Z\n"
        ));
        assert!(!linea_status(&de_prueba(), Idioma::Es).contains("sincronizado"));
        assert!(!texto_board(&de_prueba(), "ok", None, Idioma::Es).contains("sincronizado"));
    }

    /// C3b: `board` lista los cuatro grupos con ID, titulo, quien y PR, y
    /// avisa `revision-sin-pr=` (sin PR o solo en borrador) y
    /// `pr-sin-revision=` (PR listo de una tarea que no esta en revision).
    #[test]
    fn board_cruza_los_pr_y_avisa() {
        let falsa = Doble(Falsa(Ok(vec![
            pr(3, "feature/c", false),
            pr(5, "feature/b", true),
            pr(7, "feature/a", false),
            pr(9, "feature/e", true),
            pr(11, "feature/c", false),
            pr(12, "feature/otra", false),
        ])));
        let consulta = match falsa.prs_abiertos(Rol::Agente) {
            Ok(v) => Consulta::Hecha(v),
            Err(i) => Consulta::de_fallo(&i),
        };
        let t = de_prueba();
        let (texto, i) = board_de(&t, &consulta, &[], Idioma::Es);
        assert_eq!(
            i.linea(),
            "board ok commit=0123456789ab plataforma=ok en-diseno=TASK-001 en-curso=TASK-002 \
             en-revision=TASK-003,TASK-004,TASK-005 listas=TASK-006 \
             quien=TASK-002:@ana,TASK-003:@luis \
             prs=TASK-001#7,TASK-002#5,TASK-003#3,TASK-005#9 borradores=TASK-002,TASK-005 \
             revision-sin-pr=TASK-004,TASK-005 pr-sin-revision=TASK-001 terminadas=4 descartadas=1"
        );
        for esperado in [
            "Tablero · commit 0123456789ab · plataforma ok\n",
            "\nEn diseño (1)\n  TASK-001  Titulo de TASK-001  —  #7\n",
            "\nEn curso (1)\n  TASK-002  Titulo de TASK-002  @ana  #5 (borrador)\n",
            "  TASK-003  Titulo de TASK-003  @luis  #3\n",
            "  TASK-004  Titulo de TASK-004  —      —\n",
            "\nListas para empezar (1)\n  TASK-006  Titulo de TASK-006  —  —\n",
            "\nTerminadas: 4 · Descartadas: 1\n",
        ] {
            assert!(texto.contains(esperado), "falta {esperado:?} en:\n{texto}");
        }
        // Los avisos van a stderr, en los dos idiomas.
        let es = texto_de_avisos(&i, Idioma::Es);
        assert_eq!(
            es,
            "aviso: en revision sin PR abierto listo: TASK-004, TASK-005\n\
             aviso: con PR abierto listo y sin pasar a revision: TASK-001\n"
        );
        assert!(texto_de_avisos(&i, Idioma::En).starts_with("warning: in review"));
    }

    /// C3c (parte pura): con la plataforma fallando, la parte de estado sale
    /// entera, `plataforma=` dice por que y no hay pendientes (ni `prs=` ni
    /// avisos de revision); sin columna de PR en el texto.
    #[test]
    fn plataforma_que_falla_deja_el_estado_entero() {
        let t = de_prueba();
        let (base, _) = board_de(&t, &Consulta::NoConsultada, &[], Idioma::Es);
        for (fallo, nombre) in [
            (Informe::nuevo("prs-abiertos", Resultado::Sinred), "sin-red"),
            (
                Informe::nuevo("prs-abiertos", Resultado::Rechazada).con("motivo", "identidad"),
                "sin-credenciales",
            ),
            (
                Informe::nuevo("prs-abiertos", Resultado::Denegada).con("motivo", "credenciales"),
                "sin-credenciales",
            ),
            (
                Informe::nuevo("prs-abiertos", Resultado::Error)
                    .con("motivo", "demasiadas-paginas"),
                "error",
            ),
            (
                Informe::nuevo("prs-abiertos", Resultado::Denegada).con("motivo", "permisos"),
                "error",
            ),
        ] {
            let falsa = Doble(Falsa(Err(fallo)));
            let consulta = match falsa.prs_abiertos(Rol::Agente) {
                Ok(v) => Consulta::Hecha(v),
                Err(i) => Consulta::de_fallo(&i),
            };
            let (texto, i) = board_de(&t, &consulta, &[], Idioma::Es);
            assert_eq!(i.resultado, Resultado::Ok);
            assert_eq!(i.valor("plataforma"), Some(nombre));
            let linea = i.linea();
            for clave in [
                "prs=",
                "borradores=",
                "revision-sin-pr=",
                "pr-sin-revision=",
            ] {
                assert!(!linea.contains(clave), "{linea}");
            }
            assert!(linea.contains(
                "en-diseno=TASK-001 en-curso=TASK-002 en-revision=TASK-003,TASK-004,TASK-005 listas=TASK-006"
            ));
            // El mismo texto que sin consultar, salvo la cabecera.
            assert_eq!(
                texto.replace(&format!("plataforma {nombre}"), "plataforma no-consultada"),
                base
            );
            let avisos = texto_de_avisos(&i, Idioma::Es);
            assert_eq!(avisos.lines().count(), 1, "{avisos}");
            assert!(avisos.starts_with("aviso: no se"), "{avisos}");
        }
    }

    /// TASK-124 (C2, MEN-2 de TASK-032): con varios PR en la misma rama
    /// gana el que no es borrador y, entre iguales, el de numero menor.
    #[test]
    fn cruzar_prefiere_el_pr_que_no_es_borrador() {
        let t = de_prueba();
        let c = cruzar(&t, &[pr(3, "feature/c", true), pr(8, "feature/c", false)]);
        assert_eq!(c.pr.get("TASK-003"), Some(&(8, false)));
        assert!(!c.revision_sin_pr.contains(&"TASK-003".to_owned()));
        let c = cruzar(&t, &[pr(11, "feature/c", false), pr(3, "feature/c", false)]);
        assert_eq!(c.pr.get("TASK-003"), Some(&(3, false)));
        let c = cruzar(&t, &[pr(11, "feature/c", true), pr(3, "feature/c", true)]);
        assert_eq!(c.pr.get("TASK-003"), Some(&(3, true)));
    }

    /// TASK-124 (C4): las etiquetas del texto de `board` y de `status` van
    /// en el idioma que se pide; el informe no cambia.
    #[test]
    fn texto_en_el_idioma_de_la_persona() {
        let t = Tablero {
            sincronizado: Some("2026-11-17T16:04:12Z".to_owned()),
            en_diseno: Vec::new(),
            ilegibles: vec!["TASK-010".to_owned()],
            inactivas: [("TASK-002".to_owned(), 16)].into(),
            ..de_prueba()
        };
        let consulta = Consulta::Hecha(vec![pr(5, "feature/b", true)]);
        let (en, i_en) = board_de(&t, &consulta, &[], Idioma::En);
        let (es, i_es) = board_de(&t, &consulta, &[], Idioma::Es);
        assert_eq!(i_en.linea(), i_es.linea());
        for esperado in [
            "Board · commit 0123456789ab · platform ok · synced 2026-11-17T16:04:12Z\n",
            "\nIn design (0)\n  none\n",
            "\nIn progress (1)\n  TASK-002  Titulo de TASK-002  @ana  #5 (draft)  · no activity for 16 days\n",
            "\nIn review (3)\n",
            "\nReady to start (1)\n",
            "\nDone: 4 · Discarded: 1\nUnreadable: TASK-010\n",
        ] {
            assert!(en.contains(esperado), "falta {esperado:?} en:\n{en}");
        }
        for ajeno in [
            "En diseño",
            "ninguna",
            "borrador",
            "Tablero",
            "sincronizado",
        ] {
            assert!(!en.contains(ajeno), "{ajeno:?} en:\n{en}");
        }
        for esperado in [
            "Tablero · commit 0123456789ab · plataforma ok · sincronizado 2026-11-17T16:04:12Z\n",
            "\nEn diseño (0)\n  ninguna\n",
            "  TASK-002  Titulo de TASK-002  @ana  #5 (borrador)  · sin actividad hace 16 días\n",
            "\nTerminadas: 4 · Descartadas: 1\nIlegibles: TASK-010\n",
        ] {
            assert!(es.contains(esperado), "falta {esperado:?} en:\n{es}");
        }
        assert_eq!(
            linea_status(&t, Idioma::En),
            format!(
                "in progress: TASK-002 @ana · in review: TASK-003 @luis, TASK-004, TASK-005 · \
                 ready to start: TASK-006 · commit {COMMIT} · synced 2026-11-17T16:04:12Z"
            )
        );
        assert_eq!(
            linea_status(
                &Tablero {
                    commit: COMMIT.to_owned(),
                    ..Tablero::default()
                },
                Idioma::En
            ),
            format!("nothing in progress or ready to start · commit {COMMIT}")
        );
    }

    /// F8-4, C3 de TASK-061c: el cuerpo del espejo es el mismo con y sin
    /// hora de sincronizacion y marcas de inactividad, lleva la marca y el
    /// texto de `board` en un bloque, va en el idioma pedido y un titulo con
    /// tres comillas no cierra el bloque.
    #[test]
    fn cuerpo_espejo_no_depende_de_la_hora() {
        let limpio = de_prueba();
        let mut sucio = de_prueba();
        sucio.sincronizado = Some("2026-12-08T10:00:00Z".to_owned());
        sucio.inactivas.insert("TASK-002".to_owned(), 9);
        let hecha = Consulta::Hecha(Vec::new());
        let es = cuerpo_espejo(&limpio, &hecha, Idioma::Es);
        assert_eq!(cuerpo_espejo(&sucio, &hecha, Idioma::Es), es);
        let marca = crate::plataforma::MARCA_ESPEJO;
        assert!(
            es.starts_with(&format!(
                "{marca}
"
            )),
            "{es}"
        );
        let texto = board_de(&limpio, &hecha, &[], Idioma::Es).0;
        assert!(
            es.ends_with(&format!(
                "
```text
{texto}```
"
            )),
            "{es}"
        );
        let en = cuerpo_espejo(&limpio, &hecha, Idioma::En);
        assert!(
            en.contains(
                "
```text
Board · commit "
            ),
            "{en}"
        );
        let mut comillas = de_prueba();
        comillas.listas[0].titulo = "a ```` b".to_owned();
        let c = cuerpo_espejo(&comillas, &hecha, Idioma::Es);
        assert!(
            c.contains(
                "
`````text
"
            ) && c.ends_with(
                "
`````
"
            ),
            "{c}"
        );
    }
}
