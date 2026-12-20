---
formato: 2
id: "TASK-129"
titulo: "F11-1 ADR panel web de tc2: servidor local de solo lectura, Vue y origen de los datos"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "adr"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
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
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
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

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T19:48:02Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T00:44:18Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T00:44:34Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:30:10Z | review | automatico | agente | 0.1.0-rc.1 |
