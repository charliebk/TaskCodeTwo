## Riesgos, de mayor a menor dano

- **Doble conteo o perdida silenciosa de la misma sesion entre tc2 y la 0.16.** tc2 escribe una fila con fuente distinta de `sesion:<id>`, o mide con otra ventana. La 0.16 mide con su ventana (`ventanasEnCurso`: de start a review, con filtro de `gitBranch` y `cwd`, `core/coste-automatico.ts:41-83`) y en `review` calcula delta = su medida − lo ya anotado para ese id; si sale negativo hace `continue` en silencio (linea 144). Con otra etiqueta se suma dos veces; con la misma etiqueta y otra ventana, la implementacion posterior se pierde sin aviso. Mitigacion: misma fuente (`sesion:<id>`/`dif:`) y mismo filtro de lineas que la 0.16, o no escribir `sesion:`.
- **`## Coste` crece pero el presupuesto del lote no lo ve, o los totales se descuadran.** `gasto_del_lote` (`lote/mod.rs:385`) y `metricas::fila` (`metricas/fila.rs:104`) leen solo `tokens_*` del frontmatter; `lote/mod.rs:62` dice que ningun codigo de tc2 escribe aun `tokens_*`. O hay filas sin total (`--presupuesto-tokens` ciego mientras pasa el test de `reanudar`: Disfraz) o total y filas en escrituras distintas (`sinDesglose` negativo en la 0.16). Mitigacion: fila y `tokens_<fase>` en el mismo `Cambio` del mismo `tarea.md`, todo o nada.
- **Pendiente re-ejecutada que duplica el coste.** `desde_anotacion` reconstruye `Pausar` y lo aplica contra el estado de ese momento (`ciclo/operacion.rs:287-319`); con un delta congelado en la anotacion, o si la rama «ya en pausa» anade la fila sin mirar lo anotado, la segunda aplicacion vuelve a sumar (tambien si la red se corto tras el push y antes de la respuesta). Mitigacion: la anotacion lleva la medida ACUMULADA con su id; al aplicar se resta lo ya anotado, y si sale 0 no se escribe nada.
- **Medir al re-ejecutar en vez de al parar.** Una pendiente sin cifra (todas las del binario de TASK-172a, `…|<commit>|<nota>`) que se re-ejecuta midiendo la transcripcion en ese momento cuenta otra sesion o trabajo posterior. Mitigacion: una pendiente sin cifra se re-ejecuta sin coste y lo dice; nunca vuelve a medir.
- **Sesion equivocada o transcripcion a medio escribir.** tc2 no recibe `session_id` (el hook si) y tendria que adivinar la transcripcion; puede haber varias sesiones en el mismo repo (persona y agente, slugs `NULLCA~1`); la sesion viva escribe la ultima linea JSONL mientras tc2 lee. Mitigacion: sin id inequivoco no hay fila (fallo cerrado); la ultima linea incompleta se ignora.
- **Quien llama inventa la cifra.** Con `--tokens N`, o leyendo un numero del frontmatter o de una nota, el agente pone la cifra; la decision 9 de F1-16 (`docs/adr/F1-16-lotes-desatendidos.md:714`) exige que lo mida el CLI. Mitigacion: una cifra a mano lleva fuente `manual`, distinta de la medida.
- **Fase sin columna en la 0.16.** Parar en `en-diseno` o escribir una fase fuera de {diseno, implementacion, revision}: `leerCostes` la descarta sin avisar (`coste-registro.ts:132`) y si el id queda en otra fase el volcado lo omite (`core/coste-automatico.ts:115`). Mitigacion: solo esas tres fases y 11 columnas; cualquier otra, fallo cerrado.

## Que tiene que fallar cerrado (sin fila y sin tocar `tokens_*`, dicho en la salida)

- Delta ≤ 0 o algun campo que encoge (como la 0.16, `registrar-coste.ts:298-309`); id de sesion ausente o ambiguo; transcripcion sin `usage`; id anotado junto a otros o sin desglose; total que no cabe en entero seguro (2^53 en JS); anotacion con cifra ilegible.
- La pausa no se bloquea por el coste (TASK-172a ya guarda el commit): «coste no medido» explicito, nunca 0.

## Puntos sin retorno

- Push de la fila a la rama de estado: las filas no se reescriben (`coste-registro.ts:39-40`) y los `dif:` posteriores de la 0.16 se calculan sobre ella.
- `tokens_<fase>` sumado: acumulador sin historial; deshacerlo exige saber que fila lo aporto.

## Descartado a proposito

- Que una fila de coste cambie el real de la estimacion: `real.rs:142-148` solo usa la `fecha`; con el instante de la pausa `dedup` la absorbe.
- Desbordamiento de u64 en tc2: `saturating_add`; el limite real es 2^53 en la 0.16 (arriba como fallo cerrado).
- Dos `tc2 pausa` simultaneas: el punto unico de escritura serializa.

## Desacuerdos previstos

- Con arquitectura, si propone una fuente propia de tc2 (`tc2:`/`pausa:`) o medir la sesion entera: sin la misma etiqueta y ventana que la 0.16 no hay deduplicacion entre los dos registradores.
- Con arquitectura, si `RegistrarCoste` es una operacion aparte encolada junto a `Pausar`: podrian re-ejecutarse por separado; coste y pausa en la misma anotacion y el mismo `Cambio`.
- Con dominio, si un coste no medible bloquea la pausa: pausar igualmente y declarar el coste ausente.

## Suposiciones no verificadas

- Que la 0.16 escribe `## Coste` en el `tarea.md` de la rama de la tarea mientras tc2 lo escribe en la rama de estado (cada lado deduplica contra su copia y el merge duplica o choca).
- Que un tc2 anterior ante una pendiente `pausa` con un campo de mas devuelve `None` (`ciclo/operacion.rs:303-309`) y que hace el catalogo con una pendiente ilegible.
- Que `reanudar` mostrara la suma de filas mientras el lote usa el frontmatter (dos cifras distintas para lo mismo).
- Que tc2 pueda leer las transcripciones con el mismo filtro que `filtroDeTarea` de la 0.16 (raiz canonica y rama en el momento de la pausa).

Rutas leidas: plugin 0.20.0 `src/core/coste-registro.ts`, `src/core/coste-automatico.ts`, `src/commands/registrar-coste.ts`; repo `crates/tc2/src/ciclo/operacion.rs`, `crates/tc2/src/lote/mod.rs`, `crates/tc2/src/metricas/fila.rs`, `crates/tc2/src/estimacion/real.rs`.
