# Revision IA de TASK-252 (PR 30, commit a740c13f15322c1cb7926262b82c501df15d624d)

Veredicto: **rojo** (conclusion failure). Ronda 1: 6 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 1 IMPORTANTE, 5 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| code-quality-reviewer | 1 | abierto | H1 | IMPORTANTE | correccion | crates/tc2/src/ciclo/dependencias.rs | 167 | reproduccion | La regla de existencia de dependencias \(find sobre rutas con {d}/tarea.md y Fallo::rechazada REFERENCIA\_INEXISTENTE con DEPENDENCIA\_INEXISTENTE\) es una copia literal de alta.rs:415-426; el plan pedia reutilizarla y ahora un cambio de la regla hay que hacerlo en dos sitios. |
| code-quality-reviewer | 1 | abierto | H2 | MENOR | fidelidad-evidencia | crates/tc2/src/ciclo/dependencias.rs | 208 | mutante | Ningun test pone una dependencia no descartada y comprueba que descartadas\(\) queda vacia: con el mutante, el aviso sale para toda dependencia puesta y la suite sigue en verde \(reproducido, 140 tests en verde\). |
| code-quality-reviewer | 1 | abierto | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/ciclo/dependencias.rs | 115 | mutante | exige\_red\(\)=true lo pide el plan de forma explicita, pero ningun test lo fija: el mutante a false sobrevive a los tests de ciclo, estado y grafo \(reproducido\). |
| code-quality-reviewer | 1 | abierto | H4 | MENOR | fidelidad-evidencia | crates/tc2/src/ciclo/dependencias.rs | 133 | mutante | La validacion de forma de quitar \(que quepa en la anotacion, sin \| ni ,\) no tiene test: si se anula, la suite sigue en verde \(reproducido\). |
| code-quality-reviewer | 1 | abierto | H5 | MENOR | correccion | crates/tc2/src/ciclo/dependencias.rs | 192 | borde | Con la tarea ya en un ciclo previo, cualquier poner nuevo se rechaza con ciclo aunque no cierre ninguno; la doc del modulo y el plan dicen que solo cuentan los caminos nuevos desde poner \(falla en cerrado; se sale con un quitar puro\). |
| code-quality-reviewer | 1 | abierto | H6 | MENOR | correccion | crates/tc2/src/ciclo/dependencias.rs | 159 | borde | Quitar y poner la misma dependencia a la vez no es sin-cambios: la mueve al final de la lista y publica un commit que solo reordena. |

## Regla 4D

- Duplicacion: H1
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
