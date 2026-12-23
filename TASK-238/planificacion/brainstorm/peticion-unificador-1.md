# Peticion al unificador — TASK-238 (ronda 1)

- Tarea: TASK-238 — la CI reconoce las ramas chore de las tareas
- Tipo: fix · Complejidad declarada: simple
- Carril: riesgo-alto
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-238 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-238/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-238/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos
- `TASK-238/planificacion/brainstorm/salida-brainstorm-testing-1.md` — testing
- `TASK-238/planificacion/brainstorm/salida-brainstorm-dominio-1.md` — dominio

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **simple**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - dependencias: 1 dependencias (TASK-233) (+1)

Los dos niveles coinciden. Por complejidad se lanzan 1 rol.

Numero final con el carril `riesgo-alto`: 4 roles (el carril y `politica_carriles` solo suben el numero).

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
Que carril.yml y revision-ia.yml casen las ramas chore/task-NNN-* del tipo chore que añadio la TASK-233, sacado de ella porque tocar .github sube el carril a riesgo-alto.
````

### Criterios de aceptacion

````
Los regex de rama de tarea de .github/workflows/carril.yml y revision-ia.yml (dos sitios) y docs/ci/carril.md incluyen chore.
Un test de lint en crates/tc2/tests/carril.rs comprueba que esos regex cubren todos los TIPOS salvo release; quitar chore de un regex lo pone en rojo.
````
