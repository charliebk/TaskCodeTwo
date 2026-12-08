# Plan — TASK-089b: F8-6 Medicion del acierto de skills, agentes y modelo (parte b)

(Parte b del troceo de TASK-089. El diseno es el del rol de arquitectura de
TASK-089, con la formula y las decisiones de Carlos del 2026-12-08, en
`tareas/04-terminadas/TASK-089a/planificacion/plan-final.md`. No se relanza el
rol: aqui se concreta la parte b sobre los datos que dejo TASK-089a.)

## Enfoque propuesto

Duracion estimada: 85 min (1 fichero de codigo tocado a fondo, `metricas/acierto.rs`, y 2 mas, `metricas/mod.rs` e `i18n/catalogo/metricas.rs`; calculo puro y presentacion; 3 criterios; 3 tests nuevos)

1. **Calculo puro en `metricas/acierto.rs`** (sobre `Fila.acierto` de TASK-089a):
   - Constantes `PESO = [5, 3, 1, 0]` (CRITICO, IMPORTANTE, MENOR, desconocida), `N_MIN = 3`, `UMBRAL_CLARO = 1.5`.
   - `Dimension`: `modelo`, `agente`, `skill`, `revisora`. Por cada fila y rol (`diseno`, `implementacion`, `revision`), los valores elegidos: `modelo` (uno), cada `agente`, cada `skill`; `revisora` solo en el rol `revision`, con las revisoras de los hallazgos y de `tokens_revisora`.
   - Muestra por tarea: tokens `T` de la fase del rol (`Fila.tokens[rol]`; para `revisora`, `tokens_revisora[revisora]`) y puntos `P` = `Σ PESO` de los hallazgos (revision: todos, o los de la revisora para `revisora`; diseno e implementacion: los de primera ronda 1). Sin `T` o sin hallazgos (`None`), la tarea no entra.
   - Grupo `(dimension, valor, rol, estrato)` (estrato del rol; sin estrato, `-`): `n`, `T` medio, `P` medio e indice `I` (revision: `T / (1 + P)`; diseno e implementacion: `T × (1 + P)`), mayor = peor.
   - Conjunto `(dimension, rol, estrato)`: un solo valor, `sin-contraste`; menos de 2 grupos con `n >= N_MIN`, `sin-datos-suficientes`; si no, el peor es el de mayor `I` (empate: menor `n`, luego valor), `clara` si `I_peor >= 1.5 × I_mejor` y `I_peor > I_mejor`, si no `sin-diferencia-clara`.
   - Orden de salida fijo (por dimension, rol, estrato y valor): no depende del orden de las tareas.
2. **`tc2 metricas --acierto`** en `metricas/mod.rs`: opcion nueva, incompatible con `--por-version` e `--informe` (`motivo=acierto-y-por-version` / `acierto-e-informe`); compatible con `--hasta` y `--repo`.
   - Linea: `peor=` con `dimension:valor:rol:estrato` de cada conjunto con diferencia `clara`; sin ninguno, `peor=sin-diferencia-clara` si algun conjunto tenia contraste con datos, o `peor=sin-datos-suficientes`. Nunca se nombra un culpable sin diferencia clara (refina el punto 7 de la formula, que listaba un peor por conjunto).
   - Texto: tabla de grupos (`n`, tokens medios, puntos medios, indice), tabla de veredictos por conjunto, escapados (total y tareas con alguno) y la nota de que el modelo es el anotado.
   - `--json`: hermano `acierto` con `conjuntos`, `escapados` y `nota`, junto al `ci` (como `con_datos_y_ci`).
3. **i18n** en `i18n/catalogo/metricas.rs`: cabeceras y nota en es y en; `USO_METRICAS` gana `--acierto` (y la referencia generada se regenera).

## Reutilizacion (Regla 4D)

Se reutiliza: `Fila`, `DatosAcierto`, `HallazgoUnico`, `ROLES` (TASK-089a); en `mod.rs` `opciones`, `uso`, `con_datos_y_ci`, `celda`, `decimal`, `millones`, `Mensaje`; `agregado::redondeo` si hace falta redondear. No se crea orden ni fuente nueva.

## Lo que el rol no cubrio

No se relanzo el rol (ver cabecera). Queda para la parte c el bloque en `--informe X.Y.Z`.

## Riesgos aceptados y que los contiene

- Coste de un agente o skill: los tokens de la fase se atribuyen enteros a cada valor del rol; se dice en la nota que es «tareas con X frente a tareas con Y».
- Modelo anotado, no usado: nota literal en texto y JSON.
- Pocos datos: siempre `n` y los tres estados sin culpable.

## Plan de pruebas

Criterio 1: `acierto::peor_es_el_de_mayor_indice_y_es_determinista` (conjunto con tres valores, peor claro; permutar las filas da lo mismo) y `acierto::bajo_n_min_no_se_nombra_culpable` (`n=2`, un solo valor). Mas un test de `metricas --acierto` de punta a punta en `tests/` (texto y `--json`, con la nota) si el helper de repo de prueba lo permite; si no, un unitario de la salida.
Criterio 2: `acierto::formula_fija_pesos_y_umbrales` (indice exacto con pesos 5/3/1 y banda `clara` en 1,49 frente a 1,5).
Criterio 3: la nota en el test de punta a punta.
Ninguno pesado.

## Lo que necesita decision de una persona

Nada nuevo: la formula, las constantes, el modelo anotado y el troceo los decidio Carlos el 2026-12-08 (plan de TASK-089). Refinamiento sin decision nueva: `peor=` solo nombra diferencias claras (coherente con «nunca se inventa un culpable»).

## Motivo para no trocear mas

Carlos (2026-12-08): aprobada entera. 85 min, ya es una parte de un troceo aprobado; calculo y salida van juntos para que el criterio 1 se pruebe de punta a punta.
