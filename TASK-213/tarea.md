---
formato: 2
id: "TASK-213"
titulo: "Estudio y prototipo del dashboard del panel con datos reales"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "vue"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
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
tokens_diseno: 9788849
tokens_implementacion: 5178736
tokens_revision: 4708530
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

## Resultado

Estudio y prototipo del dashboard del panel:
- `docs/panel/vistas-del-dashboard.md`: diez vistas con ID estable (`V-avance-hito`, `V-burnup`, `V-burndown-horas`, `V-ritmo`, `V-cfd`, `V-ciclo`, `V-coste-fase`, `V-coste-modelo`, `V-prevision`, `V-carga`), cada una con su pregunta, campos del contrato v1 (TASK-129), derivacion con dueno en Rust, motivo de la grafica, estado del dato y cobertura medida; mapa de vistas, tabla de huecos del contrato (campo aditivo, modulo dueno, tarea) y hechos medidos.
- Prototipo navegable (HTML unico, SVG a mano, fuera del repo) con datos reales de TaskCodeTwo (`c080d6de`/`7498a2c1`) y Topoplanet (`feff5953`/`19050dc9`, extraidos de un clon; el original sin cambios), creado como artifact privado de Carlos (slug 3a32ede0-f03b-492b-9a9a-5eb3001e593b, version 1798246324-9cd7). Privacidad: lista blanca de campos, personas como persona-N, titulos de Topoplanet sustituidos por su ID; barrido del HTML con 0 coincidencias de correos, logins, rutas, URL y tokens (lo repitio el revisor).

Criterios:
- Documento por vista con pregunta, datos y motivo: cumplido.
- Prototipo con datos reales como artifact privado: cumplido.
- Eleccion de Carlos anotada y criterios reescritos: el 2026-12-26 Carlos respondio literalmente «Todas me gustan mucho y son las que quería»: se eligen las diez vistas. Los criterios nuevos de las TASK-133, 134, 135 y 136 quedan fijados en el documento (seccion «Criterios reescritos») con los criterios actuales copiados literalmente; tc2 no tiene orden para reescribir criterios de otra tarea, asi que se copian al tarea.md de cada una al planificarla (decision P2; friccion dada de alta como TASK-261, hallazgo 44).

Hechos medidos que cambian el plan: usd_micro nulo en las 1502 tareas de los dos proyectos (el coste se muestra en tokens «equivalente API»); hueco de tokens en 38 de 276 terminadas de TaskCodeTwo desde el 2026-12-19 (diagnostico en la TASK-262); alta en bloque de 1149 tareas de Topoplanet el 2026-11-27; correo y @login de la misma persona sin normalizar.

Revision (modo local, 3 rondas; la 3 como ronda extra autorizada por Carlos el 2026-12-26):
- Ronda 1 (5280bf07): H1 IMPORTANTE los criterios dejaban calculos a la pagina (cobertura, umbrales, sin estimar, percentiles) contra la decision 2 del ADR F11-1; H2 MENOR paridad contra el prototipo fuera del repo; H3 MENOR campos de coste.fases incompletos.
- Ronda 2 (23a64258): H1-H3 cerrados. N1 IMPORTANTE (introducido por la correccion): la regla prohibia hasta los recuentos y cuatro vistas quedaban sin campo; N2-N4 MENOR (dueno de ciclo/espera, foto e instante de la paridad, tablas incompletas).
- Ronda 3 (e49aceee): N1 cerrado con la frontera «pintar = agrupar, sumar, contar y apilar campos entregados; calcular (percentiles, ritmo, previsiones, umbrales, normalizacion) en Rust»; N2 y N3 cerrados. Veredicto verde.
- No corregidos (MENOR, se resuelven al planificar la TASK-133): R3-1 la frontera no dice si dividir y restar es pintar (medias, progreso, desviacion); R3-2 los umbrales de horas, estimacion y carga se atribuyen a la P6, que solo fija coste y prevision: son decision por defecto revisable por Carlos; R3-3 el mapa de vistas no recoge ciclo, espera, cobertura ni sin_estimar; R3-4 V-burnup, V-cfd, V-ciclo y V-ritmo sin umbral de cobertura.

Decisiones posteriores de Carlos (2026-12-26) que no cambian esta tarea pero si el panel: todo se hara desde el dashboard, con pestanas separadas en Informacion, Trabajo y Accion; van al ADR de la TASK-263.

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 70 | 63 | 7 | 0.12 | 1.12 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 58 | 56 | 2 | 0.04 | 1.04 |
| total | 130 | 118 | 12 | 0.10 | 1.10 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-26T00:13:14Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T00:28:12Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-26T00:42:05Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T01:49:20Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T03:19:06Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-26T03:19:06Z | diseno | agente:a2de54a7f75e1c804 | 62 | 134452 | 3618472 | 20994 | - | 3773980 | - | - |
| 2026-12-26T03:19:06Z | diseno | agente:a6aa7462544985853 | 82 | 127923 | 4485366 | 30655 | - | 4644026 | - | - |
| 2026-12-26T03:19:06Z | diseno | agente:a23c3757bf3acdcaa | 30 | 91864 | 1257540 | 21409 | - | 1370843 | - | - |
| 2026-12-26T03:19:06Z | implementacion | agente:a386b8737473f6048 | 88 | 167420 | 4950709 | 60519 | - | 5178736 | - | - |
| 2026-12-26T03:19:06Z | revision | agente:a570ef4482bdc0ddb | 58 | 139239 | 3029743 | 24850 | - | 3193890 | - | - |
| 2026-12-26T03:19:06Z | revision | agente:a980d07bb6ce0f3b2 | 14 | 84056 | 521617 | 10538 | - | 616225 | - | - |
| 2026-12-26T03:19:06Z | revision | agente:aaab2e3b3a6677ea0 | 20 | 105154 | 780670 | 12571 | - | 898415 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a23c3757bf3acdcaa | claude-opus-5-5 |
| agente:a2de54a7f75e1c804 | claude-opus-5-5 |
| agente:a386b8737473f6048 | claude-sonnet-5-5 |
| agente:a570ef4482bdc0ddb | claude-opus-5-5 |
| agente:a6aa7462544985853 | claude-opus-5-5 |
| agente:a980d07bb6ce0f3b2 | claude-opus-5-5 |
| agente:aaab2e3b3a6677ea0 | claude-opus-5-5 |
