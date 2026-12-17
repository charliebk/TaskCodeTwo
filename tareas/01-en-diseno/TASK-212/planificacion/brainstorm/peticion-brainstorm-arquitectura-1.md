# Peticion de brainstorm — TASK-212, rol arquitectura (ronda 1)

- Tarea: TASK-212 — actualizar conserva todo y demuestra que no pierde datos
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
Implementa la tabla de la TASK-211: tc2 actualizar traduce cada dato de la 0.16/0.2x a su equivalente de la 2.0 y lo que la 2.0 no usa lo guarda legible (bloque legado en el frontmatter de formato 2 y carpeta legado/ en la rama de estado taskcodetwo/tareas), y un informe demuestra campo a campo que no se pierde nada. Reutiliza migrar/formato2.rs, migrar/adopcion.rs y migrar/criterio.rs. Para un proyecto ya migrado (Topoplanet en la TASK-069a) recupera lo descartado desde el commit anterior a la migracion.
````

### Criterios de aceptacion

````
Los campos y ficheros que hoy se descartan (revision_codex, ultimo_commit_revisado, .git/taskcode/, BOARD, INDEX y el resto de la tabla de la TASK-211, mas docs/METRICAS.md, docs/registro-puertas.md y docs/doctor-deploy/ que puede escribir el plugin 0.2x) quedan traducidos o en legado, legibles por tc2, con test por cada uno; el CHANGELOG.md del proyecto no se toca (decision de Carlos, fila 71 de la adenda de F1-12)
tc2 actualizar --informe compara origen y destino (recuento y hash por tarea y por campo) y termina en 0 datos perdidos o se para con motivo; quitar un campo en la conversion lo pone en rojo (mutacion)
En un proyecto ya migrado, tc2 actualizar --informe contra el commit anterior a la migracion recupera a legado lo descartado, probado con una copia de Topoplanet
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
