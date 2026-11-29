---
id: TASK-169
titulo: "Regla 4D: Menores de documentacion, tests y fixtures"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-169-regla-4d-menores-de-documentacion-tests
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 5228246
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-29
dependencias: []
---
## Objetivo

textos que citan la 0.16 o fases viejas, tests en su sitio y sin bloques repetidos, dos cierres simplificados y fixtures recortados a lo que se lee. (docs/auditoria-4d-2026-11-25.md, ola 19)

## Criterios de aceptacion
- [ ] 4D-105 (Desviacion MENOR, .github/workflows/ci.yml:3) corregido y comprobado contra el informe: Caso A11-06, abierto. La cabecera dice que la CI de verdad llega con F5-1
- [ ] 4D-106 (Desviacion MENOR, CHANGELOG.md:67) corregido y comprobado contra el informe: Caso A11-07, abierto. Sigue poniendo F2-12 taskctl actualizar --cli
- [ ] 4D-107 (Desviacion MENOR, crates/tc2/src/i18n/catalogo/plataforma.rs:208) corregido y comprobado contra el informe: ARREGLO_RAMA_PROTEGIDA_GITLAB remite a taskctl setup (0.16) en vez de tc2 init --aplicar-puertas
- [ ] 4D-108 (Desviacion MENOR, crates/tc2/src/ciclo/mod.rs:524) corregido y comprobado contra el informe: El test de config::de_base_o_suelo vive en ciclo y repite a mano la publicación de config (:543-553 frente a :577-585)
- [ ] 4D-109 (Diluvio MENOR, crates/tc2/tests/revision.rs:304) corregido y comprobado contra el informe: El bloque de config con revisor_id está dos veces (:304-311 y :454-461) y los informes van en línea aunque existen rojo() y pendiente() (:426-435)
- [ ] 4D-110 (Diluvio MENOR, crates/tc2/tests/hallazgos.rs:107) corregido y comprobado contra el informe: La carga del esquema se repite tres veces (:107-113, :482-488 y :743-749)
- [ ] 4D-111 (Diluvio MENOR, crates/tc2/src/tarea/modelo.rs:681) corregido y comprobado contra el informe: El cierre linea se define dos veces, idéntico, en Tarea::escribir (:681-686 y :717-722)
- [ ] 4D-112 (Diluvio MENOR, crates/tc2/src/roadmap/mod.rs:434) corregido y comprobado contra el informe: Las ramas Ok(None) y Err(r) construyen el mismo informe y solo cambia el motivo
- [ ] 4D-113 (Diluvio MENOR, crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-046/tarea.md:25) corregido y comprobado contra el informe: Los 10 tarea.md del fixture llevan entre el 70 y el 85 por ciento de secciones que seleccion no lee
- [ ] 4D-114 (Diluvio MENOR, crates/tc2/tests/fixtures/estimacion/paridad-poc-f1-17.json:209) corregido y comprobado contra el informe: Unos 44 KB son 21 tarea.md casi idénticos y campos (pct, fuente) que el test no lee; bastarían especificaciones compactas

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T06:43:38Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T06:53:23Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T06:53:25Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T06:53:23Z | diseno | agente:a87892bb1567c0ff1 | 128 | 138917 | 5057586 | 31615 | 78 | 5228246 | - | - |
