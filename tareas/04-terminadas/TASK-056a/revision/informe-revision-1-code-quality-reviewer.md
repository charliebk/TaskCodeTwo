# Informe de revision — TASK-056a (ronda 1)

- Commit revisado: ab75316fa133987c003e6d91124bf8b3219a1044
- Revisor: code-quality-reviewer (agente independiente, clon propio en la rama de la tarea, diff 9772847c..d5096d84)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:391 | plan |
| MEN-2 | MENOR | aceptado | tareas/00-planificadas/TASK-057/tarea.md:25 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Alcance: la adenda de F1-4 (linea 589) y los tests tocados (`git_casos_limite.rs`, `git_ciclo.rs`, `git_push.rs`, solo cambio de firma de `tag_anotado`; los tests nuevos T1, T3, T4 y T5 en `git/tag.rs` y `git/notas.rs`). La verificacion rapida completa de d5096d84 ya estaba en verde y no se repitio.

Lo comprobado y que cuadra:
- La adenda recoge fielmente las decisiones 4 y 6 aceptadas por Carlos (plan-final, `## Lo que necesita decision de una persona`): sin comando `hotfix` y notas sin fichero, con motivo y fecha.
- Coincide con F1-3 decision 2 (el hotfix es `new --tipo hotfix` + `start`/`review`/`finish`, tag de parche y segundo PR) y con la adenda de TASK-033 (la base del hotfix es el ultimo tag de `origin/main`).
- Lo que dice de las primitivas es cierto en el codigo: `git::ultimo_tag` es la unica busqueda del ultimo tag y `toma::base_de` la usa; `tag_anotado` gana `mensaje` (y rechaza mensaje vacio); `notas_release` es de solo lectura (`log`/`merge-base`) y aplica el filtro de la divergencia 1 de F1-3; los formatos `#N`, `!N`, rama de la 0.16 y asunto estan en `linea_de_merge`.
- Los tests de integracion tocados solo adaptan la firma y mantienen sus expectativas. T1 (orden `-v:refname`, `v9.9.9` fuera de `origin/main`), T3 (historia del PoC 3: se omite la vuelta del hotfix) y T5 (mensaje, `sin-cambios` sin reescribir) son legibles y cubren el criterio.
- El candidato 4D `rama_con_commit` de `plataforma_e2e.rs:101` es un falso positivo: ese crea la rama por la API de GitHub y el de `notas.rs` usa git local; no se comparten. `mergear` frente a `merge_pr` tampoco es duplicacion (git local frente a la plataforma).

### MEN-1 — la adenda no marca como superadas las filas que cambia

La adenda dice que cambian "dos filas", pero deja intactas en el mismo ADR las que ahora la contradicen: la superficie de D1a con `hotfix` (linea 391 y linea 49), la fila `validar-base | start, hotfix` (399), la fila `notas-release | release | reescribe el mismo fichero` (411) y la mencion «`hotfix` con estas operaciones» de F3-6 (497). Tampoco enmienda F1-3, donde la tabla de la decision 2 (fila `hotfix`) y las lineas 418 y 441 siguen llamando comando a `hotfix`. La convencion del ADR es anexar adendas, asi que no es un error, pero quien lea la tabla sin llegar a la linea 589 se queda con el contrato viejo. Ademas, la fila 411 dice que `notas-release` es solo de `release` y el plan (punto 3) la usa tambien en `finish` de un hotfix para la nota del tag de parche; la adenda lo calla.
Reproduccion: `grep -n "hotfix\|notas-release" docs/adr/F1-4-*.md` devuelve las lineas 49, 391, 399, 411 y 497 con el texto anterior a la adenda. Correccion minima: una frase en la adenda que liste las filas superadas (D1a, `validar-base`, `notas-release` y F3-6) y diga que `finish` de un hotfix tambien usa `notas-release`; opcional, un aviso «ver adenda de 2026-12-02» en esas filas.

### MEN-2 — TASK-057 no recoge que consumira las notas

La adenda afirma que el fichero de notas «sera el CHANGELOG de TASK-057, que las consumira» y el plan-final lo repite, pero `tareas/00-planificadas/TASK-057/tarea.md` es todavia el esqueleto generado (sin ningun criterio sobre `git::notas_release` ni sobre el mensaje del tag). Esa dependencia queda solo en la prosa del ADR y del plan; al planificar TASK-057 puede perderse. Aunque la dependencia de TASK-056a/b/c si esta en el frontmatter, falta el contenido.
Reproduccion: `grep -in "notas\|hotfix" tareas/00-planificadas/TASK-057/tarea.md` no da ninguna coincidencia. Correccion minima: un criterio en TASK-057 («el CHANGELOG se genera con `git::notas_release` entre tags, sin segundo parser de merges»), o aceptar el riesgo porque el plan se escribe al empezarla.

Sin hallazgos CRITICO ni IMPORTANTE.

## Regla 4D

- Duplicacion: cumple (el ultimo tag deja de estar copiado: `toma::base_de` llama a `git::ultimo_tag`; los candidatos de la peticion son falsos positivos)
- Desviacion: MEN-1 (filas del ADR que la adenda no marca como superadas) y MEN-2 (el encargo a TASK-057 solo esta escrito en prosa)
- Diluvio: cumple (la adenda es una sola entrada y no abre comando ni fichero nuevo; es larga, pero cada frase es una decision o su motivo)
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- tareas/00-planificadas/TASK-057/tarea.md y docs/adr/F1-3-flujo-de-ramas-worktrees-release.md: la peticion del encargo mandaba comprobar la adenda contra ellos.
- crates/tc2/src/git/notas.rs, crates/tc2/src/git/tag.rs y crates/tc2/src/toma/mod.rs (via git diff): para comprobar que lo que afirma la adenda es cierto en el codigo.
- crates/tc2/tests/plataforma_e2e.rs:101: para descartar el candidato 4D de duplicacion.

Veredicto propuesto: aprobada-con-correcciones (solo dos MENORES de documentacion; ninguno bloquea).

## Correcciones y decisiones (orquestador)

- MEN-1: corregido en ea8e29de: las filas de F1-4 superadas (D1a, superficie publica, validar-base, notas-release y F3-6) llevan la marca de la adenda; notas-release dice que tambien la usa `finish` de un hotfix. F1-3 ya describe el hotfix como `new --tipo hotfix` + ciclo.
- MEN-2: aceptado: TASK-057 se planifica despues y su plan leera la adenda de F1-4.
