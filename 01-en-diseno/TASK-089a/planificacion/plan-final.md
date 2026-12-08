# Plan — TASK-089: F8-6 Medicion del acierto de skills, agentes y modelo

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 70 min (parte a del troceo; la tarea entera estimaba 225 min)

**Forma.** Modulo puro nuevo `crates/tc2/src/metricas/acierto.rs`: recibe las `Fila` ya leidas y devuelve grupos con su indice y, por cada comparacion posible, cual rinde peor. Las filas ganan la eleccion anotada (`roles.<rol>`) y los hallazgos desglosados por revisora, clase, severidad y ronda. Sale por `tc2 metricas --acierto` y por una seccion nueva de `--informe X.Y.Z`. Sin fuente de datos ni orden nueva: se extiende `fuente::filas -> fila/con_hallazgos -> agregado/informe -> mod.rs`.

**Que se cruza y de donde sale**

| Dato | Fuente |
|---|---|
| Eleccion por rol (`modelo`, `agentes`, `skills`, `reglas`, `avisos`, `senales`, `ronda`) | `Tarea.roles` del formato 2 (`tarea/modelo.rs`, `Rol`, F1-15 decision 10) |
| Estrato de comparacion | primer id de `roles.<rol>.reglas` si empieza por `M` (fila de `tabla-modelo`, primera en `Seleccion.reglas`) |
| Tokens por fase | `Fila.tokens[0..3]` (`tokens_<fase>`; `None` = sin dato, nunca 0) |
| Tokens por revisora | filas de `## Coste` con `fase=revision` y columna `revisor` (existe en `CABECERA_COSTE`; `FilaCoste` no la expone: se amplia `Cuerpo::costes()` con `revisor` y `ronda`) |
| Hallazgos 2.0 | `InformeTarea.aceptados[]` (`AceptadoDe`: `revisora`, `hallazgo.clase`, `hallazgo.severidad`, `ronda`) de `revision-ia-*.json` |
| Hallazgos 0.16 | tabla `## Hallazgos` del informe; revisora del sufijo del nombre (`revisor_de_informe`); clase de una columna `Clase` si existe |
| Eleccion 0.16 | `modelo_sugerido`, `skills_recomendados`, `agente_revisor` del formato 1 (`tarea/modelo.rs:885-892`) |

**Hechos que condicionan el diseno**
- `## Coste` no tiene columna de modelo: el modelo medido es el anotado, no el usado.
- `roles.revision` se reescribe en cada ronda (solo queda la ultima).
- No hay tarifas en el codigo (F11-3 es posterior): el coste va en tokens.
- Dentro de un estrato `M0x`, `tabla-modelo` da un unico modelo por rol: comparar modelos solo es posible si una tarea se desvio (S13, S15, manual) o con datos 0.16 donde `modelo_sugerido` varie.
- Datos reales de este repo (comprobado por quien orquesta, 2026-12-08): 155 tareas terminadas, todas con `modelo_sugerido: sonnet`, ninguna con `roles:` ni columna `Clase` en sus informes; si hay dos revisoras (`rust-wasm-reviewer`, `code-quality-reviewer`) con hallazgos por informe y, en las tareas recientes, coste por revisor en `## Coste`. Hoy la comparacion de modelos saldria `sin-contraste` y la de revisoras tendria datos.

**Formula determinista de «rinde peor para su coste»** (constantes en `acierto.rs`, fijadas por un test)

1. `PESO = {CRITICO 5, IMPORTANTE 3, MENOR 1, desconocida 0}`; `N_MIN = 3` tareas con dato por grupo; `UMBRAL_CLARO = 1.5`.
2. Un hallazgo cuenta una vez por `(revisora, id)`: se extrae la clave de dedup de `resumir_20` y `resumir_016` para compartirla, sin copiarla.
3. Dimensiones `modelo`, `agente`, `skill`, `revisora`, cada una por rol (`diseno`, `implementacion`, `revision`). Grupo = `(dimension, valor, rol, estrato)`; estrato 2.0 = `M0x` del rol, 0.16 = `016/<tipo>/<complejidad>`. Tarea sin tokens de esa fase: fuera del grupo.
4. Resultado por tarea: revision, `P = Σ PESO` de los hallazgos unicos de la revisora (o de todos, para modelo/agente/skill); diseno e implementacion, `P1 = Σ PESO` de los hallazgos de la ronda 1 (defectos que llegaron al primer pase).
5. Indice (mayor = peor), `T` = media de tokens del grupo: revision `I = T / (1 + media(P))`; diseno e implementacion `I = T × (1 + media(P1))`.
6. Solo grupos con `n >= N_MIN`. En cada `(dimension, rol, estrato)` con 2 o mas grupos elegibles, el peor es el de mayor `I` (empate: menor `n`, luego orden lexicografico). `clara` si `I_peor >= 1.5 × I_mejor`, si no `sin-diferencia-clara`; un solo valor, `sin-contraste`.
7. Resumen: `peor=<dimension>:<valor>:<rol>:<estrato>` por conjunto, o `peor=sin-datos-suficientes`. Nunca se inventa un culpable.
8. Escapados (F1-15 decision 12): 1 por hallazgo IMPORTANTE o CRITICO de clase `puerta-seguridad` cuando `roles.diseno.agentes` no trae `brainstorm-riesgos`, o `roles.revision.avisos` trae `dominio-sin-revisora:puertas-seguridad`. Las demas clases no cuentan (el ADR solo fija el mapa para puertas, S03).

**Donde aparece**
- `tc2 metricas --acierto` (con `--hasta` y `--repo`; incompatible con `--por-version` e `--informe`): tablas de grupos (`n`, tokens medios, `P`, `I`), veredicto por conjunto y escapados; con `--json`, hermano `acierto` junto a `filas`/`ci` (como `con_datos_y_ci`).
- `tc2 metricas --informe X.Y.Z`: `InformeVersion` gana `peor: Vec<Peor>`; bloque `acierto` en JSON, tabla en `tabla_informe` y `peor=` en el resumen. Solo filas de esa version, sin delta contra la anterior (indice no comparable con distinto `n`).

## Troceo

Pasa de 60 min: tres partes, cada una con tests y CI propios; cada una depende de la anterior.

### Parte a: datos de eleccion, hallazgos desglosados y escapados
Toca `tarea/coste.rs`, `metricas/hallazgos.rs`, `metricas/fila.rs` (+ literales de `Fila` en `lote/informe.rs`, `metricas/agregado.rs`, `metricas/informe.rs`); tests 4 y 5.
Duracion estimada: 70 min
- [ ] `Cuerpo::costes()` expone `revisor` y `ronda` de cada fila de `## Coste`, y un test lo comprueba con una tabla real
- [ ] Cada `Fila` de `metricas` lleva la eleccion por rol (formato 2: `roles`; formato 1: `modelo_sugerido`, `skills_recomendados`, revisora del informe) y los hallazgos por revisora, clase, severidad y ronda, contados una vez por `(revisora, id)` con la misma clave de dedup que `resumir_20` y `resumir_016` (test `hallazgos::desglose_por_revisora_clase_y_dedup`)
- [ ] Los escapados de puertas se cuentan segun F1-15 decision 12 (test `acierto::escapados_de_puertas`)

### Parte b: formula pura y `tc2 metricas --acierto`
Toca `metricas/acierto.rs` (nuevo), `metricas/mod.rs`, `i18n/catalogo/metricas.rs`; tests 1, 2, 6 y la mitad de `--acierto` del 3. Parte de los datos de la parte a.
Duracion estimada: 85 min
- [ ] `tc2 metricas --acierto` da, por cada `(dimension, rol, estrato)`, que skill, agente, modelo o revisora rinde peor para su coste con la formula del plan, o `sin-datos-suficientes` / `sin-contraste` / `sin-diferencia-clara`, en tabla y con `--json`
- [ ] Pesos 5/3/1, `N_MIN = 3` y `UMBRAL_CLARO = 1.5` estan fijados por el test `acierto::formula_fija_pesos_y_umbrales`, y el resultado no depende del orden de las tareas
- [ ] La salida avisa de que el modelo medido es el anotado, no el usado

### Parte c: el acierto en el informe por version
Toca `metricas/informe.rs`, `metricas/mod.rs`, i18n; la mitad de `--informe` del test 3. Parte de la formula de la parte b.
Duracion estimada: 70 min
- [ ] `tc2 metricas --informe X.Y.Z` incluye el bloque de acierto (linea `peor=`, tabla y JSON) calculado solo con las tareas de esa version
- [ ] Cumple lo que pide la tarea F8-6 del plan y los requisitos que cita (RF-15, RR-05, RR-17)

## Reutilizacion (Regla 4D)

**Se reutiliza:** `metricas::fila::{fila, con_hallazgos, revisor_de_informe}`; `fuente::filas` (ya lee `revision/*.json` y `.md`); `hallazgos::{resumir_20, resumir_016, leer_tabla_016, indice_columna}`; `crate::hallazgos::{AceptadoDe, Clase, Severidad}`; `Tarea.roles` y `tokens_por_fase`; `seleccion::Seleccion.reglas` (el `M0x` va primero); `informe::{Cifra, frente_a_anterior}`, `agregado::redondeo`; en `mod.rs` `celda`, `decimal`, `millones`, `con_datos_y_ci`, `uso`, `valor_de`; `fila::tests::doc_016`; `git::prueba::carpeta`.

**Se crea:** `metricas/acierto.rs` (nada agrupa por eleccion; `agregado::por_version` agrupa por version); `DatosAcierto` en `Fila` (una estructura paralela cambiaria `FilasConRama`, que usan `metricas` y `lote`); `revisor`/`ronda` en `FilaCoste` (amplia el unico lector de `## Coste`); desglose de hallazgos (se extrae la dedup comun, no se copia).

**No se crea:** catalogo, parser de tarifas ni lector de transcripciones. Descartado un `tc2 acierto` aparte (duplicaria apertura de repos, `--repo`, `--hasta` y el JSON hermano).

## Lo que el rol no cubrio

- Pruebas mas alla de lo minimo (rol de testing) y por donde se rompe (rol de riesgos).
- Si los pesos 5/3/1 y umbrales 3 y 1,5 son los correctos para el negocio.
- Rol de diseno asociado a clases que no son de puertas (rol de dominio).
- El valor real con datos de hoy: no se ejecuto `tc2 metricas` sobre ningun repo.
- La recalibracion de `tabla-dominios` (recall y precision) que el ADR atribuye a F8-6.
- El rol solo leyo las lineas 1-648 de 983 del ADR F1-15.

## Riesgos aceptados y que los contiene

- **Atribucion de coste:** los tokens de una fase se atribuyen enteros a cada agente o skill del rol (se solapan). Se compara solo dentro de un mismo estrato y la nota dice que es «tareas con X frente a tareas con Y», no coste marginal.
- **Modelo anotado, no usado:** aviso literal en la salida y `sin-contraste` cuando un estrato tiene un solo modelo.
- **Revisora limpia parece mala** (codigo sin defectos penaliza su indice): `N_MIN`, `sin-diferencia-clara` y nota.
- **Revision sobrescrita por ronda:** se dice y no se cruza por ronda la eleccion de revision.
- **Muestra pequena:** siempre se publica `n`.
- **Cambio de `Fila`:** rompe tres literales de test; se arreglan en la parte a, en el mismo commit.
- **Clase fuera de lista** en una tabla 0.16: cuenta como `desconocida` con peso 0, no se descarta.

## Plan de pruebas

Seis tests nuevos, cada uno con la mutacion que lo pone en rojo.

Criterio 1 (el informe dice que rinde peor para su coste):
1. `acierto::peor_es_el_de_mayor_indice_y_es_determinista` (b): mutar el comparador o el desempate; permutar filas da lo mismo.
2. `acierto::bajo_n_min_no_se_nombra_culpable` (b): `>=` por `>` o otro `N_MIN`; `n=2` da `sin-datos-suficientes`, un solo valor `sin-contraste`.
3. `metricas::acierto_de_punta_a_punta_y_en_el_informe_por_version` (b y c): omitir el bloque en JSON o en `tabla_informe`, o usar todas las filas; `carpeta()` con tareas 2.0 y `peor=` en `--acierto` y en `--informe`.

Criterio 2 (cumple F8-6 y sus requisitos):
4. `hallazgos::desglose_por_revisora_clase_y_dedup` (a): contar sin dedup o ignorar la columna `Clase`.
5. `acierto::escapados_de_puertas` (a): ignorar avisos o no mirar `brainstorm-riesgos`.
6. `acierto::formula_fija_pesos_y_umbrales` (b): cambiar un peso o umbral; `I` exacto a 2 decimales y banda `clara` en 1,49 frente a 1,5.

Ninguno es pesado.

## Lo que necesita decision de una persona

(Recomendacion del rol entre parentesis; las respuestas de Carlos, debajo.)

1. ¿Se incluyen las tareas de la 0.16? (Si, estrato `016/<tipo>/<complejidad>` y `modelo_sugerido` aplicado a los tres roles.)
2. Pesos 5/3/1, `N_MIN = 3`, `UMBRAL_CLARO = 1,5` (constantes del binario, recalibrables con evidencia en F8-3).
3. Modelo anotado frente a usado (aceptar el anotado; la columna `modelo` en `## Coste`, tarea aparte).
4. Comparar modelos solo dentro de un estrato (si, con `sin-contraste`).
5. Trocear en a, b, c (si).
6. Validez con pocas tareas (publicar siempre `n` y `sin-diferencia-clara`).

### Decisiones de Carlos (2026-12-08)

1. Tareas 0.16: si, se incluyen (estrato `016/<tipo>/<complejidad>`).
2. Formula y constantes: las propuestas (pesos 5/3/1, `N_MIN = 3`, `UMBRAL_CLARO = 1,5`), fijas en el binario y fijadas por test; recalibracion con evidencia en F8-3.
3. Modelo: el anotado, con aviso en la salida; registrar el modelo realmente usado en `## Coste` va a una tarea de seguimiento.
4. Comparar modelos solo dentro de un estrato, con `sin-contraste`: aceptado con la formula.
5. Troceo: si, en a, b y c.
6. Validez con pocas tareas: publicar siempre `n` y `sin-diferencia-clara` (parte de la formula aceptada).

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-08: TASK-089a, TASK-089b, TASK-089c, todas en la misma rama. Este plan es el de TASK-089a; las demas partes se planifican al empezarlas.

## Motivo para no trocear mas (Carlos, 2026-12-08)

70 min, 10 por encima de la hora, y ya es una parte de un troceo: partirla dejaria trozos sin test propio. Aprobada entera.
