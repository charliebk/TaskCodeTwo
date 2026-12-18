//! Conversion pura a formato 2 (F9-2 parte a, TASK-064a; ADR F1-12
//! decision 2): de `tarea.md` de la 0.16 y de la config plana de la 0.16
//! mas la config que declara el proyecto (`--config`, decision de Carlos
//! 2026-12-10). Sin E/S: la usan el plan simulado (que lleva el hash de lo
//! que se escribira) y, en la parte b, la aplicacion, para que lo simulado
//! y lo aplicado no puedan divergir.

use serde_json::{Map, Value};

use super::legado::{self, Destino};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;
use crate::tarea::{Cuerpo, Tarea, TareaV1};

/// `tarea.md` de la 0.16 en formato 2: el frontmatter de
/// [`Tarea::desde_v1`] con el legado del catalogo ([`legado::de_v1`]) y
/// `cuerpo`, el texto tras el frontmatter, byte a byte.
pub fn tarea(v1: &TareaV1, cuerpo: &str, estado: &str, motivo: Option<String>) -> String {
    Tarea::desde_v1(v1, estado, motivo, legado::de_v1(v1, estado)).escribir(&Cuerpo::leer(cuerpo))
}

/// Las claves de la config plana de la 0.16 con su valor, linea a linea
/// como `parseBloqueClaveValor` y `parsearConfig` de la 0.16 (notas N-1 a
/// N-4 de la ronda 4 de TASK-064a): una linea vacia o que empieza por `#`
/// (tras quitar los blancos y el BOM) no cuenta; cualquier otra, sangrada o
/// no, es `clave: valor` y la clave va hasta el primer `:`. Una linea sin
/// `:`, con la clave vacia o con una clave repetida es un error, porque la
/// 0.16 tampoco arranca con ella (la 0.16 solo rechaza repetidas las claves
/// que conoce; aqui todas, porque la conversion no sabria cual vale).
/// `formato` lo pone la conversion.
pub fn plana_016(texto: &str) -> Result<Vec<(String, Value)>, Mensaje> {
    let blanco = |c: char| c.is_whitespace() || c == '\u{feff}';
    let mut claves: Vec<(String, Value)> = Vec::new();
    for (n, linea) in texto.lines().enumerate() {
        let recortada = linea.trim_matches(blanco);
        if recortada.is_empty() || recortada.starts_with('#') {
            continue;
        }
        let numero = (n + 1).to_string();
        let Some((k, v)) = linea.split_once(':') else {
            return Err(Mensaje::nuevo(&txt::CONFIG_016_SIN_DOS_PUNTOS)
                .con("linea", numero)
                .con("texto", recortada));
        };
        let k = k.trim_matches(blanco);
        if k.is_empty() {
            return Err(Mensaje::nuevo(&txt::CONFIG_016_CLAVE_VACIA).con("linea", numero));
        }
        if claves.iter().any(|(c, _)| c == k) {
            return Err(Mensaje::nuevo(&txt::CONFIG_016_REPETIDA)
                .con("linea", numero)
                .con("clave", k));
        }
        claves.push((k.to_owned(), valor_016(v.trim_matches(blanco))));
    }
    claves.retain(|(k, _)| k != "formato");
    Ok(claves)
}

/// Un valor de la config plana con las reglas del lector de la 0.16, el
/// unico que comparten su `config.js` y su frontmatter
/// (`parseBloqueClaveValor` de `core/frontmatter.js`): NUEVO-2 de la
/// ronda 3 pide copiarlas en vez de inventar otras.
/// - Un valor que empieza por `"` llega hasta la `"` de cierre que no va
///   tras `\` y lo de detras se descarta; sin comillas, ` #` empieza un
///   comentario (`stripInlineComment`).
/// - Vacio, `null` o `~` es nada; `true` y `false`, booleano; `-?\d+`,
///   entero (`0123` es 123); `[a, b]`, lista; lo demas, texto, sin las
///   comillas dobles de los extremos y con `\"` como `"`
///   (`parseScalarOrArray`, `unquote`). Las simples se quedan en el valor
///   (ADR F1-12 decision 2) y no hay mas escapes: un `\v` de una ruta de
///   Windows son dos caracteres (ADR F1-11 PoC B).
fn valor_016(v: &str) -> Value {
    let v = sin_comentario(v);
    match v {
        "" | "null" | "~" => Value::Null,
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ if v.starts_with('[') && v.ends_with(']') && v.len() >= 2 => {
            let dentro = v[1..v.len() - 1].trim();
            if dentro.is_empty() {
                return Value::Array(Vec::new());
            }
            Value::Array(
                por_comas(dentro)
                    .into_iter()
                    .map(|x| Value::String(sin_dobles(x.trim())))
                    .collect(),
            )
        }
        _ => match entero(v) {
            Some(n) => Value::from(n),
            None => Value::String(sin_dobles(v)),
        },
    }
}

/// `stripInlineComment` de la 0.16.
fn sin_comentario(v: &str) -> &str {
    if v.starts_with('"') {
        return match cierre(v) {
            Some(i) => &v[..=i],
            None => v,
        };
    }
    v.split_once(" #").map_or(v, |(x, _)| x.trim())
}

/// La `"` de cierre de `v` (que empieza por `"`) que no va tras `\`.
fn cierre(v: &str) -> Option<usize> {
    let b = v.as_bytes();
    (1..b.len()).find(|&j| b[j] == b'"' && b[j - 1] != b'\\')
}

/// `-?\d+` como entero.
fn entero(v: &str) -> Option<i64> {
    let digitos = v.strip_prefix('-').unwrap_or(v);
    if digitos.is_empty() || !digitos.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    v.parse().ok()
}

/// `unquote` de la 0.16: sin las `"` de los extremos y `\"` como `"`.
fn sin_dobles(v: &str) -> String {
    match v.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
        Some(x) if v.len() >= 2 => x.replace("\\\"", "\""),
        _ => v.to_owned(),
    }
}

/// `splitTopLevelCommas` de la 0.16: comas fuera de `"`.
fn por_comas(v: &str) -> Vec<&str> {
    let b = v.as_bytes();
    let (mut partes, mut desde, mut dentro) = (Vec::new(), 0, false);
    for (i, &c) in b.iter().enumerate() {
        if c == b'"' && (i == 0 || b[i - 1] != b'\\') {
            dentro = !dentro;
        } else if c == b',' && !dentro {
            partes.push(&v[desde..i]);
            desde = i + 1;
        }
    }
    partes.push(&v[desde..]);
    partes
}

/// La config de la 2.0: `declarada` (lo que el proyecto declara, un mapa
/// YAML) con los valores de la 0.16 (`texto_016`) que no declara: las
/// renombradas en su ruta y las conservadas tal cual ([`legado::destino`]);
/// las de legado no pasan nunca. Empieza por `---` y `formato: 2` (D2a) y
/// tiene que valer para [`crate::config::leer`]; si no, el error dice la
/// clave.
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
    for (k, valor) in plana_016(texto_016)? {
        match legado::destino(&k) {
            Destino::Renombrar(ruta) => poner_si_falta(&mut m, ruta, valor),
            Destino::Legado { .. } => {}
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
#[allow(clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn plana_016_lee_como_la_016() {
        let s = |x: &str| Value::from(x);
        // N-1 y N-3 de la ronda 4 de TASK-064a: el BOM se quita, una linea
        // sangrada es una clave y los comentarios sangrados no cuentan.
        let t = "\u{feff}# c\ncomando_verificacion: \"scripts\\verificar.bat\"\n  sangrada: x\n\t# otro\n\nmodo_flujo: manual\nformato: 1\ntope_rondas: 3\n";
        assert_eq!(
            plana_016(t).unwrap_or_default(),
            vec![
                (
                    "comando_verificacion".to_owned(),
                    s("scripts\\verificar.bat")
                ),
                ("sangrada".to_owned(), s("x")),
                ("modo_flujo".to_owned(), s("manual")),
                ("tope_rondas".to_owned(), Value::from(3)),
            ]
        );
        assert_eq!(
            plana_016("\u{feff}modo_flujo: manual\n").unwrap_or_default(),
            vec![("modo_flujo".to_owned(), s("manual"))]
        );
        let valores = |t: &str| -> Vec<Value> {
            plana_016(t)
                .unwrap_or_default()
                .into_iter()
                .map(|(_, v)| v)
                .collect()
        };
        // Tipos (MEN-1 de la ronda 1): entre comillas es texto.
        assert_eq!(
            valores("a: \"true\"\nb: \"123\"\nc: 0123\nd: -4\ne: ~\nf: null\ng:\nh: false\n"),
            vec![
                s("true"),
                s("123"),
                Value::from(123),
                Value::from(-4),
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Bool(false)
            ]
        );
        // Comentarios: tras la comilla de cierre o tras ` #` sin comillas
        // (NUEVO-1 de la ronda 2); `x#y` no lo es.
        assert_eq!(
            valores(
                "a: \"x\" # nota\nb: \"3\"#d\nc: manual # nota\nd: x#y\ne: \"a # b\" # c\nf: x  #  c\ng: +5\n"
            ),
            vec![
                s("x"),
                s("3"),
                s("manual"),
                s("x#y"),
                s("a # b"),
                s("x"),
                s("+5")
            ]
        );
        // Comillas dobles dentro (NUEVO-2 de la ronda 3): `\"` cierra solo
        // si no va escapada y luego es `"`; las simples se quedan.
        assert_eq!(
            valores(
                "a: \"cmd /c \\\"scripts\\verificar.bat\\\"\"\nb: \"cargo test -- \\\"a b\\\"\" # n\nc: 'y'\nd: \"sin cierre\n"
            ),
            vec![
                s("cmd /c \"scripts\\verificar.bat\""),
                s("cargo test -- \"a b\""),
                s("'y'"),
                s("\"sin cierre")
            ]
        );
        // Listas en flujo, con comas dentro de comillas.
        assert_eq!(
            valores("a: [x, \"y, z\"]\nb: []\nc: [\"a\\\"b\", c]\n"),
            vec![
                Value::from(vec!["x", "y, z"]),
                Value::Array(Vec::new()),
                Value::from(vec!["a\"b", "c"])
            ]
        );
        // N-2 y N-4: lo que la 0.16 rechaza es un error con su linea.
        for (texto, clave, linea) in [
            (
                "a: 1\nmodo_flujo manual\n",
                &txt::CONFIG_016_SIN_DOS_PUNTOS,
                "2",
            ),
            ("a: 1\n- x\n", &txt::CONFIG_016_SIN_DOS_PUNTOS, "2"),
            ("  : x\n", &txt::CONFIG_016_CLAVE_VACIA, "1"),
            ("m: a\nb: c\n  m: d\n", &txt::CONFIG_016_REPETIDA, "3"),
        ] {
            let r = plana_016(texto);
            assert!(r.is_err(), "{texto:?}: {r:?}");
            let Err(e) = r else { return };
            assert_eq!(e.clave(), clave.clave, "{texto:?}");
            let dice = e.texto(crate::i18n::Idioma::Es);
            assert!(dice.starts_with(&format!("linea {linea}:")), "{dice}");
        }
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
        // TASK-212a: lo que la 2.0 no usa va a `legado:` (antes se retiraba),
        // y `estado`, porque no casa con la carpeta (fila 18).
        assert!(
            nuevo.contains("dependencias: [\"TASK-001\", \"TASK-002\"]\nlegado:\n  estado: planificada\n  ultimo_commit_revisado: abc1234\n  revision_codex: true\n  extra: [1, 2]\n---\n"),
            "{nuevo}"
        );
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
        assert!(t.claves_desconocidas().is_empty());
        // Una archivada sin `## Descartada` da `motivo: null`, que la 2.0 no
        // lee: por eso el plan la bloquea (IMP-1 de rust-wasm, ronda 1).
        let sin = tarea(&v1, cuerpo, "descartada", None);
        assert!(crate::tarea::leer(&sin).is_err(), "{sin}");
    }

    /// C2 de TASK-212a: una tarea de la 0.16 con las 22 claves fuera de su
    /// valor por defecto (los de F1-9 que mide [`super::super::adopcion`]) y
    /// una desconocida sale con `revision_codex`, `ultimo_commit_revisado` y
    /// la desconocida bajo `legado:` con su texto crudo; se vuelve a leer sin
    /// claves desconocidas y se reescribe byte a byte igual.
    #[test]
    fn tarea_016_sin_perder_nada() {
        let extra = "zonas:\n  - 'a: b'   # nota\n\n  - {c: [1, 2]}\n# fin\n";
        let texto = format!(
            "---\nid: TASK-010\ntitulo: \"Diez\"\ntipo: fix\nsprint: 4\netiquetas: [a]\ncomplejidad: alta\nmodelo_sugerido: opus\nestado: terminada\nplan_aprobado: true\nrama: fix/otra\nasignado_a: ana\nagente_revisor: rust-wasm-reviewer\nskills_recomendados: [s1]\nregla_seleccion_skill: llm\nultimo_commit_revisado: \"abc1234\"   # revisado\nrevision_codex: true\ntokens_diseno: 10\ntokens_implementacion: 20\ntokens_revision: 30\ncreado: 2026-11-01\nactualizado: 2026-11-05\ndependencias: [TASK-001]\n{extra}---\n## Objetivo\n\nDiez.\n"
        );
        let partes = crate::tarea::yaml::partir(&texto).unwrap_or_else(|e| panic!("{e}"));
        let mut uso = super::super::adopcion::Uso::default();
        uso.sumar(&partes.yaml());
        let fuera: Vec<&str> = crate::tarea::CLAVES_V1
            .iter()
            .copied()
            .filter(|k| uso.distintas.get(k) == Some(&1))
            .collect();
        assert_eq!(fuera, crate::tarea::CLAVES_V1, "no estan las 22 fuera");
        let Ok(crate::tarea::Documento::Formato1(v1, _)) = crate::tarea::leer(&texto) else {
            panic!("{texto}");
        };
        let nuevo = tarea(&v1, partes.cuerpo, "terminada", None);
        let leida = crate::tarea::leer(&nuevo);
        let Ok(crate::tarea::Documento::Formato2(t, c)) = leida else {
            panic!("{nuevo}: {leida:?}");
        };
        assert!(t.claves_desconocidas().is_empty(), "{nuevo}");
        let legado: Vec<(&str, &str)> = t
            .legado()
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        assert_eq!(
            legado,
            [
                (
                    "ultimo_commit_revisado",
                    "ultimo_commit_revisado: \"abc1234\"   # revisado\n"
                ),
                ("revision_codex", "revision_codex: true\n"),
                ("zonas", extra),
            ]
        );
        assert_eq!(t.escribir(&c), nuevo);
        // Lo lee igual un parser YAML estandar: el valor no ha cambiado.
        let fm = nuevo.split("---\n").nth(1).unwrap_or_default();
        let v: Value = serde_saphyr::from_str(fm).unwrap_or_default();
        assert_eq!(
            v["legado"],
            serde_json::json!({
                "ultimo_commit_revisado": "abc1234",
                "revision_codex": true,
                "zonas": ["a: b", {"c": [1, 2]}]
            })
        );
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
