# Polyfish

1v1 Might for the Game Boy Advance. Rules, combat, scoring, fog, and the Easy / Normal / Expert heuristics follow [HenBOMB/Polyfish](https://github.com/HenBOMB/Polyfish) `polyfish-rs` (regular tribes only). Tiny (11×11) and Small (14×14) maps.

The board is an isometric diamond floating in a starfield, in the style of the Polyfish simulator. Your land is desert gold, the opponent's is ice, fog is empty space, forests are pines, and mountains are peaks. Blue ellipses are move tiles. Red ellipses are strikes. The number on a unit is its health.

Open [polyfish-gba.gba](polyfish-gba.gba) in an emulator (mGBA, VBA). SRAM saves need a `.sav` beside the ROM.

## Controls

| Button | Action |
|---|---|
| D-Pad | Move the cursor along tile edges. Up is up-right on the diamond, Right is down-right. While a unit or city menu is open and you are not aiming, Left/Right cycles the action chips instead |
| A | Select your unit or city. A on the blue MOVE / HIT / MIND chip starts aiming. A on a blue ring moves, A on a red ring strikes. Other chips act immediately |
| B | Leave an aim, or drop the selection |
| L / R | Cycle units that can still act. On the title screen, change the seed |
| Start | End your turn. Same as the blue END chip |
| Select | Menu: tech and score, save, load, new match |

Only legal actions are listed. Cities that just leveled offer workshop, grow, walls, or a giant. The top bar is tribe, stars, income, score, and turn.

Setup: Left/Right picks the field, Up/Down changes it, A or Start begins. You are seat 0. The AI plays one action at a time.

## Build

Nightly `2026-09-01` (agb 0.25 does not build on newer nightlies) with `rust-src`:

```
cargo test -p polyfish-core
cargo build -p polyfish-gba --release --target thumbv4t-none-eabi \
  -Z build-std=core,alloc -Z build-std-features=compiler-builtins-mem
```

Then fix the GBA header (`agb-gbafix`, or the same logo/checksum `agb-gbafix` writes) into `polyfish-gba.gba`.

`polyfish-core` is `no_std`, fixed-capacity, and uses no `f32` in the ROM. Combat is integer rationals checked against the original formula. AI evaluation is sliced across frames.
