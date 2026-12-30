<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - radio Internet légère pour Windows, Linux et macOS',
    'description' => 'Lecteur de radio Internet gratuit : plus de 60 000 stations, recherche au fil de la frappe, enregistrement, sans pub ni pistage. Successeur de RadioSure.',
    'skip' => 'Aller au contenu',
    'up' => 'Retour en haut',
    'menu' => 'Menu',
    'nav' => ['stacje' => 'Stations', 'funkcje' => 'Fonctions', 'prywatnosc' => 'Vie privée', 'pytania' => 'Questions'],
    'nav_label' => 'Menu principal',
    'guide' => 'Guide',
    'get' => 'Télécharger',
    'language' => 'Langue',
    'hint' => ['text' => 'RadioPyra parle aussi français.', 'link' => 'Voir la page en français'],
    'theme' => 'Thème sombre',
    'motion' => 'Arrêter les animations',

    'hero' => [
        'head' => ['Les radios du monde', 'dans une petite fenêtre'],
        'text' => 'Tapez un nom, un genre ou une ville, double-cliquez, et c’est parti. Plus de 60 000 stations de radio Internet dans un programme léger et gratuit.',
        'button' => ['windows' => 'Télécharger pour Windows', 'linux' => 'Télécharger pour Linux', 'macos' => 'Télécharger pour macOS', '' => 'Voir les téléchargements'],
        'source' => 'Code source',
        'note' => 'Version %s, %s Mo. Sans compte, sans pub, sans pistage.',
        'note_plain' => 'Pour Windows, Linux et macOS. Sans compte, sans pub, sans pistage.',
        'window' => 'La fenêtre de RadioPyra : un champ de recherche où l’on a tapé « somafm », la liste des stations trouvées, le spectre du son et les boutons de lecture.',
        'poke' => 'Chatouiller la pyra',
        'card' => 'Un lecteur de radio gratuit et open source pour Windows, Linux et macOS',
    ],

    'stations' => [
        'head' => 'Votre station est-elle là ?',
        'text' => 'C’est la liste dont se sert le programme lui-même : %s stations de %s pays, refaite %s à %s, heure polonaise.',
        'today' => 'aujourd’hui',
        'earlier' => 'le %s',
        'label' => 'Nom, genre, ville ou pays',
        'search' => 'Rechercher',
        'try' => 'Par exemple :',
        'examples' => ['Marseille', 'chanson', 'reggae Jamaïque', 'SomaFM', 'Islande'],
        'random' => 'Une au hasard',
        'popular' => 'Populaires en ce moment',
        'found' => 'Stations trouvées : %s',
        'none' => 'Rien de tel ici. Essayez avec moins de mots, ou des mots plus courts.',
        'offline' => 'La liste des stations est momentanément inaccessible. Réessayez dans quelques minutes.',
        'play' => 'Écouter : %s',
        'only_app' => 's’écoute dans le programme',
        'rate' => '%s kbit/s',
        'note' => 'Votre navigateur se connecte directement à la station. Certaines émettent d’une façon que seul le programme sait gérer.',
    ],

    'player' => [
        'label' => 'Lecteur',
        'stop' => 'Arrêter',
        'volume' => 'Volume',
        'loading' => 'Connexion à la station',
        'playing' => 'En cours de lecture',
        'failed' => 'Le navigateur ne peut pas lire cette station. Le programme y arrivera peut-être.',
        'drawing' => 'Tirage au sort d’une station',
    ],

    'features' => [
        'head' => 'Une petite fenêtre qui en fait beaucoup',
        'compact' => ['Se replie en bandeau', 'La flèche dans le coin masque la liste et ne laisse que le lecteur. Il peut rester au premier plan pendant que vous faites autre chose.', 'La fenêtre repliée sur le lecteur, pendant l’enregistrement d’une station.'],
        'recording' => ['Enregistre ce qui passe', 'Exactement comme la station l’émet, ou en MP3 avec les infos du morceau. L’enregistrement est découpé en morceaux et commence au début de celui qui passe. Les petits jingles et les morceaux que vous avez déjà sont laissés de côté.', 'Les options d’enregistrement : dossier, nom de fichier, découpage en morceaux, conversion en MP3.'],
        'equalizer' => ['Un égaliseur pour vos enceintes', 'Cinq curseurs, des réglages tout prêts et de la place pour les vôtres. Et un fondu en douceur d’une station à l’autre.', 'La fenêtre de l’égaliseur avec ses cinq curseurs.'],
        'themes' => ['Clair ou sombre', 'Le thème peut suivre celui du système. Déplacez le curseur et comparez.', 'Part de la fenêtre à montrer en thème sombre', 'La même fenêtre de RadioPyra en thème clair et en thème sombre.'],
        'more' => 'Et ce n’est pas tout',
        'list' => [
            ['Favoris en groupes', 'Dans l’ordre que vous voulez, avec export et import.'],
            ['Historique des morceaux', 'C’était quoi, ce morceau d’hier soir ? Tapez un bout du titre.'],
            ['Pochettes', 'Dans la fenêtre du programme et dans le panneau multimédia du système.'],
            ['Touches', 'Les touches multimédias, et des raccourcis qui marchent même quand la fenêtre est masquée.'],
            ['Minuterie d’arrêt', 'Vous vous endormez avec la radio, et elle se tait toute seule.'],
            ['Vos propres stations', 'Une adresse du presse-papiers, ou un fichier M3U, PLS, ASX ou URL déposé sur la fenêtre.'],
            ['Réseaux d’entreprise', 'Le proxy du système ou le vôtre : HTTP et SOCKS5, même avec mot de passe.'],
            ['Sur clé USB', 'La version portable emporte vos réglages et vos favoris.'],
        ],
    ],

    'radiosure' => [
        'head' => 'RadioSure vous manque ?',
        'text' => 'Ici, vous serez comme chez vous. RadioPyra a la même petite fenêtre classique et, au premier lancement, reprend vos favoris, votre historique et vos réglages. C’est un projet indépendant, écrit à partir de zéro.',
    ],

    'light' => [
        'head' => 'Légère, pour une patate',
        'big' => ['17 Mo', 'de mémoire rien qu’à elle : il ne lui en faut pas plus pendant l’écoute'],
        'rest' => [
            ['10 Mo', 'pour l’installateur Windows'],
            ['0,2 s', 'entre le clic et la fenêtre à l’écran'],
            ['2 %', 'd’un cœur de processeur suffisent en arrière-plan'],
        ],
        'note' => 'Mesuré sous Windows 11. C’est un petit programme écrit en Rust, pas une page web déguisée en application.',
    ],

    'privacy' => [
        'head' => 'Personne ne saura ce que vous écoutez',
        'text' => 'Pas de compte, pas de statistiques, pas d’identifiant. Voici tout ce à quoi le programme se connecte :',
        'columns' => ['Où', 'Pourquoi', 'Désactivable ?'],
        'rows' => [
            ['La station que vous écoutez', 'Sans elle, pas de radio.', 'Il suffit d’appuyer sur stop'],
            ['radiopyra.com', 'Une liste des stations toute fraîche et l’annonce d’une nouvelle version.', 'Oui'],
            ['GitHub', 'La nouvelle version, quand vous cliquez sur « Mettre à jour ».', 'Oui'],
            ['MusicBrainz et Cover Art Archive', 'La pochette du morceau en cours.', 'Oui'],
            ['Le site de la station', 'Son logo, quand vous ouvrez les détails de la station.', 'Oui'],
        ],
        'more' => 'La politique de confidentialité complète, ce site compris',
    ],

    'story' => [
        'head' => 'Pourquoi une pomme de terre ?',
        'text' => [
            '<i lang="pl">Pyra</i>, c’est le nom de la pomme de terre à Poznań, en Pologne, et dans les environs. Simple, familière et bonne avec tout : exactement ce que doit être un lecteur de radio.',
            'Le reste a suivi. La liste des stations, c’est la récolte du jour : nous la sortons de terre chaque nuit à 4 h 17 et la rangeons dans un fichier nommé <code>fresh.pyra</code>. Vos favoris et votre historique reposent à la cave, dans <code>piwnica.pyra</code>, comme les pommes de terre en hiver.',
            'Cliquez sur la pyra. Dans la fenêtre « À propos », elle fait pareil, et danse sur les basses.',
        ],
    ],

    'download' => [
        'title' => 'Télécharger',
        'description' => 'Téléchargez RadioPyra pour Windows 10 et 11, Linux et macOS. Gratuit et open source, fichiers directement depuis GitHub.',
        'head' => 'Télécharger RadioPyra',
        'text' => 'Version %s du %s. Les fichiers sont sur GitHub et y sont compilés au grand jour, directement à partir du code source.',
        'beta' => 'C’est une version bêta : tout fonctionne, et nous recueillons vos remarques avant la 1.0.',
        'soon' => 'Vous trouverez les fichiers sur la page des versions, sur GitHub.',
        'files' => [
            'windows' => ['Windows 10 et 11', 'Installateur. Aucun droit d’administrateur nécessaire.'],
            'portable' => ['Windows, sans installation', 'Décompressez l’archive, sur une clé USB si vous voulez, et lancez radiopyra.exe.'],
            'linux' => ['Linux 64 bits', 'AppImage. Dans les propriétés du fichier, autorisez son exécution comme programme. Ubuntu 22.04, Mint 21, Debian 12 et plus récents.'],
            'macos' => ['macOS', 'Processeurs Apple, M1 et plus récents. Faites glisser le programme dans le dossier Applications.'],
        ],
        'yours' => 'Votre système',
        'verb' => 'Télécharger',
        'size' => '%s Mo',
        'scan' => 'alerte donnée par %d antivirus sur %d',
        'scan_clean' => 'aucun des %2$d antivirus ne donne l’alerte',
        'all' => 'Toutes les versions et leurs nouveautés',
        'warn' => [
            'head' => 'Windows ou macOS affiche un avertissement au premier lancement',
            'text' => [
                'Les fichiers ne portent pas encore la signature d’un éditeur, et les systèmes demandent alors confirmation. Sous Windows, cliquez sur « Informations complémentaires », puis sur « Exécuter quand même ». Sur un Mac, ouvrez Réglages Système, Confidentialité et sécurité, et cliquez sur « Ouvrir quand même ».',
                'Nous sollicitons SignPath Foundation, qui signe gratuitement les projets open source.',
            ],
            'link' => 'Politique de signature du code',
        ],
        'sums' => ['head' => 'Sommes de contrôle SHA-256', 'text' => 'Pour ceux qui vérifient qu’un fichier est arrivé entier et intact.'],
    ],

    'faq' => [
        'head' => 'Questions et réponses',
        'list' => [
            ['Combien ça coûte ?', 'Rien. RadioPyra est un logiciel libre sous licence GNU GPL 3 ou ultérieure. Il n’y a ni publicité, ni version payante, ni collecte de données.'],
            ['D’où viennent les stations ? La mienne n’y est pas.', 'De <a href="https://www.radio-browser.info">Radio-Browser.info</a>, un annuaire ouvert, fait par les auditeurs. Ajoutez-y votre station et RadioPyra la reprendra la nuit suivante. Dans le programme, vous pouvez aussi ajouter n’importe quelle adresse rien que pour vous.'],
            ['Ces fichiers sont-ils sûrs ?', 'Tout le monde peut le vérifier. GitHub compile les fichiers directement à partir du code public, et leurs sommes de contrôle sont <a href="#pobierz">sous la liste des fichiers</a>. Ils ne portent pas encore la signature d’un éditeur, si bien que certains antivirus peuvent afficher un avertissement. Les fichiers récents sans signature sont parfois signalés avec trop de zèle : l’antivirus les évalue automatiquement, sans avoir reconnu de virus connu. Si l’installateur vous inquiète, prenez la version sans installation. C’est le même programme.'],
            ['Est-ce RadioSure ?', 'Non. RadioSure n’est plus développé, et RadioPyra est un autre programme, écrit à partir de zéro. Il a un air familier et peut reprendre vos favoris, votre historique et vos réglages.'],
            ['Le programme parle-t-il ma langue ?', 'C’est bien possible : il en connaît 17. Au premier lancement, il prend la langue de votre système, et vous pouvez en changer dans le menu à tout moment. Chacun peut ajouter une langue ou corriger une traduction : <a href="{repo}/blob/main/CONTRIBUTING.md#translations">voici comment faire</a>.'],
            ['Combien de données consomme la radio ?', 'Une station à 128 kbit/s consomme environ 58 Mo par heure. La liste des stations pèse environ 9 Mo et se télécharge au plus une fois par jour.'],
            ['Ai-je le droit d’enregistrer la radio ?', 'Les enregistrements sont réservés à votre usage personnel. Ce qui est permis exactement dépend du droit d’auteur de votre pays.'],
            ['Y aura-t-il une version pour téléphone ?', 'Pas pour l’instant. RadioPyra est un programme pour ordinateur et s’y tient.'],
            ['Quelque chose ne marche pas. Où le signaler ?', '<a href="{repo}/issues/new/choose">Ouvrez un ticket sur GitHub</a> ou écrivez un e-mail : {mail}. Le <a href="{guide#when-something-does-not-work}">chapitre sur les problèmes</a> du guide est souvent utile, lui aussi.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Guide d’utilisation', 'description' => 'Le guide de RadioPyra : installation, recherche et écoute des stations, favoris, enregistrement, raccourcis clavier, dépannage.'],
        'changelog' => ['title' => 'Nouveautés', 'description' => 'Ce qui a changé dans chaque version de RadioPyra.'],
        'privacy' => ['title' => 'Confidentialité', 'description' => 'À quoi se connecte le programme RadioPyra et ce que conserve radiopyra.com. En bref : ni statistiques, ni cookies, ni comptes.'],
        'signing' => ['title' => 'Politique de signature du code', 'description' => 'Comment les fichiers de RadioPyra sont signés : ce qui est signé, qui l’approuve et comment les fichiers sont compilés.'],
        'contents' => 'Sur cette page',
        'only_english' => 'Ce texte n’existe qu’en anglais.',
    ],

    'missing' => [
        403 => ['title' => 'On n’entre pas ici', 'text' => 'Ce sont les coulisses de notre serveur, fermées aux visiteurs. Ici, en revanche, tout est ouvert :'],
        404 => ['title' => 'Cette page n’existe pas', 'text' => 'Sur cette fréquence, il n’y a que de la friture. Vous cherchez peut-être l’une de ces pages :'],
        'code' => 'Erreur %d',
        'home' => 'Accueil',
        'scale' => [200 => 'cinq sur cinq', 403 => 'coulisses', 404 => 'friture', 500 => 'panne'],
    ],

    'footer' => [
        'text' => 'Logiciel libre, GNU GPL 3 ou ultérieure. Copyright © 2026 Jakub Górny et les contributeurs.',
        'cookies' => 'Ce site n’utilise pas de cookies et ne tient aucune statistique.',
        'thanks' => 'Liste des stations : Radio-Browser.info. Polices : Radio Canada, faites pour la radio.',
        'issues' => 'Signaler un problème',
        'mail' => 'Écrivez-nous :',
        'label' => 'Pied de page',
    ],
];
