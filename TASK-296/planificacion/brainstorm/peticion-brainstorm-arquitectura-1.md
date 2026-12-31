# Peticion de brainstorm — TASK-296, rol arquitectura (ronda 1)

- Tarea: TASK-296 — T-A confirmacion remota: detector de credenciales de persona y fallo cerrado de --confirmar github
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-31
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcodetwo:brainstorm-arquitectura` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-296 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
ADR F11-3 (TASK-295), D7 y T-A: tc2 doctor avisa (entorno credenciales-persona) y --confirmar github falla cerrado con credencial-de-persona-en-maquina si hay credenciales de charliebk con escritura en PR (gh con scope clasico de escritura, TC2_TOKEN_PERSONA en HKCU\Environment o perfiles, GH_TOKEN/GITHUB_TOKEN persistentes; nombres del administrador de credenciales sin leer secretos). Incluye R295-N1: declarar y medir el limite con PAT fine-grained (sin scopes en gh auth status). Comprobar que --confirmar so sigue funcionando con un PAT fine-grained de lectura y que un commit por API con ese PAT no sale como committer persona verificado.
````

### Criterios de aceptacion

````
doctor avisa y --confirmar github rechaza sin crear PR con cada credencial nombrada en D7 (tests)
Limite del PAT fine-grained declarado en el ADR F11-3 y medida de --confirmar so con PAT de lectura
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
