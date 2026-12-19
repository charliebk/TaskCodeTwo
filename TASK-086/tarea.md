---
formato: 2
id: "TASK-086"
titulo: "F4-7 taskctl lote: secuencia de tareas sin preguntas"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-086-f4-7-taskctl-lote-secuencia-de-tareas-si"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2440255
tokens_implementacion: 63016433
tokens_revision: null
creado: "2026-11-14"
actualizado: "2026-11-30"
dependencias: ["TASK-039", "TASK-074", "TASK-085"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

`taskctl lote TASK-a..TASK-b` (o lista): secuencia sin preguntas, sin trocear, aceptando recomendaciones, integración en la rama del lote y PR final contra `develop` (RF-27, RR-18)

Tarea F4-7 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F4-4, F4-6, F1-16.

Contexto (Carlos, 2026-11-14, RR-18, imprescindible): hoy se hace por instrucción al agente («arrancar consecutivamente TASK-xxx a TASK-yyy, sin trocear y aceptando las recomendaciones en todas las preguntas») en ToolsaWeb, OpenDockTrading y TaskCode, para listas de documentación o programación que no necesitan revisión humana hasta el final, o para dejar trabajo por la noche. Diseño propuesto (P13 del plan): rama `lote/<nombre>` desde develop; cada tarea pasa sus puertas automáticas y se integra en la rama del lote (la siguiente ve el código de la anterior); al final un único PR del lote contra develop que aprueba la persona. Solo carriles permitidos; una tarea en rojo o con un CRÍTICO/IMPORTANTE sin resolver se aparta con sus dependientes y el lote sigue; nunca se integra nada en rojo. Presupuesto de tiempo y tokens; `--reanudar` sin repetir; informe de la mañana (terminadas, apartadas y por qué, hallazgos sin corregir, tokens, tiempo). Lo ejecuta el CLI de forma determinista, no el agente. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §5 bis.

## Criterios de aceptacion
- [x] Un lote de 5 tareas termina sin intervención y deja un único PR para la persona — `crates/tc2/tests/lote.rs::lote_de_cinco_termina_con_un_pr`: un bucle que solo obedece la línea de `tc2 lote` lleva 5 tareas fix (TASK-004 depende de TASK-002) de `planificada` a `lote esperando etapa=final accion=detener motivo=merge-pr pr=6`: 5 merges en el primer padre de `lote/noche` con trailer `Tarea:` en orden, cada PR de tarea contra `lote/noche`, un único PR (`lote/noche` → `develop`), ninguna llamada a `merge-pr` (el doble hace `panic!`), la rama de TASK-004 ve el código de TASK-002 y TASK-003, `base: "lote/noche"` en cada `tarea.md` y 5 eventos `integrada` en el diario; repetir da `etapa=fin` sin abrir otro PR. `lote::paso::tests::tabla_siguiente_paso`: `merge-pr` en verde con `sha` → integrar; tope de rondas, subida de carril, vuelve a plan, entorno y guardas → parar; todas integradas → final; PR final → fin. Con agente, revisor y merge por API **dobles** (sin gasto); con el modelo y la plataforma reales, no verificado.
- [x] Cumple lo que pide la tarea F4-7 del plan y los requisitos que cita — en lo que es de F4-7 (D3a: el resto de RR-18/RF-27 es de TASK-087, TASK-088 y F9-4b). Solo carriles admitidos y funcionalidad con `approve` (`lote::planificar::tests::solo_entra_lo_admitido`: riesgo alto, sin firmar, dependencia externa sin terminar, ciclo, empezada fuera y de otro lote no entran y arrastran a sus dependientes); nunca se integra en rojo ni sobre algo ajeno (`tests/lote.rs::nunca_integra_en_rojo_ni_sobre_ajeno`: rojo hasta el tope → `etapa=parar motivo=tope-de-rondas` sin merge, con `modo_flujo: manual` tratado como `automatico` (D4a); un commit directo en `lote/noche` → `motivo=lote-con-commits-ajenos` y sin PR final); `integrar-en-lote` solo contra `lote/*`, con CAS del `sha` y trailer `Tarea:` en GitHub y GitLab con la misma línea (`integrar_en_lote_solo_contra_lote_y_con_sha` en `tests/plataforma.rs` y `tests/plataforma_gitlab.rs`); lo ejecuta el CLI de forma determinista, un paso por llamada (D1a); la base de la tarea en un solo sitio (`tarea::tests::base_de_la_tarea`).

## Resultado

Commit de código `71893bc4`. Suite completa (`cargo test --workspace --locked --no-fail-fast`): 1033 pasados, 0 fallados, 13 ignorados (53 binarios); `cargo fmt --all --check` y `cargo clippy --workspace --all-targets --locked -- -D warnings` limpios.

Hecho según el plan aprobado (sin trocear; D1a a D6a):

- `tarea::base_de` y la clave opcional `base: "lote/<nombre>"` de `tarea.md` (solo `lote/<nombre>` válido): el sitio único de la base. Borrados `git::base_de_rama` y `revision::BASE`; migrados `auto` (diff y fila de política), `toma::base_de`, `review` (`publicar`, la guarda y `seleccion_de`), `diff_tarea`, `actualizar_rama` (reciben la base; el binario la lee de la tarea cuya `rama:` es la actual, falla cerrado si no puede leer el estado) y el solape (`EnCurso.base`). `config::BASE` se queda: es de dónde se lee la configuración, no la base de una tarea.
- `carril::politica` con base `lote/<n>`: la fila del carril si su columna «Lote» lo admite (y no es `release`/`hotfix`), si no `carril-no-admitido`; `auto` ahora propaga el motivo de la política en vez de `sin-fila`.
- `Plataforma::integrar_en_lote(pr, sha, tarea)` (agente): base `lote/*` comprobada antes de escribir, CAS con `mismo_head`, trailer `Tarea:`; el cuerpo HTTP es `merge_con` compartido con `merge-pr` en cada adaptador; entrada neutral en `operaciones.rs`; defecto en los dobles (`panic!` si no se espera).
- Módulo `lote/`: `planificar` (puro, reutiliza `grafo::orden_de_trabajo`), `paso` (`siguiente_paso` y `tras_auto`, puros), `diario` (`lotes/<n>.yml` con `Lanzar`/`Anotar` por la transacción, CAS del nombre) y `primer_padre` (merges con trailer, segundo padre el sha del diario y árbol de `git merge-tree`). Orden `tc2 lote`, catálogo `lote`, skill `auto` ampliada y adenda F4-7 en `docs/adr/F1-16-lotes-desatendidos.md`.

Suposiciones no verificadas del plan, comprobadas:

1. `review` no daba el sha revisado → **no se cumplía**: `review` añade `sha=` (head del check leído) y `auto` lo copia. Ajustadas dos líneas esperadas de `tests/revision.rs`.
2. Crear `lote/<n>` en `origin` sin subcomando nuevo → se cumple (`git::remoto::publicar` con refspec `<sha>:refs/heads/lote/<n>`, probado en el E2E).
3. Escribir fuera de `TASK-NNN/` (`lotes/<n>.yml`) → se cumple (`ruta_valida` lo admite; E2E).
4. Lectura reutilizable de D2a en `doctor/capacidades.rs` → **no existe**: lo más simple que falla cerrado, `tc2 lote` se rechaza con `credencial-de-persona` si el entorno trae `TC2_TOKEN_PERSONA` o la App de la persona (con o sin terminal).
5. `fase::congelado` para «plan firmado» → se usa `plan_aprobado` cuando la política exige plan; el `Plan-Blob` sigue siendo del check `carril` (F6).

Desviaciones del plan (también en la adenda del ADR):

- `integrar_en_lote` lleva la tarea (`pr, sha, tarea`): el trailer `Tarea:` lo escribe el merge de la plataforma.
- `start` (`toma::operacion`) lee el diario del lote para dar por cumplida una dependencia ya integrada en él: sin eso, la segunda tarea dependiente no arrancaba (la primera sigue `en-revision`). Es la única dependencia de otro módulo hacia `lote` (`lote::diario`, hoja).
- La clave de la tarea en la línea de `lote` es `tarea=` (`id=` la quita `como_orden`); la etapa va en `etapa=` (`paso=` ya lo usa `auto`).
- `planificar` deja fuera también `cerrada`, `empezada-fuera` y `de-otro-lote`; si el plan cambia respecto al diario, para con `manifiesto-cambiado` (sin el hash del núcleo, que es de TASK-087).

Mutantes (los del plan y tres más; cada uno en rojo y restaurado reescribiendo el fichero): `publicar` con `develop` fijo, un PR del lote tras cada integración, `start` sin `base:`, dependencia integrada sin contar (`lote_de_cinco_termina_con_un_pr`); `tope-de-rondas` → integrar (`tabla_siguiente_paso`); sin mirar `Politica.lote` (`solo_entra_lo_admitido`); sin comprobar la base `lote/*` (`integrar_en_lote_solo_contra_lote_y_con_sha` de GitHub y de GitLab); sin primer padre y sin modo `automatico` en el lote (`nunca_integra_en_rojo_ni_sobre_ajeno`). 10 de 10 en rojo.

No verificado: con el modelo real, con GitHub o GitLab reales (agente, revisor y merge por API son dobles); que `verificacion` y `revision-ia` se disparen con base `lote/*` (F5-1; sin check el lote espera y no integra); que el árbol del merge de la plataforma coincida con `git merge-tree` (F2-6; si no, para). El corte entre el merge y la escritura de `integrada` en el diario deja el lote parado con `lote-con-commits-ajenos` (falla cerrado; la reconciliación es de TASK-087). Fuera de alcance (TASK-087): apartar en cascada, presupuesto, `--reanudar`, informe, núcleo del manifiesto, `develop-movido-por-agente` y `asignado` al lote.

Ronda 1 (commit `f3674e72`): corregidos IMP-1 de los dos revisores, IMP-2 de calidad, MEN-1 de los dos, MEN-2 y MEN-3 de calidad; aceptados MEN-2 de rust (cambiar la firma de `integrar_en_lote` no es trivial; la barrera de `develop`/`main` esta probada) y MEN-4 de calidad (desviacion justificada). Tests nuevos: tres unitarios con repo git real en `lote/primer_padre.rs` (segundo padre no revisado, trailer repetido, arbol distinto de `git merge-tree`) y el camino bueno; en `tests/lote.rs`, `manifiesto-cambiado` e `interferida-rama` (lote de dos, empuje a la rama de TASK-002 tras su revision en verde) y `actualizar-rama` por el binario con `base=origin/lote/noche`; `tests/solape.rs::tarea_de_lote_se_compara_con_su_lote`; `base_de_leidas_falla_cerrado` (`actualizar-rama` da `rechazada motivo=tarea-ilegible` si el `tarea.md` de la rama no se entiende). `rama_de_lote_valida` rechaza acabar en `.` o `.lock`, `rama-de-lote-ajena` tiene mensaje propio y un rango de mas de 100 da `demasiadas-tareas`. Mutantes, cada uno por separado en rojo y en verde al restaurar: segundo padre, trailer una vez, arbol, `manifiesto-cambiado`, `interferida-rama`, `t.base` -> `None` en `lib.rs` (unitario y E2E), en `solape::en_curso` y en `solape::calcular`, `Err` de tarea ilegible, `.lock`, `.` final y `demasiadas-tareas`: 13 de 13. Suite completa 1039 pasados, 0 fallados, 13 ignorados (53 binarios); fmt y clippy limpios.

## Autorrevision

- 4D — 71893bc4: helper buscado, usos buscados, criterios citados, 10 tests mutados
- 4D ronda 1 — f3674e72: helper buscado, usos buscados, criterios citados, 13 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-30T17:53:19Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T18:00:31Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T18:00:36Z | start | automatico | persona | 0.20.0 |
| 2026-11-30T20:08:45Z | review | automatico | persona | 0.20.0 |
| 2026-11-30T21:37:57Z | review | automatico | persona | 0.20.0 |
| 2026-11-30T22:10:52Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-30T18:00:30Z | diseno | agente:aee9ec8ee2dd44c52 | 56 | 128187 | 2285861 | 26151 | 43 | 2440255 | - | - |
| 2026-11-30T20:08:45Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 16 | 145515 | 698971 | 2668 | 0 | 847170 | - | - |
| 2026-11-30T20:08:45Z | implementacion | agente:a00ce4fdc57e206f4 | 372 | 2835004 | 59171272 | 162615 | 90 | 62169263 | - | - |

## Duracion

- Estimada: 480 min
- Real (de la rama abierta al cierre con merge, sin pausas): 250 min
- Paso de la hora: 250 min reales frente a 480 estimados
- Cierre (finish): 1561 s, de 2026-11-30T21:44:51Z a 2026-11-30T22:10:52Z
