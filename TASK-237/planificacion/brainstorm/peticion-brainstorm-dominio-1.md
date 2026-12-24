# Peticion de brainstorm — TASK-237, rol dominio (ronda 1)

- Tarea: TASK-237 — check carril parte c: hotfix con revision-ia y D6a, tras TASK-205 \(troceo de TASK-180b\)
- Tipo: fix · Complejidad declarada: alta
- Carril: riesgo-alto
- Ronda: 1
- Fecha: 2026-12-24
- Rol: `brainstorm-dominio` — lanzalo con el agente `taskcodetwo:brainstorm-dominio` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-dominio-1.md` (se publica con `tc2 plan guardar TASK-237 brainstorm/salida-brainstorm-dominio-1.md <fichero>`)

## Tu pregunta

> ¿Que sabe quien va a usar esto que no se deduce leyendo el codigo?

## Que miras

- El vocabulario real: que nombra cada cosa quien trabaja en este dominio.
- Los invariantes del negocio que ningun tipo del lenguaje impone y que aun asi no se pueden violar.
- Los casos que en el codigo son simetricos y en el negocio no lo son.
- Cuando una solucion correcta en codigo es incorrecta para quien la va a usar.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Donde encaja el cambio (es del rol de arquitectura).
- Por donde se rompe (es del rol de riesgos).
- Como se prueba (es del rol de testing).

## Enunciado de la tarea

### Objetivo

````
Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte c: carril por workflow_run de revision-ia, filtro app.id, relectura antes de publicar, D6a con pull-requests: read; el lint de lista blanca F1-8 se abre solo en el perfil carril (decision de Carlos); via de escape para un hotfix bloqueado sin tocar ajustes de GitHub.
````

### Criterios de aceptacion

````
el check carril sale en rojo en un hotfix sin revision-ia verde (test y E2E)
el lint F1-8 acepta pull-requests: read y workflow_run solo en el perfil carril (test)
docs/ci/carril.md describe la via de escape de un hotfix bloqueado
````

## Como entregas

Escribe en `salida-brainstorm-dominio-1.md`, con estas secciones y en este orden:

- Vocabulario e invariantes que el enfoque tiene que respetar
- Donde una solucion tecnicamente correcta seria incorrecta aqui
- Lo que hace falta preguntarle a una persona antes de implementar

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**, **riesgos**, **testing**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
