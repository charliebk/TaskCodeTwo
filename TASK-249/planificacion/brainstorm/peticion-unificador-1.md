# Peticion al unificador — TASK-249 (ronda 1)

- Tarea: TASK-249 — Aviso del hook y adenda F1-8 de quien confia \(parte b de TASK-247\)
- Tipo: fix · Complejidad declarada: simple
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-249 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-249/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-249/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **simple**
- Heuristica (1 puntos): **simple**
- Senales encontradas:
  - dependencias: 1 dependencias (TASK-248) (+1)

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
Parte b de TASK-247: verificar --hook con confianza=cambiado avisa de pedir la confianza a la persona y el ADR F1-8 recoge quien puede volver a confiar y sus limites
````

### Criterios de aceptacion

````
tc2 verificar --hook con confianza=cambiado escribe en stderr un aviso propio que pide acudir a la persona en su terminal, sin bloquear (codigo 0)
El ADR F1-8 recoge quien puede volver a confiar, con alternativas, motivo y las vias que siguen abiertas (freno al reflejo, no garantia)
````
