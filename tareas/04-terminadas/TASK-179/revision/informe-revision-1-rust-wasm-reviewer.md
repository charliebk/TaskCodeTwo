# Informe de revision — TASK-179 (ronda 1)

- Commit revisado: 415f3c54
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/regla4d/duplicacion.rs:212 | plan |
| MEN-2 | MENOR | aceptado | crates/tc2/src/regla4d/duplicacion.rs:212 | plan |

Sin CRITICOS ni IMPORTANTES; los criterios 1 a 3 se cumplen.

**MEN-1: con dos copias exactas de un borrado, sin su nombre y con el mismo peso, el empate por ruta puede descartar la copia real y dejar el movido.** Sale una sola pista, pero apunta al otro fichero.

**MEN-2: un borrado copiado en dos ficheros con su mismo nombre deja una sola pista.** Es el riesgo del plan de un borrado partido en dos.

Reproduccion del revisor:
- Clon propio. `fmt --check` y `clippy -D warnings` limpios; `cargo test -p tc2 --lib` da 699 pasados.
- 7 mutantes, todos muertos: sin nombre, sin peso, empate `>=`, candidato vacio, quitar todas las copias, sin `--diff-filter=D` y `-M`.
- Casos borde con el binario:
  - movido sin commitear;
  - borrado sin destino;
  - rutas con espacios y no ASCII, con `core.quotepath` a true y a false;
  - `diff.renames=copies` y `false`;
  - movido y modificado tambien en develop;
  - reescrito mas de la mitad.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- Ninguna.

## Estado de los hallazgos

- MEN-1, aceptado: es el riesgo escrito en el plan. Con dos copias exactas indistinguibles, cualquiera de las dos es una pista valida de la misma duplicacion, y sale una.
- MEN-2, aceptado: es el riesgo escrito en el plan (un borrado partido en dos). El efecto es una pista de menos, nunca un falso positivo.
