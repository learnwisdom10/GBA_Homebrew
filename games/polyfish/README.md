# Polyfish

1v1 Might for the Game Boy Advance. Rules, combat, scoring, fog, and the Easy / Normal / Expert heuristics follow [HenBOMB/Polyfish](https://github.com/HenBOMB/Polyfish) `polyfish-rs` (regular tribes only). Tiny (11×11) and Small (14×14) maps.

Open [polyfish-gba.gba](polyfish-gba.gba) in an emulator (mGBA, VBA). SRAM saves need a `.sav` beside the ROM.

## Controls

| Button | Action |
|---|---|
| D-Pad | Move the cursor or menu highlight |
| A | Confirm. On your unit: actions. On your city: train / research / level-up |
| B | Cancel. Clears a move or attack aim |
| L / R | Cycle your idle units. On the title screen, change the seed |
| Start | Pause: End Turn, Save SRAM, Load SRAM, Quit |
| Select | Tech tree and scores |

Setup: Up/Down changes the highlighted field, Left/Right moves between fields, A or Start begins the match. You are seat 0. The AI thinks one action at a time; the HUD shows `AI THINKING`.

## Build

Nightly `2026-09-01` (agb 0.25 does not build on newer nightlies) with `rust-src`:

```
cargo test -p polyfish-core
cargo build -p polyfish-gba --release --target thumbv4t-none-eabi \
  -Z build-std=core,alloc -Z build-std-features=compiler-builtins-mem
```

Then fix the GBA header (`agb-gbafix`, or the same logo/checksum `agb-gbafix` writes) into `polyfish-gba.gba`.

`polyfish-core` is `no_std`, fixed-capacity, and uses no `f32` in the ROM. Combat is integer rationals checked against the original formula. AI evaluation is sliced across frames.
