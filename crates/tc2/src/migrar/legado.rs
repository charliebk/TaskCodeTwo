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
    f(17, "fm:modelo_sugerido", T),
    f(18, "fm:estado", T),
    f(19, "fm:plan_aprobado", T),
    f(20, "fm:rama", T),
    f(21, "fm:asignado_a", T),
    f(22, "fm:agente_revisor", T),
    f(23, "fm:skills_recomendados", T),
    f(24, "fm:regla_seleccion_skill", T),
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
    /// entre las primeras comillas invertidas de la segunda columna) y tipo.
    fn del_adr() -> Vec<(u8, String, String)> {
        let tabla = ADR
            .split_once("### Tabla de inventario")
            .map(|x| x.1)
            .unwrap_or_default();
        tabla
            .lines()
            .take_while(|l| !l.starts_with("##"))
            .filter_map(|l| {
                let c: Vec<&str> = l.split('|').map(str::trim).collect();
                let n = c.get(1)?.parse().ok()?;
                let patron = c.get(2)?.split('`').nth(1)?.to_owned();
                Some((n, patron, (*c.get(6)?).to_owned()))
            })
            .collect()
    }

    /// El catalogo es la tabla del ADR: mismas filas, en orden, con el mismo
    /// patron y tipo; cambiar una sin la otra pone esto en rojo.
    #[test]
    fn es_la_tabla_del_adr() {
        let adr = del_adr();
        let catalogo: Vec<(u8, String, String)> = FILAS
            .iter()
            .map(|x| (x.n, x.patron.to_owned(), x.tipo.nombre().to_owned()))
            .collect();
        assert_eq!(catalogo, adr);
        let numeros: Vec<u8> = FILAS.iter().map(|x| x.n).collect();
        assert_eq!(numeros, (1..=85).collect::<Vec<u8>>());
        // Solo las `cfg:` traducidas llevan ruta.
        for x in FILAS {
            let con_ruta = x.patron.starts_with("cfg:") && x.tipo == Tipo::Traducido;
            assert_eq!(!x.ruta.is_empty(), con_ruta, "{}", x.n);
        }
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
}
