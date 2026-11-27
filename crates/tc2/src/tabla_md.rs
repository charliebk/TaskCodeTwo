//! Tablas Markdown (4D-60): el unico partido de celdas de una fila
//! `| a | b |` y la lectura de una tabla por su cabecera.

/// Las celdas de `linea`, sin espacios, si empieza (tras los espacios) por
/// `|`; si no, `None`.
pub(crate) fn celdas(linea: &str) -> Option<Vec<&str>> {
    let l = linea.trim();
    l.starts_with('|')
        .then(|| l.trim_matches('|').split('|').map(str::trim).collect())
}

/// Las filas de la primera tabla Markdown de `texto` como mapas cabecera →
/// celda (como `tabla_md` de la PoC de F1-17: la primera fila es la
/// cabecera y la segunda, el separador). Sin cabecera y separador, ninguna.
pub(crate) fn tabla(texto: &str) -> Vec<Vec<(&str, &str)>> {
    let filas: Vec<Vec<&str>> = texto.lines().filter_map(celdas).collect();
    let Some(cabecera) = filas.first() else {
        return Vec::new();
    };
    if filas.len() < 2 {
        return Vec::new();
    }
    filas
        .iter()
        .skip(2)
        .map(|f| cabecera.iter().copied().zip(f.iter().copied()).collect())
        .collect()
}

/// Celda `clave` de una fila de [`tabla`].
pub(crate) fn celda<'a>(fila: &[(&str, &'a str)], clave: &str) -> Option<&'a str> {
    fila.iter().find(|(k, _)| *k == clave).map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celdas_de_una_fila() {
        assert_eq!(celdas("texto | a |"), None);
        assert_eq!(celdas("  |  a | b  |c|  "), Some(vec!["a", "b", "c"]));
        assert_eq!(celdas("|| 3 |"), Some(vec!["3"]));
    }

    /// Venia de `estimacion::real` (`fechas_exactas_y_tablas`).
    #[test]
    fn tabla_por_cabecera() {
        let t = tabla("## X\n| a | b |\n|---|---|\n| 1 | 2 |\n|| 3 |\ntexto\n| 4 |\n");
        assert_eq!(
            t,
            vec![
                vec![("a", "1"), ("b", "2")],
                vec![("a", "3")],
                vec![("a", "4")],
            ]
        );
        assert!(tabla("| solo cabecera |\n").is_empty());
        assert_eq!(celda(&t[0], "b"), Some("2"));
        assert_eq!(celda(&t[1], "b"), None);
    }
}
