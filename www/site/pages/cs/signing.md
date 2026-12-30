# Zásady podepisování kódu

Soubory zatím podepsané nejsou: tyto zásady začnou platit, jakmile SignPath Foundation projekt přijme.

Bezplatné podepisování kódu poskytuje [SignPath.io](https://about.signpath.io/), certifikát [SignPath Foundation](https://signpath.org/).

## Co se podepisuje

* Program pro Windows `radiopyra.exe` a instalátor pro Windows `RadioPyra-<verze>-setup.exe`, zveřejněné na stránce s vydáními projektu.
* K podpisu se předávají jen soubory, které z veřejného zdrojového kódu v tomto repozitáři sestavil pracovní postup projektu v GitHub Actions (`.github/workflows/release.yml`). FFmpeg se ve stejném pracovním postupu sestavuje ze zdrojového kódu a je součástí `radiopyra.exe`. Podepisuje se i odinstalátor, který je uvnitř instalátoru.

## Tým a role

* Autoři změn a recenzenti: [Jakub Górny a přispěvatelé](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Schvalovatelé (schvalují každou žádost o podpis ve službě SignPath): Jakub Górny ([external-user-84](https://github.com/external-user-84)).

Všichni členové týmu používají pro GitHub a SignPath vícefaktorové ověřování.

## Ochrana soukromí

Tento program nepředává žádné informace jiným systémům v síti, pokud o to výslovně nepožádá uživatel nebo osoba, která program instaluje či provozuje. Konkrétně RadioPyra:

* připojuje se k rozhlasové stanici, kterou si uživatel zvolí k přehrávání;
* stahuje databázi stanic a zjišťuje nové verze programu na `radiopyra.com` nebo, když tento web neodpovídá, na GitHubu (obojí lze vypnout v možnostech); aktualizace programu se stáhne z GitHub Releases a nainstaluje teprve poté, co uživatel klikne na „Aktualizovat nyní“;
* vyhledává obal k právě přehrávané skladbě v MusicBrainz a Cover Art Archive (posílá název skladby, který stanice vysílá) pro zobrazení obalu a systémový panel médií; lze to vypnout v možnostech;
* stahuje logo stanice z adresy uvedené v databázi stanic, když uživatel otevře podrobnosti o této stanici (stejná volba jako u obalů);
* neposílá telemetrii, statistiky, identifikátory instalace ani údaje o poslechu a nic nehlásí do Radio-Browser.

Hlavička User-Agent posílaná s každým požadavkem obsahuje jen název programu, verzi a adresu projektu.
