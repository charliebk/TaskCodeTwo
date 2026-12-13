# Peticion al unificador — TASK-190 (ronda 1)

- Tarea: TASK-190 — Confianza de verificar con cierre vacio: fallar cerrado (F9-6 N1)
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-13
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
La auditoria externa F9-6 (docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, N1, ALTO, reproducido) muestra que tc2 confiar acepta una orden cuyo cierre de ficheros sale vacio (python -m x, cargo xtask, npm test, un .exe versionado) y despues tc2 verificar ejecuta codigo cambiado por un PR con confianza=confiado. Hacer que la confianza falle cerrada.
````

### Criterios de aceptacion

````
tc2 confiar rechaza una orden con cierre vacio salvo que confianza_incluye declare los ficheros (test en tests/verificar.rs)
El caso N1 de la auditoria (python -m chequeo con chequeo.py cambiado) da confianza=cambiado y no ejecuta nada (caso SEG en fixtures/inyeccion/casos.json)
Un fichero versionado nombrado por la orden se hashea sea cual sea su extension (tests/verificar.rs)
````
