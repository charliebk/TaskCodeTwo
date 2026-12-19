# Informe de revision — TASK-090c (ronda 1)

- Commit revisado: 1a09530c8e6f6edbb5159d5f8e1572e788514226
- Revisor: code-quality-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Alcance

Mi parte del diff es un unico fichero, `plugin/skills/auto/SKILL.md`, con una vineta nueva de 5 lineas en la seccion «Lote». Es documentacion que describe comportamiento, asi que la revise contrastandola con el codigo que dice describir (`Lote::fin`). No clone ni compile: no hay codigo en mi parte y la peticion pedia solo mi fichero. No ejecute la suite ni hice mutaciones.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | plugin/skills/auto/SKILL.md:57 | implementacion |
| MEN-2 | MENOR | corregido | plugin/skills/auto/SKILL.md:62 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — «Cuando la persona lo mergea» no cubre el merge con squash

- `Lote::fin` (`crates/tc2/src/lote/mod.rs:1004-1019`) da el PR por mergeado solo si el `sha` de cada integrada esta en `origin/develop`.
- Con squash o rebase esos `sha` no llegan a `develop`, y el lote devuelve `esperando fin motivo=merge-pr` para siempre.
- El plan lo acepta como riesgo, porque falla hacia lo seguro, y el doc del modulo `lote` lo deja documentado. La vineta del SKILL no avisa de esa condicion: un agente que siga el bucle repetira la llamada indefinidamente sin saber por que.
- Correccion propuesta: anadir que, si tras el merge sigue `esperando`, el PR se integro con squash o rebase; hay que decirselo a la persona para que mergee sin squash, y no repetir en bucle.
- No lo verifique ejecutando un merge con squash: lo deduzco de la lectura de `fin`.

### MEN-2 — La vineta no dice como termina la llamada cuando no se cierra nada

- Cuando todas las tareas salen en `sin-cerrar`, el codigo devuelve `rechazada accion=detener motivo=sin-cerrar` (`crates/tc2/src/lote/mod.rs:1030-1042`). El SKILL solo describe el caso `cerradas=` mas `sin-cerrar=`.
- El resultado `sin-cambios`, cuando todo estaba ya terminado, tampoco esta descrito.
- Impacto bajo: la regla general de `accion=detener` ya manda parar y decir el `motivo`. Conviene mencionar brevemente ambos casos.

### Contrastado y correcto

- Las claves `etapa=fin`, `cerradas=` y `sin-cerrar=<id>:<motivo>` existen en el codigo con ese formato.
- Repetir converge: una tarea ya terminada no se vuelve a escribir (`op.escrito()` es `None`).
- La vineta no contradice la regla 3 («nunca lances finish...»): no manda lanzar `finish` ni integrar.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (no hay tests en mi parte)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/lote/mod.rs` (lineas ~960-1075): para comprobar que la vineta coincide con `Lote::fin`.
- Busqueda de `cerradas`, `sin-cerrar` y `merge-pr` en `crates/tc2/src`.

## Estado de los hallazgos

- MEN-1, corregido en 67708ab4: la skill avisa de que, si tras el merge sigue `esperando motivo=merge-pr`, el PR se integro con squash o rebase; no se repite en bucle y se pide a la persona un merge commit.
- MEN-2, corregido en 67708ab4: la skill describe `rechazada motivo=sin-cerrar` (ninguna cerrada) y `sin-cambios` (todas ya cerradas), y en los dos casos se para.
