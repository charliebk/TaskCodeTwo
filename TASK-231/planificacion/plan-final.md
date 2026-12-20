# Plan — TASK-231: fricciones parte a: salida limpia, auto terminada y precondicion de autorrevision (troceo de TASK-225)

(Respuesta del único rol, arquitectura, publicada con tc2 plan guardar; sin unificador: el plan señala lo que el rol no cubrió.)

## Enfoque propuesto

Duracion estimada: 90 min (de la rama abierta al cierre con merge; señales: un cambio de contrato de salida con un helper único y ~10 sitios que lo usan, ~15 aserciones de tests de integración que cambian de canal, una adenda al ADR F1-4 y dos arreglos pequeños en `auto`)

Fricciones 5, 8, 9 y 14 de la lista de TASK-225. Todo se corrige en las costuras que ya existen; no hay módulo nuevo.

1. **Avisos con código 0 fuera de stderr (fricciones 5 y 8, criterio 1).** Hoy el contrato (`crates/tc2/src/contrato.rs:247-262`) ya deja stderr vacío en un éxito; lo que escribe en stderr con código 0 son los avisos para la persona, añadidos después en diez sitios que repiten el mismo `s.stderr.push_str(..); s.stderr.push('\n')`:
   - `crates/tc2/src/lib.rs:309` (`con_aviso`: títulos parecidos y avisos de `new`/`import`), `crates/tc2/src/lib.rs:331` (`con_aviso_de_solape` de `start`), `crates/tc2/src/lib.rs:568` (`ConProgreso::salida`: `progreso=no-escrito` de todas las órdenes de `de_una_tarea`, `finish` incluido), `crates/tc2/src/lib.rs:261-271` (`confianza`);
   - `crates/tc2/src/desinstalar/mod.rs:331-350` (avisos por acción, la fricción 5), `crates/tc2/src/init/mod.rs:250-270`, `crates/tc2/src/roadmap/mod.rs:324-334`, `crates/tc2/src/siguiente.rs:45-51`, `crates/tc2/src/tablero.rs:565-577` y `crates/tc2/src/tablero.rs:672-683` (`status`/`board`), `crates/tc2/src/espejo.rs:46-50`.

   Se crea **un único helper** en `crates/tc2/src/lib.rs`, junto a `Salida` (`lib.rs:108`): `Salida::con_avisos(textos, json)`. Con código 0, en texto, añade cada aviso como línea **detrás** de todo lo que ya hay en stdout (la línea de contrato sigue siendo la primera, que es la que leen `tests/comun/lanzador.rs:78` `valor()` y las skills); con `--json`, los mete en un hermano `avisos_persona` del objeto, como ya hace `Resumen::poner_en` con `resumen` (`crates/tc2/src/metricas/resumen.rs:122-131`, el precedente). Con código distinto de 0 no cambia nada: el diagnóstico y los avisos siguen en stderr, que es lo que dice el contrato para un fallo. Los diez sitios pasan a llamar al helper; los textos de los avisos no cambian, solo el canal.

   Quedan fuera, con motivo escrito en la adenda: la status line (`estado --stdin`, `crates/tc2/src/main.rs:62-70`, que Claude Code lee por stdout y debe ser una sola línea) y el modo hook de `verificar` (`crates/tc2/src/verificacion/ejecutar.rs:55-63` y `:363-372`), cuyo stderr es el protocolo del hook de Claude Code, no la terminal de la persona.

2. **`finish` imprime su ok por stdout (fricción 8).** Lo verificado: `finish` ya escribe `finish ok id=...` en stdout más el resumen F8-7 detrás (`crates/tc2/src/lib.rs:234-247`, `contrato.rs:247-262`, `metricas/resumen.rs:122`). Lo que puede tapar esa línea en PowerShell es el stderr de `progreso=no-escrito` (punto 1) y el lanzador (`cerrar.ps1` de Carlos redirige `2>&1`). No se toca la tty (decisión de Carlos: stdout normal). Se fija con un test del binario que el ok sale por stdout, primera línea, con stderr vacío; si el test pasa ya antes del cambio, el Resultado lo dice: la causa era el stderr del progreso o el lanzador, no la falta de línea.

3. **`tc2 auto` sobre una tarea terminada (fricción 9, criterio 2).** Verificado: `paso_de` ya devuelve `Paso::Parar("terminada")` (`crates/tc2/src/auto/fase.rs:88`), pero `linea` (`crates/tc2/src/auto/mod.rs:112-141`) trata todo motivo que no está en `DE_PERSONA` (`auto/mod.rs:63`) como guarda: `rechazada` con el diagnóstico `GUARDA`, cuyo texto lleva literalmente «(motivo=)» vacío (`crates/tc2/src/i18n/catalogo/auto.rs:12-15`); ese es el «motivo= vacío» de la fricción. Además, antes de llegar ahí `paso` hace `ficheros_de_rama`, `carril::minimo` y `congelado`, que pueden fallar en una tarea cerrada. Cambio:
   - en `paso` (`auto/mod.rs:173`), justo después de leer la tarea (línea 179), si `t.estado == TERMINADA` sale `auto sin-cambios fase=merge-pr accion=detener motivo=terminada`, código 0 y sin diagnóstico (`Resultado::SinCambios`, «ya estaba hecho», `contrato.rs:21`), sin mirar worktree, rama ni carril;
   - `GUARDA` pasa a `... (motivo={motivo}) ...` y `linea` le da el motivo real con `.con("motivo", motivo)`, para que ninguna guarda vuelva a decir «motivo=» vacío. `descartada` sigue siendo `rechazada` (no es un éxito), ya con su motivo en el texto.

4. **`auto` abre el PR sin autorrevisión (fricción 14).** Causa verificada: la puerta de `review` (`crates/tc2/src/revision/operacion.rs:137-146`) solo exige la línea 4D a las tareas aprobadas con una versión `>= AUTORREVISION_4D_DESDE = "2.0.0"` (`operacion.rs:185`), y el workspace está en `0.1.0-rc.1` (`Cargo.toml:8`): con tc2 de hoy nunca se exige. No se baja el umbral (lo puso TASK-170b para no bloquear las tareas de taskctl 0.16/0.20, que comparten la columna `version`). Se añade la precondición en `auto`, que solo encadena tareas planificadas por tc2 (sin modo congelado por tc2 ya para con `sin-modo-congelado`, `auto/fase.rs:136-139`): en `Ctx::review` (`auto/mod.rs:363`), antes de `revision::review_en`, si `cuerpo.autorrevision_4d()` no es `Ok(Some(_))`, `auto rechazada fase=review accion=detener motivo=sin-autorrevision-4d arreglo=tc2 autorrevision TASK-NNN`. Para ello `Ctx` lleva el `cuerpo` que `paso` ya leyó.

Orden de construcción: (0) grep de consumidores del stderr y de la línea de `auto` (`plugin/`, `scripts/`, `.github/`, `crates/tc2/tests`); (1) helper y sus diez usos, tests ajustados; (2) adenda al ADR F1-4; (3) `auto` terminada y `GUARDA`; (4) precondición de autorrevisión; (5) test del binario de `finish`.

## Reutilizacion (Regla 4D)

- `Salida` — `crates/tc2/src/lib.rs:108`: el único tipo de salida; el helper vive en su `impl`, no en un módulo nuevo.
- Patrón «hermano en el JSON» — `Resumen::poner_en`, `crates/tc2/src/metricas/resumen.rs:122-131` (único uso: `lib.rs:244`): mismo mecanismo para `avisos_persona`.
- `tablero::lineas` — `crates/tc2/src/tablero.rs:583` (usos: `tablero.rs:575`, `:672`, `espejo.rs:49`): ya convierte una lista de `Mensaje` en líneas; el helper recibe sus textos en vez de duplicarlo.
- Los diez `push_str` en stderr listados en el punto 1: se **sustituyen** por el helper (se quita duplicación, no se añade).
- `tests/comun/lanzador.rs:89` `salida()`: ya exige «éxito sin stderr»; es el aserto del criterio 1 para cada orden probada (cambia solo el conteo de líneas de stdout cuando hay avisos).
- `Resultado::SinCambios` — `crates/tc2/src/contrato.rs:21`: el resultado de «ya estaba hecho», el mismo que da `finish` repetido.
- `Cuerpo::autorrevision_4d` — `crates/tc2/src/tarea/cuerpo.rs:312`: la misma lectura que usa la puerta de `review`; no se escribe otra.
- Nuevo: solo el helper `Salida::con_avisos` (sustituye diez copias) y la clave `avisos_persona` del JSON. Ningún módulo.

## Lo que el rol no cubrio

- Testing (cómo se prueba a fondo): el plan de pruebas de abajo lo propone arquitectura sin el rol de testing; no se revisó qué otros tests de integración miran stderr en un éxito más allá del recuento por grep (~40 aserciones con «stderr» en 26 ficheros de `crates/tc2/tests`; las que cambian son las de avisos con código 0).
- Riesgos (por dónde se rompe): sin rol de riesgos; los de abajo son los que arquitectura ve en los límites que cruza.
- Dominio: no hubo rol; la regla «la persona ve el ok en su terminal» se toma de la decisión de Carlos (stdout normal).
- Contra los criterios: el criterio 1 queda cubierto con las dos exclusiones (status line y hook de `verificar`), que se escriben como excepción en la adenda; el criterio 2, entero. La fricción 14 no tiene criterio propio en la tarea: se cubre igual (está en el objetivo) con su test.

## Riesgos aceptados y que los contiene

- Un consumidor que lea la última línea de stdout (p. ej. de `desinstalar`, donde la línea final es la de contrato) verá un aviso detrás — se contiene con el grep del paso 0 y con la adenda que fija «la línea de contrato es la primera en las órdenes de una línea y la última línea de contrato antes de los avisos en `desinstalar`/`init`»; los avisos nunca empiezan por el nombre de la orden.
- `--json` gana una clave de primer nivel — aditiva; el grep del paso 0 confirma que ningún lector de la salida de tc2 (skills, workflows, tests) rechaza claves desconocidas (sin verificar todavía: suposición).
- `auto` terminada pasa de código 3 a 0 — el lote no se ve afectado: `tras_auto` decide por `accion` y `motivo`, no por código (`crates/tc2/src/lote/paso.rs:146-164`): con `accion=detener` y `motivo=terminada` sigue siendo `Parar("terminada")`. Lo fija un test del lote si el grep encuentra otro lector del código.
- La precondición de autorrevisión para el lote en `auto` con `sin-autorrevision-4d` — es lo que pide la skill (`plugin/skills/auto/SKILL.md:31-36`); falla cerrado, nunca abre el PR sin ella.
- Avisos que antes veía la persona en rojo ahora salen en blanco detrás de la línea — es el objetivo; el texto no cambia.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1 (stderr vacío y ok por stdout):
  1. Unitario en `crates/tc2/src/lib.rs`: `con_avisos` con código 0 deja stderr vacío, la línea de contrato primera y los avisos detrás; con `--json`, un solo objeto con `avisos_persona`; con código ≠ 0, stderr intacto. Mutación: devolver el aviso a stderr → rojo.
  2. Integración en `crates/tc2/tests/desinstalar.rs`: `desinstalar --simular` con una acción `Persona` (aviso `HAZ_TU`) sale con código 0 y stderr vacío, y el aviso en stdout (la fricción 5).
  3. Integración en `crates/tc2/tests/terminar.rs` con `comun::lanzador`: `finish` en verde por el binario da `finish ok` como primera línea de stdout y stderr vacío (fricción 8).
- Criterio 2 (`auto` terminada):
  1. Integración en `crates/tc2/tests/auto.rs`: tarea terminada (con su worktree conservado y la rama sin commits frente a la base) → `auto sin-cambios ... motivo=terminada`, código 0, stderr vacío, sin «motivo=)» en ningún canal. Mutación: quitar el atajo → sale `rechazada`.
  2. Unitario en `crates/tc2/src/auto/mod.rs`: `linea` con una guarda (`sin-carril`) lleva el motivo real en el diagnóstico.
- Fricción 14 (sin criterio propio): 1 unitario en `auto/mod.rs` — en-curso con commits y sin línea 4D → `rechazada motivo=sin-autorrevision-4d` sin llamar a `review_en` (doble que cuenta llamadas). Mutación: quitar la comprobación → `review` se llama.

Los tests existentes que afirman avisos en stderr con código 0 (`tests/alta.rs`, `tests/solape.rs`, `tests/tablero.rs`, `tests/roadmap.rs`, `tests/init.rs`, `tests/desinstalar.rs`, `tests/siguiente.rs`, `lib.rs:1290-1346`) cambian de expectativa al canal nuevo: no cuentan como tests nuevos.

## Lo que necesita decision de una persona

- Aprobar el cambio del contrato de salida (adenda a F1-4): los avisos con código 0 pasan a stdout detrás de la línea (texto) o a `avisos_persona` (JSON). Es lo que pide el criterio 1; se aplica la opción más segura (no se usa la tty, no se quitan avisos).
- Aprobar las dos excepciones que se quedan en stderr (status line y hook de `verificar`).
- El plan entero, con `tc2 approve`: no vale hasta entonces.

## Troceo

Pasa de 60 min (90) y no se trocea: el criterio 1 es un único cambio de contrato con un helper; partirlo dejaría unas órdenes con avisos en stdout y otras en stderr (dos contratos a la vez, justo lo que la adenda prohíbe), y las partes de `auto` (puntos 3 y 4) son pequeñas y comparten tests. Carlos pidió no volver a trocear.

## Decisiones de la persona

- 2026-12-19, Carlos: el ok de `finish` va a stdout normal, no a la tty (aplicado en el punto 2).
- Resuelta en automático con la opción más segura: avisos con código 0 a stdout detrás de la línea de contrato y, con `--json`, en el hermano `avisos_persona`; los textos no cambian. Alternativa descartada: quitarlos (se pierde información para la persona).
- Resuelta en automático: la status line y el hook de `verificar` siguen escribiendo en stderr (protocolos de Claude Code, no la terminal de la persona); se escribe en la adenda.
- Resuelta en automático: `auto` sobre terminada sale `sin-cambios` (código 0); sobre `descartada` sigue `rechazada` (no es un éxito), con el motivo ya en el diagnóstico.
- Resuelta en automático: la fricción 14 se cierra en `auto` y no bajando `AUTORREVISION_4D_DESDE`, para no bloquear tareas de taskctl que comparten la columna `version`.
