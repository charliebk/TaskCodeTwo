# Peticion de redaccion del plan — TASK-186 (ronda 1)

- Tarea: TASK-186 — historia de la rama de estado de tc2 actualizar (parte b de TASK-064b)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-11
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
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - dependencias: 1 dependencias (TASK-064b) (+1)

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
Parte b del troceo de TASK-064b, que ya es parte de TASK-064 y no se puede trocear con taskctl; lo decidio Carlos el 2026-12-11. migrar/historia.rs construye con plumbing (subtree split, commit-tree sobre un indice temporal, la escritura por lotes de TASK-127) los commits de la rama de estado y de actualizar/formato-2, sin switch ni montaje. El plan esta en tareas/01-en-diseno/TASK-064b/planificacion/plan-final.md.
````

### Criterios de aceptacion

````
En un repo real, historia da los SHA del split (taskcodetwo/tareas, huerfana, solo tareas/), del aplanado (solo renombres, con el trailer Migrado-desde: <sha>) y del commit de formato 2; dos ejecuciones sobre la misma base dan los mismos arboles.
La rama actualizar/formato-2 sale de commit-tree sobre el arbol de la base sin tareas/, con el .gitignore y la config de formato 2, y no mueve la rama de la persona.
taskcodetwo/tareas solo avanza por fast-forward, con estado::transaccion::adelantar pasada a pub(crate), sin copiarla y sin abrir update-ref sobre refs/heads.
Sin git subtree instalado, sale un error claro antes de escribir nada.
````
