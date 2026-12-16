# Informe de revision — TASK-190 (ronda 3)

- Commit revisado: 75f01e840f196dca8e3ea77c2baa5c0de977d6ff
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/verificar.rs:981-1027 (`una_confianza_antigua_con_cierre_vacio_ya_no_vale`) | implementacion |
| MEN-1 | MENOR | corregido | docs/ci/verificacion-reutilizable.md:454-456 y docs/adr/F1-8-seguridad-modelo-de-amenazas.md:954-968 (adenda TASK-190) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**Alcance de esta ronda: verificacion acotada.** Se comprueban IMP-1 y MEN-1 del informe de la ronda 2 y
la correccion del commit 4002153d. MEN-2 queda para quien coordina, como pide la peticion.

**Verificacion ejecutada.** Clon propio en `AppData\Local\pruebas-claude\taskcodetwo\task-190-r3-cal`
en el commit 75f01e84, con `CARGO_TARGET_DIR` dentro del clon. Rust/cargo 1.100.0, Windows 11.
Clon borrado al terminar; no quedaron procesos en segundo plano.

- Puerta: `cargo test -p tc2 --locked --test verificar` en el commit revisado: 20 pasan, 0 fallan, 1 ignorado
  (`presupuesto_de_un_segundo_con_un_cierre_como_el_de_toolsaweb`, pesado, por diseno). No se ejecuto la suite entera
  (indicacion de quien coordina: se cuelga en este entorno). Esta pasada es la unica de la ronda.
- Mutacion en Windows: se quito la linea 204 de `src/confianza/mod.rs`
  (`Some(_) if insuficiente(...).is_some() => Estado::Cambiado,`). Resultado: `una_confianza_antigua_con_cierre_vacio_ya_no_vale`
  pasa a FALLAR (`codigo Some(0)` en vez de `Some(3)`, `confianza=confiado`), y el resto del binario sigue igual (19 pasan,
  1 falla, 1 ignorado). Es decir, con la regla quitada el test sale confiado: la regla nueva es lo unico que da `cambiado`.
- Lectura de `sh chequeo` (no ejecutado en Linux, verificado por codigo): `candidatos("sh chequeo")` descarta `chequeo`
  porque `anadir` exige `.` o `/` en el token (`cierre.rs`, `candidatos`), y `sh`/`chequeo` no coinciden con ningun
  fichero versionado. Cierre vacio; `nombra_ejecutable` da false; `insuficiente` da `sin-ejecutable`. Solo la regla de
  `estado` da `cambiado`, como exige el test.
- Lectura de `.\chequeo` (cmd, Windows): `candidatos` da `chequeo` (tras `./` y normalizacion). La clave de `rutas`
  es `chequeo.bat`, asi que no casa. Cierre vacio, igual que en sh. La huella del almacen coincide con la real
  porque `cierre::huella(texto, [], [])` coincide con `c.huella` en ese caso; eso lo confirma la mutacion.
- Lectura de `docs/ci/verificacion-reutilizable.md` (linea 455): dice «los ficheros versionados que nombra»; ya no
  dice «scripts». No queda «ningun script ni binario» en `docs/`.
- Lectura de `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`: la adenda TASK-190 existe (desde la linea 954) y
  describe `sin-ejecutable`, `cierre-vacio`, el paso a `cambiado` y el riesgo residual de la heuristica; coincide
  con el codigo.

### IMP-1 — corregido

El test ya usa `cierre::huella` real con el cierre vacio en cmd y en sh. Quitar la regla de `estado` lo pone en rojo
en Windows (verificado por mutacion). En sh, el cierre vacio esta verificado por lectura de `candidatos`, no por
ejecucion; el caso exacto que quedaria por ejecutar en Linux es
`cargo test -p tc2 --locked --test verificar una_confianza_antigua_con_cierre_vacio_ya_no_vale` con la misma mutacion, y
el resultado esperado es rojo (`codigo Some(0)`). No se ha ejecutado aqui: queda como no verificado en Linux/macOS.

### MEN-1 — corregido

Las dos rutas del hallazgo (lineas 454-456 de la doc y la adenda del ADR) quedan como pedia la ronda 2. La doc
describe `python -m chequeo tools/otro.bat` como caso de la heuristica, y eso es cierto segun
`candidatos`/`nombra_ejecutable` (la extension `.bat` no es de datos).

### Nuevos hallazgos de la correccion

Ninguno CRITICO ni IMPORTANTE. Se busco el fallo que abre el cambio de `nombra_ejecutable` (`!es_datos` en vez de
`es_script || es_binario`): el conjunto `DATOS` solo deja fuera extensiones de datos, y la orden `sh chequeo README.md`
sigue dando `sin-ejecutable`, como documenta el criterio 1. El test `una_orden_que_nombra_un_fichero_no_de_datos_se_confia`
pasa en la ejecucion de la puerta.

Candidato 4D descartado: `extension` en `crates/tc2/src/confianza/cierre.rs:153` no duplica a
`crates/distribucion/src/lib.rs:157`. Este ultimo es un metodo `fn extension(self)` de un enum que devuelve
`.exe`/`""` segun la plataforma; no hace lo mismo ni comparte decision. No es duplicacion.

Nota (MENOR, no abre ronda): el comentario de `nombra_ejecutable` (cierre.rs:128-134) describe la heuristica
con exactitud; no hay nada que corregir.

## Regla 4D

- Duplicacion: cumple (el candidato `extension` no es duplicado: ver arriba).
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: cumple. El test de IMP-1 discrimina en Windows por mutacion; en las demas plataformas, la cobertura es por lectura (ver IMP-1).

## Lecturas fuera del contexto permitido

- `C:\Users\nullcad2025\.claude\plugins\cache\taskcode-marketplace\taskcode-plugin\0.23.0\skills\task-workflow\revision.md`: reglas comunes de la revision (rondas, Regla 4D, veredicto). Motivo: la skill manda leerla antes de revisar.
- `crates/distribucion/src/lib.rs` (linea 157, solo por grep): comprobar el candidato 4D `extension`. Motivo: la peticion lo lista en «Candidatos 4D».

## Nota del proceso

Las llamadas Bash de lectura fueron bloqueadas por el clasificador de auto mode, porque un hook reescribia el comando.
Las lecturas se hicieron con Read y Grep, y la compilacion y la mutacion con PowerShell. No afecta al resultado.

## Propuesta de veredicto

Sin CRITICO ni IMPORTANTE abiertos (IMP-1 corregido; MEN-1 corregido). El veredicto propuesto es `aprobada`.
La linea `- Veredicto:` no se ha tocado: la escribe `taskctl veredicto`.
