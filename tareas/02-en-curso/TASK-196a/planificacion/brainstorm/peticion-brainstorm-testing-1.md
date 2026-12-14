# Peticion de brainstorm — TASK-196, rol testing (ronda 1)

- Tarea: TASK-196 — Revision IA sin API de pago (subagente o suscripcion)
- Tipo: feature · Complejidad declarada: alta
- Ronda: 1
- Fecha: 2026-12-14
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
Que tc2 review, tc2 auto y tc2 lote puedan pasar la puerta de revision IA sin llamar a la API de pago de Anthropic: hoy solo leen el check revision-ia de .github/workflows/revision-ia.yml, que usa ANTHROPIC_API_KEY (linea 506) y los secretos TC2_APP_REVISOR_*; con la regla de Carlos de no gastar, el lote de TASK-091 no puede integrar nada
````

### Criterios de aceptacion

````
Una via de revision IA que no usa ANTHROPIC_API_KEY (p. ej. informe de un subagente de la suscripcion firmado por la App revisora) decidida en un ADR de docs/adr/
tc2 review y tc2 lote aceptan esa revision como puerta, con un test que la mute y salga en rojo
Un lote de 2 tareas en el repo E2E integra en lote/<nombre> sin gasto de API, con evidencia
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
