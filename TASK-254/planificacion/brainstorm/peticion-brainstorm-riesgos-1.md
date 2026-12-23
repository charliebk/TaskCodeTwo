# Peticion de brainstorm — TASK-254, rol riesgos (ronda 1)

- Tarea: TASK-254 — init --aplicar-puertas lee los checks del segundo padre del merge commit \(parte a de TASK-205\)
- Tipo: fix · Complejidad declarada: simple
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-23
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcodetwo:brainstorm-riesgos` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-254 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
Parte a del troceo de TASK-205. preparar_puertas y puertas_de_rama (plataforma/github.rs) leen los check-runs de la cabeza de develop; tras mergear un PR con merge commit esa cabeza no tiene checks y init --aplicar-puertas sale puertas-sin-origen (en el E2E de TASK-195b se esquivo con un fast-forward). Un helper comun lee la cabeza y, si es un merge de dos padres, tambien el segundo padre directo, nunca historia anterior (guarda D2 de F1-8).
````

### Criterios de aceptacion

````
tc2 init --aplicar-puertas reconoce los checks de un develop integrado con merge commit leyendo solo el segundo padre directo de la cabeza, con test http_mock y un test cuya mutacion (bajar mas por la historia) da rojo
preparar_puertas y puertas_de_rama (doctor) usan el mismo helper; Endpoint::CheckRunsDeRama sin uso se borra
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
