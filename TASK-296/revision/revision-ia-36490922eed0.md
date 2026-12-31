# Revision IA de TASK-296 (PR 64, commit 36490922eed0a099234a9ade50056b8c87905665)

Veredicto: **rojo** (conclusion failure). Ronda 2: 2 nuevos, 0 persisten, 5 cerrados. Abiertos: 0 CRITICO, 1 IMPORTANTE, 1 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 2 | abierto | R2-FINDSTR-ANSI | IMPORTANTE | puerta-seguridad | crates/tc2/src/credenciales\_persona.rs | 419 | reproduccion | findstr no puede abrir una ruta con caracteres fuera de la pagina ANSI \(p. ej. 'ł' con ACP 1252\) y devuelve 1, el mismo codigo que 'no lo nombra': existe da Ok\(false\) y el perfil pasa por limpio aunque cabeza\_de si lo abrio \(fallo abierto, variante de R1-NOASCII que el arreglo no cubre; el ADR dice que lo que no es 0/1 es ilegible, pero no abrir tambien es 1\). |
| taskcodetwo:code-quality-reviewer | 2 | abierto | R2-TEST-ORIGIN | MENOR | reproducibilidad | crates/tc2/src/lib.rs | 1373 | reproduccion | En Windows el test pasa por host\_de\_origin antes del detector; con un origin que no es URL de plataforma \(clon de revision con origin en ruta local\) sale motivo=plataforma y el test queda en rojo, aunque en CI con origin de GitHub pase. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | R1-NOASCII | IMPORTANTE | puerta-seguridad | crates/tc2/src/credenciales\_persona.rs | 385 | reproduccion | findstr /M escribe la ruta en la pagina OEM \(CP850\) y salida\_de la pasa por from\_utf8\_lossy; con una ruta no ASCII \(usuario o Documentos con tilde o ene\) etiquetas\_de no casa y perfiles\_con da Ok\(\[\]\) aunque findstr encontro el token: fallo abierto. Mismo riesgo en documentos\_de sobre la salida de reg. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | R1-UTF16 | IMPORTANTE | puerta-seguridad | crates/tc2/src/credenciales\_persona.rs | 381 | reproduccion | findstr no busca en ficheros UTF-16LE, que es lo que escribe \>\>/Out-File de Windows PowerShell 5.1 en \$PROFILE; un perfil asi con GH\_TOKEN o TC2\_TOKEN\_PERSONA no se detecta y no bloquea \(fallo abierto sin aviso\). |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | R1-SOMBRA | IMPORTANTE | puerta-seguridad | crates/tc2/src/credenciales\_persona.rs | 174 | borde | En el proceso solo se mira TC2\_TOKEN\_PERSONA y se confia en que gh juzgue GH\_TOKEN/GITHUB\_TOKEN, pero gh solo reporta el de mayor precedencia \(GH\_TOKEN antes que GITHUB\_TOKEN\) y no juzga los \*\_ENTERPRISE\_TOKEN para github.com; un GITHUB\_TOKEN clasico con repo tapado por un GH\_TOKEN fine-grained pasa. La fila de T1 'GH\_TOKEN solo en el proceso con gh sin scopes' fija ese caso como no bloqueante. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | R1-ENRUTADO | MENOR | fidelidad-evidencia | crates/tc2/src/lib.rs | 435 | reproduccion | Ningun test ejecuta approve/finish --confirmar github por ejecutar: si se quita el brazo Via::Github de finish, --confirmar github cae en \(resto, via.is\_some\(\)\) y va por el camino so \(Hello\) sin detector, y todo sigue en verde. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | R1-SISTEMA | MENOR | fidelidad-evidencia | crates/tc2/src/sistema.rs | 85 | reproduccion | Las ramas de fallo cerrado de existe \(otro codigo o plazo agotado son Err\) y de salida\_si\_instalado \(fallo al lanzar que no es NotFound es Err\) no tienen test: los mutantes que las convierten en Ok\(false\)/Ok\(None\), fallo abierto real, sobreviven; T1 solo prueba lo ilegible con el doble. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
