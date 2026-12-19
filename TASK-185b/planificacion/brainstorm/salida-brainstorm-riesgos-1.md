# Brainstorm — TASK-185b, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a5f30cdbf02dc536a

## Riesgos, de mayor a menor dano

- **Una fase o rol con varios modelos se reduce a uno solo y contamina el grupo.** `Eleccion.modelo` es `Option<String>` (`metricas/acierto.rs:36`). `muestras_de` suma todos los tokens de la fase al valor de ese unico modelo (lineas 255-272).
  - Lo disparan una revision con revisoras en haiku y en sonnet, o una fase con `agente:a,b`.
  - El indice queda atribuido al modelo equivocado y puede nombrar un culpable falso en `peor=`.
  - Mitigacion: elegir y documentar una regla (el modelo con mas tokens, o un grupo «mixto») y no repartir tokens que no estan desglosados por fuente.
- **Mezcla silenciosa de procedencias en un mismo grupo.** Si la tarea A usa el modelo usado y la B el anotado, las dos caen en el mismo grupo.
  - El veredicto «clara» mezclaria datos medidos con datos declarados.
  - Mitigacion: contar la procedencia por grupo (n_usado / n_anotado) en la salida y en el JSON.
- **«Solo cuando falte» tiene que aplicarse por rol, no por tarea.** Una tarea con `## Modelos` incompleto puede tener modelo usado para la implementacion y ninguno para la revision.
  - El cruce de fuente con fase sale de `## Coste` (`fase`, `fuente`).
  - Si ese cruce no es univoco, es peor mentir que decir «anotado».
- **Tareas antiguas y formato 1 (0.16).** `eleccion()` da a los tres roles `modelo_sugerido` (`acierto.rs:92-100`), y esas tareas nunca tendran `## Modelos`.
  - Riesgo: tratar «seccion ausente» como «sin modelo» y dejar grupos vacios.
  - Mitigacion: sin seccion, sin cabecera o sin fila, se usa el anotado; nunca queda vacio.
- **Rotura de la salida que ya se lee.**
  - `NOTA_ACIERTO` dice «El modelo es el anotado en la tarea, no el usado» (`i18n/catalogo/metricas.rs:65-66`, en es y en), y `crates/tc2/tests/metricas.rs:372` y `:386` lo comprueban en texto y en JSON. La nota pasa a ser falsa y hay que cambiarla.
  - Anadir una columna a `CABECERA_ACIERTO` rompe a quien parsee la tabla.
  - Mitigacion: campos nuevos en el JSON sin renombrar los que hay; actualizar a la vez la referencia y los tests.
- **`bloque_acierto` (`mod.rs:618`) lo usan `--acierto` y `--informe X.Y.Z`.** Cambiar la salida cambia tambien el informe por version, que tiene su propio test. Hay que probar las dos.
- **`## Modelos` malformado.** Con una fuente duplicada, la primera fila gana sin avisar. Se acepta.

## Puntos sin retorno

- Ninguno: `--acierto` es solo lectura.

## Descartado a proposito

- Concurrencia: la orden no escribe nada.
- El plugin 0.16 y `## Coste`: lo resolvio la 185a.

## Desacuerdos previstos

- Con arquitectura: la procedencia no va dentro del valor (`opus (usado)`), sino en un campo aparte, para no romper `valor` ni la clave de `culpable()`.

## Suposiciones no verificadas

- Que `fila()` tenga el `Cuerpo` con sus costes.
- Que el plugin no consuma el JSON de `--acierto`.
- Que las tareas recientes traigan `## Modelos` (`tc2 modelos` se ejecuta a mano).
