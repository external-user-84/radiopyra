# Politique de signature du code

Les fichiers ne sont pas encore signés : cette politique s’appliquera dès que
SignPath Foundation aura accepté le projet.

Signature de code gratuite fournie par [SignPath.io](https://about.signpath.io/),
certificat de [SignPath Foundation](https://signpath.org/).

## Ce qui est signé

* Le programme Windows `radiopyra.exe` et l’installateur Windows
  `RadioPyra-<version>-setup.exe`, publiés sur la page des versions du projet.
* Seuls les fichiers compilés par le workflow GitHub Actions du projet
  (`.github/workflows/release.yml`) à partir du code source public de ce
  dépôt sont soumis à la signature. FFmpeg est compilé à partir de son code source
  dans le même workflow et fait partie de `radiopyra.exe`. Le programme de
  désinstallation contenu dans l’installateur est signé lui aussi.

## Équipe et rôles

* Auteurs des commits et relecteurs : [Jakub Górny et les contributeurs](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Approbateurs (ils approuvent chaque demande de signature dans SignPath) : Jakub Górny
  ([external-user-84](https://github.com/external-user-84)).

Tous les membres de l’équipe utilisent l’authentification multifacteur pour GitHub et SignPath.

## Politique de confidentialité

Ce programme ne transmet aucune information à d’autres systèmes en réseau,
sauf demande expresse de l’utilisateur ou de la personne qui l’installe ou
l’exploite. En particulier, RadioPyra :

* se connecte à la station de radio que l’utilisateur choisit d’écouter ;
* télécharge la base de stations et recherche les mises à jour du programme sur
  `radiopyra.com`, ou sur GitHub quand ce site ne répond pas (les deux peuvent
  être désactivés dans les options) ; une mise à jour du programme n’est
  téléchargée depuis GitHub Releases et installée qu’après un clic de
  l’utilisateur sur « Mettre à jour » ;
* recherche la pochette du morceau en cours auprès de MusicBrainz et de
  Cover Art Archive (en envoyant le titre diffusé par la station), pour
  l’afficher dans le programme et dans le panneau multimédia du système ; cette
  fonction peut être désactivée dans les options ;
* télécharge le logo d’une station à l’adresse indiquée dans la base de stations
  quand l’utilisateur ouvre les détails de cette station (même option que les
  pochettes) ;
* n’envoie ni télémétrie, ni statistiques, ni identifiant d’installation, ni
  données d’écoute, et ne signale rien à Radio-Browser.

L’en-tête User-Agent envoyé avec chaque requête contient uniquement le nom du
programme, sa version et l’adresse du projet.
