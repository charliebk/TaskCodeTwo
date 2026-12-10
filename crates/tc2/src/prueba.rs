//! Soporte comun de los tests unitarios que no lanzan git (TASK-182: MEN-3
//! de TASK-057a). El de git esta en `git::prueba`.

/// La lista de `&str` de un test como `Vec<String>`.
pub(crate) fn cadenas(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}
