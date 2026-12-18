//! Catalogo unico de destinos de lo que deja la 0.16/0.2x (TASK-212a; ADR
//! F1-12, adenda TASK-211): las filas 1-85 de su tabla de inventario y la
//! regla por defecto (`legado motivo=no-inventariado`). Sin E/S: lo usan la
//! conversion de la tarea ([`de_v1`]), la de la config ([`destino`]) y el
//! plan; ninguno repite la lista.
//!
//! «Legado» es lo que la 2.0 no usa y se guarda legible: una clave del
//! frontmatter, bajo el mapa `legado:` de la tarea; una clave de la config,
//! en `legado/.taskcode/config.yml` de la rama de estado (TASK-212b), nunca
//! en la config de formato 2.

use crate::tarea::TareaV1;

/// Tipo de destino de una fila (adenda TASK-211, «Tipos de destino»).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    /// La 2.0 tiene el mismo dato, en la misma clave o en otra.
    Traducido,
    /// La 2.0 no lo usa: se guarda legible y byte a byte.
    Legado,
    /// No lleva dato propio: la 2.0 pone el suyo.
    Regenerado,
    /// No es de TaskCode: ni la migracion ni la desinstalacion lo tocan.
    DelProyecto,
}

impl Tipo {
    /// El nombre de la columna «Tipo» del ADR.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Traducido => "traducido",
            Self::Legado => "legado",
            Self::Regenerado => "regenerado",
            Self::DelProyecto => "del-proyecto",
        }
    }
}

/// Una fila de la tabla de inventario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fila {
    /// Su numero en el ADR.
    pub n: u8,
    /// La columna «Ruta o clave»: ruta relativa a la raiz, `fm:<clave>` del
    /// frontmatter de `tarea.md` o `cfg:<clave>` de la config plana.
    pub patron: &'static str,
    pub tipo: Tipo,
    /// La ruta en la config de la 2.0 de una clave `cfg:` traducida; vacia
    /// en las demas filas.
    pub ruta: &'static [&'static str],
}

const fn f(n: u8, patron: &'static str, tipo: Tipo) -> Fila {
    Fila {
        n,
        patron,
        tipo,
        ruta: &[],
    }
}

/// Una clave `cfg:` traducida a `ruta` de la config de la 2.0.
const fn cfg(n: u8, patron: &'static str, ruta: &'static [&'static str]) -> Fila {
    Fila {
        n,
        patron,
        tipo: Tipo::Traducido,
        ruta,
    }
}

/// Una clave `fm:` traducida a otra `ruta` del frontmatter de formato 2
/// (TASK-212c: el informe de `--informe` busca ahi su valor).
const fn fm(n: u8, patron: &'static str, ruta: &'static [&'static str]) -> Fila {
    cfg(n, patron, ruta)
}

use Tipo::{DelProyecto as P, Legado as L, Regenerado as R, Traducido as T};

/// La tabla de inventario de la adenda TASK-211 de F1-12, fila a fila (el
/// test `es_la_tabla_del_adr` la compara con el ADR).
pub const FILAS: [Fila; 85] = [
    f(1, "tareas/*/TASK-*/tarea.md", T),
    f(2, "tarea.md#cuerpo", T),
    f(3, "tareas/*/TASK-*/planificacion/**", T),
    f(4, "tareas/*/TASK-*/revision/**", T),
    f(
        5,
        "tareas/*/TASK-*/{evidencia,evidencias,medicion,poc,seguimiento}/**",
        T,
    ),
    f(6, "tareas/*/TASK-*/evidencia-efecto.md", T),
    f(7, "tareas/05-archivadas/TASK-*/**", T),
    f(8, "tareas/*/.gitkeep", T),
    f(9, "tareas/ROADMAP.md", T),
    f(10, "git log -- tareas", T),
    f(11, "fm:id", T),
    f(12, "fm:titulo", T),
    f(13, "fm:tipo", T),
    f(14, "fm:sprint", T),
    f(15, "fm:etiquetas", T),
    f(16, "fm:complejidad", T),
    fm(
        17,
        "fm:modelo_sugerido",
        &["roles", "implementacion", "modelo"],
    ),
    f(18, "fm:estado", T),
    f(19, "fm:plan_aprobado", T),
    f(20, "fm:rama", T),
    f(21, "fm:asignado_a", T),
    fm(22, "fm:agente_revisor", &["roles", "revision", "agente"]),
    fm(
        23,
        "fm:skills_recomendados",
        &["roles", "implementacion", "skills"],
    ),
    fm(
        24,
        "fm:regla_seleccion_skill",
        &["roles", "implementacion", "regla"],
    ),
    f(25, "fm:ultimo_commit_revisado", L),
    f(26, "fm:revision_codex", L),
    f(27, "fm:tokens_diseno", T),
    f(28, "fm:tokens_implementacion", T),
    f(29, "fm:tokens_revision", T),
    f(30, "fm:creado", T),
    f(31, "fm:actualizado", T),
    f(32, "fm:dependencias", T),
    f(33, "fm:<otra>", L),
    f(34, ".taskcode/config.yml", L),
    f(35, ".taskcode/config-2.yml", T),
    f(36, ".taskcode/doctor-deploy.yml", L),
    cfg(37, "cfg:comando_verificacion", &["verificacion", "comando"]),
    cfg(
        38,
        "cfg:timeout_verificacion",
        &["verificacion", "perfiles", "completa", "timeout"],
    ),
    cfg(39, "cfg:modo_flujo", &["modo_flujo"]),
    cfg(40, "cfg:tope_rondas", &["tope_rondas"]),
    f(41, "cfg:rama_base", L),
    f(42, "cfg:agente_revisor_por_defecto", L),
    f(43, "cfg:limite_wip", L),
    f(44, "cfg:comando_sincronizacion", L),
    f(45, "cfg:rutas_sincronizacion", L),
    f(46, "cfg:timeout_sincronizacion", L),
    f(47, "cfg:fases_sincronizacion", L),
    f(48, "cfg:excluir_de_revision", L),
    f(49, "cfg:contexto_revision", L),
    f(50, "cfg:cierre_por_defecto", L),
    f(51, "cfg:plataforma_remota", L),
    f(52, "cfg:url_base_remoto", L),
    f(53, "cfg:comando_verificacion_selectiva", L),
    f(54, "cfg:timeout_verificacion_selectiva", L),
    f(55, "cfg:comando_heldout", L),
    f(56, "cfg:informe_cobertura", L),
    f(57, "cfg:umbral_cobertura", L),
    f(58, "cfg:rutas_documentacion", L),
    f(59, "cfg:comando_verificacion_documentacion", L),
    f(60, "cfg:rutas_verificacion_parcial", L),
    f(61, "cfg:documento_estado", L),
    f(62, "cfg:comando_verificacion_freno", L),
    f(63, "cfg:presupuesto_freno_s", L),
    f(64, "cfg:verificacion_por_lote", L),
    f(65, "cfg:comando_verificacion_pesada", L),
    f(66, "cfg:verificacion_pesada_en", L),
    f(67, "cfg:umbral_crecimiento_suite", L),
    f(68, "cfg:tareas_entre_podas", L),
    f(69, "docs/BOARD.md", L),
    f(70, "docs/INDEX.md", L),
    f(71, "CHANGELOG.md", P),
    f(72, ".git/taskcode/gitflow/gitflow-*.log", L),
    f(73, ".git/taskcode/puertas.log", L),
    f(74, ".git/taskcode/freno-ultimo-verde.json", L),
    f(75, ".git/taskcode/progreso.json", L),
    f(76, ".git/taskcode/progreso-contador", L),
    f(77, ".git/taskcode/cadena.lock", R),
    f(78, "logs/*", P),
    f(79, ".claude/**", P),
    f(80, "<plugin>/hooks/hooks.json", R),
    f(81, "~/.claude/settings.json#statusLine", R),
    f(82, "feature/task-*", P),
    f(83, "docs/METRICAS.md", L),
    f(84, "docs/registro-puertas.md", L),
    f(85, "docs/doctor-deploy/**", L),
];

/// El indice en [`FILAS`] de la fila 33: cualquier otra clave de primer
/// nivel del frontmatter.
const OTRA_FM: usize = 32;

/// Motivo del plan de lo que no casa con ninguna fila (regla por defecto):
/// va al legado y el plan lo avisa.
pub const NO_INVENTARIADO: &str = "no-inventariado";

/// La carpeta del legado de ficheros en la rama de estado (adenda TASK-211,
/// «Tipos de destino»).
pub const CARPETA: &str = "legado";

/// La carpeta local de la 0.16 bajo la comun de git (filas 72-77).
pub const GIT_TASKCODE: &str = ".git/taskcode";

/// Donde va `.git/taskcode/` dentro del legado (filas 72-76): `ruta_valida`
/// de la rama de estado no admite una parte `.git`.
const EN_LEGADO_GIT: &str = "git-taskcode";

/// Filas traducidas que ademas guardan su texto entero en el legado: la 35
/// (`.taskcode/config-2.yml`, «texto entero en `legado/.taskcode/config-2.yml`»
/// del ADR), decision de Carlos en TASK-212b.
const TAMBIEN_EN_LEGADO: [u8; 1] = [35];

/// Carpetas bajo las que un fichero sin fila va al legado (regla por
/// defecto); uno de `tareas/` sin fila viaja con su tarea (`aplanar`).
const BAJO_TASKCODE: [&str; 2] = [".taskcode/", ".git/taskcode/"];

/// Si la fila es de rutas de fichero: ni `fm:` ni `cfg:` ni las que no son
/// una ruta del repo (`tarea.md#cuerpo`, `git log -- tareas`,
/// `<plugin>/...`, `~/...`).
fn es_de_fichero(x: &Fila) -> bool {
    !x.patron.starts_with("fm:")
        && !x.patron.starts_with("cfg:")
        && !x.patron.contains(['#', ' ', '<', '~'])
}

/// Las filas de fichero con su patron compilado, una vez por proceso.
fn globs() -> &'static [(&'static Fila, globset::GlobMatcher)] {
    static GLOBS: std::sync::OnceLock<Vec<(&'static Fila, globset::GlobMatcher)>> =
        std::sync::OnceLock::new();
    GLOBS.get_or_init(|| {
        FILAS
            .iter()
            .filter(|x| es_de_fichero(x))
            .filter_map(|x| {
                let g = crate::glob::compilar(x.patron, crate::glob::Mayusculas::Iguales);
                // Los patrones son constantes: el test `filas_de_fichero`
                // comprueba que compilan todos.
                Some((x, g.ok()?))
            })
            .collect()
    })
}

/// La fila de fichero con la que casa `ruta` (relativa a la raiz del repo;
/// lo de la carpeta comun, como `.git/taskcode/...`), la primera en orden.
pub fn fila_fichero(ruta: &str) -> Option<&'static Fila> {
    globs()
        .iter()
        .find(|(_, g)| g.is_match(ruta))
        .map(|(x, _)| *x)
}

/// Un fichero que va al legado de la rama de estado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlLegado {
    /// Su ruta en la rama de estado, bajo [`CARPETA`].
    pub destino: String,
    /// Falso con la regla por defecto (el plan dice `motivo=no-inventariado`).
    pub inventariado: bool,
}

/// Si `ruta` va al legado (TASK-212b) y a donde: las filas de tipo legado,
/// las de [`TAMBIEN_EN_LEGADO`] y, sin fila, lo de `.taskcode/` y
/// `.git/taskcode/`. `.git/taskcode/X` va a `legado/git-taskcode/X`; lo demas,
/// a `legado/<ruta>`.
pub fn al_legado(ruta: &str) -> Option<AlLegado> {
    let inventariado = match fila_fichero(ruta) {
        Some(x) if x.tipo == Tipo::Legado || TAMBIEN_EN_LEGADO.contains(&x.n) => true,
        Some(_) => return None,
        None if BAJO_TASKCODE.iter().any(|p| ruta.starts_with(p)) => false,
        None => return None,
    };
    let destino = match ruta
        .strip_prefix(GIT_TASKCODE)
        .and_then(|r| r.strip_prefix('/'))
    {
        Some(r) => format!("{CARPETA}/{EN_LEGADO_GIT}/{r}"),
        None => format!("{CARPETA}/{ruta}"),
    };
    Some(AlLegado {
        destino,
        inventariado,
    })
}

/// Lo minimo que sigue a un prefijo de token para contar como uno: los de
/// GitHub (`ghp_` y 36) y GitLab (`glpat-` y 20) son mas largos; la palabra
/// sola en una documentacion no para nada.
const CUERPO_DE_TOKEN: usize = 20;

/// Si `bytes` lleva lo que parece una credencial: un token de GitHub
/// (`ghp_...`) o de GitLab (`glpat-...`), o una URL `http(s)://` con usuario
/// (`https://x@...`). Decision de Carlos en TASK-212b: un fichero asi no va
/// al legado, que se publica con el push de la rama de estado sin vuelta
/// atras. Mira bytes: vale para lo que no es UTF-8.
pub fn tiene_token(bytes: &[u8]) -> bool {
    // Lo que sigue a la posicion `i` y lo que la precede.
    let tras = |i: usize| bytes.get(i..).unwrap_or_default();
    let antes = |i: usize| bytes.get(..i).unwrap_or_default();
    let con_prefijo = |prefijo: &[u8], extra: &[u8]| {
        bytes.windows(prefijo.len()).enumerate().any(|(i, w)| {
            w == prefijo
                && tras(i + prefijo.len())
                    .iter()
                    .take_while(|b| b.is_ascii_alphanumeric() || extra.contains(b))
                    .count()
                    >= CUERPO_DE_TOKEN
        })
    };
    let es_http = |previo: &[u8]| {
        [&b"http"[..], b"https"].iter().any(|e| {
            previo
                .len()
                .checked_sub(e.len())
                .and_then(|desde| previo.get(desde..))
                .is_some_and(|x| x.eq_ignore_ascii_case(e))
        })
    };
    let url_con_usuario = bytes.windows(3).enumerate().any(|(i, w)| {
        w == b"://"
            && es_http(antes(i))
            && tras(i + 3)
                .iter()
                .take_while(|b| !b.is_ascii_whitespace() && !b"/\"'<>`".contains(b))
                .skip(1)
                .any(|b| *b == b'@')
    });
    con_prefijo(b"ghp_", b"") || con_prefijo(b"glpat-", b"_-") || url_con_usuario
}

/// La fila de patron `patron`, tal cual.
fn fila(patron: &str) -> Option<&'static Fila> {
    FILAS.iter().find(|x| x.patron == patron)
}

/// La fila de la clave `clave` del frontmatter de una tarea de la 0.16: la
/// suya o, si no la tiene, la 33.
pub fn fila_tarea(clave: &str) -> &'static Fila {
    fila(&format!("fm:{clave}")).unwrap_or(&FILAS[OTRA_FM])
}

/// La fila de la clave `clave` de la config plana de la 0.16; `None` si no
/// tiene (regla por defecto).
pub fn fila_config(clave: &str) -> Option<&'static Fila> {
    fila(&format!("cfg:{clave}"))
}

/// Lo que pasa con una clave de la config plana de la 0.16.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destino {
    /// Pasa a esta ruta de la 2.0.
    Renombrar(&'static [&'static str]),
    /// Es tambien de la 2.0 (`modo_flujo`, `tope_rondas`): pasa tal cual.
    Conservar,
    /// Va al legado; `inventariada` es falso con la regla por defecto (el
    /// plan dice `motivo=no-inventariado`).
    Legado { inventariada: bool },
}

/// El destino de la clave `clave` de la config plana de la 0.16: toda clave
/// que no se traduce va al legado, nunca a la config de formato 2.
pub fn destino(clave: &str) -> Destino {
    match fila_config(clave) {
        Some(x) if x.tipo == Tipo::Traducido && x.ruta == [clave] => Destino::Conservar,
        Some(x) if x.tipo == Tipo::Traducido => Destino::Renombrar(x.ruta),
        Some(_) => Destino::Legado { inventariada: true },
        None => Destino::Legado {
            inventariada: false,
        },
    }
}

/// Donde deja la tarea de formato 2 la clave `clave` del frontmatter de la
/// 0.16: la ruta de su fila si es otra (filas 17 y 22-24), `legado.<clave>`
/// si es de tipo legado (filas 25, 26 y 33) y, si no, la misma clave. Solo
/// el nombre: el valor lo lee quien compara, de lo escrito (el informe de
/// `--informe`, TASK-212c). El `estado` que no casa con la carpeta (fila 18)
/// tambien va a `legado.estado`: lo decide [`de_v1`].
pub fn en_tarea_2(clave: &str) -> Vec<&str> {
    let x = fila_tarea(clave);
    match x.tipo {
        Tipo::Legado => vec![crate::tarea::LEGADO, clave],
        _ if !x.ruta.is_empty() => x.ruta.to_vec(),
        _ => vec![clave],
    }
}

/// Las entradas del frontmatter de `v1` que van al legado de su tarea de
/// formato 2 en `estado` (el de su carpeta), con su texto crudo y en su
/// orden: las de tipo legado (filas 25, 26 y 33) y `estado` si no casa con
/// la carpeta (fila 18). El unico sitio que lo decide: lo usan la
/// conversion y el recuento del plan.
pub fn de_v1(v1: &TareaV1, estado: &str) -> Vec<(String, String)> {
    v1.entradas
        .iter()
        .filter(|(k, _)| {
            fila_tarea(k).tipo == Tipo::Legado || (k == "estado" && v1.estado != estado)
        })
        .cloned()
        .collect()
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::*;
    use crate::config::CLAVES_016;
    use crate::tarea::CLAVES_V1;

    const ADR: &str = include_str!("../../../../docs/adr/F1-12-actualizacion-entre-versiones.md");

    /// Las filas de la tabla de inventario del ADR: numero, patron (lo que va
    /// entre las primeras comillas invertidas de la segunda columna), tipo y
    /// destino (lo de las primeras comillas invertidas de la quinta).
    fn del_adr() -> Vec<(u8, String, String, String)> {
        let tabla = ADR
            .split_once("### Tabla de inventario")
            .map(|x| x.1)
            .unwrap_or_default();
        let entre_comillas = |c: &str| c.split('`').nth(1).unwrap_or_default().to_owned();
        tabla
            .lines()
            .take_while(|l| !l.starts_with("##"))
            .filter_map(|l| {
                let c: Vec<&str> = l.split('|').map(str::trim).collect();
                let n = c.get(1)?.parse().ok()?;
                let patron = c.get(2)?.split('`').nth(1)?.to_owned();
                let destino = entre_comillas(c.get(5)?);
                Some((n, patron, (*c.get(6)?).to_owned(), destino))
            })
            .collect()
    }

    /// El catalogo es la tabla del ADR: mismas filas, en orden, con el mismo
    /// patron y tipo; cambiar una sin la otra pone esto en rojo. TASK-212c:
    /// la clave traducida de una tarea o de la config va donde dice la
    /// columna de destino del ADR (lo que busca `--informe`).
    #[test]
    fn es_la_tabla_del_adr() {
        let adr = del_adr();
        let catalogo: Vec<(u8, String, String)> = FILAS
            .iter()
            .map(|x| (x.n, x.patron.to_owned(), x.tipo.nombre().to_owned()))
            .collect();
        let sin_destino: Vec<(u8, String, String)> = adr
            .iter()
            .map(|(n, p, t, _)| (*n, p.clone(), t.clone()))
            .collect();
        assert_eq!(catalogo, sin_destino);
        let numeros: Vec<u8> = FILAS.iter().map(|x| x.n).collect();
        assert_eq!(numeros, (1..=85).collect::<Vec<u8>>());
        // Solo las `cfg:` y `fm:` traducidas llevan ruta, y es la del ADR.
        let mut renombradas = Vec::new();
        for (x, (_, _, _, destino)) in FILAS.iter().zip(&adr) {
            let traducida = x.tipo == Tipo::Traducido;
            if x.patron.starts_with("cfg:") {
                assert_eq!(!x.ruta.is_empty(), traducida, "{}", x.n);
            } else if !x.patron.starts_with("fm:") {
                assert!(x.ruta.is_empty(), "{}", x.n);
            }
            if let Some(clave) = x.patron.strip_prefix("fm:").filter(|_| traducida) {
                assert_eq!(en_tarea_2(clave).join("."), *destino, "{}", x.n);
                if !x.ruta.is_empty() {
                    renombradas.push(x.n);
                }
            } else if !x.ruta.is_empty() {
                assert_eq!(x.ruta.join("."), *destino, "{}", x.n);
            }
        }
        assert_eq!(renombradas, [17, 22, 23, 24]);
        assert_eq!(en_tarea_2("revision_codex"), ["legado", "revision_codex"]);
        assert_eq!(en_tarea_2("zonas"), ["legado", "zonas"]);
    }

    /// C1 de TASK-212a: toda clave de `CLAVES_V1` y de `CLAVES_016` tiene su
    /// propia fila (no la 33 ni la regla por defecto), y ninguna clave de la
    /// config de la 0.16 que no se traduce llega a la config de formato 2.
    #[test]
    fn recorre_claves_v1_y_claves_016_enteras() {
        for k in CLAVES_V1 {
            assert_eq!(fila_tarea(k).patron, format!("fm:{k}"), "{k}");
        }
        assert_eq!(fila_tarea("zonas").patron, "fm:<otra>");
        assert_eq!(fila_tarea("zonas").tipo, Tipo::Legado);
        let legado_fm: Vec<&str> = CLAVES_V1
            .iter()
            .copied()
            .filter(|k| fila_tarea(k).tipo == Tipo::Legado)
            .collect();
        assert_eq!(legado_fm, ["ultimo_commit_revisado", "revision_codex"]);
        for k in CLAVES_016 {
            let x = fila_config(k);
            assert!(x.is_some(), "{k} sin fila");
            let Some(x) = x else { continue };
            match destino(k) {
                Destino::Renombrar(ruta) => {
                    assert_eq!((x.tipo, ruta), (Tipo::Traducido, x.ruta), "{k}")
                }
                Destino::Legado { inventariada } => {
                    assert!(inventariada && x.tipo == Tipo::Legado, "{k}")
                }
                // Una clave de la 0.16 que la 2.0 conserva con su nombre la
                // rechazaria la 2.0 (`CLAVES_016` no son de la 2.0).
                Destino::Conservar => panic!("{k} pasaria a la config de formato 2"),
            }
        }
        assert_eq!(
            destino("comando_verificacion"),
            Destino::Renombrar(&["verificacion", "comando"])
        );
        assert_eq!(destino("modo_flujo"), Destino::Conservar);
        assert_eq!(destino("tope_rondas"), Destino::Conservar);
        assert_eq!(destino("rama_base"), Destino::Legado { inventariada: true });
        // Regla por defecto: una clave sin fila va al legado y se avisa.
        assert_eq!(
            destino("clave_inventada"),
            Destino::Legado {
                inventariada: false
            }
        );
    }

    /// TASK-212b: toda fila de fichero compila, y cada ruta va a su sitio:
    /// las de tipo legado y la 35 al legado con su ruta (`.git/taskcode/`
    /// bajo `git-taskcode/`), la regla por defecto solo bajo `.taskcode/` y
    /// `.git/taskcode/`, y nada de lo demas (traducido, regenerado,
    /// del-proyecto o sin fila fuera de esas carpetas).
    #[test]
    fn filas_de_fichero() {
        let de_fichero = FILAS.iter().filter(|x| es_de_fichero(x)).count();
        assert_eq!(globs().len(), de_fichero);
        let a = |destino: &str, inventariado: bool| {
            Some(AlLegado {
                destino: destino.to_owned(),
                inventariado,
            })
        };
        for (ruta, esperado) in [
            (
                ".taskcode/config.yml",
                a("legado/.taskcode/config.yml", true),
            ),
            (
                ".taskcode/config-2.yml",
                a("legado/.taskcode/config-2.yml", true),
            ),
            (
                ".taskcode/doctor-deploy.yml",
                a("legado/.taskcode/doctor-deploy.yml", true),
            ),
            (".taskcode/otro.yml", a("legado/.taskcode/otro.yml", false)),
            ("docs/BOARD.md", a("legado/docs/BOARD.md", true)),
            ("docs/INDEX.md", a("legado/docs/INDEX.md", true)),
            ("docs/METRICAS.md", a("legado/docs/METRICAS.md", true)),
            (
                "docs/registro-puertas.md",
                a("legado/docs/registro-puertas.md", true),
            ),
            (
                "docs/doctor-deploy/a/b.md",
                a("legado/docs/doctor-deploy/a/b.md", true),
            ),
            (
                ".git/taskcode/gitflow/gitflow-2026-11-16.log",
                a("legado/git-taskcode/gitflow/gitflow-2026-11-16.log", true),
            ),
            (
                ".git/taskcode/puertas.log",
                a("legado/git-taskcode/puertas.log", true),
            ),
            (
                ".git/taskcode/progreso-contador",
                a("legado/git-taskcode/progreso-contador", true),
            ),
            (
                ".git/taskcode/otro/x.txt",
                a("legado/git-taskcode/otro/x.txt", false),
            ),
            (".git/taskcode/cadena.lock", None),
            ("CHANGELOG.md", None),
            ("docs/otro.md", None),
            ("tareas/ROADMAP.md", None),
            ("tareas/04-terminadas/TASK-001/tarea.md", None),
            ("src/main.rs", None),
            (".claude/settings.json", None),
        ] {
            assert_eq!(al_legado(ruta), esperado, "{ruta}");
        }
    }

    /// TASK-212b (decision de Carlos): los tokens de GitHub y GitLab y una
    /// URL con usuario se ven, tambien entre bytes que no son UTF-8; la
    /// palabra sola, una URL sin usuario o un correo, no.
    #[test]
    fn tokens() {
        let cuerpo = "A1".repeat(10);
        for si in [
            format!("x ghp_{cuerpo} y"),
            format!("glpat-{}", "a_-".repeat(7)),
            "remote = https://ana:secreto@github.com/x".to_owned(),
            "HTTP://ana@host".to_owned(),
            format!("\u{f1}ghp_{cuerpo}"),
        ] {
            assert!(tiene_token(si.as_bytes()), "{si}");
        }
        let mut crudo = vec![0xF1, b' '];
        crudo.extend_from_slice(format!("ghp_{cuerpo}").as_bytes());
        assert!(tiene_token(&crudo));
        for no in [
            "los tokens ghp_ y glpat- no van al legado".to_owned(),
            format!("ghp_{}", "a".repeat(CUERPO_DE_TOKEN - 1)),
            "https://github.com/ana/x".to_owned(),
            "correo ana@ejemplo.com".to_owned(),
            "https://@host".to_owned(),
            "ftp://ana@host".to_owned(),
            "https://host/ruta@v1".to_owned(),
        ] {
            assert!(!tiene_token(no.as_bytes()), "{no}");
        }
    }
}
