<!-- made_from e99a77 top -->
# La electricidad y cómo circula

**Esta guía la tradujo una IA y todavía no la ha revisado nadie que hable español.** En una emergencia, haz lo que te diga la persona que atiende tu llamada. Si encuentras un error, avísanos: en Configuración, junto al idioma, elige “Corregir una traducción”.

La electricidad es un flujo de carga eléctrica que recorre un circuito cerrado. Un voltaje la
empuja, el cable la lleva y todo lo que atraviesa la frena. Tres números describen casi todo lo
que pasa: el voltaje (el empuje), la corriente (cuánta circula) y la resistencia (qué tan
difícil es pasar). Un cuarto, la potencia, dice con qué rapidez trabaja ese flujo: encender una
lámpara, hacer girar un motor o calentar un cable. Cuando sepas pasar de uno de esos cuatro
números a otro, verás por qué se calienta una extensión eléctrica delgada, por qué una conexión
floja provoca incendios, por qué un disyuntor (interruptor automático, térmica, breaker o
pastilla; aquí nunca el diferencial, que en algunos países también se llama disyuntor) no
protege a una persona, y por qué puede matar una corriente menor que la que usa una vieja
lámpara de 60 vatios.

Esta guía es la física. Sus vecinas son la práctica: [Hasta dónde llega tu trabajo eléctrico](/library#where-your-electrical-work-stops) trata de qué trabajos en la instalación
eléctrica de una casa te corresponden y cuáles no; [Averiguar por qué algo dejó de
funcionar](/library#working-out-why-something-broke) tiene el procedimiento para comprobar que un
circuito no tiene voltaje antes de tocarlo; [Herramientas eléctricas](/library#power-tools)
habla de las que tienes en las manos; y [Tu primera energía solar](/library#first-solar-power)
y [Baterías y almacenamiento](/library#batteries-and-storage) tratan de producir electricidad y
guardarla.

La física viene del curso de electricidad para principiantes de la Marina de Estados Unidos, la
*Navy Electricity and Electronics Training Series* (Serie de formación en electricidad y
electrónica de la Marina, módulos 1 y 2, 1998), y de las tablas de cables de cobre del National
Bureau of Standards (Oficina Nacional de Normas, 1966). El material de seguridad viene de la
Occupational Safety and Health Administration (OSHA, Administración de Seguridad y Salud
Ocupacional), el National Institute for Occupational Safety and Health (NIOSH, Instituto
Nacional para la Seguridad y Salud Ocupacional), la Consumer Product Safety Commission (CPSC,
Comisión de Seguridad de Productos del Consumidor), la United States Fire Administration
(Administración de Incendios de Estados Unidos) y el National Weather Service (Servicio
Meteorológico Nacional). Todas son publicaciones del gobierno de Estados Unidos, en el dominio
público. Donde algo es un cálculo, física general, práctica general o una explicación nuestra,
y no una afirmación publicada, el texto lo dice.

**El 911 es el número en Estados Unidos.** En cualquier otro lugar, donde esta guía diga 911,
llama al número de la ambulancia, los bomberos o la policía del lugar en el que estás.
[Primeros auxilios hasta que llegue la ayuda](/library#first-aid-until-help-arrives) trae los
de Hong Kong, Macao, China continental, Singapur y Taiwán, y también los de España y la mayoría
de los países de América Latina.

<!-- made_from d50763 First: where electricity hurts people -->
## Primero: dónde la electricidad lastima a la gente

- **La corriente que atraviesa el cuerpo.** El curso de la Marina lo dice en una línea:
  “Fundamentalmente, la medida de la intensidad de una descarga es la corriente, y no el
  voltaje”. Cuánta corriente hace falta, y por qué el camino y el tiempo importan tanto como la
  cantidad, es el corazón de esta guía (más abajo).
- **Quemaduras.** OSHA: “Las quemaduras son la lesión más común relacionada con las descargas
  eléctricas”. Describe tres clases: las quemaduras eléctricas, en las que la corriente que
  pasa por los tejidos o los huesos los calienta desde adentro; las quemaduras por arco o por
  fogonazo, causadas por el calor de un arco eléctrico cercano; y las quemaduras térmicas, por
  tocar cables o equipos sobrecalentados, o por ropa que se prendió fuego. Los primeros
  auxilios, y por qué una quemadura eléctrica pequeña nunca es una lesión pequeña, están en
  [Cómo tratar quemaduras](/library#treating-burns).
- **Arcos y explosiones de arco.** Cuando la corriente salta un espacio a través del aire,
  forma un arco. El manual de NIOSH para estudiantes de oficios eléctricos informa que en las
  explosiones de arco hay temperaturas de hasta unos 19 400 °C (35 000 °F), una onda de presión
  lo bastante fuerte para lanzar a una persona, y gotas de cobre y aluminio fundidos que pueden
  prender fuego a la ropa común a 3 metros (10 pies) de distancia o más. NIOSH dice que esos
  arcos suelen deberse a una falla del equipo, y son una de las razones por las que el interior
  de un tablero eléctrico (la caja de los disyuntores) es trabajo de electricista
  (interpretación nuestra; mira [Hasta dónde llega tu trabajo eléctrico](/library#where-your-electrical-work-stops)).
- **Caídas.** El folleto de OSHA sobre herramientas manuales y eléctricas advierte que una
  descarga “puede hacer que quien usa la herramienta se caiga de una escalera u otra superficie
  de trabajo elevada y se lesione por la caída”, y NIOSH agrega que hasta una descarga leve
  puede hacerte perder el equilibrio.
- **Fuego.** NIOSH llama a las sobrecargas “una causa importante de incendios”: un cable que
  lleva más corriente de la que soporta se calienta, a veces dentro de una pared. Más abajo se
  explica por qué, y por qué una conexión floja hace lo mismo.
- **Agua.** OSHA explica que el agua pura conduce mal la electricidad, pero que las pequeñas
  cantidades de sales disueltas y otras impurezas del agua real hacen que conduzca, igual que
  todo lo que esté empapado en ella. La piel mojada es una de esas cosas.
- **Cables eléctricos aéreos y rayos.** NIOSH: “La mayoría de la gente no se da cuenta de que
  los cables eléctricos aéreos por lo general no están aislados”. Las reglas para mantenerte
  lejos de los cables que siguen en alto, y mantener lejos una escalera o un palo largo, están
  en [Techos: que no entre el agua](/library#roofs-and-keeping-water-out): en los
  lugares de trabajo de Estados Unidos, al menos 3.1 metros (10 pies), y más lejos por encima
  de 50 000 voltios; la regla de tu país puede pedir más. Un cable que ha caído necesita más
  distancia que esa (más abajo). La seguridad ante los rayos está en [Cómo leer el
  clima](/library#reading-the-weather).

**Si alguien está recibiendo una descarga eléctrica, no toques a esa persona. Primero mira qué
está tocando.** Si es un cable del tendido eléctrico, en alto o caído, no te acerques y pasa al
párrafo siguiente; este párrafo es para la instalación de una casa. Si es algo de la
casa, la hoja de primeros auxilios de NIOSH dice que cortes la corriente y que, si no puedes llegar rápido al
interruptor, apartes a la persona del circuito haciendo palanca con algo que no conduzca la
electricidad, como madera seca: “¡No toques directamente a la víctima si todavía está en
contacto con un
circuito eléctrico!” El folleto de OSHA sobre peligros eléctricos agrega que una descarga grave
“puede causar mucho más daño del que se ve”, incluidos sangrado interno y daños en tejidos,
nervios y músculos que no se pueden ver, y dice que después de una descarga se busque de
inmediato ayuda médica de emergencia. Así que: desenchufa el aparato o apaga el disyuntor (el
interruptor principal, si no sabes cuál es el disyuntor), llama al 911 (o a tu número de
emergencias) y haz que un médico revise toda descarga, aunque la persona parezca estar bien.
Cuando la corriente esté cortada, o la persona ya no esté en contacto con ella, comprueba si
responde y si respira. Si no responde y no respira, o no respira con normalidad (una boqueada
de vez en cuando, un jadeo suelto, no es respirar con normalidad), empieza de inmediato la RCP
(reanimación cardiopulmonar), con formación o sin ella: [Primeros auxilios hasta que llegue la
ayuda](/library#first-aid-until-help-arrives) explica cómo, y la persona que atiende tu llamada
puede guiarte paso a paso. El resto de los primeros auxilios está en [Cómo tratar quemaduras](/library#treating-burns).

**Un cable del tendido eléctrico es distinto: no te acerques.** Ir hasta alguien y liberarlo es
solo para un circuito que puedes apagar. Si la persona está tocando un cable eléctrico aéreo, o
uno que ha caído, no te acerques a ella ni intentes liberarla con nada, y mantén lejos a todos
los demás: la hoja informativa de OSHA sobre cables caídos dice “Nunca te acerques a un cable
eléctrico caído o derribado”, y advierte que un cable caído puede electrocutarte si lo tocas o
si tocas el suelo cercano. En cuanto alguien esté tocando un cable, o el cable haya caído,
mantente al menos a 10 metros (unos 33 pies) de él y de todo lo que toque, incluida la persona;
de un cable caído de los grandes, los que van en torres altas de acero, una compañía eléctrica
de Estados Unidos dice que al menos a 31 metros (100 pies). [Hasta dónde llega tu trabajo eléctrico](/library#where-your-electrical-work-stops) tiene las fuentes, y dice cómo
alejarte arrastrando los pies, juntos y sin levantarlos nunca, si ya estás cerca. Llama al 911
o a tu número de emergencias (en China continental, el 120 si hay alguien herido y el 119 para
un incendio o un rescate) y a la compañía eléctrica, y no te acerques hasta que la compañía
diga que la electricidad está cortada, aunque el cable parezca no tener corriente o la persona
ya no lo esté tocando (aplicar a un rescate el consejo de OSHA, escrito para trabajadores, es
interpretación nuestra).

<!-- made_from c8d3a1 What is flowing -->
## Qué es lo que circula

**Carga y corriente.** La carga eléctrica la llevan los electrones, y una corriente eléctrica
es, en palabras del curso de la Marina, “un movimiento dirigido de electrones en un conductor o
un circuito”. La corriente se mide en amperios (amperes, A). Un amperio es un culombio
(coulomb) de carga que pasa por un punto cada segundo. El National Institute of Standards and
Technology (NIST, Instituto Nacional de Normas y Tecnología) da la carga de un electrón como
exactamente 1.602 176 634 x 10^-19 culombios, así que un amperio son unos 6.24 trillones de
electrones (6.24 x 10^18) que pasan cada segundo (cálculo nuestro). Las corrientes pequeñas se
cuentan en miliamperios (mA): la milésima parte de un amperio.

**Voltaje.** Un voltaje (o tensión) es una diferencia entre dos puntos: con cuánta fuerza se
empuja la carga de un punto hacia el otro. El curso de la Marina explica que en la mayoría de
los circuitos solo importa la diferencia entre dos puntos, así que un voltaje siempre se da
entre dos puntos, muchas veces un cable y la tierra (con nuestras palabras). Lo compara con el
agua: el flujo por una tubería que une dos tanques depende de la diferencia entre los niveles
del agua, y el flujo de corriente por un circuito depende de la diferencia de voltaje entre sus
extremos. El voltaje se mide en voltios (volts, V).

**Resistencia.** Algunos materiales dejan pasar la corriente con facilidad y otros casi nada.
El folleto de OSHA sobre peligros eléctricos llama conductores a los primeros: los metales y
también, algo que se olvida fácilmente, “la superficie o el subsuelo de la tierra”. Los
segundos son los aislantes: vidrio, plástico, porcelana, arcilla, cerámica y madera seca. Y:
“Hasta el aire, que normalmente es un aislante, puede volverse conductor, como ocurre durante
un arco o la caída de un rayo”. La resistencia se mide en ohmios (ohms). El curso de la Marina
la define con las otras dos unidades: un conductor tiene un ohmio de resistencia “cuando un
potencial aplicado de un voltio produce una corriente de un amperio”.

**El agua y la piel.** Otra vez OSHA: “El agua pura es mala conductora”. Pero las impurezas del
agua, como la sal o un ácido, convierten el agua, y todo lo que esté empapado en ella, en un
conductor; la madera seca conduce cuando está saturada de agua. “Lo mismo pasa con la piel
humana. La piel seca tiene una resistencia bastante alta a la corriente eléctrica. Pero cuando
la piel está húmeda o mojada, actúa como conductor”. El sudor cuenta: NIOSH menciona la ropa
mojada, la humedad alta y la transpiración entre las cosas que aumentan el riesgo de
electrocución.

**Un circuito es un recorrido cerrado.** La corriente solo circula por un camino completo, que
sale de la fuente y vuelve a ella. OSHA enumera las formas en que una persona pasa a ser parte
de ese camino: tocar los dos cables de un circuito; tocar un cable vivo (con tensión) y la
tierra; tocar una parte de metal que quedó con tensión porque falló su aislamiento; o tocar
cualquier otra cosa por la que esté pasando corriente. La tierra cuenta porque, en la
instalación de una casa, uno de los dos cables está conectado a la tierra a propósito (más
abajo), así que el suelo, una tubería de agua o un piso húmedo pueden llevar corriente de
vuelta hacia la fuente, lo hayas querido o no (explicación nuestra).

<!-- made_from 9cf95b Ohm's law -->
## La ley de Ohm

El curso de la Marina enuncia la relación que une los tres números: “La corriente en un
circuito es DIRECTAMENTE proporcional al voltaje aplicado e INVERSAMENTE proporcional a la
resistencia del circuito”. Como fórmula:

- corriente (amperios) = voltaje (voltios) / resistencia (ohmios)
- así que voltaje = corriente x resistencia, y resistencia = voltaje / corriente.

Con el doble de voltaje sobre la misma resistencia, la corriente es el doble. Con el doble de
resistencia y el mismo voltaje, la corriente es la mitad. Eso es todo, y casi todo lo demás de
esta guía es esa fórmula aplicada a algo.

### Ejemplo resuelto: los mismos 120 voltios, dos manos distintas

NIOSH da dos cifras para la resistencia de la piel de una persona: “La piel seca puede tener
una resistencia de 100 000 ohmios o más. La piel mojada puede tener una resistencia de solo
1000 ohmios”. Esta es la corriente que pasaría por cada una con los 120 voltios del tomacorriente
(contacto, toma de corriente) de una casa:

| Piel | Resistencia | Corriente a 120 voltios | En la tabla de más abajo |
| --- | --- | --- | --- |
| Seca | 100 000 ohmios | 0.0012 A (1.2 mA) | más o menos un cosquilleo leve |
| Mojada | 1000 ohmios | 0.12 A (120 mA) | la respiración se detiene; es posible morir |

El cálculo es nuestro; las resistencias son de NIOSH. El mismo tomacorriente, el mismo voltaje
y cien veces la corriente, por el agua. **120 voltios es lo que da un tomacorriente en Estados
Unidos.** En la mayoría de los demás países, China continental incluida, las casas reciben
entre 220 y 240 voltios (conocimiento general), así que la misma piel deja pasar casi el doble
de corriente: 0.22 A (220 mA) por la piel mojada a 220 voltios (cálculo nuestro).

No leas la primera fila como “la piel seca es segura”. El curso de la Marina dice que las
pruebas han encontrado resistencias del cuerpo “en condiciones desfavorables” de solo 300
ohmios, que a 120 voltios dejan pasar 400 mA (cálculo nuestro), y registra muertes con voltajes
de solo 30 voltios. NIOSH dice que la resistencia baja todavía más cuando el contacto se hace
con más presión o cubre una superficie mayor, y el folleto de OSHA explica que la propia
corriente levanta ampollas, que reducen la resistencia del cuerpo y dejan pasar aún más
corriente. El resumen de NIOSH: “Por supuesto, siempre hay una posibilidad de electrocución,
incluso en condiciones secas”.

<!-- made_from f8ce3d How current hurts the body -->
## Cómo daña la corriente al cuerpo

OSHA enumera cuatro cosas que deciden qué tan mala es una descarga: la cantidad de corriente
que pasa por el cuerpo, el camino que sigue, cuánto tiempo permanece el cuerpo en el circuito y
la frecuencia de la corriente.

**La cantidad.** OSHA y NIOSH publican la misma tabla de lo que hace una corriente que dura más
o menos un segundo: la de OSHA es para una corriente que pasa de la mano al pie, y la de NIOSH
es para los voltajes típicos de una casa, sin indicar el camino. Las dos la atribuyen a una
monografía de 1968 de W. B. Kouwenhoven para la Instrument Society of America (Sociedad de
Instrumentación de América; NIOSH cita también un artículo de 1973), así que aquí la repetimos
con nuestras propias palabras:

| Corriente durante cerca de un segundo (de la mano al pie, en la tabla de OSHA) | Qué hace |
| --- | --- |
| Menos de 1 mA | Por lo general no se siente nada |
| 1 mA | Un cosquilleo leve |
| 5 mA | Una descarga ligera: no duele, pero inquieta. La mayoría de la gente todavía puede soltarse, pero un tirón brusco para apartarse puede causar otras lesiones |
| De 6 a 25 mA (mujeres), de 9 a 30 mA (hombres) | Una descarga dolorosa y pérdida del control de los músculos. Es el rango en que la mano se queda agarrada (en inglés, “let-go”): la persona no puede soltar lo que tiene en la mano, aunque una contracción fuerte de otros músculos puede, en cambio, lanzarla lejos |
| De 50 a 150 mA | Dolor extremo, la respiración se detiene, contracciones musculares muy fuertes. Es posible morir |
| De 1000 a 4300 mA | El bombeo rítmico del corazón se detiene; los músculos se contraen y los nervios se dañan. La muerte es probable |
| 10 000 mA | Paro cardíaco y quemaduras graves. La muerte es probable |

El curso de la Marina da el mismo cuadro en números redondos para una corriente de 60 hercios,
de mano a mano o de mano a pie: cerca de 1 mA se puede sentir, cerca de 10 mA te impide
controlar los músculos, y cerca de 100 mA (la décima parte de un amperio) es mortal si dura un
segundo o más. Agrega que las cifras son aproximadas “porque las personas difieren en su
resistencia a la descarga eléctrica”.

Para dar una idea de la proporción de esas corrientes, NIOSH señala que “un taladro eléctrico
pequeño usa 30 veces la corriente que mata”.

**El tiempo.** Una descarga más larga es una descarga peor. El ejemplo de NIOSH: “una corriente
de 100 mA aplicada durante 3 segundos es tan peligrosa como una corriente de 900 mA aplicada
durante una fracción de segundo (0.03 segundos)”. Y el tiempo puede alargarse solo. En el rango
en que la mano se queda agarrada, los músculos se cierran con fuerza, así que una mano que
sostiene una herramienta o un cable con tensión no puede soltarlo; OSHA explica que quedarse
así, “pegado”, es extremadamente peligroso porque alarga la exposición, y la corriente levanta
ampollas que reducen la resistencia del cuerpo y aumentan la corriente. De ahí la advertencia
del folleto de OSHA sobre peligros eléctricos: “Bajo voltaje no significa bajo peligro”.

**El camino.** NIOSH: “Las corrientes que pasan por el corazón o el sistema nervioso son las
más peligrosas”. Una corriente que entra por una mano y sale por el otro lado del cuerpo, o por
los pies, atraviesa el pecho. NIOSH señala que en un gran número de lesiones eléctricas graves
la corriente pasa de las manos a los pies, un camino que atraviesa el corazón y también los
pulmones, y que esta clase de descarga suele ser mortal.

**La frecuencia.** En Estados Unidos, la corriente de las casas hace 60 ciclos completos por
segundo (más abajo). OSHA menciona la frecuencia como uno de los cuatro factores, y los números
redondos del curso de la Marina que aparecen arriba son para una corriente así, de 60 hercios.

<!-- made_from 41e678 Power: watts -->
## La potencia: vatios

El curso de la Marina: “La potencia en vatios es igual al voltaje aplicado a un circuito
multiplicado por la corriente que pasa por el circuito”. Como fórmula, potencia (vatios) =
voltaje (voltios) x corriente (amperios). La potencia nominal de un aparato, en vatios (watts,
W), es la rapidez con la que convierte la energía eléctrica en otra cosa: luz, calor o
movimiento.

La energía es la potencia usada a lo largo del tiempo. La unidad práctica del curso es el
vatio-hora, un vatio usado sin parar durante una hora, y un kilovatio-hora (kWh) son 1000 de
ellos: la unidad de la factura (recibo) de la luz. En los motores más grandes verás los
caballos de fuerza, y el curso da un caballo de fuerza como 746 vatios. [Tu primera energía
solar](/library#first-solar-power) pasa los vatios y los vatios-hora al lenguaje de la cocina.

**Ejemplo resuelto: los amperios a partir de una etiqueta.** Reordena la fórmula y corriente =
vatios / voltios. Todos los cálculos de aquí son nuestros:

- Una lámpara de 60 vatios a 120 voltios consume 0.5 A.
- Un calefactor de 1200 vatios a 120 voltios consume 10 A.
- Un circuito protegido a 15 amperios está pensado para llevar como máximo 15 x 120 = 1800
  vatios, así que un calefactor de 1200 vatios y un microondas de 700 vatios en el mismo
  circuito (1900 vatios) ya le piden más que eso.
- Para una carga que funciona horas seguidas, como un calefactor, no cuentes con más del 80 %
  de la capacidad nominal: 12 amperios, o 1440 vatios, en un circuito de 15 amperios (práctica
  general entre electricistas; la comprobación de cables del juego usa el mismo límite del
  80 %, más abajo).

Los motores son la excepción: su etiqueta no se puede leer al pie de la letra. El manual de
electricidad de NIOSH dice que los motores eléctricos consumen corriente de más al arrancar o
si se frenan hasta pararse, “y requieren hasta el 200 % de la corriente nominal de la placa”.
Así que una sierra que se atasca en el corte, o una bomba que se traba, consume mucho más de lo
que dice su etiqueta. La cifra de NIOSH es 200 %, pero un motor común conectado directamente
puede consumir por un momento varias veces su corriente nominal, y uno que está trabado consume
lo mismo durante todo el tiempo que siga trabado (conocimiento general): apágalo de inmediato.
Para elegir un generador o una estación de energía portátil que pueda con un motor, usa la
corriente de arranque o los vatios de arranque del manual del motor.

<!-- made_from 772a40 Why current heats wires -->
## Por qué la corriente calienta los cables

Todo conductor tiene algo de resistencia, y la corriente que se empuja a través de una
resistencia se convierte en calor. Así funciona una tostadora a propósito, y así se
sobrecalienta un cable por accidente. Junta las dos fórmulas (potencia = voltaje x corriente, y
voltaje = corriente x resistencia) y el calor que se produce en un cable es su resistencia por
la corriente al cuadrado (álgebra nuestra). Lo importante es “al cuadrado”: **con el doble de
corriente, un cable produce el cuádruple de calor.**

**De qué depende la resistencia de un cable.** El curso de la Marina da cuatro cosas: el
material, el largo (cuanto más largo es el cable, más resistencia), la sección (cuanto más
grueso, menos) y la temperatura (en un metal como el cobre, la resistencia sube al calentarse,
como muestra la tabla de más abajo).

En Estados Unidos el grosor de los cables se da con el American Wire Gauge (AWG, calibre
estadounidense de cables), y vale la pena aprender de memoria el recordatorio de NIOSH:
“¡Cuanto más grande es el número del calibre, más delgado es el cable!” Las tablas de cables de
cobre del National Bureau of Standards (que ahora es el NIST) dan la resistencia del cobre
recocido estándar. En otros lugares el cable se vende por el área de su cobre: los calibres 16,
14, 12 y 10 son unos 1.3, 2.1, 3.3 y 5.3 milímetros cuadrados (conversiones estándar). Las
tiendas venden 1.5, 2.5, 4 y 6: toma la medida siguiente en milímetros cuadrados, la del cable
más grueso, nunca la del más delgado (conocimiento general).

| Calibre (AWG) | Ohmios por cada 1000 pies a 20 °C | Ohmios por kilómetro a 20 °C | Ohmios por kilómetro a 75 °C |
| --- | --- | --- | --- |
| 16 | 4.02 | 13.2 | 16.0 |
| 14 | 2.52 | 8.28 | 10.1 |
| 12 | 1.59 | 5.21 | 6.34 |
| 10 | 0.9988 | 3.277 | 3.985 |

Cada paso de dos calibres hacia un cable más grueso reduce la resistencia en más de un tercio,
y un cable a 75 °C tiene más o menos un quinto más de resistencia que el mismo cable a 20 °C
(lectura nuestra de la tabla), así que un cable caliente produce todavía más calor con la misma
corriente.

### Ejemplo resuelto: una extensión eléctrica larga

Toma una herramienta con cable cuya etiqueta dice 10 A a 120 voltios, conectada a una extensión
eléctrica (alargador, alargue, prolongador) de 30.5 metros (100 pies). La corriente va por uno
de los cables y vuelve por el otro, así que pasa por 61 metros (200 pies) de cobre (todos los
cálculos son nuestros, a partir de la tabla de arriba):

| Extensión | Resistencia de 61 metros (200 pies) | Voltaje que se pierde en la extensión | Calor que se produce en la extensión |
| --- | --- | --- | --- |
| Calibre 16 | 0.80 ohmios | 8.0 voltios (6.7 %) | 80 vatios |
| Calibre 12 | 0.32 ohmios | 3.2 voltios (2.7 %) | 32 vatios |

Repartido a lo largo de una extensión suelta y sin nada encima, ese calor se va. Si la extensión
está enrollada, o debajo de una alfombra, no puede irse (explicación nuestra). La lista de
revisión eléctrica del hogar de la CPSC advierte que “Las extensiones enrolladas atrapan el
calor que normalmente
escapa de las sueltas”, que las alfombras y los muebles apoyados sobre las extensiones pueden
aplastar su aislamiento, y que “Demasiada corriente hará que los cables se calienten. Si la
extensión, el enchufe o el tomacorriente se siente tibio, puede estar sobrecargado y puede ser
un peligro de incendio”. El voltaje perdido también importa: NIOSH dice que, si una extensión
es demasiado larga, la caída de voltaje puede bastar para dañar los equipos, porque muchos
motores solo funcionan con seguridad en un rango estrecho de voltajes.

**Nunca conectes un calefactor portátil (calentador de ambiente, estufa eléctrica) a una
extensión, sea la que sea,** delgada o gruesa. La United States Fire Administration: “Enchufa
los calefactores portátiles directamente en los tomacorrientes de la pared; no uses una
extensión ni una regleta” (una regleta es una barra de tomacorrientes, también llamada
multicontacto o zapatilla). Un calefactor puede consumir toda su corriente durante horas
seguidas, el peor caso para todo lo que se explica arriba (explicación nuestra).

La lista de revisión de la CPSC dice que se compruebe la capacidad eléctrica marcada en los
aparatos y en las extensiones, y NIOSH dice que se consulten las recomendaciones del fabricante
de la herramienta sobre el calibre y el largo de la extensión. Las cifras publicadas para una
extensión de calibre 16 no coinciden (la lista de la CPSC dice que soporta 1375 vatios; la
tabla de NIOSH, 13 amperios), y esa es una razón más para leer la extensión y el manual en
lugar de fiarse de una regla general.

### Conexiones flojas e instalaciones viejas de aluminio

La lista de revisión de la CPSC explica por qué un tomacorriente o un interruptor tibio es una
advertencia: puede significar que hay una conexión eléctrica floja, y “Una conexión floja no
puede llevar mucha corriente sin calentarse”. La razón es el mismo cálculo. Toda la corriente
del circuito se aprieta para pasar por los pocos puntos donde un tornillo flojo o un contacto
gastado toca de verdad, que es una resistencia pequeña en un lugar diminuto, y el calor que
produce se queda en ese lugar (explicación nuestra).

El folleto de la CPSC sobre las instalaciones de aluminio muestra ese mismo efecto a la escala
de una casa entera. La escasez de cobre a mediados de la década de 1960 llevó a los
constructores de Estados Unidos a usar aluminio en circuitos comunes de 15 y 20 amperios, y la
CPSC dice que es poco probable que las casas construidas antes de 1965 lo tengan, mientras que
el cable instalado entre 1965 y mediados de la década de 1970, en casas nuevas, ampliaciones y
circuitos renovados, puede ser de aluminio. (Otros países lo usaron en otros años.) La CPSC
describe que las conexiones con cable de aluminio se deterioran con el tiempo de maneras que
aumentan su resistencia, y que esa resistencia mayor causa un sobrecalentamiento, a veces a
niveles peligrosos. Una encuesta nacional hecha para la CPSC encontró que las casas construidas
antes de 1972 con cables de aluminio tenían 55 veces más probabilidades que las casas con
cables de cobre de que al menos una conexión de un tomacorriente llegara a “condiciones de
peligro de incendio”. Las señales de advertencia del folleto son placas calientes en
tomacorrientes o interruptores, luces que parpadean, circuitos que no funcionan y olor a
plástico quemado en tomacorrientes o interruptores, y su instrucción es que un electricista
calificado encuentre la causa: “NO INTENTES HACERLO POR TU CUENTA”.

No esperes a ver esas señales. El mismo folleto advierte que las conexiones de aluminio que
están fallando “rara vez dan señales de advertencia fáciles de detectar”, y que se han
reportado casos en que fallaron y se sobrecalentaron sin ninguna advertencia, así que para las
instalaciones de aluminio que no se han corregido la CPSC recomienda una reparación permanente.
Las reparaciones que aprueba, todas ellas trabajo de electricista, están en [Hasta dónde llega
tu trabajo eléctrico](/library#where-your-electrical-work-stops).

<!-- made_from 90c261 What breakers, fuses and GFCIs protect -->
## Qué protegen los disyuntores, los fusibles y los GFCI

**Los disyuntores y los fusibles protegen los cables.** OSHA: “Los fusibles y los disyuntores
están diseñados para proteger los conductores y los equipos”. Abren el circuito cuando la
corriente sube tanto que puede sobrecalentar los cables. NIOSH lo dice con más crudeza: “Los
dispositivos de protección contra sobrecorriente están diseñados para proteger del fuego los
equipos y los edificios. ¡No te protegen a ti de una descarga eléctrica!” Sus números lo dejan
claro. “La muerte puede ocurrir con 20 mA (0.020 amperios) a través del pecho”, mientras que la
sobrecorriente más baja con la que, según NIOSH, se abre un fusible o un disyuntor típico es de
15 amperios. Quince amperios son 750 veces 20 mA (cálculo nuestro). Un disyuntor nunca se
entera de la corriente que mata a una persona.

Por eso también un fusible o un disyuntor más grande nunca es una solución. NIOSH señala que el
disyuntor de un circuito normalmente corresponde al grosor de su cable; uno más grande deja
pasar más corriente por el mismo cable, y el doble de corriente produce el cuádruple de calor.
La CPSC dice que un fusible de la capacidad equivocada “puede dejar que circule demasiada
corriente y hacer que los cables se sobrecalienten, lo que crea un peligro de incendio”, y
NIOSH da como ejemplo de algo peligroso “usar un fusible de 30 amperios en un circuito de 20
amperios”.

**Un interruptor de circuito por falla a tierra (GFCI; en muchos países hace este trabajo el
interruptor diferencial) protege a las personas.** Vigila la corriente que sale por un cable y
la que vuelve por el otro. En un circuito sano son iguales. Si son distintas, parte de la
corriente se está yendo por otro camino, quizás a través de una persona hacia la tierra, y el
GFCI corta la electricidad. NIOSH dice que se dispara con una fuga de apenas 4 a 6 mA; OSHA
dice que con 5 miliamperios, en apenas 1/40 de segundo; la CPSC dice que con apenas 0.006
amperios. (Esas son cifras de Estados Unidos. En muchos otros países, China continental
incluida, el interruptor que hace este trabajo en una casa suele ser de 30 mA (conocimiento
general), y es posible que una fuga más pequeña no lo dispare. Según la tabla de arriba, una
mano ya puede ser incapaz de soltarse por debajo de 30 mA, y NIOSH dice que 20 mA a través del
pecho pueden matar. Se dispara rápido y vale mucho la pena tenerlo, pero no confíes en que te
libre de todo daño.) El punto de disparo de Estados Unidos está en la zona de la “descarga
ligera” de la tabla de arriba, y de eso se trata: la CPSC escribe que los GFCI “están diseñados
para actuar antes de que la electricidad pueda afectar los latidos de tu corazón”.

Un GFCI tiene límites. NIOSH advierte que “no protege a una persona de los peligros de línea a
línea”, es decir, de tocar al mismo tiempo dos cables vivos, o un cable vivo y el neutro. En
ese caso la corriente sale por un cable y vuelve por el otro a través de tu cuerpo, las dos
corrientes siguen siendo iguales y el GFCI no nota nada malo (explicación nuestra de lo que
señala NIOSH). NIOSH agrega que es posible que sientas una descarga aunque el GFCI se dispare,
y que tu reacción puede causar una caída. Y un GFCI solo sirve si funciona: la CPSC dice que se
pruebe cada uno al menos una vez al mes, y [Averiguar por qué algo dejó de
funcionar](/library#working-out-why-something-broke) explica cómo probarlo con una lámpara.

**Un interruptor de circuito por falla de arco (AFCI)** es un disyuntor que, según lo describe
la CPSC, detecta los arcos eléctricos que pueden producirse cuando un cable o una conexión
están dañados, antes de que causen un sobrecalentamiento que nadie nota y un incendio. La CPSC
dice que los AFCI también se prueben cada mes.

**La conexión a tierra (puesta a tierra)** es un camino de baja resistencia hacia la tierra,
hecho a propósito. OSHA explica la tierra del equipo, que es el tercer cable y la tercera pata
de un enchufe: si una falla dentro de una herramienta deja con tensión su carcasa de metal, el
cable de tierra le da a esa corriente un segundo camino hacia la tierra, y la circulación que
resulta “puede activar los dispositivos de protección del circuito”, así que el disyuntor puede
dispararse en lugar de que la carcasa siga con tensión, a la espera de una mano (con nuestras
palabras). OSHA tiene el cuidado de agregar que la conexión a tierra “normalmente es una medida
de protección secundaria” y “no garantiza que no vayas a recibir una descarga”. Una herramienta
con doble aislamiento, marcada como tal, protege con una segunda capa de aislamiento en lugar
de un cable de tierra.

<!-- made_from a1b051 Alternating current and the house supply -->
## La corriente alterna y la electricidad de la casa

Una batería empuja la corriente en un solo sentido, de forma constante: corriente continua (o
directa, DC en inglés). La electricidad de una casa cambia de sentido muchas veces por segundo:
corriente alterna (AC en inglés). El curso de la Marina describe la electricidad de Estados
Unidos como “120 voltios, 60 Hz”: 60 hercios quiere decir 60 ciclos completos cada segundo.

Los “120 voltios” no son el voltaje más alto del ciclo. Son lo que el curso de la Marina llama
el valor eficaz (también llamado valor cuadrático medio, o rms): el voltaje constante que
produciría el mismo calor en una resistencia. El curso da el pico de una onda sinusoidal como
1.414 veces el valor eficaz, así que un suministro de 120 voltios llega a picos de unos 170
voltios en cada sentido (cálculo nuestro).

**Dos cables vivos, y 240 voltios.** Algunos aparatos de una casa de Estados Unidos, como una
cocina eléctrica (estufa) o un calentador de agua, funcionan con 240 voltios (conocimiento
general), y NIOSH explica de dónde salen: “un cable vivo puede estar a +120 voltios mientras el
otro está a -120 voltios durante un ciclo de corriente alterna: una diferencia de 240 voltios”.
Tocar los dos es una descarga de 240 voltios, y un GFCI no la verá (arriba). En China
continental, entre dos cables vivos de fases distintas hay 380 voltios (conocimiento general).

**Los colores de los cables.** Según la descripción de NIOSH, “En la mayoría de las
instalaciones de las casas, los cables negros y los cables rojos están a 120 voltios”, los
cables blancos están conectados a tierra y a 0 voltios, y OSHA agrega que los cables de tierra
de los equipos son verdes, o verdes con franjas amarillas. Esos son los colores de Estados
Unidos, y otros países usan otros. En China continental, un cable vivo suele ser amarillo,
verde o rojo, el neutro es azul claro, y solo el cable a franjas verdes y amarillas es la
tierra (según el departamento de electricidad de Hong Kong): **allí es probable que un cable
todo verde esté vivo.** En muchos países, China continental incluida, aunque por lo general no
en Estados Unidos, el cable vivo en el cordón de un aparato es marrón (café) y el neutro es
azul (conocimiento general). Pero las palabras que importan son “la mayoría” y “por lo
general”. NIOSH cuenta el caso de una persona de mantenimiento que quitó el fusible del cable
negro de una lámpara de 277 voltios, creyendo que ese era el vivo, y murió al pelar el cable
blanco, que había quedado vivo por un error de instalación. Un color te dice lo que quiso hacer
quien instaló los cables, no lo que hay ahí. El procedimiento para averiguar lo que hay, con un
probador de voltaje, está en [Averiguar por qué algo dejó de
funcionar](/library#working-out-why-something-broke).

**Por qué un cable está conectado a la tierra.** OSHA describe la tierra del sistema: el cable
neutro se conecta a tierra en el transformador y en la acometida del edificio (donde entra la
electricidad). Por eso un cable vivo es peligroso para cualquiera que esté tocando algo
conectado a la tierra: un grifo (llave, canilla), una tubería de metal o un piso mojado
(explicación nuestra). NIOSH señala que las tuberías de agua muchas veces están conectadas a
tierra, y que tocar un cable vivo mientras estás en contacto con cualquier objeto conectado a
tierra te dará una descarga. Un pájaro posado en un solo cable eléctrico tiene las dos patas al
mismo voltaje, así que por él no circula corriente; una persona que sostiene una escalera que
toca ese mismo cable, con los pies en el suelo, es un camino hacia la tierra (física general).

<!-- made_from bc07d9 Static and lightning -->
## La electricidad estática y los rayos

**La electricidad estática** es carga que se acumula en una superficie y salta cuando puede,
como cuando vas a tocar la perilla de una puerta en un día frío y seco. El folleto de OSHA dice
que por lo general no da una descarga tan grave como la corriente de un circuito, pero que la
fricción puede acumular en tuberías y materiales de plástico, o en correas de transmisión de
goma (hule, caucho), estática suficiente para que una chispa encienda vapores o polvos
inflamables o combustibles que estén cerca, y que puede hacer falta una conexión a tierra u
otras medidas para evitar que se acumule.

**Los rayos** son la misma física a una escala enorme. El National Weather Service: “Un rayo
típico tiene unos 300 millones de voltios y unos 30 000 amperios”. Lo compara con la corriente
de una casa, 120 voltios y 15 amperios. Se aplica lo que OSHA dice del aire: un aislante se
vuelve conductor durante la caída de un rayo. Qué hacer ante los rayos, empezando por entrar
en una casa o en otro edificio cuando oyes un trueno, está en [Cómo leer el clima](/library#reading-the-weather).

<!-- made_from 07e44f Batteries and low-voltage DC -->
## Las baterías y la corriente continua de bajo voltaje

La ley de Ohm explica por qué la batería de 12 voltios de un auto (carro, coche) rara vez da
una descarga que se note a través de unas manos secas: 12 voltios sobre 100 000 ohmios son unos
0.12 mA (cálculo nuestro). Eso no hace segura a una batería. Una batería puede dar una
corriente enorme a través de cualquier cosa con muy poca resistencia, y una llave de tuercas
atravesada entre los bornes (los dos contactos de metal), o un anillo o la correa de un reloj
atrapados entre un borne y el otro o la carrocería de metal del auto, es exactamente eso: el
metal se calienta en un instante y quema la piel que lo rodea (conocimiento general). La chispa
también puede encender el hidrógeno que suelta una batería de plomo-ácido, como explica
[Baterías y almacenamiento](/library#batteries-and-storage). El consejo de NIOSH para quien
trabaje cerca de corrientes altas es quitarse primero las joyas y otros objetos de metal,
porque “pueden causar quemaduras si se llevan puestos cerca de corrientes altas”. Los bancos de
baterías para energía solar pueden construirse a 48 voltios o más, y a ellos se les aplica el
registro del curso de la Marina de muertes con 30 voltios. [Baterías y
almacenamiento](/library#batteries-and-storage) trata de ellos, incluidos los incendios.

<!-- made_from f870fb Know where your own work stops -->
## Conoce hasta dónde llega tu propio trabajo

- **Medir un circuito con tensión.** En el trabajo, OSHA solo permite que hagan pruebas en
  circuitos eléctricos personas calificadas, y NIOSH incluye las mediciones de voltaje y
  corriente entre las tareas que te ponen cerca de partes con tensión. Hasta comprobar que un
  circuito no tiene tensión antes de tocarlo es trabajo especializado: la lista de verificación
  de NIOSH para el bloqueo de la electricidad (lockout) dice de esa prueba: “Esto debe hacerlo
  una persona calificada”, es decir, alguien con formación sobre los peligros y sobre el
  equipo. El procedimiento está en [Averiguar por qué algo dejó de
  funcionar](/library#working-out-why-something-broke); sin un probador con la capacidad adecuada
  para el circuito, y sin la formación para usarlo, no te corresponde hacerlo. Que te lo
  muestren una vez no es formación (interpretación nuestra).
- **Cualquier cosa dentro de un tablero eléctrico, cualquier cableado nuevo y cualquier
  reparación del cableado:** [Hasta dónde llega tu trabajo eléctrico](/library#where-your-electrical-work-stops) traza esos límites, con los permisos
  que los acompañan.
- **Un tomacorriente tibio, olor a quemado, luces que parpadean o una descarga de un aparato:**
  deja de usarlo y apaga su disyuntor en el tablero, no solo el interruptor de la pared (el
  interruptor principal, si no sabes cuál es el disyuntor; práctica general), y después llama a
  un electricista calificado, como dice la CPSC arriba. Humo o llamas: que salgan todos, y
  llama a los bomberos.
- **Cualquier persona que haya recibido una descarga eléctrica:** atención médica de inmediato,
  siempre (OSHA).

<!-- made_from f5ab1a Traps -->
## Trampas: frases que engañan

- **Error: “Son solo 120 voltios”.** El curso de la Marina registra muertes con 30 voltios, y el
  ejemplo resuelto de arriba muestra que 120 voltios sobre la piel mojada hacen pasar una
  corriente que puede detener la respiración. A 220 voltios es casi el doble de esa corriente.
- **Error: “El disyuntor cortará la corriente”.** Un disyuntor se abre con amperios; una persona muere con
  miliamperios.
- **Error: “Con un fusible más grande dejará de quemarse”.** Nunca lo pongas: el fusible deja de
  quemarse, pero en su lugar se sobrecalienta el cable.
- **Error: “El cable blanco es seguro”.** (El blanco es el neutro de Estados Unidos; en China
  continental es azul claro, y vale lo mismo.) Nunca lo supongas. Un cable blanco lleva la
  corriente de vuelta siempre que algo del circuito está funcionando, y un error puede dejarlo
  vivo, como en el caso de los 277 voltios de NIOSH. Trata todos los cables como vivos hasta
  que los haya probado alguien con formación.
- **Error: “El interruptor está apagado”.** Un interruptor puede estar mal conectado. NIOSH cuenta el
  caso de una persona que reparaba sistemas de calefacción y murió por un interruptor de
  palanca que dejaba pasar la electricidad en la posición de “apagado”. Un interruptor es un
  control, no una prueba.
- **Error: “Llevo suelas de goma”.** NIOSH: “Los zapatos tenis no te protegerán de los peligros
  eléctricos”.
- **Error: “Tiene GFCI (o diferencial), así que no puedo recibir una descarga”.** Sí puedes: no te
  protege entre dos cables, y tampoco si el GFCI ha fallado sin que nadie lo haya probado.
- **Error: “Sirve cualquier extensión”.** Una extensión delgada con una carga grande convierte la
  corriente en calor y desperdicia voltaje que la herramienta necesitaba.

<!-- made_from 372ccb How the game models it -->
## Cómo lo representa el juego

El juego representa la electricidad como lo haría alguien de ingeniería al calcular el tamaño
de los cables, y nada en él puede darte una descarga.

- **Elegir el tamaño de un cable en la página Construcción.** Cuando conectas dos máquinas con
  una línea eléctrica, la comprobación Conductos de la sección Viabilidad calcula la corriente
  como lo hace esta guía: los vatios divididos por los voltios, a 120 voltios fijos. Toma la
  resistencia del cobre por metro, cuenta la ida y la vuelta de la línea sobre la distancia en
  línea recta entre las dos máquinas, y calcula el voltaje que se pierde. Una línea pasa cuando
  su corriente es como máximo el 80 % de la capacidad nominal del cable y pierde como máximo el
  3 % del voltaje; recibe una advertencia hasta la capacidad nominal completa o el 5 %; y falla
  más allá de cualquiera de los dos límites, o si el voltaje nominal del cable es menor que 120
  voltios. Puedes dejar una línea en “auto”, que elige el cable más ligero del catálogo que
  pasa, incluido el superconductor (mira más abajo), o fijar un cable y ver si aguanta. La
  comprobación es `check_cable` en `crates/humanity-core/src/utilities.rs`, y se llama desde
  `crates/humanity-ship/src/machines.rs`.
- **Los cables de cobre son reales.** El catálogo de `data/piping/pipe_materials.ron` tiene
  cobre de calibre 14, 12 y 10 a 15, 20 y 30 amperios para la casa, uno industrial de calibre 6
  a 55 amperios, y un superconductor a temperatura ambiente, que sus datos describen como una
  mejora para la parte avanzada del juego y que nadie ha fabricado todavía en la vida real
  (conocimiento general). Las cifras de resistencia del juego coinciden con la tabla del
  National Bureau of Standards de arriba a 20 °C (comparación nuestra), y sus parejas de 15 y
  20 amperios para el cobre de calibre 14 y 12 son las que da el folleto de la CPSC sobre las
  instalaciones de aluminio para los circuitos de una casa.
- **Un ejemplo resuelto con los números del juego.** Una máquina de 1000 vatios consume 8.3
  amperios. A veinte metros de su fuente, con calibre 14, pierde 2.8 voltios, el 2.3 %: pasa.
  Muévela a 40 metros y el calibre 14 pierde el 4.6 %, una advertencia, así que “auto” elige en
  su lugar el calibre 12, que pierde el 2.9 %. Una máquina de 3000 vatios consume 25 amperios,
  más que la capacidad nominal del calibre 14 o del 12, así que falla con cualquiera de los
  dos; con calibre 10 está dentro de la capacidad nominal de 30 amperios pero por encima del
  límite del 80 %, una advertencia, así que en una línea corta “auto” elige el calibre 6
  industrial. (Cálculos nuestros, según la regla del juego.)
- **La simulación eléctrica en marcha cuenta vatios.** Mientras juegas, cada circuito conectado
  equilibra los vatios que producen sus generadores con los que usan sus máquinas, y sus
  baterías se llenan y se vacían en vatios-hora (`crates/humanity-systems/src/electrical.rs`).
  La línea Electricidad del HUD (los datos que ves en pantalla mientras juegas) muestra la
  producción, el consumo y la diferencia en vatios, y su línea Batería, la carga en kWh y las
  horas que duraría. En el modo predeterminado del soporte vital, Suministro de la estación, el
  reactor de la nave cubre lo que falte; en el modo Realista, un circuito que no puede con su
  carga apaga sus máquinas, primero las opcionales y al final las críticas.

Lo que el juego deja fuera, para que no saques de él una idea equivocada: no hay corriente a
través de un cuerpo ni descargas, quemaduras o arcos; no hay corriente alterna, frecuencia ni
voltaje de pico; no hay circuitos de 240 voltios; no hay tierra, disyuntores, fusibles, GFCI ni
AFCI; y un cable que no pasa la comprobación es solo una línea fallida en un informe, nunca un
cable caliente o en llamas. La resistencia nunca cambia con la temperatura. Hay código para los
daños por rayos en `crates/humanity-systems/src/disasters.rs`, pero no se ejecuta en el juego.

El superconductor tampoco se reserva para más adelante. La página Construcción ofrece un botón
que pasa todas las líneas eléctricas a superconductor ahora mismo, y cuando ningún cable de
cobre pasa en una línea, “auto” elige el superconductor mientras el informe sigue diciendo que
eligió cobre. Así que una línea larga y muy cargada, que ningún cable real podría llevar, pasa
la comprobación: 3000 vatios a lo largo de 60 metros es una de ellas, donde hasta el calibre 6
pierde el 3.2 %, una advertencia (cálculo nuestro, según la regla del juego). Lo que elige el
cable es `lightest_cable_for` en `crates/humanity-core/src/utilities.rs`, y el botón está en
`src/gui/pages/construction.rs`.

<!-- made_from 4851b0 You own this when -->
## Dominas esto cuando

- Puedes decir qué mide cada uno: voltios, amperios, ohmios y vatios, y pasar de unos a otros
  con la ley de Ohm y potencia = voltios x amperios.
- Puedes calcular, a partir de una etiqueta, cuántos amperios consume un aparato, cuántos
  vatios puede llevar un circuito de 15 amperios y con cuánto de eso contar para una carga que
  funciona durante horas.
- Nunca conectas un calefactor portátil a una extensión ni a una regleta.
- Puedes explicar por qué la piel mojada convierte un cosquilleo en una corriente mortal, y por
  qué “son solo 120 voltios” es falso.
- Conoces las cuatro cosas que deciden qué tan mala es una descarga: cuánta corriente, por qué
  camino, durante cuánto tiempo y con qué frecuencia.
- Puedes explicar por qué el doble de corriente significa el cuádruple de calor, y por qué se
  calientan una extensión larga y delgada, una extensión enrollada y una conexión floja.
- Sabes que los disyuntores y los fusibles protegen los cables y los GFCI protegen a las
  personas, y qué cosas no puede hacer un GFCI.
- Nunca confías en el color de un cable ni en la posición de un interruptor en lugar de un
  probador.
- No tocarías a alguien que está recibiendo una descarga, y sabes qué hacer en vez de eso,
  también cuando la persona está tocando un cable del tendido eléctrico.

<!-- made_from ceb763 Sources -->
## Fuentes

Agrupadas según la clase de autoridad que es cada una. Todas las fuentes de aquí, menos una,
son obras del gobierno federal de Estados Unidos, y su propio texto está en el dominio público;
la de Hong Kong aparece por separado y se cita por los hechos. Los documentos se leyeron el 4
de octubre de 2026; las normas se leyeron en el texto del eCFR (el código electrónico de normas
federales) vigente el 1 de octubre de 2026.

### Gobierno de Estados Unidos (dominio público)

- US Navy. *Navy Electricity and Electronics Training Series, Module 1, Introduction to Matter,
  Energy, and Direct Current* (Módulo 1, Introducción a la materia, la energía y la corriente
  continua), NAVEDTRA 14173, septiembre de 1998, Distribution Statement A, aprobado para su
  difusión pública (la corriente como un movimiento dirigido de electrones; el amperio como un
  culombio por segundo; la comparación con el tanque de agua para una diferencia de potencial;
  el ohmio; las cuatro cosas de las que depende la resistencia de un conductor; la ley de Ohm;
  la potencia es igual al voltaje por la corriente; el vatio-hora y el kilovatio-hora; un
  caballo de fuerza como 746 vatios; la corriente, y no el voltaje, como medida de la
  intensidad de una descarga; cerca de 1, 10 y 100 miliamperios a 60 hercios; la resistencia
  del cuerpo de solo 300 ohmios en condiciones desfavorables; muertes registradas desde 30
  voltios). Copia alojada en la colección NEETSModules del Internet Archive; partes de su capa
  de texto usan una codificación de letra desplazada y se descifraron antes de leerlas.
  https://archive.org/details/NEETSModules
- US Navy. *Navy Electricity and Electronics Training Series, Module 2, Introduction to
  Alternating Current and Transformers* (Módulo 2, Introducción a la corriente alterna y los
  transformadores), NAVEDTRA 14174, septiembre de 1998, Distribution Statement A (el suministro
  nominal de las casas de Estados Unidos, de 120 voltios a 60 Hz, dado en una pregunta de
  ejercicio; el valor eficaz o rms como el equivalente en calor de la corriente continua; el
  pico como 1.414 veces el valor eficaz). La misma colección.
  https://archive.org/details/NEETSModules
- National Bureau of Standards. *Copper Wire Tables* (Tablas de cables de cobre), Handbook 100,
  publicado el 21 de febrero de 1966 (tablas 5, 6 y 11: resistencia del cobre recocido estándar
  por American Wire Gauge, en ohmios por cada 1000 pies y por kilómetro, de 0 a 200 °C). El
  National Bureau of Standards es ahora el National Institute of Standards and Technology.
  https://nvlpubs.nist.gov/nistpubs/Legacy/hb/nbshandbook100.pdf
- National Institute of Standards and Technology. Valor CODATA, carga elemental, valores
  recomendados CODATA de 2022 (1.602 176 634 x 10^-19 culombios, exacto).
  https://physics.nist.gov/cgi-bin/cuu/Value?e
- Occupational Safety and Health Administration. *Controlling Electrical Hazards* (Controlar
  los peligros eléctricos), OSHA 3075, 2002 (revisado) (conductores y aislantes, la tierra, el
  aire en un arco o un rayo; el agua y la piel; las cuatro formas en que el cuerpo completa un
  circuito; los cuatro factores de una descarga; la tabla de los efectos de una corriente que
  pasa de la mano al pie durante 1 segundo, que OSHA atribuye a W. B. Kouwenhoven, “Human
  Safety and Electric Shock” (La seguridad humana y la descarga eléctrica), Instrument Society
  of America, 1968, dada aquí con otras palabras; las quemaduras como la lesión más común
  relacionada con las descargas y sus tres clases; quedarse “pegado”, las ampollas y “Bajo
  voltaje no significa bajo peligro”; las lesiones internas ocultas y la ayuda médica de
  emergencia; la electricidad estática; los colores de los cables; la conexión a tierra del
  sistema y de los equipos como medida secundaria; los fusibles y los disyuntores protegen los
  conductores y los equipos; los GFCI con 5 miliamperios en 1/40 de segundo; los dispositivos
  contra fallas de arco). https://www.osha.gov/sites/default/files/publications/osha3075.pdf
- Occupational Safety and Health Administration. *Hand and Power Tools* (Herramientas manuales
  y eléctricas), OSHA 3080, 2002 (revisado) (una descarga puede causar una caída desde una
  escalera o una superficie elevada).
  https://www.osha.gov/sites/default/files/publications/osha3080.pdf
- Occupational Safety and Health Administration. 29 CFR 1910.334(c)(1) (solo las personas
  calificadas pueden hacer pruebas en circuitos o equipos eléctricos).
  https://www.ecfr.gov/current/title-29/subtitle-B/chapter-XVII/part-1910/subpart-S/section-1910.334
- Occupational Safety and Health Administration. *Working Safely Around Downed Electrical
  Wires* (Trabajar con seguridad cerca de cables eléctricos caídos), hoja informativa, DOC
  FS-3941, febrero de 2018 (nunca te acerques a un cable eléctrico caído o derribado; un cable
  caído puede electrocutarte si lo tocas o si tocas el suelo cercano).
  https://www.osha.gov/sites/default/files/downed_electrical_wires.pdf
- National Institute for Occupational Safety and Health. *Electrical Safety: Safety and Health
  for Electrical Trades, Student Manual* (Seguridad eléctrica: seguridad y salud en los oficios
  eléctricos, manual del estudiante), DHHS (NIOSH) Publication 2009-113 (reemplaza a la
  2002-123), abril de 2009 (ropa mojada, humedad y transpiración; tocar las tuberías de agua
  conectadas a tierra; los cables negros y rojos por lo general a 120 voltios y los blancos a
  0; el cable de 240 voltios; la lámpara de 277 voltios con un cable blanco vivo; el
  interruptor de la calefacción conectado de modo que dejaba pasar la electricidad estando
  apagado; la tabla de descargas, para corrientes que duran un segundo a los voltajes típicos
  de una casa, con 15 amperios como la sobrecorriente más baja con la que se abre un fusible o
  un disyuntor típico; 100 mA durante 3 segundos frente a 900 mA durante 0.03 segundos; un
  taladro eléctrico pequeño que usa 30 veces la corriente que mata; la resistencia de la piel
  seca y mojada, y el contacto con más presión o más superficie, que la reduce; las corrientes
  por el corazón o el sistema nervioso como las más peligrosas, y de las manos a los pies; las
  explosiones de arco, su temperatura, su onda de presión y el metal fundido, muchas veces por
  una falla del equipo; hasta una descarga leve que causa una caída; las sobrecargas como una
  causa importante de incendios; cuanto más grande el número del calibre, más delgado el cable;
  la corriente de arranque de los motores, hasta el 200 %; la caída de voltaje en las
  extensiones largas y el calibre y el largo que indica el fabricante; los disyuntores según el
  grosor del cable; los dispositivos de sobrecorriente no protegen a las personas, 20 mA a
  través del pecho; el fusible de 30 amperios en un circuito de 20 amperios; los GFCI con 4 a
  6 mA, la descarga que se siente de todos modos y su límite de línea a línea; quitarse las
  joyas cerca de corrientes altas; tomar mediciones como trabajo cerca de partes con tensión;
  comprobar que los circuitos están sin tensión, a cargo de una persona calificada; los
  primeros auxilios; los zapatos tenis). Leído en una copia alojada en safety.duke.edu y en el
  PDF de los propios CDC, obtenido con un lector de páginas porque cdc.gov rechaza las
  descargas automáticas; las palabras citadas aquí están en los dos.
  https://www.cdc.gov/niosh/docs/2009-113/pdfs/2009-113.pdf
- US Consumer Product Safety Commission. *Home Electrical Safety Checklist* (Lista de revisión
  de seguridad eléctrica del hogar), Publication 513, julio de 2008, preparada por el personal
  de la CPSC (las extensiones enrolladas atrapan el calor; extensiones debajo de alfombras y
  muebles; demasiada corriente calienta los cables, una extensión, un enchufe o un
  tomacorriente tibio; las extensiones de calibre 16 y 1375 vatios; los tomacorrientes tibios y
  las conexiones flojas; la capacidad equivocada de un fusible; los AFCI y probarlos cada mes).
  https://www.cpsc.gov/s3fs-public/513.pdf
- US Consumer Product Safety Commission. *Repairing Aluminum Wiring* (Reparar instalaciones de
  aluminio), Publication 516, junio de 2011 (una escasez de cobre a mediados de la década de
  1960; las casas de antes de 1965, con poca probabilidad de tener circuitos de aluminio, y el
  cable instalado entre 1965 y mediados de la década de 1970, posiblemente de aluminio; el
  deterioro que aumenta la resistencia de las conexiones y causa sobrecalentamiento; las casas
  de antes de 1972, con 55 veces más probabilidades de que una conexión de un tomacorriente
  llegue a “condiciones de peligro de incendio”; las señales de advertencia, y las conexiones
  que están fallando, que rara vez dan alguna; una reparación permanente recomendada para las
  instalaciones que todavía no se han corregido; cobre de calibre 14 y 12 para circuitos de 15
  y 20 amperios; “NO INTENTES HACERLO POR TU CUENTA”). https://www.cpsc.gov/s3fs-public/516.pdf
- US Consumer Product Safety Commission. *What Is a GFCI?* (¿Qué es un GFCI?), Publication 099,
  impresa con el código 092010 (apenas 0.006 amperios; diseñado para actuar antes de que la
  electricidad pueda afectar los latidos de tu corazón; prueba mensual).
  https://www.cpsc.gov/s3fs-public/099_0.pdf
- United States Fire Administration. *Portable Heater Fire Safety* (Seguridad contra incendios
  con calefactores portátiles), volante, sin fecha (enchufa los calefactores portátiles
  directamente en los tomacorrientes de la pared, nunca en una extensión ni en una regleta).
  https://www.usfa.fema.gov/downloads/pdf/publications/portable_heater_fire_safety_flyer.pdf
- National Weather Service. How Powerful Is Lightning? (¿Qué tan potente es un rayo?), sin
  fecha (unos 300 millones de voltios y 30 000 amperios en un rayo típico, frente a la
  corriente de una casa, de 120 voltios y 15 amperios).
  https://www.weather.gov/safety/lightning-power

### Otro gobierno, citado por los hechos

- Hong Kong, Electrical and Mechanical Services Department (Departamento de Servicios
  Eléctricos y Mecánicos). Una comparación de los colores de los cables en distintos lugares,
  sin fecha, en chino (China continental, norma GB 7947: los conductores vivos, por lo general
  amarillo, verde y rojo; el neutro, azul claro; el conductor de protección, verde y amarillo),
  leída el 23 de diciembre de 2026.
  https://www.emsd.gov.hk/filemanager/sc/content_543/cable%20colour%201.DOC

### Dentro de este proyecto

- La comprobación de cables: `check_cable` y `lightest_cable_for` en
  `crates/humanity-core/src/utilities.rs`, que ejecuta la comprobación Conductos en
  `crates/humanity-ship/src/machines.rs` (120 voltios fijos; los límites del 80 %, el 3 % y el
  5 %) y que se muestra en la sección Viabilidad y en el selector de cables de la página
  Construcción (`src/gui/pages/construction.rs`, donde también está el botón que pasa todas las
  líneas eléctricas al superconductor). El catálogo de cables:
  `data/piping/pipe_materials.ron`.
- La simulación eléctrica en marcha: `crates/humanity-systems/src/electrical.rs`, con lo que
  aporta el reactor de la nave en `crates/humanity-systems/src/ship_power.rs`; las líneas
  Electricidad y Batería del HUD en `src/gui/pages/hud.rs`; el ajuste del soporte vital en
  `src/config.rs`. Los daños por rayos que no se usan:
  `crates/humanity-systems/src/disasters.rs` (su `DisasterSystem` no está registrado en el
  ejecutor de sistemas del juego).
- [Hasta dónde llega tu trabajo eléctrico](/library#where-your-electrical-work-stops),
  [Averiguar por qué algo dejó de funcionar](/library#working-out-why-something-broke), [Herramientas
  eléctricas](/library#power-tools), [Tu primera energía solar](/library#first-solar-power),
  [Baterías y almacenamiento](/library#batteries-and-storage), [Cómo tratar quemaduras](/library#treating-burns), [Techos y cómo evitar que entre el
  agua](/library#roofs-and-keeping-water-out) y [Cómo leer el
  clima](/library#reading-the-weather).

### Señalado en el texto como cálculo, física general, práctica general o explicación nuestra, sin fuente

- Todos los cálculos resueltos: los electrones por segundo en un amperio, la corriente a través
  de la piel seca, mojada y de 300 ohmios, los amperios a partir de los vatios, el circuito de
  1800 vatios y el calefactor con el microondas, la extensión eléctrica, las 750 veces entre un
  disyuntor y una corriente mortal, el pico de 170 voltios, la batería de 12 voltios y los
  ejemplos del juego, incluidos los 3000 vatios a lo largo de 60 metros.
- No contar con más del 80 % de la capacidad nominal de un circuito para una carga que funciona
  durante horas (práctica general entre electricistas, no citada de ningún código), y por qué
  un calefactor en una extensión es el peor caso.
- Que un cable blanco lleva la corriente de vuelta mientras el circuito está en uso (física
  general); que ver cómo se hace una vez no es formación.
- No acercarse a una persona que está tocando un cable caído o aéreo y llamar a la compañía
  eléctrica (interpretación nuestra de la hoja informativa de OSHA sobre cables caídos, escrita
  para trabajadores, aplicada a un rescate).
- Que nadie ha fabricado todavía un superconductor a temperatura ambiente (conocimiento
  general), y cómo la elección automática del juego recurre a él (interpretación nuestra del
  código).
- Que el calor en un cable crece con el cuadrado de la corriente (álgebra a partir de las dos
  fórmulas que da el curso de la Marina), y la lectura de la tabla del cobre (un paso de dos
  calibres, el efecto de los 75 °C).
- Por qué el calor escapa de una extensión suelta y no de una enrollada, por qué una conexión
  floja calienta un solo punto, por qué un cable vivo es peligroso para cualquiera que toque un
  objeto conectado a tierra, y por qué un GFCI no puede ver una descarga de línea a línea.
- Que un voltaje se da entre dos puntos, muchas veces un cable y la tierra (con nuestras
  palabras, lo que señala el curso de la Marina).
- El pájaro en un cable eléctrico, y un anillo o una llave de tuercas entre los bornes de una
  batería.
- Que la mayoría de los demás países dan a las casas entre 220 y 240 voltios, y que entre dos
  cables vivos en China continental hay 380 voltios; que el interruptor de seguridad de muchos
  de ellos es de 30 mA y es posible que no se dispare con menos; las áreas de los cables en
  milímetros cuadrados, las medidas de las tiendas y tomar la medida siguiente hacia arriba; lo
  que puede consumir un motor al arrancar o mientras está trabado; y el marrón y el azul en el
  cordón de un aparato.
- Dejar de usar un tomacorriente tibio y apagar su disyuntor antes de que llegue el
  electricista; el interruptor principal cuando no sabes cuál es el disyuntor.
- Que los arcos son una de las razones por las que el interior de un tablero eléctrico es
  trabajo de electricista, y la comparación de los cables del juego con la tabla del cobre.
