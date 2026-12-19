# Peticion de brainstorm — TASK-224, rol arquitectura (ronda 1)

- Tarea: TASK-224 — Agentes de rol y revisoras propios de tc2, sin depender del plugin legado
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-224 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Que tc2 plan y tc2 auto nombren agentes y skills que instala el propio plugin de tc2, no los de taskcode-plugin (TaskCode 0.23): hoy tc2 avisa no-instalado:taskcode-plugin:brainstorm-* y no-instalado:taskcodetwo:code-quality-reviewer, y con el plugin legado apagado (como en este repo) una sesion nueva no tiene con que planificar ni revisar. Hallazgo 11 del uso real (TASK-221).
````

### Criterios de aceptacion

````
tc2 plan en este repo no da avisos no-instalado con solo el plugin de tc2 instalado
tc2 auto da revisoras no vacia para un cambio de .taskcode/config.yml en carril riesgo-alto
Una sesion nueva con el plugin legado apagado puede lanzar todos los roles y revisoras que nombran las peticiones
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
