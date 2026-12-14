# Informe de revision — TASK-196a (ronda 2)

- Commit revisado: 56a9b08311b325bc2ae4ea56f5d935b388191dc4
- Revisor: code-quality-reviewer (agente independiente, verificacion acotada)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-3 | IMPORTANTE | corregido | .github/workflows/revision-ia.yml:556 (jq de `motivo`) | implementacion |
| MEN-5 | MENOR | corregido | .github/workflows/revision-ia.yml:556 y docs/ci/revision-ia.md:51 | implementacion |

Verificacion de la ronda 1, con el paso `consultar` extraido y un `claude` falso en el PATH:

- IMP-1, IMP-2 y MEN-1 a MEN-4 estan corregidos.
- Con `timeout 3` y un doble que duerme 30 s sale `error-cli-124 sin-salida`, y el paso sigue con la siguiente revisora.
- `DISABLE_AUTOUPDATER=1` llega al CLI.
- La cuota agotada sale `error-cli-0 success api_error http-429` y la negativa sale `negativa`.

| Caso del doble | e<i> | r<i> |
|---|---|---|
| is_error false | `ok tokens=10+5` | texto |
| refusal | `negativa` | vacio |
| api_error 429 | `error-cli-0 success api_error http-429` | vacio |
| salida 1 sin stdout | `error-cli-1 sin-salida` | vacio |
| no JSON | `error-cli-0 sin-json` | vacio |
| stdout vacio | `error-cli-0 sin-salida` | vacio |
| is_error true sin subtype, terminal_reason ni api_error_status | `ok tokens=null+null` | texto del error |
| JSON sin is_error (`{"type":"error",...}`) | `ok tokens=null+null` | vacio |

**IMP-3.** Si `is_error` es true y faltan `subtype`, `terminal_reason` y `api_error_status`, el `join` queda vacio y el paso lo trata como exito: escribe `ok tokens=null+null` y copia el texto del error como respuesta. Lo mismo pasa con un JSON sin `is_error`. La correccion de la ronda 1 perdio el `// "sin-subtipo"`. Reproduccion: `{"type":"result","is_error":true,"result":"Credit balance too low"}` con salida 0. `validar` lo rechaza como `sin-bloque` (no hay aprobado falso), pero el estado miente y el texto del error entra como si fuera la respuesta.

**MEN-5.** Con `is_error` false, `stop_reason` refusal y `result` vacio sale `ok`. La guia, en la linea 51, no lista `sin-salida` ni `error-cli-124`.

Incidente declarado: por un fallo de ruta del doble se ejecuto 6 veces el `claude` real con un token ficticio. Las 6 dieron 401. No se uso ningun token ni clave real.

Puerta: `cargo test -p xtask --locked workflows` dio 30 passed.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-3

## Lecturas fuera del contexto permitido

- `crates/tc2/src/seleccion/orden.rs` (para confirmar que `modelo-api` es un campo).
- `git show 56a9b083:` del workflow y de la guia.
- `task-workflow/revision.md` del plugin y el informe de la ronda 1.
