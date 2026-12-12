rc4 for Windows 10 and 11 (test build)

Pick the folder for the PC: rc4-windows-x64 (most PCs), rc4-windows-x86
(32-bit Windows) or rc4-windows-arm64 (Snapdragon laptops). Settings ->
System -> About -> System type tells which one.

1. Copy this folder anywhere, e.g. the Desktop.
2. Double-click check.bat. It runs every check and asks before anything
   disruptive (screen off, lock). It writes rc4-check.log; send that file back.
3. Double-click start.bat. It prints a QR code; scan it with the phone.
   The phone and the PC must be on the same Wi-Fi.

First run:
- SmartScreen may say "Windows protected your PC": More info -> Run anyway.
  The build is not signed yet.
- Windows Firewall asks about rc4.exe: allow "Private networks".
- Apps running as administrator (Task Manager, installers) cannot be
  controlled unless rc4.exe also runs as administrator; the phone then shows
  a permission error.

Data (keys, paired phones): %APPDATA%\rc4
