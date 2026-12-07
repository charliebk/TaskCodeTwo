//! Minutos de CI «repetidos» (F8-1 parte c, TASK-058c): pares
//! `(arbol, perfil)` con mas de una linea `ejecutada` en el resumen del
//! check `verificacion` (F5-2). No son minutos de reloj: la linea no lleva
//! duracion. La cifra 15 de 44 de TASK-403 sale de ficheros locales de
//! ToolsaWeb y no se reproduce por la API ([`NOTA_TASK_403`]).

use std::collections::HashMap;

/// Nota fija (texto y JSON): la cifra de TASK-403 no es medible por la API.
pub const NOTA_TASK_403: &str = "la cifra 15 de 44 de TASK-403 (ToolsaWeb) sale de \
.estado/verificar-selectiva.txt y .estado/verificar-completa.txt; la linea \
arbol= del check verificacion no lleva duracion y no se reproduce por la API";

/// Una linea F5-2 parseada (`arbol` y `perfil`); el resto de campos no
/// entran en el conteo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linea {
    pub arbol: String,
    pub perfil: String,
    /// Solo `ejecutada` suma; `reutilizada de <sha>` no.
    pub ejecutada: bool,
}

/// Parsea una linea `arbol=… perfil=… … ejecutada|reutilizada de …`.
/// Otras lineas del resumen (p. ej. `perfiles=`) dan `None`.
pub fn parsear_linea(texto: &str) -> Option<Linea> {
    let t = texto.trim();
    if !t.starts_with("arbol=") {
        return None;
    }
    let mut arbol = None;
    let mut perfil = None;
    let mut ejecutada = None;
    let mut resto = t;
    // Campos clave=valor hasta el estado, que no lleva `=`.
    while let Some(eq) = resto.find('=') {
        let clave = &resto[..eq];
        let despues = &resto[eq + 1..];
        let (valor, siguiente) = match despues.find(' ') {
            Some(i) => (&despues[..i], &despues[i + 1..]),
            None => (despues, ""),
        };
        match clave {
            "arbol" => arbol = Some(valor.to_owned()),
            "perfil" => perfil = Some(valor.to_owned()),
            _ => {}
        }
        resto = siguiente;
        if resto.is_empty() {
            break;
        }
        // El estado no es clave=valor.
        if !resto.contains('=') {
            ejecutada = if resto == "ejecutada" || resto.starts_with("ejecutada ") {
                Some(true)
            } else if resto.starts_with("reutilizada") {
                Some(false)
            } else {
                None
            };
            break;
        }
    }
    Some(Linea {
        arbol: arbol?,
        perfil: perfil?,
        ejecutada: ejecutada?,
    })
}

/// Cuantas lineas `arbol=` hay en un resumen de check (una por linea).
pub fn lineas_de_resumen(resumen: &str) -> Vec<Linea> {
    resumen.lines().filter_map(parsear_linea).collect()
}

/// Numero de pares `(arbol, perfil)` con mas de una `ejecutada` en el saco.
pub fn repetidas(lineas: &[Linea]) -> u64 {
    let mut por_par: HashMap<(&str, &str), u64> = HashMap::new();
    for l in lineas {
        if l.ejecutada {
            *por_par
                .entry((l.arbol.as_str(), l.perfil.as_str()))
                .or_default() += 1;
        }
    }
    por_par.values().filter(|&&n| n > 1).count() as u64
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn ej(arbol: &str, perfil: &str, ejecutada: bool) -> Linea {
        Linea {
            arbol: arbol.into(),
            perfil: perfil.into(),
            ejecutada,
        }
    }

    /// Criterio 1: dos `ejecutada` del mismo par → 1; con `reutilizada`, 0.
    #[test]
    fn repetidas_si_el_par_tiene_dos_ejecutadas() {
        let dos = [ej("aaa", "rapida", true), ej("aaa", "rapida", true)];
        assert_eq!(repetidas(&dos), 1);
        let mezcla = [ej("aaa", "rapida", true), ej("aaa", "rapida", false)];
        assert_eq!(repetidas(&mezcla), 0);
        let texto = "arbol=aaa perfil=rapida runner=r clave=k local=h origen=deadbeef ejecutada\n\
             arbol=aaa perfil=rapida runner=r clave=k local=h origen=cafebabe reutilizada de deadbeef\n";
        let l = lineas_de_resumen(texto);
        assert_eq!(l.len(), 2);
        assert!(l[0].ejecutada);
        assert!(!l[1].ejecutada);
        assert_eq!(repetidas(&l), 0);
    }

    /// Criterio 1: una ejecutada por PR no es repeticion; juntas en el repo, si.
    #[test]
    fn el_repo_no_suma_las_tareas() {
        let pr1 = [ej("aaa", "rapida", true)];
        let pr2 = [ej("aaa", "rapida", true)];
        assert_eq!(repetidas(&pr1), 0);
        assert_eq!(repetidas(&pr2), 0);
        let mut repo = pr1.to_vec();
        repo.extend_from_slice(&pr2);
        assert_eq!(repetidas(&repo), 1);
    }

    #[test]
    fn parsear_ignora_otras_lineas() {
        assert!(parsear_linea("perfiles=rapida,completa").is_none());
        assert!(parsear_linea("").is_none());
        let l = parsear_linea(
            "  arbol=abc perfil=completa runner=ubuntu clave=1 local=2 origen=abc ejecutada  ",
        )
        .unwrap();
        assert_eq!(l.arbol, "abc");
        assert_eq!(l.perfil, "completa");
        assert!(l.ejecutada);
    }
}
