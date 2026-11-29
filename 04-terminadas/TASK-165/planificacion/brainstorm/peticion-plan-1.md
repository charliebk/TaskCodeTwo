# Peticion de redaccion del plan — TASK-165 (ronda 1)

- Tarea: TASK-165 — Regla 4D: init, desinstalar y doctor
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-11-28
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
  - criterios_aceptacion: 6 criterios (umbral: 5) (+1)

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
Accion, Paso y Hecho compartidos, avisos de hooks en un ayudante, un solo envoltorio del fallo de publicar con su test y los restos de doctor. (docs/auditoria-4d-2026-11-25.md, ola 15)
````

### Criterios de aceptacion

````
4D-75 (Duplicacion IMPORTANTE, crates/tc2/src/init/mod.rs:188) corregido y comprobado contra el informe: Caso A7-01, parcial. Siguen copiados entre init y desinstalar los métodos de Accion (init/mod.rs:188-226 frente a crates/tc2/src/desinstalar/mod.rs:213-251), impl Paso (:269-280 frente a :303-314) y struct Hecho (:292-308 frente a :328-344); el plan de...
4D-76 (Diluvio MENOR, crates/tc2/src/init/mod.rs:228) corregido y comprobado contra el informe: Caso A7-08, abierto. linea() y json() repiten extra y comun(); desinstalar/mod.rs:264-276 ya lo resuelve
4D-77 (Duplicacion IMPORTANTE, crates/tc2/src/desinstalar/maquina.rs:483) corregido y comprobado contra el informe: El bloque de avisos de hooks (hooks_con_tc2 y Accion ajeno con motivo nombra-tc2) está copiado en crates/tc2/src/desinstalar/proyecto.rs:338-348
4D-78 (Desviacion MENOR, crates/tc2/src/init/aplicar.rs:160) corregido y comprobado contra el informe: Si falla publicar, el diagnóstico se envuelve dos veces en FALLO_AL_APLICAR (init/mod.rs:451 y :499-503) y stderr repite el mensaje; ningún test cubre ese fallo
4D-79 (Diluvio MENOR, crates/tc2/src/doctor/plataforma.rs:301) corregido y comprobado contra el informe: Vuelve a buscar la lectura de RAMA_CHECKS que ya se buscó en :277-282
4D-80 (Diluvio MENOR, crates/tc2/src/doctor/recursos.rs:41) corregido y comprobado contra el informe: Casos A5-11 y A5-12, abiertos. Dos enums Estado con un match que traduce (doctor/mod.rs:55-64) y los dos bucles de skills y agentes (recursos.rs:162-190)
````
