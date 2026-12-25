# How to install rc4 on Windows 10 and 11

Windows warns about rc4 because it has no paid certificate yet. You allow it once. The short plan comes first. If a step is not clear, go to the section named next to it.

## In short

1. Download the Windows file from the rc4 site. The browser won't let you? [[W1]]
2. Right-click the file → **Properties** → tick **Unblock** → **Apply** → **OK**. Not clear? [[W2]]
3. Double-click the file and go through the setup. A blue window appeared? [[W3]] It mentions Smart App Control? [[W4]]
4. When Windows asks about the network, press **Allow**. Not clear? [[W5]]
5. Point the phone's camera at the QR code in the rc4 window, then type on the phone the four digits the computer shows. The phone doesn't connect? [[W6]]

## W1. Download the file

1. On the site press **Download for Windows**. The 64-bit version fits almost every PC.
2. The file is called `rc4-windows-x64-setup.exe` and lands in the **Downloads** folder.
3. If Edge says the file isn't commonly downloaded, point at the file in the list of downloads and press the three dots **…**
4. Press **Keep**, then **Show more**, then **Keep anyway**.

To see which processor you have, open **Settings → System → About** and look at **System type**. ARM-based means the ARM file, 32-bit means the 32-bit file.

## W2. Unblock the file

1. Open **File Explorer**, the yellow folder on the taskbar.
2. Choose **Downloads** on the left.
3. Click `rc4-windows-x64-setup.exe` with the **right** mouse button.
4. Choose **Properties**.
5. Stay on the first tab, **General**.
6. At the very bottom find the **Security** line and tick **Unblock**.
7. Press **Apply**, then **OK**.

No Security line? The file is already unblocked, go on with the setup.

## W3. The blue window «Windows protected your PC»

1. Press **More info**, the small text under the message.
2. A **Run anyway** button appears at the bottom. Press it.
3. If Windows asks whether to allow changes to the computer, press **Yes**.
4. Then keep pressing **Next** and **Install**, and **Finish** at the end.

## W4. Smart App Control blocks rc4 (Windows 11 only)

This window has no button to run the app anyway. Microsoft allows no exception for a single app, so Smart App Control has to be turned off completely. That weakens the protection against all unknown apps, so decide for yourself.

1. Open **Start**, type **Windows Security** and open that app.
2. Choose **App & browser control**.
3. Press **Smart App Control settings**.
4. Choose **Off** and confirm.
5. Start the rc4 file again.

On an up-to-date Windows 11 you can turn it back on in the same place. Older versions need Windows to be reinstalled for that. Once it is on, it may block rc4 again.

## W5. Allow the network

The phone reaches the computer over your home Wi-Fi, so rc4 doesn't work without this permission.

- **Windows 11:** press **Allow**.
- **Windows 10:** tick **Private networks** and press **Allow access**.

Pressed Cancel? Then:

1. Open **Windows Security → Firewall & network protection**.
2. Press **Allow an app through firewall**.
3. Press **Change settings**.
4. Find **rc4** and tick the box next to its name and the one in the **Private** column.
5. Press **OK**.

## W6. The phone doesn't connect

1. Check that the phone and the computer are on the same Wi-Fi. Guest and office networks often stop devices from seeing each other.
2. On the computer open **Settings → Network & internet**, choose your network and set it to **Private network** (just **Private** on Windows 10).
3. Check the permission from section W5.
4. The QR code works for 2 minutes. Too late? Press **New code**.
