# Plan — TASK-089c: F8-6 Medicion del acierto de skills, agentes y modelo (parte c)

(Parte c del troceo de TASK-089. El diseno es el del rol de arquitectura de
TASK-089, con las decisiones de Carlos del 2026-12-08, en
`tareas/04-terminadas/TASK-089a/planificacion/plan-final.md`. No se relanza el
rol: la formula ya esta hecha en TASK-089b y aqui solo se lleva al informe por
version.)

## Enfoque propuesto

Duracion estimada: 45 min (1 fichero de codigo, `metricas/mod.rs`; solo presentacion; 2 criterios; 1 test nuevo y uno ampliado)

1. **Extraer de `salida_acierto`** (TASK-089b) las dos piezas que comparten `--acierto` y `--informe`:
   - `acierto_json(filas, idioma) -> Value`, con `conjuntos`, `escapados` y `nota`;
   - `tabla_acierto(filas, idioma) -> String`, con las tablas de grupos, veredictos y escapados mas la nota;
   - `peor_de` ya existe.
   `salida_acierto` pasa a usarlas: su salida no cambia (lo fija `orden_metricas_acierto`).
2. **`--informe X.Y.Z`**:
   - `orden` pasa a `salida_informe` las filas cuya `version_cierre` es la del informe; `medir` ya deja solo las terminadas.
   - La linea gana `peor=` (y `escapados=`) calculados solo con esas filas.
   - En texto, detras de la tabla del informe, va el bloque de acierto.
   - Con `--json`, el hermano `acierto` va junto a `informe`.
   - El rechazo `version-sin-tareas` no cambia.
3. **Sin i18n nuevo**: se reutilizan `CABECERA_ACIERTO`, `CABECERA_VEREDICTO`, `CABECERA_ESCAPADOS` y `NOTA_ACIERTO`.

## Reutilizacion (Regla 4D)

- De TASK-089b: `acierto::medir`, `acierto::escapados_de` y `peor_de`.
- Las dos funciones extraidas sirven a las dos salidas, para no duplicar el bloque.
- Del informe: `informes_de`, `salida_informe` y `tabla_informe`.

## Lo que el rol no cubrio

No se relanzo el rol (ver cabecera).

## Riesgos aceptados y que los contiene

- Con una version de pocas tareas casi siempre saldra `peor=sin-datos-suficientes`: es lo honesto, y se publica `n`.
- Varios `--repo`: el bloque mide las tareas de la version de todos los proyectos juntas, porque los estratos ya separan lo comparable; el informe por proyecto sigue igual.

## Plan de pruebas

- Criterio 1: el test de integracion de `--informe` de `tests/metricas.rs` comprueba `peor=` en la linea, el bloque en texto y el hermano `acierto` en `--json`. Ademas, un unitario de `mod.rs`, `acierto_json_solo_con_las_filas_dadas`, fija que el bloque no ve las tareas de otra version.
- Criterio 2: la evidencia es F8-6 entera:
  - metricas (089b) e informe por version (089c);
  - hallazgos por revisora y por rol, y coste por modelo (RF-15), con la decision anotada (RR-17);
  - cifras por version (RR-05).
- 1 o 2 tests nuevos; ninguno pesado.

## Lo que necesita decision de una persona

Nada nuevo.

## Motivo para no trocear mas

45 min, por debajo de la hora.
