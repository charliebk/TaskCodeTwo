# Plan — TASK-191: plataforma.api solo hacia el host de origin o una lista local (F9-6 N2)

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 55 min

De la rama abierta al cierre con merge; senales:
3 ficheros de codigo (`plataforma/deteccion.rs`, sus dos llamadores
`identidad.rs` e `init/inventario.rs`, mas el mensaje en
`i18n/catalogo/plataforma.rs`), una capa, 3 criterios; los tests de binario
que hoy apuntan un origin inventado a un mock en 127.0.0.1 tienen que
declarar ese host).

1. **Regla en `detectar`** (`plataforma/deteccion.rs`, rama
   `(None, Some((d, base)))`, la de N2): el host de `base` (sin puerto ni
   ruta) tiene que ser el host de `origin`, o estar en la lista local. Si no,
   `rechazada motivo=plataforma` con un mensaje nuevo `API_OTRO_HOST`
   (es/en) que dice el host de la api, el de origin y como declararlo en la
   lista. Se decide en `detectar`, antes de construir ningun adaptador: no
   sale ninguna peticion ni se lee ningun token.
2. **Lista local**: la variable de entorno `TC2_API_HOSTS` (hosts separados
   por comas, `host` o `host:puerto`, sin distinguir mayusculas). Vive donde
   ya viven los tokens (`TC2_TOKEN_*`): quien controla el entorno controla
   ya las credenciales, y el repo no puede escribirla. `detectar` recibe la
   lista como parametro (sigue siendo pura); la leen sus dos llamadores con el
   mismo lector de entorno que `plataforma/credenciales.rs`.
3. **Sin excepcion para 127.0.0.1**: un mock local tambien se declara en la
   lista. Los tests de binario que hoy usan origin inventado + api en
   127.0.0.1 (tablero, identidad, identidades, init) anaden
   `TC2_API_HOSTS=127.0.0.1:<puerto>` en su entorno, no en un helper comun
   (no se relaja por defecto ningun test).
4. **Hosts conocidos** (`github.com`, `gitlab.com`): sin cambio, ya exigen la
   API oficial (`API_NO_CAMBIABLE`).
5. Documentar en `docs/referencia.md` o la doc de configuracion de
   `plataforma` y una adenda breve en F1-8 (N2).

## Reutilizacion (Regla 4D)

- `Base` (`plataforma/http.rs`) ya valida y guarda la URL: se anade un
  accesor del host (`Base::host`) en lugar de volver a partir la URL.
- `partir_url` ya da el host de origin.
- El lector de entorno de `credenciales.rs` (`de_entorno_con`/`lector`) para
  leer `TC2_API_HOSTS`, sin `std::env` nuevo.
- Catalogo de casos `tests/fixtures/inyeccion/casos.json` y
  `comun::catalogo` para el caso SEG de N2; el mock HTTP de `comun` que ya
  cuenta las peticiones recibidas (`m.recibidas()`).
- Nuevo: solo `API_OTRO_HOST` y la lectura de la lista; no hay helper previo
  de listas de hosts.

## Riesgos aceptados y que los contiene

- Un host de origin comprometido sigue recibiendo los tokens: es la
  plataforma, fuera del modelo.
- GitHub Enterprise con API en un subdominio distinto (`api.ghe.empresa`)
  exige declararlo en `TC2_API_HOSTS`: falla cerrado con un mensaje que dice
  como.
- En CI, la variable la pone el workflow del repo: quien cambia el workflow
  ya controla la CI (fuera del alcance de N2, que es la maquina de cada
  persona).

## Plan de pruebas

Tests nuevos por criterio:
- Criterio 1 (1 unitario + 1 de binario): unitario en `deteccion.rs` (host
  distinto rechazado, mismo host aceptado); de binario en
  `tests/plataforma.rs` o `tests/tablero.rs`: origin `git.empresa.test`,
  api en el mock 127.0.0.1 sin lista, `tc2 board` sale con
  `plataforma` rechazada y el mock recibe 0 peticiones.
- Criterio 2 (1): el mismo escenario con `TC2_API_HOSTS=127.0.0.1:<puerto>`
  llega al mock (control positivo).
- Criterio 3 (1): caso SEG-11 en `casos.json` y su test en
  `tests/seguridad.rs` (el token del agente no llega al mock).
Ningun test pesado. Mutacion de cada uno (quitar la comprobacion; aceptar
cualquier host de la lista; contar mal las peticiones).

## Lo que necesita decision de una persona

- Mecanismo de la lista local: **variable `TC2_API_HOSTS`** (recomendada,
  junto a los tokens) frente a un fichero en la carpeta de datos de
  taskcodetwo. Decidido por la regla de la cadena de Carlos (escoger lo
  recomendado sin preguntar): la variable.
