---
formato: 2
id: "TASK-040b"
titulo: "corte y limpieza con tc2 (parte b de TASK-040)"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-040-f4-5-punto-de-relevo"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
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
