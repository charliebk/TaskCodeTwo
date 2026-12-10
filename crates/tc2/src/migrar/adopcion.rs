//! Bloques de adopcion del plan de `actualizar --simular` (F9-1, TASK-063b;
//! ADR F1-9, F1-11 y F1-12 punto 8): uso de los campos de la tarea de la
//! 0.16, lo hecho a mano segun un inventario declarado y lo que nombra
//! TaskCode sin clasificar. Son mas acciones del mismo plan.
//!
//! La medida es la del PoC de TASK-013 (`poc-f1-12.py`, `uso_campos`,
//! `hecho_a_mano` y la busqueda de `seccion_a`), traducida sin cambiar el
//! criterio, para que las cifras de OpenDockTrading del ADR se reproduzcan.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::{Value, json};

use super::Accion;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;
use crate::tarea::CLAVES_V1;

/// Defecto de cada campo de la tarea de la 0.16 (ADR F1-9, tabla
/// `campos-tarea`; `DEFECTOS_016` del PoC). `id`, `titulo`, `creado`,
/// `actualizado` y `rama` tienen su propio criterio en [`distinto`].
fn defecto(campo: &str) -> Option<Value> {
    Some(match campo {
        "tipo" => json!("feature"),
        "sprint" => json!(0),
        "etiquetas" | "skills_recomendados" | "dependencias" => json!([]),
        "modelo_sugerido" => json!("sonnet"),
        "estado" => json!("planificada"),
        "plan_aprobado" | "revision_codex" => json!(false),
        "agente_revisor" => json!("general-purpose"),
        "complejidad"
        | "asignado_a"
        | "regla_seleccion_skill"
        | "ultimo_commit_revisado"
        | "tokens_diseno"
        | "tokens_implementacion"
        | "tokens_revision" => Value::Null,
        _ => return None,
    })
}

/// El slug de la rama en la 0.16 (`slugify()` de `src/commands/new.ts`,
/// copiado en el PoC de F1-9): plegado, lo que no es `[a-z0-9]` a un
/// guion, los 40 primeros caracteres y `tarea` si no queda nada. No es el
/// de la 2.0 ([`crate::tarea::texto::slug`] corta en un guion).
fn slug_016(titulo: &str) -> String {
    let mut s = String::new();
    for c in crate::tarea::texto::plegar(titulo).chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            s.push(c);
        } else if !s.ends_with('-') {
            s.push('-');
        }
    }
    let s: String = s.trim_matches('-').chars().take(40).collect();
    let s = s.trim_matches('-');
    if s.is_empty() {
        "tarea".to_owned()
    } else {
        s.to_owned()
    }
}

/// Si el campo de una tarea esta fuera del valor por defecto de la 0.16.
fn distinto(campo: &str, fm: &serde_json::Map<String, Value>) -> bool {
    // Un `null` explicito vale lo mismo que la clave ausente.
    let valor = |k: &str| fm.get(k).filter(|v| !v.is_null());
    match campo {
        "id" | "titulo" | "creado" => true,
        "actualizado" => valor("actualizado") != valor("creado"),
        // `rama` se mide (decision de Carlos, TASK-063b) con el criterio
        // del PoC de F1-9: distinta de la que deriva la 0.16.
        "rama" => {
            let texto = |k: &str| valor(k).and_then(Value::as_str).unwrap_or("None");
            valor("rama").and_then(Value::as_str)
                != Some(&format!(
                    "{}/{}-{}",
                    texto("tipo"),
                    texto("id").to_lowercase(),
                    slug_016(texto("titulo"))
                ))
        }
        _ => match defecto(campo) {
            Some(Value::Null) => valor(campo).is_some(),
            Some(d) if d == json!([]) => valor(campo).is_some_and(|v| v != &d),
            Some(d) => valor(campo) != Some(&d),
            None => false,
        },
    }
}

/// El uso de los campos: cuantas tareas de formato 1 sacan cada campo de su
/// defecto, y cuantas se leyeron.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Uso {
    pub distintas: BTreeMap<&'static str, usize>,
    pub leidas: usize,
}

impl Uso {
    /// Suma una tarea de formato 1 por el texto YAML de su frontmatter; si
    /// no se decodifica, no cuenta.
    pub fn sumar(&mut self, yaml: &str) {
        let Ok(Value::Object(fm)) =
            serde_saphyr::from_str_with_options::<Value>(yaml, crate::yaml::opciones())
        else {
            return;
        };
        self.leidas += 1;
        for campo in CLAVES_V1 {
            if distinto(campo, &fm) {
                *self.distintas.entry(campo).or_default() += 1;
            }
        }
    }

    /// Una accion por campo, en el orden de la 0.16; los campos sin uso
    /// salen con `distintas=0`.
    pub fn acciones(&self) -> Vec<Accion> {
        CLAVES_V1
            .iter()
            .map(|c| {
                Accion::nueva(format!("tareas#{c}"), "uso", "informar")
                    .con(
                        "distintas",
                        self.distintas.get(c).copied().unwrap_or(0).to_string(),
                    )
                    .con("de", self.leidas.to_string())
            })
            .collect()
    }
}

/// Lo que ya cubre la migracion sin 2.0: lo que hace el propio
/// `actualizar` (ADR F1-12 punto 8; `CAP_POC` del PoC).
const CAPACIDADES_SIN_2_0: [&str; 2] = ["estado-descartada", "config-formato-2"];

/// Lo que anuncia la 2.0.0 prevista (`CAP_2_0` del PoC).
const CAPACIDADES_2_0: [&str; 6] = [
    "estado-descartada",
    "config-formato-2",
    "tareas-json",
    "puertas-en-ci",
    "cli-2",
    "roadmap-nativo",
];

/// Capacidades que leen las carpetas de tareas: sin ellas el proyecto se
/// rompe al migrar, y su hueco bloquea (`LEEN_CARPETAS` del PoC).
const LEEN_CARPETAS: [&str; 1] = ["tareas-json"];

/// Un bloque de lineas de un fichero y un texto que tiene que contener
/// (asi el inventario se comprueba contra el commit, F1-11).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bloque {
    pub desde: usize,
    pub hasta: usize,
    pub texto: String,
}

/// El alcance de una practica: el fichero entero o unos bloques.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Alcance {
    Entero(String),
    Bloques(Vec<Bloque>),
}

/// Una practica hecha a mano del inventario (F1-11).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Practica {
    pub fichero: String,
    pub alcance: Alcance,
    pub cubierto_por: String,
    pub motivo: String,
    /// Codigo del proyecto que hay que sustituir al retirarlo (una
    /// funcion; el PoC las detecta con `ast`, aqui se declaran).
    #[serde(default)]
    pub sustitucion: bool,
}

/// Lee el inventario: una lista YAML de practicas. El error dice que falla
/// del parser o de la validacion.
pub fn leer_inventario(texto: &str) -> Result<Vec<Practica>, Mensaje> {
    let v: Vec<Practica> = serde_saphyr::from_str_with_options(texto, crate::yaml::opciones())
        .map_err(|e| Mensaje::nuevo(&txt::INVENTARIO_YAML).con("error", e.to_string()))?;
    // Un inventario vacio es casi siempre el fichero equivocado (MENOR-4 de
    // rust-wasm, ronda 1).
    if v.is_empty() {
        return Err(Mensaje::nuevo(&txt::INVENTARIO_VACIO));
    }
    for p in &v {
        if !CAPACIDADES_2_0.contains(&p.cubierto_por.as_str()) {
            return Err(Mensaje::nuevo(&txt::INVENTARIO_CAPACIDAD)
                .con("fichero", p.fichero.clone())
                .con("capacidad", p.cubierto_por.clone()));
        }
        match &p.alcance {
            Alcance::Entero(s) if s != "entero" => {
                return Err(Mensaje::nuevo(&txt::INVENTARIO_ALCANCE)
                    .con("fichero", p.fichero.clone())
                    .con("alcance", s.clone()));
            }
            Alcance::Bloques(b)
                if b.is_empty() || b.iter().any(|b| b.desde == 0 || b.hasta < b.desde) =>
            {
                return Err(
                    Mensaje::nuevo(&txt::INVENTARIO_BLOQUE).con("fichero", p.fichero.clone())
                );
            }
            _ => {}
        }
    }
    Ok(v)
}

/// La accion de una practica con unas capacidades.
fn decision(p: &Practica, sustitucion: bool, capacidades: &[&str]) -> &'static str {
    if capacidades.contains(&p.cubierto_por.as_str()) {
        if sustitucion {
            "retirar-con-sustitucion"
        } else {
            "retirar"
        }
    } else if LEEN_CARPETAS.contains(&p.cubierto_por.as_str()) {
        "hueco-bloqueante"
    } else {
        "hueco"
    }
}

/// Espacios seguidos como uno (el PoC compara asi el texto de un bloque).
fn plano(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Totales de lo hecho a mano, sin 2.0 y con la 2.0.0 prevista.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Totales {
    pub retiran: usize,
    pub quedan: usize,
    pub retiran_2_0: usize,
    pub quedan_2_0: usize,
    pub huecos_bloqueantes: usize,
}

/// Las acciones de lo hecho a mano y sus totales. `textos` son los ficheros
/// de `HEAD` por ruta; `rutas`, todas las del commit (para ver quien carga
/// un fichero entero). Un fichero que falta o un bloque sin su texto es
/// error: el inventario no casa con el commit.
pub fn hecho_a_mano(
    inventario: &[Practica],
    textos: &BTreeMap<String, String>,
) -> Result<(Vec<Accion>, Totales), Mensaje> {
    let mut acciones = Vec::new();
    let mut t = Totales::default();
    // Lineas de parche y total por fichero, para el resto propio.
    let mut por_fichero: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for p in inventario {
        let Some(fuente) = textos.get(&p.fichero) else {
            return Err(
                Mensaje::nuevo(&txt::INVENTARIO_SIN_FICHERO).con("fichero", p.fichero.clone())
            );
        };
        let fuente = fuente.replace("\r\n", "\n");
        let lineas: Vec<&str> = fuente.trim_end_matches('\n').split('\n').collect();
        let total = lineas.len();
        let (n, donde, sustitucion) = match &p.alcance {
            Alcance::Entero(_) => {
                // Un fichero entero que otro de su carpeta nombra lo carga
                // el proyecto: se retira con sustitucion (`cargado_por`).
                let carpeta = p.fichero.rsplit_once('/').map_or("", |(c, _)| c);
                let base = p.fichero.rsplit('/').next().unwrap_or_default();
                let cargado = textos.iter().any(|(r, s)| {
                    r != &p.fichero
                        && r.rsplit_once('/').map_or("", |(c, _)| c) == carpeta
                        && s.contains(base)
                });
                (total, format!("1-{total}"), p.sustitucion || cargado)
            }
            Alcance::Bloques(bloques) => {
                let mut s = BTreeSet::new();
                let mut donde = Vec::new();
                for b in bloques {
                    let trozo = lineas
                        .get(b.desde - 1..b.hasta.min(total))
                        .unwrap_or_default();
                    if b.hasta > total || !plano(&trozo.join(" ")).contains(&plano(&b.texto)) {
                        return Err(Mensaje::nuevo(&txt::INVENTARIO_NO_CONTIENE)
                            .con("fichero", p.fichero.clone())
                            .con("desde", b.desde.to_string())
                            .con("hasta", b.hasta.to_string())
                            .con("texto", b.texto.clone()));
                    }
                    s.extend(b.desde..=b.hasta);
                    donde.push(if b.desde == b.hasta {
                        b.desde.to_string()
                    } else {
                        format!("{}-{}", b.desde, b.hasta)
                    });
                }
                (s.len(), donde.join(","), p.sustitucion)
            }
        };
        let sin = decision(p, sustitucion, &CAPACIDADES_SIN_2_0);
        let con = decision(p, sustitucion, &CAPACIDADES_2_0);
        sumar(&mut t, sin, con, n);
        let e = por_fichero.entry(&p.fichero).or_insert((0, total));
        e.0 += n;
        acciones.push(
            Accion::nueva(format!("{}:{donde}", p.fichero), "hecho-a-mano", sin)
                .con("con-2.0", con)
                .con("cubierto-por", p.cubierto_por.clone())
                .con("lineas", n.to_string())
                .con("de", total.to_string())
                .con("motivo", p.motivo.clone()),
        );
    }
    // Lo que no es parche en un fichero partido es del proyecto y se queda.
    for (fichero, (n, total)) in por_fichero {
        if n < total {
            let resto = total - n;
            sumar(&mut t, "queda-propio", "queda-propio", resto);
            acciones.push(
                Accion::nueva(format!("{fichero}:resto"), "hecho-a-mano", "queda-propio")
                    .con("con-2.0", "queda-propio")
                    .con("lineas", resto.to_string())
                    .con("de", total.to_string()),
            );
        }
    }
    Ok((acciones, t))
}

fn sumar(t: &mut Totales, sin: &str, con: &str, n: usize) {
    if sin.starts_with("retirar") {
        t.retiran += n;
    } else {
        t.quedan += n;
    }
    if con.starts_with("retirar") {
        t.retiran_2_0 += n;
    } else {
        t.quedan_2_0 += n;
    }
    if sin == "hueco-bloqueante" {
        t.huecos_bloqueantes += n;
    }
}

/// Si `c` forma palabra (el `\b` de una expresion regular).
fn de_palabra(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() || c == '_')
}

/// Si una linea nombra TaskCode: `taskctl` como palabra, `TaskCode` o
/// `taskcode` (la busqueda `git grep -E` del PoC).
fn nombra(linea: &str) -> bool {
    if linea.contains("TaskCode") || linea.contains("taskcode") {
        return true;
    }
    linea.match_indices("taskctl").any(|(i, m)| {
        !de_palabra(linea[..i].chars().next_back())
            && !de_palabra(linea[i + m.len()..].chars().next())
    })
}

/// De `textos` (los ficheros fuera de `tareas/`: los filtra quien llama),
/// los que nombran TaskCode (los que no son texto se saltan, como `git grep
/// -I`) y sus lineas. Devuelve cuantos son y una accion por cada uno sin
/// clasificar (ni en el inventario ni la config).
pub fn sin_clasificar(
    textos: &BTreeMap<String, String>,
    clasificados: &BTreeSet<&str>,
) -> (usize, Vec<Accion>) {
    let mut nombran = 0;
    let mut acciones = Vec::new();
    for (ruta, texto) in textos {
        if texto.contains('\0') {
            continue;
        }
        let lineas: Vec<usize> = texto
            .lines()
            .enumerate()
            .filter(|(_, l)| nombra(l))
            .map(|(i, _)| i + 1)
            .collect();
        if lineas.is_empty() {
            continue;
        }
        nombran += 1;
        if clasificados.contains(ruta.as_str()) {
            continue;
        }
        let primeras: Vec<String> = lineas.iter().take(6).map(usize::to_string).collect();
        acciones.push(
            Accion::nueva(ruta.clone(), "sin-clasificar", "informar")
                .con("lineas", lineas.len().to_string())
                .con("en", primeras.join(",")),
        );
    }
    (nombran, acciones)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada campo de la 0.16 tiene criterio: o un defecto, o uno propio.
    #[test]
    fn la_tabla_de_defectos_cubre_las_claves_de_la_016() {
        let propios = ["id", "titulo", "creado", "actualizado", "rama"];
        for c in CLAVES_V1 {
            assert!(
                defecto(c).is_some() != propios.contains(&c),
                "{c} sin criterio o con dos"
            );
        }
    }

    #[test]
    fn nombra_respeta_la_palabra() {
        assert!(nombra("usa taskctl review"));
        assert!(nombra("taskctl"));
        assert!(nombra("la carpeta .taskcode/"));
        assert!(!nombra("mitaskctl y taskctl_x"));
    }
}
