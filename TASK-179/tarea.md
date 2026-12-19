---
formato: 2
id: "TASK-179"
titulo: "descartar el codigo movido en los candidatos 4D"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-179-descartar-el-codigo-movido-en-los-candid"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 5680897
tokens_revision: 1673106
creado: "2026-12-02"
actualizado: "2026-12-10"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

IMP-3 e IMP-4 aceptados en TASK-170c: con una copia exacta que ordena antes, git empareja mal el renombrado; un fichero movido y reescrito mas de la mitad sale como copia de su ruta vieja.

## Criterios de aceptacion
- [x] un fichero movido no sale como copia de su ruta vieja aunque haya una copia exacta que ordene antes
- [x] un fichero movido y reescrito mas de la mitad no sale como copia de su ruta vieja
- [x] la copia real de un fichero movido sigue saliendo

## Resultado

- `git::borrados` (`diff --name-only -z --no-renames --diff-filter=D`, contra el worktree o contra `--head`) sustituye a la deteccion de renombrados de git, que emparejaba mal con copias exactas o con lo muy reescrito.
- `regla4d::duplicacion::sin_movidos` elige un unico destino por ruta borrada y solo descarta ese par. El destino es el fichero de su mismo nombre; si no lo hay, el que mas candidatos comparte; y con empate, la primera ruta. Las demas copias del borrado siguen saliendo.
- Un test en un repo real cubre el movido reescrito, una copia exacta que ordena antes y un fichero modificado que no es borrado.

Revision (una ronda, aprobada): sin CRITICOS ni IMPORTANTES. Aceptados dos MENORES, que son los riesgos escritos en el plan:
- con dos copias exactas indistinguibles, el empate puede elegir la otra;
- un borrado copiado en dos ficheros con su nombre deja una sola pista.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T05:27:42Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T05:28:34Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T05:28:36Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T06:19:31Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T06:49:43Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 3ae7e004
- code-quality-reviewer — 3ae7e004
- 4D — 3ae7e004: helper buscado (exigir, Candidato, hasta de TASK-178 reutilizados; renombres sustituido por borrados y borrado sin otros usos), usos buscados (renombres solo en leer_candidatos), criterios citados (TASK-179 en cada cambio), 5 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T06:19:31Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 38 | 22557 | 5645885 | 12417 | 4 | 5680897 | - | - |
| 2026-12-10T06:28:04Z | revision | agente:a27a36c7d68c89356 | 36 | 105576 | 1553956 | 13538 | 3 | 1673106 | 1 | rust-wasm-reviewer |

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 81 min
- Paso de la hora: 81 min reales frente a 45 estimados
- Cierre (finish): 1298 s, de 2026-12-10T06:28:05Z a 2026-12-10T06:49:43Z
