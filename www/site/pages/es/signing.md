# Política de firma de código

Los archivos todavía no están firmados: esta política se aplicará en cuanto SignPath Foundation haya aceptado el proyecto.

Firma de código gratuita proporcionada por [SignPath.io](https://about.signpath.io/), con certificado de [SignPath Foundation](https://signpath.org/).

## Qué se firma

* El programa para Windows `radiopyra.exe` y el instalador para Windows `RadioPyra-<versión>-setup.exe`, publicados en la página de versiones del proyecto.
* Solo se envían a firmar los archivos creados por el flujo de trabajo de GitHub Actions del proyecto (`.github/workflows/release.yml`) a partir del código fuente público de este repositorio. FFmpeg se compila a partir de su código fuente en el mismo flujo de trabajo y forma parte de `radiopyra.exe`. También se firma el desinstalador que contiene el instalador.

## Equipo y funciones

* Autores y revisores del código: [Jakub Górny y colaboradores](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Responsables de aprobar (aprueban cada solicitud de firma en SignPath): Jakub Górny ([external-user-84](https://github.com/external-user-84)).

Todos los miembros del equipo usan la autenticación multifactor en GitHub y en SignPath.

## Política de privacidad

Este programa no transferirá ninguna información a otros sistemas conectados en red, salvo que lo solicite expresamente el usuario o la persona que lo instala o lo utiliza. En concreto, RadioPyra:

* se conecta a la emisora de radio que el usuario decide escuchar;
* descarga la base de datos de emisoras y comprueba si hay actualizaciones del programa en `radiopyra.com`, o en GitHub cuando aquel no responde (cada una de estas funciones se puede desactivar en las opciones); una actualización del programa solo se descarga desde GitHub Releases y se instala cuando el usuario hace clic en “Actualizar ahora”;
* busca la carátula de la canción que está sonando en MusicBrainz y Cover Art Archive (para ello envía el título de la canción que emite la emisora), para mostrarla en el programa y en el panel multimedia del sistema; se puede desactivar en las opciones;
* descarga el logo de una emisora desde la dirección que figura en la base de datos cuando el usuario abre los detalles de esa emisora (la misma opción que las carátulas);
* no envía telemetría, estadísticas, identificadores de instalación ni datos de escucha, y no comunica nada a Radio-Browser.

El User-Agent que se envía con cada petición contiene solo el nombre del programa, la versión y la dirección del proyecto.
