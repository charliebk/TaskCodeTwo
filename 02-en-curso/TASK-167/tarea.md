---
id: TASK-167
titulo: "Regla 4D: Scripts, workflows y xtask"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-167-regla-4d-scripts-workflows-y-xtask
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2981636
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-29
dependencias: []
---
## Objetivo

oráculo independiente para ultima_estable, un script común para la release de ensayo, ayudantes de mutación y de bash en xtask, un lector del TSV y los menores de distribucion, plantillas y fixtures. 4D-86 (A10-05) sigue a decisión de la persona. (docs/auditoria-4d-2026-11-25.md, ola 17)

## Criterios de aceptacion
- [ ] 4D-86 (Disfraz IMPORTANTE, instalar/install.sh:52) corregido y comprobado contra el informe: Caso A10-05, abierto por decisión de la persona (TASK-147). El comentario de :47 promete solo redirecciones a https y la rama wget no lo limita (tampoco :72 en ultima_version); lo acota el sha256
- [ ] 4D-87 (Duplicacion IMPORTANTE, .github/scripts/probar-instalador.sh:286) corregido y comprobado contra el informe: ultima_estable (TASK-147) copia ultima_version de instalar/install.sh:63-89, y el oráculo de sin_version (:325-327) calcula lo esperado con el mismo algoritmo que el producto: un defecto común seguiría en verde
- [ ] 4D-88 (Duplicacion IMPORTANTE, .github/workflows/release.yml:207) corregido y comprobado contra el informe: El montaje de la release de ensayo en 127.0.0.1 (SHA256SUMS, carpeta malo con el mismo awk, guarda cmp y http.server con espera) está otra vez en .github/scripts/probar-actualizar.sh:49-70
- [ ] 4D-89 (Duplicacion IMPORTANTE, xtask/src/workflows.rs:1719) corregido y comprobado contra el informe: El bucle de mutaciones del lint está escrito siete veces: :1719, :1836, :2798, :2848, :2903, :2959 y :3005
- [ ] 4D-90 (Duplicacion IMPORTANTE, xtask/src/workflows.rs:997) corregido y comprobado contra el informe: Lanzar bash con un run: y convertir su salida se repite en xtask/src/workflows.rs:1091-1105 (runner_propio)
- [ ] 4D-91 (Duplicacion IMPORTANTE, crates/tc2/src/grafo.rs:616) corregido y comprobado contra el informe: Dos lectores del fixture toolsaweb tareas.tsv con el mismo contrato: el otro en crates/tc2/tests/roadmap.rs:527-549, ya distintos (unwrap_or(u32::MAX) frente a unwrap); los include_str! también se repiten (grafo.rs:611-613 y roadmap.rs:520-522)
- [ ] 4D-92 (Diluvio MENOR, crates/distribucion/src/lib.rs:258) corregido y comprobado contra el informe: Caso A9-04, abierto. Predicado del sufijo y mensaje de error repetidos (frente a :170-174)
- [ ] 4D-93 (Desviacion MENOR, plantillas/gitlab/verificacion.gitlab-ci.yml:103) corregido y comprobado contra el informe: Caso A10-03, abierto. La clave sigue con 4 campos y sin ordenes (frente a .github/workflows/verificacion.yml:242-243)
- [ ] 4D-94 (Diluvio MENOR, crates/tc2/tests/fixtures/plataforma/github/observado.json:1) corregido y comprobado contra el informe: Caso A10-04, abierto. observado.json y gitlab/observado-e2e.json no los lee ningún test y los 6 de GitLab citan un observado.json que no está en su carpeta

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T02:32:33Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T02:41:56Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T02:42:00Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T02:41:55Z | diseno | agente:af6f196100e3f980e | 70 | 132812 | 2810945 | 37809 | 55 | 2981636 | - | - |
