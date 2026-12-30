# Politica di firma del codice

I file non sono ancora firmati: questa politica varrà dal momento in cui
SignPath Foundation avrà accettato il progetto.

Firma del codice gratuita fornita da [SignPath.io](https://about.signpath.io/),
certificato di [SignPath Foundation](https://signpath.org/).

## Che cosa viene firmato

* Il programma per Windows `radiopyra.exe` e il programma di installazione per Windows
  `RadioPyra-<versione>-setup.exe`, pubblicati nella pagina delle versioni del progetto.
* Vengono inviati alla firma solo i file compilati dal workflow GitHub Actions
  del progetto (`.github/workflows/release.yml`) a partire dal codice sorgente
  pubblico di questo repository. FFmpeg viene compilato dal codice sorgente nello
  stesso workflow e fa parte di `radiopyra.exe`. Viene firmato anche il programma di
  disinstallazione contenuto in quello di installazione.

## Team e ruoli

* Autori dei commit e revisori: [Jakub Górny e collaboratori](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Approvatori (approvano ogni richiesta di firma in SignPath): Jakub Górny
  ([external-user-84](https://github.com/external-user-84)).

Tutti i membri del team usano l’autenticazione a più fattori per GitHub e SignPath.

## Informativa sulla privacy

Questo programma non trasferisce alcuna informazione ad altri sistemi in rete,
se non su esplicita richiesta dell’utente o della persona che lo installa o
lo gestisce. In particolare, RadioPyra:

* si collega alla stazione radio che l’utente sceglie di ascoltare;
* scarica il database delle stazioni e controlla gli aggiornamenti del programma
  su `radiopyra.com`, o su GitHub quando quello non risponde (entrambe le cose
  si possono disattivare nelle opzioni); un aggiornamento del programma viene
  scaricato da GitHub Releases e installato solo dopo che l’utente ha fatto clic
  su “Aggiorna ora”;
* cerca la copertina del brano in riproduzione su MusicBrainz e Cover Art
  Archive (inviando il titolo del brano trasmesso dalla stazione), per mostrarla
  nel programma e nel pannello multimediale del sistema; si può disattivare
  nelle opzioni;
* scarica il logo di una stazione dall’indirizzo presente nel database delle
  stazioni quando l’utente apre i dettagli di quella stazione (stessa opzione
  delle copertine);
* non invia telemetria, statistiche, identificativi di installazione né dati di
  ascolto, e non comunica nulla a Radio-Browser.

Lo User-Agent inviato con ogni richiesta contiene solo il nome del programma,
la versione e l’indirizzo del progetto.
