# Peticion de redaccion del plan — TASK-040 (ronda 1)

- Tarea: TASK-040 — F4-5 Punto de relevo
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-arquitectura` — lanzalo con el agente de ese mismo nombre
- Quien orquesta vuelca tu respuesta en: `../plan-final.md`

**Esta tarea se planifica con un solo rol y no hay unificador**: tu respuesta ES el plan final. Redactala con las secciones de abajo; quien orquesta la vuelca tal cual en `plan-final.md` (tu no escribes ficheros), sin salida intermedia que consolidar.

## Tu pregunta

> Dado lo que ya existe, ¿donde encaja este cambio y que forma tiene?

## Que miras

- Los modulos y ficheros que ya resuelven algo parecido, para extenderlos en vez de duplicarlos.
- Que se crea nuevo, que se extiende y en que orden se construye.
- Los limites que el cambio cruza: contratos publicos, formatos de fichero, esquemas.
- El precedente interno mas cercano: como se resolvio la ultima vez un problema de esta forma.

## Que NO miras

Que lo mires solo tu no te autoriza a cubrirlo todo: lo que queda fuera de tu pregunta no se mira, pero se DICE. Anota en el plan lo que no cubres, para que quien lo apruebe sepa que ese lado no se ha revisado:

- Como se prueba (es del rol de testing).
- Por donde se rompe (es del rol de riesgos).
- Las reglas de negocio (son del rol de dominio).

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (3 puntos): **simple**
- Senales encontradas:
  - dependencias: 3 dependencias (TASK-039, TASK-064c, TASK-217b) (+3)

Los dos niveles coinciden. Se lanzan 1 rol.

## Que tiene que traer el plan final

Una seccion `## <nombre>` por viñeta, con el nombre literal que abre la viñeta y en este orden (approve busca la linea de la duracion y la seccion de reutilizacion):

- Enfoque propuesto: empieza por la linea `Duracion estimada: N min` (de la rama abierta al cierre con merge, con sus senales) y sigue con lo concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Lo que el rol no cubrio: contrastado contra los criterios de aceptacion.
- Riesgos aceptados y que los contiene: cada riesgo, el rol que lo trajo y que lo contiene.
- Plan de pruebas: tests nuevos por criterio, de 1 a 3 por criterio (si se pasa, el motivo), cada uno con la mutacion que lo pondria rojo.
- Lo que necesita decision de una persona: lo que hay que decidir antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es el plan.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.

## Enunciado de la tarea

### Objetivo

````
Punto de relevo: TaskCodeTwo pasa a desarrollarse con la 2.0

Tarea F4-5 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F4-4, F9-2.

Estrategia de Carlos (2026-12-18, patron estrangulador; ver docs/plan/PLAN-CIERRE.md): esta tarea migra ESTE repo a tc2 antes de la 2.0.0, tras la convivencia (TASK-217); desde ahi el panel y los arreglos que queden se hacen ya con tc2. Quitar cualquier indicio de TaskCode legacy lo hace esta tarea, no tc2: tc2 da las ordenes `git rm` y esta tarea las ejecuta en un commit, limpia `.claude/` a mano y comprueba que no queda rastro. Ya no depende del piloto de Topoplanet (TASK-069b), que pasa a despues de la 2.0.0.
````

### Criterios de aceptacion

````
Las tareas pendientes de TaskCodeTwo, migradas con `actualizar` y trabajadas con la 2.0
Cumple lo que pide la tarea F4-5 del plan y los requisitos que cita
`tc2 actualizar --informe` en `perdidos=0` y `tc2 desinstalar --taskcode --proyecto --desde <sha>` aplicado, con las ordenes `git rm` ejecutadas en un commit en `develop` y `.claude/` sin hooks ni status line de la 0.23
Busqueda final sin rastro de TaskCode legacy en el repo (salvo historial y `legado/`); las tareas siguientes se hacen con tc2
````
