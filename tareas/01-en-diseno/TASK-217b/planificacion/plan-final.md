# Plan — TASK-217b: tc2 no actua en un proyecto sin migrar (parte b de TASK-217)

(El diseno de esta parte ya esta hecho en el plan de TASK-217, investigado
por un agente Plan de solo lectura y con las decisiones de Carlos; se vuelca
aqui la parte b en vez de relanzar el rol de arquitectura.)

## Enfoque propuesto

- **Status line vacia fuera del formato 2** (decision de Carlos 3A): `linea_en` (`crates/tc2/src/progreso/mod.rs:208-226`) devuelve cadena vacia si el `.taskcode/config.yml` del principal (`repo.comun.parent()`) no existe o `config::leer` da `Motivo::Formato`; con cualquier otro error se mantiene la linea de siempre. Sin subprocesos y con codigo de salida 0. Se ajusta el comentario de `progreso/mod.rs:17-18` («siempre una linea»).
- **El plugin de tc2 no declara hooks**: test que comprueba que no existe `plugin/hooks/` y que `plugin/.claude-plugin/plugin.json` no tiene la clave `hooks`. Hoy el plugin solo tiene `bin/` y `skills/`; el test lo fija.
- La status line de tc2 en el `.claude/settings.json` commiteado del proyecto migrado (decision 4A) la pone la tarea que migra cada proyecto (TASK-040 la primera), como la clave `enabledPlugins` (decision 2A); tc2 no escribe settings.

Duracion estimada: 25 min

## Reutilizacion (Regla 4D)

- Deteccion del formato 2: `config::leer` y `Motivo::Formato` (`config/mod.rs:379`), la misma que `doctor/entorno.rs:99` e `init/inventario.rs:93`.
- Tests de la status line: `crates/tc2/tests/progreso.rs` y sus fixtures de repo; los que esperan `SIN_TAREA` en repos sin config cambian de expectativa (R7 del plan de TASK-217).
- Lectura de `plugin.json`: `serde_json`, como los tests existentes del plugin si los hay (buscar antes de crear).

## Riesgos aceptados y que los contiene

- Cambia la salida de `tc2 estado` fuera del formato 2 (antes `tc2 · sin tarea en curso`, ahora vacia): solo afecta a quien la tenga a nivel de usuario; es lo decidido por Carlos.
- Un error de lectura de config distinto de `Formato` (p. ej. YAML roto en un proyecto de formato 2) mantiene la linea, para no esconder un proyecto de tc2 con la config danada.

## Plan de pruebas

- Criterio 1: `tests/progreso.rs`: `tc2 estado --stdin` con `cwd` en un repo 0.16 (config sin `formato: 2`) → stdout vacio y codigo 0; en un repo sin config → vacio y 0; en uno de formato 2 → `tc2 · sin tarea en curso`. (3 casos, 1-2 tests.)
- Criterio 2: un test que lee `plugin/` del repo: no existe `plugin/hooks/` y `plugin.json` no tiene `hooks`. (1 test.)
- Mutar cada test nuevo: quitar la puerta de formato 2 en `linea_en`; anadir `"hooks"` a una copia del JSON leido.

## Lo que necesita decision de una persona

Nada nuevo: las decisiones de TASK-217 (status line vacia fuera del formato 2; la del proyecto migrado y `enabledPlugins` las pone la tarea de migracion) cubren esta parte.
