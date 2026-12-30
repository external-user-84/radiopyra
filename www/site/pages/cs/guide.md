# RadioPyra – návod

## Instalace

**Windows 10 a 11.** Spusťte `RadioPyra-<verze>-setup.exe`. Práva správce nepotřebujete, pokud nezvolíte instalaci pro všechny uživatele. Dokud program nemá podpis vydavatele, může se ve Windows objevit modré okno „Systém Windows ochránil váš počítač“: zvolte „Další informace“ a potom „Přesto spustit“.

Přenosná verze: rozbalte `RadioPyra-<verze>-portable-win64.zip` do libovolné složky, třeba na flash disk, a spusťte `radiopyra.exe`. Nastavení a oblíbené zůstávají ve složce `data` vedle programu.

**Linux.** Stáhněte soubor `.AppImage`, v jeho vlastnostech ho povolte spouštět jako program a dvakrát na něj klikněte. Potřebujete systém s glibc 2.35 nebo novější, například Ubuntu 22.04 nebo Linux Mint 21.

**macOS (procesory Apple: M1 a novější).** Otevřete soubor `.dmg` a přetáhněte RadioPyra do složky Aplikace. Při prvním spuštění macOS program zablokuje, protože nemá podpis od společnosti Apple: otevřete Nastavení systému → Soukromí a zabezpečení a klikněte na „Přesto otevřít“.

## První spuštění

Okno „Vítejte v programu RadioPyra“ se otevře v jazyce systému a zeptá se na jazyk, složku pro nahrávky a na to, co smí program stahovat. Pokud je v počítači RadioSure, nabídne přenesení oblíbených, historie a nastavení. Potom stáhne databázi stanic, což chvilku trvá.

## Hledání a přehrávání stanic

* Začněte psát do pole nahoře: název stanice, žánr, zemi nebo jazyk. Na háčcích a čárkách nezáleží.
* Trychtýř vedle pole skrývá filtry: země, žánr, jazyk, kodek, jen oblíbené, jen moje stanice.
* Dvojklikem na stanici (nebo klávesou Enter) ji přehrajete. Kliknutím na záhlaví sloupce seznam seřadíte.
* Štítek s kodekem, například „MP3, 192 kbps“, umožňuje vybrat jinou adresu téže stanice.
* Kliknutím na spektrum zobrazíte obal ke skladbě, dalším kliknutím se vrátíte zpět.
* Šipka v pravém horním rohu sbalí okno jen na přehrávač.
* **Pravým tlačítkem** na okně otevřete hlavní nabídku se všemi funkcemi, na stanici v seznamu nabídku té stanice.

Stanici, která není v databázi, přehrajete tak, že na okno přetáhnete soubor `.m3u`, `.pls`, `.asx` nebo `.url`. Nebo zkopírujte její adresu a zvolte Schránka → „Přehrát stream z adresy ve schránce“. Natrvalo ji uložíte přes „Přidat novou stanici“.

## Oblíbené

Srdce dole otevírá oblíbené stanice. Můžete tam přidat nebo odebrat stanici, která právě hraje, změnit její místo v seznamu a přesunout ji do skupiny. Posunutím stanice výš nebo níž se vypne řazení podle abecedy; znovu ho zapnete v části Možnosti → Pokročilé, kde můžete seznam také exportovat a importovat.

## Nahrávání

Červené kolečko spouští a zastavuje nahrávání. Zvuk se ve výchozím nastavení ukládá přesně tak, jak ho stanice vysílá, rozdělený do souborů podle názvů skladeb a od začátku aktuální skladby. V části Možnosti → Nahrávání nastavíte složku, vynechávání reklam a skladeb, které už máte, nebo ukládání do MP3.

Stanice HLS lze nahrávat jen do MP3. Dělení na skladby funguje, když stanice vysílá názvy.

Nahrávky jsou pro vaši vlastní potřebu; co dalšího s nimi smíte dělat, záleží na autorském právu ve vaší zemi.

## Klávesnice

| Klávesy | Co dělají |
|---|---|
| Ctrl+F | vyhledávací pole |
| ↑ ↓ PgUp PgDn | pohyb v seznamu |
| Enter | přehrát vybranou stanici |
| F (v seznamu) | přidat do oblíbených nebo odebrat |
| multimediální klávesy | přehrát/zastavit, další, předchozí |

V části Možnosti → Klávesové zkratky zapnete i zkratky, které fungují, když je okno skryté: Shift+Alt+P (přehrát/zastavit), M (ztlumit), R (nahrávat), N a B (další, předchozí), H (zobrazit/skrýt okno), Num+ a Num− (hlasitost).

## Jazyk

RadioPyra umí 17 jazyků a při prvním spuštění si vybere jazyk systému. Změnit ho můžete kdykoli: klikněte na okno pravým tlačítkem a zvolte Jazyk. Texty, které v daném jazyce ještě chybí, se zobrazují anglicky.

### Vlastní překlad

Překlad můžete vylepšit nebo přidat svůj jazyk a nemusíte čekat na novou verzi programu:

* Zvolte Jazyk → „Složka s překlady…“. Otevře se složka se souborem `template.po`, ve kterém jsou všechny texty.
* Soubor zkopírujte a kopii pojmenujte kódem jazyka, například `es.po`, `uk.po` nebo `pt_BR.po`.
* Kopii otevřete v bezplatném programu [Poedit](https://poedit.net), přeložte ji a uložte. U každého textu je i jeho anglická verze. To, co je ve složených závorkách, například `{name}`, nechte beze změny.
* V nabídce Jazyk vyberte položku s názvem souboru, například „Español - es.po“. Po dalších opravách soubor uložte a vyberte ji znovu.

Značka „(!)“ u názvu znamená, že je v souboru chyba. Když takovou položku vyberete, uvidíte, co je špatně a na kterém řádku; jazyk programu se nezmění. RadioPyra ze souboru jen čte texty: nikdy z něj nic nespouští a nepřijímá adresy, které nejsou v originálu.

Hotový překlad do programu rádi přidáme: pošlete soubor v [hlášení na GitHubu](https://github.com/external-user-84/radiopyra/issues).

## Aktualizace

Databáze stanic se obnovuje sama. Když vyjde nová verze programu, RadioPyra vám dá vědět. Ve Windows, v kopii nainstalované instalátorem, stačí kliknout na „Aktualizovat nyní“ a zbytek proběhne sám; jinak vás okno dovede na web, odkud si novou verzi stáhnete. Oblíbené a nastavení zůstanou. Obě kontroly lze vypnout v části Možnosti → Obecné.

## Když něco nefunguje

* **Stanice nehraje.** Zkuste jinou adresu pod štítkem s kodekem. Některé stanice vysílají jen ve své zemi.
* **Nic nehraje a chybí databáze stanic.** Zkontrolujte připojení k internetu a potom Možnosti → Síť (proxy).
* **Není slyšet zvuk, i když se spektrum hýbe.** Zkontrolujte ztlumení a zařízení v části Možnosti → Zvuk.
* **Linux: okno ořezává nabídky.** To se stává v relaci Wayland; v relaci X11 se nabídky otevírají i mimo okno.

Chyby program zapisuje do souboru `radiopyra.log` ve složce s daty; kde je, zjistíte v části Možnosti → Info. Soubor nikdy nikomu neposílá.

| Systém | Složka s daty |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Oblíbené, historie a nastavení jsou v souboru `piwnica.pyra`. Chcete-li je přenést do jiného počítače, ukončete RadioPyra a soubor zkopírujte.

## Soukromí

RadioPyra neshromažďuje statistiky a nikomu neříká, co posloucháte. Připojuje se ke stanici, kterou přehráváte, k radiopyra.com (databáze stanic a zpráva o nové verzi), ke GitHubu (instalátor nové verze, když kliknete na „Aktualizovat nyní“, a zpráva o ní, když radiopyra.com neodpovídá), a pokud to dovolíte, také k MusicBrainz a Cover Art Archive pro obaly a na weby stanic pro jejich loga.
