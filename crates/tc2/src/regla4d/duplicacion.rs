//! Candidatos de duplicacion (TASK-170c): bloques de [`LINEAS`] lineas
//! significativas del lado nuevo del diff iguales, una vez normalizados, a
//! otros de la rama base. Son pistas, no hallazgos: quien revisa decide.
//!
//! Puro: no conoce git ni el formato del diff. Independiente del lenguaje:
//! compara texto normalizado (sin sangria, espacios seguidos a uno, sin
//! lineas vacias, sin lineas sin letras ni digitos como `}` o `);` y sin
//! pasos `uses:` de workflow). Un bloque con menos de [`FORMAS`] formas de
//! linea distintas (un `match` de literales, una lista de claves) no cuenta.
//! Quedan fuera las rutas de `tareas/`, los ficheros de la base grandes o
//! binarios y las coincidencias con el mismo fichero (codigo movido).

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Lineas significativas seguidas que forman un bloque.
pub const LINEAS: usize = 6;

/// Formas de linea distintas que necesita un bloque para contar.
pub const FORMAS: usize = 4;

/// Candidatos que se muestran como mucho.
pub const TOPE: usize = 20;

/// Originales que se nombran por candidato.
pub const ORIGINALES: usize = 3;

/// Bytes a partir de los que un fichero de la base no se compara.
pub const TOPE_BLOB: usize = 512 * 1024;

/// Un bloque nuevo que ya estaba en la base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidato {
    /// Fichero y primera linea del bloque nuevo.
    pub nuevo: (String, u32),
    /// Ficheros y lineas de la base con el mismo bloque, ordenados.
    pub originales: Vec<(String, u32)>,
}

impl Candidato {
    /// `` `nuevo:linea` ~ `original:linea`, ... y N mas ``, como las vinetas
    /// de Candidatos 4D de taskctl.
    pub fn texto(&self) -> String {
        let (ruta, linea) = &self.nuevo;
        let nombrados: Vec<String> = self
            .originales
            .iter()
            .take(ORIGINALES)
            .map(|(r, l)| format!("`{r}:{l}`"))
            .collect();
        let mut s = format!("`{ruta}:{linea}` ~ {}", nombrados.join(", "));
        if self.originales.len() > ORIGINALES {
            s.push_str(&format!(" y {} mas", self.originales.len() - ORIGINALES));
        }
        s
    }
}

/// Si `ruta` queda fuera de la comparacion: las tareas son texto del
/// proceso, no codigo.
pub fn fuera(ruta: &str) -> bool {
    ruta.starts_with("tareas/")
}

/// La linea normalizada, o `None` si no cuenta.
fn normalizar(l: &str) -> Option<String> {
    let n = l.split_whitespace().collect::<Vec<_>>().join(" ");
    let cuenta = n.chars().any(char::is_alphanumeric)
        && !n.starts_with("uses: ")
        && !n.starts_with("- uses: ");
    cuenta.then_some(n)
}

/// La forma de una linea: identificadores a `a`, numeros a `0` y el
/// interior de los literales entre comillas dobles vacio.
fn forma(l: &str) -> String {
    let mut s = String::new();
    let mut c = l.chars().peekable();
    while let Some(x) = c.next() {
        if x == '"' {
            s.push('"');
            while let Some(y) = c.next() {
                if y == '\\' {
                    c.next();
                } else if y == '"' {
                    s.push('"');
                    break;
                }
            }
        } else if x.is_alphabetic() || x == '_' {
            s.push('a');
            while c.next_if(|y| y.is_alphanumeric() || *y == '_').is_some() {}
        } else if x.is_ascii_digit() {
            s.push('0');
            while c.next_if(char::is_ascii_digit).is_some() {}
        } else {
            s.push(x);
        }
    }
    s
}

/// Si un bloque tiene menos de [`FORMAS`] formas de linea distintas.
fn trivial(clave: &str) -> bool {
    clave.split('\n').map(forma).collect::<BTreeSet<_>>().len() < FORMAS
}

/// Tramos de lineas significativas, con su numero: un hueco en la
/// numeracion (lineas que el diff no trae) corta el tramo.
fn tramos<'a>(lineas: impl Iterator<Item = (u32, &'a str)>) -> Vec<Vec<(u32, String)>> {
    let mut v: Vec<Vec<(u32, String)>> = Vec::new();
    let mut anterior: Option<u32> = None;
    for (n, l) in lineas {
        if anterior.is_none_or(|a| a.checked_add(1) != Some(n)) {
            v.push(Vec::new());
        }
        anterior = Some(n);
        if let (Some(t), Some(x)) = (v.last_mut(), normalizar(l)) {
            t.push((n, x));
        }
    }
    v
}

/// Los bloques de un tramo, en orden: primera linea y texto normalizado.
fn bloques(t: &[(u32, String)]) -> impl Iterator<Item = (u32, String)> + '_ {
    t.windows(LINEAS).filter_map(|w| {
        let primera = w.first()?.0;
        let clave: Vec<&str> = w.iter().map(|(_, x)| x.as_str()).collect();
        Some((primera, clave.join("\n")))
    })
}

/// Un bloque nuevo con lo que se encontro de el en la base.
struct Nuevo<'a> {
    ruta: &'a str,
    tramo: usize,
    pos: usize,
    linea: u32,
    originales: BTreeSet<(String, u32)>,
}

/// Los candidatos de duplicacion de las lineas `nuevas` del diff (por
/// fichero, numero y texto) frente al `corpus` de la base (ruta y
/// contenido), en el orden de `nuevas`. Los bloques que coinciden uno detras
/// de otro dan un solo candidato, en la primera linea.
pub fn candidatos<'a>(
    nuevas: impl IntoIterator<Item = (&'a str, &'a BTreeMap<u32, String>)>,
    corpus: &[(String, String)],
) -> Vec<Candidato> {
    // El indice va sobre el lado pequeno (el diff); la base se recorre una vez.
    let mut nuevos: Vec<Nuevo<'a>> = Vec::new();
    let mut indice: HashMap<String, Vec<usize>> = HashMap::new();
    let mut tramo = 0;
    for (ruta, lineas) in nuevas {
        if fuera(ruta) {
            continue;
        }
        for t in tramos(lineas.iter().map(|(n, l)| (*n, l.as_str()))) {
            for (pos, (linea, clave)) in bloques(&t).enumerate() {
                if !trivial(&clave) {
                    indice.entry(clave).or_default().push(nuevos.len());
                    nuevos.push(Nuevo {
                        ruta,
                        tramo,
                        pos,
                        linea,
                        originales: BTreeSet::new(),
                    });
                }
            }
            tramo += 1;
        }
    }
    for (ruta, texto) in corpus {
        if fuera(ruta) || texto.len() > TOPE_BLOB || texto.contains('\0') {
            continue;
        }
        for t in tramos(texto.lines().zip(1u32..).map(|(l, n)| (n, l))) {
            for (linea, clave) in bloques(&t) {
                for i in indice.get(&clave).into_iter().flatten() {
                    if let Some(n) = nuevos.get_mut(*i)
                        && n.ruta != ruta
                    {
                        n.originales.insert((ruta.clone(), linea));
                    }
                }
            }
        }
    }
    let mut v = Vec::new();
    let mut previo: Option<(usize, usize)> = None;
    for n in nuevos.into_iter().filter(|n| !n.originales.is_empty()) {
        let seguido = previo == Some((n.tramo, n.pos.wrapping_sub(1)));
        previo = Some((n.tramo, n.pos));
        if !seguido {
            v.push(Candidato {
                nuevo: (n.ruta.to_owned(), n.linea),
                originales: n.originales.into_iter().collect(),
            });
        }
    }
    v
}

/// `lista` sin el codigo movido (TASK-179). Para cada ruta de `borrados`
/// que sale como original, la ruta nueva a la que se movio es una sola:
/// la de su mismo nombre de fichero, si no la que mas candidatos comparte
/// con ella, y si no la primera. Solo se quita ese par; las demas copias de
/// la ruta borrada siguen siendo candidatos, y un candidato sin originales
/// desaparece.
pub fn sin_movidos(lista: Vec<Candidato>, borrados: &BTreeSet<String>) -> Vec<Candidato> {
    let nombre = |r: &str| r.rsplit('/').next().unwrap_or(r).to_owned();
    // (borrada, nueva) -> cuantos candidatos los unen.
    let mut pares: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for c in &lista {
        for (o, _) in c.originales.iter().filter(|(o, _)| borrados.contains(o)) {
            *pares.entry((o.as_str(), c.nuevo.0.as_str())).or_default() += 1;
        }
    }
    // Los pares van por orden de ruta: con un empate se queda el primero.
    let clave = |o: &str, n: &str, veces: usize| (nombre(n) == nombre(o), veces);
    let mut destino: BTreeMap<&str, (&str, (bool, usize))> = BTreeMap::new();
    for (&(o, n), &veces) in &pares {
        let k = clave(o, n, veces);
        if destino.get(o).is_none_or(|(_, actual)| k > *actual) {
            destino.insert(o, (n, k));
        }
    }
    let destino: BTreeMap<String, String> = destino
        .into_iter()
        .map(|(o, (n, _))| (o.to_owned(), n.to_owned()))
        .collect();
    lista
        .into_iter()
        .filter_map(|mut c| {
            c.originales
                .retain(|(o, _)| destino.get(o).is_none_or(|d| *d != c.nuevo.0));
            (!c.originales.is_empty()).then_some(c)
        })
        .collect()
}

/// La seccion Candidatos 4D en Markdown con los `tope` primeros y `- y N
/// mas`; vacia si no hay candidatos.
pub fn markdown(c: &[Candidato], tope: usize) -> String {
    if c.is_empty() {
        return String::new();
    }
    let mut s = String::from(
        "## Candidatos 4D\n\n\
         Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).\n\n\
         ### Posible duplicacion con lo que ya existia\n\n\
         Bloques nuevos de 6 lineas o mas iguales (sin contar sangria ni lineas vacias) a otros de la rama base. Mira si se podia reutilizar lo que ya habia (duplicacion real = IMPORTANTE).\n\n",
    );
    for x in c.iter().take(tope) {
        s.push_str(&format!("- {}\n", x.texto()));
    }
    if c.len() > tope {
        s.push_str(&format!("- y {} mas\n", c.len() - tope));
    }
    s
}

/// Ficheros de ejemplo con una copia real en `.rs` y otra en `.sh`, para los
/// tests de este modulo y los de la orden.
#[cfg(test)]
pub(crate) mod ejemplo {
    /// `src/a.rs` de la base: la funcion empieza en la linea 3.
    pub(crate) const A_RS: &str = "use std::path::Path;\n\npub fn copiar(origen: &Path, destino: &Path) -> std::io::Result<u64> {\n    let datos  = std::fs::read(origen)?;\n    let total = datos.len() as u64;\n    std::fs::write(destino, &datos)?;\n    println!(\"copiados {total} bytes\");\n    Ok(total)\n}\n";

    /// `src/c.rs` nuevo: la misma funcion, con otra sangria y otro espaciado,
    /// desde la linea 3.
    pub(crate) const C_RS: &str = "// copia\nmod x {\n        pub fn copiar(origen: &Path, destino: &Path) -> std::io::Result<u64> {\n            let datos = std::fs::read(origen)?;\n            let total = datos.len() as u64;\n\n            std::fs::write(destino, &datos)?;\n            println!(\"copiados {total} bytes\");\n            Ok(total)\n        }\n}\n";

    /// `scripts/b.sh` de la base: lo copiado empieza en la linea 2.
    pub(crate) const B_SH: &str = "#!/bin/sh\nset -eu\ndestino=\"${1:-dist}\"\nmkdir -p \"$destino\"\nfor f in src/*.txt; do\n  cp \"$f\" \"$destino/\"\ndone\necho \"copiados en $destino\"\n";

    /// `scripts/d.sh` nuevo: lo mismo con sangria, desde la linea 2.
    pub(crate) const D_SH: &str = "#!/usr/bin/env bash\n    set -eu\n    destino=\"${1:-dist}\"\n    mkdir -p \"$destino\"\n    for f in src/*.txt; do\n        cp \"$f\" \"$destino/\"\n    done\n    echo \"copiados en $destino\"\n";
}

#[cfg(test)]
mod tests {
    use super::ejemplo::{A_RS, B_SH, C_RS, D_SH};
    use super::*;

    /// Las lineas de un fichero nuevo entero, como las da el diff.
    fn nuevo(texto: &str) -> BTreeMap<u32, String> {
        texto
            .lines()
            .zip(1u32..)
            .map(|(l, n)| (n, l.to_owned()))
            .collect()
    }

    fn corpus(f: &[(&str, &str)]) -> Vec<(String, String)> {
        f.iter()
            .map(|(r, t)| ((*r).to_owned(), (*t).to_owned()))
            .collect()
    }

    fn de(nuevos: &[(&str, &str)], base: &[(&str, &str)]) -> Vec<Candidato> {
        let lineas: Vec<(&str, BTreeMap<u32, String>)> =
            nuevos.iter().map(|(r, t)| (*r, nuevo(t))).collect();
        candidatos(lineas.iter().map(|(r, l)| (*r, l)), &corpus(base))
    }

    fn c(nuevo: (&str, u32), originales: &[(&str, u32)]) -> Candidato {
        Candidato {
            nuevo: (nuevo.0.to_owned(), nuevo.1),
            originales: originales
                .iter()
                .map(|(r, l)| ((*r).to_owned(), *l))
                .collect(),
        }
    }

    fn borrados(r: &[&str]) -> BTreeSet<String> {
        r.iter().map(|x| (*x).to_owned()).collect()
    }

    /// TASK-179, criterio 1: `s/b.sh` movido a `z/b.sh` con una copia
    /// exacta `a/copia.sh` que ordena antes: sale la copia, no el movido.
    #[test]
    fn el_movido_gana_a_la_copia_exacta_que_ordena_antes() {
        let lista = vec![
            c(("a/copia.sh", 2), &[("s/b.sh", 2)]),
            c(("z/b.sh", 2), &[("s/b.sh", 2)]),
        ];
        assert_eq!(
            sin_movidos(lista, &borrados(&["s/b.sh"])),
            vec![c(("a/copia.sh", 2), &[("s/b.sh", 2)])]
        );
    }

    /// TASK-179, criterio 2: movido y reescrito mas de la mitad (comparte un
    /// solo bloque y con otro nombre): no sale como copia de su ruta vieja;
    /// el original que sigue en la base, si.
    #[test]
    fn el_movido_reescrito_no_sale() {
        let lista = vec![c(
            ("nuevo/otro.rs", 40),
            &[("src/a.rs", 3), ("viejo.rs", 7)],
        )];
        assert_eq!(
            sin_movidos(lista, &borrados(&["viejo.rs"])),
            vec![c(("nuevo/otro.rs", 40), &[("src/a.rs", 3)])]
        );
    }

    /// TASK-179, criterio 3: la copia real de lo movido sigue saliendo; el
    /// destino con otro nombre se elige por mas candidatos compartidos.
    #[test]
    fn la_copia_real_de_lo_movido_sigue() {
        let lista = vec![
            c(("m/destino.sh", 2), &[("s/b.sh", 2)]),
            c(("m/destino.sh", 20), &[("s/b.sh", 20)]),
            c(("d.sh", 2), &[("s/b.sh", 2)]),
        ];
        assert_eq!(
            sin_movidos(lista, &borrados(&["s/b.sh"])),
            vec![c(("d.sh", 2), &[("s/b.sh", 2)])]
        );
        // Empate sin nombre ni mas candidatos: el destino es la primera ruta.
        let lista = vec![
            c(("m/uno.sh", 2), &[("s/b.sh", 2)]),
            c(("n/dos.sh", 2), &[("s/b.sh", 2)]),
        ];
        assert_eq!(
            sin_movidos(lista, &borrados(&["s/b.sh"])),
            vec![c(("n/dos.sh", 2), &[("s/b.sh", 2)])]
        );
        // Sin borrados no se quita nada.
        let lista = vec![c(("d.sh", 2), &[("s/b.sh", 2)])];
        assert_eq!(sin_movidos(lista.clone(), &borrados(&[])), lista);
    }

    /// C1: una copia en `.rs` y otra en `.sh`, con otra sangria y otro
    /// espaciado, dan exactamente dos candidatos con la linea del original.
    #[test]
    fn copias_en_rs_y_sh_dan_dos_candidatos_con_la_linea_del_original() {
        let v = de(
            &[("scripts/d.sh", D_SH), ("src/c.rs", C_RS)],
            &[("src/a.rs", A_RS), ("scripts/b.sh", B_SH)],
        );
        assert_eq!(
            v,
            vec![
                c(("scripts/d.sh", 2), &[("scripts/b.sh", 2)]),
                c(("src/c.rs", 3), &[("src/a.rs", 3)]),
            ]
        );
        assert_eq!(
            markdown(&v, TOPE)
                .lines()
                .filter(|l| l.starts_with("- "))
                .collect::<Vec<_>>(),
            [
                "- `scripts/d.sh:2` ~ `scripts/b.sh:2`",
                "- `src/c.rs:3` ~ `src/a.rs:3`"
            ]
        );
    }

    /// C2: una funcion con un `match` de literales copiada tal cual no sale:
    /// tiene menos de cuatro formas de linea.
    #[test]
    fn un_match_de_literales_no_sale() {
        let f = "impl Estado {\n    pub fn texto(&self) -> &'static str {\n        match self {\n            Self::Nueva => \"nueva\",\n            Self::Abierta => \"abierta\",\n            Self::Cerrada => \"cerrada\",\n            Self::Pausada => \"pausada\",\n            Self::Descartada => \"descartada\",\n            Self::Terminada => \"terminada\",\n        }\n    }\n}\n";
        assert_eq!(de(&[("src/otro.rs", f)], &[("src/estado.rs", f)]), []);
    }

    /// C2: los pasos `uses:` de un workflow no cuentan; lo que queda del
    /// paso copiado no llega a un bloque.
    #[test]
    fn los_pasos_uses_de_un_workflow_no_salen() {
        let pasos = "    steps:\n      - uses: actions/checkout@v4\n        with:\n          fetch-depth: 0\n      - uses: dtolnay/rust-toolchain@stable\n      - name: Prueba\n        run: cargo test\n";
        let base = format!("jobs:\n  ci:\n    runs-on: ubuntu-latest\n{pasos}");
        assert_eq!(
            de(
                &[(".github/workflows/otro.yml", pasos)],
                &[(".github/workflows/ci.yml", &base)]
            ),
            []
        );
    }

    /// C3: `tareas/` queda fuera en los dos lados; 25 copias dan 20 vinetas
    /// y `- y 5 mas`, y cada una nombra tres originales y `y 2 mas`.
    #[test]
    fn tareas_queda_fuera_y_el_tope_corta() {
        assert_eq!(de(&[("src/c.rs", C_RS)], &[("tareas/x/plan.md", A_RS)]), []);
        assert_eq!(de(&[("tareas/x/plan.md", C_RS)], &[("src/a.rs", A_RS)]), []);
        let rutas: Vec<String> = (0..25).map(|i| format!("src/copia{i:02}.rs")).collect();
        let nuevos: Vec<(&str, &str)> = rutas.iter().map(|r| (r.as_str(), C_RS)).collect();
        let base = [
            "src/a0.rs",
            "src/a1.rs",
            "src/a2.rs",
            "src/a3.rs",
            "src/a4.rs",
        ];
        let base: Vec<(&str, &str)> = base.iter().map(|r| (*r, A_RS)).collect();
        let v = de(&nuevos, &base);
        assert_eq!(v.len(), 25);
        let md = markdown(&v, TOPE);
        let vinetas: Vec<&str> = md.lines().filter(|l| l.starts_with("- `")).collect();
        assert_eq!(vinetas.len(), 20, "{md}");
        assert_eq!(
            vinetas.first().copied(),
            Some("- `src/copia00.rs:3` ~ `src/a0.rs:3`, `src/a1.rs:3`, `src/a2.rs:3` y 2 mas")
        );
        assert_eq!(md.lines().last(), Some("- y 5 mas"), "{md}");
    }
}
