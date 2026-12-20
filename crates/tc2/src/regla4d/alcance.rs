//! Desviacion y diluvio (TASK-176, parte 4 de TASK-170): avisos de `review`
//! que nunca rechazan.
//!
//! - Desviacion: los ficheros del diff que el `plan-final.md` aprobado no
//!   cita ([`rutas_del_plan`], [`desviadas`]).
//! - Diluvio: las lineas cambiadas por encima de 10 por minuto de la
//!   `Duracion estimada` del plan, o de 600 si no la trae ([`diluvio`];
//!   umbral de Carlos, 2026-12-09, medido en las 9 tareas anteriores).

/// Lineas por minuto estimado a partir de las que hay diluvio.
pub const LINEAS_POR_MINUTO: u64 = 10;
/// El umbral de un plan sin `Duracion estimada`.
pub const UMBRAL_SIN_DURACION: u64 = 600;

/// Lo que nunca cuenta como desviacion: estado de tareas, tests y ficheros
/// que se generan o que toca el cierre.
fn fuera_de_alcance(ruta: &str) -> bool {
    ruta.starts_with("tareas/")
        || ruta.starts_with("tests/")
        || ruta.contains("/tests/")
        || matches!(
            ruta,
            "CHANGELOG.md" | "Cargo.lock" | "docs/referencia.md" | "docs/referencia.en.md"
        )
}

/// Lo que no cuenta para el diluvio: lo de [`fuera_de_alcance`] y toda la
/// documentacion.
fn fuera_del_diluvio(ruta: &str) -> bool {
    fuera_de_alcance(ruta) || ruta.starts_with("docs/")
}

/// Los textos entre comillas invertidas de `plan` que parecen una ruta
/// (llevan `/`, una extension que no es solo de cifras o son un fichero
/// oculto como `.gitignore`, sin espacios, ni `*` ni `\`), sin el `:linea` ni
/// el `#ancla` del final.
pub fn rutas_del_plan(plan: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for (i, trozo) in plan.split('`').enumerate() {
        if i % 2 == 0
            || trozo.is_empty()
            || trozo.contains(|c: char| c.is_whitespace() || c == '*' || c == '\\')
        {
            continue;
        }
        let ruta = trozo
            .split([':', '#'])
            .next()
            .unwrap_or(trozo)
            .trim_start_matches("./");
        let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
        let extension = nombre.rsplit_once('.').is_some_and(|(a, e)| {
            !a.is_empty()
                && e.chars().any(|c| c.is_ascii_alphabetic())
                && e.chars().all(|c| c.is_ascii_alphanumeric())
        });
        // Un fichero oculto sin carpeta (`.gitignore`, `.editorconfig`):
        // empieza por `.` y el resto es un nombre (letras, cifras, `-`, `_`).
        let oculto = nombre.strip_prefix('.').is_some_and(|resto| {
            resto.chars().any(|c| c.is_ascii_alphabetic())
                && resto
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        });
        if !ruta.is_empty()
            && (ruta.contains('/') || extension || oculto)
            && !v.iter().any(|r| r == ruta)
        {
            v.push(ruta.to_owned());
        }
    }
    v
}

/// Si `ruta` (del diff, desde la raiz) es la `citada` o esta dentro: igual,
/// acabada en `/<citada>`, o dentro de la carpeta `citada`, con `/` final o
/// sin el (`crates/tc2/src`, como la citan los planes: H1 de la ronda 1).
fn casa(ruta: &str, citada: &str) -> bool {
    let carpeta = citada.strip_suffix('/').unwrap_or(citada);
    ruta == citada
        || ruta.ends_with(&format!("/{citada}"))
        || ruta.starts_with(&format!("{carpeta}/"))
        || ruta.contains(&format!("/{carpeta}/"))
}

/// Las rutas de `diff` que no casan con ninguna de `citadas`, sin las que
/// nunca cuentan (tareas, tests, generados).
pub fn desviadas(diff: &[String], citadas: &[String]) -> Vec<String> {
    diff.iter()
        .filter(|r| !fuera_de_alcance(r) && !citadas.iter().any(|c| casa(r, c)))
        .cloned()
        .collect()
}

/// Los minutos de la linea `Duracion estimada: N min` de `plan`.
pub fn duracion_estimada(plan: &str) -> Option<u64> {
    plan.lines().find_map(|l| {
        let resto = l.trim().strip_prefix("Duracion estimada:")?;
        resto
            .split_whitespace()
            .next()?
            .parse()
            .ok()
            .filter(|m| *m > 0)
    })
}

/// `(lineas, umbral)` si las lineas cambiadas de `numstat` (`(ruta,
/// anadidas, borradas)`), sin las que no cuentan, pasan del umbral de
/// `minutos` (o de [`UMBRAL_SIN_DURACION`] sin duracion).
pub fn diluvio(numstat: &[(String, u64, u64)], minutos: Option<u64>) -> Option<(u64, u64)> {
    let lineas: u64 = numstat
        .iter()
        .filter(|(r, _, _)| !fuera_del_diluvio(r))
        .map(|(_, mas, menos)| mas + menos)
        .sum();
    let umbral = minutos.map_or(UMBRAL_SIN_DURACION, |m| m.saturating_mul(LINEAS_POR_MINUTO));
    (lineas > umbral).then_some((lineas, umbral))
}

/// Como mucho tantas rutas desviadas salen una a una en los avisos.
pub const DESVIADAS_EN_AVISO: usize = 5;

/// Los avisos de `review` para el `plan` aprobado y los `criterios` de
/// aceptacion de la tarea (sus rutas citadas cuentan como las del plan, con
/// la misma regla), las rutas del diff y su numstat (`None` si no se leyo):
/// `desviacion:<ruta>` (como mucho [`DESVIADAS_EN_AVISO`], y
/// `desviacion-mas:<n>` con el resto) o `plan-sin-rutas`, y
/// `diluvio:<lineas>/<umbral>` o `numstat-no-leido`.
pub fn avisos(
    (plan, criterios): (&str, &str),
    diff: &[String],
    numstat: Option<&[(String, u64, u64)]>,
) -> Vec<String> {
    let mut v = Vec::new();
    let mut citadas = rutas_del_plan(plan);
    for r in rutas_del_plan(criterios) {
        if !citadas.contains(&r) {
            citadas.push(r);
        }
    }
    if citadas.is_empty() {
        v.push("plan-sin-rutas".to_owned());
    } else {
        let fuera = desviadas(diff, &citadas);
        v.extend(
            fuera
                .iter()
                .take(DESVIADAS_EN_AVISO)
                .map(|r| format!("desviacion:{r}")),
        );
        if fuera.len() > DESVIADAS_EN_AVISO {
            v.push(format!(
                "desviacion-mas:{}",
                fuera.len() - DESVIADAS_EN_AVISO
            ));
        }
    }
    match numstat {
        Some(n) => {
            if let Some((lineas, umbral)) = diluvio(n, duracion_estimada(plan)) {
                v.push(format!("diluvio:{lineas}/{umbral}"));
            }
        }
        None => v.push("numstat-no-leido".to_owned()),
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::prueba::cadenas as s;

    #[test]
    fn rutas_del_plan_quita_linea_y_descarta_lo_que_no_es_ruta() {
        let plan = "Toca `crates/tc2/src/git/diff.rs:128-146`, `revision/mod.rs` y \
                    `lib.rs`; la carpeta `crates/tc2/src/regla4d/`. No son rutas: \
                    `tc2 review`, `plan_aprobado`, `1.5`, `v1.2`, `src/*.rs`, \
                    `crates\\tc2\\x.rs` y `-v`. Repetida: `lib.rs`. Con ancla: \
                    `docs/guia.md#uso`. Oculta, sin carpeta: `.gitignore`.";
        assert_eq!(
            rutas_del_plan(plan),
            s(&[
                "crates/tc2/src/git/diff.rs",
                "revision/mod.rs",
                "lib.rs",
                "crates/tc2/src/regla4d/",
                "docs/guia.md",
                ".gitignore",
            ])
        );
    }

    /// TASK-234, friccion 7: un fichero oculto sin carpeta citado en el plan
    /// no da `desviacion:`; uno no citado ni en el plan ni en los criterios,
    /// si; y una ruta citada solo en los criterios tampoco.
    #[test]
    fn oculto_y_criterios_cuentan_como_citados() {
        let diff = s(&[".gitignore", "src/a.rs", "src/b.rs"]);
        let plan = "Toca `.gitignore` y `src/a.rs`.";
        assert_eq!(
            avisos((plan, ""), &diff, Some(&[])),
            s(&["desviacion:src/b.rs"])
        );
        // `src/b.rs` solo se cita en los criterios: tampoco se desvia.
        let criterios = "- [ ] `src/b.rs` hace lo suyo\n";
        assert!(avisos((plan, criterios), &diff, Some(&[])).is_empty());
        // Nada citado: ninguna ruta del plan ni de los criterios.
        assert_eq!(
            avisos(("sin rutas", "- [ ] algo"), &diff, Some(&[])),
            s(&["plan-sin-rutas"])
        );
    }

    /// H1 de la ronda 1: los planes citan carpetas sin `/` final.
    #[test]
    fn carpeta_citada_sin_barra_final() {
        let diff = s(&[
            "crates/tc2/src/regla4d/alcance.rs",
            "xtask/src/regla4d/x.rs",
        ]);
        assert!(desviadas(&diff, &s(&["regla4d"])).is_empty());
        assert_eq!(
            desviadas(&diff, &s(&["crates/tc2/src/regla4d"])),
            s(&["xtask/src/regla4d/x.rs"])
        );
        // Sin casar por prefijo suelto: `src/regla` no es la carpeta `regla4d`.
        // La ruta empieza por la cita, pero no por la carpeta `src/regla/`.
        let suelta = s(&["src/regla4d/alcance.rs"]);
        assert_eq!(desviadas(&suelta, &s(&["src/regla"])), suelta);
    }

    #[test]
    fn desviadas_por_sufijo_carpeta_y_excluidas() {
        let citadas = s(&["revision/mod.rs", "crates/tc2/src/regla4d/", "lib.rs"]);
        let diff = s(&[
            "crates/tc2/src/revision/mod.rs",
            "crates/tc2/src/regla4d/alcance.rs",
            "crates/tc2/src/lib.rs",
            "crates/tc2/src/otro/mod.rs",
            "crates/tc2/src/mirevision/mod.rs.bak",
            "xtask/src/regla4d/x.rs",
            "tareas/02-en-curso/TASK-176/tarea.md",
            "crates/tc2/tests/revision.rs",
            "tests/raiz.rs",
            "CHANGELOG.md",
            "Cargo.lock",
            "docs/referencia.md",
            "docs/referencia.en.md",
            "docs/guia.md",
        ]);
        assert_eq!(
            desviadas(&diff, &citadas),
            s(&[
                "crates/tc2/src/otro/mod.rs",
                "crates/tc2/src/mirevision/mod.rs.bak",
                // La carpeta citada con su ruta entera no casa en otro sitio.
                "xtask/src/regla4d/x.rs",
                "docs/guia.md",
            ])
        );
        // Una carpeta citada sin prefijo casa donde este.
        assert!(desviadas(&s(&["xtask/src/regla4d/x.rs"]), &s(&["regla4d/"])).is_empty());
        // Sin casar por prefijo suelto: `mod.rs` no casa con `xmod.rs`.
        assert_eq!(
            desviadas(&s(&["a/xmod.rs"]), &s(&["mod.rs"])),
            s(&["a/xmod.rs"])
        );
    }

    #[test]
    fn diluvio_por_duracion_y_por_defecto() {
        let n = |v: &[(&str, u64, u64)]| -> Vec<(String, u64, u64)> {
            v.iter()
                .map(|(r, a, b)| ((*r).to_owned(), *a, *b))
                .collect()
        };
        let codigo = n(&[
            ("src/a.rs", 300, 1),
            ("tareas/x.md", 900, 0),
            ("src/tests/t.rs", 900, 0),
            ("docs/g.md", 900, 0),
            ("Cargo.lock", 900, 0),
        ]);
        // 30 min: umbral 300; 301 lineas de codigo lo pasan, el resto no cuenta.
        assert_eq!(diluvio(&codigo, Some(30)), Some((301, 300)));
        // Justo en el umbral no avisa.
        assert_eq!(diluvio(&n(&[("src/a.rs", 300, 0)]), Some(30)), None);
        // Sin duracion, 600.
        assert_eq!(diluvio(&codigo, None), None);
        assert_eq!(diluvio(&n(&[("src/a.rs", 601, 0)]), None), Some((601, 600)));
        assert_eq!(
            duracion_estimada("x\nDuracion estimada: 75 min (de la rama...)\n"),
            Some(75)
        );
        assert_eq!(duracion_estimada("Duracion estimada:  min (senales)"), None);
        assert_eq!(duracion_estimada("Duracion estimada: 0 min"), None);
        // Una duracion enorme no desborda el umbral.
        assert_eq!(diluvio(&n(&[("src/a.rs", 1, 0)]), Some(u64::MAX)), None);
    }

    #[test]
    fn avisos_de_review() {
        let plan = "Duracion estimada: 10 min\n\nToca `src/a.rs`.\n";
        let diff = s(&[
            "src/a.rs", "b1.rs", "b2.rs", "b3.rs", "b4.rs", "b5.rs", "b6.rs", "b7.rs",
        ]);
        let n = vec![("src/a.rs".to_owned(), 150, 0)];
        assert_eq!(
            avisos((plan, ""), &diff, Some(&n)),
            s(&[
                "desviacion:b1.rs",
                "desviacion:b2.rs",
                "desviacion:b3.rs",
                "desviacion:b4.rs",
                "desviacion:b5.rs",
                "desviacion-mas:2",
                "diluvio:150/100",
            ])
        );
        assert_eq!(
            avisos(("sin rutas", ""), &s(&["src/a.rs"]), None),
            s(&["plan-sin-rutas", "numstat-no-leido"])
        );
        assert!(avisos((plan, ""), &s(&["src/a.rs"]), Some(&[])).is_empty());
    }
}
