---
id: TASK-191
titulo: "plataforma.api solo hacia el host de origin o una lista local (F9-6 N2)"
tipo: fix
sprint: 9
etiquetas: [seguridad]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: fix/task-191-plataforma-api-solo-hacia-el-host-de-ori
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 9376977
tokens_revision: 2959936
creado: 2026-12-13
actualizado: 2026-12-13
dependencias: []
---
## Objetivo

La auditoria externa F9-6 (docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, N2, ALTO, reproducido) muestra que con un host propio plataforma.api se lee de la config de origin/develop sin exigir que coincida con el host de origin: quien escribe en develop desvia los tokens TC2_TOKEN_* del equipo a su servidor. Exigir que el host de la api sea el de origin o este en una lista local de la maquina, fuera del repo.

## Criterios de aceptacion
- [ ] Con origin en un host propio y plataforma.api en otro host, tc2 board y el resto de ordenes con plataforma rechazan sin mandar ninguna peticion (test con mock en tests/plataforma.rs que cuenta peticiones)
- [ ] Un host de api distinto declarado en la lista local de la maquina se acepta (test)
- [ ] El caso N2 de la auditoria entra en el catalogo de fixtures/inyeccion/casos.json con su test

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T18:14:05Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T18:15:55Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T18:15:56Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T18:46:56Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T18:56:14Z | review | automatico | persona | 0.22.0 |

## Autorrevision
- rust-wasm-reviewer — 1cd761e1
- code-quality-reviewer — 1cd761e1
- 4D — 1cd761e1: helper buscado (partir_url y Base para el host; el lector de entorno de credenciales.rs en vez de std::env nuevo; comun::catalogo y el mock que cuenta peticiones), usos buscados (los tres llamadores de detectar: identidad::destino_de/destino_de_url con board, review y resolver, e init/inventario), criterios citados (1: rechazo sin peticiones en identidad y board; 2: TC2_API_HOSTS acepta; 3: SEG-11), 3 tests mutados (sin la comprobacion de host, lista que acepta todo, SEG-11 sin la comprobacion: cada uno rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T18:46:56Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 80 | 47050 | 9305533 | 24314 | 26 | 9376977 | - | - |
| 2026-12-13T18:56:03Z | revision | agente:ab6c898d7c1574089 | 28 | 105855 | 1200461 | 9139 | 2 | 1315483 | 1 | rust-wasm-reviewer |
| 2026-12-13T18:56:03Z | revision | agente:a82b24060fd94ba83 | 34 | 110536 | 1522451 | 11432 | 6 | 1644453 | 1 | code-quality-reviewer |
- rust-wasm-reviewer — 2e009756
- code-quality-reviewer — 2e009756
- 4D ronda 1 — 2e009756: helper buscado (la clave del diagnostico como en init::motivo_de_deteccion; el patron de avisos de board por valor de plataforma), usos buscados (todos los match de Consulta: tablero, espejo y el nombre; conectar_produccion es el unico que convertia el rechazo), criterios citados (IMP-1 calidad y MEN-2 rust: el aviso nombra TC2_API_HOSTS), 1 test mutado (consulta_de_deteccion siempre NoConfigurada: rojo)

