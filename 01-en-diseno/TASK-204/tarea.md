---
id: TASK-204
titulo: "revision-ia con TaskCodeTwo privado: credencial de solo lectura para tc2-src"
tipo: fix
sprint: 9
etiquetas: [ci, seguridad]
complejidad: media
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: fix/task-204-revision-ia-con-taskcodetwo-privado-cred
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-15
dependencias: [TASK-202b]
---
## Objetivo

Decision de Carlos (2026-12-15): TaskCodeTwo y el repo E2E pasan a privados, por ahora, para que solo el pueda descargar las skills revisoras con licencia propietaria. Un llamador privado puede usar el reutilizable si TaskCodeTwo lo permite en Settings > Actions > Access, pero el checkout de tc2-src en preparar necesita una credencial de solo lectura (hoy preparar no tiene secretos). Disenar la credencial minima (p. ej. token de instalacion de la App del revisor con contents:read sobre TaskCodeTwo), con su adenda a F1-8 y su lint, y probarlo en el E2E privado.

## Criterios de aceptacion
- [ ] preparar saca tc2-src de TaskCodeTwo privado con una credencial de solo lectura que no llega a ningun otro paso; adenda F1-8 y lint actualizados (cargo test -p xtask)
- [ ] Run real del E2E privado con preparar en verde y la asercion del artefacto de TASK-202b citada en el Resultado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T16:05:28Z | plan | automatico | persona | 0.22.0 |
