# Qué se probó y qué falta

[English](PRUEBAS.en.md) · **Español** · [Português](PRUEBAS.pt-BR.md)

## En Windows de verdad

Con cada cambio, GitHub la usa en tres equipos: Windows 11 (en un procesador ARM), Windows Server 2025, que comparte su base con Windows 11, y Windows Server 2022, que la comparte con Windows 10. Ahí se comprueba que:

- se instala, se actualiza estando abierta, y al quitarla no deja archivos, accesos ni registro;
- se ven la barra, el dock y los widgets, también al mostrar el escritorio con Win+D;
- el fondo animado queda detrás de los íconos;
- llegan el clima y el dólar;
- recupera unos ajustes dañados, y vuelve a abrirse aunque se haya cerrado recién;
- quieta, con seis widgets, usa menos del 1 % de un núcleo del procesador. La memoria anduvo entre 6 y 16 MB. En un PC con dos pantallas se ha visto cerca de 30 MB.

En un PC con Windows 11 y dos pantallas de distinta escala se revisaron además, con versiones anteriores:

- Los logos de 343 páginas: 333 entregaron alguno, y 287 uno de 48 puntos o más.
- Los íconos de las 168 apps instaladas.
- Los avisos de Windows, simulados: volumen, parlantes, dormir y despertar, tema, monitores y reinicios del Explorador. La memoria y los recursos no crecieron.
- La velocidad de internet y la portada de Spotify en pausa.

## En un simulador

En Wine, que imita a Windows:

- Se tocó cada control de los ajustes y del editor de widgets. En cada uno se comprobó que el cambio se guarda, se deshace y se rehace.
- Se usó al azar, con clics y teclas mezclados con avisos de Windows.
- Se le dieron archivos, imágenes y respuestas de internet dañados a propósito.
- Se revisó con pantallas de 1366 × 768 a 2560 × 1600, una vertical, y escalas de 100 % a 200 %.
- Se recorrieron los ajustes, el editor de widgets y los menús en español, inglés y portugués, para ver que cada texto quepa en su lugar. También se cambió de idioma con la app abierta.

## Lo que falta

Los equipos de GitHub no tienen tarjeta de video, sonido ni batería, así que esto no se ha comprobado. Si te toca alguno, [cuenta cómo te fue](https://github.com/Peepklas/rustleen/issues/new/choose):

- Todo, en un Windows 10 de verdad.
- Cuánto exigen los fondos animados a una tarjeta de video.
- Que el fondo vuelva cuando la tarjeta de video se reinicia, y que Wallpaper Engine obedezca.
- Que se vuelva a abrir sola después de un error.
- La portada del navegador, y la de Spotify mientras suena.
- Que las ondas sigan la música.
- El cambio de tamaño de un widget al pasarlo a una pantalla con otra escala.
- Que las fotos del celular salgan derechas.
