<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - radio por internet para Windows, Linux y macOS',
    'description' => 'Un reproductor ligero y gratuito de radio por internet: más de 60.000 emisoras, búsqueda al instante, grabación, sin anuncios ni rastreo. Sucesor de RadioSure.',
    'skip' => 'Ir al contenido',
    'up' => 'Volver arriba',
    'menu' => 'Menú',
    'nav' => ['stacje' => 'Emisoras', 'funkcje' => 'Funciones', 'prywatnosc' => 'Privacidad', 'pytania' => 'Preguntas'],
    'nav_label' => 'Menú principal',
    'guide' => 'Guía de uso',
    'get' => 'Descargar',
    'language' => 'Idioma',
    'hint' => ['text' => 'RadioPyra también habla español.', 'link' => 'Ir a la página en español'],
    'theme' => 'Tema oscuro',
    'motion' => 'Detener las animaciones',

    'hero' => [
        'head' => ['Radio de todo el mundo', 'en una ventanita'],
        'text' => 'Escribe un nombre, un género o una ciudad, haz doble clic y ya suena. Más de 60.000 emisoras de radio por internet en un programa ligero y gratuito.',
        'button' => ['windows' => 'Descargar para Windows', 'linux' => 'Descargar para Linux', 'macos' => 'Descargar para macOS', '' => 'Ver las descargas'],
        'source' => 'Código fuente',
        'note' => 'Versión %s, %s MB. Sin cuenta, sin anuncios, sin rastreo.',
        'note_plain' => 'Para Windows, Linux y macOS. Sin cuenta, sin anuncios, sin rastreo.',
        'window' => 'La ventana de RadioPyra: un campo de búsqueda con “Madrid” escrito, la lista de emisoras encontradas, el espectro del sonido y los botones de reproducción.',
        'poke' => 'Hazle cosquillas a la pyra',
        'card' => 'Un reproductor de radio gratuito y de código abierto para Windows, Linux y macOS',
    ],

    'stations' => [
        'head' => '¿Está aquí tu emisora?',
        'text' => 'Es la misma lista que usa el programa: %s emisoras de %s países, renovada %s a las %s, hora de Polonia.',
        'today' => 'hoy',
        'earlier' => 'el %s',
        'label' => 'Nombre, género, ciudad o país',
        'search' => 'Buscar',
        'try' => 'Por ejemplo:',
        'examples' => ['Madrid', 'flamenco', 'salsa Colombia', 'SomaFM', 'Islandia'],
        'random' => 'Sorpréndeme',
        'popular' => 'Populares ahora mismo',
        'found' => 'Encontradas: %s',
        'none' => 'Aquí no hay nada parecido. Prueba con menos palabras o con palabras más cortas.',
        'offline' => 'La lista de emisoras no está disponible en este momento. Vuelve a intentarlo dentro de unos minutos.',
        'play' => 'Reproducir: %s',
        'only_app' => 'suena en el programa',
        'rate' => '%s kbps',
        'note' => 'Tu navegador se conecta directamente a la emisora. Algunas emiten de una forma que solo el programa sabe manejar.',
    ],

    'player' => [
        'label' => 'Reproductor',
        'stop' => 'Detener',
        'volume' => 'Volumen',
        'loading' => 'Conectando',
        'playing' => 'Reproduciendo',
        'failed' => 'El navegador no puede reproducir esta emisora. Puede que el programa sí.',
        'drawing' => 'Eligiendo una emisora',
    ],

    'features' => [
        'head' => 'Una ventana pequeña que da mucho de sí',
        'compact' => ['Se pliega en una barra', 'La flecha de la esquina esconde la lista y deja solo el reproductor. Puede quedarse siempre a la vista mientras haces otra cosa.', 'La ventana plegada, solo con el reproductor, mientras graba una emisora.'],
        'recording' => ['Graba lo que suena', 'Tal como lo envía la emisora, o en MP3 con los datos de la canción. Divide la grabación en canciones y empieza desde el principio de la que está sonando. Las cuñas breves y las canciones que ya tienes se las salta.', 'Opciones de grabación: carpeta, nombre de archivo, división en canciones, guardar en MP3.'],
        'equalizer' => ['Un ecualizador para tus altavoces', 'Cinco deslizadores, ajustes ya preparados y sitio para los tuyos. Y una transición suave de una emisora a otra.', 'La ventana del ecualizador con cinco deslizadores.'],
        'themes' => ['Claro u oscuro', 'El tema puede seguir al del sistema. Mueve el deslizador y compara.', 'Qué parte de la ventana se muestra con el tema oscuro', 'La misma ventana de RadioPyra con el tema claro y con el oscuro.'],
        'more' => 'Y aún hay más',
        'list' => [
            ['Favoritos en grupos', 'En el orden que quieras, y se pueden exportar e importar.'],
            ['Historial de canciones', '¿Qué canción era la de anoche? Escribe un trozo del título.'],
            ['Carátulas', 'En la ventana del programa y en el panel multimedia del sistema.'],
            ['Teclas', 'Las multimedia, y atajos que funcionan con la ventana oculta.'],
            ['Temporizador de apagado', 'Te duermes con la radio puesta y ella se calla sola.'],
            ['Tus propias emisoras', 'Una dirección del portapapeles, o un archivo M3U, PLS, ASX o URL arrastrado a la ventana.'],
            ['En la red del trabajo', 'El proxy del sistema o el tuyo: HTTP y SOCKS5, también con contraseña.'],
            ['En una memoria USB', 'La versión portátil se lleva consigo tus ajustes y favoritos.'],
        ],
    ],

    'radiosure' => [
        'head' => '¿Echas de menos RadioSure?',
        'text' => 'Aquí te sentirás como en casa. RadioPyra tiene la misma ventana pequeña y clásica, y la primera vez que se abre trae tus favoritos, tu historial y tus ajustes. Es un proyecto independiente, escrito desde cero.',
    ],

    'light' => [
        'head' => 'Ligera, para ser una patata',
        'big' => ['17 MB', 'de memoria propia es todo lo que ocupa mientras suena'],
        'rest' => [
            ['10 MB', 'ocupa el instalador para Windows'],
            ['0,2 s', 'pasan desde el clic hasta que ves la ventana'],
            ['2 %', 'de un núcleo del procesador le basta en segundo plano'],
        ],
        'note' => 'Medido en Windows 11. Es un programa pequeño escrito en Rust, no una página web disfrazada de aplicación.',
    ],

    'privacy' => [
        'head' => 'Nadie se entera de lo que escuchas',
        'text' => 'No hay cuenta, ni estadísticas, ni identificadores. Estos son todos los sitios a los que se conecta el programa:',
        'columns' => ['Adónde', 'Para qué', '¿Se puede desactivar?'],
        'rows' => [
            ['La emisora que escuchas', 'Sin ella no habría radio.', 'Basta con detenerla'],
            ['radiopyra.com', 'Una lista de emisoras fresca y el aviso de que hay una nueva versión.', 'Sí'],
            ['GitHub', 'La nueva versión, cuando haces clic en “Actualizar ahora”.', 'Sí'],
            ['MusicBrainz y Cover Art Archive', 'La carátula de la canción que está sonando.', 'Sí'],
            ['La web de la emisora', 'Su logo, cuando abres los detalles de la emisora.', 'Sí'],
        ],
        'more' => 'La política de privacidad completa, también la de esta web',
    ],

    'story' => [
        'head' => '¿Por qué una patata?',
        'text' => [
            '<i lang="pl">Pyra</i> es como llaman a la patata, o papa, en Poznań (Polonia) y sus alrededores. Sencilla, de andar por casa y buena con todo: así debería ser un reproductor de radio.',
            'Lo demás vino solo. La lista de emisoras es la cosecha fresca: la desenterramos cada noche a las 4:17 y la guardamos en un archivo llamado <code>fresh.pyra</code>. Tus favoritos y tu historial descansan en el sótano, <code>piwnica.pyra</code>, como las patatas en invierno.',
            'Haz clic en ella. En la ventana “Acerca de” hace lo mismo, y baila al ritmo de los graves.',
        ],
    ],

    'download' => [
        'title' => 'Descargar',
        'description' => 'Descarga RadioPyra para Windows 10 y 11, Linux y macOS. Gratis y de código abierto, con los archivos directamente desde GitHub.',
        'head' => 'Descarga RadioPyra',
        'text' => 'Versión %s del %s. Los archivos están en GitHub y se crean allí a la vista de todos, directamente a partir del código fuente.',
        'beta' => 'Es una versión beta: todo funciona y estamos recogiendo comentarios antes de la 1.0.',
        'soon' => 'Encontrarás los archivos en la página de versiones de GitHub.',
        'files' => [
            'windows' => ['Windows 10 y 11', 'Instalador. No necesita permisos de administrador.'],
            'portable' => ['Windows, sin instalación', 'Descomprímelo, en una memoria USB si quieres, y abre radiopyra.exe.'],
            'linux' => ['Linux de 64 bits', 'AppImage. En las propiedades del archivo, permite que se ejecute como un programa. Ubuntu 22.04, Mint 21, Debian 12 y posteriores.'],
            'macos' => ['macOS', 'Procesadores Apple, M1 y posteriores. Arrastra el programa a la carpeta Aplicaciones.'],
        ],
        'yours' => 'Tu sistema',
        'verb' => 'Descargar',
        'size' => '%s MB',
        'scan' => '%d de %d antivirus dan la alarma',
        'scan_clean' => 'ninguno de los %2$d antivirus da la alarma',
        'all' => 'Todas las versiones y sus cambios',
        'warn' => [
            'head' => 'Windows o macOS muestra un aviso la primera vez',
            'text' => [
                'Los archivos aún no llevan la firma de un editor y, en ese caso, el sistema pide confirmación. En Windows, haz clic en “Más información” y luego en “Ejecutar de todas formas”. En un Mac, abre Ajustes del Sistema, Privacidad y seguridad, y haz clic en “Abrir igualmente”.',
                'Estamos solicitando la firma a SignPath Foundation, que firma gratis proyectos de código abierto.',
            ],
            'link' => 'Política de firma de código',
        ],
        'sums' => ['head' => 'Sumas de comprobación SHA-256', 'text' => 'Para quien quiera comprobar que un archivo ha llegado entero e intacto.'],
    ],

    'faq' => [
        'head' => 'Preguntas y respuestas',
        'list' => [
            ['¿Cuánto cuesta?', 'Nada. RadioPyra es software libre con licencia GNU GPL 3 o posterior. No hay anuncios, ni versión de pago, ni recogida de datos.'],
            ['¿De dónde salen las emisoras? Falta la mía.', 'De <a href="https://www.radio-browser.info">Radio-Browser.info</a>, un directorio abierto hecho por oyentes. Añade allí tu emisora y RadioPyra la recogerá la noche siguiente. En el programa también puedes añadir cualquier dirección solo para ti.'],
            ['¿Son seguros estos archivos?', 'Cualquiera puede comprobarlo. GitHub crea los archivos directamente a partir del código público, y sus sumas de comprobación están <a href="#pobierz">debajo de la lista de archivos</a>. Todavía no llevan la firma de un editor, así que algunos antivirus pueden avisar. A veces los archivos nuevos sin firma se marcan con demasiado celo: el antivirus los valora de forma automática, sin haber identificado ningún virus conocido. Si el instalador te preocupa, usa la versión sin instalación. Es el mismo programa.'],
            ['¿Esto es RadioSure?', 'No. RadioSure ya no se desarrolla, y RadioPyra es un programa distinto, escrito desde cero. Te resultará familiar y puede traer tus favoritos, tu historial y tus ajustes.'],
            ['¿El programa habla mi idioma?', 'Es muy posible: sabe 17. La primera vez que se abre usa el idioma de tu sistema, y puedes cambiarlo en el menú cuando quieras. Cualquiera puede añadir un idioma o corregir una traducción: <a href="{repo}/blob/main/CONTRIBUTING.md#translations">aquí se explica cómo</a>.'],
            ['¿Cuántos datos gasta la radio?', 'Una emisora a 128 kbps consume unos 58 MB por hora. La lista de emisoras ocupa unos 9 MB y se descarga como mucho una vez al día.'],
            ['¿Está permitido grabar la radio?', 'Las grabaciones son para uso personal. Lo que está permitido exactamente depende de la ley de derechos de autor de tu país.'],
            ['¿Habrá una versión para el móvil?', 'De momento no. RadioPyra es un programa para ordenador y a eso se dedica.'],
            ['Algo no funciona. ¿Dónde lo cuento?', '<a href="{repo}/issues/new/choose">Abre una incidencia en GitHub</a> o escribe un correo: {mail}. Muchas veces también ayuda el <a href="{guide#when-something-does-not-work}">capítulo sobre problemas</a> de la guía.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Guía de uso', 'description' => 'La guía de RadioPyra: instalación, búsqueda y reproducción de emisoras, favoritos, grabación, atajos de teclado y solución de problemas.'],
        'changelog' => ['title' => 'Novedades', 'description' => 'Qué ha cambiado en cada versión de RadioPyra.'],
        'privacy' => ['title' => 'Privacidad', 'description' => 'A qué se conecta el programa RadioPyra y qué guarda radiopyra.com. En pocas palabras: ni estadísticas, ni cookies, ni cuentas.'],
        'signing' => ['title' => 'Política de firma de código', 'description' => 'Cómo se firman los archivos de RadioPyra: qué se firma, quién lo aprueba y cómo se crean los archivos.'],
        'contents' => 'En esta página',
        'only_english' => 'Este texto solo está disponible en inglés.',
    ],

    'missing' => [
        403 => ['title' => 'Por aquí no se pasa', 'text' => 'Esta es la trastienda de nuestro servidor, cerrada a las visitas. En cambio, aquí todo está abierto:'],
        404 => ['title' => 'Esta página no existe', 'text' => 'En esta frecuencia solo se oye ruido. Quizá buscas alguna de estas:'],
        'code' => 'Error %d',
        'home' => 'Página de inicio',
        'scale' => [200 => 'alto y claro', 403 => 'trastienda', 404 => 'ruido', 500 => 'avería'],
    ],

    'footer' => [
        'text' => 'Software libre, GNU GPL 3 o posterior. Copyright © 2026 Jakub Górny y colaboradores.',
        'cookies' => 'Esta web no usa cookies ni lleva la cuenta de nada.',
        'thanks' => 'Lista de emisoras: Radio-Browser.info. Tipografías: Radio Canada, hechas para la radio.',
        'issues' => 'Informar de un problema',
        'mail' => 'Escríbenos:',
        'label' => 'Pie de página',
    ],
];
