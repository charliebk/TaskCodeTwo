# Plan — TASK-180: publicar el check carril en CI

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 120 min (de la rama abierta al cierre con merge; senales: una orden nueva de tc2, un workflow reutilizable nuevo, la imposicion de las puertas del carril (aprobacion del plan, `revision-ia` en hotfix) sobre la API; 2 criterios; tres capas: CLI, workflow, plataforma)

El check `carril` de F1-5 y F1-10 hace dos cosas: dice el carril efectivo
del PR (el mayor entre el de la tarea y el minimo por rutas, con la politica
leida de la base) e impone las puertas de ese carril. Hoy nadie lo publica y
`puertas.rs` lo exige en `main` y `develop`, asi que `finish` y `release`
se quedan en `esperando`.

Decision de Carlos (2026-12-09): **minimo y trocear**. La parte a publica el
check (desbloquea `finish` y `release`); la parte b impone las puertas.

## Troceo

### Parte a: tc2 carril y workflow que publica el check carril
Orden `tc2 carril --rutas <f> [--nul] [--tarea <id>] [--json]` que da el
carril efectivo con `carril::minimo` (rutas y politica de la base) y el carril
de la tarea (`seleccion::orden::de_tarea`), con la linea `carril carril=<c>
minimo=<m> declarado=<d>`; una politica de la base invalida falla cerrado.
Workflow reutilizable `.github/workflows/carril.yml` (llamado desde
`pull_request_target`, saca la base, nunca ejecuta el head: lo trae como
dato para el diff) que compila tc2 a la version del workflow, corre la orden
y publica el check-run `carril` con `GITHUB_TOKEN` (App de Actions, como
espera `puertas.rs`): `success` con el carril en el resumen, `failure` si la
orden falla. Uso documentado en la cabecera del workflow y en la guia.
Duracion estimada: 60 min
- [ ] un workflow publica el check carril en cada PR contra develop y main
- [ ] tc2 finish de un PR con el carril verde no se queda en esperando por ese check

### Parte b: el check carril impone las puertas del carril
El workflow de la parte a deja de publicar verde sin mas: con el carril
efectivo, exige la aprobacion del plan en funcionalidad y riesgo alto
(minimo 2 personas en riesgo alto, D4a/D6a), `revision-ia` en hotfix y sale
en rojo con el motivo si falta alguna.
Duracion estimada: 60 min
- [ ] el check carril sale en rojo en funcionalidad o riesgo alto sin la aprobacion del plan
- [ ] el check carril sale en rojo en un hotfix sin revision-ia verde
- [ ] con las puertas cumplidas el check carril sale en verde

## Reutilizacion (Regla 4D)

- Se reutiliza: `carril::minimo`, `carril::efectivo`, `seleccion::orden::de_tarea`,
  la lectura de la configuracion de la base que ya hace `tc2 revisoras`, el
  patron de `revision-ia.yml` (base como codigo, head como dato, tc2 a la
  version del workflow) y `puertas.rs` (`ID_ACTIONS`).
- Se crea: la orden `carril` y el workflow `carril.yml`.

## Riesgos aceptados y que los contiene

- GitLab (job `carril` del pipeline) queda fuera: se anota en el Resultado.
- Sin E2E en un repo real con ruleset: el workflow se prueba con el lint de
  workflows del repo y la orden con tests; `finish` con el check verde se
  prueba con el mock de la plataforma.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Parte a, C1: 2 tests de la orden (carril por rutas y por tarea; politica
  invalida falla) y el lint de workflows existente sobre `carril.yml`.
- Parte a, C2: 1 test de `finish` con el doble: `carril` en verde no deja
  `esperando`.
- Parte b: 1 test por criterio.
- Ningun test pesado.

## Lo que necesita decision de una persona

Resuelto por Carlos: minimo y trocear.
