# Peticion de redaccion del plan — TASK-187c (ronda 1)

- Tarea: TASK-187c — marcador y escritura hasta `fijar` (55 min; criterio 10, y 2 y 3 hasta `fijar`) (parte c de TASK-187)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-12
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
  - dependencias: 1 dependencias (TASK-187b) (+1)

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
Parte c del troceo de TASK-187 (transaccion, vuelta atras y reanudacion de tc2 actualizar (parte c de TASK-064b)), partes TASK-187a, TASK-187b, TASK-187c, TASK-187d, TASK-187e en la rama feature/task-187-transaccion-vuelta-atras-y-reanudacion-d.

- Marcador con version y escritura atomica (temporal y renombrado) [riesgos]; primera escritura antes de `construir` y **segunda escritura tras `fijar` con los SHA creados** [riesgos]; cerrojo de aplicar tomado **antes de leer el marcador** [riesgos].
- Aplicar **lee y clasifica el marcador antes de validar `--plan`** [riesgos]: esto cambia el orden que deja la parte b.
- Vuelta atras de refs, exclude, cache de subtree y carpeta: **borra ramas solo por CAS con los SHA del marcador** (si la punta no coincide, rechaza sin borrar) y **para en el primer paso que falle conservando el marcador** [riesgos]. Cache de subtree borrada tambien cuando sale bien [arquitectura].
````

### Criterios de aceptacion

````
Con el cerrojo de aplicar tomado antes de leer el marcador, escribe el marcador (version, rama y SHA previos, si anade /tareas/ a .git/info/exclude; escritura atomica con temporal y renombrado), la historia de TASK-186 y una segunda escritura del marcador con los SHA de las ramas creadas.
Un fallo hasta `fijar` lanza la vuelta atras: borra las ramas creadas solo por CAS con los SHA del marcador (si una punta ya no coincide, rechaza sin borrar), quita la linea de exclude si la anadio y borra la cache de subtree y .git/taskcodetwo/actualizar/ al final; si un paso de la vuelta atras falla, para ahi y conserva el marcador.
Tambien con exito se borra .git/subtree-cache tras el split, y un fallo de adelantar despues de crear actualizar/formato-2 la quita con la vuelta atras: 0 refs nuevas y git status limpio (MEN-2 y MEN-3 de la ronda 1 de TASK-186).
````
