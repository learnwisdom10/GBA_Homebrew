# Polyfish

1v1 Might for the Game Boy Advance. Rules, combat, scoring, fog, and the Easy / Normal / Expert heuristics follow [HenBOMB/Polyfish](https://github.com/HenBOMB/Polyfish) `polyfish-rs` (regular tribes only). Tiny (11×11) and Small (14×14) maps.

Win by capturing the rival capital. Move onto it, survive the rival turn, then use CAP. An unresolved match ends in a draw after 50 rounds. Score tracks exploration, development and combat strength.

Open [polyfish-gba.gba](polyfish-gba.gba) in mGBA. The game uses SRAM for its single save slot.

## Controls

| Button | During play |
|---|---|
| D-pad | Move the cursor along tile edges. In a command menu, Left/Right selects an action. |
| A | Inspect a tile, choose a command, or confirm a target. Blue rings mark movement and red rings mark attacks. |
| B | Cancel aiming or close the current menu. |
| L / R | Cycle through ready units. |
| Start | End the turn while browsing the board or its commands. |
| Select | Open or close the technology tree from anywhere on the board. |

In the tech tree, use Left/Right or L/R to switch branches, Up/Down to choose a technology, and A to research. Start opens the match menu for saves, the scoreboard, and new matches. B closes the tree.

In setup, Left/Right picks a field, Up/Down changes it, and L/R changes the seed. A or Start begins the match.

Select an owned resource directly to harvest or build. Fruit, game and fish each cost two stars to gather and give their city one population. Select the city to choose a level reward. Move a soldier off the city before training another. A new recruit becomes ready on its next turn. A soldier can embark through a friendly port, upgrade a raft in friendly territory and disembark as its original unit.

The GBA adaptation uses seeded integer maps, original pixel art and synthesized sound cues. The terrain layout, explorer paths, ruin payouts and AI decisions can differ from the desktop simulator. Older saves recover city assignments from nearby towns. The first save format omitted those assignments and overwrote exploration and road bits on neutral tiles.

## Build

Nightly `2026-09-01` (agb 0.25 does not build on newer nightlies) with `rust-src`:

```
cargo test -p polyfish-core
cargo build -p polyfish-gba --release --target thumbv4t-none-eabi \
  -Z build-std=core,alloc -Z build-std-features=compiler-builtins-mem
```

Then fix the GBA header (`agb-gbafix`, or the same logo/checksum `agb-gbafix` writes) into `polyfish-gba.gba`.

`polyfish-core` is `no_std`, fixed-capacity, and uses no `f32` in the ROM. Combat is integer rationals checked against the original formula. AI evaluation is sliced across frames.

The renderer keeps the board in a tile-aligned EWRAM cache with fog patterns baked into the ROM. The hardware scrolls a 32×32 BG tile map. During camera movement only newly visible strips are staged, and their tile data is copied during VBlank alongside the sprite update. Changes to territory, buildings or fog repaint the affected region of the cache.
