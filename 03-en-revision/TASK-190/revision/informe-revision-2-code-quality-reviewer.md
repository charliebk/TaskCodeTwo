# Informe de revision — TASK-190 (ronda 2)

- Commit revisado: a02a50260c17d2473f19a9968ba72c99ede09fbb
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/verificar.rs:954-1012 (`una_confianza_antigua_con_cierre_vacio_ya_no_vale`) | implementacion |
| MEN-1 | MENOR | corregido | docs/ci/verificacion-reutilizable.md:454-456 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/i18n/catalogo/verificacion.rs:37-40 y crates/tc2/src/confianza/mod.rs:241-245 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**Verificacion ejecutada.** Clon propio en `AppData\Local\pruebas-claude\taskcodetwo\task-190-r2-cal`
(codigo identico a a02a5026; la rama solo cambia `tareas/` entre ambos commits). Windows 11, Rust 1.100.0.

- `tc2` lib: 747 pasan, 0 fallan, 2 ignorados (ejecucion completa).
- `tc2` tests `verificar`: 19 pasan, 1 ignorado. `seguridad`: 6 pasan, 0 fallan.
- Resto de binarios de integracion (p. ej. `actualizar_cli`) no completados: en este entorno se quedan colgados (`tc2 actualizar --cli` no termina). No tiene relacion con el diff, pero **no esta verificado**.

### IMP-1 — reabierto: el test solo discrimina en Windows

La correccion de la ronda 1 usa `cierre::huella` real, y eso se verifica: en Windows, quitar la regla de
`estado` (`src/confianza/mod.rs:204`) pone el test en rojo (`codigo Some(0)` en vez de `Some(3)`).

El fallo sigue en las demas plataformas. Reproducido forzando la rama no-Windows en el clon (`cfg!(windows)`
a falso en `tests/verificar.rs`, orden `sh chequeo`) y quitando la regla de `estado`: el test sigue en verde.
Motivo: en `sh chequeo` el cierre real esta vacio (el token `chequeo` no lleva `.` ni `/`), pero el almacen que
escribe el test incluye `chequeo`. La huella no coincide y el resultado `cambiado` sale por desajuste, no por
la regla nueva. El comentario del test (`en sh entra chequeo`, lineas 966-969) es falso.

En Linux y macOS, donde corre la CI, la regla nueva de `estado` no tiene ningun test que la proteja. Es una
proteccion sin test que se ponga rojo al quitarla (IMPORTANTE).

Arreglo sugerido: que la entrada antigua se construya con el cierre que calcula la funcion real
(`cierre::calcular` sobre el mismo repo) en todas las plataformas, o usar una orden que nombre un fichero con
extension en las dos. Y corregir el comentario.

### MEN-1 — parcial

Corregido: la tabla de estados y "Limites" describen `sin-ejecutable`, `cierre-vacio`, `globs-sin-ficheros` y el paso
de una entrada antigua a `cambiado`. Las rutas de ejemplo son ciertas (`sh chequeo README.md` da
`sin-ejecutable`, como comprueba el criterio 1).

Pendiente:
- Lineas 454-456: sigue diciendo «los scripts versionados que nombra» para la orden. `cierre.rs:298-300` entra
  todo fichero versionado que la orden nombre (p. ej. `tools\check.exe`).
- No se ha anadido la nota de enmienda en ADR F1-8, decision 5 (recomendada en la ronda 1).

### MEN-2 — corregido

El mensaje `CIERRE_VACIO` ya dice que `confianza_incluye` no casa con ningun fichero, y `confiar` adjunta
`globs-sin-ficheros`. Comprobado por mutacion: quitar esa lista pone rojo
`una_orden_sin_ficheros_no_se_confia_salvo_con_confianza_incluye` (`verificar.rs:910`).

### Nuevos hallazgos de la correccion

Ninguno CRITICO ni IMPORTANTE. Revisadas por lectura las dos ramas de `insuficiente` (en `estado` y en `confiar`)
y `nombra_ejecutable`, que usa las mismas reglas de `candidatos` que `cierre::calcular`.

## Regla 4D

- Duplicacion: cumple (la formula de la huella ya no se copia en el test; se usa `cierre::huella`).
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: IMP-1 (en la rama no-Windows, el test pasa sin la regla de `estado`).

## Lecturas fuera del contexto permitido

- `~/.claude/plugins/.../skills/task-workflow/revision.md` (0.23.0): reglas comunes de la revision (rondas, Regla 4D, clasificacion). Motivo: la skill manda leerla antes de revisar.
- `tareas/03-en-revision/TASK-190/planificacion/`: no leida. No hace falta para verificar los tres hallazgos.
