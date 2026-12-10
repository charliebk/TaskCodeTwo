# Informe de revision — TASK-178 (ronda 1)

- Commit revisado: 213478ee
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: PENDIENTE (escribelo con: taskctl veredicto TASK-178 aprobada | aprobada-con-correcciones | cambios-solicitados)

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/prompt.rs:157 | implementacion |
| MEN-1 | MENOR | abierto | crates/tc2/src/hallazgos/orden.rs:991 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/hallazgos/prompt.rs:116 | plan |

Veredicto del revisor: aprobada-con-correcciones. Se registra `cambios-solicitados` por el IMPORTANTE, para que una ronda 2 lo verifique.

**IMP-1: ningun test falla si la seccion de candidatos pierde su cerca.** El mutante que cambia `dato::bloque(...)` por `s.push_str(candidatos)` sobrevive. Los candidatos son rutas y lineas del PR: la cerca es la defensa contra la inyeccion.

**MEN-1: `candidatos=si` se decidia buscando el titulo en todo el prompt.** Un `--contexto` con esa linea daba `candidatos=si` sin `--candidatos`.

**MEN-2: los candidatos son de todo el PR y cada revisora los recibe enteros,** aunque su diff este limitado a sus rutas.

Reproduccion del revisor:
- Clon propio. `fmt --check` y `clippy -D warnings` limpios.
- Pasan `--lib hallazgos::` (42), `--test hallazgos` (13) y `xtask workflows` (29).
- Casos borde con el binario:
  - `--head` con el worktree en otra rama: salen los candidatos del head.
  - `--head` hostil: `--output=x`, `-x`, `a..b`, `;id`, `$(id)`, vacio, `^{tree}` y `HEAD~1` dan `uso motivo=head-invalida`.
  - `--head` o `--base` inexistentes: `aviso=sin-diff`, codigo 0.
  - Candidatos vacios: sin seccion.
  - Cercas internas de 3, 4 y 6 acentos graves: no cierran la de 7.
- Mutantes: M1, M2, M3 y M5 muertos; M4 vivo (IMP-1).

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1

## Lecturas fuera del contexto permitido

- `revision-ia.yml` (pasos de fetch y prompts), `git/mod.rs` (`exigir`), `regla4d/duplicacion.rs`, `dato.rs` (`bloque`), y `es_ref` y `leer_candidatos` en `orden.rs`.

## Estado de los hallazgos

- IMP-1, corregido en ec02f162: el test de unidad comprueba que el prompt contiene `dato::bloque("Candidatos 4D (rutas y lineas del PR)", hostil)`. El mutante sin cerca muere.
- MEN-1, corregido en ec02f162: `Partes::candidatos()` decide si hay seccion, y lo usan `componer` y la linea de estado. El test lleva un contexto con la linea del titulo y sin `--candidatos`, y da `candidatos=no`. El mutante que vuelve a buscar en el texto muere.
- MEN-2, corregido en ec02f162: el texto de la seccion avisa de que son de todo el PR y de que solo se anotan los de ficheros de su diff. No se filtran por rutas: la revisora ve que ficheros tiene en su diff, y filtrar exigiria una pasada por revisora.
