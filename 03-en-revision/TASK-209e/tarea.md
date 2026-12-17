---
id: TASK-209e
titulo: "guias (parte e de TASK-209)"
tipo: feature
sprint: 0
etiquetas: [cli, github]
complejidad: alta
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-209-revision-local-y-cierre-sin-puertas
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 932557
tokens_implementacion: 6128323
tokens_revision: null
creado: 2026-12-16
actualizado: 2026-12-17
dependencias: [TASK-209d]
---
## Objetivo

Parte e del troceo de TASK-209 (Revision local y cierre sin puertas), partes TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e en la rama feature/task-209-revision-local-y-cierre-sin-puertas.

`docs/guia.md` y `docs/guia.en.md` explican el modo sin puertas y quitan «un merge a mano lo deja sin cerrar».

## Criterios de aceptacion
- [x] `referencia.rs` ajustado con sus dos mutaciones en rojo

## Resultado

Implementado en 7d06118a (docs) y ccc2d786 (test); `cargo test -p tc2 --test referencia` 7/7 y `cargo xtask verificar --perfil rapida` en verde.

- `docs/guia.md` y `docs/guia.en.md` (mismo commit): en el paso 5 sale «un merge a mano lo deja sin cerrar» / «a manual merge leaves it unclosed». En prosa, sin encabezado ni `>` nuevos: si la persona mergea el PR/MR, con merge commit y despues `finish`, que lo comprueba y cierra; squash o rebase no cierran; en GitLab con `modo_revision: ci`, `no-soportada`. Modo sin puertas: `modo_revision: local` en `.taskcode/config.yml`, sin check ni workflow, informe con `tc2 review TASK-001 --informe <dir>` y merge de la persona con merge commit antes de `finish`. Clave confirmada en `config/claves.rs` y `config/mod.rs`.
- TOPE sigue en 100 (decision de Carlos): 6 lineas nuevas compensadas con 6 recortes paralelos (pasos 1 a 5 y Atajo); solo el paso 2 pierde texto, el resto es reajuste de lineas.
- `tests/referencia.rs`: `guias_dicen_lo_que_exige_a_la_persona` ampliado (sin test aparte): `no-soportada` en el tramo de `finish`, ninguna frase vieja, `modo_revision: local` y `--informe` en el tramo del paso 5.
- 6 mutaciones con rojo observado (frase vieja, parrafo local y `no-soportada`, en cada idioma).
- Busqueda por sentido en `plugin/skills/*/SKILL.md` y docs: nadie repite la promesa vieja. `regla4d/alcance.rs` solo cita la ruta de la guia.

Desviaciones: `tc2 review TASK-001 --informe <dir>` va en linea, no en bloque (no hay lineas libres; no se toca `SIN_CONTROL`); 6 mutaciones en vez de 4 por la asercion de `no-soportada`.

Pendiente: el «Atajo» sigue diciendo que `/auto` para solo en las dos puertas (en `local` para en el merge de la persona); fuera del alcance decidido.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T15:11:54Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T15:16:48Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T15:16:49Z | start | automatico | persona | 0.22.0 |
| 2026-12-17T16:20:55Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T15:15:55Z | diseno | agente:a337d395a5bb8612e,a5ed37a79b2783305,ad0a968e650c7388b,ae7ff8c0e259e1bdf | 66 | 149349 | 757025 | 26117 | 48 | 932557 | - | - |
| 2026-12-17T16:20:55Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 24 | 12421 | 1577110 | 5098 | 0 | 1594653 | - | - |
| 2026-12-17T16:20:55Z | implementacion | agente:aac95f925bac6dd65 | 86 | 270925 | 4237132 | 25527 | 24 | 4533670 | - | - |

## Autorrevision

- rust-wasm-reviewer — ccc2d786
- code-quality-reviewer — ccc2d786
- 4D — ccc2d786: helper buscado (guias_dicen_lo_que_exige_a_la_persona, pos, GUIAS, tramo por \n#), usos buscados (frase vieja en guias, skills y docs), criterios citados, 6 tests mutados
