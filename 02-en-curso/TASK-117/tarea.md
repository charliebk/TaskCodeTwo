---
id: TASK-117
titulo: "Seguimiento de F2-14: menores aceptados de tc2 desinstalar"
tipo: fix
sprint: 0
etiquetas: [distribucion, tests]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-117-seguimiento-de-f2-14-menores-aceptados-d
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 943101
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-17
actualizado: 2026-11-29
dependencias: []
---
## Objetivo

Cerrar los MENORES aceptados en TASK-078.

## Criterios de aceptacion
- [ ] un_tc2_ajeno_no_se_borra distingue un binario que se ejecuta y no es tc2 de uno que no arranca, y hay test de la rama positiva de es_tc2 (crates/tc2/tests/desinstalar.rs)
- [ ] es_tc2 no ejecuta binarios con --simular, o instalar.md lo documenta
- [ ] escribir_atomico preserva enlaces duros o lo documenta, y las ordenes de claude plugin uninstall valen en cmd.exe y en sh (test)
- [ ] Una config con formato: 2 y esquema roto no se borra con --config sin aviso (test)
- [ ] Rutas de la salida con un solo separador por sistema (test)
- [ ] worktree_de_tarea_sin_publicar_rechaza_sin_tocar_nada (crates/tc2/tests/desinstalar.rs) no falla en macOS por la carrera con .git/objects/maintenance.lock al tomar la instantanea (crates/tc2/tests/comun/instantanea.rs:35): job codigo (macos-latest) de ci en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T15:35:11Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T15:40:26Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T15:40:27Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T15:40:25Z | diseno | agente:afe79b865cfa68b8e | 42 | 71109 | 855618 | 16332 | 36 | 943101 | - | - |
