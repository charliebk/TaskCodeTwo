---
id: TASK-170c
titulo: "candidatos de duplicacion deterministas en local (parte c de TASK-170)"
tipo: feature
sprint: 7
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 890722
tokens_implementacion: 11784004
tokens_revision: 7257839
creado: 2026-12-02
actualizado: 2026-12-02
dependencias: [TASK-170b]
---
## Objetivo

Parte c del troceo de TASK-170 (F7-5 Regla 4D preventiva en todo el ciclo del plugin), partes TASK-170a, TASK-170b, TASK-170c en la rama feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl.

Entrega: `regla4d::duplicacion`, puro e independiente del lenguaje, sobre el diff mas el corpus leido con `ls-tree` y `cat-file --batch`; filtro de triviales, excluye `tareas/`, tope con «y N mas»; `tc2 hallazgos candidatos` los saca como Candidatos 4D.

## Criterios de aceptacion
- [ ] un diff con una copia real en `.rs` y otra en `.sh` da los dos candidatos con fichero:linea del original
- [ ] un `match` de literales y `uses: actions/checkout@` no salen como candidatos
- [ ] los candidatos nunca hacen fallar ninguna orden
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Autorrevision

- rust-wasm-reviewer — 0371fb4b
- 4D — 0371fb4b: helper buscado (hallazgos::Diff::leer con accesor nuevo, git::estado::listar_arbol y leer_blobs sin lector nuevo, git::exigir, Subcomandos existentes, opciones/es_ref/carpeta_actual/uso, Informe::con_lista, git::prueba); usos buscados (sonda real sobre el repo: 0, 7 y 7 candidatos con bases develop~10/~40/~120; ruido solo de codigo movido); criterios citados (C1 a C4 de la parte c); 9 tests mutados, los 9 en rojo
- Divergencias: indice HashMap<String, Vec<usize>>; fuera() tambien en la orden; formas sin vaciar comillas simples (lifetimes); originales del primer bloque del grupo; clave candidatos=0 con aviso; tests de la orden unitarios. Verificacion: tests afectados y clippy (recorte); la suite completa la pasa finish.
- rust-wasm-reviewer — c43f745d
- 4D ronda 2 — c43f745d: helper buscado (git::estado::listar_arbol extendido en listar_arbol_hasta con ls-tree -l; Diff::leer reutilizado con ruta_de para los dos lados en vez de un lector nuevo); usos buscados (listar_arbol solo en estado/lectura.rs, que sigue igual; texto_de_rama solo en la orden); criterios citados (IMP-1, IMP-2 y MEN-1 de la ronda 1, C1 y C4); 5 mutantes de los 3 tests nuevos, los 5 en rojo
- rust-wasm-reviewer — 4c7406ce
- 4D ronda 2 — 4c7406ce: usos buscados (Diff::borra quitado sin otros usos, ruta_nueva restaurada; git diff --name-status sin lector previo, renombres nuevo junto a texto_de_rama; leer_candidatos unico consumidor); criterios citados (IMP-3 de la ronda 2, MEN-1 de la ronda 1); 1 test ampliado, 3 mutantes en rojo (filtro de renombres anulado, parser de R anulado, ruta vieja fuera del corpus)

## Rondas extra

- Ronda 3: Carlos (2026-12-02), para verificar la correccion de IMP-3 (abierto por la correccion de MEN-1) antes de cerrar.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T22:16:21Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T22:22:10Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T22:22:12Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T22:38:02Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T22:53:56Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T23:06:59Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T22:22:09Z | diseno | agente:aa16c5dd380b13e5c | 36 | 67646 | 803895 | 19145 | 27 | 890722 | - | - |
| 2026-12-02T22:38:02Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 10 | 15240 | 4392827 | 3664 | 0 | 4411741 | - | - |
| 2026-12-02T22:38:02Z | implementacion | agente:abdc3446553af11d0 | 94 | 195042 | 7129542 | 47585 | 10 | 7372263 | - | - |
| 2026-12-02T22:47:47Z | revision | agente:a25cf247384bf7ab5 | 78 | 164091 | 5157641 | 27004 | 5 | 5348814 | 1 | rust-wasm-reviewer |
| 2026-12-02T23:00:45Z | revision | agente:a5692ff733da50891 | 32 | 137587 | 1742664 | 28742 | 2 | 1909025 | 2 | rust-wasm-reviewer |
