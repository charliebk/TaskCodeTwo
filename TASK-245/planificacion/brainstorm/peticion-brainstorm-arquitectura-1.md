# Peticion de brainstorm — TASK-245, rol arquitectura (ronda 1)

- Tarea: TASK-245 — F11-9b Confirmacion personal y accion de una tarea desde el panel
- Tipo: feature · Complejidad declarada: alta
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-24
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-245 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Parte b de la TASK-223 (plan en tareas/TASK-223/planificacion/plan-final.md, Troceo, Parte b): confirmacion fuera de banda que el agente no puede imitar y approve/finish de una tarea como subproceso con identidad resuelta por accion. ESPERA DECISION DE CARLOS: dependencia para Windows Hello o sustituto, fuente del token y la clave del subproceso, macOS/Linux.
````

### Criterios de aceptacion

````
Sin confirmacion personal concedida, ninguna accion escribe commit (test)
Con identidad de agente, approve y finish se rechazan aunque la confirmacion se conceda (test)
La confirmacion la emite el SO y el agente no puede producirla; decision documentada en adenda al ADR de la TASK-129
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
- Trabajan en paralelo contigo, sin verte: **riesgos**, **testing**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
