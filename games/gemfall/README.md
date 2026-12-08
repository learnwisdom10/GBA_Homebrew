# Gemfall

An original match-3 for the Game Boy Advance. It is not Bejeweled. The rules are written from public descriptions of classic match-3 play (lines of three, cascades, line-of-four and line-of-five specials, L and T specials, timed and relaxed modes, and short trials). No PopCap code, name, or art is included.

Open `Gemfall.gba` in a GBA emulator. SRAM keeps the best Classic, Blitz, Frenzy, and Zen scores and their three-letter initials, cleared quests, eight achievements, and settings. Existing saves retain their records. Achievements that can be determined from an older save are credited automatically.

## Play

8 by 8 board, seven gem colors. Swap two adjacent gems. Only a swap that makes a line of three or more is kept.

- Four in a line creates a flame. A flame clears a 3 by 3.
- Five or more creates a nova. A nova clears one color.
- An L or a T creates a star. A star clears its row and column.
- Swap two specials to combine them: two flames make a wider blast, two stars a wider cross, two novas clear the board. A nova paired with a flame or a star hits every gem of that flame or star's color.
- Ice on a matched line cracks instead of breaking. Explosions smash ice. Rocks block swaps. Gold rocks crack into gold.
- Cascades raise the chain. If the board has no move it shuffles, then plants one if it still must.

## Modes

| Mode | What you do |
| --- | --- |
| Classic | Six rotating level goals with move or time limits. Clear the goal to advance and carry your score forward. |
| Blitz | 60 seconds. The multiplier climbs on cascades and falls if you idle. |
| Frenzy | 90 seconds. Cascades raise a wild multiplier, shake the board, and detonate extra gems. Big chains add a second. |
| Zen | No clock and no move limit. |
| Quests | Eight original trials plus Frost Core, Relic Run, and Frozen Ore. Clear three original quests to unlock Combo Lab. |

### Classic levels

| Level | Goal |
| --- | --- |
| Opening | Reach the point target. |
| Color Rush | Clear gems of the displayed color. |
| Ice Cavern | Clear every layer of ice. |
| Forge | Create new Flames, Stars, or Novas. |
| Gold Seam | Crack ore and clear the gold it releases. Yellow gems drop more often here. |
| Cascade Dash | Make separate chains of two or more before time runs out. |

The cycle repeats with tighter limits, changing colors and layouts, and higher targets. Only valid swaps spend moves. The full cascade from your last swap can still clear the level. If you run out of moves or time, press A on the results screen to retry the same opening board with the score you had when you reached it. Press B to return to the menu.

## Controls

| Button | Action |
| --- | --- |
| D-pad | Move the cursor. With a gem selected, the direction swaps it that way. Hold to repeat cursor movement. |
| A | Select the gem under the cursor, or put it back. Confirm menus. |
| B | Put a gem back. Leave a menu. |
| L or R | Highlight a valid swap. Automatic hints appear after five idle seconds and can be disabled in Settings. R opens Settings from pause. |
| Start | Pause at any point during play. A resumes. B returns to the title or the quest list. |
| Select | Toggle music. Use Settings to toggle effects separately. |

## Records and achievements

Press R on the title screen to see the achievements and their requirements. For a new high score, enter initials from the results screen or when leaving the run. Up and Down change the letter, and Left and Right move between slots. A saves initials and B skips. The high score is saved either way.

## Quest medals and new boards

- Clearing a quest earns bronze. Each quest has silver and gold targets based on remaining moves, time, or a combo. The quest picker and results screen show the next target. Existing quest clears count as bronze.
- **Frost Core** needs three hits from adjacent matches or blasts. It frosts a neighboring tile after three moves without a hit. Break the core and clear the ice.
- **Relic Run** has a fixed exit marked at the bottom of the relic's column. Clear rocks and gems underneath the relic so it can fall to the exit.
- **Frozen Ore** asks you to clear the ice and match two freed pieces of gold.
- **Combo Lab** gives you two moves to combine a Flame and a Star. A chain of two or more earns gold.

## Rebuild

Needs Python 3, Pillow, and either LLVM 15 (`libLLVM-15.so.1`) or llvmlite with ARM support.

```sh
python3 test_logic.py
python3 build.py
```

`build.py` compiles `game.py` with LLVM to ARM7TDMI, packs the header, and appends the art from `assets.py`. The code has to stay under 64 KiB. The cartridge is padded to 512 KiB.
