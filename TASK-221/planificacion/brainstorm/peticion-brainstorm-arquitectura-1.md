# Peticion de brainstorm — TASK-221, rol arquitectura (ronda 1)

- Tarea: TASK-221 — confianza\_incluye en la config para confiar en cargo xtask verificar
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: riesgo-alto
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-221 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Que tc2 pueda confiar en verificacion.comando (cargo xtask verificar) declarando en .taskcode/config.yml los ficheros que ejecuta; sacado de TASK-040b porque sube el carril a riesgo-alto (planificar con --carril riesgo-alto)
````

### Criterios de aceptacion

````
confianza_incluye en .taskcode/config.yml con xtask/**, .cargo/** y Cargo.lock, y tc2 confiar verificacion.comando da confiar ok
Un cambio en xtask/** invalida la confianza y tc2 verificar la pide de nuevo, comprobado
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
- Trabajan en paralelo contigo, sin verte: **riesgos**, **testing**, **dominio**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
