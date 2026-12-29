# Plan final — TASK-285 (N19): `finish` exige la identidad persona por cualquier camino

Nota del unificador: arquitectura, riesgos y unificacion los ha hecho un solo agente en una pasada. Que no discrepen no prueba nada; los puntos de tension quedan en «Desacuerdos».

## Objetivo

Cerrar el seguimiento de la adenda TASK-245 de F11-1 (punto 5), que la contencion C1 de F11-2 (`docs/adr/F11-2-panel-puesto-de-trabajo.md:210-220`) convierte en bloqueante de N8: `tc2 finish` sin `--confirmar so` tiene que exigir `Quien::Persona` igual que `approve`.

El hueco: `crates/tc2/src/terminar/mod.rs:343` hace `let quien = (e.base.quien)()?;` y acepta `Quien::Agente`. Sin TTY, `identidad::quien_ejecuta` (`identidad.rs:312-336`) devuelve `Agente`. En `Ci` con PR abierto el agente choca con `exigir_persona(MERGE_PR)` de la plataforma, pero en `modo_revision: local` y en `Ci` con la rama ya mergeada a mano (TASK-209d) el agente cierra con `decidido_por: agente`.

Criterios:
1. `finish` sin TTY y sin `--confirmar so` sale `finish rechazada id=… motivo=identidad rol=persona` (test).
2. `finish` de la persona por terminal sigue igual (test).
3. `finish --confirmar so` sin cambios (test).

## Reutilizacion (Regla 4D)

| Helper | Donde | Usos | Decision |
|---|---|---|---|
| `identidad::exigir_persona(op, mensaje, quien)` | `identidad.rs:713` | `plan/mod.rs:313` (approve), `ciclo/mod.rs:422`, `ciclo/mod.rs:473`, `confianza/mod.rs:375`, `presencia.rs:318` | Se reutiliza tal cual: da `rechazada motivo=identidad rol=persona` y conserva `cache=` y `cuenta=`. |
| `identidad::sin_persona` | `identidad.rs:696` | via `exigir_persona` | Indirecto. |
| `presencia::FINISH_SIN_PERSONA` | `i18n/catalogo/presencia.rs:38` | `terminar/mod.rs:161` | Se reutiliza para los dos caminos con nueva redaccion, como `APROBAR_SIN_PERSONA` en approve. Sin texto nuevo. |
| `ciclo::con_persona` | `ciclo/mod.rs:463` | criterios, ronda-extra | Descartado: firma otra version y duplicaria el flujo confirmado de finish. |
| `release/mod.rs:126` | release | release | No se toca (da `motivo=requiere-persona`). |
| `comun::terminar::lanzar_como` | `tests/comun/terminar.rs:96` | `tests/terminar.rs:200`, `tests/equipo.rs:457/485` | Se reutiliza para lanzar finish como persona. |
| `comun::remoto::planificada` + `comun::correr` | `tests/comun/remoto.rs:289` | `tests/aprobar.rs:61` | E2E del criterio 1, copiando `c1_el_agente_no_aprueba_y_el_remoto_queda_intacto`. |

Sin funciones nuevas de produccion. Nuevas solo dos de test locales en `tests/terminar.rs`: `ana_persona()` y `lanzar_finish(...)`.

## Zonas

- `crates/tc2/src/terminar/mod.rs`: puerta en `paso` y doc-comments (lineas 7, 131-137, 318-319).
- `crates/tc2/src/i18n/catalogo/presencia.rs`: redaccion de `FINISH_SIN_PERSONA`.
- `crates/tc2/src/i18n/catalogo/terminar.rs`: `QUE_FINISH`.
- `docs/referencia.md`, `docs/referencia.en.md`: regenerados.
- `crates/tc2/tests/terminar.rs`, `crates/tc2/tests/equipo.rs`.
- `docs/adr/F11-2-panel-puesto-de-trabajo.md` (adenda TASK-285) y `docs/adr/F11-1-panel-web.md` (una linea que remite).

Sin cambios en `lib.rs`, `identidad.rs`, `presencia.rs`, `auto`, `lote` ni `panel`.

## Pasos

1. Puerta en `terminar/mod.rs`, primera sentencia de `fn paso`, antes de `git::traer`:
   `let quien = identidad::exigir_persona(NOMBRE, &txt_presencia::FINISH_SIN_PERSONA, (e.base.quien)())?;`
   Se quita la linea 343 y se importa `crate::identidad`. Decision por defecto (recomendada): al principio de `paso`, como approve (D1). El camino confirmado no cambia: su cierre devuelve el `Quien::Persona` resuelto tras el gesto.
2. Doc-comments de `terminar/mod.rs` actualizados (solo la persona, en los dos caminos).
3. `FINISH_SIN_PERSONA` con redaccion para los dos caminos y «RR-04» (es: «finish solo lo cierra una persona de la lista: en su terminal con TC2_TOKEN_PERSONA o con --confirmar so (token de gh tras la confirmacion); el agente no cierra (RR-04)»; en: equivalente).
4. `QUE_FINISH` en los dos idiomas: solo la persona, por terminal o `--confirmar so`; el agente se rechaza con `motivo=identidad rol=persona`. Regenerar con `TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia`.
5. Adaptar los tests existentes (tabla de abajo).
6. Tests nuevos T1-T3.
7. ADR: adenda TASK-285 en F11-2 (finish exige persona por terminal y por `--confirmar so`; condicion de C1 sobre finish cumplida; residuos de `lote fin` y A5 declarados) y una linea en F11-1 (adenda TASK-245, punto 5: «Cerrado por TASK-285, ver F11-2»).
8. Verificacion: tests afectados, bateria completa y clippy.
9. Tras el merge: el cierre de esta misma tarea por el vigilante es la comprobacion real; se anota en el Resultado.

## Desacuerdos entre los roles

| # | Arquitectura | Riesgos | Gana | Por que |
|---|---|---|---|---|
| D1 | Puerta lo primero en `paso` | Dejarla en la linea 343 | Arquitectura | Con el agente no hace fetch ni lee nada; con la persona sin red ambas dan `sinred`. Igual que approve. |
| D2 | Cambiar `fn ana()` a persona | No tocar `ana()` ni `lanzar`; anadir `ana_persona` y `lanzar_finish` | Riesgos | Con `ana` persona, `t1_finish_confirmado_solo_cierra_con_la_confirmacion` dejaria de probar el criterio 3. |
| D3 | Texto nuevo | Reutilizar `FINISH_SIN_PERSONA` | Riesgos | Regla 4D y precedente de approve. |
| D4 | Puerta tambien en `lote fin` | Fuera de alcance | Riesgos (decision por defecto (recomendada)) | `lote fin` solo cierra tras el merge del PR final por la persona en la plataforma; residuo declarado. |
| D5 | Caso SEG en `casos.json` | No | Riesgos (decision por defecto (recomendada)) | Extiende el cambio a ficheros ajenos sin proteger mas; T1 y T2 fijan la invariante. |

## Plan de pruebas

Tests nuevos en `crates/tc2/tests/terminar.rs`:

- Criterio 1:
  - T1 `n19_finish_de_terminal_del_agente_se_rechaza_sin_escribir` (biblioteca): `en_revision_local` + `mergear_a_mano`; `lanzar_como(&g, &clon, &ana /* Agente */, &Nada, ...)` da `finish rechazada id=TASK-001 motivo=identidad rol=persona`, huella intacta, estado `en-revision`, sin conectar. Segunda mitad: `quien` con `Err(rechazada motivo=identidad cache=falta)` da `... rol=persona cache=falta`.
  - T2 `n19_finish_sin_tty_por_el_binario_rechaza_al_agente` (E2E): `comun::remoto::planificada`; `correr(&a, f.entorno_ssh(), &["finish", "TASK-001"])` sale con codigo 3, stdout exacto `finish rechazada id=TASK-001 motivo=identidad rol=persona`, stderr con `RR-04`, huella intacta. Con la tarea `planificada` prueba tambien que la puerta va antes de leer el estado.
- Criterio 2:
  - T3 `n19_finish_de_terminal_de_la_persona_cierra_igual`: mismo escenario que T1 con `lanzar_finish` da `Ok`, `terminada` y la fila de finish con `persona`.
  - Ademas, los ~37 tests de finish de `tests/terminar.rs` pasan a correr como persona sin tocar sus aserciones.
- Criterio 3: sin test nuevo; siguen en verde sin cambios `t1_finish_confirmado_solo_cierra_con_la_confirmacion`, `t2_1_finish_confirmado_rechaza_al_agente_y_las_puertas` y `tests/aprobar.rs::confirmar_so_por_el_binario_va_al_camino_confirmado`.

Tests existentes afectados:

| Fichero:linea | Adaptacion |
|---|---|
| `tests/terminar.rs:100` `fn ana()` | No se toca; se anaden `ana_persona()` (`Quien::Persona(comun::remoto::cuenta(7, "ana"))`) y `lanzar_finish`. |
| `tests/terminar.rs:173/184` `finish`, `finish_y_resumen` | `lanzar(` → `lanzar_finish(` |
| `tests/terminar.rs:435` `finish_con` | `lanzar(` → `lanzar_finish(` |
| `tests/terminar.rs:1121` | `lanzar(` → `lanzar_finish(` |
| `tests/terminar.rs:806, 856, 921, 1063, 1881` | No se tocan (D2). |
| `tests/equipo.rs:456` `beto`, `:484` `carla` | `Quien::Agente` → `Quien::Persona` solo en esos dos cierres. |
| `tests/referencia.rs` | Regenerar la referencia. |

No hay otros `finish` sin TTY en `tests/`.

## Riesgos

1. El vigilante de Carlos deja de cerrar. Comprobado al planificar: `vigilante.ps1` lanza `& $tc2 finish $tarea 2>&1 | ForEach-Object {...}` exactamente igual que `& $tc2 approve $tarea 2>&1 | ...` (lineas 32 y 42); solo redirige la salida, la entrada sigue siendo la consola, y `approve` ya exige persona y le funciona. Se rompería solo con stdin redirigido. Decision por defecto (recomendada): sin variable de escape. El cierre de esta misma tarea es la prueba real.
2. Regresion masiva de tests (~40 de finish con el agente): tres helpers y dos cierres; la revision comprueba que `ana()` y `lanzar` siguen intactos.
3. El diagnostico de la persona con identidad que no vale pasa a `FINISH_SIN_PERSONA` (conserva `cuenta=` y `cache=`): igual que approve, aceptado.
4. Residuo A5 / RN-06: un agente con TTY fabricado y token pasaria; lo contiene C1 de F11-2. Declarado en la adenda.
5. `tc2 lote` (etapa fin) cierra sin pasar por `finish`; su puerta es el merge de la persona (D4).
6. `tc2 auto` y el cierre por PR no llaman a finish; el panel solo lanza `finish --confirmar so`. Sin impacto.
7. La puerta va antes de cualquier fetch o escritura: sin estados a medias.
8. Sin migracion: las tareas ya cerradas por el agente quedan como estan.
9. Vuelta atras: revertir un commit.

Decisiones por defecto (recomendadas), revisables por Carlos al aprobar: D1, D3, D4, D5 y sin variable de escape.

Duracion estimada: 95 min

## Troceo

### Parte a: la puerta y sus tests
Pasos 1, 2, 3, 5 y 6 (unos 60 min).

### Parte b: ayuda, referencia y ADR
Pasos 4 y 7 (unos 35 min).

**Decision por defecto (recomendada): no trocear.** La parte a no se divide mas (la puerta sin adaptar los tests deja la bateria en rojo) y la parte b como tarea aparte pagaria otro ciclo completo; sin ella la ayuda de finish y el ADR seguirian diciendo que el finish de terminal no exige persona, que es justo lo que lee el agente.
