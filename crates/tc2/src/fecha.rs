//! Fechas UTC sin dependencias (A8-03): el instante `AAAA-MM-DDTHH:MM:SSZ`
//! de las transiciones, la marca de sincronizacion y la estimacion (F3-5b,
//! D6a), y la fecha civil del algoritmo de Howard Hinnant, una sola vez.
//!
//! El calculo vive en `distribucion::fecha` (4D-53), que tambien usa `xtask`;
//! aqui se reexporta para que `tc2` siga llamando a `crate::fecha`.

pub(crate) use distribucion::fecha::fecha_de_dias;
pub use distribucion::fecha::instante;
