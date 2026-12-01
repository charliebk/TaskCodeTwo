## Enfoque

Se amplia `tc2 pausa` (TASK-034), sin orden nueva. `pausa` guarda primero todos los cambios del worktree de la tarea con `git::guardar` (lista explicita sacada de `status`) y hace `push` de la rama; despues la misma transaccion de `Pausar` escribe la fila `pausa` y la nota de retomada. `tc2 reanudar` hace lo inverso: recupera rama y worktree con `git::reanudar`, reintenta el push pendiente y muestra nota, fase y coste. El coste queda fuera de los 60 min: tc2 no tiene ninguna orden que escriba `## Coste`.

## Piezas y limites

- `git/guardar.rs`: **se extiende** con `guardar_todo(git, dir, mensaje) -> Informe`: rutas de `entradas_status` → `guardar_paso`; sin segundo guardado y cumpliendo RF-23 (nunca `add -A`, siempre lista explicita).
- `git/remoto.rs::push`: **se reutiliza tal cual**: publica solo la rama de la tarea, sin force, y rechaza `develop`/`main` (`rama_de_tarea`/`es_protegida`). Con `Resultado::Sinred` el commit queda en local y la linea lo dice.
- `ciclo/operacion.rs::Pausar`: **se extiende** con `nota: Option<String>`; `aplicar` escribe fila y nota en el mismo `tarea.md` y commit de estado (ADR F1-2). Anotacion `pausa|TASK|id|login|<instante>[|<nota>]`; `desde_anotacion` sigue leyendo la forma antigua.
- `ciclo/mod.rs::pausa_en`: **se extiende**: coloca el worktree como `con_worktree` (`principal/.taskcodetwo/worktrees/<ID>`), `guardar_todo`, `push`, y la transaccion solo si el commit local salio bien (nunca una fila `pausa` con el trabajo sin guardar). En `reanudar`: transaccion, `git::reanudar` si falta worktree o rama, `push` si la rama local va por delante, nota y fase en la linea.
- Progreso y status line: **sin cambios**. `de_una_tarea` (`lib.rs:483`) ya refresca tras `pausa`, `calculo.rs:91` pone `pausada: c.en_pausa()` y `linea.rs:104` pinta «pausada en <fase>». La fase no se guarda: la pausa no cambia `estado` (D1 de TASK-034) y `auto/fase.rs:86` ya se para con `en_pausa`.
- `## Coste`: **pieza nueva, a otra tarea**. tc2 lo lee (`estimacion/real.rs:142`) pero nadie lo escribe; las filas de la 0.16 las calcula `taskctl` desde la transcripcion (`fuente sesion:<id>`). El ADR F1-17 punto 9 exige que anadir una fila sea una operacion de la transaccion.

## Orden de construccion

1. `guardar_todo` con su caso en `tests/` sobre repo temporal con origin bare (como `crates/tc2/tests/ciclo.rs`).
2. `Pausar` con `nota` y anotacion compatible hacia atras; seccion de la nota en `tarea.md`.
3. `pausa_en`: guardar, push y transaccion, con `sinred` en la linea; `--nota "<texto>"` en `orden_pausa`.
4. `reanudar`: `git::reanudar`, reintento del push, nota y fase en la salida (cierra C1, C3, C4 y la nota de C2).
5. Tarea aparte (TASK-172b): operacion `RegistrarCoste` en la transaccion y su fuente (tc2 no lee transcripciones; valorar TASK-059 F8-2); `pausa --coste` la compone cuando exista.

## Alternativa descartada

- Orden nueva `tc2 parar` que envuelva `pausa`: dos formas de pausar con uso, i18n y catalogo duplicados (Duplicacion) y el `pausa` antiguo seguiria perdiendo trabajo.
- `stash` o ref privada `refs/tc2/wip/<ID>`: no se ve en la rama y `git::reanudar`/`start` no lo recuperan; el criterio pide un commit en la rama.

## Desacuerdos previstos

- Con riesgos, guardar los untracked frente a RF-23: la lista sale de `status --untracked-files=all` sin ignorados y pasa por `guardar` (sigue siendo explicita); excluir rutas filtrando la lista, no con otro camino de commit.
- Coste dentro de TASK-172: no cabe en 60 min (escritor de `## Coste` y fuente que tc2 no tiene); trocear en 172a (worktree, push, nota, reanudar) y 172b (coste).
- «Se publica en la siguiente orden con red»: el reintento del push lo hacen `pausa` (repetida) y `reanudar`, no cualquier orden (revisar todas las ramas por delante cuesta O(ramas)); las pendientes de estado ya las publica cualquier transaccion (ADR F1-2 punto 5).

## Suposiciones no verificadas

- Que `Cuerpo` admita reescribir una seccion suelta (`## Retomada`) dentro de `cambio_de_fase` (`tarea/cuerpo.rs`, `estado::cambio_de_fase`).
- Que `AnotacionConDueno` deje en `resto` todo lo que hay tras el cuarto `|`, incluidos los `|` de la nota.
- Que `push` devuelva `Resultado::Sinred` en todos los caminos de `publicar` (`remoto.rs:340-380`).
- Relevo: este repo trabaja con taskctl 0.16; la orden solo existe en tc2 y se prueba con repos temporales.
- Como calcula `taskctl registrar-coste` sus columnas desde la transcripcion (para dimensionar la 172b).
