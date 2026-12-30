![Edge Extrude · Osazení z hrany](docs/cover.svg)

# Osazení z hrany pro SolidCraft

[English guide](README.md) · [Sestavení a testy](BUILD.md) · [Změny](CHANGELOG.md) · [Licence MIT](LICENSE)

Vyber jednu hranu tělesa a vytvoř lem, drážku nebo obdélníkové žebro. Z kružnice vznikne mezikruží, z oblouku výseč a z úsečky obdélník. V historii SolidCraftu zůstane náčrt s vazbou na hranu a vysunutí.

Stáhni si [obrázkový testovací návod](docs/Test-Osazeni-4.0.2.html) a otevři soubor HTML v prohlížeči. Obsahuje 24 kontrol pro obě jazykové verze. Výsledky se ukládají jen v prohlížeči.

## Instalace

1. Před vydáním si sestav **osazeni-4.0.2.zip** podle [postupu sestavení](BUILD.md). Po vydání ho najdeš na GitHubu v **Releases → Assets**. ZIP nerozbaluj. Archiv se zdrojovým kódem je určený pro vývojáře.
2. V desktopovém SolidCraftu otevři **Předvolby → Moduly plug-in → Nainstalovat modul plug-in…** a vyber ZIP. Po vydání první stabilní verze můžeš také použít instalaci z URL veřejného repozitáře.
3. Zkontroluj oprávnění a potvrď instalaci přímo v běžícím SolidCraftu. Pokud už máš modul `osazeni`, zvol **Aktualizovat** a potom **OK**.
4. Na kartě **Model → Moduly plug-in** vyber **Osazení z hrany**. Druhé tlačítko **Edge Extrude** spouští tutéž funkci v angličtině. Společná tlačítka dialogu se řídí jazykem aplikace.

Otestováno ve Windows pomocí SolidCraft CLI 0.77.0. Modul nepotřebuje Python ani oprávnění k síti nebo souborům.

## První lem na válci

Vytvoř válec **Ø40 × 12 mm**. Ukonči náčrt, vyber vnější kruhovou hranu horního čela a otevři příkaz. V poli **Hrana** má být jedna vybraná položka.

| 1 · Vyber horní obvod válce | 2 · Zkontroluj náhled lemu |
| --- | --- |
| ![Válec před vysunutím](docs/select.png) | ![Nové plochy lemu vyznačené modře](docs/rim.png) |

Nech **Odečíst** vypnuté. Nastav **Šířku 2 mm**, **Výšku / hloubku 3 mm** a **Odsazení 0 mm**. Sekci **Rozsah** nech sbalenou. Zkontroluj náhled a stiskni **Spustit**. Lem má vnější Ø40 a vnitřní Ø36. Změň původní válec na Ø50 a vnitřní průměr se přepočítá na Ø46.

Na obrázcích jsou nové plochy zvýrazněné modře. Doplněk barvu tvého tělesa nemění.

## Drážka, nebo osazení?

![Řez drážkou s vyznačením hrany, odsazení, šířky a hloubky](docs/section-cs.svg)

Pro každý příklad začni s původním válcem. Zapni **Odečíst**. Kladné odsazení posune profil od kruhové hrany ke středu.

| Drážka · odsazení 5 mm | Osazení · odsazení 0 mm |
| --- | --- |
| ![Kruhová drážka](docs/groove.png) | ![Osazení na obvodu](docs/shoulder.png) |
| Šířka 2 mm, hloubka 3 mm. Drážka má vnitřní Ø26 a vnější Ø30. | Šířka 4 mm, hloubka 3 mm. Uprostřed zůstane čep Ø32. |

Pokud se kuželový plášť ve směru řezu rozšiřuje, doplněk při nulovém odsazení protáhne řez přes plášť. Na kraji tak nezůstane tenká stěna. Přesah se počítá při vytvoření. Po pozdějším zvětšení hloubky nebo úkosu obvod znovu zkontroluj.

## Jak zkrátit osazení

Dole rozbal **Rozsah**. Do společného pole **Od → Do** zapiš oba konce vedle sebe. Výchozí `0 – 0` znamená celou hranu. Nula vpravo znamená konec hrany. Stačí obyčejný spojovník, například `5 - 35`. Funguje desetinná čárka i tečka.

| Kružnice a oblouk · stupně | Úsečka · milimetry |
| --- | --- |
| ![Výseč mezikruží o úhlu 120°](docs/sector.png) | ![Obdélník s volnými konci](docs/strip.png) |
| Válec Ø40, **Odečíst** vypnuté, šířka 4, výška 5, odsazení 0. Zápisem `30 - 150` vznikne výseč 120°. | Kvádr 24 × 40 × 10 mm, horní hrana délky 40 mm, **Odečíst** vypnuté, šířka 4, výška 5. Zápisem `5 - 35` vznikne žebro délky 30 mm. |

Počátek určuje geometrie hrany. Místo kliknutí ho neovlivní. U otevřeného oblouku zůstaň v jeho úhlovém rozsahu. U úsečky se zachovávají mezery na obou koncích. Po prodloužení hrany ze 40 na 50 mm se žebro prodlouží na 40 mm.

## Když náhled nesedí

- **Jiná strana rohu** — vyber přilehlou **Rovinnou stěnu** stejného tělesa. Žebro se orientuje podle vybrané stěny. Přidání směřuje ven a odečtení do tělesa.
- **Objem se nemění** — profil se při přidávání musí dotýkat tělesa. Při odečítání musí zasahovat do materiálu. Oddělený výsledek doplněk odmítne.
- **Po aktualizaci chybí oprávnění** — nainstaluj vydaný ZIP znovu přímo v běžícím SolidCraftu a schval aktuální verzi.
- **Po změně původního tělesa** — projekce sleduje hranu. Když posuneš rovinu náčrtu, rozdělíš hranu nebo ji zkrátíš pod součet mezer, může být nutné osazení vytvořit znovu. Doplněk nepodporuje splajny ani výběr více hran najednou.

[Dokumentace SolidCraftu](https://github.com/tangency-labs/solidcraft/blob/main/docs/plugins.md) · [Licence použitých součástí](THIRD_PARTY.txt)

Komunitní doplněk od 3D-Revolte.
