# Peticion al unificador — TASK-256 (ronda 1)

- Tarea: TASK-256 — Fricciones del ciclo halladas en las TASK-236 a 238
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-24
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-256 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-256/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-256/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - criterios_aceptacion: 5 criterios (umbral: 5) (+1)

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
Corregir las fricciones 37 a 41 de la lista de hallazgos para la 210, encontradas al cerrar las TASK-236, 237 y 238, antes del piloto final (TASK-092).
````

### Criterios de aceptacion

````
tc2 start rechaza una tarea sin plan aprobado (en-diseno o replanificada) con un motivo claro y sin cambiarla de estado (test)
plan o start avisan cuando la tarea toca .github/workflows de que la rama la sube la persona porque la App del agente no tiene permiso workflows (test)
el rechazo con motivo=identidad dice como lanzar tc2 identidad con TC2_TOKEN_PERSONA en el terminal de la persona (test)
plan guardar de plan-final.md avisa si falta la seccion Reutilizacion (Regla 4D) rellena, antes de que la persona lance approve (test)
en la ronda 2 de una revision local, el diagnostico de review y la guia dan los pasos completos para pasar los abiertos (revisoras --detalle, hallazgos abiertos, validar --abiertos, veredicto --ronda) (test)
````
