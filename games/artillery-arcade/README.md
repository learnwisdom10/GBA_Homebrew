# Artillery Arcade
A Pocket Tanks-style cartridge for Game Boy Advance. Open `ArtilleryArcade.gba` in an emulator, or copy it to a GBA flash cartridge.

The weapons and sampled shots come from the [Phaser remake](https://github.com/Amankumar321/pocket-tanks). The title, tanks, and all 35 weapon icons are original. There is no link-cable mode and no online play. Two people share one SP.

Reference: https://classic.blitwise.com/ptanksdepot.html

## Modes
From Play:

| Mode | What it is |
| --- | --- |
| One Player | Draft ten single-use guns. The CPU takes one each time you pick. Ten volleys, four moves a side. |
| Two Players | You draft ten. The other player gets the ten you left. Pass the SP when the screen says so. They shoot second. |
| Range | Frozen wind, one stake. Tracer first, then one shell. Hit five stakes, or miss out at eight tries. |
| Target Practice | All 35 guns, no draft, no CPU. |

Press Start to pause any match, including Range and Target Practice. From pause, Start resumes and B exits to the main menu. Select toggles the music. Weapon sounds play with either music setting.

L/R moves through unspent guns. Hold B and tap Left or Right to spend a move. A buried tank cannot aim: A digs out and that is the turn. The gun stays in the rack.

Direct hits score the weapon's peak. A near hit scores less as it gets farther from the tank. Hitting your own tank scores the same amount, negative, and the number floats up in red. A hit on the other tank floats up in white. Dirt, walls, and Tracer score nothing.

A typical aimed shot is about 40. Big Shot is 50. Sniper scores 75 on a direct hit. It fires in a straight line through wind and stops at the first obstacle. A beam or a homing round pays less because it is easier to connect. Tommy Gun is 4 a round so a burst cannot outscore the match by itself. Hail Storm pellets bounce along the terrain and shatter for up to 5 points apiece when they hit a tank. The burrow guns trade some damage for a route through soil.

## Tracer
Tracer spends the turn to draw five arcs, labeled `+10 +5 0 -5 -10`. The `0` is the angle you just fired. Add that number to the angle to land where that arc ended. `AT POWER` is the power those arcs were fired at. Change power, move the tank, or get a new wind and the arcs go dim and read `STALE MARKS`.

The aim ghost is only a hint. It follows the center shell, and it stays short while Tracer is selected so it does not solve the shot for you. It hides while a fresh set of marks is on screen.

## CPU
The CPU tests angles and power settings for the weapons left in its rack. It uses the current wind and terrain to find open Sniper lines, lobs over cover, and routes through the soil. It compares spread volleys, estimates the coverage of delayed attacks, and weighs burial or excavation against a scoring shot. Higher levels sample more trajectories and aim more precisely. A useful Tracer reading can seed the next search.

## Reading the ridge

The draft names the terrain. Rolling Ridge keeps the familiar low hills. Center Crest rewards a high arc or a tunneling round. Dry Basin opens a low central lane. Twin Bluffs put a shoulder on each approach. Both tanks start on level pads at the same elevation, equally far from the edges. After a match, A draws a new battlefield and B restores the same land, pads and opening wind with a fresh draft in competitive modes.

Wind pushes regular shells throughout flight, so long arcs drift farther. In competitive matches, wind shifts between rounds. A fresh Tracer volley holds the wind for the next round, and Range keeps the same wind throughout. The arrow shows which way the shell will drift.

During aim, the rack shows a short tactical hint beside the weapon name. The bright underline in the score strip identifies the shooter. Points float above the affected tank, with rapid hits on one tank added together. SHORT and LONG describe where a scoreless impact landed along the line from shooter to target. NEAR MISS uses the closest contact in two dimensions. OFF RIDGE means the volley made no contact. Range counts shell attempts and stake hits separately.

## Weapon field guide

The sounds below are the launch and contact cues. Each uses its original sample with a short, authored attack. Contact marks share shapes across related guns. The expanding blast follows the terrain radius of that hit.

| Gun | When to pick it | What to watch for | Launch / contact |
| --- | --- | --- | --- |
| Single Shot | Convert a known firing solution into 40 points | One ball, tight circular crater | Tap / low thump |
| Big Shot | Catch a target at the edge of your bracket | Heavy ball, wider ring | Low thump / two-part boom |
| 3 Shot | Bracket a tank with three nearby arcs | Three shells and fan-shaped contacts | Triplet / tap |
| 5 Shot | Cover a wider angle interval | Five shells with small fan marks | Roll / tick |
| Jackhammer | Hit the same patch repeatedly | Hammer head hops vertically with paired downward chevrons | Clack / double knock |
| Heatseeker | Convert a close pass into a hit | Dart bends near the tank, brackets flash at contact | Rising tone / thump |
| Tracer | Buy an angle reading for a later shell | Five pin trails end in labeled readings | Ping / tick |
| Pile Driver | Cut progressively deeper below a landing | Drill nose, descending stack of smaller blasts | Thump / roll |
| Dirt Mover | Open a lane at the far end of the shot | Drill cuts a directional wedge, slash marks at entry | Scrape / scrape |
| Crazy Ivan | Fill the space near a tank with turning rounds | Thirteen steering warheads, bright split and star-shaped hits | Wobble / roll |
| Spider | Sweep a target from above and ahead | Three waves of accelerating web strands | Double knock / triplet |
| Sniper | Use a clear line of sight for 75 points | Needle, cross mark and shove on a scoring hit | Snap / clack |
| Magic Wall | Block a low firing lane | Pillar builds upward in small block flashes | Clack / rising tone |
| Dirt Slinger | Lay dirt on both sides of contact | A V grows outward with paired fan marks | Scrape / double knock |
| Zapper | Pass close enough to arc to the target | Beam from trigger point to scored contact, lightning flash | Buzz / snap |
| Napalm | Keep scoring while fuel burns near a tank | Drops fan out and flicker upward on the slope | Thump / sizzle |
| Hail Storm | Land by a tank or in a hollow to keep pellets close | Staggered bouncing ice pellets with bright edges | Rising tone / roll |
| Ground Hog | Carry a shot through the face of a ridge | Drill enters the slope, tunnel ends in a slash and blast | Thump / grind |
| Worm | Sweep sideways under the surface | Winding silhouette, shallow cut and slashed exit | Grind / double knock |
| Homing Worm | Threaten a tank through earth | Underground course bends toward the target, bracket flash | Wobble / grind |
| Skipper | Bank over a slope or obstacle | Disc, up to four terrain skips and a V-shaped contact | Clack / ping |
| Chain React | Cover a patch with delayed hits | A succession of separate rings around the landing | Double knock / double knock |
| Pineapple | Trigger an area burst by passing close | Airburst throws twenty radial fragments with small star hits | Clack / boom |
| Firecracker | Walk hits along a horizontal strip | Paired pops move outward from the landing | Snap / double knock |
| Homing Missile | Cross above the tank to attack vertically | Dart turns downward, chevrons at contact | Rising tone / pitch drop |
| Dirtball | Bury the opponent in one placement | Clod and block flash mark the new mound | Thump / thump |
| Tommy Gun | Sweep a narrow bracket with a stream | Twelve muzzle flashes and small pin contacts | Tick / tap |
| Mountain Mover | Clear ground beside your own muzzle | Local excavation, slash at the cut face | Boom / boom |
| Scatter | Reach a target beyond the first landing | Five fragments fan upward at impact | Clack / triplet |
| Cruiser | Follow the surface after first contact | Disc rides along the ground before a V-marked blast | Grind / thump |
| Super Star | Launch seeking follow-ups from a close pass | Two bright stars split off and emit small seekers | Ping / double knock |
| Earth Mover | Excavate a large patch at range | Disc opens a broad crater, slashes mark the cut | Scrape / boom |
| Island | Cut a protective moat around your own position | A circular sequence cuts the ground around the tank | Ping / scrape |
| Bouncy Dirt | Change how later shells bounce | Droplets lay pink ricochet soil with angled marks | Wobble / clack |
| Borer | Extend the incoming shot through soil | A straight drill cut follows the entry angle | Grind / roll |

## Art
All 35 weapons use a shared 21×21 icon frame. Bouncy Dirt shows a pink ricochet off the soil. Both tanks are blitted sprites. The title is an original Artillery Arcade wordmark, not the commercial logo.

## Why it is built this way
The GBA is one 240×160 screen and a digital pad.

- Do not add a link cable. The handoff card is the multiplayer. It hides the angle until the next player presses A.
- Do not draw a full free prediction of every gun. Tracer is the instrument, and it costs a shot. That is the right trade on a pad that moves the angle one degree at a time.
- Keep the ridge one screen wide. A scrolling map would hide the wind and the arcs.
- Burial costs a turn instead of a second health bar. Ten shots is already a short match. Losing one to a mound is the whole penalty.
- Range is the manual. The box does not fit a ballistic table.
- Dirt Mover flies and cuts a wedge where it lands. It no longer erases dirt from the muzzle.

Still worth doing later, and not in this ROM: a painted portrait pass on the tanks, the deluxe weapon packs, and speaker-level tuning on an original SP. The CPU should keep using the real wind. Teaching it to "guess" badly on purpose makes level 8 feel broken rather than mean.

## Rebuild
`standard-assets.zip` supplies the palette and original PCM clips. The build draws the weapon icons, tanks, wordmark, and projectile frames and assembles the launch and impact cues.

```sh
python -m pip install Pillow
python build.py
```

The build uses LLVM 15, 17, or 19 with ARM support, or `llvmlite` if that is installed. The cartridge is 1 MiB.

The game is integer-only code compiled for ARM7TDMI. Indexed drawing, terrain and the cached flight background use EWRAM. Shots and particles use fixed pools of 24 and 12. The 11×11 contact frames fit the spare bytes in each existing weapon frame block. PCM shaping runs during the build. The cartridge plays the finished samples through its existing FIFO.

For the emulator regression, install the mGBA development headers and library, then run the following from this directory. The test drives the cartridge through all four modes and checks straight-shot collision, wind drift, and CPU weapon choices.

```sh
cc -O2 test_mgba.c -lmgba -o /tmp/ridge-test
cp ArtilleryArcade.gba /tmp/ArtilleryArcade-test.gba
/tmp/ridge-test /tmp/ArtilleryArcade-test.gba
```

Tested in mGBA 0.10.5. Physical cartridge, SP speaker and human difficulty testing remain outstanding.
