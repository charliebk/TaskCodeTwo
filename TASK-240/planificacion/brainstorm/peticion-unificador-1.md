# Peticion al unificador — TASK-240 (ronda 1)

- Tarea: TASK-240 — F11-4a Servidor local de tc2 panel: puerto libre, seguridad y pagina estatica
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-21
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-240 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-240/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-240/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - dependencias: 2 dependencias (TASK-129, TASK-130) (+2)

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
Parte a de la TASK-132 (troceada por la regla de una hora; plan en tareas/TASK-132/planificacion/plan-final.md, seccion Troceo, Parte a): tc2 panel sin --json arranca un servidor local std::net que sirve una pagina estatica embebida con las pestanas Dashboard y Planificacion.
````

### Criterios de aceptacion

````
tc2 panel abre el navegador en http://127.0.0.1:<puerto> con las pestanas Dashboard y Planificacion (test con el navegador sustituido); si el navegador falla, avisa con la URL y sigue
Dos paneles de dos proyectos arrancan a la vez sin choque de puerto, cada uno en un puerto libre que se muestra al arrancar (test); con --puerto N ocupado falla con motivo
Solo escucha en 127.0.0.1, solo GET/HEAD (405), valida Host/Origin y token con cookie nombrada por puerto, y una conexion ociosa no bloquea a las demas (test)
La pagina va embebida en el ejecutable, funciona sin Node y sin red en tiempo de ejecucion, con tema claro y oscuro y CSP default-src self
````
