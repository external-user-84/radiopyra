# RadioPyra – návod

## Inštalácia

**Windows 10 a 11.** Spustite `RadioPyra-<verzia>-setup.exe`. Práva správcu nepotrebujete, ak nezvolíte inštaláciu pre všetkých používateľov. Kým program nemá podpis vydavateľa, môže sa vo Windowse objaviť modré okno „Systém Windows ochránil váš počítač“: zvoľte „Ďalšie informácie“ a potom „Spustiť aj tak“.

Prenosná verzia: rozbaľte `RadioPyra-<verzia>-portable-win64.zip` do ľubovoľného priečinka, napríklad na USB kľúč, a spustite `radiopyra.exe`. Nastavenia a obľúbené zostávajú v priečinku `data` vedľa programu.

**Linux.** Stiahnite súbor `.AppImage`, v jeho vlastnostiach ho povoľte spúšťať ako program a dvakrát naň kliknite. Potrebujete systém s glibc 2.35 alebo novšou, napríklad Ubuntu 22.04 alebo Linux Mint 21.

**macOS (procesory Apple: M1 a novšie).** Otvorte súbor `.dmg` a presuňte RadioPyra do priečinka Aplikácie. Pri prvom spustení macOS program zablokuje, pretože nemá podpis od spoločnosti Apple: otvorte Systémové nastavenia → Súkromie a bezpečnosť a kliknite na „Otvoriť aj tak“.

## Prvé spustenie

Okno „Vitajte v programe RadioPyra“ sa otvorí v jazyku systému a opýta sa na jazyk, priečinok na nahrávky a na to, čo smie program sťahovať. Ak je v počítači RadioSure, ponúkne prenesenie obľúbených, histórie a nastavení. Potom stiahne databázu staníc, čo chvíľu trvá.

## Hľadanie a prehrávanie staníc

* Začnite písať do poľa hore: názov stanice, žáner, krajinu alebo jazyk. Na mäkčeňoch a dĺžňoch nezáleží.
* Lievik vedľa poľa skrýva filtre: krajina, žáner, jazyk, kodek, len obľúbené, len moje stanice.
* Dvojitým kliknutím na stanicu (alebo klávesom Enter) ju prehráte. Kliknutím na hlavičku stĺpca zoznam zoradíte.
* Štítok s kodekom, napríklad „MP3, 192 kbps“, umožňuje vybrať inú adresu tej istej stanice.
* Kliknutím na spektrum zobrazíte obal k skladbe, ďalším kliknutím sa vrátite späť.
* Šípka v pravom hornom rohu zbalí okno na samotný prehrávač.
* **Pravým tlačidlom** na okne otvoríte hlavnú ponuku so všetkými funkciami, na stanici v zozname ponuku tejto stanice.

Stanicu, ktorá nie je v databáze, prehráte tak, že na okno presuniete súbor `.m3u`, `.pls`, `.asx` alebo `.url`. Alebo skopírujte jej adresu a zvoľte Schránka → „Prehrať stream z adresy v schránke“. Natrvalo ju uložíte cez „Pridať novú stanicu“.

## Obľúbené

Srdce dole otvára obľúbené stanice. Môžete tam pridať alebo odobrať stanicu, ktorá práve hrá, zmeniť jej miesto v zozname a presunúť ju do skupiny. Posunutím stanice vyššie alebo nižšie sa vypne zoradenie podľa abecedy; znova ho zapnete v časti Možnosti → Rozšírené, kde môžete zoznam aj exportovať a importovať.

## Nahrávanie

Červený krúžok spúšťa a zastavuje nahrávanie. Zvuk sa predvolene ukladá presne tak, ako ho stanica vysiela, rozdelený do súborov podľa názvov skladieb a od začiatku aktuálnej skladby. V časti Možnosti → Nahrávanie nastavíte priečinok, vynechávanie reklám a skladieb, ktoré už máte, alebo ukladanie do MP3.

Stanice HLS sa dajú nahrávať len do MP3. Delenie na skladby funguje, keď stanica vysiela názvy.

Nahrávky sú pre vašu vlastnú potrebu; čo ďalšie s nimi smiete robiť, závisí od autorského práva vo vašej krajine.

## Klávesnica

| Klávesy | Čo robia |
|---|---|
| Ctrl+F | vyhľadávacie pole |
| ↑ ↓ PgUp PgDn | pohyb v zozname |
| Enter | prehrať vybranú stanicu |
| F (v zozname) | pridať do obľúbených alebo odobrať |
| multimediálne klávesy | prehrať/zastaviť, ďalšia, predošlá |

V časti Možnosti → Klávesové skratky zapnete aj skratky, ktoré fungujú, keď je okno skryté: Shift+Alt+P (prehrať/zastaviť), M (stlmiť), R (nahrávať), N a B (ďalšia, predošlá), H (zobraziť/skryť okno), Num+ a Num− (hlasitosť).

## Jazyk

RadioPyra ovláda 17 jazykov a pri prvom spustení si vyberie jazyk systému. Zmeniť ho môžete kedykoľvek: kliknite na okno pravým tlačidlom a zvoľte Jazyk. Texty, ktoré v danom jazyku ešte chýbajú, sa zobrazujú po anglicky.

### Vlastný preklad

Preklad môžete vylepšiť alebo pridať svoj jazyk a nemusíte čakať na novú verziu programu:

* Zvoľte Jazyk → „Priečinok s prekladmi…“. Otvorí sa priečinok so súborom `template.po`, v ktorom sú všetky texty.
* Súbor skopírujte a kópiu pomenujte kódom jazyka, napríklad `es.po`, `uk.po` alebo `pt_BR.po`.
* Kópiu otvorte v bezplatnom programe [Poedit](https://poedit.net), preložte ju a uložte. Pri každom texte je aj jeho anglická verzia. To, čo je v zložených zátvorkách, napríklad `{name}`, nechajte bez zmeny.
* V ponuke Jazyk vyberte položku s názvom súboru, napríklad „Español - es.po“. Po ďalších opravách súbor uložte a vyberte ju znova.

Značka „(!)“ pri názve znamená, že v súbore je chyba. Keď takú položku vyberiete, uvidíte, čo je zle a v ktorom riadku; jazyk programu sa nezmení. RadioPyra zo súboru iba číta texty: nikdy z neho nič nespúšťa a neprijíma adresy, ktoré nie sú v origináli.

Hotový preklad do programu radi pridáme: pošlite súbor v [hlásení na GitHube](https://github.com/external-user-84/radiopyra/issues).

## Aktualizácie

Databáza staníc sa obnovuje sama. Keď vyjde nová verzia programu, RadioPyra vám dá vedieť. Vo Windowse, v kópii nainštalovanej inštalátorom, stačí kliknúť na „Aktualizovať teraz“ a zvyšok prebehne sám; inak vás okno privedie na web, odkiaľ si novú verziu stiahnete. Obľúbené a nastavenia zostanú. Obe kontroly sa dajú vypnúť v časti Možnosti → Všeobecné.

## Keď niečo nefunguje

* **Stanica nehrá.** Skúste inú adresu pod štítkom s kodekom. Niektoré stanice vysielajú len vo svojej krajine.
* **Nič nehrá a chýba databáza staníc.** Skontrolujte pripojenie na internet a potom Možnosti → Sieť (proxy).
* **Nepočuť zvuk, hoci sa spektrum hýbe.** Skontrolujte stlmenie a zariadenie v časti Možnosti → Zvuk.
* **Linux: okno orezáva ponuky.** Stáva sa to v relácii Wayland; v relácii X11 sa ponuky otvárajú aj mimo okna.

Chyby program zapisuje do súboru `radiopyra.log` v priečinku s dátami; kde je, zistíte v časti Možnosti → Info. Súbor nikdy nikomu neposiela.

| Systém | Priečinok s dátami |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Obľúbené, história a nastavenia sú v súbore `piwnica.pyra`. Ak ich chcete preniesť do iného počítača, ukončite RadioPyra a súbor skopírujte.

## Súkromie

RadioPyra nezbiera štatistiky a nikomu nehovorí, čo počúvate. Pripája sa k stanici, ktorú prehrávate, k radiopyra.com (databáza staníc a správa o novej verzii), ku GitHubu (inštalátor novej verzie, keď kliknete na „Aktualizovať teraz“, a správa o nej, keď radiopyra.com neodpovedá), a ak to dovolíte, aj k MusicBrainz a Cover Art Archive po obaly a na weby staníc po ich logá.
