# Peticion al unificador — TASK-254 (ronda 1)

- Tarea: TASK-254 — init --aplicar-puertas lee los checks del segundo padre del merge commit \(parte a de TASK-205\)
- Tipo: fix · Complejidad declarada: simple
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-254 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-254/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-254/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **simple**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)

Los dos niveles coinciden. Por complejidad se lanzan 1 rol.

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
Parte a del troceo de TASK-205. preparar_puertas y puertas_de_rama (plataforma/github.rs) leen los check-runs de la cabeza de develop; tras mergear un PR con merge commit esa cabeza no tiene checks y init --aplicar-puertas sale puertas-sin-origen (en el E2E de TASK-195b se esquivo con un fast-forward). Un helper comun lee la cabeza y, si es un merge de dos padres, tambien el segundo padre directo, nunca historia anterior (guarda D2 de F1-8).
````

### Criterios de aceptacion

````
tc2 init --aplicar-puertas reconoce los checks de un develop integrado con merge commit leyendo solo el segundo padre directo de la cabeza, con test http_mock y un test cuya mutacion (bajar mas por la historia) da rojo
preparar_puertas y puertas_de_rama (doctor) usan el mismo helper; Endpoint::CheckRunsDeRama sin uso se borra
````
