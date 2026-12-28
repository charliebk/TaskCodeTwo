# Revision IA de TASK-273 (PR 47, commit 4185767a3ce5aa00dac1db2d8cd46c71ac25be68)

Veredicto: **verde** (conclusion success). Ronda 2: 2 nuevos, 0 persisten, 3 cerrados. Abiertos: 0 CRITICO, 0 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 2 | abierto | R2-M1 | MENOR | fidelidad-evidencia | crates/tc2/src/reparto.rs | 220 | mutante | Ningun test fija que la persona de la dependencia tenga que estar libre: sin el filtro, en una bifurcacion \(B y C dependen de A\) las dos irian a la persona de A a la vez y se solaparian, y los tests de reparto siguen en verde. |
| taskcodetwo:code-quality-reviewer | 2 | abierto | R2-M2 | MENOR | fidelidad-evidencia | crates/tc2/src/reparto.rs | 221 | mutante | Ningun test fija el desempate a igualdad de fin \(la persona de numero menor\) que prometen el comentario y la doc de proponer; invertirlo deja los 6 tests de reparto en verde. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | R1-I1 | IMPORTANTE | correccion | crates/tc2/src/reparto.rs | 214 | borde | Elegir siempre la persona que lleva mas tiempo libre hace que una cadena lineal de dependencias salte de persona en persona y genere esperas cruzadas innecesarias: la persona que acaba la dependencia queda libre y podria seguir sin esperar, asi que esperas\[\] se vuelve ruido. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | R1-M1 | MENOR | fidelidad-evidencia | crates/tc2/src/reparto.rs | 210 | mutante | Ningun test fija la prioridad en marcha primero que prometen el doc y el plan: todos los tests usan en\_marcha false y el mutante que la invierte sigue en verde. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | R1-M2 | MENOR | fidelidad-evidencia | crates/tc2/src/situacion.rs | 86 | mutante | Ningun test cubre la precedencia D3 de la mediana de estimacion.total: anular Ficha.minutos deja en verde los tests de reparto, siguiente, situacion y panel. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
