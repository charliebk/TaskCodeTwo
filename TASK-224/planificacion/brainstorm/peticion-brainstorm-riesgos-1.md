# Peticion de brainstorm — TASK-224, rol riesgos (ronda 1)

- Tarea: TASK-224 — Agentes de rol y revisoras propios de tc2, sin depender del plugin legado
- Tipo: fix · Complejidad declarada: no declarada (decide la heuristica)
- Carril: fix
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcode-plugin:brainstorm-riesgos` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-224 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

## Tu pregunta

> ¿Por donde se rompe esto?

## Que miras

- Bordes y estados intermedios: que queda a medias si el proceso muere a mitad.
- Fallos parciales y concurrencia: dos ejecuciones, un recurso ocupado, un permiso denegado.
- Compatibilidad hacia atras con los datos y ficheros que YA existen.
- La vuelta atras: si esto sale mal, como se deshace y que queda inservible.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Donde encaja el cambio (es del rol de arquitectura).
- Que aserciones escribir (es del rol de testing).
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

Escribe en `salida-brainstorm-riesgos-1.md`, con estas secciones y en este orden:

- Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno
- Estados intermedios y fallos parciales
- Compatibilidad hacia atras
- Vuelta atras
- El riesgo que mas te preocupa (UNO solo)

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
