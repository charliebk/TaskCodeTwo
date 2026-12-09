//! Informe del lote (TASK-087e; ADR F1-16, apartado I): el texto que va
//! como cuerpo del PR final y que imprime `tc2 lote --informe`.
//!
//! Puro: sale del diario, de lo que no entro en el plan (`fuera`) y de las
//! filas de metricas de las tareas (rondas, tokens, hallazgos por severidad
//! y `## Duracion`), sin E/S y sin reloj:
//! el mismo diario con las mismas filas da el mismo texto, en cualquier
//! orden de las filas. En español fijo (D-e3), como el cuerpo del PR de
//! antes.
//!
//! Secciones: cabecera con los recuentos; terminadas (las `integrada` con
//! PR); apartadas, cada una con sus dependientes (las `apartada` con
//! `depende-de-apartada` que la siguen: la cascada se anota en una sola
//! transaccion, justo detras); las que no entraron; paradas; reanudaciones
//! (`reanudado` y las ampliaciones de presupuesto); reconciliadas
//! (`integrada` con `motivo: reconciliada`); totales (tokens de las tareas
//! del manifiesto, tiempo de `lanzado` al ultimo evento y error medio de la
//! estimacion de las integradas con `## Duracion`, F8-7); y lo que el
//! diario aun no registra, como «no disponible» (D4 de TASK-087). La parada
//! `presupuesto-de-lote` no sale: no se anota (D-d5 de TASK-087d).

use std::collections::BTreeSet;

use super::diario::{self, Diario, Evento};
use crate::contrato::corto;
use crate::metricas::Fila;
use crate::metricas::agregado::calibracion_de;
use crate::tarea::PREFIJO_LOTE;

/// Una seccion sin filas.
const NINGUNA: &str = "ninguna\n";

/// Una celda sin dato.
const SIN_DATO: &str = "-";

/// Lo que el diario aun no registra, con quien lo traera.
const NO_DISPONIBLE: &str = "- Contra develop: no disponible (F2-6).\n\
- Interferencias: no disponible.\n\
- Commits ajenos aceptados (`ajeno-aceptado`): no disponible.\n";

/// El informe del lote de `diario`, con lo que no entro en el plan
/// (`fuera`, con su motivo) y las filas de metricas de sus tareas (`filas`;
/// las de otras tareas no cuentan).
pub fn informe(diario: &Diario, fuera: &[(String, &str)], filas: &[Fila]) -> String {
    let fila_de = |id: &str| filas.iter().find(|f| f.id == id);
    let rondas = |id: &str| cifra(fila_de(id).and_then(|f| f.rondas));
    let tokens = |id: &str| cifra(fila_de(id).and_then(Fila::tokens_total));
    // Estimado y real de la fila `total` de su `## Duracion` (F8-7).
    let total = |id: &str| {
        fila_de(id)
            .and_then(|f| f.duracion.as_ref())
            .and_then(|d| d.fila("total"))
            .map(|x| (x.estimado, x.real))
    };
    let estimado = |id: &str| cifra(total(id).map(|(e, _)| e));
    let real = |id: &str| cifra(total(id).map(|(_, r)| r));
    // CRITICO/IMPORTANTE/MENOR de sus informes de revision.
    let hallazgos = |id: &str| {
        cifra(
            fila_de(id)
                .and_then(|f| f.hallazgos.por_severidad)
                .map(|[c, i, m, _]| format!("{c}/{i}/{m}")),
        )
    };
    let de = |clase: &'static str| diario.eventos.iter().filter(move |e| e.evento == clase);
    let id = |e: &Evento| cifra(e.id.as_deref());
    let sha = |e: &Evento| {
        e.sha
            .as_deref()
            .map_or_else(|| SIN_DATO.to_owned(), |s| format!("`{}`", corto(s)))
    };
    let reconciliada = |e: &&Evento| e.motivo.as_deref() == Some(diario::RECONCILIADA);

    let apartadas = cascadas(diario);
    let integradas: BTreeSet<&str> = de(diario::INTEGRADA)
        .filter_map(|e| e.id.as_deref())
        .collect();
    let ids_apartadas: BTreeSet<&str> = apartadas
        .iter()
        .flat_map(|(raiz, _, deps)| std::iter::once(*raiz).chain(deps.iter().copied()))
        .collect();
    let pendientes = diario
        .tareas
        .iter()
        .filter(|t| !integradas.contains(t.as_str()) && !ids_apartadas.contains(t.as_str()))
        .count();
    let en_cascada: usize = apartadas.iter().map(|(_, _, deps)| deps.len()).sum();
    // Una integrada que el lote ya cerro (etapa `fin`, TASK-090c) el plan la
    // deja fuera como `cerrada`: entro, y no sale en «No entraron».
    let fuera: Vec<&(String, &str)> = fuera
        .iter()
        .filter(|(t, _)| !integradas.contains(t.as_str()))
        .collect();

    let mut s = format!("# Informe del lote `{}`\n\n", diario.nombre);
    s.push_str(&format!(
        "- Rama `{PREFIJO_LOTE}{}`, desde `develop` en `{}`.\n",
        diario.nombre,
        corto(&diario.desde)
    ));
    s.push_str(&format!(
        "- Tareas en el manifiesto: {}; integradas: {}; apartadas: {} ({en_cascada} en cascada); no entraron: {}; pendientes: {pendientes}.\n",
        diario.tareas.len(),
        integradas.len(),
        ids_apartadas.len(),
        fuera.len(),
    ));

    seccion(&mut s, "Terminadas");
    tabla(
        &mut s,
        &[
            "Tarea",
            "Rondas",
            "PR",
            "Head integrado",
            "Tokens",
            "Estimado (min)",
            "Real (min)",
            "Hallazgos (C/I/M)",
        ],
        de(diario::INTEGRADA)
            .filter(|e| !reconciliada(e))
            .filter_map(|e| {
                let pr = format!("#{}", e.pr?);
                let t = id(e);
                Some(vec![
                    t.clone(),
                    rondas(&t),
                    pr,
                    sha(e),
                    tokens(&t),
                    estimado(&t),
                    real(&t),
                    hallazgos(&t),
                ])
            })
            .collect(),
    );

    seccion(&mut s, "Apartadas");
    tabla(
        &mut s,
        &["Tarea", "Motivo", "Dependientes apartados"],
        apartadas
            .iter()
            .map(|(raiz, motivo, deps)| {
                let deps = if deps.is_empty() {
                    SIN_DATO.to_owned()
                } else {
                    deps.join(", ")
                };
                vec![(*raiz).to_owned(), (*motivo).to_owned(), deps]
            })
            .collect(),
    );

    seccion(&mut s, "No entraron");
    tabla(
        &mut s,
        &["Tarea", "Motivo"],
        fuera
            .iter()
            .map(|(t, m)| vec![t.clone(), (*m).to_owned()])
            .collect(),
    );

    seccion(&mut s, "Paradas");
    tabla(
        &mut s,
        &["Fecha", "Tarea", "Motivo"],
        de(diario::PARADA)
            .map(|e| vec![e.fecha.clone(), id(e), cifra(e.motivo.as_deref())])
            .collect(),
    );

    seccion(&mut s, "Reanudaciones");
    tabla(
        &mut s,
        &["Fecha", "Hecho"],
        diario
            .eventos
            .iter()
            .filter_map(|e| Some(vec![e.fecha.clone(), reanudacion(e)?]))
            .collect(),
    );

    seccion(&mut s, "Reconciliadas");
    tabla(
        &mut s,
        &["Tarea", "Rondas", "Head integrado", "Tokens"],
        de(diario::INTEGRADA)
            .filter(reconciliada)
            .map(|e| {
                let t = id(e);
                vec![t.clone(), rondas(&t), sha(e), tokens(&t)]
            })
            .collect(),
    );

    seccion(&mut s, "Totales");
    let registrados: Vec<u64> = diario
        .tareas
        .iter()
        .filter_map(|t| fila_de(t)?.tokens_total())
        .collect();
    s.push_str(&format!(
        "- Tokens: {} (las 3 fases del frontmatter; sin registrar en {} de {} tareas).\n",
        registrados.iter().fold(0_u64, |a, n| a.saturating_add(*n)),
        diario.tareas.len() - registrados.len(),
        diario.tareas.len(),
    ));
    s.push_str(&match minutos(diario) {
        Some(m) => format!(
            "- Tiempo: {m} min, del lanzamiento al ultimo evento del diario, sin descontar paradas.\n"
        ),
        None => "- Tiempo: no disponible (sin un `lanzado` legible en el diario).\n".to_owned(),
    });
    // Todas las integradas, reconciliadas incluidas (P5a de TASK-090c).
    let de_integradas: Vec<&Fila> = integradas.iter().filter_map(|t| fila_de(t)).collect();
    let error = calibracion_de(&de_integradas, "total");
    s.push_str(&match error.media {
        Some(m) => format!(
            "- Error medio de la estimacion: {} (relativo, |estimado - real| / real; {} de {} integradas con `## Duracion`).\n",
            format!("{m:.2}").replace('.', ","),
            error.n,
            integradas.len(),
        ),
        None => "- Error medio de la estimacion: no disponible (ninguna integrada con `## Duracion`).\n"
            .to_owned(),
    });

    seccion(&mut s, "No disponible");
    s.push_str(NO_DISPONIBLE);
    s
}

/// Las apartadas del diario sin repetir una tarea, en orden: `(tarea,
/// motivo, dependientes)`. Una `depende-de-apartada` es dependiente de la
/// apartada con otro motivo que la precede (la cascada se anota en una sola
/// transaccion, justo detras de ella); sin ninguna delante, va sola.
fn cascadas(diario: &Diario) -> Vec<(&str, &str, Vec<&str>)> {
    let mut v: Vec<(&str, &str, Vec<&str>)> = Vec::new();
    let mut vistas = BTreeSet::new();
    for (id, motivo) in diario.apartadas() {
        if !vistas.insert(id) {
            continue;
        }
        let dependiente = motivo == diario::DEPENDE_DE_APARTADA;
        match v.last_mut() {
            Some((_, m, deps)) if dependiente && *m != diario::DEPENDE_DE_APARTADA => {
                deps.push(id);
            }
            _ => v.push((id, motivo, Vec::new())),
        }
    }
    v
}

/// Lo que dice la fila de reanudaciones de `e`: `reanudado` o una
/// ampliacion de presupuesto con sus cifras; otro evento, ninguna.
fn reanudacion(e: &Evento) -> Option<String> {
    if e.evento == diario::REANUDADO {
        return Some(diario::REANUDADO.to_owned());
    }
    if e.evento != diario::PRESUPUESTO {
        return None;
    }
    let cifras: Vec<String> = [("tokens", e.tokens), ("minutos", e.minutos)]
        .into_iter()
        .filter_map(|(d, n)| Some(format!("{d} {}", n?)))
        .collect();
    Some(format!("presupuesto ampliado: {}", cifras.join(", ")))
}

/// Minutos de calendario del `lanzado` al ultimo evento del diario (no al
/// reloj: el informe es puro).
fn minutos(diario: &Diario) -> Option<i64> {
    let desde = diario.lanzado_en()?;
    let hasta = diario
        .eventos
        .iter()
        .filter_map(|e| crate::fecha::segundos_de(&e.fecha))
        .max()?;
    Some((hasta - desde).max(0) / 60)
}

/// El dato de una celda, o [`SIN_DATO`].
fn cifra<T: ToString>(n: Option<T>) -> String {
    n.map_or_else(|| SIN_DATO.to_owned(), |n| n.to_string())
}

/// El titulo de una seccion.
fn seccion(s: &mut String, titulo: &str) {
    s.push_str(&format!("\n## {titulo}\n\n"));
}

/// Una tabla Markdown con `cabecera` y `filas`; sin filas, [`NINGUNA`].
fn tabla(s: &mut String, cabecera: &[&str], filas: Vec<Vec<String>>) {
    if filas.is_empty() {
        s.push_str(NINGUNA);
        return;
    }
    s.push_str(&format!("| {} |\n", cabecera.join(" | ")));
    s.push_str(&format!("|{}\n", "---|".repeat(cabecera.len())));
    for f in filas {
        s.push_str(&format!("| {} |\n", f.join(" | ")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estimacion::duracion::{Duracion, FilaDuracion};
    use crate::lote::diario::{Lanzar, Presupuesto};

    const T0: u64 = 1_800_000_000;

    fn fila(id: &str, rondas: Option<u32>, tokens: [Option<u64>; 5]) -> Fila {
        let mut x = crate::metricas::fila::fila_vacia("", id, "en-curso", tokens);
        x.rondas = rondas;
        x
    }

    fn evento(clase: &str, s: u64, id: Option<&str>, motivo: Option<&str>) -> Evento {
        let mut e = Evento::nuevo(clase, T0 + s);
        e.id = id.map(str::to_owned);
        e.motivo = motivo.map(str::to_owned);
        e
    }

    fn integrada(s: u64, id: &str, sha: char, pr: Option<u64>) -> Evento {
        let mut e = evento(diario::INTEGRADA, s, Some(id), None);
        e.sha = Some(sha.to_string().repeat(40));
        e.pr = pr;
        if pr.is_none() {
            e.motivo = Some(diario::RECONCILIADA.to_owned());
        }
        e
    }

    /// Un lote de 6: 2 integradas, TASK-003 apartada con TASK-004 en
    /// cascada, TASK-005 parada, reanudada con mas presupuesto y
    /// reconciliada, y TASK-006 pendiente; TASK-009 no entro.
    fn lote() -> (Diario, Vec<(String, &'static str)>, Vec<Fila>) {
        let ids: Vec<String> = (1..=6).map(|n| format!("TASK-00{n}")).collect();
        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &ids, T0).diario;
        d.eventos.extend([
            evento(diario::EMPEZADA, 60, Some("TASK-001"), None),
            integrada(600, "TASK-001", 'b', Some(3)),
            evento(diario::EMPEZADA, 660, Some("TASK-002"), None),
            integrada(1200, "TASK-002", 'c', Some(5)),
            evento(diario::EMPEZADA, 1260, Some("TASK-003"), None),
            evento(
                diario::APARTADA,
                1800,
                Some("TASK-003"),
                Some("tope-con-bloqueantes"),
            ),
            evento(
                diario::APARTADA,
                1800,
                Some("TASK-004"),
                Some(diario::DEPENDE_DE_APARTADA),
            ),
            evento(diario::EMPEZADA, 1860, Some("TASK-005"), None),
            evento(
                diario::PARADA,
                2400,
                Some("TASK-005"),
                Some("integrar-en-lote"),
            ),
            evento(diario::REANUDADO, 3000, None, None),
            evento(diario::PRESUPUESTO, 3000, None, None).con_presupuesto(Presupuesto {
                tokens: Some(3000),
                minutos: None,
            }),
            integrada(3000, "TASK-005", 'd', None),
        ]);
        let fuera = vec![("TASK-009".to_owned(), "plan-sin-firmar")];
        let filas = vec![
            fila(
                "TASK-001",
                Some(2),
                [Some(100), Some(1000), Some(200), None, None],
            ),
            fila("TASK-002", Some(1), [None, Some(500), None, None, None]),
            fila("TASK-003", Some(3), [None, None, None, None, None]),
            fila("TASK-005", None, [None, Some(50), None, None, None]),
            // No es del lote: no cuenta.
            fila("TASK-009", Some(1), [Some(9999), None, None, None, None]),
        ];
        (d, fuera, filas)
    }

    /// El informe de [`lote`], linea a linea.
    const ESPERADO: &str = "# Informe del lote `noche`

- Rama `lote/noche`, desde `develop` en `aaaaaaaaaaaa`.
- Tareas en el manifiesto: 6; integradas: 3; apartadas: 2 (1 en cascada); no entraron: 1; pendientes: 1.

## Terminadas

| Tarea | Rondas | PR | Head integrado | Tokens | Estimado (min) | Real (min) | Hallazgos (C/I/M) |
|---|---|---|---|---|---|---|---|
| TASK-001 | 2 | #3 | `bbbbbbbbbbbb` | 1300 | - | - | - |
| TASK-002 | 1 | #5 | `cccccccccccc` | 500 | - | - | - |

## Apartadas

| Tarea | Motivo | Dependientes apartados |
|---|---|---|
| TASK-003 | tope-con-bloqueantes | TASK-004 |

## No entraron

| Tarea | Motivo |
|---|---|
| TASK-009 | plan-sin-firmar |

## Paradas

| Fecha | Tarea | Motivo |
|---|---|---|
| 2027-01-15T08:40:00Z | TASK-005 | integrar-en-lote |

## Reanudaciones

| Fecha | Hecho |
|---|---|
| 2027-01-15T08:50:00Z | reanudado |
| 2027-01-15T08:50:00Z | presupuesto ampliado: tokens 3000 |

## Reconciliadas

| Tarea | Rondas | Head integrado | Tokens |
|---|---|---|---|
| TASK-005 | - | `dddddddddddd` | 50 |

## Totales

- Tokens: 1850 (las 3 fases del frontmatter; sin registrar en 3 de 6 tareas).
- Tiempo: 50 min, del lanzamiento al ultimo evento del diario, sin descontar paradas.
- Error medio de la estimacion: no disponible (ninguna integrada con `## Duracion`).

## No disponible

- Contra develop: no disponible (F2-6).
- Interferencias: no disponible.
- Commits ajenos aceptados (`ajeno-aceptado`): no disponible.
";

    /// C1: cabecera con recuentos, terminadas con rondas, PR, sha y tokens,
    /// la apartada con su dependiente, lo que no entro, la parada, la
    /// reanudacion, la reconciliada y los totales (los tokens suman las 3
    /// fases de las tareas del lote; el tiempo va de `lanzado` al ultimo
    /// evento).
    #[test]
    fn secciones_y_cifras() {
        let (d, fuera, filas) = lote();
        let texto = informe(&d, &fuera, &filas);
        assert_eq!(texto, ESPERADO, "\n{texto}");
    }

    /// La seccion `titulo` de `texto`, sin su titulo.
    fn seccion_de<'t>(texto: &'t str, titulo: &str) -> &'t str {
        let inicio = format!("\n## {titulo}\n\n");
        texto
            .split_once(inicio.as_str())
            .map_or("", |(_, r)| r.split("\n## ").next().unwrap_or_default())
    }

    /// C1: una reconciliada (sin PR) no es una terminada; sin ninguna
    /// seccion con datos sale «ninguna», y lo que el diario aun no registra
    /// sale como «no disponible» con quien lo traera.
    #[test]
    fn reconciliada_y_no_disponible() {
        let ids = ["TASK-001".to_owned()];
        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &ids, T0).diario;
        d.eventos.push(integrada(120, "TASK-001", 'e', None));
        let texto = informe(&d, &[], &[]);
        assert_eq!(seccion_de(&texto, "Terminadas"), NINGUNA, "{texto}");
        assert!(
            seccion_de(&texto, "Reconciliadas").contains("| TASK-001 | - | `eeeeeeeeeeee` | - |"),
            "{texto}"
        );
        for s in ["Apartadas", "No entraron", "Paradas", "Reanudaciones"] {
            assert_eq!(seccion_de(&texto, s), NINGUNA, "{s}: {texto}");
        }
        assert!(
            texto.contains(
                "integradas: 1; apartadas: 0 (0 en cascada); no entraron: 0; pendientes: 0."
            ),
            "{texto}"
        );
        assert!(
            texto.contains("- Tokens: 0 (las 3 fases del frontmatter; sin registrar en 1 de 1 tareas).\n- Tiempo: 2 min,"),
            "{texto}"
        );
        assert_eq!(seccion_de(&texto, "No disponible"), NO_DISPONIBLE);
    }

    /// Lo de una fila de `## Duracion` (solo cuentan `fase`, los minutos y
    /// el relativo).
    fn fase(fase: &str, estimado: u64, real: u64, relativo: f64) -> FilaDuracion {
        FilaDuracion {
            fase: fase.to_owned(),
            estimado,
            real,
            error: estimado.abs_diff(real),
            relativo,
            razon: 0.0,
        }
    }

    /// Un lote de 5 para F8-7: TASK-001, TASK-002 y TASK-004 integradas con
    /// PR, TASK-005 reconciliada y TASK-003 pendiente. `## Duracion`:
    /// TASK-001 100/80 (0,25); TASK-002 60/120 (0,5) con un `agente` de
    /// 9,0; TASK-005 1,0; TASK-004 solo con `motivo`. Hallazgos: TASK-001
    /// 1/2/3 (y 0 sin severidad), TASK-002 sin dato.
    fn lote_medido() -> (Diario, Vec<Fila>) {
        let ids: Vec<String> = (1..=5).map(|n| format!("TASK-00{n}")).collect();
        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &ids, T0).diario;
        d.eventos.extend([
            integrada(600, "TASK-001", 'b', Some(3)),
            integrada(1200, "TASK-002", 'c', Some(5)),
            integrada(1800, "TASK-004", 'e', Some(7)),
            integrada(2400, "TASK-005", 'd', None),
        ]);
        let con = |id: &str, filas: Vec<FilaDuracion>, motivo: Option<&str>| {
            let mut f = fila(id, Some(1), [None; 5]);
            f.duracion = Some(Duracion {
                filas,
                motivo: motivo.map(str::to_owned),
                sin_log: false,
            });
            f
        };
        let mut uno = con("TASK-001", vec![fase("total", 100, 80, 0.25)], None);
        uno.hallazgos.por_severidad = Some([1, 2, 3, 0]);
        let filas = vec![
            uno,
            con(
                "TASK-002",
                vec![fase("total", 60, 120, 0.5), fase("agente", 10, 1, 9.0)],
                None,
            ),
            con("TASK-004", Vec::new(), Some("sin-cifras")),
            con("TASK-005", vec![fase("total", 40, 20, 1.0)], None),
        ];
        (d, filas)
    }

    /// C1 de TASK-090c: los hallazgos de cada terminada salen de sus
    /// informes como C/I/M, en ese orden; sin dato, `-` (no `0/0/0`); y ya
    /// no figuran como «no disponible». Una integrada ya cerrada (que el
    /// plan deja fuera como `cerrada`) no sale en «No entraron»; las demas
    /// de fuera, si.
    #[test]
    fn terminadas_con_hallazgos_por_tarea() {
        let (d, filas) = lote_medido();
        let fuera = vec![
            ("TASK-001".to_owned(), "cerrada"),
            ("TASK-009".to_owned(), "plan-sin-firmar"),
        ];
        let texto = informe(&d, &fuera, &filas);
        assert_eq!(
            seccion_de(&texto, "No entraron"),
            "| Tarea | Motivo |
|---|---|
| TASK-009 | plan-sin-firmar |
",
            "{texto}"
        );
        assert!(
            texto.contains("; no entraron: 1; pendientes: 1."),
            "{texto}"
        );
        let terminadas = seccion_de(&texto, "Terminadas");
        assert!(
            terminadas.contains("| TASK-001 | 1 | #3 | `bbbbbbbbbbbb` | - | 100 | 80 | 1/2/3 |"),
            "{texto}"
        );
        assert!(
            terminadas.contains("| TASK-002 | 1 | #5 | `cccccccccccc` | - | 60 | 120 | - |"),
            "{texto}"
        );
        assert!(!texto.contains("Hallazgos sin corregir"), "{texto}");
    }

    /// C2 de TASK-090c: estimado y real de la fila `total` de cada terminada
    /// (`-` si su `## Duracion` no trae cifras), y el error medio del lote
    /// con todas las integradas, la reconciliada incluida: (0,25 + 0,5 +
    /// 1,0) / 3 = 0,58 en 3 de 4 (TASK-004 no tiene cifras); la fila
    /// `agente` no entra.
    #[test]
    fn terminadas_con_estimado_real_y_error_medio() {
        let (d, filas) = lote_medido();
        let texto = informe(&d, &[], &filas);
        assert!(
            seccion_de(&texto, "Terminadas")
                .contains("| TASK-004 | 1 | #7 | `eeeeeeeeeeee` | - | - | - | - |"),
            "{texto}"
        );
        assert!(
            seccion_de(&texto, "Totales").contains(
                "- Error medio de la estimacion: 0,58 (relativo, |estimado - real| / real; 3 de 4 integradas con `## Duracion`).\n"
            ),
            "{texto}"
        );
    }

    /// C2 de TASK-090c: sin ninguna `## Duracion` con cifras, el error medio
    /// es «no disponible», nunca 0.
    #[test]
    fn error_medio_sin_duracion_es_no_disponible() {
        let (d, mut filas) = lote_medido();
        for f in &mut filas {
            f.duracion = None;
        }
        let texto = informe(&d, &[], &filas);
        let totales = seccion_de(&texto, "Totales");
        assert!(
            totales.contains(
                "- Error medio de la estimacion: no disponible (ninguna integrada con `## Duracion`).\n"
            ),
            "{texto}"
        );
        assert!(!totales.contains("estimacion: 0"), "{texto}");
    }

    /// C3: dos llamadas con lo mismo dan el mismo texto; con las filas en
    /// otro orden, tambien; y con el diario escrito y vuelto a leer. El
    /// tiempo sale del diario, no del reloj.
    #[test]
    fn puro_e_idempotente() -> Result<(), String> {
        let (d, fuera, mut filas) = lote();
        let primero = informe(&d, &fuera, &filas);
        assert_eq!(informe(&d, &fuera, &filas), primero);
        filas.reverse();
        assert_eq!(informe(&d, &fuera, &filas), primero);
        let releido = Diario::de_texto(&d.texto()).ok_or("diario ilegible")?;
        assert_eq!(informe(&releido, &fuera, &filas), primero);
        assert!(primero.contains("\n- Tiempo: 50 min,"), "{primero}");
        Ok(())
    }
}
