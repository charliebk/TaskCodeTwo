# Revision IA de TASK-254 (PR 32, commit fa20ed274d32d73878331a5aa67d0ae8888416f7)

Veredicto: **verde** (conclusion success). Ronda 1: 3 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 0 IMPORTANTE, 3 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| code-quality-reviewer | 1 | abierto | M1 | MENOR | correccion | crates/tc2/src/plataforma/github.rs | 1412 | reproduccion | Un 403 de permisos en GET commits/{rama} \(lectura con contents:read que anade checks\_de\_cabeza\) se informa en leer-puertas/doctor como permiso=checks:read, asi que se pide el permiso equivocado; el plan decia que el permiso extra se declara en el informe de fallo. |
| code-quality-reviewer | 1 | abierto | M2 | MENOR | fidelidad-evidencia | crates/tc2/src/plataforma/github.rs | 1338 | mutante | Ningun test fija que solo cuenten los merges de exactamente dos padres: aceptar el segundo padre de un merge de pulpo sigue en verde. |
| code-quality-reviewer | 1 | abierto | M3 | MENOR | puerta-seguridad | crates/tc2/src/plataforma/github.rs | 1325 | borde | La cabeza se lee con commits/develop en vez de la forma sin ambiguedad heads/develop que usaba el codigo anterior; con un tag llamado develop, la referencia es ambigua y la guarda D2 podria aceptar checks de otro commit. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
