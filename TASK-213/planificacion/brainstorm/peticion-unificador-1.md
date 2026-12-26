# Peticion al unificador — TASK-213 (ronda 1)

- Tarea: TASK-213 — Estudio y prototipo del dashboard del panel con datos reales
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-26
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-213 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-213/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-213/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - dependencias: 1 dependencias (TASK-129) (+1)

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
Antes de construir el panel en Vue, estudiar como mostrar los datos del proyecto para un dashboard profesional (decision de Carlos 2026-12-17: estadistica, visualizacion y avance del proyecto son lo mas importante; prototipo visual antes de escribir Vue). Propuestas de indicadores y graficas: avance por hito, burn-up y burn-down, ritmo de 7 y 28 dias, flujo acumulado, lead time y cycle time, coste por fase y por modelo, prevision de fin con intervalo y carga por persona, sobre los datos reales de Topoplanet y de TaskCodeTwo. Carlos elige y su eleccion reescribe los criterios de las TASK-133 y TASK-134.
````

### Criterios de aceptacion

````
Documento en docs/ con cada vista propuesta: que pregunta responde, de que datos sale (contrato de la TASK-129) y por que esa grafica
Prototipo navegable con datos reales de Topoplanet y TaskCodeTwo, publicado como artifact privado para que Carlos lo revise
Eleccion de Carlos anotada y criterios de TASK-133 y TASK-134 reescritos con ella
````
