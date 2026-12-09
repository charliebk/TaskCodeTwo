# Informe de revision — TASK-089b (ronda 1)

- Commit revisado: 3fa980d9d577661f2c95d03ff62bdbb2ba81dd50
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

Veredicto propuesto por el revisor: aprobada-con-correcciones.

## Hallazgos

| ID | Severidad | Clase | Origen | fichero:linea | Descripcion | Estado |
|----|-----------|-------|--------|---------------|-------------|--------|
| H1 | IMPORTANTE | test que seguiria verde con el comportamiento revertido | implementacion | crates/tc2/src/metricas/acierto.rs (tests `tarea()`; `muestras_de`) | La dimension `revisora` no la ejerce ningun test: el helper `tarea()` nunca rellena `tokens_revisora`, aunque su comentario lo dice. Tampoco las dimensiones `agente` y `skill`. Sobreviven los mutantes M8, M9, M10, M14 y M15, asi que de cuatro dimensiones solo `modelo` esta protegida. | corregido |
| H2 | MENOR | test que seguiria verde con el comportamiento revertido | implementacion | acierto.rs (`peor.indice > mejor`) | M4 sobrevive: con todos los indices empatados el veredicto pasaria a `Clara`. Falta un test de empate. | corregido |
| H3 | MENOR | test que seguiria verde con el comportamiento revertido | implementacion | acierto.rs (desempate por `n` y por `valor`) | M6 y M7 sobreviven: ningun test ejerce el desempate con indices empatados. | corregido |
| H4 | MENOR | test que seguiria verde con el comportamiento revertido | implementacion | acierto.rs (`SIN_ESTRATO`, `PESO[3]`, `escapados_de`) | M11, M12 y M13 sobreviven: no hay cobertura de estrato ausente, severidad desconocida ni `escapados_de` con 1. | corregido |
| H5 | MENOR | cobertura del test de integracion | implementacion | crates/tc2/tests/metricas.rs (`orden_metricas_acierto`) | Solo ejerce `sin-datos-suficientes`: no hay filas de datos ni un caso `clara` en la salida. | aceptado |
| H6 | MENOR | presentacion | implementacion | crates/tc2/src/metricas/mod.rs (`salida_acierto`) | `millones` redondea a 0,1 M: por debajo de 50 000 tokens medios la celda sale «0,0 M». | aceptado |

## Estado de los hallazgos

- H1: corregido en 8cc91e43 (test `dimensiones_agente_skill_y_revisora`; M8, M9, M10, M14 y M15 en rojo)
- H2: corregido en 8cc91e43 (test `empates_sin_diferencia_y_con_desempate` con indices a 0; M4 en rojo)
- H3: corregido en 8cc91e43 para el desempate por `n` (M6 en rojo); el de `valor` es mutante equivalente: los grupos llegan ordenados por valor del BTreeMap y `sort_by` es estable
- H4: corregido en 8cc91e43 (M11, M12 y M13 en rojo)
- H5: aceptado (MENOR): la salida con grupos reales queda cubierta por los unitarios de `medir` y `peor_de`; el de punta a punta comprueba la forma
- H6: aceptado (MENOR): el JSON lleva el valor exacto; con datos reales las medias son de millones

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-089b-r1-rust` con `CARGO_TARGET_DIR` propio. Clon borrado al terminar.
- Tests: `cargo test -p tc2 --lib --locked -- acierto` (4 passed) y `cargo test -p tc2 --test metricas --locked` (6 passed).
- `fmt --check` sin diferencias; `clippy -D warnings` sin avisos.
- Mutantes: muertos M1, M2, M3 y M5; sobreviven M4, M6 a M15 (ver hallazgos).

## Revisado sin hallazgos

- Formula, banda 1,5 y N_MIN.
- Filtro de ronda 1.
- Aritmetica: suma `u128`, `n.max(1)`, `total_cmp`, sin NaN.
- Sin `unwrap`.
- CLI: incompatibilidades, nota bilingue, JSON con `ci`.
- `peor_de` no inventa culpables.

## Candidatos 4D

`Grupo` ~ `CierreAceptado` y `Conjunto` ~ `Rechazo`: coincidencia de forma de struct, sin cuerpo reutilizable. No se reporta.

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/metricas.rs` (diff `origin/develop..HEAD`): para ver el test de integracion.
- `metricas/fila.rs` y `metricas/mod.rs` (`millones`, `decimal`): para confirmar el orden de las fases y el formato.
