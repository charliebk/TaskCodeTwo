# Peticion al unificador — TASK-210 (ronda 1)

- Tarea: TASK-210 — doctor sin avisos falsos tras migrar y aviso del worktree de estado
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcode-plugin:brainstorm-unificador` y el modelo `opus`
- Vuelca el resultado con: `tc2 plan guardar TASK-210 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-210/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-210/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (4 puntos): **media**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - palabra_alto_riesgo: migracion (+2)
  - criterios_aceptacion: 5 criterios (umbral: 5) (+1)

Los dos niveles coinciden. Por complejidad se lanzan 2 roles.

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
Hallazgos de la TASK-069a sobre el Topoplanet real ya migrado (decision de Carlos en la parada del 2026-12-16: tarea antes de la 2.0.0). (C) `tc2 doctor` da «exclude falta» aunque `.git/info/exclude` tiene `/tareas/` (escrito por `tc2 actualizar`). (D) da «gitignore falta» y «versionar sin-versionar» aunque `.gitignore` (con `/tareas/`) y `.taskcode/config.yml` estan versionados en `develop`. (A) con el worktree de estado `tareas/` montado, cambiar el principal a un `develop` anterior a la migracion (que versionaba `tareas/ROADMAP.md`) y hacer pull pisa y borra ficheros del worktree; `doctor` debe detectarlo (worktree de estado con cambios) y la guia avisarlo.
````

### Criterios de aceptacion

````
`tc2 doctor` da ok en exclude, gitignore y versionar cuando las lineas y ficheros estan (incluido el caso de un proyecto migrado con `tc2 actualizar`), con test que reproduce el caso de Topoplanet y mutacion
`tc2 doctor` avisa con arreglo cuando el worktree de estado tiene cambios sin guardar (p. ej. un fichero borrado), con test
docs/guia.md y docs/guia.en.md avisan de no cambiar el principal a un commit anterior a la migracion con `tareas/` montado, con el test de referencia.rs ajustado si aplica
El «Atajo» de docs/guia.md y docs/guia.en.md dice que en `modo_revision: local` `/auto` para tambien en el merge de la persona (MEN-3 de calidad de TASK-209e)
Test del atajo de idempotencia de `revisado_en_ci` en finish: informe Ci verde ya guardado, tarea aun en-revision y plataforma `Nada` cierra; anularlo da rojo (MEN-1 de rust de TASK-209d)
````
