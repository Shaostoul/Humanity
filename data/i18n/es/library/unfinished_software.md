<!-- made_from 385f45 top -->
# Programa sin terminar: qué significa y por qué está ahí la advertencia

Al pie de cada página, en la app de escritorio y en el sitio web, hay una delgada línea ámbar:

> Programa sin terminar: puede equivocarse, fallar o perder tu trabajo. No dependas de él para
> salud, seguridad, comida o agua. Se entrega tal cual, sin garantía.

Con las cuatro esquinas como menú superior (el sitio web empieza con ellas en una computadora),
la línea es una
pequeña marca amarilla con las letras WIP (“trabajo en curso”, por sus siglas en inglés) arriba
a la derecha, junto a la esquina Sistema. Deja el puntero encima para leer la misma línea, o
presiónala para abrir la línea con un botón que lleva a esta página. En la app de
escritorio, la pantalla de inicio sigue mostrando la línea completa cada vez que abres HumanityOS.

*Comprobado con la app el 2026-12-16: las palabras de la línea, la marca WIP y las tres opciones
para silenciarla (`wip` en `data/i18n/en.json`), y los 30 días predeterminados para los mensajes
que esperan (`dm_mailbox_ttl_days` en la configuración de servidor del retransmisor). Otra vez
el 2026-12-26: dónde están la marca WIP, la página Errores y la página Hoja de ruta.*

Esta página dice qué significa esa línea para ti: qué quiere decir aquí “sin terminar”, qué
puede salir mal, qué sigue siendo tuyo de todos modos, qué no se promete, por qué está ahí la
línea, cómo silenciarla por un tiempo, cómo contarnos de un problema y dónde ver lo que viene
después.

<!-- made_from 067a90 What "unfinished" means here -->
## Qué quiere decir aquí “sin terminar”

A HumanityOS lo construyen a la vista de todo el mundo, todos los días, una persona y los
ayudantes de IA con los que trabaja. Cambia muchas veces por semana. Así es como mejora rápido,
y también es la razón de que no esté terminado. Cada versión es un paso en el camino hacia la
versión 1.0, y cada una está sin terminar a su manera.

- **Puede equivocarse.** Un número del juego, un paso de una guía, un dato de la Biblioteca:
  cualquiera de ellos puede ser un error que nadie ha notado todavía. Los errores se encuentran
  y se corrigen en público, y algunos son graves. En octubre de 2026 una revisión encontró que
  algunas recetas del juego enseñaban a manejar alimentos de forma peligrosa, como hacer
  conservas de alimentos poco ácidos en una olla de agua hirviendo, que no puede matar las
  esporas que causan el botulismo. En otra comprobación se encontró que 48 de 60 fichas
  investigadas de plantas y hongos estaban mal, casi todas sobre cuáles son venenosos y cuáles
  se les parecen.
- **Puede fallar.** Una página puede dejar de funcionar después de una actualización, o una
  función puede desaparecer mientras se vuelve a construir.
- **Puede hacerte perder lo que hiciste.** Mira la sección siguiente.

<!-- made_from 31a41c What can go wrong -->
## Qué puede salir mal

- **Es posible que tus partidas guardadas y tu configuración no pasen a una versión nueva.**
  Hasta la versión 1.0, el proyecto cambia por completo la forma en que guarda las cosas (sus
  formatos de archivo), en lugar de mantener en uso todas las formas anteriores, así que una
  versión más nueva puede no abrir lo que guardó una más vieja: partidas, configuración, notas.
  Guarda tu propia copia de todo lo que no puedas permitirte perder.
- **El mundo de un servidor se puede reiniciar.** Los mundos compartidos en los que la gente
  juega en conjunto se guardan en servidores, y mientras el juego se construye, el mundo de un
  servidor se puede borrar y empezar otra vez desde el principio.
- **Un servidor puede desaparecer.** Un servidor es una computadora que alguien opera, y
  cualquiera puede operar una. Puede cerrar, perder lo que tenía o cambiar sus reglas. Lo que
  estaba solo ahí se va con él: los mensajes de sus salas, los archivos que pusiste en él, tu
  progreso en su mundo y cualquier mensaje privado que todavía te esté esperando ahí. (Incluso
  mientras un servidor sigue funcionando, guarda un mensaje en espera por un tiempo limitado, 30
  días a menos que fije otro plazo; el que tu dispositivo no haya recogido para entonces se
  pierde.)
- **Un teléfono perdido se lleva sus propias copias.** Tu frase de recuperación, en otro
  dispositivo, trae de vuelta tu cuenta y los mensajes directos que un servidor todavía guarda
  (los de los últimos 30 días, a menos que fije otro plazo). Los mensajes directos más antiguos estaban
  guardados solo en el dispositivo perdido, así que no vuelven. Eliminar los datos de la app
  elimina con ellos la llave de tu cuenta: eso pasa al desinstalar la app del teléfono, y
  también al borrar los datos del navegador en el caso del sitio web. Nada de la app pasa por sí
  solo a un teléfono nuevo. Solo tus 24 palabras traen de vuelta la cuenta.
- **Algo puede funcionar hoy y mañana no.** Si dependes de una función, compruébala después de cada
  actualización.

<!-- made_from ab75b0 What stays yours all the same -->
## Qué sigue siendo tuyo de todos modos

Algunas cosas están hechas así desde el principio, y una versión sin terminar no las cambia:

- **Tu cuenta es tuya, en tu propio dispositivo.** No hay registro ni contraseña guardada en
  ningún servidor. Tu cuenta es una llave que vive en tu propio dispositivo, y tu frase de
  recuperación de 24 palabras puede volver a crearla en cualquier otro. Si un servidor
  desaparece, tu cuenta no: puedes usar la misma llave en otro servidor. Escribe las 24 palabras
  en papel y guárdalas donde solo tú puedas encontrarlas, porque nadie, tampoco quienes
  construyen HumanityOS, puede restablecerlas por ti. (Aquí también hay errores: el 1 de
  diciembre de 2026 una falla en las pruebas del propio proyecto vació la cuenta en la
  configuración de escritorio de una persona que lo desarrolla. Desde entonces la app de
  escritorio guarda tu cuenta en un archivo aparte, `identity.json`, en el que nunca escribe
  cuando guarda la configuración de forma normal; todo lo que lo vacía o lo reemplaza con otra
  cuenta conserva primero la anterior a su lado, y si la app se abre sin tu cuenta mientras hay
  ahí una copia conservada, su primera pantalla te ofrece restaurarla. Tu frase de recuperación
  sigue siendo la copia que siempre funciona.)
- **Tus mensajes directos están cifrados.** Un mensaje privado para una persona se cifra en tu
  dispositivo antes de salir de él, así que los servidores que lo llevan no pueden leerlo, y el
  servidor no guarda quién lo envió. Solo puede abrirlo la persona a la que le escribiste. (Para
  quien quiera los nombres: el cifrado usa Kyber768, también llamado ML-KEM-768, y luego BLAKE3
  y AES-256-GCM, y el mensaje va firmado dentro del cifrado con tu llave Dilithium3, también
  llamada ML-DSA-65. La [tabla de
  criptografía](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/cryptography.md)
  del proyecto enumera todos los métodos que usa.)
- **Los mensajes en las salas no están cifrados.** Lo que dices en las salas de un servidor lo
  pueden leer ese servidor y todas las personas de la sala. Di ahí solo lo que dirías en un
  lugar público.

Esto describe cómo está hecho HumanityOS. No son promesas: un programa sin terminar puede tener
errores aquí también, y esa es una de las razones por las que cada línea de su código es
pública, para que cualquiera la compruebe.

<!-- made_from 30345b What is not promised -->
## Qué no se promete

### Tal como está, sin garantía

Una garantía es una promesa de quien hizo algo de que eso funciona y sirve para su uso, con una
forma de corregirlo si no es así. HumanityOS no hace esa promesa. Se da gratis, a todo el mundo,
y lo tomas tal como está. Si resulta que está mal o no funciona, nadie ha prometido
arreglártelo, aunque sí queremos que nos lo cuentes, y normalmente lo arreglamos.

Esto es lo que ya dice la licencia del proyecto. El código de HumanityOS está bajo la GNU Affero
General Public License, versión 3 o cualquier versión posterior, cuya sección 15 dice:

> THERE IS NO WARRANTY FOR THE PROGRAM, TO THE EXTENT PERMITTED BY
> APPLICABLE LAW.  EXCEPT WHEN OTHERWISE STATED IN WRITING THE COPYRIGHT
> HOLDERS AND/OR OTHER PARTIES PROVIDE THE PROGRAM "AS IS" WITHOUT WARRANTY
> OF ANY KIND, EITHER EXPRESSED OR IMPLIED, INCLUDING, BUT NOT LIMITED TO,
> THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
> PURPOSE.  THE ENTIRE RISK AS TO THE QUALITY AND PERFORMANCE OF THE PROGRAM
> IS WITH YOU.  SHOULD THE PROGRAM PROVE DEFECTIVE, YOU ASSUME THE COST OF
> ALL NECESSARY SERVICING, REPAIR OR CORRECTION.

(En español: el programa no tiene ninguna garantía, en la medida en que lo permita la ley
aplicable. Salvo que se indique otra cosa por escrito, los titulares de los derechos de autor y
las demás partes entregan el programa “tal como está”, sin garantía de ningún tipo, ni expresa
ni implícita, incluidas, entre otras, las garantías implícitas de comerciabilidad y de idoneidad
para un propósito particular. Todo el riesgo en cuanto a la calidad y el rendimiento del
programa es tuyo. Si el programa resulta defectuoso, asumes el costo de todo el servicio, la
reparación o la corrección que haga falta.)

Su sección 16 limita aquello de lo que se puede hacer responsables a quienes lo hacen, “UNLESS
REQUIRED BY APPLICABLE LAW OR AGREED TO IN WRITING” (a menos que lo exija la ley aplicable o se
acuerde por escrito). La Biblioteca y la documentación (CC BY-SA 4.0) y los datos del juego (CC0
1.0) se entregan tal como están, con las palabras de sus propias licencias. La licencia completa
es el archivo [LICENSE](https://github.com/Shaostoul/Humanity/blob/main/LICENSE) del proyecto, y
[LICENSING.md](https://github.com/Shaostoul/Humanity/blob/main/LICENSING.md) dice qué licencia
cubre cada cosa.

En la medida en que la ley lo permite, quienes hacen HumanityOS no son responsables de las
pérdidas ni de los daños que resulten de usarlo. Eso tiene un límite, y está bien que lo tenga:
en algunos lugares la ley no deja que nadie escape de su responsabilidad por una muerte o una
lesión causada por descuido, y nada en esta página intenta hacerlo.

### Para qué no debes depender de él

Usa lo que aprendas aquí como punto de partida, y compruébalo con alguien que sepa antes de
ponerlo en práctica. Nunca dependas solo de HumanityOS para:

- **Tu salud:** medicina, primeros auxilios, síntomas, lo que necesita un cuerpo.
- **Los alimentos:** si algo se puede comer, cómo conservarlo, las plantas y los hongos silvestres.
- **El agua:** si el agua se puede beber, y cómo hacer que se pueda.
- **Tu seguridad:** fuego, electricidad, gas, calefacción, trabajos de construcción, cualquier
  cosa que pueda lastimarte a ti o a otra persona si sale mal.
- **El dinero**, y **tu única copia** de cualquier cosa que importe.

**En una emergencia, llama al número de emergencias de tu zona.** Esta app no es un servicio de
emergencias y no puede llamar a uno por ti.

<!-- made_from cf0d01 Why the warning is there -->
## Por qué está ahí la advertencia

Porque es verdad, y debes saberlo antes de apoyarte en cualquier cosa de aquí. La advertencia no
es un truco para esquivar la culpa. Está ahí para que sepas, antes de apoyarte en algo, cuánto
peso puede aguantar. La licencia ya dice que el software se entrega tal como está; la línea
ámbar se asegura de que nadie tenga que leer una licencia para enterarse.

Dice qué es el software y para qué no hay que depender de él, y no dice “no se nos puede hacer
responsables de nada”, porque en algunos lugares eso no sería verdad. La investigación que hay
detrás de sus palabras, con cada ley y cada licencia que leyó y la fecha en que las leyó, está
en el documento del proyecto [Una advertencia de programa sin
terminar](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/findings/2026-10-30-wip-warning-and-liability.md).
**No es asesoría legal**, y dice que un abogado debe leer la advertencia antes de la versión
1.0.

<!-- made_from de587d Muting it for a while -->
## Silenciarla por un tiempo

Cuando ya leíste la línea, puede que no la quieras en todas las páginas. Puedes silenciarla:

- **Dónde:** presiona **Silenciar**, junto a “Qué significa esto” en la propia línea, o ve a
  **Configuración > Notificaciones > En silencio**, en la app de escritorio o en el sitio web.
- **Por cuánto tiempo:** por esta sesión (hasta que cierres HumanityOS; en el sitio web, hasta
  que cierres la pestaña), por un día o por una semana.

Qué hace silenciarla: la línea se oculta en todas las páginas durante ese tiempo, y el espacio
que ocupaba al pie de la pantalla se le devuelve a la página.

Qué no hace silenciarla:

- **No cambia nada más.** Todo lo que dice la línea sigue siendo verdad mientras está oculta.
- **No dura más allá de una versión nueva.** Cada versión está sin terminar a su manera, así que
  la primera vez que abres una versión nueva la línea está de vuelta.
- **No la oculta en todas partes.** La pantalla de inicio de la app de escritorio (en el sitio
  web, la portada) y esta página siempre la muestran, esté silenciada o no. La pantalla de
  inicio es lo primero que ves cada vez que abres HumanityOS, y dejarla ahí mantiene las cosas
  honestas.
- **No oculta la marca WIP.** Si elegiste las cuatro esquinas como menú superior, la marca
  amarilla WIP de arriba a la derecha se queda: no ocupa nada del espacio de la página, así que
  no hay nada que devolver.
- **No se comparte.** El silencio se guarda solo en este dispositivo: en la configuración propia
  de la app de escritorio, o en este navegador. Nunca se envía a un servidor.

Para traerla de vuelta antes, presiona **Silenciada** en la línea donde todavía aparece (la
pantalla de inicio, la portada o esta página) y elige **Volver a mostrarla**, o presiona
**Volver a mostrarla** en **Configuración > Notificaciones > En silencio**.

<!-- made_from a16287 When it goes away -->
## Cuándo desaparece

En la versión 1.0. La línea aparece en todas las versiones anteriores a esa, y la app lo decide
por su propio número de versión, así que un ajuste que alguien olvidó no puede dejarla activada
ni desactivarla para siempre. La versión que estás usando aparece al final de la línea.

La versión 1.0 no querrá decir perfecta. Lo que promete, y lo que todavía no, se dirá con
claridad cuando llegue.

<!-- made_from 61ad7b How to tell us about a problem -->
## Cómo contarnos de un problema

La página **Errores** envía un reporte al servidor que usas. Está en Desarrollo o, con las
cuatro esquinas (el sitio web empieza con ellas), tiene un ícono propio en la columna que
está debajo de Sistema, arriba a la derecha. Los
reportes enviados en united-humanity.us les llegan a las personas que construyen HumanityOS. Di
qué hiciste, qué esperabas y qué pasó en vez de eso. Un dato equivocado sobre alimentos, agua,
salud o seguridad es el reporte más útil de todos.

<!-- made_from bc083d What comes next, and the road to 1.0 -->
## Qué viene después, y el camino hacia la 1.0

- **La hoja de ruta** dice qué está construido, qué se está construyendo ahora y qué falta
  todavía antes de la 1.0: la página Hoja de ruta en la app de escritorio (en la fila Humanidad,
  o un ícono encima de Sociedad) y [united-humanity.us/roadmap](https://united-humanity.us/roadmap)
  en el sitio web. Las dos muestran un camino con un mundo para cada cosa: presiona uno para leer
  sobre él, o presiona **Como lista** para ver palabras sencillas y las actualizaciones más nuevas.
  La misma [Hoja de ruta](/library#roadmap) está en la Biblioteca.
- **Todo es público.** El código, los planes y cada cambio están en
  [GitHub](https://github.com/Shaostoul/Humanity), y la copia propia del proyecto está en
  git.united-humanity.us.
- **Lo que falta está escrito.** Los puntos en los que el software todavía no cumple sus propias
  promesas están en [Dónde se queda corto el software](/library#conformance-gaps), y las cosas
  que no hará porque una ley o una plataforma las prohíbe están en [Las leyes que limitan este
  software](/library#laws-that-limit-this-software).
