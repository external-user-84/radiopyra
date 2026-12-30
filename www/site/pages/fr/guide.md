# RadioPyra – guide d’utilisation

## Installation

**Windows 10 et 11.** Lancez `RadioPyra-<version>-setup.exe`. Aucun droit d’administrateur n’est nécessaire, sauf si vous choisissez d’installer le programme pour tous les utilisateurs. Tant que le programme ne porte pas la signature d’un éditeur, Windows peut afficher une fenêtre bleue « Windows a protégé votre ordinateur » : choisissez « Informations complémentaires », puis « Exécuter quand même ».

Version portable : décompressez `RadioPyra-<version>-portable-win64.zip` dans le dossier de votre choix, par exemple sur une clé USB, et lancez `radiopyra.exe`. Les réglages et les favoris restent dans le dossier `data`, à côté du programme.

**Linux.** Téléchargez le fichier `.AppImage`, autorisez son exécution comme programme dans les propriétés du fichier et double-cliquez dessus. Il faut un système avec glibc 2.35 ou plus récent, comme Ubuntu 22.04 ou Linux Mint 21.

**macOS (processeurs Apple : M1 et plus récents).** Ouvrez le fichier `.dmg` et faites glisser RadioPyra dans le dossier Applications. Au premier lancement, macOS bloque le programme, car il ne porte pas de signature reconnue par Apple : allez dans Réglages Système → Confidentialité et sécurité et cliquez sur « Ouvrir quand même ».

## Premier lancement

La fenêtre « Bienvenue dans RadioPyra » s’ouvre dans la langue du système et vous demande la langue, le dossier des enregistrements et ce que le programme a le droit de télécharger. Si RadioSure est présent sur l’ordinateur, elle vous propose d’en reprendre les favoris, l’historique et les réglages. Le programme télécharge ensuite la base de stations, ce qui prend un petit moment.

## Trouver et écouter des stations

* Tapez dans le champ en haut de la fenêtre : un nom de station, un genre, un pays ou une langue. Les accents n’ont pas d’importance.
* L’entonnoir à côté du champ contient les filtres : pays, genre, langue, codec, favoris uniquement, mes stations uniquement.
* Double-cliquez sur une station (ou appuyez sur Entrée) pour l’écouter. Cliquez sur un en-tête de colonne pour trier la liste.
* L’étiquette avec le codec, par exemple « MP3, 192 kbps », permet de choisir une autre adresse de la même station.
* Cliquez sur le spectre pour voir la pochette du morceau, cliquez de nouveau pour revenir.
* La flèche en haut à droite réduit la fenêtre au seul lecteur.
* **Clic droit** dans la fenêtre : le menu principal avec toutes les fonctions. Clic droit sur une station de la liste : le menu de cette station.

Pour écouter une station absente de la base, déposez un fichier `.m3u`, `.pls`, `.asx` ou `.url` sur la fenêtre, ou copiez son adresse et choisissez Presse-papiers → « Écouter l’URL du presse-papiers ». Avec « Ajouter une station », vous la gardez pour de bon.

## Favoris

Le cœur en bas de la fenêtre ouvre vos favoris. Vous pouvez y ajouter ou en retirer la station en cours, changer sa place dans la liste et la mettre dans un groupe. Monter ou descendre une station désactive le tri alphabétique ; pour le réactiver, allez dans Options → Avancé, où vous pouvez aussi exporter et importer la liste.

## Enregistrement

Le rond rouge démarre et arrête l’enregistrement. Par défaut, le son est enregistré exactement comme la station l’émet, découpé en fichiers d’après les titres, depuis le début du morceau en cours. Dans Options → Enregistrement, vous pouvez changer de dossier, ignorer les pubs et les doublons, ou enregistrer en MP3.

Les stations HLS ne peuvent être enregistrées qu’en MP3. Le découpage en morceaux fonctionne quand la station transmet les titres.

Les enregistrements sont réservés à votre usage personnel ; ce que vous pouvez en faire d’autre dépend du droit d’auteur de votre pays.

## Clavier

| Touches | Action |
|---|---|
| Ctrl+F | champ de recherche |
| ↑ ↓ PgUp PgDn | se déplacer dans la liste |
| Entrée | écouter la station sélectionnée |
| F (dans la liste) | ajouter aux favoris ou retirer |
| touches multimédias | écouter/arrêter, suivante, précédente |

Dans Options → Raccourcis, vous pouvez aussi activer des raccourcis qui fonctionnent quand la fenêtre est masquée : Shift+Alt+P (écouter/arrêter), M (couper le son), R (enregistrer), N et B (suivante, précédente), H (afficher/masquer la fenêtre), Num+ et Num− (volume).

## Langue

RadioPyra parle 17 langues et choisit celle du système au premier lancement. Vous pouvez en changer à tout moment : faites un clic droit dans la fenêtre et choisissez Langue. Les textes qui manquent encore dans une langue s’affichent en anglais.

### Votre propre traduction

Vous pouvez améliorer une traduction ou ajouter votre langue sans attendre une nouvelle version du programme :

* Choisissez Langue → « Dossier des traductions… ». Un dossier s’ouvre avec le fichier `template.po`, qui contient tous les textes.
* Copiez ce fichier et nommez la copie d’après le code de la langue, par exemple `es.po`, `uk.po` ou `pt_BR.po`.
* Ouvrez la copie dans le programme gratuit [Poedit](https://poedit.net), traduisez-la et enregistrez. Chaque texte est accompagné de sa version anglaise. Laissez tel quel ce qui est entre accolades, comme `{name}`.
* Dans le menu Langue, choisissez l’entrée qui porte le nom du fichier, par exemple « Español - es.po ». Après d’autres corrections, enregistrez le fichier et choisissez de nouveau cette entrée.

Le signe « (!) » à côté d’un nom signifie que le fichier contient une erreur. Choisissez cette entrée pour voir ce qui ne va pas et à quelle ligne ; la langue du programme ne change pas. RadioPyra se contente de lire les textes du fichier : il n’en exécute jamais rien et n’accepte pas d’adresses absentes de l’original.

Nous ajouterons volontiers une traduction terminée au programme : envoyez le fichier dans un [ticket sur GitHub](https://github.com/external-user-84/radiopyra/issues).

## Mises à jour

La base de stations s’actualise toute seule. Quand une nouvelle version du programme sort, RadioPyra vous le dit. Sous Windows, si vous avez utilisé l’installateur, « Mettre à jour » fait le reste ; sinon, la fenêtre mène à la page de téléchargement. Les favoris et les réglages sont conservés. Les deux vérifications se désactivent dans Options → Général.

## Quand quelque chose ne marche pas

* **Une station ne se lance pas.** Essayez une autre adresse sous l’étiquette du codec. Certaines stations n’émettent que dans leur propre pays.
* **Rien ne se lance et il n’y a pas de base de stations.** Vérifiez votre connexion Internet, puis Options → Réseau (proxy).
* **Aucun son, alors que le spectre bouge.** Vérifiez que le son n’est pas coupé, puis le périphérique dans Options → Audio.
* **Linux : les menus sont coupés par la fenêtre.** C’est le cas dans une session Wayland ; dans une session X11, les menus s’ouvrent en dehors de la fenêtre.

Le programme note les erreurs dans `radiopyra.log`, dans le dossier de données ; Options → Infos indique où il se trouve. Il n’envoie jamais ce fichier à personne.

| Système | Dossier de données |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Les favoris, l’historique et les réglages sont dans le fichier `piwnica.pyra`. Pour les emporter sur un autre ordinateur, quittez RadioPyra et copiez ce fichier.

## Vie privée

RadioPyra ne collecte aucune statistique et ne dit à personne ce que vous écoutez. Le programme se connecte à la station que vous écoutez, à radiopyra.com (base de stations et annonce d’une nouvelle version), à GitHub (l’installateur d’une nouvelle version quand vous cliquez sur « Mettre à jour », et son annonce quand radiopyra.com ne répond pas) et, si vous l’autorisez, à MusicBrainz et à Cover Art Archive pour les pochettes, ainsi qu’aux sites des stations pour leurs logos.
