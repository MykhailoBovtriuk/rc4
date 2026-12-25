# rc4 installeren op een Mac

macOS waarschuwt voor rc4 omdat het nog geen betaald certificaat heeft. Op macOS 15 en nieuwer sta je het twee keer toe: eerst het gedownloade bestand, dan rc4 zelf. Eerst komt het korte plan. Is een stap niet duidelijk, ga dan naar het deel dat ernaast staat.

## In het kort

1. Download het bestand voor Mac van de rc4-site. Weet je niet of je Apple Silicon of Intel nodig hebt? [[M1]]
2. Dubbelklik op het gedownloade bestand. Blokkeert de Mac het, klik dan op **Done** (Gereed), niet op **Move to Trash**.
3. Open **System Settings → Privacy & Security** (Systeeminstellingen → Privacy en beveiliging), scrol helemaal naar beneden en klik op **Open Anyway** (Open toch). Niet duidelijk? [[M3]]
4. Sleep rc4 naar de map **Applications** (Apps). Niet duidelijk? [[M2]]
5. Open rc4 vanuit **Applications**. De Mac blokkeert ook rc4 zelf: klik op **Done** en herhaal stap 3. Heb je macOS 13 of 14? [[M4]]
6. Zet rc4 aan bij **Accessibility** (Toegankelijkheid). Niet duidelijk? [[M5]]
7. Richt de camera van de telefoon op de QR-code in het rc4-venster en typ op de telefoon de vier cijfers die de Mac toont. Maakt de telefoon geen verbinding? [[M6]]

## M1. Het bestand kiezen en downloaden

1. Klik op de appel linksboven op het scherm.
2. Kies **About This Mac** (Over deze Mac).
3. Staat er **Chip: Apple M…**? Download **Apple Silicon**. Staat er **Processor: Intel**? Download **Intel**.
4. In hetzelfde venster staat de versie van macOS. Je hebt 13 of nieuwer nodig.

## M2. rc4 naar Applications verplaatsen

1. Open **Finder** en kies links **Downloads**.
2. Dubbelklik op `rc4-macos-arm64.dmg` (op Intel is het `rc4-macos-x64.dmg`).
3. Zegt de Mac dat het bestand is geblokkeerd? Klik op **Done**, sta het bestand toe zoals in deel M3 en kom hier terug.
4. Sleep in het venster dat opent het **rc4**-symbool naar de map **Applications**.
5. Sluit dat venster. Open rc4 voortaan alleen vanuit de map **Applications**.

## M3. Openen toestaan (macOS 15 en nieuwer)

De Mac blokkeert twee keer: eerst het gedownloade `.dmg`-bestand, daarna rc4 zelf. Doorloop deze stappen dus twee keer.

1. Dubbelklik op wat je wilt openen: het `.dmg`-bestand in **Downloads** of **rc4** in **Applications**.
2. De Mac meldt dat het niet kan worden gecontroleerd. Klik op **Done**. Klik niet op **Move to Trash**, want dan wordt het bestand verwijderd.
3. Klik op de appel linksboven → **System Settings** (Systeeminstellingen).
4. Kies links **Privacy & Security** (Privacy en beveiliging). Dat staat verder naar beneden, na **Lock Screen**.
5. Scrol rechts helemaal naar beneden, tot het kopje **Security** (Beveiliging).
6. Zoek de melding over het bestand of over rc4.app, bijvoorbeeld **“rc4-macos-arm64.dmg” was blocked to protect your Mac**. Klik ernaast op **Open Anyway** (Open toch).
7. Bevestig nog een keer als de Mac dat vraagt en voer het wachtwoord in waarmee je op de Mac inlogt.

De instelling **Allow applications from** boven die melding hoef je niet te veranderen.

Geen knop Open Anyway? Die verschijnt pas nadat je het bestand hebt proberen te openen en verdwijnt na ongeveer een uur. Open het bestand of rc4 opnieuw en ga terug naar de instellingen.

## M4. Openen toestaan (macOS 13 en 14)

1. Klik in **Applications** met de rechter muisknop op **rc4**, of houd **Control** ingedrukt en klik.
2. Kies **Open**.
3. Klik in de waarschuwing nog een keer op **Open**.

## M5. Bediening toestaan

Zonder deze toestemming kan de telefoon de aanwijzer niet bewegen en geen toetsen indrukken.

1. Klik in het rc4-venster naast **Accessibility** op **Open Settings**. Staat er al **Granted**? Ga naar stap 4.
2. Er opent een lijst met de tekst **Allow the applications below to control your computer**. Zet de schakelaar naast **rc4** aan.
3. Voer het wachtwoord van je Mac in als erom wordt gevraagd.
4. Ga terug naar het rc4-venster en klik op **Next**. De QR-code verschijnt.
5. Vraagt de Mac naar apparaten op het lokale netwerk of inkomende verbindingen, klik dan op **Allow** (Sta toe).

Ging de lijst niet vanzelf open? Ga naar **System Settings → Privacy & Security → Accessibility**. Links in het menu staat nog een onderdeel dat ook **Accessibility** heet. Dat is niet het goede.

Staat rc4 al aan, maar vraagt het er nog steeds om? Zet de schakelaar uit en weer aan.

De toestemming **Screen Recording** is niet verplicht.

## M6. De telefoon maakt geen verbinding

1. Controleer of de telefoon en de Mac op dezelfde wifi zitten. Op gast- en kantoornetwerken kunnen apparaten elkaar vaak niet zien.
2. Open **System Settings → Privacy & Security → Local Network**. Staat rc4 in de lijst, zet het dan aan.
3. Open **System Settings → Network → Firewall**. Staat die aan, klik dan op **Options** en sta inkomende verbindingen voor rc4 toe.
4. De QR-code werkt 2 minuten. Te laat? Klik op **New code** (Nieuwe code).
