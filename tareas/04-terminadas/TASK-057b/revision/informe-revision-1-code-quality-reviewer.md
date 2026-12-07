# Informe de revision — TASK-057b (ronda 1)

- Commit revisado: 2748f86d7fe6261bfb98dea40be881be4027ad3f
- Revisor: code-quality-reviewer (agente independiente, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:411 | implementacion |
| MEN-2 | MENOR | aceptado | docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:590 | implementacion |
| MEN-3 | MENOR | aceptado | docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md:203 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Contraste hecho: cada afirmacion de las tres adendas se comparo con el codigo del commit 74fe45a1 (`crates/tc2/src/release/changelog.rs`, `release/mod.rs`, `terminar/hotfix.rs`, `terminar/mod.rs`, `estado/tareas.rs:291`, `config/validar.rs:382,458`). Coinciden: escritor unico `release::changelog::publicar`, solo `release` y el `finish` de un hotfix (entre el tag de parche y la vuelta a `develop`), seccion `## vX.Y.Z (AAAA-MM-DD)` encima de la primera, repetir da `sin-cambios` (tambien con otra fecha), release `ok` con `changelog=escrito` si el tag ya estaba, el lector de tareas ignora el fichero, `tareas/CHANGELOG.md` reservado sin distinguir mayusculas, las claves `changelog=` y `vuelta=` en las lineas de `release` y `finish`. El formato de cada ADR se conserva (seccion `## Adenda (...)` al final de F1-1; vineta de cabecera y vineta final en F1-4 y F1-11; fila de tabla editada en sitio). No hay CRITICO ni IMPORTANTE.

**MEN-1** — F1-4 linea 411 (fila `notas-release`): arranca con «sin fichero: notas en la descripcion del PR y en el mensaje del tag» y acaba con «las mismas lineas van al `CHANGELOG.md` de la rama de estado». Las dos mitades se contradicen en la misma celda. La adenda de TASK-056 (linea 119 del ADR) dice «sin fichero en el repo, porque el fichero de notas sera el CHANGELOG de TASK-057»; la fila nueva no aclara que «sin fichero» pasa a significar «la operacion `notas-release` no escribe fichero; lo escribe `release::changelog::publicar`». Propuesta: cambiar «sin fichero:» por «la operacion no escribe fichero:» o aclararlo en la propia fila.

**MEN-2** — F1-4 linea 590 (adenda de TASK-057): «`release` lo escribe tras el tag (paso 2 o 5)» remite a una numeracion de pasos de `release` que solo existe en el comentario de `crates/tc2/src/release/mod.rs:6-27`; ningun ADR la define (`git grep "paso 2" docs/adr` solo da F1-2, otro asunto). Referencia colgante para quien lea solo el ADR. Propuesta: describir los dos casos con palabras («tras poner el tag, o, si ya estaba puesto, tras comprobarlo») o citar el fichero.

**MEN-3** — F1-1 lineas 203-205 (Diluvio/Duplicacion leve): la adenda de F1-1, que trata de la carpeta fija y la rama de estado, repite contrato de salida que ya cuenta la adenda de F1-4 (que «con el tag ya publicado y sin su seccion `release` sale `ok` con `changelog=escrito`», y `changelog=sin-cambios`). Dos sitios que mantener si cambia. Propuesta: dejar en F1-1 quien escribe y donde vive el fichero, y el contrato de las lineas solo en F1-4.

## Regla 4D

- Duplicacion: MEN-3 (contrato de salida repetido en F1-1 y F1-4)
- Desviacion: MEN-1 (la fila de F1-4 dice a la vez «sin fichero» y que va al CHANGELOG)
- Diluvio: cumple (adendas cortas; la de F1-4 es larga pero cada frase aporta)
- Disfraz: MEN-2 (referencia a «paso 2 o 5» que no esta definida en ningun ADR) ; el resto cumple

## Lecturas fuera del contexto permitido

ninguna

Veredicto propuesto: aprobada-con-correcciones (tres MENORES de redaccion en ADR; ninguno bloquea y pueden aceptarse).

## Decisiones (orquestador)

- MEN-1, MEN-2 y MEN-3: aceptados (redaccion de ADR, ciclo corto): la fila notas-release mezcla «sin fichero» con el CHANGELOG de la rama de estado; la adenda de F1-4 cita los pasos 2 y 5 de release; la de F1-1 repite el contrato de salida. Pulir la redaccion queda como mejora aparte.
