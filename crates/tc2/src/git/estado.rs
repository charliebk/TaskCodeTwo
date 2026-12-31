//! Operacion `commit-estado` de la tabla de F1-4: commits de la rama de
//! estado construidos sin tocar ningun worktree ni el indice del repo
//! (F2-3). El arbol se arma en un indice temporal sobre el commit base y el
//! commit sale de `commit-tree`; publicarlo es un `push <sha>:<rama>` sin
//! force. Asi, tras un push rechazado no hay nada local que descartar: no
//! hace falta `reset` (prohibido por F1-4 D3).

use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::puerto::{HASH_OBJECT_STDIN, UPDATE_INDEX_STDIN};
use super::rama::error_de_fichero;
use super::{Git, Paso, Subcomando, correr, exigida, exigir, lanzado};
use crate::contrato::{Informe, Resultado};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::git as txt;

/// Un fichero que la operacion anade o cambia en la rama de estado. No hay
/// borrado: las carpetas de tarea no se borran nunca (ADR F1-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cambio {
    /// Ruta relativa a la raiz de la rama, con `/`.
    pub ruta: String,
    /// Contenido completo del fichero.
    pub contenido: String,
}

impl Cambio {
    /// Cambio de `ruta` con `contenido`.
    pub fn nuevo(ruta: impl Into<String>, contenido: impl Into<String>) -> Self {
        Self {
            ruta: ruta.into(),
            contenido: contenido.into(),
        }
    }
}

/// Ruta valida dentro de la rama: relativa, con `/`, sin `.`, `..`, partes
/// vacias ni `.git`.
pub(crate) fn ruta_valida(ruta: &str) -> bool {
    !ruta.is_empty()
        && !ruta.contains('\\')
        && !ruta.contains(',')
        && !ruta.contains(':')
        && !ruta.chars().any(char::is_control)
        && !ruta.contains(['<', '>', '"', '|', '?', '*'])
        && ruta.split('/').all(|p| {
            !p.is_empty()
                && p != "."
                && p != ".."
                && !p.eq_ignore_ascii_case(".git")
                && !p.ends_with(['.', ' '])
                && !reservado_en_windows(p)
        })
        && Path::new(ruta)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

/// Nombres que Windows reserva aunque lleven extension (`aux.md`): un clon en
/// Windows no podria sacarlos al worktree.
pub(crate) fn reservado_en_windows(parte: &str) -> bool {
    let base = parte
        .split('.')
        .next()
        .unwrap_or(parte)
        .to_ascii_uppercase();
    matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((base.starts_with("COM") || base.starts_with("LPT"))
            && base.len() == 4
            && base
                .as_bytes()
                .get(3)
                .is_some_and(|b| (b'1'..=b'9').contains(b)))
}

/// Carpeta comun del repo (`.git` del principal), absoluta.
pub(crate) fn dir_comun(git: &Git, dir: &Path, op: &str) -> Paso<PathBuf> {
    let s = exigir(
        git,
        dir,
        op,
        Subcomando::RevParse,
        &["--path-format=absolute", "--git-common-dir"],
    )?;
    Ok(PathBuf::from(s.trim()))
}

/// Si `dir` esta en un worktree enlazado: su carpeta de git no es la comun
/// (en el principal, y en un submodulo, son la misma). Una sola llamada.
pub(crate) fn es_worktree_enlazado(git: &Git, dir: &Path, op: &str) -> Paso<bool> {
    let s = exigir(
        git,
        dir,
        op,
        Subcomando::RevParse,
        &["--path-format=absolute", "--git-dir", "--git-common-dir"],
    )?;
    let mut l = s.lines().map(str::trim);
    match (l.next(), l.next()) {
        (Some(propia), Some(comun)) => Ok(!super::misma_ruta(Path::new(propia), Path::new(comun))),
        _ => Err(Informe::nuevo(op, Resultado::Error)
            .con("git", Subcomando::RevParse.nombre())
            .diagnostico(Mensaje::nuevo(&txt::SALIDA_INESPERADA).con("salida", s.trim()))),
    }
}

/// Rutas de todos los ficheros de `commit`, ordenadas.
pub(crate) fn listar_arbol(git: &Git, dir: &Path, op: &str, commit: &str) -> Paso<Vec<String>> {
    let s = exigir(
        git,
        dir,
        op,
        Subcomando::LsTree,
        &["-r", "-z", "--name-only", "--end-of-options", commit],
    )?;
    let mut v: Vec<String> = s
        .split('\0')
        .filter(|r| !r.is_empty())
        .map(str::to_owned)
        .collect();
    v.sort();
    Ok(v)
}

/// Rutas de los ficheros de `commit` de `tope` bytes o menos, ordenadas, por
/// el tamano que da `ls-tree -l` (sin leer el contenido: un binario de
/// cientos de MB no llega a memoria; IMP-1 de TASK-170c). Los submodulos y
/// las entradas sin tamano no cuentan.
pub(crate) fn listar_arbol_hasta(
    git: &Git,
    dir: &Path,
    op: &str,
    commit: &str,
    tope: u64,
) -> Paso<Vec<String>> {
    let s = exigir(
        git,
        dir,
        op,
        Subcomando::LsTree,
        &["-r", "-z", "-l", "--end-of-options", commit],
    )?;
    // Cada entrada: `<modo> <tipo> <objeto> <tamano>\t<ruta>`, con el
    // tamano alineado con espacios.
    let mut v: Vec<String> = s
        .split('\0')
        .filter_map(|e| {
            let (cabeza, ruta) = e.split_once('\t')?;
            let mut c = cabeza.split_whitespace();
            let tamano: u64 = (c.nth(1) == Some("blob"))
                .then(|| c.nth(1)?.parse().ok())
                .flatten()?;
            (tamano <= tope).then(|| ruta.to_owned())
        })
        .collect();
    v.sort();
    Ok(v)
}

/// Contenido de `ruta` en `commit`.
pub(crate) fn leer_blob(git: &Git, dir: &Path, op: &str, commit: &str, ruta: &str) -> Paso<String> {
    exigir(
        git,
        dir,
        op,
        Subcomando::Show,
        &[&format!("{commit}:{ruta}")],
    )
}

/// Contenido de varias `rutas` de `commit` con un solo `git cat-file
/// --batch` (F2-4b): en el mismo orden, `None` si no existe o no es un
/// fichero. Una ruta con salto de linea no cabe en la lista de stdin: esa se
/// lee sola con [`leer_blob`].
pub(crate) fn leer_blobs(
    git: &Git,
    dir: &Path,
    op: &str,
    commit: &str,
    rutas: &[&str],
) -> Paso<Vec<Option<String>>> {
    let (en_lote, sueltas): (Vec<&str>, Vec<&str>) =
        rutas.iter().partition(|r| !r.contains(['\n', '\r']));
    let mut leidos: std::collections::HashMap<&str, Option<String>> =
        std::collections::HashMap::new();
    let nombres: Vec<String> = en_lote.iter().map(|r| format!("{commit}:{r}")).collect();
    let contenidos = leer_objetos(git, dir, op, &nombres)?;
    leidos.extend(
        en_lote.iter().copied().zip(
            contenidos
                .into_iter()
                .map(|c| c.map(|b| String::from_utf8_lossy(&b).into_owned())),
        ),
    );
    for r in sueltas {
        leidos.insert(r, Some(leer_blob(git, dir, op, commit, r)?));
    }
    Ok(rutas
        .iter()
        .map(|r| leidos.get(r).cloned().flatten())
        .collect())
}

/// Los bytes de los blobs que nombran `nombres` (`<commit>:<ruta>` o un
/// objeto), tal cual y en el mismo orden, con un solo `git cat-file
/// --batch`; `None` si no existe o no es un blob. La lectura que comparten
/// [`leer_blobs`] (texto) y el informe de `tc2 actualizar`, que compara
/// bytes que pueden no ser UTF-8 (TASK-212c). Un nombre con salto de linea
/// no cabe en la lista de stdin: da `None`. Sin nombres no lanza nada.
pub(crate) fn leer_objetos(
    git: &Git,
    dir: &Path,
    op: &str,
    nombres: &[String],
) -> Paso<Vec<Option<Vec<u8>>>> {
    let cabe = |r: &String| !r.contains(['\n', '\r']);
    let entrada: String = nombres
        .iter()
        .filter(|r| cabe(r))
        .map(|r| format!("{r}\n"))
        .collect();
    if entrada.is_empty() {
        return Ok(vec![None; nombres.len()]);
    }
    let sub = Subcomando::CatFile;
    let s = exigida(
        op,
        sub,
        git.ejecutar_con_entrada(dir, sub, &["--batch"], entrada.as_bytes()),
    )?;
    let n = nombres.iter().filter(|r| cabe(r)).count();
    let mut leidos = partir_batch(&s.stdout, n)
        .ok_or_else(|| Informe::nuevo(op, Resultado::Error).diagnostico(&txt::CAT_FILE_INCOMPLETO))?
        .into_iter();
    Ok(nombres
        .iter()
        .map(|r| {
            if cabe(r) {
                leidos.next().flatten()
            } else {
                None
            }
        })
        .collect())
}

/// Parte la salida de `cat-file --batch` en `n` objetos: por cada uno,
/// `<sha> <tipo> <bytes>\n<contenido>\n`, o `<nombre> missing\n` (o
/// `ambiguous`, o `<sha> submodule` en un gitlink). Solo los
/// `blob` dan contenido, en bytes. `None` si la salida no tiene esa forma.
fn partir_batch(salida: &[u8], n: usize) -> Option<Vec<Option<Vec<u8>>>> {
    let mut v = Vec::with_capacity(n);
    let mut resto = salida;
    for _ in 0..n {
        let fin = resto.iter().position(|b| *b == b'\n')?;
        let cabecera = std::str::from_utf8(resto.get(..fin)?).ok()?;
        resto = resto.get(fin + 1..)?;
        let mut campos = cabecera.rsplitn(3, ' ');
        let ultimo = campos.next()?;
        // Un submodulo (gitlink 160000) no tiene contenido aqui:
        // `<sha> submodule` (IMP-3 de la ronda 1 de TASK-186).
        if matches!(ultimo, "missing" | "ambiguous" | "submodule") {
            v.push(None);
            continue;
        }
        let bytes: usize = ultimo.parse().ok()?;
        let tipo = campos.next()?;
        let contenido = resto.get(..bytes)?;
        if resto.get(bytes) != Some(&b'\n') {
            return None;
        }
        resto = resto.get(bytes + 1..)?;
        v.push((tipo == "blob").then(|| contenido.to_vec()));
    }
    resto.is_empty().then_some(v)
}

/// Mensaje completo de un commit.
pub(crate) fn mensaje_de(git: &Git, dir: &Path, op: &str, commit: &str) -> Paso<String> {
    exigir(
        git,
        dir,
        op,
        Subcomando::Show,
        &["-s", "--format=%B", "--end-of-options", commit],
    )
}

/// El ultimo commit de `referencia` (la rama de estado) que aprobo el plan
/// de `id` tal como esta ahora: su trailer `Plan-Blob` es el blob actual de
/// `plan-final.md` y su anotacion es exactamente `approve` de `id` o
/// `approve-hito` del `sprint` de la tarea (el lote lleva un `Plan-Blob` por
/// tarea y su anotacion, el numero del hito); nunca
/// `approve-pedir-cambios`. Lee el quien-aprobo en la anotacion y el que en
/// el blob, no la tabla de Transiciones de `tarea.md`, que se edita como
/// texto (TASK-235, criterio 1). `None` si el plan no existe o no lo aprobo
/// ningun commit; el sha tiene que cruzarse luego con la firma de la
/// plataforma.
pub(crate) fn aprobacion_vigente(
    git: &Git,
    dir: &Path,
    referencia: &str,
    id: &str,
    sprint: u32,
) -> Paso<Option<String>> {
    use crate::estado::AnotacionConDueno;
    use crate::plan::aprobar::{NOMBRE, NOMBRE_HITO, PLAN_BLOB};

    const OP: &str = "carril";
    let ruta = crate::plan::plantillas::ruta_plan_final(id);
    let Some(blob) = super::objeto_de(git, dir, OP, &format!("{referencia}:{ruta}"))? else {
        return Ok(None);
    };
    let trailer = format!("{PLAN_BLOB}: {blob}");
    let log = exigir(
        git,
        dir,
        OP,
        Subcomando::Log,
        &[
            "--fixed-strings",
            &format!("--grep={trailer}"),
            "--format=%H%x1f%B%x1e",
            "--end-of-options",
            referencia,
        ],
    )?;
    for c in log.split('\u{1e}') {
        let Some((sha, mensaje)) = c.split_once('\u{1f}') else {
            continue;
        };
        if !mensaje.lines().any(|l| l.trim() == trailer) {
            continue;
        }
        let Some(a) = crate::estado::anotacion_de(mensaje) else {
            continue;
        };
        let Some(a) = AnotacionConDueno::leer(&a) else {
            continue;
        };
        let sha = sha.trim();
        // El blob es un hash de contenido: el mismo plan guardado en otra
        // tarea lo repite. Por eso el approve es de `id`. El de hito es del
        // sprint de la tarea (ronda 1, H1) y ademas tiene que haber escrito
        // su `tarea.md`: `aprobar_hito` escribe la transicion de cada tarea
        // del lote en ese commit, y el sprint solo no dice quien entro en el
        // lote (ronda 2, H1b).
        let vale = if a.orden == NOMBRE {
            a.id == id
        } else if a.orden == NOMBRE_HITO && a.id == sprint.to_string() {
            let tocados = super::ficheros_entre(git, dir, OP, &format!("{sha}^"), sha)?;
            tocados.contains(&format!("{id}/tarea.md"))
        } else {
            false
        };
        if vale {
            return Ok(Some(sha.to_owned()));
        }
    }
    Ok(None)
}

/// El commit canonico de un plan ([`plan_canonico`]) y el titulo de la
/// tarea en ese commit.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "lo consumen T-C y T-D del ADR F11-3")
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlanCanonico {
    /// El commit de la rama de estado.
    pub commit: String,
    /// El titulo de `tarea.md` en ese commit.
    pub titulo: String,
}

/// El commit canonico del plan de `id` en la version `version` (R295-N2,
/// D8 del plan de TASK-297): el primer commit de `referencia` que introduce
/// el blob `version` en el `plan-final.md` de `id`, con el titulo de la
/// tarea en ese commit. Es el enlace de `approve` de la confirmacion remota
/// ([`crate::confirmacion_remota::derivar`]) en el PC y en la CI. `None` si
/// `version` no son 40 hex (sin lanzar git), si ningun commit lo introduce o
/// si `tarea.md` no se lee en formato 2.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "lo consumen T-C y T-D del ADR F11-3")
)]
pub(crate) fn plan_canonico(
    git: &Git,
    dir: &Path,
    referencia: &str,
    id: &str,
    version: &str,
) -> Paso<Option<PlanCanonico>> {
    const OP: &str = "carril";
    if !crate::confirmacion_remota::es_hex(version, 40) {
        return Ok(None);
    }
    let ruta = crate::plan::plantillas::ruta_plan_final(id);
    // `--find-object` lista tambien los commits que quitan el blob: el
    // primero de `--reverse` (sin `-n1`, que se aplica antes de invertir)
    // es el que lo introduce, y se comprueba.
    let log = exigir(
        git,
        dir,
        OP,
        Subcomando::Log,
        &[
            "--reverse",
            "--format=%H",
            &format!("--find-object={version}"),
            "--end-of-options",
            referencia,
            "--",
            &ruta,
        ],
    )?;
    let Some(commit) = log.lines().map(str::trim).find(|l| !l.is_empty()) else {
        return Ok(None);
    };
    if super::objeto_de(git, dir, OP, &format!("{commit}:{ruta}"))?.as_deref() != Some(version) {
        return Ok(None);
    }
    let texto = leer_blob(git, dir, OP, commit, &format!("{id}/tarea.md"))?;
    let Ok(crate::tarea::Documento::Formato2(t, _)) = crate::tarea::leer(&texto) else {
        return Ok(None);
    };
    Ok(Some(PlanCanonico {
        commit: commit.to_owned(),
        titulo: t.titulo,
    }))
}

/// Cuanto dura reciente un lote de `approve` para `board` y `doctor`
/// (TASK-259, D5): 72 h por la fecha del commit. Constante, sin
/// configuracion.
pub(crate) const VENTANA_LOTES: u64 = 72 * 3600;

/// Tope de commits con `Lote:` que lee [`lotes_desde`] (R8).
const MAX_COMMITS_DE_LOTE: &str = "--max-count=100";

/// Un commit de `approve` de un lote confirmado (TASK-259): su fecha
/// (`%ct`), su marca, la tarea y el login de quien lo lanzo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommitDeLote {
    pub instante: u64,
    pub marca: crate::plan::aprobar::MarcaLote,
    pub tarea: String,
    pub login: String,
}

/// Un lote de `approve` del que avisar: su id (el `nonce`), las `n` que
/// declaro, las tareas hechas en orden de `k`, el origen, quien y cuando (el
/// commit mas nuevo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LoteReciente {
    pub id: String,
    pub n: usize,
    pub tareas: Vec<String>,
    pub origen: crate::plan::aprobar::OrigenLote,
    pub login: String,
    pub instante: u64,
}

impl LoteReciente {
    /// `<id de 12>:<hechas>/<n>`: el valor de `lotes-recientes=` en `board`
    /// y de `lotes=` en `doctor`.
    pub fn clave(&self) -> String {
        format!(
            "{}:{}/{}",
            crate::contrato::corto(&self.id),
            self.tareas.len(),
            self.n
        )
    }
}

/// Los lotes de los que avisar ahora en la rama de estado `commit` de
/// `dir`: [`lotes_desde`] de la ventana y [`lotes_a_avisar`]. Lo comparten
/// `board` y `doctor`.
pub(crate) fn lotes_recientes(git: &Git, dir: &Path, commit: &str) -> Paso<Vec<LoteReciente>> {
    let ahora = crate::fecha::ahora();
    let commits = lotes_desde(git, dir, commit, ahora.saturating_sub(VENTANA_LOTES))?;
    Ok(lotes_a_avisar(&commits, ahora))
}

/// Los commits de `approve` con trailer `Lote` de la historia de `commit`
/// (la rama de estado) desde el instante `desde`, del mas nuevo al mas
/// viejo y como mucho 100. Un `Lote:` ilegible, o un commit que no es un
/// `approve` con dueno, se ignora (D8). Solo lee: sin red.
pub(crate) fn lotes_desde(
    git: &Git,
    dir: &Path,
    commit: &str,
    desde: u64,
) -> Paso<Vec<CommitDeLote>> {
    use crate::estado::AnotacionConDueno;
    use crate::plan::aprobar::{LOTE, MarcaLote, NOMBRE};

    const OP: &str = "lotes";
    let log = exigir(
        git,
        dir,
        OP,
        Subcomando::Log,
        &[
            "--fixed-strings",
            &format!("--grep={LOTE}: "),
            &format!("--since=@{desde}"),
            MAX_COMMITS_DE_LOTE,
            "--format=%H%x1f%ct%x1f%B%x1e",
            "--end-of-options",
            commit,
        ],
    )?;
    let mut v = Vec::new();
    for c in log.split('\u{1e}') {
        let mut partes = c.splitn(3, '\u{1f}');
        let (Some(_), Some(ct), Some(mensaje)) = (partes.next(), partes.next(), partes.next())
        else {
            continue;
        };
        let (Ok(instante), Some(marca)) = (ct.trim().parse::<u64>(), MarcaLote::leer(mensaje))
        else {
            continue;
        };
        let Some(a) = crate::estado::anotacion_de(mensaje) else {
            continue;
        };
        let Some(a) = AnotacionConDueno::leer(&a).filter(|a| a.orden == NOMBRE) else {
            continue;
        };
        v.push(CommitDeLote {
            instante,
            marca,
            tarea: a.id.to_owned(),
            login: a.asignado.login().unwrap_or_default().to_owned(),
        });
    }
    Ok(v)
}

/// Los lotes de los que avisar en `ahora` (funcion pura, TASK-259 D6): los
/// commits de los ultimos [`VENTANA_LOTES`] segundos (con el limite dentro;
/// uno del futuro cuenta como reciente, R9) agrupados por id de lote, solo
/// los que declaran `n >= 2`. En el orden en que aparece cada lote en
/// `commits`.
pub(crate) fn lotes_a_avisar(commits: &[CommitDeLote], ahora: u64) -> Vec<LoteReciente> {
    let mut v: Vec<(LoteReciente, Vec<usize>)> = Vec::new();
    for c in commits
        .iter()
        .filter(|c| c.marca.n >= 2 && ahora.saturating_sub(c.instante) <= VENTANA_LOTES)
    {
        let i = match v.iter().position(|(l, _)| l.id == c.marca.id) {
            Some(i) => i,
            None => {
                v.push((
                    LoteReciente {
                        id: c.marca.id.clone(),
                        n: c.marca.n,
                        tareas: Vec::new(),
                        origen: c.marca.origen,
                        login: c.login.clone(),
                        instante: c.instante,
                    },
                    Vec::new(),
                ));
                v.len() - 1
            }
        };
        let (l, ks) = &mut v[i];
        l.instante = l.instante.max(c.instante);
        let pos = ks.partition_point(|k| *k < c.marca.k);
        if ks.get(pos) != Some(&c.marca.k) {
            ks.insert(pos, c.marca.k);
            l.tareas.insert(pos, c.tarea.clone());
        }
    }
    v.into_iter().map(|(l, _)| l).collect()
}

static TEMPORALES: AtomicUsize = AtomicUsize::new(0);

/// Carpeta temporal bajo `<comun>/taskcodetwo/estado-tmp/`; se borra al
/// soltarla, tambien si la operacion termina con error.
struct Temporal(PathBuf);

impl Temporal {
    fn nueva(comun: &Path, op: &str) -> Paso<Self> {
        let n = TEMPORALES.fetch_add(1, Ordering::SeqCst);
        let ruta = crate::huella::en_comun(comun)
            .join(crate::huella::CARPETA_TEMPORALES)
            .join(format!("{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&ruta);
        std::fs::create_dir_all(&ruta).map_err(|e| {
            Informe::nuevo(op, Resultado::Error).diagnostico(error_de_fichero(&ruta, &e))
        })?;
        Ok(Self(ruta))
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        // Borrar es limpieza: si falla, no hay a quien avisar desde `Drop` y
        // la carpeta no afecta a la correccion (la vacia el siguiente que
        // use el mismo nombre). La carpeta padre se quita si queda vacia
        // (`remove_dir` no borra una con contenido de otro proceso).
        let _ = std::fs::remove_dir_all(&self.0);
        if let Some(padre) = self.0.parent() {
            let _ = std::fs::remove_dir(padre);
        }
    }
}

fn texto(op: &str, p: &Path) -> Paso<String> {
    p.to_str().map(str::to_owned).ok_or_else(|| {
        Informe::nuevo(op, Resultado::Error).diagnostico(&txt::RUTA_TEMPORAL_NO_UTF8)
    })
}

fn con_indice(
    git: &Git,
    dir: &Path,
    op: &str,
    sub: Subcomando,
    args: &[&str],
    indice: &Path,
) -> Paso<String> {
    Ok(exigida(op, sub, git.ejecutar_con_indice(dir, sub, args, indice))?.stdout)
}

/// `hash-object` (sin indice) o `update-index` (con `indice`) en su unica
/// forma con entrada por stdin; un codigo distinto de 0 es `error`.
fn con_entrada(
    git: &Git,
    dir: &Path,
    op: &str,
    sub: Subcomando,
    indice: Option<&Path>,
    entrada: &[u8],
) -> Paso<Vec<u8>> {
    let r = match indice {
        None => git.ejecutar_con_entrada(dir, sub, HASH_OBJECT_STDIN, entrada),
        Some(i) => git.ejecutar_con_indice_y_entrada(dir, sub, UPDATE_INDEX_STDIN, i, entrada),
    };
    Ok(exigida(op, sub, r)?.stdout)
}

/// Escribe en el almacen de objetos los ficheros de `rutas` (una ruta por
/// linea, `n` en total) con un solo `hash-object --stdin-paths` y devuelve
/// su sha en el mismo orden. Error si no hay exactamente uno por fichero:
/// emparejar por orden daria a cada ruta el contenido de otra.
fn hashear(git: &Git, dir: &Path, op: &str, rutas: &str, n: usize) -> Paso<Vec<String>> {
    let salida = con_entrada(git, dir, op, Subcomando::HashObject, None, rutas.as_bytes())?;
    let shas: Vec<String> = String::from_utf8_lossy(&salida)
        .lines()
        .map(|l| l.trim().to_owned())
        .collect();
    if shas.len() == n {
        Ok(shas)
    } else {
        Err(Informe::nuevo(op, Resultado::Error).diagnostico(&txt::HASH_OBJECT_INCOMPLETO))
    }
}

/// Las lineas de `update-index --index-info` de `cambios`, con sus blobs ya
/// escritos en el almacen. Rutas y entradas van por stdin, no por
/// argumentos: con muchos ficheros la linea de ordenes pasaria del tope de
/// Windows (unos 32 K caracteres) y los procesos no crecen con el numero de
/// cambios (TASK-127).
fn entradas_de_cambios(
    git: &Git,
    dir: &Path,
    op: &str,
    tmp: &Temporal,
    cambios: &[Cambio],
) -> Paso<String> {
    let contenidos: Vec<&[u8]> = cambios.iter().map(|c| c.contenido.as_bytes()).collect();
    let shas = escribir_blobs(git, dir, op, tmp, &contenidos)?;
    let mut entradas = String::new();
    for (c, sha) in cambios.iter().zip(&shas) {
        entradas.push_str(&format!("100644 {sha}\t{}\0", c.ruta));
    }
    Ok(entradas)
}

/// Escribe `contenidos`, byte a byte, como blobs del almacen (por ficheros
/// de `tmp` y un solo [`hashear`]) y devuelve su sha en el mismo orden. Lo
/// comparten los [`Cambio`] de texto y [`blobs_de_bytes`].
fn escribir_blobs(
    git: &Git,
    dir: &Path,
    op: &str,
    tmp: &Temporal,
    contenidos: &[&[u8]],
) -> Paso<Vec<String>> {
    let mut rutas = String::new();
    for (i, c) in contenidos.iter().enumerate() {
        let f = tmp.0.join(format!("blob-{i}"));
        std::fs::write(&f, c).map_err(|e| {
            Informe::nuevo(op, Resultado::Error).diagnostico(error_de_fichero(&f, &e))
        })?;
        rutas.push_str(&texto(op, &f)?);
        rutas.push('\n');
    }
    hashear(git, dir, op, &rutas, contenidos.len())
}

/// Solo para el legado de `tc2 actualizar` (TASK-212b): escribe en el
/// almacen los `ficheros` (`(ruta, bytes)`), sin pasar por texto
/// (`Cambio.contenido` es `String`), y devuelve sus [`Entrada`] con modo
/// `100644`, en el mismo orden, para [`construir_commit_de_entradas`]. Sin
/// ficheros no lanza nada.
pub(crate) fn blobs_de_bytes(
    git: &Git,
    dir: &Path,
    op: &str,
    ficheros: &[(String, Vec<u8>)],
) -> Paso<Vec<Entrada>> {
    if ficheros.is_empty() {
        return Ok(Vec::new());
    }
    let comun = dir_comun(git, dir, op)?;
    let tmp = Temporal::nueva(&comun, op)?;
    let contenidos: Vec<&[u8]> = ficheros.iter().map(|(_, b)| b.as_slice()).collect();
    let shas = escribir_blobs(git, dir, op, &tmp, &contenidos)?;
    Ok(ficheros
        .iter()
        .zip(shas)
        .map(|((ruta, _), sha)| Entrada {
            modo: "100644".to_owned(),
            sha,
            ruta: ruta.clone(),
        })
        .collect())
}

/// Un fichero de un arbol tal cual: modo, objeto y ruta (`ls-tree -r`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entrada {
    pub modo: String,
    pub sha: String,
    pub ruta: String,
}

/// Los ficheros de `commit` con su modo y su objeto, en el orden de git,
/// con un solo `ls-tree -r -z`.
pub(crate) fn entradas_de_arbol(
    git: &Git,
    dir: &Path,
    op: &str,
    commit: &str,
) -> Paso<Vec<Entrada>> {
    let sub = Subcomando::LsTree;
    let args = ["-r", "-z", "--end-of-options", commit];
    let s = exigida(op, sub, git.ejecutar_crudo(dir, sub, &args))?;
    // Cada entrada: `<modo> <tipo> <objeto>\t<ruta>`. Se mira en bytes: una
    // ruta que no es UTF-8 se escribiria con otro nombre (IMP-2 de la ronda
    // 1 de TASK-186), y en el texto con perdida no se distingue de una con
    // un U+FFFD de verdad (R2-1 de la ronda 2). Mejor no migrar que
    // renombrar en silencio.
    let mut v = Vec::new();
    for e in s.stdout.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let Ok(e) = std::str::from_utf8(e) else {
            let ruta = e
                .iter()
                .position(|b| *b == b'\t')
                .and_then(|i| e.get(i + 1..))
                .unwrap_or(e);
            return Err(Informe::nuevo(op, Resultado::Rechazada)
                .con("motivo", "ruta-no-utf8")
                .diagnostico(
                    Mensaje::nuevo(&txt::RUTA_NO_UTF8)
                        .con("ruta", String::from_utf8_lossy(ruta).into_owned()),
                ));
        };
        let Some((cabeza, ruta)) = e.split_once('\t') else {
            continue;
        };
        let mut c = cabeza.split(' ');
        if let (Some(modo), Some(sha)) = (c.next(), c.nth(1)) {
            v.push(Entrada {
                modo: modo.to_owned(),
                sha: sha.to_owned(),
                ruta: ruta.to_owned(),
            });
        }
    }
    Ok(v)
}

/// Solo para la migracion de `tc2 actualizar` (TASK-186): un commit con
/// exactamente `entradas` (objetos que ya estan en el almacen, byte a byte y
/// con su modo) mas `cambios`, que pisan la entrada de su misma ruta, y
/// `padre` como padre. A diferencia de [`construir_commit`], el arbol no
/// parte del de `padre`: lo que no esta en `entradas` no esta (el aplanado
/// renombra y la rama de formato 2 quita `tareas/`). No mueve ninguna rama.
pub(crate) fn construir_commit_de_entradas(
    git: &Git,
    dir: &Path,
    op: &str,
    padre: Option<&str>,
    entradas: &[Entrada],
    cambios: &[Cambio],
    mensaje: &str,
) -> Paso<String> {
    // Solo los cambios: las entradas ya estan en un arbol de git (las de la
    // rama de formato 2 son el codigo del proyecto, con sus nombres).
    if let Some(malo) = cambios
        .iter()
        .map(|c| c.ruta.as_str())
        .find(|r| !ruta_valida(r))
    {
        return Err(Informe::nuevo(op, Resultado::Error)
            .con("motivo", "ruta-invalida")
            .diagnostico(Mensaje::nuevo(&txt::RUTA_INVALIDA_EN_ESTADO).con("ruta", malo)));
    }
    let comun = dir_comun(git, dir, op)?;
    let tmp = Temporal::nueva(&comun, op)?;
    let indice = tmp.0.join("indice");
    let mut lineas: String = entradas
        .iter()
        .filter(|e| !cambios.iter().any(|c| c.ruta == e.ruta))
        .map(|e| format!("{} {}\t{}\0", e.modo, e.sha, e.ruta))
        .collect();
    if !cambios.is_empty() {
        lineas.push_str(&entradas_de_cambios(git, dir, op, &tmp, cambios)?);
    }
    if !lineas.is_empty() {
        con_entrada(
            git,
            dir,
            op,
            Subcomando::UpdateIndex,
            Some(&indice),
            lineas.as_bytes(),
        )?;
    }
    let arbol = con_indice(git, dir, op, Subcomando::WriteTree, &[], &indice)?;
    let mut args = vec![arbol.trim()];
    if let Some(p) = padre {
        args.extend(["-p", p]);
    }
    args.extend(["-m", mensaje]);
    Ok(exigir(git, dir, op, Subcomando::CommitTree, &args)?
        .trim()
        .to_owned())
}

/// Como se sella el commit de la rama de estado (F4-2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Sello {
    /// Sin firma: el de todas las operaciones salvo `approve`.
    #[default]
    Normal,
    /// Firmado con la clave de quien lo lanza (`commit-tree -S`, con
    /// `gpg.format` y `user.signingkey` de su configuracion) y con un
    /// trailer `<clave>: <blob>` por cada `(clave, ruta)`, con el blob de
    /// esa ruta en el arbol del propio commit (`Plan-Blob`, F1-6 D3).
    Firmado {
        /// `(clave del trailer, ruta en la rama de estado)`.
        trailers: Vec<(&'static str, String)>,
        /// `(clave, valor)` literales tras los de blob (TASK-259: `Origen`
        /// y `Lote` del lote de `approve`). Se validan antes de firmar
        /// ([`fijo_valido`]): ninguno puede usar una clave reservada
        /// (`Plan-Blob`, `Operacion`, las `Confirmacion*` de TASK-297 ni la
        /// de un trailer de `trailers`).
        fijos: Vec<(&'static str, String)>,
    },
}

/// Si un trailer literal `clave: valor` puede ir en un commit firmado: la
/// clave solo con letras ASCII y `-`, y el valor no vacio, ASCII imprimible
/// y sin saltos de linea (TASK-259, R1: un `\n` colaria otro trailer, p.
/// ej. un `Plan-Blob` falso, dentro de lo firmado). Ademas la clave no
/// puede ser reservada, sin distinguir mayusculas como git (TASK-290): ni
/// [`PLAN_BLOB`](crate::plan::aprobar::PLAN_BLOB), ni la de
/// [`ANOTACION`](crate::estado::ANOTACION) (`Operacion`), ni la de ningun
/// trailer de blob del mismo sello (`trailers`), ni las de la confirmacion
/// remota ([`CLAVES`](crate::confirmacion_remota::CLAVES), TASK-297, D9 del
/// plan); si no, suplantaria la aprobacion, la anotacion o la confirmacion
/// que leen `aprobacion_vigente`, `anotacion_de` y
/// [`MarcaConfirmacion::leer`](crate::confirmacion_remota::MarcaConfirmacion::leer).
fn fijo_valido(clave: &str, valor: &str, trailers: &[(&str, String)]) -> bool {
    let operacion = crate::estado::ANOTACION.trim_end_matches(": ");
    !clave.is_empty()
        && clave.chars().all(|c| c.is_ascii_alphabetic() || c == '-')
        && !valor.trim().is_empty()
        && valor.chars().all(|c| c.is_ascii_graphic() || c == ' ')
        && ![crate::plan::aprobar::PLAN_BLOB, operacion]
            .into_iter()
            .chain(crate::confirmacion_remota::CLAVES)
            .chain(trailers.iter().map(|(c, _)| *c))
            .any(|r| r.eq_ignore_ascii_case(clave))
}

/// El valor del trailer `clave` de `mensaje` (la primera linea `clave:`),
/// si esta. Lo comparten la cadena de `tc2 actualizar` y el lote de
/// `approve` ([`crate::plan::aprobar::MarcaLote::leer`]).
pub(crate) fn trailer_de<'a>(mensaje: &'a str, clave: &str) -> Option<&'a str> {
    mensaje
        .lines()
        .find_map(|l| l.strip_prefix(clave)?.strip_prefix(':'))
        .map(str::trim)
}

/// Construye un commit con el arbol de `base` mas `cambios` y `base` como
/// padre (sin padre si `base` es `None`: la raiz de la rama huerfana). No
/// mueve ninguna rama. `None` si el arbol queda igual que el de `base`.
pub(crate) fn construir_commit(
    git: &Git,
    dir: &Path,
    op: &str,
    base: Option<&str>,
    cambios: &[Cambio],
    mensaje: &str,
) -> Paso<Option<String>> {
    construir_commit_sellado(git, dir, op, base, cambios, mensaje, &Sello::Normal)
}

/// Como [`construir_commit`], con el `sello`. Con [`Sello::Firmado`], si el
/// arbol no cambia no se firma nada (`None` antes de `commit-tree`); si la
/// firma falla, `rechazada motivo=firma` (no hay commit que publicar).
pub(crate) fn construir_commit_sellado(
    git: &Git,
    dir: &Path,
    op: &str,
    base: Option<&str>,
    cambios: &[Cambio],
    mensaje: &str,
    sello: &Sello,
) -> Paso<Option<String>> {
    if let Some(malo) = cambios.iter().find(|c| !ruta_valida(&c.ruta)) {
        return Err(Informe::nuevo(op, Resultado::Error)
            .con("motivo", "ruta-invalida")
            .diagnostico(
                Mensaje::nuevo(&txt::RUTA_INVALIDA_EN_ESTADO).con("ruta", malo.ruta.as_str()),
            ));
    }
    if let Sello::Firmado { trailers, fijos } = sello
        && let Some((clave, _)) = fijos.iter().find(|(c, v)| !fijo_valido(c, v, trailers))
    {
        return Err(Informe::nuevo(op, Resultado::Error)
            .con("motivo", "trailer-invalido")
            .diagnostico(Mensaje::nuevo(&txt::TRAILER_INVALIDO).con("clave", *clave)));
    }
    let comun = dir_comun(git, dir, op)?;
    let tmp = Temporal::nueva(&comun, op)?;
    let indice = tmp.0.join("indice");
    if let Some(b) = base {
        con_indice(git, dir, op, Subcomando::ReadTree, &[b], &indice)?;
    }
    if !cambios.is_empty() {
        let entradas = entradas_de_cambios(git, dir, op, &tmp, cambios)?;
        con_entrada(
            git,
            dir,
            op,
            Subcomando::UpdateIndex,
            Some(&indice),
            entradas.as_bytes(),
        )?;
    }
    let arbol = con_indice(git, dir, op, Subcomando::WriteTree, &[], &indice)?;
    let arbol = arbol.trim();
    if let Some(b) = base {
        let previo = exigir(
            git,
            dir,
            op,
            Subcomando::RevParse,
            &["--verify", "--end-of-options", &format!("{b}^{{tree}}")],
        )?;
        if previo.trim() == arbol {
            return Ok(None);
        }
    }
    let mut args = vec![arbol];
    if let Some(b) = base {
        args.extend(["-p", b]);
    }
    let Sello::Firmado { trailers, fijos } = sello else {
        args.extend(["-m", mensaje]);
        let sha = exigir(git, dir, op, Subcomando::CommitTree, &args)?;
        return Ok(Some(sha.trim().to_owned()));
    };
    let mut sellado = mensaje.to_owned();
    for (clave, ruta) in trailers {
        // El blob del arbol de este mismo commit, no el de la base.
        let blob = exigir(
            git,
            dir,
            op,
            Subcomando::RevParse,
            &["--verify", "--end-of-options", &format!("{arbol}:{ruta}")],
        )?;
        sellado.push_str(&format!("{clave}: {}\n", blob.trim()));
    }
    for (clave, valor) in fijos {
        sellado.push_str(&format!("{clave}: {valor}\n"));
    }
    args.extend(["-m", &sellado]);
    let s = lanzado(op, Subcomando::CommitTree, git.ejecutar_firmado(dir, &args))?;
    if !s.exito() {
        return Err(Informe::nuevo(op, Resultado::Rechazada)
            .con("motivo", "firma")
            .diagnostico(Mensaje::nuevo(&txt::FIRMA_FALLO).con("error", s.primera_linea_error())));
    }
    Ok(Some(s.stdout.trim().to_owned()))
}

/// Si `origin` esta configurado (sin hablar con el remoto).
pub(crate) fn hay_remoto(git: &Git, dir: &Path, op: &str) -> Paso<bool> {
    Ok(url_origin(git, dir, op)?.is_some())
}

/// URL de `origin`, si esta configurado. `ls-remote --get-url` no habla con
/// el remoto: sin `origin`, devuelve el nombre tal cual.
pub(crate) fn url_origin(git: &Git, dir: &Path, op: &str) -> Paso<Option<String>> {
    let s = correr(
        git,
        dir,
        op,
        Subcomando::LsRemote,
        &["--get-url", super::REMOTO],
    )?;
    let url = s.stdout.trim();
    Ok((s.exito() && url != super::REMOTO && !url.is_empty()).then(|| url.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::{partir_batch, ruta_valida};

    #[test]
    fn salida_de_cat_file_batch() {
        let s = b"abc blob 5\nhola\n\nx:no missing\ndef tree 3\nabc\nghi blob 0\n\n";
        assert_eq!(
            partir_batch(s, 4),
            Some(vec![Some(b"hola\n".to_vec()), None, None, Some(Vec::new())])
        );
        // Un gitlink: sin contenido y sin tamano (IMP-3 de TASK-186).
        assert_eq!(
            partir_batch(b"abc submodule\nghi blob 1\nx\n", 2),
            Some(vec![None, Some(b"x".to_vec())])
        );
        // TASK-212c: los bytes tal cual, tambien los que no son UTF-8.
        assert_eq!(
            partir_batch(b"abc blob 2\n\xF1\n\n", 1),
            Some(vec![Some(vec![0xF1, b'\n'])])
        );
        // Bytes que no casan con el tamano, de mas o de menos: no se entiende.
        assert_eq!(partir_batch(b"abc blob 9\nhola\n", 1), None);
        assert_eq!(partir_batch(b"abc blob 2\nhola\n", 1), None);
        assert_eq!(partir_batch(s, 3), None);
        assert_eq!(partir_batch(s, 5), None);
        assert_eq!(partir_batch(b"", 0), Some(vec![]));
        // Contenido multibyte: el tamano es en bytes.
        let t = "a ñ".as_bytes();
        let mut m = format!("abc blob {}\n", t.len()).into_bytes();
        m.extend_from_slice(t);
        m.push(b'\n');
        assert_eq!(partir_batch(&m, 1), Some(vec![Some(t.to_vec())]));
    }

    #[test]
    fn rutas_de_la_rama_de_estado() {
        for ok in [
            "ROADMAP.md",
            "TASK-001/tarea.md",
            "a b/c.md",
            "auxiliar.md",
            "com10.md",
            "console.md",
        ] {
            assert!(ruta_valida(ok), "{ok}");
        }
        for malo in [
            "",
            "/abs.md",
            "a//b",
            "./a",
            "a/../b",
            "..",
            ".git/config",
            "a\\b",
            "C:/x",
            "a,b",
            "a\nb",
            "notas/aux.md",
            "CON",
            "x/com1.txt",
            "LPT9",
            "a?b.md",
            "a*b",
            "a<b",
            "a|b",
            "a\"b",
            "fin.",
            "fin ",
            "carpeta./x",
        ] {
            assert!(!ruta_valida(malo), "{malo}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests_stdin {
    use super::*;
    use crate::git::prueba::{Carpeta, aislar, carpeta, entorno, sh};
    use crate::i18n::Idioma;

    /// Repo vacio de verdad en una carpeta temporal propia.
    fn repo(nombre: &str) -> Carpeta {
        let d = carpeta(&format!("estado-{nombre}")).unwrap();
        aislar(&d).unwrap();
        sh(&d, &d, &["init", "-q"]).unwrap();
        d
    }

    /// TASK-127: `hashear` da un sha por fichero y, si `hash-object` no
    /// devuelve exactamente uno por fichero, `error` con
    /// `HASH_OBJECT_INCOMPLETO` en vez de emparejar mal rutas y contenidos.
    #[test]
    fn hashear_exige_un_sha_por_fichero() {
        let d = repo("hashear");
        let git = Git::nuevo();
        let f = d.join("blob");
        std::fs::write(&f, "hola\n").unwrap();
        let rutas = format!("{}\n", f.display());

        let shas = hashear(&git, &d, "prueba", &rutas, 1).expect("un fichero, un sha");
        assert_eq!(shas.len(), 1);
        assert_eq!(shas[0].len(), 40, "{shas:?}");

        for n in [0, 2] {
            let i = hashear(&git, &d, "prueba", &rutas, n).expect_err("cuenta distinta");
            assert_eq!(i.resultado, Resultado::Error);
            let incompleto = Informe::nuevo("prueba", Resultado::Error)
                .diagnostico(&txt::HASH_OBJECT_INCOMPLETO);
            assert_eq!(
                i.diagnostico_en(Idioma::Es),
                incompleto.diagnostico_en(Idioma::Es),
                "n={n}"
            );
        }
    }

    /// IMP-2 de la ronda 1 de TASK-186: `entradas_de_arbol` da modo,
    /// objeto y ruta (con espacios y no ASCII) y rechaza una ruta que no es
    /// UTF-8 en vez de devolverla con otro nombre.
    #[test]
    fn entradas_de_arbol_y_ruta_no_utf8() {
        use std::io::Write;
        let d = repo("entradas");
        let git = Git::nuevo().con_entorno(entorno(&d));
        std::fs::write(d.join("a b ñ.txt"), "x").unwrap();
        sh(&d, &d, &["add", "a b ñ.txt"]).unwrap();
        sh(&d, &d, &["commit", "-q", "-m", "uno"]).unwrap();
        let v = entradas_de_arbol(&git, &d, "prueba", "HEAD").unwrap();
        let blob = sh(&d, &d, &["rev-parse", "HEAD:a b ñ.txt"]).unwrap();
        assert_eq!(
            v,
            [Entrada {
                modo: "100644".to_owned(),
                sha: blob.clone(),
                ruta: "a b ñ.txt".to_owned(),
            }]
        );
        // Rutas por plumbing: el sistema de ficheros no las admite todas.
        let anadir = |ruta: &[u8]| {
            let mut linea = format!("100644 {blob}\t").into_bytes();
            linea.extend_from_slice(ruta);
            linea.push(b'\0');
            let mut hijo = std::process::Command::new("git")
                .current_dir(&*d)
                .args(["update-index", "--add", "-z", "--index-info"])
                .envs(entorno(&d))
                .stdin(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            hijo.stdin.take().unwrap().write_all(&linea).unwrap();
            assert!(hijo.wait().unwrap().success());
        };
        // R2-1 de la ronda 2 de TASK-186: un U+FFFD literal es UTF-8 valido
        // y no sale ruta-no-utf8.
        anadir("con-\u{FFFD}.txt".as_bytes());
        sh(&d, &d, &["commit", "-q", "-m", "fffd"]).unwrap();
        let v = entradas_de_arbol(&git, &d, "prueba", "HEAD").unwrap();
        let rutas: Vec<&str> = v.iter().map(|e| e.ruta.as_str()).collect();
        assert_eq!(rutas, ["a b ñ.txt", "con-\u{FFFD}.txt"]);
        // Una ruta con un byte suelto de latin-1 (0xE9).
        anadir(b"latin\xE9");
        sh(&d, &d, &["commit", "-q", "-m", "latin"]).unwrap();
        let i = entradas_de_arbol(&git, &d, "prueba", "HEAD").unwrap_err();
        assert_eq!(i.resultado, Resultado::Rechazada);
        assert_eq!(i.valor("motivo"), Some("ruta-no-utf8"));
    }

    /// IMP-1 de TASK-170c: `listar_arbol_hasta` deja fuera, por el tamano
    /// del arbol, el fichero que pasa del tope (incluido el de justo un byte
    /// mas) y conserva el del tope exacto, tambien en subcarpetas.
    #[test]
    fn listar_arbol_hasta_filtra_por_tamano_sin_leer() {
        let d = repo("arbol-hasta");
        let git = Git::nuevo().con_entorno(entorno(&d));
        std::fs::create_dir_all(d.join("sub")).unwrap();
        std::fs::write(d.join("justo.txt"), "1234").unwrap();
        std::fs::write(d.join("sub").join("chico.rs"), "12").unwrap();
        std::fs::write(d.join("grande.bin"), "12345").unwrap();
        sh(&d, &d, &["add", "."]).unwrap();
        sh(&d, &d, &["commit", "-q", "-m", "uno"]).unwrap();
        let v = listar_arbol_hasta(&git, &d, "prueba", "HEAD", 4).expect("ls-tree");
        assert_eq!(v, vec!["justo.txt".to_owned(), "sub/chico.rs".to_owned()]);
    }

    /// Git falso que delega en el real salvo lo que intercepte su guion:
    /// `cmd` en Windows, `sh` en el resto, que van antes de la llamada al
    /// git real. El subcomando es el septimo argumento (`-c color.ui=never -c
    /// core.quotepath=false -c core.hooksPath=/dev/null <sub>`).
    fn git_falso(d: &Path, cmd: &str, sh: &str) -> Git {
        if cfg!(windows) {
            let f = d.join("git-falso.cmd");
            std::fs::write(&f, format!("@echo off\r\n{cmd}git %*\r\n")).unwrap();
            Git::con_binario(f)
        } else {
            let f = d.join("git-falso.sh");
            std::fs::write(&f, format!("#!/bin/sh\n{sh}exec git \"$@\"\n")).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            Git::con_binario(f)
        }
    }

    /// Git falso que responde a `hash-object` con un unico sha sea cual sea
    /// el numero de rutas.
    fn git_que_pierde_shas(d: &Path) -> Git {
        let sha = "0123456789012345678901234567890123456789";
        git_falso(
            d,
            &format!("if \"%7\"==\"hash-object\" (\r\n  echo {sha}\r\n  exit /b 0\r\n)\r\n"),
            &format!("if [ \"$7\" = hash-object ]; then cat >/dev/null; echo {sha}; exit 0; fi\n"),
        )
    }

    /// A4-02: un `cat-file --batch` que falla con stderr que empieza por una
    /// linea en blanco da en el diagnostico la primera linea no vacia, como
    /// cualquier otra llamada a git.
    #[test]
    fn leer_blobs_diagnostica_la_primera_linea_no_vacia() {
        let d = repo("leer-blobs");
        let git = git_falso(
            &d,
            "if \"%7\"==\"cat-file\" (\r\n  >&2 echo.\r\n  >&2 echo fatal: x\r\n  exit /b 1\r\n)\r\n",
            "if [ \"$7\" = cat-file ]; then cat >/dev/null; printf '\\nfatal: x\\n' >&2; exit 1; fi\n",
        );
        let i = leer_blobs(&git, &d, "prueba", "HEAD", &["a.md"]).expect_err("cat-file falla");
        assert_eq!(i.resultado, Resultado::Error);
        assert!(i.linea().contains("git=cat-file"), "{}", i.linea());
        let diag = i.diagnostico_en(Idioma::Es).unwrap_or_default();
        assert!(diag.contains("fatal: x"), "{diag}");
    }

    /// TASK-127: si `hash-object` devuelve menos shas que ficheros,
    /// `construir_commit` falla con `HASH_OBJECT_INCOMPLETO` y no construye
    /// ningun commit (emparejar por orden daria a cada ruta otro contenido).
    #[test]
    fn construir_commit_rechaza_shas_incompletos() {
        let d = repo("shas-incompletos");
        let git = git_que_pierde_shas(&d);
        let cambios = [Cambio::nuevo("a.md", "a\n"), Cambio::nuevo("b.md", "b\n")];
        let i = construir_commit(&git, &d, "prueba", None, &cambios, "m")
            .expect_err("dos ficheros y un solo sha");
        assert_eq!(i.resultado, Resultado::Error);
        let incompleto =
            Informe::nuevo("prueba", Resultado::Error).diagnostico(&txt::HASH_OBJECT_INCOMPLETO);
        assert_eq!(
            i.diagnostico_en(Idioma::Es),
            incompleto.diagnostico_en(Idioma::Es),
            "{}",
            i.linea()
        );
        assert!(
            !git.registro()
                .iter()
                .any(|l| l.starts_with("git commit-tree")),
            "{:?}",
            git.registro()
        );
    }

    /// MEN-2 de TASK-037: con un cambio que modifica el fichero del
    /// trailer, `Plan-Blob` es el blob del arbol del propio commit (el
    /// nuevo), no el de la base. Firma real con una clave SSH desechable y
    /// la configuracion aislada.
    #[test]
    fn plan_blob_es_el_del_arbol_del_propio_commit() {
        let d = repo("plan-blob");
        let clave = d.join("clave");
        // Gemela de `Fixture::clave_ssh` (tests/comun), que no se ve desde
        // los tests unitarios del crate (4D-34, TASK-159).
        let k = std::process::Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", "prueba", "-f"])
            .arg(&clave)
            .output()
            .unwrap();
        assert!(k.status.success(), "{}", String::from_utf8_lossy(&k.stderr));
        let config = d.join("gitconfig");
        std::fs::write(
            &config,
            format!(
                "[user]\n\tname = Prueba\n\temail = prueba@example.com\n[gpg]\n\tformat = ssh\n[user]\n\tsigningkey = {}\n",
                clave.to_string_lossy().replace('\\', "/")
            ),
        )
        .unwrap();
        let git = Git::nuevo().con_entorno(entorno(&d));
        let base = construir_commit(
            &git,
            &d,
            "prueba",
            None,
            &[Cambio::nuevo("plan.md", "v1\n")],
            "base\n",
        )
        .unwrap()
        .unwrap();
        let sello = Sello::Firmado {
            trailers: vec![("Plan-Blob", "plan.md".to_owned())],
            fijos: vec![],
        };
        let sha = construir_commit_sellado(
            &git,
            &d,
            "prueba",
            Some(&base),
            &[Cambio::nuevo("plan.md", "v2\n")],
            "estado: approve\n\nOperacion: approve|x\n",
            &sello,
        )
        .unwrap()
        .unwrap();
        let blob = |r: &str| {
            exigir(&git, &d, "prueba", Subcomando::RevParse, &[r])
                .unwrap()
                .trim()
                .to_owned()
        };
        let nuevo = blob(&format!("{sha}:plan.md"));
        let viejo = blob(&format!("{base}:plan.md"));
        assert_ne!(nuevo, viejo);
        let cuerpo = exigir(&git, &d, "prueba", Subcomando::CatFile, &["-p", &sha]).unwrap();
        assert!(cuerpo.contains("gpgsig "), "{cuerpo}");
        assert!(
            cuerpo.ends_with(&format!("Operacion: approve|x\nPlan-Blob: {nuevo}\n")),
            "{cuerpo}"
        );
    }

    /// TASK-259, T0: los lectores del mensaje de un approve (el
    /// `Plan-Blob` de `aprobacion_vigente`, la anotacion y los trailers de
    /// git) siguen leyendo lo mismo con `Origen`, `Lote` y un trailer que no
    /// conocen tras el `Plan-Blob`, en el mismo parrafo.
    #[test]
    fn lectores_ignoran_trailers_desconocidos() {
        use crate::estado::{AnotacionConDueno, anotacion_de};
        let d = repo("trailers-desconocidos");
        let git = Git::nuevo().con_entorno(entorno(&d));
        let ruta = crate::plan::plantillas::ruta_plan_final("TASK-001");
        let base = construir_commit(
            &git,
            &d,
            "prueba",
            None,
            &[Cambio::nuevo(ruta.as_str(), "plan\n")],
            "base\n",
        )
        .unwrap()
        .unwrap();
        let blob = exigir(
            &git,
            &d,
            "prueba",
            Subcomando::RevParse,
            &[&format!("{base}:{ruta}")],
        )
        .unwrap()
        .trim()
        .to_owned();
        let anotacion = "approve|TASK-001|1|ana";
        let mensaje = format!(
            "estado: approve\n\nOperacion: {anotacion}\nPlan-Blob: {blob}\nOrigen: panel\nLote: {} 1/2\nTrailer-Futuro: x\n",
            "0123456789abcdef0123456789abcdef"
        );
        let sha = construir_commit(
            &git,
            &d,
            "prueba",
            Some(&base),
            &[Cambio::nuevo("TASK-001/tarea.md", "t\n")],
            &mensaje,
        )
        .unwrap()
        .unwrap();
        let vigente = aprobacion_vigente(&git, &d, &sha, "TASK-001", 1).unwrap();
        assert_eq!(vigente.as_deref(), Some(sha.as_str()));
        let leido = mensaje_de(&git, &d, "prueba", &sha).unwrap();
        let a = anotacion_de(&leido).expect("anotacion");
        assert_eq!(a, anotacion);
        let a = AnotacionConDueno::leer(&a).expect("anotacion con dueno");
        assert_eq!((a.orden, a.id), ("approve", "TASK-001"));
        let t = exigir(
            &git,
            &d,
            "prueba",
            Subcomando::Show,
            &["-s", "--format=%(trailers:key=Plan-Blob,valueonly)", &sha],
        )
        .unwrap();
        assert_eq!(t.trim(), blob);
    }

    /// TASK-259, T1c (R1): un trailer literal con salto de linea (que
    /// colaria un `Plan-Blob` falso), vacio, con `\r` o con una clave que no
    /// es de letras y `-` da `error motivo=trailer-invalido` y no se llega a
    /// `commit-tree`.
    #[test]
    fn fijo_con_salto_de_linea_no_se_firma() {
        let d = repo("trailer-invalido");
        let git = Git::nuevo().con_entorno(entorno(&d));
        let malos: [(&'static str, &str); 5] = [
            ("Lote", "abc 1/2\nPlan-Blob: 0123"),
            ("Lote", "abc 1/2\r"),
            ("Origen", ""),
            ("Plan-Blob:", "x"),
            ("Ori gen", "panel"),
        ];
        for (clave, valor) in malos {
            let sello = Sello::Firmado {
                trailers: vec![],
                fijos: vec![(clave, valor.to_owned())],
            };
            let i = construir_commit_sellado(
                &git,
                &d,
                "prueba",
                None,
                &[Cambio::nuevo("a.md", "a\n")],
                "estado: approve\n\nOperacion: approve|x\n",
                &sello,
            )
            .expect_err("trailer invalido");
            assert_eq!(i.resultado, Resultado::Error, "{clave:?}");
            assert_eq!(i.valor("motivo"), Some("trailer-invalido"), "{clave:?}");
        }
        assert!(
            !git.registro()
                .iter()
                .any(|l| l.starts_with("git commit-tree")),
            "{:?}",
            git.registro()
        );
        assert!(fijo_valido(
            "Lote",
            "0123456789abcdef0123456789abcdef 1/2",
            &[]
        ));
        assert!(fijo_valido("Origen", "panel", &[]));
    }

    /// TASK-290, T1 (H3): un fijo con clave reservada (`Plan-Blob`,
    /// `Operacion` o la de un trailer de blob del mismo sello), con
    /// cualquier mezcla de mayusculas, da `error motivo=trailer-invalido`
    /// con su clave y no se llega a `commit-tree`; `Origen` y `Lote` junto
    /// a un `Plan-Blob` de blob siguen valiendo.
    #[test]
    fn t290_fijo_con_clave_reservada_no_se_firma() {
        use crate::plan::aprobar::PLAN_BLOB;
        let d = repo("t290-reservada");
        let git = Git::nuevo().con_entorno(entorno(&d));
        let blob_ajeno: (&'static str, String) = ("Otro-Blob", "a.md".to_owned());
        let casos: [(&'static str, Vec<(&'static str, String)>); 5] = [
            (PLAN_BLOB, vec![]),
            ("Operacion", vec![]),
            ("plan-blob", vec![]),
            ("OPERACION", vec![]),
            (blob_ajeno.0, vec![blob_ajeno.clone()]),
        ];
        for (clave, trailers) in casos {
            let sello = Sello::Firmado {
                trailers,
                fijos: vec![(clave, "approve|TASK-999|1|ana".to_owned())],
            };
            let i = construir_commit_sellado(
                &git,
                &d,
                "prueba",
                None,
                &[Cambio::nuevo("a.md", "a\n")],
                "estado: approve\n\nOperacion: approve|x\n",
                &sello,
            )
            .expect_err("clave reservada");
            assert_eq!(i.resultado, Resultado::Error, "{clave:?}");
            assert_eq!(i.valor("motivo"), Some("trailer-invalido"), "{clave:?}");
            let esperado = Informe::nuevo("prueba", Resultado::Error)
                .diagnostico(Mensaje::nuevo(&txt::TRAILER_INVALIDO).con("clave", clave));
            assert_eq!(
                i.diagnostico_en(Idioma::Es),
                esperado.diagnostico_en(Idioma::Es),
                "{clave:?}"
            );
        }
        assert!(
            !git.registro()
                .iter()
                .any(|l| l.starts_with("git commit-tree")),
            "{:?}",
            git.registro()
        );
        let plan = [(PLAN_BLOB, "p".to_owned())];
        assert!(fijo_valido("Origen", "panel", &plan));
        assert!(fijo_valido(
            "Lote",
            "0123456789abcdef0123456789abcdef 1/2",
            &plan
        ));
    }

    /// TASK-297, objetivo (D9 del plan): las claves `Confirmacion*` estan
    /// reservadas en un fijo, con cualquier mezcla de mayusculas, sin llegar
    /// a `commit-tree`; `Origen` sigue valiendo. [`MarcaConfirmacion`] va y
    /// vuelve por el mensaje y `leer` rechaza otro valor, un PR 0 o no
    /// numerico y un sha que no es de 40 hex.
    ///
    /// [`MarcaConfirmacion`]: crate::confirmacion_remota::MarcaConfirmacion
    #[test]
    fn t297_claves_de_confirmacion_reservadas_y_marca_ida_y_vuelta() {
        use crate::confirmacion_remota::MarcaConfirmacion;
        let d = repo("t297-reservada");
        let git = Git::nuevo().con_entorno(entorno(&d));
        // Escritas a mano, no desde `CLAVES`: quitar una de la constante
        // tiene que poner el test en rojo (I1 de la ronda 1).
        for clave in [
            "Confirmacion",
            "Confirmacion-Pr",
            "Confirmacion-Commit",
            "CONFIRMACION-COMMIT",
        ] {
            let sello = Sello::Firmado {
                trailers: vec![],
                fijos: vec![(clave, "github".to_owned())],
            };
            let i = construir_commit_sellado(
                &git,
                &d,
                "prueba",
                None,
                &[Cambio::nuevo("a.md", "a\n")],
                "estado: approve\n\nOperacion: approve|x\n",
                &sello,
            )
            .expect_err("clave reservada");
            assert_eq!(i.valor("motivo"), Some("trailer-invalido"), "{clave:?}");
            let esperado = Informe::nuevo("prueba", Resultado::Error)
                .diagnostico(Mensaje::nuevo(&txt::TRAILER_INVALIDO).con("clave", clave));
            assert_eq!(
                i.diagnostico_en(Idioma::Es),
                esperado.diagnostico_en(Idioma::Es),
                "{clave:?}"
            );
        }
        assert!(
            !git.registro()
                .iter()
                .any(|l| l.starts_with("git commit-tree")),
            "{:?}",
            git.registro()
        );
        assert!(fijo_valido("Origen", "panel", &[]));

        let sha = "0123456789abcdef0123456789abcdef01234567";
        let marca = MarcaConfirmacion {
            pr: 61,
            commit: sha.to_owned(),
        };
        let mensaje = |t: &[(&str, String)]| {
            let lineas: Vec<String> = t.iter().map(|(c, v)| format!("{c}: {v}")).collect();
            format!(
                "estado: approve\n\nOperacion: approve|x\n{}\n",
                lineas.join("\n")
            )
        };
        assert_eq!(
            MarcaConfirmacion::leer(&mensaje(&marca.trailers())),
            Some(marca.clone())
        );
        let malos = [
            ("Confirmacion", "so", "61", sha),
            ("Confirmacion", "github", "0", sha),
            ("Confirmacion", "github", "x", sha),
            ("Confirmacion", "github", "61", &sha[1..]),
        ];
        for (c, valor, pr, commit) in malos {
            let t = [
                (c, valor.to_owned()),
                ("Confirmacion-Pr", pr.to_owned()),
                ("Confirmacion-Commit", commit.to_owned()),
            ];
            assert_eq!(MarcaConfirmacion::leer(&mensaje(&t)), None, "{t:?}");
        }
    }

    /// TASK-297, criterio 2 (R295-N2, D8 del plan): el commit canonico es el
    /// primero que introduce el blob en el `plan-final.md` de la tarea, con
    /// el titulo de `tarea.md` en ese commit; el mismo blob en otra tarea
    /// (c0) o de vuelta tras otro (c3) no cuenta. Una version que no es de
    /// 40 hex da `None` sin lanzar `git log`.
    #[test]
    fn t297_plan_canonico_es_el_primer_commit_con_el_blob() {
        let d = repo("t297-canonico");
        let git = Git::nuevo().con_entorno(entorno(&d));
        let plan = crate::plan::plantillas::ruta_plan_final("TASK-001");
        let otro = crate::plan::plantillas::ruta_plan_final("TASK-002");
        let commit = |ficheros: &[(&str, String)]| -> String {
            for (ruta, contenido) in ficheros {
                let p = d.join(ruta);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(p, contenido).unwrap();
            }
            sh(&d, &d, &["add", "-A"]).unwrap();
            sh(&d, &d, &["commit", "-q", "-m", "estado"]).unwrap();
            sh(&d, &d, &["rev-parse", "HEAD"]).unwrap()
        };
        let tarea = |titulo: &str| crate::alta::tarea_md("TASK-001", titulo, "2026-12-30");
        commit(&[
            (&otro, "A\n".to_owned()),
            (
                "TASK-002/tarea.md",
                crate::alta::tarea_md("TASK-002", "Otra", "2026-12-30"),
            ),
        ]);
        let c1 = commit(&[
            (&plan, "A\n".to_owned()),
            ("TASK-001/tarea.md", tarea("Uno")),
        ]);
        let c2 = commit(&[(&plan, "B\n".to_owned())]);
        commit(&[
            (&plan, "A\n".to_owned()),
            ("TASK-001/tarea.md", tarea("Dos")),
        ]);
        commit(&[("otro.txt", "x\n".to_owned())]);
        let a = sh(&d, &d, &["rev-parse", &format!("{c1}:{plan}")]).unwrap();
        let b = sh(&d, &d, &["rev-parse", &format!("{c2}:{plan}")]).unwrap();

        let canonico = |v: &str| plan_canonico(&git, &d, "HEAD", "TASK-001", v).unwrap();
        let es = |c: &str, t: &str| {
            Some(PlanCanonico {
                commit: c.to_owned(),
                titulo: t.to_owned(),
            })
        };
        assert_eq!(canonico(&a), es(&c1, "Uno"));
        assert_eq!(canonico(&b), es(&c2, "Uno"));
        assert_eq!(canonico(&"e".repeat(40)), None);

        let limpio = Git::nuevo().con_entorno(entorno(&d));
        for malo in ["-", "zz", &a[..39], &a.to_uppercase()] {
            assert_eq!(
                plan_canonico(&limpio, &d, "HEAD", "TASK-001", malo).unwrap(),
                None,
                "{malo}"
            );
        }
        assert!(limpio.registro().is_empty(), "{:?}", limpio.registro());
    }

    /// Un commit de lote de `n` en la posicion `k` hace `hace` segundos de
    /// [`AHORA_LOTES`].
    fn de_lote(id: &str, k: usize, n: usize, hace: u64, tarea: &str) -> CommitDeLote {
        CommitDeLote {
            instante: AHORA_LOTES - hace,
            marca: crate::plan::aprobar::MarcaLote {
                id: id.repeat(32),
                k,
                n,
                origen: crate::plan::aprobar::OrigenLote::Panel,
            },
            tarea: tarea.to_owned(),
            login: "ana".to_owned(),
        }
    }

    const AHORA_LOTES: u64 = 1_800_000_000;

    /// TASK-259, T2b: un lote de 1 no avisa; uno de hace 72 h + 1 s
    /// tampoco y uno justo en el limite si; un `1/3` avisa con una hecha de
    /// tres; dos lotes salen por separado, con sus tareas en orden de `k`.
    #[test]
    fn lotes_a_avisar_por_ventana_y_tamano() {
        let commits = [
            de_lote("a", 1, 1, 10, "TASK-001"),
            de_lote("b", 1, 2, VENTANA_LOTES + 1, "TASK-002"),
            de_lote("c", 2, 2, VENTANA_LOTES, "TASK-004"),
            de_lote("d", 1, 3, 5, "TASK-005"),
            de_lote("c", 1, 2, VENTANA_LOTES, "TASK-003"),
        ];
        let v = lotes_a_avisar(&commits, AHORA_LOTES);
        let claves: Vec<String> = v.iter().map(LoteReciente::clave).collect();
        assert_eq!(
            claves,
            [
                format!("{}:2/2", "c".repeat(12)),
                format!("{}:1/3", "d".repeat(12))
            ]
        );
        assert_eq!(v[0].tareas, ["TASK-003", "TASK-004"]);
        assert_eq!(v[0].instante, AHORA_LOTES - VENTANA_LOTES);
        assert_eq!(v[1].tareas, ["TASK-005"]);
        assert_eq!((v[1].n, v[1].login.as_str()), (3, "ana"));
        // Uno del futuro (reloj adelantado) cuenta como reciente (R9).
        let futuro = lotes_a_avisar(&[de_lote("e", 1, 2, 0, "TASK-006")], AHORA_LOTES - 60);
        assert_eq!(futuro.len(), 1);
    }

    /// TASK-290, T2 (H1): el instante de un lote es el de su commit mas
    /// nuevo, venga este antes (lote `f`) o despues (lote `g`) que el mas
    /// viejo; las tareas salen en orden de `k`.
    #[test]
    fn t290_lotes_a_avisar_toma_el_instante_mas_nuevo() {
        let commits = [
            de_lote("f", 2, 2, 10, "TASK-021"),
            de_lote("f", 1, 2, 20, "TASK-020"),
            de_lote("g", 1, 2, 30, "TASK-030"),
            de_lote("g", 2, 2, 10, "TASK-031"),
        ];
        let v = lotes_a_avisar(&commits, AHORA_LOTES);
        assert_eq!(v.len(), 2, "{v:?}");
        assert_eq!(v[0].instante, AHORA_LOTES - 10);
        assert_eq!(v[0].tareas, ["TASK-020", "TASK-021"]);
        assert_eq!(v[1].instante, AHORA_LOTES - 10);
        assert_eq!(v[1].tareas, ["TASK-030", "TASK-031"]);
    }

    /// TASK-290, T3 (H2): dos commits con la misma `k` en un lote cuentan
    /// una vez (el primero); el lote de 3 con `k` 1, 1 y 2 avisa `2/3`.
    #[test]
    fn t290_lotes_a_avisar_no_cuenta_dos_veces_una_k_repetida() {
        let commits = [
            de_lote("h", 1, 3, 10, "TASK-010"),
            de_lote("h", 1, 3, 20, "TASK-011"),
            de_lote("h", 2, 3, 30, "TASK-012"),
        ];
        let v = lotes_a_avisar(&commits, AHORA_LOTES);
        let claves: Vec<String> = v.iter().map(LoteReciente::clave).collect();
        assert_eq!(claves, [format!("{}:2/3", "h".repeat(12))]);
        assert_eq!(v[0].tareas, ["TASK-010", "TASK-012"]);
    }

    /// TASK-127: si git falla con la entrada por stdin, `con_entrada` da
    /// `error` con el subcomando, no `Ok`; con datos buenos, un sha por ruta.
    #[test]
    fn con_entrada_da_error_si_git_falla() {
        let d = repo("con-entrada");
        let git = Git::nuevo();
        let entrada = format!("{}\n", d.join("no-existe").display());
        let r = con_entrada(
            &git,
            &d,
            "prueba",
            Subcomando::HashObject,
            None,
            entrada.as_bytes(),
        );
        let i = r.expect_err("hash-object de un fichero que no existe");
        assert_eq!(i.resultado, Resultado::Error);
        assert!(i.linea().contains("git=hash-object"), "{}", i.linea());

        let indice = d.join("indice");
        let r = con_entrada(
            &git,
            &d,
            "prueba",
            Subcomando::UpdateIndex,
            Some(&indice),
            b"basura sin forma\0",
        );
        let i = r.expect_err("update-index con una entrada mal formada");
        assert!(i.linea().contains("git=update-index"), "{}", i.linea());

        let f = d.join("blob");
        std::fs::write(&f, "hola\n").unwrap();
        let entrada = format!("{}\n", f.display());
        let r = con_entrada(
            &git,
            &d,
            "prueba",
            Subcomando::HashObject,
            None,
            entrada.as_bytes(),
        );
        let shas = String::from_utf8(r.expect("hash-object de un fichero que existe")).unwrap();
        assert_eq!(shas.trim().len(), 40, "{shas}");
    }
}
