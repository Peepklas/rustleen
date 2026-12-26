# Qué se probó y qué falta

## Lo que se probó

La versión 1.0.0, en Wine, que imita a Windows:

- Se tocó cada control de los ajustes y del editor de widgets. En cada uno se comprobó que el cambio se guarda, se deshace y se rehace.
- Se usó al azar, con clics y teclas mezclados con avisos de Windows.
- Se le dieron archivos, imágenes y respuestas de internet dañados a propósito.
- Se instaló encima de la versión anterior, y se quitó.

Las versiones anteriores se revisaron además en Wine con pantallas de 1366 × 768 a 2560 × 1600, una vertical, y escalas de 100 % a 200 %. En un PC con Windows 11 y dos pantallas de distinta escala se revisaron:

- Los logos de 343 páginas de verdad: 333 entregaron alguno, y 287 uno de 48 puntos o más.
- Los íconos de las 168 apps instaladas.
- Los avisos de Windows, simulados: volumen, parlantes, dormir y despertar, tema, monitores y reinicios del Explorador. La memoria y los recursos no crecieron.
- El dólar, el uso del equipo, la velocidad de internet y la portada de Spotify en pausa.

## Lo que falta

Nadie lo ha comprobado en un Windows de verdad. Si te toca alguno, [cuenta cómo te fue](https://github.com/Peepklas/rustleen/issues/new/choose):

- Todo, en Windows 10.
- Cuánto procesador y memoria usa. Las mejoras de la 0.6.4 se midieron en Wine: sirven para compararla con la anterior, no para saber cuánto usa en un PC.
- El clima. En el PC de prueba el servicio no entregó el pronóstico y no se alcanzó a saber por qué. Esta versión pregunta de dos formas distintas y muestra el motivo si falla.
- Que se vuelva a abrir sola después de un error, y que recupere unos ajustes dañados.
- Que el fondo animado vuelva cuando la tarjeta de video se reinicia.
- La portada del navegador, y la de Spotify mientras suena.
- Que los fondos queden detrás de los íconos del escritorio, y que Wallpaper Engine obedezca.
- Que los widgets sigan a la vista al mostrar el escritorio con Win+D.
- Que las ondas sigan la música.
- El cambio de tamaño de un widget al pasarlo a una pantalla con otra escala.
- Que las fotos del celular salgan derechas.
