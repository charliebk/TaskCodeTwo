# Informe de revision — TASK-063b (ronda 1)

- Commit revisado: 35e815ad
- Revisor: code-quality-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada

Nota: la peticion nombra 9588526, que tenia en rojo la guarda de literales de i18n. El revisor reviso 35e815ad, que lo corrige moviendo los errores del inventario al catalogo. No se lanzo ningun revisor sobre el commit en rojo.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/tests/actualizar_proyecto.rs:300 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/tests/actualizar_proyecto.rs:430 | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/tests/actualizar_proyecto.rs:390 | implementacion |
| MEN-4 | MENOR | corregido | crates/tc2/tests/actualizar_proyecto.rs:360 | implementacion |
| MEN-5 | MENOR | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs:50 | implementacion |
| MEN-6 | MENOR | aceptado | crates/tc2/tests/actualizar_proyecto.rs:262 | implementacion |

**MEN-1: falta probar dos casos del inventario.** El mutante `p.sustitucion || cargado` → `cargado` sobrevive: no hay test con `sustitucion: true`. Tampoco se prueba un fichero entero que nadie carga, que debe dar `retirar` a secas.

**MEN-2: `inventario_invalido` solo prueba 3 de los 8 errores.** Faltan alcance, bloque, YAML e ilegible. Sobreviven tres mutantes: la validacion del alcance, la de `desde == 0 || hasta < desde` y la de `hasta > total`.

**MEN-3: faltan casos del plan.** Sobreviven dos mutantes:
- `plano` como identidad: no se prueba que los espacios seguidos cuenten como uno;
- `take(6)`: no se prueba el limite de lineas citadas en `en=`.

Tampoco se prueba un bloque con varios tramos.

**MEN-4: 8 campos de la tabla de defectos solo se comprueban a 0.** Ninguno se pone fuera de su defecto, asi que un defecto mal escrito pasaria.

**MEN-5: los mensajes del inventario dicen que falla, pero no la forma correcta** (por ejemplo, el formato de un bloque).

**MEN-6: la fixture `tarea_defecto` reescribe el frontmatter linea a linea.** Funciona, pero es mas compleja de lo necesario. Es diluvio leve.

Comprobado sin hallazgos:
- la guarda de i18n pasa;
- los textos es/en son coherentes y tienen las mismas variables;
- regenerar la referencia no cambia nada;
- los tests centrales discriminan y los totales del test cuadran a mano;
- el CLI corre sobre un repo git real, con los dos ordenes de argumentos.

Reproduccion del revisor:
- Clon propio en 35e815ad. `cargo fmt --check` limpio.
- `actualizar_proyecto` 7 de 7 y `referencia` 6 de 6.
- 11 mutantes sobre `adopcion.rs`: los de la tabla cuentan como supervivientes.

## Regla 4D

- Duplicacion: cumple. Los candidatos de la peticion solo coinciden en el nombre.
- Desviacion: cumple
- Diluvio: leve en `tarea_defecto` (MEN-6)
- Disfraz: cumple. Lo que sobrevive es cobertura incompleta, no aserciones vacias.

## Lecturas fuera del contexto permitido

- `migrar/adopcion.rs` y el diff de `migrar.rs`, para mutar; y `plan-final.md`, por lo que el plan prometia probar.

## Estado de los hallazgos

Corregidos en ba37d586 y 7cbee0f2:
- MEN-1: `hecho_a_mano_casos` prueba un fichero entero que nadie carga (`retirar`), uno con `sustitucion: true` (`retirar-con-sustitucion`) y un bloque con sustitucion. Mueren los mutantes de las dos ramas.
- MEN-2: `inventario_invalido` cubre el alcance desconocido, `desde: 0`, `hasta < desde`, `hasta` pasado el final, YAML roto, el inventario vacio y el fichero que no existe. Mueren los mutantes.
- MEN-3: hay un bloque con espacios seguidos y varios tramos (`1,2-3`), y 8 lineas citadas en `en=` (las 6 primeras). Mueren `plano` y `take(6)`.
- MEN-4: TASK-004 pone fuera del defecto los 17 campos de la tabla, y el test comprueba los 22 campos con `de=3`.
- MEN-5: el mensaje de alcance dice la forma (`entero` o bloques con desde, hasta y texto), y el de bloque dice que `desde` empieza en 1.

Aceptado:
- MEN-6: la fixture funciona y esta probada; simplificarla no cambia nada (ciclo corto).
