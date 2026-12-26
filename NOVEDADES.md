# Novedades

## 1.0.0

Primera versión pública. Hasta la 0.6.4 la app se llamaba Barra Nativa: el instalador la reemplaza y conserva los ajustes, los widgets y si partía con Windows.

- Logo nuevo, de metal cromado.
- En General hay un botón para avisar de un error o pedir una mejora, y otro para ver el código.
- Las configuraciones se guardan como `.rustleen`. Las `.barranativa` se siguen pudiendo cargar.
- Antes de cargar una configuración, la app dice a qué páginas se van a conectar sus widgets.

Seguridad:

- Los pedidos a internet tienen un tiempo máximo en total, no entregan credenciales de Windows y no pasan de una página pública a un equipo de tu red.
- Las configuraciones de otras personas solo pueden usar páginas `https`, y se les quitan los accesos a programas, archivos y aparatos de tu red.
- Al guardar una configuración para compartir, se quitan las direcciones que llevan una clave.
- Las imágenes demasiado grandes y los dibujos SVG hechos para trabar la app se rechazan.
- Las bibliotecas de Windows se cargan solo desde su carpeta.
