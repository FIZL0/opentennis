# F118 New logos and app icons

The user's new art (three generated PNGs) replaces the old SVG logo and icon.

- `crates/hst/icon/logo.png`: the OPEN TENNIS wordmark, trimmed, AI watermark corner cleared, faint alpha speckle levelled off.
  Used by the splash and start page (`crates/hst/assets/logo.png`, 640 wide; splash `LOGO` size now 640×464), the
  website band (`web/logo.webp`, 760 wide, 60 KB) and Steam (`tools/steam/logo.png`).
- `crates/hst/icon/icon.png`: the photo-style ball icon, cut inside its rounded frame so it is full-bleed (iOS/Android mask it).
  Feeds web icons 180/192/512, `crates/hst/icon/` (window icon, .exe .ico, Linux png), Steam, iOS (`web/icon-180.png`),
  macOS (now a rounded tile on Apple's 824/1024 grid), Android foreground and legacy icons.
- `crates/hst/icon/logo-square.png`: the logo 800 wide on plain dark #101410, 1024 square, for Discord and other
  server icons (user picked "plain dark" on concept K27, https://claude.ai/artifact/4DXNCXaLX9cYpPwiuZJci9).
- `crates/hst/icon/icon-mono.png`: the flat one-colour icon as white on clear, Android 13+ themed (monochrome) layer.

## Not verified / not 1:1

- iOS dark and tinted icons: need an asset catalog (Assets.car) compiled by Xcode's actool, which doesn't run on
  Linux; the IPA still ships the one icon.
- Not checked on a device: Android themed icon, iOS home screen, macOS Dock. Looked at only as thumbnails.
