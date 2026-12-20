# Revision IA de TASK-227 (PR 9, commit 484966c39ccf9e022cbe5294b5e45080da3fa87c)

Veredicto: **rojo** (conclusion failure). Ronda 1: 4 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 2 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | H1 | IMPORTANTE | puerta-seguridad | crates/tc2/src/migrar/cadena\_aplicar.rs | 189 | reproduccion | --deshacer solo comprueba trailers y padre de la punta, no su contenido: un git commit --amend sobre actualizar/cadena conserva ambos y --deshacer borra la rama con el trabajo enmendado diciendo deshecha=si \(solo queda en el reflog\). |
| rust-wasm-reviewer | 1 | abierto | H2 | IMPORTANTE | correccion | crates/tc2/src/migrar.rs | 1403 | borde | El rechazo migracion-pendiente salta con cualquier previo.json, tambien con el marcador completa: true que toda migracion 0.16 terminada conserva para siempre \(este repo lo tiene\): en cuanto exista un paso real, la cadena no se podra aplicar en ningun proyecto migrado con tc2 y el texto pide deshacer la migracion. |
| rust-wasm-reviewer | 1 | abierto | H3 | MENOR | correccion | crates/tc2/src/migrar/cadena\_aplicar.rs | 137 | borde | Si el switch falla tras empezar a tocar el arbol \(filtro smudge que falla\), la vuelta atras borra la rama y dice vuelta-atras=hecha aunque .taskcode/config.yml queda borrado del arbol de trabajo. |
| rust-wasm-reviewer | 1 | abierto | H4 | MENOR | contrato | crates/tc2/src/i18n/catalogo/actualizar.rs | 243 | reproduccion | El plan pedia el contrato en docs/referencia.md \(rama actualizar/cadena, salida ok desde/hasta/rama y los motivos nuevos migracion-pendiente, rama-cadena-previa, cadena-con-cambios, cadena-mergeada, rama-en-uso, rama-previa-ausente, tabla-mal-formada\); el diff no toca docs/ y ninguno aparece documentado. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
