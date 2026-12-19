# Peticion de brainstorm — TASK-040b, rol arquitectura (ronda 1)

- Tarea: TASK-040b — corte y limpieza con tc2 \(parte b de TASK-040\)
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-040b brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Parte b del troceo de TASK-040 (F4-5 Punto de relevo), partes TASK-040a, TASK-040b en la rama feature/task-040-f4-5-punto-de-relevo.

Objetivo: TaskCodeTwo migrado sin perdida y sin rastro operativo de la 0.23, con esta parte trabajada ya con tc2.
````

### Criterios de aceptacion

````
Migracion real hecha y su PR mergeado; `tc2 actualizar --informe --desde <sha>` con `perdidos=0` anotado
`tc2 desinstalar --taskcode --proyecto --desde <sha>` aplicado y sus ordenes `git rm` (`docs/BOARD.md`, `docs/INDEX.md`, ...) en un unico commit que llega a `develop`
`CLAUDE.md` (`:3`, `:11`, `:14-33`), `README.md` (`:9-10`) y `.gitignore:5` reescritos o retirados para el flujo de tc2
`tc2 doctor` sin el aviso de la 0.23 activa (TASK-217a) y la busqueda final con su lista blanca sin resultados
TASK-040b recorre plan → aprobar → empezar → revision → terminar con `tc2`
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
