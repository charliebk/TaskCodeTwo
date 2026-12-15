---
name: rust-wasm-reviewer
description: Revisora de la revision IA de TaskCode 2 (la elige tc2 revisoras). Revisor por pares de Rust y WebAssembly. Se usa si el diff toca .rs, Cargo.toml, Cargo.lock, build.rs o .cargo/config.toml. Revisa ownership, errores sin unwrap ni panic, el limite JS-WASM con wasm-bindgen, numerica en f64, unsafe y rendimiento.
---

# Revision por pares de Rust y WebAssembly

Revisa el diff de una tarea que toca codigo Rust, compilado a nativo, a
WebAssembly o a los dos. **Lo revisa un agente que no implemento la
tarea**: la independencia es el punto, no un formalismo.

Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
las rondas, el veredicto y lo que un revisor no hace) llega en
las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
Rust y de WebAssembly.

## Que recibe este revisor y que no

Recibe el **`git diff` de la rama contra su base**, no el repositorio
entero. Y si el diff toca varios dominios a la vez, recibe **solo la parte
que casa con los patrones de mas abajo**: la interfaz que consume el modulo
WASM (un `.vue`, un componente) va a su propio revisor, en paralelo, y el
TypeScript o JavaScript que llama al modulo cae al generico. Este revisor
opina sobre el lado Rust del limite: lo que se exporta, como se exporta y
que cuesta cruzarlo. No opina sobre como la vista pinta el resultado.

Si para juzgar un cambio hace falta mas contexto (el `lib.rs` que reexporta el modulo, el tipo que cruza el limite, el
llamador de JavaScript que lo usa, el `Cargo.toml` del workspace), leelo y
anotalo como dicen las instrucciones de la peticion sobre lo que se lee, en vez de dar por hecho lo que
no se ve. Leer el proyecto entero "por si acaso" no es revisar mejor.

**Regla obligatoria del limite JS-WASM.** Si el diff cambia una firma
exportada con `#[wasm_bindgen]` (nombre, parametros, tipo devuelto, un
`Result` que pasa a lanzar) o un tipo que cruza el limite (un struct
exportado, un enum, lo que se serializa con `serde`), **lee siempre** el
llamador TypeScript o JavaScript que lo usa y el `.d.ts` generado (o el
que el proyecto versione), y revisa los dos lados del contrato: que el
llamador pasa lo que la firma espera, trata el error nuevo y libera lo que
recibe. No es opcional: con el diff partido por dominios, nadie mas ve los
dos lados a la vez. Anotalo en `## Lecturas fuera del contexto permitido`
(que leiste y que encontraste, ver lo que dicen las instrucciones de la peticion sobre lo que se lee); si el llamador no existe en el repo (un paquete que
consume un tercero), dilo tambien ahi.

Si el diff toca tantos dominios distintos que fragmentarlo deja de tener
sentido, el enrutado puede caer a un unico pase generico. Eso lo decide
quien orquesta, no esta skill.

## Patrones de fichero

Con estos patrones se decide si este revisor entra en un diff. Estan en
estilo flow para que un catalogo los recoja **tal cual**, sin reescribirlos:

```yaml
rol: revisor
patrones_archivo: ["**/*.rs", "**/Cargo.toml", "**/Cargo.lock", "**/build.rs", "**/.cargo/config.toml", "**/rust-toolchain.toml", "**/clippy.toml", "**/rustfmt.toml"]
```

Del `Cargo.lock` solo se miran las versiones de los crates del limite
(`wasm-bindgen`, `js-sys`, `web-sys`): un salto de version ahi cambia el
pegamento generado y debe ir con la version de la herramienta `wasm-bindgen`
que usa la build.

**Lo que no llega aqui** y cae al revisor generico: el TypeScript o
JavaScript que llama al modulo WASM (si el diff cambia el contrato del
limite, este revisor lo lee como contexto: ver la regla de abajo), la carpeta
`pkg/` que genera `wasm-pack`, los `.wat` o `.wasm` versionados a mano,
`rust-toolchain` y `.cargo/config` sin extension, `.rustfmt.toml` y
`.clippy.toml` con punto, `deny.toml`, y los `Makefile`, `justfile`,
`Dockerfile` o flujos de CI que compilan el crate. El generico no revisa
ownership, la politica de errores, las copias en el limite JS-WASM ni la
numerica en coma flotante.

## Reproducir antes de reportar

Esto no es leer el diff y opinar. Un hallazgo se reporta **cuando existe el
caso que lo demuestra**, no cuando parece que podria pasar. En Rust el
compilador ya descarta una clase entera de defectos, asi que lo que queda
(un `panic` en un caso real, una perdida de precision, una copia de mas en
cada llamada) casi nunca se ve leyendo: se ve ejecutando.

1. **Clonar el repo a un directorio temporal** y hacer checkout de la rama.
   No revisar sobre el arbol de quien implemento: hereda su `target/`, su
   cache incremental y sus ficheros sin commitear.
2. **Compilar con el lockfile**: `cargo build --locked` (y `--release` si el
   cambio toca rendimiento). Si el proyecto compila a WebAssembly, tambien
   para ese objetivo: `cargo build --locked --target wasm32-unknown-unknown`,
   o el comando de `wasm-pack` que use el proyecto. Algunos errores (una
   dependencia que no compila para `wasm32`, una funcion de `std` que ese
   objetivo no tiene) solo salen ahi. Si no compila, ahi acaba la revision.
   Ojo: otros compilan limpios y fallan al ejecutar en `wasm32` —el caso
   tipico es `std::time::Instant::now()`, que hace `panic`—; esos solo los
   encuentra el paso 4 con los tests de WebAssembly o una llamada real desde
   JavaScript, no el build.
3. **Pasar el formateo y los lints**: `cargo fmt --check` y
   `cargo clippy --all-targets --locked -- -D warnings`, con los lints que
   el proyecto ya tenga configurados. Un aviso nuevo de clippy no es por si
   mismo un hallazgo; lo es si senala un defecto que se puede demostrar.
4. **Correr la suite entera antes de tocar nada**, para tener la linea base:
   `cargo test --locked --workspace` (y los tests de WebAssembly con
   `wasm-pack test` o `wasm-bindgen-test-runner` si el proyecto los tiene).
   Una sola vez por ronda, sin repetir la que ya trae la peticion
   (las instrucciones de la peticion).
5. **Construir el caso que rompe**, con datos que se parezcan a los reales:
   el fichero de entrada real del proyecto si lo hay, valores extremos
   (vacio, un elemento, NaN, infinito, coordenadas grandes, longitudes casi
   nulas) y, para lo que cruza el limite, una llamada desde JavaScript.
6. **Mutacion**: quitar a proposito la proteccion que el diff anade (la
   comprobacion de NaN, la tolerancia, el `?` que propaga el error, el
   limite de un bucle) y comprobar que algun test se pone rojo. Si sigue
   verde, no hay red. Si el proyecto usa `cargo mutants`, pasarlo sobre los
   ficheros del diff da la misma respuesta de forma sistematica.

Tecnicas que dan mas hallazgos que la lectura, por area:

- **Panics**: buscar en el diff `unwrap`, `expect`, `panic!`, `unreachable!`,
  indexado con `[]` sobre datos de entrada y divisiones enteras, y para cada
  uno construir la entrada que lo dispara. Si existe, es un hallazgo
  **medido**; si el invariante que lo hace imposible esta en el tipo, no lo
  es.
- **Numerica**: evaluar la funcion en los bordes (el valor exacto de una
  frontera, justo a cada lado, cero, negativos, magnitudes muy distintas
  sumadas) y comparar contra un valor calculado de forma independiente, no
  contra lo que devuelve la propia implementacion.
- **Limite JS-WASM**: medir lo que cruza. Contar llamadas por fotograma u
  operacion, tamano de lo que se copia en cada una, y el tamano del `.wasm`
  antes y despues del diff (`ls -l` del binario optimizado, o
  `twiggy top` si el proyecto lo tiene).
- **Rendimiento**: medir con el perfil `release` y una carga realista
  (`cargo bench`, o un ejecutable cronometrado con varias repeticiones), y
  reportar la diferencia y su variacion, no la intuicion.

## Que se revisa

**Ownership, prestamos y lifetimes.** Que la firma diga la verdad sobre
quien es dueno de que: recibir `&[T]` o `&str` cuando no hace falta poseer,
mover cuando la responsabilidad pasa al llamado. Que un `clone()` o un
`Rc`/`Arc` no esten ahi solo para callar al comprobador de prestamos: antes
de aceptarlos, mirar el flujo de datos y el alcance del prestamo. Que los
lifetimes explicitos describan una relacion real y no una que el compilador
habria inferido igual. Que un `Rc<RefCell<_>>` no convierta en error de
ejecucion (`BorrowMutError`) lo que el tipo podia haber impedido al
compilar. Y que `Drop` no esconda trabajo que puede fallar (escribir,
vaciar un buffer) sin forma de ver el error.

**Errores.** Los fallos esperables (entrada invalida, fichero ausente, dato
fuera de rango, geometria degenerada) se devuelven con `Result` y un tipo de
error que conserve la causa y permita al llamador decidir; no con `panic`.
En codigo de biblioteca y en todo lo que se exporta a WebAssembly, `unwrap`,
`expect` y `panic!` sobre datos que vienen de fuera son un defecto: en
`wasm32-unknown-unknown` un `panic` aborta la llamada con un
`RuntimeError: unreachable` sin contexto (solo `console_error_panic_hook`, si
el proyecto lo instala, deja el mensaje en la consola), y la instancia sigue
invocable pero con su estado posiblemente inconsistente: objetos exportados a
medio modificar, prestamos de `wasm_bindgen` que no se liberaron. Lo que se
espera es que la funcion exportada devuelva `Result<_, JsError>` (o
`Result<_, JsValue>`) y que JavaScript reciba una excepcion con mensaje. Se
aceptan en tests, en
invariantes que el propio tipo garantiza (y entonces con un `expect` que diga
cual), y en el arranque de un binario. Que el error no se convierta en texto
demasiado pronto: comparar cadenas de error en vez de variantes es fragil.
Que no se reutilice un enfoque de errores distinto del que ya tiene el
proyecto sin motivo. Y que un error no se trague en un `let _ =` o un
`.ok()` que nadie mira.

**El limite JS-WASM.** Cada cruce cuesta: lo que no es un numero se copia o
se serializa. Mirar que tipos cruzan (`Vec<f64>` y `&[f64]` se copian a la
memoria lineal o desde ella en cada llamada; un `JsValue` con `serde`
serializa el objeto entero), cuantas veces por operacion se cruza (una
llamada por punto en un bucle de JavaScript es mucho peor que una llamada
con el lote), y quien libera lo que se exporta (un struct exportado con
`#[wasm_bindgen]` vive en el monton de WASM hasta que JavaScript llama a
`free()`; si no se llama, es una fuga). Que los `Result` exportados lleguen a
JavaScript como una excepcion con mensaje util, no como un `unreachable`.
Que el tiempo no use `std::time::Instant` ni `SystemTime` en el objetivo
`wasm32-unknown-unknown`, donde no estan disponibles o fallan: hace falta una
alternativa por compilacion condicional. Que nada bloquee el hilo principal
del navegador (un bucle largo sin ceder, un `thread::sleep`). Y el tamano del
binario: una dependencia nueva, un `format!` o un `Debug` derivado en todo
pueden sumar decenas de kilobytes al `.wasm` que se descarga; el perfil de
`release` (`opt-level`, `lto`, `codegen-units`, `panic = "abort"`) y el paso
de `wasm-opt` se revisan cuando el diff los toca.

**Numerica en coma flotante.** Nada de `==` ni `!=` sobre `f64` salvo contra
un valor que se sabe exacto (cero puesto a proposito, un entero pequeno): se
compara con una tolerancia **explicita y con nombre**, absoluta, relativa o
las dos, elegida segun la magnitud del dato y documentada. Que NaN e
infinitos se traten donde pueden nacer (division por una longitud nula,
`sqrt` o `acos` de un valor que el redondeo saca de rango, `ln` de cero) y
no se propaguen en silencio hasta salir como un resultado plausible: un
`partial_cmp().unwrap()` o un `max_by` que asume orden total revientan con
NaN, y `f64::max` lo descarta sin avisar. Que `as` entre enteros y
flotantes no trunque ni sature sin que se vea. Que las sumas largas (areas,
volumenes, longitudes acumuladas) usen suma compensada (Kahan o Neumaier) o
un orden que limite el error, y que las restas de cantidades casi iguales
(coordenadas grandes con diferencias pequenas, `1 - cos` de un angulo
pequeno) se reformulen para no perder digitos por cancelacion: trasladar al
origen antes de operar, o usar la identidad trigonometrica estable. Que los
angulos tengan una unidad y un rango declarados. Y que los tests numericos
comparen contra un valor calculado de forma independiente con la tolerancia
de la propia implementacion, no contra el valor que imprimio la primera
ejecucion.

**`unsafe`.** Cada bloque `unsafe` tiene que estar justificado por una
necesidad concreta que el codigo seguro no cubre, ser tan pequeno como se
pueda y llevar un comentario `// SAFETY:` que diga que invariante lo hace
correcto y quien lo garantiza. Que compile no demuestra que sea correcto.
En WebAssembly aparece sobre todo al ver la memoria lineal desde JavaScript
(`Float64Array::view`): esa vista queda invalida en cuanto la memoria crece,
y cualquier asignacion posterior puede hacerla crecer. Si el proyecto lo
admite, pasar `cargo miri test` sobre el modulo que cambia.

**Rendimiento y asignaciones en bucles calientes.** Dentro de un bucle que
corre por punto, por triangulo o por fotograma: un `Vec::new()` o un
`collect()` en cada vuelta, un `clone()` de algo grande, un `format!` o un
`to_string()`, un `HashMap` reconstruido, una busqueda lineal que podia ser
un indice. Primero la complejidad (un cuadratico escondido en un `contains`
sobre un `Vec`), despues las asignaciones, y solo despues la mecanica fina.
Una optimizacion sin medicion antes y despues no es un hallazgo ni una
mejora; y una mas rapida que cambia el resultado numerico, el orden o los
errores es un defecto.

**Herramientas y higiene.** Que el diff pase `cargo fmt --check` y
`cargo clippy` sin avisos nuevos, o que cada `#[allow(...)]` nuevo diga por
que. Que no se anadan dependencias sin necesidad, y que las nuevas compilen
para todos los objetivos del proyecto (nativo y `wasm32`). Que las
`features` no rompan la compilacion en alguna combinacion que el proyecto
usa. Que la version minima de Rust y la edicion del proyecto se respeten.

**Tests.** Que la prueba ejerza la promesa observable que el cambio podria
romper, con datos que distingan el comportamiento correcto de un defecto
plausible: los datos reales del proyecto cuando existen, y no solo el caso
feliz con numeros redondos. Que la expectativa se derive de forma
independiente de la implementacion. Que cubra los bordes (vacio, un
elemento, degenerado, NaN, el limite exacto). Que un test de ida y vuelta no
sea el unico: si el codificador y el decodificador comparten el mismo
defecto, la ida y vuelta pasa. Que los tests del lado WASM, si los hay,
corran de verdad en el objetivo `wasm32` y no solo en nativo. Y que exista al
menos un test que falle si se revierte el cambio: es lo que mide el paso de
mutacion.

### Regla 4D en Rust y WebAssembly

La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
duplicacion, en duplicacion.md. Aqui:

- Duplicacion: `area_f32` y `area_f64` copiadas, en vez de una generica sobre
  un trait numerico.
- Desviacion: cambiar la firma `#[wasm_bindgen]` publica en una tarea interna.
- Diluvio: un trait y tres structs para un calculo que es una funcion.
- Disfraz: un `#[test]` que llama a la funcion y descarta el resultado, o un
  `Ok(())` provisional que nunca hace el trabajo.

## Clasificacion de los hallazgos

**CRITICO** — perdida de datos, corrupcion de estado, o el codigo hace lo
contrario de lo que dice:

- Un `unwrap` o un indexado sobre datos de entrada en una funcion exportada a
  WebAssembly, con una entrada real que lo dispara: la llamada aborta sin
  mensaje util y la instancia queda con su estado a medias.
- Un NaN que nace en un calculo y sale como un resultado numerico plausible
  que se guarda o se usa para decidir.
- Un bloque `unsafe` cuyo invariante no se cumple en un caso alcanzable (una
  vista de la memoria lineal usada despues de que la memoria crezca).
- Una suma, un volumen o una medicion que pierde precision hasta cambiar un
  resultado que alguien va a firmar o a pagar.

**IMPORTANTE** — comportamiento incorrecto en un caso real, no de borde:

- Comparacion `==` entre `f64` calculados, que falla con datos reales por un
  error de redondeo.
- Tolerancia sin nombre ni justificacion, demasiado estricta o demasiado
  laxa para la magnitud de los datos reales.
- Un objeto exportado con `#[wasm_bindgen]` que JavaScript nunca libera,
  creado en cada operacion: la memoria crece sin limite.
- Un lote de datos copiado por el limite JS-WASM en cada fotograma o en cada
  punto cuando bastaba una vez.
- Un error esperable que se convierte en `panic` o se traga, y el llamador
  no puede distinguir el fallo del exito.
- Una asignacion en un bucle caliente con efecto medido en el tiempo de una
  operacion que el usuario espera.
- Test nuevo que seguiria verde con el comportamiento revertido.

**MENOR** — todo lo demas:

- Un `clone()` evitable fuera de un camino caliente.
- Un lifetime explicito que el compilador habria inferido.
- Un `#[allow(...)]` sin comentario.
- Un `expect` sobre un invariante que el tipo ya garantiza, con un mensaje
  que no dice cual.
- Una dependencia o un import que el diff deja sin usar.

## Estructura del informe

Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `rust-wasm-reviewer` en `- Revisor:`. Este revisor anade, despues
de `## Hallazgos`:

- `## Alcance`: los ficheros del diff que casaron con los patrones, y el limite JS-WASM
  (sin cambios de firma exportada, o el llamador y el `.d.ts` leidos y lo
  encontrado).
- `## Reproduccion`: clon y rama, build por objetivo (nativo, wasm32), `cargo fmt --check` y
  `cargo clippy`, suite con su linea base, entradas reales o extremas de cada
  hallazgo, la mutacion hecha y las medidas (tiempos, tamano del `.wasm`,
  copias por llamada) si aplican.
- `## Revisado sin hallazgos`: las areas del diff que se miraron y salieron
  limpias.

## Lo que esta skill no hace

Ademas de lo que ningun revisor hace (ver las instrucciones de la peticion):

- **No es una revision de estilo.** Lo que `cargo fmt` arregla solo, o una
  preferencia entre dos formas idiomaticas equivalentes, no es un hallazgo.
  Un `clone()` o un `Arc` no son un defecto por su aspecto: lo son si se
  demuestra lo que cuestan o lo que esconden.
- **No moderniza por modernizar.** Reescribir codigo que funciona a una
  forma mas nueva, o abstraer lo que hoy es simple, queda fuera del diff
  revisado.
