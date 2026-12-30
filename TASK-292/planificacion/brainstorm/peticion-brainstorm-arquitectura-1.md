# Peticion de brainstorm — TASK-292, rol arquitectura (ronda 1)

- Tarea: TASK-292 — N2 parte c: --confirmar so en confiar, init y actualizar --plan
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-30
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-292 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Troceo de la TASK-265 (parte c del plan): las ordenes de repo confiar, init y actualizar --plan aceptan --confirmar so con desafio objeto=, version (huella, hash del inventario, hash del plan) comprobada antes y despues del gesto. Antes de implementar, Carlos decide D7: si init y actualizar confirmados admiten la cuenta verificada sin personas.yml (por defecto no, fallan cerrado).
````

### Criterios de aceptacion

````
Cada una de las tres ordenes rechaza sin firma valida sin escribir (test)
El desafio de las ordenes de repo nombra el verbo y el objeto (test)
Un cambio entre la vista y el gesto da version-cambiada o plan-distinto antes del gesto (test)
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
