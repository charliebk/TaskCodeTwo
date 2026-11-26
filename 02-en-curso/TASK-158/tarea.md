---
id: TASK-158
titulo: "Regla 4D: Soporte de tests unitarios"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-158-regla-4d-soporte-de-tests-unitarios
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

un solo Doble de plataforma, carpeta temporal y AHORA/ana en git::prueba o estado::prueba. (docs/auditoria-4d-2026-11-25.md, ola 8)

## Criterios de aceptacion
- [ ] 4D-29 (Duplicacion IMPORTANTE, crates/tc2/src/plataforma/prueba.rs:18) corregido y comprobado contra el informe: Parcial, inesperada y Doble (unas 70 líneas) son copia casi literal de crates/tc2/tests/comun/plataforma.rs:15-89, introducida por TASK-148f. Ya hay precedente de compartir con #[path] (github.rs:1006) o con una feature de pruebas
- [ ] 4D-30 (Duplicacion IMPORTANTE, crates/tc2/src/estado/montaje.rs:326) corregido y comprobado contra el informe: El helper de carpeta temporal de tests unitarios (temp_dir/tc2-tests/x-nombre-pid y borrarla) está copiado en unos 19 ficheros de src (estado/frescura.rs:330, estado/cerrojo.rs:69, git/prueba.rs:54 y :69, git/estado.rs:505, lectura.rs:137...), y struct...
- [ ] 4D-31 (Duplicacion IMPORTANTE, crates/tc2/src/ciclo/prueba.rs:11) corregido y comprobado contra el informe: AHORA y ana() de test siguen copiados en plan/operacion.rs:522-531, crates/tc2/src/revision/operacion.rs:197-206, toma/operacion.rs:275 y :281-287 y plan/guardar.rs:155-161; estado/dueno.rs:107 importa ciclo::prueba. Corrección de A7-04 y A8-18 a medias

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T21:37:41Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T21:38:04Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T21:38:07Z | start | automatico | persona | 0.19.0 |
