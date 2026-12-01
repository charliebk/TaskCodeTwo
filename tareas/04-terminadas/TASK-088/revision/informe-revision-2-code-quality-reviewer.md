# Informe de revision — TASK-088 (ronda 2)

- Commit revisado: edc30cd5c2bf5f358955e24768bc5d2149bb2cc0 (HEAD de la rama; el codigo es el de 9bdd4371, el ultimo commit solo anade la peticion)
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/mod.rs:206 | implementacion |
| IMP-2 | IMPORTANTE | aceptado | crates/tc2/src/lote/mod.rs:383 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/progreso/lote.rs:244 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Puerta y suite (en un clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-088-r2-calidad`, rama de la tarea, `CARGO_TARGET_DIR` propio, clon borrado al terminar):
`cargo test -p tc2 --lib -- progreso estimacion lote` = 62 ok, 0 fallos, 1 ignorado (EXIT 0).
No he corrido linter, ni la suite entera, ni `--test lote` (la peticion lo excluye por su coste).

Estado de los pendientes de la ronda 1:

- IMP-1 (reanudar tras parar): **abierto**. La correccion cubre solo el caso estrecho (paso `tarea` con resultado `ok` y fichero ausente). Ver el detalle abajo.
- IMP-2 (protecciones sin test): **abierto**. Las ramas de la funcion pura ya estan cubiertas; el cableado de `con_progreso` no.

### IMP-1 — Reanudar tras parar sigue sin reescribir el progreso durante la mayor parte de la tarea

`que_progreso` (lote/mod.rs:188-196) solo reescribe en un paso `tarea` cuando el resultado es `ok`
(`_ if !ok => QueProgreso::Nada`, lote/mod.rs:206). Pero el camino normal de una tarea en curso
devuelve `Esperando`, no `ok`:

- `auto` delega en un agente (`delegar`, auto/mod.rs ~285-300): el informe sale con
  `Resultado::Esperando` y `accion=continuar`, asi que `tras_auto` lo deja seguir.
- `tarea()` (lote/mod.rs ~491-500) construye la linea de la etapa `tarea` con ese mismo `Esperando`.
- `con_progreso` llama a `que_progreso("tarea", ok=false, ...)`, que devuelve `Nada`.

Traza: tras un `parar` (que borra el fichero) y una reanudacion, las etapas `tarea` que delegan o
esperan el check no escriben, y el lote desaparece de la status line hasta el primer `ok` (la
integracion de la tarea). Es el mismo sintoma de la ronda 1 («toda la tarea en curso»).

La aserción unitaria `assert_eq!(que_progreso("tarea", false, nunca), QueProgreso::Nada)`
(lote/mod.rs ~691) fija esa decision: ni siquiera el test del diff la discute.

Segundo caso, del reintento de `progreso=no-escrito`: el reintento solo ocurre si el fichero
**falta** (`hay_lote` = false). Si el fallo fue al escribir sobre un fichero existente, la escritura
atomica (escritura.rs:34 y siguientes) deja el anterior, y si el fallo fue al borrar en `parar`, el
fichero viejo sigue. En ambos casos `existe` es verdadero y `que_progreso` devuelve `Nada`: el dato
anterior se queda en la status line hasta el siguiente `integrar`. El ADR (adenda de F1-17, linea
«reintentar un `progreso=no-escrito`») promete lo contrario.

Reproduccion: no ejecutada de extremo a extremo (el E2E de la ronda 1 costaba 7 min y no se repite).
Reproducido por traza de codigo y por la aserción unitaria citada. Caso exacto a ejecutar: lote de 2
tareas, `correr(.., Some("reservar"))`, borrar el progreso con `progreso::quitar_lote`, luego un
`correr(&p, 1, None)` con la tarea en `Esperando`; `linea_en` debe contener «lote noche» y hoy no lo contiene.

Correccion sugerida: escribir tambien cuando el resultado es `Esperando` (no `Rechazada` ni `Parar`),
y, para el reintento, comprobar la validez del fichero existente (no solo su presencia) o reintentar
la escritura tras un `no-escrito` aunque exista el fichero.

### IMP-2 — El cableado de `con_progreso` no tiene ningun test que se ponga rojo

El test nuevo `que_progreso_tras_cada_paso` prueba la funcion pura. Los mutantes sobre ella son rojos:

| Mutante | Donde | Resultado |
|---|---|---|
| M1: quitar `parar` del brazo de borrado | `que_progreso`, lote/mod.rs:205 | **rojo** (1 fallo, `que_progreso_tras_cada_paso`) |
| M2: quitar `integrar` del brazo de escritura | `que_progreso`, lote/mod.rs:207 | **rojo** (1 fallo, `que_progreso_tras_cada_paso`) |

Pero el cableado en `con_progreso` (lote/mod.rs:383-400) no esta cubierto por `--lib`:

| Mutante | Donde | Resultado |
|---|---|---|
| M3: el borrado no borra (`quitar_lote(...)` cambiado por `true`) | `con_progreso`, lote/mod.rs:~394 | **verde** (2 ok) |
| M4: la escritura no escribe (`escribir_progreso(recien)` cambiado por `true`) | `con_progreso`, lote/mod.rs:~391 | **verde** (2 ok) |

M3 y M4 son exactamente los fallos de la ronda 1 que pedian cubrir: un `parar` que deja el lote en
la status line, y una integracion que no actualiza los recuentos. En la ronda 1, el E2E `tests/lote`
(T3) quedo verde con el mismo cableado (`sin escritura en integrar + sin borrado en parar`); el
cableado no ha cambiado, asi que T3 sigue sin cubrirlo (evidencia de la ronda 1, no reejecutada aqui).
Correccion: un test unitario del cableado (o el E2E corto) que compruebe el fichero tras `parar`
y tras `integrar` a traves de `lote_en`, o extraer tambien la decision de escritura de `con_progreso`
a una funcion pura con su test.

### MEN-3 (nuevo, introducido por la correccion de MEN-2) — El aviso de antiguedad se quita tambien para la parte de siguientes

`tramo` (progreso/lote.rs:244) ahora omite `(dato de hace N min)` cuando hay `restante_actual` en
vivo: `if restante_actual.is_none() && ahora.saturating_sub(p.calculada) ... > UMBRAL_MIN`. El
motivo (los recuentos valen hasta el siguiente limite de tarea) es cierto para `tarea P de T` y
`faltan F`, pero la hora de fin usa ademas la suma remuestreada de las **siguientes**, calculada en
el momento del fichero del lote. En el flujo normal ese fichero se escribe al empezar la tarea
(`reservar`/`integrar`), asi que esa suma puede tener horas sin que la linea lo diga. Es el mismo
dato que el aviso queria señalar. La ADR documenta la decision (adenda, «sin restante en vivo»), por
eso lo dejo como MENOR: el autor debe decidir si el aviso debe quedarse para la parte de siguientes.

## Regla 4D

- Duplicacion: sin hallazgos nuevos. `json_de` de progreso/fichero.rs comparte nombre con `json_de` de inventario.rs y de tests/progreso.rs, pero son funciones distintas (lectura de fichero, constructor de JSON de prueba): no hay la misma decision escrita dos veces. `QueProgreso`/`que_progreso` y `integradas_con`/`integradas_en` se parecen, pero no duplican decisiones.
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: IMP-2 (cableado de `con_progreso` sin test que lo discrimine). La aserción `que_progreso("tarea", false, nunca)` fija una decision discutible (IMP-1), no un disfraz.

## Verificacion de la ronda 1 (resumen)

- IMP-1: abierto (parcial; ver arriba).
- IMP-2: abierto (funcion pura cubierta, cableado no).
- MEN-1 (`json` duplicado): corregido. `json_de` compartido en progreso/fichero.rs, usado por `ProgresoLote::json`.
- MEN-2 (aviso de antiguedad): corregido en lo pedido, pero la correccion abre MEN-3.

Lo que no he comprobado en esta ronda (declarado): el t2 de estimar.rs (`t2_suma_remuestreada_determinista_y_no_suma_de_medianas`) no se ha mutado; la prueba de `lote` de extremo a extremo no se ha ejecutado.

Nota (no tabla): el comentario del test t2 en estimacion/estimar.rs dice «IMP-2 de la ronda 1», pero el IMP-2 de la ronda 1 es el de las protecciones de `con_progreso`. Etiqueta equivocada, MENOR.

## Lecturas fuera del contexto permitido

- crates/tc2/src/auto/mod.rs (lineas 100-125 y 285-370): para trazar que la delegacion y la espera del check devuelven `Esperando` con `accion=continuar`, que es el camino de IMP-1.
- crates/tc2/src/lote/paso.rs (`tras_auto`, lineas 80-98): mismo motivo.
- crates/tc2/src/escritura.rs (`atomica`, lineas 34-50): para confirmar que una escritura fallida deja el fichero anterior (IMP-1).
- crates/tc2/src/progreso/mod.rs (`linea_en`, `carpeta_de`): para confirmar que `hay_lote` no crea carpetas ni recorre el historico, y de donde sale `restante_actual` (MEN-3).
- crates/tc2/src/inventario.rs y crates/tc2/tests/progreso.rs: para descartar la duplicacion de `json_de`.
- C:\Users\nullcad2025\.claude\plugins\cache\taskcode-marketplace\taskcode-plugin\0.20.0\skills\task-workflow\revision.md: no leido en esta ronda (lo comun a toda revision).

## Estado tras la ronda 2 (orquestador)

- IMP-1 corregido en f9a5a890: `que_progreso` recibe el `Resultado`; un paso que sigue en marcha (`ok`, `sin-cambios`, `esperando`) reescribe si falta el fichero. Test `que_progreso_tras_cada_paso` ampliado. Fallo de escritura sobre un fichero existente: queda el anterior y se reescribe en el siguiente limite de tarea (aceptado).
- IMP-2 aceptado (falso positivo): el cableado de `con_progreso` lo cubre el E2E T3, que el revisor no ejecuto por instruccion. Mutante comprobado: brazo `Borrar` sin `quitar_lote` -> `lote_de_cinco_termina_con_un_pr` FAILED (203 s); el brazo `Escribir` lo ejercita la asercion tras `reservar`.
- MEN-3 aceptado: los recuentos del lote no cambian entre limites de tarea y la estimacion de las siguientes no envejece; el aviso tiene sentido sin restante en vivo.
