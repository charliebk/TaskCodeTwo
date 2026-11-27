# Peticion de redaccion del plan — TASK-160 (ronda 1)

- Tarea: TASK-160 — Regla 4D: tests/comun, lanzadores y fotos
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
  - criterios_aceptacion: 9 criterios (umbral: 5) (+1)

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
un lanzador con partes de Output, es_hora, tarea, bloque/leer2, fotos de carpeta y git y Fixture::preparar desde comun; espera con plazo común; fuera el test repetido. (docs/auditoria-4d-2026-11-25.md, ola 10)
````

### Criterios de aceptacion

````
4D-42 (Duplicacion IMPORTANTE, crates/tc2/tests/tablero.rs:27) corregido y comprobado contra el informe: El lanzador que devuelve (código, stdout, stderr) se repite con pequeñas diferencias en siete ficheros: crates/tc2/tests/siguiente.rs:18-38, frescura.rs:38-52, progreso.rs:20-23, roadmap.rs:22-29, estimacion.rs:200-203, doctor.rs:132-150 y...
4D-43 (Duplicacion IMPORTANTE, crates/tc2/tests/convivencia_016.rs:137) corregido y comprobado contra el informe: Lanza tc2 en línea en vez de comun::lanzar (crates/tc2/tests/comun/lanzador.rs:36-43)
4D-44 (Duplicacion IMPORTANTE, crates/tc2/tests/tablero.rs:134) corregido y comprobado contra el informe: La clausura es_hora es idéntica a la de crates/tc2/tests/frescura.rs:65-75
4D-45 (Duplicacion IMPORTANTE, crates/tc2/tests/recursos.rs:93) corregido y comprobado contra el informe: tarea() de prueba copia comun::tareas::tarea (crates/tc2/tests/comun/tareas.rs:51-60), también en tablero.rs:49-58
4D-46 (Duplicacion IMPORTANTE, crates/tc2/tests/estimacion.rs:215) corregido y comprobado contra el informe: bloque es idéntico a estimacion de crates/tc2/tests/toma.rs:507-511, y leer2 (estimacion.rs:221-226) a tarea.rs:113-118
4D-47 (Duplicacion IMPORTANTE, crates/tc2/tests/recursos.rs:373) corregido y comprobado contra el informe: Las fotos de test siguen fuera de comun. huella_carpeta y recorrer (crates/tc2/tests/convivencia_016.rs:78-94) reimplementan comun::instantanea, ya con diferencias; y la foto de git (for-each-ref, worktree list, status) de Fixture::huella...
4D-48 (Duplicacion IMPORTANTE, crates/tc2/tests/aprobar.rs:546) corregido y comprobado contra el informe: Caso A8-16, parcial. plan_approve_review_usan_la_seleccion repite paso a paso Fixture::preparar (crates/tc2/tests/comun/remoto.rs:81-96)
4D-49 (Duplicacion IMPORTANTE, crates/tc2/tests/progreso.rs:442) corregido y comprobado contra el informe: Bucle try_wait con plazo y sleep, la misma lógica que proceso::esperar_con_plazo (crates/tc2/src/proceso.rs:32-51). Pendiente anotado en TASK-150
4D-50 (Diluvio MENOR, crates/tc2/tests/identidades.rs:364) corregido y comprobado contra el informe: iso_formatea_como_github repite el test de fecha::instante de crates/tc2/src/fecha.rs:51-56
````
