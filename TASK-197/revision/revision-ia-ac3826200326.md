# Revision IA de TASK-197 (PR 25, commit ac3826200326c58a6877e06c23f18e29968e7988)

Veredicto: **rojo** (conclusion failure). Ronda 1: 7 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 2 IMPORTANTE, 5 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | H1 | IMPORTANTE | puerta-seguridad | crates/tc2/src/confianza/cierre.rs | 369 | reproduccion | Un token de la orden que casa por azar con un script de la raiz deja el cierre no vacio, y \`insuficiente\` ya no da \`cierre-vacio\` cuando \`confianza\_incluye\` no casa con nada: con una errata en el glob antes se negaba y ahora se confia en un cierre que no cubre lo que ejecuta la orden. \`cierre-vacio\` deberia decidirse sin las rutas de \`por\_modulo\`. |
| rust-wasm-reviewer | 1 | abierto | H2 | MENOR | fidelidad-evidencia | crates/tc2/src/confianza/cierre.rs | 120 | reproduccion | El comentario, el ADR y la guia prometen que \`por\_modulo\` solo se aplica a la orden y nunca al texto de los scripts, pero ningun test lo fija: aplicarlo tambien a los textos del cierre deja verdes las tres suites. |
| rust-wasm-reviewer | 1 | abierto | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/confianza/cierre.rs | 133 | mutante | Ningun test fija que en Windows y macOS el nombre desnudo case sin distinguir mayusculas \(\`.\\CHEQUEO\` con \`chequeo.bat\`\): quitar \`clave\_busqueda\` de la busqueda no rompe nada. |
| rust-wasm-reviewer | 1 | abierto | H4 | MENOR | puerta-seguridad | crates/tc2/src/confianza/cierre.rs | 130 | borde | La forma pegada \`python -mchequeo\`, valida en Python, da el token \`-mchequeo\`, que no casa con ningun modulo: \`chequeo.py\` se queda fuera del cierre y la clase IMP-2 sigue abierta con esa grafia, que tampoco se documenta como residuo. |
| rust-wasm-reviewer | 1 | abierto | H5 | IMPORTANTE | puerta-seguridad | crates/tc2/src/confianza/cierre.rs | 99 | borde | \`modulos\` solo indexa las extensiones de \`SCRIPT\`, pero \`cmd\` resuelve \`.\\chequeo\` por PATHEXT con \`.COM\` y \`.EXE\` antes que \`.BAT\` \(comprobado: con \`chequeo.bat\` y \`chequeo.exe\` ejecuta el \`.exe\`\). Un PR que anade \`chequeo.exe\` a la raiz no cambia el cierre y se ejecuta confiado. |
| rust-wasm-reviewer | 1 | abierto | H6 | MENOR | fidelidad-evidencia | docs/ci/verificacion-reutilizable.md | 603 | borde | La referencia «\(TASK-197, abajo\)» apunta a la explicacion de la regla, que esta mas arriba \(linea 580, en «Como se forma el cierre»\). |
| rust-wasm-reviewer | 1 | abierto | H7 | MENOR | fidelidad-evidencia | docs/ci/verificacion-reutilizable.md | 605 | borde | La guia \(y el ADR F1-8, en su linea 1004\) dice que una palabra que casa por azar con un script de la raiz solo suma ese script a la huella, pero ademas evita el rechazo \`cierre-vacio\` y permite confiar con un glob que no casa \(ver H1\). |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
