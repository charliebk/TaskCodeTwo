//! Progreso en vivo de una tarea (F3-12; ADR F1-17, puntos 5, 7 y 8, con la
//! adenda de TASK-084).
//!
//! - [`fichero`]: `progreso/TASK-NNN.json` bajo `.git/taskcodetwo/`, con el
//!   anterior en `TASK-NNN.anterior.json`.
//! - [`calculo`]: `calcular`, puro, sobre la estimacion de TASK-083.
//! - [`linea`]: la linea de la status line y de `status --seguir`, pura.
//! - [`lote`]: `progreso/lote-<nombre>.json`, el progreso de un lote (F4-9),
//!   que escribe `tc2 lote`; la linea le anade su tramo.
//! - [`orden_estado`]: `tc2 estado --stdin`, la status line de Claude Code.
//!   No recibe [`crate::git::Git`]: sin red ni subprocesos por
//!   construccion. Busca el repo subiendo desde `workspace.current_dir` del
//!   JSON (o `cwd`, o la carpeta del proceso) hasta un `.git` (carpeta, o
//!   fichero `gitdir:` con `commondir`), y lee uno o pocos ficheros. Dentro
//!   de `.taskcodetwo/worktrees/<ID>` la tarea es esa; en el principal, la
//!   de calculo mas reciente y `+N en curso`. Con un lote en marcha, mas
//!   ` · lote <nombre>: ...` (o solo eso, entre dos tareas). Siempre codigo
//!   0; la linea queda vacia en un repo cuyo `.taskcode/config.yml` no
//!   existe o no es de formato 2 (TASK-217b: en un proyecto sin migrar solo
//!   actua la 0.16/0.23).

pub mod calculo;
pub mod fichero;
pub mod linea;
pub mod lote;

use std::path::{Path, PathBuf};

pub use calculo::calcular;
pub use fichero::{Lectura, Progreso, Punto};

use crate::Salida;
use crate::git::Git;

/// Orden de la status line (`tc2 estado --stdin`, la de
/// [`distribucion::STATUS_LINE`]).
pub const ESTADO: &str = "estado";

/// Bytes como mucho de un fichero `.git` o `commondir`.
const LIMITE_GIT: u64 = 4096;

/// Bytes como mucho del `.taskcode/config.yml` que mira la status line (el
/// tope de un fichero externo, [`crate::lectura::MAX_BYTES`]).
const LIMITE_CONFIG: u64 = 1 << 20;

/// Un repo encontrado sin lanzar git.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    /// Carpeta git del worktree (`.git`, o la de `gitdir:`).
    pub gitdir: PathBuf,
    /// Carpeta comun de git (la `.git` del principal).
    pub comun: PathBuf,
    /// La tarea si el worktree es `.taskcodetwo/worktrees/<ID>`.
    pub id: Option<String>,
}

/// Texto de un fichero pequeno, sin el salto final.
fn texto_corto(p: &Path) -> Option<String> {
    let s = crate::lectura::texto_con_tope(p, LIMITE_GIT).ok()??;
    Some(s.trim_end_matches(['\r', '\n']).to_owned())
}

/// `rel` relativo a `base` si no es absoluto.
fn junto(base: &Path, rel: &str) -> PathBuf {
    let r = Path::new(rel);
    if r.is_absolute() {
        r.to_path_buf()
    } else {
        base.join(r)
    }
}

/// El ID si `raiz` es `<principal>/.taskcodetwo/worktrees/<ID>`.
fn id_de_worktree(raiz: &Path) -> Option<String> {
    let id = raiz.file_name()?.to_str()?;
    let padre = raiz.parent()?;
    let abuelo = padre.parent()?;
    let carpeta = format!(
        "{}/{}",
        abuelo.file_name()?.to_str()?,
        padre.file_name()?.to_str()?
    );
    (carpeta == crate::huella::CARPETA_WORKTREES && crate::tarea::id_valido(id))
        .then(|| id.to_owned())
}

/// Busca el repo de `desde` subiendo por sus carpetas, sin lanzar git.
pub fn buscar(desde: &Path) -> Option<Repo> {
    for d in desde.ancestors() {
        let punto_git = d.join(".git");
        let Ok(m) = std::fs::metadata(&punto_git) else {
            continue;
        };
        if m.is_dir() {
            return Some(Repo {
                gitdir: punto_git.clone(),
                comun: punto_git,
                id: None,
            });
        }
        let t = texto_corto(&punto_git)?;
        let gitdir = junto(d, t.strip_prefix("gitdir:")?.trim());
        let comun = texto_corto(&gitdir.join("commondir"))
            .map_or_else(|| gitdir.clone(), |c| junto(&gitdir, c.trim()));
        return Some(Repo {
            gitdir,
            comun,
            id: id_de_worktree(d),
        });
    }
    None
}

/// Segundos desde 1970 de la ultima modificacion de `p`.
fn mtime(p: &Path) -> Option<u64> {
    std::fs::metadata(p)
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

/// La ultima actividad que se ve sin lanzar git: el `logs/HEAD` del
/// worktree (con `core.logAllRefUpdates`, por defecto en un repo con
/// worktree, cada commit lo toca).
fn actividad(gitdir: &Path) -> Option<u64> {
    mtime(&gitdir.join("logs").join("HEAD"))
}

/// La linea de una tarea leida.
/// `gitdir` es la carpeta git de su worktree, si se encontro.
fn linea_de(l: &Lectura, id: &str, gitdir: Option<&Path>, ahora: u64) -> Option<(u64, String)> {
    let act = || gitdir.and_then(actividad);
    match l {
        Lectura::Ninguno => None,
        Lectura::Bueno(p) => Some((p.calculada, linea::linea(p, ahora, act()))),
        Lectura::Anterior(p) => Some((
            p.calculada,
            linea::con_antiguedad(&linea::linea(p, ahora, act()), p, ahora),
        )),
        Lectura::Ilegible => Some((0, linea::ilegible(id))),
    }
}

/// Las carpetas git de los worktrees de tarea, por ID. Cada carpeta
/// administrativa (`<comun>/worktrees/<nombre>`) guarda en su fichero
/// `gitdir` la ruta del `.git` de su worktree (absoluta, o relativa a ella);
/// el ID sale de esa ruta y no del nombre de la carpeta, al que git anade un
/// numero si choca con otro (revision 1 de TASK-084, M4).
fn gitdirs_de_tareas(comun: &Path) -> std::collections::HashMap<String, PathBuf> {
    std::fs::read_dir(comun.join("worktrees"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let admin = e.path();
            let punto_git = junto(&admin, texto_corto(&admin.join("gitdir"))?.trim());
            Some((id_de_worktree(punto_git.parent()?)?, admin))
        })
        .collect()
}

/// La linea de la tarea para el repo `repo` (la suya en un worktree de
/// tarea; en el principal, la de calculo mas reciente y `+N en curso`).
fn linea_de_tarea(repo: &Repo, carpeta: &Path, ahora: u64) -> Option<String> {
    if let Some(id) = &repo.id {
        return linea_de(&fichero::leer(carpeta, id), id, Some(&repo.gitdir), ahora)
            .map(|(_, l)| l);
    }
    let ids = fichero::ids(carpeta);
    let gitdirs = gitdirs_de_tareas(&repo.comun);
    ids.iter()
        .filter_map(|id| {
            let gitdir = gitdirs.get(id).map(PathBuf::as_path);
            linea_de(&fichero::leer(carpeta, id), id, gitdir, ahora)
        })
        .max_by_key(|(calculada, _)| *calculada)
        .map(|(_, l)| linea::con_mas(&l, ids.len().saturating_sub(1)))
}

/// Lo que falta de la tarea `id` segun su fichero a las `ahora` (con el
/// reloj, como su linea) y si es solo una cota (desbordada).
fn restante_de(
    repo: &Repo,
    carpeta: &Path,
    id: &str,
    ahora: u64,
) -> Option<(crate::estimacion::Rango, bool)> {
    let p = match fichero::leer(carpeta, id) {
        Lectura::Bueno(p) | Lectura::Anterior(p) => p,
        Lectura::Ninguno | Lectura::Ilegible => return None,
    };
    let gitdir = if repo.id.as_deref() == Some(id) {
        Some(repo.gitdir.clone())
    } else {
        gitdirs_de_tareas(&repo.comun).remove(id)
    };
    let (t, _) = linea::transcurrido(&p, ahora, gitdir.as_deref().and_then(actividad));
    linea::punto(&p, t).map(|x| {
        (
            crate::estimacion::Rango {
                mediana: x.mediana,
                p80: x.p80,
            },
            x.desbordada,
        )
    })
}

/// Si el proyecto del repo de carpeta comun `comun` no es de `tc2`: su
/// `.taskcode/config.yml` (en el principal, la carpeta de encima de
/// `comun`) no existe o es de la 0.16 ([`crate::config::Motivo::Formato`]).
/// Cualquier otro fallo (no se lee, pasa del tope, YAML roto, esquema) no lo
/// dice: un proyecto de `tc2` con la config danada sigue con su linea.
fn sin_formato_2(comun: &Path) -> bool {
    let ruta = comun.join("..").join(crate::config::RUTA);
    match crate::lectura::con_tope(&ruta, LIMITE_CONFIG) {
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        Ok(Some(b)) => crate::config::leer(&String::from_utf8_lossy(&b))
            .is_err_and(|e| e.motivo == crate::config::Motivo::Formato),
        Ok(None) => false,
    }
}

/// La linea de progreso para la carpeta `dir` a las `ahora`: la de la tarea
/// y, con un lote en marcha, su tramo detras (o solo el tramo). Vacia si el
/// proyecto no es de formato 2 ([`sin_formato_2`], TASK-217b).
pub fn linea_en(dir: &Path, ahora: u64) -> String {
    let Some(repo) = buscar(dir) else {
        return linea::SIN_TAREA.to_owned();
    };
    if sin_formato_2(&repo.comun) {
        return String::new();
    }
    let carpeta = fichero::carpeta(&repo.comun);
    let tarea = linea_de_tarea(&repo, &carpeta, ahora);
    let lote = lote::mas_reciente(&carpeta).map(|p| {
        let restante = p
            .actual
            .as_deref()
            .and_then(|id| restante_de(&repo, &carpeta, id, ahora));
        lote::tramo(&p, restante, ahora)
    });
    match (tarea, lote) {
        (Some(t), Some(l)) => format!("{t}{}{l}", linea::SEP),
        (Some(x), None) | (None, Some(x)) => x,
        (None, None) => linea::SIN_TAREA.to_owned(),
    }
}

/// La carpeta que dice el JSON de la status line: `workspace.current_dir`
/// o, si no viene, `cwd` (documentacion de Claude Code: los dos llevan lo
/// mismo).
pub fn carpeta_del_json(json: &str) -> Option<PathBuf> {
    // Sin la marca de orden de bytes que anaden algunos escritores de
    // Windows (`StandardInput` de .NET), que serde_json no acepta.
    let json = json.trim_start_matches('\u{feff}');
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    v.pointer("/workspace/current_dir")
        .and_then(serde_json::Value::as_str)
        .or_else(|| v.get("cwd").and_then(serde_json::Value::as_str))
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

/// `tc2 estado --stdin` con lo leido de stdin, la carpeta del proceso como
/// respaldo y la hora. Sin `Git` en la firma: sin red ni subprocesos.
pub fn orden_estado(stdin: &str, cwd: Option<&Path>, ahora: u64) -> String {
    match carpeta_del_json(stdin).or_else(|| cwd.map(Path::to_path_buf)) {
        Some(d) => linea_en(&d, ahora),
        None => linea::SIN_TAREA.to_owned(),
    }
}

/// Que hizo un refresco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refresco {
    /// Escribio el progreso de la tarea.
    Escrito,
    /// Escribio el progreso, pero el que habia no paso a `.anterior.json`
    /// ([`fichero::Anterior::NoEscrito`]): la linea lo dice con
    /// `progreso=sin-anterior` (TASK-128).
    EscritoSinAnterior,
    /// La tarea no esta en curso ni en revision (o la deja quien la lanza):
    /// borro su progreso.
    Borrado,
}

/// Nombre de la operacion en los informes de error.
const OP: &str = "progreso";

/// La carpeta de progreso del repo de `dir` (localiza el principal: lanza
/// git).
fn carpeta_de(g: &Git, dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    let principal = crate::git::localizar_principal(g, dir).map_err(|i| i.linea())?;
    let comun = crate::git::estado::dir_comun(g, &principal, OP).map_err(|i| i.linea())?;
    Ok((principal, fichero::carpeta(&comun)))
}

/// `refrescar(g, dir, id, ahora)`: recalcula y escribe el progreso de `id`
/// tras una transicion, con el estado que conoce el clon (sin `fetch`):
/// todos los `tarea.md` y un `git log` de `develop` (O(N): solo en las
/// transiciones). Si la tarea no esta en curso ni en revision, borra su
/// progreso. Lo llaman las transiciones (`lib.rs`, `de_una_tarea`); `review`
/// y `finish` (F6-2, F7-1) lo llamaran igual cuando existan.
pub fn refrescar(g: &Git, dir: &Path, id: &str, ahora: u64) -> Result<Refresco, String> {
    let (principal, carpeta) = carpeta_de(g, dir)?;
    let vista = crate::estado::leer(g, dir).map_err(|i| i.linea())?;
    let texto = |f: crate::estado::Fallo| match f {
        crate::estado::Fallo::Rechazada { motivo, .. } => motivo,
        crate::estado::Fallo::Error(d) => d.texto(crate::i18n::Idioma::Es),
    };
    let (t, c) = match crate::estado::tarea_de(&vista, id) {
        Ok(x) => x,
        // No existe, es de la 0.16 o no se entiende: no hay progreso.
        Err(crate::estado::Fallo::Rechazada { .. }) => return quitar_en(&carpeta, id),
        Err(f) => return Err(texto(f)),
    };
    if calculo::fase_de(&t.estado).is_none() {
        return quitar_en(&carpeta, id);
    }
    let (h, commits) = crate::estimacion::historico_de(g, &principal, &vista).map_err(texto)?;
    match calcular(&t, &c, &h, &commits, ahora) {
        Some(p) => fichero::escribir(&carpeta, &p)
            .map(|a| match a {
                fichero::Anterior::NoEscrito => Refresco::EscritoSinAnterior,
                fichero::Anterior::Rotado | fichero::Anterior::SinPrevio => Refresco::Escrito,
            })
            .map_err(|e| e.to_string()),
        None => quitar_en(&carpeta, id),
    }
}

fn quitar_en(carpeta: &Path, id: &str) -> Result<Refresco, String> {
    fichero::borrar(carpeta, id)
        .map(|()| Refresco::Borrado)
        .map_err(|e| e.to_string())
}

/// Clave de la linea de una transicion cuyo progreso no se pudo escribir.
pub const CLAVE: &str = "progreso";

/// Valor de [`CLAVE`].
pub const NO_ESCRITO: &str = "no-escrito";

/// Valor de [`CLAVE`] cuando el progreso se escribio pero el que habia no
/// paso a `.anterior.json` (TASK-128). No cambia el resultado ni sale por
/// stderr: el progreso esta al dia, solo falta su respaldo.
pub const SIN_ANTERIOR: &str = "sin-anterior";

/// Escribe `p`, ya calculado, en el clon de `dir` (lo usa `start`, que lo
/// calcula dentro de la toma con el historico que ya leyo).
pub fn escribir_en(g: &Git, dir: &Path, p: &Progreso) -> Result<fichero::Anterior, String> {
    let (_, carpeta) = carpeta_de(g, dir)?;
    fichero::escribir(&carpeta, p).map_err(|e| e.to_string())
}

/// Escribe el progreso del lote `p`, ya calculado, en el clon de `dir` (lo
/// usa `tc2 lote` cuando cambian sus recuentos).
pub fn escribir_lote_en(g: &Git, dir: &Path, p: &lote::ProgresoLote) -> Result<(), String> {
    let (_, carpeta) = carpeta_de(g, dir)?;
    lote::escribir(&carpeta, p).map_err(|e| e.to_string())
}

/// Si el clon de `dir` tiene un progreso valido del lote `nombre` (sin
/// recorrer el historico: un fichero con tope). Si no se sabe, `false`.
pub fn hay_lote(g: &Git, dir: &Path, nombre: &str) -> bool {
    carpeta_de(g, dir).is_ok_and(|(_, carpeta)| lote::leer(&carpeta, nombre).is_some())
}

/// Borra el progreso del lote `nombre` en el clon de `dir` (al abrir el PR
/// final o al parar el lote).
pub fn quitar_lote(g: &Git, dir: &Path, nombre: &str) -> Result<(), String> {
    let (_, carpeta) = carpeta_de(g, dir)?;
    lote::borrar(&carpeta, nombre).map_err(|e| e.to_string())
}

/// Borra el progreso de `id` en el clon de `dir` (tras `descartar`,
/// `liberar` o `reasignar`: la tarea deja de estar en curso aqui).
pub fn quitar(g: &Git, dir: &Path, id: &str) -> Result<Refresco, String> {
    let (_, carpeta) = carpeta_de(g, dir)?;
    quitar_en(&carpeta, id)
}

/// Cada cuanto mira `tc2 status --seguir`.
pub const ESPERA_SEGUIR: std::time::Duration = std::time::Duration::from_secs(2);

/// Vueltas de [`ESPERA_SEGUIR`] sin cambios tras las que `status --seguir`
/// repite la linea cuando stdout no es una terminal (4 s: quien cierra el
/// pipe ve terminar el proceso en unos 4 s como mucho).
///
/// Revision 1 de TASK-084 (R1-01): un proceso solo sabe que se cerro el
/// extremo de lectura de su stdout cuando escribe (`EPIPE` en Unix, donde
/// Rust ignora `SIGPIPE`; `ERROR_NO_DATA` en Windows). Sin escribir, con la
/// linea fija (sin tarea en curso), `--seguir` quedaba vivo para siempre.
/// Preguntar al sistema por el pipe (`poll` con `POLLERR` en Unix,
/// `PeekNamedPipe` en Windows, que ademas pide permiso de lectura que el
/// extremo de escritura no tiene) exige `unsafe`, prohibido en el workspace
/// (`unsafe_code = "forbid"`); y una escritura vacia no llega al sistema
/// (`Stdout` la absorbe en su buffer), asi que no detecta nada. Repetir la
/// misma linea si llega al sistema y funciona igual en los dos. En una
/// terminal no se repite (no hay pipe que se cierre: se corta con Ctrl+C o
/// al cerrar la ventana), para no ensuciar la vista.
pub const REPETIR_SEGUIR: u32 = 2;

/// `tc2 status --seguir` (F1-17, punto 8): la misma lectura que la status
/// line para `dir`, repetida cada `espera`. Escribe la linea al empezar y
/// otra cuando cambia el texto (porque se reescribio el fichero o porque
/// corrio el reloj), sin ANSI; con `repetir = Some(n)`, tambien la repite
/// tras `n` vueltas sin cambios, para enterarse de que stdout se cerro
/// ([`REPETIR_SEGUIR`]). Para cuando `parar()` es verdadero (despues de
/// cada mirada) o cuando no se puede escribir (stdout cerrado: `Ok`).
/// `reloj` y `parar` se inyectan en las pruebas; en el binario son la hora
/// del sistema y nunca (lo corta Ctrl+C o el cierre de stdout).
pub fn seguir(
    dir: &Path,
    out: &mut dyn std::io::Write,
    reloj: &dyn Fn() -> u64,
    parar: &dyn Fn() -> bool,
    espera: std::time::Duration,
    repetir: Option<u32>,
) -> std::io::Result<()> {
    let mut ultima: Option<String> = None;
    let mut sin_cambios: u32 = 0;
    loop {
        let l = linea_en(dir, reloj());
        let cambia = ultima.as_deref() != Some(l.as_str());
        if !cambia {
            sin_cambios = sin_cambios.saturating_add(1);
        }
        if cambia || repetir.is_some_and(|n| sin_cambios >= n.max(1)) {
            if writeln!(out, "{l}").and_then(|()| out.flush()).is_err() {
                return Ok(());
            }
            ultima = Some(l);
            sin_cambios = 0;
        }
        if parar() {
            return Ok(());
        }
        std::thread::sleep(espera);
    }
}

/// `tc2 estado --stdin` en el proceso: lee stdin (con tope), la carpeta
/// actual y el reloj. Siempre codigo 0 y stderr vacio.
pub fn estado_del_proceso() -> Salida {
    let entrada = crate::lectura::stdin_de_claude_code();
    let cwd = std::env::current_dir().ok();
    let l = orden_estado(&entrada, cwd.as_deref(), crate::fecha::ahora());
    Salida {
        codigo: 0,
        stdout: format!("{l}\n"),
        stderr: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::prueba::carpeta as dir;

    /// Crea la carpeta comun `comun` (`<principal>/.git`) y el
    /// `.taskcode/config.yml` de formato 2 del principal: un proyecto de
    /// `tc2`, donde la status line habla (TASK-217b).
    fn formato_2(comun: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(comun)?;
        let config = comun.join("..").join(crate::config::RUTA);
        std::fs::create_dir_all(config.parent().unwrap_or(comun))?;
        std::fs::write(config, crate::config::texto_minimo())
    }

    /// TASK-217b: la status line calla sin `.taskcode/config.yml` o con la
    /// de la 0.16 (sin `---` o sin `formato: 2`); con la de formato 2, o con
    /// una que falla por otra cosa (YAML roto, de un formato mas nuevo),
    /// sigue con su linea.
    #[test]
    fn calla_fuera_del_formato_2() -> std::io::Result<()> {
        let raiz = dir("progreso-busca-formato")?;
        let principal = raiz.join("p");
        let comun = principal.join(".git");
        std::fs::create_dir_all(&comun)?;
        assert_eq!(linea_en(&principal, 0), "");
        let config = principal.join(crate::config::RUTA);
        std::fs::create_dir_all(principal.join(".taskcode"))?;
        for (texto, calla) in [
            ("rama_base: develop\n", true),
            ("---\nrama_base: develop\n", true),
            ("---\nformato: 1\n", true),
            ("---\nformato: 2\n", false),
            ("---\nformato: 3\n", false),
            ("---\nformato: [2\n", false),
        ] {
            std::fs::write(&config, texto)?;
            let esperada = if calla { "" } else { linea::SIN_TAREA };
            assert_eq!(linea_en(&principal, 0), esperada, "{texto}");
        }
        // Un worktree de tarea mira la config del principal.
        std::fs::write(&config, "rama_base: develop\n")?;
        let wt = principal
            .join(".taskcodetwo")
            .join("worktrees")
            .join("TASK-001");
        std::fs::create_dir_all(&wt)?;
        std::fs::write(wt.join(".git"), "gitdir: ../../../.git/worktrees/TASK-001")?;
        std::fs::create_dir_all(comun.join("worktrees").join("TASK-001"))?;
        std::fs::write(
            comun.join("worktrees").join("TASK-001").join("commondir"),
            "../..",
        )?;
        assert_eq!(linea_en(&wt, 0), "");
        std::fs::write(&config, crate::config::texto_minimo())?;
        assert_eq!(linea_en(&wt, 0), linea::SIN_TAREA);
        Ok(())
    }

    /// La busqueda sin git: `.git` carpeta o fichero (`gitdir:` relativo o
    /// absoluto, con `commondir`), desde una subcarpeta; en un worktree de
    /// tarea, su ID.
    #[test]
    fn busca_sin_git() -> std::io::Result<()> {
        let raiz = dir("progreso-busca-busca")?;
        let principal = raiz.join("p");
        let comun = principal.join(".git");
        std::fs::create_dir_all(principal.join("src").join("a"))?;
        std::fs::create_dir_all(&comun)?;
        let r = buscar(&principal.join("src").join("a"));
        assert_eq!(
            r,
            Some(Repo {
                gitdir: comun.clone(),
                comun: comun.clone(),
                id: None
            })
        );
        // Worktree de tarea con `gitdir:` absoluto y `commondir` relativo.
        let wt = principal
            .join(".taskcodetwo")
            .join("worktrees")
            .join("TASK-012");
        let admin = comun.join("worktrees").join("TASK-012");
        std::fs::create_dir_all(wt.join("sub"))?;
        std::fs::create_dir_all(&admin)?;
        std::fs::write(wt.join(".git"), format!("gitdir: {}\n", admin.display()))?;
        std::fs::write(admin.join("commondir"), "../..\n")?;
        let r = buscar(&wt.join("sub")).unwrap_or_else(|| unreachable!());
        assert_eq!(r.gitdir, admin);
        assert_eq!(r.comun, admin.join("../.."));
        assert_eq!(r.id.as_deref(), Some("TASK-012"));
        // `tareas/` (gitdir relativo, sin commondir): no es de una tarea.
        let tareas = principal.join("tareas");
        std::fs::create_dir_all(&tareas)?;
        std::fs::write(tareas.join(".git"), "gitdir: ../.git/worktrees/tareas")?;
        let r = buscar(&tareas).unwrap_or_else(|| unreachable!());
        assert_eq!(r.id, None);
        assert_eq!(r.gitdir, tareas.join("../.git/worktrees/tareas"));
        // Un worktree con nombre que no es un ID, o fuera de la carpeta.
        let otro = principal.join(".taskcodetwo").join("worktrees").join("x");
        std::fs::create_dir_all(&otro)?;
        std::fs::write(otro.join(".git"), format!("gitdir: {}", admin.display()))?;
        assert_eq!(buscar(&otro).and_then(|r| r.id), None);
        // Un `.git` fichero que no es `gitdir:`: nada.
        let raro = raiz.join("raro");
        std::fs::create_dir_all(&raro)?;
        std::fs::write(raro.join(".git"), "basura")?;
        assert_eq!(buscar(&raro), None);
        Ok(())
    }

    /// La orden es la que reconoce `tc2 desinstalar` (F1-12 D1a).
    #[test]
    fn la_orden_es_la_de_la_distribucion() {
        assert_eq!(format!("tc2 {ESTADO} --stdin"), distribucion::STATUS_LINE);
    }

    #[test]
    fn carpeta_del_json_con_respaldo() {
        assert_eq!(
            carpeta_del_json(r#"{"workspace":{"current_dir":"/a/b"},"cwd":"/c"}"#),
            Some(PathBuf::from("/a/b"))
        );
        assert_eq!(
            carpeta_del_json(r#"{"cwd":"/c"}"#),
            Some(PathBuf::from("/c"))
        );
        assert_eq!(
            carpeta_del_json("\u{feff}{\"cwd\":\"/c\"}"),
            Some(PathBuf::from("/c"))
        );
        for malo in [
            "",
            "x",
            "{}",
            r#"{"workspace":{"current_dir":7}}"#,
            r#"{"cwd":""}"#,
        ] {
            assert_eq!(carpeta_del_json(malo), None, "{malo}");
        }
    }

    /// C7: fuera de un repo, sin tarea; el JSON que no vale usa la carpeta
    /// del proceso (adenda de TASK-084 en F1-17): con una tarea en curso en
    /// ella, da su linea.
    #[test]
    fn c7_fuera_de_un_repo() -> std::io::Result<()> {
        let raiz = dir("progreso-busca-fuera")?;
        let fuera = raiz.join("fuera");
        std::fs::create_dir_all(&fuera)?;
        assert!(
            buscar(&fuera).is_none(),
            "{} esta dentro de un repo: el test no probaria nada",
            fuera.display()
        );
        let json = format!(
            "{{\"workspace\":{{\"current_dir\":{}}}}}",
            serde_json::Value::from(fuera.display().to_string())
        );
        assert_eq!(orden_estado(&json, None, 0), linea::SIN_TAREA);
        assert_eq!(
            orden_estado("no es json", Some(&fuera), 0),
            linea::SIN_TAREA
        );
        assert_eq!(orden_estado("", None, 0), linea::SIN_TAREA);
        // La carpeta del proceso es un principal con el progreso de una
        // tarea: el JSON que no vale da la linea de esa carpeta.
        let principal = raiz.join("p");
        let comun = principal.join(".git");
        formato_2(&comun)?;
        fichero::escribir(
            &fichero::carpeta(&comun),
            &fichero::tests::ejemplo("TASK-001"),
        )?;
        let esperada = linea_en(&principal, 0);
        assert_ne!(esperada, linea::SIN_TAREA);
        assert_eq!(orden_estado("no es json", Some(&principal), 0), esperada);
        Ok(())
    }

    /// C9 (biblioteca): `seguir` imprime la linea inicial, otra al
    /// reescribirse el fichero, ninguna si no cambia, y termina cuando
    /// `parar()` es verdadero; con stdout cerrado, termina bien.
    #[test]
    fn c9_seguir_con_reloj_y_parar_inyectados() -> std::io::Result<()> {
        let raiz = dir("progreso-busca-seguir")?;
        let principal = raiz.join("p");
        let comun = principal.join(".git");
        formato_2(&comun)?;
        let carpeta = fichero::carpeta(&comun);
        let p = fichero::tests::ejemplo("TASK-001");
        fichero::escribir(&carpeta, &p)?;
        let vueltas = std::cell::Cell::new(0);
        let parar = || {
            vueltas.set(vueltas.get() + 1);
            if vueltas.get() == 1 {
                let mut q = fichero::tests::ejemplo("TASK-001");
                q.fase = "rondas".to_owned();
                q.faltan = vec!["cierre".to_owned()];
                let _ = fichero::escribir(&carpeta, &q);
            }
            vueltas.get() >= 3
        };
        let mut out = Vec::new();
        seguir(
            &principal,
            &mut out,
            &|| 1_000,
            &parar,
            std::time::Duration::ZERO,
            None,
        )?;
        let texto = String::from_utf8_lossy(&out).into_owned();
        let lineas: Vec<&str> = texto.lines().collect();
        assert_eq!(vueltas.get(), 3);
        assert_eq!(lineas.len(), 2, "{texto}");
        assert!(
            lineas[0].starts_with("TASK-001 · implementacion · "),
            "{texto}"
        );
        assert!(
            lineas[1].starts_with("TASK-001 · rondas · fases que faltan: cierre · "),
            "{texto}"
        );
        assert!(!texto.contains('\u{1b}'));
        // Stdout cerrado: termina bien a la primera.
        struct Cerrado;
        impl std::io::Write for Cerrado {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        seguir(
            &principal,
            &mut Cerrado,
            &|| 1_000,
            &|| false,
            std::time::Duration::ZERO,
            Some(REPETIR_SEGUIR),
        )?;
        // Revision 1 de TASK-084 (R1-01): con `repetir`, la linea fija se
        // repite cada `n` vueltas sin cambios (por eso se entera del cierre);
        // sin el, no.
        for (repetir, esperadas) in [(Some(2), 3), (None, 1)] {
            let vueltas = std::cell::Cell::new(0);
            let parar = || {
                vueltas.set(vueltas.get() + 1);
                vueltas.get() >= 5
            };
            let mut out = Vec::new();
            seguir(
                &principal,
                &mut out,
                &|| 1_000,
                &parar,
                std::time::Duration::ZERO,
                repetir,
            )?;
            let texto = String::from_utf8_lossy(&out).into_owned();
            assert_eq!(texto.lines().count(), esperadas, "{repetir:?}: {texto}");
            assert!(texto.lines().all(|l| l == lineas[1]), "{texto}");
        }
        Ok(())
    }

    /// Revision 1 de TASK-084 (M4): desde el principal, la actividad de una
    /// tarea es el `logs/HEAD` de la carpeta administrativa cuyo `gitdir`
    /// apunta a su worktree, aunque esa carpeta no se llame como el ID (git
    /// le anade un numero si choca).
    #[test]
    fn m4_actividad_con_carpeta_administrativa_de_otro_nombre() -> std::io::Result<()> {
        let raiz = dir("progreso-busca-admin")?;
        let principal = raiz.join("p");
        let comun = principal.join(".git");
        formato_2(&comun)?;
        let carpeta = fichero::carpeta(&comun);
        let p = fichero::tests::ejemplo("TASK-001");
        fichero::escribir(&carpeta, &p)?;
        let ahora = p.ultimo_evento + 100 * 60;
        let sin = linea_en(&principal, ahora);
        assert!(
            sin.ends_with("sin actividad registrada hace 100 min"),
            "{sin}"
        );
        // Una carpeta administrativa con el nombre del ID que no es la suya
        // (apunta a otro sitio) no cuenta.
        let cuando =
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(p.ultimo_evento + 90 * 60);
        let poner = |nombre: &str, gitdir: &Path| -> std::io::Result<()> {
            let admin = comun.join("worktrees").join(nombre);
            std::fs::create_dir_all(admin.join("logs"))?;
            std::fs::write(admin.join("gitdir"), format!("{}\n", gitdir.display()))?;
            let head = std::fs::File::create(admin.join("logs").join("HEAD"))?;
            head.set_modified(cuando)
        };
        poner("TASK-001", &raiz.join("otro").join(".git"))?;
        assert_eq!(linea_en(&principal, ahora), sin);
        // La suya, con sufijo (y `gitdir` relativo a ella): 10 min abiertos.
        poner(
            "TASK-0011",
            Path::new("../../../.taskcodetwo/worktrees/TASK-001/.git"),
        )?;
        let con = linea_en(&principal, ahora);
        assert!(!con.contains("sin actividad"), "{con}");
        Ok(())
    }

    /// La linea del principal: la de calculo mas reciente y `+N en curso`;
    /// en un worktree de tarea, la suya.
    #[test]
    fn principal_y_worktree() -> std::io::Result<()> {
        let raiz = dir("progreso-busca-principal")?;
        let principal = raiz.join("p");
        let comun = principal.join(".git");
        formato_2(&comun)?;
        let carpeta = fichero::carpeta(&comun);
        assert_eq!(linea_en(&principal, 2_000), linea::SIN_TAREA);
        let mut a = fichero::tests::ejemplo("TASK-001");
        a.calculada = 1_000;
        let mut b = fichero::tests::ejemplo("TASK-002");
        b.calculada = 1_500;
        fichero::escribir(&carpeta, &a)?;
        fichero::escribir(&carpeta, &b)?;
        let l = linea_en(&principal, 1_500);
        assert!(
            l.starts_with("TASK-002 · ") && l.ends_with(" · +1 en curso"),
            "{l}"
        );
        let wt = principal
            .join(".taskcodetwo")
            .join("worktrees")
            .join("TASK-001");
        std::fs::create_dir_all(&wt)?;
        std::fs::write(wt.join(".git"), "gitdir: ../../../.git/worktrees/TASK-001")?;
        std::fs::create_dir_all(comun.join("worktrees").join("TASK-001"))?;
        std::fs::write(
            comun.join("worktrees").join("TASK-001").join("commondir"),
            "../..",
        )?;
        let l = linea_en(&wt, 1_000);
        assert!(
            l.starts_with("TASK-001 · ") && !l.contains("en curso ·"),
            "{l}"
        );
        // La tarea de otro worktree sin fichero: sin tarea.
        let wt3 = principal
            .join(".taskcodetwo")
            .join("worktrees")
            .join("TASK-003");
        std::fs::create_dir_all(&wt3)?;
        std::fs::write(wt3.join(".git"), "gitdir: ../../../.git/worktrees/TASK-003")?;
        // Con su `commondir`, como lo deja `git worktree add`: sin el, la
        // carpeta comun seria la administrativa y no se veria la config del
        // principal (TASK-217b).
        std::fs::create_dir_all(comun.join("worktrees").join("TASK-003"))?;
        std::fs::write(
            comun.join("worktrees").join("TASK-003").join("commondir"),
            "../..",
        )?;
        assert_eq!(linea_en(&wt3, 1_000), linea::SIN_TAREA);
        Ok(())
    }

    /// T4 de TASK-088 (status line, sin `Git` en la firma): en el principal
    /// con solo el fichero del lote sale su tramo solo; con el de la tarea en
    /// curso, la linea de la tarea y ` · lote ...`, con lo que falta de la
    /// tarea en vivo en la hora de fin.
    #[test]
    fn t4_status_line_con_el_tramo_del_lote() -> std::io::Result<()> {
        let raiz = dir("progreso-busca-lote")?;
        let principal = raiz.join("p");
        let comun = principal.join(".git");
        formato_2(&comun)?;
        let carpeta = fichero::carpeta(&comun);
        let json = format!(
            "{{\"cwd\":{}}}",
            serde_json::Value::from(principal.display().to_string())
        );
        let l = lote::tests::ejemplo();
        lote::escribir(&carpeta, &l)?;
        assert_eq!(
            orden_estado(&json, None, 1_000),
            "lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin: sin estimacion"
        );
        // La tarea en curso del lote, con su fichero: ≈50 (p80 65) a las
        // 1000 s de 1970 (00:16 UTC) -> fin ≥01:06, con las 2 sin datos.
        fichero::escribir(&carpeta, &fichero::tests::ejemplo("TASK-001"))?;
        assert_eq!(
            orden_estado(&json, None, 1_000),
            "TASK-001 · implementacion · fases que faltan: rondas, cierre · faltan ≈50 min (p80 65) · n=6 repo · lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≥01:06 UTC (2 sin estimacion)"
        );
        Ok(())
    }

    /// T5 de TASK-088: `seguir` emite una linea nueva cuando `tc2 lote`
    /// reescribe su fichero (una integrada mas: `faltan` uno menos).
    #[test]
    fn t5_seguir_ve_el_lote_reescrito() -> std::io::Result<()> {
        let raiz = dir("progreso-busca-lote-seguir")?;
        let principal = raiz.join("p");
        let comun = principal.join(".git");
        formato_2(&comun)?;
        let carpeta = fichero::carpeta(&comun);
        lote::escribir(&carpeta, &lote::tests::ejemplo())?;
        let vueltas = std::cell::Cell::new(0);
        let parar = || {
            vueltas.set(vueltas.get() + 1);
            if vueltas.get() == 1 {
                let mut q = lote::tests::ejemplo();
                q.actual = Some("TASK-002".to_owned());
                q.posicion = 4;
                q.faltan = 2;
                q.sin_estimar = 1;
                let _ = lote::escribir(&carpeta, &q);
            }
            vueltas.get() >= 3
        };
        let mut out = Vec::new();
        seguir(
            &principal,
            &mut out,
            &|| 1_000,
            &parar,
            std::time::Duration::ZERO,
            None,
        )?;
        let texto = String::from_utf8_lossy(&out).into_owned();
        let lineas: Vec<&str> = texto.lines().collect();
        assert_eq!(lineas.len(), 2, "{texto}");
        assert!(
            lineas[0].starts_with("lote noche: tarea 3 de 5 · faltan 3 · "),
            "{texto}"
        );
        assert!(
            lineas[1].starts_with("lote noche: tarea 4 de 5 · faltan 2 · "),
            "{texto}"
        );
        Ok(())
    }
}
