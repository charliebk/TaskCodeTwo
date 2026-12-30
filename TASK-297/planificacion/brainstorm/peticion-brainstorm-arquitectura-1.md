# Peticion de brainstorm — TASK-297, rol arquitectura (ronda 1)

- Tarea: TASK-297 — T-B confirmacion remota: verificacion D4 pura y claves Confirmacion reservadas
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-30
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-297 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
ADR F11-3 (TASK-295), D1 y D4: modulo confirmacion_remota con la funcion pura que deriva titulo, cuerpo y S del desafio y verifica una review (persona de la lista, APPROVED, commit_id == S, igualdad byte a byte, base tc2/confirmaciones, sin eventos renamed, S de un solo uso, submitted_at posterior a la ultima decision). ReviewApi lee submitted_at. Claves Confirmacion, Confirmacion-Pr y Confirmacion-Commit reservadas en fijo_valido. Incluye R295-N2: fijar el commit canonico de taskcodetwo/tareas del enlace al plan (p. ej. el primero que introduce el blob) o declararlo como dato de fuera.
````

### Criterios de aceptacion

````
verificar acepta el caso positivo y rechaza cada condicion de D4 por separado (tests con mutantes)
Commit canonico del enlace definido y probado (R295-N2)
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
