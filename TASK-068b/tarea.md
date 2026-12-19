---
formato: 2
id: "TASK-068b"
titulo: "verificacion, comparacion, barrido y seguimientos (parte b de TASK-068)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-068-f9-6-auditoria-externa-repetida-con-el-m"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 9157723
tokens_revision: 2695169
creado: "2026-12-13"
actualizado: "2026-12-13"
dependencias: ["TASK-068a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-068 (F9-6 Auditoria externa repetida con el mismo encargo), partes TASK-068a, TASK-068b en la rama feature/task-068-f9-6-auditoria-externa-repetida-con-el-m.

Objetivo: verificar cada hallazgo CRITICO y ALTO con un comando reproducible, completar la columna «Verificado», escribir la comparacion H1..H27 y los hallazgos nuevos, hacer el barrido adicional de F9-5 con el test E, anotar el resultado de cada pregunta en `## Resultado

**Veredicto de la auditoria externa F9-6 (2026-12-13): no, no y no.**
1. ¿Lo usarias tu? **No**.
2. ¿Lo recomendarias a un equipo? **No**, por ahora.
3. ¿Puede llevar un proyecto grande con calidad profesional? **No**, todavia no.

El criterio de F9-6 del plan («las tres preguntas responden si») **no se cumple**. El resultado honesto no se fuerza (decision 3 del plan de TASK-068).

- **Verificacion por quien encarga** (`docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md`):
  - Los dos ALTOS se reproducen con comando y salida. N1: la confianza de `verificar` con cierre vacio ejecuta como `confiado` codigo cambiado por un PR. N2: `plataforma.api` de la config desvia los tokens a otro host.
  - N3 se confirma sin escribir en `C:\`: `core.hooksPath=/dev/null` resuelve en `C:\dev\null`, y cualquier usuario autenticado puede crear `C:\dev`. Es decir, la correccion de TASK-067a no basta en Windows.
  - N4 y N6 se comprueban en el codigo.
- **Comparacion con el 2026-11-13** (H1..H27): 10 resueltos (H1 y H3 entre los CRITICOS), 8 ya no aplican, 7 siguen total o parcialmente (H2 parcial por N1), 1 sin comprobar y 1 sin dato.
- **Barrido de F9-5**: `solo_los_modulos_declarados_lanzan_procesos` (`crates/tc2/tests/seguridad.rs`). Al hacerlo aparecio un lanzador que el auditor no cito, `desinstalar/maquina.rs`. Las mutaciones dan rojo.
- **Seguimientos** por CRITICO o ALTO verificado, mas N3:
  - TASK-190 (N1): la confianza falla cerrada.
  - TASK-191 (N2): `plataforma.api` solo hacia el host de `origin` o una lista local.
  - TASK-192 (N3): hooks desactivados de verdad en Windows.
  - Sin tarea: N4..N11 y los H que siguen. Quedan como candidatos en el documento.
- **F9-9 (publicar 2.0.0)** depende de F9-6, asi que queda bloqueada hasta cerrar TASK-190..192 y repetir la auditoria. Cambiar el plan del proyecto lo decide Carlos.
- **Revision** (rust y calidad, sonnet): aprobada sin CRITICOS ni IMPORTANTES. Se aceptan los MENORES por ciclo corto:
  - Rust MEN-1: el detector se esquiva con un alias de `Command`.
  - Rust MEN-2: las entradas «solo en tests» se aplican por fichero entero, y `seleccion/mod.rs` solo nombra el literal.
  - Calidad MEN-1: la nota del barrido cuenta 6+1+3 donde la lista tiene 9.
  - Calidad MEN-2: H16 «resuelto» sin citar el test de `shell` de `tests/verificar.rs`.
  - Calidad MEN-3: `CODIGO-NO-CONFIADO` es el `print` del script, no salida de `tc2`.
  - Calidad MEN-4: H18 se apoya en N5, que no esta reproducido, y H22 cita una asercion de test (el JSON escapa ESC, no lo quita).
- **Carpetas temporales**: borradas. El auditor, quien encarga y los revisores las dejaron sin nada pendiente de subir.

## Criterios de aceptacion
- [x] Cada hallazgo CRITICO y ALTO tiene su fila en «Comprobado por quien lo encargo» con el comando y la salida que lo reproduce o lo descarta
- [x] La comparacion tiene una fila por H1..H27 de la auditoria del 2026-11-13 (resuelto, sigue o ya no aplica, con evidencia) y los hallazgos nuevos
- [x] Un test en `crates/tc2/tests/seguridad.rs` falla si `crates/tc2/src` lanza procesos fuera de la lista cerrada de modulos (mutacion: un `Command::new` en otro modulo da rojo)
- [x] `## Resultado` dice el si o el no de cada pregunta y las tareas de seguimiento abiertas por CRITICO o ALTO verificado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T10:27:50Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T10:28:13Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T10:28:17Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T10:35:52Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T11:03:32Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — cfe8543f
- code-quality-reviewer — cfe8543f
- 4D — cfe8543f: helper buscado (sin_red_ni_modelo de seleccion/mod.rs busca nombres en el fuente con include_str de tres ficheros; el barrido recorre todo src y no cabe ahi, va en tests/seguridad.rs sin copiarlo), usos buscados (todos los Command::new y process::Command de crates/tc2/src, 10 ficheros), criterios citados (1: N1 y N2 reproducidos; 2: H1..H27; 3: barrido; 4: Resultado y TASK-190..192), 2 tests mutados (Command::new en tablero.rs y entrada de la lista sin lanzamientos: los dos en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T10:35:52Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 70 | 48131 | 9082877 | 26645 | 7 | 9157723 | - | - |
| 2026-12-13T10:40:37Z | revision | agente:a0a2660b719853ee5 | 20 | 93737 | 731591 | 7941 | 3 | 833289 | 1 | rust-wasm-reviewer |
| 2026-12-13T10:40:37Z | revision | agente:aaad3f4e05d6f772d | 40 | 107498 | 1740689 | 13653 | 3 | 1861880 | 1 | code-quality-reviewer |

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 35 min
- Cierre (finish): 1358 s, de 2026-12-13T10:40:54Z a 2026-12-13T11:03:32Z
