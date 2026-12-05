# Ridge Relay
A single-player artillery game for Game Boy Advance inspired by Pocket Tanks. Open RidgeRelay.gba in a GBA emulator, or copy it to a compatible GBA flash cartridge. No network or second player is needed.

Reference: https://classic.blitwise.com/ptanksdepot.html

Each side fires once per volley. The higher score after eight volleys wins. Impacts near the opposing tank earn points. A small gold chevron marks where your last shot landed. Hills change when shots hit. Wind affects trajectories.

Before battle, select your weapons from a randomized shop. AI selects its own set.

**Gameplay polish & advanced effects**:
- Aim ghost (dotted prediction of your current angle/power)
- Floating score popup (+N) that rises and fades
- Brief screen flash on strong hits
- Advanced particle physics (gravity, velocity, bounce, fade) with **weapon-specific colors and counts**
- **Weapon polish**: colored projectile trails and core colors (Heatseeker bright, Napalm warm, etc.)
- SRAM high score (persists across power cycles)
- Two music tracks (Right on the main menu swaps tracks; Select turns sound on or off)
- Clear difficulty levels (Scout / Ranger / Ace) that affect AI accuracy and wind variance

On the main menu, A or Start begins a match. L and R change the CPU level (Scout, Ranger, Ace). Right swaps the music track. Select turns sound on or off. The menu also lists how aiming, power, weapons, scoring, and wind work.

The weapon shop comes next. L and R cycle the guns, and each gun shows a one-line effect. A adds the highlighted gun until four are chosen, then A starts the battle. Your loadout is listed on its own lines so the names do not run together.

| Control | In play |
| --- | --- |
| Left / Right | Lower / raise barrel angle |
| Up / Down | Increase / decrease launch power |
| L / R | Previous / next weapon (from your selected set) |
| A | Fire, or start a rematch from the result screen |
| Start | Begin, pause, or resume |
| Select | Toggle sound on or off |

| Weapon | Effect |
| --- | --- |
| Shell | Small, predictable crater |
| Quake | Wide crater and generous scoring radius |
| Skipper | Bounces once on a descending terrain impact |
| Trident | Opens three adjacent craters on impact |
| Borer | Travels through several steps of earth before detonating |
| Earthwork | Builds a mound at the point of impact |
| Heatseeker | Slightly homes toward the enemy tank |
| Napalm | Larger sustained burn crater |

“Switchback Sunset” (and a second track) are original eight-bar scores written for two GBA pulse channels. A separate noise channel handles shot and impact effects.

## Rebuild
Run `python3 build.py` from this directory with Python 3, Pillow and the LLVM 19 shared library with ARM support. The build compiles the integer-only game.py to ARM7TDMI machine code, includes artwork and note data from assets.py, and writes RidgeRelay.gba. The generated ROM has no Python runtime dependency.

Memory efficient: reuses existing state slots for particles (fixed 12-particle pool), minimal extra WRAM, simple 3-byte SRAM high score at 0x0E000000.

Beta uses a 512 KiB cartridge image. Tested in mGBA. Physical cartridge testing remains outstanding.

To run the mGBA regression on a system with the mGBA development headers and library installed:

```sh
cc test_mgba.c -lmgba -o test_mgba
./test_mgba RidgeRelay.gba
```