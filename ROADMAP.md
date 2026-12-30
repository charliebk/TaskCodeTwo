# Roadmap de tareas

<!-- generado por tc2; formato 2; no editar fuera de la zona manual -->

<!-- manual:inicio (se edita a mano; taskctl la conserva) -->
## Hitos

Las fases del [plan](../docs/plan/PLAN-TASKCODE-2.md); cada tarea lleva su F-id en el título. La Fase 0 (0.16.2) se hace en el repo TaskCode.

### H1 — Arranque y decisiones de arquitectura (ADR)
Sin código hasta cerrar las decisiones de fondo.

### H2 — Núcleo
Operaciones Git deterministas, rama de estado, IDs, adaptadores GitHub y GitLab, distribución.

### H3 — Comandos del flujo
init, new/import, next, roadmap, board/status, start, descartar, doctor.

### H4 — Diseño, aprobación y relevo
Brainstorm de roles, aprobación verificable, modo automático; relevo de la 0.16 a la 2.0 en este repo.

### H5 — Verificación sin redundancia
CI con perfiles, caché por SHA, runner propio.

### H6 — Revisión con identidad y búsqueda de errores
Revisor IA con identidad propia, revisoras por dominio, rondas incrementales.

### H7 — Integración y publicación
finish en develop, Resultado obligatorio, release y hotfix.

### H8 — Equipo, métricas e iteración del método
Métricas, presupuesto de tokens, ciclo de iteración, guía.

### H9 — Actualización de proyectos, piloto y 2.0.0
taskctl actualizar, E2E, seguridad, auditoría externa, piloto único en Topoplanet (ToolsaWeb descartada el 2026-12-01, TASK-171) y piloto final en TaskCodeTwo.

### H11 — Panel web: dashboard y planificación
`tc2 panel`: pestaña Dashboard con los mismos bloques y estadísticas que el panel de Topoplanet (`herramientas/panel`), más la persona de cada tarea, y pestaña Planificación (tareas por persona y predecesoras).
<!-- manual:fin -->

## Estado del trabajo

Orden en que se hacen las tareas: ninguna va antes que aquellas de las que depende y, a igualdad, va primero la del hito anterior (en el orden de los `### Hn — título` de la zona manual) y luego la de número menor. tc2 lo regenera en cada cambio de la rama de estado; solo la zona manual se edita a mano.

- **En marcha:** TASK-262 (en curso), TASK-295 (en revisión)
- **Listas para empezar:** TASK-133, TASK-260, TASK-134, TASK-267, TASK-276, TASK-279, TASK-281, TASK-282, TASK-283, TASK-284, TASK-271, TASK-287, TASK-293, TASK-296, TASK-297, TASK-302
- **Hitos sin título:** H0

## En curso

| Tarea | Título | Con quién | Hito | Depende de |
|---|---|---|---|---|
| TASK-262 | Diagnosticar el hueco de tokens de las tareas cerradas desde el 2026-12-19 | @charliebk | H11 | — |

## En revisión

| Tarea | Título | Con quién | Hito | Depende de |
|---|---|---|---|---|
| TASK-295 | ADR: confirmar approve y finish desde el movil cuando se trabaja en remote control | @charliebk | H0 | — |

## H9 — Actualización de proyectos, piloto y 2.0.0

50 de 56 terminadas.

| Paso | Tarea | Título | Depende de | Estado | Con quién |
|---|---|---|---|---|---|
| 312 | TASK-092 | F9-8b Piloto final: TaskCodeTwo con la 2.0 completa | TASK-040b, TASK-136, TASK-264, TASK-265, TASK-266, TASK-267, TASK-268, TASK-269, TASK-270, TASK-271, TASK-272, TASK-273, TASK-274, TASK-275, TASK-276, TASK-277, TASK-278, TASK-284, TASK-285, TASK-286 | espera a TASK-136, TASK-267, TASK-268, TASK-270, TASK-271, TASK-272, TASK-275, TASK-276, TASK-277, TASK-278, TASK-284 | — |
| 313 | TASK-072 | F9-9 Publicar 2.0.0 | TASK-068b, TASK-071b, TASK-092, TASK-218 | espera a TASK-092 | — |
| 314 | TASK-069b | cinco tareas de Topoplanet con la 2.0 (parte b de TASK-069) | TASK-069a, TASK-209e, TASK-093a, TASK-072 | espera a TASK-072 | charlie.bk@gmail.com |
| 315 | TASK-219 | Migrar CivilBoots y los demas proyectos de Carlos a tc2 | TASK-069b | espera a TASK-069b | — |
| 316 | TASK-093b | maquina (parte b de TASK-093) | TASK-093a, TASK-219 | espera a TASK-219 | — |
| 317 | TASK-220 | Quitar de tc2 la migracion desde TaskCode | TASK-093b | espera a TASK-093b | — |

```mermaid
flowchart TD
  T092["TASK-092 · F9-8b Piloto final: TaskCodeTwo con la 2.0 completa"]:::espera
  T072["TASK-072 · F9-9 Publicar 2.0.0"]:::espera
  T069b["TASK-069b · cinco tareas de Topoplanet con la 2.0 (parte b de TASK-069)"]:::espera
  T219["TASK-219 · Migrar CivilBoots y los demas proyectos de Carlos a tc2"]:::espera
  T093b["TASK-093b · maquina (parte b de TASK-093)"]:::espera
  T220["TASK-220 · Quitar de tc2 la migracion desde TaskCode"]:::espera
  T040b["TASK-040b"]:::terminada
  T068b["TASK-068b"]:::terminada
  T069a["TASK-069a"]:::terminada
  T071b["TASK-071b"]:::terminada
  T093a["TASK-093a"]:::terminada
  T136["TASK-136"]:::borde
  T209e["TASK-209e"]:::terminada
  T218["TASK-218"]:::terminada
  T264["TASK-264"]:::terminada
  T265["TASK-265"]:::terminada
  T266["TASK-266"]:::terminada
  T267["TASK-267"]:::borde
  T268["TASK-268"]:::borde
  T269["TASK-269"]:::terminada
  T270["TASK-270"]:::borde
  T271["TASK-271"]:::borde
  T272["TASK-272"]:::borde
  T273["TASK-273"]:::terminada
  T274["TASK-274"]:::terminada
  T275["TASK-275"]:::borde
  T276["TASK-276"]:::borde
  T277["TASK-277"]:::borde
  T278["TASK-278"]:::borde
  T284["TASK-284"]:::borde
  T285["TASK-285"]:::terminada
  T286["TASK-286"]:::terminada
  T040b --> T092
  T136 --> T092
  T264 --> T092
  T265 --> T092
  T266 --> T092
  T267 --> T092
  T268 --> T092
  T269 --> T092
  T270 --> T092
  T271 --> T092
  T272 --> T092
  T273 --> T092
  T274 --> T092
  T275 --> T092
  T276 --> T092
  T277 --> T092
  T278 --> T092
  T284 --> T092
  T285 --> T092
  T286 --> T092
  T068b --> T072
  T071b --> T072
  T092 --> T072
  T218 --> T072
  T069a --> T069b
  T209e --> T069b
  T093a --> T069b
  T072 --> T069b
  T069b --> T219
  T093a --> T093b
  T219 --> T093b
  T093b --> T220
  classDef espera fill:#f3f3f3,stroke:#888888
  classDef terminada fill:#e8e8e8,stroke:#9e9e9e,color:#555555
  classDef borde fill:#ffffff,stroke:#999999,stroke-dasharray:2 2
```

## H11 — Panel web: dashboard y planificación

15 de 21 terminadas.

| Paso | Tarea | Título | Depende de | Estado | Con quién |
|---|---|---|---|---|---|
| 165 | TASK-133 | F11-5 Pestana Dashboard: progreso, produccion diaria, coste y persona de cada tarea | TASK-213, TASK-243, TASK-241 | lista para empezar | — |
| 172 | TASK-260 | Rechazar lotes de mas de una tarea con Windows Hello facial | TASK-246, TASK-257 | lista para empezar | — |
| 174 | TASK-262 | Diagnosticar el hueco de tokens de las tareas cerradas desde el 2026-12-19 | — | en curso | @charliebk |
| 186 | TASK-134 | F11-6 Pestana Planificacion: tareas por persona y predecesoras | TASK-130, TASK-122, TASK-213, TASK-241 | lista para empezar | — |
| 187 | TASK-135 | F11-7 Proyeccion de fechas por persona con el ritmo medido | TASK-134 | espera a TASK-134 | — |
| 188 | TASK-136 | F11-8 Pruebas E2E del panel y paridad con el panel de Topoplanet | TASK-133, TASK-134, TASK-135 | espera a TASK-133, TASK-134, TASK-135 | — |

```mermaid
flowchart TD
  T133["TASK-133 · F11-5 Pestana Dashboard: progreso, produccion diaria, coste y persona de cada tarea"]:::lista
  T260["TASK-260 · Rechazar lotes de mas de una tarea con Windows Hello facial"]:::lista
  T262["TASK-262 · Diagnosticar el hueco de tokens de las tareas cerradas desde el 2026-12-19"]:::marcha
  T134["TASK-134 · F11-6 Pestana Planificacion: tareas por persona y predecesoras"]:::lista
  T135["TASK-135 · F11-7 Proyeccion de fechas por persona con el ritmo medido"]:::espera
  T136["TASK-136 · F11-8 Pruebas E2E del panel y paridad con el panel de Topoplanet"]:::espera
  T122["TASK-122"]:::terminada
  T130["TASK-130"]:::terminada
  T213["TASK-213"]:::terminada
  T241["TASK-241"]:::terminada
  T243["TASK-243"]:::terminada
  T246["TASK-246"]:::terminada
  T257["TASK-257"]:::terminada
  T213 --> T133
  T243 --> T133
  T241 --> T133
  T246 --> T260
  T257 --> T260
  T130 --> T134
  T122 --> T134
  T213 --> T134
  T241 --> T134
  T134 --> T135
  T133 --> T136
  T134 --> T136
  T135 --> T136
  classDef lista fill:#d4f7d4,stroke:#2e7d32
  classDef marcha fill:#d6e9ff,stroke:#1565c0
  classDef espera fill:#f3f3f3,stroke:#888888
  classDef terminada fill:#e8e8e8,stroke:#9e9e9e,color:#555555
```

## H0

120 de 147 terminadas.

| Paso | Tarea | Título | Depende de | Estado | Con quién |
|---|---|---|---|---|---|
| 292 | TASK-267 | Decisiones estructuradas del plan (decisiones.yml y respuestas.yml) | TASK-265, TASK-261 | lista para empezar | — |
| 293 | TASK-268 | Bandeja de decisiones en Accion | TASK-265, TASK-266, TASK-267 | espera a TASK-267 | — |
| 295 | TASK-270 | Editor del plan en Accion | TASK-264, TASK-268 | espera a TASK-268 | — |
| 296 | TASK-272 | Nueva tarea por intencion desde el panel | TASK-270 | espera a TASK-270 | — |
| 299 | TASK-276 | Lanzadora Inicio y registro de proyectos | TASK-264 | lista para empezar | — |
| 300 | TASK-279 | tc2 personas invitar, baja y listar, y Accion > Proyecto | TASK-265, TASK-274 | lista para empezar | — |
| 301 | TASK-280 | Entrada Unirme con alta de la clave Hello | TASK-276, TASK-279 | espera a TASK-276, TASK-279 | — |
| 302 | TASK-281 | Los lectores de rondas extra solo cuentan lo que escribe tc2 ronda-extra | TASK-261 | lista para empezar | — |
| 303 | TASK-282 | Orden para quitar la ultima ronda extra | TASK-261 | lista para empezar | — |
| 304 | TASK-283 | La aprobacion del plan sella tambien los criterios | TASK-261 | lista para empezar | — |
| 305 | TASK-284 | Ordenes tc2 hito del hito de decisiones (F1-18) | TASK-265 | lista para empezar | — |
| 306 | TASK-277 | Entradas de proyecto existente y migracion desde la lanzadora | TASK-265, TASK-272, TASK-276, TASK-284 | espera a TASK-272, TASK-276, TASK-284 | — |
| 307 | TASK-278 | Entrada de proyecto nuevo con tc2 proyecto crear | TASK-277 | espera a TASK-277 | — |
| 309 | TASK-271 | Consola del agente embebida (solo si la PoC N6 da entra) | TASK-264, TASK-269, TASK-285 | lista para empezar | — |
| 311 | TASK-275 | Accion > Asignar: propuesta y confirmacion del responsable | TASK-265, TASK-273, TASK-274, TASK-134, TASK-286 | espera a TASK-134 | — |
| 318 | TASK-222 | Presentacion y distribucion en taskcode-labs como TaskCode | TASK-092 | espera a TASK-092 | — |
| 319 | TASK-287 | tc2 criterios con tarea.md en CRLF y test de la seccion en singular | TASK-261 | lista para empezar | — |
| 325 | TASK-293 | Hello acepto la firma -sk sin gesto en un equipo solo con PIN: reproducir y explicar | — | lista para empezar | — |
| 326 | TASK-294 | Rellenar los tokens de las tareas cerradas sin coste desde el 2026-12-19 | TASK-262 | espera a TASK-262 | — |
| 327 | TASK-295 | ADR: confirmar approve y finish desde el movil cuando se trabaja en remote control | — | en revisión | @charliebk |
| 328 | TASK-296 | T-A confirmacion remota: detector de credenciales de persona y fallo cerrado de --confirmar github | — | lista para empezar | — |
| 329 | TASK-297 | T-B confirmacion remota: verificacion D4 pura y claves Confirmacion reservadas | — | lista para empezar | — |
| 330 | TASK-298 | T-D confirmacion remota: puerta del plan en carril con la review D4 | TASK-297 | espera a TASK-297 | — |
| 331 | TASK-299 | T-C confirmacion remota: approve --confirmar github, pedir y recoger | TASK-296, TASK-297, TASK-298 | espera a TASK-296, TASK-297, TASK-298 | — |
| 332 | TASK-300 | T-E confirmacion remota: finish --confirmar github | TASK-299, TASK-298 | espera a TASK-299, TASK-298 | — |
| 333 | TASK-301 | T-F confirmacion remota: enlace pendiente en la bandeja del panel | TASK-299 | espera a TASK-299 | — |
| 334 | TASK-302 | T-G confirmacion remota: analisis de GitLab | — | lista para empezar | — |

```mermaid
flowchart TD
  T267["TASK-267 · Decisiones estructuradas del plan (decisiones.yml y respuestas.yml)"]:::lista
  T268["TASK-268 · Bandeja de decisiones en Accion"]:::espera
  T270["TASK-270 · Editor del plan en Accion"]:::espera
  T272["TASK-272 · Nueva tarea por intencion desde el panel"]:::espera
  T276["TASK-276 · Lanzadora Inicio y registro de proyectos"]:::lista
  T279["TASK-279 · tc2 personas invitar, baja y listar, y Accion #gt; Proyecto"]:::lista
  T280["TASK-280 · Entrada Unirme con alta de la clave Hello"]:::espera
  T281["TASK-281 · Los lectores de rondas extra solo cuentan lo que escribe tc2 ronda-extra"]:::lista
  T282["TASK-282 · Orden para quitar la ultima ronda extra"]:::lista
  T283["TASK-283 · La aprobacion del plan sella tambien los criterios"]:::lista
  T284["TASK-284 · Ordenes tc2 hito del hito de decisiones (F1-18)"]:::lista
  T277["TASK-277 · Entradas de proyecto existente y migracion desde la lanzadora"]:::espera
  T278["TASK-278 · Entrada de proyecto nuevo con tc2 proyecto crear"]:::espera
  T271["TASK-271 · Consola del agente embebida (solo si la PoC N6 da entra)"]:::lista
  T275["TASK-275 · Accion #gt; Asignar: propuesta y confirmacion del responsable"]:::espera
  T222["TASK-222 · Presentacion y distribucion en taskcode-labs como TaskCode"]:::espera
  T287["TASK-287 · tc2 criterios con tarea.md en CRLF y test de la seccion en singular"]:::lista
  T293["TASK-293 · Hello acepto la firma -sk sin gesto en un equipo solo con PIN: reproducir y explicar"]:::lista
  T294["TASK-294 · Rellenar los tokens de las tareas cerradas sin coste desde el 2026-12-19"]:::espera
  T295["TASK-295 · ADR: confirmar approve y finish desde el movil cuando se trabaja en remote control"]:::marcha
  T296["TASK-296 · T-A confirmacion remota: detector de credenciales de persona y fallo cerrado de --confirmar github"]:::lista
  T297["TASK-297 · T-B confirmacion remota: verificacion D4 pura y claves Confirmacion reservadas"]:::lista
  T298["TASK-298 · T-D confirmacion remota: puerta del plan en carril con la review D4"]:::espera
  T299["TASK-299 · T-C confirmacion remota: approve --confirmar github, pedir y recoger"]:::espera
  T300["TASK-300 · T-E confirmacion remota: finish --confirmar github"]:::espera
  T301["TASK-301 · T-F confirmacion remota: enlace pendiente en la bandeja del panel"]:::espera
  T302["TASK-302 · T-G confirmacion remota: analisis de GitLab"]:::lista
  T092["TASK-092"]:::borde
  T134["TASK-134"]:::borde
  T261["TASK-261"]:::terminada
  T262["TASK-262"]:::borde
  T264["TASK-264"]:::terminada
  T265["TASK-265"]:::terminada
  T266["TASK-266"]:::terminada
  T269["TASK-269"]:::terminada
  T273["TASK-273"]:::terminada
  T274["TASK-274"]:::terminada
  T285["TASK-285"]:::terminada
  T286["TASK-286"]:::terminada
  T265 --> T267
  T261 --> T267
  T265 --> T268
  T266 --> T268
  T267 --> T268
  T264 --> T270
  T268 --> T270
  T270 --> T272
  T264 --> T276
  T265 --> T279
  T274 --> T279
  T276 --> T280
  T279 --> T280
  T261 --> T281
  T261 --> T282
  T261 --> T283
  T265 --> T284
  T265 --> T277
  T272 --> T277
  T276 --> T277
  T284 --> T277
  T277 --> T278
  T264 --> T271
  T269 --> T271
  T285 --> T271
  T265 --> T275
  T273 --> T275
  T274 --> T275
  T134 --> T275
  T286 --> T275
  T092 --> T222
  T261 --> T287
  T262 --> T294
  T297 --> T298
  T296 --> T299
  T297 --> T299
  T298 --> T299
  T299 --> T300
  T298 --> T300
  T299 --> T301
  classDef lista fill:#d4f7d4,stroke:#2e7d32
  classDef marcha fill:#d6e9ff,stroke:#1565c0
  classDef espera fill:#f3f3f3,stroke:#888888
  classDef terminada fill:#e8e8e8,stroke:#9e9e9e,color:#555555
  classDef borde fill:#ffffff,stroke:#999999,stroke-dasharray:2 2
```

## Terminadas

Total: 295.

<details>
<summary>Ver la lista</summary>

- TASK-001 — F1-0 Crear TaskCodeTwo (H1)
- TASK-002 — F1-1 ADR carpeta fija por tarea y rama de estado (H1)
- TASK-003 — F1-2 ADR escrituras atomicas, reserva de IDs y toma de tareas (H1)
- TASK-004 — F1-3 ADR flujo de ramas develop/main, rama por tarea, worktrees, release (H1)
- TASK-005 — F1-4 ADR capa de operaciones Git/GitHub deterministas y su contrato (H1)
- TASK-006 — F1-5 ADR puertas en GitHub (H1)
- TASK-007 — F1-6 ADR identidades del agente, del revisor y de la persona (H1)
- TASK-008 — F1-7 ADR verificacion en CI, perfiles, cache por SHA y runners (H1)
- TASK-009 — F1-8 ADR seguridad (H1)
- TASK-010 — F1-9 ADR formato de tarea, plan y especificacion (H1)
- TASK-011 — F1-10 ADR carriles y modo automatico (H1)
- TASK-012 — F1-11 ADR extensiones declaradas (H1)
- TASK-013 — F1-12 ADR actualizacion de proyectos entre versiones (H1)
- TASK-014 — F1-14 ADR distribucion e instalacion (H1)
- TASK-015 — F1-13 ADR adaptador de plataforma GitHub y GitLab (H1)
- TASK-016 — F2-1 Esqueleto: Rust, build reproducible (H2)
- TASK-017 — F2-2 Capa de operaciones Git deterministas (H2)
- TASK-018 — F2-3 Rama de estado (H2)
- TASK-019 — F2-4 Reserva de IDs por push atomico (H2)
- TASK-020 — F2-5 Modelo de tarea y parser/serializador de frontmatter YAML valido (H2)
- TASK-021 — F2-6 Adaptador GitHub (H2)
- TASK-022 — F2-9 Adaptador GitLab (H2)
- TASK-023 — F2-7 Configuracion minima con esquema validado y valores por defecto (H2)
- TASK-024 — F2-8 i18n de mensajes (H2)
- TASK-025 — F2-10 Build de ejecutables por sistema en la CI, firmados (H2)
- TASK-026 — F2-11 Instaladores de una linea (H2)
- TASK-027 — F2-12 tc2 actualizar --cli y aviso de version nueva (H2)
- TASK-028 — F3-1 tc2 init (H3)
- TASK-029 — F3-2 tc2 new e import en bloque con dependencias e hito (H3)
- TASK-030 — F3-3 tc2 next: lo listo para empezar por dependencias y prioridad (H3)
- TASK-031 — F3-4 tc2 roadmap: la vista para todos (H3)
- TASK-032 — F3-5 tc2 board y tc2 status (H3)
- TASK-033 — F3-6 start: toma atomica de la tarea, rama y worktree desde develop (H3)
- TASK-034 — F3-7 descartar y pausa (H3)
- TASK-035 — F3-8 doctor: entorno, rama de estado, permisos, rulesets y checks (H3)
- TASK-036 — F4-1 plan con brainstorm de roles (H4)
- TASK-037 — F4-2 approve con la identidad de la persona (H4)
- TASK-038 — F4-3 Aprobacion de un hito en lote (H4)
- TASK-039 — F4-4 Orquestador del modo automatico (H4)
- TASK-040a — ensayo y preparacion con la 0.23 (parte a de TASK-040) (H4)
- TASK-040b — corte y limpieza con tc2 (parte b de TASK-040) (H4)
- TASK-041 — F5-1 Workflow reutilizable de GitHub Actions y plantilla de GitLab (H5)
- TASK-042 — F5-2 Cache por SHA del arbol compartida (H5)
- TASK-043 — F5-3 Verificacion por impacto como paso de CI y completa en la cola (H5)
- TASK-044 — F5-4 Informe de verificacion en JSON para el revisor IA (H5)
- TASK-045 — F5-5 Runner self-hosted Windows por perfil (H5)
- TASK-046 — F5-6 Hook local rapido, opcional y con confianza (H5)
- TASK-047 — F6-1 Identidades: agente implementador (H6)
- TASK-048 — F6-2 review: abre el PR contra develop con la identidad del agente (H6)
- TASK-049 — F6-3 Revisor en CI con las skills de dominio de la 0.16 (H6)
- TASK-050 — F6-4 Busqueda de errores (H6)
- TASK-051 — F6-5 Hallazgos estructurados (H6)
- TASK-052 — F6-6 Rondas incrementales (H6)
- TASK-053 — F6-7 Defensa contra prompt injection en PR y tareas (H6)
- TASK-054a — modelo de puertas y operacion Terminar (parte a de TASK-054) (H7)
- TASK-054b — orden finish (parte b de TASK-054) (H7)
- TASK-055a — Resultado obligatorio en finish y autorrevision en la peticion de implementacion (parte a de TASK-055) (H7)
- TASK-055b — Regla 4D en las instrucciones de la revisora y en el informe (parte b de TASK-055) (H7)
- TASK-055c — finish exige Regla 4D en el ultimo informe de revision (parte c de TASK-055) (H7)
- TASK-056a — primitivas Git de tag y notas (parte a de TASK-056) (H7)
- TASK-056b — orden tc2 release (parte b de TASK-056) (H7)
- TASK-056c — hotfix por review y finish y release reproducible (parte c de TASK-056) (H7)
- TASK-057a — CHANGELOG en la rama de estado al publicar una release (parte a de TASK-057) (H7)
- TASK-057b — hotfix, convergencia y adendas de ADR (parte b de TASK-057) (H7)
- TASK-058a — nucleo metricas, fuente de la 0.16 y orden (parte a de TASK-058) (H8)
- TASK-058b — hallazgos por severidad y «a la primera» (parte b de TASK-058) (H8)
- TASK-058c — minutos de CI repetidos por la API (parte c de TASK-058) (H8)
- TASK-059 — F8-2 Presupuesto de tokens por carril con desglose (H8)
- TASK-060a — informe por versión frente a la anterior y auditorías (parte a de TASK-060) (H8)
- TASK-060b — ningún cambio del método sin dato (parte b de TASK-060) (H8)
- TASK-061a — operación espejo-tablero en el puerto y adaptador GitHub (parte a de TASK-061) (H8)
- TASK-061b — adaptador GitLab (parte b de TASK-061) (H8)
- TASK-061c — orden tc2 espejo (parte c de TASK-061) (H8)
- TASK-062a — referencia generada y ayuda en el terminal (parte a de TASK-062) (H8)
- TASK-062b — guía de una página y ensayo cronometrado (parte b de TASK-062) (H8)
- TASK-063a — planificar y --simular con movimientos, config, precondiciones y estado real (parte a de TASK-063) (H9)
- TASK-063b — bloques de adopcion (uso, hecho a mano, sin clasificar) (parte b de TASK-063) (H9)
- TASK-064a — conversion a formato 2 y plan con hash de contenido (parte a de TASK-064) (H9)
- TASK-064b — historia, transaccion y vuelta atras (parte b de TASK-064) (H9)
- TASK-064c — tc2 actualizar: criterio de salida y vuelta atras en rojo (parte c de TASK-064) (H9)
- TASK-066a — helpers comunes (parte a de TASK-066) (H9)
- TASK-066b — recorrido, fases de altas, toma y tablero (parte b de TASK-066) (H9)
- TASK-066c — recorrido, fases de solape, abandono/reasignacion y merge (parte c de TASK-066) (H9)
- TASK-066d — variantes reales `#[ignore]` (parte d de TASK-066) (H9)
- TASK-067a — catalogo comun y ningun contenido hostil ejecuta codigo (parte a de TASK-067) (H9)
- TASK-067b — ninguna entrada hostil salta una puerta y adenda de F1-8 (parte b de TASK-067) (H9)
- TASK-068a — encargo y auditoria volcada sin retocar (parte a de TASK-068) (H9)
- TASK-068b — verificacion, comparacion, barrido y seguimientos (parte b de TASK-068) (H9)
- TASK-069a — Topoplanet migrado de verdad (parte a de TASK-069) (H9)
- TASK-071a — workflow de instalacion limpia y primera tarea en CI (parte a de TASK-071) (H9)
- TASK-071b — ensayo cronometrado de la guia y marketplace (parte b de TASK-071) (H9)
- TASK-073 — F1-15 ADR seleccion de skills, agentes y modelo por tarea y rol (H1)
- TASK-074 — F1-16 ADR lotes desatendidos con revision humana al final (H1)
- TASK-075 — F1-17 ADR progreso en vivo y estimacion de tiempo (H1)
- TASK-076 — F2-4b Nombres unicos de tarea y rama (H2)
- TASK-077 — F2-13 Identidad de la persona desde la plataforma (H2)
- TASK-078 — F2-14 tc2 desinstalar: quitar TaskCodeTwo de forma limpia (H2)
- TASK-079 — F3-5b status y roadmap siempre frescos (H3)
- TASK-080 — F3-9 Inventario de skills y agentes instalados (H3)
- TASK-081 — F3-10 Liberar y reasignar tareas abandonadas (H3)
- TASK-082 — F3-11 Aviso de solape entre tareas en curso (H3)
- TASK-083 — F3-13 Estimacion por fase de cada tarea al planificar (H3)
- TASK-084 — F3-12 Progreso en vivo: fases que faltan y tiempo restante (H3)
- TASK-085 — F4-6 plan propone skills, agentes y modelo por rol (H4)
- TASK-086 — F4-7 taskctl lote: secuencia de tareas sin preguntas (H4)
- TASK-087a — Arrastres de TASK-086 y TASK-039 (parte a de TASK-087) (H4)
- TASK-087b — Apartar en cascada (parte b de TASK-087) (H4)
- TASK-087c — --reanudar y reconciliacion (parte c de TASK-087) (H4)
- TASK-087d — Presupuesto (parte d de TASK-087) (H4)
- TASK-087e — Informe del lote (parte e de TASK-087) (H4)
- TASK-088 — F4-9 Progreso del lote en el terminal (H4)
- TASK-089a — datos de eleccion, hallazgos desglosados y escapados (parte a de TASK-089) (H8)
- TASK-089b — formula pura y `tc2 metricas --acierto` (parte b de TASK-089) (H8)
- TASK-089c — el acierto en el informe por version (parte c de TASK-089) (H8)
- TASK-090a — error guardado al cerrar y resumen de finish (parte a de TASK-090) (H8)
- TASK-090b — calibracion en el informe por version (parte b de TASK-090) (H8)
- TASK-090c — metricas finales del lote (parte c de TASK-090) (H8)
- TASK-091a — ampliar lote.rs a 10 tareas (parte a de TASK-091) (H9)
- TASK-091b — lote real de 4 tareas en el E2E (parte b de TASK-091) (H9)
- TASK-093a — proyecto, puerta y simular (parte a de TASK-093) (H9)
- TASK-094 — F1-18 ADR hito de decisiones (ADR) en init y en actualizar (H1)
- TASK-095 — F1-19 ADR memoria del proyecto: indice de contexto, etiquetas y busqueda (H1)
- TASK-113 — Puerta de valor F10: informe, datos y descarte del H10 (H1)
- TASK-114 — F2-12b Lanzador del plugin que fija la version del CLI (H0)
- TASK-115 — Seguimiento de F2-12: menores de actualizar --cli y mock HTTP estable (H0)
- TASK-116 — Nombres de la 2.0 alineados con F1-12 D1a (H0)
- TASK-117 — Seguimiento de F2-14: menores aceptados de tc2 desinstalar (H0)
- TASK-118 — Aplicar las puertas (rulesets) desde tc2 init (H0)
- TASK-119 — Seguimiento de F3-1: menores aceptados de tc2 init (H0)
- TASK-120 — Seguimiento de F3-2: menores aceptados de tc2 import (H0)
- TASK-121 — Seguimiento de F3-3: menores aceptados de tc2 next (H0)
- TASK-122 — tc2 roadmap --grafo: grafo completo de tareas (RF-04) (H0)
- TASK-123 — Seguimiento de F3-4: menores aceptados de tc2 roadmap (H0)
- TASK-124 — Seguimiento de F3-5: menores aceptados de tc2 board y status (H0)
- TASK-125 — Seguimiento de F3-10: quitar la copia vieja de la regla de actividad (H0)
- TASK-126 — Seguimiento de F3-13: historia=sin-log en new e import y generador de la paridad (H0)
- TASK-127 — Escrituras de estado con muchos ficheros fallan en Windows (git hash-object) (H0)
- TASK-128 — Seguimiento de F3-11 y F3-12: aviso de solape contra uno mismo, textos al catalogo y test intermitente de progreso (H0)
- TASK-129 — F11-1 ADR panel web de tc2: servidor local de solo lectura, Vue y origen de los datos (H11)
- TASK-130 — F11-2 Datos del panel: tareas con estado, hito, persona, dependencias, tokens por fase y fechas (H11)
- TASK-137 — F6-3 seguimiento: revision-ia cita el informe del run de origen cuando la verificacion sale de cache (H6)
- TASK-138 — Auditoria 4D de todo el codigo de TaskCodeTwo (H0)
- TASK-139 — Auditoria 4D: A1 plataforma e identidad (11 IMPORTANTE) (H0)
- TASK-140 — Auditoria 4D: A2 hallazgos y revision (7 IMPORTANTE) (H0)
- TASK-141 — Auditoria 4D: A3 plan, importar y alta (5 IMPORTANTE) (H0)
- TASK-142 — Auditoria 4D: A4 git, rama de estado y toma (9 IMPORTANTE) (H0)
- TASK-143 — Auditoria 4D: A5 seleccion, inventario, recursos y doctor (6 IMPORTANTE) (H0)
- TASK-144 — Auditoria 4D: A6 estimacion, progreso, roadmap y tablero (6 IMPORTANTE) (H0)
- TASK-145 — Auditoria 4D: A7 config, init, desinstalar, i18n, confianza y ciclo (8 IMPORTANTE) (H0)
- TASK-146 — Auditoria 4D: A8 transversal, actualizar_cli, instalacion, contrato, dato y xtask (7 IMPORTANTE) (H0)
- TASK-147 — Auditoria 4D: A10 scripts de CI e instaladores (4 IMPORTANTE) (H0)
- TASK-148a — lanzador del binario en tests/comun (A8-02, absorbe A5-07) (parte a de TASK-148) (H0)
- TASK-148b — escenario ssh, git de sistema y operacion de prueba (A8-01, A8-16, A3-06, A4-09, A8-20 integracion) (parte b de TASK-148) (H0)
- TASK-148c — servidor HTTP de los tests con comun::http_mock (A8-11) (parte c de TASK-148) (H0)
- TASK-148d — instantanea de carpeta comun (A8-12, absorbe A7-06) (parte d de TASK-148) (H0)
- TASK-148e — soporte comun de los tests unitarios (A8-18, A8-20 unitarios) (parte e de TASK-148) (H0)
- TASK-148f — dobles de Plataforma con Parcial y Doble (A8-05, absorbe A2-06) (parte f de TASK-148) (H0)
- TASK-149 — Auditoria 4D: capa comun de ordenes y operaciones con dueno (6 IMPORTANTE) (H0)
- TASK-150 — Auditoria 4D: utilidades comunes de E-S y tiempo (4 IMPORTANTE) (H0)
- TASK-151 — Regla 4D: Identidad de tarea y arreglo de formato-1 (H0)
- TASK-152 — Regla 4D: Saneado de texto y escape de ordenes (H0)
- TASK-153 — Regla 4D: SHA y primera linea de stderr (H0)
- TASK-154 — Regla 4D: Capa de ordenes de git y estado (H0)
- TASK-155 — Regla 4D: Preambulo de ordenes con dueno (H0)
- TASK-156 — Regla 4D: Alta, importar y regeneracion del ROADMAP (H0)
- TASK-157 — Regla 4D: Adaptadores de plataforma (H0)
- TASK-158 — Regla 4D: Soporte de tests unitarios (H0)
- TASK-159 — Regla 4D: tests/comun, entornos y git (H0)
- TASK-160 — Regla 4D: tests/comun, lanzadores y fotos (H0)
- TASK-161 — Regla 4D: Fecha, lectura y proceso (H0)
- TASK-162 — Regla 4D: Tablas Markdown, eventos y estados (H0)
- TASK-163 — Regla 4D: Listas repetidas en verificacion, revision e i18n (H0)
- TASK-164 — Regla 4D: Seleccion (H0)
- TASK-165 — Regla 4D: init, desinstalar y doctor (H0)
- TASK-166 — Regla 4D: Tests que no prueban (H0)
- TASK-167 — Regla 4D: Scripts, workflows y xtask (H0)
- TASK-168 — Regla 4D: Menores de codigo (H0)
- TASK-169 — Regla 4D: Menores de documentacion, tests y fixtures (H0)
- TASK-170a — reutilizacion obligatoria en approve (parte a de TASK-170) (H7)
- TASK-170b — autorrevision 4D exigida en review y Disfraz mas estricto (parte b de TASK-170) (H7)
- TASK-170c — candidatos de duplicacion deterministas en local (parte c de TASK-170) (H7)
- TASK-171 — F9-0 Rectificar el H9: piloto unico en Topoplanet (H9)
- TASK-172a — pausa con worktree, push, nota y reanudar (parte a de TASK-172) (H3)
- TASK-172b — coste al parar (parte b de TASK-172) (H3)
- TASK-173 — tc2 finish encola en la merge queue (H0)
- TASK-174 — tc2 finish comprueba la base del PR (H0)
- TASK-175 — orden que escriba la Autorrevision en la rama de estado (H0)
- TASK-176 — avisos de desviacion y diluvio de la Regla 4D (H0)
- TASK-177 — medicion de la Regla 4D entre auditorias (H0)
- TASK-178 — candidatos 4D en el prompt del revisor IA de CI (H0)
- TASK-179 — descartar el codigo movido en los candidatos 4D (H0)
- TASK-180a — tc2 carril y workflow que publica el check carril (parte a de TASK-180) (H0)
- TASK-181 — helper comun del parseo del id de tarea en las ordenes (H0)
- TASK-182 — helper de test para convertir listas de str en Vec de String (H0)
- TASK-183 — unificar los comparadores de globs (H0)
- TASK-184 — tc2 resultado: escribir el Resultado de una tarea en la rama de estado (H0)
- TASK-185a — `## Modelos` y la orden `tc2 modelos` (parte a de TASK-185) (H0)
- TASK-185b — `metricas --acierto` con el modelo usado (parte b de TASK-185) (H0)
- TASK-186 — historia de la rama de estado de tc2 actualizar (parte b de TASK-064b) (H9)
- TASK-187a — puerto y lecturas (45 min; criterios 7, 8, 9 en su mitad de planificar, 11 y la mitad del hash del 1) (parte a de TASK-187) (H9)
- TASK-187b — `--plan` y rechazos sin escribir (55 min; criterios 1, 6 y 12) (parte b de TASK-187) (H9)
- TASK-187c — marcador y escritura hasta `fijar` (55 min; criterio 10, y 2 y 3 hasta `fijar`) (parte c de TASK-187) (H9)
- TASK-187d — comprobar HEAD, switch y montaje (55 min; criterio 4, y 2 y 3 desde el switch) (parte d de TASK-187) (H9)
- TASK-187e — reanudacion (55 min; criterio 5 y la mitad "migra" del 9) (parte e de TASK-187) (H9)
- TASK-188 — variantes reales GitLab y limite F2-13 (parte b de TASK-066d) (H9)
- TASK-189 — Hooks del proyecto en tc2 guardar y en los push de codigo (H0)
- TASK-190 — Confianza de verificar con cierre vacio: fallar cerrado (F9-6 N1) (H9)
- TASK-191 — plataforma.api solo hacia el host de origin o una lista local (F9-6 N2) (H9)
- TASK-192 — Hooks desactivados de verdad en Windows: core.hooksPath sin /dev/null (F9-6 N3) (H9)
- TASK-193a — manifiestos, test xtask y ensayo con la forma real (parte a de TASK-193) (H0)
- TASK-193b — release, cli.lock por PR e instalacion real (parte b de TASK-193) (H0)
- TASK-194 — primera-tarea.sh: MENORES de la revision de TASK-071a (H0)
- TASK-195a — guia y test en el repo (parte a de TASK-195) (H0)
- TASK-195b — ensayo hasta finish (parte b de TASK-195) (H0)
- TASK-196a — ADR, workflow, lint y tests en el repo (parte a de TASK-196) (H0)
- TASK-196b — token, secreto y lote E2E real (parte b de TASK-196) (H0)
- TASK-197 — Valor por defecto de confianza_incluye (IMP-2 de TASK-190) (H0)
- TASK-198 — Mensajes de tc2 para la persona: finish sin workflow, ayuda de identidad y plan, URL del PR (H0)
- TASK-199 — tc2 actualizar: push en verde y esperando motivo=pr (parte b de TASK-064c) (H9)
- TASK-200a — opcion --deshacer, rechazos y extracciones (parte a de TASK-200) (H9)
- TASK-200b — revert, congelacion y publicacion (parte b de TASK-200) (H9)
- TASK-201a — claves del criterio en verde y notas del ADR F1-12 (parte a de TASK-201) (H9)
- TASK-201b — medida real sobre la copia de Topoplanet (parte b de TASK-201) (H9)
- TASK-202a — skills en el plugin y prefijo taskcodetwo (parte a de TASK-202) (H9)
- TASK-202b — workflow sin plugin externo y E2E (parte b de TASK-202) (H9)
- TASK-203 — Revisoras duplicadas en local con taskcode-plugin y taskcodetwo instalados a la vez (H0)
- TASK-204 — E2E de la revision IA con las revisoras de TaskCodeTwo (criterio 2 de TASK-202b) (H9)
- TASK-207 — el lote no integra con la verificacion en rojo (H0)
- TASK-208 — el lote se repite sin fin si una correccion no deja commit (H0)
- TASK-209a — modo de revision y review local (parte a de TASK-209) (H0)
- TASK-209b — auto sin parada (parte b de TASK-209) (H0)
- TASK-209c — finish con la rama ya mergeada (parte c de TASK-209) (H0)
- TASK-209d — TASK-206 en Ci (parte d de TASK-209) (H0)
- TASK-209e — guias (parte e de TASK-209) (H0)
- TASK-211 — Inventario sin perdida de TaskCode 0.16/0.2x hacia la 2.0 (H9)
- TASK-212a — catálogo y modelo (120 min) (parte a de TASK-212) (H9)
- TASK-212b — plan e historia (120 min) (parte b de TASK-212) (H9)
- TASK-212c — informe (120 min) (parte c de TASK-212) (H9)
- TASK-212d — recuperación (parte d de TASK-212) (H9)
- TASK-213 — Estudio y prototipo del dashboard del panel con datos reales (H11)
- TASK-214 — GitLab: finish lee el status revision-ia tras un merge a mano (H0)
- TASK-215 — Ensayo de recuperacion del legado en una copia de Topoplanet (H9)
- TASK-216 — actualizar --informe tiene en cuenta las recuperaciones del legado (H9)
- TASK-217a — tc2 doctor avisa de la 0.23 activa en un proyecto migrado (parte a de TASK-217) (H9)
- TASK-217b — tc2 no actua en un proyecto sin migrar (parte b de TASK-217) (H9)
- TASK-218 — Ocultar la migracion desde TaskCode de la referencia y las guias (H9)
- TASK-221 — confianza_incluye en la config para confiar en cargo xtask verificar (H0)
- TASK-224 — Agentes de rol y revisoras propios de tc2, sin depender del plugin legado (H0)
- TASK-226 — F9-3 parte a: registro de pasos, FORMATO_ACTUAL y planificacion de la cadena 2.x (troceo de TASK-065) (H9)
- TASK-227 — F9-3 parte b: aplicar y deshacer la cadena 2.x y prueba 2.0 a 2.1 (troceo de TASK-065) (H9)
- TASK-228 — doctor parte a: ok en exclude, gitignore y versionar tras migrar (troceo de TASK-210) (H0)
- TASK-229 — doctor parte b: aviso del worktree de estado con cambios sin guardar (troceo de TASK-210) (H0)
- TASK-230 — doctor parte c: atajo de las guias y test de revisado_en_ci (troceo de TASK-210) (H0)
- TASK-231 — fricciones parte a: salida limpia, auto terminada y precondicion de autorrevision (troceo de TASK-225) (H0)
- TASK-232 — fricciones parte b: rondas locales y linea 4D de la autorrevision (troceo de TASK-225) (H0)
- TASK-233 — fricciones parte c: tokens por fase y tipo chore (troceo de TASK-225) (H0)
- TASK-234 — fricciones parte d: devolver al plan, rama heredada y avisos falsos de review (troceo de TASK-225) (H0)
- TASK-235 — check carril parte a: puerta del plan aprobado en tc2 carril (troceo de TASK-180b) (H0)
- TASK-236 — check carril parte b: paso calcular, concurrency y E2E antes de la 205 (troceo de TASK-180b) (H0)
- TASK-237 — check carril parte c: hotfix con revision-ia y D6a, tras TASK-205 (troceo de TASK-180b) (H0)
- TASK-238 — la CI reconoce las ramas chore de las tareas (H0)
- TASK-239 — doctor da ok a la status line si ya esta en la configuracion de Claude (H0)
- TASK-240 — F11-4a Servidor local de tc2 panel: puerto libre, seguridad y pagina estatica (H11)
- TASK-241 — F11-4b App Vue embebida en tc2 panel: build reproducible con xtask web (H11)
- TASK-242 — F11-3a Coste por tarea en metricas: tarifas por modelo configurables y calculo exacto en enteros (H11)
- TASK-243 — F11-3b Coste por tarea en tc2 panel --json (H11)
- TASK-244 — F11-9a Bandeja Pendiente de ti en tc2 panel --json (H11)
- TASK-245 — F11-9b Confirmacion personal y accion de una tarea desde el panel (H11)
- TASK-246 — F11-9c Lote de aprobar y cerrar por POST desde el panel (H11)
- TASK-248 — Confiar exige a la persona (parte a de TASK-247) (H0)
- TASK-249 — Aviso del hook y adenda F1-8 de quien confia (parte b de TASK-247) (H0)
- TASK-251 — grafo comparte el detector de ciclos (parte a de TASK-250) (H0)
- TASK-252 — operacion CambiarDependencias en la rama de estado (parte b de TASK-250) (H0)
- TASK-253 — orden tc2 dependencias con persona exigida (parte c de TASK-250) (H0)
- TASK-254 — init --aplicar-puertas lee los checks del segundo padre del merge commit (parte a de TASK-205) (H0)
- TASK-255 — carril con workflow_run sin pull_request_target y E2E sin la politica 33943 (parte b de TASK-205) (H0)
- TASK-256 — Fricciones del ciclo halladas en las TASK-236 a 238 (H0)
- TASK-257 — Windows Hello con la cara: presencia sin intencion en --confirmar so (H11)
- TASK-258 — finish por POST del panel con una tarea y la punta de la rama exigida (H11)
- TASK-259 — Trailers Origen y Lote en los commits del lote de approve (H11)
- TASK-261 — Orden de tc2 para reescribir criterios de una tarea con permiso de la persona (H11)
- TASK-263 — ADR: el panel como puesto de trabajo unico de la persona (H11)
- TASK-264 — Panel: tres familias de pestanas Informacion, Trabajo y Accion (H0)
- TASK-265 — Confirmar so en todas las ordenes de persona (H0)
- TASK-266 — Cerrojo de confirmacion por usuario (H0)
- TASK-269 — PoC minima de la consola del agente (H0)
- TASK-273 — Reparto en cadenas por persona (modulo reparto) (H0)
- TASK-274 — Campo papel en personas.yml (solo esquema) (H0)
- TASK-285 — finish exige persona siempre (H0)
- TASK-286 — reasignar solo por persona: el agente nunca asigna (H0)
- TASK-288 — PoC N6b: contencion de permisos de la consola del agente (H0)
- TASK-289 — finish confirmado: test del confirmador real por el binario y rechazos en la referencia (H0)
- TASK-290 — Trailers del lote: claves reservadas en el sello y tests del agrupado (H0)
- TASK-291 — N2 parte b: --confirmar so en pedir-cambios, reasignar, liberar y dependencias (H0)
- TASK-292 — N2 parte c: --confirmar so en confiar, init y actualizar --plan (H0)

</details>

## Descartadas

Total: 10.

<details>
<summary>Ver la lista</summary>

- TASK-065 — F9-3 Actualizaciones entre versiones de la 2.x (H9) — motivo: Troceada por decision de Carlos (2026-12-19) en TASK-226 (parte a) y TASK-227 (parte b), segun la seccion Troceo de su plan
- TASK-131 — F11-3 Coste por tarea: tarifas por modelo configurables y desglose de entrada, salida y cache (H11) — motivo: Troceada por la regla de una hora (plan de 280 min) en TASK-242 (parte a, calculo en metricas) y TASK-243 (parte b, tc2 panel --json); el plan unificado sigue en planificacion/plan-final.md
- TASK-132 — F11-4 Esqueleto web Vue servido por tc2 panel: pestanas, tema y build embebido (H11) — motivo: Troceada por la regla de una hora (plan de 500 min) en TASK-240 (parte a, servidor) y TASK-241 (parte b, app Vue); el plan unificado sigue en planificacion/plan-final.md
- TASK-180b — el check carril impone las puertas del carril (parte b de TASK-180) (H0) — motivo: Troceada por decision de Carlos (2026-12-19) en TASK-235 (a), TASK-236 (b) y TASK-237 (c, tras TASK-205), segun la seccion Troceo de su plan
- TASK-205 — carril sin pull_request_target (bloqueado por defecto en repos publicos) (H0) — motivo: Troceada en TASK-254 (a, segundo padre en github.rs) y TASK-255 (b, llamador workflow_run, docs, adenda F1-8 y E2E sin la politica 33943), segun la seccion Troceo de su plan; decision por defecto con lo recomendado (2026-12-23)
- TASK-210 — doctor sin avisos falsos tras migrar y aviso del worktree de estado (H0) — motivo: Troceada por decision de Carlos (2026-12-19) en TASK-228 (210a), TASK-229 (210b) y TASK-230 (210c), segun la seccion Troceo de su plan
- TASK-223 — Panel de trabajo: aprobar y cerrar desde el panel, una a una o por lotes (H0) — motivo: Troceada por la regla de una hora en TASK-244 (bandeja), TASK-245 (confirmacion y accion) y TASK-246 (POST y lote); la 245 y la 246 esperan decisiones de Carlos sobre RR-04
- TASK-225 — Fricciones de tc2 encontradas en su uso real (TASK-040b a 224) (H0) — motivo: Troceada por decision de Carlos (2026-12-19) en TASK-231 (a), TASK-232 (b), TASK-233 (c) y TASK-234 (d), segun la seccion Troceo de su plan
- TASK-247 — tc2 confiar exige a la persona o el hook muestra cambiado (H0) — motivo: Troceada en TASK-248 (parte a, puerta de persona en confiar) y TASK-249 (parte b, aviso del hook y adenda F1-8); plan de 110 min con troceo recomendado
- TASK-250 — tc2 dependencias: cambiar las dependencias de una tarea sin empezar (H0) — motivo: troceada en TASK-251 (detector de ciclos en grafo), TASK-252 (operacion CambiarDependencias) y TASK-253 (orden tc2 dependencias con persona)

</details>
