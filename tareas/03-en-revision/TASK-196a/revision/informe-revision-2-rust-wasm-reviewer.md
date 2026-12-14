# Informe de revision — TASK-196a (ronda 2)

- Commit revisado: 56a9b08311b325bc2ae4ea56f5d935b388191dc4
- Revisor: rust-wasm-reviewer (agente independiente, verificacion acotada)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-4 | MENOR | aceptado | xtask/src/workflows.rs (`sin_api_de_pago`) | implementacion |

MEN-1, MEN-2 y MEN-3 de la ronda 1 quedan corregidos y verificados:

- **MEN-1.** Las formas que la ronda 1 listaba ya las caza el lint sobre el workflow real.
- **MEN-2.** Cada forma tiene su caso, y cuatro mutaciones propias dan rojo:
  - M-A: quitar `anthropic_auth_token`.
  - M-B: quitar la excepcion del `unset`.
  - M-C: un `unset` que admite cualquier caracter.
  - M-D: quitar `to_ascii_lowercase`.
- **MEN-3.** M-E (el doble cuenta el check de otra App) da rojo en `una_revision_de_otra_app_no_integra`.

**MEN-4 (nuevo, previo a la correccion).** El lint revisa linea a linea y no conoce bash, asi que hay evasiones que siguen pasando:

- backslash-newline que parte la clave o la URL;
- un nombre armado con variables (`${K}_KEY`);
- `secrets[format(...)]`;
- un `#` al principio de una linea que sigue dentro de unas comillas de bash, donde la linea se ejecuta pero el lint la salta.

Las cuatro estan comprobadas en bash. El lint protege de una regresion accidental, no de un autor malicioso; el que lo hace seguro en el job es el `unset`. No bloquea.

Aceptado por el coordinador: un lint linea a linea no puede seguir bash. Lo que hace seguro el job es el `unset` de `ANTHROPIC_API_KEY` y `ANTHROPIC_AUTH_TOKEN` justo antes del CLI, y quien escribe el workflow es el proyecto, no el PR (el workflow corre desde la rama por defecto).

Puerta: `cargo test -p xtask --locked workflows` dio 30 passed, y `una_revision_de_otra_app` paso. No se ejecutaron fmt, clippy ni wasm32.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

ninguna
