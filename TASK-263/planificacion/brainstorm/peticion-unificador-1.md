# Peticion al unificador — TASK-263 (ronda 1)

- Tarea: TASK-263 — ADR: el panel como puesto de trabajo unico de la persona
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-26
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-263 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-263/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-263/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - palabra_alto_riesgo: seguridad (+2)

Los dos niveles coinciden. Por complejidad se lanzan 1 rol.

Numero final con el carril `funcionalidad`: 2 roles (el carril y `politica_carriles` solo suben el numero).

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
Decision de Carlos 2026-12-26: todo se hace desde el dashboard, nada en el terminal. La persona decide y supervisa; el agente ejecuta los pasos deterministas. Fijar en un ADR: bandeja de decisiones (aprobar o pedir cambios en planes, elecciones, troceo, ronda extra, cerrar) con Windows Hello; editor del plan; consola del agente embebida en el panel (como se lanza el agente, coste sin gasto extra, seguridad del POST de la TASK-246); alta de tareas por intencion; asignacion de personas en la vista de planificacion; y las tres entradas de proyecto desde el panel: proyecto nuevo (git init, remoto, tc2 init, identidad), proyecto existente sin tc2 (tc2 init e importar backlog) y proyecto en TaskCode legacy (tc2 actualizar --simular y --plan). Sale la lista de tareas que lo construyen y como cambian las TASK-133, 134, 136, 223 y la 2.0.0.
````

### Criterios de aceptacion

````
ADR en docs/adr/ con alternativas, decision y motivo para cada pieza (bandeja, editor de plan, consola embebida, asignacion, tres entradas de proyecto)
Recorrido de la persona de punta a punta para cada una de las tres entradas, sin abrir un terminal
Lista de tareas nuevas dadas de alta y criterios de las TASK-133, 134, 136 y 223 a reescribir, con el orden respecto a la 2.0.0
````
