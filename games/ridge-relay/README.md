# Ridge Relay
A Pocket Tanks-style cartridge for Game Boy Advance. Open `RidgeRelay.gba` in an emulator, or copy it to a GBA flash cartridge.

The weapons and sampled shots come from the [Phaser remake](https://github.com/Amankumar321/pocket-tanks). The title, tanks, and the five extra gun icons are original. There is no link-cable mode and no online play. Two people share one SP.

Reference: https://classic.blitwise.com/ptanksdepot.html

## Modes
From Play:

| Mode | What it is |
| --- | --- |
| One Player | Draft ten single-use guns. The CPU takes one each time you pick. Ten volleys, four moves a side. |
| Two Players | You draft ten. The other player gets the ten you left. Pass the SP when the screen says so. They shoot second. |
| Range | Frozen wind, one stake. Tracer first, then one shell. Hit five stakes, or miss out at eight tries. |
| Target Practice | All 35 guns, no draft, no CPU. |

L/R moves through unspent guns. Hold B and tap Left or Right to spend a move. A buried tank cannot aim: A digs out and that is the turn. The gun stays in the rack.

Direct hits score the weapon's peak. A near hit scores less as it gets farther from the tank. Hitting your own tank scores the same amount, negative, and the number floats up in red. A hit on the other tank floats up in white. Dirt, walls, and Tracer score nothing.

A typical aimed shot is about 40. Big Shot is 50. Sniper is 75, and only on a direct hit. A beam or a homing round pays less because it is easier to connect. Tommy Gun is 4 a round so a burst cannot outscore the match by itself. Napalm and hail pay more per drop than they used to, and the burrow guns pay less than a shot you had to aim.

## Tracer
Tracer spends the turn to draw five arcs, labeled `+10 +5 0 -5 -10`. The `0` is the angle you just fired. Add that number to the angle to land where that arc ended. `AT POWER` is the power those arcs were fired at. Change power, move the tank, or get a new wind and the arcs go dim and read `STALE MARKS`.

The aim ghost is only a hint. It follows the center shell, and it stays short while Tracer is selected so it does not solve the shot for you. It hides while a fresh set of marks is on screen.

## CPU
The CPU searches a coarse angle and power grid, then nudges from its last miss. It saves the sniper for a close bracket, spends a tracer when the last miss was wide, and sometimes throws dirt to bury you. Higher levels search finer and nudge less.

## Art
Super Star, Earth Mover, Island, Bouncy Dirt, and Borer have their own 21×21 icons. Both tanks are blitted sprites. The title is an original Ridge Relay wordmark, not the commercial logo.

## Why it is built this way
The GBA is one 240×160 screen and a digital pad.

- Do not add a link cable. The handoff card is the multiplayer. It hides the angle until the next player presses A.
- Do not draw a full free prediction of every gun. Tracer is the instrument, and it costs a shot. That is the right trade on a pad that moves the angle one degree at a time.
- Keep the ridge one screen wide. A scrolling map would hide the wind and the arcs.
- Burial costs a turn instead of a second health bar. Ten shots is already a short match. Losing one to a mound is the whole penalty.
- Range is the manual. The box does not fit a ballistic table.
- Dirt Mover flies and cuts a wedge where it lands. It no longer erases dirt from the muzzle.

Still worth doing later, and not in this ROM: a painted portrait pass on the tanks, the deluxe weapon packs, and name entry on the SRAM score. The CPU should keep using the real wind. Teaching it to "guess" badly on purpose makes level 8 feel broken rather than mean.

## Rebuild
`standard-assets.zip` holds the indexed standard icons, the old wordmark, the palette, and 18 PCM clips. The build generates the new icons, tanks, wordmark, projectile frames, and launch and impact cues.

```sh
python -m pip install Pillow
python build.py
```

The build uses LLVM 15, 17, or 19 with ARM support, or `llvmlite` if that is installed. The cartridge is 1 MiB.

Tested as a build. Physical cartridge testing remains outstanding.
