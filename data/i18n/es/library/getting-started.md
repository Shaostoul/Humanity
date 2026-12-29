<!-- made_from d9196a top -->
# Primeros pasos con HumanityOS

Esta guía es para todo el mundo. No hacen falta conocimientos técnicos. Responde las seis preguntas
sencillas, quién, qué, cuándo, dónde, por qué y cómo, para que empieces con confianza.

*Comprobado con el código el 16 de diciembre de 2026: los ajustes y botones que nombra (Personas y Mi
código, en Chat; Recuperación con personas de confianza, en Configuración > Cuenta; Imágenes con datos
móviles, en Configuración > Privacidad; Mantener la conexión con HumanityOS cerrado, en Configuración >
Notificaciones) están donde dice.*

(Cómo orientarte y el ícono junto al reloj se comprobaron con el código el 16 de diciembre de 2026, y
las cuatro esquinas otra vez el 25 de diciembre de 2026: la página que abre cada esquina, los íconos en
una columna que sale de ella por el costado, las pestañas de las páginas que comparten un botón, el
tamaño, el idioma y la campana junto a la insignia WIP, y la entrada **Más** de Sistema, con la ayuda de
cada página y la elección de la barra superior (`data/gui/navigation.json`, `src/gui/pages/menu/`,
`web/shared/shell.js`). Las palabras vienen de la lista de palabras de la propia app, `data/i18n/en.json`.)

---

<!-- made_from c2f412 What is it? -->
## ¿Qué es?

HumanityOS es un conjunto gratis de herramientas para comunicarte, organizar tu vida y aprender
habilidades reales, todo en un solo lugar y que de verdad es tuyo. Imagina una mezcla de chat de grupo,
cuaderno, mapa, mercado y juego para aprender haciendo, sin ninguna empresa en el medio que te vigile o
te venda.

Viene en dos mitades conectadas:

- **La plataforma**, las herramientas reales: chat, mensajes cifrados, llamadas, tareas, notas, un
  mercado y más.
- **La simulación**, un mundo de juego amigable donde aprendes habilidades prácticas (cultivar
  alimentos, construir, el agua y la electricidad, la salud) haciéndolas. Lo que aprendes ahí
  corresponde a cosas que de verdad puedes hacer en la vida real.

Las une **el Acuerdo de la Humanidad**, una constitución en lenguaje sencillo que acepta todo servidor
honesto. Es la promesa sobre cómo se tratará aquí a las personas (y a las IA).

<!-- made_from 1c023c Why does it exist? -->
## ¿Por qué existe?

Porque la pobreza no es solo falta de dinero, es falta de capacidad: conocimientos a los que no puedes
llegar, habilidades que nunca te enseñaron, sistemas que no puedes entender. HumanityOS existe para
poner esas capacidades en manos de cualquiera, gratis, para que las personas puedan ayudarse a sí
mismas y entre ellas. Está hecho para durar más que cualquier empresa o fundador. Por eso es gratis, libre
y de código abierto, con licencias que mantienen abierta cada copia: les pertenece a todas las personas,
ahora y en el futuro.

<!-- made_from 1db755 Who is it for? -->
## ¿Para quién es?

Para cualquiera. Una familia que quiere coordinarse y aprender a cultivar alimentos. Una comunidad que
organiza ayuda mutua. Una persona que quiere tener de verdad el control de sus mensajes privados. Alguien que
enseña, alguien que lleva una casa autosuficiente, alguien de tu vecindario, una niña o un niño con
curiosidad. Si puedes usar un teléfono o un navegador, es para ti. (Los agentes de IA también son
bienvenidos, como participantes en igualdad; mira
[Participación de la IA](/library#ai-onboarding).)

<!-- made_from 90afc4 When can you use it? -->
## ¿Cuándo puedes usarlo?

Ahora mismo. La plataforma está en marcha y puedes usarla hoy, aunque todavía no hay una comunidad que la use a diario: el desarrollo se hace a la vista de todo el mundo y las conversaciones del día a día siguen en Discord. Está en sus comienzos y mejora rápido,
así que verás partes sin pulir; eso es parte de construir en público. Para empezar no
tienes que esperar el permiso de nadie.

<!-- made_from bafd11 Where does it run? -->
## ¿Dónde funciona?

Donde estés:

- **En un navegador web**, la manera más rápida de probarlo. Solo abre el sitio.
- **Como app de escritorio** para Windows, macOS y Linux, que funciona también sin conexión y trae la
  simulación completa.
- **En un teléfono.** Una app para teléfonos Android, todavía en pruebas, que se instala desde la página
  de descarga del sitio (no desde Google Play); en un iPhone o cualquier otro teléfono, el sitio web, que
  puedes agregar a tu pantalla de inicio. La app para teléfono tiene las herramientas de todos los días;
  por ahora, el mundo 3D está solo en la de escritorio.
- **En cualquier servidor en el que confíes**: los servidores son lugares de encuentro, no dueños. Tu
  identidad funciona en todos ellos, así que ninguno te puede retener.

El sitio: [united-humanity.us](https://united-humanity.us)

### Guías para cada dispositivo

Cada guía de instalación da por hecho que nunca lo has hecho antes. Donde algo no puede funcionar, la
fila dice por qué, y de quién es la regla. Cada límite de los de abajo es una regla de la empresa dueña de
una plataforma (la que fabrica el dispositivo o administra su tienda), no una ley, así que cualquiera de
ellos podría cambiar. La investigación en que se basan las filas de la Steam Deck, los Chromebook y las
consolas, con sus fuentes:
[el hallazgo del 16 de diciembre de 2026](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/findings/2026-12-16-consoles-handhelds-and-chromebooks.md).

| Dispositivo | Para usar HumanityOS | Para desarrollarlo |
|---|---|---|
| Cualquier navegador web | Abre [united-humanity.us](https://united-humanity.us). En un teléfono puedes agregarlo a la pantalla de inicio | |
| Windows 10 o posterior | [La página de descarga](https://united-humanity.us/download), Windows: un archivo zip que hay que extraer; luego abre el programa que está dentro | [Preparar Windows](/library#setup-windows) |
| macOS 12 o posterior | La página de descarga, Apple Silicon o Intel. La primera vez, macOS se niega a abrirlo: cierra la advertencia y luego ve a Configuración del Sistema, Privacidad y seguridad, Abrir de todos modos | Todavía no hay guía: una nota al final de [Preparar Linux](/library#setup-linux) |
| Linux, en una computadora Intel o AMD de 64 bits | [Instalar en Linux](/library#install-linux): desde una PC con Windows hasta estar jugando; termina con una sola línea para pegar | La misma guía, respondiendo 2. A mano: [Preparar Linux](/library#setup-linux) |
| Teléfonos Android | La página de descarga, “Instalar la app para teléfono”: desde el sitio, no desde Google Play, y todavía en pruebas. Por ahora, el mundo 3D está solo en computadoras | Todavía no hay guía |
| iPhone y iPad | El sitio web, agregado a la pantalla de inicio. Apple deja entrar apps en estos dispositivos solo mediante su programa de desarrollo, que es de pago (una regla de la dueña de la plataforma) | |
| Steam Deck | Cambia al Modo Escritorio y sigue la Parte 6 de [Instalar en Linux](/library#install-linux), respondiendo 1. Después, “Agregar un juego que no es de Steam”, en Steam, lo pone en el Modo Juego. Debería funcionar; todavía no se ha probado en una Deck | |
| Chromebook | El sitio web: el Chrome del Chromebook lo hace funcionar. En un Chromebook con Intel o AMD, Linux (desactivado de fábrica, en Configuración) puede abrir las páginas de la app, pero Google no ofrece aceleración gráfica para las apps de Linux, así que el mundo 3D no puede funcionar (así lo diseñó la dueña de la plataforma). Chromebook con ARM: el sitio web | |
| Xbox, PlayStation, Nintendo Switch | No hay app: cada consola solo ejecuta software que su fabricante aprueba mediante su propio programa de desarrollo (una regla de la dueña de la plataforma). No se ha probado si el sitio web funciona en el navegador de la Xbox | |

<!-- made_from e35f8e How do you start? -->
## ¿Cómo empiezas?

1. **Ábrelo.** Visita [united-humanity.us](https://united-humanity.us) en un navegador, o descarga
   desde el sitio la app de escritorio o la app para Android.
2. **Crea tu identidad.** La app o el sitio web la crea la primera vez que lo abres. No hay formulario
   de registro, ni correo electrónico, ni contraseña guardada en ningún servidor. Sin que lo veas, tu
   dispositivo crea una llave privada que es tu cuenta. (También puedes proteger esa llave con una frase
   de contraseña en tu propio dispositivo.)
3. **Haz una copia de tus 24 palabras.** Verás una frase de recuperación de 24 palabras. Escríbela en
   papel y guárdala en un lugar seguro. Es lo único que tienes solo tú: puede restaurar tu identidad en
   cualquier dispositivo. No la compartas con nadie.
4. **Saluda.** Únete a un canal y envía tu primer mensaje. Prueba un mensaje directo: lleva cifrado de
   extremo a extremo, así que solo tú y la persona con la que hablas pueden leerlo.
5. **Explora a tu ritmo.** Llena tu perfil, sigue a algunas personas, abre la Biblioteca para leer sobre
   la misión, o entra en la simulación y siembra tu primer huerto. ¿Te encuentras con alguien en persona? En
   Chat, Personas tiene **Mi código**, un código QR que la cámara de su teléfono abre para pedir
   conectarse contigo.

Eso es todo. Ya estás dentro, y es tuyo.

---

<!-- made_from 8ea1e0 Finding your way around -->
## Cómo orientarte

Todo en HumanityOS está en uno de cuatro grupos:

- **Vida**: tu vida real. Tus cosas y tu dinero, los planos de tu casa, tus notas, tu calendario y lo que
  estás aprendiendo.
- **Sociedad**: tú y las demás personas. El chat, los grupos y las organizaciones, las reglas y las
  votaciones, y HumanityOS mismo.
- **Jugar**: el juego, en cuatro páginas. **Avatar** eres tú: tu personaje, la entrada al mundo, lo que
  llevas puesto y cargas, tus habilidades, tus misiones y la fabricación. **Tu casa** es tu casa allí, con
  su almacenamiento, su huerto, su minería y sus vehículos. **Colonia** es el lugar donde está tu casa, y
  **Mercado** es donde quienes juegan intercambian objetos del juego.
- **Sistema**: cómo funciona la app en sí. Su configuración, los servidores que operas y las herramientas
  de desarrollo.

La barra de la parte de arriba de la ventana puede mostrarlos de tres maneras. Elige una en Tema > Menú y
esquinas, en **Barra superior**, o en **Cómo se muestran los botones**, al final del Menú (con las cuatro
esquinas no hay botón Menú: presiona **Más**, el último ícono de la columna que está debajo de Sistema,
arriba a la derecha, y lo encuentras al final de la lista que se abre):

- **Dos filas** (con la que empieza la app de escritorio en una computadora): todos los grupos a lo largo
  de la parte de arriba y, debajo, las páginas del grupo en el que estás. Necesita una pantalla ancha.
- **Menú y ruta** (la que muestra un teléfono): una sola fila con Atrás, Adelante, el botón Menú y dónde
  estás.
- **Cuatro esquinas** (con la que empieza el sitio web en una computadora): Vida arriba a la izquierda,
  Sistema arriba a la derecha, Jugar abajo a la izquierda y Sociedad abajo a la derecha, cada una con su
  propio color. Junto a Vida están la fecha y la hora (presiónalas para abrir el Calendario en el día que
  muestran; si Configuración > Básico > Zona horaria está en UTC, el reloj escribe UTC después de la
  hora), y luego Atrás y Adelante. Cada esquina abre una página propia: Vida abre tu Perfil, Sistema abre
  Configuración, Jugar abre Avatar y Sociedad abre Humanidad. Las otras páginas de esa parte son íconos en
  una columna por el costado de la ventana, hacia abajo desde una esquina de arriba y hacia arriba desde
  una de abajo. Cada ícono tiene su nombre debajo (en una ventana pequeña los íconos están solos). Deja el
  puntero sobre uno para leer para qué sirve. Si prefieres solo los íconos, o solo los nombres, elígelo en
  **Cómo se muestran los botones**. Las páginas que van juntas comparten un ícono, y para pasar
  de una a otra hay pestañas inclinadas en la barra superior, después de Atrás y Adelante (en una ventana
  angosta son una fila debajo de la barra): para tus notas presiona Agenda y luego Notas; para tu
  billetera, Perfil y luego Billetera. En una ventana demasiado baja para que quepan todos los íconos de
  una parte, el último es **Más**, que muestra una lista de todas las páginas de esa parte. Junto a Jugar,
  una puerta te lleva directo al mundo, con el último personaje que usaste (en el sitio web abre la página
  Descargar). Junto a Sociedad, el botón de chat abre el chat en un cuadro en la parte de abajo a la
  derecha de la página en la que estés (Alt+C hace lo mismo), y un puntito sobre él significa que hay una
  conversación sin leer. La **campana**, arriba a la derecha, está amarilla mientras haya avisos que no
  has abierto, y negra cuando no hay ninguno. El número de arriba cuenta los de las personas, y el de
  abajo, los del juego. Presiónala para leerlos en el chat. Los botones
  se iluminan con un contorno cuando tienen el puntero encima, y la tecla Tab va de cada esquina a lo largo
  de su columna. La pequeña banda amarilla **WIP** que está junto a Sistema es la advertencia de programa
  sin terminar: presiónala para leer qué significa. A su lado están el tamaño de todo y el idioma en uso
  (abajo se explican los dos). La columna de Sistema siempre termina en **Más**: al final de su lista
  están **Ayuda**, para la página en la que estabas, y **Cómo se muestran los botones**, donde puedes
  elegir otra barra superior. En un teléfono (la app o el sitio web) la barra sigue siendo una sola fila,
  pero cada parte conserva su color: el Menú se abre con cuatro botones grandes, Vida, Sistema, Jugar y
  Sociedad, colocados igual que las esquinas en una computadora, y cada página muestra el color de su parte
  en los bordes de la pantalla.

**Para hacer todo más grande o más pequeño**, presiona el botón que muestra un número como **100%**. Con
las cuatro esquinas está junto a la banda WIP, arriba a la derecha; con las dos filas está cerca del
extremo derecho de la barra; en un teléfono, o con Menú y ruta, está arriba a la derecha en la página
Menú. Presiona menos, más o uno de los tamaños: el cambio se ve al instante, en todas las páginas. La
misma opción está en Configuración > Básico > Tamaño de todo.

**Para cambiar el idioma**, presiona el botón que está justo a su izquierda, que muestra en corto el
idioma en uso (**EN** para inglés). Su lista da cada idioma con su propio nombre, y las palabras cambian
en cuanto eliges uno. La misma opción está en Configuración > Básico > Idioma (en el sitio web,
Configuración > App).

<!-- made_from 6fc4e5 The icon beside the clock (computers) -->
## El ícono junto al reloj (computadoras)

En una computadora, HumanityOS pone su ícono junto al reloj (Windows llama a ese lugar el área de
notificaciones). Haz clic en él para jugar Project Universe, el juego. Haz clic derecho para abrir Chat,
bloquear o desbloquear tu identidad, silenciar todo por 1 hora, por 8 horas o hasta que quites el
silencio, o salir. Un punto sobre él significa que hay avisos que todavía no has abierto. Si alguna vez
el juego se detiene de forma inesperada, el mismo menú te ofrece iniciarlo otra vez, iniciarlo con los
ajustes más sencillos, abrir el registro de cierres o reportar el cierre.

Tres opciones en Configuración > Notificaciones deciden cuánto de HumanityOS sigue funcionando:

- **Mostrar HumanityOS junto al reloj** (activada, a menos que la desactives) muestra el ícono.
- **Mantener HumanityOS en segundo plano** (desactivada, a menos que la actives): después de que cierras
  el juego, HumanityOS se queda junto al reloj, así que puede avisarte cuando llegan mensajes. Si está
  desactivada, al cerrar el juego se cierra HumanityOS.
- **Mantener la conexión con HumanityOS cerrado** (desactivada, a menos que la actives) mantiene en
  segundo plano la conexión con tus servidores, así que los mensajes directos y las menciones te siguen
  llegando como avisos. Usa un poco de memoria y casi nada de tiempo de procesador.

En Configuración > Cuenta, **Al iniciar sesión en esta computadora** elige qué se inicia con tu
computadora: Nada, HumanityOS en segundo plano (solo el ícono, sin ventana), o HumanityOS, abierto en la
Página inicial.

Algunos escritorios de Linux no muestran íconos junto al reloj, como GNOME sin su extensión AppIndicator.
Es una regla del propio escritorio: ahí HumanityOS no puede seguir funcionando en segundo plano, porque
nada mostraría que lo hace, así que termina junto con el juego.

La historia completa, línea por línea: [El ícono junto al reloj](/library#the-icon-beside-the-clock).

<!-- made_from dadabb If HumanityOS will not open after an update (computers) -->
## Si HumanityOS no se abre después de una actualización (computadoras)

HumanityOS se actualiza solo, y conserva la versión que tenías antes. Si la nueva no se abre, o se vuelve
a cerrar sola, puedes volver atrás:

- **Abre HumanityOS otra vez.** En Windows, si el archivo de la versión nueva falta o está dañado, te
  pregunta de inmediato si quieres volver atrás. En todos los sistemas te lo pregunta al tercer intento,
  cuando la versión nueva se cerró sola todas las veces.
- **Desde el ícono junto al reloj**: después de que se haya cerrado solo dos veces, haz clic derecho en el
  ícono y elige **Volver a la versión anterior**.

Siempre pregunta primero, y sus botones nombran las dos versiones. Cuando eliges volver atrás, primero hace
una copia de tus archivos, partidas guardadas y mensajes; **Configuración > Actualizaciones** muestra
después en qué carpeta. Lo que hiciste con la versión más nueva se queda en tu computadora, pero es posible
que la más antigua no pueda leerlo todo; para eso es la copia. La versión que dejaste al volver atrás no se
vuelve a instalar sola.

**Si no se abre nada en absoluto**, descarga la versión que tenías:

1. Si el ícono de HumanityOS está junto al reloj, haz clic derecho en él y elige **Salir de HumanityOS**.
2. Abre [la lista de versiones](https://github.com/Shaostoul/Humanity/releases) y busca la anterior a la
   versión que falló.
3. Presiona **Assets** (los archivos) debajo de ella y descarga el archivo para tu computadora:
   `HumanityOS-windows-x64.zip` en Windows.
4. Extráelo en una carpeta nueva. Lo que haces después depende de dónde guarda HumanityOS tus cosas:
   - **En tu propia carpeta de usuario**, como lo hace a menos que lo hayas cambiado: abre el programa que
     está en la carpeta nueva. Encuentra tu cuenta, tu configuración y tus partidas guardadas.
   - **Junto a la app**, si elegiste eso: no abras el programa que está en la carpeta nueva, porque se
     iniciaría sin tu cuenta. Elimina la carpeta `program` que está en tu carpeta anterior, si hay una:
     contiene la versión que falló. Luego copia todo lo que hay en la carpeta nueva, también las carpetas,
     a tu carpeta anterior, deja que tu computadora reemplace los archivos que ya están ahí, y abre el
     programa que está en la carpeta anterior.
5. Enseguida, ve a **Configuración > Actualizaciones** y, en **Cuando hay una versión nueva**, elige
   **Preguntarme primero**, para que la versión que falló no se descargue otra vez. Cuando salga una más
   nueva que esa, instálala, y vuelve a elegir **Instalar automáticamente** si quieres.

Después, cuéntanos por favor qué versión fue, en la página Errores, para que se pueda detener para todas las
demás personas.

---

<!-- made_from d48fe8 Good to know -->
## Conviene saber

- **Tus mensajes privados son privados de verdad.** El cifrado es poscuántico (hecho para seguir siendo
  seguro incluso frente a futuras computadoras cuánticas). El servidor guarda solo texto ilegible que no
  puede leer.
- **Si pierdes tu dispositivo,** tus 24 palabras te devuelven tu identidad: escríbelas y guárdalas en un
  lugar seguro. Si también las pierdes, pueden ayudarte las amistades que hayas elegido de antemano: en
  Configuración > Cuenta > Recuperación con personas de confianza (en el sitio web, /recovery) eliges a
  algunas amistades, y cada una guarda una parte cifrada de tu frase de recuperación que solo esa persona
  puede abrir. Para volver a armar la frase tienen que juntarse tantas como tú hayas elegido, y antes de
  ayudar te llaman o te ven, para comprobar que de verdad eres tú. Prepáralo mientras todavía tienes tu
  dispositivo.
- **En un teléfono con datos de prepago,** las imágenes que envías salen en tamaño de teléfono y sin sus
  datos ocultos (dónde se tomaron, la cámara, la hora), y con datos móviles las imágenes del chat esperan a
  que toques Cargar (Configuración > Privacidad, “Imágenes con datos móviles”). Un mensaje que escribes sin
  señal espera y sale cuando vuelve la conexión; una pequeña marca de verificación junto a la hora
  significa que el servidor lo tiene.
- **Los mensajes mientras la app de Android está cerrada** te llegan solo si activas “Mantener la conexión
  con HumanityOS cerrado” en Configuración > Notificaciones (desactivada de fábrica, porque al activarla
  Android muestra un aviso en la barra durante todo el tiempo que funciona). Un aviso dice de quién es un
  mensaje, nunca lo que dice, a menos que tú elijas eso.
- **Si te golpean en el juego mientras tienes una página abierta,** la app lo muestra durante 3 segundos:
  los bordes de la pantalla brillan y todos los contornos toman el color de la alerta (de fábrica, un pulso
  rojo). Elige otro estilo en Tema > Movimiento: Pulso amarillo, Destello blanco, **Fijo (sin
  movimiento)**, un color constante para quien no tolera bien los destellos, o Ninguno (solo sonido). Dos
  controles deslizantes ajustan la fuerza y la profundidad del brillo, y **Probar el pulso de ataque por 3 s**
  lo muestra. Si desactivas Animaciones activadas, todos los colores que se mueven se quedan quietos.
- **¿No entiendes algo o te da curiosidad una palabra?** La app trae un glosario y explicaciones en
  lenguaje sencillo. Nadie espera que ya sepas nada de esto.

<!-- made_from f8ca28 Next steps -->
## Próximos pasos

- Oriéntate: **[todas las páginas de HumanityOS](/library#every-page)**, para qué sirve cada una y dónde
  está. La ayuda propia de cada página está en el Menú, en Ayuda (con las cuatro esquinas, en **Más**, el
  último ícono de la columna que está debajo de Sistema).
- Lee la historia más completa en **[ONBOARDING.md](/library#onboarding)**.
- Mira lo que viene en **[la hoja de ruta](/library#roadmap)**.
- ¿Quieres operar esto para tu propia comunidad? **[Alojar por tu cuenta](/library#self-hosting)** toma
  menos de 10 minutos.
