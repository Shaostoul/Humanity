<!-- made_from ac04bf top -->
# Privacidad: lo que este servidor guarda sobre ti

*Último cambio: 26 de diciembre de 2026. Esta página trata del servidor que está en united-humanity.us y
de su sitio web.*

HumanityOS es software gratis y de código abierto. Cualquiera puede operar un servidor propio, y quien
opera cada servidor decide sobre ese servidor; esta página trata del que está en **united-humanity.us**,
operado por quien mantiene el proyecto, que usa el nombre **Shaostoul**: una sola persona particular en
el estado de Washington, Estados Unidos, no una empresa. No hay anuncios, no se vende nada, a nadie se le
paga por tus datos, y no hay scripts de analítica ni de rastreo.

Lo que lees aquí se comprobó con el código del servidor y su configuración el 7 de noviembre de 2026, y
las correcciones hechas desde entonces, con el código el 8 de noviembre, el 1 de diciembre, el 8 de
diciembre, el 24 de diciembre y el 26 de diciembre; no se escribió de memoria. Donde el servidor hace algo
que preferiríamos
que no hiciera, esta página lo dice (mira “Lo que todavía no está bien”).

**Cada servidor dice quién lo opera.** Al comienzo de su propia página de privacidad (`/privacy`), cada
servidor de HumanityOS muestra lo que su titular ha publicado: quién es responsable de él, una dirección
para preguntas de privacidad y avisos legales, el país donde está su computadora y las autoridades de
privacidad ante las que puede quejarse la gente de ahí, junto con cuánto tiempo guarda ese servidor cada
una de las cosas de abajo. Un servidor cuyo titular no ha llenado esto lo dice con esas palabras.

<!-- made_from ee1a3f The short version -->
## La versión corta

- **No hay que registrarse.** Tu identidad es una llave creada en tu propio dispositivo a partir de tu frase de
  recuperación. Nunca te pedimos tu nombre, tu correo electrónico, tu número de teléfono, tu fecha de
  nacimiento ni una contraseña.
- **El servidor guarda lo que publicas** para que otras personas puedan verlo: el nombre que elegiste, tu
  perfil y los archivos que compartes, **hasta que los borres**; los mensajes en las salas, **durante un
  año**, o hasta que los elimines. Los mensajes fijados, y todo lo que hay en #announcements, se quedan
  hasta que alguien los elimine.
- **Los mensajes privados se cifran** en tu dispositivo antes de salir de él. El servidor los guarda como
  máximo 30 días y no puede abrirlos.
- **Como todo sitio web, el servidor ve tu dirección de internet** (dirección IP) cuando lo visitas. El
  servidor web la escribe en sus registros, que se eliminan después de unos 3 días.
- **Sin cookies.** El sitio web no pone ninguna.
- **Puedes descargar lo que el servidor tiene sobre ti, y borrar tu propia cuenta**, en cualquier
  momento, sin tener que pedírselo a nadie.

<!-- made_from 1ce4b9 What is kept, why, and for how long -->
## Qué se guarda, por qué y durante cuánto tiempo

| Qué | Por qué | Cuánto tiempo |
|---|---|---|
| **El registro del servidor web** de cada visita: tu dirección IP, la hora, la dirección que pediste, la página que te envió y el nombre de tu navegador | Para que el sitio siga funcionando y para bloquear ataques y abusos | Se elimina después de unos 3 días |
| **El registro de la lista de bloqueo**: las direcciones bloqueadas por hacer demasiadas solicitudes | Para detener ataques | Unas 5 semanas; el bloqueo en sí dura 1 hora o 1 día |
| **El registro del servidor de chat**: qué pasó y cuándo (alguien inició sesión, un límite rechazó a alguien), nunca quién: desde el 8 de diciembre de 2026 no escribe ninguna llave, ningún nombre ni ninguna dirección IP. Cuando un límite rechaza muchos intentos desde un mismo lugar, escribe un código corto para esa dirección que cambia cada día y que no se puede volver a convertir en la dirección. Una excepción: si tu app del juego hace un movimiento que nadie podría hacer, la línea nombra el comienzo de tu llave | Para encontrar y corregir fallas y abusos | 14 días; las líneas anteriores al 8 de diciembre de 2026, que nombran llaves y nombres, habrán desaparecido a más tardar el 23 de diciembre de 2026 |
| **Tu llave y el nombre que elegiste, tu rol, cuándo te uniste** | Para que la gente sepa quién escribió qué, y para que el servidor conozca tu rol | Hasta que borres tu cuenta |
| **Tu perfil** (lo que tú decides llenar) | Para que otras personas puedan verlo; los campos que marcas como solo para tus amistades no se muestran a nadie más | Hasta que lo cambies o borres tu cuenta |
| **Los mensajes en las salas**, las reacciones | Para que la sala pueda leerlos. Las salas abiertas a cualquiera son públicas | Un año, y luego se eliminan solos; antes, si los eliminas o borras tu cuenta. Los mensajes fijados, y todo lo que hay en #announcements, se quedan hasta que alguien los elimine |
| **Los mensajes privados** | Para entregarlos cuando la otra persona se conecte | Cifrados; se eliminan después de 30 días |
| **Los archivos que subes** | Para compartirlos. Los datos ocultos de una imagen o de un video (dónde y cuándo se tomó o se grabó, la cámara, su perfil de color, cualquier cosa agregada al final del archivo) se quitan en tu dispositivo y otra vez en el servidor, y solo se conserva lo necesario para mostrarlo o reproducirlo; una imagen enviada en el chat sale en tamaño de teléfono, hecha de nuevo a partir de sus píxeles, a menos que elijas enviar la original. Si los datos de un archivo no se pueden quitar, la app pregunta antes de enviarlo tal como está | Hasta que los elimines o borres tu cuenta; los archivos enviados en mensajes privados, 30 días |
| **Tu configuración sincronizada** (notas, pendientes, huerto, configuración, todo cifrado con una llave que sale de tu frase de recuperación) | Para que tu configuración te siga | Hasta que borres tu cuenta |
| **Tu lista de bloqueos**: a quién has bloqueado, cifrada con una llave que sale de tu frase de recuperación. El servidor puede ver que tienes una, cuándo cambia y más o menos qué tan larga es, pero no quién está en ella | Para que todos tus dispositivos, también uno nuevo, bloqueen a las mismas personas | Hasta que borres tu cuenta |
| **Las notificaciones** que activaste: la dirección push de tu navegador | Para enviarte una notificación | Hasta que las desactives o tu navegador las descarte |
| **Los reportes** que haces o que te nombran | Para que el equipo de moderación pueda actuar | 90 días después de una decisión |
| **Los baneos** | Para que un baneo se mantenga | Se conservan, incluso después de que se borre la cuenta |
| **Los reportes de errores** que envías: lo que escribes y, junto con eso, tu nombre y tu llave, el nombre de tu navegador, el tamaño de su ventana y la página en la que estabas | Para corregir el problema. Cualquiera puede leer lo que escribes; quién lo envió y desde dónde solo lo ven los admins y el equipo de moderación | Se conservan; cuando borras tu cuenta, se conservan para los admins sin tu nombre, tu llave ni tu navegador |
| **Tu progreso en el mundo compartido del juego** | Para que el mundo recuerde lo que construiste | Hasta que borres tu cuenta |
| **Las copias de seguridad** de la base de datos del servidor (cifradas) | Para recuperarse de una falla | Cada copia, entre unas 7 horas y unos 15 días; una copia que una persona admin hace a mano, hasta que se elimine |

El servidor **no** guarda tu dirección IP en su base de datos, ni una lista de quién sigue a quién, ni un
registro de qué páginas lees, ni nada sobre ti que venga de otros sitios web.

### Cosas que nunca pedimos y no queremos

Los datos de salud, medidas del cuerpo, alimentación y ejercicio se quedan en tu propio dispositivo: la app de escritorio los guarda en un archivo en tu computadora, cifrado con una llave que
sale de tu frase de recuperación, y el sitio web guarda su perfil privado en tu navegador (ahí no está
cifrado, así que cualquiera que use ese navegador puede verlo). Nada de eso se envía al servidor. Por
favor, no publiques datos de salud en salas públicas.

<!-- made_from 1c6040 Who can see it -->
## Quién puede verlo

- **Cualquiera:** lo que publicas en público: el nombre que elegiste, tu perfil (excepto los campos solo
  para tus amistades), los mensajes en salas abiertas a cualquiera, los archivos que compartes
  públicamente y tu llave pública.
- **Los integrantes de este servidor:** lo que se publica en las salas solo para integrantes.
- **Quien opera el servidor y los admins:** lo que el servidor tiene, excepto lo que está cifrado (los
  mensajes privados, los archivos privados, tu configuración sincronizada, tu lista de bloqueos, la copia
  de seguridad de tu bóveda). Lo usan solo para hacer funcionar el servidor y mantenerlo seguro.
- **Los servidores vinculados:** los servidores de HumanityOS pueden vincularse y compartir salas. Un
  servidor vinculado con este (el 7 de noviembre de 2026, public.guide, operado por la misma persona)
  recibe copias de las partes públicas: los mensajes de las salas compartidas, los perfiles públicos, las
  tarjetas de llaves, los baneos, y nuestras copias de seguridad cifradas. Cuando borras tu cuenta, se les
  pide a los servidores vinculados que quiten tus mensajes y tu perfil.
- **Los servicios con los que tu navegador se comunica en algunas páginas:** la billetera le pregunta
  el precio de SOL a CoinGecko; los botones de descarga traen la app desde
  GitHub, solo cuando presionas uno. Cada uno de ellos ve tu dirección IP cuando tu navegador le hace una
  solicitud. Las otras preguntas de la billetera, como tu saldo, van a este servidor, que se las hace a un
  servidor de Solana: Solana ve la dirección de este servidor y no la tuya, y este servidor no guarda ningún
  registro de lo que se preguntó. Las imágenes de los emojis vienen de este mismo servidor, así que ningún
  otro servicio ve que
  las cargas. Si activas las notificaciones, la empresa que hace tu navegador (Google, Mozilla o Apple) las
  lleva cifradas: ve cuándo llega una, no lo que dice. La app de Android, si activas “Mantener la conexión
  con HumanityOS cerrado”, mantiene en su lugar su propia conexión con este servidor, así que ninguna otra
  empresa se entera de que llegó un mensaje.
- **Nadie más.** No vendemos, alquilamos ni intercambiamos nada sobre nadie, y no lo compartimos para
  publicidad.

Si la ley lo exige, es posible que quien opera el servidor tenga que entregar lo que el servidor tiene. No
puede entregar lo que no puede leer: los mensajes y archivos privados cifrados.

<!-- made_from feef7e Your choices -->
## Lo que puedes elegir

- **Ver lo que se guarda:** “Exportar mis datos” descarga en un archivo todo lo que el servidor tiene sobre
  ti (en el sitio web: Chat, y luego los controles de tu cuenta; en la app de escritorio: Configuración,
  Cuenta).
- **Cambiarlo:** edita tu perfil y elimina tus mensajes y archivos en cualquier momento.
- **Borrarlo:** “Borrar cuenta” quita de este servidor tu cuenta y sus datos, y les pide a los servidores
  vinculados que quiten tus mensajes y tu perfil. Es para siempre. El servidor recuerda durante 30 días que
  se borró una cuenta (una huella codificada, nunca tu llave), para que un dispositivo tuyo que en ese
  momento estaba sin conexión no pueda volver a registrarte por su cuenta. Algunas cosas se quedan, y el
  cuadro para borrar la cuenta las nombra: los baneos y los reportes sobre ti; tus votos en decisiones que
  ya se cerraron, y las propuestas que hiciste; los reportes de errores y los reportes que enviaste, sin tu
  nombre. Un grupo que iniciaste se cierra. Las copias de seguridad se van eliminando con el tiempo, como se describe
  arriba.
- **Oponerte, o hacer una pregunta:** escríbele a una persona admin en el chat (un mensaje privado lleva
  cifrado de extremo a extremo), o abre un reporte (issue) en
  [GitHub](https://github.com/Shaostoul/Humanity/issues) (los de ahí son públicos). Procuramos responder en
  un plazo de 30 días.
- **Quejarte ante una autoridad:** si vives en la Unión Europea o en el Reino Unido, puedes presentar una
  queja ante tu autoridad de protección de datos (en el Reino Unido, la Information Commissioner's Office,
  la oficina del comisionado de información). En otro servidor, su página de privacidad nombra las
  autoridades que eligió su titular (para un servidor en Filipinas o en Singapur, la National Privacy
  Commission, la comisión nacional de privacidad, o la Personal Data Protection Commission, la comisión de
  protección de datos personales).

No se te exige nada: puedes leer el sitio sin darnos nada más que lo que ve todo sitio web, y tú eliges qué
publicar.

Lo que puedes elegir en la app, una vez más y en breve: las salas en las que publicas, un perfil que llenas
o dejas vacío, los campos solo para tus amistades, las notificaciones activadas o desactivadas, “Mostrar a
los demás cuándo estoy en línea”, y bloquear a cualquiera.

<!-- made_from fbbb65 Decisions made by machine -->
## Decisiones que toma una máquina

El servidor y el servidor web frenan o bloquean de forma automática una dirección que envía demasiadas
solicitudes (durante 1 hora o 1 día). Ninguna máquina decide nada más sobre ti, y nada sobre ti se usa para
crear un perfil de tus intereses.

<!-- made_from 678e6f Do Not Track -->
## Do Not Track (no rastrear)

No te seguimos por otros sitios web, así que no hay nada que la señal “Do Not Track” de un navegador pueda
desactivar: todas las visitas se tratan igual con ella o sin ella. Nadie más recopila información sobre ti
en distintos sitios web por medio de este sitio, aparte de los servicios nombrados en “Quién puede verlo”,
que ven tu dirección IP cuando tu navegador se comunica con ellos.

<!-- made_from 268e8b Children -->
## Menores

HumanityOS es para el público general y no está pensado para menores de 13 años. Si eres madre o padre y
crees que tu hija o tu hijo lo ha usado, escríbele a una persona admin y borraremos lo que el servidor
tiene sobre ella o él.

<!-- made_from 12fac9 Where it is -->
## Dónde está

El servidor está en Estados Unidos. Si lo usas desde otro país, lo que le envías va allá.

<!-- made_from 733ec3 What is not right yet -->
## Lo que todavía no está bien

El 7 de noviembre de 2026, mientras escribíamos esta página, encontramos ocho fallas, y para el 8 de
noviembre ya habíamos corregido siete de ellas (quién está en línea, borrar una cuenta, los reportes de errores, el
sitio web que le hacía solicitudes a GitHub, los archivos en las salas solo para integrantes, la
configuración sincronizada, y quién podía leer los detalles de un grupo). Lo que queda:

- El servidor que lleva un grupo, y los servidores con los que está vinculado, pueden leer el nombre del
  grupo, quién está en él y cuándo se publicó cada mensaje, aunque no lo que se dijo. Solo los integrantes
  del grupo pueden pedirle al servidor algo de eso.

<!-- made_from 1ae7ca Changes to this page -->
## Cambios en esta página

Cuando cambia lo que guarda el servidor, esta página cambia también, se actualiza la fecha que está al
comienzo, y el [diario de desarrollo](https://united-humanity.us/devlog) dice qué cambió. Todas las
versiones anteriores se conservan en el historial público del proyecto en GitHub.

---

*Las leyes en que se basa esta página, y lo que piden: la investigación del proyecto, con su fecha, en
`docs/reference/findings/2026-11-07-privacy-notice.md`. La lista completa de lo que guarda el servidor, y en
qué lugar del código está cada parte: `docs/design/privacy-notice.md`.*
