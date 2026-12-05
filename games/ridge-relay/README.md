# Ridge Relay
A single-player artillery game for Game Boy Advance. For the updated weapon preview, download and decompress `RidgeRelay-weapons-preview.gba.gz`, then open the resulting `.gba` file in a GBA emulator or copy it to a compatible GBA flash cartridge. The existing `RidgeRelay.gba` is the earlier Beta 2 build and does not contain these weapon changes. No network or second player is needed.

Each side fires once per volley. The higher score after eight volleys wins. Explosions that reach the opposing tank earn points. Terrain-building shots score no points. A small gold chevron marks where your last shot landed. Hills change when shots hit, so the same angle and power may produce a different result next time.

| Control | In play |
| --- | --- |
| Left / Right | Lower / raise barrel angle |
| Up / Down | Increase / decrease launch power |
| L / R | Previous / next weapon |
| A | Fire, or start a rematch from the result screen |
| Start | Begin, pause, or resume |
| Select | Toggle the soundtrack while keeping shot effects |

On the title screen either shoulder button cycles Scout, Ranger, and Ace. Scout gives you the largest margin for error. Each rematch generates fresh terrain. Matches stay in memory while powered on. For a longer interruption, use an emulator save state if available.

| Weapon | Effect |
| --- | --- |
| Shell | Small, predictable crater |
| Quake | Wide crater with a lower maximum score |
| Skipper | Skips up to three times before exploding |
| Trident | Fires three shells on diverging arcs, each with its own impact |
| Borer | Travels through several steps of earth before detonating |
| Earthwork | Builds a mound at the point of impact; no damage or points |

“Switchback Sunset” is an original eight-bar score written for two GBA pulse channels. A separate noise channel handles shot and impact effects.

## Rebuild
Run `python3 build.py` from this directory with Python 3, Pillow and the LLVM 19 shared library with ARM support. The build compiles the integer-only game.py to ARM7TDMI machine code, includes artwork and note data from assets.py, and writes RidgeRelay.gba. The generated ROM has no Python runtime dependency.

The cartridge image is 512 KiB. The earlier Beta 2 build completed a cold boot, a full eight-volley match and a rematch in mGBA 0.10.5 and GBA.js. The updated weapon build still needs emulator and physical cartridge testing. Run the simulation checks with `python3 -m unittest -v test_weapons.py`.

To run the mGBA regression on a system with the mGBA development headers and library installed:

```sh
cc test_mgba.c -lmgba -o test_mgba
./test_mgba RidgeRelay.gba
```
