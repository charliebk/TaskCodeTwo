# Peticion de redaccion del plan — TASK-162 (ronda 1)

- Tarea: TASK-162 — Regla 4D: Tablas Markdown, eventos y estados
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
un lector de celdas y de Transiciones, una lista de eventos que comparten progreso y estimación, y los estados y carriles desde tarea::ESTADOS y Carril. (docs/auditoria-4d-2026-11-25.md, ola 12)
````

### Criterios de aceptacion

````
4D-59 (Duplicacion IMPORTANTE, crates/tc2/src/tarea/cuerpo.rs:229) corregido y comprobado contra el informe: Divergente. La tabla de Transiciones se lee de dos formas: en_pausa y ultima_fecha por posición y con ms_de_iso laxo; estimacion::real::eventos (crates/tc2/src/estimacion/real.rs:132-191) por cabecera y con segundos_de estricto. La misma fila cuenta como...
4D-60 (Duplicacion IMPORTANTE, crates/tc2/src/estimacion/real.rs:133) corregido y comprobado contra el informe: El partido de celdas de una tabla Markdown está repetido en crates/tc2/src/seleccion/tabla.rs:139-144, con variantes en plan/operacion.rs:242 y doctor/capacidades.rs:668
4D-61 (Duplicacion IMPORTANTE, crates/tc2/src/progreso/calculo.rs:70) corregido y comprobado contra el informe: La lista de eventos (commits, coste y transiciones, ordenados y sin repetir) se decide aparte de crates/tc2/src/estimacion/real.rs:265-269
4D-62 (Duplicacion IMPORTANTE, crates/tc2/src/progreso/calculo.rs:21) corregido y comprobado contra el informe: Los nombres de estado se redefinen como constantes en varios sitios (aquí, crates/tc2/src/toma/operacion.rs:47, revision/operacion.rs:38, estimacion/historico.rs:23, grafo.rs:27-29, ciclo/liberar.rs:69) y como literales en roadmap/generar.rs:102-104,...
4D-63 (Duplicacion IMPORTANTE, crates/tc2/src/seleccion/tabla.rs:17) corregido y comprobado contra el informe: CARRILES escrito a mano otra vez; la fuente es Carril::TODOS y Carril::nombre (crates/tc2/src/carril.rs:27-43)
````
