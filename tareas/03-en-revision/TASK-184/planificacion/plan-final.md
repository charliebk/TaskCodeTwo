# Plan — TASK-184: tc2 resultado: escribir el Resultado de una tarea en la rama de estado

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 55 min (de la rama abierta al cierre con merge; senales: 1 fichero nuevo de produccion `ciclo/resultado.rs`, retoques en `ciclo/mod.rs`, `lib.rs` y el catalogo i18n de `ciclo`; 2 guias y la referencia generada; 2 criterios; precedente: `plan guardar`, misma forma)

`tc2 resultado [--json] TASK-NNN <fichero>`, con la forma de `plan guardar` (F4-1):

1. **Orden** (`ciclo::orden_resultado`, despachada en `lib.rs` con `de_una_tarea`, como `descartar`):
   - argumentos: sin ID, ID invalido, sin fichero o de mas, `uso`; nada se lee antes;
   - `git::traer` y quien la lanza; despues el fichero con `lectura::fichero_o_uso` (UTF-8, no vacio, `MAX_BYTES`): vacio o ilegible, `uso motivo=<el de la lectura>`. El repo va antes que el fichero, como en `guardar`, para que la orden de la guia pase el test del parser de TASK-062b en una carpeta sin repo.
2. **Operacion** `PonerResultado` (`ciclo/resultado.rs`, `Operacion` por el punto unico de escritura con el `ROADMAP.md`, `transaccion_con_roadmap`):
   - `tarea_propia` (la de otra persona se rechaza como en `plan guardar`);
   - solo `en-revision` (`por_estado`, `estado-no-valido`), como pide el criterio 1;
   - texto: CRLF a LF; si empieza por `## Resultado` se quita esa linea (quien copia la seccion entera); si queda vacio, `rechazada motivo=resultado-vacio`; si trae otra linea `## ` (otra seccion), `rechazada motivo=seccion-dentro`, porque partiria el `tarea.md`;
   - escribe con `Cuerpo::poner_seccion("Resultado", "## Resultado\n\n<texto>\n\n")`; el mismo texto ya publicado, `sin-cambios`;
   - `exige_red: true` (el texto no cabe en la anotacion: sin red falla, nunca queda pendiente), como `plan guardar`; no es fase: sin fila de transicion.
   - Linea: `resultado ok id= commit=` (las claves de la transaccion).
3. **Catalogo** i18n: `USO_RESULTADO` y `QUE_RESULTADO` (es/en) en `catalogo/ciclo.rs`; la referencia (`docs/referencia*.md`, `tc2 ayuda`) sale de ahi; se regeneran los dos documentos.
4. **Guias** (`docs/guia.md`, `docs/guia.en.md`, paso 5): el `git -C tareas ...` pasa a un bloque `tc2 resultado TASK-001 resultado.md`; la frase «Salvo el `## Resultado` del paso 5, `tc2` hace los commits...» pasa a «`tc2` hace los commits, las ramas y los push». La skill `auto` (cierre del lote) nombra `tc2 resultado`.

Orden de construccion: operacion con sus tests, orden y despacho, catalogo y referencia, guias.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa:
- `plan::guardar` como patron (operacion de contenido con `exige_red`, `tarea_propia`, `sin-cambios` con el mismo texto);
- `estado::{tarea_propia, por_estado, Cambio, Operacion, AnotacionConDueno}`;
- `Cuerpo::poner_seccion` (TASK-090a) y `Cuerpo::resultado_relleno` (la misma regla que `finish`, para el test de que lo escrito la cumple);
- `lectura::fichero_o_uso` con `MAX_BYTES` y `TextosDeFichero`;
- `roadmap::transaccion_con_roadmap`, `estado::como_orden`, `con_dueno`, y `de_una_tarea` en `lib.rs`;
- la referencia generada (`referencia::entradas`) y el test de las guias de TASK-062b;
- `estado::prueba::{EnMemoria, ana}` para los tests unitarios.

Lo nuevo: `PonerResultado` y `orden_resultado`; no hay ninguna orden que escriba `## Resultado` (buscado: solo `finish` lo lee).

## Riesgos aceptados y que los contiene

- Escribir el Resultado con la tarea `en-curso` (antes de `review`) no se permite: el criterio pide `en-revision`. Si hiciera falta, se abre otra tarea.
- Un `## ` dentro de un bloque de codigo del texto se rechaza igual (`seccion-dentro`): es raro en un Resultado y partir el `tarea.md` seria peor.
- Sin red, falla: igual que `plan guardar`.

## Plan de pruebas

Tests nuevos por criterio:

**Criterio 1** (escribe y publica; vacio o fuera de `en-revision`, rechaza):
- `pone_resultado_solo_en_revision` (unitario, `ciclo/resultado.rs`): en `en-revision` el cambio deja `resultado_relleno()` y el resto del cuerpo igual; `en-curso` da `estado-no-valido`; de otra persona, `de-otra-persona`; el mismo texto, ningun cambio; CRLF y la cabecera `## Resultado` del fichero se normalizan.
  - Mutantes: aceptar cualquier estado; no quitar la cabecera (quedaria `## Resultado` dos veces); devolver el cambio con el mismo texto.
- `texto_vacio_o_con_otra_seccion_se_rechaza` (unitario): solo la cabecera, `resultado-vacio`; con `## Otra`, `seccion-dentro`.
- `resultado_publica_en_la_rama_de_estado` (integracion, binario sobre bare y clon): una tarea llevada a `en-revision`, `tc2 resultado TASK-001 r.md` sale `ok` y el `tarea.md` publicado lleva el texto; un fichero vacio sale `uso` sin commit nuevo.

**Criterio 2** (las guias):
- El test existente `ordenes_de_las_guias_pasan_el_parser` cubre la orden nueva de las dos guias; se anade a `referencia.rs` una asercion de que el paso 5 de las dos guias ya no contiene `git -C`.

Tests que se adaptan: la referencia generada (los documentos se regeneran).

## Lo que necesita decision de una persona

Nada abierto: la forma sigue a `plan guardar` y los dos criterios.
