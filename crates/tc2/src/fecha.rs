//! Fechas UTC sin dependencias (A8-03): el instante `AAAA-MM-DDTHH:MM:SSZ`
//! de las transiciones, la marca de sincronizacion y la estimacion (F3-5b,
//! D6a), y la fecha civil del algoritmo de Howard Hinnant, una sola vez.
//!
//! El calculo y el reloj viven en `distribucion::fecha` (4D-53, 4D-51), que
//! tambien usa `xtask`; aqui se reexportan para que `tc2` siga llamando a
//! `crate::fecha`.

pub(crate) use distribucion::fecha::fecha_de_dias;
pub use distribucion::fecha::{ahora, instante};

/// Fecha de hoy en UTC, `AAAA-MM-DD`.
pub(crate) fn hoy() -> String {
    fecha_de_dias(i64::try_from(ahora() / 86_400).unwrap_or(0))
}
