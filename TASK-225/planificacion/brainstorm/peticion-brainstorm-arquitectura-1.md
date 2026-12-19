# Peticion de brainstorm — TASK-225, rol arquitectura (ronda 1)

- Tarea: TASK-225 — Fricciones de tc2 encontradas en su uso real \(TASK-040b a 224\)
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-225 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Corregir los fallos y fricciones que salieron al desarrollar TaskCodeTwo con el propio tc2 (lista completa y numerada fuera del repo en pruebas-claude/taskcodetwo/hallazgos-210.md, 16 entradas): salidas que PowerShell pinta como error aunque vayan bien, finish que no ensena nada al acabar bien, auto que da fallo sobre una tarea terminada, autorrevision con formato rigido y error mudo, new sin tipo chore, no hay orden para devolver al plan una tarea en curso, rondas locales que no cuentan, falta de abiertos en modo local, tokens por fase sin registrar, y avisos falsos de review y doctor. Lo que no quepa se reparte en partes.
````

### Criterios de aceptacion

````
finish, desinstalar y el resto de ordenes que acaban bien no escriben en stderr; finish imprime su linea ok en la terminal de la persona (test)
tc2 auto sobre una tarea terminada responde terminada sin diagnostico de fallo (test)
tc2 autorrevision acepta una linea 4D con detalle y, si la rechaza, dice que formato espera (test)
En modo local, la segunda revision guarda ronda=2 y los abiertos de la ronda anterior se pasan al revisor sin CI (test)
finish registra los tokens por fase cuando los recibe y el resumen F8-7 los muestra (test)
Cada entrada de la lista queda corregida o con su motivo de no hacerlo en el Resultado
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
