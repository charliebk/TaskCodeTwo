---
formato: 2
id: "TASK-040b"
titulo: "corte y limpieza con tc2 (parte b de TASK-040)"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-040b-corte-y-limpieza"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05"], senales: ["puertas-seguridad:palabra:merge"], inventario: "0afccbb2f049", catalogo: "d9bb852737b6"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:merge"], inventario: "0afccbb2f049", catalogo: "d9bb852737b6"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcode-plugin:rust-wasm-reviewer"], regla: null, reglas: ["M05", "S08", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:merge", "puertas-seguridad:ruta:.claude/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:.gitignore"]}
estimacion:
  calculada: "2026-12-19T15:16:47Z"
  nivel: "repo"
  n: 235
  por_fase: {implementacion: [45, 65], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-19"
actualizado: "2026-12-19"
dependencias: ["TASK-040a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-040 (F4-5 Punto de relevo), partes TASK-040a, TASK-040b en la rama feature/task-040-f4-5-punto-de-relevo.

Objetivo: TaskCodeTwo migrado sin perdida y sin rastro operativo de la 0.23, con esta parte trabajada ya con tc2.

## Criterios de aceptacion
- [ ] Migracion real hecha y su PR mergeado; `tc2 actualizar --informe --desde <sha>` con `perdidos=0` anotado
- [ ] `tc2 desinstalar --taskcode --proyecto --desde <sha>` aplicado y sus ordenes `git rm` (`docs/BOARD.md`, `docs/INDEX.md`, ...) en un unico commit que llega a `develop`
- [ ] `CLAUDE.md` (`:3`, `:11`, `:14-33`), `README.md` (`:9-10`) y `.gitignore:5` reescritos o retirados para el flujo de tc2
- [ ] `tc2 doctor` sin el aviso de la 0.23 activa (TASK-217a) y la busqueda final con su lista blanca sin resultados
- [ ] TASK-040b recorre plan → aprobar → empezar → revision → terminar con `tc2`

## Autorrevision

- 4D — 4b417fc6: helper buscado (comun::Fixture, GIT_CEILING_DIRECTORIES de doctor.rs/recursos.rs reutilizado), usos buscados (CARGO_MANIFEST_DIR que lee el repo: 4 sitios, 2 afectados), criterios citados (2, 3 y 4; tests rotos por el corte), 3 tests mutados (hallazgos sin techo: rojo; plataforma con la cita vieja: rojo; corpus sin fixture: rojo)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T15:04:35Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T15:16:01Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-19T15:16:47Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T18:17:59Z | review | automatico | agente | 0.1.0-rc.1 |
