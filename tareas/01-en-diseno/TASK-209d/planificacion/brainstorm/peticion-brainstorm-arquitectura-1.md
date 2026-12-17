# Peticion de brainstorm — TASK-209d, rol arquitectura (ronda 1)

- Tarea: TASK-209d — TASK-206 en Ci (parte d de TASK-209)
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
Parte d del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

Amplia el puerto para leer el check `revision-ia` de un PR mergeado (head que casa, filtro por App), lo guarda y cierra; adenda de ADR y E2E ignorado. Solo si Carlos acepta ampliar el puerto.
````

### Criterios de aceptacion

````
`finish` cierra tras un merge a mano en un repo con puertas; doble y E2E `#[ignore]` en GitHub y GitLab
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
