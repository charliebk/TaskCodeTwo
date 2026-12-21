# Peticion de brainstorm — TASK-241, rol arquitectura (ronda 1)

- Tarea: TASK-241 — F11-4b App Vue embebida en tc2 panel: build reproducible con xtask web
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-21
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-241 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Parte b de la TASK-132 (troceada por la regla de una hora; plan en tareas/TASK-132/planificacion/plan-final.md, seccion Troceo, Parte b): la app Vue con SFC precompilados sustituye la pagina estatica de la TASK-240.
````

### Criterios de aceptacion

````
La app Vue sustituye la pagina estatica y muestra las pestanas Dashboard y Planificacion con tema claro y oscuro (test)
Los ficheros de la web van embebidos en el ejecutable y el build sigue siendo reproducible (F2-1): dist versionado con nombres fijos, generado solo por cargo xtask web
Un test Rust falla si web/src o el lockfile cambian sin regenerar el dist (manifiesto de hashes)
Funciona sin Node instalado y sin red en tiempo de ejecucion, y la CI de Rust no necesita Node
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
