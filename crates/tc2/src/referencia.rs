//! Referencia de las ordenes de `tc2` (F8-5, TASK-062a): sale del catalogo
//! (cada `USO_X` con su `QUE_X`) y la usan `docs/referencia*.md`, `tc2
//! ayuda` y el uso global de los errores de uso. Una sola fuente: lo que
//! dice la referencia es lo que imprime el binario.
//!
//! Hueco aceptado por escrito (plan de TASK-062a, decision 4): que cada orden
//! del `match` de `ejecutar_en` tenga su `USO_*` no se comprueba aqui; se
//! comprueba el sentido contrario (cada orden de la referencia existe).
//! Fuera de la referencia queda `estado --stdin`, la entrada interna de la
//! status line (F3-12), que no teclea una persona.

use crate::Salida;
use crate::contrato::{Informe, Resultado};
use crate::i18n::catalogo::{self, referencia as txt};
use crate::i18n::{Idioma, Mensaje, Texto};

/// Nombre de la orden.
pub const NOMBRE: &str = "ayuda";

/// Una orden de la referencia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entrada {
    /// La orden, primer token de su uso (`plan`, `actualizar-rama`...).
    pub orden: &'static str,
    /// El uso sin su prefijo «uso: ».
    pub uso: &'static str,
    /// Que hace, en una linea.
    pub que: &'static str,
}

/// La pareja `QUE_X` de un `USO_X`, si existe.
pub fn que_de(uso: &Texto) -> Option<&'static Texto> {
    let clave = uso.clave.replacen("::USO_", "::QUE_", 1);
    catalogo::todos().find(|t| t.clave == clave)
}

/// El cuerpo de una plantilla de uso, sin «uso: » ni «usage: ».
fn cuerpo(plantilla: &'static str) -> &'static str {
    plantilla
        .split_once(": ")
        .map_or(plantilla, |(_, cuerpo)| cuerpo)
}

/// Las ordenes en el orden del catalogo.
pub fn entradas(idioma: Idioma) -> Vec<Entrada> {
    catalogo::usos()
        .map(|t| {
            let uso = cuerpo(t.en_idioma(idioma));
            Entrada {
                orden: uso.split_whitespace().next().unwrap_or(uso),
                uso,
                que: que_de(t).map_or("", |q| q.en_idioma(idioma)),
            }
        })
        .collect()
}

/// Las ordenes por nombre, para la lista y el documento.
fn ordenadas(idioma: Idioma) -> Vec<Entrada> {
    let mut e = entradas(idioma);
    e.sort_by_key(|e| e.orden);
    e
}

/// El documento `docs/referencia.md` (o `.en.md`), con fin de linea `\n`.
pub fn markdown(idioma: Idioma) -> String {
    let e = ordenadas(idioma);
    let mut s = format!(
        "# {}\n\n<!-- {} -->\n\n{}\n\n{}\n|---|---|\n",
        Mensaje::nuevo(&txt::TITULO).texto(idioma),
        Mensaje::nuevo(&txt::GENERADO).texto(idioma),
        Mensaje::nuevo(&txt::INTRO).texto(idioma),
        Mensaje::nuevo(&txt::CABECERA_TABLA).texto(idioma),
    );
    for x in &e {
        s.push_str(&format!("| [`{0}`](#{0}) | {1} |\n", x.orden, x.que));
    }
    for x in &e {
        s.push_str(&format!(
            "\n## {}\n\n{}\n\n```text\ntc2 {}\n```\n",
            x.orden, x.que, x.uso
        ));
    }
    s
}

/// La lista para el terminal: una orden por linea con lo que hace.
pub fn lista(idioma: Idioma) -> String {
    let e = ordenadas(idioma);
    let ancho = e.iter().map(|x| x.orden.len()).max().unwrap_or(0);
    e.iter()
        .map(|x| format!("  {:ancho$}  {}\n", x.orden, x.que))
        .collect()
}

/// Lo que dice `tc2 ayuda <orden>`: su uso y lo que hace.
pub fn de_orden(nombre: &str, idioma: Idioma) -> Option<String> {
    entradas(idioma)
        .into_iter()
        .find(|x| x.orden == nombre)
        .map(|x| format!("tc2 {}\n{}\n", x.uso, x.que))
}

/// `tc2 ayuda [--json] [<orden>]`, y sus alias `tc2 --help` / `-h`:
/// linea de contrato y, sin `--json`, el texto detras.
pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
    let (informe, texto) = match args {
        [] => {
            let nombres = ordenadas(idioma)
                .iter()
                .map(|x| x.orden.to_owned())
                .collect();
            (
                Informe::nuevo(NOMBRE, Resultado::Ok).con_lista("ordenes", nombres),
                Some(lista(idioma)),
            )
        }
        [nombre] => match entradas(idioma).into_iter().find(|x| x.orden == nombre) {
            Some(x) => (
                Informe::nuevo(NOMBRE, Resultado::Ok)
                    .con("orden", x.orden)
                    .con("uso", x.uso)
                    .con("que", x.que),
                de_orden(nombre, idioma),
            ),
            None => (
                Informe::nuevo(NOMBRE, Resultado::Uso)
                    .con("motivo", "orden-desconocida")
                    .con("orden", nombre.as_str())
                    .diagnostico(&txt::USO_AYUDA),
                None,
            ),
        },
        _ => (
            Informe::nuevo(NOMBRE, Resultado::Uso)
                .con("motivo", "argumentos-de-mas")
                .diagnostico(&txt::USO_AYUDA),
            None,
        ),
    };
    let mut s = informe.salida_en(json, idioma);
    if let (false, Some(t)) = (json, texto) {
        s.stdout.push_str(&t);
    }
    s
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::*;

    /// Criterio 1 de TASK-062a: cada `USO_*` tiene su `QUE_*`, en una linea
    /// y sin huecos, y cada orden sale una sola vez.
    #[test]
    fn cada_uso_tiene_su_que_y_nombre_unico() {
        for t in catalogo::usos() {
            let q = que_de(t).unwrap_or_else(|| panic!("{}: falta su QUE_", t.clave));
            for texto in [q.es, q.en] {
                assert!(!texto.contains('\n'), "{}: mas de una linea", q.clave);
                assert!(!texto.contains('{'), "{}: tiene huecos", q.clave);
                assert!(!texto.contains('|'), "{}: rompe la tabla", q.clave);
            }
        }
        for idioma in [Idioma::Es, Idioma::En] {
            let mut vistas = std::collections::HashSet::new();
            for e in entradas(idioma) {
                assert!(vistas.insert(e.orden), "{}: repetida", e.orden);
            }
        }
    }

    #[test]
    fn ayuda_de_una_orden_y_desconocida() {
        let s = orden(&["plan".to_owned()], false, Idioma::Es);
        assert_eq!(s.codigo, 0);
        assert!(s.stdout.starts_with("ayuda ok orden=plan "), "{}", s.stdout);
        assert!(
            s.stdout.contains("\ntc2 plan [--json] TASK-NNN"),
            "{}",
            s.stdout
        );
        let s = orden(&["nada".to_owned()], false, Idioma::En);
        assert_eq!(s.codigo, Resultado::Uso.codigo());
        assert_eq!(s.stderr, format!("{}\n", txt::USO_AYUDA.en));
        let s = orden(
            &["plan".to_owned(), "guardar".to_owned()],
            false,
            Idioma::Es,
        );
        assert_eq!(s.codigo, Resultado::Uso.codigo());
        assert!(
            s.stdout.contains("motivo=argumentos-de-mas"),
            "{}",
            s.stdout
        );
        let s = orden(&[], true, Idioma::Es);
        assert!(
            s.stdout.contains("\"ordenes\":[\"actualizar\""),
            "{}",
            s.stdout
        );
        assert!(!s.stdout.contains("\n  "), "con --json no va el texto");
    }
}
