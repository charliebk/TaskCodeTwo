# Informe de revision — TASK-061a (ronda 1)

- Commit revisado: 755991ab40c6ded3c2980dbe2a289655f08b8d9c
- Revisor: code-quality-reviewer (agente independiente, general-purpose sonnet)
- Veredicto: aprobada con correcciones

El clon quedo en c2393032, un commit mas que solo anade la peticion.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/plataforma/github.rs (EscribeEspejo::abiertos) y tests/plataforma.rs | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/tests/plataforma.rs (espejo_tablero_github_contra_mock) | implementacion |
| MEN-3 | MENOR | abierto | docs/adr/F1-13-adaptador-de-plataforma.md (adenda F8-4) frente a operaciones.rs::mismo_cuerpo | implementacion |
| MEN-4 | MENOR | abierto | crates/tc2/src/plataforma/operaciones.rs (doc de EscribeEspejo::abiertos) | implementacion |
| MEN-5 | MENOR | abierto | crates/tc2/src/plataforma/operaciones.rs (espejo, filtro contains(MARCA_ESPEJO)) | especificacion |
| MEN-6 | MENOR | abierto | crates/tc2/src/plataforma/operaciones.rs (espejo, lectura state=open) | especificacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

- **MEN-1.** No hay test de paginacion del espejo: si el issue propio esta en la pagina 2, `leer_paginas` deberia encontrarlo; tampoco se prueba `demasiadas-paginas` para `espejo-tablero`, aunque la adenda dice que falla cerrado. El helper ya esta probado por otras operaciones (`leer_revision_filtra_por_origen_y_pagina`), pero que `abiertos` pierda la segunda pagina (y cree un duplicado) no queda vigilado.
- **MEN-2.** Caminos de error del adaptador sin test: `crear` con 403/422 y `abiertos` con 403 (`issues:read`). Solo se prueba el 403 del `PATCH`; un permiso mal escrito en `traducir` no lo detectaria ningun test.
- **MEN-3.** La adenda dice «con el mismo cuerpo (salvo blancos finales)», pero el codigo normaliza tambien `\r\n` a `\n` (aa081af3): adenda desfasada.
- **MEN-4.** Comentario con frase rota: «todos los que de la lista paginada».
- **MEN-5.** La marca se busca como subcadena en todo el cuerpo: un issue de una persona de la lista que cite la marca (p. ej. documentacion) y tenga numero menor se reescribiria como espejo. Autor de confianza, no suplantacion; documentarlo o exigir la marca en la primera linea.
- **MEN-6.** Un espejo cerrado a mano no se reabre: se crea otro (la lectura es `state=open`). Dentro de lo decidido, pero merece una linea en la adenda.

Sin CRITICOS ni IMPORTANTES.

### Criterios y adenda

- Criterio 1 (`espejo_idempotente`): cumplido; crea, `sin-cambios`, `actualizado=si` sobre el mismo, sin segundo `crear`; cubre CRLF y blancos finales y asevera la secuencia de llamadas.
- Criterio 2: cumplido. `espejo_tablero_github_contra_mock` asevera la secuencia (`GET /user`, `GET issues?state=open&per_page=100`, `POST`/`PATCH`), el JSON (`title`, `body`), el `Bearer` de la persona y que el token no sale en `salida(json)` (stdout y stderr); `espejo_tablero_sin_persona_no_llama` comprueba `recibidas()` vacio.
- Criterio 3: `Parcial::espejo_tablero` es `inesperada("espejo-tablero")` y el `Doble` delega; adenda F8-4 y fila de la tabla presentes; defecto `no-soportada` con texto en el catalogo. El revisor no ejecuto la suite entera ni clippy (no verificado por el).
- La adenda coincide con el codigo en validacion previa, persona antes de leer, filtro marca y autor, crear / sin-cambios / numero menor con `duplicados=M`, `PATCH`, `demasiadas-paginas` heredado, permisos y GitLab con el defecto.

### Evidencia

Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-061a-r1-cq` con `CARGO_TARGET_DIR` propio, borrado al terminar.

- `cargo test -p tc2 --lib plataforma::operaciones`: 4 passed, 0 failed.
- `cargo test -p tc2 --test plataforma`: 13 passed, 0 failed.

Mutantes propios (restaurados con `git checkout`):

| Mutante | Resultado |
|---|---|
| M1 quitar `pull_request.is_none()` (github.rs) | muerto (integracion) |
| M2 quitar el filtro `es_persona` | muerto (lib e integracion) |
| M3 `mismo_cuerpo` estricto | muerto (lib) |
| M4 quitar `sort_by_key` | muerto (lib) |
| M5 quitar el filtro de la marca | muerto (lib) |
| M6 `PATCH` por `PUT` en `EditarIssue` | muerto (integracion) |
| M7 quitar `title` del `POST` | muerto (integracion) |

## Regla 4D

- Duplicacion: cumple (trait e implementacion del mismo puerto; se reutilizan `leer_paginas`, `pedir`, `traducir`, `exigir_persona`, `Usuario::es_persona`, `TITULO_NO_VALIDO`)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (los mutantes los matan)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/plataforma/conexion.rs` (`leer_paginas`), para ver el 403 y la paginacion.
- `crates/tc2/tests/plataforma.rs` y los ficheros del diff, para reproducir y mutar.
