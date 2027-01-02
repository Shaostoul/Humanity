<!-- made_from fa11ac top -->
# Primeros pasos con HumanityOS

Esta guía es para todo el mundo. No hacen falta conocimientos técnicos. Responde las seis preguntas
sencillas, quién, qué, cuándo, dónde, por qué y cómo, para que empieces con confianza.

*Comprobado con el código el 16 de diciembre de 2026: los ajustes y botones que nombra (Personas y Mi
código, en Chat; Recuperación con personas de confianza, en Configuración > Cuenta; Imágenes con datos
móviles, en Configuración > Privacidad; Mantener la conexión con HumanityOS cerrado, en Configuración >
Notificaciones) están donde dice.*

(Cómo orientarte y el ícono junto al reloj se comprobaron con el código el 16 de diciembre de 2026; las
páginas de Juego, el 31 de diciembre de 2026, y las cuatro esquinas otra vez el 31 de diciembre de 2026: la
página que abre cada esquina, los íconos en una columna que sale de ella por el costado, las pestañas de las
páginas que comparten un botón, el tamaño, el idioma y la campana junto a la insignia WIP, y **Más**, en
Sistema, con la ayuda de cada página y la elección de la barra superior (`data/gui/navigation.json`,
`src/gui/pages/menu/`,
`web/shared/shell.js`). Las palabras vienen de la lista de palabras de la propia app, `data/i18n/en.json`.
Se comprobaron otra vez el 26 de diciembre de 2026: las páginas de Juego, la guía junto a cada página,
Buscar un ajuste, Tamaño de todo, Modo de desarrollo y la elección de idioma en la Configuración del
sitio web; tu personaje y tu casa en el juego, y cómo funciona la dirección de una casa
(`src/gui/pages/showroom.rs`, `src/gui/pages/home_map.rs`, `crates/humanity-ship/src/home_cells.rs`); las
líneas de la parte de arriba de una sala, Pacífico o Combate, dar una cosa, la fila para el mundo
compartido y la casa de quien pasa tiempo sin entrar; los ajustes de imagen, las teclas y lo que se dice
de los destellos (`data/keybinds.toml`, `src/renderer/flash_guard.rs`). Y otra vez el 31 de diciembre
de 2026: los nombres Juego y Tu casa en el menú, el signo de interrogación que muestra todos los nombres, y
los primeros minutos en el mundo compartido de un servidor (`data/server/world_line.ron`,
`data/server/homes.ron`, `data/ship/floor_map.ron`, `data/quests/getting_started.ron`).)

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

<!-- made_from bd5793 How do you start? -->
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
4. **Saluda.** Únete a un canal y envía tu primer mensaje. Las líneas de la parte de arriba de
   cada sala dicen para qué es: presiónalas para plegarlas en una sola línea, y otra vez para abrirlas.
   #help es la sala para hacer preguntas. Prueba un mensaje directo: lleva cifrado de
   extremo a extremo, así que solo tú y la persona con la que hablas pueden leerlo.
5. **Explora a tu ritmo.** Llena tu perfil, sigue a algunas personas, abre la Biblioteca para leer sobre
   la misión, o entra en la simulación y siembra tu primer huerto. ¿Te encuentras con alguien en persona? En
   Chat, Personas tiene **Mi código**, un código QR que la cámara de su teléfono abre para pedir
   conectarse contigo.

Eso es todo. Ya estás dentro, y es tuyo.

---

<!-- made_from 064995 Finding your way around -->
## Cómo orientarte

Todo en HumanityOS está en uno de cuatro grupos:

- **Vida**: tu vida real. Tus cosas y tu dinero, los planos de tu casa, tus notas, tu calendario y lo que
  estás aprendiendo.
- **Sociedad**: tú y las demás personas. El chat, los grupos y las organizaciones, las reglas y las
  votaciones, y HumanityOS mismo.
- **Juego**: el juego. Su propia página muestra los mundos en los que puedes jugar y el botón que te lleva
  adentro. **Avatar** eres tú: tu personaje, lo que llevas puesto y cargas, tus habilidades y tus misiones.
  **Tu casa** es tu casa allí, con su almacenamiento, su huerto, su minería y sus vehículos. **Taller** es
  donde haces las cosas.
  **Colonia** es el lugar donde está tu casa.
- **Sistema**: cómo funciona la app en sí. Su configuración, los servidores que operas y las herramientas
  de desarrollo.

La barra de la parte de arriba de la ventana puede mostrarlos de tres maneras. Elige una en Tema > Menú y
esquinas, en **Barra superior**, o en **Cómo se muestran los botones**, al final del Menú (con las cuatro
esquinas no hay botón Menú: presiona **Más**, el
ícono que está encima del signo de interrogación, al final de la columna de debajo de Sistema, arriba a la
derecha, y lo encuentras al final de la lista que se abre):

- **Dos filas** (con la que empieza la app de escritorio en una computadora): todas las secciones a lo
  largo de la parte de arriba y, debajo, las páginas de la sección en la que estás. Necesita una pantalla ancha.
- **Menú y ruta** (la que muestra un teléfono): una sola fila con Atrás, Adelante, el botón Menú y dónde
  estás.
- **Cuatro esquinas** (con la que empieza el sitio web en una computadora): Vida arriba a la izquierda,
  Sistema arriba a la derecha, Juego abajo a la izquierda y Chat abajo a la derecha, cada una con su
  propio color. Junto a Vida están la fecha y la hora (presiónalas para abrir el Calendario en el día que
  muestran; si Configuración > Básico > Zona horaria está en UTC, el reloj escribe UTC después de la
  hora), y luego Atrás y Adelante. Tres esquinas abren una página propia: Vida abre tu Perfil, Sistema abre
  Configuración y Juego abre los mundos en los que puedes jugar. **Chat** abre el chat en un cuadro en la
  parte de abajo a la derecha de la página en la que estés, y lo vuelve a cerrar (Alt+C hace lo mismo); un
  puntito sobre él significa que hay una conversación sin leer. Las otras páginas de cada parte son íconos
  en una columna por el costado de la ventana, hacia abajo desde una esquina de arriba y hacia arriba desde
  una de abajo; las páginas sobre ti y las demás personas (Sociedad) están encima de Chat. Cada ícono tiene
  su nombre debajo (en una ventana pequeña los íconos están solos). Deja el puntero sobre uno para leer para
  qué sirve. Si prefieres solo los íconos, o solo los nombres, elígelo en **Cómo se muestran los botones**.
  Las páginas que van juntas comparten un ícono, y para pasar de una a otra hay pestañas inclinadas en la
  barra superior, después de Atrás y Adelante (en una ventana angosta son una fila debajo de la barra): para
  tus notas presiona Agenda y luego Notas; para tu billetera, Perfil y luego Billetera. En una ventana
  demasiado baja para que quepan todos los íconos de una parte, el último es **Más**, que muestra una lista
  de todas las páginas de esa parte; la de Sistema empieza con la **pantalla de inicio**, la primera pantalla
  de la app (en el sitio web, la página principal). Junto a Juego, una puerta te lleva directo al mundo, con
  el último personaje que usaste (en el sitio web abre la página Descargar).
  La **campana**, arriba a la derecha, está amarilla mientras haya avisos que no has abierto, y negra cuando
  no hay ninguno. El número de arriba cuenta los de las personas, y el de abajo, los del juego. Presiónala
  para leerlos en el chat. Un mensaje corto, como “Tema guardado”, sale a la izquierda de la campana y se va
  solo. Los botones se iluminan con un contorno cuando tienen el puntero encima, y la tecla Tab va de cada
  esquina a lo largo de su columna. La pequeña banda amarilla **WIP** que está junto a Sistema es la
  advertencia de programa sin terminar: presiónala para leer qué significa. A su lado están el tamaño de
  todo y el idioma en uso (abajo se explican los dos). La columna de Sistema siempre termina en **Más** y un
  **signo de interrogación**. Al final de la lista de Más están **Ayuda**, para la página en la que estabas,
  y **Cómo se muestran los botones**, donde puedes elegir otra barra superior. El signo de interrogación
  muestra a la vez el nombre de todos los botones de la pantalla; presiona en cualquier parte y los nombres
  se van. La tecla **?** hace lo mismo. En un teléfono (la app o el sitio web) la barra sigue siendo una sola
  fila, pero cada parte conserva su color: el Menú se abre con cuatro botones grandes, Vida, Sistema, Juego y
  Sociedad, colocados igual que las esquinas en una computadora, y cada página muestra el color de su parte
  en los bordes de la pantalla.

**Para hacer todo más grande o más pequeño**, presiona el botón que muestra un número como **100%**. Con
las cuatro esquinas está junto a la banda WIP, arriba a la derecha; con las dos filas está cerca del
extremo derecho de la barra; en un teléfono, o con Menú y ruta, está arriba a la derecha en la página
Menú. Presiona menos, más o uno de los tamaños: el cambio se ve al instante, en todas las páginas. La
misma opción está en Configuración > Básico > Tamaño de todo.

**Para cambiar el idioma**, presiona el botón que está justo a su izquierda, que muestra en corto el
idioma en uso (**EN** para inglés). Su lista da cada idioma con su propio nombre, y las palabras cambian
en cuanto eliges uno. La misma opción está en Configuración > Básico > Idioma.

**Cada página se explica sola.** En una computadora, la guía de una página está a su lado, a la derecha.
**Plegar** la guarda, y la pestaña **Guía**, en el borde derecho de la página, la trae de vuelta; cada
página recuerda lo que elegiste. En una ventana pequeña, y en Chat, Mapas, Hoja de ruta, Estudio y Ver,
empieza plegada. En un teléfono está en el Menú, en Ayuda.

**Para encontrar un ajuste**, abre Configuración y escribe en **Buscar un ajuste** una palabra que lo
describa, como *tamaño*, *sonido* o *mouse*. Presiona el que quieras y la página va hasta él. Si todo se
ve demasiado pequeño, el ajuste es **Tamaño de todo**: agranda a la vez las palabras, los botones y los
menús. (En la app de escritorio, Ctrl con + o - hace lo mismo en cualquier página.)

**Para tener menús más cortos** en la app de escritorio, desactiva **Modo de desarrollo** en Configuración >
Básico. Las páginas para quienes construyen HumanityOS, como Desarrollo y Pruebas, salen de los menús.
Errores se queda, para que siempre puedas reportar un problema.

<!-- made_from eb519b Your character and your home in the game -->
## Tu personaje y tu casa en el juego

El juego en sí funciona en la app de escritorio, en una computadora. Hay dos cosas que puedes elegir antes
que nada.

**Cómo te ves.** Presiona **Avatar** (con las cuatro esquinas es el ícono que está encima de **Juego**,
abajo a la izquierda), presiona **Nuevo personaje o apariencia** y luego **Editar apariencia**. En tu casa,
el espejo que está sobre el lavabo abre la misma página: párate en esa habitación y presiona E. Tu personaje
está en el centro; arrastra para girarlo y usa la rueda para acercarte. Cada esquina de la ventana abre un
panel a su lado, y **Deshacer**, abajo, revierte tu último cambio:

- **Cara** empieza con personas inventadas de todo el mundo (**Partir de otra persona**). Haz clic en una
  para partir de ella, o en hasta cuatro para mezclarlas como en una familia. Puedes tomar solo su cara, su
  piel, su cabello o su cuerpo. Debajo están el color de tus ojos y controles deslizantes para cada parte de
  la cara.
- **Cuerpo**: un cuerpo femenino o masculino, tu estatura y complexión, el color de tu piel y la edad que
  aparenta (**Edad de la piel**), y controles deslizantes desde el cuello hasta los pies, hasta cada músculo.
- **Cabello**: el peinado y su color, las cejas y las pestañas.
- **Ropa**: lo que llevas puesto, prenda por prenda o como un conjunto completo, y placas de armadura para
  el traje espacial delgado que todo el mundo lleva debajo de la ropa. Cambian cómo te ves, no cuánta
  protección tienes. El ropero de tu casa abre el mismo panel: párate cerca y presiona E. En **Conjuntos
  completos**, **Traje hermético** te pone el casco, los guantes y las botas del traje con una sola presión,
  y te quita la prenda de arriba y el pantalón.

**Cuál casa es la tuya.** La página Tu casa empieza con un mapa de las casas de la nave. Las libres son de
color pálido, las ocupadas de color ámbar, y la tuya es rosa. Haz clic en una libre, o encuéntrala sin el
mapa en **Buscar una casa**, por su número, por su calle y su número de casa, o en la lista. Luego presiona
**Vivir aquí**. Todo lo
que hay en tu casa se muda contigo.

- En un mundo propio puedes hacerlo de inmediato. En un servidor, entrar no te da una casa: llegas de
  visita y la eliges tú, en la página Tu casa o en el mapa de la plaza del primer pueblo. Ahí, mira una casa
  libre y mantén presionada durante tres segundos la tecla que se muestra. Después puedes mudarte una vez
  por minuto.
- La persona titular de un servidor abre primero las casas. Hasta entonces todo el mundo está ahí de visita,
  a menos que el titular le reserve una casa a alguien.
- Cada casa tiene un número en el anillo donde está, y la 1 es la más cercana al primer ayuntamiento.
  Escribe un número y el mapa muestra esa casa. Si está ocupada, la página ofrece el número libre más
  cercano. Algunos números están reservados para un premio, y el mapa lo dice.
- Mientras la nave todavía se esté construyendo, las casas de un servidor pueden reiniciarse más adelante, y
  la página lo dice encima de **Vivir aquí**. Entonces eliges una nueva; lo que construiste ahí y lo que
  llevas se guardan para ti.
- Cuando todas las casas de un servidor están ocupadas, la página te ofrece una cama en el dormitorio
  común, si la nave tiene una libre, o un lugar en la lista para la próxima nave.
- El mismo mapa está en el sitio web, en [su página Tu casa](https://united-humanity.us/your-home). Para
  usarlo no necesitas ninguna app, solo la llave que Chat crea en tu navegador.
- El mapa nunca dice quién vive en una casa.
- **Quién puede entrar** está en **Hogar**, en la página Tu casa: **Nadie**, como empiezan todas las casas,
  **Amistades** o **Cualquiera**. Las visitas miran; no se llevan, no mueven ni construyen nada. Ven tus
  habitaciones reales, también cuando no estás, porque el servidor guarda una copia para ellas, sin tu nombre
  y sin las habitaciones que dejas cerradas. Mientras solo algunas personas puedan entrar, esa copia está
  cifrada y el servidor no puede leerla. Se elimina cuando cierras tu casa.
- **Muestra tu casa**, debajo del mapa, pone una copia de tu casa donde otras personas pueden recorrerla.
  La página Paso a paso explica cómo: “Muéstrales tu casa a otras personas”.

### Tus primeros minutos en un mundo compartido

Cada servidor tiene un mundo que comparte toda su gente: una sola nave enorme, con calles, parques y plazas.
Para entrar, presiona **Juego** en el menú y presiona **Jugar** en la tarjeta del servidor, o **Continuar**
si está en grande arriba.

- **Puede que primero tengan que verificarte.** Nuestro propio servidor, y cualquiera nuevo, deja entrar solo
  a personas que tienen su insignia de **verificación**. Hasta que la tengas, el juego dice a quién
  escribirle: saluda en cualquier sala del chat y cuenta dónde nos encontraste. Todo el mundo puede leer lo
  que escribas ahí. Mientras tanto, puedes jugar en tu propio mundo, y el chat está abierto para ti.
- **Subir a bordo.** Ves el nombre de la nave sobre una imagen sencilla mientras se levanta el pueblo a tu
  alrededor, durante unos 18 segundos como máximo.
- **Llegas de visita**, a la plaza del primer pueblo, junto a un mapa luminoso de toda la nave puesto en el
  suelo. Cada casa es una lucecita en él. Cuando ya tienes una casa ahí, llegas a esa casa.
- **Tu primera misión es Una vuelta por la nave.** Una línea en el suelo te lleva de un lado a otro: mira
  cómo te ves, saluda en el chat, come una comida gratis en el patio de comidas del centro comercial, al lado
  de la plaza, encuentra el ayuntamiento, súbete al tranvía. Las misiones que se hacen en casa esperan hasta
  que tengas una.
- **Tu nombre.** Solo tus amistades lo ven encima de tu cabeza, hasta que elijas otra cosa en
  Configuración > Seguridad, en la fila **Tu nombre en el mundo**. Para el resto de la gente eres “Alguien”.
- **¿Alguien te molesta?** Ponte frente a esa persona y presiona E. La tarjeta que se abre tiene
  **Bloquear** y **Reportar**, y los dos funcionan también con una persona cuyo nombre no puedes ver.

### Cómo encontrar una casa por su dirección

Una dirección como **3 Calle 16** es un número de casa y una calle.

- **Las calles** van alrededor del anillo de la nave y se numeran desde su frente de vidrio: la Calle 1 es
  la primera detrás del vidrio. La **Calle Principal** las cruza todas.
- **Los números de las casas** empiezan en la Calle Principal y suben a medida que te alejas de ella, hacia
  cualquiera de los dos lados. De un lado de la Calle Principal son 1, 2, 5, 6, 9, 10 y así sucesivamente;
  del otro, 3, 4, 7, 8, 11, 12 y así sucesivamente.
- **Los pares y los impares** están frente a frente, con la calle en medio: los números pares, del lado más
  cercano al frente de vidrio, y los impares, del otro lado. Falta un número donde hay un parque o un lugar
  público.

Entonces, para encontrar a pie el 3 de la Calle 16, camina por la Calle Principal hasta llegar a la
Calle 16. El nombre de la calle en la que estás aparece abajo a la izquierda de tu pantalla. El número 3 es la
primera casa de un lado de la Calle Principal, enfrente del número 4; los números 1 y 2 están del otro lado
de la Calle Principal. Un letrero pequeño junto a la entrada de cada casa muestra en grande su número en
el anillo y, debajo, su dirección. Lo más fácil es dejar que la app te guíe: en la página Mapas, escribe
“3 Calle 16” en **Buscar a bordo**, elígela y presiona **Guiarme**.

**Las líneas de colores de las aceras** llevan a cinco lugares sin usar el mapa: una enredadera verde, al
parque más cercano; flechas turquesa, al ayuntamiento; rieles rosas, al tranvía; relámpagos anaranjados, a
los reactores; y casitas rojas, a tu propia casa. Solo tú ves la línea que lleva a tu casa. Están en las
calles que rodean el centro de cada pueblo, y dondequiera que un camino sale de ahí, y brillan cuando
oscurece. Si **Marcas en superficies**, en Configuración > Gráficos, está en Desactivadas, no hay líneas.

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

<!-- made_from e615b8 If the game runs slowly, or you want a better picture (computers) -->
## Si el juego va lento, o quieres una imagen mejor (computadoras)

Todo lo que tiene que ver con la imagen está en **Configuración > Gráficos**. La línea que está debajo de
cada control dice qué verás distinto y cuánto le cuesta a esta computadora: entra primero al mundo una vez,
para que se pueda medir.

**Para que el juego vaya más rápido**, cambia una cosa a la vez, empezando por el comienzo de esta lista:

1. **Escala de renderizado**, en **Imagen**. Calidad, Equilibrado y Rendimiento dibujan el mundo más pequeño
   que tu ventana y lo agrandan hasta su tamaño, lo que le quita un poco de nitidez; los menús y el texto se
   quedan nítidos. Solo aparece mientras **Suavizado de bordes** está en Temporal, como está a menos que lo
   hayas cambiado.
2. **Sombras de luces interiores**, **Sombra cercana**, **Relieve de superficies**, **Reflejos en
   superficies**, **Marcas en superficies**, **Superficie del agua** y **Luz en el aire**, en **Luz y
   cielo**: elige el nivel simplificado o bajo, o desactívalos. **Hojas y hierba a la luz** y **Exterior de
   la nave**, en la misma parte, también tienen un nivel simplificado.
3. **Efectos** (el nivel más ligero, si el juego se pone lento cerca de humo, lluvia o fuego) y **Gente
   en la plaza** (menos personas en la plaza), en la misma parte.
4. En un planeta: **Calidad de las nubes**, en la misma parte (Baja es una capa de nubes plana y pintada;
   de Media en adelante, las nubes tienen volumen y puedes volar hasta ellas), y en **Distancias de detalle por tipo de
   objeto**, hasta qué distancia se dibujan los árboles como modelos 3D, y cuántos a la vez.

Si el juego se cierra solo una y otra vez, haz clic derecho en su ícono junto al reloj y elige **Iniciar con
los ajustes más sencillos**: eso vale solo para ese inicio del juego, y tus propios ajustes se conservan.

**Para la mejor imagen**, presiona uno de los **Preajustes** de la parte de arriba. **Todo en su mejor
nivel** se queda elegido: cada ajuste está en el nivel más alto que esta computadora aguanta, también cuando
una actualización trae uno más alto. Lo que cambias por tu cuenta se queda como lo pusiste, y aparece en la
lista debajo de los botones. Presiónalo otra vez y vuelven tus propios ajustes.

**En Imagen** también eliges qué tan clara es la imagen, si tus ojos tardan un momento en acostumbrarse a la
luz, el **Aspecto del color** (Cálido, Frío, Suave, Vivo o Foto antigua) y la **Pantalla HDR**, para una
pantalla que tenga HDR activado en la configuración de pantalla de Windows; la línea de debajo dice por qué,
cuando no está en uso. **Profundidad de campo** y **Desenfoque de movimiento** están desactivados hasta que
los actives; el desenfoque de movimiento puede marear a algunas personas. En **Luz y cielo**, **El techo de
la nave de día** deja elegir cómo se ve el vidrio que está sobre las calles de la nave: transparente, un cielo
azul pálido o vidrio lechoso. En **Distancias de detalle por tipo de objeto**, **Plantas que brillan** dice
con qué fuerza brillan, cuando oscurece, la hierba que está junto a las calles de la nave y las hojas y las
flores que están cerca de los centros de los pueblos.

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

<!-- made_from 99968c Good to know -->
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
- **Una pelea puede hacerte daño solo donde se eligió Combate.** La primera fila de Configuración > Juego es
  **Pacífico o Combate**, y empiezas en Pacífico: quien recibe demasiados golpes descansa medio minuto, y
  nadie sale herido ni muere. (El hambre, el frío, las caídas y los animales salvajes sí pueden hacerte
  daño, como dicen sus propias filas.) En un servidor, su titular elige para todo el mundo. El engranaje
  de la tarjeta del servidor, en la página **Juego**, dice cuál es antes de que entres, y en un mundo
  Combate la palabra COMBATE se queda en la pantalla. Ahí también pueden hacerte daño otras personas, pero
  nunca en una casa.
- **Nadie puede quitarte tus cosas.** Tú puedes darlas: mantén presionada la T para dejar en el piso lo que
  tienes en la mano, y presiona E para recoger lo que haya ahí, o presiona E frente a una persona para
  ofrecerle algo. La guía paso a paso “Dale una cosa a alguien en el juego” lo explica todo.
- **El mundo compartido puede estar lleno.** Entonces esperas en una fila: la pantalla dice tu lugar y más o
  menos cuánto falta, mientras tanto juegas en tu propio mundo, y cuando es tu turno presionas **Entrar**. El
  chat nunca tiene fila.
- **Si tienes una casa en un servidor y pasas más de un mes sin entrar,** puede pasar a otra persona, pero
  solo cuando todas las casas de ahí están ocupadas. Lo que construiste se guarda para ti, y lo recuperas con
  tu siguiente casa. Iniciar sesión en ese servidor, también en el chat, cuenta como haber entrado. El plazo
  lo elige la persona titular del servidor.
- **Si te golpean en el juego mientras tienes una página abierta,** la app lo muestra durante 3 segundos:
  los bordes de la pantalla brillan y todos los contornos toman el color de la alerta (de fábrica, un pulso
  rojo). Elige otro estilo en Tema > Movimiento: Pulso amarillo, Destello blanco, **Fijo (sin
  movimiento)**, un color constante para quien no tolera bien los destellos, o Ninguno (solo sonido). Dos
  controles deslizantes ajustan la fuerza y la profundidad del brillo, y **Probar el pulso de ataque por 3 s**
  lo muestra. Si desactivas Animaciones activadas, todos los colores que se mueven se quedan quietos.
- **Las teclas del juego:** mantén presionada **F1** para ver las teclas que funcionan donde estás. Hay tres
  que se pasan por alto fácilmente: **L** enciende una luz que lleves (una linterna pequeña si no tienes
  otra), **F12** guarda una foto de la pantalla, también en cualquier página, y **P** abre una cámara para
  fotografiar el mundo. Tus fotos van a una carpeta HumanityOS dentro de tu carpeta Imágenes. Cambia
  cualquier tecla en Configuración > Controles.
- **Si te molestan las imágenes que se mueven o parpadean,** activa **Reducir movimiento** en Configuración >
  Básico: tu vista se mantiene firme mientras caminas, el aire caliente y las explosiones ya no deforman la
  imagen, y los relámpagos son un brillo lento. **Suavizar los destellos**, en el mismo lugar de la app de
  escritorio, hace que los destellos fuertes aparezcan despacio, como el estallido de luz cuando despiertas
  después de morir; Reducir movimiento también lo hace. Estén activados o no, los efectos propios del juego nunca
  parpadean más de tres veces por segundo, y una película que parpadea rápido se oscurece por un momento; en
  el sitio web, antes pueden pasar hasta tres destellos. Las rayas y los patrones de una película también
  pueden causar convulsiones, y la app no los detiene.
- **¿No entiendes algo o te da curiosidad una palabra?** La app trae un glosario y explicaciones en
  lenguaje sencillo. Nadie espera que ya sepas nada de esto.

<!-- made_from 7ec3ff Next steps -->
## Próximos pasos

- Oriéntate: **[todas las páginas de HumanityOS](/library#every-page)**, para qué sirve cada una y dónde
  está. La guía propia de cada página está a su lado en una computadora, y en el Menú, en Ayuda (con las
  cuatro esquinas, en **Más**, el ícono que está encima del signo de interrogación en la columna debajo de
  Sistema).
- Lee la historia más completa en **[ONBOARDING.md](/library#onboarding)**.
- Mira lo que viene en **[la hoja de ruta](/library#roadmap)**. La página Hoja de ruta (`/roadmap` en el
  sitio web) la muestra como un camino por el espacio, con un mundo para cada cosa: presiona un mundo para
  leer qué es, o presiona **Como lista** para verla en palabras sencillas.
- ¿Quieres operar esto para tu propia comunidad? **[Alojar por tu cuenta](/library#self-hosting)** toma
  menos de 10 minutos.
