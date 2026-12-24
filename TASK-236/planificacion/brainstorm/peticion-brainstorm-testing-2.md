# Peticion de brainstorm — TASK-236, rol testing (ronda 2)

- Tarea: TASK-236 — check carril parte b: paso calcular, concurrency y E2E antes de la 205 \(troceo de TASK-180b\)
- Tipo: fix · Complejidad declarada: media
- Carril: riesgo-alto
- Ronda: 2
- Fecha: 2026-12-24
- Rol: `brainstorm-testing` — lanzalo con el agente `taskcodetwo:brainstorm-testing` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-testing-2.md` (se publica con `tc2 plan guardar TASK-236 brainstorm/salida-brainstorm-testing-2.md <fichero>`)

## Tu pregunta

> ¿Como se demuestra que esto funciona, y como envejece?

## Que miras

- Que es observable desde fuera, y contra que recurso real se comprueba.
- Para cada prueba propuesta, LA MUTACION DEL CODIGO FUENTE QUE LA PONDRIA ROJA. Si no sabes decirla, esa prueba no vale.
- Que pruebas ya existentes cambian de expectativa y cuales siguen valiendo de red de regresion.
- Como envejece: que se rompe dentro de seis meses cuando alguien extienda esto.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Donde encaja el cambio (es del rol de arquitectura).
- Por donde se rompe en produccion (es del rol de riesgos).
- Las reglas de negocio (son del rol de dominio).

## Enunciado de la tarea

### Objetivo

````
Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte b: paso nuevo en calcular con contents: read, concurrency por head-sha y limite del verde viejo en docs/ci/carril.md; E2E con la politica 33943 intacta.
````

### Criterios de aceptacion

````
carril.yml calcula la puerta con contents: read y concurrency por head-sha, documentado en docs/ci/carril.md
E2E: con la politica 33943 intacta, el check carril da rojo sin plan aprobado y verde con el
````

## Como entregas

Escribe en `salida-brainstorm-testing-2.md`, con estas secciones y en este orden:

- Que es observable sin llamar a ningun agente
- Plan de pruebas, cada una con su mutacion
- Aserciones trampa que hay que evitar en esta tarea concreta
- Que pruebas existentes cambian de expectativa
- Como envejece

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**, **riesgos**, **dominio**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
