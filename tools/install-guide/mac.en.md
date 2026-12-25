# How to install rc4 on a Mac

macOS warns about rc4 because it has no paid certificate yet. On macOS 15 and later you allow it twice: first the downloaded file, then rc4 itself. The short plan comes first. If a step is not clear, go to the section named next to it.

## In short

1. Download the Mac file from the rc4 site. Not sure whether you need Apple Silicon or Intel? [[M1]]
2. Double-click the downloaded file. If the Mac blocks it, press **Done**, not **Move to Trash**.
3. Open **System Settings → Privacy & Security**, scroll to the very bottom and press **Open Anyway**. Not clear? [[M3]]
4. Drag rc4 to the **Applications** folder. Not clear? [[M2]]
5. Open rc4 from **Applications**. The Mac blocks it too: press **Done** and repeat step 3. Do you have macOS 13 or 14? [[M4]]
6. Switch rc4 on under **Accessibility**. Not clear? [[M5]]
7. Point the phone's camera at the QR code in the rc4 window, then type on the phone the four digits the Mac shows. The phone doesn't connect? [[M6]]

## M1. Choose and download the file

1. Click the apple in the top left corner of the screen.
2. Choose **About This Mac**.
3. Does it say **Chip: Apple M…**? Download **Apple Silicon**. Does it say **Processor: Intel**? Download **Intel**.
4. The same window shows the macOS version. You need 13 or later.

## M2. Move rc4 to Applications

1. Open **Finder** and choose **Downloads** on the left.
2. Double-click `rc4-macos-arm64.dmg` (on Intel it is `rc4-macos-x64.dmg`).
3. The Mac says the file is blocked? Press **Done**, allow the file as in section M3 and come back here.
4. In the window that opens, drag the **rc4** icon onto the **Applications** folder.
5. Close that window. From now on open rc4 only from the **Applications** folder.

## M3. Allow it to open (macOS 15 and later)

The Mac blocks twice: first the downloaded `.dmg` file, then rc4 itself. So you go through these steps two times.

1. Double-click what you want to open: the `.dmg` file in **Downloads**, or **rc4** in **Applications**.
2. The Mac says it can't verify it. Press **Done**. Don't press **Move to Trash**, that deletes the file.
3. Click the apple in the top left corner → **System Settings**.
4. Choose **Privacy & Security** on the left. It is further down, after **Lock Screen**.
5. On the right, scroll to the very bottom, to the heading **Security**.
6. Find the message about the file or about rc4.app, for example **“rc4-macos-arm64.dmg” was blocked to protect your Mac**. Press **Open Anyway** next to it.
7. Confirm once more if the Mac asks, and enter the password you use to log in to the Mac.

Leave the **Allow applications from** setting above that message as it is.

No Open Anyway button? It appears only after you try to open the file and goes away after about an hour. Open the file or rc4 again and come back to the settings.

## M4. Allow it to open (macOS 13 and 14)

1. In **Applications**, click **rc4** with the right mouse button, or hold **Control** and click.
2. Choose **Open**.
3. In the warning, press **Open** again.

## M5. Allow rc4 to control the Mac

Without this permission the phone can't move the pointer or press keys.

1. In the rc4 window, press **Open Settings** next to **Accessibility**. It already says **Granted**? Go to step 4.
2. A list opens with the text **Allow the applications below to control your computer**. Turn on the switch next to **rc4**.
3. Enter your Mac password if it asks.
4. Go back to the rc4 window and press **Next**. The QR code appears.
5. When the Mac asks about devices on the local network or incoming connections, press **Allow**.

The list didn't open by itself? Go to **System Settings → Privacy & Security → Accessibility**. The menu on the left has another item that is also called **Accessibility**. That is not the one.

rc4 is already switched on but still asks? Turn the switch off and on again.

The **Screen Recording** permission is optional.

## M6. The phone doesn't connect

1. Check that the phone and the Mac are on the same Wi-Fi. Guest and office networks often stop devices from seeing each other.
2. Open **System Settings → Privacy & Security → Local Network**. If rc4 is in the list, turn it on.
3. Open **System Settings → Network → Firewall**. If it is on, press **Options** and allow incoming connections for rc4.
4. The QR code works for 2 minutes. Too late? Press **New code**.
