# Informe de revision — TASK-062b (ronda 1)

- Commit revisado: ef790d51706d13a056550d3f5aa587cd175a1b9f
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, independiente)
- Veredicto: cambios-solicitados

Valoracion del revisor: aprobada con correcciones (IMP-1 e IMP-2 por corregir antes de `finish`; el resto MENOR).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 4) | implementacion |
| IMP-2 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 5) | implementacion |
| MEN-1 | MENOR | corregido | docs/guia.md y docs/guia.en.md (paso 5, `review`) | implementacion |
| MEN-2 | MENOR | corregido | tareas/03-en-revision/TASK-062b/tarea.md (`## Resultado`) | implementacion |

### Reproduccion
Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-062b-r1-calidad`, `CARGO_TARGET_DIR` propio. `cargo test -p tc2 --test referencia`: 6/6. Guias de 96 lineas (tope 100).

| Mutante | Resultado |
|---|---|
| `tc2 status` -> `tc2 estatus` (en) | ROJO |
| `tc2 doctor --recursoss` (es) | ROJO |
| `tc2 finish` sin id (en) | ROJO |
| `tc2 guardar` sin ruta (es) | ROJO |
| `Use taskctl.` fuera del aviso (en) | ROJO |

Contenido frente a tc2 real (repo temporal con `tc2 init`): `tc2 new` devuelve `id=TASK-001`; `doctor` e `identidad` coinciden con la referencia; `tareas/TASK-001/planificacion/` y el destino `plan-final.md` son reales; `approve --pedir-cambios` existe. No se pudo recorrer de `plan` a `finish` (`tc2 plan` rechaza con `motivo=plataforma` sin `origin` de GitHub o GitLab): lo siguiente sale de ejecutar `guardar` y de leer `toma`, `ciclo/operacion.rs`, `terminar`, `revision` y la skill `auto`.

### IMP-1
La guia no dice que `start` crea un worktree (`.taskcodetwo/worktrees/TASK-NNN`, `toma/mod.rs`) ni que hay que trabajar en el. `tc2 guardar` actua sobre la carpeta actual: desde la raiz en `develop`, `tc2 guardar "Corrige el enlace" README.md` dio `guardar ok` y el commit quedo en `develop`. Arreglo: una frase en el paso 4 para entrar en la carpeta que muestra `start` y trabajar y guardar ahi.

### IMP-2
`finish` rechaza con `motivo=resultado-sin-rellenar` si `## Resultado` del `tarea.md` esta vacio (`ciclo/operacion.rs`, `Terminar`), y con `regla-4d-sin-informe`/`regla-4d-sin-seccion` si el ultimo informe no trae `## Regla 4D`. La guia promete que `finish` sale a la primera. Arreglo: una linea antes de `finish` para rellenar `## Resultado`.

### MEN-1
`tc2 review` empuja, abre el PR y lee el check `revision-ia`; la revision la ejecuta el workflow de CI que crea `tc2 init`. Mejor «abre el PR/MR, que dispara la revision por pares».

### MEN-2
El `## Resultado` es honesto sobre el criterio 3 (hechos verificados: el repo E2E solo tiene `README.md`, `.taskcode` da 404, no existe `plugin/.claude-plugin/`). Falta: TASK-071 no recoge ningun criterio del ensayo con la guia (la derivacion queda solo en texto), y el `## Resultado` no resume los criterios 1 y 2. Arreglo: anadir el criterio a TASK-071 y completar `## Resultado`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/referencia.rs` (`SIN_CONTROL`, `partir`).
- `crates/tc2/src`: `lib.rs` (`orden_git`), `toma/mod.rs`, `ciclo/operacion.rs`, `terminar`, `revision/mod.rs`, `plan/guardar.rs`, `plan/aprobar.rs`, catalogo `ciclo.rs`, y `plugin/skills/auto/SKILL.md`: para contrastar la guia con el comportamiento real.
- `tareas/00-planificadas/TASK-071/tarea.md` y `gh api` de solo lectura al repo E2E: para contrastar el `## Resultado`.

Corregidos en 92c71f52 (MEN-2 de calidad: criterio anadido a TASK-071 y ## Resultado completado). De MEN-2 de rust, la parte de ordenes en linea dentro del texto queda aceptada con su motivo en ## Resultado.
