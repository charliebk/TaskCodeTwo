# Informe de revision — TASK-183 (ronda 1)

- Commit revisado: e026677d
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/carril.rs:401 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/seleccion/dominios.rs:74 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/seleccion/mod.rs:133 | plan |

Sin CRITICOS ni IMPORTANTES; los tres MENORES son huecos de test, no defectos.

**MEN-1: ningun test fija que un glob invalido de `rutas_carril` falle cerrado.** El mutante que los descarta sobrevivia, aunque el codigo si falla cerrado.

**MEN-2: el mutante que quita `normalizar(r)` en `dominios` sobrevive.** No hay test de una ruta con `./` o `\` en una senal `Ruta`. El hueco ya estaba en develop.

**MEN-3: la diferencia declarada no tiene test a traves de `casar` ni de `dominios`.** Es que un patron con `./` delante ahora casa en la seleccion.

Reproduccion del revisor:
- Clones de la rama y de develop. `fmt` y `clippy` limpios; `cargo test --workspace` en verde, con 701 pasados en la libreria.
- `tc2 revisoras --json --detalle`, binario de develop contra binario de la rama:
  - con el catalogo real del plugin 0.22.0 y 40 rutas (mayusculas, `**`, `./`): 0 diferencias;
  - con un catalogo sintetico (patron invalido, `./src/*.rs`, llaves, clases) y 28 rutas: 2 diferencias, las dos del patron `./src/*.rs`, que es la diferencia declarada en el plan.
- Mutantes: 12. Mueren 8. Sobreviven 4:
  - M7 y M11 son equivalentes en Windows;
  - M9 es MEN-1;
  - M12 es MEN-2.
- Carril y el metodo de revision fallan cerrado con un glob invalido, y la configuracion rechaza el glob de `confianza_incluye` que no compila.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple (solo la diferencia declarada)
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- Los tests de carril, config y `revision/operacion`, para ver la cobertura del glob invalido.
- El catalogo real del plugin, en solo lectura, para la comparacion entre binarios.

## Estado de los hallazgos

- MEN-1, corregido en 4688e787: `minimo_por_ficheros` comprueba que `rutas_carril.riesgo-alto = ["src/["]` deja `x/a.rs` en riesgo alto. El mutante M9 muere.
- MEN-2, aceptado: el hueco es anterior a esta tarea; la linea solo cambia de `g.is_match` a `casa`.
- MEN-3, aceptado: quitar `./` es del comparador comun y lo fija `glob::tests::el_comparador_comun`. seleccion solo pasa `Iguales`, y eso lo cubren los tests de mayusculas de seleccion (M3 muerto).
