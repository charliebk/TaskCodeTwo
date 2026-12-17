# Peticion al unificador — TASK-212 (ronda 1)

- Tarea: TASK-212 — actualizar conserva todo y demuestra que no pierde datos
- Tipo: feature · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-17
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

- `salida-brainstorm-arquitectura-1.md` — rol arquitectura
- `salida-brainstorm-riesgos-1.md` — rol riesgos
- `salida-brainstorm-testing-1.md` — rol testing

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **alta**
- Heuristica (4 puntos): **media**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - palabra_alto_riesgo: migracion (+2)
  - dependencias: 1 dependencias (TASK-211) (+1)

Los dos niveles NO coinciden. Se lanzan 3 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

## Como consolidas

1. Lee las salidas de arriba. **Si alguna falta o esta sin rellenar, sigue adelante con las que haya y escribe en el plan cual falto**: un plan con un punto de vista menos, dicho, vale mas que un plan que finge estar completo.
2. **No promedies.** Donde dos roles discrepen, el plan dice quien propone que, cual gana y por que. Un desacuerdo resuelto con una frase intermedia que no defiende nadie es la peor salida posible de este paso.
3. **Si no discrepan en nada, eso es la alarma, no la nota de calidad**: significa que los roles recibieron el mismo contexto o que alguno no hizo su trabajo. Dilo en el plan.
4. Cada afirmacion del plan que venga de un rol se atribuye a ese rol.

## Que tiene que traer el plan final

Una seccion `## <nombre>` por viñeta, con el nombre literal que abre la viñeta y en este orden (approve busca la linea de la duracion y la seccion de reutilizacion):

- Enfoque propuesto: empieza por la linea `Duracion estimada: N min` (de la rama abierta al cierre con merge, con sus senales) y sigue con lo concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Desacuerdos entre roles, y como se resuelven: quien propone que, cual gana y por que.
- Riesgos aceptados y que los contiene: cada riesgo, el rol que lo trajo y que lo contiene.
- Plan de pruebas: tests nuevos por criterio, de 1 a 3 por criterio (si se pasa, el motivo), cada uno con la mutacion que lo pondria rojo.
- Lo que necesita decision de una persona: lo que hay que decidir antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Enunciado de la tarea

### Objetivo

````
Implementa la tabla de la TASK-211: tc2 actualizar traduce cada dato de la 0.16/0.2x a su equivalente de la 2.0 y lo que la 2.0 no usa lo guarda legible (bloque legado en el frontmatter de formato 2 y carpeta legado/ en la rama de estado taskcodetwo/tareas), y un informe demuestra campo a campo que no se pierde nada. Reutiliza migrar/formato2.rs, migrar/adopcion.rs y migrar/criterio.rs. Para un proyecto ya migrado (Topoplanet en la TASK-069a) recupera lo descartado desde el commit anterior a la migracion.
````

### Criterios de aceptacion

````
Los campos y ficheros que hoy se descartan (revision_codex, ultimo_commit_revisado, .git/taskcode/, BOARD, INDEX y el resto de la tabla de la TASK-211, mas docs/METRICAS.md, docs/registro-puertas.md y docs/doctor-deploy/ que puede escribir el plugin 0.2x) quedan traducidos o en legado, legibles por tc2, con test por cada uno; el CHANGELOG.md del proyecto no se toca (decision de Carlos, fila 71 de la adenda de F1-12)
tc2 actualizar --informe compara origen y destino (recuento y hash por tarea y por campo) y termina en 0 datos perdidos o se para con motivo; quitar un campo en la conversion lo pone en rojo (mutacion)
En un proyecto ya migrado, tc2 actualizar --informe contra el commit anterior a la migracion recupera a legado lo descartado, probado con una copia de Topoplanet
````
