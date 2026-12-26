# Cómo colaborar

Gracias por querer mejorar RUSTLEEN. Para escribir aquí necesitas una cuenta de GitHub, que es gratis.

## Avisar de un error

Mira primero si [ya está avisado](https://github.com/Peepklas/rustleen/issues). Si no, [llena el formulario](https://github.com/Peepklas/rustleen/issues/new/choose): pide la versión, qué pasó y cómo se repite.

Antes de adjuntar una captura o tus ajustes, tapa lo que no quieras mostrar. Ahí se ven tus apps, tus notas y los títulos de tus ventanas, y los issues son públicos.

Si es una falla de seguridad, avísala en privado: en [SECURITY.md](SECURITY.md) está cómo.

## Pedir una mejora

Usa el mismo formulario y cuenta qué quieres lograr, además de cómo te lo imaginas. Se agrega lo que sirva a muchas personas sin volver la app más pesada.

## Enviar un cambio

1. Si es grande, cuéntalo antes en un issue. Así no trabajas en algo que después no se pueda sumar.
2. Haz tu copia del proyecto (*fork*), y ahí el cambio.
3. Revisa que esto termine sin avisos:

   ```
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test -- --test-threads=1
   ```

4. Envía el *pull request*. Explica qué cambia y cómo lo probaste, y agrega una captura si se ve distinto.

Al escribir código:

- Todo va en español: los textos, los nombres y los comentarios.
- No se suman paquetes nuevos sin conversarlo antes. Cada uno es más peso y otra puerta que cuidar.
- La app no espía. No se aceptan cambios que envíen datos de las personas a ninguna parte.
- Lo que venga de internet, o de un archivo de otra persona, puede traer cualquier cosa: ponle un máximo y revísalo antes de usarlo.

En [docs/CODIGO.md](docs/CODIGO.md) está cómo se organiza el programa.

### De quién es lo que envías

Lo que envías sigue siendo tuyo. Al enviarlo confirmas que lo hiciste tú, o que tienes permiso para compartirlo, y aceptas dos cosas:

- que se publique con la misma licencia del proyecto, la [GPL](LICENSE) 3 o posterior;
- que Peepklas, el autor de RUSTLEEN, también pueda publicarlo con otras condiciones, por ejemplo en una tienda de aplicaciones.
