# Informe de revision — TASK-170b (ronda 1)

- Commit revisado: f3cb0d2c15da377c95af335e1f74f7f14afacfc1
- Revisor: code-quality-reviewer (agente independiente, lectura estática de `git diff b07f9803..58c143f2`; sin ejecutar la suite)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md:278 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/tarea/cuerpo.rs:475 | implementacion |
| MEN-3 | MENOR | aceptado | docs/ci/revision-ia.md:269 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Comprobado y coherente: umbral `2.0.0` (adenda = `AUTORREVISION_4D_DESDE`; `2.0.0-rc.N`, `0.x` y no-semver no se exigen), formato de la línea y última línea manda, sha 7 a 64 hex minúscula, `N = 0` válido, orden de comprobación en `review` (antes del push), sha ancestro de la rama y ausente de `origin/<base>`, motivo `severidad-bajo-minimo-4d` idéntico en esquema, `MOTIVOS` (17) y doc, y colocado tras `id-repetido` y antes de `evidencia-incompleta` como dice el código. Los cuatro tests que cita la adenda existen.

### MEN-1 — F1-9 sigue diciendo "opcional (RF-22)" en dos filas sin remitir a la adenda
La adenda dice que `## Autorrevision` "deja de ser opcional (tabla de secciones de arriba; RF-22)", pero esas filas (`F1-9...md:278`, `| ## Autorrevision | 33 / 43 / 9 | opcional (RF-22) |`, y la de RF-22 en `:445`) no se tocan ni llevan nota. Quien lea solo la tabla concluye lo contrario. Tampoco se menciona en `docs/plan/REQUISITOS-FUNCIONALES.md` (RF-22). Una nota "(exigida desde la 2.0.0, ver adenda de TASK-170b)" en ambas filas lo cierra. Es la contradicción "sin decirlo" que pedía comprobar, atenuada porque la adenda sí la nombra.

### MEN-2 — la adenda dice "N entero sin signo", el lector acepta signo y decimales
`leer_linea_4d` (`cuerpo.rs:461-475`) solo rechaza si el carácter previo a las cifras es alfanumérico. `... -3 tests mutados` y `... 1.5 tests mutados` dan `mutados = 3` y `5` y pasan (previo `-` y `.`). Hallado por lectura del código, no ejecutado. Incidencia baja (la línea la escribe la persona o el orquestador), pero adenda y código no dicen lo mismo. Basta exigir que el previo sea espacio o inicio, o relajar la frase de la adenda.

### MEN-3 — "en el orden en que se comprueban" no es cierto del todo (heredado, la línea está tocada)
En `validar_uno` se comprueba `sin-evidencia` antes que `hallazgo-invalido` e `id-repetido`, pero la lista de `revision-ia.md:269`, el esquema y `MOTIVOS` los ponen después. El motivo nuevo está bien situado respecto al código real; el desajuste previo existe y esta tarea reescribe esa línea sin corregirlo.

## Regla 4D

- Duplicacion: cumple (`git::contiene` unifica la combinación `commit_de`+`es_ancestro` y la usan `reanudar` y la autorrevisión; `es_linea_4d`/`leer_linea_4d` y `Autorrevision4d` no duplican nada)
- Desviacion: MEN-1, MEN-2, MEN-3
- Diluvio: cumple
- Disfraz: cumple (la adenda cita tests que existen y comprueban lo que dicen)

## Lecturas fuera del contexto permitido

ninguna

Veredicto propuesto: aprobada-con-correcciones (solo MENORES, documentales o de borde; ninguno bloquea).

## Correcciones y decisiones (orquestador)

- MEN-1: aceptado: las filas :278 y :445 de F1-9 y RF-22 no remiten a la adenda; pulirlo queda aparte.
- MEN-2: corregido en 821c56d1: N con signo o decimal se rechaza. Mutante en rojo.
- MEN-3: aceptado: el orden de motivos de docs/ci/revision-ia.md ya era inexacto antes; corregirlo queda aparte.
