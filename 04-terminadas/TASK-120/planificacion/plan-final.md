# Plan — TASK-120: Seguimiento de F3-2: menores aceptados de tc2 import

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 110 min (de la rama abierta al merge; senales: cuatro arreglos en `importar/fichero.rs` e `importar/mod.rs`, unas lineas en `lib.rs` y `alta.rs`, textos ES/EN en `i18n/catalogo/importar.rs`, ~8 tests unitarios con `EnMemoria`, una linea en la adenda F3-2 del ADR F1-9). Trocear: no (los cuatro criterios tocan `cabecera`, `Importar::aplicar` e `importar_en`).

1. **C1 cabecera** (`fichero.rs::cabecera`): salta las lineas en blanco iniciales y compara apertura y cierre con `l.trim_end() == "---"`. Los numeros de linea salen del indice original (`linea=` no se mueve).
2. **C4b error de dependencia externa con `referencia=` y `linea=`**: `Fallo::Rechazada` no lleva claves (`estado/transaccion.rs:34-45`), asi que `Importar` guarda el rechazo en un `RefCell<Option<(String, usize)>>` (como ya guarda `plan`); un helper `con_rechazo(i, &op)` anade las claves en `importar_en` (tras `alta::referencia_a_uso`) y en `simular` (rama `Err`), en el orden del error local: `linea=` y `referencia=`.
3. **C3 `tarea.md` ilegible** (`Importar::aplicar`): antes de `alta::de_formato2`, si alguna `Leida` con carpeta numerada (`alta::numero`) es `Err(_)`, `Fallo::rechazada("tarea-ilegible", …)` con la ruta en el diagnostico (todo o nada de F1-2). `new` no cambia.
4. **C2 renombrar no duplica** (`Importar::aplicar`): si el lote viene del nombre del fichero, ademas del prefijo `lote/` cuenta como importada cualquier tarea cuyo `lote` acabe en `/<clave>` y cuyo titulo sea duplicado exacto (`tarea::texto::parecido(...) == Some(Parecido::Duplicado)`). Constructor `Importar::sin_cabecera(self)` como `con_ocupados`/`con_commits`. Con `lote:` en el fichero, nada cambia.
5. **C4a y C4c avisos**: `Plan` gana `descartadas: Vec<String>` (dependencias externas con `estado == DESCARTADA`); `importar_en` decide el aviso de sprint 0 (sin `sprint:` ni `--sprint` y `creadas > 0`). Se publican en stderr con codigo 0 por el canal de parecidas (`lib.rs::con_aviso`): `orden` gana `avisos: &mut Vec<Mensaje>`. Con D5 (b), `new --dependencia` a una descartada tambien avisa con el mismo helper de `alta.rs`.
6. La adenda F3-2 del ADR F1-9 cuenta en una linea la regla de C2; la ayuda recomienda `lote:` en la cabecera.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `crate::tarea::texto::parecido` y `Parecido::Duplicado` (`tarea/texto.rs:167`) para el «titulo igual» de C2.
- `crate::tarea::DESCARTADA` (`tarea/modelo.rs:27`).
- `alta::numero` y el filtro de `alta::de_formato2` (`alta.rs:536`) para decidir que es un `tarea.md` de tarea (C3).
- `alta::referencia_a_uso` y `REFERENCIA_INEXISTENTE` (`alta.rs:119-129`).
- Patron `RefCell` de salida de `Importar::plan` y `Alta::parecidas`.
- Canal `lib.rs::con_aviso` (stderr, codigo 0, F2-4b D1) y `Mensaje::texto(idioma)`.
- `estado::prueba::EnMemoria` y `prueba::md(id, DESCARTADA, …)`; helpers `ok()` y `motivo()` de `fichero.rs`.
- Nuevo: `Importar::sin_cabecera()` (no hay forma de saber de donde salio el lote); `Plan::descartadas` y campo `rechazo` (`Fallo` no transporta claves; tocar el enum afecta a todas las operaciones); mensajes `DEPENDENCIA_DESCARTADA`, `SPRINT_CERO`, `TAREA_ILEGIBLE`; un `con_avisos` fino en `lib.rs` que comparte la condicion `codigo == 0` con `con_aviso`.
- Descartado: `claves` en `Fallo::Rechazada`; validar externas antes de la transaccion; exigir `lote:` (rompe C8 de TASK-029).

## Lo que el rol no cubrio

- C1: si saltar blancos convierte en `cabecera-invalida` un fichero real que empiece con `---` como regla horizontal (riesgos).
- C2: si «misma clave y titulo identico en otro lote» es la identidad correcta; `hito-37.md` frente a `hito_37.md` con titulos distintos sigue igual (dominio).
- C3: cuanto molesta bloquear el import con un `tarea.md` roto (riesgos y dominio).
- C4: si una dependencia descartada deberia rechazarse en vez de avisar (dominio).
- Rendimiento de C2 (una pasada lineal, sin lecturas nuevas) no medido; plan de pruebas no contrastado por testing.

## Riesgos aceptados y que los contiene

- C3 bloquea cualquier import con un `tarea.md` ilegible aunque no tenga relacion: el diagnostico nombra la ruta, `doctor` ya avisa y no se escribe nada.
- C1: un fichero con blancos y `---` como separador pasaria a leerse como cabecera: test C8 de `tests/importar.rs` (fichero real de la 0.16) y `--simular`.
- C2: si un titulo editado no coincide exacto, renombrar vuelve a duplicar: el aviso de parecidas sigue saliendo.
- Avisos solo en stderr, sin claves nuevas en el contrato (D4): precedente de parecidas.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 (`importar/fichero.rs`) `cabecera_tolerante_a_espacio_final_y_blancos_previos`: `"--- \nlote: x\nsprint: 3\n--- \n### A1 a\n> o\n- c\n"` y `"\n\n---\nlote: x\n---\n### A1 a\n> o\n- c\n"` dan `nombre=Some("x")` y `linea` de A1 5 y 6. Mutantes: quitar `trim_end()`, no saltar blancos, `linea` desde el recorte.
- C2 (`importar/mod.rs`, `EnMemoria`): `renombrar_sin_cabecera_no_duplica` (TASK-001 con `lote: "lote/A1"`, titulo "A1 Uno", importado como `lote-copia` con `.sin_cabecera()` -> `creadas=0, existentes=["TASK-001"]`); `la_segunda_via_exige_titulo_y_solo_sin_cabecera`. Mutantes: quitar la segunda via; no comparar titulos; aplicarla con cabecera.
- C3 `tarea_ilegible_rechaza_el_import`: `TASK-001/tarea.md` corrupto -> `Rechazada{motivo:"tarea-ilegible"}`; formato 1 o carpeta con sufijo no rechaza. Mutantes: quitar la comprobacion; contar formato 1 como ilegible.
- C4 (4 tests: tres clausulas independientes y la misma regla en `new` por D5): `dependencia_descartada_avisa`; `externa_inexistente_lleva_referencia_y_linea`; `sprint_cero_sin_cabecera_ni_opcion_avisa` (funcion pura); `new --dependencia` a una descartada avisa. Mutantes: no rellenar / comparar con `ABIERTOS`; no anadir claves; invertir la condicion.
- Regresion: `tests/importar.rs` completo (C1-C8 de TASK-029), sobre todo C8.

## Lo que necesita decision de una persona

- D1 cabecera con `--- ` o blancos antes: (a) se reconoce [recomendada]; (b) se rechaza; (c) solo se avisa.
- D2 identidad sin cabecera: (a) tambien «misma clave en cualquier lote y titulo duplicado» [recomendada]; (b) exigir `lote:`; (c) slug y avisar.
- D3 `tarea.md` ilegible: (a) se rechaza el import [recomendada]; (b) se avisa y sigue.
- D4 canal de avisos: (a) solo stderr con codigo 0 [recomendada]; (b) stderr y claves en el contrato.
- D5 regla de la descartada: (a) solo `import`; (b) tambien `new --dependencia` [recomendada].
- Suposiciones: el fichero 0.16 de C8 no empieza con blancos y `---` (se confirma ejecutando C8); no hay otra orden que bloquee por `tarea.md` ilegible.

## Respuestas de la persona (consigna 2026-11-28: «terminamos todas las de H0», opcion recomendada; 2026-11-29: ciclo corto)

- D1: a. D2: a. D3: a. D4: a. D5: b.
- Trocear: no.
- Ciclo corto: los MENOR de revision se aceptan o pasan a tarea nueva salvo correccion trivial; solo la CI `ci`.
