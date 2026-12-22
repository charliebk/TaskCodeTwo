# Peticion al unificador — TASK-197 (ronda 1)

- Tarea: TASK-197 — Valor por defecto de confianza\_incluye \(IMP-2 de TASK-190\)
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-22
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-197 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-197/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-197/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles NO coinciden. Por complejidad se lanzan 2 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

Numero final con el carril `fix`: 2 roles (el carril y `politica_carriles` solo suben el numero).

## Como consolidas

1. Lee las salidas de arriba. **Si alguna falta o esta sin rellenar, sigue adelante con las que haya y escribe en el plan cual falto**: un plan con un punto de vista menos, dicho, vale mas que un plan que finge estar completo.
2. **No promedies.** Donde dos roles discrepen, el plan dice quien propone que, cual gana y por que. Un desacuerdo resuelto con una frase intermedia que no defiende nadie es la peor salida posible de este paso.
3. **Si no discrepan en nada, eso es la alarma, no la nota de calidad**: significa que los roles recibieron el mismo contexto o que alguno no hizo su trabajo. Dilo en el plan.
4. Cada afirmacion del plan que venga de un rol se atribuye a ese rol.

## Que tiene que traer el plan final

- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.
- `## Reutilizacion (Regla 4D)`: lo que ya existe y se reutiliza (fichero:linea y sus usos) y, si algo se crea nuevo, por que no sirve lo que hay. Busca todos los usos antes de proponer algo nuevo y no copies con pequenas diferencias. Sin esta seccion rellena, `tc2 approve` rechaza el plan.
- Los desacuerdos entre roles y como se resuelve cada uno.
- Riesgos aceptados y que los contiene.
- Plan de pruebas.
- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `tc2 approve`.

## Enunciado de la tarea

### Objetivo

````
Cerrar el limite aceptado en TASK-190: una orden que nombra un fichero ejecutable que no es el que corre (python -m x tools/otro.bat) se confia sin el codigo de x. Decidir y aplicar un valor por defecto de confianza_incluye (p. ej. todo el arbol versionado o los directorios de la orden) que cubra lo que se ejecuta sin romper la verificacion de PR.
````

### Criterios de aceptacion

````
Con el valor por defecto, python -m chequeo tools/otro.bat con chequeo.py cambiado da confianza=cambiado y no ejecuta nada (caso SEG en fixtures/inyeccion/casos.json)
Un PR que solo cambia codigo bajo prueba (no lo que ejecuta la orden) sigue verificandose sin volver a confiar, o el ADR F1-8 documenta por que no (decision con alternativas)
docs/ci/verificacion-reutilizable.md y la adenda TASK-190 de F1-8 describen el valor por defecto
````
