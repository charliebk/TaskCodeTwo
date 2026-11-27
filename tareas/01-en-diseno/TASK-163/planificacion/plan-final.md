# Plan — TASK-163: Regla 4D: Listas repetidas en verificacion, revision e i18n

Plan del rol brainstorm-arquitectura, el único que resolvió `taskctl plan`, verificado contra `develop`. No se han lanzado los roles de riesgos, testing ni dominio. Las líneas de 4D-69 se han movido (hoy son `i18n/mod.rs:149-217`), pero el contenido es el mismo.

## Enfoque propuesto

Duracion estimada: 95 min

Cada hallazgo deja una sola fuente, en el sitio de quien escribe o declara ese dato. Las dos listas de i18n se generan; no se fijan con un test que compare. Va un commit por ID, en este orden: 69, 68, 67, 64, 65 y 66.

1. **4D-69: un solo recorrido de huecos.**
   - En `i18n/mod.rs` se crea un `fn recorrer(plantilla, cada: impl FnMut(Trozo))` privado, con `enum Trozo { Literal, Hueco }`.
   - `Mensaje::texto` y `huecos` lo usan. Un `{` suelto sigue saliendo como literal.
2. **4D-68: `todos()` se genera de los módulos.**
   - En `i18n/catalogo/mod.rs` se crea `macro_rules! modulos { ... }`, que declara los `pub mod` y genera `todos()` desde la misma lista.
   - Sustituye a los 24 `pub mod` y a la lista de `todos()`.
3. **4D-67: el USO global se genera de los `USO_*`.**
   - En `catalogo/mod.rs` se crea `pub fn usos()`, que filtra `todos()` por las claves cuyo último segmento empieza por `USO_`.
   - `cli::USO` pasa a `"Uso: tc2 --version | tc2 {ordenes}"`.
   - En `lib.rs`, una sola `fn uso_global(idioma)` la usan los dos brazos. Une los cuerpos de `usos()` (lo que va detrás del primer `": "`).
   - `USO_CONFIAR`, el único con hueco, se parte en `USO_CONFIAR` sin hueco y `CLAVES_CONFIABLES { "{uso} (se pueden confiar: {claves})" }`. El texto final de `confianza` no cambia.
   - Con esto aparecen solos `doctor --recursos`, `init --aplicar-puertas`, `status --seguir` y `seleccion`.
   - Los dos usos de `new`, `USO_NEW` (`cli.rs:40`) y `USO_NEW_CAMPOS` (`importar.rs:120`), quedan en uno solo (decisión D1).
4. **4D-64: los perfiles de F1-7 en una sola fuente.**
   - En `config/mod.rs`, junto a `struct Perfiles`, se crean las constantes `RAPIDA`, `IMPACTO`, `COMPLETA` y `PESADA`, `NOMBRES: [&str; 4]` y `fn de(&self, nombre) -> Option<&PerfilVerificacion>`, cuyo `match` usa las constantes como patrón.
   - Se borran `verificacion/ejecutar.rs:40` e `informe.rs:21`, y `perfil_de` pasa a `v.perfiles.de(perfil)`.
   - Usan también las constantes `ejecutar.rs:272` (`perfil == "rapida"`) y `config/claves.rs:257-260`.
5. **4D-65: una sola regla del check `revision-ia`.**
   - En `hallazgos/ronda.rs` se crean `CheckRun::es_revision_de(origen)` (nombre + App) y `CheckRun::terminado()` (`completed` y `id != 0`).
   - `revision_de_origen` y el `retain` de `elegir` las usan, sin cambiar la semántica.
6. **4D-66: un solo lector de nombres de petición.**
   - En `plan/plantillas.rs`, junto a los escritores, se crean `numero_de_ronda(n)` (dígitos, sin ceros delante, que quepa en `u32`) y `ronda_de_peticion(nombre)`.
   - `ronda_mayor` (`operacion.rs`) cuenta solo los nombres que salen idénticos de los escritores.
   - `juegos_de_rondas` (`aprobar.rs`) agrupa por `u32`.
   - Hay un tercer lector, `guardar.rs:35-47`, que pasa a `numero_de_ronda` y a `nombre_peticion_rol`.

**No se trocea**, aunque pase de 60 min. Son seis correcciones con un commit por ID y sin cambio de contrato público. La única dependencia (67 sobre 68 y 69) va en orden dentro de la misma tarea, y la consigna es no trocear.

## Reutilizacion (Regla 4D)

- **Se reutiliza:**
  - `Texto::en_idioma`, `huecos`, `textos!` y `catalogo::todos()`;
  - los escritores `nombre_peticion_rol`, `nombre_peticion_unificador` y `nombre_peticion_redaccion`, y `roles::todos()`;
  - `struct Perfiles`, como dueño de los nombres de perfil;
  - el test de esquema de `informe.rs:238-250`, que se extiende.
- **Se crea:**
  - `recorrer`/`Trozo`, la macro `modulos!`, `usos()`, `uso_global` y `CLAVES_CONFIABLES`;
  - `Perfiles::{NOMBRES, de}`;
  - `CheckRun::{es_revision_de, terminado}`;
  - `numero_de_ronda` y `ronda_de_peticion`.
- **No se unifican, porque son otro concepto:**
  - `carril::NOMBRES_PERFIL`: perfil de política;
  - `github.rs:517`: otro tipo, `CheckRunApi`;
  - `tarea/modelo.rs:875` y `plataforma/errores.rs:76`: otras reglas de número;
  - el `enum` del esquema JSON, que queda fijado por test;
  - el texto de `USO_VERIFICAR`, que también se fija por test, porque `concat!` no acepta constantes.

## Riesgos aceptados y que los contiene

- **El uso global cambia de orden y se alarga.** Pasa al orden del catálogo y lleva los usos completos. Lo contienen el test de 4D-67 y `tests/cli.rs:53-57`, que solo exige el prefijo.
- **`pub mod` dentro de una macro.** Un nombre mal escrito no compila.
- **El filtro por `USO_` mete cualquier entrada nueva con ese nombre.** Es lo que se busca, y lo fija el test de prefijo sin huecos.
- **Los nombres de petición con ceros delante se ignoran ahora en los tres lectores.** tc2 no los escribe.
- **D1 cambia el diagnóstico del uso de `new`.** Se actualiza su test.

## Plan de pruebas

Cada test, con su mutante en rojo:

- **4D-69:** se amplía `huecos_y_sustitucion` con `{a}{b}`, `{}`, `{A}` y `{` al final. Mutante: cambiar `es_nombre` en `recorrer`, que pone en rojo `texto` y `huecos` a la vez.
- **4D-68:** sin test nuevo, porque la lista es única por construcción. Mutante: quitar un nombre de `modulos!`, que no compila.
- **4D-67:**
  - `uso_global_sale_de_los_uso`, en español y en inglés, con las cuatro órdenes que faltaban;
  - `usos_con_prefijo_y_sin_huecos`.
  - Mutante: que `usos()` se salte un módulo.
- **4D-64:**
  - `perfiles_una_sola_fuente`: `de(NOMBRES[i])` da su timeout, `de("x")` da `None` y `USO_VERIFICAR` contiene `NOMBRES.join("|")`;
  - el test de esquema compara el `enum` con `NOMBRES`.
  - Mutante: cruzar dos brazos de `de`.
- **4D-65:** el check más nuevo, en curso, con otro anterior terminado, más el caso con `id == 0`. Mutante: quitar `&& self.id != 0`.
- **4D-66:**
  - ida y vuelta de los tres escritores con `ronda_de_peticion`, y rechazo de `-01`, `-` vacío, `-99999999999` y `-abc`;
  - `ronda_mayor` y `juegos_de_rondas` coinciden ante `peticion-plan-01.md`.
  - Mutante: quitar la regla de sin ceros delante.
- **D1:** se actualiza el test que fija el diagnóstico de `new` (`lib.rs:1233`).

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»):

- **D1. Los dos usos de `new`.** El rol recomendaba excluir `USO_NEW` del uso global y dejar la duplicación anotada para otra auditoría. El orquestador aplica la opción B: borrar `USO_NEW` y usar `USO_NEW_CAMPOS` en `alta.rs:220`. Dejar una duplicación ya vista contradice la Regla 4D, que Carlos pidió como vital (2026-11-25), y la opción B solo cambia un diagnóstico y un test. Si al implementarla aparece una diferencia real de texto entre las dos que la desaconseje, se vuelve a la A y se anota.
- **D2.** El USO global se genera de los `USO_*`: aplicada (opción recomendada).
- **D3.** `todos()` se genera con `modulos!`: aplicada (opción recomendada).
- **D4.** El orden del uso global es el del catálogo: aplicada (opción recomendada).
- **Trocear:** no.
