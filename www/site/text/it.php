<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - radio Internet leggera per Windows, Linux e macOS',
    'description' => 'Lettore di radio Internet gratuito: oltre 60.000 stazioni, ricerca mentre scrivi, registrazione, niente pubblicità né tracciamento. L’erede di RadioSure.',
    'skip' => 'Vai al contenuto',
    'up' => 'Torna su',
    'menu' => 'Menu',
    'nav' => ['stacje' => 'Stazioni', 'funkcje' => 'Funzioni', 'prywatnosc' => 'Privacy', 'pytania' => 'Domande'],
    'nav_label' => 'Menu principale',
    'guide' => 'Guida',
    'get' => 'Scarica',
    'language' => 'Lingua',
    'hint' => ['text' => 'RadioPyra parla anche italiano.', 'link' => 'Vai alla pagina in italiano'],
    'theme' => 'Tema scuro',
    'motion' => 'Ferma le animazioni',

    'hero' => [
        'head' => ['Le radio del mondo', 'in una finestrella'],
        'text' => 'Scrivi un nome, un genere o una città, fai doppio clic e la radio parte. Oltre 60.000 stazioni radio Internet in un programma leggero e gratuito.',
        'button' => ['windows' => 'Scarica per Windows', 'linux' => 'Scarica per Linux', 'macos' => 'Scarica per macOS', '' => 'Vai ai download'],
        'source' => 'Codice sorgente',
        'note' => 'Versione %s, %s MB. Senza account, pubblicità né tracciamento.',
        'note_plain' => 'Per Windows, Linux e macOS. Senza account, pubblicità né tracciamento.',
        'window' => 'La finestra di RadioPyra: un campo di ricerca con scritto “Napoli”, l’elenco delle stazioni trovate, lo spettro del suono e i pulsanti di riproduzione.',
        'poke' => 'Fai il solletico alla pyra',
        'card' => 'Un lettore di radio gratuito e open source per Windows, Linux e macOS',
    ],

    'stations' => [
        'head' => 'C’è la tua stazione?',
        'text' => 'È lo stesso elenco che usa il programma: %s stazioni da %s paesi. Ultimo aggiornamento: %s alle %s, ora polacca.',
        'today' => 'oggi',
        'earlier' => '%s',
        'label' => 'Nome, genere, città o paese',
        'search' => 'Cerca',
        'try' => 'Per esempio:',
        'examples' => ['Napoli', 'musica italiana', 'reggae Giamaica', 'SomaFM', 'Islanda'],
        'random' => 'Una a caso',
        'popular' => 'Popolari in questo momento',
        'found' => 'Stazioni trovate: %s',
        'none' => 'Qui non c’è niente di simile. Prova con meno parole, o più corte.',
        'offline' => 'L’elenco delle stazioni al momento non è raggiungibile. Riprova tra qualche minuto.',
        'play' => 'Ascolta: %s',
        'only_app' => 'si ascolta nel programma',
        'rate' => '%s kbps',
        'note' => 'Il browser si collega direttamente alla stazione. Alcune trasmettono in modi che solo il programma sa gestire.',
    ],

    'player' => [
        'label' => 'Lettore',
        'stop' => 'Ferma',
        'volume' => 'Volume',
        'loading' => 'Connessione alla stazione',
        'playing' => 'In riproduzione',
        'failed' => 'Il browser non riesce a riprodurre questa stazione. Il programma forse sì.',
        'drawing' => 'Pesco una stazione a caso',
    ],

    'features' => [
        'head' => 'Una finestra piccola che sa fare tanto',
        'compact' => ['Si riduce a una striscia', 'La freccia nell’angolo nasconde l’elenco e lascia solo il lettore. Può restare in primo piano mentre fai altro.', 'La finestra ridotta al solo lettore, mentre registra una stazione.'],
        'recording' => ['Registra quello che va in onda', 'Esattamente come lo trasmette la stazione, oppure in MP3 con i dati del brano. Divide la registrazione in brani e parte dall’inizio di quello in onda. I jingle brevi e i brani che hai già vengono saltati.', 'Le opzioni di registrazione: cartella, nome del file, divisione in brani, salvataggio in MP3.'],
        'equalizer' => ['Un equalizzatore per le tue casse', 'Cinque cursori, impostazioni già pronte e spazio per le tue. E una dissolvenza morbida da una stazione all’altra.', 'La finestra dell’equalizzatore con cinque cursori.'],
        'themes' => ['Chiaro o scuro', 'Il tema può seguire quello del sistema. Sposta il cursore e confronta.', 'Quanta parte della finestra mostrare con il tema scuro', 'La stessa finestra di RadioPyra con il tema chiaro e con quello scuro.'],
        'more' => 'E non è tutto',
        'list' => [
            ['Preferiti in gruppi', 'Nell’ordine che vuoi tu, da esportare e importare.'],
            ['Cronologia dei brani', 'Che canzone era, quella di ieri sera? Scrivi un pezzo del titolo.'],
            ['Copertine', 'Nella finestra del programma e nel pannello multimediale del sistema.'],
            ['Tasti', 'Quelli multimediali, e scorciatoie che funzionano anche a finestra nascosta.'],
            ['Timer di spegnimento', 'Ti addormenti con la radio, e lei si zittisce da sola.'],
            ['Le tue stazioni', 'Un indirizzo dagli appunti, oppure un file M3U, PLS, ASX o URL trascinato sulla finestra.'],
            ['Reti aziendali', 'Il proxy del sistema o uno tuo: HTTP e SOCKS5, anche con password.'],
            ['Su chiavetta USB', 'La versione portatile si porta dietro impostazioni e preferiti.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Ti manca RadioSure?',
        'text' => 'Qui ti sentirai a casa. RadioPyra ha la stessa piccola finestra classica e, al primo avvio, recupera i tuoi preferiti, la cronologia e le impostazioni. È un progetto indipendente, scritto da zero.',
    ],

    'light' => [
        'head' => 'Leggera, per essere una patata',
        'big' => ['17 MB', 'di memoria propria: mentre suona non le serve altro'],
        'rest' => [
            ['10 MB', 'pesa il programma di installazione per Windows'],
            ['0,2 s', 'dal clic alla finestra sullo schermo'],
            ['2%', 'di un core del processore le basta in background'],
        ],
        'note' => 'Misurato su Windows 11. È un piccolo programma scritto in Rust, non una pagina web travestita da applicazione.',
    ],

    'privacy' => [
        'head' => 'Nessuno saprà cosa ascolti',
        'text' => 'Niente account, niente statistiche, nessun identificativo. Ecco tutto ciò a cui si collega il programma:',
        'columns' => ['Dove', 'Perché', 'Si può disattivare?'],
        'rows' => [
            ['La stazione che ascolti', 'Senza di lei, niente radio.', 'Basta premere stop'],
            ['radiopyra.com', 'L’elenco aggiornato delle stazioni e l’annuncio di una nuova versione.', 'Sì'],
            ['GitHub', 'La nuova versione, quando fai clic su “Aggiorna ora”.', 'Sì'],
            ['MusicBrainz e Cover Art Archive', 'La copertina del brano in onda.', 'Sì'],
            ['Il sito della stazione', 'Il suo logo, quando apri i dettagli della stazione.', 'Sì'],
        ],
        'more' => 'L’informativa sulla privacy completa, sito compreso',
    ],

    'story' => [
        'head' => 'Perché una patata?',
        'text' => [
            '<i lang="pl">Pyra</i> è il nome che si dà alla patata a Poznań, in Polonia, e dintorni. Semplice, casereccia e buona con tutto: proprio come dovrebbe essere un lettore di radio.',
            'Il resto è venuto da sé. L’elenco delle stazioni è il raccolto fresco: lo tiriamo su ogni notte alle 4:17 e lo mettiamo in un file che si chiama <code>fresh.pyra</code>. I tuoi preferiti e la cronologia riposano in cantina, in <code>piwnica.pyra</code>, come le patate d’inverno.',
            'Fai clic sulla pyra. Nella finestra “Informazioni” fa lo stesso, e balla al ritmo dei bassi.',
        ],
    ],

    'download' => [
        'title' => 'Scarica',
        'description' => 'Scarica RadioPyra per Windows 10 e 11, Linux e macOS. Gratuito e open source, con i file direttamente da GitHub.',
        'head' => 'Scarica RadioPyra',
        'text' => 'Versione %s (%s). I file sono su GitHub e vengono compilati lì, alla luce del sole, direttamente dal codice sorgente.',
        'beta' => 'È una beta: funziona tutto, e raccogliamo osservazioni prima della 1.0.',
        'soon' => 'Trovi i file nella pagina delle versioni su GitHub.',
        'files' => [
            'windows' => ['Windows 10 e 11', 'Programma di installazione. Non servono diritti di amministratore.'],
            'portable' => ['Windows, senza installazione', 'Estrai l’archivio, anche su una chiavetta USB, e avvia radiopyra.exe.'],
            'linux' => ['Linux a 64 bit', 'AppImage. Nelle proprietà del file consenti di eseguirlo come programma. Ubuntu 22.04, Mint 21, Debian 12 e successivi.'],
            'macos' => ['macOS', 'Processori Apple, M1 e successivi. Trascina il programma nella cartella Applicazioni.'],
        ],
        'yours' => 'Il tuo sistema',
        'verb' => 'Scarica',
        'size' => '%s MB',
        'scan' => 'segnalato da %d antivirus su %d',
        'scan_clean' => 'nessuno dei %2$d antivirus lo segnala',
        'all' => 'Tutte le versioni e le novità',
        'warn' => [
            'head' => 'Windows o macOS mostra un avviso al primo avvio',
            'text' => [
                'I file non hanno ancora la firma di un editore, e in questi casi i sistemi chiedono conferma. Su Windows fai clic su “Ulteriori informazioni”, poi su “Esegui comunque”. Su Mac apri Impostazioni di Sistema, Privacy e sicurezza, e fai clic su “Apri comunque”.',
                'Stiamo facendo richiesta a SignPath Foundation, che firma gratuitamente i progetti open source.',
            ],
            'link' => 'Politica di firma del codice',
        ],
        'sums' => ['head' => 'Somme di controllo SHA-256', 'text' => 'Per chi controlla che un file sia arrivato intero e intatto.'],
    ],

    'faq' => [
        'head' => 'Domande e risposte',
        'list' => [
            ['Quanto costa?', 'Niente. RadioPyra è software libero con licenza GNU GPL 3 o successiva. Non ci sono pubblicità, versioni a pagamento né raccolta di dati.'],
            ['Da dove vengono le stazioni? La mia non c’è.', 'Da <a href="https://www.radio-browser.info">Radio-Browser.info</a>, un catalogo aperto creato dagli ascoltatori. Aggiungi lì la tua stazione e RadioPyra la prenderà la notte dopo. Nel programma puoi anche aggiungere qualsiasi indirizzo solo per te.'],
            ['Questi file sono sicuri?', 'Chiunque può verificarlo. È GitHub a compilare i file, direttamente dal codice pubblico, e le loro somme di controllo sono <a href="#pobierz">sotto l’elenco dei file</a>. Non hanno ancora la firma di un editore, quindi alcuni antivirus potrebbero mostrare un avviso. I file nuovi senza firma a volte vengono segnalati con troppo zelo: l’antivirus li valuta in automatico, senza aver riconosciuto un virus noto. Se il programma di installazione ti preoccupa, prendi la versione senza installazione. È lo stesso programma.'],
            ['È RadioSure?', 'No. RadioSure non viene più sviluppato, e RadioPyra è un programma a sé, scritto da zero. Ha un’aria familiare e può recuperare i tuoi preferiti, la cronologia e le impostazioni.'],
            ['Il programma parla la mia lingua?', 'È possibilissimo: ne conosce 17. Al primo avvio segue la lingua del sistema, e puoi cambiarla dal menu quando vuoi. Chiunque può aggiungere una lingua o correggere una traduzione: <a href="{repo}/blob/main/CONTRIBUTING.md#translations">ecco come si fa</a>.'],
            ['Quanti dati consuma la radio?', 'Una stazione a 128 kbps consuma circa 58 MB all’ora. L’elenco delle stazioni pesa circa 9 MB e si scarica al massimo una volta al giorno.'],
            ['Posso registrare la radio?', 'Le registrazioni sono per uso personale. Che cosa sia permesso di preciso dipende dalla legge sul diritto d’autore del tuo paese.'],
            ['Ci sarà una versione per il telefono?', 'Per ora no. RadioPyra è un programma per computer, e lì vuole restare.'],
            ['Qualcosa non funziona. Dove lo segnalo?', '<a href="{repo}/issues/new/choose">Apri una segnalazione su GitHub</a> o scrivi un’e-mail: {mail}. Spesso aiuta anche il <a href="{guide#when-something-does-not-work}">capitolo sui problemi</a> della guida.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Guida all’uso', 'description' => 'La guida di RadioPyra: installazione, ricerca e ascolto delle stazioni, preferiti, registrazione, scorciatoie da tastiera, soluzione dei problemi.'],
        'changelog' => ['title' => 'Novità', 'description' => 'Che cosa è cambiato in ogni versione di RadioPyra.'],
        'privacy' => ['title' => 'Privacy', 'description' => 'A cosa si collega il programma RadioPyra e cosa conserva radiopyra.com. In breve: niente statistiche, niente cookie, niente account.'],
        'signing' => ['title' => 'Politica di firma del codice', 'description' => 'Come vengono firmati i file di RadioPyra: che cosa viene firmato, chi lo approva e come vengono compilati i file.'],
        'contents' => 'In questa pagina',
        'only_english' => 'Questo testo è disponibile solo in inglese.',
    ],

    'missing' => [
        403 => ['title' => 'Qui non si entra', 'text' => 'Questo è il retrobottega del nostro server, chiuso agli ospiti. Qui invece è tutto aperto:'],
        404 => ['title' => 'Questa pagina non c’è', 'text' => 'Su questa frequenza si sente solo un fruscio. Forse cerchi una di queste pagine:'],
        'code' => 'Errore %d',
        'home' => 'Pagina iniziale',
        'scale' => [200 => 'forte e chiaro', 403 => 'retrobottega', 404 => 'fruscio', 500 => 'guasto'],
    ],

    'footer' => [
        'text' => 'Software libero, GNU GPL 3 o successiva. Copyright © 2026 Jakub Górny e collaboratori.',
        'cookies' => 'Questo sito non usa cookie e non raccoglie statistiche.',
        'thanks' => 'Elenco delle stazioni: Radio-Browser.info. Caratteri: Radio Canada, fatti per la radio.',
        'issues' => 'Segnala un problema',
        'mail' => 'Scrivici:',
        'label' => 'Piè di pagina',
    ],
];
