//! Catalogo de mensajes, un modulo por zona del codigo: cada carpeta de
//! `src/` escribe sus entradas en el suyo y no se pisan.

use super::Texto;

/// Declara los modulos del catalogo y genera `todos()` desde la misma lista:
/// un modulo declarado entra solo en el recorrido de `catalogo_completo`.
macro_rules! modulos {
    ($($modulo:ident),* $(,)?) => {
        $(pub mod $modulo;)*

        /// Todas las entradas del catalogo.
        pub fn todos() -> impl Iterator<Item = &'static Texto> {
            [$($modulo::TODOS),*].into_iter().flatten().copied()
        }
    };
}

/// El uso de cada orden: las entradas cuyo nombre empieza por `USO_`, en el
/// orden del catalogo. Es la fuente del uso global de `tc2`.
pub fn usos() -> impl Iterator<Item = &'static Texto> {
    todos().filter(|t| {
        t.clave
            .rsplit_once("::")
            .is_some_and(|(_, nombre)| nombre.starts_with("USO_"))
    })
}

modulos!(
    actualizar,
    auto,
    ciclo,
    cli,
    comun,
    config,
    desinstalar,
    doctor,
    estado,
    estimacion,
    git,
    hallazgos,
    identidad,
    importar,
    init,
    lote,
    metricas,
    panel,
    plan,
    plataforma,
    presencia,
    progreso,
    referencia,
    release,
    revision,
    roadmap,
    seleccion,
    siguiente,
    tablero,
    terminar,
    toma,
    verificacion,
);
