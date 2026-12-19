# Peticion de brainstorm — TASK-210, rol arquitectura (ronda 1)

- Tarea: TASK-210 — doctor sin avisos falsos tras migrar y aviso del worktree de estado
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-210 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

## Tu pregunta

> Dado lo que ya existe, ¿donde encaja este cambio y que forma tiene?

## Que miras

- Los modulos y ficheros que ya resuelven algo parecido, para extenderlos en vez de duplicarlos.
- Que se crea nuevo, que se extiende y en que orden se construye.
- Los limites que el cambio cruza: contratos publicos, formatos de fichero, esquemas.
- El precedente interno mas cercano: como se resolvio la ultima vez un problema de esta forma.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Como se prueba (es del rol de testing).
- Por donde se rompe (es del rol de riesgos).
- Las reglas de negocio (son del rol de dominio).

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

## Como entregas

Escribe en `salida-brainstorm-arquitectura-1.md`, con estas secciones y en este orden:

- Enfoque propuesto, con rutas y nombres concretos
- Que se extiende y que se crea
- Limites que cruza
- La decision de diseño que mas te preocupa (UNA sola)

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
