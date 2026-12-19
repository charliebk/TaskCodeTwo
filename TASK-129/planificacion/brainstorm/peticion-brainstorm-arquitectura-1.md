# Peticion de brainstorm — TASK-129, rol arquitectura (ronda 1)

- Tarea: TASK-129 — F11-1 ADR panel web de tc2: servidor local de solo lectura, Vue y origen de los datos
- Tipo: feature · Complejidad declarada: media
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-19
- Rol: `brainstorm-arquitectura` — lanzalo con el agente `taskcode-plugin:brainstorm-arquitectura` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md` (se publica con `tc2 plan guardar TASK-129 brainstorm/salida-brainstorm-arquitectura-1.md <fichero>`)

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
Decidir como sirve tc2 un panel web para cada programador (tc2 panel: el ejecutable sirve una pagina Vue en un puerto local) y de donde salen sus datos: tareas (carpetas de la 0.16 o rama de estado de la 2.0), historial de git y metricas de F8-1. La referencia funcional es el panel de Topoplanet (herramientas/panel de C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet, TASK-024a de Topoplanet; decision de Carlos 2026-12-01: mismos bloques y estadisticas). Ese panel lee en vivo tareas, git y el roadmap, se sirve como HTML hecho en el servidor sin JavaScript ni recursos externos, se refresca cada 60 s, escucha solo en 127.0.0.1, tiene tema claro y oscuro y saca los precios por modelo de precios.toml; el ADR compara esa forma con la pagina Vue. Toma lo aprovechable del servidor local del visor descartado (F10-15) sin la parte 3D.

Tarea F11-1 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

Reformulacion de Carlos (2026-12-17): el panel va en Vue y entra antes de la 2.0.0. No hay puerto fijo: varios proyectos pueden tener su panel a la vez en la misma maquina, asi que cada arranque busca un puerto libre.
````

### Criterios de aceptacion

````
Un ADR en docs/adr/ con alternativas (servidor embebido en tc2, pagina estatica generada, vista en la plataforma), decision y motivo
Fija el contrato JSON v1 que el servidor entrega a la pagina
Lista los bloques y estadisticas del panel de Topoplanet que se reproducen (tarjetas, tareas por estado, por hito, por dia, coste por tarea, horas, bloqueadas, avisos) y justifica cualquier diferencia
Seguridad: escucha solo en 127.0.0.1 con token, no escribe nada en el repo ni en la rama de estado y no expone secretos
Puerto: sin puerto fijo; cada arranque toma uno libre (127.0.0.1:0 o rango con reintento), deja URL, puerto y pid en el estado propio del proyecto (.git/taskcodetwo/), un segundo arranque en el mismo proyecto reutiliza o avisa del panel vivo y dos proyectos nunca chocan; `--puerto N` solo como opcion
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
