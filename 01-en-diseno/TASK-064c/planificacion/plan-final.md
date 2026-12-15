# Plan — TASK-064c: criterio de salida y vuelta atras en rojo (parte c de TASK-064)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 95 min

Tras el troceo (decision de Carlos, 2026-12-15) esta tarea es la parte a; el plan de las cuatro partes se conserva abajo. Sin el troceo eran 300 min.

Senales: 4 criterios; 2 ficheros nuevos (`migrar/criterio.rs`, `migrar/deshacer.rs`); 5 existentes (`migrar.rs`, `migrar/aplicar.rs`, `i18n/catalogo/actualizar.rs`, `huella.rs`, nota del ADR F1-12) mas `tests/actualizar_proyecto.rs`; ejecucion sobre una copia real. Precedentes de esta orden: TASK-064b estimada en 50 min, llevo 176; TASK-187e estimada en 70, llevo 124. Por eso se trocea (ver `## Troceo`).

Todo cuelga del final de `aplicar::ensayo` (`crates/tc2/src/migrar/aplicar.rs:191`), que hoy siempre vuelve atras y sale `rechazada motivo=sin-aplicar`. Se pone la secuencia del ADR F1-12, punto 4: tras `cambiar_y_montar` se evalua el criterio. En rojo, la `vuelta_atras` que ya existe y salida con el codigo del criterio. En verde, push de las dos ramas, marcador con `completa: true` y salida de PR pendiente. `--deshacer` es un modo mas de `leer_opciones` (`migrar.rs:624`), en modulo propio.

Orden de construccion:

1. `migrar/criterio.rs`: funcion pura de lectura `evaluar(g, principal, base, estado) -> Result<Criterio, Informe>`. Compara la instantanea `{id -> titulo, estado, dependencias, sprint, etiquetas}` de la base (carpetas 0.16) con la de la rama de estado (`Vista::nueva(g, principal, Some(sha))` en los dos lados); `formato: 2` en cada `tarea.md`; ROADMAP por estructura; `merge-base` vacio; commits por ruta y `--follow`. Se porta `criterio()` de la PoC (`tareas/04-terminadas/TASK-013/poc/poc-f1-12.py:768`).
2. Cableado del rojo en `ensayo`: vuelta atras y salida con las claves del criterio (`tareas=`, `diferencias=`, `roadmap=`, `merge-base=`, `historia=`, `follow=`); en verde, de momento, sigue el ensayo.
3. Push en verde, sustituyendo al ensayo: `git::remoto::publicar` (`git/remoto.rs:350`) para la rama de estado y despues `actualizar/formato-2`, sin force; el marcador pasa a `completa: true` antes del primer push; el clon queda en `actualizar/formato-2` con `tareas/` montada. `Previo::Terminada` reintenta el push que falte.
4. `migrar/deshacer.rs`: exige marcador con `completa`. Busca en `develop` (u `origin/develop`) el merge cuyo segundo padre es `m.formato2`; revert por plumbing (`merge-tree --write-tree` con base `m.formato2`, nuestro lado la punta de `develop`, el otro `m.sha`; `commit-tree` con trailer `Deshace: <merge>`) en la rama nueva `actualizar/deshacer` (sin `-f`). Commit de congelacion en la rama de estado (mismo arbol, trailer `Congelada-por:`) avanzado con `estado::adelantar` (solo fast-forward, `estado/transaccion.rs:602`). Push de las dos con `publicar`, sin borrar ni forzar (F1-5), y la orden para abrir el PR del revert.
5. Ejecucion real sobre una copia (ver decisiones) con un remoto bare local; tiempo del split y cifras del criterio en `## Resultado`; nota de TASK-064c en el ADR F1-12.

## Troceo

### Parte a: criterio de salida y vuelta atras en rojo

Duracion estimada: 95 min

`migrar/criterio.rs` evalua el criterio sobre la base y la rama de estado ya fijadas; en rojo, `--plan` deshace todo con la `vuelta_atras` existente y sale con el codigo del criterio; en verde sigue el ensayo.

- [ ] `crates/tc2/src/migrar/criterio.rs` con `evaluar(...)`: instantanea de base y rama de estado, `formato: 2` en cada `tarea.md`, ROADMAP por estructura (filas, dependencias, terminada si o no; las descartadas no cuentan), `merge-base` vacio, commits por ruta `>=` que en la base y `--follow` `>=` que en la base. Test de unidad en el mismo fichero.
- [ ] La lectura de las carpetas 0.16 sale de `movimientos` (`migrar.rs:226`) a una funcion compartida `tareas_016(vista)`, que usan `movimientos` y el criterio: no queda un segundo analizador de rutas `tareas/NN-estado/ID/tarea.md`.
- [ ] Con el criterio en rojo (en el test, una dependencia borrada en la rama de estado), `tc2 actualizar --plan <hash>` sale con el codigo decidido, la linea lleva `vuelta-atras=hecha` y las claves del criterio, y refs y `status` quedan como antes. Test en `crates/tc2/tests/actualizar_proyecto.rs`.
- [ ] Commits por ruta con un `git log --name-only` por lado (2 procesos); `--follow` uno por tarea (2N procesos), como en la PoC.

### Parte b: push en verde, marcador completa y PR pendiente

Duracion estimada: 60 min

Con el criterio en verde, push de las dos ramas con `git::remoto::publicar`, marcador `completa: true` antes del primer push y salida con el resultado de PR y la orden para abrirlo; desaparece `sin-aplicar`.

- [ ] En verde, el remoto (bare local en el test) tiene `taskcodetwo/tareas` y `actualizar/formato-2` en los SHA del marcador, la linea final es la del PR con la orden para abrirlo, y el clon queda en `actualizar/formato-2` con `tareas/` montada. Test en `crates/tc2/tests/actualizar_proyecto.rs`.
- [ ] El marcador queda con `completa: true` antes del primer push; un segundo `--plan` con las dos ramas publicadas sale `sin-cambios motivo=terminada`, y si falta el push de una, la publica sin borrar ni rehacer.
- [ ] Desaparecen `sin-aplicar` y `txt::SIN_APLICAR` (`i18n/catalogo/actualizar.rs`), con sus usos en tests y en el doc de `migrar/aplicar.rs`.

### Parte c: tc2 actualizar --deshacer

Duracion estimada: 95 min

Tras el merge del PR, `--deshacer` deja el revert del merge en `actualizar/deshacer`, publicado, con la orden para abrir su PR, y un commit de congelacion publicado en la rama de estado, sin forzar ni borrar (F1-5).

- [ ] `leer_opciones` (`migrar.rs:624`) acepta `--deshacer`, excluyente con `--simular` y `--plan`; sin marcador con `completa: true` o sin el merge en `develop`, sale `rechazada` con su motivo y no toca nada.
- [ ] `crates/tc2/src/migrar/deshacer.rs`: revert con `merge-tree --write-tree` y `commit-tree`, sin tocar arbol de trabajo ni indice; el arbol de `actualizar/deshacer` es la punta de `develop` con el cambio de `actualizar/formato-2` deshecho (vuelven `tareas/` y la config 0.16). Test en `crates/tc2/tests/actualizar_proyecto.rs`.
- [ ] La rama de estado avanza por fast-forward (`estado::adelantar`) un commit con el mismo arbol y el trailer `Congelada-por:`; el remoto la tiene sin force y `for-each-ref` antes y despues solo anade refs.
- [ ] Quitar el worktree y volver a la rama previa sale de `vuelta_atras` a `desmontar(g, principal, m)`, compartida por `vuelta_atras` y `--deshacer`.

### Parte d: ejecucion real y cifras

Duracion estimada: 50 min

Migrar una copia real del piloto con un remoto bare local, sin GitHub y sin gasto, y anotar las cifras.

- [ ] `tc2 actualizar --simular` y `--plan <hash>` sobre la copia en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-064c\copia`: la linea del criterio da `tareas=N de N`, `diferencias=0`, `roadmap=iguales`, `merge-base=ninguna`, `historia=N/N` y `follow=N/N` (o las tareas con `--follow` ya roto en `develop`, nombradas).
- [ ] Tiempo del split (`git subtree split -P tareas <base>` cronometrado), tiempo total de `--plan` y numero de procesos `git` del criterio, en `## Resultado`.
- [ ] Nota de TASK-064c en `docs/adr/F1-12-actualizacion-entre-versiones.md`, punto 4 (codigo del criterio en rojo, resultado de PR, forma de `--deshacer`), y el parrafo del punto 9 sobre ToolsaWeb marcado como sustituido por el piloto elegido.
- [ ] La carpeta de la copia se borra al cerrar, tras comprobar que no queda nada sin subir.

## Reutilizacion (Regla 4D)

Se reutiliza:

- `aplicar::vuelta_atras`, `ensayo`, `parada`, `a_mano` (`migrar/aplicar.rs`).
- `marcador::Marcador.completa` (`migrar/marcador.rs:40`), ya documentado como «lo pone TASK-064c».
- `aplicar::clasificar` y `Previo::Terminada`, ampliado con el reintento del push.
- `Vista::nueva(g, principal, Some(sha))`, `Vista::leer_varios`, `estado::tareas::{tareas, es_tarea_md}` (`estado/tareas.rs:17,27`).
- `crate::tarea::leer` y `Documento::{Formato1(TareaV1), Formato2(Tarea)}` (`tarea/modelo.rs:402,948`).
- `tabla_md::{tabla, celda}` (`tabla_md.rs:15,31`) para el ROADMAP 0.16, en vez de la regex de la PoC.
- `git::remoto::publicar` (`git/remoto.rs:350`) y `estado::adelantar` (`estado/transaccion.rs:602`).
- `git::{commit_de, rama_actual, exigir, correr, worktrees, quitar_en}`, `Subcomando::{Log, MergeBase, MergeTree, CommitTree, Branch}`; precedente de `merge-tree --write-tree` en `lote/primer_padre.rs:85`.
- Fixtures `historia::tests::{repo_016, preparar, con_submodulo}` y `aplicar::tests::fijado`.
- `criterio()` y `roadmap_estructura()` de `tareas/04-terminadas/TASK-013/poc/poc-f1-12.py:756-810` como especificacion.

Se crea nuevo:

- `migrar/criterio.rs`: nada en `tc2` compara dos instantaneas de tareas ni cuenta historia por ruta; `roadmap::comparar_en` compara el ROADMAP 2.0 generado, no el de la 0.16 por estructura.
- `migrar/deshacer.rs`: el puerto no tiene `Revert` (`git/puerto.rs:24`); plumbing como en `historia::construir`; fichero aparte porque `aplicar.rs` ya tiene 846 lineas y otro ciclo de vida.
- Extracciones que evitan duplicar: `tareas_016(vista)` y `desmontar(...)`.
- `RAMA_DESHACER` en `huella.rs`, junto a `RAMA_FORMATO_2`.

## Lo que el rol no cubrio

- C1: reglas de dominio de la «misma instantanea» con `dependencias` a IDs inexistentes, normalizacion de la columna `Estado` del ROADMAP mas alla de terminada si o no, y que tareas con `--follow` ya roto en `develop` se aceptan.
- C2: modos de fallo de un corte entre los dos push mas alla del reintento (rol de riesgos, no lanzado).
- C3: tareas movidas en la rama de estado despues de migrar; si la 0.16 vuelve a encontrar sus tareas tras el revert (vuelve `tareas/` de la base, no el actual); merge por squash sin segundo padre.
- C4: comprobado por quien orquesta: Topoplanet tiene 1193 `tarea.md` en carpetas `tareas/NN-estado/ID/` y un ROADMAP de 157 KB.
- Pruebas: sin revision independiente de cobertura.

## Riesgos aceptados y que los contiene

- `--follow` uno por tarea: con las 1193 tareas de Topoplanet son unos 2400 procesos `git` en Windows. Lo mide la parte d; si pasa de lo razonable se anota como hallazgo y tarea aparte, no se cambia la fidelidad.
- Corte entre los dos push (ADR, linea 736): `completa: true` antes del primer push y reintento en `Previo::Terminada`; nunca vuelta atras local con refs publicadas.
- Revert por `merge-tree` con conflictos si `develop` cambio `.gitignore` o la config tras el merge: salida `conflicto` sin escribir ninguna ref.
- Se elimina `sin-aplicar`: era transitorio por decision de Carlos (TASK-187c); lo dice la nota del ADR.

## Plan de pruebas

- C1: `criterio::tests::instantanea_detecta_una_dependencia_borrada` (mutacion: comparar solo titulo y estado); `criterio::tests::roadmap_por_estructura_sin_descartadas` (mutaciones: contar descartadas, comparar byte a byte); `actualizar_proyecto::criterio_rojo_vuelve_atras` (mutaciones: quitar `vuelta_atras`, aceptar `merge-base` no vacio).
- C2: `actualizar_proyecto::verde_publica_las_dos_ramas_y_pide_pr` con bare local (mutaciones: un solo push, no escribir `completa`); `aplicar::tests::terminada_reintenta_el_push_que_falta` (mutacion: `Terminada` siempre `sin-cambios`).
- C3: `actualizar_proyecto::deshacer_revierte_y_congela_sin_borrar` (mutaciones: `-f`, avance sin fast-forward, borrar `actualizar/formato-2`); `deshacer::tests::sin_marcador_completo_no_toca_nada` (mutacion: quitar la comprobacion de `completa`).
- C4: sin test automatico; medicion manual en `## Resultado`. Ninguno pesado: los de integracion usan repos de pocas tareas.

## Lo que necesita decision de una persona

1. Codigo del criterio en rojo: el criterio pide 6, que en el contrato ya es `conflicto` (`contrato.rs:67`). Recomendado: `rechazada motivo=criterio vuelta-atras=hecha` (3), como TASK-187b.
2. «pendiente motivo=pr»: `pendiente` no existe en `Resultado`. Recomendado: `esperando motivo=pr` (7).
3. Piloto de la medida: ToolsaWeb se descarto (TASK-171). Recomendado: copia de Topoplanet (unico piloto de H9; 1193 tareas 0.16), con remoto bare local. Hay que corregir el criterio 4 y el titulo.
4. Troceo: `taskctl` no trocea una parte ya troceada (Resultado de TASK-064b). Recomendado: partes a-d como tareas nuevas, como TASK-186 y TASK-187.
5. Nombre de la rama del revert: `actualizar/deshacer`.

Suposiciones no verificadas: que `Vista` implementa `estado::lectura::Estado`; que `TareaV1` y `Tarea` tienen `dependencias`; que el puerto deja pasar `log --follow` y `merge-tree --merge-base=`; que hay una orden de `tc2` para abrir el PR (si no, se imprime la de `gh`/`glab`).

## Decidido por la persona (2026-12-15)

1. Codigo del criterio en rojo: `rechazada motivo=criterio vuelta-atras=hecha` (3).
2. Espera del PR: `esperando motivo=pr` (7).
3. Piloto de la medida: copia de Topoplanet con remoto bare local.
4. Troceo en tareas nuevas: TASK-064c se queda la parte a (95 min); la b es TASK-199, la c TASK-200 y la d TASK-201. Se aprueba la parte a con 95 min sin trocear mas: decision de la persona al elegir este troceo.
5. Rama del revert: `actualizar/deshacer` (opcion recomendada, sin objecion).
