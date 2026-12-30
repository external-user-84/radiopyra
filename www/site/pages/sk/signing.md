# Zásady podpisovania kódu

Súbory zatiaľ nie sú podpísané: tieto zásady začnú platiť, len čo SignPath Foundation projekt prijme.

Bezplatné podpisovanie kódu poskytuje [SignPath.io](https://about.signpath.io/), certifikát [SignPath Foundation](https://signpath.org/).

## Čo sa podpisuje

* Program pre Windows `radiopyra.exe` a inštalátor pre Windows `RadioPyra-<verzia>-setup.exe`, zverejnené na stránke s vydaniami projektu.
* Na podpis sa predkladajú len súbory, ktoré z verejného zdrojového kódu v tomto repozitári zostavil pracovný postup projektu v GitHub Actions (`.github/workflows/release.yml`). FFmpeg sa v tom istom pracovnom postupe zostavuje zo zdrojového kódu a je súčasťou `radiopyra.exe`. Podpisuje sa aj odinštalátor, ktorý je vnútri inštalátora.

## Tím a roly

* Autori zmien a recenzenti: [Jakub Górny a prispievatelia](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Schvaľovatelia (schvaľujú každú žiadosť o podpis v službe SignPath): Jakub Górny ([external-user-84](https://github.com/external-user-84)).

Všetci členovia tímu používajú pre GitHub a SignPath viacfaktorové overovanie.

## Ochrana súkromia

Tento program neodovzdáva žiadne informácie iným systémom v sieti, ak o to výslovne nepožiada používateľ alebo osoba, ktorá program inštaluje či prevádzkuje. Konkrétne RadioPyra:

* pripája sa k rozhlasovej stanici, ktorú si používateľ zvolí na prehrávanie;
* sťahuje databázu staníc a zisťuje nové verzie programu na `radiopyra.com` alebo, keď tento web neodpovedá, na GitHube (oboje sa dá vypnúť v možnostiach); aktualizácia programu sa stiahne z GitHub Releases a nainštaluje až po tom, ako používateľ klikne na „Aktualizovať teraz“;
* vyhľadáva obal k práve prehrávanej skladbe v MusicBrainz a Cover Art Archive (posiela názov skladby, ktorý stanica vysiela) na zobrazenie obalu a pre systémový panel médií; dá sa to vypnúť v možnostiach;
* sťahuje logo stanice z adresy uvedenej v databáze staníc, keď používateľ otvorí podrobnosti o tejto stanici (tá istá voľba ako pri obaloch);
* neposiela telemetriu, štatistiky, identifikátory inštalácie ani údaje o počúvaní a nič nehlási do Radio-Browser.

Hlavička User-Agent posielaná s každou požiadavkou obsahuje len názov programu, verziu a adresu projektu.
