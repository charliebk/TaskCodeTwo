# Peticion al unificador — TASK-131 (ronda 1)

- Tarea: TASK-131 — F11-3 Coste por tarea: tarifas por modelo configurables y desglose de entrada, salida y cache
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-21
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-131 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-131/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-131/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (4 puntos): **media**
- Senales encontradas:
  - etiquetas_adicionales: 3 etiquetas (2 mas alla de la primera) (+2)
  - dependencias: 2 dependencias (TASK-130, TASK-058a) (+2)

Los dos niveles coinciden. Por complejidad se lanzan 2 roles.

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
El panel de referencia de Topoplanet estima el coste con un precio por millon y modelo (precios.toml, equivalente en precio de API) porque la 0.16 guarda un solo total de tokens por fase. Con los tokens por tipo que mide F8-1, el coste pasa a ser exacto.

Tarea F11-3 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).
````

### Criterios de aceptacion

````
Tarifas por modelo en .taskcode/config.yml, con la tarifa publica de la API como valor por defecto
Coste por tarea y por fase con desglose de entrada, salida, escritura y lectura de cache cuando existe, y estimacion marcada como tal cuando solo hay un total (test)
El coste del proyecto es la suma exacta de las tareas (test)
````
