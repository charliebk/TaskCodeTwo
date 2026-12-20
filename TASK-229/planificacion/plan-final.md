# Plan — TASK-229: doctor parte b: aviso del worktree de estado con cambios sin guardar (troceo de TASK-210)

(Respuesta del único rol, arquitectura, publicada con tc2 plan guardar; sin unificador: el plan señala lo que el rol no cubrió.)

## Enfoque propuesto

Duracion estimada: 65 min (de la rama abierta al cierre con merge; señales: 6 ficheros de producción (`estado/lectura.rs`, `estado/mod.rs`, `roadmap/mod.rs`, `doctor/estado.rs`, `doctor/mod.rs`, `tablero.rs`), el catálogo `i18n/catalogo/tablero.rs`, 2 guías y 3 ficheros de test; 2 criterios)

El problema, verificado en el código:
- Si la persona cambia el principal a un commit en el que `tareas/` estaba versionada en el código, git pisa sin decir nada los ficheros de `tareas/`, porque para el principal son ignorados (`/tareas/` en `exclude`).
- Hoy solo `status` lo nota, y a medias. `estado/lectura.rs:251` `local_de` lanza `status --porcelain` en la carpeta montada solo cuando la rama local va por detrás de lo leído (líneas 255-276), y cuenta `??` como cambio.
- `board` no lo mira: `tablero.rs:698` llama a `tablero_en(.., false)`.
- `doctor` tampoco lo mira.

Orden de construcción:
1. **Detección única en `estado`** (`estado/lectura.rs`), con dos funciones nuevas:
   - `pub(crate) fn carpeta_montada(git, principal, op) -> Result<Option<PathBuf>, Informe>`. Es la búsqueda que hoy está en `lectura.rs:260-262` y, copiada, en `roadmap/mod.rs:444-450`.
   - `pub fn cambios_sin_guardar(git, dir) -> Result<Option<SinGuardar>, Informe>`, con `SinGuardar { carpeta, borrados: Vec<String>, modificados: Vec<String> }`. Lanza `status --porcelain=v1 -z` en la carpeta montada y clasifica:
     - `D` en X o Y → borrado;
     - cualquier otra letra que no sea `?` → modificado;
     - `??` se ignora: es un borrador legítimo, p. ej. un fichero antes de `tc2 plan guardar`.
   - `None` si no hay carpeta montada o no hay borrados ni modificados. `git/puerto.rs:275-280` ya fija `GIT_OPTIONAL_LOCKS=0`, así que no toca el índice.
   - Se exporta en `estado/mod.rs:43`.
2. `local_de` (`lectura.rs:260-262`) y `roadmap/mod.rs:444` `carpeta_montada` pasan a llamar a `estado::carpeta_montada`. `local_de` conserva su semántica de `con-cambios`, porque ese aviso es otro: «no se podrá adelantar».
3. **Arreglo no destructivo.** Se construye en `estado` como función pura, `SinGuardar::arreglo(shell) -> String`, con `Shell::encadenar` y `Shell::comillas` (`instalacion.rs:213,192`), y lo usan las tres órdenes:
   - Con borrados: `git -C <carpeta> restore --worktree -- <borrados>`, como mucho 20 rutas. Recupera lo que falta en disco y no pisa nada.
   - Con más de 20 borrados, o con modificados: un paso de solo lectura, `git -C <carpeta> status`, para revisarlos.
   - Nunca `commit`, `add`, `clean`, `reset` ni `restore` de un modificado. Un `M` puede ser una edición a mano y restaurarlo no tiene vuelta.
4. **`doctor`**: `doctor/estado.rs` gana `pub(super) fn worktree(g, dir) -> Hallazgo`, hermano de `rama()` (línea 44), y se llama desde `doctor/mod.rs:385-387` entre `rama` e `instalacion`. Da:
   - `estado worktree ok` si no hay nada;
   - `estado worktree aviso motivo=cambios-sin-guardar borrados=N modificados=M arreglo=...`;
   - `estado worktree no-comprobado motivo=<del informe>` si `git status` falla (worktree prunable, gitdir movido). Un fallo aquí no tumba `doctor`: el `Err` se convierte en hallazgo, no se propaga con `?`.
5. **`status` y `board`** (decisión de Carlos):
   - `tablero_en` (`tablero.rs:446`) llama siempre a `estado::cambios_sin_guardar` y guarda el resultado en `Leido` como `sin_guardar: Option<SinGuardar>`.
   - `status_en` (línea 593) y `board_en` (línea 692) añaden al informe `tareas-sin-guardar=<borrados+modificados>` y un aviso a stderr con el arreglo, igual que hacen con `ya_no_tuyas` (líneas 634-640 y 711-717).
   - Si la detección falla, en `status`/`board` no se avisa ni se rompe la orden: es una lectura auxiliar, como `fechas_de_ramas` (línea 466, `unwrap_or_default`). El `no-comprobado` lo da `doctor`.
   - Mensaje nuevo en `i18n/catalogo/tablero.rs`, junto a `AVISO_TAREAS_CON_CAMBIOS` (línea 76): `AVISO_TAREAS_SIN_GUARDAR`, en es y en, con `{carpeta}`, `{borrados}`, `{modificados}` y `{arreglo}`.
6. **Guías**: `docs/guia.md` y `docs/guia.en.md` tienen 100 líneas y `tests/referencia.rs:150` fija `TOPE = 100`. El aviso se añade al final de la línea 97 («Si algo falla» / «If something fails») sin sumar líneas. Ejemplo: «No cambies el principal a un commit anterior a usar `tc2` con `tareas/` montado: git pisaría sus ficheros; `tc2 doctor`, `status` y `board` lo avisan y dicen cómo recuperarlos.» Restricciones verificadas en `tests/referencia.rs`:
   - sin `git -C` (línea 215);
   - sin un segundo bloque `>` (línea 273, `avisos <= 1`);
   - sin las marcas de migración de TASK-218 (líneas 405-411).

## Reutilizacion (Regla 4D)

- `crate::git::worktrees`: se reutiliza tal cual. Hoy lo usan `lectura.rs:260`, `roadmap/mod.rs:446`, `transaccion.rs:636` y `montaje.rs:270`.
- La búsqueda de la carpeta montada (`w.rama == Some(RAMA) && w.ruta.exists()`) está duplicada en `lectura.rs:260-262` y `roadmap/mod.rs:446-449`. Se unifica en `estado::carpeta_montada` y los dos sitios la llaman.
  - `transaccion.rs:636-655` `adelantar` no se toca: además de buscar, distingue los huérfanos y hace `prune`, y su bucle no es la misma operación.
- `local_de` (`lectura.rs:251`) no sirve tal cual por dos motivos:
  - solo mira cuando la rama va por detrás;
  - cuenta `??` y propaga con `?`.
  - Por eso se crea `cambios_sin_guardar` con otra semántica, y lo que comparten (la carpeta) se extrae, no se copia.
- `Shell::encadenar` y `Shell::comillas` (`instalacion.rs:213,192`) se usan para el arreglo, como `versionar` en `init/inventario.rs:754`.
- `Hallazgo`, `Estado::NoComprobado` y `.arreglo()` (`doctor/estado.rs`) se usan como en `rama()` e `instalacion()` (líneas 44-115). No hay módulo nuevo en `doctor`.
- El patrón de aviso con lista en `status`/`board` es el de `ya_no_tuyas` (`tablero.rs:634-640,711-717`), sin canal nuevo.

## Lo que el rol no cubrio

- Testing: no se lanzó un rol de testing. El plan de pruebas es de arquitectura.
- Riesgos: no se lanzó en esta parte. Reaprovecho lo verificado en el brainstorm de riesgos de TASK-210:
  - un arreglo que confirma la destrucción;
  - un `restore` que se lleva trabajo legítimo;
  - un `git status` que falla y tumba `doctor`;
  - el bloqueo del índice.
  - Este diseño los contiene, pero nadie ha revisado de nuevo los bordes de `status`/`board`, como un worktree que se monta a la vez que corre `board`.
- Dominio: no se lanzó. No se ha revisado si 20 rutas es buen tope ni el vocabulario del aviso para la persona.
- Contra los criterios:
  - El criterio 1 lo cubren los pasos 1 a 5.
  - El criterio 2, el paso 6. «Con el test de referencia.rs ajustado si aplica» se cumple con una aserción nueva, no subiendo el tope.
- Que el `develop` de la 0.16 versionara todo `tareas/` y no solo `ROADMAP.md` (suposición de TASK-210) no cambia el diseño: se detecta lo que haya.

## Riesgos aceptados y que los contiene

- Cada `doctor`, `status` y `board` hace un `worktree list` y un `status` más sobre `tareas/`. Se acepta: es una lectura local sin red.
- Un `M` legítimo (edición a mano) sale avisado y nadie lo restaura. Lo contiene un arreglo que solo restaura borrados y manda revisar los modificados con `git status`.
- Durante una transacción que adelanta `tareas/`, `doctor` puede ver un cambio pasajero. Se acepta: es un aviso y no bloquea.
- Contrato de salida nuevo: la línea `estado worktree ...` en `doctor` y la clave `tareas-sin-guardar=` en `status`/`board`. Lo contiene que sean líneas y claves nuevas: no cambia ninguna existente. La implementación comprueba que `tests/doctor.rs` no cuenta las líneas de `estado`.
- La guía no puede crecer (TOPE 100). Lo contiene alargar una línea existente; no se sube el tope.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 — `tests/doctor.rs`: con `tareas/` montado, se borra un `tarea.md` versionado, se modifica otro y se crea un `??`. `doctor` da `estado worktree aviso motivo=cambios-sin-guardar borrados=1 modificados=1`.
  - El arreglo contiene `restore` y la ruta borrada.
  - No contiene `commit`, `add`, `clean`, `reset` ni la ruta modificada o la nueva.
  - Tras ejecutar el arreglo, el borrado vuelve, el modificado y el `??` siguen como estaban y `doctor` deja de dar `restore`.
  - Mutación: quitar la llamada en `doctor/mod.rs` o tratar `??` como cambio lo pone rojo.
- C1 — `tests/tablero.rs`: el mismo estado (solo el borrado). `status` y `board --sin-plataforma` dan `tareas-sin-guardar=1` en `--json` y el aviso con el arreglo en stderr. Sin cambios, la clave no sale.
  - Mutación: no llamar a `cambios_sin_guardar` en `tablero_en` lo pone rojo.
- C1 — `tests/doctor.rs`: con la carpeta de `tareas/` registrada y borrada a mano (prunable) o con `git status` fallando, `doctor` da `estado worktree no-comprobado` y sigue con el resto de hallazgos.
  - Mutación: propagar el `Err` con `?` lo pone rojo.
- C2 — `tests/referencia.rs`, test nuevo `guias_avisan_de_no_volver_atras_con_tareas_montado`: en cada guía, el tramo de la última sección (`\n## ` hasta el aviso `>`) contiene `` `tareas/` `` y `tc2 doctor`. `guias_caben_en_el_tope_y_estan_enlazadas` sigue en verde con `TOPE = 100`.
  - Mutación: borrar la frase de una guía lo pone rojo.
- Solo la CI que toca: `cargo test -p tc2 --test doctor --test tablero --test referencia` y las unitarias de `estado`, con su propio `target`.

## Lo que necesita decision de una persona

- Aprobar el plan con `tc2 approve TASK-229`. Ninguna parte se implementa sin esa aprobación.
- Lo demás ya está decidido (ver la última sección).

## Troceo

No se trocea (TASK-210 ya se troceó). Pasa de 60 min (65), pero partirla crearía un disfraz:
- la detección, el arreglo y las tres órdenes comparten una función y un arreglo, y la decisión de Carlos es que el aviso salga en los tres sitios a la vez;
- una parte con solo `doctor` volvería a dejar sin aviso a `status`/`board`, lo que riesgos de TASK-210 ya marcó como disfraz.
- La guía son dos líneas alargadas.

## Decisiones de la persona

- Carlos, 2026-12-19, «lo recomendado»: TASK-210 se trocea en 210a/210b/210c y esta es la 210b.
- Carlos, 2026-12-19: el aviso del worktree de estado sale en `doctor`, `status` y `board`, no solo en `doctor`.
- Resuelto en automático con la opción más segura (Carlos pidió seguir siempre en automático):
  - Arreglo: solo restaura ficheros borrados (como mucho 20) y, para los modificados, solo un paso de lectura. Nunca confirma, nunca borra y nunca toca lo `??`. `doctor`, `status` y `board` no lo ejecutan.
  - Si la detección falla: `no-comprobado` en `doctor`; en `status`/`board`, sin aviso y sin romper la orden.
  - Guías: el aviso no usa la palabra «migración» ni ninguna marca de TASK-218. Dice «un commit anterior a usar `tc2`», que significa lo mismo y respeta que la migración no se enseña en lo público.
  - No se sube `TOPE = 100`: se alarga una línea existente.
