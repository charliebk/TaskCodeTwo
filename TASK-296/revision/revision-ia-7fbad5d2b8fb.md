# Revision IA de TASK-296 (PR 64, commit 7fbad5d2b8fb43da1277fd82dd42e44c67e5316e)

Veredicto: **rojo** (conclusion failure). Ronda 1: 5 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 3 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 1 | abierto | R1-NOASCII | IMPORTANTE | puerta-seguridad | crates/tc2/src/credenciales\_persona.rs | 385 | reproduccion | findstr /M escribe la ruta en la pagina OEM \(CP850\) y salida\_de la pasa por from\_utf8\_lossy; con una ruta no ASCII \(usuario o Documentos con tilde o ene\) etiquetas\_de no casa y perfiles\_con da Ok\(\[\]\) aunque findstr encontro el token: fallo abierto. Mismo riesgo en documentos\_de sobre la salida de reg. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R1-UTF16 | IMPORTANTE | puerta-seguridad | crates/tc2/src/credenciales\_persona.rs | 381 | reproduccion | findstr no busca en ficheros UTF-16LE, que es lo que escribe \>\>/Out-File de Windows PowerShell 5.1 en \$PROFILE; un perfil asi con GH\_TOKEN o TC2\_TOKEN\_PERSONA no se detecta y no bloquea \(fallo abierto sin aviso\). |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R1-SOMBRA | IMPORTANTE | puerta-seguridad | crates/tc2/src/credenciales\_persona.rs | 174 | borde | En el proceso solo se mira TC2\_TOKEN\_PERSONA y se confia en que gh juzgue GH\_TOKEN/GITHUB\_TOKEN, pero gh solo reporta el de mayor precedencia \(GH\_TOKEN antes que GITHUB\_TOKEN\) y no juzga los \*\_ENTERPRISE\_TOKEN para github.com; un GITHUB\_TOKEN clasico con repo tapado por un GH\_TOKEN fine-grained pasa. La fila de T1 'GH\_TOKEN solo en el proceso con gh sin scopes' fija ese caso como no bloqueante. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R1-ENRUTADO | MENOR | fidelidad-evidencia | crates/tc2/src/lib.rs | 435 | reproduccion | Ningun test ejecuta approve/finish --confirmar github por ejecutar: si se quita el brazo Via::Github de finish, --confirmar github cae en \(resto, via.is\_some\(\)\) y va por el camino so \(Hello\) sin detector, y todo sigue en verde. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R1-SISTEMA | MENOR | fidelidad-evidencia | crates/tc2/src/sistema.rs | 85 | reproduccion | Las ramas de fallo cerrado de existe \(otro codigo o plazo agotado son Err\) y de salida\_si\_instalado \(fallo al lanzar que no es NotFound es Err\) no tienen test: los mutantes que las convierten en Ok\(false\)/Ok\(None\), fallo abierto real, sobreviven; T1 solo prueba lo ilegible con el doble. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
