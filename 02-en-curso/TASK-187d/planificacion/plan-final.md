# Plan — TASK-187d: comprobar HEAD, switch y montaje (55 min; criterio 4, y 2 y 3 desde el switch) (parte d de TASK-187)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 75 min (de la rama abierta al cierre con merge; senales: 7 ficheros de codigo previstos (montaje.rs, estado/mod.rs, aplicar.rs, migrar.rs, desinstalar/proyecto.rs, git/worktree.rs, tests/actualizar_proyecto.rs) mas el ADR; capas estado, git, migrar y tests de integracion; 3 criterios; un fixture de hook post-checkout)

Orden:
1. `estado/montaje.rs`: `pub fn montar_bajo(git, dir, _cerrojo: &Cerrojo) -> Informe`, exportada en `estado/mod.rs`. Hoy `paso` toma su propio `Cerrojo::tomar` (montaje.rs:166) y en `Crear` lo suelta y `transaccion` lo vuelve a tomar (transaccion.rs:257): con el cerrojo de aplicar tomado esperaria 60 s y saldria `agotada`. El cuerpo de `paso` desde `previsto_en` pasa a `bajo_cerrojo(git, principal, comun) -> Result<Montaje, Informe>` con `enum Montaje { Hecho(Informe), Crear }`; `paso` sigue igual por fuera; `montar_bajo` ante `Crear` responde `RAMA_SIGUE_SIN_EXISTIR` sin crear (en la migracion no pasa: `fijar` ya creo `taskcodetwo/tareas`).
2. `migrar.rs`: `Aplicacion._cerrojo` -> `cerrojo`; `orden_plan` pasa `&a.cerrojo` a `aplicar::ejecutar` (parametro nuevo `cerrojo: &Cerrojo`).
3. `migrar/aplicar.rs`: `fn cambiar_y_montar(g, principal, cerrojo, m: &Marcador) -> Result<(), Informe>` tras `hasta_fijar`:
   - `git::commit_de(g, principal, NOMBRE, "HEAD")` frente a `m.sha`; si difiere, rechazo con el motivo decidido abajo, sin switch, y vuelta atras.
   - `exigir(Subcomando::Switch, ["-q","--no-guess", RamaPropia::Formato2.nombre()])` (la forma que permite el puerto, puerto.rs:685).
   - `estado::montar_bajo(g, principal, cerrojo)`; `!resultado.es_exito()` -> `Err(i)`.
4. `vuelta_atras`: dos pasos delante de `ramas`, deducidos del estado del repo (no del marcador; formato y VERSION del marcador sin cambios):
   - `worktree`: si `worktrees()` lista `taskcodetwo/tareas` en `<principal>/tareas`, `worktree remove <ruta>` sin `--force`.
   - `rama-previa`: si `rama_actual` no es `Some(m.rama)`, switch a `m.rama` (no la mueve).
   `DESHACER_A_MANO` anade `git worktree remove tareas` y `git switch <rama>`.
5. ADR F1-12 punto 4: nota de TASK-187d (ensayo y orden de la vuelta atras).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- Tal cual: `git::rama_actual` (git/mod.rs:173), `git::commit_de`, `git::worktrees` (git/mod.rs:225), `exigir` con `Subcomando::Switch`/`Worktree`, `RamaPropia::{Estado,Formato2}.nombre()`, `estado::RAMA`/`CARPETA`, `parada`/`a_mano`, `quitar_exclusion` (la linea `/tareas/` de `montar` ya la cubre `m.exclude_tareas`), `Cerrojo`, helpers `repo_016`/`preparar` y `repo_aplicable`/`como_antes`.
- `worktree remove` ya existe en `desinstalar/proyecto.rs:373` (`quitar_worktree`) y `git/worktree.rs:99` (otro contrato: comprueba publicado y limpio). Se sube el de desinstalar a `git::worktree` como `pub(crate) fn quitar_en(...)` y lo usan desinstalar y aplicar; no hay tercer `remove`.
- Switch: helper privado en `aplicar.rs`, usado dos veces (ida y vuelta).
- Nuevo: `bajo_cerrojo`/`montar_bajo`; `montar_con` no sirve porque toma su propio cerrojo.

## Lo que el rol no cubrio

- Criterio 1: nombre del motivo y si comparar tambien la rama, no solo el SHA (dominio).
- Criterio 3: casos limite (rama previa movida por la persona durante la migracion, HEAD desacoplado en la vuelta, hooks de la persona): rol de riesgos no lanzado.
- Estrategia de pruebas sin revisar por un rol de testing.
- Criterio de salida (punto 5 del ADR), push y reanudacion: fuera (187e y despues).

## Riesgos aceptados y que los contiene

- Windows: `worktree remove` sin `--force` falla si antivirus o indexador abren un fichero de `tareas/`: la vuelta atras se para en `paso=worktree` con el marcador y `DESHACER_A_MANO` ampliado. Con el ensayo cada exito pasa por aqui: avisar a Carlos si ocurre.
- Switch con cambios locales o no versionados que `formato-2` versiona: git lo rechaza; lo contienen la precondicion de arbol limpio de 187b y la vuelta atras (HEAD sigue en la rama previa).
- Hook `post-checkout` de la persona que falla con el cambio ya hecho: la vuelta atras deduce worktree y HEAD del repo.
- `montar_bajo` no puede comprobar que el `&Cerrojo` es el de ese `comun`: solo lo llama `aplicar` con el de `preparar_aplicacion`.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 (1, unit `aplicar.rs`) `head_movido_aborta_sin_switch`: commit nuevo en develop tras calcular el plan; motivo de HEAD movido, `vuelta-atras=hecha`, develop con el commit nuevo, sin ramas nuevas ni worktree. Mutante: quitar la comparacion con `m.sha`.
- C2 (2, unit) `switch_y_montaje_con_el_cerrojo_tomado` (HEAD en formato-2 y `tareas/` como worktree; mutante: `montar_bajo` toma su propio cerrojo) y `montaje_que_no_es_exito_es_fallo` (fichero ignorado en `tareas/` -> `tareas-ocupada` -> `Err`; mutante: quitar `!es_exito()`).
- C3 (2 nuevos + 1 adaptado): integracion `fallo_tras_el_montaje_vuelve_atras` (hook post-checkout que falla en el worktree; `como_antes`; mutante: quitar el paso `worktree`), unit `worktree_bloqueado_para_sin_forzar` (`git worktree lock`; parada en `paso=worktree`) y se adapta `plan_valido_ensaya_y_deja_limpio` (mutante: quitar `rama-previa`).
- Ninguno pesado.

## Lo que necesita decision de una persona

## Decisiones de Carlos (2026-12-12)

- Ensayo: sigue. Con exito, switch y montaje se hacen y se deshacen con la vuelta atras completa; responde `rechazada motivo=sin-aplicar`. La nota del ADR lo recoge.
- HEAD movido: `rechazada motivo=head-movido`, codigo 3, sin codigo nuevo; se compara solo el SHA.
- Troceo: no. Motivo: switch, montaje y su vuelta atras son una pieza; partirla dejaria una mitad sin vuelta atras probada.
- Regla 4D: `quitar_worktree` sube a `git::worktree` y lo comparten desinstalar y la migracion.
