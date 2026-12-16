# Informe de revision — TASK-195a (ronda 1)

- Commit revisado: 013bf6263707395e0ea7115809feae0539c2a454
- Revisor: rust-wasm-reviewer (agente independiente)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/tests/referencia.rs:318-331 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/tests/referencia.rs:300,311 | implementacion |

**MEN-1.** El tramo de `finish` solo corta en `"\n## "`. Si los encabezados que siguen bajan a `###` y la frase de `finish` (con `regla-4d-sin-informe` y el enlace) se mueve al final de la guia, el test sigue en verde. Es una mutacion artificial; con `##` el test si cae. Arreglo: cortar en `"\n#"`.

**MEN-2.** Con `identidad` despues de `plan`, el test cae con un panico de rango (`byte range starts at 1326 but ends at 1295`) y no con su mensaje, porque el corte se evalua antes de comprobar el orden. Arreglo: afirmar `identidad < plan` antes de cortar.

Mutaciones (en CRLF, el caso de Windows):

| Mutacion | Resultado |
|---|---|
| M1: quitar `TC2_TOKEN_PERSONA` de identidad | rojo |
| M2: mover la firma tras `start` | rojo |
| M3: romper el enlace de `finish` | rojo |
| M4: encabezados `###` y frase al final | verde (MEN-1) |
| M5: `identidad` tras `plan` | rojo, con panico de rango (MEN-2) |
| M6: `plan` antes de `identidad` | rojo, con panico de rango (MEN-2) |
| T1: quitar `.replace("\r\n", "\n")` | rojo |

Linea base: 7 passed, con CRLF y con LF.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `docs/guia.md` y `docs/guia.en.md`, objeto de las mutaciones.
- `.gitattributes`, para ver los finales de linea.
