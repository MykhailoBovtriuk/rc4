# rc4 installeren op Windows 10 en 11

Windows waarschuwt voor rc4 omdat het nog geen betaald certificaat heeft. Je staat het één keer toe. Eerst komt het korte plan. Is een stap niet duidelijk, ga dan naar het deel dat ernaast staat.

## In het kort

1. Download het bestand voor Windows van de rc4-site. Houdt de browser het tegen? [[W1]]
2. Klik met rechts op het bestand → **Properties** (Eigenschappen) → vink **Unblock** (Blokkering opheffen) aan → **Apply** (Toepassen) → **OK**. Niet duidelijk? [[W2]]
3. Dubbelklik op het bestand en doorloop de installatie. Verschijnt er een blauw venster? [[W3]] Gaat het over Smart App Control? [[W4]]
4. Vraagt Windows naar het netwerk, klik dan op **Allow** (Toestaan). Niet duidelijk? [[W5]]
5. Richt de camera van de telefoon op de QR-code in het rc4-venster en typ op de telefoon de vier cijfers die de computer toont. Maakt de telefoon geen verbinding? [[W6]]

## W1. Het bestand downloaden

1. Klik op de site op **Download voor Windows**. De 64-bits versie past op bijna elke pc.
2. Het bestand heet `rc4-windows-x64-setup.exe` en staat in de map **Downloads**.
3. Meldt Edge dat het bestand niet vaak wordt gedownload (isn't commonly downloaded), wijs dan het bestand aan in de lijst met downloads en klik op de drie puntjes **…**
4. Klik op **Keep**, dan op **Show more** en dan op **Keep anyway**.

Welke processor je hebt, zie je bij **Settings → System → About**, op de regel **System type**. ARM-based betekent het ARM-bestand, 32-bit betekent het 32-bits bestand.

## W2. De blokkering van het bestand opheffen

1. Open **File Explorer** (Verkenner), de gele map op de taakbalk.
2. Kies links **Downloads**.
3. Klik met de **rechter** muisknop op `rc4-windows-x64-setup.exe`.
4. Kies **Properties** (Eigenschappen).
5. Blijf op het eerste tabblad, **General** (Algemeen).
6. Zoek helemaal onderaan de regel **Security** (Beveiliging) en vink **Unblock** (Blokkering opheffen) aan.
7. Klik op **Apply** (Toepassen) en dan op **OK**.

Staat er geen regel Security? Dan is het bestand al vrijgegeven. Ga verder met de installatie.

## W3. Het blauwe venster «Windows protected your PC»

1. Klik op **More info**, de kleine tekst onder de melding.
2. Onderaan verschijnt de knop **Run anyway**. Klik erop.
3. Vraagt Windows of er wijzigingen op de computer mogen worden aangebracht, klik dan op **Yes** (Ja).
4. Klik daarna steeds op **Next** en **Install**, en aan het eind op **Finish**.

## W4. Smart App Control blokkeert rc4 (alleen Windows 11)

Dit venster heeft geen knop om de app toch te starten. Microsoft staat geen uitzondering voor één app toe, dus Smart App Control moet helemaal uit. Dat verzwakt de bescherming tegen alle onbekende apps, dus beslis zelf.

1. Open **Start**, typ **Windows Security** en open die app.
2. Kies **App & browser control**.
3. Klik op **Smart App Control settings**.
4. Kies **Off** en bevestig.
5. Start het rc4-bestand opnieuw.

In een bijgewerkte Windows 11 kun je het op dezelfde plek weer aanzetten. Bij oudere versies moet je Windows daarvoor opnieuw installeren. Staat het weer aan, dan kan het rc4 opnieuw blokkeren.

## W5. Het netwerk toestaan

De telefoon bereikt de computer via je wifi thuis, dus zonder deze toestemming werkt rc4 niet.

- **Windows 11:** klik op **Allow** (Toestaan).
- **Windows 10:** vink **Private networks** (Privénetwerken) aan en klik op **Allow access**.

Op Cancel geklikt? Dan:

1. Open **Windows Security → Firewall & network protection**.
2. Klik op **Allow an app through firewall**.
3. Klik op **Change settings**.
4. Zoek **rc4** en vink het vakje naast de naam en het vakje in de kolom **Private** aan.
5. Klik op **OK**.

## W6. De telefoon maakt geen verbinding

1. Controleer of de telefoon en de computer op dezelfde wifi zitten. Op gast- en kantoornetwerken kunnen apparaten elkaar vaak niet zien.
2. Open op de computer **Settings → Network & internet**, kies je netwerk en zet het op **Private network** (in Windows 10 gewoon **Private**).
3. Controleer de toestemming uit deel W5.
4. De QR-code werkt 2 minuten. Te laat? Klik op **New code** (Nieuwe code).
