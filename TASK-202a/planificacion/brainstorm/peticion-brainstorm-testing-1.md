# Peticion de brainstorm — TASK-202, rol testing (ronda 1)

- Tarea: TASK-202 — Skills revisoras en el plugin de TaskCodeTwo para la revision IA de la CI
- Tipo: fix · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-15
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
