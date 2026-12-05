# Ridge Relay
A single-player artillery game for Game Boy Advance inspired by Pocket Tanks. Open RidgeRelay.gba in a GBA emulator, or copy it to a compatible GBA flash cartridge. No network or second player is needed.

Reference: https://classic.blitwise.com/ptanksdepot.html (Pocket Tanks Weapon Depot for inspiration on weapons and mechanics).

Each side fires once per volley. The higher score after eight volleys wins. Impacts near the opposing tank earn points. A small gold chevron marks where your last shot landed. Hills change when shots hit, so the same angle and power may produce a different result next time. Wind affects trajectories.

Before battle, select your weapons from a randomized shop (inspired by Pocket Tanks Weapon Shop). AI selects its own set.

**Gameplay polish**:
- Floating score popup (+N) that rises and fades on impact
- Brief screen flash on strong/direct hits
- Improved tank visuals, projectile trails, and explosion particles

| Control | In play |
| --- | --- |
| Left / Right | Lower / raise barrel angle |
| Up / Down | Increase / decrease launch power |
| L / R | Previous / next weapon (from your selected set) |
| A | Fire, or start a rematch from the result screen |
| Start | Begin, pause, or resume |
| Select | Toggle the soundtrack while keeping shot effects |

On the title screen either shoulder button cycles Scout, Ranger, and Ace. Scout gives you the largest margin for error. Each rematch generates fresh terrain. Matches stay in memory while powered on. For a longer interruption, use an emulator save state if available.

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

“Switchback Sunset” is an original eight-bar score written for two GBA pulse channels. A separate noise channel handles shot and impact effects.

## Rebuild
Run `python3 build.py` from this directory with Python 3, Pillow and the LLVM 19 shared library with ARM support. The build compiles the integer-only game.py to ARM7TDMI machine code, includes artwork and note data from assets.py, and writes RidgeRelay.gba. The generated ROM has no Python runtime dependency.

Beta 2 uses a 512 KiB cartridge image. mGBA 0.10.5 and GBA.js both completed a cold boot, a full eight-volley match and a rematch. Physical cartridge testing remains outstanding.

To run the mGBA regression on a system with the mGBA development headers and library installed:

```sh
cc test_mgba.c -lmgba -o test_mgba
./test_mgba RidgeRelay.gba
```