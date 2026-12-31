# Peticion de brainstorm — TASK-298, rol arquitectura (ronda 1)

- Tarea: TASK-298 — T-D confirmacion remota: puerta del plan en carril con la review D4
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-31
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-298 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
ADR F11-3 (TASK-295), D5: puerta_del_plan acepta la firma o la review D4 leida por el workflow carril con GITHUB_TOKEN (pulls, reviews, commit S, eventos); el aprobador entra en firmantes de puerta_d6a. Incluye R295-N3: todos los aprobadores de la lista del PR de confirmacion entran en firmantes. branches-ignore de tc2/confirmacion* y tc2/confirmaciones en ci.yml y en los workflows de tc2 init.
````

### Criterios de aceptacion

````
approve remoto valido da verde; mismos trailers sin review dan falta:confirmacion-no-vale; sin datos pide confirmacion (tests)
La misma persona por D4 y por D6a da falta:d6a, tambien con varios aprobadores (tests)
Empujar ramas de confirmacion no lanza ci (test)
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
