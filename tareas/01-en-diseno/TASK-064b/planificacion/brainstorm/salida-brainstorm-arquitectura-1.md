# Brainstorm — TASK-064b, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a887de95bcae55ffc

## Enfoque

- `migrar/historia.rs` hace los commits de la rama de estado con plumbing: `subtree split`, y encima el aplanado y el formato 2 con `commit-tree` sobre un indice temporal.
- `migrar/aplicar.rs` es la transaccion local: marcador, ramas, `switch` y montaje. Su vuelta atras funciona como un diario inverso de los pasos hechos.
- `migrar.rs` gana `--plan <hash>` y el despacho.
- El puerto se amplia solo en formas cerradas. Precedente: `Git::borrar_rama_de_estado` (puerto.rs:484).

## Piezas y limites

- **`git/puerto.rs` (se extiende).**
  - `Subcomando::Subtree` se acepta solo con la forma exacta `["split","-P","tareas",<sha>]`, comprobada en `comprobar_argumentos` como `forma_de_update_ref`.
  - `Subcomando::Switch` se acepta solo como `switch -q <rama>`, sin `-c`, `-C`, `--discard-changes` ni `-f`.
  - `borrar_rama_de_estado` se generaliza a `borrar_rama(dir, RamaPropia::{Estado,Formato2}, viejo_sha)`: el nombre lo fija el enum.
  - No se abre `branch -D` ni `update-ref refs/heads/*`.
- **`migrar/historia.rs` (nueva).**
  - Recibe la base y devuelve los SHA del split, del aplanado y del formato 2.
  - No mueve ninguna ref, salvo crear `taskcodetwo/tareas` con `branch <rama> <sha>`, que el puerto ya permite (transaccion.rs:630).
  - El aplanado reutiliza la escritura por lotes de TASK-127 (`hash-object --stdin-paths` y `update-index --index-info` contra un indice temporal).
  - El trailer `Migrado-desde` va en el `-m` de `commit-tree`.
- **`estado/transaccion.rs::adelantar` (l.597): pasa de privada a `pub(crate)`.**
  - Avanza `taskcodetwo/tareas` solo por fast-forward, con la ref temporal bajo `refs/taskcodetwo/tmp` y un `fetch` local sin `+`.
  - Copiarla seria una duplicacion 4D, y abrir `update-ref` sobre `refs/heads` romperia F1-4 D3.
- **`migrar/aplicar.rs` (nueva).**
  - Orden: marcador, split, aplanado, formato 2 y `actualizar/formato-2`. El commit de esta ultima sale de `commit-tree` sobre el arbol de la base sin `tareas/`, con el `.gitignore` y la config. Luego `switch` y `estado::montaje::montar`.
  - Cada paso apila su deshacer: quitar el worktree, `switch` a la rama previa, borrar las dos ramas y borrar `.git/taskcodetwo/actualizar/`.
  - La vuelta atras desapila solo lo que llego a hacerse.
  - Depende de `estado` y de `git`, y nunca al reves.
- **`migrar.rs` (se extiende).**
  - `leer_opciones` acepta `--plan <hash>`.
  - `planificar` sigue siendo la unica fuente del plan.
  - La ruta del marcador se saca a una funcion compartida.
  - La comprobacion del worktree enlazado va en aplicar, con `localizar_principal` y `misma_ruta`.
- **`migrar/formato2.rs::plana_016` (se extiende).** Pasa a devolver `Result<Vec,Mensaje>` para N-1 a N-4. Llaman dos sitios: `migrar::config` y `formato2::config`.

## Orden de construccion

1. `plana_016` con `Result` y sus dos llamadas.
2. El puerto: `Subtree`, `Switch` y `borrar_rama(RamaPropia)`. `desinstalar` pasa a llamar a `borrar_rama(Estado, ..)`.
3. `adelantar` a `pub(crate)` y `historia.rs`.
4. `aplicar.rs`: precondiciones, pasos con su diario de deshacer, reanudacion y montaje.
5. El despacho en `migrar::orden`.

## Alternativa descartada

- Montar `tareas/` primero y aplanar con `git mv` y `commit`: lanza un proceso por tarea (404 en ToolsaWeb) y deja el indice real en medio de la vuelta atras.
- Abrir `branch -D` y `update-ref refs/heads/*` en general: contradice F1-4 D3 y la decision «estrecho» de Carlos.

## Desacuerdos previstos

- Con riesgos, sobre la reanudacion: el diario de deshacer vive en memoria, y el marcador guarda solo la rama y el SHA previos (ADR F1-12 §4). Se opone a un diario persistente paso a paso.
- La cache de `git subtree`: el ADR (l.420) manda borrarla y la incluye en la vuelta atras.
- Los codigos de salida: en `contrato.rs:61-69` el 4 es `Sinred` y el 5 es `Agotada`. Que una precondicion salga con 4 reutiliza `Sinred` con otro sentido. El 5 del hueco si lo fija el ADR (l.504).

## Suposiciones no verificadas

- Que `git subtree` esta en el Git de Windows y en la CI, y donde deja su cache.
- Que la escritura por lotes de TASK-127 se puede llamar sin el `Contexto` de la transaccion.
- Que la rama previa nunca es un HEAD suelto.
- Que `montar`, tras el `switch` y con `tareas/` vacia, da `Previsto::Local` y no `Ocupada`.
- Que no existe ya un ayudante de «dir comun» reutilizable.
