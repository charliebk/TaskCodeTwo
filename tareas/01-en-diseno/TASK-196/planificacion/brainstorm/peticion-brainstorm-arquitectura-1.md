# Peticion de brainstorm — TASK-196, rol arquitectura (ronda 1)

- Tarea: TASK-196 — Revision IA sin API de pago (subagente o suscripcion)
- Tipo: feature · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-14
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
Que tc2 review, tc2 auto y tc2 lote puedan pasar la puerta de revision IA sin llamar a la API de pago de Anthropic: hoy solo leen el check revision-ia de .github/workflows/revision-ia.yml, que usa ANTHROPIC_API_KEY (linea 506) y los secretos TC2_APP_REVISOR_*; con la regla de Carlos de no gastar, el lote de TASK-091 no puede integrar nada
````

### Criterios de aceptacion

````
Una via de revision IA que no usa ANTHROPIC_API_KEY (p. ej. informe de un subagente de la suscripcion firmado por la App revisora) decidida en un ADR de docs/adr/
tc2 review y tc2 lote aceptan esa revision como puerta, con un test que la mute y salga en rojo
Un lote de 2 tareas en el repo E2E integra en lote/<nombre> sin gasto de API, con evidencia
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
