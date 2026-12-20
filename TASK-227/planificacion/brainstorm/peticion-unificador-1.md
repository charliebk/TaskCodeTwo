# Peticion al unificador — TASK-227 (ronda 1)

- Tarea: TASK-227 — F9-3 parte b: aplicar y deshacer la cadena 2.x y prueba 2.0 a 2.1 \(troceo de TASK-065\)
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-20
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-227 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-227/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-227/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - dependencias: 1 dependencias (TASK-226) (+1)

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
Segunda parte de TASK-065 (F9-3), troceada por decision de Carlos (2026-12-19). Aplicar la cadena con --plan <hash> por la transaccion existente, marcador y deshacer, y paso 2 a 3 de prueba solo bajo cfg(test) con prueba de extremo a extremo. Plan de referencia: el plan-final de TASK-065, seccion Parte b.
````

### Criterios de aceptacion

````
Un proyecto en formato 2 llega a la 2.1 de prueba con --simular y --plan <hash>, sin otra intervencion, con tareas e IDs intactos (test)
Deshacer devuelve config y tareas al estado previo byte a byte y un fallo a mitad de cadena no deja nada a medias (test)
Una segunda aplicacion dice nada que hacer y no crea commits (test)
El paso de prueba solo existe en tests; la tabla real queda vacia
````
