# Informe de revision — TASK-055b (ronda 1)

- Commit revisado: dbb64dad3123895ef1a2f1f804de5b3a3c5db1d6
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/mod.rs:2013 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/hallazgos/mod.rs:2018 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — El `plano` de los ids de la seccion `## Regla 4D` no lo protege ningun test (disfraz)

`InformeTarea::markdown()` escribe los ids de la seccion nueva con `plano(&a.hallazgo.id, 64)` (`mod.rs:2013`). Es una linea de lista fuera de la tabla, superficie nueva para texto ajeno: el informe se reconstruye desde `raw_details`, que se lee como `AceptadoDe` sin pasar por `es_id`. Mutacion: sustituir esa llamada por `a.hallazgo.id.clone()`. Resultado: la suite `hallazgos::` (31), `--test hallazgos` y `--test inyeccion` siguen en verde. El test INY-14 (`la_carpeta_de_la_tarea_y_la_peticion_de_plan_quedan_inertes`) construye su `AceptadoDe` hostil sin `regla_4d`, asi que la seccion nueva nunca ve un id hostil; y su asercion nueva solo cuenta titulos `## `. Comprobado a mano en el clon que, con `plano` puesto, un id `H1\n## Falso\n@alguien <b>` sale escapado y en una sola linea (el codigo es correcto hoy); lo que falta es la red. Arreglo: poner `"regla_4d": "disfraz"` en el aceptado hostil de INY-14 y comprobar que la linea `- Disfraz:` es una sola y sin `<`, `@` ni `[` sin escapar.

### MEN-1 — El separador de varios ids no esta probado

`ids.join(", ")` (`mod.rs:2018`). `el_informe_escribe_la_regla_4d` solo tiene un id por D. Mutacion `join(",")`: suite en verde. El criterio 3 pide `<ids abiertos>` en plural. Arreglo: un segundo abierto de duplicacion en el mismo test y esperar `- Duplicacion: D1, D3`.

(Con dos revisoras que usan el mismo id sale `- Disfraz: H1, H1`; es la decision 3 del plan, no se reporta.)

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1

## Alcance

Ficheros del diff `3ad9a03a..8077aac6` que casan con el revisor: `crates/tc2/src/hallazgos/mod.rs`, `crates/tc2/tests/hallazgos.rs`, `crates/tc2/tests/inyeccion.rs` (mas, leidos como contexto, `esquemas/hallazgos.schema.json`, `tests/fixtures/hallazgos/diff.txt` y `docs/ci/revision-ia.md`). Sin `#[wasm_bindgen]` ni limite JS-WASM tocados.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-055b-rust`, rama de la tarea en 8077aac6, `CARGO_TARGET_DIR` propio. No repetida la verificacion rapida (en verde en 8077aac6 segun la peticion).
- `cargo test -p tc2 --lib -- hallazgos::`: 31 pasan. `--test hallazgos`: 11 pasan. `--test inyeccion`: 4 pasan.
- Mutaciones del codigo nuevo (suite `hallazgos::`): cerrados que cuentan en la seccion, `duplicacion` o `Disfraz` a MENOR, `regla_4d: None` en `validar_uno`, bucle de D vacio en `instrucciones()`, `cumple` por `ok`, titulo `## Regla 4d`, orden de `TODAS` roto: todas en rojo. Sin red: `plano` de los ids (IMP-1) y `join(", ")` (MEN-1). `skip_serializing_if` fuera de `Aceptado.regla_4d` no lo ve la suite lib pero si 3 tests de integracion (`veredicto_e_informe_validan_contra_el_esquema` y otros dos), asi que esta cubierto. `#[serde(default)]` fuera de `Aceptado.regla_4d` y `skip(1)` a `skip(0)` en `regla_4d_completa`: equivalentes (un `Option` ausente ya es `None`; el resto de la linea del titulo esta vacio).
- Compatibilidad, con un test temporal en el clon (borrado con el clon): un `raw_details` de `AceptadoDe` sin `regla_4d` se lee con `None` y se reescribe sin la clave; el informe de un hallazgo con `## Regla 4D` en la descripcion sale escapado (`\#\#`) y `regla_4d_completa` sigue devolviendo `true`. Consumidores de `markdown()`: solo `revision/guardar.rs` (fichero `revision-ia-<sha>.md`, nadie lo parsea) e INY-14; `ronda::abiertos_markdown` es otro renderizador y no cambia; la tabla del check no cambia. Un tc2 antiguo no lee un `raw_details` con `regla_4d` (`deny_unknown_fields`): riesgo aceptado en el plan y acotado por `skip_serializing_if`.

## Revisado sin hallazgos

- `Regla4d`/`Ficha4d` y su unico `match`: sin panics, `unwrap` ni `unsafe`. Los 14 candidatos 4D por cuerpo son `texto()`/`nombre()` de enums distintos (mismo idioma que `Clase::texto`, `Severidad::texto`...): misma forma, otro dominio, nada que unificar. `ficha` frente a `situacion::Ficha` no tiene relacion. Duplicacion: cumple.
- Desviacion: el diff se limita al contrato, esquema, fixture, doc y los dos tests de integracion que dependian del EJEMPLO y del titulo. `severidad_minima` solo se pide en el texto (imponerla es TASK-170).
- Diluvio: una enum, una ficha y una funcion; sin capas de mas.
- `regla_4d: null` se acepta como ausente (documentado en Autorrevision); un valor mal escrito (p. ej. `Duplicación`) descarta el hallazgo entero como `hallazgo-invalido`: es la decision del plan y queda visible en los rechazados.
- Esquema, `EJEMPLO` y doc de CI coherentes; `VERSION` sigue en 3.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/dato.rs` (`plano`), `crates/tc2/src/revision/guardar.rs`, `crates/tc2/src/hallazgos/orden.rs` y `ronda.rs`: para saber que consumidores tiene `markdown()`. Resultado: solo `guardar.rs` y INY-14.
- `crates/tc2/esquemas/hallazgos.schema.json`, `tests/fixtures/hallazgos/diff.txt` y `docs/ci/revision-ia.md`: partes del diff de la tarea fuera de mis tres ficheros. Coherentes.
- `crates/tc2/src/situacion.rs`: para descartar el candidato `ficha`/`Ficha`. Sin relacion.

Veredicto propuesto: aprobada-con-correcciones (IMP-1 y MEN-1 se arreglan con un par de aserciones en tests; el codigo de produccion es correcto).

## Correcciones (orquestador)

- IMP-1: corregido en 68cad08f y 517db576: INY-14 lleva `regla_4d: disfraz` y el test fija la linea exacta `- Disfraz: I1\|x`; la mutacion que quita `plano` sale en rojo.
- MEN-1: corregido en 68cad08f: segundo abierto de duplicacion, se espera `- Duplicacion: D1, D3`; la mutacion del separador sale en rojo.
