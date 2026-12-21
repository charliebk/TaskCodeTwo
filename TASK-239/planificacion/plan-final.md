# Plan final TASK-239: doctor da ok a la status line ya puesta

## Enfoque

- El hallazgo sale de `init::plan` (`crates/tc2/src/init/inventario.rs:405-418`), que por contrato no lee settings (`init/mod.rs:22-24`); lo traduce `doctor/estado.rs:138-148` (`de_accion`): `Pendiente` con motivo `pegar-a-mano` da `instalacion status-line aviso motivo=pegar-a-mano ruta=...`.
- El arreglo vive solo en `doctor`; `init` no cambia (su salida y su `--json` quedan igual). En `estado::instalacion` (`estado.rs:110-135`), tras mapear las acciones, el hallazgo `status-line` con `pegar-a-mano` se reevalua leyendo `settings.json` y `settings.local.json` de la carpeta `.claude` de `a.ruta` (la misma de la que `init` propone pegar).
- Resultado: si algun fichero tiene `statusLine.command.trim() == distribucion::STATUS_LINE`, `ok` con `ruta` del fichero; si ninguno, el hallazgo intacto con el texto exacto de hoy; si un fichero existe pero es ilegible o no es un objeto JSON, `no-comprobado motivo=<json-invalido|no-se-lee|ajustes-ajenos>`, sin hacer fallar doctor.

## Reutilizacion (Regla 4D)

- Reconocer «la de tc2»: `distribucion::STATUS_LINE` = `"tc2 estado --stdin"` (`crates/distribucion/src/lib.rs:45`), con la misma comparacion `cmd.trim() == STATUS_LINE` de `desinstalar/maquina.rs:496`; es lo que `init` pide pegar (`init/inventario.rs:413,415`) y lo que fija `progreso/mod.rs:575`. No se crea reconocedor nuevo. Otra orden (p. ej. `taskctl` de la 0.16) sigue dando `pegar-a-mano`; de esa se ocupa `legado status-line` (`doctor/legado.rs:45-51`).
- Leer el JSON: `inventario::json_de` (`inventario.rs:311-334`) ya usa `lectura::si_existe` + `serde_json` con los motivos `json-invalido` / `no-se-lee`, pero es privado y atado a `Acumulado`. Se extrae su nucleo a `pub(crate) fn leer_json(p: &Path) -> Result<Option<Value>, &'static str>` y `json_de` pasa a llamarlo. No se copia en `doctor`. `inventario.rs:563-605` (`ajustes`) acumula todo y no sirve; `desinstalar/maquina.rs:483-490` tiene otro flujo de errores y no se toca.
- Usos buscados de `status-line` / `pegar-a-mano` / `statusLine`: `init/inventario.rs`, `init/mod.rs`, `doctor/estado.rs`, `doctor/legado.rs`, `inventario.rs`, `desinstalar/*`, `tests/doctor.rs`, `tests/progreso.rs`; los de `legado` y `desinstalar` hablan de `taskctl` o de quitar y no se tocan.
- Nuevo: `status_line_puesta(carpeta_claude: &Path) -> Result<Option<String>, &'static str>` en `doctor/estado.rs`. `Lectura.status_line` (`inventario.rs:268`) da la efectiva e incluye `~/.claude` del usuario, que aqui no debe contar.
- Limites: `init` sigue sin leer settings; `doctor` ya depende de `inventario` (`legado.rs:18`), sin dependencia nueva ni ciclo.

## Orden de construccion

1. Extraer `leer_json` en `inventario.rs` y que `json_de` lo use (tests de `inventario.rs:1150` y `1271` siguen verdes).
2. `status_line_puesta` en `doctor/estado.rs`: objeto JSON y `statusLine.command` recortado igual a `STATUS_LINE`.
3. Enlazarla en `estado::instalacion` solo para la accion `status-line` con `pegar-a-mano`: encontrada → `ok` + `ruta`; no encontrada → hallazgo actual; error → `no-comprobado` con motivo.
4. Tests y aclarar la doc de `init/inventario.rs:400-404` (lo resuelve `doctor`).

## Lo que el rol no cubrio

- Riesgos finos (BOM, `statusLine` como cadena, symlinks, worktrees secundarios), plan de pruebas fino y reglas de negocio: no hubo esos roles. Criterio 1: pasos 2-3. Criterio 2: paso 3.

## Riesgos aceptados

- Reconocimiento estricto: una status line de tc2 con ruta absoluta o `.exe` sigue dando `pegar-a-mano`. Se acepta por coherencia con `desinstalar`; el aviso es conservador (nunca un `ok` falso).
- `ruta` en el `ok`: mismo formato que el `ok` actual de `Existe`.

## Plan de pruebas

- Unitarios en `doctor/estado.rs` con carpetas temporales (nunca `~/.claude`): `settings.json` con tc2 → `ok`; `settings.local.json` con tc2 → `ok`; sin ficheros → `pegar-a-mano` exacto; `statusLine` de `taskctl` → `pegar-a-mano`; JSON roto → `no-comprobado motivo=json-invalido`; raiz no objeto (`[1]`) → `no-comprobado motivo=ajustes-ajenos`. Criterio 1: 4 tests; criterio 2: 2 tests.
- Un caso en `crates/tc2/tests/doctor.rs`: doctor termina sin fallo con un settings ilegible, e `init --json` sigue dando `pendiente motivo=pegar-a-mano`.
- Ninguno pesado.

Duracion estimada: 40 min

## Decisiones (tomadas con lo recomendado, modo automatico)

- «Ajeno» = JSON valido que no es objeto: `no-comprobado motivo=ajustes-ajenos`. Una `statusLine` con otra orden sigue dando `pegar-a-mano`, porque tc2 no esta puesta y pegarla es la accion correcta.
- Se mantienen los motivos de `json_de` (`json-invalido`, `no-se-lee`) y se anade solo `ajustes-ajenos`.
- Supuestos a comprobar al implementar: que `a.ruta` es absoluta con su carpeta `.claude` hermana, y el texto exacto de `pegar-a-mano` ejecutando `tc2 doctor`.

## Alternativas descartadas

- Que `init::plan` lea los settings y devuelva `Existe`: rompe el contrato de `init/mod.rs:22-24` (C2 de TASK-028) y cambia la salida publica de `init`.
- Usar `inventario::leer(...).status_line`: mezcla `~/.claude` del usuario, contra el criterio.
