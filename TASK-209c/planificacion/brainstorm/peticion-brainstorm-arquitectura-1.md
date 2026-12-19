# Peticion de brainstorm — TASK-209c, rol arquitectura (ronda 1)

- Tarea: TASK-209c — finish con la rama ya mergeada (parte c de TASK-209)
- Tipo: feature · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-17
- Rol: `brainstorm-arquitectura` — lanzalo con el agente de ese mismo nombre
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md`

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
Parte c del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

`terminar::integrar` comprueba el ancestro antes del modelo de puertas, da `esperando` en `Local` con PR abierto y separa los dos `arreglo=` de la Regla 4D.
````

### Criterios de aceptacion

````
`finish` cierra en `Local` con la rama mergeada, sin `puertas-sin-origen` y sin conectar
`release` sin `revisor_id` sigue en `puertas-sin-origen`; `regla-4d-sin-informe` distingue `Local` de `Ci`
De la revision de TASK-209a: la puerta de la Regla 4D de `finish` no acepta un informe con `origen: local` cuando la base esta en `modo_revision: ci`; y hay tests que fijan el rechazo de evidencia incompleta al leer el check de CI (`aceptados_de_check`) y el `no-casa` por `ronda_de_titulo` de `leer_salida_veredicto`.
````

## Como entregas

Escribe en `salida-brainstorm-arquitectura-1.md`, con estas secciones y en este orden:

- Enfoque
- Piezas y limites
- Orden de construccion
- Alternativa descartada
- Desacuerdos previstos
- Suposiciones no verificadas

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **riesgos**, **testing**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
