# Informe de revision — TASK-063a (ronda 1)

- Commit revisado: 1c0510c9
- Revisor: code-quality-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs:46 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs:42 | implementacion |

**MEN-1: la descripcion de `actualizar` (`QUE_ACTUALIZAR`, y con ella `docs/referencia*.md` y `tc2 ayuda actualizar`) sigue hablando solo de la autoactualizacion de tc2.** No menciona `--simular`.

**MEN-2: el uso cita «F9-2», un identificador interno del plan.** La persona usuaria no sabe que es.

Reproduccion:
- Clon propio. `TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia` da 6 pasados y no cambia nada.
- Combinaciones de argumentos con el binario real:
  - sin argumentos, uso con `sin-simular`;
  - `--simular` mezclado con opciones de `--cli`, uso con `argumentos`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `migrar.rs` (`leer_opciones`, `orden`), `i18n/catalogo/actualizar.rs` y `referencia.rs`, para contrastar el uso y localizar la fuente del texto.

## Estado de los hallazgos

Corregidos en 739ef4ca, con la referencia regenerada:
- MEN-1: `QUE_ACTUALIZAR` describe los dos modos (`--simular` y `--cli`), en es y en.
- MEN-2: el uso dice «todavia no se puede aplicar», sin citar F9-2.
