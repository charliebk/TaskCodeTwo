# Plan — TASK-254: init --aplicar-puertas lee los checks del segundo padre del merge commit (parte a de TASK-205)

(Parte a del troceo de TASK-205. Se reutiliza el plan unificado de TASK-205, ronda 1, roles arquitectura y riesgos; aqui solo la parte A y el criterio 3 original.)

## Enfoque propuesto

Duracion estimada: 50 min (de la rama abierta al cierre con merge; senales: 2-3 ficheros (`plataforma/github.rs`, catalogo i18n si cambia el mensaje, tests), 1 capa (CLI), 2 criterios)
- Helper privado `checks_de_cabeza` en `crates/tc2/src/plataforma/github.rs`: `GET commits/{rama}` (`Endpoint::Commit`) fija el SHA de la cabeza y lee `parents`; check-runs de ese SHA (`Endpoint::CheckRuns`); si la cabeza tiene exactamente dos padres, suma los check-runs del **segundo padre directo** (head del PR mergeado; el ruleset solo admite merge commit, `puertas.rs:375`). Nunca baja mas por la historia ni mira `parents[0]`.
- `CommitApi` (`github.rs:308`) gana `#[serde(default)] parents: Vec<...{sha}>`.
- Lo usan `preparar_puertas` (`github.rs:~1241`) y `puertas_de_rama` (`github.rs:~1385`, de donde sale `checks_publicados` para `doctor`). `Endpoint::CheckRunsDeRama` queda sin uso y se borra.
- `CHECKS_SIN_ORIGEN_VISTO` (`i18n/catalogo/plataforma.rs:~393`): el texto dice «cabeza de develop o el PR que la integro» si hace falta.

## Reutilizacion (Regla 4D)

- `Endpoint::Commit` y `CommitApi` — `github.rs:308` — se extienden, no se crea struct nuevo.
- `Endpoint::CheckRuns` — lectura por SHA ya existente.
- Tests con `http_mock`, como `tests/plataforma.rs` e `init.rs`.
- Nuevo: `checks_de_cabeza` sustituye a los dos usos de `Endpoint::CheckRunsDeRama` (`github.rs:1242` y `1386`, por grep); arreglar uno solo seria Duplicacion.

## Desacuerdos entre roles, y como se resuelven

- Guarda del segundo padre — arquitectura: cabeza + segundo padre / riesgos: solo segundo padre directo, nunca mas atras — coinciden: regla dura, solo el padre 2 de la cabeza, con test que la fija.
- GitLab `leer_para_aplicar` (`gitlab.rs:1231`) — arquitectura: fuera / riesgos: mismo patron — gana arquitectura: fuera del alcance (el criterio nombra GitHub); la revision mira la sospecha y, si se confirma, tarea de seguimiento.

## Riesgos aceptados y que los contiene

- Guarda D2 aparente (aceptar un carril viejo de commits anteriores deja rulesets sin bypass exigiendo un check que nadie publica) — riesgos — solo el segundo padre directo; test con mutacion.
- `develop` se mueve entre la lectura del commit y la de checks — riesgos — se lee por SHA fijado; como mucho un falso `puertas-sin-origen`, repetible sin efectos.
- Permiso extra `contents: read` para `commits/{ref}` — arquitectura — se declara en el informe de fallo si falta.

## Plan de pruebas

Tests nuevos por criterio (1 a 3):
- C1: `init --aplicar-puertas` reconoce carril del segundo padre de un `develop` con merge commit — `http_mock` (commits/develop con 2 padres) — leer solo la cabeza lo pone rojo.
- C1: un carril solo en el primer padre o en el abuelo no cuenta: sale `puertas-sin-origen` — `http_mock` — usar `parents[0]` o recorrer historia lo pone rojo.
- C2: `puertas_de_rama` (doctor / leer-puertas) ve el check con merge commit y no da `check-sin-publicar` — `http_mock` — dejar `CheckRunsDeRama` en ese sitio lo pone rojo.

## Lo que necesita decision de una persona

- Aprobar el plan con `tc2 approve` (vigilante). Las decisiones de forks, varias bases y adenda F1-8 son de TASK-255.

## Troceo

No aplica: 50 min.
