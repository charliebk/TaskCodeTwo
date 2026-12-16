# Plan — TASK-199: tc2 actualizar: push en verde y esperando motivo=pr (parte b de TASK-064c)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 85 min

Senales: 3 criterios; ningun fichero nuevo de produccion; 3 existentes (`crates/tc2/src/migrar/aplicar.rs`, `crates/tc2/src/migrar.rs`, `crates/tc2/src/i18n/catalogo/actualizar.rs`); en `crates/tc2/tests/actualizar_proyecto.rs` se rehacen 6 tests que hoy esperan el ensayo en verde (lineas 1081, 1243, 1343, 1398, 1535 y 1579), mas 1 test de integracion y 1 de unidad nuevos. Precedentes: TASK-064c estimo 95 y llevo 126 (x1,33); TASK-064b estimo 50 y llevo 176; TASK-187e estimo 70 y llevo 124. Pasa de 60 min: troceo propuesto en la decision 5.

Donde encaja (comprobado en develop):
- El verde acaba en `aplicar::ensayo` (`aplicar.rs:195`): tras `criterio` siempre `vuelta_atras`; `orden_plan` (`migrar.rs:925-935`) convierte su `Ok(())` en `rechazada motivo=sin-aplicar`.
- `Previo::Terminada` no lleva datos (`aplicar.rs:121`); `preparar_aplicacion` (`migrar.rs:868`) la convierte en `sin-cambios motivo=terminada` antes de planificar.
- `git::remoto::publicar` (`git/remoto.rs:350`) ya devuelve `SinCambios` con la ref al dia (`Intento::AlDia`): el reintento sale de ahi sin `ls-remote`.
- Ningun test de `actualizar_proyecto.rs` tiene remoto: `repo_aplicable` sale de `f.repo_sin_remoto`.

Orden de construccion:
1. **Fixture**: en `repo_aplicable` (`actualizar_proyecto.rs:1031`) un bare `remoto.git` y `remote add origin` (como `estado_bordes.rs:30-33`). `criterio_rojo_vuelve_atras` gana la asercion «el bare no tiene refs nuevas» (TR1 del ADR). Sin cambio de produccion.
2. **Verde publicado** (`aplicar.rs`): `ensayo` pasa a ser el cierre real. Rojo o fallo de `hecho`: `vuelta_atras` como hoy. Verde: `m.completa = true` y `m.escribir(comun)` (si falla, nada publicado: vuelta atras normal); despues `publicar_ramas` con la rama de estado primero y `actualizar/formato-2` despues, con el SHA del marcador (`"{sha}:refs/heads/{rama}"`, como `estado/transaccion.rs:439`), sin force, con `git::ESPERAS_PUSH`. Sin `vuelta_atras`: el clon queda en `actualizar/formato-2` con `tareas/` montada. Si un push falla, `informe_publicacion` (`remoto.rs:164`) con `marcador=<ruta>`, sin vuelta atras. `ejecutar` y `reanudar` pasan a `Result<Informe, Informe>` (Ok = `esperando motivo=pr`, 7); `orden_plan` anade `plan=` y `reanudada=si` y pierde la rama `sin-aplicar`. Antes de `ejecutar`/`reanudar`, `git::estado::hay_remoto` (`git/estado.rs:588`, sin red): sin `origin`, `rechazada motivo=sin-remoto` sin escribir nada.
3. **Reintento**: `Previo::Terminada(Marcador)`; `aplicar::reintentar(g, principal, m) -> Informe` usa la misma `publicar_ramas`: las dos `SinCambios` -> `sin-cambios motivo=terminada`; alguna publicada -> `esperando motivo=pr reintento=si`; fallo -> informe de la publicacion. Sin SHA en el marcador (`marcador_terminado_no_se_toca`), `sin-cambios` sin push. `preparar_aplicacion` llama a `reintentar`.
4. **Limpieza**: fuera `txt::SIN_APLICAR` (`actualizar.rs:129`), el literal de `migrar.rs:927` y los docs del ensayo (`aplicar.rs:5-9`, `76-81`, `190-194`; `migrar.rs:887-895`, `840`). Las notas historicas del ADR F1-12 (lineas 448 y 459) no se tocan: la nota nueva es de TASK-201.

Interfaz (solo dentro de `migrar`):
```rust
pub(super) fn ejecutar(..) -> Result<Informe, Informe>;            // Ok = esperando motivo=pr
pub(super) enum Previo { Reanudable(Marcador, Historia), Terminada(Marcador), NoReanudable(Marcador) }
pub(super) fn reintentar(g: &Git, principal: &Path, m: &Marcador) -> Informe;
pub(super) fn publicar_ramas(g: &Git, principal: &Path, ramas: &[(&str, &str)]) -> Result<bool, Informe>; // true = algo nuevo publicado
fn esperando_pr(m: &Marcador) -> Informe;                          // linea y orden del PR, compartida
```
`publicar_ramas` recibe nombre y SHA para que TASK-200 la reutilice con `actualizar/deshacer`.

Coste: 2 `git push` en verde y 2 en cada `--plan` sobre una migracion terminada, mas un `ls-remote --get-url` local; no crece con las tareas.

Alternativas descartadas: `ls-remote` y push de lo que falte (3 procesos y una ventana); abrir el PR con `Plataforma::abrir_pr` (pide credenciales de plataforma; el criterio dice «la orden para abrirlo»); comprobar el remoto tras el criterio (construye la historia entera, >30 min en repos grandes, para luego rechazar).

## Reutilizacion (Regla 4D)

Se reutiliza:
- `git::remoto::publicar`, `informe_publicacion`, `ESPERAS_PUSH` (`git/remoto.rs:16,164,350`); refspec por SHA como `estado/transaccion.rs:439`, `init/aplicar.rs:160`, `lote/mod.rs:875`.
- `git::estado::hay_remoto` (`git/estado.rs:588`).
- `Marcador.completa` y `Marcador::escribir` (`migrar/marcador.rs:40`).
- `aplicar::{clasificar, cambiar_y_montar, vuelta_atras, criterio}`, sin cambios de logica.
- `Resultado::Esperando` (7, `contrato.rs:68`); precedente `esperando motivo=...` en `lote/mod.rs:1065`.
- Tests: `repo_aplicable`, `como_antes`, `marcador_a_mano`, `aplicar::tests::fijado` (`aplicar.rs:643`); bare como en `git/tag.rs:220` y `estado_bordes.rs:30` (`comun::remoto_y_clon` no vale: crea su propio clon).

Se crea nuevo:
- `publicar_ramas`: no hay helper que publique una lista de ramas por SHA y pare en la primera que falla. `init/aplicar.rs:150-172` es parecido pero publica puntas locales con su envoltorio de error; se anota como posible 4D para la revision, sin ampliar la tarea.
- `reintentar` y `esperando_pr` (compartida por el verde y el reintento).
- Textos `ESPERANDO_PR`, `PUBLICACION_A_MEDIAS` («la migracion queda puesta; repite `--plan` para reintentar») y `SIN_REMOTO`; se borra `SIN_APLICAR`. `PUSH_FALLO` (`i18n/catalogo/git.rs:125`) no sirve: no dice «repite `--plan`».

## Lo que el rol no cubrio

Un solo rol (arquitectura):
- C1: la base del PR que quiere el dominio y la redaccion de la orden para GitHub y GitLab.
- C2: modos de fallo del corte mas alla del reintento (remoto con `taskcodetwo/tareas` de otro clon, non-fast-forward: queda `completa` sin publicar y `--deshacer` de TASK-200 exige el merge; hook del remoto que deniega; rama local movida entre dos `--plan`).
- C3: limpieza buscada con grep en `crates/`; `docs/` y CHANGELOG solo las dos notas del ADR.
- Pruebas sin revision independiente de cobertura.

## Riesgos aceptados y que los contiene

- Corte entre los dos push (ADR F1-12, linea 736): `completa: true` antes del primer push y `reintentar` en cada `--plan`; nunca vuelta atras local con refs publicadas.
- Fallo al escribir `completa`: escritura atomica del marcador; si falla, nada publicado y vuelta atras coherente.
- Push del SHA del marcador, no de la punta local: se publica lo evaluado por el criterio.
- 2 push en cada `--plan` sobre una migracion terminada: coste fijo pequeno.
- Proyecto sin `origin`: `sin-remoto` temprano.

## Plan de pruebas

- **C1**: `actualizar_proyecto::verde_publica_las_dos_ramas_y_pide_pr` (sustituye a `plan_valido_ensaya_y_deja_limpio`): codigo 7; `actualizar esperando motivo=pr plan=<h>` con `rama=actualizar/formato-2`; en el bare las dos ramas en los SHA del marcador; HEAD en `actualizar/formato-2`; `tareas/.git` existe; marcador con `completa: true`. Mutaciones: seguir llamando a `vuelta_atras` en verde; publicar solo la rama de estado; `Resultado::Ok` en vez de `Esperando`. `reanuda_con_head_en_formato_2` adaptado (`reanudada=si`; mutacion: no anadirla). `submodulo_por_la_orden` adaptado (el bare conserva el gitlink).
- **C2**: `aplicar::tests::terminada_reintenta_el_push_que_falta` (`fijado`, bare, `completa = true`, solo la rama de estado publicada a mano: `reintentar` publica `actualizar/formato-2` con el SHA del marcador sin tocar refs locales ni marcador; la segunda llamada da `sin-cambios motivo=terminada`). Mutaciones: `Terminada` siempre `sin-cambios`; push de la punta local; `reintentar` con `vuelta_atras`. `actualizar_proyecto::completa_antes_del_primer_push` (hook `pre-receive` del bare que rechaza `actualizar/formato-2`: informe de publicacion sin vuelta atras, `completa: true`, rama de estado publicada; sin el hook, el segundo `--plan` da `esperando motivo=pr` y el tercero `sin-cambios motivo=terminada`). Mutaciones: `completa` despues de los push; vuelta atras tras un push fallido.
- **C3**: sin test nuevo (el compilador comprueba el borrado). Se adaptan `marcador_con_los_sha_y_paro`, `exclude_previo_no_se_toca` y `fallo_tras_el_montaje_vuelve_atras`; `criterio_rojo_vuelve_atras` gana «bare sin refs» (mutacion: publicar antes del criterio).
- Ninguno pesado: repos de 2 tareas y bare local.

## Lo que necesita decision de una persona

1. Sin `origin`: recomendado `rechazada motivo=sin-remoto` (3) antes de escribir nada.
2. Orden del PR: recomendado claves `rama=actualizar/formato-2 base=<m.rama>` y en el diagnostico `gh pr create ...` y `glab mr create ...`.
3. Base del PR: recomendado la rama previa del marcador (`m.rama`).
4. Reintento que publica algo: recomendado `esperando motivo=pr` (7) con `reintento=si`.
5. Troceo (85 min > 60): 199a (C1, C3 y `completa` antes del primer push, 60 min) y 199b (`Previo::Terminada(Marcador)` y `reintentar`, 30 min). Recomendacion del rol: no trocear (parte C2 en dos y anade un ciclo completo de ~25 min para 30 de trabajo).

Suposiciones no verificadas: que `git push origin <sha>:refs/heads/<rama nueva>` crea la rama en el bare; que un hook `pre-receive` en un bare funciona en Windows y en la CI; que `marcador_terminado_no_se_toca` sigue valiendo con SHA a `null`.

## Decidido por la persona (2026-12-16)

1. Sin `origin`: `rechazada motivo=sin-remoto` (3) antes de escribir nada (recomendada, modo automatico).
2. Orden del PR: claves `rama=actualizar/formato-2 base=<m.rama>` y en el diagnostico `gh pr create` y `glab mr create` (recomendada, modo automatico).
3. Base del PR: `m.rama` (recomendada, modo automatico).
4. Reintento que publica algo: `esperando motivo=pr reintento=si` (7) (recomendada, modo automatico).
5. Troceo: Carlos decide aprobarla **entera, con 85 min, sin trocear**: el corte partiria C2 en dos y anadiria un ciclo completo (~25 min) para 30 min de trabajo.
