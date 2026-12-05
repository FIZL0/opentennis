# B896: reply on GitHub issue 4 once B895 is released

The reporter confirmed on the issue that `uniform_skins = on` in debug.txt fixes the invisible players on their
Adreno 740 (1.11.0-beta.1). B895 (uniform skins by default on every Adreno) shipped in v2.0.0.

2026-12-05: commented on issue 4 with the v2.0.0 link, asking them to delete debug.txt (or the `uniform_skins` /
`gpu_preprocess` lines) and confirm the players still show:
https://github.com/FIZL0/opentennis/issues/4#issuecomment-7432864438

Next: close issue 4 when they confirm; if players vanish again without debug.txt, B895's Adreno detection missed
their GPU (check the `debug.txt:`/adapter lines in their hst-log.txt).

## Not verified / not 1:1

- reproduced: no — no Adreno device here; the fix's check is the reporter's reply.
