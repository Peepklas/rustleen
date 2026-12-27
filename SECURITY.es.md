# Seguridad

[English](SECURITY.md) · **Español** · [Português](SECURITY.pt-BR.md)

## Avisar de una falla

Si encuentras algo que permita dañar un equipo o leer datos de otra persona, no lo publiques en los issues. Avísalo en privado con [este formulario](https://github.com/Peepklas/rustleen/security/advisories/new) y cuenta:

- qué versión usas (sale al final de la página General);
- cómo se repite, paso a paso;
- qué podría lograr alguien con eso.

Los errores comunes van en los [issues](https://github.com/Peepklas/rustleen/issues/new/choose).

Este es un proyecto de una sola persona, así que no hay un plazo asegurado para responder. Las correcciones salen en la última versión: las anteriores no se arreglan.

## Qué lee la app

Para funcionar mira qué ventanas tienes abiertas y sus títulos, qué está sonando, el volumen, la batería, la red y cuánto procesador, memoria y disco se usa. Nada de eso sale de tu equipo.

No lee lo que escribes en otros programas. Tampoco tiene cuentas, publicidad ni estadísticas de uso. En la [sección Privacidad](README.es.md#privacidad) está todo lo que pide a internet.

## Cómo se protege

- **Sin permisos especiales.** No pide ser administrador. El programa y sus ajustes quedan solo en la cuenta de quien la instala, y al quitarla se borran.
- **Internet.** Cada pedido tiene un máximo de tiempo y de tamaño. La app no entrega tus credenciales de Windows a ninguna página, y no obedece a una página pública que intente mandarla a un equipo de tu red.
- **Imágenes.** Los dibujos SVG se leen con un lector propio, que no ejecuta programas ni abre archivos de afuera. Las imágenes demasiado grandes se rechazan antes de abrirlas.
- **Configuraciones de otras personas.** Antes de cargar una, la app dice a qué páginas se van a conectar sus widgets. Si no la guardaste tú, se carga sin accesos a programas, archivos ni aparatos de tu red.
- **Bibliotecas.** El programa carga las de Windows solo desde su carpeta, para que nadie pueda ponerle una falsa al lado.
- **Dependencias.** Lo único ajeno que va en el programa es la biblioteca estándar de Rust y las de Microsoft para hablar con Windows. Cada semana, y cada vez que cambian, se revisa si alguna tiene una falla conocida.
- **Descargas.** GitHub arma cada versión a partir de este código y deja una constancia firmada. En el [README](README.es.md#comprobar-la-descarga) está cómo comprobarla.

## Qué no cubre

- Los ajustes, las notas y las tareas se guardan como texto sin cifrar. Cualquier programa que uses con tu cuenta los puede leer: no guardes ahí contraseñas.
- La app todavía no tiene firma digital, así que Windows no puede decirte quién la hizo.
- Un widget con `{dato}` se conecta a la dirección que elijas. Esa página puede ver tu dirección de internet, como cualquiera que visites.
