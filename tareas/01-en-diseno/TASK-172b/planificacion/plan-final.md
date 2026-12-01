## Enfoque propuesto
Duracion estimada: 120 min
Senales: 7 ficheros de codigo (`cuerpo.rs`, `coste.rs` nuevo, `transcripcion.rs` nuevo, `operacion.rs`, `ciclo/mod.rs`, `real.rs`, costura en `Entorno`), 3 capas (tarea, ciclo, lectura de transcripcion), 2 criterios. Pasa de 60 min por el lector de transcripciones con el filtro de la 0.16; todo lo de abajo es imprescindible para los criterios y no se trocea por defecto (decision abajo).
- Orden (arquitectura): 1) extraer `anadir_fila` de `anadir_transicion` sin cambio de comportamiento, `Cuerpo::costes()` y migrar `real.rs:142`; 2) `tarea/coste.rs` puro con `aplicar_a` (resta lo anotado, fila + `tokens_<fase>`); 3) `transcripcion.rs` con el filtro de la 0.16; 4) `Pausar::con_coste` y anotacion ampliada; 5) `--sesion <id>` en `orden_pausa`/`paso_pausa` y `coste=` en `paso_reanudar`.
- `RegistrarCoste` no es un `impl Operacion`: es un valor que aplica `Pausar` dentro de la misma transaccion (arquitectura; riesgos pide lo mismo: misma anotacion y mismo `Cambio`).

## Reutilizacion (Regla 4D)
- `anadir_transicion` (`tarea/cuerpo.rs:187`) y `tabla` (`tabla_md.rs:15`) — se extrae `anadir_fila` para Transiciones y Coste; `Cuerpo::costes()` lee con `tabla_md::tabla` y sustituye el lector de `real.rs:142` (unico otro lector de `## Coste`, grep del unificador).
- `Fila::tokens_total` (`metricas/fila.rs:60`) y `FASES_TOKENS` (`metricas/fila.rs:28`) — `coste=` de `reanudar` y las fases validas salen de ahi; arquitectura dice «suma de `tokens_*`» sin nombrarlos: escribir otra suma u otra lista de fases seria Duplicacion (hueco señalado por el unificador).
- `Pausar::con_retomada` y `desde_anotacion` (`ciclo/operacion.rs:287-319`) — patron de `con_coste` y de la lectura de la anotacion ampliada (arquitectura).
- Nuevo: `tarea/coste.rs` y `transcripcion.rs` — hoy nadie escribe `## Coste` ni lee `.jsonl` en `src/` (grep de arquitectura: 0); port minimo de `sumarUsoTranscripcion` y del filtro de `coste-automatico.ts`.

## Desacuerdos entre roles, y como se resuelven
- Ventana y filtro de lineas — arquitectura: filtro «inyectado», sin decidir cual, y lo deja a dominio / riesgos: misma fuente `sesion:<id>`/`dif:` Y mismo filtro que la 0.16 (`ventanasEnCurso`, `gitBranch`, `cwd`, `coste-automatico.ts:41-83`), o no escribir `sesion:` — gana riesgos: con la misma etiqueta y otra ventana la 0.16 hace `continue` silencioso con delta negativo (`:144`) y pierde coste, o lo suma dos veces; inyectar el filtro no lo evita. Es lo que sube la duracion.
- Parar en `en-diseno` — arquitectura (suposicion): en-diseno→fase `diseno` / riesgos: fase sin ventana o fuera de {diseno, implementacion, revision} falla cerrado — gana riesgos por coherencia con el punto anterior: si la ventana es la de la 0.16 (start→review), en diseno no hay ventana que medir; sin fila, la pausa sigue (decision abajo).
- Que se rechaza — arquitectura: solo diferencia total ≤0 no escribe / riesgos: tambien cualquier campo que encoge, `usage` ausente, id anotado junto a otros o sin desglose, total >2^53, anotacion ilegible, ultima linea JSONL incompleta — gana riesgos: es lo que hace la 0.16 (`registrar-coste.ts:298-309`) y el otro registrador lee la misma tabla.
- `reanudar` muestra — riesgos (suposicion): suma de filas frente a frontmatter da dos cifras / arquitectura: `coste=` desde `tokens_*` — gana arquitectura: es la misma cifra que lee el lote, y fila y total van en el mismo `Cambio`.
- Coincidencias (no son desacuerdo): fila y `tokens_<fase>` en el mismo `Cambio`; coste y pausa en la misma anotacion con cifra ACUMULADA y resta al aplicar; pendiente sin cifra no vuelve a medir; sin sesion inequivoca no hay fila y la pausa no se bloquea («coste no medido», nunca 0); `--tokens` manual fuera. Los dos roles llegan por caminos distintos (fuentes 0.16 frente a riesgos de dato), no es la alarma de consenso vacio.
- Salida que falto: dominio — no se lanzo (complejidad heuristica simple frente a declarada media: 2 roles) — el plan pierde quien decida fases, ventana y si «operacion `RegistrarCoste`» exige un `impl Operacion`; ambos roles le remitian esas preguntas y suben a decision humana.

## Riesgos aceptados y que los contiene
- Doble conteo o perdida entre tc2 y la 0.16 — riesgos — misma etiqueta `sesion:<id>`/`dif:`, mismo filtro y 11 columnas de `coste-registro.ts:77`; test de filtro abajo.
- Re-ejecucion de la pendiente o rama «ya en pausa» (`operacion.rs:262`) que vuelve a sumar — riesgos — cifra acumulada en la anotacion y resta contra el estado fresco (arquitectura); diferencia 0 no escribe.
- Medir al re-ejecutar — riesgos — pendiente sin cifra (todas las de TASK-172a) se aplica sin coste y lo dice; la re-ejecucion no relee el disco (arquitectura).
- Puntos sin retorno: fila empujada a la rama de estado y `tokens_<fase>` sumado sin historial — riesgos — todo o nada en un `Cambio` y fallos cerrados antes de escribir.
- `lote --presupuesto-tokens` empieza a ver cifras (`lote/mod.rs:57-63`) — arquitectura — efecto buscado; se actualiza el comentario de `lote/mod.rs:62` que dice que nadie escribe `tokens_*`.
- Suposicion no verificada: la 0.16 escribe `## Coste` en `tarea.md` de la rama de la tarea y tc2 en la rama de estado; cada uno deduplica contra su copia y el merge duplica o choca — riesgos — ningun rol lo miro; decision abajo.
- Suposicion no verificada: un tc2 anterior ante una `pausa` con campos de mas devuelve `None` y el catalogo aguanta una pendiente ilegible — riesgos — mirar `operacion.rs:303-309`.
- Suposicion no verificada: quien llama conoce el id de sesion y la transcripcion esta en `<config>/projects/*/<sesion>.jsonl` — arquitectura — mirar `fs/coste-automatico.ts` del plugin.
- Suposicion no verificada: `lecturas` = `-` no rompe la lectura de la 0.16 — arquitectura — leido (`coste-registro.ts:110`, `:264`), no ejecutado.
- Sin cubrir: «`reanudar` lo muestra» no fija formato; se toma `coste=` junto a `fase=` y `nota=` (`mod.rs:529`, arquitectura).

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio):
- C1: `pausa --sesion <id>` sobre una transcripcion de fixture escribe una fila `sesion:<id>` de 11 columnas en `## Coste` y suma `tokens_<fase>` en el mismo commit; `reanudar` imprime `coste=` — repo temporal + fixture `.jsonl` via la costura de `Entorno` — mutacion: escribir la fila sin sumar `tokens_<fase>` (o al reves) — riesgos y arquitectura.
- C1: lineas fuera de la ventana start→review o de otra `gitBranch`/`cwd` no cuentan, y sin id inequivoco la pausa se hace con «coste no medido» y sin fila — fixture con lineas mezcladas — mutacion: quitar el filtro de ventana, o devolver error en vez de pausar — riesgos.
- C2: repetir `pausa` con la misma cifra no añade fila; con cifra mayor añade solo la diferencia como `dif:` — `aplicar_a` puro sobre `Cuerpo` — mutacion: anotar la cifra medida en vez de restar lo ya anotado — riesgos.
- C2: re-ejecutar una pendiente con cifra dos veces deja una sola fila; una pendiente sin cifra (formato de TASK-172a) no escribe fila ni lee transcripcion — pendiente sintetica + `desde_anotacion` — mutacion: congelar el delta en la anotacion, o medir al re-ejecutar — riesgos.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decidido por Carlos (2026-12-01): no trocear. Motivo para no trocear (regla de una hora): todo lo que propone el plan hace falta para los dos criterios; separar el lector de transcripciones dejaria una parte b sin cifra medida que probar.

Decididas con la opcion recomendada (consigna de la cadena):
- Donde vive `## Coste`: tc2 escribe en el `tarea.md` de la rama de estado por la transaccion; `taskctl registrar-coste` (0.16) escribe el de la carpeta de la tarea. Un proyecto usa uno u otro hasta el relevo (TASK-040); se documenta que no se registre la misma sesion con los dos durante el relevo. Misma fuente `sesion:<id>`/`dif:` y mismo filtro que la 0.16.
- «Operacion `RegistrarCoste`»: un valor que aplica `Pausar` dentro de la misma transaccion (no un `impl Operacion` propio; `transaccion` admite una sola operacion).
- Pausa en `en-diseno`: sin fila y con «coste no medido» (la ventana de la 0.16 va de start a review).
