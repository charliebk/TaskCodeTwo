---
formato: 2
id: "TASK-213"
titulo: "Estudio y prototipo del dashboard del panel con datos reales"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "vue"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-213-estudio-y-prototipo-del-dashboard-del-pa"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M05", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-26T00:42:05Z"
  nivel: "carril+complejidad+tamano"
  n: 5
  por_fase: {implementacion: [70, 90], rondas: [0, 0], cierre: [58, 60]}
  total: [130, 132]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-17"
actualizado: "2026-12-26"
dependencias: ["TASK-129"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Antes de construir el panel en Vue, estudiar como mostrar los datos del proyecto para un dashboard profesional (decision de Carlos 2026-12-17: estadistica, visualizacion y avance del proyecto son lo mas importante; prototipo visual antes de escribir Vue). Propuestas de indicadores y graficas: avance por hito, burn-up y burn-down, ritmo de 7 y 28 dias, flujo acumulado, lead time y cycle time, coste por fase y por modelo, prevision de fin con intervalo y carga por persona, sobre los datos reales de Topoplanet y de TaskCodeTwo. Carlos elige y su eleccion reescribe los criterios de las TASK-133 y TASK-134.

## Criterios de aceptacion
- [ ] Documento en docs/ con cada vista propuesta: que pregunta responde, de que datos sale (contrato de la TASK-129) y por que esa grafica
- [ ] Prototipo navegable con datos reales de Topoplanet y TaskCodeTwo, publicado como artifact privado para que Carlos lo revise
- [ ] Eleccion de Carlos anotada y criterios de TASK-133 y TASK-134 reescritos con ella

## Autorrevision

- 4D — 5280bf07: helper buscado (contrato v1 panel::datos::componer, Fechas, CosteDeFase, metricas::fila::Fila, estimacion::cuantil y Rango, suma_remuestreada, situacion::quien, paridad_con_topoplanet), usos buscados (el prototipo lee solo tc2 panel --json y tc2 metricas --json; derivaciones aisladas en el bloque derivar con su dueno en Rust; criterios nuevos citan cada campo y su modulo), criterios citados (C1 documento por vista, C2 prototipo con datos reales como artifact privado, C3 eleccion literal de Carlos y criterios de 133, 134 y 135), 0 tests mutados
- 4D ronda 2 — 23a64258: helper buscado (estimacion::cuantil para los percentiles, panel::datos como dueno de la cobertura, tabla de huecos existente ampliada), usos buscados (todos los calculos que los criterios dejaban a la pagina: cobertura, umbrales, sin_estimar, mediana y p80 de ciclo; paridad de 133 criterio 6 y 136 criterio 2), criterios citados (H1 decision 2 del ADR F11-1, H2 paso 3 y P4 del plan, H3 campos reales de coste.fases), 0 tests mutados
- 4D ronda 3 — e49aceee: helper buscado (metricas::agregado como dueno de ciclo y espera en vez de un agregador nuevo en Fila, campo cobertura existente para los umbrales de carga y horas), usos buscados (todas las vistas que agrupan o suman campos entregados: coste-fase, avance-hito, carga, cfd; tabla de eleccion y mapa con los campos nuevos), criterios citados (N1 decision 2 del ADR F11-1 con frontera pintar frente a calcular, N2 Calibracion, N3 foto e instante de la paridad, N4 tablas coherentes), 0 tests mutados

## Rondas extra

- Ronda 3: autorizada por Carlos el 2026-12-26 (RF-33, salida ronda-extra; comprueba la correccion de N1 de la ronda 2)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-26T00:13:14Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T00:28:12Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-26T00:42:05Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T01:49:20Z | review | automatico | agente | 0.1.0-rc.1 |
