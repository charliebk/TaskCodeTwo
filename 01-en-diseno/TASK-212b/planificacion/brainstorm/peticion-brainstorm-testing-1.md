# Peticion de brainstorm — TASK-212b, rol testing (ronda 1)

- Tarea: TASK-212b — plan e historia (120 min) (parte b de TASK-212)
- Tipo: feature · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-18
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
Parte b del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

Una acción de legado por fichero, con su hash; `legado/**` en el commit de formato 2 (`construir_commit_de_entradas`); la copia de `.git/taskcode/` hasheada en la misma lectura. Test: el tercero de C1, sin la parte de `--informe`.
````

### Criterios de aceptacion

````
`tc2 actualizar` deja en `legado/` de la rama `taskcodetwo/tareas`, en el mismo commit de formato 2, `.taskcode/config.yml` byte a byte (comentarios incluidos), `docs/BOARD.md`, `docs/INDEX.md`, `docs/METRICAS.md`, `docs/registro-puertas.md`, `docs/doctor-deploy/**`, `.taskcode/doctor-deploy.yml` y `.git/taskcode/**` del clon, con test de git real; quitar una ruta de la lista lo pone en rojo
El plan lista una accion de legado por fichero con su hash, y `CHANGELOG.md` del proyecto queda con el mismo hash, con test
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
