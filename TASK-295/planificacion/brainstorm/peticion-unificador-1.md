# Peticion al unificador — TASK-295 (ronda 1)

- Tarea: TASK-295 — ADR: confirmar approve y finish desde el movil cuando se trabaja en remote control
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-30
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-295 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-295/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-295/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles coinciden. Por complejidad se lanzan ningun rol.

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
Peticion de Carlos (2026-12-30): cuando trabaja con Claude Code en remote control desde el movil no esta delante del PC y no puede hacer el gesto de Windows Hello de --confirmar so. Decidir como confirmar approve y finish desde el movil sin rebajar RR-04 (el agente no aprueba ni cierra): comparar al menos la llave de acceso del movil como autenticador FIDO2 por QR/Bluetooth (hybrid de Windows Hello), una confirmacion firmada en el movil (app o pagina con WebAuthn) y una aprobacion por GitHub movil, con su amenaza (quien puede forzar el gesto), coste cero y lo que exige en la maquina.
````

### Criterios de aceptacion

````
ADR en docs/adr/ con las alternativas, su modelo de amenaza frente a RR-04 y la decision
PoC minima de la alternativa elegida medida en esta maquina con el movil de Carlos, o motivo para no hacerla
Tareas de implementacion dadas de alta con su orden
````
