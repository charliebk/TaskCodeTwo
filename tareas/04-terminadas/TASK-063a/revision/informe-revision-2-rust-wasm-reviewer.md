# Informe de revision — TASK-063a (ronda 2)

- Commit revisado: 8fbe82daaf6c632372fd47ad4db9c515d9934ad8
- Revisor: rust-wasm-reviewer (agente general-purpose, haiku; verificacion acotada)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-6 | MENOR | abierto | crates/tc2/src/migrar.rs:223 | implementacion |
| MEN-7 | MENOR | abierto | crates/tc2/src/migrar.rs:323 | implementacion |

Verificacion de la ronda 1:
- IMP-1, MEN-1, MEN-2 y MEN-3 estan corregidos y comprobados con el binario:
  - formato 3, una clave desconocida y YAML roto se rechazan;
  - la config de la 0.16 con `formato: 1` sigue migrando;
  - `a=` usa el ID canonico y el repetido lleva `aviso=id-repetido`.
- MEN-4 y MEN-5 estaban aceptados y no se revisan de nuevo.

Nuevos, abiertos por las correcciones:

**MEN-6: una tarea repetida e ilegible lleva dos claves `aviso`.** En JSON salen dos claves iguales y el parseador se queda con la ultima.

**MEN-7: el motivo sale como `config-config-invalida`.** Se antepone `config-` a `Motivo::nombre()`, cuando las demas ordenes dan `config-invalida`. El test fijaba la forma doble.

Reproduccion del revisor:
- Clon en el commit 8fbe82da: `cargo test -p tc2 --test actualizar_proyecto` da 4 pasados.
- Repo con TASK-007 ilegible en dos carpetas: aparece la clave duplicada (MEN-6).

## Regla 4D

- Duplicacion: cumple
- Desviacion: MEN-5 (aceptado en la ronda 1)
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `config/mod.rs` (`Motivo::nombre`), `contrato.rs` (`LineaAccion::json`), y `tests/config.rs:462` e `init.rs:326` para comparar el motivo.

## Estado de los hallazgos

- Sin CRITICOS ni IMPORTANTES: el revisor puso «cambios-solicitados», pero solo hay MENORES, asi que la ronda se aprueba y los MENORES siguen el camino de `verificar-menores`.
- MEN-6, corregido en 047f5c58: los avisos se juntan en una sola clave (`aviso=ilegible,id-repetido`). El fixture tiene una TASK-007 repetida e ilegible; el mutante muere.
- MEN-7, corregido en 047f5c58: el motivo es `e.motivo.nombre()` tal cual (`formato-nuevo`, `config-invalida`, `yaml`), como las demas ordenes. El test se actualiza; el mutante muere.
