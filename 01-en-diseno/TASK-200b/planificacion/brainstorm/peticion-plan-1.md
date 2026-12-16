# Peticion de redaccion del plan — TASK-200b (ronda 1)

- Tarea: TASK-200b — revert, congelacion y publicacion (parte b de TASK-200)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-16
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
  - dependencias: 1 dependencias (TASK-200a) (+1)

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
Parte b del troceo de TASK-200 (tc2 actualizar --deshacer: revert por PR y congelacion (parte c de TASK-064c)), partes TASK-200a, TASK-200b en la rama feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y.

Con el merge localizado, el revert (`merge-tree --write-tree --merge-base=<M> <punta> <M^1>` y `commit-tree`) en `actualizar/deshacer`, la congelacion por fast-forward de la rama de estado con `Congelada-por:`, la publicacion de las dos con `publicar_ramas` (con la orden a repetir) y `desmontar`; sale `esperando motivo=pr rama=actualizar/deshacer`; desaparece `sin-implementar`.
````

### Criterios de aceptacion

````
`crates/tc2/src/migrar/deshacer.rs` construye el revert sin tocar arbol de trabajo ni indice; el arbol de `actualizar/deshacer` en el bare es el de `git revert -m 1 M` sobre `origin/develop`, con `tareas/` y la config 0.16 (test `actualizar_proyecto::deshacer_revierte_y_congela_sin_borrar`)
La rama de estado avanza por fast-forward (`estado::adelantar`) un commit con el mismo arbol y el trailer `Congelada-por:`; el remoto la tiene sin force y ninguna ref de `for-each-ref` desaparece; `actualizar/formato-2` sigue en su SHA
Repetir `--deshacer` solo republica, sin un segundo commit de congelacion (test `deshacer::tests::repetir_solo_republica`); tras `--deshacer`, `tareas/.git` no existe y HEAD esta en `develop`
`publicar_ramas` recibe la orden a repetir (`REF_OCUPADA`, `RAMA_REMOTA_DIVERGE`, `PUBLICACION_A_MEDIAS` con `{orden}`) y `esperando_pr` se generaliza a `pr_pendiente`; desaparece `sin-implementar`
````
