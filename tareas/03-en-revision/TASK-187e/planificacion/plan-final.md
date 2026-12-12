# Plan — TASK-187e: reanudacion (55 min; criterio 5 y la mitad "migra" del 9) (parte e de TASK-187)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 70 min (de la rama abierta al cierre con merge; senales: 4 ficheros de codigo — `migrar.rs`, `migrar/aplicar.rs`, `migrar/historia.rs`, `migrar/marcador.rs` — mas catalogo i18n y nota del ADR; 2 criterios con tests pesados sobre repos git reales; sube de 55 por tocar `preparar_aplicacion` y `planificar` en `migrar.rs`).

**Una sola cola de la transaccion con dos entradas**: la migracion nueva entra por arriba; la reanudacion entra a mitad, sin volver a llamar a `construir`.

1. **El marcador se clasifica en `preparar_aplicacion`** (`migrar.rs:749`), donde hoy sale `migracion-a-medias`, con el cerrojo ya tomado y antes de planificar: `enum Previo { Ninguno, Reanudable(Marcador, Historia), Terminada(Marcador), NoReanudable(Marcador) }`, que viaja en `Aplicacion`. `aplicar::clasificar(g, principal, &Marcador) -> Result<Previo, Informe>` vive en `aplicar.rs`.
   - **Terminada**: la dice el propio marcador (decision 2), no se deduce del repo.
   - **Reanudable**: las dos SHA del marcador puestas (`estado`, `formato2`); cada rama propia falta o esta exactamente en su SHA; el padre de `m.formato2` es `m.sha`; y la raiz de la cadena de `m.estado` (via `historia::raiz`) tiene el arbol igual a `<m.sha>:tareas`.
   - **NoReanudable**: el resto (marcador sin SHA porque cayo dentro de `construir`, rama movida, raiz que no cuadra).
2. **`historia::raiz(g, principal, estado, base) -> Result<Option<Historia>, Informe>`** en `historia.rs`: recorre como mucho dos padres por la primera linea desde `estado`, busca el commit con el trailer `Migrado-desde: <base>` (el aplanado) y toma su padre (el split). Reconstruye la `Historia` sin `subtree split`. El texto del trailer pasa a constante compartida con `construir` (hoy inline en `historia.rs:192`).
3. **El plan se recalcula sobre `m.sha`, no sobre HEAD.** El cuerpo de `planificar` (`migrar.rs:491`) se extrae a `planificar_sobre(g, principal, commit, comprobar_arbol, inventario, declarada)`; `planificar` conserva su firma y llama a `planificar_sobre(HEAD, true)`. Al reanudar, `comprobar_arbol = false` (no entran `arbol_sucio`, `sueltos_en_tareas` ni `head-desacoplado`, que describen el arbol ya migrado). Un plan valido tenia esas precondiciones a cero: el hash sale igual. En reanudacion, `orden_plan` exige ademas `esperado == m.plan`.
4. **Cola comun en `aplicar.rs`**: `ejecutar` = `hasta_fijar` (sin cambios) + nueva `continuar(g, principal, comun, cerrojo, &m, &Historia)` (`fijar`, `cambiar_y_montar`, ensayo/vuelta atras/`parada`). Entrada nueva `reanudar` que llama a `continuar`. `fijar` y `cambiar_y_montar` se vuelven tolerantes al punto de parada: `branch` se salta si la rama ya esta en su SHA (`adelantar` ya da `AlDia`); la comprobacion de HEAD acepta HEAD == `m.sha` o HEAD en `actualizar/formato-2` == `m.formato2` (sin switch en ese caso); `montar_bajo` ya es idempotente (`estado/montaje.rs:146`).
5. **NoReanudable**: `vuelta_atras` al entrar y `rechazada motivo=no-reanudable vuelta-atras=hecha` (o `parada`). No sigue migrando en la misma llamada (decision 3).
6. **Terminada**: `sin-cambios motivo=terminada`, sin planificar ni deshacer.
7. **Submodulo**: sin codigo nuevo previsto; el criterio se demuestra con tests. Si sale rojo, el arreglo va en `construir_commit_de_entradas` (`git/estado.rs:424`).

Orden de construccion (cada paso deja la rama en verde): `historia::raiz` y la constante → `planificar_sobre` → tolerancia de `fijar`/`cambiar_y_montar` y extraccion de `continuar` → `clasificar`/`Previo` en `preparar_aplicacion` y `orden_plan` → tests del submodulo, i18n y nota de 187e en el ADR F1-12.

Coste: reanudar no repite el `subtree split` (lo caro; 1151 commits en la PoC M). Clasificar son ~6 llamadas a git fijas.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa: `marcador::leer`, `Marcador::escribir`, `marcador::borrar_carpeta`; `aplicar::vuelta_atras`, `parada`, `a_mano`, `hasta_fijar`, `cambiar_y_montar`, `cambiar`, `borrar_cache_subtree`; `historia::fijar`, `Historia`, `construir`; `estado::adelantar`, `estado::montar_bajo`; `git::commit_de`, `git::rama_actual`, `git::worktrees`, `ge::mensaje_de` (lee el trailer: no se escribe lector nuevo). Fixtures: `historia::tests::repo_016`, `preparar`; `aplicar::tests::fijado`, `marcador`, `tomar`. El test del submodulo parte de `base_con_submodulo_planifica` (`historia.rs:638`): el commit del gitlink se saca a un helper de test compartido, no se copia.

Nuevo, y por que no vale lo que hay:
- `Previo` y `clasificar`: hoy solo existe el rechazo plano `migracion-a-medias`.
- `historia::raiz`: `construir` produce la cadena pero no la relee; volver a llamarlo es lo que el objetivo prohibe.
- `planificar_sobre`: extraccion; `planificar` delega en ella.
- `continuar`: mitad de `ejecutar` extraida; no queda una segunda cola copiada.

## Lo que el rol no cubrio

- Criterio 1: por donde se rompe la clasificacion (SHA podado por `gc`, raiz que cuadra con otra base, caida a mitad de `montar_bajo`) y que la tolerancia de `fijar` no abra puerta en el camino nuevo (la protege `sin_ramas_previas`). Es del rol de riesgos, no lanzado.
- Criterio 1: el significado de "completa" es regla de negocio (decision 2).
- Criterio 2: no verificado que `--index-info` conserve el modo `160000`, que `status --porcelain` salga limpio con gitlink sin inicializar, ni que el switch de ida y vuelta lo deje limpio. Lo diran los tests.
- Sin roles de testing ni de dominio: el plan de pruebas es del rol de arquitectura.

## Riesgos aceptados y que los contiene

- Caida tras el montaje y antes del deshacer del ensayo: repo migrado con marcador. Se clasifica Reanudable (Terminada solo sale del campo explicito); al reanudar se repite el ensayo y se deshace.
- Tolerancia de `fijar` en el camino nuevo: la contiene `sin_ramas_previas` en `construir`, que corre antes de `fijar` cuando no hay marcador.
- El ensayo hace que reanudar acabe deshaciendo: aceptado hasta TASK-064c (decision 1).
- Marcador de 187d sin el campo `completa`: `#[serde(default)]` lo lee `false`, sin subir `VERSION`; test de ida y vuelta con el JSON viejo.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio):

**C1, clasificacion y reanudacion (3 tests; los dos primeros pesados, repo real)**
1. `reanuda_sin_construir_ni_duplicar` (`aplicar.rs`): `fijado()` + marcador, HEAD aun en la rama previa y ramas fijadas; `orden --plan <hash>`. Comprueba: el registro de `Git` no tiene `subtree split`; `rev-list --count taskcodetwo/tareas` no cambia; `for-each-ref` igual al de antes; salida `sin-aplicar`. Mutantes: llamar a `construir` en `reanudar`; planificar sobre HEAD.
2. `no_reanudable_deshace_al_entrar`: (a) marcador sin SHA y cache de subtree presente → `no-reanudable vuelta-atras=hecha`, sin marcador ni cache; (b) raiz con arbol distinto de `<sha>:tareas` → igual. Mutantes: comparar la punta en vez de la raiz; Reanudable por defecto.
3. `terminada_no_se_deshace`: marcador con `completa: true` y ramas puestas → `sin-cambios motivo=terminada`, ramas y marcador intactos, sin `vuelta_atras`. Mutante: Terminada tratada como NoReanudable.

**C2, submodulo de punta a punta (2 tests, pesados)**
1. `submodulo_conserva_el_gitlink`: base con gitlink, `hasta_fijar` + `cambiar_y_montar`; `ls-tree actualizar/formato-2 vendor/sub` empieza por `160000 commit <sha>`, HEAD en `actualizar/formato-2`, montaje en exito. Mutantes: filtrar no-`blob` en `construir_commit_de_entradas`; modo reescrito a `100644`.
2. `submodulo_por_la_orden`: `--simular` (0 precondiciones) y `--plan` (`sin-aplicar`, `for-each-ref` y `status` iguales a los de antes). Mutante: que `arbol_sucio` cuente el gitlink sin inicializar.

## Lo que necesita decision de una persona

1. ¿Quita 187e el ensayo? Recomendado: no (TASK-064c, que lleva el criterio de salida, depende de 187e; ADR F1-12 punto 4). El criterio 2 se lee como "llega hasta el montaje con el gitlink y vuelve limpia".
2. Que significa "migracion completa". Recomendado: campo explicito `completa: bool` en el marcador con `#[serde(default)]`, que pondra a `true` TASK-064c. Descartado deducirlo del repo (confundiria una caida antes del deshacer del ensayo con una migracion acabada).
3. Tras deshacer un marcador no reanudable, ¿parar o seguir migrando? Recomendado: parar.
4. Duracion 70 min (> 60): ¿trocear o no?

Alternativa descartada: guardar el SHA del split en el marcador en vez de buscarlo por el trailer (sigue el precedente de 187d, "se deduce del repo, no del marcador").

## Decisiones de Carlos (2026-12-12)

1. Sigue el ensayo: la reanudacion llega hasta el montaje y deshace; la migracion real queda para TASK-064c.
2. "Completa" es un campo explicito del marcador (`completa: bool`, `#[serde(default)]`), que pondra a `true` TASK-064c.
3. Marcador no reanudable: se deshace y la llamada para (`rechazada motivo=no-reanudable vuelta-atras=hecha`).
4. No se trocea (70 min): los dos criterios comparten la cola de la transaccion; partirla dejaria una parte de solo tests del submodulo (~15 min).
