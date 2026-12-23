# Peticion de brainstorm — TASK-255, rol arquitectura (ronda 2)

- Tarea: TASK-255 — carril con workflow\_run sin pull\_request\_target y E2E sin la politica 33943 \(parte b de TASK-205\)
- Tipo: fix · Complejidad declarada: media
- Carril: riesgo-alto
- Ronda: 2
- Fecha: 2026-12-23
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-2.md` (se publica con `tc2 plan guardar TASK-255 brainstorm/salida-brainstorm-arquitectura-2.md <fichero>`)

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
Parte b del troceo de TASK-205. GitHub bloquea por defecto pull_request_target en repos publicos (startup_failure del run 49640734884, TASK-195b): el check carril no se publica y init --aplicar-puertas sale puertas-sin-origen. El llamador de carril pasa a workflow_run de verificacion (como revision-ia), con perfil propio en el lint, adenda a F1-8 D2 y E2E real. Carlos autorizo borrar la politica de Actions 33943 (2026-12-23); orden: llamador nuevo en la rama por defecto, run verde, borrar la politica, run sin ella.
````

### Criterios de aceptacion

````
carril se publica en un repo publico sin politica de Actions especial (workflow_run de verificacion), con evidencia de un run real en el repo E2E tras borrar la politica 33943
docs/ci/carril.md y la guia de init dicen el llamador nuevo (forks sin carril como limite; varias bases para un SHA falla cerrado) y tc2 init --aplicar-puertas sale ok en el E2E sobre develop integrado con merge commit, sin fast-forward
perfil LLAMADOR_CARRIL en xtask/src/workflows.rs: solo checks write, sin secrets, sin checkout del head ni head_branch en run, con tests negativos y test del bloque de docs/ci/carril.md; adenda a F1-8 D2
````

## Como entregas

Escribe en `salida-brainstorm-arquitectura-2.md`, con estas secciones y en este orden:

- Enfoque propuesto, con rutas y nombres concretos
- Que se extiende y que se crea
- Limites que cruza
- La decision de diseño que mas te preocupa (UNA sola)

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **riesgos**, **testing**, **dominio**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
