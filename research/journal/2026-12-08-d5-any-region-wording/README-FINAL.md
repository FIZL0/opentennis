# D5: any-region disc wording on the website and PortMaster

The site's import box and FAQ, the PortMaster README/port.json/gameinfo.xml and both Linux launchers still said only
the US disc (SCUS-97610) works; any region v1.00 plays since M163 (README.md is the reference wording).

- web/index.html: "Needs:" line lists all three discs; FAQ says any of the three plays and they can be mixed.
- PortMaster + plain Linux launchers: messages and comments name all three; the PS2 roms-folder glob was
  `*Hot*Shots*Tennis*`, which skips EU/JP-named images, now `*Tennis*` (the port folder already took any .iso).

## Not verified / not 1:1

- The roms-folder glob change was checked with `bash -n` only, not on a device.
