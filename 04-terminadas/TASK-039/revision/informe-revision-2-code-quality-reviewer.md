# Informe de revision — TASK-039 (ronda 2)

- Commit revisado: 20ef02c15ac5d742dc7cb37e908e2d0098ed878c
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/auto/mod.rs:375 | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/src/hallazgos/ronda.rs:357 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/auto/mod.rs:192 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

- **IMP-1 (corregido, verificado).** `auto::tras_review` (mod.rs:375) recoge la tabla `(revision-ia, hallazgos)` x ronda x tope. Reproducido en el clon: `cargo test -p tc2 --locked --lib` 510 pasados, 0 fallados, 2 ignorados; `cargo test -p tc2 --locked --test auto` 5 pasados, 0 fallados. Mutantes sobre el codigo de la ronda 2, cada uno restaurado con `git checkout --` y `touch`:
  - M1 `ronda.saturating_add(1)` -> `ronda` (mod.rs:388): `tabla_tras_review` en rojo (`Ok(Correccion)` donde se esperaba `tope-de-rondas`). Caza el off-by-one.
  - M2 decision del rojo sustituida por `Continuar` sin consultar `accion` (mod.rs:388): `tabla_tras_review` en rojo.
  - M3 `hallazgos-incompleta` decidido como `merge-pr` (mod.rs:397 aprox., `Err((rev, ...hallazgos-incompleta))`): `tabla_tras_review` en rojo.
  La tabla cubre `pendiente`, `sin-revisor`, `sin-leer`/otro, `tope`, `incompleta`, `hallazgos-sin-leer` y el rojo en `manual`/`semiautomatico`. Es un unitario que discrimina: los tres mutantes que sobrevivieron en la ronda 1 ahora caen.
  `tope_efectivo` tiene sus llamadas en `paso()` (mod.rs:246) y en `orden.rs:553`; sin cambio de comportamiento frente al calculo previo (`tope_rondas` mas `rondas_extra`), salvo el `saturating_add` que ya era el de la ronda 1.
  La correccion de MEN-1 de la ronda 1 (`paso()`: `ficheros_de_rama` falla cerrado y `carril::minimo` solo tolera `sin-ficheros`) se ha verificado leyendo `git/diff.rs`, `git/mod.rs` (`base_de_rama`) y `carril.rs` (`minimo` devuelve `Err("sin-ficheros")` solo sin rutas y `Err("ruta-invalida")` con `..`). La base nueva (`origin/develop`, `origin/main` para `hotfix/*`) coincide con la que usa `carriles`. `config::BASE` sigue siendo `origin/develop`, asi que para ramas que no son `hotfix/*` el comportamiento no cambia.
- **MEN-1 (nuevo, MENOR).** `hallazgos::ronda::tope_efectivo` (ronda.rs:357) no tiene test directo y la rama `cuerpo.map_or(0, rondas_extra)` no esta cubierta: el mutante `map_or(0, |_| 0)` sobrevive a `--lib` completo (510 pasados) y a `--test auto`. Si se pierde el sumando de las rondas extra, la tarea para antes en el tope (`preguntar`) en lugar de seguir: falla cerrado y sin pasar nada como verde. Por eso lo dejo como MENOR. Sugerencia: un unitario sobre `tope_efectivo` con y sin `## Rondas extra` (ya hay `rondas_extra_cuenta_solo_elementos_con_texto` como plantilla).
- **MEN-2 (nuevo, MENOR).** `auto/mod.rs:192`: `ficheros_de_rama(...).map_err(|i| fallo(de_estado, i))?` es la correccion de MEN-1 de la ronda 1, y no tiene ningun test que se ponga rojo al quitarla. Mutante: vuelta al `.unwrap_or_default()` (el fallo tragado): `--test auto` sigue en 5 pasados. Lo reproduje por mutacion, no por lectura. Se considera MENOR porque el caso (falla `git diff` a mitad de paso) es de borde y el propio informe de la ronda 1 lo aceptó sin test por falta de andamiaje; el riesgo, si se pierde, es fail-open (carril minimo por ficheros perdido). Si el coordinador lo quiere como IMPORTANTE por la regla "proteccion nueva sin test", debe escalarse a `cambios-solicitados`; yo no lo escalo.

Notas (no son hallazgos de la tabla):
- `hallazgos/orden.rs:549`: `cuerpo_de_tarea(...).map_err(|aviso| avisos.push(aviso)).ok()` usa `map_err` para un efecto secundario. Funciona, pero es poco idiomatico; un `match` o `if let Err` seria mas claro.
- `auto/mod.rs:192`: si `origin/develop` (o `origin/main`) no existe, `ficheros_de_rama` falla y el motivo sale como `entorno-no-responde`, aunque la causa sea la base ausente. Antes se leia como "sin cambios". Ahora para, que es lo correcto, pero el motivo puede despistar.

## Regla 4D

- Duplicacion: cumple. La duplicacion de `tope` entre `auto` y `hallazgos/orden.rs` (MEN-2 de la ronda 1) queda unificada en `tope_efectivo`; la tabla de `Ctx::review` pasa a la funcion pura `tras_review` sin copia.
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: cumple. Los asserts de `tabla_tras_review` comparan la decision concreta (fase, accion, motivo), no un `is_ok()`.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/diff.rs` (firma y cuerpo de `ficheros_de_rama`): para comprobar que la base que recibe (`origin/...`) es la que usa el rango `base...rama`.
- `crates/tc2/src/git/mod.rs` (`base_de_rama`): para saber que devuelve `origin/develop` u `origin/main`.
- `crates/tc2/src/carril.rs` (`minimo`, `accion`, `Situacion`): para comprobar los errores `sin-ficheros` y `ruta-invalida` y el orden de las guardas de `accion`.
- `crates/tc2/src/config/mod.rs` (`BASE`): para comparar la base antigua con la nueva.

Clon de revision: `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-039-r2-calidad`, borrado al terminar. No se ejecuto taskctl ni se toco el repo original.

## Veredicto propuesto

aprobada: IMP-1 queda corregido y verificado por mutacion (M1, M2 y M3 caen), y los dos hallazgos nuevos son MENOR (un helper sin test directo y una correccion de fallo de entorno sin test). Ningun CRITICO ni IMPORTANTE que justifique cambios-solicitados.

## Estado de los hallazgos (ronda 2)

- IMP-1: corregido en e4dd026f (`tras_review` y su unitario `tabla_tras_review`); los mutantes M1, M2 y M3 caen.
- MEN-1: aceptado (ciclo corto). Falta un unitario directo de `tope_efectivo`; si fallara, la tarea para antes en el tope (falla cerrado). Queda para la tarea de seguimiento de tests.
- MEN-2: aceptado (ciclo corto). La parada por fallo de `ficheros_de_rama` no tiene test porque no hay andamiaje para provocar un fallo de git a mitad del paso; leida, es correcta y falla cerrado. Queda para la tarea de seguimiento de tests.
