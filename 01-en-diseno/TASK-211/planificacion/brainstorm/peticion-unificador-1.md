# Peticion al unificador — TASK-211 (ronda 1)

- Tarea: TASK-211 — Inventario sin perdida de TaskCode 0.16/0.2x hacia la 2.0
- Tipo: feature · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-17
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

- `salida-brainstorm-arquitectura-1.md` — rol arquitectura
- `salida-brainstorm-riesgos-1.md` — rol riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (3 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - palabra_alto_riesgo: migracion (+2)

Los dos niveles NO coinciden. Se lanzan 2 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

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
Antes de sustituir TaskCode actual por TaskCodeTwo hay que saber todo lo que deja la 0.16/0.2x en un proyecto y a donde va cada dato en la 2.0, sin perder ninguno (decision de Carlos 2026-12-17: conservar y traducir; lo que la 2.0 no usa queda legible en un bloque legado). Hoy tc2 actualizar descarta revision_codex y ultimo_commit_revisado (migrar.rs), la desinstalacion borra .git/taskcode/ y BOARD, INDEX y CHANGELOG no se tratan. Inventario de tareas (frontmatter, cuerpo, revision/, planificacion/, archivadas), .taskcode/config.yml, .git/taskcode/*, logs/, ROADMAP, BOARD, INDEX, CHANGELOG, hooks y status line, con su destino. Adenda del ADR docs/adr/F1-12-actualizacion-entre-versiones.md.
````

### Criterios de aceptacion

````
Adenda en docs/adr/F1-12-actualizacion-entre-versiones.md con una fila por dato de la 0.16/0.2x (origen, destino en la 2.0 traducido o en legado, y como se comprueba) y ninguna fila sin destino
El inventario se contrasta con una copia de Topoplanet anterior a su migracion y con TaskCodeTwo: todo fichero y campo que aparece en ellas esta en la tabla (lista de lo encontrado en la adenda)
Dice como se recupera lo que la migracion de Topoplanet de la TASK-069a ya descarto, a partir del commit anterior a la migracion
````
