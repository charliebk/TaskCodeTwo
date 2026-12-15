# Peticion de brainstorm — TASK-202, rol arquitectura (ronda 1)

- Tarea: TASK-202 — Skills revisoras en el plugin de TaskCodeTwo para la revision IA de la CI
- Tipo: fix · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-15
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
revision-ia.yml lee las skills de las revisoras de charliebk/TaskCode, que ahora es taskcode-labs/TaskCode y privado: el job preparar falla (run 49556387219 del repo E2E, TASK-196b) y la revision IA de la 2.0.0 dependeria de un repo privado. Decision de Carlos (2026-12-15): las cinco skills revisoras que elige tc2 revisoras (angular-vue, code-quality, csharp-autocad-ifc, java-spring, rust-wasm) pasan al plugin de TaskCodeTwo y el workflow las toma del checkout de TaskCodeTwo que ya hace (tc2-src), sin repo externo.
````

### Criterios de aceptacion

````
Las cinco skills revisoras (SKILL.md con su seccion Que se revisa) estan en plugin/skills de TaskCodeTwo, con el mismo nombre de id que espera seleccion::mod.rs, y claude plugin validate plugin pasa
revision-ia.yml no hace checkout de ningun repo del plugin externo: el paso Seleccion y prompts lee las skills de tc2-src/plugin; las entradas plugin-repo, plugin-sha y plugin-ruta desaparecen o quedan sin uso, con el lint de workflows y su test actualizados (cargo test -p xtask)
El prefijo de los ids (plugin-nombre) casa con el nombre del plugin de TaskCodeTwo, y tc2 revisoras y tc2 hallazgos siguen pasando sus tests con ese prefijo
Un PR real en el repo E2E con el llamador fijado al SHA nuevo pasa el job preparar (run citado en el Resultado); el resto del E2E lo cierra TASK-196b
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
