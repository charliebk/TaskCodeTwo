## Enfoque propuesto
Duracion estimada: 150 min (de la rama abierta al cierre con merge; senales: unos 10 ficheros de codigo previstos, 4 capas (huella, migrar/init, estado, doctor) mas 2 guias, 5 criterios)
1. (C)/(D) (arquitectura): `huella.rs` pasa a ser la unica regla de "misma linea"; `tc2 actualizar` escribe todas las `huella::LINEAS_*` en vez de solo `/tareas/`. El marcador `exclude_tareas` recuerda que lineas anadio y sigue leyendo el formato antiguo.
2. (D) versionar (arquitectura y riesgos): `init/inventario.rs::versionar` se parte en dos motivos: `sin-versionar` solo con `status --porcelain` no vacio, y otro (p. ej. `cambia-al-iniciar`) cuando `init` lo tocaria.
3. (A): hallazgo `estado worktree` en `doctor/estado.rs` (arquitectura). La deteccion sale de `estado/lectura.rs::local_de` y la comparten los dos. Separa `D`/`M` de `??` y degrada a `no-comprobado` si `git status` falla (riesgos).
4. Guias (`TOPE = 100` sin subir, condensando; arquitectura) y test de `revisado_en_ci` en finish sin tocar produccion (arquitectura).

## Reutilizacion (Regla 4D)
- `huella::LINEAS_EXCLUDE`/`LINEAS_GITIGNORE` — `huella.rs:88,92`. Las usan `init/aplicar.rs:33,230`, `init/inventario.rs:114,155` y `desinstalar/proyecto.rs:160,313`; se suman `migrar/aplicar.rs:26,105,665` (se borra `EXCLUDE_TAREAS`) y `migrar/historia.rs:193`.
- Regla de linea: se mueve `init/inventario.rs:33,42` (`faltan`, `misma_linea`) a `huella`. Sustituye a `git/rama.rs:268` `tiene_linea`, al `matches!` de `migrar/historia.rs:196` y a `desinstalar/proyecto.rs:313`. `git/rama.rs:274` `sin_lineas` usa el mismo normalizador.
- Hueco 4D (lo vio el unificador al buscar usos; no lo trae ningun rol): `estado/montaje.rs:242,312` tambien escribe `/tareas/` en exclude con `excluir`. Entra en la unificacion o se justifica en el plan de la parte.
- Nuevo: `estado::montada_con_cambios`, sacada de `estado/lectura.rs:251` `local_de` (lineas 260-273). `transaccion.rs:629` `adelantar` reutiliza la busqueda de la carpeta montada. No vale `local_de` tal cual porque solo calcula `con-cambios` cuando la rama local va por detras y propaga el error con `?` (riesgos).

## Desacuerdos entre roles, y como se resuelven
- Lo que contiene el `arreglo=` de (A) — arquitectura: no lo concreta / riesgos: solo restaurar desde la rama, nunca confirmar y nunca proponer borrar lo `??` — gana riesgos. Es la opcion segura que se pidio: el arreglo nunca confirma ni borra, enumera los ficheros afectados y doctor no lo ejecuta.
- Que cuenta como "con cambios" — arquitectura: cualquier `status --porcelain` no vacio / riesgos: separar `D`/`M` (versionado pisado) de `??` (borrador legitimo) — gana riesgos. Tratar un borrador de `tareas/TASK-x/` como dano empuja a perderlo.
- Error de `git status` en `tareas/` — arquitectura: `Result<_, Informe>` propagado / riesgos: degradar a `no-comprobado` — gana riesgos. Un worktree prunable no debe tumbar todo `doctor`.
- Bloqueo del indice — arquitectura: anadir `--no-optional-locks` / riesgos: el puerto ya fija `GIT_OPTIONAL_LOCKS=0` (`git/puerto.rs:275-280`) — gana riesgos. No se anade nada; la implementacion lo comprueba.
- Alcance del aviso (A) — arquitectura: solo `doctor` / riesgos: tambien `status`/`board`, o es un disfraz — gana arquitectura en esta tarea, porque el criterio 2 solo pide `doctor`. La ampliacion sube a decision humana (ultima seccion).
- `tareas` sin barra igual a `/tareas/` — arquitectura lo anticipa con dominio (`migrar` dice si, `init` dice no) / riesgos: solo pide una regla unica — se impone el criterio estricto de `init` (`misma_linea`). Lo manda la instruccion de no relajar los avisos de exclude/gitignore.
- Linea `/.taskcodetwo/worktrees/` redundante si `.gitignore` trae `/.taskcodetwo/` — arquitectura: "lo decide dominio" / riesgos: quitar lineas de `LINEAS_*` es un disfraz y `init` dejaria de escribirlas — gana riesgos: `LINEAS_*` no cambia. El rol de dominio no se lanzo: por complejidad media se lanzan 2 roles (peticion).

## Riesgos aceptados y que los contiene
- Los avisos (C)/(D) son ciertos segun `LINEAS_*`; no son falsos positivos (riesgos). Lo contiene que la migracion escriba todas las lineas, no relajar el juez.
- Repos ya migrados (Topoplanet, TaskCodeTwo) siguen avisando hasta `tc2 init` (riesgos). Lo contiene un `arreglo=` que lo diga.
- Anadir `/.taskcodetwo/` al `.gitignore` versionado exige un PR en cada proyecto (riesgos). Se acepta: el arreglo lo dice y doctor no lo escribe.
- Cambia el contrato de salida: el motivo nuevo de `versionar` rompe a quien lo filtra, p. ej. `tests/init.rs:978` (riesgos), y sale tambien en `tc2 init` (arquitectura). Lo contiene ajustar esos tests y la status line en la misma parte.
- El restore de un `M` pisa ediciones a mano en `tareas/` (riesgos: lo restaurado no tiene vuelta). Lo contiene que el arreglo liste los ficheros antes y que doctor nunca lo ejecute.
- Cambia el formato persistido del marcador de `actualizar` (arquitectura). Lo contiene un test que lee un marcador antiguo y deshace bien.
- Cada `doctor` hace un `worktree list` y un `status` mas (arquitectura). Se acepta.
- Suposicion no verificada: que a Topoplanet le falten exactamente `/.taskcodetwo/worktrees/` y `/.taskcodetwo/` (los dos roles). Mirar su `.git/info/exclude` y `git show develop:.gitignore` antes de fijar el test.
- Suposicion no verificada: que un BOM no explique (C), porque `trim` quita `\r` pero no el BOM (riesgos). Si lo explica, el fix es distinto: mirarlo en el mismo paso.
- Suposicion no verificada: que el `develop` de la 0.16 versionara todo `tareas/` y no solo `ROADMAP.md` (riesgos), y que el test de finish se monte con plataforma `Nada` sin costura nueva (arquitectura).

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; el criterio 1 usa 3):
- C1: un proyecto migrado con `tc2 actualizar` (estado Topoplanet, sin `start`) da ok en exclude, gitignore y versionar — repo temporal con `.gitignore` versionado — volver a escribir solo `/tareas/` lo pone rojo — arquitectura y riesgos
- C1: `versionar` con `git status` limpio no dice `sin-versionar` aunque falte una linea — `tests/doctor.rs` — volver a `los_toca || sin_versionar` lo pone rojo — arquitectura y riesgos
- C1: un marcador antiguo de `actualizar` se lee y la vuelta atras no deja lineas — `tests/actualizar_proyecto.rs` — ignorar el formato viejo lo pone rojo — arquitectura
- C2: un fichero borrado en el worktree de estado da `estado worktree aviso` con un arreglo sin `commit`, `add` ni `clean` — `tests/doctor.rs` con worktree montado — quitar la llamada lo pone rojo — arquitectura y riesgos
- C2: solo `??` no propone restaurar, y un fallo de `git status` da `no-comprobado`, no tumba doctor — `tests/doctor.rs` — tratar `??` como `D` lo pone rojo — riesgos
- C3/C4: las guias contienen el aviso del principal y el Atajo con merge en `modo_revision: local` — `tests/referencia.rs` (`TOPE = 100`) — borrar la frase lo pone rojo — arquitectura
- C5: informe Ci verde guardado, tarea en-revision y plataforma `Nada` cierra — tests de `finish` (`terminar/mod.rs:452-456`) — anular el atajo lo pone rojo — arquitectura (criterio literal)

## Troceo
- TASK-210a (75 min): C1. Regla unica en `huella`, `actualizar` escribe todas las `LINEAS_*` con su marcador compatible, `versionar` con dos motivos. Antes, verificar Topoplanet y el BOM.
- TASK-210b (50 min): C2 y C3. `montada_con_cambios`, hallazgo `estado worktree` con arreglo no destructivo, aviso en las dos guias.
- TASK-210c (25 min): C4 y C5. Atajo de las guias y test de `revisado_en_ci`. Toca las mismas guias que 210b, asi que va despues.

## Lo que necesita decision de una persona
- Si el aviso de (A) sale tambien en `status`/`board`. Riesgos dice que sin eso es un disfraz; los criterios solo piden `doctor`. Es ampliar el alcance, y eso no lo decide quien consolida.
- Si C1 se cumple con "migracion nueva da ok y la ya migrada avisa con arreglo" o si Carlos esperaba ok en el Topoplanet actual sin tocarlo. Esto ultimo exigiria relajar los avisos, que esta prohibido. El enunciado los llama falsos y los dos roles dicen que son ciertos.
- Aprobar el plan entero y el troceo con `tc2 approve`. Ninguna parte se implementa sin esa aprobacion.
