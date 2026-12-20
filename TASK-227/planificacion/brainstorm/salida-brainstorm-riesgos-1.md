# Brainstorm de riesgos — TASK-227 (ronda 1)

Parte b de la TASK-065 (F9-3): aplicar y deshacer la cadena 2.x. El plan original no cubría «corte a mitad de la cadena, fallo de un paso tras aplicar el anterior, concurrencia»; esta es la parte que escribe, así que aquí están. Supongo el enfoque que el plan original y la TASK-226 dejan: la cadena convierte la config en memoria y la parte b la escribe en un commit de código (la config vive en la rama de código: `config/mod.rs:39, 581`; la migración 0.16 la escribe en `actualizar/formato-2`, `historia.rs:309-320`). Verificado contra `develop` (dfa8b4df).

## Modos de fallo, ordenados por gravedad

1. **Un `--plan` de cadena dispara la vuelta atrás de la migración 0.16 (grave, destructivo).** Hoy `--plan` pasa siempre por `preparar_aplicacion` (`migrar.rs:1088, 1195-1215`), que lee `actualizar/previo.json` y, si `aplicar::clasificar` lo da por `NoReanudable`, ejecuta `aplicar::deshacer_no_reanudable` (l. 1204-1206) **antes de planificar**. Un proyecto que migró de la 0.16, siguió trabajando y conserva un marcador viejo, al pedir la cadena 2→3, vería cómo `tc2` intenta deshacer su migración de hace meses. Contención: decidir si el plan es de cadena (por `formato_de` de `HEAD`) **antes** de clasificar el marcador y, si es de cadena y hay marcador, `rechazada motivo=migracion-pendiente` sin tocar nada.
2. **`--deshacer` borra trabajo o «deshace» algo ya mergeado.** Si la persona comitea encima de `actualizar/cadena` y luego pide `--deshacer`, borrar la rama pierde sus commits. Si la rama ya se mergeó en `develop`, borrarla no devuelve `develop` a `formato: 2` pero la salida diría `deshecha`. Contención: `Git::borrar_rama` ya exige el SHA viejo (`git/puerto.rs:598-620`); además, la punta tiene que ser el commit de la cadena (trailers y padre == `Actualizado-desde`), y si es antecesora de la rama previa o de `origin/develop` (`config::BASE`; `git merge-base --is-ancestor`, `Subcomando::MergeBase`), `rechazada motivo=cadena-mergeada` con el arreglo «revierte el merge con un PR».
3. **Borrar una rama que otro worktree tiene sacada.** `borrar_rama` es `update-ref -d` (`git/puerto.rs:617-619`), que no mira worktrees: si `actualizar/cadena` está sacada en un worktree de tarea (`.taskcode/worktrees/TASK-NNN`), su `HEAD` queda apuntando a una rama que no existe. Contención: antes de borrar, comprobar con la lista de worktrees (`git/worktree.rs`) que ninguno salvo el principal la tiene; si no, `rechazada motivo=rama-en-uso`.
4. **Corte entre crear la rama y cambiar a ella.** Orden de escritura: objeto commit (`construir_commit_de_entradas`, no mueve refs: `git/estado.rs:500-505`) → `git branch actualizar/cadena` → `git switch`. Si el proceso muere tras `git branch`, queda la rama y `HEAD` sigue en `develop` con `formato: 2`. Un nuevo `--simular` da el mismo plan, y `--plan` encontraría la rama. Contención: con la rama ya presente, `rechazada motivo=rama-cadena-previa` con el arreglo `tc2 actualizar --deshacer`, y que `--deshacer` funcione también con `HEAD` fuera de la rama (solo la borra). No propongo adoptarla automáticamente: comprobar que «cuadra» (padre, trailer, config) es más código y otro estado que probar, para un corte que deja todo recuperable con una orden.
5. **Fallo del `git switch` tras crear la rama.** Un fichero de `.taskcode/` bloqueado o sin permiso (en Windows, un editor con la config abierta; la prueba `solo_lectura`, `tests/actualizar_proyecto.rs:1709-1715`, ya fuerza fallos así), o un `index.lock` de otro `git`. Contención: vuelta atrás inmediata, `borrar_rama(Cadena, commit)` y salida con `vuelta-atras=hecha`; si el borrado también falla, `vuelta-atras=parada` con lo que hay que hacer a mano (patrón `aplicar::a_mano`, `aplicar.rs:475-480`). `git switch` comprueba antes de escribir si sobrescribiría cambios locales y en ese caso no toca nada.
6. **Fallo de un paso tras aplicar el anterior.** Con la cadena compuesta en memoria (TASK-226) no existe «paso aplicado en disco»: el plan solo sale si la cadena entera llega a `actual`, y la aplicación escribe un único commit con el resultado final. Un 2→3→4 con el 3→4 roto da `paso-fallido` en `--simular` y nunca un repo en `formato: 3`. Es lo que pidió Carlos: todo o nada.

## Estados intermedios y fallos parciales

| Momento del corte | Qué queda | Cómo se sale |
|---|---|---|
| Antes de `git branch` | Un objeto commit sin referencia | Nada; `git gc` lo recoge |
| Tras `git branch`, antes de `git switch` | Rama `actualizar/cadena`, `HEAD` en la rama previa con `formato: 2` | `--plan` dice `rama-cadena-previa`; `--deshacer` la borra |
| Tras `git switch` | Aplicación completa | `--simular` dice `sin-cambios formato=3` |

Concurrencia:
- Dos `tc2 actualizar --plan` a la vez: el cerrojo del clon sin espera (`abrir_clon`, `migrar.rs:1230-1236`) deja pasar a uno; el otro sale `rechazada motivo=cerrojo`. `--deshacer` toma el mismo cerrojo.
- Un `git` de la persona en paralelo: `git branch` sin `-f` falla si la rama aparece entre la comprobación y la creación; `git switch` falla si alguien deja el árbol sucio después de planificar (y la precondición `arbol-sucio` está dentro del hash: un `--plan` con el árbol ya sucio da `plan-distinto`, `migrar.rs:1290`).
- `tareas/` (worktree de la rama de estado) no se toca: la cadena no escribe en la rama de estado y el `.gitignore` de la base viaja entero.
- Los `git` de `tc2` no ejecutan hooks (`tests/actualizar_proyecto.rs:1716-1719`): un `post-checkout` de la persona no corre en el `switch`.

## Compatibilidad hacia atrás

- La migración 0.16→2.0 no cambia: con `FORMATO_ACTUAL = 2` y la tabla real vacía el camino de cadena es inalcanzable en producción, y `aplicar::validar` solo relaja la exigencia de `config_2` para planes con `cadena`. Las pruebas de `tests/actualizar_proyecto.rs` (marcador, reanudación, deshacer de la migración, l. 1621-2473) tienen que seguir en verde sin tocarlas.
- El `Marcador` versión 1 (`marcador.rs:18-40`) no se toca ni se reutiliza: un marcador de cadena con el mismo fichero lo leería `aplicar::clasificar` como una migración 0.16 a medias.
- `--deshacer` de la migración: si hay marcador de la 0.16, va por `deshacer::orden` como hoy aunque exista `actualizar/cadena`.
- Fines de línea: el commit lleva el texto que produce la cadena; con `core.autocrlf` el `switch` lo saca convertido, igual que cualquier otro fichero. El «byte a byte» del deshacer es sobre el árbol de trabajo antes y después, con la misma conversión.

## Vuelta atrás

- Antes del merge: `tc2 actualizar --deshacer` vuelve a `Rama-previa` y borra `actualizar/cadena` (con el SHA viejo). Config y tareas quedan como antes; la rama de estado no se tocó nunca.
- Después del merge: no lo cubre esta parte. `--deshacer` lo dice (`cadena-mergeada`) y la vuelta atrás es un PR de revert. Lo que queda inservible si se revierte el código de la TASK-227: una rama `actualizar/cadena` local, que se borra con `git branch -D`.

## El riesgo que más me preocupa

El 1: **que pedir la cadena en un proyecto con un marcador viejo de la migración 0.16 lance `deshacer_no_reanudable` antes de mirar qué plan es.** Es el único fallo de esta parte que destruye trabajo ajeno a la cadena, y viene de un orden de llamadas que hoy es correcto para la 0.16 y deja de serlo en cuanto `--plan` sirve para dos cosas. Necesita una prueba propia: marcador viejo más proyecto en formato 2 con la cadena sintética, y comprobar que no se toca ninguna ref.
