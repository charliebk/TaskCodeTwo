## Enfoque propuesto, con rutas y nombres concretos
- **(C)/(D): la causa es de forma, no de lectura.** Hay un juez y varios escritores que exigen cosas distintas. El juez es `doctor`, que en `crates/tc2/src/doctor/estado.rs::instalacion` reutiliza `init::plan`. `init` exige `huella::LINEAS_EXCLUDE` = [`/.taskcodetwo/worktrees/`, `/tareas/`] y `huella::LINEAS_GITIGNORE` = [`/tareas/`, `/.taskcodetwo/`]. Los escritores:
  - `tc2 actualizar` solo escribe `/tareas/`: `migrar/aplicar.rs:26` `EXCLUDE_TAREAS` y `migrar/historia.rs:193` `con_tareas_ignoradas`.
  - `start` añade la línea de worktrees a `exclude` más tarde, cuando hace falta (`git/rama.rs:234` `excluir_worktrees`).
  - Con una sola línea que falte, `init` devuelve `Decision::Crea`, y `doctor` (`de_accion`) lo convierte en «falta».
- **(D) versionar:** `init/inventario.rs:735` `versionar` dispara `sin-versionar` con `los_toca || sin_versionar`. Basta que a `gitignore` le falte una línea para que diga «sin versionar» aunque `git status` esté limpio: falso positivo encadenado. Propuesta: dos motivos dentro de `versionar`: `sin-versionar` solo cuando `status --porcelain` no está vacío; otro (p. ej. `cambia-al-iniciar`) cuando `init` lo tocaría. `doctor` los muestra tal cual.
- **Una sola fuente de las líneas y de cuándo dos son la misma regla**, en `crates/tc2/src/huella.rs` (p. ej. `pub fn faltan(texto:&str, lineas:&[&str]) -> Vec<String>`), que sustituye a `init::inventario::faltan` y `misma_linea`. `migrar` la usa con `LINEAS_*` en vez de `EXCLUDE_TAREAS` y su `matches!`. Qué líneas son obligatorias lo decide dominio; la forma se define una vez.
- **(A): hallazgo nuevo `estado worktree`** en `doctor/estado.rs`, hermano de `rama()`: aviso con arreglo cuando `tareas/` está montada y `git status --porcelain` no sale vacío. La detección se saca de `estado/lectura.rs:260-273` (`local_de` ya calcula `con-cambios`, solo cuando la rama local va por detrás) a `pub(crate) fn montada_con_cambios(git, principal) -> Result<Option<PathBuf>, Informe>` en `crates/tc2/src/estado/`. `local_de` y `doctor` la llaman.
- **Guías:** `docs/guia.md` tiene 100 líneas y `tests/referencia.rs:150` fija `TOPE = 100`. El aviso de (A) y la corrección del «Atajo» caben solo condensando. No se sube el tope.
- **Test de `revisado_en_ci`:** en los tests de `finish`, sin tocar producción; rama `terminar/mod.rs:452-456` (informe `Ci` verde ya guardado, vuelve sin conectar).
- **Descartada (juzgar con `git check-ignore`):** mezcla fuentes (`.gitignore`, `exclude`, `core.excludesFile`), un proceso git por ruta, y rompe «doctor e init no discrepan» (`doctor/estado.rs:13`).
- **Descartada ((A) en `init::plan` con `Decision::Persona`):** `init` opinaría sobre la salud del estado y saldría en `tc2 init`.

## Qué se extiende y qué se crea
- Se extiende `init/inventario.rs::versionar`: dos motivos.
- Se extiende `huella.rs` con la regla de líneas equivalentes; unifica la duplicación (4D) de `init/inventario.rs:42` `misma_linea`, `git/rama.rs:268` `tiene_linea`, `migrar/historia.rs:196` `matches!` y `desinstalar/proyecto.rs:315`. `git/rama.rs:274` `sin_lineas` conserva su regla de borrado con el mismo normalizador.
- Se extienden `migrar/aplicar.rs` y `migrar/historia.rs`: usan `huella::LINEAS_*`, se borra `EXCLUDE_TAREAS`. El marcador `exclude_tareas` (`aplicar.rs:105`) tiene que recordar qué líneas añadió, o la vuelta atrás dejaría alguna.
- Se crea `estado::montada_con_cambios`, sacada de `local_de`; `estado/transaccion.rs:638` (`adelantar`) reutiliza al menos la búsqueda de la carpeta montada.
- Se crea el hallazgo `estado worktree` en `doctor/estado.rs`, llamado desde `doctor/mod.rs` junto a `rama`.
- No se crea módulo nuevo de `doctor` ni comprobador de `.gitignore` aparte.

## Límites que cruza
- Contrato de `doctor`: línea nueva `estado worktree aviso motivo=... arreglo=...` y nuevo motivo de `instalacion versionar` (afecta a `tests/doctor.rs` y a la status line si filtra por motivo).
- Contrato de `init`: el nuevo motivo de `versionar` aparece también en `tc2 init` (misma `Accion`).
- `doctor` solo lee: `git status` puede refrescar el índice de `tareas/`; usar `--no-optional-locks`.
- Marcador de `tc2 actualizar`: si guarda varias líneas cambia su formato persistido; los antiguos tienen que seguir leyéndose.
- Dependencias: `migrar` e `init` dependen de `huella`; `doctor` de `estado`. Sin ciclos.
- Coste: (A) añade un `worktree list` y un `status` sobre `tareas/` a cada `doctor`.

## La decisión de diseño que más preocupa
- Dónde se define qué línea es obligatoria: hoy `init` (`LINEAS_*`), `actualizar` (solo `/tareas/`) y `start` (worktrees). Arreglar solo el juez hace discrepar `init` y `doctor`; arreglar solo `actualizar` deja avisando a Topoplanet ya migrado. Posición: un único conjunto en `huella`, usado por los tres escritores y el juez. `/.taskcodetwo/worktrees/` en `exclude` es redundante si `.gitignore` ya trae `/.taskcodetwo/`: lo decide dominio.
- Suposición no verificada: que en Topoplanet falten exactamente `/.taskcodetwo/worktrees/` y `/.taskcodetwo/` (deducción del código); mirarlo antes de fijar el test. TaskCodeTwo sí tiene las cuatro líneas.
- Suposición no verificada: que el test de `finish` se monta con la plataforma `Nada` sin costura nueva.
- Desacuerdo previsto con dominio: si `tareas` sin barra inicial equivale a `/tareas/` (hoy `migrar` dice que sí e `init` que no).
