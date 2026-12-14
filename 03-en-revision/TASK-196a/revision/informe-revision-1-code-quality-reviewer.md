# Informe de revision — TASK-196a (ronda 1)

- Commit revisado: 7feaf4749d0b149617c5dcda81aab14d57d0d6a8
- Revisor: code-quality-reviewer (agente independiente, pase generico; foco: job `consultar`, guia `docs/ci/revision-ia.md` y adendas de F1-8 y F1-15)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | docs/ci/revision-ia.md:51, 216, 523 (tambien 208, 320, 475, 502) | implementacion |
| IMP-2 | IMPORTANTE | corregido | .github/workflows/revision-ia.yml:545-552 (y adenda F1-15:164-167) | implementacion |
| MEN-1 | MENOR | corregido | docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md (adenda TASK-196a) | plan |
| MEN-2 | MENOR | corregido | .github/workflows/revision-ia.yml:545-546 | implementacion |
| MEN-3 | MENOR | corregido | .github/workflows/revision-ia.yml:504 y 534-547 | plan |
| MEN-4 | MENOR | corregido | .github/workflows/revision-ia.yml:545 | implementacion |

Puerta: `cargo test -p xtask --locked workflows` dio 30 passed y 0 failed, con `CARGO_TARGET_DIR` propio dentro del clon. No se corrio la suite completa, como se pidio.

### Flags contra la documentacion oficial (Context7, code.claude.com) y `claude --help` 2.1.347 local

No se ejecuto el `claude` real contra ninguna cuenta; solo `--help` y `--version`.

- `-p` con el prompt por la entrada estandar: existe.
- `--output-format json`: devuelve un unico resultado con los campos `result`, `is_error`, `subtype` y `usage`. Un `is_error: true` puede venir con `subtype: "success"` (ver IMP-2).
- `--tools ""`: desactiva todas las herramientas integradas, pero no las MCP.
- `--disallowedTools "mcp__*"`: quita todas las herramientas MCP.
- `--strict-mcp-config`: ignora toda configuracion MCP salvo la de `--mcp-config`; sin ese flag no queda ninguna.
- `--max-turns 1`: existe, solo en el modo print.
- Precedencia de la autenticacion: `ANTHROPIC_AUTH_TOKEN` (2), `ANTHROPIC_API_KEY` (3), `CLAUDE_CODE_OAUTH_TOKEN` (5). Con `-p` la clave se usa siempre que exista, asi que el `unset` hace falta y el comentario es cierto. Nota sin hallazgo: tampoco se quitan `ANTHROPIC_AUTH_TOKEN` ni las variables `CLAUDE_CODE_USE_*`, que van antes en la precedencia; hoy el workflow no las define.
- La version `@anthropic-ai/claude-code@2.1.346` existe en npm (`npm view`).

### Prueba aislada del paso

Se extrajeron las lineas 527-581 del yml y se ejecutaron con un `claude` falso. Ese doble devuelve un caso distinto por revisora y anota los argumentos y el entorno que recibe.

- Argumentos recibidos: `-p --model claude-sonnet-5-5 --output-format json --tools  --disallowedTools mcp__* --strict-mcp-config --max-turns 1`.
- Entorno: `GH_TOKEN` y la clave sin definir; el `unset` funciona.

| Caso del doble | `e<i>` | `r<i>` |
|---|---|---|
| JSON valido, `is_error:false` | `ok tokens=10+5` | texto en base64 |
| `is_error:true`, `subtype:"success"`, `stop_reason:"refusal"` | `error-cli-0 success` | vacio |
| salida 1 sin stdout | `error-cli-1 sin-subtipo` | vacio |
| stdout no JSON, salida 0 | `error-cli-0 sin-json` | vacio |
| salida 0 con stdout vacio | `ok tokens=` | vacio |
| `error_max_turns`, salida 1 | `error-cli-1 error_max_turns` | vacio |

En todos los casos de error el hueco queda vacio y el paso sigue: `validar` ve la respuesta como `sin-bloque`, asi que falla cerrado.

**IMP-1.** La guia `docs/ci/revision-ia.md` mantiene el vocabulario de la API de pago:

- La linea 51 lista los estados `ok(<stop_reason>) tokens=...`, `negativa` y `error-http-<n> ...`.
- La linea 216 dice que, sin saldo en la cuenta del modelo, el estado es `error-http-400 ...`, y lo da como paso de verificacion E2E.
- La linea 523 pone como ejemplo `error-http-400 invalid_request_error: Your credit balance is too low...`.
- Las lineas 208, 320, 475 y 502 siguen hablando de «sin saldo» o de la API.

Con el workflow nuevo esos estados ya no se emiten, y el ensayo de TASK-196b buscaria uno que no puede aparecer.

**IMP-2.** Segun la documentacion oficial, `is_error:true` con `subtype:"success"` es lo que devuelven tanto una negativa (`stop_reason:"refusal"`) como un error de la API, por ejemplo el limite de cuota. En los dos casos el estado sale `error-cli-0 success`, asi que no se distingue la cuota agotada, que es el riesgo principal que declara la adenda de F1-8. La adenda de F1-15 («una negativa queda como respuesta sin bloque valido») tampoco describe lo que pasa. Propuesta: componer el estado con `stop_reason`, `terminal_reason` y `api_error_status` (numeros y palabras cortas, sin copiar el texto).

**MEN-1.** La adenda de F1-15 dice que el CLI no expone `effort` ni el fallback. `claude --help` (2.1.347) muestra `--effort <level>` y `--fallback-model`. Esta ultima cubre la sobrecarga, no la negativa.

**MEN-2.** Si el CLI sale con 0 y stdout vacio, `jq -r` no devuelve nada y el estado queda `ok tokens=` con el hueco vacio.

**MEN-3.** Falta `DISABLE_AUTOUPDATER=1`: el CLI podria actualizarse solo mientras el token esta en su entorno. No verificado en ejecucion.

**MEN-4.** No hay tope de tiempo por llamada (el `curl` llevaba `--max-time 900`). Un `claude -p` colgado bloquea las 6 revisoras hasta los 60 min del job. Ademas, el stderr de cada llamada (`cli-$i.err`) no se lee nunca.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-2, IMP-2

## Lecturas fuera del contexto permitido

- `task-workflow/revision.md` del plugin (lo manda la skill).
- `.github/workflows/revision-ia.yml` entero, para extraer el paso.
- `xtask/src/workflows.rs` (grep de `sin_api_de_pago` y `npm`).
- `docs/ci/revision-ia.md` entero (grep), para IMP-1.
