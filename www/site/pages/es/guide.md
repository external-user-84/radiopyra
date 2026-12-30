# RadioPyra – guía de uso

## Instalación

**Windows 10 y 11.** Ejecuta `RadioPyra-<versión>-setup.exe`. No hacen falta permisos de administrador, salvo que elijas instalarlo para todos los usuarios. Mientras el programa no lleve la firma de un editor, Windows puede mostrar una ventana azul con el texto “Windows protegió su PC”: elige “Más información” y luego “Ejecutar de todas formas”.

Versión portátil: descomprime `RadioPyra-<versión>-portable-win64.zip` en cualquier carpeta, por ejemplo en una memoria USB, y abre `radiopyra.exe`. Los ajustes y los favoritos se quedan en la carpeta `data`, junto al programa.

**Linux.** Descarga el archivo `.AppImage`, permite en sus propiedades que se ejecute como un programa y haz doble clic en él. Necesita un sistema con glibc 2.35 o posterior, como Ubuntu 22.04 o Linux Mint 21.

**macOS (procesadores Apple: M1 y posteriores).** Abre el archivo `.dmg` y arrastra RadioPyra a la carpeta Aplicaciones. La primera vez, macOS bloquea el programa porque no lleva una firma reconocida por Apple: ve a Ajustes del Sistema → Privacidad y seguridad y haz clic en “Abrir igualmente”.

## Primer inicio

La ventana “Te damos la bienvenida a RadioPyra” se abre en el idioma del sistema y te pregunta el idioma, la carpeta de grabaciones y qué puede descargar el programa. Si tienes RadioSure en el ordenador, te ofrece importar tus favoritos, tu historial y tus ajustes. Después descarga la base de datos de emisoras, que tarda un momento.

## Buscar y escuchar emisoras

* Empieza a escribir en el campo de arriba: el nombre de una emisora, un género, un país o un idioma. No hace falta poner las tildes.
* El embudo que hay junto al campo contiene los filtros: país, género, idioma, códec, solo favoritos, solo mis emisoras.
* Haz doble clic en una emisora (o pulsa Enter) para escucharla. Haz clic en el título de una columna para ordenar la lista.
* La etiqueta con el códec, por ejemplo “MP3, 192 kbps”, te deja elegir otra dirección de la misma emisora.
* Haz clic en el espectro para ver la carátula de la canción, y otra vez para volver.
* La flecha de la esquina superior derecha pliega la ventana y deja solo el reproductor.
* **Haz clic con el botón derecho** en la ventana para abrir el menú principal con todas las funciones, o en una emisora de la lista para abrir el menú de esa emisora.

Para escuchar una emisora que no está en la base de datos, arrastra a la ventana un archivo `.m3u`, `.pls`, `.asx` o `.url`, o copia su dirección y elige Portapapeles → “Reproducir la URL del portapapeles”. Con “Añadir una emisora” la guardas para siempre.

## Favoritos

El corazón de la parte de abajo abre tus favoritos. Ahí puedes añadir o quitar la emisora que suena, cambiar su lugar en la lista y moverla a un grupo. Al subir o bajar una emisora se desactiva el orden alfabético; puedes volver a activarlo en Opciones → Avanzado, donde también puedes exportar e importar la lista.

## Grabación

El círculo rojo inicia y detiene la grabación. Si no cambias nada, el sonido se guarda tal como lo envía la emisora, dividido en archivos según el título de las canciones y desde el principio de la canción actual. En Opciones → Grabación puedes elegir la carpeta, omitir anuncios y repeticiones o guardar en MP3.

Las emisoras HLS solo se pueden grabar en MP3. La división en canciones funciona cuando la emisora envía los títulos.

Las grabaciones son para uso personal; qué más puedes hacer con ellas depende de la ley de derechos de autor de tu país.

## Teclado

| Teclas | Qué hacen |
|---|---|
| Ctrl+F | ir al campo de búsqueda |
| ↑ ↓ PgUp PgDn | moverse por la lista |
| Enter | reproducir la emisora seleccionada |
| F (en la lista) | añadir a favoritos o quitar |
| teclas multimedia | reproducir/detener, siguiente, anterior |

En Opciones → Atajos también puedes activar atajos que funcionan con la ventana oculta: Shift+Alt+P (reproducir/detener), M (silenciar), R (grabar), N y B (siguiente, anterior), H (mostrar/ocultar la ventana), Num+ y Num− (volumen).

## Idioma

RadioPyra tiene 17 idiomas y en el primer inicio usa el del sistema. Puedes cambiarlo cuando quieras: haz clic con el botón derecho en la ventana y elige Idioma. Los textos que aún faltan en un idioma aparecen en inglés.

### Tu propia traducción

Puedes mejorar una traducción o añadir tu idioma sin esperar a una nueva versión del programa:

* Elige Idioma → “Carpeta de traducciones…”. Se abre una carpeta con el archivo `template.po`, que contiene todos los textos.
* Copia ese archivo y ponle a la copia el código del idioma, por ejemplo `es.po`, `uk.po` o `pt_BR.po`.
* Abre la copia en el programa gratuito [Poedit](https://poedit.net), tradúcela y guárdala. Cada texto va acompañado de su versión en inglés. Deja sin cambios lo que está entre llaves, como `{name}`.
* En el menú Idioma, elige la entrada con el nombre del archivo, por ejemplo “Español - es.po”. Si después haces más correcciones, guarda el archivo y vuelve a elegirla.

La marca “(!)” junto a un nombre significa que el archivo tiene un error. Elige esa entrada para ver qué falla y en qué línea; el idioma del programa no cambia. RadioPyra solo lee los textos del archivo: nunca ejecuta nada de él y no acepta direcciones que no estén en el original.

Con mucho gusto incluiremos en el programa una traducción terminada: envía el archivo en una [incidencia en GitHub](https://github.com/external-user-84/radiopyra/issues).

## Actualizaciones

La base de datos de emisoras se actualiza sola. Cuando sale una nueva versión del programa, RadioPyra te avisa. En Windows, si usaste el instalador, “Actualizar ahora” hace el resto; en los demás casos, la ventana te lleva a la página de descarga. Los favoritos y los ajustes se conservan. Ambas comprobaciones se pueden desactivar en Opciones → General.

## Cuando algo no funciona

* **Una emisora no suena.** Prueba otra dirección en la etiqueta del códec. Algunas emisoras solo emiten en su propio país.
* **No suena nada y no hay base de datos de emisoras.** Comprueba la conexión a internet y después Opciones → Red (proxy).
* **No se oye nada, aunque el espectro se mueve.** Comprueba que el sonido no esté silenciado y qué dispositivo hay en Opciones → Audio.
* **Linux: la ventana corta los menús.** Ocurre en una sesión de Wayland; en una sesión de X11 los menús se abren fuera de la ventana.

El programa anota los errores en `radiopyra.log`, en la carpeta de datos; Opciones → Información muestra dónde está. Nunca le envía ese archivo a nadie.

| Sistema | Carpeta de datos |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Los favoritos, el historial y los ajustes están en el archivo `piwnica.pyra`. Para llevarlos a otro ordenador, sal de RadioPyra y copia ese archivo.

## Privacidad

RadioPyra no recopila estadísticas ni le cuenta a nadie lo que escuchas. Se conecta a la emisora que escuchas, a radiopyra.com (base de datos de emisoras y aviso de nuevas versiones), a GitHub (el instalador de una nueva versión cuando haces clic en “Actualizar ahora”, y el aviso de que existe cuando radiopyra.com no responde) y, si lo permites, a MusicBrainz y Cover Art Archive para las carátulas y a las webs de las propias emisoras para sus logos.
