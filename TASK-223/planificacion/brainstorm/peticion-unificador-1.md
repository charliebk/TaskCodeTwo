# Peticion al unificador — TASK-223 (ronda 1)

- Tarea: TASK-223 — Panel de trabajo: aprobar y cerrar desde el panel, una a una o por lotes
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-21
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-223 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-223/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-223/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - dependencias: 1 dependencias (TASK-129) (+1)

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
Que la persona apruebe planes y cierre tareas (merge del PR y finish) con un boton en su panel local, sin escribir en la terminal y sin perder RR-04: el panel lo arranca la persona en su maquina, en un puerto libre, con su identidad, y cada accion exige una confirmacion personal que el agente no puede imitar (p. ej. Windows Hello). Incluye una bandeja Pendiente de ti con seleccion multiple para aprobar o cerrar un lote de tareas con una sola confirmacion, de modo que las secuencias automaticas solo paren en las dos puertas humanas, agrupadas. Decision de Carlos 2026-12-19; el ADR de la TASK-129 debe recogerla.
````

### Criterios de aceptacion

````
El panel muestra la bandeja Pendiente de ti con las tareas en approve y en merge-pr leidas de la rama de estado
Aprobar y Cerrar ejecutan approve y finish con la identidad de la persona; con la identidad de agente o sin confirmacion personal se rechazan (test)
Una peticion HTTP local hecha sin la confirmacion personal (como la haria un agente con curl) no aprueba ni cierra nada (test)
Aprobar o cerrar un lote de N tareas pide una sola confirmacion y deja N commits de approve o finish
````
