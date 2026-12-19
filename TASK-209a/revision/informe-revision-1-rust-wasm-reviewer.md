# Informe de revision — TASK-209a (ronda 1)

- Commit revisado: 1d8627340f3f98fa097b1d9f9a75ca41d81ca9e7
- Revisor: rust-wasm-reviewer (agente independiente general-purpose, sonnet; clon propio en la rama de la tarea, HEAD 1d190aae, ya borrado)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado (pasa a TASK-209c) | crates/tc2/src/ciclo/operacion.rs:329, crates/tc2/src/revision/guardar.rs:88 | plan |
| MEN-2 | MENOR | aceptado (test en TASK-209c) | crates/tc2/src/hallazgos/mod.rs:1632, crates/tc2/src/plataforma/github.rs:960 | implementacion |
| MEN-3 | MENOR | aceptado (test en TASK-209c) | crates/tc2/src/hallazgos/orden.rs:476 | implementacion |
| MEN-4 | MENOR | aceptado | crates/tc2/src/hallazgos/orden.rs:~650-675 | implementacion |
| MEN-5 | MENOR | aceptado | crates/tc2/src/revision/mod.rs:~321 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Reproduccion: `cargo test --locked -p tc2` en el clon, exit 0 (30 min 42 s; lib 764 passed, 2 ignored; resto de suites ok, sin FAILED). `cargo fmt --check -p tc2` y `cargo clippy --all-targets --locked -p tc2 -- -D warnings` limpios. Sin wasm ni unsafe en el diff.

Sonda de config hostil (test temporal borrado): `modo_revision` en `null`, `~`, vacio, `Local`, `LOCAL`, `'local '`, `[local]` -> `config-invalida`; clave duplicada y alias YAML -> `yaml`; `local` con `revisor_id` 99 o GitLab con 5 -> `config-invalida` (clave `modo_revision`); `revisor_id` `'99'`, `-1`, `1.5`, `0.0`, enorme -> rechazados por su clave; `local` con 0 -> `Local`; sin clave -> `Ci`.

Mutaciones: M1 error de config a `Ci{None}` roja; M2 error a `Local` roja; M3 sin validacion cruzada roja; M4 sin `evidencia_completa` roja solo por la via local (MEN-2); M5 sin `ronda_de_titulo` en `leer_salida_veredicto` SOBREVIVE (MEN-3); M6 sin guarda `modo != Local` roja; M8 defecto `local` roja; M9 `origen` siempre escrito roja; M10 sin filtro `revisor_id != 0` roja; M11 `origen` sin `serde(default)` roja.

- MEN-1: la puerta de la Regla 4D de `finish` toma el informe de la ronda mas alta sin mirar `origen`; un informe `local` ya guardado la satisface aunque la base pase despues a `ci` con `revisor_id`. Solo alcanzable cambiando la config tras un review local (M6 en rojo); las puertas reales del PR siguen aplicando. Por lectura. Para la parte c: `finish` lee `origen`.
- MEN-2: el endurecimiento de `aceptados_de_check` en la lectura del check de CI no tiene test propio (M4 deja verde `--test plataforma`). Riesgo acotado: `validar` ya exigia esa evidencia a todo aceptado publicado por `veredicto`.
- MEN-3: `ronda_de_titulo(...).ok_or("no-casa")?` en `leer_salida_veredicto` sin test (M5 sobrevive).
- MEN-4: `tc2 hallazgos ronda` sigue parseando `raw_details` por su cuenta, sin `evidencia_completa`; el comentario «unica lectura del check» de `aceptados_de_check` no es cierto. Duplicacion 4D, no fallo funcional.
- MEN-5: el informe local no se vincula al commit ni a la tarea (`check.json` sin sha ni id); un directorio de otra ronda o tarea bien formado se acepta. Riesgo ya aceptado en el plan (el control es el merge de la persona).

Revisado sin hallazgos: `local` no se activa por omision, error de lectura ni config incoherente; un informe local no entra en `ci` por `review`, todo validado antes de empujar; `aceptados_de_check` mas estricto no rompe las fixtures de checks reales (`plataforma`, `plataforma_gitlab`, `hallazgos`, `auto`); compatibilidad JSON (`origen` con default y `skip_serializing_if`, `deny_unknown_fields` conservado; `tablero`, `huella`, `metricas` usan la misma struct); `leer_salida_veredicto` acotada por `TOPE_JSON`, lotes contiguos, falla cerrada; sin `unwrap`/`expect`/`panic!` nuevos en produccion.

## Regla 4D

- Duplicacion: MEN-4
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (MEN-3 es una comprobacion sin test, no un test disfrazado)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/ciclo/operacion.rs` (300-370) y `crates/tc2/src/revision/guardar.rs`: si `finish` distingue `origen` (MEN-1).
- `crates/tc2/src/hallazgos/ronda.rs` y la zona de `ronda` de `hallazgos/orden.rs`: otra lectura del check (MEN-4).
- `crates/tc2/esquemas/*.json` y `docs/adr/F1-11-extensiones-declaradas.md`: contexto.
