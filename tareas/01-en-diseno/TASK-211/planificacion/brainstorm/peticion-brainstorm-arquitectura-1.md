# Peticion de brainstorm — TASK-211, rol arquitectura (ronda 1)

- Tarea: TASK-211 — Inventario sin perdida de TaskCode 0.16/0.2x hacia la 2.0
- Tipo: feature · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-17
- Rol: `brainstorm-arquitectura` — lanzalo con el agente de ese mismo nombre
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md`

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
Antes de sustituir TaskCode actual por TaskCodeTwo hay que saber todo lo que deja la 0.16/0.2x en un proyecto y a donde va cada dato en la 2.0, sin perder ninguno (decision de Carlos 2026-12-17: conservar y traducir; lo que la 2.0 no usa queda legible en un bloque legado). Hoy tc2 actualizar descarta revision_codex y ultimo_commit_revisado (migrar.rs), la desinstalacion borra .git/taskcode/ y BOARD, INDEX y CHANGELOG no se tratan. Inventario de tareas (frontmatter, cuerpo, revision/, planificacion/, archivadas), .taskcode/config.yml, .git/taskcode/*, logs/, ROADMAP, BOARD, INDEX, CHANGELOG, hooks y status line, con su destino. Adenda del ADR docs/adr/F1-12-actualizacion-entre-versiones.md.
````

### Criterios de aceptacion

````
Adenda en docs/adr/F1-12-actualizacion-entre-versiones.md con una fila por dato de la 0.16/0.2x (origen, destino en la 2.0 traducido o en legado, y como se comprueba) y ninguna fila sin destino
El inventario se contrasta con una copia de Topoplanet anterior a su migracion y con TaskCodeTwo: todo fichero y campo que aparece en ellas esta en la tabla (lista de lo encontrado en la adenda)
Dice como se recupera lo que la migracion de Topoplanet de la TASK-069a ya descarto, a partir del commit anterior a la migracion
````

## Como entregas

Escribe en `salida-brainstorm-arquitectura-1.md`, con estas secciones y en este orden:

- Enfoque
- Piezas y limites
- Orden de construccion
- Alternativa descartada
- Desacuerdos previstos
- Suposiciones no verificadas

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
