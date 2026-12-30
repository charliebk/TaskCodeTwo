# Peticion de brainstorm — TASK-297, rol riesgos (ronda 1)

- Tarea: TASK-297 — T-B confirmacion remota: verificacion D4 pura y claves Confirmacion reservadas
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-30
- Rol: `brainstorm-riesgos` — lanzalo con el agente `taskcodetwo:brainstorm-riesgos` y el modelo `sonnet`
- Vuelca tu respuesta en: `salida-brainstorm-riesgos-1.md` (se publica con `tc2 plan guardar TASK-297 brainstorm/salida-brainstorm-riesgos-1.md <fichero>`)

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
ADR F11-3 (TASK-295), D1 y D4: modulo confirmacion_remota con la funcion pura que deriva titulo, cuerpo y S del desafio y verifica una review (persona de la lista, APPROVED, commit_id == S, igualdad byte a byte, base tc2/confirmaciones, sin eventos renamed, S de un solo uso, submitted_at posterior a la ultima decision). ReviewApi lee submitted_at. Claves Confirmacion, Confirmacion-Pr y Confirmacion-Commit reservadas en fijo_valido. Incluye R295-N2: fijar el commit canonico de taskcodetwo/tareas del enlace al plan (p. ej. el primero que introduce el blob) o declararlo como dato de fuera.
````

### Criterios de aceptacion

````
verificar acepta el caso positivo y rechaza cada condicion de D4 por separado (tests con mutantes)
Commit canonico del enlace definido y probado (R295-N2)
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
