## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno

1. **Verde por mirar solo `resultado`.** La condición actual de verde es `codigo=0`, `resultado=ok` y la tarea leída (`carril.yml:160`). Si la parte b no añade `claves.puertas == "ok"`, cualquier camino en el que tc2 dé `ok` sin evaluar (por ejemplo, un `--base` que no llega por un error de bash y deja `puertas=sin-evaluar`) publica verde. Mitigación: verde solo con `puertas == "ok"` literal; `sin-evaluar`, ausente o cualquier otro valor, rojo.
2. **Un run viejo publica después de uno nuevo.** `publicar` hace `POST check-runs` cada vez (l. 215-219). Run A (antes del approve, rojo) y run B (relanzado tras el approve, verde) sobre el mismo head: si A termina después, gana el rojo (denegación); en el caso inverso (A verde antes de desaprobar), gana el verde viejo. Mitigación: `concurrency` por `inputs.head-sha` con `cancel-in-progress: true` en la raíz, para que B espere a que A acabe entero. [supuesto: que la raíz de un `workflow_call` respete `concurrency`; se mira en el E2E].
3. **El SHA del approve como inyección.** La lista `aprobaciones` sale de tc2, pero pasa por bash a una URL de `gh api`. Mitigación: validar cada uno con `[0-9a-f]{40}` antes de usarlo (como `head-sha`, l. 127-129), y que tc2 vuelva a cruzar el `sha` del JSON (TASK-235).
4. **Fallo de la API tapado.** Un `gh api ... || true` o un `|| echo` (como el de l. 136 para la rama de estado) haría que tc2 reciba un `firmas.json` vacío o parcial. tc2 lo da en rojo `no-se-pudo-comprobar`, pero el resumen confundiría a la persona con «falta la aprobación». Mitigación: `set -euo pipefail` en el paso de firma, sin `||`; si falla, el job muere y `publicar` pone `carril: incompleto (calcular: failure)` (l. 209-214).
5. **El GITHUB_TOKEN no da la firma.** [supuesto] Con `contents: read`, `GET commits/{sha}` de un commit de `taskcodetwo/tareas` debería traer `commit.verification` y `committer`; si `committer` sale `null` (correo del commit sin cuenta asociada), la aprobación no cuenta. Es rojo, no verde; pero dejaría el E2E sin verde. Comprobarlo en el primer run y, si falla, mirar el correo con el que firma la persona.
6. **El verde se queda viejo.** Tras el verde, quitar la aprobación o replanificar en la rama de estado sin commit nuevo en el PR no relanza `carril` (el llamador solo escucha `opened, synchronize, reopened`, `docs/ci/carril.md:43-45`). No se arregla aquí (cambiar eventos es de la parte c, tras la 205): se declara como límite en la guía.
7. **Subir el SHA del llamador cambia PR abiertos.** En el repo E2E, PR de funcionalidad abiertos en verde pasan a rojo en su próximo run.

## Estados intermedios y fallos parciales

- Muere el paso de firma o la segunda pasada: `calcular` sin `conclusion` → `publicar` rojo «incompleto». Falla cerrado.
- `concurrency` cancela A a mitad de `calcular`: `publicar` de A corre por `if: always()` y publica rojo «incompleto (calcular: cancelled)»; B publica después. Estado final correcto si se cumple el supuesto del modo 2.
- La rama de estado no se pudo traer (l. 136): ya hoy, una rama de tarea sale en rojo «sin la tarea». No cambia.
- E2E a medias (PR de prueba abiertos, llamador subido): se cierran los PR y se dejan las ramas de prueba borradas; el llamador nuevo se queda (es la versión buena).

## Compatibilidad hacia atrás

- Mismas entradas y permisos del llamador: los llamadores no cambian salvo el SHA.
- `tc2-sha` forzado a un tc2 anterior a TASK-235 con este yml: la primera pasada falla por `argumento-desconocido` (`--base`) y el check sale en rojo. Falla cerrado.
- Repos de la 0.16: ya salen en rojo (`docs/ci/carril.md:60-61`).

## Vuelta atrás

- Volver a fijar en el llamador el SHA anterior (`@ad81e38c` en el E2E). Nada que borrar en GitHub; no se toca la política 33943 ni los rulesets (eso es TASK-205, punto sin retorno).

## El riesgo que más me preocupa

El modo 1: que el verde dependa de `resultado` y no de `puertas`. Es una línea de bash, el lint de lista blanca no lo ve y un test de xtask que ejecute el `run:` con un JSON `resultado=ok` y `puertas=sin-evaluar` (o sin `puertas`) es lo único que lo atrapa.
