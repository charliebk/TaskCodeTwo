---
formato: 2
id: "TASK-163"
titulo: "Regla 4D: Listas repetidas en verificacion, revision e i18n"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-163-regla-4d-listas-repetidas-en-verificacio"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1793658
tokens_implementacion: 21589923
tokens_revision: 13981584
creado: "2026-11-26"
actualizado: "2026-11-27"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

perfiles, check revision-ia y nombres de petición con una sola fuente; USO global generado de los USO_*, todos() comprobado contra los módulos y un solo recorrido de huecos. (docs/auditoria-4d-2026-11-25.md, ola 13)

## Criterios de aceptacion
- [ ] 4D-64 (Duplicacion IMPORTANTE, crates/tc2/src/verificacion/ejecutar.rs:40) corregido y comprobado contra el informe: La lista de perfiles de F1-7 está en PERFILES de ejecutar.rs:40, en crates/tc2/src/verificacion/informe.rs:21 y en el match de perfil_de (ejecutar.rs:305-310), sin test que las compare
- [ ] 4D-65 (Duplicacion IMPORTANTE, crates/tc2/src/hallazgos/ronda.rs:112) corregido y comprobado contra el informe: Qué check revision-ia cuenta se decide dos veces en el mismo fichero: revision_de_origen (:112-115) y el retain de elegir (:159-164)
- [ ] 4D-66 (Duplicacion IMPORTANTE, crates/tc2/src/plan/operacion.rs:253) corregido y comprobado contra el informe: Dos lectores de los nombres peticion-x-n.md con reglas de número distintas: ronda_mayor y juegos_de_rondas (crates/tc2/src/plan/aprobar.rs:126-150)
- [ ] 4D-67 (Duplicacion IMPORTANTE, crates/tc2/src/i18n/catalogo/cli.rs:13) corregido y comprobado contra el informe: Divergente. El USO global reescribe a mano el uso de cada orden y ya le faltan doctor --recursos, init --aplicar-puertas, status --seguir y la orden seleccion entera; la fuente son los USO_* de cada orden
- [ ] 4D-68 (Duplicacion IMPORTANTE, crates/tc2/src/i18n/catalogo/mod.rs:33) corregido y comprobado contra el informe: todos() repite a mano los pub mod de mod.rs:4-27; si se quita uno, catalogo_completo (crates/tc2/src/i18n/mod.rs:441) deja de revisarlo sin avisar
- [ ] 4D-69 (Duplicacion IMPORTANTE, crates/tc2/src/i18n/mod.rs:289) corregido y comprobado contra el informe: El recorrido de huecos con llaves está en Mensaje::texto y en huecos (crates/tc2/src/i18n/mod.rs:341-357); si cambia la sintaxis, catalogo_completo compara otros huecos

## Resultado

Que se hizo, por ID, en el orden del plan (69, 68, 67, 64, 65, 66; rutas
relativas a `crates/tc2/`):

- **4D-69 — `0cd2918`.** `enum Trozo { Literal, Hueco }` y `fn recorrer` privados
  en `src/i18n/mod.rs`: unico recorrido de la sintaxis `{nombre}`. `Mensaje::texto`
  y `huecos` lo usan; una `{` suelta sigue saliendo como literal. Test ampliado:
  `huecos_y_sustitucion` (`{a}{b}`, `{}`, `{A}` y `{` al final, en `texto` y `huecos`).
- **4D-68 — `c899587`.** `macro_rules! modulos` en `src/i18n/catalogo/mod.rs`
  declara los 24 `pub mod` y genera `todos()` desde la misma lista. Sin test nuevo
  (unica por construccion).
- **4D-67 — `93663b4`.** `catalogo::usos()` (entradas cuyo ultimo segmento empieza
  por `USO_`); `cli::USO` pasa a `"Uso: tc2 --version | tc2 {ordenes}"`; en `lib.rs`,
  `fn uso_global(idioma)` une los cuerpos (tras el primer `": "`) con `" | tc2 "` y
  la usan los brazos de orden ausente y desconocida. `USO_CONFIAR` se parte en
  `USO_CONFIAR` (sin hueco) y `CLAVES_CONFIABLES` (`{uso} (se pueden confiar:
  {claves})`); `confianza::orden` los compone y el texto final no cambia. Aparecen
  `doctor --recursos`, `init --aplicar-puertas`, `status --seguir` y `seleccion`.
  **D1 (opcion B):** borrado `cli::USO_NEW`; `alta.rs` usa `importar::USO_NEW_CAMPOS`
  para `sin-titulo`; no aparecio diferencia de texto que la desaconsejara.
  Tests: `uso_global_sale_de_los_uso` (lib.rs, es y en), `usos_con_prefijo_y_sin_huecos`
  (i18n/mod.rs) y `new_y_actualizar_rama_en_ingles_mismo_stdout_y_codigo` actualizado (D1).
- **4D-64 — `ff4281d`.** `impl Perfiles` en `src/config/mod.rs` con `RAPIDA`,
  `IMPACTO`, `COMPLETA`, `PESADA`, `NOMBRES` y `fn de(&self, nombre)` (match con las
  constantes como patron). Borrados `verificacion::ejecutar::PERFILES`,
  `verificacion::informe::PERFILES` y `perfil_de` (pasa a `v.perfiles.de(perfil)`);
  `perfil == Perfiles::RAPIDA` en `ejecutar.rs` y las constantes en
  `config/claves.rs`. Tests: `perfiles_una_sola_fuente` (nuevo) y el test de esquema
  de `informe.rs` (`el_fixture_se_lee_y_el_revisor_lo_cita`) compara el `enum` de
  `perfil` con `NOMBRES`.
- **4D-65 — `2d28b19`.** `CheckRun::es_revision_de(origen)` y `CheckRun::terminado()`
  en `src/hallazgos/ronda.rs`; `revision_de_origen` (`find` + `filter`) y el `retain`
  de `elegir` las usan, misma semantica. Test: `una_sola_regla_del_check_revision_ia`.
- **4D-66 — `8c0bd94`.** `numero_de_ronda(n)` (entero positivo, sin ceros delante,
  cabe en `u32`) y `ronda_de_peticion(nombre)` (la ronda solo si el nombre sale
  identico de `nombre_peticion_rol`/`_unificador`/`_redaccion`) en
  `src/plan/plantillas.rs`. `ronda_mayor` toma como testigo la peticion del
  unificador o de redaccion de esa ronda y lista solo nombres escritos;
  `juegos_de_rondas` agrupa por `u32` y reconoce el rol comparando con
  `nombre_peticion_rol`; `guardar::destino_valido` usa `numero_de_ronda` y
  `nombre_peticion_rol`. Tests: ampliado `nombres_de_fichero_de_la_016` (ida y vuelta
  y rechazos) y nuevo `ronda_mayor_y_juegos_coinciden_con_ceros_delante`.
- **`f3f624b`**: `cargo fmt --all` sobre lo de 4D-66 y 4D-67 (commit aparte de formato).

**Divergencias con el plan:**

1. `numero_de_ronda` rechaza tambien `0` (no solo los ceros delante): es la regla
   que ya tenia `guardar.rs` (su test exige rechazar `riesgos-0`) y tc2 no escribe
   la ronda 0. `ronda_mayor` y `juegos_de_rondas` dejan de contar `-0`.
2. Un commit de formato (`f3f624b`) aparte de los seis por ID.
3. `ronda_de_peticion` devuelve solo el numero (`Option<u32>`), no el rol: los
   lectores identifican el rol comparando con los escritores.

**Visto fuera del plan (sin tocar):**

- `cli::TITULO_ENTRE_COMILLAS` repite un trozo del uso de `new`
  (`new [--json] "<titulo>"`) dentro de su texto.
- `esquemas/config.schema.json` lleva las claves `rapida`/`impacto`/`completa`/`pesada`
  de los perfiles (generado de `config/claves.rs`, que ya usa las constantes; no
  comprobado si hay test que lo regenere y compare).
- Los nombres de los campos de `struct Perfiles` siguen siendo la clave serde;
  `perfiles_una_sola_fuente` ata cada nombre de `NOMBRES` a su campo.
- El uso global queda en el orden del catalogo y con alternativas internas sin
  `tc2 ` delante (p. ej. las de `hallazgos`), como se acepto en D4.

**Suite:** `cargo fmt --all` sin cambios pendientes, `cargo clippy --workspace
--all-targets -- -D warnings` sin avisos, `cargo test --workspace --no-fail-fast`:
**926 pasados, 0 fallidos, 13 ignorados** (51 suites), sin relanzar nada.

## Autorrevision

- 4D — f3f624b: helper buscado, usos buscados, criterios citados, 10 tests mutados
  - M1 (4D-69): `es_nombre(..)` por `!tras[..fin].is_empty()` en `recorrer`. ROJO:
    `huecos_y_sustitucion` (revienta `texto` con `{A}`). Restaurado.
  - M2 (4D-68): quitar `toma` de `modulos!`. No compila (`unresolved import
    crate::i18n::catalogo::toma`). Restaurado.
  - M3 (4D-67): `usos()` se salta `::seleccion::`. ROJO: `uso_global_sale_de_los_uso`.
    Restaurado.
  - M4 (4D-67): filtro `starts_with("USO")` en vez de `"USO_"`. ROJO:
    `usos_con_prefijo_y_sin_huecos`. Restaurado.
  - M5 (D1): `sin-titulo` con `USO_IMPORT` en `alta.rs`. ROJO:
    `new_y_actualizar_rama_en_ingles_mismo_stdout_y_codigo`. Restaurado.
  - M6 (4D-64): cruzar los brazos `RAPIDA`/`IMPACTO` de `Perfiles::de`. ROJO:
    `perfiles_una_sola_fuente`. Restaurado.
  - M7 (4D-64): `NOMBRES` con `COMPLETA` en lugar de `PESADA`. ROJO:
    `el_fixture_se_lee_y_el_revisor_lo_cita` (enum del esquema). Restaurado.
  - M8 (4D-65): quitar `&& self.id != 0` de `CheckRun::terminado`. ROJO:
    `una_sola_regla_del_check_revision_ia`. Restaurado.
  - M9 (4D-66): quitar `!n.starts_with('0')` de `numero_de_ronda`. ROJO:
    `nombres_de_fichero_de_la_016` y `destinos_de_la_lista`. Restaurado.
  - M10 (4D-66): testigo de `ronda_mayor` con el lector antiguo (prefijo + `parse`).
    ROJO: `ronda_mayor_y_juegos_coinciden_con_ceros_delante`. Restaurado. (Un
    mutante que solo agrupaba `juegos_de_rondas` por `parse` quedo VERDE: la
    comparacion con `nombre_peticion_rol` ya rechaza `-01`; doble defensa.)
- rust-wasm-reviewer — 93f5c39
- 4D menores — 1daedda: usos buscados (CLAVES_CONFIABLES, USO_CONFIAR), 1 test mutado (claves cambiadas: rojo)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T15:27:19Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T15:41:34Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T15:41:36Z | start | automatico | persona | 0.19.0 |
| 2026-11-27T16:46:12Z | review | automatico | persona | 0.19.0 |
| 2026-11-27T19:09:18Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T15:41:33Z | diseno | agente:a06a34a84cea14718 | 64 | 89318 | 1677385 | 26891 | 46 | 1793658 | - | - |
| 2026-11-27T16:46:12Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 22 | 12869 | 9175543 | 3805 | 0 | 9192239 | - | - |
| 2026-11-27T16:46:12Z | implementacion | agente:af81f70f9cd3cd2e0 | 174 | 402992 | 11939618 | 54900 | 24 | 12397684 | - | - |
| 2026-11-27T18:13:31Z | revision | agente:ac255d28aa9ec8be5 | 160 | 213125 | 13726595 | 41704 | 33 | 13981584 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-11-27T18:16:11Z: ronda 1; commit revisado 781a577710f11198874b3eda21f4228c5fc322c2; commit verificado 1daedda3c2da36a69d11789ee7d84c451c193b15; ficheros: crates/tc2/src/confianza/mod.rs; corregidos: MEN-1; pendientes: MEN-2

## Duracion

- Estimada: 95 min
- Real (de la rama abierta al cierre con merge, sin pausas): 208 min
- Paso de la hora: 208 min reales frente a 95 estimados
- Cierre (finish): 3173 s, de 2026-11-27T18:16:25Z a 2026-11-27T19:09:18Z
