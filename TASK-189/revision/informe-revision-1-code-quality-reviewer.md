# Informe de revision — TASK-189 (ronda 1)

- Commit revisado: a097daa1042717122c6d09909cad0ba302b8a61b
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:362 (publicar/intento_push) | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:527 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/git/puerto.rs:905 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/tests/git_push.rs:226 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Alcance: pase generico completo sobre el diff de codigo (guardar.rs, puerto.rs, remoto.rs,
git_push.rs) y la adenda. Los dos criterios de tarea.md se cumplen tal como estan escritos
(decision en plan y adenda; hooks solo en commit/push; pre-push "equivalente" a LFS probado con
un script; seguridad.rs no se ha vuelto a correr, ver abajo).

## Reproduccion

Clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-189-rev-cal`. Linea base:
`cargo test -p tc2 --locked --test git_push` 4 de 4 en verde; `--lib git::puerto` 10 de 10 en
verde. No he corrido `tests/seguridad.rs` (fuera del alcance pedido); la autorrevision lo
afirma sin que yo lo haya verificado.

### IMP-1 — un hook que falla en el push se informa como `sinred` y se reintenta

La adenda dice "Un hook que falla hace fallar `guardar` o el push, como en el git de la
persona". Falla, pero con el diagnostico equivocado. Un `pre-push` que sale con 1 (lint, o
`git lfs` sin poder subir objetos, el caso que motiva la tarea) no deja linea porcelana y su
stderr no casa con ninguna marca de `clasificar_fallo_remoto`, que cae en `SinRed`; `publicar`
lo toma por fallo transitorio y reintenta. Prueba (test temporal en el clon, `pre-push` con
`echo 'lint roto' >&2; exit 1`, esperas de 1 ms):

```
GUARDAR => Error | guardar error git=commit        (pre-commit roto: correcto)
PUSH => Sinred | push sinred rama=feature/task-008-lfs intentos=3
```

Consecuencias reales: el resultado dice `sinred` (la persona busca un fallo de red que no
existe), el hook (y la subida LFS) se ejecuta 3 veces, y en produccion con `ESPERAS_PUSH`
(1 s + 2 s) se duplica el coste. En `pausa`/`reanudar` el `push` queda marcado como fallo de
red. Arreglo sugerido: distinguir el rechazo por hook (`pre-push hook declined`/`hook`
en stderr, o salida != 0 sin marca de transporte tras el hook) como `Fallo(.., Some("hook-rechaza"))`
sin reintento, y un test con un `pre-push` que falla.

### IMP-2 — el guardia de `actualizar-rama` no tiene ningun test que se ponga rojo

La adenda afirma que la publicacion de `actualizar-rama` corre hooks. Mutacion: borrar la
linea `let _hooks = git.hooks_de_la_persona();` de `actualizar` (remoto.rs:527) deja en verde
`git_push` (4/4) y `git::puerto` (10/10). Es una proteccion nueva sin red de regresion; el
guardia de `push_paso` y los de `guardar` si estan cubiertos (lo declara la autorrevision y el
test de integracion los ejerce). Falta un test de `actualizar_rama` con un `pre-push` que deje
testigo (o, al menos, bajar la afirmacion de la adenda a lo probado).

### MEN-1 — el test unitario no cubre `Tag` (ni `Worktree`, `Merge`, `Pull`)

El test unitario comprueba como negativos solo `Fetch`, `Add` y `UpdateRef`. Mutacion: anadir
`| Subcomando::Tag` a la condicion de `comando` (puerto.rs:635) deja los 10 tests de
`git::puerto` y los 4 de `git_push` en verde. Con `| Subcomando::Fetch | Subcomando::Tag` si
se pone rojo el unitario (por Fetch). La adenda y el plan dicen expresamente "los tags no", y
tag.rs usa `publicar` con el pre-push posible. Basta anadir `Tag`, `Merge` y `Pull` a la lista
negativa (un bucle sobre todos los subcomandos distintos de Commit/Push seria mas robusto).
`Worktree` si lo cubre el `post-checkout` del test de integracion.

### MEN-2 — aserciones sueltas en el test de integracion

`git::guardar(&g, &wt, "feat(TASK-008): b", ...)` (linea ~226) no comprueba su resultado; si
fallara, el `assert_eq!` final lo achacaria al hook del agente. Tampoco hay caso de hook que
falla (ver IMP-1).

## Veracidad de la adenda

Comprobado en el codigo: `guardar` y `guardar_todo` (usado por `pausa`, ciclo/mod.rs:588) bajo
guardia; `push` de `pausa` (595) y `reanudar` (838) via `push_paso`; `actualizar-rama` publica
bajo guardia; `review` (revision/mod.rs:152) y `lote` (lote/mod.rs:859) empujan con
`Git::derivado` y por tanto nunca con hooks (el test de integracion lo ejerce para `review`;
`lote` usa `publicar` con el mismo puerto derivado, por construccion). `merge` dentro de
`actualizar-rama` y los `tag` siguen sin hooks, coherente con "el resto". La unica frase que no
es exacta en la practica es "Un hook que falla hace fallar ... el push" (ver IMP-1: falla, pero
como `sinred`).

## Regla 4D

- Duplicacion: cumple. El guardia `hooks_de_la_persona` es la unica decision nueva; el helper
  `Git::comando` ya decidia el `-c` y se le anade una condicion. Los candidatos del informe
  (`drop` y `HooksDeLaPersona` ~ `hooks_de_la_persona`) son ruido: tipo y metodo de un mismo
  guardia.
- Desviacion: cumple. Cambios acotados a la tarea.
- Diluvio: cumple. Un `Cell<bool>`, un `bool` y un guardia RAII de 3 lineas.
- Disfraz: MEN-1 e IMP-2 (el test de integracion y el unitario discriminan Commit/Push/Fetch,
  derivado, guardar y push; no discriminan Tag ni el guardia de actualizar-rama).

## Lecturas fuera del contexto permitido

- crates/tc2/src/git/remoto.rs, ciclo/mod.rs, revision/mod.rs, lote/mod.rs (solo las llamadas a
  `push`/`publicar`/`derivado`): necesario para comprobar la veracidad de la adenda y la
  clasificacion del fallo del push.
