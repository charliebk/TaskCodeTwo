# Peticion al unificador — TASK-230 (ronda 1)

- Tarea: TASK-230 — doctor parte c: atajo de las guias y test de revisado\_en\_ci \(troceo de TASK-210\)
- Tipo: fix · Complejidad declarada: simple
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-20
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-230 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-230/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-230/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **simple**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - dependencias: 1 dependencias (TASK-229) (+1)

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
Troceo de TASK-210 por decision de Carlos (2026-12-19). Parte 210c: criterios 4 y 5 de TASK-210; toca las mismas guias que la parte b, asi que va despues. Plan de referencia: el plan-final de TASK-210, seccion Troceo.
````

### Criterios de aceptacion

````
El Atajo de docs/guia.md y docs/guia.en.md dice que en modo_revision: local /auto para tambien en el merge de la persona (MEN-3 de calidad de TASK-209e)
Test del atajo de idempotencia de revisado_en_ci en finish: informe Ci verde ya guardado, tarea aun en-revision y plataforma Nada cierra; anularlo da rojo (MEN-1 de rust de TASK-209d)
````
