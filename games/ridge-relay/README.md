# Ridge Relay
A single-player Pocket Tanks cartridge for Game Boy Advance, using the weapons and icons from [Amankumar321/pocket-tanks](https://github.com/Amankumar321/pocket-tanks). Open RidgeRelay.gba in a GBA emulator, or copy it to a compatible GBA flash cartridge.

That web project is a Phaser remake of Pocket Tanks. This branch keeps the one-player match and target practice. Two-player, hotseat, and online play are not in this build.

Ported from that repo:
- One player against the CPU, plus target practice
- The 30 standard weapons and their 21x21 icons
- The title wordmark
- Weapon behaviors for spread shots, homing, skipping, burrowing, dirt, walls, and splits
- Ten shots a side, wind, a short move, and CPU level 1 to 8
- Shop: pick four guns from the icon grid, then the CPU takes four others

Not in this ROM: two players, link play, name entry, and the long web music. The two original pulse tracks stay. Sampled shots from the web project play on the direct-sound channel.

Reference: https://classic.blitwise.com/ptanksdepot.html

Each side fires once per volley. The higher score after ten volleys wins. Impacts near the opposing tank earn points. Dirt and wall shots score nothing. A small gold chevron marks where your last shot landed. Hills change when shots hit. Wind affects trajectories.

**Gameplay**:
- Aim ghost (dotted prediction of the center shell)
- Floating score popup
- Brief screen flash on strong hits
- Particles, SRAM high score, two music tracks
- CPU level 1 to 8

| Control | Where |
| --- | --- |
| A or Start | Start a one-player match from the title |
| B | Target practice from the title; hold B and press Left or Right to spend move steps |
| Arrows | Move the shop cursor; aim and set power in battle |
| A | Add the highlighted gun, fire, rematch |
| L / R | CPU level on the title, previous or next gun in battle |
| Start | Pause |
| Select | Sound on or off |
| Right (title) | Swap the music track |

“Switchback Sunset” and a second track are original eight-bar scores for two GBA pulse channels. Weapon shots are the Pocket Tanks samples, down to 8192 Hz and played on the direct-sound channel. Select still mutes both.

## Rebuild
Run `python3 build.py` from this directory with Python 3, Pillow and an LLVM shared library with ARM support (LLVM 15, 17, or 19). The build compiles the integer-only game.py to ARM7TDMI machine code, includes artwork and note data from assets.py, and writes RidgeRelay.gba.

Beta uses a 512 KiB cartridge image. Tested as a build. Physical cartridge testing remains outstanding.
