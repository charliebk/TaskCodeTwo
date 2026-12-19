# Roadmap de tareas

<!-- generado por taskctl; formato 1; no editar fuera de la zona manual -->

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

Orden en que se hacen las tareas, agrupadas por hito (campo `sprint` de cada tarea). Sale de las dependencias: ninguna tarea va antes que aquellas de las que depende y, a igualdad, va primero la del hito anterior (en el orden de los `### Hn — título` de la zona manual) y luego la de número menor. taskctl lo regenera en cada transición que cae en la rama de integración; solo la zona manual se edita a mano.

- **En marcha:** TASK-040a (en diseño), TASK-069b (en diseño)
- **Listas para empezar:** TASK-065, TASK-218, TASK-129, TASK-180b, TASK-194, TASK-197, TASK-198, TASK-205, TASK-210, TASK-214

## H1 — Arranque y decisiones de arquitectura (ADR)

21 de 21 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-001 | F1-0 Crear TaskCodeTwo | — | — | ✅ terminada |
| — | TASK-002 | F1-1 ADR carpeta fija por tarea y rama de estado | — | TASK-001 | ✅ terminada |
| — | TASK-003 | F1-2 ADR escrituras atomicas, reserva de IDs y toma de tareas | — | TASK-002 | ✅ terminada |
| — | TASK-004 | F1-3 ADR flujo de ramas develop/main, rama por tarea, worktrees, release | — | TASK-001 | ✅ terminada |
| — | TASK-005 | F1-4 ADR capa de operaciones Git/GitHub deterministas y su contrato | — | TASK-004 | ✅ terminada |
| — | TASK-006 | F1-5 ADR puertas en GitHub | — | TASK-004 | ✅ terminada |
| — | TASK-007 | F1-6 ADR identidades del agente, del revisor y de la persona | — | TASK-006 | ✅ terminada |
| — | TASK-008 | F1-7 ADR verificacion en CI, perfiles, cache por SHA y runners | — | TASK-006 | ✅ terminada |
| — | TASK-009 | F1-8 ADR seguridad | — | TASK-007, TASK-008 | ✅ terminada |
| — | TASK-010 | F1-9 ADR formato de tarea, plan y especificacion | — | TASK-002 | ✅ terminada |
| — | TASK-011 | F1-10 ADR carriles y modo automatico | — | TASK-006 | ✅ terminada |
| — | TASK-012 | F1-11 ADR extensiones declaradas | — | TASK-002, TASK-008 | ✅ terminada |
| — | TASK-013 | F1-12 ADR actualizacion de proyectos entre versiones | — | TASK-002, TASK-010 | ✅ terminada |
| — | TASK-014 | F1-14 ADR distribucion e instalacion | — | TASK-001 | ✅ terminada |
| — | TASK-015 | F1-13 ADR adaptador de plataforma GitHub y GitLab | — | TASK-005 | ✅ terminada |
| — | TASK-073 | F1-15 ADR seleccion de skills, agentes y modelo por tarea y rol | — | TASK-010, TASK-011 | ✅ terminada |
| — | TASK-074 | F1-16 ADR lotes desatendidos con revision humana al final | — | TASK-006, TASK-011 | ✅ terminada |
| — | TASK-075 | F1-17 ADR progreso en vivo y estimacion de tiempo | — | TASK-010, TASK-011 | ✅ terminada |
| — | TASK-094 | F1-18 ADR hito de decisiones (ADR) en init y en actualizar | — | TASK-012, TASK-013 | ✅ terminada |
| — | TASK-095 | F1-19 ADR memoria del proyecto: indice de contexto, etiquetas y busqueda | — | TASK-002, TASK-010, TASK-012, TASK-014 | ✅ terminada |
| — | TASK-113 | Puerta de valor F10: informe, datos y descarte del H10 | simple | — | ✅ terminada |

## H2 — Núcleo

15 de 15 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-016 | F2-1 Esqueleto: Rust, build reproducible | — | TASK-001, TASK-002, TASK-003, TASK-004, TASK-005, TASK-006, TASK-007, TASK-008, TASK-009, TASK-010, TASK-011, TASK-012, TASK-013, TASK-014, TASK-015, TASK-073, TASK-074, TASK-075, TASK-094 | ✅ terminada |
| — | TASK-017 | F2-2 Capa de operaciones Git deterministas | — | TASK-005, TASK-016 | ✅ terminada |
| — | TASK-018 | F2-3 Rama de estado | — | TASK-002, TASK-003, TASK-017 | ✅ terminada |
| — | TASK-019 | F2-4 Reserva de IDs por push atomico | — | TASK-018 | ✅ terminada |
| — | TASK-020 | F2-5 Modelo de tarea y parser/serializador de frontmatter YAML valido | — | TASK-010 | ✅ terminada |
| — | TASK-021 | F2-6 Adaptador GitHub | — | TASK-015, TASK-017 | ✅ terminada |
| — | TASK-022 | F2-9 Adaptador GitLab | — | TASK-015, TASK-017 | ✅ terminada |
| — | TASK-023 | F2-7 Configuracion minima con esquema validado y valores por defecto | — | TASK-011 | ✅ terminada |
| — | TASK-024 | F2-8 i18n de mensajes | — | TASK-016 | ✅ terminada |
| — | TASK-025 | F2-10 Build de ejecutables por sistema en la CI, firmados | — | TASK-014, TASK-016 | ✅ terminada |
| — | TASK-026 | F2-11 Instaladores de una linea | — | TASK-025 | ✅ terminada |
| — | TASK-027 | F2-12 tc2 actualizar --cli y aviso de version nueva | — | TASK-025 | ✅ terminada |
| — | TASK-076 | F2-4b Nombres unicos de tarea y rama | — | TASK-019 | ✅ terminada |
| — | TASK-077 | F2-13 Identidad de la persona desde la plataforma | — | TASK-007, TASK-021, TASK-022 | ✅ terminada |
| — | TASK-078 | F2-14 tc2 desinstalar: quitar TaskCodeTwo de forma limpia | — | TASK-018, TASK-025, TASK-027, TASK-116 | ✅ terminada |

## H3 — Comandos del flujo

16 de 16 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-028 | F3-1 tc2 init | — | TASK-018, TASK-021 | ✅ terminada |
| — | TASK-029 | F3-2 tc2 new e import en bloque con dependencias e hito | — | TASK-019, TASK-020 | ✅ terminada |
| — | TASK-030 | F3-3 tc2 next: lo listo para empezar por dependencias y prioridad | — | TASK-029 | ✅ terminada |
| — | TASK-031 | F3-4 tc2 roadmap: la vista para todos | — | TASK-018 | ✅ terminada |
| — | TASK-032 | F3-5 tc2 board y tc2 status | — | TASK-018, TASK-021 | ✅ terminada |
| — | TASK-033 | F3-6 start: toma atomica de la tarea, rama y worktree desde develop | — | TASK-017, TASK-018 | ✅ terminada |
| — | TASK-034 | F3-7 descartar y pausa | — | TASK-018 | ✅ terminada |
| — | TASK-035 | F3-8 doctor: entorno, rama de estado, permisos, rulesets y checks | — | TASK-028 | ✅ terminada |
| — | TASK-079 | F3-5b status y roadmap siempre frescos | — | TASK-032 | ✅ terminada |
| — | TASK-080 | F3-9 Inventario de skills y agentes instalados | — | TASK-016, TASK-073 | ✅ terminada |
| — | TASK-081 | F3-10 Liberar y reasignar tareas abandonadas | — | TASK-033 | ✅ terminada |
| — | TASK-082 | F3-11 Aviso de solape entre tareas en curso | — | TASK-033 | ✅ terminada |
| — | TASK-083 | F3-13 Estimacion por fase de cada tarea al planificar | — | TASK-029, TASK-075 | ✅ terminada |
| — | TASK-084 | F3-12 Progreso en vivo: fases que faltan y tiempo restante | — | TASK-018, TASK-083 | ✅ terminada |
| — | TASK-172a | pausa con worktree, push, nota y reanudar (parte a de TASK-172) | media | — | ✅ terminada |
| — | TASK-172b | coste al parar (parte b de TASK-172) | media | TASK-172a | ✅ terminada |

## H4 — Diseño, aprobación y relevo

12 de 14 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-036 | F4-1 plan con brainstorm de roles | — | TASK-029 | ✅ terminada |
| — | TASK-037 | F4-2 approve con la identidad de la persona | — | TASK-007, TASK-036 | ✅ terminada |
| — | TASK-038 | F4-3 Aprobacion de un hito en lote | — | TASK-037 | ✅ terminada |
| — | TASK-085 | F4-6 plan propone skills, agentes y modelo por rol | — | TASK-036, TASK-049, TASK-080 | ✅ terminada |
| — | TASK-039 | F4-4 Orquestador del modo automatico | — | TASK-033, TASK-037, TASK-048, TASK-085 | ✅ terminada |
| — | TASK-086 | F4-7 taskctl lote: secuencia de tareas sin preguntas | — | TASK-039, TASK-074, TASK-085 | ✅ terminada |
| — | TASK-088 | F4-9 Progreso del lote en el terminal | — | TASK-084, TASK-086 | ✅ terminada |
| — | TASK-087a | Arrastres de TASK-086 y TASK-039 (parte a de TASK-087) | — | TASK-058a, TASK-086 | ✅ terminada |
| — | TASK-087b | Apartar en cascada (parte b de TASK-087) | — | TASK-087a | ✅ terminada |
| — | TASK-087c | --reanudar y reconciliacion (parte c de TASK-087) | — | TASK-087b | ✅ terminada |
| — | TASK-087d | Presupuesto (parte d de TASK-087) | — | TASK-087c | ✅ terminada |
| — | TASK-087e | Informe del lote (parte e de TASK-087) | — | TASK-087d | ✅ terminada |
| 2 | TASK-040a | ensayo y preparacion con la 0.23 (parte a de TASK-040) | — | TASK-039, TASK-064c, TASK-217b | ▶ en diseño |
| 3 | TASK-040b | corte y limpieza con tc2 (parte b de TASK-040) | — | TASK-040a | espera a TASK-040a |

## H5 — Verificación sin redundancia

6 de 6 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-041 | F5-1 Workflow reutilizable de GitHub Actions y plantilla de GitLab | — | TASK-008 | ✅ terminada |
| — | TASK-042 | F5-2 Cache por SHA del arbol compartida | — | TASK-041 | ✅ terminada |
| — | TASK-043 | F5-3 Verificacion por impacto como paso de CI y completa en la cola | — | TASK-041 | ✅ terminada |
| — | TASK-044 | F5-4 Informe de verificacion en JSON para el revisor IA | — | TASK-041 | ✅ terminada |
| — | TASK-045 | F5-5 Runner self-hosted Windows por perfil | — | TASK-009, TASK-041 | ✅ terminada |
| — | TASK-046 | F5-6 Hook local rapido, opcional y con confianza | — | TASK-009 | ✅ terminada |

## H6 — Revisión con identidad y búsqueda de errores

8 de 8 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-047 | F6-1 Identidades: agente implementador | — | TASK-007 | ✅ terminada |
| — | TASK-048 | F6-2 review: abre el PR contra develop con la identidad del agente | — | TASK-021, TASK-047 | ✅ terminada |
| — | TASK-049 | F6-3 Revisor en CI con las skills de dominio de la 0.16 | — | TASK-044, TASK-048 | ✅ terminada |
| — | TASK-050 | F6-4 Busqueda de errores | — | TASK-049 | ✅ terminada |
| — | TASK-051 | F6-5 Hallazgos estructurados | — | TASK-050 | ✅ terminada |
| — | TASK-052 | F6-6 Rondas incrementales | — | TASK-051 | ✅ terminada |
| — | TASK-053 | F6-7 Defensa contra prompt injection en PR y tareas | — | TASK-009, TASK-049 | ✅ terminada |
| — | TASK-137 | F6-3 seguimiento: revision-ia cita el informe del run de origen cuando la verificacion sale de cache | — | — | ✅ terminada |

## H7 — Integración y publicación

13 de 13 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-054a | modelo de puertas y operacion Terminar (parte a de TASK-054) | — | TASK-018, TASK-051 | ✅ terminada |
| — | TASK-054b | orden finish (parte b de TASK-054) | — | TASK-054a | ✅ terminada |
| — | TASK-055a | Resultado obligatorio en finish y autorrevision en la peticion de implementacion (parte a de TASK-055) | — | TASK-054a, TASK-054b | ✅ terminada |
| — | TASK-055b | Regla 4D en las instrucciones de la revisora y en el informe (parte b de TASK-055) | — | TASK-055a | ✅ terminada |
| — | TASK-055c | finish exige Regla 4D en el ultimo informe de revision (parte c de TASK-055) | — | TASK-055b | ✅ terminada |
| — | TASK-056a | primitivas Git de tag y notas (parte a de TASK-056) | — | TASK-017 | ✅ terminada |
| — | TASK-056b | orden tc2 release (parte b de TASK-056) | — | TASK-056a | ✅ terminada |
| — | TASK-056c | hotfix por review y finish y release reproducible (parte c de TASK-056) | — | TASK-056b | ✅ terminada |
| — | TASK-057a | CHANGELOG en la rama de estado al publicar una release (parte a de TASK-057) | — | TASK-056a, TASK-056b, TASK-056c | ✅ terminada |
| — | TASK-057b | hotfix, convergencia y adendas de ADR (parte b de TASK-057) | — | TASK-057a | ✅ terminada |
| — | TASK-170a | reutilizacion obligatoria en approve (parte a de TASK-170) | — | TASK-055a, TASK-055b, TASK-055c | ✅ terminada |
| — | TASK-170b | autorrevision 4D exigida en review y Disfraz mas estricto (parte b de TASK-170) | — | TASK-170a | ✅ terminada |
| — | TASK-170c | candidatos de duplicacion deterministas en local (parte c de TASK-170) | — | TASK-170b | ✅ terminada |

## H8 — Equipo, métricas e iteración del método

17 de 17 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-058a | nucleo metricas, fuente de la 0.16 y orden (parte a de TASK-058) | — | TASK-042, TASK-051 | ✅ terminada |
| — | TASK-058b | hallazgos por severidad y «a la primera» (parte b de TASK-058) | — | TASK-058a | ✅ terminada |
| — | TASK-058c | minutos de CI repetidos por la API (parte c de TASK-058) | — | TASK-058b | ✅ terminada |
| — | TASK-059 | F8-2 Presupuesto de tokens por carril con desglose | — | TASK-058a | ✅ terminada |
| — | TASK-060a | informe por versión frente a la anterior y auditorías (parte a de TASK-060) | — | TASK-058a, TASK-058b, TASK-058c | ✅ terminada |
| — | TASK-060b | ningún cambio del método sin dato (parte b de TASK-060) | — | TASK-060a | ✅ terminada |
| — | TASK-061a | operación espejo-tablero en el puerto y adaptador GitHub (parte a de TASK-061) | — | TASK-032 | ✅ terminada |
| — | TASK-061b | adaptador GitLab (parte b de TASK-061) | — | TASK-061a | ✅ terminada |
| — | TASK-061c | orden tc2 espejo (parte c de TASK-061) | — | TASK-061b | ✅ terminada |
| — | TASK-062a | referencia generada y ayuda en el terminal (parte a de TASK-062) | — | TASK-028, TASK-029, TASK-030, TASK-031, TASK-032, TASK-033, TASK-034, TASK-035, TASK-054a, TASK-054b, TASK-055a, TASK-055b, TASK-055c, TASK-056a, TASK-056b, TASK-056c, TASK-057a, TASK-057b, TASK-079, TASK-080, TASK-081, TASK-082, TASK-083, TASK-084 | ✅ terminada |
| — | TASK-062b | guía de una página y ensayo cronometrado (parte b de TASK-062) | — | TASK-062a | ✅ terminada |
| — | TASK-089a | datos de eleccion, hallazgos desglosados y escapados (parte a de TASK-089) | — | TASK-058a, TASK-085 | ✅ terminada |
| — | TASK-089b | formula pura y `tc2 metricas --acierto` (parte b de TASK-089) | — | TASK-089a | ✅ terminada |
| — | TASK-089c | el acierto en el informe por version (parte c de TASK-089) | — | TASK-089b | ✅ terminada |
| — | TASK-090a | error guardado al cerrar y resumen de finish (parte a de TASK-090) | — | TASK-058a, TASK-058b, TASK-083 | ✅ terminada |
| — | TASK-090b | calibracion en el informe por version (parte b de TASK-090) | — | TASK-090a | ✅ terminada |
| — | TASK-090c | metricas finales del lote (parte c de TASK-090) | — | TASK-090b | ✅ terminada |

## H9 — Actualización de proyectos, piloto y 2.0.0

47 de 55 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-063a | planificar y --simular con movimientos, config, precondiciones y estado real (parte a de TASK-063) | — | TASK-013, TASK-020 | ✅ terminada |
| — | TASK-063b | bloques de adopcion (uso, hecho a mano, sin clasificar) (parte b de TASK-063) | — | TASK-063a | ✅ terminada |
| — | TASK-064a | conversion a formato 2 y plan con hash de contenido (parte a de TASK-064) | — | TASK-018, TASK-063b | ✅ terminada |
| — | TASK-064b | historia, transaccion y vuelta atras (parte b de TASK-064) | — | TASK-064a | ✅ terminada |
| — | TASK-066a | helpers comunes (parte a de TASK-066) | — | TASK-033, TASK-054a, TASK-054b, TASK-055a, TASK-055b, TASK-055c, TASK-056a, TASK-056b, TASK-056c, TASK-057a, TASK-057b, TASK-076, TASK-077, TASK-081, TASK-082 | ✅ terminada |
| — | TASK-066b | recorrido, fases de altas, toma y tablero (parte b de TASK-066) | — | TASK-066a | ✅ terminada |
| — | TASK-066c | recorrido, fases de solape, abandono/reasignacion y merge (parte c de TASK-066) | — | TASK-066b | ✅ terminada |
| — | TASK-066d | variantes reales `#[ignore]` (parte d de TASK-066) | — | TASK-066c | ✅ terminada |
| — | TASK-067a | catalogo comun y ningun contenido hostil ejecuta codigo (parte a de TASK-067) | — | TASK-053 | ✅ terminada |
| — | TASK-067b | ninguna entrada hostil salta una puerta y adenda de F1-8 (parte b de TASK-067) | — | TASK-067a | ✅ terminada |
| — | TASK-071a | workflow de instalacion limpia y primera tarea en CI (parte a de TASK-071) | — | TASK-026, TASK-062b | ✅ terminada |
| — | TASK-071b | ensayo cronometrado de la guia y marketplace (parte b de TASK-071) | — | TASK-071a | ✅ terminada |
| — | TASK-171 | F9-0 Rectificar el H9: piloto unico en Topoplanet | simple | — | ✅ terminada |
| — | TASK-186 | historia de la rama de estado de tc2 actualizar (parte b de TASK-064b) | — | TASK-064b | ✅ terminada |
| — | TASK-187a | puerto y lecturas (45 min; criterios 7, 8, 9 en su mitad de planificar, 11 y la mitad del hash del 1) (parte a de TASK-187) | — | TASK-186 | ✅ terminada |
| — | TASK-187b | `--plan` y rechazos sin escribir (55 min; criterios 1, 6 y 12) (parte b de TASK-187) | — | TASK-187a | ✅ terminada |
| — | TASK-187c | marcador y escritura hasta `fijar` (55 min; criterio 10, y 2 y 3 hasta `fijar`) (parte c de TASK-187) | — | TASK-187b | ✅ terminada |
| — | TASK-187d | comprobar HEAD, switch y montaje (55 min; criterio 4, y 2 y 3 desde el switch) (parte d de TASK-187) | — | TASK-187c | ✅ terminada |
| — | TASK-187e | reanudacion (55 min; criterio 5 y la mitad "migra" del 9) (parte e de TASK-187) | — | TASK-187d | ✅ terminada |
| — | TASK-064c | tc2 actualizar: criterio de salida y vuelta atras en rojo (parte c de TASK-064) | — | TASK-187e | ✅ terminada |
| 1 | TASK-065 | F9-3 Actualizaciones entre versiones de la 2.x | — | TASK-064c | lista para empezar |
| — | TASK-069a | Topoplanet migrado de verdad (parte a de TASK-069) | — | TASK-064c | ✅ terminada |
| — | TASK-188 | variantes reales GitLab y limite F2-13 (parte b de TASK-066d) | — | TASK-066d | ✅ terminada |
| — | TASK-068a | encargo y auditoria volcada sin retocar (parte a de TASK-068) | — | TASK-188, TASK-067b | ✅ terminada |
| — | TASK-068b | verificacion, comparacion, barrido y seguimientos (parte b de TASK-068) | — | TASK-068a | ✅ terminada |
| — | TASK-190 | Confianza de verificar con cierre vacio: fallar cerrado (F9-6 N1) | — | — | ✅ terminada |
| — | TASK-191 | plataforma.api solo hacia el host de origin o una lista local (F9-6 N2) | — | — | ✅ terminada |
| — | TASK-192 | Hooks desactivados de verdad en Windows: core.hooksPath sin /dev/null (F9-6 N3) | simple | — | ✅ terminada |
| — | TASK-199 | tc2 actualizar: push en verde y esperando motivo=pr (parte b de TASK-064c) | — | TASK-064c | ✅ terminada |
| — | TASK-200a | opcion --deshacer, rechazos y extracciones (parte a de TASK-200) | — | TASK-199 | ✅ terminada |
| — | TASK-200b | revert, congelacion y publicacion (parte b de TASK-200) | — | TASK-200a | ✅ terminada |
| — | TASK-201a | claves del criterio en verde y notas del ADR F1-12 (parte a de TASK-201) | — | TASK-200b | ✅ terminada |
| — | TASK-201b | medida real sobre la copia de Topoplanet (parte b de TASK-201) | — | TASK-201a | ✅ terminada |
| — | TASK-202a | skills en el plugin y prefijo taskcodetwo (parte a de TASK-202) | alta | — | ✅ terminada |
| — | TASK-202b | workflow sin plugin externo y E2E (parte b de TASK-202) | alta | TASK-202a | ✅ terminada |
| — | TASK-204 | E2E de la revision IA con las revisoras de TaskCodeTwo (criterio 2 de TASK-202b) | simple | TASK-202b | ✅ terminada |
| — | TASK-211 | Inventario sin perdida de TaskCode 0.16/0.2x hacia la 2.0 | media | — | ✅ terminada |
| — | TASK-212a | catálogo y modelo (120 min) (parte a de TASK-212) | alta | TASK-211 | ✅ terminada |
| — | TASK-212b | plan e historia (120 min) (parte b de TASK-212) | alta | TASK-212a | ✅ terminada |
| — | TASK-212c | informe (120 min) (parte c de TASK-212) | alta | TASK-212b | ✅ terminada |
| — | TASK-212d | recuperación (parte d de TASK-212) | alta | TASK-212c | ✅ terminada |
| — | TASK-093a | proyecto, puerta y simular (parte a de TASK-093) | — | TASK-013, TASK-064c, TASK-212d | ✅ terminada |
| — | TASK-215 | Ensayo de recuperacion del legado en una copia de Topoplanet | media | TASK-212d | ✅ terminada |
| — | TASK-216 | actualizar --informe tiene en cuenta las recuperaciones del legado | media | TASK-212d | ✅ terminada |
| — | TASK-217a | tc2 doctor avisa de la 0.23 activa en un proyecto migrado (parte a de TASK-217) | — | — | ✅ terminada |
| — | TASK-217b | tc2 no actua en un proyecto sin migrar (parte b de TASK-217) | — | TASK-217a | ✅ terminada |
| 4 | TASK-218 | Ocultar la migracion desde TaskCode de la referencia y las guias | — | — | lista para empezar |
| 14 | TASK-092 | F9-8b Piloto final: TaskCodeTwo con la 2.0 completa | — | TASK-040b, TASK-136 | espera a TASK-040b, TASK-136 |
| 15 | TASK-072 | F9-9 Publicar 2.0.0 | — | TASK-068b, TASK-071b, TASK-092, TASK-218 | espera a TASK-092, TASK-218 |
| — | TASK-091a | ampliar lote.rs a 10 tareas (parte a de TASK-091) | — | TASK-188, TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e, TASK-196b | ✅ terminada |
| — | TASK-091b | lote real de 4 tareas en el E2E (parte b de TASK-091) | — | TASK-091a | ✅ terminada |
| 21 | TASK-069b | cinco tareas de Topoplanet con la 2.0 (parte b de TASK-069) | — | TASK-069a, TASK-209e, TASK-093a, TASK-072 | ▶ en diseño |
| 22 | TASK-219 | Migrar CivilBoots y los demas proyectos de Carlos a tc2 | — | TASK-069b | espera a TASK-069b |
| 23 | TASK-093b | maquina (parte b de TASK-093) | — | TASK-093a, TASK-219 | espera a TASK-219 |
| 24 | TASK-220 | Quitar de tc2 la migracion desde TaskCode | — | TASK-093b | espera a TASK-093b |

## H11 — Panel web: dashboard y planificación

0 de 9 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| 5 | TASK-129 | F11-1 ADR panel web de tc2: servidor local de solo lectura, Vue y origen de los datos | media | — | lista para empezar |
| 6 | TASK-130 | F11-2 Datos del panel: tareas con estado, hito, persona, dependencias, tokens por fase y fechas | media | TASK-129 | espera a TASK-129 |
| 7 | TASK-131 | F11-3 Coste por tarea: tarifas por modelo configurables y desglose de entrada, salida y cache | media | TASK-130, TASK-058a | espera a TASK-130 |
| 8 | TASK-132 | F11-4 Esqueleto web Vue servido por tc2 panel: pestanas, tema y build embebido | media | TASK-129 | espera a TASK-129 |
| 9 | TASK-213 | Estudio y prototipo del dashboard del panel con datos reales | media | TASK-129 | espera a TASK-129 |
| 10 | TASK-133 | F11-5 Pestana Dashboard: progreso, produccion diaria, coste y persona de cada tarea | media | TASK-131, TASK-132, TASK-213 | espera a TASK-131, TASK-132, TASK-213 |
| 11 | TASK-134 | F11-6 Pestana Planificacion: tareas por persona y predecesoras | alta | TASK-130, TASK-132, TASK-122, TASK-213 | espera a TASK-130, TASK-132, TASK-213 |
| 12 | TASK-135 | F11-7 Proyeccion de fechas por persona con el ritmo medido | media | TASK-134 | espera a TASK-134 |
| 13 | TASK-136 | F11-8 Pruebas E2E del panel y paridad con el panel de Topoplanet | media | TASK-133, TASK-134, TASK-135 | espera a TASK-133, TASK-134, TASK-135 |

## H0 — H0

81 de 88 terminadas.

| Paso | Tarea | Título | Complejidad | Depende de | Estado |
|---|---|---|---|---|---|
| — | TASK-114 | F2-12b Lanzador del plugin que fija la version del CLI | media | — | ✅ terminada |
| — | TASK-115 | Seguimiento de F2-12: menores de actualizar --cli y mock HTTP estable | simple | — | ✅ terminada |
| — | TASK-116 | Nombres de la 2.0 alineados con F1-12 D1a | simple | — | ✅ terminada |
| — | TASK-117 | Seguimiento de F2-14: menores aceptados de tc2 desinstalar | simple | — | ✅ terminada |
| — | TASK-118 | Aplicar las puertas (rulesets) desde tc2 init | media | — | ✅ terminada |
| — | TASK-119 | Seguimiento de F3-1: menores aceptados de tc2 init | simple | — | ✅ terminada |
| — | TASK-120 | Seguimiento de F3-2: menores aceptados de tc2 import | simple | — | ✅ terminada |
| — | TASK-121 | Seguimiento de F3-3: menores aceptados de tc2 next | simple | — | ✅ terminada |
| — | TASK-122 | tc2 roadmap --grafo: grafo completo de tareas (RF-04) | media | — | ✅ terminada |
| — | TASK-123 | Seguimiento de F3-4: menores aceptados de tc2 roadmap | simple | — | ✅ terminada |
| — | TASK-124 | Seguimiento de F3-5: menores aceptados de tc2 board y status | simple | — | ✅ terminada |
| — | TASK-125 | Seguimiento de F3-10: quitar la copia vieja de la regla de actividad | simple | — | ✅ terminada |
| — | TASK-126 | Seguimiento de F3-13: historia=sin-log en new e import y generador de la paridad | simple | — | ✅ terminada |
| — | TASK-127 | Escrituras de estado con muchos ficheros fallan en Windows (git hash-object) | simple | — | ✅ terminada |
| — | TASK-128 | Seguimiento de F3-11 y F3-12: aviso de solape contra uno mismo, textos al catalogo y test intermitente de progreso | simple | — | ✅ terminada |
| — | TASK-138 | Auditoria 4D de todo el codigo de TaskCodeTwo | media | — | ✅ terminada |
| — | TASK-139 | Auditoria 4D: A1 plataforma e identidad (11 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-140 | Auditoria 4D: A2 hallazgos y revision (7 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-141 | Auditoria 4D: A3 plan, importar y alta (5 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-142 | Auditoria 4D: A4 git, rama de estado y toma (9 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-143 | Auditoria 4D: A5 seleccion, inventario, recursos y doctor (6 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-144 | Auditoria 4D: A6 estimacion, progreso, roadmap y tablero (6 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-145 | Auditoria 4D: A7 config, init, desinstalar, i18n, confianza y ciclo (8 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-146 | Auditoria 4D: A8 transversal, actualizar_cli, instalacion, contrato, dato y xtask (7 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-147 | Auditoria 4D: A10 scripts de CI e instaladores (4 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-148a | lanzador del binario en tests/comun (A8-02, absorbe A5-07) (parte a de TASK-148) | — | — | ✅ terminada |
| — | TASK-148b | escenario ssh, git de sistema y operacion de prueba (A8-01, A8-16, A3-06, A4-09, A8-20 integracion) (parte b de TASK-148) | — | TASK-148a | ✅ terminada |
| — | TASK-148c | servidor HTTP de los tests con comun::http_mock (A8-11) (parte c de TASK-148) | — | TASK-148b | ✅ terminada |
| — | TASK-148d | instantanea de carpeta comun (A8-12, absorbe A7-06) (parte d de TASK-148) | — | TASK-148c | ✅ terminada |
| — | TASK-148e | soporte comun de los tests unitarios (A8-18, A8-20 unitarios) (parte e de TASK-148) | — | TASK-148d | ✅ terminada |
| — | TASK-148f | dobles de Plataforma con Parcial y Doble (A8-05, absorbe A2-06) (parte f de TASK-148) | — | TASK-148e | ✅ terminada |
| — | TASK-149 | Auditoria 4D: capa comun de ordenes y operaciones con dueno (6 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-150 | Auditoria 4D: utilidades comunes de E-S y tiempo (4 IMPORTANTE) | — | — | ✅ terminada |
| — | TASK-151 | Regla 4D: Identidad de tarea y arreglo de formato-1 | — | — | ✅ terminada |
| — | TASK-152 | Regla 4D: Saneado de texto y escape de ordenes | — | — | ✅ terminada |
| — | TASK-153 | Regla 4D: SHA y primera linea de stderr | — | — | ✅ terminada |
| — | TASK-154 | Regla 4D: Capa de ordenes de git y estado | — | — | ✅ terminada |
| — | TASK-155 | Regla 4D: Preambulo de ordenes con dueno | — | — | ✅ terminada |
| — | TASK-156 | Regla 4D: Alta, importar y regeneracion del ROADMAP | — | — | ✅ terminada |
| — | TASK-157 | Regla 4D: Adaptadores de plataforma | — | — | ✅ terminada |
| — | TASK-158 | Regla 4D: Soporte de tests unitarios | — | — | ✅ terminada |
| — | TASK-159 | Regla 4D: tests/comun, entornos y git | — | — | ✅ terminada |
| — | TASK-160 | Regla 4D: tests/comun, lanzadores y fotos | — | — | ✅ terminada |
| — | TASK-161 | Regla 4D: Fecha, lectura y proceso | — | — | ✅ terminada |
| — | TASK-162 | Regla 4D: Tablas Markdown, eventos y estados | — | — | ✅ terminada |
| — | TASK-163 | Regla 4D: Listas repetidas en verificacion, revision e i18n | — | — | ✅ terminada |
| — | TASK-164 | Regla 4D: Seleccion | — | — | ✅ terminada |
| — | TASK-165 | Regla 4D: init, desinstalar y doctor | — | — | ✅ terminada |
| — | TASK-166 | Regla 4D: Tests que no prueban | — | — | ✅ terminada |
| — | TASK-167 | Regla 4D: Scripts, workflows y xtask | — | — | ✅ terminada |
| — | TASK-168 | Regla 4D: Menores de codigo | — | — | ✅ terminada |
| — | TASK-169 | Regla 4D: Menores de documentacion, tests y fixtures | — | — | ✅ terminada |
| — | TASK-173 | tc2 finish encola en la merge queue | — | — | ✅ terminada |
| — | TASK-174 | tc2 finish comprueba la base del PR | — | — | ✅ terminada |
| — | TASK-175 | orden que escriba la Autorrevision en la rama de estado | — | — | ✅ terminada |
| — | TASK-176 | avisos de desviacion y diluvio de la Regla 4D | — | — | ✅ terminada |
| — | TASK-177 | medicion de la Regla 4D entre auditorias | — | — | ✅ terminada |
| — | TASK-178 | candidatos 4D en el prompt del revisor IA de CI | — | — | ✅ terminada |
| — | TASK-179 | descartar el codigo movido en los candidatos 4D | — | — | ✅ terminada |
| — | TASK-180a | tc2 carril y workflow que publica el check carril (parte a de TASK-180) | — | — | ✅ terminada |
| 16 | TASK-180b | el check carril impone las puertas del carril (parte b de TASK-180) | — | TASK-180a | lista para empezar |
| — | TASK-181 | helper comun del parseo del id de tarea en las ordenes | — | — | ✅ terminada |
| — | TASK-182 | helper de test para convertir listas de str en Vec de String | — | — | ✅ terminada |
| — | TASK-183 | unificar los comparadores de globs | — | — | ✅ terminada |
| — | TASK-184 | tc2 resultado: escribir el Resultado de una tarea en la rama de estado | — | — | ✅ terminada |
| — | TASK-185a | `## Modelos` y la orden `tc2 modelos` (parte a de TASK-185) | media | — | ✅ terminada |
| — | TASK-185b | `metricas --acierto` con el modelo usado (parte b de TASK-185) | media | TASK-185a | ✅ terminada |
| — | TASK-189 | Hooks del proyecto en tc2 guardar y en los push de codigo | simple | — | ✅ terminada |
| — | TASK-193a | manifiestos, test xtask y ensayo con la forma real (parte a de TASK-193) | media | — | ✅ terminada |
| — | TASK-193b | release, cli.lock por PR e instalacion real (parte b de TASK-193) | media | TASK-193a | ✅ terminada |
| 17 | TASK-194 | primera-tarea.sh: MENORES de la revision de TASK-071a | simple | — | lista para empezar |
| — | TASK-195a | guia y test en el repo (parte a de TASK-195) | simple | — | ✅ terminada |
| — | TASK-196a | ADR, workflow, lint y tests en el repo (parte a de TASK-196) | alta | — | ✅ terminada |
| — | TASK-196b | token, secreto y lote E2E real (parte b de TASK-196) | alta | TASK-196a | ✅ terminada |
| — | TASK-195b | ensayo hasta finish (parte b de TASK-195) | simple | TASK-195a, TASK-196b | ✅ terminada |
| 18 | TASK-197 | Valor por defecto de confianza_incluye (IMP-2 de TASK-190) | media | — | lista para empezar |
| 19 | TASK-198 | Mensajes de tc2 para la persona: finish sin workflow, ayuda de identidad y plan, URL del PR | simple | — | lista para empezar |
| — | TASK-203 | Revisoras duplicadas en local con taskcode-plugin y taskcodetwo instalados a la vez | — | — | ✅ terminada |
| 20 | TASK-205 | carril sin pull_request_target (bloqueado por defecto en repos publicos) | media | — | lista para empezar |
| — | TASK-207 | el lote no integra con la verificacion en rojo | simple | — | ✅ terminada |
| — | TASK-208 | el lote se repite sin fin si una correccion no deja commit | simple | — | ✅ terminada |
| — | TASK-209a | modo de revision y review local (parte a de TASK-209) | alta | — | ✅ terminada |
| — | TASK-209b | auto sin parada (parte b de TASK-209) | alta | TASK-209a | ✅ terminada |
| — | TASK-209c | finish con la rama ya mergeada (parte c de TASK-209) | alta | TASK-209b | ✅ terminada |
| — | TASK-209d | TASK-206 en Ci (parte d de TASK-209) | alta | TASK-209c | ✅ terminada |
| — | TASK-209e | guias (parte e de TASK-209) | alta | TASK-209d | ✅ terminada |
| 25 | TASK-210 | doctor sin avisos falsos tras migrar y aviso del worktree de estado | media | — | lista para empezar |
| 26 | TASK-214 | GitLab: finish lee el status revision-ia tras un merge a mano | media | TASK-209d | lista para empezar |
