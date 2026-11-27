# Plan — TASK-162: Regla 4D: Tablas Markdown, eventos y estados

Plan del rol brainstorm-arquitectura, el único que resolvió `taskctl plan`, comprobado contra `develop` (3027de3) leyendo el código. No se han lanzado los roles de riesgos, testing ni dominio.

## Enfoque propuesto

Duracion estimada: 70 min

Ola 12 de `docs/auditoria-4d-2026-11-25.md`. Va un commit por ID, en este orden, y cada uno deja la rama en verde.

1. **4D-60: un solo lector de celdas.**
   - Se crea el módulo hoja `crate::tabla_md`, sin dependencias, con dos funciones:
     - `celdas(linea) -> Option<Vec<&str>>`: quita los espacios, exige que la línea empiece por `|`, aplica `trim_matches('|')`, parte por `|` y quita los espacios de cada celda;
     - `tabla(texto) -> Vec<Vec<(&str, &str)>>`: lee por cabecera. Es `estimacion::real::tabla` movida, con las celdas prestadas.
   - `estimacion/real.rs:132-162` pierde `tabla`.
   - `seleccion/tabla.rs:139-144` usa `celdas` y conserva su regla de saltar la fila `Id` y el separador.
   - Los tests `doctor/capacidades.rs:668` y `tablero.rs:841-842` pasan a `celdas`.
   - La variante de `plan/operacion.rs:233` lee Transiciones y se cierra en 4D-59.
2. **4D-59: un solo lector de `## Transiciones`, por cabecera y con fecha estricta.**
   - `segundos_de` pasa de `estimacion/real.rs:113` a `crate::fecha`, junto a `instante`, que es su inversa.
   - En `tarea/cuerpo.rs` se crean `FilaTransicion { fecha: Option<i64>, fase, modo }` y `Cuerpo::transiciones()`. Leen sobre `tabla_md::tabla` y `fecha::segundos_de` y conservan el orden del fichero.
   - La usan:
     - `en_pausa`, que mira la fase de todas las filas, también las de fecha ilegible;
     - `ultima_fecha`, que toma la última fila con fecha;
     - `estimacion::real::eventos`, donde las filas malas son las de `fecha.is_none()`;
     - `plan::operacion::modo_congelado`, que toma la última fila `plan` con un modo válido.
   - `## Coste` sigue en `eventos`, con `tabla_md::tabla`.
   - Los tests de integración `tests/comun/mod.rs:255` y `tests/estimacion.rs:182` y `:385` pasan a `tc2::fecha::segundos_de`.
   - `ms_de_iso` (laxa) se queda para el ISO ajeno de `inventario` y `app_github`.
3. **4D-61: una sola lista de eventos.**
   - Se crea `Eventos::instantes()` en `estimacion/real.rs`: commits, coste y transiciones, ordenados y sin repetir.
   - `progreso/calculo.rs:70-75` queda en `ev.instantes()` más `retain(<= ahora)`.
4. **4D-62: los estados salen de `tarea::modelo`.**
   - Se crean las constantes `PLANIFICADA`, `EN_DISENO`, `EN_CURSO`, `EN_REVISION`, `TERMINADA` y `DESCARTADA` en `tarea/modelo.rs`. `ESTADOS`, `ESTADOS_V1`, `ABIERTOS` y `CERRADOS` se escriben con ellas y se reexportan.
   - Se borran las copias locales:
     - `progreso/calculo.rs:21` y `:24`;
     - `toma/operacion.rs:48`;
     - `revision/operacion.rs:37`, con su reexportación;
     - `estimacion/historico.rs:23`;
     - `grafo.rs:27-31`;
     - `ciclo/liberar.rs:69`.
   - Se fusionan los que eran el mismo hecho: `alta::ABIERTOS` y `ciclo::operacion::ABIERTAS` pasan a `tarea::ABIERTOS`, y `estimacion::CERRADOS` pasa a `tarea::CERRADOS`.
   - Los subconjuntos que son reglas de cada orden se quedan, pero escritos con las constantes: `EMPEZADA`, `EMPEZABLES`, `LIBERABLES`, `PLANIFICABLES`, `EN_MARCHA` y `solape::ESTADOS`.
   - Los literales de `match` en producción pasan a las constantes: `roadmap/generar.rs`, `tablero.rs` (solo la clave) y `tarea/modelo.rs:619`. Se reapuntan los imports.
5. **4D-63: los carriles salen de `Carril`.**
   - Se borra `seleccion/tabla.rs:17` (`CARRILES`).
   - `atomo_valido` y `modelo` usan `Carril::desde` y `Carril::TODOS`.

**Dependencias:** sin ciclos nuevos. `tabla_md` y `fecha` son hojas, `tarea::cuerpo` depende de las dos, y `seleccion` de `tabla_md` y de `carril`.

**No se trocea**, aunque pase de 60 min. La consigna es no trocear, y son cinco commits independientes y en su mayoría mecánicos: otro ciclo completo costaría más de lo que ahorra.

## Reutilizacion (Regla 4D)

- **Se reutiliza:**
  - `estimacion::real::tabla` y `segundos_de`, que se mueven, no se reescriben;
  - `fecha::ms_de_iso`, `Cuerpo::seccion`, `Carril::TODOS`, `nombre` y `desde`, `tarea::ESTADOS` y `PAUSA`/`REANUDAR`;
  - los tests de `real.rs:318` y `alta.rs:1050`, que se mueven con lo suyo.
- **Se crea, y por qué:**
  - `crate::tabla_md`: `tarea` no puede depender de `estimacion`, y `seleccion` lee ADR, no tareas;
  - `Cuerpo::transiciones` y `FilaTransicion`: los cuatro lectores actuales son ad hoc;
  - `Eventos::instantes`;
  - las seis constantes de estado.
- **Unificaciones:**
  - partido de celdas: `real.rs:133-142`, `seleccion/tabla.rs:139-144`, `plan/operacion.rs:233`, `tarea/cuerpo.rs:232` y `:248`, y en tests `doctor/capacidades.rs:668` y `tablero.rs:841-842`;
  - lista de eventos: `real.rs:265-269` y `calculo.rs:70-75`;
  - estados: todo lo del paso 4;
  - carriles: `seleccion/tabla.rs:17`, la única copia.
- **No son el mismo hecho:**
  - `liberar.rs:352` y `tests/comun/ops.rs:131`: anotaciones `a|b|c`;
  - `tests/inyeccion.rs:163`: cuenta tuberías;
  - `roadmap/mermaid.rs:23-25`: clases CSS;
  - los rótulos de salida de `roadmap/generar.rs`;
  - los literales de estado en tests, que fijan el contrato del fichero.

## Riesgos aceptados y que los contiene

1. **Con la fecha estricta, `ultima_fecha` ya no cuenta una fila con fecha en forma laxa como actividad.** Lo contiene que los dos escritores (`fecha::instante` y la 0.16) solo escriben la forma exacta, que el test de `cuerpo.rs:463-465` sigue valiendo y que `liberar` combina la fecha con `actividad_rama`.
2. **Con la lectura por cabecera, una tabla escrita a mano sin la columna `fase` deja de leerse.** Lo contiene que `anadir_transicion` y la plantilla siempre escriben la cabecera; los tests de `en_pausa` y `modo_congelado` siguen como regresión.
3. **Sale API pública que solo usan el crate y sus tests:** `estimacion::real::{tabla, segundos_de}`, `grafo::{PLANIFICADA, TERMINADA, DESCARTADA}`, `revision::EN_REVISION` y `progreso::calculo::EN_CURSO`. No se dejan alias de compatibilidad.
4. **4D-62 toca unos 20 ficheros.** Es mecánico y el compilador señala cada sitio; lo contiene la suite completa.

## Plan de pruebas

Cada test, con su mutante en rojo:

- **`celdas_de_una_fila`** (`tabla_md`): sin `|` da `None`, las celdas salen sin espacios y `|| 3 |` da `["3"]`. Mutante: quitar el `trim` de cada celda.
- **`tabla_por_cabecera`** (`tabla_md`, sale de `real.rs`): salta la cabecera y el separador. Mutante: `skip(2)` por `skip(1)`.
- **`segundos_de_solo_la_forma_exacta`** (`fecha`, sale de `real.rs`). Mutante: quitar `b.len() == 20 &&`.
- **`transiciones_por_cabecera_y_fecha_estricta`** (`tarea/cuerpo.rs`): columnas en otro orden y una fila `2026-11-20`; `ultima_fecha` la salta, `eventos` la cuenta como mala, y `en_pausa` y `modo_congelado` leen por cabecera. Mutantes: `ms_de_iso` en vez de `segundos_de`, y leer la fase por posición.
- **`instantes_ordenados_sin_repetir`** (`estimacion/real.rs`). Mutante: quitar `dedup()`.
- **`estados_salen_de_sus_constantes`** (`tarea/modelo.rs`, sale de `alta.rs`). Mutante: quitar `EN_REVISION` de `ABIERTOS`.
- **`fuera_del_vocabulario_es_error`** (`seleccion/tabla.rs`, ampliado): todo `Carril::TODOS` se acepta. Mutante: `Carril::TODOS[..3]`.

Como regresión, la suite completa, en especial la paridad con la PoC de F1-17, `progreso::calculo`, `las_tablas_del_adr_se_leen`, `la_tabla_compilada_es_la_de_f1_13`, y los tests de `liberar`, `roadmap` y `tablero`.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»). Se aplica la opción recomendada en cada una:

1. **Regla de fecha en Transiciones:** estricta (`fecha::segundos_de`). Es la forma que escriben `instante` y la 0.16, y la laxa cambiaría la paridad de la estimación con la PoC de F1-17.
2. **Lector de tablas:** en un módulo hoja nuevo, `crate::tabla_md`.
3. **Alcance de 4D-62:** todos los sitios de producción, no solo los que nombra la auditoría. Los literales de los tests no se tocan.
4. **Subconjuntos con el mismo valor** (`EMPEZADA` con `solape::ESTADOS`, y `EMPEZABLES` con `PLANIFICABLES`): se dejan separados, escritos con las constantes, porque son reglas de órdenes distintas.
5. **Test que escanee el código en busca de nombres de estado escritos a mano:** no se añade.
