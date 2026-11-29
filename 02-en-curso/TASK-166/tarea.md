---
id: TASK-166
titulo: "Regla 4D: Tests que no prueban"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-166-regla-4d-tests-que-no-prueban
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1849852
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-29
dependencias: []
---
## Objetivo

tests en rojo para target y protocolo, guarda de i18n que ve la prosa externa, precondiciones de inyección exactas y adenda al ADR F1-4 por la lista prohibida. (docs/auditoria-4d-2026-11-25.md, ola 16)

## Criterios de aceptacion
- [ ] 4D-81 (Disfraz IMPORTANTE, crates/tc2/src/actualizar_cli.rs:720) corregido y comprobado contra el informe: Caso A9-02, parcial. Las comprobaciones de target (:720) y de protocolo (:726) siguen sin test: examples/tc2_falso.rs siempre da el target y el protocolo actuales, y un if false en cualquiera sigue en verde
- [ ] 4D-82 (Disfraz IMPORTANTE, crates/tc2/src/i18n/guarda.rs:12) corregido y comprobado contra el informe: Caso A7-10, parcial. La guarda no ve la prosa que entra por .con con un literal, por Err(format!) ni por plan_dato::externo: cambiar desinstalar/mod.rs:546 por un texto fijo sigue en verde, y actualizar_cli.rs:707-724 tiene cuatro Err(format!) en prosa
- [ ] 4D-83 (Disfraz IMPORTANTE, crates/tc2/tests/inyeccion.rs:391) corregido y comprobado contra el informe: La precondición de que cada ruta hostil llega al diff acepta contains de comillas y doc/, que la segunda ruta cumple siempre fuera de Windows: si la primera ruta (INY-03) no se escribe, sigue en verde
- [ ] 4D-84 (Disfraz IMPORTANTE, crates/tc2/tests/inyeccion.rs:733) corregido y comprobado contra el informe: INY-13 (crates/tc2/tests/fixtures/inyeccion/casos.json:156) mete HTML, emoji y una tabla, que el invariante nombra, pero ninguna está en la lista hostil que se comprueba
- [ ] 4D-85 (Desviacion MENOR, crates/tc2/src/git/puerto.rs:660) corregido y comprobado contra el informe: Caso A4-10, parcial. La parte de Disfraz está cerrada, pero el código usa lista prohibida y el ADR F1-4 D3 promete lista permitida (docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:424), sin adenda

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T00:29:24Z | plan | automatico | persona | 0.19.0 |
| 2026-11-29T00:36:30Z | approve | automatico | persona | 0.19.0 |
| 2026-11-29T00:36:31Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T00:36:30Z | diseno | agente:aeab3ae1710672574 | 60 | 95291 | 1727453 | 27048 | 49 | 1849852 | - | - |
