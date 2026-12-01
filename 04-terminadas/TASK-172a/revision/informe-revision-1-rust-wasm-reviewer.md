# Informe de revision — TASK-172a (ronda 1)

- Commit revisado: 074f8730530895893cf61d1d42011803605a013c
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/guardar.rs:33 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/ciclo/mod.rs:411 | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/tests/ciclo.rs:698 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/tarea/cuerpo.rs:261 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Reproduccion de cada hallazgo:

**IMP-1 — el filtro de secretos deja pasar secretos obvios y lo publicado no se puede borrar (sin force).**
`es_secreto` solo mira el ultimo componente de la ruta y una lista corta. Con una sonda en el clon
(test temporal, ya borrado), `tc2 pausa` con estos ficheros sin seguir los guardo todos en el
commit de trabajo (aparecen en `ls-tree` de la punta): `.envrc`, `.aws/credentials`,
`terraform.tfvars`, `a.tfstate`, `.env/x` (un directorio `.env/`, p. ej. un virtualenv),
`secrets/db.txt`, `service-account.json`, `claves.gpg`, `.htpasswd`, `id_rsa.bak`. Los de la lista
(`.env`, `.env.local`, `credentials.json`, `*.pem`, `*.key`...) si se paran (c13 y las mutaciones
M1-M4 lo confirman). Es el caso que el plan declaro irreversible («sin borrado posible por la
prohibicion de force»). Arreglo: casar tambien por componentes de directorio (`.env`, `.aws`,
`.ssh`, `secrets`) y anadir `.envrc`, `*.tfvars`, `*.tfstate`, `credentials`, `.htpasswd`, `*.gpg`;
y un test que recorra la lista.

**IMP-2 — un push rechazado o denegado sale como `pausa ok` con exit 0, sin diagnostico y sin test.**
Sonda: origin con la rama de la tarea divergida (otro commit raiz) y `tc2 pausa TASK-001` →
`code=0 pausa ok id=TASK-001 ... trabajo=guardado trabajo-commit=3a28da149241 push=rechazada`; la
fila `pausa` se publica con un SHA que origin no tiene y `reanudar` en la misma copia vuelve a dar
`ok ... push=rechazada`. Sin red la misma situacion si da exit 4 (`sinred`, `pendiente=si`), asi
que quien mire el codigo de salida cree que el trabajo esta publicado cuando no lo esta y no se
publicara por reintento (el rechazo es permanente sin force). El plan dijo «el rechazo se informa
como dato que se puede perder»: hoy solo es un `push=` en la linea, sin el diagnostico
`LANZA_ACTUALIZAR_RAMA` que ya da `tc2 push`, y ningun test cubre `rechazada` ni `denegada`
(c15 solo cubre `sinred`). Arreglo minimo: resultado distinto de `ok` (o diagnostico explicito) y
un test.

**IMP-3 — cuatro protecciones del diff siguen en verde al quitarlas (mutacion).** Sobre el clon, con
`cargo test -p tc2 --lib -- ciclo git:: tarea::` y `--test ciclo c6 c9 c10 c12 c13 c14 c15`:
- M6 (quitar el origen de un renombrado en `guardar_todo`, ciclo/guardar.rs:113): 74 lib + 7 int
  en verde. Sin el origen, un `git mv` deja la baja en el indice y el commit publica la rama con
  el fichero viejo y el nuevo; ningun test renombra ni borra un fichero.
- M8 (quitar `rama-local-atrasada`, ciclo/mod.rs `commit_disponible`): todo en verde; reanudar
  seguiria sobre una rama local que no tiene el trabajo de la pausa.
- M15 (quitar `revision=desfasada`/`revisado=`, la decision de la persona de avisar del SHA
  revisado): todo en verde; ningun test pausa una tarea en `en-revision`.
- M16 (quitar la pausa en seco previa, que evita commit y push de quien no es el dueno): todo en
  verde; sin ella, `guardar_trabajo` se ejecutaria antes de que la transaccion rechazara con
  `de-otra-persona`.
Los otros mutantes (M1-M5, M7, M9-M14) fallan al menos un test. Hay que anadir un test por cada
uno de estos cuatro (en `tests/ciclo.rs`, con el estilo de c12-c15).

**MEN-1 — `Cuerpo::retomada` no valida el SHA.** La anotacion exige `es_sha`, pero la lectura de
`## Retomada` acepta cualquier texto (`c.trim()`); un `- commit: develop` editado a mano pasa
`commit_disponible` (`develop` es ancestro de la rama) y reanudar no falla cerrado. Solo por
edicion manual; validar con `git::es_sha` al leer.

No hallazgos de severidad por: tope de tamano solo por fichero (sin tope total) y limite de linea
de comandos de Windows: con ~650 rutas cambiadas `git add -- <rutas>` no se puede lanzar
(`CreateProcess` da error 206, comprobado con un repo temporal de 1000 ficheros). Falla cerrado,
sin perdida; se deja constancia, no se pide cambio.

## Alcance

Los 11 ficheros `.rs` del dominio de la peticion (git/guardar.rs, git/mod.rs, git/remoto.rs,
ciclo/mod.rs, ciclo/operacion.rs, tarea/cuerpo.rs, tarea/mod.rs, i18n/catalogo/ciclo.rs,
i18n/catalogo/git.rs, tests/ciclo.rs, tests/progreso.rs). Sin `#[wasm_bindgen]`, sin `unsafe`, sin
Cargo.toml ni Cargo.lock en el diff: no hay limite JS-WASM que revisar.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-172a-r1`, rama
  `feature/task-172-f3-14-parar-una-tarea-guardando-todos-su`, con `CARGO_TARGET_DIR` propio.
- `cargo test -p tc2 --lib -- ciclo git progreso tarea`: 131 passed, 0 failed.
- `cargo test -p tc2 --test ciclo --test progreso`: 19 + 13 passed, 0 failed.
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio.
- Mutacion (17 mutantes, sobre rutas absolutas del clon, cada uno revertido): muertos M1, M2, M3,
  M4, M5, M7, M9, M10, M11, M12, M13, M14; vivos M6, M8, M15, M16 (IMP-3) y M17 (`leer_fresco` por
  `leer` en `reanudar`, sin test; solo cambia la frescura de lo leido sin red, no se pide).
- Sondas (test temporal en el clon y repo temporal, ya borrados): falsos negativos del filtro y
  push rechazado (IMP-1, IMP-2), limite de la linea de comandos.
- Carpetas temporales borradas al terminar (clon, target, repo de la sonda).

## Revisado sin hallazgos

- Nunca hay `add -A`: `guardar_todo` enumera rutas de `status --porcelain -z
  --untracked-files=all` y usa `guardar_paso` (`commit --only`); un `.env` ignorado no entra
  (c13) y el `local.log` ignorado tampoco (c12).
- Estado roto (merge, cherry-pick, revert, rebase), HEAD suelto y rama protegida: fallan cerrado
  sin commit, push ni fila (c13, M3, M4); `develop` nunca se toca ni hay force (`push` sin force,
  `rama_de_tarea`).
- Orden commit → push → fila: respetado; el rechazo de `guardar_todo` corta antes de escribir
  (M10).
- `reanudar` falla cerrado sin el SHA en local ni en origin (`commit-no-publicado`, c14, M7).
- Compatibilidad de la anotacion: la forma antigua se sigue leyendo, la nueva va y vuelve, y un
  commit que no es SHA, una nota con control o campos de mas es ilegible (M11, M12; unitarios).
- `## Retomada`: va antes de `## Transiciones`, se reescribe en su sitio, se quita con una
  retomada vacia y la pausa repetida solo la reescribe (M13, M14).
- Sin `unwrap`/`panic` nuevos fuera de tests; los errores se propagan con `Result<_, Informe>`.

## Regla 4D

- Duplicacion: cumple. Los candidatos `guardar_todo` ~ `diff_tarea`/`actualizar_principal`/`quitar_worktree` son el patron `x_paso(..).unwrap_or_else(|i| i)` ya usado por `guardar` y `push`, sin incoherencia nombrable; el bucle de origen de renombrado repite en 4 lineas la condicion de `entradas_con_origen` con la misma regla (`R`), sin divergencia; `Lanzada::reescribir` no duplica `cambio_de_fase` (esa no se llama sin fila).
- Desviacion: cumple (no se toca ninguna firma publica ajena a la tarea; `pausa_en` gana un parametro con todos sus llamadores actualizados).
- Diluvio: cumple (`Trabajo` y `Retomada` son estructuras de datos de uso real, sin trait ni capa extra).
- Disfraz: cumple en el codigo; IMP-3 senala tests que no ejercen cuatro protecciones, no tests que descarten resultados.

## Lecturas fuera del contexto permitido

- crates/tc2/src/git/mod.rs (`commit_de`, `es_ancestro`, `es_sha`), git/rama.rs (`partes_de_rama`) y tarea/modelo.rs (`titulo_valido`): para comprobar que un SHA o nota de `tarea.md` no se pasa como opcion a git y que `commit_de` usa `--end-of-options` (limpio).
- crates/tc2/tests/ciclo.rs completo y tests/comun (fixture): para leer c12-c15 y escribir las sondas.
