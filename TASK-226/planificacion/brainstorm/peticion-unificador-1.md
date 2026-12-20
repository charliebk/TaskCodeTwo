# Peticion al unificador — TASK-226 (ronda 1)

- Tarea: TASK-226 — F9-3 parte a: registro de pasos, FORMATO\_ACTUAL y planificacion de la cadena 2.x \(troceo de TASK-065\)
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-20
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-226 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-226/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-226/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - dependencias: 1 dependencias (TASK-064c) (+1)

Los dos niveles NO coinciden. Por complejidad se lanzan 2 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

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
Primera parte de TASK-065 (F9-3), troceada por decision de Carlos (2026-12-19). Registro ordenado de pasos N a N+1 sobre el formato de la config, constante config::FORMATO_ACTUAL y planificacion de la cadena con --simular, sin escribir. Plan de referencia: el plan-final de TASK-065, seccion Parte a.
````

### Criterios de aceptacion

````
Un proyecto en formato N planifica todos los pasos intermedios en orden hasta FORMATO_ACTUAL y un hueco en la tabla es error (test)
--simular informa de los pasos sin escribir nada y da el mismo hash en dos llamadas (test)
En la version actual dice nada que hacer y no escribe (test)
Un formato mayor que FORMATO_ACTUAL sigue rechazandose sin tocar nada y un proyecto 0.16 sigue la ruta 0.16 a 2.0 (test de regresion)
````
