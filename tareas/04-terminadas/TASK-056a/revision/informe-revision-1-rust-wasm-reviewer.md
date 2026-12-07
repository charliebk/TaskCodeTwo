# Informe de revision — TASK-056a (ronda 1)

- Commit revisado: ab75316fa133987c003e6d91124bf8b3219a1044
- Revisor: rust-wasm-reviewer (agente independiente, clon propio en el commit d5096d84)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/tag.rs:131 | plan |
| MEN-1 | MENOR | corregido | crates/tc2/src/git/tag.rs:160 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/git/tag.rs:78 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/git/notas.rs:21 | implementacion |
| MEN-4 | MENOR | aceptado | crates/tc2/src/git/tag.rs:41 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

### Reproduccion de la ronda

Suite en el clon (commit d5096d84, `CARGO_TARGET_DIR` propio): `cargo test -p tc2 --lib -- git:: toma::` 42 ok; `--test toma` 14 ok; `--test git_ciclo` 2 ok; `--test git_push` 3 ok; `--test git_casos_limite` 7 ok.

Mutantes (en el clon, tests `git::tag`, `git::notas`, `toma::`). Los matan: `-refname` en vez de `-v:refname`, `--no-merged`, `-m tag`, quitar el filtro `es_ancestro`, `--no-merges` en vez de `--first-parent`, `numero` siempre cierto y el respaldo a la rama sin cuerpo. SOBREVIVEN: quitar `mensaje.trim().is_empty()`, quitar el `valido` de `notas_release`, `split_once` en vez de `rsplit_once` (`!` y ` -> `), y quitar el `refs/tags/` que `toma::base_de` repone (tampoco lo mata `--test toma`).

### IMP-1 — `ultimo_tag` devuelve prereleases y tags que no son version

Con el mismo comando que ejecuta `ultimo_tag` (`git for-each-ref --merged main --sort=-v:refname --count=1 --format=%(refname:strip=2) refs/tags/`) sobre un repo con `v1.0.0`, `v1.0.0-rc1`, `nightly`, `latest`, `stable` y `v0.9.0`, devuelve `v1.0.0-rc1` (git ordena `-rc1` por encima de `v1.0.0` salvo `versionsort.suffix`). Si ademas existe un tag `zeta`, devuelve `zeta`. La primitiva es la base de la version que 056b valida como "mayor que el ultimo tag" y de 056c (parche + 1): con un `rc` publicado, `release v1.0.0` se rechazaria por "no mayor" y el hotfix partiria de `v1.0.0-rc1`. El plan movio el comando de `toma::base_de` tal cual, sin filtrar. Arreglo: restringir el patron (`refs/tags/v[0-9]*`) y/o validar con `distribucion::version_valida`, tratar el sufijo de prerelease, y anadir el caso a T1.

### MEN-1 — T1 solo prueba tags `vX.Y.Z` limpios

Laguna de la prueba que deja pasar IMP-1: no hay caso con prerelease ni con tag que no sea version.

### MEN-2 — `tag_anotado` pierde las lineas de notas que empiezan por `#`

`git tag -a -m '#12 arreglo' t` deja el mensaje VACIO, y `-m $'Titulo\n# otro\nTercera'` pierde la segunda linea (reproducido en un repo temporal). Cada nota es el titulo del PR (o el asunto de respaldo), asi que un titulo `#12 ...` o `# ...` desaparece del tag sin error. Arreglo: `--cleanup=verbatim` (o `whitespace`) en `git tag` y una prueba con una linea `#`.

### MEN-3 — Validacion de argumentos repetida y sin test

`valido` de notas.rs:21 no rechaza espacios ni caracteres de control, que `tag.rs:36` si rechaza; la regla vive en dos closures distintas, y `ultimo_tag` no valida `referencia`. No hay inyeccion: `notas_release` rechaza argumentos que empiezan por `-` y los que contienen `..`, y el `--` final impide interpretar rutas; en `ultimo_tag`, un `-x` da `fatal: malformed object name -x`, sin interpretarse como opcion. Pero el rechazo `argumento-invalido` de `notas_release` no tiene ningun test (el mutante que lo quita sobrevive). Arreglo: una validacion compartida y un test con `-x`, `a..b` y vacio.

### MEN-4 — Sin test del mensaje vacio ni de los bordes del parseo

`mensaje.trim().is_empty()` (tag.rs:41) no lo ejercita ningun test. Tampoco hay test de los bordes que pedia la revision: cuerpo multilinea con `#` en el titulo, `\r\n`, merge de GitLab sin cuerpo, ni un caso donde el tag y una rama se llamen igual (lo que protege el `refs/tags/` de `toma::base_de`).

Sin hallazgos en: parseo de GitHub (`Merge pull request #N`, con y sin cuerpo), GitLab (`See merge request g/p!N`) y 0.16 (`merge(tipo): rama -> base`) con las muestras de los tests; filtro de la divergencia 1 (historia del PoC 3); contrato de `tag_anotado` (`sin-cambios` sin reescribir el mensaje, rechazo si el tag esta en otro commit); refactor de `toma::base_de` (resultado equivalente). El merge de las plataformas es siempre `merge_method: merge`, asi que no hay squash que deje las notas sin merges.

## Regla 4D

- Duplicacion: MEN-3 (validacion repetida con reglas distintas; no hay duplicacion real de logica: `mergear` y `rama_con_commit` son ayudantes de test de otro crate de tests y de otro cometido)
- Desviacion: cumple (sin CHANGELOG, sin orden release ni hotfix; adenda de F1-4 declarada)
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- crates/tc2/src/git/puerto.rs, crates/tc2/src/git/prueba.rs y crates/tc2/src/plataforma/github.rs (solo busquedas puntuales): para ver el aislamiento de la config de git y que el metodo de merge es siempre `merge`.

Veredicto propuesto: aprobada-con-correcciones (corregir IMP-1 antes de que 056b/056c consuman `ultimo_tag`; los MENOR a criterio de quien corrija).

## Correcciones y decisiones (orquestador)

- IMP-1: corregido en 3d0f6193: `ultimo_tag` solo cuenta tags de release (`es_tag_de_release`: `v` + X.Y.Z valida sin sufijo); T1 anade `v0.10.1-rc1` y `zeta` en main. Mutantes sin filtro y admitiendo prerelease en rojo.
- MEN-1: corregido en 3d0f6193 con el mismo T1.
- MEN-2: corregido en 3d0f6193: `--cleanup=verbatim`; T5 lleva una linea `#5 export`. Mutante sin verbatim en rojo.
- MEN-3: aceptado: la validacion de `notas_release` es mas laxa pero cierra con `--` y no admite `-` ni `..`; unificar las validaciones de argumentos de git queda como mejora aparte.
- MEN-4: aceptado: bordes del parseo y mensaje vacio sin test; ciclo corto.
