# Brainstorm — TASK-216, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a516b64670dc77f14

## Enfoque
El cambio vive solo en `crates/tc2/src/migrar/informe.rs`. El commit de referencia sigue siendo el de la migracion. Se anade una segunda fuente, que solo se lee en la ruta `legado.<clave>`: el `tarea.md` de los commits «estado: recuperar-legado» de esa misma `<base>` que vienen despues de la migracion. `ficheros` y `config` no cambian, porque la recuperacion solo toca `TASK-NNN/tarea.md` y ese fichero ya lo excluye `en_la_rama_de_estado`.

## Piezas y limites
- `historia.rs`: se extiende. Recibe el nombre de la operacion (hoy en `recuperar.rs:43`, `OPERACION`, privado) y una funcion `anotacion_recuperar(base) -> String` que da el prefijo `recuperar-legado|<base>|`. Va junto a `trailer()` y `ASUNTO_*`, que ya comparten los dos modulos. Asi `recuperar::anotacion()` y el informe arman la anotacion en un solo sitio y no se crea la arista informe→recuperar, que con la recuperar→informe que ya existe (`es_base` llama a `informe::migracion`) cerraria un ciclo.
- `informe::migracion`: se extiende. Ademas del commit devuelve la ref donde lo encontro (local u `origin`), para buscar las recuperaciones en esa misma ref. `recuperar::es_base` solo mira el `Err` y no se entera del cambio.
- `informe::recuperaciones(g, principal, base, m, rama) -> Vec<String>`: pieza nueva. `git log --ancestry-path --fixed-strings --grep="Operacion: recuperar-legado|<base>|" m..rama` y confirma cada candidato con una linea que empiece por ese prefijo (`lleva_trailer` no sirve porque exige la linea entera y el hash del plan no se conoce). No se reutiliza `estado::pendientes::anotacion_de`: es `pub(crate)`, pero `mod pendientes` es privado en `estado/mod.rs:32`.
- `informe::campos`: se extiende con un parametro `recuperadas: &[&str]` (los textos de ese `tarea.md` en cada recuperacion). En ellos solo se mira la ruta `[LEGADO, k]`, nunca `en_tarea_2(k)` ni el cuerpo. Asi no se dan por buenas las ediciones posteriores de otros campos. Sigue siendo una funcion pura.
- `informe::evaluar`/`informe()`: se extienden. Una llamada `ge::leer_blobs` por commit de recuperacion con las mismas rutas `TASK-NNN/tarea.md`. La linea gana una clave aditiva `recuperacion=<sha>` (o `recuperaciones=N`), del mismo tipo que `migracion=`. Cambio aditivo en el contrato publico del informe.
- `recuperar.rs`: solo cambia `anotacion()`, que pasa a usar el helper de `historia`. No se recalcula `legado::de_v1` ni se valida el hash.

## Orden de construccion
1. Mover la anotacion de recuperacion a `historia.rs` y hacer que `recuperar::anotacion()` la use. Sin cambio de comportamiento.
2. `migracion` devuelve tambien la ref; ajustar a quien la llama (`evaluar`, `es_base`).
3. `campos` recibe la fuente de solo legado; capas puras sin git.
4. `recuperaciones()` y el cableado en `evaluar`, mas la clave nueva en la linea del informe.
5. Flujo con git real (migrar, recuperar, informe) contra la misma `<sha>`; el diseno de la prueba es de testing.

## Alternativa descartada
- Comparar con la punta de la rama de estado, o con el `tarea.md` completo del commit de recuperacion. Contradice la decision de TASK-212c en `informe.rs:9-10` («no su punta: lo que se hizo despues no es una perdida»): contaria como perdidas las ediciones posteriores y podria tapar otras.
- Recalcular en el informe lo que la recuperacion debia anadir (`legado::de_v1`). Rompe «nada se recalcula con la conversion» (`informe.rs:11`).

## Desacuerdos previstos
- Riesgos: validar el hash `<plan>` de la anotacion o la integridad de la recuperacion antes de aceptarla. Posicion: no. Basta la `<base>` de la anotacion mas `--ancestry-path` desde la migracion; el hash ya se comprobo al escribir.
- Riesgos: `legado:` editado por otra orden entre la migracion y la recuperacion. Posicion: vale lo que esta en la recuperacion, solo bajo `legado.k`; un valor distinto al del origen sigue contando como perdida.
- Dominio (sin rol): si las claves recuperadas deben salir en un contador aparte en lugar de quedar dentro de `perdidos=0`. Propongo solo la clave aditiva del sha; lo demas lo decide Carlos.

## Suposiciones no verificadas
- `estado: recuperar-legado` lleva una sola linea `Operacion:` y nunca se empaqueta con pendientes de otras ordenes (`recuperar.rs:25`); confirmar en `estado::transaccion` (modo `exacta`).
- Una segunda recuperacion sobre la misma `<base>` no escribe commit (`SinCambios`, `recuperar.rs:349-364`). Si lo escribiera, la union de todas sigue siendo correcta.
- `ge::leer_blobs` acepta cualquier commit y devuelve `None` en rutas que no existen; solo visto con `m` en `informe.rs:296`.
- Coste: un `git log` mas sobre `m..rama` y una lectura por lotes por recuperacion; sin medir.
