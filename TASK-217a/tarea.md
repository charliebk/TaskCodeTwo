---
formato: 2
id: "TASK-217a"
titulo: "tc2 doctor avisa de la 0.23 activa en un proyecto migrado (parte a de TASK-217)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 6983076
tokens_implementacion: 12817382
tokens_revision: 1074774
creado: "2026-12-18"
actualizado: "2026-12-18"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-217 (Convivencia de tc2 y TaskCode 0.23 en la misma maquina), partes TASK-217a, TASK-217b en la rama feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la.

Entrega: `tc2 doctor` avisa en un proyecto de formato 2 si el plugin TaskCode 0.23 sigue habilitado o la status line efectiva es la de `taskctl`, con el arreglo (`enabledPlugins false` en `.claude/settings.json`), y el reconocedor de la status line `taskctl` compartido con desinstalar.

Objetivo de la tarea entera:

> Estrategia de Carlos (2026-12-18, patron estrangulador): tc2 y TaskCode legacy 0.23 conviven en la maquina hasta que tc2 demuestre que hace lo mismo o mejor. En un proyecto migrado a tc2 solo actua tc2; en uno sin migrar, solo la 0.23. Va antes de migrar este repo (TASK-040).

## Criterios de aceptacion

- [x] En un proyecto de formato 2, si `taskcode-plugin` esta habilitado (usuario sin anulacion de proyecto o local), `tc2 doctor` da `legado taskcode-plugin aviso` con la clave y el arreglo `enabledPlugins false` en `.claude/settings.json`; con `false` en el proyecto no da el aviso (test)
- [x] En un proyecto de formato 2 con `statusLine` efectiva `taskctl ...`, `tc2 doctor` da `legado status-line aviso`; si la de proyecto es la de tc2, no (test)
- [x] En un proyecto 0.16, `tc2 doctor` no da hallazgos `legado` (test)
- [x] El reconocedor de la status line `taskctl` es una sola funcion, usada por desinstalar y doctor (tests de `desinstalar` en verde)

## Resultado

Implementado en 143d5005 (reconocedor `status_line_de_taskctl` extraido de `desinstalar/maquina.rs` a `desinstalar/texto.rs`), c3ad0453 (`inventario::Ajustes` recoge la `statusLine` efectiva usuario → proyecto → local en el mismo bucle; `Lectura.status_line`) y 2a89bc3c (modulo `doctor/legado.rs`). `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` y `cargo xtask verificar --perfil rapida` en verde.

- C1: con formato 2 (`entorno config` ok), `legado taskcode-plugin aviso motivo=habilitado clave=<nombre@mk> arreglo=enabledPlugins-false-en-.claude/settings.json` si `inventario::leer(...).plugin("taskcode-plugin")` esta habilitado; con `false` en el proyecto, `ok`; settings ilegibles, `no-comprobado motivo=ajustes-ilegibles`; sin carpeta de Claude, `no-comprobado motivo=sin-carpeta-de-claude`.
- C2: `legado status-line aviso motivo=taskctl ruta=<fichero> arreglo=status-line-de-tc2-en-.claude/settings.json` si la `statusLine` efectiva empieza por `taskctl`; con la de tc2 en el proyecto, `ok`.
- C3: en un proyecto 0.16 `entorno config` da `falla motivo=proyecto-016` y `legado` no se ejecuta.
- C4: `status_line_de_taskctl` es la unica funcion, usada por desinstalar y doctor.
- Tests nuevos: `inventario::tests::el_proyecto_apaga_el_plugin_y_gana_su_status_line`, `doctor::legado::tests::avisa_del_plugin_y_de_la_status_line_de_taskctl`, `desinstalar::texto::tests::status_line_de_taskctl_reconoce_la_de_taskcode`, `tests/doctor.rs::legado_avisa_de_la_023_activa_en_formato_2` y `legado_no_mira_un_proyecto_016`.
- Mutaciones (5, en rojo y restauradas): `statusLine` solo de usuario; `enabledPlugins` solo de usuario; doctor busca otro plugin; puerta de formato 2 relajada; reconocedor `taskctlX` (rojo tambien en `tests/desinstalar.rs`, prueba de que la funcion es compartida).

Desviaciones: los hallazgos de doctor no pasan por el catalogo i18n (motivo y arreglo son codigos, como el resto de doctor); la referencia no cambia. `recursos::raiz` pasa a `pub(super)` para reutilizarla.

Revision (ronda 1, rust-wasm-reviewer): aprobada con correcciones. H1 MENOR corregido en 56395643: el reconocedor tambien ve la status line `node "<ruta>/taskctl" estado ...` que la 0.23 instala sin `taskctl` en el PATH (comprobado por mutacion). H2 MENOR aceptado: con `entorno config` no ok, `legado` no sale; `entorno config` ya avisa.

Riesgos: doctor lee el inventario dos veces (solo lectura); el reconocedor es un prefijo sin frontera de palabra (como ya era en desinstalar); la garantia real depende de que Claude Code respete el `false` del proyecto (R1 del plan), se comprueba a mano en TASK-040.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T22:34:53Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T22:44:55Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T22:44:56Z | start | automatico | persona | 0.22.0 |
| 2026-12-18T23:44:29Z | review | automatico | persona | 0.22.0 |
| 2026-12-19T00:37:50Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T22:43:26Z | diseno | agente:a65fd1d73bd7dc14c | 108 | 203254 | 6747548 | 32166 | 67 | 6983076 | - | - |
| 2026-12-18T23:44:29Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 10 | 7668 | 854718 | 3917 | 0 | 866313 | - | - |
| 2026-12-18T23:44:29Z | implementacion | agente:ab42b070d9bc28a6e | 166 | 180151 | 11735848 | 34904 | 49 | 11951069 | - | - |
| 2026-12-18T23:58:33Z | revision | agente:ab2183c6ab17695bf | 22 | 108085 | 958555 | 8112 | 1 | 1074774 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 2a89bc3c
- 4D — 2a89bc3c: helper buscado (inventario::leer, Inventario::plugins/plugin, Ajustes, config::leer y Motivo::Formato, Hallazgo, recursos::raiz, fixture claude_con_brainstorm), usos buscados (reconocedor taskctl de desinstalar/maquina.rs unificado en texto.rs; lectura de settings solo en inventario.rs), criterios citados, 5 tests mutados
- 4D menores — 56395643: usos buscados (status_line_de_taskctl en desinstalar/maquina.rs y doctor/legado.rs), 1 test mutado

## Verificacion ligera

- 2026-12-18T23:58:42Z: ronda 1; commit revisado dc5fe1cc628a5dc09256d100a35bd2d12b4d3cc1; commit verificado 563956439f5dcaf333240394265ea7d71f454cfe; ficheros: crates/tc2/src/desinstalar/texto.rs; corregidos: H1; pendientes: ninguno

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 113 min
- Paso de la hora: 113 min reales frente a 45 estimados
- Cierre (finish): 2343 s, de 2026-12-18T23:58:47Z a 2026-12-19T00:37:50Z
