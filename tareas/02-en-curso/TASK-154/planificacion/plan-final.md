# Plan — TASK-154: Regla 4D: Capa de ordenes de git y estado

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 60 min

Señales: unos 12 ficheros de código, la mayoría con cambios de una línea (los 40 cierres de 4D-12). Los que cambian de verdad son `estado/transaccion.rs`, `estado/montaje.rs`, `estado/frescura.rs`, `git/puerto.rs`, `contrato.rs` y `git/rama.rs`. Dos capas (git y estado) y 6 criterios mecánicos. **No se trocea**: la ola está dimensionada en la auditoría (`docs/auditoria-4d-2026-11-25.md`, ola 4) y cada cambio es pequeño. Un commit por ID.

1. **4D-09: `aplicar_en` usa `Fallo::informe`.** Hoy `aplicar_en` (`estado/transaccion.rs:484`) rehace la conversión de `Fallo::informe` (`:59-69`) con `operacion=` delante. Pasa a `f.informe(OP)` más la clave `operacion` en la posición de siempre. Si `Informe` no permite insertar delante, se añade a `Fallo::informe` un parámetro de claves previas, o un `informe_con(comando, previas)` del que `informe` sea el caso vacío. La línea de salida no cambia, y se comprueba con los tests existentes de la transacción.
2. **4D-10: un solo reparto de `Traida`.** En `estado/frescura.rs`, junto a `Traida`, se crea `Traida::repartir(self, op) -> Result<Traida2, Informe>`, con el nombre que decida el implementador. Resuelve en un sitio `Reescrita` (`rama_reescrita`), `Bloqueada` y `FalloRemoto::Local` (`error_local`), y deja a cada llamador solo `Hecha`, `SinRama`, `SinRed(primera)` y `Denegada(fallo, stderr, primera)`. Lo usan `transaccion.rs:333-349` y `montaje.rs:241-251`, que conservan su informe propio de sin red y de denegada.
3. **4D-11: `SalidaGit` desde un `Output`.** `impl From<std::process::Output> for SalidaGit` (código con `unwrap_or(-1)` y lossy) en `git/puerto.rs`, usado en `ejecutar_firmado`, `borrar_rama_de_estado` y `lanzar` (`:444-452`, `:503-511`, `:563-571`). `SalidaCruda` reutiliza la conversión del stderr con una función común.
4. **4D-12: renombrar el comando de un informe.**
   - Se crea `Informe::con_comando(self, op) -> Self` en `contrato.rs`.
   - Sustituye a `git::rama::renombrar`, que se borra, y a los unos 40 cierres `.map_err(|mut i| { X.clone_into(&mut i.comando); i })` repartidos por el código (identidad, plataforma/conexion, gitlab, estado/montaje, estado/transaccion y otros).
   - Absorbe A4-11.
5. **4D-13:** se borra `Git::con_entorno` (`git/puerto.rs:293-300`), que solo reenvía a `con_entorno_extra`, y sus llamadas usan `con_entorno_extra`.
6. **4D-14:** `git_sin_binario` (`git/puerto.rs:753-760`) pasa a `Git::con_binario("no-existe-este-git")`.

## Reutilizacion (Regla 4D)

- **4D-09:** se reutiliza `Fallo::informe`, el ayudante de A8-06 y TASK-149.
- **4D-10:** se reutilizan `rama_reescrita` y `git::remoto::error_local`, llamados ahora desde un solo sitio.
- **4D-11:** el `From` sustituye a tres construcciones en línea.
- **4D-12:** `Informe::con_comando` sustituye a `renombrar` y a 40 cierres. Va en `contrato` porque es una operación del tipo `Informe` y la usan módulos que no son de git. El balance es de una función nueva y una borrada.
- **4D-13 y 4D-14:** se borra un envoltorio y se reutiliza `Git::con_binario`.
- Buscado con `git grep`: `clone_into(&mut`, `renombrar(`, `Traida::`, `status.code().unwrap_or(-1)`, `from_utf8_lossy(&salida`, `con_entorno(` y `Git {`.

## Riesgos aceptados y que los contiene

- **Cambios en muchos ficheros.** Los 40 cierres de 4D-12 tocan muchos ficheros, pero son mecánicos y no cambian ninguna salida. Lo contiene la suite completa: los tests de contrato comparan las líneas exactas.
- **Solape con otras olas.** La ola 5 toca después `transaccion.rs` y los preámbulos, y parte de develop con esta ya integrada.

## Plan de pruebas

Tests nuevos por criterio (de 1 a 3; la mayoría de los cambios no alteran salidas y los cubren los tests existentes):

- **4D-09 (1 test):** una operación que rechaza dentro de una transacción da la línea con `operacion=` y `motivo=` en su orden. Mutante: quitar `operacion` → rojo.
- **4D-10 (1 test):** `Traida::repartir` con `Reescrita`, `Bloqueada`, `Fallo Local`, `Fallo SinRed` y otro fallo, con el resultado de cada uno. Mutante: tratar `Bloqueada` como denegada → rojo.
- **4D-11 (1 test):** `SalidaGit::from` con un `Output` de código `None` da `-1` y conserva stdout y stderr con UTF-8 inválido lossy. Mutante: `unwrap_or(0)` → rojo.
- **4D-12 (1 test):** `Informe::con_comando` cambia solo el comando y conserva claves y diagnóstico. Mutante: no cambiarlo → rojo. El resto lo cubren los tests de contrato existentes.
- **4D-13 y 4D-14:** sin tests nuevos (borrado de un envoltorio y cambio en un test).
- **Tests pesados:** ninguno.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»):

1. `Informe::con_comando` en `contrato.rs` en vez de dejar `renombrar` en `git::rama`: sí (opción recomendada).
2. No se trocea pese a tocar muchos ficheros: sí. Los cambios son mecánicos y la ola ya viene dimensionada.
