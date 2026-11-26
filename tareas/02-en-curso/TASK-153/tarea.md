---
id: TASK-153
titulo: "Regla 4D: SHA y primera linea de stderr"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-153-regla-4d-sha-y-primera-linea-de-stderr
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-26
dependencias: []
---
## Objetivo

una validación única de SHA de commit (40 y 64), un único sha256 hex (distribucion) y denegada usa git::puerto::primera_linea. (docs/auditoria-4d-2026-11-25.md, ola 3)

## Criterios de aceptacion
- [ ] 4D-06 (Duplicacion IMPORTANTE, crates/tc2/src/hallazgos/orden.rs:609) corregido y comprobado contra el informe: Divergente. El SHA de commit se valida de cuatro formas: orden.rs:609-611 (40 o 64 en minúsculas), crates/tc2/src/hallazgos/ronda.rs:209-210 (40 con mayúsculas), verificacion/informe.rs:91-92 (40 en minúsculas) y plataforma/conexion.rs:271 (40 en cualquier...
- [ ] 4D-07 (Duplicacion IMPORTANTE, crates/tc2/src/confianza/cierre.rs:219) corregido y comprobado contra el informe: sha_hex (ring) es un segundo sha256 en hex junto a distribucion::sha256::hex (crates/distribucion/src/sha256.rs:15), que ya usan seleccion/catalogo.rs:108 e inventario.rs:226; verificacion/ejecutar.rs:156 usa el de cierre
- [ ] 4D-08 (Duplicacion IMPORTANTE, crates/tc2/src/estado/transaccion.rs:511) corregido y comprobado contra el informe: Divergente. denegada recalcula la primera línea no vacía del stderr, que ya es git::puerto::primera_linea (crates/tc2/src/git/puerto.rs:157-164). Con stderr vacío una da el literal sin traducir y la otra txt::SIN_MENSAJE traducido

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T04:42:08Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T04:42:27Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T04:42:30Z | start | automatico | persona | 0.19.0 |
