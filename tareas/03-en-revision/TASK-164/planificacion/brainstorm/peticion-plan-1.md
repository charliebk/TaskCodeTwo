# Peticion de redaccion del plan — TASK-164 (ronda 1)

- Tarea: TASK-164 — Regla 4D: Seleccion
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-11-27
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
  - criterios_aceptacion: 5 criterios (umbral: 5) (+1)

Los dos niveles coinciden. Se lanzan 1 rol.

## Que tiene que traer el plan final

- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.
- Lo que el rol no cubrio, contrastado contra los criterios de aceptacion.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Riesgos aceptados y que los contiene.
- Plan de pruebas.
- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es el plan.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.

## Enunciado de la tarea

### Objetivo

````
avisos de ilegibles sin --plugin, agentes del proyecto, el test de orden del catálogo que de verdad repite la selección y comentarios al día. (docs/auditoria-4d-2026-11-25.md, ola 14)
````

### Criterios de aceptacion

````
4D-70 (Duplicacion IMPORTANTE, crates/tc2/src/seleccion/catalogo.rs:227) corregido y comprobado contra el informe: Caso A5-01, parcial. Sin --plugin, los skills ilegibles de inventario::leer no llegan a avisos (crates/tc2/src/seleccion/orden.rs:121-131)
4D-71 (Desviacion MENOR, crates/tc2/src/seleccion/orden.rs:124) corregido y comprobado contra el informe: Caso A5-04, abierto. Los agentes del proyecto siguen sin entrar en el catálogo
4D-72 (Disfraz IMPORTANTE, crates/tc2/src/seleccion/mod.rs:1113) corregido y comprobado contra el informe: El comentario promete repetir la selección con el catálogo en otro orden, pero solo compara Catalogo::nuevo(rs) con cat; una seleccion que dependa del orden sigue en verde. El vector hash (:1072, :1111) se rellena y no se lee. Absorbe A5-13
4D-73 (Disfraz MENOR, crates/tc2/tests/seleccion.rs:96) corregido y comprobado contra el informe: 7 de los 10 estratos solo se comparan con la tabla dorada generada por el propio código (crates/tc2/tests/fixtures/seleccion-taskcodetwo/tabla.md), con la columna de comprobación a mano vacía: es caracterización, no corrección
4D-74 (Desviacion MENOR, crates/tc2/src/tarea/modelo.rs:65) corregido y comprobado contra el informe: Caso A3-07, abierto. El comentario dice que el modelo no tiene el roles ampliado de F1-15, y sí lo tiene (modelo.rs:283-301)
````
