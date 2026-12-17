# Peticion de brainstorm — TASK-212, rol testing (ronda 1)

- Tarea: TASK-212 — actualizar conserva todo y demuestra que no pierde datos
- Tipo: feature · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-17
- Rol: `brainstorm-testing` — lanzalo con el agente de ese mismo nombre
- Vuelca tu respuesta en: `salida-brainstorm-testing-1.md`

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
Implementa la tabla de la TASK-211: tc2 actualizar traduce cada dato de la 0.16/0.2x a su equivalente de la 2.0 y lo que la 2.0 no usa lo guarda legible (bloque legado en el frontmatter de formato 2 y carpeta legado/ en la rama de estado taskcodetwo/tareas), y un informe demuestra campo a campo que no se pierde nada. Reutiliza migrar/formato2.rs, migrar/adopcion.rs y migrar/criterio.rs. Para un proyecto ya migrado (Topoplanet en la TASK-069a) recupera lo descartado desde el commit anterior a la migracion.
````

### Criterios de aceptacion

````
Los campos y ficheros que hoy se descartan (revision_codex, ultimo_commit_revisado, .git/taskcode/, BOARD, INDEX y el resto de la tabla de la TASK-211, mas docs/METRICAS.md, docs/registro-puertas.md y docs/doctor-deploy/ que puede escribir el plugin 0.2x) quedan traducidos o en legado, legibles por tc2, con test por cada uno; el CHANGELOG.md del proyecto no se toca (decision de Carlos, fila 71 de la adenda de F1-12)
tc2 actualizar --informe compara origen y destino (recuento y hash por tarea y por campo) y termina en 0 datos perdidos o se para con motivo; quitar un campo en la conversion lo pone en rojo (mutacion)
En un proyecto ya migrado, tc2 actualizar --informe contra el commit anterior a la migracion recupera a legado lo descartado, probado con una copia de Topoplanet
````

## Como entregas

Escribe en `salida-brainstorm-testing-1.md`, con estas secciones y en este orden:

- Comprobabilidad del enfoque
- Pruebas que hacen falta
- Lo que se rompe de lo existente
- No cubierto a proposito
- Coste de mantenimiento
- Desacuerdos previstos
- Suposiciones no verificadas

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**, **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
