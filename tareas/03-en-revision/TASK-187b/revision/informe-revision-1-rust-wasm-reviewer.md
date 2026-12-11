# Informe de revision — TASK-187b (ronda 1)

- Commit revisado: 505cdc017203e5d78118c6b213527a1ec6d16695
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar.rs:717 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/migrar.rs:610 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Ni CRITICO ni IMPORTANTE: los tres criterios de `tarea.md` se cumplen con evidencia (ver Reproduccion).

### MEN-1 — la rama `ya_migrado` de `orden_plan` no tiene test y no mira el hash

`orden_plan` (migrar.rs:717) devuelve `sin-cambios formato=2` en cuanto `plan.ya_migrado`, antes de
`aplicar::validar`: un `--plan <cualquier hash valido>` sobre un proyecto ya en formato 2 sale 0 aunque el
hash no sea el recalculado (el criterio 1 dice `plan-distinto` si el hash no es el recalculado; en un
proyecto migrado el "recalculado" es el de un plan vacio). Puede ser lo deseado (idempotencia; el
comentario lo dice: "Ya en formato 2 no hay nada que aplicar"), pero ningun test llama a `--plan` sobre
un repo con `formato: 2` (`grep '"--plan"'` en `actualizar_proyecto.rs`: solo 3 usos, todos sobre repos de
la 0.16). Reproducible: la rama se puede borrar entera sin que ningun test cambie de color (los tests de
`--plan` usan `repo_adopcion`, que no esta migrado). Arreglo: un test con `.taskcode/config.yml` =
`formato: 2` y `--plan <hash>` que fije el comportamiento elegido (sin-cambios, o `plan-distinto` si se
prefiere que el hash mande).

### MEN-2 — `es_hash` no tiene test con 64 caracteres no hexadecimales

Mutante `h.len() == 64 && h.bytes().all(is_ascii_hexdigit)` -> `h.len() == 64`: ver tabla de mutantes en
Reproduccion. El test `plan_distinto_y_plan_valido_sin_escribir` solo prueba un hash de 63 hex y `"x"`
(ambos fallan por longitud), asi que la mitad hexadecimal de la comprobacion no tiene red. Arreglo: anadir
`"z".repeat(64)` a la lista de hashes malos del test.

## Regla 4D

- Duplicacion: cumple. `sueltos_en_tareas` parsea `status --porcelain -z` a mano pese a existir
  `git::registros_status`, pero el parseo propio solo necesita `??`/`!!` y es correcto con rutas que
  empiezan siempre por `tareas/` (no puede confundirse con el campo de origen de un renombrado); `Modo`,
  `orden_plan`, `validar`, `causas` y `plan` de los candidatos son homonimos de otros modulos sin relacion.
  `con_acciones` extrae la salida comun de `--simular` y `--plan` en vez de copiarla.
- Desviacion: cumple. Sin cambios de firma publica ni `#[wasm_bindgen]`; la orden nueva y los motivos estan
  en `USO_ACTUALIZAR`, `QUE_ACTUALIZAR`, docs/referencia{,.en}.md y el ADR F1-12 (puntos 1, 4 y 8).
- Diluvio: cumple. Un modulo de ~50 lineas de codigo (`validar` + `causas`) y una enum de dos variantes.
- Disfraz: cumple. `--plan` valido sale `rechazada motivo=sin-aplicar` (3), no un `Ok` falso: declarado y
  aprobado por Carlos; no hay test que descarte el resultado.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/mod.rs` (`misma_ruta`, `normalizar`, `worktrees`): para juzgar `es_worktree_enlazado`
  en Windows. `misma_ruta` canonicaliza (resuelve 8.3 y `C:/` vs `C:\`) y cae a comparacion normalizada
  en minusculas si no existe alguna; correcto para `--git-dir` vs `--git-common-dir`, que existen siempre.
- `git::registros_status` (mismo fichero, para la pista de duplicacion) y la cabecera de `Plan::hash`
  en `migrar.rs` (para el orden plan-distinto > precondicion > hueco).
- `docs/adr/F1-12-actualizacion-entre-versiones.md`, `docs/referencia.md`: solo el diff, para el criterio 3.

## Alcance

Ficheros del dominio: `git/estado.rs`, `i18n/catalogo/{actualizar,git}.rs`, `migrar.rs`,
`migrar/aplicar.rs`, `tests/actualizar_proyecto.rs`. Sin `#[wasm_bindgen]` ni cambios de tipos que crucen
JS-WASM; sin `Cargo.toml`/`Cargo.lock` en el diff. No hay `unsafe` ni `unwrap` en codigo de produccion
nuevo (el `unwrap` de `aplicar.rs` esta bajo `#[cfg(test)]` con `allow` explicito). Nota de entorno:
`--path-format=absolute` ya lo usaba `dir_comun` (git >= 2.31), `es_worktree_enlazado` hereda esa
condicion.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-187b-r1-rust`, rama
  `feature/task-187-transaccion-vuelta-atras-y-reanudacion-d` (HEAD 5d1ca89f, codigo = 505cdc01); git 2.56.0
  (Windows); `develop` creado en el clon desde `origin/develop` para el diff.
- `cargo test -p tc2 --lib -- migrar git::` -> `57 passed; 0 failed`.
- `cargo test -p tc2 --test actualizar_proyecto` -> `14 passed` (incluidos los 5 nuevos: plan distinto/valido,
  6 precondiciones, hueco bloqueante, worktree enlazado, y el `--simular` actualizado con `id-repetido`).
- `cargo fmt --check` -> limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings` -> sin avisos.
- Parseo de `status --porcelain -z` (`sueltos_en_tareas`): test temporal en el clon (descartado) con
  fichero versionado `tareas/.../!! viejo.md` renombrado con `git mv` a `nuevo ñ.md` (entrada `R` con
  campo de origen), mas `otro ñ 'q'.md` y `!! suelto.md` sin versionar: `--simular` dio
  `precondiciones=1` solo con el renombrado (el origen del renombrado NO se cuenta como suelto) y
  `precondiciones=3` con los dos no versionados, cada uno nombrado y con escape `%20`
  (`ruta=tareas/04-terminadas/TASK-001/!!%20suelto.md ... motivo=no-versionado`). En Windows no se pueden
  crear nombres con `"`, `?` o salto de linea; con `-z` esos no necesitan comillas, asi que no hay riesgo
  de quoting de git. Los registros sueltos empiezan siempre por `tareas/` (pathspec), por lo que un origen
  de renombrado nunca puede empezar por `?? ` o `!! `.
- `es_worktree_enlazado` en Windows: el test `worktree_enlazado_rechaza_antes_de_planificar` (worktree real
  creado con `git worktree add`) pasa; con el mutante `Ok(!misma_ruta)` -> `Ok(misma_ruta)` fallan 4 tests
  (worktree, plan valido, hueco, precondiciones): hay red en ambos sentidos. En el repo principal y en
  subcarpetas, `--git-dir` y `--git-common-dir` coinciden (comprobado por los tests que corren en el
  principal).
- `--plan` no escribe nada: `plan_sin_escribir` compara una instantanea de todo el repo (incluido `.git`),
  `for-each-ref` y la ausencia de `.git/taskcodetwo/actualizar/previo.json` antes y despues en cada caso
  (valido, plan-distinto, 6 precondiciones, hueco, worktree). `git status` ya va con `GIT_OPTIONAL_LOCKS=0`.
- Orden plan-distinto > precondicion > hueco: `aplicar::tests::orden_de_los_rechazos` (hash malo con
  precondicion y hueco a la vez -> `plan-distinto` sin causas; hash bueno -> `precondicion`; sin
  precondicion -> `hueco-bloqueante`; sin nada -> `Ok`).
- Mutantes (cada uno restaurado con `git checkout` en el clon; rojo = algun test falla):

| Mutante | Resultado |
|---|---|
| `Ok(!misma_ruta)` -> `Ok(misma_ruta)` (estado.rs) | rojo (4 tests de integracion) |
| quitar `--ignored=matching` de `sueltos_en_tareas` | rojo (`precondiciones_bloquean_y_se_nombran`) |
| `precondiciones > 0` -> `> 99` (aplicar.rs) | rojo (unitario + integracion) |
| `huecos > 0` -> `> 99` (aplicar.rs) | rojo (unitario + `hueco_bloqueante_rechaza`) |
| `es_hash` sin comprobar la longitud | rojo (`plan_distinto_y_plan_valido_sin_escribir`) |
| `es_hash` sin comprobar hexadecimal | VERDE (14 passed): sobrevive, ver MEN-2 (los hashes malos del test fallan por longitud) |
| `--plan` aceptado junto a `--simular` (`o.modo.is_none()` -> `true`) | rojo (`plan_distinto_y_plan_valido_sin_escribir`) |

  Un mutante extra de "plan nunca se ejecuta" resulto equivalente por error mio (el patron `false` casa
  siempre) y se descarta. Todos los ficheros del clon quedaron restaurados con `git checkout`.

## Revisado sin hallazgos

- Criterio 1: `--plan` con hash distinto -> `rechazada motivo=plan-distinto plan=<recalculado> esperado=<h>`
  (3); precondiciones nombradas una a una (tarea-a-medias, arbol-sucio, id-repetido, ignorado,
  no-versionado, head-desacoplado) con `motivo=precondicion`; hueco bloqueante con
  `motivo=hueco-bloqueante huecos-bloqueantes=3`; sin refs nuevas ni marcador.
- Criterio 2: worktree enlazado rechaza antes de planificar (aunque el hash sea el del principal), y
  `--simular` sigue valiendo ahi.
- Criterio 3: el diff del ADR F1-12 anota el marcador rico en el punto 4 y `rechazada`/`hueco-bloqueante`
  en el 8.
- Parseo de argumentos: `--plan` sin valor, con valor que no es hash, repetido o junto a `--simular` es
  `uso` (2); `--inventario` y `--config` se aceptan en cualquier orden con `--plan`.
- Orden de `orden`: la comprobacion del worktree va despues de leer opciones y antes de leer inventario
  y planificar, como pide MEN-4 de F9-1.
- Doble recuento: un fichero sin versionar cuenta en `arbol-sucio` y tambien como `no-versionado`
  (`precondiciones=N` lo suma dos veces); es coherente con el plan aprobado (nombrar cada fichero) y no
  cambia ningun codigo de salida, por eso no se reporta.
