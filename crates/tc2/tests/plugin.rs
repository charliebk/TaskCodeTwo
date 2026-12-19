//! Manifiestos del plugin y del marketplace (TASK-193a, hallazgo N6).
//!
//! `tc2 recursos` y `tc2 desinstalar` buscan el plugin por
//! `huella::NOMBRE@<marketplace>`: si el `name` de los manifiestos se
//! desvia, el plugin se instala y `tc2` lo da por ausente. El marketplace
//! instala desde el tag `plugin-v<version>` (decision de la persona en
//! TASK-193), nunca desde la punta de la rama por defecto, que es `develop`.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use serde_json::Value;
use tc2::huella;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn json(relativa: &str) -> Value {
    let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relativa);
    let texto =
        std::fs::read_to_string(&ruta).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
    serde_json::from_str(&texto).unwrap_or_else(|e| panic!("{relativa}: {e}"))
}

fn texto<'a>(valor: &'a Value, clave: &str, donde: &str) -> &'a str {
    valor[clave]
        .as_str()
        .unwrap_or_else(|| panic!("{donde}: sin \"{clave}\" de texto"))
}

/// El plugin del marketplace: exactamente uno, el de `tc2`.
fn entrada_del_marketplace() -> Value {
    let marketplace = json(".claude-plugin/marketplace.json");
    // Lo que la persona teclea en `/plugin install taskcodetwo@<este>`.
    assert_eq!(
        texto(&marketplace, "name", "marketplace.json"),
        format!("{}-marketplace", huella::NOMBRE)
    );
    let plugins = marketplace["plugins"]
        .as_array()
        .expect("marketplace.json sin la lista \"plugins\"");
    assert_eq!(plugins.len(), 1, "marketplace.json: un solo plugin");
    plugins[0].clone()
}

#[test]
fn el_nombre_del_plugin_es_el_que_busca_tc2() {
    let plugin = json("plugin/.claude-plugin/plugin.json");
    assert_eq!(texto(&plugin, "name", "plugin.json"), huella::NOMBRE);
    let entrada = entrada_del_marketplace();
    assert_eq!(texto(&entrada, "name", "marketplace.json"), huella::NOMBRE);
}

#[test]
fn la_version_y_el_tag_del_plugin_son_los_del_workspace() {
    let plugin = json("plugin/.claude-plugin/plugin.json");
    assert_eq!(texto(&plugin, "version", "plugin.json"), VERSION);
    let entrada = entrada_del_marketplace();
    assert_eq!(texto(&entrada, "version", "marketplace.json"), VERSION);

    let source = &entrada["source"];
    let donde = "marketplace.json, source";
    assert_eq!(texto(source, "source", donde), "git-subdir");
    // HTTPS y no el atajo `owner/repo`, que Claude Code clona por SSH y
    // falla sin clave (TASK-193b, instalacion real).
    assert_eq!(
        texto(source, "url", donde),
        "https://github.com/charliebk/TaskCodeTwo.git"
    );
    assert_eq!(texto(source, "path", donde), "plugin");
    assert_eq!(
        texto(source, "ref", donde),
        format!("plugin-v{VERSION}"),
        "{donde}: el ref es el tag del plugin de esta version, no una rama"
    );
}

/// Si el manifiesto `plugin` declara hooks (la clave `hooks`, en linea o
/// con la ruta de un fichero).
fn declara_hooks(plugin: &Value) -> bool {
    plugin.get("hooks").is_some()
}

/// TASK-217b: el plugin de `tc2` no declara hooks, ni en `plugin.json` ni
/// en `plugin/hooks/` (donde Claude Code busca `hooks/hooks.json` por
/// defecto): en un proyecto sin migrar solo actua la 0.16/0.23, y un hook
/// del plugin correria en todos los proyectos donde este activo.
#[test]
fn el_plugin_no_declara_hooks() {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugin");
    assert!(
        raiz.join(".claude-plugin").join("plugin.json").is_file(),
        "{}: sin plugin.json, el test no probaria nada",
        raiz.display()
    );
    assert!(
        !raiz.join("hooks").exists(),
        "{}: el plugin no tiene que traer hooks",
        raiz.join("hooks").display()
    );
    let plugin = json("plugin/.claude-plugin/plugin.json");
    assert!(
        !declara_hooks(&plugin),
        "plugin.json declara hooks: {plugin}"
    );
    // La comprobacion ve la clave si estuviera.
    let mut con = plugin.clone();
    con["hooks"] = Value::from("./hooks/hooks.json");
    assert!(declara_hooks(&con));
}

/// Las revisoras de las filas S08 y S09 del ADR F1-15 (la tabla que el
/// binario embebe): ids entre comillas invertidas con prefijo y `-reviewer`.
fn revisoras_del_adr() -> Vec<String> {
    let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md");
    let adr = std::fs::read_to_string(&ruta).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
    let mut ids = Vec::new();
    for linea in adr
        .lines()
        .filter(|l| l.contains("| S08 |") || l.contains("| S09 |"))
    {
        for trozo in linea.split('`').skip(1).step_by(2) {
            if trozo.ends_with("-reviewer") {
                ids.push(trozo.to_owned());
            }
        }
    }
    ids
}

/// TASK-202a: cada revisora que elige `tc2 revisoras` esta en
/// `plugin/skills`, con el prefijo del plugin, su bloque yaml de revisora y
/// una seccion «Que se revisa» con texto; la CI la lee de ahi (sin el repo
/// privado de TaskCode).
#[test]
fn las_revisoras_del_adr_estan_en_el_plugin() {
    let ids = revisoras_del_adr();
    assert_eq!(ids.len(), 5, "S08/S09 del ADR: {ids:?}");
    let skills = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugin/skills");
    for id in ids {
        let (prefijo, nombre) = id
            .split_once(':')
            .unwrap_or_else(|| panic!("{id}: sin prefijo"));
        assert_eq!(prefijo, huella::NOMBRE, "{id}");
        let ruta = skills.join(nombre).join("SKILL.md");
        let s =
            std::fs::read_to_string(&ruta).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
        assert!(s.contains(&format!("\nname: {nombre}\n")), "{id}: name");
        assert!(s.contains("\nrol: revisor\n"), "{id}: rol");
        assert!(s.contains("\npatrones_archivo: "), "{id}: patrones");
        let (_, resto) = s
            .split_once("\n## Que se revisa\n")
            .unwrap_or_else(|| panic!("{id}: sin «Que se revisa»"));
        let seccion = resto.split("\n## ").next().unwrap_or_default();
        assert!(
            seccion.lines().filter(|l| !l.trim().is_empty()).count() >= 3,
            "{id}: «Que se revisa» vacia"
        );
        assert!(
            skills.join(nombre).join("LICENSE").is_file(),
            "{id}: sin LICENSE propio"
        );
    }
}

/// Los agentes de diseno de las filas S02-S05 del ADR F1-15: ids entre
/// comillas invertidas con el prefijo del plugin de tc2 (S07, `task-workflow`,
/// es del flujo 0.16 y no entra).
fn roles_del_adr() -> Vec<String> {
    let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md");
    let adr = std::fs::read_to_string(&ruta).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
    let mut ids: Vec<String> = Vec::new();
    for linea in adr.lines().filter(|l| {
        ["| S02 |", "| S03 |", "| S04 |", "| S05 |"]
            .iter()
            .any(|s| l.contains(s))
    }) {
        for trozo in linea.split('`').skip(1).step_by(2) {
            if trozo.contains(":brainstorm-") && !ids.iter().any(|i| i == trozo) {
                ids.push(trozo.to_owned());
            }
        }
    }
    ids
}

/// TASK-224 (criterio 3): cada rol que nombra el ADR esta en `plugin/agents`
/// con el prefijo del plugin y un frontmatter que Claude Code lee (`name`
/// igual al fichero, `description` y `tools`), y no sobra ningun agente que
/// el ADR no nombre. `plugin.json` no declara `agents`: Claude Code
/// descubre la carpeta por convencion (como el plugin 0.23).
#[test]
fn los_roles_del_adr_estan_en_el_plugin() {
    let ids = roles_del_adr();
    assert_eq!(ids.len(), 6, "S02-S05 del ADR: {ids:?}");
    let agentes = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugin/agents");
    for id in &ids {
        let (prefijo, nombre) = id
            .split_once(':')
            .unwrap_or_else(|| panic!("{id}: sin prefijo"));
        assert_eq!(prefijo, huella::NOMBRE, "{id}");
        let ruta = agentes.join(format!("{nombre}.md"));
        let s =
            std::fs::read_to_string(&ruta).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
        assert_eq!(
            tc2::inventario::nombre_del_frontmatter(&s).as_deref(),
            Some(nombre),
            "{id}: name del frontmatter"
        );
        let cabecera: Vec<&str> = s.lines().skip(1).take_while(|l| *l != "---").collect();
        assert!(
            cabecera.iter().any(|l| l
                .strip_prefix("description:")
                .is_some_and(|d| d.trim().len() > 20)),
            "{id}: sin description"
        );
        assert!(
            cabecera.iter().any(|l| l.starts_with("tools: ")),
            "{id}: sin tools"
        );
        assert!(
            !s.contains("taskctl"),
            "{id}: nombra taskctl, que no es de tc2"
        );
    }
    let mut en_disco: Vec<String> = std::fs::read_dir(&agentes)
        .unwrap()
        .flatten()
        .map(|d| {
            format!(
                "{}:{}",
                huella::NOMBRE,
                d.path().file_stem().unwrap().to_string_lossy()
            )
        })
        .collect();
    en_disco.sort();
    let mut pedidos = ids;
    pedidos.sort();
    assert_eq!(en_disco, pedidos, "plugin/agents frente a S02-S05");
    let plugin = json("plugin/.claude-plugin/plugin.json");
    assert!(plugin.get("agents").is_none(), "{plugin}");
}
