---
name: auto
description: Modo automatico de TaskCodeTwo (F4-4) y lotes (F4-7). Lleva una tarea TASK-NNN por plan, start, implementacion, review y correcciones repitiendo `tc2 auto`, o una secuencia de tareas sin preguntas repitiendo `tc2 lote`, y para en las puertas. Se invoca como /auto TASK-NNN o /auto lote TASK-a..TASK-b --nombre <n>.
---

# Modo automatico: `tc2 auto` en bucle

Esta skill es un atajo: solo repite `tc2 auto --json TASK-NNN` y hace lo que
dice la linea. No decide ninguna fase ni ninguna parada; las decide el CLI
(`carril::accion`, F1-10). Las ordenes sueltas (`tc2 plan`, `tc2 start`,
`tc2 review`) siguen siendo el camino de siempre.

## Bucle

1. Lanza `tc2 auto --json TASK-NNN` y lee solo esa linea JSON: no copies
   diffs ni informes a la conversacion (los detalles estan en los ficheros
   de la tarea).
2. Segun `claves` (cada subagente que lances, en cualquier fase, lleva en
   su descripcion el ID `TASK-NNN` de la tarea y ningun otro, p. ej.
   «Revisar la TASK-NNN»: asi cuenta `finish` sus tokens):
   - `accion=continuar` y `delegar=diseno`: lanza el agente `agente` con el
     modelo `modelo` (descripcion con `TASK-NNN` y ningun otro ID) sobre las
     peticiones de `peticion` (en la rama de estado) y publica su respuesta con
     `tc2 plan guardar TASK-NNN plan-final.md <fichero fuera del repo>`.
   - `accion=continuar` y `delegar=implementacion` o `delegar=correccion`:
     implementa (o corrige lo de `informe`) en `worktree`, con el modelo
     `modelo` (si lo delegas en un subagente, su descripcion con `TASK-NNN`
     y ningun otro ID), y haz commit de tus ficheros con `tc2 guardar`. Nunca
     `git add -A`: un worktree con cambios sin guardar para el bucle.
     Antes de crear una funcion, un script o un bloque de config, busca
     todos los usos de lo que vas a hacer y el helper existente que ya lo
     hace (el que cita `## Reutilizacion (Regla 4D)` del plan), y
     reutilizalo o extiendelo; prohibido copiarlo con pequenas
     diferencias. Antes de pedir la revision (la lanza el siguiente `tc2 auto`), haz la
     autorrevision de la Regla 4D y anotala en `## Autorrevision` de
     `tarea.md` con `tc2 autorrevision TASK-NNN "- 4D — <sha>: ... N tests
     mutados"`: busca el helper existente antes de crear uno, cita el
     criterio de aceptacion que motiva cada cambio y comprueba por mutacion
     cada test nuevo (rompe lo que prueba y mira que falla).
   - `accion=continuar` y `delegar=local` (modo sin puertas,
     `revision-ia=local`): el head de la rama esta sin revisar y no hay
     check que esperar. Lanza un agente revisor distinto del que implemento
     por cada skill de `revisoras`, con el modelo `modelo` y la descripcion
     con `TASK-NNN` y ningun otro ID, sobre el diff de
     `worktree` contra su base y el plan de `plan`. Si la tarea ya tiene un
     informe local guardado (una ronda anterior), antes lanza `tc2 hallazgos
     ronda --tarea TASK-NNN --local --salida <ronda>` (saca la ronda y los
     abiertos de ese informe, sin CI) y `tc2 hallazgos abiertos --ronda
     <ronda>/ronda.json --detalle <detalle.json> --salida <ronda>`: los
     `abiertos-<i>.md` van a cada revisora con `tc2 hallazgos prompt
     --abiertos`, y `abiertos-<i>.json` a `validar --abiertos`. Valida la
     respuesta de cada uno con `tc2 hallazgos validar --respuesta <fichero>
     --diff <diff> --revisora <skill> --salida <validados.json>`, junta el
     veredicto con `tc2 hallazgos veredicto --salida <dir> --hallazgos
     <validados.json...>` (con `--ronda <ronda>/ronda.json` si hubo ronda
     anterior: sin el, `review --informe` rechaza con `ronda-repetida`) y
     guardalo con `tc2 review TASK-NNN --informe
     <dir>` (todo fuera del repo). No toques el codigo y nunca merges: el
     merge lo hace la persona. Despues repite: el siguiente `tc2 auto` lee
     ese informe.
   - `accion=continuar` y `motivo=revision-ia-pendiente`: espera unos
     minutos (el check corre en CI) y repite.
   - `accion=continuar` sin `delegar`: repite.
   - `accion=detener` o `accion=preguntar`: para y dile a la persona
     `fase`, `motivo` y, si hay, `pr`. `motivo=merge-pr` es «PR listo»: el
     merge lo hace la persona (`finish`), que anota solo los tokens de los
     subagentes de la tarea leyendo las transcripciones de Claude Code
     (`agentes=<n>` en su linea; tu propia sesion la mide `tc2 pausa
     --sesion`). Para eso, la descripcion de cada subagente que lances
     lleva el ID `TASK-NNN` de la tarea y ningun otro (p. ej. «Revisar la
     TASK-NNN»): sin el ID, o con dos, sus tokens no se cuentan. Si alguno
     no lo llevo, dile a la persona los tokens por fase de todos tus
     subagentes para `finish TASK-NNN --tokens
     diseno=N,implementacion=N,revision=N` (con `--tokens` gana esa cifra y
     `finish` no lee ninguno).
3. Nunca lances `approve`, `finish`, `gh pr merge` ni nada que integre: son
   puertas de la persona en cualquier modo.

## Lote: `tc2 lote` en bucle (F4-7)

Para una secuencia de tareas sin preguntas (`/auto lote TASK-a..TASK-b
--nombre <n>`, o una lista de IDs) el bucle es el mismo con
`tc2 lote --json <TASK-a..TASK-b | lista> --nombre <n>`:

- La linea trae `etapa=` y, cuando toca una tarea, `tarea=TASK-NNN`: lo que
  delegues (`delegar=`) es sobre esa tarea, igual que arriba.
- `accion=continuar` sin `delegar` (`crear-rama-lote`, `reservar`,
  `integrar`, una orden ejecutada o `revision-ia-pendiente`): repite.
  Con `motivo=verificacion-pendiente` (el check `verificacion` de la tarea
  aun corre en CI), espera unos minutos antes de repetir.
- `etapa=final` o `etapa=fin` con `motivo=merge-pr`: el lote termino y su
  unico PR (`pr`) contra `develop` espera a la persona.
- Cuando la persona lo mergea, una llamada mas cierra las tareas del lote
  (`etapa=fin` con `cerradas=`), como `finish`: cada una tiene que tener
  rellena su `## Resultado` (`tc2 resultado TASK-NNN <fichero>`). Las que no puede cerrar salen en
  `sin-cerrar=<id>:<motivo>`; dile a la persona el motivo y, cuando lo
  arregle, repite la llamada. Si ninguna se pudo cerrar, la linea es
  `rechazada motivo=sin-cerrar`; si ya estaban todas cerradas,
  `sin-cambios`: en los dos casos, para.
- Si tras el merge la linea sigue en `esperando motivo=merge-pr`, el PR se
  integro con squash o rebase y los commits del lote no estan en
  `develop`: no repitas en bucle; dile a la persona que lo mergee sin
  squash (merge commit).
- `etapa=parar`: el lote para; dile a la persona `tarea`, `motivo` y `pr`.
  Nunca lo arregles saltandote la parada.
- En modo sin puertas (`modo_revision: local`) el CLI no da paso al lote
  (`etapa=parar motivo=lote-sin-modo-local`): ahi mergea la persona; lleva
  cada tarea con `tc2 auto`.
- El CLI rechaza el lote si el entorno trae la credencial de la persona
  (`TC2_TOKEN_PERSONA`): lanzalo en una sesion sin ella. Lanza los agentes
  sin entrada por teclado (sin stdin): nadie escribe en el lote mientras
  trabaja.