---
id: TASK-190
titulo: "Confianza de verificar con cierre vacio: fallar cerrado (F9-6 N1)"
tipo: fix
sprint: 9
etiquetas: [seguridad]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: fix/task-190-confianza-de-verificar-con-cierre-vacio
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 11703795
tokens_revision: 2807473
creado: 2026-12-13
actualizado: 2026-12-13
dependencias: []
---
## Objetivo

La auditoria externa F9-6 (docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, N1, ALTO, reproducido) muestra que tc2 confiar acepta una orden cuyo cierre de ficheros sale vacio (python -m x, cargo xtask, npm test, un .exe versionado) y despues tc2 verificar ejecuta codigo cambiado por un PR con confianza=confiado. Hacer que la confianza falle cerrada.

## Criterios de aceptacion
- [ ] tc2 confiar rechaza una orden con cierre vacio salvo que confianza_incluye declare los ficheros (test en tests/verificar.rs)
- [ ] El caso N1 de la auditoria (python -m chequeo con chequeo.py cambiado) da confianza=cambiado y no ejecuta nada (caso SEG en fixtures/inyeccion/casos.json)
- [ ] Un fichero versionado nombrado por la orden se hashea sea cual sea su extension (tests/verificar.rs)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T13:54:16Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T13:55:23Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T13:55:24Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T17:24:02Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T17:33:17Z | review | automatico | persona | 0.22.0 |

## Autorrevision
- rust-wasm-reviewer — 7141d9d9
- code-quality-reviewer — 7141d9d9
- 4D — 7141d9d9: helper buscado (cierre::calcular, Indice::script/rutas, Calculo, error_de_cierre y Rechazada con motivo como glob-invalido; comun::verificacion::Caso y comun::catalogo para SEG-10), usos buscados (Indice::script en la orden y en los candidatos de scripts: solo cambia el de la orden; estado y confiar son los dos puntos de entrada de la huella), criterios citados (1: cierre-vacio; 2: SEG-10 y entrada antigua; 3: binario versionado), 3 tests mutados (sin el rechazo, sin la regla de estado, Indice::script en la orden: cada uno rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T17:24:02Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 80 | 364421 | 11315901 | 23393 | 15 | 11703795 | - | - |
| 2026-12-13T17:29:03Z | revision | agente:a9b138ace5c3b5831 | 26 | 99781 | 1047693 | 7455 | 1 | 1154955 | 1 | rust-wasm-reviewer |
| 2026-12-13T17:29:03Z | revision | agente:a320f32061d8080f0 | 34 | 114227 | 1525233 | 13024 | 12 | 1652518 | 1 | code-quality-reviewer |
- rust-wasm-reviewer — 139a1dec
- code-quality-reviewer — 139a1dec
- 4D ronda 1 — 139a1dec: helper buscado (Indice::por_nombre, candidatos, es_script y Indice::versionado para nombra_ejecutable; con_lista de globs-sin-ficheros como en confiar; cierre::huella y Fichero reales en el test), usos buscados (insuficiente es el unico criterio de estado y confiar; CIERRE_VACIO solo en confiar), criterios citados (1: sin-ejecutable con README.md y cierre-vacio con glob vacio; 2: entrada antigua con la huella real en cmd y sh), 3 tests mutados (nombra_ejecutable siempre cierto, sin la regla de estado, sin globs-sin-ficheros: cada uno rojo)
