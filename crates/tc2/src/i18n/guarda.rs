//! Test de guarda de F2-8: ningun texto dirigido a la persona se escribe
//! fuera del catalogo. Lee el codigo de `src/` (sin los modulos de tests) y
//! busca las formas de colar un literal en un diagnostico.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Usos permitidos por fichero de `Mensaje::externo(`, de la entrada
/// `EXTERNO` del catalogo (la que hay debajo, A7-10) y de `plan_dato::externo`
/// (llamada o `map_err(externo)`, TASK-166): texto que viene de fuera (git,
/// el sistema, HTTP) sin nada que traducir alrededor. Lista cerrada: un uso
/// nuevo tiene que anadirse aqui a proposito. Limite: la guarda es textual y
/// no ve un `const FIJO` pasado por `externo(FIJO)`; lo contiene en parte la
/// cuenta cerrada por fichero.
const EXTERNOS: &[(&str, usize)] = &[
    // `Informe::mensaje`: un informe sin diagnostico deja la linea de
    // contrato, que no se traduce (ADR F1-4).
    ("contrato.rs", 1),
    // `plan_dato::externo`: el error del sistema o de git en el hueco
    // `{error}` de `FALLO_AL_APLICAR` (A7-07).
    ("plan_dato.rs", 1),
    // `plan_dato::externo` sobre errores del sistema o de git (A7-07).
    ("desinstalar/mod.rs", 5),
    ("desinstalar/proyecto.rs", 1),
    // `git::rama::borrar_propia`: la primera linea de error de git al borrar
    // una rama propia (desinstalar y la vuelta atras de actualizar).
    ("git/rama.rs", 1),
    ("init/aplicar.rs", 6),
];

/// `.con("hueco", "literal con espacios")` permitidos por fichero (TASK-166,
/// 4D-82): valores de contrato (no prosa que se traduzca) que van como
/// valor de un hueco. Un texto fijo nuevo en un hueco tiene que anadirse
/// aqui a proposito. Lista cerrada.
const CON_LITERALES: &[(&str, usize)] = &[
    // El hueco `arreglo` lleva el comando que la persona copia
    // (`tc2 actualizar`, `tc2 reanudar`, `tc2 actualizar --cli`): no se
    // traduce.
    ("estado/dueno.rs", 1),
    ("toma/mod.rs", 1),
    ("version.rs", 1),
];

/// Formas de meter un literal en un diagnostico sin pasar por el catalogo.
const PROHIBIDOS: &[&str] = &[
    ".diagnostico(\"",
    ".diagnostico(format!",
    "Mensaje::externo(\"",
    "Mensaje::externo(format!",
];

/// `Err("...")` y `Err(format!("..."))` con prosa (un literal con espacios)
/// permitidos por fichero: errores internos que no llegan a la persona como
/// diagnostico propio. Limite: un `format!` fuera de `Err(`
/// (`ok_or_else(|| format!(..))`) no se cuenta.
/// Un `Err` con prosa acaba en el hueco `{error}` de otro mensaje y sale en
/// espanol con cualquier idioma (A7-07). Lista cerrada.
const LITERALES_ERR: &[(&str, usize)] = &[
    // Comprobacion del binario descargado: el texto va a la linea de fallo
    // de `actualizar --cli` (fuera de A7, decision 2 de TASK-145).
    // Son `Err(format!(..))` los cuatro de `comprobar_nuevo` y el de la
    // espera de `gh attestation verify`; el sexto es un `Err("..")`.
    ("actualizar_cli.rs", 6),
    // Validacion del informe de verificacion (fuera de A7, decision 2 de
    // TASK-145): 1 `Err("..")` y 6 `Err(format!(..))`.
    ("verificacion/informe.rs", 7),
    // Validacion de la evidencia de un hallazgo: error de lectura del JSON
    // del revisor (fuera de A7, decision 2 de TASK-145).
    ("hallazgos/mod.rs", 3),
    // Errores de lectura del ADR F1-15 embebido: solo salen si el ADR esta
    // mal, y `las_tablas_del_adr_se_leen` lo comprueba al compilar los tests.
    ("seleccion/tabla.rs", 17),
    // Soporte de los tests unitarios que lanzan git: no llega a la persona.
    ("git/prueba.rs", 1),
];

/// Cuantas llamadas `{llamada}"..."` de `codigo` llevan como argumento
/// `argumento` (0 o 1) un literal con espacios (prosa), aunque el literal
/// empiece en la linea siguiente. Con `argumento` 1 el primero tiene que ser
/// otro literal (el nombre del hueco de `.con`).
fn con_prosa(codigo: &str, llamada: &str, argumento: usize) -> usize {
    codigo
        .match_indices(llamada)
        .filter(|(i, m)| {
            let mut resto = codigo[i + m.len()..].trim_start();
            if argumento == 1 {
                let Some(r) = resto.strip_prefix('"') else {
                    return false;
                };
                let Some((_, r)) = r.split_once('"') else {
                    return false;
                };
                let Some(r) = r.trim_start().strip_prefix(',') else {
                    return false;
                };
                resto = r.trim_start();
            }
            resto
                .strip_prefix('"')
                .and_then(|r| r.split('"').next())
                .is_some_and(|l| l.contains(' '))
        })
        .count()
}

/// Cuantos `Err("...")` y `Err(format!("..."))` de `codigo` llevan prosa.
fn literales_err(codigo: &str) -> usize {
    con_prosa(codigo, "Err(", 0) + con_prosa(codigo, "Err(format!(", 0)
}

/// Cuantas veces `codigo` usa `plan_dato::externo` sin el prefijo `Mensaje::`:
/// la llamada `externo(..)` o `map_err(externo)`. No cuenta la definicion
/// (`fn externo`) ni las lineas `use` (el identificador no va seguido de `(`
/// ni de `)`).
fn usos_de_externo(codigo: &str) -> usize {
    codigo
        .match_indices("externo")
        .filter(|(i, m)| {
            let antes = &codigo[..*i];
            let despues = &codigo[i + m.len()..];
            let suelto = !antes.ends_with("::")
                && !antes.ends_with("fn ")
                && !antes.ends_with(|c: char| c.is_alphanumeric() || c == '_');
            suelto && (despues.starts_with('(') || despues.starts_with(')'))
        })
        .count()
}

fn fuentes(dir: &Path, base: &Path, v: &mut Vec<(String, String)>) {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entradas.flatten() {
        let p = e.path();
        if p.is_dir() {
            fuentes(&p, base, v);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let rel = p
                .strip_prefix(base)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            if rel.starts_with("i18n/") {
                continue;
            }
            let texto = std::fs::read_to_string(&p).unwrap_or_default();
            // Fuera el modulo de tests del final del fichero.
            let codigo = match texto.find("#[cfg(test)]\nmod tests") {
                Some(i) => texto[..i].to_owned(),
                None => texto,
            };
            v.push((rel, codigo));
        }
    }
}

#[test]
fn ningun_literal_fuera_del_catalogo() {
    let base: PathBuf = [env!("CARGO_MANIFEST_DIR"), "src"].iter().collect();
    let mut v = Vec::new();
    fuentes(&base, &base, &mut v);
    assert!(
        v.len() > 10,
        "no se encontro el codigo en {}",
        base.display()
    );
    let mut fallos = Vec::new();
    let mut externos: BTreeMap<&str, usize> = BTreeMap::new();
    let mut literales: BTreeMap<&str, usize> = BTreeMap::new();
    let mut con_literales: BTreeMap<&str, usize> = BTreeMap::new();
    for (rel, codigo) in &v {
        for p in PROHIBIDOS {
            if codigo.contains(p) {
                fallos.push(format!("{rel}: usa `{p}`: pasa el texto al catalogo"));
            }
        }
        let n = codigo.matches("Mensaje::externo(").count()
            + codigo.matches("EXTERNO").count()
            + usos_de_externo(codigo);
        if n > 0 {
            externos.insert(rel.as_str(), n);
        }
        let n = literales_err(codigo);
        if n > 0 {
            literales.insert(rel.as_str(), n);
        }
        let n = con_prosa(codigo, ".con(", 1);
        if n > 0 {
            con_literales.insert(rel.as_str(), n);
        }
        // `externo("...")` (el de `Mensaje` o el de `plan_dato`) con prosa:
        // un texto de `tc2` sin catalogo que sale tal cual en cualquier
        // idioma. Sin excepciones.
        if con_prosa(codigo, "externo(", 0) > 0 {
            fallos.push(format!(
                "{rel}: externo(\"...\") con prosa: pasa el texto al catalogo"
            ));
        }
    }
    let permitidos: BTreeMap<&str, usize> = EXTERNOS.iter().copied().collect();
    if externos != permitidos {
        fallos.push(format!(
            "usos de externo o EXTERNO distintos de EXTERNOS: hay {externos:?}, se permiten {permitidos:?}"
        ));
    }
    let permitidos: BTreeMap<&str, usize> = LITERALES_ERR.iter().copied().collect();
    if literales != permitidos {
        fallos.push(format!(
            "Err con prosa (literal o format!) distintos de LITERALES_ERR: hay {literales:?}, se permiten {permitidos:?}: pasa el texto al catalogo"
        ));
    }
    let permitidos: BTreeMap<&str, usize> = CON_LITERALES.iter().copied().collect();
    if con_literales != permitidos {
        fallos.push(format!(
            ".con(\"hueco\", \"texto con prosa\") distintos de CON_LITERALES: hay {con_literales:?}, se permiten {permitidos:?}: pasa el texto al catalogo"
        ));
    }
    assert!(fallos.is_empty(), "{}", fallos.join("\n"));
}

/// Las formas de prosa que cuenta la guarda, con fragmentos fijos (TASK-166,
/// 4D-82): si una deja de contarse, la guarda del codigo real no se entera.
#[test]
fn las_formas_de_prosa_se_cuentan() {
    // Cuentan 1.
    assert_eq!(literales_err("Err(format!(\"a b {x}\"))"), 1);
    assert_eq!(literales_err("Err(format!(\n    \"a b\"))"), 1);
    assert_eq!(literales_err("Err(\"a b\")"), 1);
    assert_eq!(con_prosa("x.con(\"error\", \"texto fijo\")", ".con(", 1), 1);
    assert_eq!(usos_de_externo("x.map_err(externo)"), 1);
    assert_eq!(usos_de_externo("externo(e)"), 1);
    // Cuentan 0.
    assert_eq!(literales_err("Err(format!(\"sin-espacios\"))"), 0);
    assert_eq!(
        con_prosa("x.con(\"motivo\", \"sin-espacios\")", ".con(", 1),
        0
    );
    assert_eq!(con_prosa("x.con(\"error\", e.to_string())", ".con(", 1), 0);
    assert_eq!(usos_de_externo("use crate::plan_dato::externo;"), 0);
    assert_eq!(
        usos_de_externo("use crate::plan_dato::{self, externo, t};"),
        0
    );
    assert_eq!(usos_de_externo("pub(crate) fn externo(e: u8) {}"), 0);
    assert_eq!(usos_de_externo("Mensaje::externo(e)"), 0);
}
