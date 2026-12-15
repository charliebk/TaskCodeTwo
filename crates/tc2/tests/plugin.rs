//! Manifiestos del plugin y del marketplace (TASK-193a, hallazgo N6).
//!
//! `tc2 recursos` y `tc2 desinstalar` buscan el plugin por
//! `huella::NOMBRE@<marketplace>`: si el `name` de los manifiestos se
//! desvia, el plugin se instala y `tc2` lo da por ausente. El marketplace
//! instala desde el tag `plugin-v<version>` (decision de la persona en
//! TASK-193), nunca desde la punta de la rama por defecto, que es `develop`.

#![allow(clippy::panic, clippy::expect_used)]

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
