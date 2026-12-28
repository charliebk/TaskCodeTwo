//! El comparador de globs de tc2 (TASK-183): lo usan la confianza, el
//! carril, el metodo de revision y la seleccion de revisoras.

use globset::{GlobBuilder, GlobMatcher};

/// Como se comparan las mayusculas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mayusculas {
    /// Sin distinguirlas en Windows y macOS, como su sistema de ficheros.
    SegunSistema,
    /// Sin distinguirlas nunca (la seleccion de revisoras, F1-15 decision 3).
    Iguales,
    /// Distinguiéndolas siempre, como comparan GitHub y GitLab los patrones
    /// de CODEOWNERS (TASK-274): en Windows, `/.TASKCODE/` no es dueño de
    /// `.taskcode/`.
    Distintas,
}

/// Compila `glob` como se comparan las rutas en tc2: con los `./` iniciales
/// quitados (como lo admite el validador) y `*` sin cruzar `/`.
pub fn compilar(glob: &str, mayusculas: Mayusculas) -> Result<GlobMatcher, String> {
    let mut g = glob;
    while let Some(r) = g.strip_prefix("./") {
        g = r;
    }
    let sin_mayusculas = match mayusculas {
        Mayusculas::SegunSistema => cfg!(any(windows, target_os = "macos")),
        Mayusculas::Iguales => true,
        Mayusculas::Distintas => false,
    };
    GlobBuilder::new(g)
        .literal_separator(true)
        .case_insensitive(sin_mayusculas)
        .build()
        .map(|g| g.compile_matcher())
        .map_err(|e| e.kind().to_string())
}

/// `ruta` casa con alguno de `globs`; un glob que no compilo (`None`) casa
/// con todo: falla cerrado (lo comparten el carril y el metodo de revision).
pub fn casa_alguno(globs: &[Option<GlobMatcher>], ruta: &str) -> bool {
    globs
        .iter()
        .any(|g| g.as_ref().is_none_or(|g| g.is_match(ruta)))
}

#[cfg(test)]
mod tests {
    use super::{Mayusculas, casa_alguno, compilar};

    /// TASK-183: `./` quitado, `*` sin cruzar `/`, `Iguales` sin
    /// mayusculas en cualquier sistema y el glob invalido que casa con todo.
    #[test]
    fn el_comparador_comun() -> Result<(), String> {
        let g = compilar("././src/*.rs", Mayusculas::Iguales)?;
        assert!(g.is_match("src/a.rs"));
        assert!(g.is_match("SRC/A.RS"));
        assert!(!g.is_match("src/x/a.rs"));
        let s = compilar("src/*.rs", Mayusculas::SegunSistema)?;
        assert_eq!(
            s.is_match("SRC/A.RS"),
            cfg!(any(windows, target_os = "macos"))
        );
        // TASK-274: `Distintas` las distingue en cualquier sistema.
        let d = compilar("src/*.rs", Mayusculas::Distintas)?;
        assert!(d.is_match("src/a.rs"));
        assert!(!d.is_match("SRC/A.RS"));
        assert!(compilar("src/[", Mayusculas::Iguales).is_err());
        let globs = vec![compilar("docs/**", Mayusculas::Iguales).ok()];
        assert!(!casa_alguno(&globs, "src/a.rs"));
        assert!(casa_alguno(&globs, "docs/x.md"));
        let con_invalido = vec![globs[0].clone(), None];
        assert!(casa_alguno(&con_invalido, "src/a.rs"));
        assert!(!casa_alguno(&[], "src/a.rs"));
        Ok(())
    }
}
