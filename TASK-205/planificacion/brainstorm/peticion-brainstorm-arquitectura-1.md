# Peticion de brainstorm — TASK-205, rol arquitectura (ronda 1)

- Tarea: TASK-205 — carril sin pull\_request\_target \(bloqueado por defecto en repos publicos\)
- Tipo: fix · Complejidad declarada: media
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-205 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
GitHub bloquea por defecto pull_request_target en repos publicos (startup_failure del run 49640734884 del E2E, TASK-195b): el check carril que exige puertas.rs no se publica y tc2 init --aplicar-puertas se rechaza con puertas-sin-origen en cualquier repo publico. Hoy el E2E funciona con una politica de Actions creada a mano (id 33943).

Segundo fallo del mismo camino (TASK-195b): `preparar_puertas` (`plataforma/github.rs`) lee los check-runs de la cabeza de `develop`; tras mergear un PR con merge commit esa cabeza no tiene checks (no corre CI en el merge), asi que `init --aplicar-puertas` sigue en `puertas-sin-origen`. En el E2E se esquivo con un fast-forward de develop al head del PR #37.
````

### Criterios de aceptacion

````
carril se publica en un repo publico sin politica de Actions especial (por ejemplo con pull_request y workflow_run, como revision-ia), con evidencia de un run real en el repo E2E tras borrar la politica 33943
docs/ci/carril.md y la guia de init dicen el llamador nuevo y tc2 init --aplicar-puertas sale ok en el E2E
tc2 init --aplicar-puertas reconoce los checks de un develop integrado con merge commit (por ejemplo, leyendo el segundo padre o el PR mergeado), con test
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
