# MG Whiteboard r21: Windows x64 installer

This is a separate distributable installer, not the portable ZIP used by the
in-app updater. It embeds precisely the verified r21 portable executable.

Build with Python 3 and NSIS 3.11 (Unicode amd64 target), from the project root:

```sh
python installer/build_setup.py --portable MG-Whiteboard-v2.01.27-r21-win-x64.zip \
  --work /tmp/mgwb-setup-work --out dist --license LICENSE \
  --nsis-notice installer/NSIS-LICENSE.txt
```

The work directory must not already contain its generated payload directory.
Set NSISDIR if using an uninstalled copy of the NSIS compiler; use
`--makensis /path/to/makensis` as appropriate. The build validates the fixed
ZIP and EXE SHA-256 hashes before creating the installer, and preserves all
portable third-party notices. The exact NSIS license notice used here is
from Debian NSIS 3.11-1; NSIS project: https://nsis.sourceforge.io/.

The result is `MG-Whiteboard-Setup-v2.01.27-r21-win-x64.exe`.
It is unsigned, like the portable executable; Windows may display a publisher
warning. It is a per-user install to
`%LOCALAPPDATA%\Programs\MG Whiteboard`, requires no administrator rights,
creates a Start menu shortcut and an optional desktop shortcut, and registers
a current-user uninstall entry. Close MG Whiteboard before installing or
uninstalling. The uninstaller removes only the packaged program files and
shortcuts/entry; directory removal is nonrecursive, leaving user-created
documents or other files intact. No telemetry, downloads, or offers are added.

The installed application remains `MG-Whiteboard.exe` for the existing
portable self-update mechanism. For future setup versions update the version
resources, version guard, exact approved payload hash, file name and builder
together. The portable release and update manifest remain independent.
