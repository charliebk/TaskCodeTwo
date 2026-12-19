# Peticion de brainstorm — TASK-221, rol dominio (ronda 1)

- Tarea: TASK-221 — confianza\_incluye en la config para confiar en cargo xtask verificar
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: riesgo-alto
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-dominio` — lanzalo con el agente `taskcode-plugin:brainstorm-dominio` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-dominio-1.md` (se publica con `tc2 plan guardar TASK-221 brainstorm/salida-brainstorm-dominio-1.md <fichero>`)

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
Que tc2 pueda confiar en verificacion.comando (cargo xtask verificar) declarando en .taskcode/config.yml los ficheros que ejecuta; sacado de TASK-040b porque sube el carril a riesgo-alto (planificar con --carril riesgo-alto)
````

### Criterios de aceptacion

````
confianza_incluye en .taskcode/config.yml con xtask/**, .cargo/** y Cargo.lock, y tc2 confiar verificacion.comando da confiar ok
Un cambio en xtask/** invalida la confianza y tc2 verificar la pide de nuevo, comprobado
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
