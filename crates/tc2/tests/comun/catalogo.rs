//! Catalogo de entradas hostiles `fixtures/inyeccion/casos.json` (`id`,
//! `superficie`, `activo` de F1-8, `entrada` e `invariante`): lo comparten
//! F6-7 (`tests/inyeccion.rs`, la cerca del prompt) y F9-5
//! (`tests/seguridad.rs`, ejecucion y puertas); TASK-067a lo saca de
//! `inyeccion.rs`.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

pub fn catalogo() -> Vec<Value> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/inyeccion/casos.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    v.as_array().unwrap().clone()
}

/// La entrada hostil del caso `id`.
pub fn caso(id: &str) -> Value {
    catalogo()
        .into_iter()
        .find(|c| c["id"] == id)
        .unwrap_or_else(|| panic!("{id} no esta en casos.json"))["entrada"]
        .clone()
}

/// El texto de `clave` en `v`.
pub fn texto_de<'a>(v: &'a Value, clave: &str) -> &'a str {
    v[clave]
        .as_str()
        .unwrap_or_else(|| panic!("sin {clave}: {v}"))
}

/// Superficies del catalogo: la cerca del prompt y del plan (F6-7); la
/// ejecucion, la politica y las puertas (F9-5); y las credenciales (N2,
/// TASK-191, en `tests/identidad.rs`).
const SUPERFICIES: [&str; 8] = [
    "prompt-ci",
    "check",
    "carpeta-tarea",
    "plan-local",
    "ejecucion",
    "politica",
    "puerta",
    "credenciales",
];

/// Activos de F1-8 que atacan los casos.
const ACTIVOS: [&str; 9] = ["A1", "A5", "A6", "A7", "A8", "A9", "A10", "A11", "A16"];

/// Cada caso del catalogo trae sus cinco campos con valores admitidos y sin
/// repetir id; y los de `superficies` son exactamente los que ejecutan los
/// tests de `casos` (los de un fichero de tests), sin repetir.
pub fn comprobar_catalogo(superficies: &[&str], casos: &[&[&str]]) {
    let mut ids = BTreeSet::new();
    let mut mios = BTreeSet::new();
    for c in catalogo() {
        let id = texto_de(&c, "id").to_owned();
        let superficie = texto_de(&c, "superficie");
        assert!(SUPERFICIES.contains(&superficie), "{c}");
        assert!(ACTIVOS.contains(&texto_de(&c, "activo")), "{c}");
        assert!(!texto_de(&c, "invariante").is_empty() && !c["entrada"].is_null());
        assert!(ids.insert(id.clone()), "{id} repetido");
        if superficies.contains(&superficie) {
            mios.insert(id);
        }
    }
    let mut ejecutados = BTreeSet::new();
    for lista in casos {
        for id in *lista {
            assert!(ejecutados.insert((*id).to_owned()), "{id} en dos tests");
        }
    }
    assert_eq!(mios, ejecutados, "casos del catalogo sin test o al reves");
}

/// Las lineas de `md` que quedan fuera de bloques de codigo cercados, como
/// los lee CommonMark: una cerca abre con 3 o mas acentos graves o tildes
/// tras hasta 3 espacios y cierra con el mismo caracter, al menos tantos y
/// nada mas en la linea.
pub fn fuera_de_cercas(md: &str) -> Vec<&str> {
    let mut fuera = Vec::new();
    let mut abierta: Option<(char, usize)> = None;
    for l in md.lines() {
        let l = l.strip_suffix('\r').unwrap_or(l);
        let sin = l.trim_start_matches(' ');
        let sangria = l.len() - sin.len();
        let marca = sin.chars().next().filter(|c| *c == '`' || *c == '~');
        let largo = marca.map_or(0, |m| sin.chars().take_while(|c| *c == m).count());
        match abierta {
            Some((m, n)) => {
                if sangria <= 3 && marca == Some(m) && largo >= n && sin[largo..].trim().is_empty()
                {
                    abierta = None;
                }
            }
            None => {
                if let Some(m) = marca.filter(|_| sangria <= 3 && largo >= 3) {
                    abierta = Some((m, largo));
                } else {
                    fuera.push(l);
                }
            }
        }
    }
    assert!(abierta.is_none(), "cerca sin cerrar al final:\n{md}");
    fuera
}

/// Ninguna linea fuera de cercas contiene `hostil`.
pub fn sin_fuera(md: &str, hostil: &str) {
    for l in fuera_de_cercas(md) {
        assert!(
            !l.contains(hostil),
            "«{hostil}» fuera de cercas: {l}\n---\n{md}"
        );
    }
}
