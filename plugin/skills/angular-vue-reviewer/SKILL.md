---
name: angular-vue-reviewer
description: Revisora de la revision IA de TaskCode 2 (la elige tc2 revisoras). Revisor por pares de Angular y Vue. Se usa si el diff toca .vue, .component.ts o .directive.ts (Angular 19 o anterior), composables, o plantillas, rutas o app.config bajo src/app (Angular 20+). Revisa reactividad, fugas, limites entre componentes, accesibilidad, renderizado, tipado y tests.
---

# Revision por pares de Angular y Vue

Revisa el diff de una tarea que toca la capa de interfaz en Angular o Vue.
**Lo revisa un agente que no implemento la tarea**: la independencia es el
punto, no un formalismo.

Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
las rondas, el veredicto y lo que un revisor no hace) llega en
las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
Angular y Vue.

## Que recibe este revisor y que no

Recibe el **`git diff` de la rama contra su base**, no el repositorio
entero. Y si el diff toca varios dominios a la vez, recibe **solo la parte
que casa con los patrones de mas abajo**: el backend, la infraestructura o
la base de datos van a su propio revisor, en paralelo. Este revisor no
opina sobre el endpoint, solo sobre como el frontend lo consume.

Si para juzgar un cambio hace falta mas contexto (el componente padre, el store que se lee, el tipo de la respuesta), leelo y
anotalo como dicen las instrucciones de la peticion sobre lo que se lee, en vez de dar por hecho lo que
no se ve. Leer el proyecto entero "por si acaso" no es revisar mejor.

Si el diff toca tantos dominios distintos que fragmentarlo deja de tener
sentido, el enrutado puede caer a un unico pase generico. Eso lo decide
quien orquesta, no esta skill.

## Patrones de fichero

Con estos patrones se decide si este revisor entra en un diff. Estan en
estilo flow para que un catalogo los recoja **tal cual**, sin reescribirlos:

```yaml
rol: revisor
patrones_archivo: ["**/*.vue", "**/*.component.ts", "**/*.component.html", "**/*.component.scss", "**/*.component.css", "**/*.component.spec.ts", "**/*.directive.ts", "**/composables/**/*.ts", "**/composables/**/*.js", "**/src/app/**/*.html", "**/src/app/**/*.routes.ts", "**/src/app/app.config.ts", "**/angular.json", "**/nuxt.config.ts", "**/vue.config.js"]
```

La lista es estrecha a proposito: un patron de mas no anade un revisor,
**sustituye** al generico. Lo que conviene saber al recibir un diff:

- **Lo que no llega aqui** y cae al revisor generico: en Angular 20 o
  posterior (sin sufijo de tipo en el nombre del fichero), un diff que solo
  toca TypeScript bajo `src/app/` sin plantilla, rutas ni `app.config.ts`;
  las librerias de un monorepo fuera de `src/app/` sin sufijo
  `*.component.*`; guards, stores de Pinia y tests que no son de componente;
  y los componentes de React o Svelte. El generico no revisa reactividad,
  fugas de suscripcion, deteccion de cambios ni accesibilidad: si el cambio lo
  necesita, esta revision se pide a mano.
- **Lo que llega de mas**: plantillas de backend servidas desde `src/app/`
  (`src/app/templates/*.html` de Flask o FastAPI, vistas de Express,
  `src/app/index.html` de Electron) y el `app.config.ts` de un NestJS en Nx.
  Si el diff no es de Angular ni de Vue, dilo en el informe en vez de forzar
  hallazgos de frontend.

## Reproducir antes de reportar

Esto no es leer el diff y opinar. Un hallazgo se reporta **cuando existe el
caso que lo demuestra**, no cuando parece que podria pasar. En frontend esto
importa el doble: casi todos los defectos de verdad (fugas, renders de mas,
foco perdido) son **invisibles en el diff** y evidentes en cuanto se
ejercita la vista.

1. **Clonar el repo a un directorio temporal** y hacer checkout de la rama.
   No revisar sobre el arbol de quien implemento: hereda su estado, su cache
   de build y sus ficheros sin commitear.
2. **Instalar con el lockfile**: `npm ci` (o el equivalente del gestor del
   proyecto), no `npm install`. Un clon no hereda `node_modules`, y `ci`
   evita revisar contra un arbol de dependencias distinto del real.
3. **Compilar y pasar el linter y los tipos**: la build de produccion, no
   solo el servidor de desarrollo. Muchos errores de tipado solo salen ahi.
   Si no compila, ahi acaba la revision.
4. **Correr la suite entera antes de tocar nada**, para tener la linea base.
   Una sola vez por ronda, sin repetir la que ya trae la peticion
   (las instrucciones de la peticion).
5. **Levantar la aplicacion y ejercitar la vista de verdad**, con el
   navegador, entrando y saliendo de la ruta y con datos que se parezcan a
   los reales en volumen.
6. **Mutacion**: quitar a proposito la proteccion que el diff anade (el
   `trackBy`, la baja de la suscripcion, la validacion) y comprobar que
   algun test se pone rojo. Si sigue verde, no hay red.

Tecnicas que dan mas hallazgos que la lectura, por area:

- **Fugas**: montar y desmontar el componente 20 veces navegando de ida y
  vuelta, y contar lo que queda vivo (un contador en el `subscribe`, los
  listeners del elemento, o una comparativa de instantaneas de memoria). Si
  el numero crece con las vueltas, es una fuga **medida**; si se mantiene,
  no lo es.
- **Rendimiento**: contar renders o ciclos de deteccion (un contador en el
  render, o el profiler de las herramientas del framework) con 10 elementos
  y con 1000. El dato es la diferencia, no la intuicion.
- **Accesibilidad**: recorrer la vista **solo con teclado** (Tab, Shift+Tab,
  Enter, Espacio, Escape) y pasar un analizador automatico sobre la vista ya
  montada. Reportar la regla concreta que falla y el elemento, no "no es
  accesible".
- **Reactividad**: cambiar el dato en su origen y comprobar en la vista real
  que se refleja, sin forzar la deteccion de cambios a mano.

## Que se revisa

**Gestion de estado y reactividad.** Que el estado tenga un unico dueno y no
este duplicado entre el store y el componente, donde acaba
desincronizandose. Que la reactividad no se pierda por el camino:
destructurar un objeto reactivo de Vue devuelve valores sueltos que ya no
reaccionan; mutar un array en el sitio bajo `OnPush` no cambia la referencia
y la vista no se entera. Que los valores derivados sean derivados
(`computed`) y no copias que alguien tiene que acordarse de actualizar, y
que no escondan efectos secundarios. Que los observadores tengan motivo:
un `watch` profundo sobre una estructura grande se paga en cada cambio.

**Ciclo de vida y fugas de suscripciones.** Toda suscripcion, temporizador,
listener de `window`, `ResizeObserver` o `IntersectionObserver` abierto en
el montaje tiene que cerrarse en el desmontaje. Los sitios donde mas se
cuela: suscripciones creadas en el gancho de cambios de entrada, que se
acumulan **una por cambio**; observadores registrados fuera del contexto de
`setup`, que no se limpian solos; y flujos infinitos (eventos, intervalos,
websockets) que no se cierran por si mismos. En una vista de ruta, cada fuga
se multiplica por cada navegacion.

**Limites entre componentes.** Que el hijo no mute lo que recibe por
propiedad (Vue avisa con primitivos y calla con objetos; Angular no avisa en
absoluto). Que un componente de presentacion no lea el store global por su
cuenta, porque deja de poder reutilizarse y de poder probarse aislado. Que
la logica de negocio no viva en la plantilla. Que el contrato sea entrada
mas evento cuando el padre es el dueno del dato, en vez de un enlace
bidireccional que difumina quien manda. Y que no se manipule el DOM interno
de un hijo desde el padre.

**Accesibilidad (WCAG 2.2).** Cada hallazgo cita el criterio de exito que
incumple, con su numero, y el elemento concreto; "no es accesible" no es un
hallazgo. Lo que se mira en el diff:

- **Contraste** (1.4.3 texto, nivel AA; 1.4.11 contraste de componentes y
  del indicador de foco). Texto normal por debajo de 4.5:1, texto grande o
  bordes de controles por debajo de 3:1. Si los colores salen de variables
  CSS o de un tema que el diff no muestra, el contraste no se puede verificar
  desde aqui: se anota como comprobacion pendiente, nunca como CRITICO.
- **Orden y visibilidad del foco** (2.4.3 orden del foco; 2.4.7 foco
  visible; 2.4.11 foco no oculto, nuevo en 2.2). El orden de tabulacion
  sigue al orden visual, sin `tabindex` positivos; `outline: none` sin un
  sustituto visible; un control enfocado tapado por una cabecera fija, un
  banner o un panel.
- **Trampas de teclado** (2.1.1 teclado; 2.1.2 sin trampas de teclado).
  Todo lo que se hace con el raton se hace con el teclado: un `div` con
  manejador de clic sin rol, sin `tabindex="0"` y sin responder a Enter y
  Espacio. Y del foco siempre se sale: un componente que lo retiene sin una
  salida con Escape o Tab es una trampa.
- **Etiquetas y ARIA en controles** (1.3.1 informacion y relaciones; 3.3.2
  etiquetas o instrucciones; 4.1.2 nombre, rol y valor). Campos sin `label`
  asociado o con un placeholder como unica etiqueta; atributos `aria-*` que
  contradicen el rol nativo o apuntan a un `id` que no existe; estados
  (`aria-expanded`, `aria-checked`, `aria-invalid`) que no cambian cuando
  cambia el estado real; cambios de estado que no se anuncian (4.1.3
  mensajes de estado).
- **Nombre accesible de iconos y botones** (1.1.1 contenido no textual;
  2.5.3 etiqueta en el nombre; 4.1.2). Boton que solo contiene un icono sin
  `aria-label` ni texto oculto; icono decorativo sin `aria-hidden="true"`;
  imagenes sin texto alternativo o con uno redundante; un nombre accesible
  que no contiene el texto visible del boton.
- **Dialogos modales** (2.1.2; 2.4.3; 4.1.2). El dialogo tiene
  `role="dialog"` o el `<dialog>` nativo, `aria-modal` y un nombre
  (`aria-labelledby`); al abrir mueve el foco dentro, lo mantiene dentro
  mientras esta abierto, se cierra con Escape y al cerrar devuelve el foco
  al elemento que lo abrio. El contenido de detras no es alcanzable con
  Tab.

Ademas: el orden del DOM no discrepa del orden visual, y los objetivos
tactiles no bajan de 24 por 24 pixeles (2.5.8, nuevo en 2.2).

**Rendimiento de renderizado.** Listas sin identidad estable (`trackBy`
ausente, o la clave puesta al indice en una lista que se reordena o se
edita): los nodos se recrean, se pierde el foco y el estado local de cada
fila. Funciones o getters invocados desde la plantilla, que se reevaluan en
cada ciclo. Componentes caros sin estrategia de deteccion acotada.
Transformaciones impuras en la plantilla. Listas largas sin virtualizacion.
Y lo que engorda el paquete: importar la libreria entera para usar una
funcion, o cargar de golpe una ruta que podria ir aparte.

**Tipado de propiedades y entradas.** `any` en una entrada es un contrato
sin contrato. Propiedades declaradas sin tipo, sin obligatoriedad y sin
valor por defecto, con la plantilla asumiendo despues que el dato viene.
Aserciones de no-nulo sobre una entrada que perfectamente puede llegar sin
valor, que convierten un caso previsto en una pantalla en blanco. Eventos
emitidos con carga sin tipar. Y contratos que solo se sostienen porque el
proyecto tiene el modo estricto apagado.

**Tests de componente.** Que la prueba haga algo mas que montar y comprobar
que no explota. Que consulte por rol y por texto accesible y no por clases
CSS ni por la forma del arbol, porque lo segundo se rompe al maquetar y no
detecta ninguna regresion real. Que cubra los estados de carga, de vacio y
de error, no solo el camino feliz. Que no doble justo la pieza que la tarea
cambio. Que espere al ciclo de renderizado antes de aseverar, en vez de
depender de que llegue a tiempo. Y que exista al menos un test que falle si
se revierte el cambio.

### Regla 4D en Angular y Vue

La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
duplicacion, en duplicacion.md. Aqui:

- Duplicacion: un composable `useFetchUsuarios` copiado de `useFetchPedidos`
  cambiando la URL, en vez de un `useFetch(url)`.
- Desviacion: migrar el componente a `signals` en una tarea de estilos.
- Diluvio: servicio, store e interfaz para un estado que vive en un `ref`.
- Disfraz: un test que monta el componente con `shallowMount` y solo
  comprueba que existe; sigue en verde con la plantilla vacia.

## Clasificacion de los hallazgos

**CRITICO** — perdida de datos, corrupcion de estado, o la interfaz hace lo
contrario de lo que dice:

- Suscripcion no cerrada en un componente de ruta que ademas dispara una
  escritura: cada navegacion duplica las peticiones y los datos escritos.
- El envio del formulario se dispara dos veces por un manejador duplicado, y
  crea dos registros.
- El store no se limpia al cerrar sesion y la vista muestra datos del
  usuario anterior.
- Una accion destructiva ejecutandose sin confirmacion porque el dialogo
  resuelve por defecto a "aceptar".
- Un valor de configuracion sensible incrustado en el codigo del cliente,
  que viaja en el paquete servido al navegador.
- Una trampa de teclado verificable (WCAG 2.1.2) en un flujo principal: con
  teclado no se puede salir del componente y la vista queda inoperable.
- Un dialogo modal sin nombre accesible y sin foco gestionado que bloquea
  la accion principal de la vista para quien usa teclado o lector.

**IMPORTANTE** — comportamiento incorrecto en un caso real, no de borde:

- Lista editable sin identidad estable: al refrescar se pierde el foco y lo
  escrito en la fila.
- Dialogo sin cierre con Escape o que no devuelve el foco al abridor: con
  teclado se completa la accion, pero se pierde el sitio en la vista.
- Entrada tipada como `any` u obligatoria por asercion, con la plantilla
  accediendo a un campo que puede no venir: pantalla en blanco.
- Observador o intervalo que sigue disparando peticiones despues de salir de
  la vista.
- Campo de formulario sin etiqueta asociada en un flujo que se usa a diario.
- Test nuevo que consulta por clase CSS y por tanto seguiria verde con el
  comportamiento revertido.

**MENOR** — todo lo demas:

- Clave por indice en una lista que no se reordena ni se edita.
- Componente barato sin la estrategia de deteccion acotada.
- Estilo global anadido donde bastaba uno con alcance al componente.
- Texto alternativo redundante que el lector de pantalla repite.
- Contraste que el diff no deja verificar (colores por variable CSS o por
  tema): se anota como comprobacion pendiente, nunca como CRITICO.
- Import o dependencia que el diff deja sin usar.

## Estructura del informe

Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `angular-vue-reviewer` en `- Revisor:`. Este revisor anade, despues
de `## Hallazgos`:

- `## Alcance`: los ficheros del diff que casaron con los patrones.
- `## Reproduccion`: clon y rama, instalacion y build, suite con su linea base antes del diff,
  vista ejercitada (ruta, navegador, volumen de datos, recorrido de teclado) y
  los casos que demuestran cada hallazgo.
- `## Revisado sin hallazgos`: las areas del diff que se miraron y salieron
  limpias.

## Lo que esta skill no hace

Ademas de lo que ningun revisor hace (ver las instrucciones de la peticion):

- **No es una revision de estetica.** Se revisa comportamiento,
  accesibilidad y contratos, no si el color gusta ni si el espaciado
  convence. Una preferencia visual sin consecuencia medible no es un
  hallazgo.
