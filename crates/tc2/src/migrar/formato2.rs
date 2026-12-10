//! Conversion pura a formato 2 (F9-2 parte a, TASK-064a; ADR F1-12
//! decision 2): de `tarea.md` de la 0.16 y de la config plana de la 0.16
//! mas la config que declara el proyecto (`--config`, decision de Carlos
//! 2026-12-10). Sin E/S: la usan el plan simulado (que lleva el hash de lo
//! que se escribira) y, en la parte b, la aplicacion, para que lo simulado
//! y lo aplicado no puedan divergir.

use serde_json::{Map, Value};

use crate::config::CLAVES_016;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;
use crate::tarea::{Cuerpo, Tarea, TareaV1};

/// Claves de la config de la 0.16 que cambian de nombre, con su ruta en la
/// 2.0 (ADR F1-12 decision 2); las demas de [`CLAVES_016`] no existen en la
/// 2.0 y se retiran.
const RENOMBRADAS: [(&str, &[&str]); 2] = [
    ("comando_verificacion", &["verificacion", "comando"]),
    (
        "timeout_verificacion",
        &["verificacion", "perfiles", "completa", "timeout"],
    ),
];

/// Lo que pasa con una clave de la config de la 0.16.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destino {
    /// Pasa a esta ruta de la 2.0.
    Renombrar(&'static [&'static str]),
    /// No existe en la 2.0.
    Retirar,
    /// Es tambien de la 2.0 (`modo_flujo`, `tope_rondas`...): pasa tal cual.
    Conservar,
}

/// El destino de la clave `clave` de la config de la 0.16.
pub fn destino(clave: &str) -> Destino {
    match RENOMBRADAS.iter().find(|(de, _)| *de == clave) {
        Some((_, a)) => Destino::Renombrar(a),
        None if CLAVES_016.contains(&clave) => Destino::Retirar,
        None => Destino::Conservar,
    }
}

/// `tarea.md` de la 0.16 en formato 2: el frontmatter de
/// [`Tarea::desde_v1`] y `cuerpo`, el texto tras el frontmatter, byte a
/// byte.
pub fn tarea(v1: &TareaV1, cuerpo: &str, estado: &str, motivo: Option<String>) -> String {
    Tarea::desde_v1(v1, estado, motivo).escribir(&Cuerpo::leer(cuerpo))
}

/// Las claves de primer nivel de la config plana de la 0.16 con su valor
/// como lo lee la 0.16, ya con su tipo ([`escalar`]). Un valor entre
/// comillas es siempre texto, sin las comillas y sin escapes (un `\v` de una
/// ruta de Windows sigue siendo dos caracteres, ADR F1-11 PoC B); en uno sin
/// comillas, un ` #` empieza un comentario (MEN-1 de rust-wasm, ronda 1).
/// `formato` lo pone la conversion.
pub fn plana_016(texto: &str) -> Vec<(String, Value)> {
    texto
        .lines()
        .filter(|l| !l.starts_with([' ', '\t', '#', '-']))
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_owned(), valor_016(v.trim())))
        .filter(|(k, _)| !k.is_empty() && k != "formato")
        .collect()
}

fn valor_016(v: &str) -> Value {
    // Entre comillas, hasta la que cierra (sin escapes); detras solo puede
    // haber un comentario (NUEVO-1 de la ronda 2).
    if let Some(q) = v.chars().next().filter(|c| *c == '"' || *c == '\'')
        && let Some(fin) = v[1..].find(q)
    {
        let resto = v[1 + fin + 1..].trim_start();
        if resto.is_empty() || resto.starts_with('#') {
            return Value::String(v[1..1 + fin].to_owned());
        }
    }
    escalar(v.split_once(" #").map_or(v, |(x, _)| x).trim_end())
}

/// Un valor sin comillas de la 0.16 con su tipo: entero (sin ceros a la
/// izquierda), booleano, nada o texto.
fn escalar(v: &str) -> Value {
    match v {
        "" | "null" => Value::Null,
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => match v.parse::<u64>() {
            Ok(n) if n.to_string() == v => Value::from(n),
            _ => Value::String(v.to_owned()),
        },
    }
}

/// La config de la 2.0: `declarada` (lo que el proyecto declara, un mapa
/// YAML) con los valores de la 0.16 (`texto_016`) que no declara: las
/// renombradas en su ruta y las conservadas tal cual; las retiradas no
/// pasan. Empieza por `---` y `formato: 2` (D2a) y tiene que valer para
/// [`crate::config::leer`]; si no, el error dice la clave.
pub fn config(texto_016: &str, declarada: &str) -> Result<String, Mensaje> {
    // La politica YAML comun (MEN-2 de rust-wasm, ronda 1).
    let leida: Value = serde_saphyr::from_str_with_options(declarada, crate::yaml::opciones())
        .map_err(|e| Mensaje::nuevo(&txt::CONFIG_YAML).con("error", e.to_string()))?;
    let mut m = match leida {
        Value::Object(m) => m,
        Value::Null => Map::new(),
        _ => return Err(Mensaje::nuevo(&txt::CONFIG_NO_MAPA)),
    };
    m.remove("formato");
    for (k, valor) in plana_016(texto_016) {
        match destino(&k) {
            Destino::Renombrar(ruta) => poner_si_falta(&mut m, ruta, valor),
            Destino::Retirar => {}
            Destino::Conservar => {
                m.entry(k).or_insert(valor);
            }
        }
    }
    let mut s = String::from("---\nformato: 2\n");
    for (k, v) in &m {
        emitir(&mut s, 0, k, v);
    }
    match crate::config::leer(&s) {
        Ok(_) => Ok(s),
        Err(e) => Err(match e.errores.into_iter().next() {
            Some(err) if !err.ruta.is_empty() => Mensaje::nuevo(&txt::CONFIG_CLAVE)
                .con("clave", err.ruta)
                .con_mensaje("error", err.mensaje),
            Some(err) => err.mensaje,
            None => Mensaje::nuevo(&txt::CONFIG_NO_MAPA),
        }),
    }
}

/// Pone `valor` en `ruta` si no hay nada; crea los mapas que falten. Si en
/// el camino hay algo que no es un mapa, no toca nada: lo dira la
/// validacion.
fn poner_si_falta(m: &mut Map<String, Value>, ruta: &[&str], valor: Value) {
    let Some((ultima, camino)) = ruta.split_last() else {
        return;
    };
    let mut actual = m;
    for k in camino {
        let siguiente = actual
            .entry((*k).to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        let Value::Object(x) = siguiente else {
            return;
        };
        actual = x;
    }
    actual.entry((*ultima).to_owned()).or_insert(valor);
}

/// Una clave en YAML de bloque, con `sangria` espacios.
fn emitir(s: &mut String, sangria: usize, clave: &str, v: &Value) {
    let pre = " ".repeat(sangria);
    match v {
        Value::Object(m) if !m.is_empty() => {
            s.push_str(&format!("{pre}{clave}:\n"));
            for (k, x) in m {
                emitir(s, sangria + 2, k, x);
            }
        }
        Value::Array(l) if l.iter().any(|x| x.is_object() && !es_vacio(x)) => {
            s.push_str(&format!("{pre}{clave}:\n"));
            for x in l {
                elemento(s, sangria + 2, x);
            }
        }
        _ => s.push_str(&format!("{pre}{clave}: {}\n", plano(clave, v))),
    }
}

fn es_vacio(v: &Value) -> bool {
    v.as_object().is_some_and(Map::is_empty)
}

/// Un elemento de una lista de bloque (`- `).
fn elemento(s: &mut String, sangria: usize, v: &Value) {
    let pre = " ".repeat(sangria);
    match v {
        Value::Object(m) if !m.is_empty() => {
            let dentro = " ".repeat(sangria + 2);
            for (i, (k, x)) in m.iter().enumerate() {
                let mut linea = String::new();
                emitir(&mut linea, sangria + 2, k, x);
                if i == 0 {
                    linea = format!("{pre}- {}", &linea[dentro.len()..]);
                }
                s.push_str(&linea);
            }
        }
        _ => s.push_str(&format!("{pre}- {}\n", plano("", v))),
    }
}

/// Un valor en una linea. Textos entre comillas simples, que no tienen
/// escapes (F1-11 decision 1: el `\v` de una ruta de Windows no es un
/// escape), salvo `modo_flujo`, que tambien lee la 0.16 y va entre dobles
/// (variante D de la PoC C), y los que llevan caracteres de control, en
/// JSON. Listas de escalares en flujo.
fn plano(clave: &str, v: &Value) -> String {
    match v {
        Value::String(t) if clave != "modo_flujo" && !t.chars().any(char::is_control) => {
            format!("'{}'", t.replace('\'', "''"))
        }
        Value::Array(l) if !l.iter().any(|x| x.is_object() || x.is_array()) => {
            let partes: Vec<String> = l.iter().map(|x| plano("", x)).collect();
            format!("[{}]", partes.join(", "))
        }
        // Numeros, booleanos, nada, `modo_flujo` y lo demas: JSON es YAML.
        _ => serde_json::to_string(v).unwrap_or_else(|_| "null".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destino_de_las_claves_de_la_016() {
        assert_eq!(
            destino("comando_verificacion"),
            Destino::Renombrar(&["verificacion", "comando"])
        );
        assert_eq!(destino("rama_base"), Destino::Retirar);
        assert_eq!(destino("modo_flujo"), Destino::Conservar);
        // Cada clave de la 0.16 se retira o se renombra: ninguna pasa a la
        // 2.0 con un nombre que la 2.0 rechaza.
        for k in CLAVES_016 {
            assert_ne!(destino(k), Destino::Conservar, "{k}");
        }
    }

    #[test]
    fn plana_016_quita_comillas_sin_escapes() {
        let t = "# c\ncomando_verificacion: \"scripts\\verificar.bat\"\n  sangrada: x\nmodo_flujo: 'manual'\nformato: 1\ntope_rondas: 3\n";
        assert_eq!(
            plana_016(t),
            vec![
                (
                    "comando_verificacion".to_owned(),
                    Value::from("scripts\\verificar.bat")
                ),
                ("modo_flujo".to_owned(), Value::from("manual")),
                ("tope_rondas".to_owned(), Value::from(3u64)),
            ]
        );
        assert_eq!(escalar("3"), Value::from(3u64));
        assert_eq!(escalar("true"), Value::Bool(true));
        assert_eq!(escalar("null"), Value::Null);
        // MEN-1 de rust-wasm, ronda 1: entre comillas es texto; ` #` sin
        // comillas es un comentario; un cero a la izquierda no es numero.
        assert_eq!(
            plana_016("a: \"true\"\nb: '123'\nc: manual # nota\nd: 0123\ne: x#y\n"),
            vec![
                ("a".to_owned(), Value::from("true")),
                ("b".to_owned(), Value::from("123")),
                ("c".to_owned(), Value::from("manual")),
                ("d".to_owned(), Value::from("0123")),
                ("e".to_owned(), Value::from("x#y")),
            ]
        );
        // NUEVO-1 de la ronda 2: comillas con un comentario detras.
        assert_eq!(
            plana_016("a: \"x\" # nota\nb: 'y' #c\nc: \"3\"#d\nd: \"a\" b\n"),
            vec![
                ("a".to_owned(), Value::from("x")),
                ("b".to_owned(), Value::from("y")),
                ("c".to_owned(), Value::from("3")),
                ("d".to_owned(), Value::from("\"a\" b")),
            ]
        );
    }

    /// C1 y C2 de TASK-064a: la tarea convertida se lee como formato 2 con
    /// las reglas del ADR F1-12 decision 2 y el cuerpo byte a byte.
    #[test]
    fn tarea_016_a_formato_2() {
        let cuerpo = "## Objetivo\r\n\r\nUno.\r\n\n## Descartada (2026-11-02)\n\n  espacios  \n";
        let texto = format!(
            "---\nid: TASK-009\ntitulo: \"Nueve\"\ntipo: fix\nsprint: 3\netiquetas: [a, b]\ncomplejidad: alta\nmodelo_sugerido: opus\nestado: planificada\nplan_aprobado: true\nrama: fix/task-009-nueve\nasignado_a: ana\nagente_revisor: rust-wasm-reviewer\nskills_recomendados: [s1]\nregla_seleccion_skill: llm\nultimo_commit_revisado: abc1234\nrevision_codex: true\ntokens_diseno: 10\ntokens_implementacion: 20\ntokens_revision: 30\ncreado: 2026-11-01\nactualizado: 2026-11-05\ndependencias: [TASK-001, TASK-002]\nextra: [1, 2]\n---\n{cuerpo}"
        );
        let leida = crate::tarea::leer(&texto);
        assert!(
            matches!(leida, Ok(crate::tarea::Documento::Formato1(..))),
            "{leida:?}"
        );
        let Ok(crate::tarea::Documento::Formato1(v1, _)) = leida else {
            return;
        };
        let nuevo = tarea(&v1, cuerpo, "descartada", Some("La cubre otra.".to_owned()));
        assert_eq!(nuevo.split_once("\n---\n").map(|x| x.1), Some(cuerpo));
        assert!(!nuevo.contains("revision_codex") && !nuevo.contains("ultimo_commit"));
        let leida = crate::tarea::leer(&nuevo);
        assert!(
            matches!(leida, Ok(crate::tarea::Documento::Formato2(..))),
            "{nuevo}"
        );
        let Ok(crate::tarea::Documento::Formato2(t, _)) = leida else {
            return;
        };
        assert_eq!(
            (t.id.as_str(), t.titulo.as_str(), t.tipo.as_str(), t.sprint),
            ("TASK-009", "Nueve", "fix", 3)
        );
        assert_eq!(t.etiquetas, ["a", "b"]);
        assert_eq!(t.dependencias, ["TASK-001", "TASK-002"]);
        assert_eq!(
            (t.estado.as_str(), t.motivo.as_deref()),
            ("descartada", Some("La cubre otra."))
        );
        assert_eq!(t.complejidad.as_deref(), Some("alta"));
        assert!(t.plan_aprobado);
        // IMP-3 de rust-wasm, ronda 1: `asignado_a` pasa tal cual.
        assert!(t.asignado_a.is_some() && t.asignado_a == v1.asignado_a);
        assert_eq!(t.rama.as_deref(), Some("fix/task-009-nueve"));
        let i = &t.roles.implementacion;
        assert_eq!(
            (i.modelo.as_deref(), i.skills.as_slice(), i.regla.as_deref()),
            (Some("opus"), &["s1".to_owned()][..], Some("llm"))
        );
        assert_eq!(
            t.roles.revision.agente.as_deref(),
            Some("rust-wasm-reviewer")
        );
        assert_eq!((t.carril.as_deref(), t.estimacion()), (None, None));
        assert_eq!(
            (t.tokens_diseno, t.tokens_implementacion, t.tokens_revision),
            (Some(10), Some(20), Some(30))
        );
        assert_eq!(
            (t.creado.as_str(), t.actualizado.as_str()),
            ("2026-11-01", "2026-11-05")
        );
        assert_eq!(t.claves_desconocidas().len(), 1);
        assert_eq!(t.claves_desconocidas()[0].0, "extra");
        // Una archivada sin `## Descartada` da `motivo: null`, que la 2.0 no
        // lee: por eso el plan la bloquea (IMP-1 de rust-wasm, ronda 1).
        let sin = tarea(&v1, cuerpo, "descartada", None);
        assert!(crate::tarea::leer(&sin).is_err(), "{sin}");
    }

    const DECLARADA: &str = "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";

    /// C3 de TASK-064a: la config de la 2.0 sale de la declarada y de la
    /// 0.16, empieza por `---` y vale para `config::leer`.
    #[test]
    fn config_016_y_declarada() {
        let c016 = "rama_base: develop\nmodo_flujo: automatico\ncomando_verificacion: \"scripts\\verificar.bat\"\ntimeout_verificacion: 60\nlimite_wip: 3\n";
        let s = config(c016, DECLARADA).unwrap_or_default();
        assert_eq!(
            s,
            "---\nformato: 2\nmodo_flujo: \"automatico\"\nverificacion:\n  comando: 'scripts\\verificar.bat'\n  perfiles:\n    completa:\n      runner:\n        github: 'linux'\n      timeout: 60\n  shell: 'bash'\n"
        );
        assert!(crate::config::leer(&s).is_ok());
        // Lo declarado gana a la 0.16; `formato` declarado no se duplica.
        let s = config(
            c016,
            &format!("formato: 2\n{DECLARADA}  comando: 'otro'\nmodo_flujo: manual\n"),
        )
        .unwrap_or_default();
        assert!(
            s.contains("  comando: 'otro'\n") && s.contains("modo_flujo: \"manual\"\n"),
            "{s}"
        );
        assert_eq!(s.matches("formato").count(), 1, "{s}");
    }

    #[test]
    fn config_declarada_que_no_vale() {
        let error = |c016: &str, d: &str| {
            config(c016, d)
                .err()
                .map(|m| m.texto(crate::i18n::Idioma::Es))
                .unwrap_or_default()
        };
        assert!(error("", "a: [").starts_with("no es un mapa YAML"));
        assert!(error("", "- a\n").starts_with("tiene que ser un mapa YAML"));
        // MEN-2 de rust-wasm, ronda 1: la politica YAML comun rechaza alias.
        assert!(error("", "x: &a manual\nmodo_flujo: *a\n").starts_with("no es un mapa YAML"));
        // Sin `shell`: la clave que falta.
        let e = error(
            "comando_verificacion: x\ntimeout_verificacion: 5\n",
            "verificacion:\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n",
        );
        assert!(e.contains("verificacion"), "{e}");
        assert!(e.starts_with("con la traduccion de la 0.16"), "{e}");
    }

    #[test]
    fn plano_y_bloques() {
        assert_eq!(plano("comando", &Value::from("a\\v'b")), "'a\\v''b'");
        assert_eq!(plano("modo_flujo", &Value::from("manual")), "\"manual\"");
        assert_eq!(plano("x", &Value::from("a\nb")), "\"a\\nb\"");
        let v: Value = serde_json::json!([{"comando": "c", "tipo": "comprueba"}, "s"]);
        let mut s = String::new();
        emitir(&mut s, 0, "derivados", &v);
        assert_eq!(
            s,
            "derivados:\n  - comando: 'c'\n    tipo: 'comprueba'\n  - 's'\n"
        );
    }
}
