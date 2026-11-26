# Plan — TASK-153: Regla 4D: SHA y primera linea de stderr

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 45 min

Señales: 7 ficheros de código (`git/mod.rs`, `hallazgos/orden.rs`, `hallazgos/ronda.rs`, `verificacion/informe.rs`, `plataforma/conexion.rs`, `git/puerto.rs`, `confianza/cierre.rs`, más `estado/transaccion.rs` y `verificacion/ejecutar.rs` para las llamadas), una capa (utilidades) y 3 criterios. **No se trocea.** Un commit por ID del informe (`docs/auditoria-4d-2026-11-25.md`, ola 3).

1. **4D-06: una sola validación de SHA de commit.**
   - Se crea `git::es_sha(t)` en `git/mod.rs`: 40 o 64 caracteres hexadecimales en minúsculas (SHA-1 o SHA-256, como los da git y la API de GitHub).
   - La usan `hallazgos::orden` (se borra su `es_sha` local), `hallazgos::ronda::anterior` (hoy 40 con mayúsculas), `verificacion::informe` (hoy 40 en minúsculas), `plataforma::conexion` (se borra `sha_valido`, o se deja de envoltorio si tiene llamadores fuera; se mira con `git grep`) y la guarda de `git::puerto::borrar_rama_de_estado` (hoy 40 o más hexadecimales).
   - Con un repo SHA-256, `desde` y `ronda::anterior` aceptan el mismo commit.
2. **4D-07: un solo sha256 en hexadecimal.** `confianza::cierre::sha_hex` (ring) se borra. Sus llamadas (`cierre.rs:353`, `:385`, `confianza/mod.rs:110` y `verificacion/ejecutar.rs:156`) usan `distribucion::sha256::hex`, que ya usan `actualizar_cli`, `inventario`, `seleccion` y `version`. Si `ring` queda sin otro uso en `tc2`, se quita del `Cargo.toml` del crate; si tiene otros usos, se queda.
3. **4D-08: una sola primera línea de stderr.**
   - En `git::puerto` se añade `primera_linea_no_vacia(t) -> Option<&str>`, y `primera_linea` pasa a ser `primera_linea_no_vacia(t).unwrap_or("sin mensaje")`, sin cambiar su salida.
   - `estado::transaccion::denegada` usa `primera_linea_no_vacia` y conserva su `txt::SIN_MENSAJE` traducido cuando no hay mensaje. La regla de qué línea se toma queda en un sitio. El literal sin traducir de `primera_linea` se anota como divergencia previa para la ola de i18n; no se cambia aquí, porque cambiaría líneas de contrato de otras órdenes.

## Reutilizacion (Regla 4D)

- `git::es_sha` sustituye a cuatro reglas (`hallazgos::orden::es_sha`, la de `ronda::anterior` en línea, la de `verificacion::informe` en línea y `plataforma::conexion::sha_valido`) más la guarda de `puerto`: la regla queda en un sitio. Va en `git` porque un SHA de commit es un concepto de git.
- Se reutiliza `distribucion::sha256::hex`, ya en uso en cuatro módulos. No se crea nada.
- Se reutiliza `git::puerto::primera_linea`, partida en dos para que el caso vacío lo decida cada llamador.
- Buscado con `git grep`: `is_ascii_hexdigit`, `'a'..='f'`, `b'a'..=b'f'`, `len() == 40`, `sha_hex`, `sha256::hex`, `find(|l| !l.is_empty())` y `primera_linea`.

## Riesgos aceptados y que los contiene

- **SHA en mayúsculas.** `ronda::anterior` deja de aceptarlos. La API de GitHub los da siempre en minúsculas. Lo contiene un test con un SHA de 64 y otro en mayúsculas.
- **Cambio de crate de hash.** `confianza` pasa de `ring` a la implementación propia de `distribucion`. Lo contiene un test con el vector conocido de sha256 de una cadena vacía o de «abc», en `confianza`, que compara con el valor esperado.

## Plan de pruebas

Tests nuevos por criterio:

- **4D-06 (2 tests):**
  - `git::es_sha` con la tabla de 40 y 64 válidos y de 39, 41, mayúsculas, `g` y vacío inválidos;
  - `ronda::anterior` con un `head_sha` de 64 caracteres.
  - Mutante: `es_sha` solo con 40 → rojo.
- **4D-07 (1 test):** el `id` de confianza o el `sha` de un cierre de un contenido conocido dan el sha256 esperado. Mutante: devolver otro hash → rojo.
- **4D-08 (1 test):** `primera_linea_no_vacia` y `denegada` con stderr vacío (texto traducido) y con líneas en blanco delante. Mutante: tomar la primera línea aunque esté vacía → rojo.
- **Tests pesados:** ninguno.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»):

1. El SHA válido es de 40 o 64 caracteres y en minúsculas: sí (opción recomendada).
2. El literal «sin mensaje» de `primera_linea` sigue sin traducir en esta ola y se anota para la de i18n: sí.
