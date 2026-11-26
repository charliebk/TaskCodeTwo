# Plan — TASK-156: Regla 4D: Alta, importar y regeneracion del ROADMAP

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 55 min

Señales: unos 9 ficheros de código (`lib.rs`, `importar/mod.rs`, `alta.rs`, `toma/mod.rs`, `revision/mod.rs`, `roadmap/mod.rs`, `estado/transaccion.rs` o `roadmap`, `config/mod.rs`, `hallazgos/orden.rs`, `seleccion/orden.rs`), dos capas y 4 criterios. **No se trocea**. Un commit por ID del informe (`docs/auditoria-4d-2026-11-25.md`, ola 6).

1. **4D-19: una sola transacción con el ROADMAP regenerado.** Este va primero, porque 4D-18 lo usa.
   - Se crea `roadmap::transaccion_con_roadmap(g, dir, catalogo, op) -> Informe`: personas, generador, `Contexto::nuevo(.., Some(&generar))` y `estado::transaccion`.
   - La usan `toma::Entorno::escribir`, que pasa a llamarla, `lib.rs` (alta), `importar/mod.rs`, `revision/mod.rs:267-269` y `roadmap/mod.rs:526-528`.
   - Absorbe la parte de A8-09 sobre el `Contexto` en línea en revision.
   - Los `asignado=` añadidos a mano en `revision/mod.rs:214`, `:312` y `:422` pasan por `estado::con_dueno` si ya tienen el login. Si alguno no encaja (otro motivo), se anota y se deja.
2. **4D-18: una sola secuencia de alta para `new` e `import`.**
   - En `alta.rs` se crea `ocupados_de(g, dir, orden) -> Result<BTreeSet<..>, Informe>`: `ids_con_rama`, renombrado y `pendiente=no` si es sinred. La usan `lib.rs:722-731` e `importar/mod.rs:319-327`.
   - El resto común (`con_ocupados`, `con_commits`, la transacción con ROADMAP, `renombrado` y `referencia_a_uso`) se reduce a llamar a esa función y a la de 4D-19.
   - La parte que difiere (el simulado de importar, el `id=` del alta y el plan de importar) se queda en cada orden.
3. **4D-20: una sola política de «config de la base o suelo con aviso».**
   - En `config/mod.rs` se crea `de_base_o_suelo_con_aviso(g, dir, avisos: &mut Vec<String>) -> Config`: si `de_base` falla, añade `config-de-base-no-leida` y devuelve el suelo.
   - La usan `hallazgos/orden.rs:441-444`, `revision/mod.rs:462-465` y `seleccion/orden.rs:435-438` y `:597-600`.
   - `de_base_o_suelo` (rechazo salvo sin base o sin config) es otra política y se queda.
4. **4D-21 (A5-10): restos de `seleccion/orden.rs`.**
   - `tabla_ilegible` se usa también en `:485-488`, donde hoy está reescrito en línea.
   - Los dos cierres de error iguales (`:411-417` y `:563-569`) pasan a una función local.
   - Las tres lecturas con tope pasan a una sola llamada parametrizada, si son la misma operación; si no lo son, se anota.

## Reutilizacion (Regla 4D)

- `toma::Entorno::escribir` ya era la función de 4D-19: se mueve a `roadmap`, que es el dueño del ROADMAP, y la usan las cinco órdenes.
- `alta::ocupados_de` sustituye a dos bloques iguales.
- La función de config sustituye a cuatro copias.
- `tabla_ilegible` ya existía.
- Buscado con `git grep`: `roadmap::personas(`, `roadmap::generador(`, `Contexto::nuevo(`, `ids_con_rama(`, `config-de-base-no-leida`, `Config::suelo()` y `tabla_ilegible`.

## Riesgos aceptados y que los contiene

- **Salidas de cinco órdenes.** No deben cambiar. Lo contienen los tests de contrato de `new`, `import`, `start`, `review`, `roadmap`, `hallazgos` y `seleccion`.
- **Orden de los avisos.** El orden de `avisos` en hallazgos y selección se conserva: la función los añade en el mismo punto. Lo contienen los tests de salida JSON.

## Plan de pruebas

Tests nuevos por criterio:

- **4D-19 (1 test):** la transacción con ROADMAP escribe el `ROADMAP.md` en el mismo commit; puede ser uno existente de `toma` o `roadmap` redirigido. Mutante: pasar `None` como generador → rojo.
- **4D-18 (1 test):** `ocupados_de` sin red da `pendiente=no` con el nombre de la orden. Mutante: quitar `pendiente=no` → rojo.
- **4D-20 (1 test):** la función de config sin base da el suelo y el aviso. Mutante: no añadir el aviso → rojo.
- **4D-21:** sin test nuevo si las salidas no cambian; lo cubren los tests de selección existentes.
- **Tests pesados:** ninguno.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»):

1. La transacción con ROADMAP vive en `roadmap`: sí (opción recomendada).
2. La política con aviso vive en `config` junto a `de_base_o_suelo`: sí.
