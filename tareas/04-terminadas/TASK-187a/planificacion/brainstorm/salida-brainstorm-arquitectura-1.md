# Brainstorm — TASK-187, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: brainstorm-arquitectura (subagente independiente)

## Enfoque

`crates/tc2/src/migrar/aplicar.rs` orquesta y `migrar/marcador.rs` lleva el marcador, que hace a la vez de diario de deshacer. La vuelta atras es una funcion de (marcador, estado observado) e idempotente: la misma rutina sirve para un fallo en el proceso y para un marcador no reanudable al entrar. Lo generico va al puerto Git (`git/puerto.rs`) y a `git/rama.rs`. `migrar.rs::orden` despacha `--plan <hash>`, que hoy no existe: `leer_opciones` (migrar.rs:510) solo admite `--simular`.

## Piezas y limites

- **`migrar/marcador.rs` (nueva).** Fichero local `.git/taskcodetwo/actualizar/previo.json` (`MARCADOR`, migrar.rs:66).
  - Guarda la rama y el SHA previos, `taskcodetwo/tareas` previo o ausente, si anadio exclude, y el SHA de cada rama creada (para el CAS de `borrar_rama`).
  - Expone `leer`, `escribir` y `clasificar() -> Reanudable | NoReanudable`.
  - `estado_real` (migrar.rs:342) lo lee en vez de mirar solo `exists()`.
- **`migrar/aplicar.rs` (nueva).** Pasos: precondiciones → marcador → `historia::construir`/`fijar` → comprobar HEAD → switch → montar. Cada `Err` va a `vuelta_atras(&Marcador)`. `estado::transaccion` no vale: es de una sola ref, reintenta y hace push.
- **`Plan::hash` (migrar.rs:137).** Se extiende para excluir las acciones de clase `rama-de-estado` y `marcador`; la salida de `--simular` no cambia.
- **`git/puerto.rs`.**
  - `Switch` pasa a `["-q","--no-guess",rama]` (puerto.rs:658).
  - Un `ejecutar_crudo` de solo lectura para `ls-tree -z` que devuelva bytes; con el, `entradas_de_arbol` mira los bytes (R2-1).
  - `mover_rama(RamaPropia, nuevo, viejo)` con CAS, simetrico de `borrar_rama` (puerto.rs:511).
- **`git/rama.rs`.** `quitar_exclusion(linea)`, la inversa de `excluir` (rama.rs:239), ya escrita a mano en `desinstalar/proyecto.rs:156`. Sube tambien `quitar_worktree` (sin `--force`, desinstalar/proyecto.rs:377), para no duplicar.
- **`estado/montaje.rs`.** Un `montar_bajo(git, dir, &Cerrojo)` `pub(crate)`, porque `paso` toma el cerrojo el mismo (montaje.rs:166).

## Orden de construccion

1. **Puerto y lecturas** (unos 45 min; criterios 7, 8, 9, 11 y la mitad de hash del 1): `--no-guess`, `ejecutar_crudo` con R2-1, `Plan::hash` sin el estado real, gitlink en `planificar` y el test MEN-3.
2. **`--plan <hash>` y los rechazos sin escribir** (unos 50 min; criterios 1, 6 y 12): plan-distinto, hueco-bloqueante, precondicion y worktree-enlazado, mas el ADR F1-12 puntos 4 y 8.
3. **El marcador y la escritura en orden hasta `fijar`** (unos 55 min; criterio 10 y parte de los 2 y 3): con la vuelta atras de refs, exclude, cache de subtree y carpeta, y la cache borrada tambien cuando sale bien.
4. **Comprobar HEAD, switch y `montar_bajo`** (unos 55 min; criterios 2, 3 y 4): un resultado que no es exito cuenta como fallo, y la vuelta atras quita el worktree y vuelve a la rama previa.
5. **Reanudacion** (unos 40 min; criterio 5).

Troceo: 187a = paso 1, 187b = paso 2, 187c = pasos 3 y 4, 187d = paso 5.

## Alternativa descartada

- Diario de deshacer en memoria: no sobrevive a que el proceso muera y obliga a escribir dos vueltas atras.
- Reutilizar `estado::transaccion`: es para un commit sobre la rama de estado, con push y reintentos.

## Desacuerdos previstos

- **Riesgos — `taskcodetwo/tareas` «a su SHA previo»:** con `sin_ramas_previas` ese camino no se alcanza. Mi posicion es dejar el campo y `mover_rama` con CAS, o quitarlo del criterio.
- **ID repetido:** hoy sale de `aplanar`, dentro de `construir`. Comprobarlo en `planificar` como `precondicion`.
- **`Plan::hash` filtrando por clase:** deja el plan impreso distinto del plan del que se saca el hash. Lo acepto.

## Suposiciones no verificadas

- Que `Cerrojo` no es reentrante (estado/cerrojo.rs:37).
- Que `planificar` trata un gitlink como blob (git/estado.rs:213, lectura.rs).
- Que la cache esta en `<comun>/subtree-cache`.
- Que basta comparar `--git-dir` con `--git-common-dir` para detectar un worktree enlazado.
- Que `--plan` esta sin implementar (grep sin coincidencias).
