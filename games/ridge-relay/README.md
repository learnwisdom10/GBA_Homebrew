# Ridge Relay
A single-player and hotseat artillery game for Game Boy Advance, porting the match structure of [Amankumar321/pocket-tanks](https://github.com/Amankumar321/pocket-tanks) onto the Ridge Relay cartridge. Open RidgeRelay.gba in a GBA emulator, or copy it to a compatible GBA flash cartridge.

That web project is a Phaser remake of Pocket Tanks: one player, two players on one machine, online rooms, target practice, and the standard weapon pack. This branch brings the offline parts into the ROM.

Ported from that repo:
- Mode select: one player, two-player hotseat, and practice
- All 30 standard weapons plus Super Star, Earth Mover, Island, and Bouncy Dirt
- Weapon behaviors for spread shots, homing, skipping, burrowing, dirt, walls, splits, and instant mounds
- Ten shots a side, wind, and a short move before you fire
- Shop: each player picks four guns, then the CPU or player two picks theirs
- Sampled weapon sounds from that project: launch, blasts, homing, napalm, dirt, laser, bounce, and splits
- Blast rings and a short screen shake that follow the size of the hit

Not portable to this cartridge: online rooms, accounts, and mouse buttons. There is no link-cable play. "NO LINK PLAY" on the mode screen is that limit. The long background songs from the web build are not included; the two original pulse tracks stay.

Reference: https://classic.blitwise.com/ptanksdepot.html

Each side fires once per volley. The higher score after ten volleys wins. Impacts near the opposing tank earn points. Dirt and wall shots score nothing. A small gold chevron marks where your last shot landed. Hills change when shots hit. Wind affects trajectories.

**Gameplay**:
- Aim ghost (dotted prediction of the center shell)
- Floating score popup
- Brief screen flash on strong hits
- Particles, SRAM high score, two music tracks
- Scout / Ranger / Ace CPU accuracy

| Control | Where |
| --- | --- |
| A or Start | Leave the title for the mode screen |
| A | One player, fire, add a shop gun, rematch |
| B | Two players on the mode screen; hold B and press Left or Right to spend move steps |
| R | Practice on the mode screen; all 34 guns, no opponent |
| L / R | CPU level, previous or next gun |
| Left / Right | Aim |
| Up / Down | Power |
| Start | Back from modes, or pause |
| Select | Sound on or off |
| Right (title or modes) | Swap the music track |

“Switchback Sunset” and a second track are original eight-bar scores for two GBA pulse channels. Weapon shots are the Pocket Tanks samples, down to 8192 Hz and played on the direct-sound channel. Select still mutes both.

## Rebuild
Run `python3 build.py` from this directory with Python 3, Pillow and an LLVM shared library with ARM support (LLVM 15, 17, or 19). The build compiles the integer-only game.py to ARM7TDMI machine code, includes artwork and note data from assets.py, and writes RidgeRelay.gba.

Beta uses a 512 KiB cartridge image. Tested as a build. Physical cartridge testing remains outstanding.
