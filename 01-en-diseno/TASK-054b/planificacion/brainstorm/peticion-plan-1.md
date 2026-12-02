# Peticion de redaccion del plan — TASK-054b (ronda 1)

- Tarea: TASK-054b — orden finish (parte b de TASK-054)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-02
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
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - dependencias: 1 dependencias (TASK-054a) (+1)
  - criterios_aceptacion: 5 criterios (umbral: 5) (+1)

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
Parte b del troceo de TASK-054 (F7-1 finish: merge en develop por la cola cuando pasan las puertas), partes TASK-054a, TASK-054b en la rama feature/task-054-f7-1-finish-merge-en-develop-por-la-cola.

`terminar/mod.rs`, brazo en `lib.rs`, extraccion de la guarda de `review`, `con_worktree` en `pub(crate)`, convergencia al repetir. Tests T1, T2, T4 y T5. Depende de la parte a.


**Suposiciones no verificadas:** que GitHub rechaza el merge REST cuando `develop` exige cola; como usa `gitlab::estado_puertas` (`gitlab.rs:681+`) `modelo.checks`; que la guarda de `review` se extrae sin cambiar su salida (lo confirman `tests/revision.rs`); si la documentacion del plugin lista las ordenes de `tc2` y hay que anadir `finish`.
````

### Criterios de aceptacion

````
Con `estado-puertas` en `rechazada` (check en rojo) `tc2 finish TASK-NNN` sale `rechazada`, no llama a `merge-pr` y la tarea sigue `en-revision` (test T1)
Con `estado-puertas` en `esperando` (falta aprobacion u otro check) `tc2 finish` sale `esperando`, sin `merge-pr` ni escritura (test T2)
En verde, `merge-pr` recibe el `sha` evaluado; la tarea queda `terminada` con `ROADMAP.md` en el mismo commit, el worktree quitado, la rama conservada en `origin` y `develop` al dia (test T4 en `crates/tc2/tests/terminar.rs`)
Repetir `tc2 finish` tras un merge ya hecho converge a `sin-cambios` sin volver a mergear (test T5)
`cargo xtask verificar` (perfil rapida) en verde
````
