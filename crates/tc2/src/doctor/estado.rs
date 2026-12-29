//! Rama de estado e instalacion.
//!
//! - La rama de estado se lee sobre la misma ref que `board`, pero sin
//!   `fetch` (lo ultimo traido; D4a de F3-5b: `doctor` solo lee):
//!   ausente, `falla motivo=sin-rama-de-estado`; una ref que existe y no es
//!   un commit, `falla motivo=ref-ilegible ref=...`; un `tarea.md` que no se
//!   entiende, `falla motivo=tarea-ilegible ids=...`. Con el estado leido,
//!   `estado historico ok usables=N descartadas=M` (F3-13: las terminadas
//!   que dan muestra a la estimacion y las que no).
//! - La instalacion es el inventario de `tc2 init` en simulacion, sin
//!   credenciales (no llama a la API: los rulesets salen `pendiente
//!   motivo=sin-token` y los mira [`super::plataforma`]). Cada accion que
//!   no sale `existe` es un hallazgo, asi `doctor` e `init` no discrepan.

use std::path::{Path, PathBuf};

use super::{ARREGLO_INIT, Estado, Hallazgo, NOMBRE};
use crate::contrato::corto;
use crate::estado;
use crate::git::{Git, Subcomando, correr};
use crate::init::{self, Accion, Decision};
use crate::instalacion::Shell;
use crate::plataforma::{Credenciales, CredencialesFijas};

/// La ref de la rama de estado que lee `board` (la misma que
/// [`estado::leer`]) y la carpeta principal.
fn referencia(g: &Git, dir: &Path) -> Option<(PathBuf, String)> {
    estado::referencia_de_lectura(g, dir).ok()
}

/// Si `r` existe (apunte o no a un commit).
fn existe_ref(g: &Git, principal: &Path, r: &str) -> bool {
    correr(
        g,
        principal,
        NOMBRE,
        Subcomando::RevParse,
        &["-q", "--verify", "--end-of-options", r],
    )
    .is_ok_and(|s| s.exito())
}

/// Hallazgos de la rama de estado y el commit leido (12).
pub(super) fn rama(g: &Git, dir: &Path) -> (Vec<Hallazgo>, Option<String>) {
    let h = |e: Estado| Hallazgo::nuevo("estado", "rama", e);
    let (principal, r) = referencia(g, dir).unwrap_or_else(|| (dir.to_path_buf(), String::new()));
    let vista = match estado::leer(g, dir) {
        Ok(v) => v,
        Err(i) if i.valor("motivo") == Some("sin-rama-de-estado") => {
            let x = if existe_ref(g, &principal, &r) {
                h(Estado::Falla).motivo("ref-ilegible").con("ref", r)
            } else {
                h(Estado::Falla)
                    .motivo("sin-rama-de-estado")
                    .arreglo(ARREGLO_INIT)
            };
            return (vec![x], None);
        }
        Err(i) => {
            let m = i
                .valor("motivo")
                .map_or_else(|| "ref-ilegible".to_owned(), str::to_owned);
            return (vec![h(Estado::Falla).motivo(m).con("ref", r)], None);
        }
    };
    let commit = vista.commit().map(corto);
    let mut v = vec![h(Estado::Ok).con("ref", r.clone())];
    let t = |e: Estado| Hallazgo::nuevo("estado", "tareas", e);
    v.push(match crate::situacion::calcular(&vista) {
        Ok(s) if s.ilegibles.is_empty() => t(Estado::Ok),
        Ok(s) => t(Estado::Falla)
            .motivo("tarea-ilegible")
            .con("ids", s.ilegibles.join(",")),
        Err(_) => t(Estado::Falla).motivo("estado-ilegible").con("ref", r),
    });
    // F3-13: el historico de la estimacion, sin `git log` (doctor solo lee
    // el estado; los descartes no dependen de los commits).
    if let Ok(leidas) = estado::tareas(&vista, &estado::Estado::rutas(&vista)) {
        let h = crate::estimacion::historico(&leidas, &crate::estimacion::Commits::vacios());
        v.push(
            Hallazgo::nuevo("estado", "historico", Estado::Ok)
                .con("usables", h.usables.to_string())
                .con("descartadas", h.descartadas().to_string()),
        );
    }
    (v, commit)
}

/// La carpeta de la rama de estado montada (`tareas/`): `ok` si no difiere de
/// su `HEAD` (los ficheros nuevos no cuentan), `aviso` con un arreglo no
/// destructivo si falta o cambio algo (TASK-229, criterio 1), `no-comprobado`
/// si `git status` falla. Un fallo aqui no tumba `doctor`.
pub(super) fn worktree(g: &Git, dir: &Path) -> Hallazgo {
    let h = |e: Estado| Hallazgo::nuevo("estado", "worktree", e);
    match estado::cambios_sin_guardar(g, dir) {
        Ok(None) => h(Estado::Ok),
        Ok(Some(s)) => h(Estado::Aviso)
            .motivo("cambios-sin-guardar")
            .con("borrados", s.borrados.len().to_string())
            .con("modificados", s.modificados.len().to_string())
            .arreglo(s.arreglo(Shell::del_proceso())),
        Err(i) => h(Estado::NoComprobado).motivo(match i.valor("motivo") {
            Some(m) => m.to_owned(),
            None => i.resultado.texto().to_owned(),
        }),
    }
}

/// Los lotes de `approve` de las ultimas 72 h en la rama de estado que lee
/// `board`, sin `fetch` (TASK-259, D7): `ok` sin ninguno, `aviso
/// motivo=aprobaciones-por-lote lotes=<id12>:<hechas>/<n>,...` con alguno,
/// `no-comprobado` si no se puede leer. Un fallo aqui no tumba `doctor`.
pub(super) fn lotes(g: &Git, dir: &Path) -> Hallazgo {
    let h = |e: Estado| Hallazgo::nuevo("estado", "lotes", e);
    let Some((principal, r)) = referencia(g, dir).filter(|(p, r)| existe_ref(g, p, r)) else {
        return h(Estado::NoComprobado).motivo("sin-rama-de-estado");
    };
    match crate::git::estado::lotes_recientes(g, &principal, &r) {
        Ok(v) if v.is_empty() => h(Estado::Ok),
        Ok(v) => {
            let claves: Vec<String> = v
                .iter()
                .map(crate::git::estado::LoteReciente::clave)
                .collect();
            h(Estado::Aviso)
                .motivo("aprobaciones-por-lote")
                .con("lotes", claves.join(","))
        }
        Err(i) => h(Estado::NoComprobado).motivo(match i.valor("motivo") {
            Some(m) => m.to_owned(),
            None => i.resultado.texto().to_owned(),
        }),
    }
}

/// Un hallazgo por accion del plan de `init` (sin los rulesets).
pub(super) fn instalacion(g: &Git, dir: &Path) -> Vec<Hallazgo> {
    let sin_token = || -> Box<dyn Credenciales> { Box::new(CredencialesFijas::nuevas()) };
    let c = init::Contexto {
        dir,
        git: g,
        credenciales: &sin_token,
        shell: Shell::del_proceso(),
    };
    match init::plan(&c) {
        Ok(acciones) => acciones
            .iter()
            .filter(|a| a.clase != "ruleset")
            .map(|a| {
                let h = de_accion(a);
                if es_status_line_a_pegar(a) {
                    con_status_line_puesta(h, a)
                } else {
                    h
                }
            })
            .collect(),
        // Sin red (o denegada) el inventario no se puede hacer entero: no se
        // dice nada de la instalacion que no se haya leido.
        Err(i) => vec![
            Hallazgo::nuevo("instalacion", "plan", Estado::NoComprobado).motivo(
                match i.valor("motivo") {
                    Some(m) => m.to_owned(),
                    None => i.resultado.texto().to_owned(),
                },
            ),
        ],
    }
}

/// Los ajustes de proyecto donde puede estar la status line, de mas a menos
/// general (los mismos que `init` propone y Claude Code lee).
const AJUSTES_STATUS_LINE: [&str; 2] = ["settings.json", "settings.local.json"];

/// La accion `status-line` que `init` deja en `pegar-a-mano` (no mira ficheros).
fn es_status_line_a_pegar(a: &Accion) -> bool {
    a.clase == "status-line"
        && matches!(a.decision, Decision::Pendiente)
        && a.motivo.as_deref() == Some("pegar-a-mano")
}

/// Reevalua `pegar-a-mano` mirando los ajustes de la carpeta `.claude` del
/// proyecto: `ok` con la ruta del fichero si ya esta la de tc2, el hallazgo
/// intacto si no, `no-comprobado` con el motivo si un ajuste no se entiende.
/// Nunca falla (TASK-239).
fn con_status_line_puesta(h: Hallazgo, a: &Accion) -> Hallazgo {
    let Some(carpeta) = Path::new(&a.ruta).parent() else {
        return h;
    };
    match status_line_puesta(carpeta) {
        Ok(Some(ruta)) => Hallazgo::nuevo("instalacion", a.clase, Estado::Ok).con("ruta", ruta),
        Ok(None) => h,
        Err((motivo, ruta)) => Hallazgo::nuevo("instalacion", a.clase, Estado::NoComprobado)
            .motivo(motivo)
            .con("ruta", ruta),
    }
}

/// La ruta del ajuste de `carpeta_claude` de donde sale la `statusLine`
/// efectiva si es la de tc2 ([`distribucion::STATUS_LINE`], igual que
/// `desinstalar`). Como en el inventario, gana el ultimo ajuste que la define
/// (`settings.local.json` sobre `settings.json`): `Ok(None)` si la efectiva es
/// otra o no hay. Un ajuste que no se entiende (`no-se-lee`, `json-invalido`,
/// `ajustes-ajenos` si no es un objeto) deja la efectiva sin saber, salvo que
/// otro posterior la defina: entonces `Err((motivo, ruta))`. No mira `~/.claude`.
fn status_line_puesta(carpeta_claude: &Path) -> Result<Option<String>, (&'static str, String)> {
    let mut efectiva = None;
    let mut error = None;
    for nombre in AJUSTES_STATUS_LINE {
        let p = carpeta_claude.join(nombre);
        match crate::inventario::leer_json(&p) {
            Ok(None) => {}
            Ok(Some(v)) if !v.is_object() => {
                error = Some(("ajustes-ajenos", crate::plan_dato::t(&p)));
            }
            Ok(Some(v)) => {
                if let Some(sl) = crate::inventario::status_line_de(&v, &p) {
                    efectiva = Some(sl);
                    error = None;
                }
            }
            Err(m) => error = Some((m, crate::plan_dato::t(&p))),
        }
    }
    if let Some(e) = error {
        return Err(e);
    }
    Ok(efectiva
        .filter(|sl| sl.command.trim() == distribucion::STATUS_LINE)
        .map(|sl| sl.ruta))
}
/// El hallazgo de una accion del plan de `init` (funcion pura).
pub fn de_accion(a: &Accion) -> Hallazgo {
    let h = |e: Estado| Hallazgo::nuevo("instalacion", a.clase, e).con("ruta", a.ruta.clone());
    let motivo = a.motivo.clone().unwrap_or_default();
    match a.decision {
        Decision::Existe => h(Estado::Ok),
        Decision::Crea => h(Estado::Aviso).motivo("falta").arreglo(ARREGLO_INIT),
        // Sin token `init` no lee la persona: lo que falta lo crea `init`.
        Decision::Pendiente if motivo == "sin-token" => {
            h(Estado::Aviso).motivo("falta").arreglo(ARREGLO_INIT)
        }
        Decision::Pendiente => h(Estado::Aviso).motivo(motivo),
        // Con el arbol limpio, un commit no arregla nada: primero `tc2 init`
        // cambia los ficheros y despues `init` pide el commit (TASK-228).
        Decision::Persona if motivo == "cambia-al-iniciar" => {
            h(Estado::Aviso).motivo(motivo).arreglo(ARREGLO_INIT)
        }
        Decision::Persona => {
            let x = h(Estado::Aviso).motivo(motivo);
            match &a.orden {
                Some(o) => x.arreglo(o.clone()),
                None => x,
            }
        }
        Decision::Rechaza => {
            let x = h(Estado::Falla).motivo(motivo);
            match &a.orden {
                Some(o) => x.arreglo(o.clone()),
                None => x,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::prueba::carpeta;

    type R = std::io::Result<()>;

    /// El hallazgo de la accion `status-line` de `init` con `.claude` en `d`,
    /// tras reevaluarlo con los ajustes escritos (`(nombre, texto)`).
    fn status_line(nombre: &str, ajustes: &[(&str, &str)]) -> std::io::Result<String> {
        let d = carpeta(nombre)?;
        let claude = d.join(".claude");
        std::fs::create_dir_all(&claude)?;
        for (n, t) in ajustes {
            std::fs::write(claude.join(n), t)?;
        }
        let a = Accion::nueva(
            crate::plan_dato::t(&claude.join("settings.local.json")),
            "status-line",
            "taskcodetwo",
            Decision::Pendiente,
        )
        .motivo("pegar-a-mano")
        .orden(distribucion::STATUS_LINE);
        assert!(es_status_line_a_pegar(&a));
        let linea = con_status_line_puesta(de_accion(&a), &a).linea();
        // La ruta lleva la carpeta temporal: se compara sin ella.
        Ok(linea.replace(&crate::plan_dato::t(&claude), "<claude>"))
    }

    const TC2: &str = r#"{"statusLine":{"type":"command","command":"  tc2 estado --stdin \n"}}"#;

    /// Criterio 1: la de tc2 en `settings.json` (con espacios alrededor) da `ok`.
    #[test]
    fn la_de_tc2_en_settings_json_da_ok() -> R {
        let l = status_line("doctor-239-json", &[("settings.json", TC2)])?;
        assert!(
            l.starts_with("instalacion status-line ok ruta=")
                && l.contains("settings.json")
                && !l.contains("local"),
            "{l}"
        );
        Ok(())
    }

    /// Criterio 1: la de tc2 en `settings.local.json` da `ok` con su ruta.
    #[test]
    fn la_de_tc2_en_settings_local_da_ok() -> R {
        let l = status_line("doctor-239-local", &[("settings.local.json", TC2)])?;
        assert!(
            l.starts_with("instalacion status-line ok ruta=") && l.contains("settings.local.json"),
            "{l}"
        );
        Ok(())
    }

    /// Criterio 1: sin ficheros sigue el texto exacto de siempre.
    #[test]
    fn sin_ajustes_sigue_el_pegar_a_mano_exacto() -> R {
        let l = status_line("doctor-239-sin", &[])?;
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(
            l,
            format!(
                "instalacion status-line aviso motivo=pegar-a-mano ruta=<claude>{sep}settings.local.json"
            )
        );
        Ok(())
    }

    /// Criterio 1: la `statusLine` de otra orden (la 0.16) no cuenta.
    #[test]
    fn la_de_taskctl_sigue_pidiendo_pegar() -> R {
        let otra = r#"{"statusLine":{"type":"command","command":"taskctl status-line"}}"#;
        let l = status_line("doctor-239-taskctl", &[("settings.json", otra)])?;
        assert!(
            l.starts_with("instalacion status-line aviso motivo=pegar-a-mano "),
            "{l}"
        );
        Ok(())
    }

    /// Criterio 2: un JSON roto da `no-comprobado motivo=json-invalido`.
    #[test]
    fn json_roto_da_no_comprobado() -> R {
        let l = status_line("doctor-239-roto", &[("settings.json", "{no es json")])?;
        assert!(
            l.starts_with("instalacion status-line no-comprobado motivo=json-invalido ruta="),
            "{l}"
        );
        Ok(())
    }

    /// Criterio 2: JSON valido que no es un objeto da `ajustes-ajenos`.
    #[test]
    fn raiz_que_no_es_objeto_da_ajustes_ajenos() -> R {
        let l = status_line("doctor-239-ajeno", &[("settings.local.json", "[1]")])?;
        assert!(
            l.starts_with("instalacion status-line no-comprobado motivo=ajustes-ajenos ruta="),
            "{l}"
        );
        Ok(())
    }

    /// Un ajuste ilegible (aqui, una carpeta con su nombre) da `no-se-lee`.
    #[test]
    fn ajuste_que_no_se_lee_da_no_se_lee() -> R {
        let d = carpeta("doctor-239-no-se-lee")?;
        std::fs::create_dir_all(d.join("settings.json"))?;
        let motivo = status_line_puesta(&d).err().map(|e| e.0);
        assert_eq!(motivo, Some("no-se-lee"));
        Ok(())
    }

    /// Lo que ya esta en uno vale aunque el otro este roto: nunca un `ok` falso
    /// ni un `no-comprobado` si la de tc2 esta a la vista.
    #[test]
    fn la_de_tc2_vale_aunque_el_otro_ajuste_este_roto() -> R {
        let l = status_line(
            "doctor-239-mixto",
            &[("settings.json", "{roto"), ("settings.local.json", TC2)],
        )?;
        assert!(l.starts_with("instalacion status-line ok "), "{l}");
        Ok(())
    }

    const TASKCTL: &str = r#"{"statusLine":{"type":"command","command":"taskctl status-line"}}"#;

    /// H1 de la ronda 1: `settings.local.json` gana a `settings.json`; con tc2
    /// en el segundo y otra orden en el primero la efectiva no es la de tc2.
    #[test]
    fn el_local_con_otra_orden_gana_a_la_de_tc2() -> R {
        let l = status_line(
            "doctor-239-precedencia",
            &[("settings.json", TC2), ("settings.local.json", TASKCTL)],
        )?;
        assert!(
            l.starts_with("instalacion status-line aviso motivo=pegar-a-mano "),
            "{l}"
        );
        Ok(())
    }

    /// Al reves, la de tc2 en el local gana a otra orden en `settings.json`.
    #[test]
    fn el_local_con_tc2_gana_a_otra_orden() -> R {
        let l = status_line(
            "doctor-239-precedencia-inversa",
            &[("settings.json", TASKCTL), ("settings.local.json", TC2)],
        )?;
        assert!(
            l.starts_with("instalacion status-line ok ruta=") && l.contains("settings.local.json"),
            "{l}"
        );
        Ok(())
    }

    /// H1: con el local roto no se sabe cual es la efectiva, aunque
    /// `settings.json` traiga la de tc2: `no-comprobado`, nunca `ok`.
    #[test]
    fn local_roto_con_tc2_en_settings_json_da_no_comprobado() -> R {
        let l = status_line(
            "doctor-239-local-roto",
            &[("settings.json", TC2), ("settings.local.json", "{roto")],
        )?;
        assert!(
            l.starts_with("instalacion status-line no-comprobado motivo=json-invalido ruta="),
            "{l}"
        );
        Ok(())
    }

    /// Un local valido que no define `statusLine` deja la de `settings.json`.
    #[test]
    fn local_sin_status_line_deja_la_de_settings_json() -> R {
        let l = status_line(
            "doctor-239-local-vacio",
            &[("settings.json", TC2), ("settings.local.json", "{}")],
        )?;
        assert!(
            l.starts_with("instalacion status-line ok ") && l.contains("settings.json"),
            "{l}"
        );
        Ok(())
    }
}
