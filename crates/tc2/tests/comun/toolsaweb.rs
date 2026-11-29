//! Instantanea de ToolsaWeb (TASK-030; SHA en la cabecera de cada fichero):
//! `tareas.tsv` y `hitos.txt` salen de `cargar` y `titulos_de_hitos` de
//! `scripts/grafo-tareas.py`, y `esperado.txt` son las lineas «En marcha» y
//! «Listas para empezar» del `ROADMAP.md` de ese commit. El unico lector de
//! `tareas.tsv` (4D-91): lo usan los tests de integracion (`roadmap.rs`) y
//! los unitarios de `grafo.rs`, que lo incluyen con `#[path]` (como 4D-29).

pub const TW_TAREAS: &str = include_str!("../fixtures/toolsaweb-1fc94425/tareas.tsv");
pub const TW_HITOS: &str = include_str!("../fixtures/toolsaweb-1fc94425/hitos.txt");
pub const TW_ESPERADO: &str = include_str!("../fixtures/toolsaweb-1fc94425/esperado.txt");

/// Una fila de `tareas.tsv`:
/// `id\tsprint\testado\tdescartada(si|no)\tdependencias(,)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilaTw {
    pub id: String,
    pub sprint: u32,
    pub estado: String,
    pub descartada: bool,
    pub dependencias: Vec<String>,
}

/// Las filas de [`TW_TAREAS`].
pub fn filas() -> Vec<FilaTw> {
    leer(TW_TAREAS)
}

/// Lee un TSV con el formato de [`FilaTw`] (sin lineas vacias ni de
/// comentario `#`). Contrato estricto: un sprint que no es un numero es un
/// fixture roto y hace `panic!` con la linea.
pub fn leer(tsv: &str) -> Vec<FilaTw> {
    tsv.lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let campo = |i: usize| c.get(i).copied().unwrap_or_default();
            FilaTw {
                id: campo(0).to_owned(),
                sprint: campo(1)
                    .parse()
                    .unwrap_or_else(|_| panic!("tareas.tsv: sprint no numerico en «{l}»")),
                estado: campo(2).to_owned(),
                descartada: campo(3) == "si",
                dependencias: campo(4)
                    .split(',')
                    .filter(|d| !d.is_empty())
                    .map(str::to_owned)
                    .collect(),
            }
        })
        .collect()
}
