# Novedades

[English](NOVEDADES.en.md) · **Español** · [Português](NOVEDADES.pt-BR.md)

## 1.3.0

- **Panel rápido propio.** El volumen, internet y la batería de la barra abren un panel de RUSTLEEN, en la pantalla donde hiciste clic. Ahí se mueve el volumen y se elige por qué parlante o audífonos sale el sonido. Si prefieres el de Windows, se cambia en Ajustes > General.
- **Calendario al tocar la hora,** bajo la barra donde hiciste clic. Con la rueda o las flechas pasas de mes.
- **Menús del clic derecho nuevos,** con los colores de la app y un ícono en cada opción.

## 1.2.0

- **Aviso de versión nueva.** Cuando sale una, aparece en los ajustes y en el menú de la barra, con un botón para ir a bajarla. La app pregunta a GitHub una vez al día, no instala nada sola y se puede apagar en Ajustes > General.
- **Escritorios virtuales en la barra.** Un módulo nuevo muestra un punto por cada escritorio virtual de Windows y marca en cuál estás. Con un clic o con la rueda pasas al de al lado. Se agrega en Ajustes > Barra.
- **Buscador de apps.** Con Alt + Espacio se abre un cuadro para escribir parte del nombre de una app y abrirla con Enter. También se puede poner como botón en la barra, y el atajo se cambia o se quita en Ajustes > General.
- **Tiempo antes de esconderse.** Si la barra o el dock se esconden solos, ahora eliges cuántos segundos esperan, en Ajustes > Barra y Ajustes > Dock.
- **Esconder la barra de tareas de Windows.** Una opción nueva en Ajustes > General la quita mientras RUSTLEEN está abierta, y la devuelve al salir.
- **La ventana de ajustes aparece en el dock,** como cualquier otra app abierta. Sirve para volver a ella cuando la barra de tareas de Windows está escondida.
- **Menú Inicio propio.** El botón de inicio abre un menú de RUSTLEEN al centro de la pantalla, con un buscador, tus apps en una cuadrícula con las más usadas primero y, abajo, los botones de ajustes, bloquear, suspender, reiniciar y apagar. Reiniciar y apagar piden un segundo clic. Si prefieres el de Windows, se cambia en Ajustes > General.
- **La tecla Windows abre el menú propio,** en la pantalla donde está el mouse. Las combinaciones como Windows + E siguen igual, y se apaga en Ajustes > General.
- **Aviso de volumen propio.** Al subir o bajar el volumen sale uno con tus colores, en vez del de Windows. Eliges su altura, su lado, su tamaño y cuánto se queda, en Ajustes > General.
- **Sobre el teclado:** para esas dos cosas la app mira las teclas y retiene la de Windows y las de volumen. De cada tecla solo ve si es una de esas: no guarda ni envía lo que escribes. Con las dos opciones apagadas no mira nada.
- **Arreglo:** los fondos de Wallpaper Engine ya no salen repetidos en la lista.
- **Arreglo:** con la ventana de ajustes abierta pero detrás de otra, la barra y el dock vuelven a esconderse. Antes se quedaban a la vista y tapaban las ventanas.
- **Arreglo:** la ventana de ajustes, al maximizarla, queda entre la barra y el dock. Antes la barra le tapaba los botones de cerrar y minimizar.

## 1.1.0

RUSTLEEN ahora viene en español, inglés y portugués.

- Parte en el idioma de Windows, y se cambia en General > **Idioma**. El cambio se ve al momento.
- Los widgets de la galería, las fechas, los números y el clima salen en el idioma elegido.
- En inglés, las fechas con números siguen el orden del país que tenga puesto Windows: 12/26 o 26/12.
- La primera vez, la ciudad del clima se adivina por la zona horaria en muchos más países.
- El idioma no viaja en las configuraciones que se guardan para compartir.

## 1.0.0

Primera versión pública. Hasta la 0.6.4 la app se llamaba Barra Nativa: el instalador la reemplaza y conserva los ajustes, los widgets y si partía con Windows.

- Logo nuevo, de metal cromado.
- En General hay un botón para avisar de un error o pedir una mejora, y otro para ver el código.
- Las configuraciones se guardan como `.rustleen`. Las `.barranativa` se siguen pudiendo cargar.
- Antes de cargar una configuración, la app dice a qué páginas se van a conectar sus widgets.

Arreglos:

- El fondo animado se ve en Windows 11 24H2 y posteriores. Antes quedaba tapado por la foto de Windows.
- El clima llega. Antes podía quedarse en «Sin conexión», porque el servicio mandaba la respuesta de una forma que Windows no entiende.
- Los widgets siguen a la vista al mostrar el escritorio con Win+D.
- La app se abre aunque la hayas cerrado recién.
- En un equipo sin tarjeta de video, el fondo animado usa mucho menos procesador.

Seguridad:

- Los pedidos a internet tienen un tiempo máximo en total, no entregan credenciales de Windows y no pasan de una página pública a un equipo de tu red.
- Las configuraciones de otras personas solo pueden usar páginas `https`, y se les quitan los accesos a programas, archivos y aparatos de tu red.
- Al guardar una configuración para compartir, se quitan las direcciones que llevan una clave.
- Las imágenes demasiado grandes y los dibujos SVG hechos para trabar la app se rechazan.
- Las bibliotecas de Windows se cargan solo desde su carpeta.
