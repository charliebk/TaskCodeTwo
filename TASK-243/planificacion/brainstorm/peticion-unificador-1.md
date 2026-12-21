# Peticion al unificador — TASK-243 (ronda 1)

- Tarea: TASK-243 — F11-3b Coste por tarea en tc2 panel --json
- Tipo: feature · Complejidad declarada: simple
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-21
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-243 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-243/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-243/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **simple**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - dependencias: 1 dependencias (TASK-242) (+1)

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
Parte b de la TASK-131 (troceada por la regla de una hora; plan en tareas/TASK-131/planificacion/plan-final.md, seccion Troceo, Parte b): tc2 panel --json expone el coste de metricas::coste en tareas[].coste y en coste raiz, solo aditivo al contrato v1.
````

### Criterios de aceptacion

````
tc2 panel --json da tareas[].coste por fase (modelo, tokens, usd_micro, exacto, estimado) y un coste raiz con el total, equivalente_api y fuente_tarifa (test)
El total raiz es la suma exacta de las tareas y los campos existentes del contrato v1 no cambian (test)
Adenda al ADR F11-1 que nombra metricas::coste como dueno de los campos nuevos
````
