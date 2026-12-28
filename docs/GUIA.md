# Guía de uso

[English](GUIA.en.md) · **Español** · [Português](GUIA.pt-BR.md)

- [Personalizar](#personalizar)
- [Idioma](#idioma)
- [Barra y dock](#barra-y-dock)
- [Widgets](#widgets)
- [Música y portadas](#música-y-portadas)
- [Imágenes de las apps](#imágenes-de-las-apps)
- [Fondos](#fondos)
- [Con Seelen UI](#con-seelen-ui)
- [Guardar y compartir tu estilo](#guardar-y-compartir-tu-estilo)
- [Si algo falla](#si-algo-falla)
- [Lo que no hace](#lo-que-no-hace)

## Personalizar

Al abrir la app aparecen los ajustes. También se llega con el clic derecho en la barra, en el dock o en un widget. Los cambios se ven al momento, y **Deshacer** (Ctrl+Z) sirve para todos.

| Pestaña | Qué se cambia |
| --- | --- |
| Apariencia | 12 estilos listos, modo claro u oscuro, colores, letra, esquinas y bordes |
| Barra | Qué elementos lleva, en qué lado y en qué orden; arriba o abajo; en islas, completa o sin fondo; textos propios; fecha y hora |
| Dock | Abajo o a los lados, tamaño, espacios, transparencia, cuánto crece al pasar el mouse, la marca de las apps abiertas y la imagen de cada app |
| Widgets | Agregar de la galería, cambiar los puestos o armar uno propio |
| Fondo | Animados, tus fotos y videos, o Wallpaper Engine |
| General | Partir con Windows, el idioma, en qué pantallas se ve, guardar o cargar la configuración, avisar de un error y cerrar la app |

La barra y el dock se pueden apagar por separado, por ejemplo para usar solo los widgets.

## Idioma

RUSTLEEN viene en español, inglés y portugués. Parte en el idioma de Windows, y se cambia en General > **Idioma**. El cambio se ve al momento.

- Los widgets de la galería salen en el idioma elegido. Los que ya tienes en el escritorio no cambian: son tuyos, y dicen lo que tú escribiste.
- Las fechas, los nombres de los días y los números siguen la costumbre de cada idioma.
- Si tu Windows está en otro idioma, la app parte en inglés.

## Barra y dock

| Dónde | Acción | Resultado |
| --- | --- | --- |
| Dock | Clic en una app | La abre, la trae al frente o la minimiza |
| Dock | Clic con el botón del medio | Abre otra ventana |
| Dock | Arrastrar un ícono | Cambia el orden |
| Dock | Clic derecho en una app | Sus ventanas, fijar, quitar, cambiar la imagen y cerrar |
| Barra | Clic en **RAM** | Compara con Seelen UI |
| Barra | Rueda o clic en el volumen | Lo cambia, o abre el panel rápido |
| Barra | Rueda o clic en los escritorios virtuales | Pasa al de al lado |
| Teclado | Alt + Espacio | Abre el buscador de apps |

Si eliges que se escondan, aparecen al llevar el mouse a su borde de la pantalla. Desde ahí mismo ya se puede hacer clic, sin tener que apuntarle al ícono. No salen encima de un juego o un video a pantalla completa.

## Widgets

La galería trae 23 listos: relojes, clima, música, portada, calendario, estado del equipo, batería, notas, tareas, accesos directos, fotos, cuenta regresiva, dólar y otros. Un clic lo pone en el escritorio.

En el escritorio:

- Se mueven arrastrándolos, y se pegan a los bordes y entre ellos.
- Se agrandan desde el punto que aparece en la esquina al pasar el mouse.
- En las notas y las tareas se escribe directamente. Las listas largas bajan con la rueda del mouse.
- Con el clic derecho se personalizan, se duplican, se dejan encima de las ventanas o se quitan.

Cada widget está hecho de piezas, así que cualquiera se puede desarmar en el editor. Con **En blanco** se arma uno desde cero con 15 tipos de pieza: texto, barra, anillo, gráfico, imagen, forma, reloj, calendario, clima, pronóstico, ondas de música, botón, nota, tareas y accesos.

Los textos aceptan datos que cambian solos, como `{hora}`, `{temperatura}` o `{cpu}`. El editor los ofrece con un clic. El dato `{dato}` se lee de donde quieras:

- Una dirección de internet. Si responde en JSON, se indica qué parte tomar, como `rates.CLP`.
- Un archivo de texto del equipo. El widget cambia pocos segundos después de guardarlo.

Los nombres de los datos se escriben igual en los tres idiomas:

| Dato | Qué muestra |
| --- | --- |
| `{hora}` | Hora |
| `{fecha_larga}` | Fecha completa |
| `{saludo}` | Saludo |
| `{usuario}` | Tu nombre |
| `{temperatura}` | Temperatura |
| `{cpu}` | Procesador |
| `{cancion}` | Canción |
| `{dato}` | Dato de internet |
| `{hora_segundos}` | Hora con segundos |
| `{h}` | Solo la hora |
| `{min}` | Minutos |
| `{seg}` | Segundos |
| `{ampm}` | AM o PM |
| `{fecha}` | Fecha corta |
| `{dia_semana}` | Día de la semana |
| `{dia}` | Número del día |
| `{mes}` | Mes |
| `{año}` | Año |
| `{artista}` | Artista |
| `{clima}` | Cómo está el tiempo |
| `{sensacion}` | Sensación térmica |
| `{maxima}` | Máxima |
| `{minima}` | Mínima |
| `{lluvia}` | Probabilidad de lluvia |
| `{humedad}` | Humedad |
| `{ciudad}` | Ciudad |
| `{ram}` | Memoria |
| `{ram_usada}` | Memoria usada |
| `{disco}` | Disco |
| `{disco_libre}` | Disco libre |
| `{bajada}` | Bajada |
| `{subida}` | Subida |
| `{bateria}` | Batería |
| `{volumen}` | Volumen |
| `{encendido}` | Tiempo encendido |
| `{faltan_dias}` | Días que faltan |

## Música y portadas

El dock, los widgets y la barra muestran la portada de lo que suena, con el ícono del reproductor en una esquina. Sirve con Spotify, con el navegador y con cualquier programa que le cuente a Windows lo que está tocando.

- Si hay varios reproductores abiertos, se sigue el que está sonando.
- Al cambiar de canción, la portada se confirma durante unos segundos, porque muchos reproductores entregan primero la anterior.
- Si la canción no tiene portada, en su lugar va el ícono del reproductor.
- Spotify deja de entregarla cuando se abre con la canción en pausa. Por eso la app recuerda la última que vio.
- La tarjeta del dock y los widgets con fondo **Portada** toman sus colores.

## Imágenes de las apps

Cada app, carpeta o página lleva su propia imagen:

- Las páginas llevan su logo, que se le pide a la misma página. Se busca el más nítido de los que ofrezca, también si es un dibujo en SVG.
- Los servicios de Google comparten dirección y piden entrar antes de mostrar algo, así que se usa el logo que Google publica para cada uno.
- Los íconos muy chicos, o que vienen agrandados, van sobre una placa para que no se vean borrosos. La placa es clara u oscura según el ícono, para que se distinga.
- Las apps que se abren a través de otro programa, como los juegos de Steam o las de Overwolf, muestran su propio ícono y no el del programa que las abre.
- Hay páginas que bloquean a los programas y no entregan su logo. Esas quedan con el ícono de tu navegador.
- A cualquiera se le puede poner otra imagen: en Dock > **Tus apps**, con el clic derecho en el dock, o en el editor de los accesos directos. Sirven fotos, íconos y otros programas.

## Fondos

Trae seis fondos animados, con colores y velocidad a elección. También pone tus fotos y videos, y puede manejar Wallpaper Engine si lo tienes instalado. Se pausan cuando una ventana los tapa o al usar la batería.

Van a 30 imágenes por segundo. Los de manchas suaves se dibujan con menos puntos que la pantalla, que se ve igual y exige menos a la tarjeta de video. En un equipo sin tarjeta, o al que le falta su controlador, Windows la imita con el procesador: ahí se dibujan más simples y diez veces por segundo, para no frenar el resto.

## Con Seelen UI

La primera vez lee la configuración de [Seelen UI](https://github.com/eythaann/Seelen-UI), si lo tienes, sin modificarla: las apps fijadas, las medidas del dock, qué se esconde y si la hora lleva AM y PM. Se puede repetir en General > **Traer mis apps y medidas**.

Mientras Seelen UI esté abierto y muestre su barra o su dock, los de RUSTLEEN se esconden para no quedar encima. Se siguen viendo con los ajustes abiertos, para probar los cambios. Se apaga en General.

### Comparar la RAM

1. Deja Seelen UI abierto y espera un minuto a que se estabilice.
2. Aprieta **Comparar RAM** en General.
3. **Copiar resultado** deja las cifras en el portapapeles.

La cifra es la memoria privada en uso, medida igual para ambos. De Seelen UI se cuentan su programa, su servicio y los procesos de WebView2 que dependen de él. No se cuentan los programas que abras desde su dock.

Seelen UI hace más cosas que esta app. Para comparar parejo, deja activos en él solo la barra y el dock.

## Guardar y compartir tu estilo

General > **Guardar en un archivo** guarda los colores, la barra, el dock y los widgets. Si hay notas, tareas, fotos o accesos, pregunta antes: **Sí** los incluye y sirve de respaldo, y **No** los deja fuera para poder compartirlo.

Al cargar un archivo, la app dice a qué páginas se van a conectar sus widgets. Si trae accesos a programas, archivos o aparatos de tu red, pregunta si lo guardaste tú. Si es de otra persona, se carga sin ellos.

## Si algo falla

- **Se dañan los ajustes:** al lado de cada archivo queda una copia de la versión anterior, terminada en `.anterior`. Si el principal no se puede leer, se usa esa.
- **Se cierra por un error:** se vuelve a abrir sola y lo anota en `errores.txt`, junto a los ajustes. Si se cae apenas abierta, o cinco veces seguidas, muestra el error en vez de insistir.
- **Se apaga el fondo animado:** pasa cuando la tarjeta de video se reinicia, por ejemplo al actualizar su controlador. El fondo se vuelve a armar solo. Si no resulta en varios intentos, avisa y queda el de Windows.
- **No aparece el clima:** el widget y los ajustes dicen por qué. Puede ser que no encontró la ciudad, que no hay conexión o que el servicio contestó con un error.

Los ajustes están en `%APPDATA%\RUSTLEEN`. Si el problema sigue, [cuéntalo aquí](https://github.com/Peepklas/rustleen/issues/new/choose).

## Lo que no hace

No trae la bandeja del sistema, el selector de teclado ni un panel de Bluetooth. Tampoco esconde la barra de tareas de Windows: si está a la vista, el dock se ubica encima de ella.
