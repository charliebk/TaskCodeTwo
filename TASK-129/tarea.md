---
formato: 2
id: "TASK-129"
titulo: "F11-1 ADR panel web de tc2: servidor local de solo lectura, Vue y origen de los datos"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "adr"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-129-f11-1-adr-panel-web-de-tc2-servidor-loca"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:secreto", "puertas-seguridad:palabra:seguridad", "puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:secreto", "puertas-seguridad:palabra:seguridad", "puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:secreto", "puertas-seguridad:palabra:seguridad", "puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:docs/adr/F11-1-panel-web.md", "desviacion:docs/adr/README.md"]}
estimacion:
  calculada: "2026-12-20T00:44:34Z"
  nivel: "repo"
  n: 239
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: 863650
tokens_implementacion: null
tokens_revision: 3171056
creado: "2026-11-18"
actualizado: "2026-12-20"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Decidir como sirve tc2 un panel web para cada programador (tc2 panel: el ejecutable sirve una pagina Vue en un puerto local) y de donde salen sus datos: tareas (carpetas de la 0.16 o rama de estado de la 2.0), historial de git y metricas de F8-1. La referencia funcional es el panel de Topoplanet (herramientas/panel de C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet, TASK-024a de Topoplanet; decision de Carlos 2026-12-01: mismos bloques y estadisticas). Ese panel lee en vivo tareas, git y el roadmap, se sirve como HTML hecho en el servidor sin JavaScript ni recursos externos, se refresca cada 60 s, escucha solo en 127.0.0.1, tiene tema claro y oscuro y saca los precios por modelo de precios.toml; el ADR compara esa forma con la pagina Vue. Toma lo aprovechable del servidor local del visor descartado (F10-15) sin la parte 3D.

Tarea F11-1 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

Reformulacion de Carlos (2026-12-17): el panel va en Vue y entra antes de la 2.0.0. No hay puerto fijo: varios proyectos pueden tener su panel a la vez en la misma maquina, asi que cada arranque busca un puerto libre.

## Criterios de aceptacion
- [ ] Un ADR en docs/adr/ con alternativas (servidor embebido en tc2, pagina estatica generada, vista en la plataforma), decision y motivo
- [ ] Fija el contrato JSON v1 que el servidor entrega a la pagina
- [ ] Lista los bloques y estadisticas del panel de Topoplanet que se reproducen (tarjetas, tareas por estado, por hito, por dia, coste por tarea, horas, bloqueadas, avisos) y justifica cualquier diferencia
- [ ] Seguridad: escucha solo en 127.0.0.1 con token, no escribe nada en el repo ni en la rama de estado y no expone secretos
- [ ] Puerto: sin puerto fijo; cada arranque toma uno libre (127.0.0.1:0 o rango con reintento), deja URL, puerto y pid en el estado propio del proyecto (.git/taskcodetwo/), un segundo arranque en el mismo proyecto reutiliza o avisa del panel vivo y dos proyectos nunca chocan; `--puerto N` solo como opcion

## Autorrevision

- 4D — ed950458: helper buscado, usos buscados, criterios citados, 0 tests mutados
- 4D ronda 2 — 99e9b4fc: helper buscado, usos buscados, criterios citados, 0 tests mutados

## Resultado

ADR `docs/adr/F11-1-panel-web.md` (y su fila en `docs/adr/README.md`): servidor embebido en tc2 en 127.0.0.1:0 con pagina Vue compilada y embebida, frente a pagina estatica, vista en la plataforma y HTML sin JS de Topoplanet; contrato JSON v1 con un dueno por campo; los 14 bloques del panel de Topoplanet con su paridad o diferencia justificada; seguridad en modo lectura (solo GET, Host/Origin, token, nada de secretos, ningun GET escribe) y modo trabajo como extension, con la frase de que un Confirmador delante del endpoint no cumple RR-04 y la decision (a) de Carlos; `panel.json` en el git-common-dir; costura de la TASK-223 y direccion del panel como gestor de tareas.

Decisiones de Carlos (2026-12-19, "lo recomendado"): entera sin trocear; garantia (a); modo lectura cumple "no escribe nada"; 0.16 solo lectura; el gestor de tareas como direccion del modo trabajo.

Revision por pares (opus, independiente):
- Ronda 1 (ed950458): 0 CRITICO, 2 IMPORTANTE, 2 MENOR, todos corregidos en 99e9b4fc: H1 bloqueadas pasa a diferencia justificada con `falta` por `situacion` ampliado en F11-2; H2 frescura decidida (`estado::leer` sin fetch, antiguedad visible, sincronizar queda para el modo trabajo); H3 dueno de `carril` es `metricas::fila::Fila`; H4 `Plan-Blob` de F1-5/F1-6 y lote de F1-16.
- Ronda 2 (99e9b4fc): los cuatro cerrados; 3 MENOR nuevos aceptados sin corregir (ciclo corto), para F11-2: N1 la fila `generado` debe nombrar la ultima sincronizacion y su dueno `estado::sincronizado_en`; N2 `estado::leer` lee `refs/remotes/origin/...` cuando hay origin, la clave de la cache se fija en F11-2; N3 la nota de la pausa (`## Retomada`) no tiene dueno declarado en `bloqueadas[]`.

Verificacion rapida en verde en ed950458 (2518 s) y en 99e9b4fc (2198 s).

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 46 | 1 | 0.01 | 0.99 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 49 | 13 | 0.27 | 0.73 |
| total | 95 | 95 | 0 | 0.00 | 1.00 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T19:48:02Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T00:44:18Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T00:44:34Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:30:10Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T03:02:32Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-20T03:02:32Z | diseno | agente:aa3d2b40972fc6aca | 18 | 70680 | 378693 | 7233 | - | 456624 | - | - |
| 2026-12-20T03:02:32Z | diseno | agente:a778221f610d0a5cd | 16 | 31423 | 165201 | 5582 | - | 202222 | - | - |
| 2026-12-20T03:02:32Z | diseno | agente:a04e07d55d00eddd4 | 14 | 37927 | 158393 | 8470 | - | 204804 | - | - |
| 2026-12-20T03:02:32Z | revision | agente:a88f0efad7d72f738 | 42 | 135384 | 2157248 | 17385 | - | 2310059 | - | - |
| 2026-12-20T03:02:32Z | revision | agente:a996920d3f8e21ada | 22 | 98647 | 754291 | 8037 | - | 860997 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a04e07d55d00eddd4 | claude-opus-5-5 |
| agente:a778221f610d0a5cd | claude-opus-5-5 |
| agente:a88f0efad7d72f738 | claude-opus-5-5 |
| agente:a996920d3f8e21ada | claude-opus-5-5 |
| agente:aa3d2b40972fc6aca | claude-opus-5-5 |
