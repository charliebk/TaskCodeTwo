//! Regla 4D (F7-5): pistas deterministas para quien revisa, sin modelo.
//!
//! [`duplicacion`]: bloques nuevos del diff que ya estaban en la rama base
//! (TASK-170c), que `tc2 hallazgos candidatos` saca como Candidatos 4D.
//! [`alcance`]: desviacion del plan aprobado y diluvio, avisos de `review`
//! que nunca rechazan (TASK-176).

pub mod alcance;
pub mod duplicacion;
