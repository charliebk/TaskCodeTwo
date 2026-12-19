//! Hallazgos del area `legado` (TASK-217a): en un proyecto de formato 2, si
//! TaskCode 0.16/0.23 sigue activa desde Claude Code. Su plugin habilitado
//! (con la misma precedencia usuario, proyecto, local que Claude Code) corre
//! sus hooks, y el guardian de merges de la 0.23 bloquea los merges de un
//! proyecto migrado; su status line `taskctl` se veria en lugar de la de
//! tc2. Solo lee, con [`crate::inventario::leer`].
//!
//! - `legado taskcode-plugin aviso motivo=habilitado clave=<nombre@mk>
//!   arreglo=...`: poner la clave a `false` en `enabledPlugins` de
//!   `.claude/settings.json` del proyecto.
//! - `legado status-line aviso motivo=taskctl ruta=<fichero> arreglo=...`:
//!   la `statusLine` efectiva es la de `taskctl`.
//!
//! Sin carpeta de Claude Code, los dos `no-comprobado`.

use super::{Entorno, Estado, Hallazgo, recursos};
use crate::desinstalar::texto::status_line_de_taskctl;
use crate::inventario::{self, Lectura};

/// Area de los hallazgos.
pub const AREA: &str = "legado";

/// Nombre del plugin de TaskCode 0.16/0.23 (el de `desinstalar --maquina`).
pub const PLUGIN: &str = "taskcode-plugin";

/// Arreglo del plugin habilitado.
pub const ARREGLO_PLUGIN: &str = "enabledPlugins-false-en-.claude/settings.json";

/// Arreglo de la status line de `taskctl`.
pub const ARREGLO_STATUS_LINE: &str = "status-line-de-tc2-en-.claude/settings.json";

/// Los hallazgos `legado` de una lectura del inventario (funcion pura).
pub fn de_lectura(l: &Lectura) -> Vec<Hallazgo> {
    let ilegible = |ids: &[&str]| l.ilegibles.iter().any(|i| ids.contains(&i.id.as_str()));
    let plugin = match l.inventario.plugin(PLUGIN) {
        Some(p) => Hallazgo::nuevo(AREA, PLUGIN, Estado::Aviso)
            .motivo("habilitado")
            .con("clave", p.clave.clone())
            .arreglo(ARREGLO_PLUGIN),
        None if ilegible(&["settings", "plugins"]) => {
            Hallazgo::nuevo(AREA, PLUGIN, Estado::NoComprobado).motivo("ajustes-ilegibles")
        }
        None => Hallazgo::nuevo(AREA, PLUGIN, Estado::Ok),
    };
    let status = match &l.status_line {
        Some(s) if status_line_de_taskctl(&s.command) => {
            Hallazgo::nuevo(AREA, "status-line", Estado::Aviso)
                .motivo("taskctl")
                .con("ruta", s.ruta.clone())
                .arreglo(ARREGLO_STATUS_LINE)
        }
        _ if ilegible(&["settings"]) => {
            Hallazgo::nuevo(AREA, "status-line", Estado::NoComprobado).motivo("ajustes-ilegibles")
        }
        _ => Hallazgo::nuevo(AREA, "status-line", Estado::Ok),
    };
    vec![plugin, status]
}

/// Los hallazgos `legado` del proyecto de `e` (solo se llama en uno de
/// formato 2).
pub fn comprobar(e: &Entorno<'_>) -> Vec<Hallazgo> {
    let Some(claude) = e.claude else {
        return [PLUGIN, "status-line"]
            .into_iter()
            .map(|id| {
                Hallazgo::nuevo(AREA, id, Estado::NoComprobado)
                    .motivo("sin-carpeta-de-claude")
                    .arreglo("definir-CLAUDE_CONFIG_DIR-o-HOME")
            })
            .collect();
    };
    match recursos::raiz(e) {
        Ok(raiz) => de_lectura(&inventario::leer(Some(claude), &raiz)),
        Err(i) => [PLUGIN, "status-line"]
            .into_iter()
            .map(|id| {
                Hallazgo::nuevo(AREA, id, Estado::NoComprobado)
                    .motivo(i.valor("motivo").unwrap_or("sin-raiz").to_owned())
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventario::{Incidencia, Inventario, Plugin, StatusLine};

    fn lectura(plugins: &[&str], status: Option<&str>) -> Lectura {
        Lectura {
            inventario: Inventario::nuevo(
                Vec::new(),
                plugins
                    .iter()
                    .map(|n| Plugin {
                        nombre: (*n).to_owned(),
                        clave: format!("{n}@mk"),
                        version: None,
                        carpeta: None,
                    })
                    .collect(),
            ),
            status_line: status.map(|c| StatusLine {
                command: c.to_owned(),
                ruta: "u/settings.json".to_owned(),
            }),
            ..Lectura::default()
        }
    }

    fn lineas(l: &Lectura) -> Vec<String> {
        de_lectura(l).iter().map(Hallazgo::linea).collect()
    }

    #[test]
    fn avisa_del_plugin_y_de_la_status_line_de_taskctl() {
        assert_eq!(
            lineas(&lectura(
                &["taskcode-plugin", "taskcodetwo"],
                Some("taskctl estado --stdin")
            )),
            [
                "legado taskcode-plugin aviso motivo=habilitado clave=taskcode-plugin@mk arreglo=enabledPlugins-false-en-.claude/settings.json",
                "legado status-line aviso motivo=taskctl ruta=u/settings.json arreglo=status-line-de-tc2-en-.claude/settings.json",
            ]
        );
        assert_eq!(
            lineas(&lectura(&["taskcodetwo"], Some("tc2 estado --stdin"))),
            ["legado taskcode-plugin ok", "legado status-line ok"]
        );
        // Con los settings ilegibles, no se da por bueno.
        let mut l = lectura(&[], None);
        l.ilegibles.push(Incidencia {
            id: "settings".to_owned(),
            motivo: "json-invalido",
            ruta: "x".to_owned(),
        });
        assert_eq!(
            lineas(&l),
            [
                "legado taskcode-plugin no-comprobado motivo=ajustes-ilegibles",
                "legado status-line no-comprobado motivo=ajustes-ilegibles",
            ]
        );
    }
}
