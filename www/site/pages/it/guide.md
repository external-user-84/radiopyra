# RadioPyra – guida all’uso

## Installazione

**Windows 10 e 11.** Avvia `RadioPyra-<versione>-setup.exe`. Non servono diritti di amministratore, a meno che tu non scelga di installare il programma per tutti gli utenti. Finché il programma non ha la firma di un editore, Windows può mostrare una finestra blu “PC protetto da Windows”: scegli “Ulteriori informazioni”, poi “Esegui comunque”.

Versione portatile: estrai `RadioPyra-<versione>-portable-win64.zip` in una cartella qualsiasi, per esempio su una chiavetta USB, e avvia `radiopyra.exe`. Impostazioni e preferiti restano nella cartella `data` accanto al programma.

**Linux.** Scarica il file `.AppImage`, consenti di eseguirlo come programma nelle proprietà del file e fai doppio clic. Serve un sistema con glibc 2.35 o successiva, come Ubuntu 22.04 o Linux Mint 21.

**macOS (processori Apple: M1 e successivi).** Apri il file `.dmg` e trascina RadioPyra nella cartella Applicazioni. Al primo avvio macOS blocca il programma, perché non ha una firma riconosciuta da Apple: vai in Impostazioni di Sistema → Privacy e sicurezza e fai clic su “Apri comunque”.

## Primo avvio

La finestra “Ti diamo il benvenuto in RadioPyra” si apre nella lingua del sistema e ti chiede la lingua, la cartella delle registrazioni e che cosa può scaricare il programma. Se sul computer c’è RadioSure, ti propone di importarne preferiti, cronologia e impostazioni. Poi il programma scarica il database delle stazioni: ci vuole solo un attimo.

## Trovare e ascoltare le stazioni

* Scrivi nel campo in alto: il nome di una stazione, un genere, un paese o una lingua. Gli accenti non contano.
* L’imbuto accanto al campo contiene i filtri: paese, genere, lingua, codec, solo preferiti, solo le mie stazioni.
* Fai doppio clic su una stazione (o premi Invio) per ascoltarla. Fai clic sull’intestazione di una colonna per ordinare l’elenco.
* L’etichetta con il codec, per esempio “MP3, 192 kbps”, ti permette di scegliere un altro indirizzo della stessa stazione.
* Fai clic sullo spettro per vedere la copertina del brano, e di nuovo per tornare indietro.
* La freccia in alto a destra riduce la finestra al solo lettore.
* **Fai clic con il tasto destro** sulla finestra per il menu principale con tutte le funzioni, o su una stazione dell’elenco per il menu di quella stazione.

Per ascoltare una stazione che non è nel database, trascina sulla finestra un file `.m3u`, `.pls`, `.asx` o `.url`, oppure copia il suo indirizzo e scegli Appunti → “Ascolta l’URL dagli appunti”. Con “Aggiungi una stazione” la tieni per sempre.

## Preferiti

Il cuore in basso apre i preferiti. Da lì aggiungi o rimuovi la stazione che stai ascoltando, ne cambi il posto nell’elenco e la sposti in un gruppo. Se sposti una stazione su o giù, l’ordine alfabetico si disattiva; puoi riattivarlo in Opzioni → Avanzate, dove trovi anche l’esportazione e l’importazione dell’elenco.

## Registrazione

Il cerchio rosso avvia e ferma la registrazione. Per impostazione predefinita l’audio viene salvato esattamente come lo trasmette la stazione, diviso in file in base ai titoli dei brani, dall’inizio del brano in corso. In Opzioni → Registrazione puoi cambiare la cartella, saltare pubblicità e ripetizioni oppure salvare in MP3.

Le stazioni HLS si possono registrare solo in MP3. La divisione in brani funziona quando la stazione trasmette i titoli.

Le registrazioni sono per uso personale; che cos’altro puoi farne dipende dalla legge sul diritto d’autore del tuo paese.

## Tastiera

| Tasti | Che cosa fanno |
|---|---|
| Ctrl+F | campo di ricerca |
| ↑ ↓ PgUp PgDn | spostarsi nell’elenco |
| Invio | ascoltare la stazione selezionata |
| F (nell’elenco) | aggiungere ai preferiti o rimuovere |
| tasti multimediali | ascolta/ferma, successiva, precedente |

In Opzioni → Scorciatoie puoi attivare anche scorciatoie che funzionano quando la finestra è nascosta: Shift+Alt+P (ascolta/ferma), M (disattiva audio), R (registra), N e B (successiva, precedente), H (mostra/nascondi la finestra), Num+ e Num− (volume).

## Lingua

RadioPyra parla 17 lingue e al primo avvio sceglie quella del sistema. Puoi cambiarla quando vuoi: fai clic con il tasto destro sulla finestra e scegli Lingua. I testi che in una lingua mancano ancora compaiono in inglese.

### La tua traduzione

Puoi migliorare una traduzione o aggiungere la tua lingua senza aspettare una nuova versione del programma:

* Scegli Lingua → “Cartella delle traduzioni…”. Si apre una cartella con il file `template.po`, che contiene tutti i testi.
* Copia quel file e dai alla copia come nome il codice della lingua, per esempio `es.po`, `uk.po` o `pt_BR.po`.
* Apri la copia nel programma gratuito [Poedit](https://poedit.net), traducila e salva. Accanto a ogni testo c’è la versione inglese. Lascia com’è ciò che sta tra parentesi graffe, come `{name}`.
* Nel menu Lingua scegli la voce con il nome del file, per esempio “Español - es.po”. Dopo altre correzioni salva il file e scegli di nuovo la stessa voce.

Il segno “(!)” accanto a un nome vuol dire che nel file c’è un errore. Scegli quella voce per vedere che cosa non va e in quale riga; la lingua del programma non cambia. RadioPyra legge dal file soltanto i testi: non ne esegue mai nulla e non accetta indirizzi che non ci sono nell’originale.

Aggiungeremo volentieri al programma una traduzione finita: invia il file in una [segnalazione su GitHub](https://github.com/external-user-84/radiopyra/issues).

## Aggiornamenti

Il database delle stazioni si aggiorna da solo. Quando esce una nuova versione del programma, RadioPyra te lo dice. Su Windows, se hai usato il programma di installazione, “Aggiorna ora” fa il resto; altrimenti la finestra porta alla pagina di download. Preferiti e impostazioni restano al loro posto. Entrambi i controlli si possono disattivare in Opzioni → Generale.

## Quando qualcosa non funziona

* **Una stazione non parte.** Prova un altro indirizzo sotto l’etichetta del codec. Alcune stazioni trasmettono solo nel loro paese.
* **Non parte niente e non c’è il database delle stazioni.** Controlla la connessione a Internet, poi Opzioni → Rete (proxy).
* **Nessun suono, anche se lo spettro si muove.** Controlla che l’audio non sia disattivato, poi il dispositivo in Opzioni → Audio.
* **Linux: i menu sono tagliati dalla finestra.** Succede in una sessione Wayland; in una sessione X11 i menu si aprono fuori dalla finestra.

Il programma scrive gli errori in `radiopyra.log`, nella cartella dei dati; dove si trova lo dice Opzioni → Info. Non invia mai il file a nessuno.

| Sistema | Cartella dei dati |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Preferiti, cronologia e impostazioni sono nel file `piwnica.pyra`. Per portarli su un altro computer, esci da RadioPyra e copia quel file.

## Privacy

RadioPyra non raccoglie statistiche e non dice a nessuno cosa ascolti. Si collega alla stazione che ascolti, a radiopyra.com (database delle stazioni e annuncio di una nuova versione), a GitHub (il programma di installazione di una nuova versione quando fai clic su “Aggiorna ora”, e il suo annuncio quando radiopyra.com non risponde) e, se lo consenti, a MusicBrainz e Cover Art Archive per le copertine e ai siti delle stazioni per i loro loghi.
