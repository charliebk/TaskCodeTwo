# Peticion de brainstorm — TASK-298, rol riesgos (ronda 1)

- Tarea: TASK-298 — T-D confirmacion remota: puerta del plan en carril con la review D4
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-31
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcodetwo:brainstorm-riesgos` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-298 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

## Tu pregunta

> ¿Por donde se rompe esto?

## Que miras

- Bordes y estados intermedios: que queda a medias si el proceso muere a mitad.
- Fallos parciales y concurrencia: dos ejecuciones, un recurso ocupado, un permiso denegado.
- Compatibilidad hacia atras con los datos y ficheros que YA existen.
- La vuelta atras: si esto sale mal, como se deshace y que queda inservible.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Donde encaja el cambio (es del rol de arquitectura).
- Que aserciones escribir (es del rol de testing).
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

Escribe en `salida-brainstorm-riesgos-1.md`, con estas secciones y en este orden:

- Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno
- Estados intermedios y fallos parciales
- Compatibilidad hacia atras
- Vuelta atras
- El riesgo que mas te preocupa (UNO solo)

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
