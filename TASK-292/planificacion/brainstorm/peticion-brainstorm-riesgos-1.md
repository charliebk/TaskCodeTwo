# Peticion de brainstorm — TASK-292, rol riesgos (ronda 1)

- Tarea: TASK-292 — N2 parte c: --confirmar so en confiar, init y actualizar --plan
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-30
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcodetwo:brainstorm-riesgos` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-292 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
Troceo de la TASK-265 (parte c del plan): las ordenes de repo confiar, init y actualizar --plan aceptan --confirmar so con desafio objeto=, version (huella, hash del inventario, hash del plan) comprobada antes y despues del gesto. Antes de implementar, Carlos decide D7: si init y actualizar confirmados admiten la cuenta verificada sin personas.yml (por defecto no, fallan cerrado).
````

### Criterios de aceptacion

````
Cada una de las tres ordenes rechaza sin firma valida sin escribir (test)
El desafio de las ordenes de repo nombra el verbo y el objeto (test)
Un cambio entre la vista y el gesto da version-cambiada o plan-distinto antes del gesto (test)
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
