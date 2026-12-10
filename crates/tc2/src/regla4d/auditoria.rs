//! Evolucion de la Regla 4D entre dos auditorias (TASK-177, criterio 8 de
//! TASK-170): por D, los hallazgos nuevos, cerrados y abiertos.
//!
//! Lee la tabla de hallazgos de los dos formatos que existen
//! (`docs/auditoria-4d.md`, con `[A1-01](#a1-01)`, `D1`..`D4` y el fichero
//! entre comillas invertidas, y `docs/auditoria-4d-2026-11-25.md`, con
//! `4D-01` y la D por su nombre). Empareja (decision de Carlos, 2026-12-09)
//! por el ID anterior que cite la fila nueva y, si no lo cita, por la misma
//! D y el mismo fichero sin linea, uno a uno.

/// Las cuatro D, en el orden de la salida.
pub const DS: [&str; 4] = ["duplicacion", "desviacion", "diluvio", "disfraz"];

/// Una fila de la tabla de hallazgos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hallazgo {
    /// El ID, sin enlace (`A1-01`, `4D-01`).
    pub id: String,
    /// Indice en [`DS`].
    pub d: usize,
    /// La ruta sin `:linea` ni comillas invertidas.
    pub fichero: String,
    /// La fila entera, donde se buscan los IDs citados.
    pub texto: String,
}

/// Por D (indices de [`DS`]): nuevos, cerrados y abiertos.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Comparacion {
    pub nuevos: [usize; 4],
    pub cerrados: [usize; 4],
    pub abiertos: [usize; 4],
}

/// La D de una celda: `D1`..`D4` o el nombre, con o sin tilde.
fn d_de(celda: &str) -> Option<usize> {
    let c = celda.trim().to_lowercase().replace('ó', "o");
    match c.as_str() {
        "d1" => Some(0),
        "d2" => Some(1),
        "d3" => Some(2),
        "d4" => Some(3),
        _ => DS.iter().position(|d| *d == c),
    }
}

/// La ruta de una celda sin `./` delante y cortada en el primer `:` seguido
/// de una cifra (`a.rs:10`, `a.rs:10-12`, `a.rs:10 (fn x)`); un `:` que no
/// va seguido de cifra se queda (`C:\x`).
fn ruta_sin_linea(celda: &str) -> &str {
    let r = celda.trim_start_matches("./");
    let corte = r
        .match_indices(':')
        .map(|(i, _)| i)
        .find(|&i| r[i + 1..].starts_with(|c: char| c.is_ascii_digit()));
    corte.map_or(r, |i| &r[..i])
}

/// Las celdas de una fila `| a | b |`, recortadas. Una `|` dentro de una
/// celda (escapada o entre comillas invertidas) la parte: las auditorias no
/// la usan en las columnas de ID, D y fichero (MEN-3 aceptado).
fn celdas(linea: &str) -> Vec<&str> {
    let l = linea.trim();
    let l = l.strip_prefix('|').unwrap_or(l);
    let l = l.strip_suffix('|').unwrap_or(l);
    l.split('|').map(str::trim).collect()
}

/// Las columnas de ID, D y fichero de una cabecera, si las tiene.
fn columnas(cabecera: &[&str]) -> Option<(usize, usize, usize)> {
    let pos = |f: &dyn Fn(&str) -> bool| cabecera.iter().position(|c| f(&c.to_lowercase()));
    let id = pos(&|c| c == "id")?;
    let d = pos(&|c| c == "d" || c == "regla")?;
    let fichero = pos(&|c| c == "fichero" || c.starts_with("fichero:"))?;
    Some((id, d, fichero))
}

/// Los hallazgos de la primera tabla de `md` con columnas de ID, D y
/// fichero; vacio si no hay ninguna. Las filas sin D reconocible no cuentan.
pub fn leer(md: &str) -> Vec<Hallazgo> {
    let mut lineas = md.trim_start_matches('\u{feff}').lines();
    let cols = loop {
        let Some(l) = lineas.next() else {
            return Vec::new();
        };
        if l.trim_start().starts_with('|')
            && let Some(c) = columnas(&celdas(l))
        {
            break c;
        }
    };
    let (ci, cd, cf) = cols;
    let mut v = Vec::new();
    for l in lineas.skip(1) {
        if !l.trim_start().starts_with('|') {
            break;
        }
        let c = celdas(l);
        let (Some(id), Some(d), Some(f)) = (c.get(ci), c.get(cd), c.get(cf)) else {
            continue;
        };
        let Some(d) = d_de(d) else {
            continue;
        };
        let id = id
            .strip_prefix('[')
            .and_then(|r| r.split_once(']'))
            .map_or(*id, |(i, _)| i);
        // Un ID vacio "citaria" cualquier fila (MEN-8 de calidad, ronda 2).
        if id.is_empty() {
            continue;
        }
        // La fila sin su celda ID, para que el ID propio no cuente como cita
        // de uno anterior con el mismo numero (IMP-1 de rust en la ronda 1).
        let texto = c
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != ci)
            .map(|(_, x)| *x)
            .collect::<Vec<_>>()
            .join(" | ");
        v.push(Hallazgo {
            id: id.to_owned(),
            d,
            fichero: ruta_sin_linea(f.trim_matches('`')).to_owned(),
            texto,
        });
    }
    v
}

/// Si `texto` cita `id` como palabra entera (sin letra, cifra ni `-`
/// pegadas: `A4-1` no es `A4-12`).
fn cita(texto: &str, id: &str) -> bool {
    let pegado = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-');
    texto.match_indices(id).any(|(i, _)| {
        !pegado(texto[..i].chars().next_back()) && !pegado(texto[i + id.len()..].chars().next())
    })
}

/// La comparacion de `anterior` con `nueva`: primero las citas de ID (una
/// fila nueva que cita varios IDs anteriores los deja todos abiertos: IMP-1
/// de la ronda 1), despues D y fichero, uno a uno.
///
/// - `abiertos`: los anteriores que siguen, en la D de la fila nueva que los
///   recoge;
/// - `cerrados`: los anteriores sin pareja, en su D;
/// - `nuevos`: las filas nuevas sin pareja, en su D.
///
/// Asi `cerrados + abiertos` es el total de la anterior. Por D solo cuadra si
/// ningun hallazgo cambia de D, porque `abiertos` va en la D nueva.
pub fn comparar(anterior: &[Hallazgo], nueva: &[Hallazgo]) -> Comparacion {
    // Para cada anterior, la D de la fila nueva que lo recoge.
    let mut sigue: Vec<Option<usize>> = vec![None; anterior.len()];
    let mut pareja = vec![false; nueva.len()];
    for (j, n) in nueva.iter().enumerate() {
        for (i, a) in anterior.iter().enumerate() {
            if sigue[i].is_none() && cita(&n.texto, &a.id) {
                sigue[i] = Some(n.d);
                pareja[j] = true;
            }
        }
    }
    for (j, n) in nueva.iter().enumerate() {
        if pareja[j] {
            continue;
        }
        if let Some(i) = (0..anterior.len()).find(|&i| {
            sigue[i].is_none() && anterior[i].d == n.d && anterior[i].fichero == n.fichero
        }) {
            sigue[i] = Some(n.d);
            pareja[j] = true;
        }
    }
    let mut c = Comparacion::default();
    for (n, p) in nueva.iter().zip(&pareja) {
        if !p {
            c.nuevos[n.d] += 1;
        }
    }
    for (a, s) in anterior.iter().zip(&sigue) {
        match s {
            Some(d) => c.abiertos[*d] += 1,
            None => c.cerrados[a.d] += 1,
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Recorte del formato de `docs/auditoria-4d.md` (TASK-138).
    const PRIMERA: &str = "# Auditoria\n\n| D | n |\n|---|---|\n| D1 | 3 |\n\n\
        | ID | Severidad | Regla | fichero:línea | Resumen | Evidencia | Verificado | Tarea |\n\
        |---|---|---|---|---|---|---|---|\n\
        | [A1-01](#a1-01) | IMPORTANTE | D1 | `crates/a.rs:742` | x | y | z | t |\n\
        | [A1-02](#a1-02) | MENOR | D3 | `crates/b.rs:10` | x | y | z | t |\n\
        | [A4-1](#a4-1) | MENOR | D2 | `crates/c.rs:1` | x | y | z | t |\n\
        | [A4-12](#a4-12) | MENOR | D3 | `crates/d.rs:5` | x | y | z | t |\n\
        | [A5-01](#a5-01) | IMPORTANTE | D4 | `crates/e.rs:9` | x | y | z | t |\n\
        \nTexto despues.\n";

    /// Recorte del formato de `docs/auditoria-4d-2026-11-25.md`.
    const SEGUNDA: &str = "# Auditoria 2\n\n## Hallazgos\n\n\
        | ID | D | Severidad | Fichero | Hallazgo | Ola |\n\
        |---|---|---|---|---|---|\n\
        | 4D-01 | Duplicacion | IMPORTANTE | crates/a.rs:800 | sigue | 1 |\n\
        | 4D-02 | Diluvio | MENOR | crates/z.rs:3 | Caso A4-12, sigue abierto | 1 |\n\
        | 4D-03 | Duplicación | IMPORTANTE | crates/n.rs:1 | nuevo | 2 |\n\
        | 4D-04 | Disfraz | IMPORTANTE | crates/e.rs:9 | sigue | 2 |\n\
        | 4D-05 | Disfraz | IMPORTANTE | crates/e.rs:20 | otro del mismo fichero | 2 |\n";

    #[test]
    fn leer_los_dos_formatos() {
        let a = leer(PRIMERA);
        assert_eq!(a.len(), 5);
        assert_eq!(
            (a[0].id.as_str(), a[0].d, a[0].fichero.as_str()),
            ("A1-01", 0, "crates/a.rs")
        );
        assert_eq!((a[2].id.as_str(), a[2].d), ("A4-1", 1));
        let b = leer(SEGUNDA);
        assert_eq!(b.len(), 5);
        assert_eq!(
            (b[2].id.as_str(), b[2].d, b[2].fichero.as_str()),
            ("4D-03", 0, "crates/n.rs")
        );
        assert_eq!(b[1].d, 2);
        assert!(leer("| a | b |\n|---|---|\n| 1 | 2 |\n").is_empty());
    }

    #[test]
    fn comparar_por_id_citado_y_por_fichero() {
        let c = comparar(&leer(PRIMERA), &leer(SEGUNDA));
        // A1-01 sigue por fichero; A4-12 sigue por la cita aunque cambie de
        // fichero (no A4-1, que es otro ID); A5-01 sigue una sola vez: el
        // segundo de e.rs es nuevo. Cerrados: A1-02 y A4-1.
        assert_eq!(c.abiertos, [1, 0, 1, 1]);
        assert_eq!(c.nuevos, [1, 0, 0, 1]);
        assert_eq!(c.cerrados, [0, 1, 1, 0]);
        // Sin la cita, A4-12 se cerraria y 4D-02 seria nuevo.
        let mut sin = leer(SEGUNDA);
        sin[1].texto = "| 4D-02 | Diluvio | MENOR | crates/z.rs:3 | sigue | 1 |".to_owned();
        let c = comparar(&leer(PRIMERA), &sin);
        assert_eq!((c.abiertos[2], c.nuevos[2], c.cerrados[2]), (0, 1, 2));
    }

    /// IMP-1 de la ronda 1: `4D-80` de la segunda auditoria cita A5-11 y
    /// A5-12; los dos siguen abiertos, y en la D de la fila nueva.
    #[test]
    fn una_fila_que_cita_dos_ids_los_deja_abiertos() {
        let anterior = "| ID | Regla | fichero:línea |
|---|---|---|
            | [A5-11](#a5-11) | D3 | `x.rs:1` |
            | [A5-12](#a5-12) | D1 | `y.rs:2` |
";
        let nueva = "| ID | D | Fichero | Hallazgo |
|---|---|---|---|
            | 4D-80 | Diluvio | z.rs:3 | Casos A5-11 y A5-12, abiertos |
";
        let c = comparar(&leer(anterior), &leer(nueva));
        assert_eq!(c.abiertos, [0, 0, 2, 0]);
        assert_eq!(c.cerrados, [0; 4]);
        assert_eq!(c.nuevos, [0; 4]);
    }

    fn tabla(filas: &str) -> String {
        format!("| ID | D | Fichero | Hallazgo |\n|---|---|---|---|\n{filas}")
    }

    /// IMP-1 de rust: con la numeracion `4D-NN` en las dos, el ID propio de
    /// la fila nueva no es una cita del anterior con el mismo numero.
    #[test]
    fn el_id_propio_no_es_una_cita() {
        let a = leer(&tabla(
            "| 4D-01 | Duplicacion | a.rs:1 | x |\n| 4D-02 | Diluvio | b.rs:1 | y |\n",
        ));
        let n = leer(&tabla(
            "| 4D-01 | Disfraz | z.rs:1 | x |\n| 4D-02 | Desviacion | y.rs:1 | y |\n",
        ));
        let c = comparar(&a, &n);
        assert_eq!(c.nuevos, [0, 1, 0, 1]);
        assert_eq!(c.cerrados, [1, 0, 1, 0]);
        assert_eq!(c.abiertos, [0; 4]);
    }

    /// MEN-5 de rust: uno a uno por cita, la D en el emparejamiento por
    /// fichero y la tabla que acaba en la primera linea que no es fila.
    #[test]
    fn uno_a_uno_por_cita_d_por_fichero_y_fin_de_tabla() {
        let a = leer(&tabla(
            "| A1 | Diluvio | a.rs:1 | x |\n| A2 | Diluvio | m.rs:1 | x |\n",
        ));
        // Dos filas citan A1: solo la primera lo recoge; la segunda es nueva.
        // m.rs con otra D no empareja con A2. B4 es de despues de la tabla.
        let n = leer(&tabla(
            "| B1 | Diluvio | q.rs:1 | Caso A1 |\n| B2 | Diluvio | r.rs:1 | Caso A1 |\n\
             | B3 | Disfraz | m.rs:9 | otro |\n\nTexto\n| B4 | Diluvio | s.rs:1 | fuera |\n",
        ));
        assert_eq!(n.len(), 3);
        let c = comparar(&a, &n);
        assert_eq!(c.nuevos, [0, 0, 1, 1]);
        assert_eq!(c.cerrados, [0, 0, 1, 0]);
        assert_eq!(c.abiertos, [0, 0, 1, 0]);
    }

    /// MEN-2 y MEN-4 de rust: BOM al principio, `./` y rutas de Windows.
    #[test]
    fn bom_y_rutas() {
        let md = "\u{feff}| ID | D | Fichero |\n|---|---|---|\n\
                  | A | D1 | ./crates/a.rs:3 |\n| B | D1 | C:\\x\\a.rs:10-12 |\n\
                  | C | D1 | sin/linea.rs |\n| E | D1 | C:\\x\\b.rs |\n\
                  | F | D1 | a.rs:10 (fn x) |\n|  | D1 | vacio.rs:1 |\n";
        let f: Vec<String> = leer(md).into_iter().map(|x| x.fichero).collect();
        // MEN-1 de rust (ronda 2): texto tras la linea; MEN-8 de calidad: el
        // ID vacio no entra.
        assert_eq!(
            f,
            [
                "crates/a.rs",
                "C:\\x\\a.rs",
                "sin/linea.rs",
                "C:\\x\\b.rs",
                "a.rs"
            ]
        );
    }

    #[test]
    fn la_cita_es_palabra_entera() {
        assert!(!cita("A4-12-b", "A4-12"));
        assert!(cita("Caso A4-12, sigue", "A4-12"));
        assert!(!cita("Caso A4-12, sigue", "A4-1"));
        assert!(!cita("XA4-12", "A4-12"));
    }
}
