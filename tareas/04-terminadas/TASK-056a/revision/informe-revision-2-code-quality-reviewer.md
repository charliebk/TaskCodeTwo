# Informe de revision — TASK-056a (ronda 2)

- Commit revisado: b05ca978b03457cd9ee86c5b3d4b67b1e4361abc
- Revisor: code-quality-reviewer (agente independiente, verificacion acotada; clon propio en %LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-056a-r2calidad sobre f98f0a01, que solo anade la peticion respecto de b05ca978; el codigo es el mismo)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:49, :391, :399, :411, :497 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos CRITICO ni IMPORTANTE. Sin hallazgos nuevos: la correccion no abre ningun fallo.

### Verificacion de la ronda

- **MEN-1 (corregido en ea8e29de).** Las cinco filas que la ronda 1 señalo llevan ya la marca de la adenda de 2026-12-02 y no contradicen su texto: D1a (linea 49), superficie publica (391), `validar-base` (399, solo `start`), `notas-release` (411, sin fichero y tambien en `finish` de un hotfix) y F3-6 (497). La adenda de la linea 589 coincide con ellas. Reproduccion: `grep -n "hotfix" docs/adr/F1-4-*.md` ya no da ninguna fila sin marca en esos puntos.
- **IMP-1 (corregido en 3d0f6193).** `ultimo_tag` solo devuelve tags `vX.Y.Z` sin sufijo. Mutacion en el clon: sustituir `.find(|t| es_tag_de_release(t))` por `.find(|t| !t.is_empty())` pone en rojo `ultimo_tag_por_version_y_contenido_en_la_referencia` (devuelve `Some("zeta")` en vez de `Some("v0.10.0")`). El test protege la correccion.
- **MEN-2 (corregido en 3d0f6193, aceptado en ronda 1).** `tag_anotado` usa `--cleanup=verbatim`. Mutacion en el clon: quitar el flag pone en rojo `tag_anotado_lleva_el_mensaje_y_repetir_da_sin_cambios` (la segunda linea `#5 export` desaparece del mensaje).
- **Riesgo que abre la correccion (paso 3).** Se busco en el diff de la ronda: `ultimo_tag` ya no usa `--count=1` y filtra en Rust, lo que solo cambia coste (lista todos los tags de `refs/tags/`), no resultado. Si no hay ningun tag de release, devuelve `None` y `toma::base_de` cae a la punta de `origin/main`, que es lo que prevé el ADR F1-3. `es_tag_de_release` no admite sufijos, por lo que `version_valida` no llega a ver el sufijo. No se encontro fallo nuevo.

### Ejecucion

- `cargo test -p tc2 --lib -- git::tag git::notas`: 4 de 4 en verde.
- Suite completa `cargo test -p tc2 --no-fail-fast` sobre f98f0a01: exit 0, 52 binarios con `test result: ok`, sin ningun `FAILED`.
- Primera ejecucion de la suite sin `--no-fail-fast`: el test `ciclo` fallo una vez (no se capturo la aserción; los tests `c1`, `c15`, `c17`, `c22` pasaron de 60 s). En la repeticion aislada (26/26) y en la suite completa paso. No toca el diff (`ciclo.rs` cubre pausar y reanudar, no tags).

### Notas fuera de la tabla (no abren ronda)

- Nota 1 (no es hallazgo nuevo; la adenda de la linea 589 no la toca esta ronda). La frase «`validar-base` lo usa solo `start` y `tag-anotado`, `release` y `finish` de un hotfix» se lee como si `validar-base` lo usaran tambien `release` y `finish`, lo que contradice la fila 399 (`start` solo). Lo que pretende decir es que `start` usa `validar-base` y que `tag-anotado` lo usan `release` y `finish` de un hotfix. Conviene reescribirla en una proxima adenda. No bloquea.
- Nota 2 (flakiness). El test `ciclo` mostro un fallo intermitente bajo carga, con tests que superan 60 s. Conviene registrarlo como deuda de tests de `ciclo.rs`; no relacionado con esta tarea.

## Regla 4D

- Duplicacion: cumple (`ultimo_tag` es la unica busqueda del ultimo tag; no reaparece copiada en la correccion)
- Desviacion: cumple (las filas del ADR ya no contradicen la adenda; ver MEN-1 corregido)
- Diluvio: cumple (la correccion anade un flag, un filtro de 3 lineas y una funcion publica pequena; sin comando ni fichero nuevos)
- Disfraz: cumple (los tests nuevos fallan al mutar la linea que protegen; ver Verificacion)

## Lecturas fuera del contexto permitido

- tareas/03-en-revision/TASK-056a/revision/informe-revision-1-code-quality-reviewer.md: para contrastar que MEN-1 y MEN-2 son los hallazgos de la ronda 1 y su texto de reproduccion.
- tareas/03-en-revision/TASK-056a/planificacion/plan-final.md: solo buscado por texto (no leido completo), para confirmar que la adenda recoge las decisiones 4 y 6 (ambas dentro del contexto permitido).

Veredicto propuesto: aprobada (IMP-1 y MEN-2 verificados con reproduccion y mutacion; MEN-1 corregido; sin hallazgos nuevos; la nota 1 es de redaccion y no bloquea).
