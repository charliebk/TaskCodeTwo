# Peticion al unificador — TASK-203 (ronda 1)

- Tarea: TASK-203 — Revisoras duplicadas en local con taskcode-plugin y taskcodetwo instalados a la vez
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-17
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

(ninguna: esta tarea no lanza brainstorm, ver el bloque de complejidad)

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles coinciden. Se lanzan ningun rol.

## Como consolidas

No hay salidas de brainstorm que consolidar: redacta el plan directamente a partir del enunciado. Deja dicho en el plan que se redacto sin brainstorm y por que (el numero de roles sale del lookup de complejidad, no de un descuido).

## Que tiene que traer el plan final

Una seccion `## <nombre>` por viñeta, con el nombre literal que abre la viñeta y en este orden (approve busca la linea de la duracion y la seccion de reutilizacion):

- Enfoque propuesto: empieza por la linea `Duracion estimada: N min` (de la rama abierta al cierre con merge, con sus senales) y sigue con lo concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Riesgos aceptados y que los contiene: cada riesgo, el rol que lo trajo y que lo contiene.
- Plan de pruebas: tests nuevos por criterio, de 1 a 3 por criterio (si se pasa, el motivo), cada uno con la mutacion que lo pondria rojo.
- Lo que necesita decision de una persona: lo que hay que decidir antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Enunciado de la tarea

### Objetivo

````
Hallazgo de riesgos en el diseno de TASK-202: sin --plugin, de_instalados (seleccion/catalogo.rs) suma las revisoras de los dos plugins y casar (seleccion/mod.rs) no deduplica por nombre; con 2 dominios n=4>3 y S09 sustituye las especificas por la generica. Decision de Carlos (2026-12-15): tarea aparte; la CI no se ve afectada porque pasa --plugin.
````

### Criterios de aceptacion

````
Con los dos plugins instalados (fixture con ambos en de_instalados), tc2 revisoras elige cada revisora una sola vez, con preferencia por taskcodetwo, y n cuenta revisoras distintas (test en crates/tc2/tests/revisoras.rs)
Con un solo plugin instalado, la seleccion no cambia respecto a hoy (tests existentes de seleccion en verde)
````
