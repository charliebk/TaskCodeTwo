# Peticion de redaccion del plan — TASK-168 (ronda 1)

- Tarea: TASK-168 — Regla 4D: Menores de codigo
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-11-29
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
  - criterios_aceptacion: 10 criterios (umbral: 5) (+1)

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
cabeceras y esquema de hallazgos, envoltorios que reenvían, ayudantes ya existentes en inventario y lib, --json en cualquier posición y ExitCode desde Resultado. (docs/auditoria-4d-2026-11-25.md, ola 18)
````

### Criterios de aceptacion

````
4D-95 (Desviacion MENOR, crates/tc2/src/hallazgos/mod.rs:11) corregido y comprobado contra el informe: Caso A2-07, abierto. La cabecera sigue diciendo versión 2 (el esquema crates/tc2/esquemas/hallazgos.schema.json:3 es la 3), eso es de F6-6 y la línea de veredicto sin tope
4D-96 (Desviacion MENOR, crates/tc2/src/hallazgos/mod.rs:949) corregido y comprobado contra el informe: Caso A2-08, abierto. El esquema exige hallazgos y validar_con acepta una respuesta solo con cierres
4D-97 (Diluvio MENOR, crates/tc2/src/hallazgos/orden.rs:255) corregido y comprobado contra el informe: Caso A2-09, abierto. Siete brazos idénticos
4D-98 (Diluvio MENOR, crates/tc2/src/alta.rs:545) corregido y comprobado contra el informe: Caso A3-09, abierto. Envoltorio que solo reenvía a estado::tareas
4D-99 (Desviacion MENOR, crates/tc2/src/recursos.rs:13) corregido y comprobado contra el informe: Caso A5-05, abierto. La cabecera dice que init, start y seleccionar usan evaluar_recursos; solo lo llama doctor y Momento::Init no se construye
4D-100 (Diluvio MENOR, crates/tc2/src/inventario.rs:1196) corregido y comprobado contra el informe: Caso A5-14, abierto. Cuatro bloques en línea iguales al ayudante incidencias (:1403-1405)
4D-101 (Diluvio MENOR, crates/tc2/src/solape.rs:405) corregido y comprobado contra el informe: Caso A6-08, abierto. Función que solo reenvía a tablero::sanear
4D-102 (Diluvio MENOR, crates/tc2/src/lib.rs:360) corregido y comprobado contra el informe: Caso A8-14, abierto. Siete bloques current_dir aunque existe tablero::carpeta_actual (tablero.rs:811-816)
4D-103 (Diluvio MENOR, crates/tc2/src/lib.rs:140) corregido y comprobado contra el informe: Caso A8-21, abierto. 25 veces con_json(resto); además --json solo se acepta primero en lib.rs:124-134 y con_json lo acepta en cualquier posición
4D-104 (Desviacion MENOR, crates/tc2/src/main.rs:34) corregido y comprobado contra el informe: Caso A11-05, abierto. ExitCode escritos a mano en :34 y :75 en vez de Resultado::codigo
````
