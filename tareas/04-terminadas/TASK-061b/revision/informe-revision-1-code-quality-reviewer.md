# Informe de revision — TASK-061b (ronda 1)

- Commit revisado: 3eb42de1d0e4bb6afe163e07e2f9a5a156743d94
- Revisor: code-quality-reviewer (agente independiente, general-purpose sonnet)
- Veredicto: aprobada

Pase generico del diff `develop..HEAD` (clon en 8b34cad9).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/plataforma/gitlab.rs:44 y docs/adr/F1-13-adaptador-de-plataforma.md (vineta GitLab) | plan |
| MEN-2 | MENOR | abierto | docs/adr/F1-13-adaptador-de-plataforma.md (vineta GitLab) | especificacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

- **MEN-1.** `PERMISO_ESCRITURA_GITLAB` pide `api` y rol Developer para crear o editar issues; un Guest ya puede crear issues. La adenda lo reconoce («se pide de mas, no de menos») y la persona lo decidio en D2: deuda aceptada.
- **MEN-2.** Endpoints solo contra el mock; el revisor no pudo releer la documentacion en vivo. Sin verificar en GitLab real: issues confidenciales o de tipo incident/task en el listado, el limite de 1 048 576 caracteres y el rol minimo. Conviene un e2e puntual o dejar claro que sigue sin verificarse en GitLab real.

Sin CRITICOS ni IMPORTANTES.

### Criterios y adenda

- C1 (misma linea byte a byte en crear, sin cambios y actualizar): `misma_linea_en_las_dos` pasa; los mocks usan `id` distinto de `iid` y los mutantes lo confirman.
- C2 (sin persona no llama): `espejo_tablero_gitlab_sin_persona_no_llama` pasa. Clippy no ejecutado por este revisor.
- La adenda coincide con `gitlab.rs`: `GET /user`, `GET {p}/issues?state=opened&per_page=100` paginado, `iid` y `description` (`null` con `unwrap_or_default`), `POST {p}/issues`, `PUT {p}/issues/{iid}`, sin filtro de MR; «Ningun DELETE ni PATCH» sigue cierto; defecto `no-soportada` conservado (D1).

### Evidencia

Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-061b-r1-cq` con `CARGO_TARGET_DIR` propio, borrado.

- `cargo test -p tc2 --test plataforma_gitlab`: 13 passed.
- `cargo test -p tc2 --test plataforma espejo`: 3 passed.

| Mutante | Resultado |
|---|---|
| M1 `crear` con `body` | muerto |
| M2 `state=open` | muerto (2 tests) |
| M3 `numero: i.iid + 1` | muerto (2) |
| M4 `EditarIssue` con `POST` | muerto |
| M5 `crear` con `PERMISO_LECTURA` | muerto |
| M6 `actualizar` con `body` | muerto |
| M7 `abiertos` sin autor | muerto (2) |

Nota fuera de alcance: un primer intento de M1 cayo en `abrir_pr` (linea 536) y sobrevivio; el cuerpo `description` del MR de `abrir_pr` parece no tener test (preexistente).

## Regla 4D

- Duplicacion: cumple (`IssueApi`/`IssueCreadoApi` frente a GitHub son DTO de APIs distintas; `IssueApi` ~ `NivelApi` es falso positivo; `crear`/`actualizar`/`espejo_tablero` son paralelos por el trait y la decision vive una vez en `operaciones::espejo`)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

ninguna
