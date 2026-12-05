//! Combat from `polyfish-rs/src/actions/units.rs` `calculate_combat`.
//!
//! ```text
//! attackForce  = attack * (hp / maxHp)
//! defenseForce = defense * (hp / maxHp) * defenseBonus
//! attackResult = round(attackForce / total * attack * 4.5 + 1e-6)
//! defenseResult = round(...) if the defender survives, else 0
//! ```
//!
//! Evaluated with exact rational arithmetic (stats are tenths, bonuses are
//! hundredths) so the result matches the original `f32` rounding without
//! emitting soft-float on the GBA.

/// Returns `(damage_to_defender, retaliation_to_attacker)`.
pub fn combat_damage(
    attack_tenths: i32,
    atk_hp: i32,
    atk_max: i32,
    defense_tenths: i32,
    def_hp: i32,
    def_max: i32,
    bonus_hundredths: i32,
) -> (i32, i32) {
    if atk_max <= 0 || def_max <= 0 || atk_hp <= 0 || def_hp <= 0 {
        return (0, 0);
    }
    let af_num = attack_tenths as i128 * atk_hp as i128;
    let af_den = atk_max as i128 * 10;
    let df_num = defense_tenths as i128 * def_hp as i128 * bonus_hundredths as i128;
    let df_den = def_max as i128 * 10 * 100;
    let t_num = af_num * df_den + df_num * af_den;
    if t_num <= 0 {
        return (0, 0);
    }
    let t_den = af_den * df_den;
    let attack = div_round(af_num * t_den * attack_tenths as i128 * 45, af_den * t_num * 100);
    let defense = if (def_hp as i128) > attack {
        div_round(
            df_num * t_den * defense_tenths as i128 * 45,
            df_den * t_num * 100,
        )
    } else {
        0
    };
    (attack as i32, defense as i32)
}

fn div_round(num: i128, den: i128) -> i128 {
    if den <= 0 {
        return 0;
    }
    let q = num / den;
    let r = num % den;
    // `(raw + 0.000001).round()` half-away-from-zero, with the source epsilon.
    let bias = den / 500_000;
    if r * 2 + bias >= den { q + 1 } else { q }
}

/// Defense multiplier in hundredths. Mirrors `functions.rs::get_defense_bonus`
/// for the regular-tribe cases (city fortify, forest archery, mountain climbing,
/// water aquatism). Poison is not simulated.
pub fn defense_bonus_hundredths(
    terrain: crate::data::Terrain,
    on_city: bool,
    walls: bool,
    fortify: bool,
    friendly_city: bool,
    archery: bool,
    climbing: bool,
    aquatism: bool,
) -> i32 {
    use crate::data::Terrain::*;
    match terrain {
        Water | Ocean => {
            if aquatism {
                150
            } else {
                100
            }
        }
        Forest => {
            if archery {
                150
            } else {
                100
            }
        }
        Mountain => {
            if climbing {
                150
            } else {
                100
            }
        }
        _ => {
            if on_city && fortify && friendly_city {
                if walls { 400 } else { 150 }
            } else {
                100
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(
        atk: f32,
        ah: f32,
        am: f32,
        defn: f32,
        dh: f32,
        dm: f32,
        bonus: f32,
    ) -> (i32, i32) {
        let attack_force = atk * (ah / am);
        let defense_force = defn * (dh / dm) * bonus;
        let total = attack_force + defense_force;
        let attack_raw = if total > 0.0 {
            (attack_force / total) * atk * 4.5
        } else {
            0.0
        };
        let attack = (attack_raw + 0.000001).round();
        let defense_raw = if dh - attack > 0.0 {
            if total > 0.0 {
                (defense_force / total) * defn * 4.5
            } else {
                0.0
            }
        } else {
            0.0
        };
        (attack as i32, (defense_raw + 0.000001).round() as i32)
    }

    #[test]
    fn combat_matches_polyfish_f32_formula() {
        let published = [
            (20, 10, 10, 20, 10, 10, 100, 5, 5),
            (20, 10, 10, 20, 10, 10, 150, 4, 5),
            (20, 10, 10, 30, 15, 15, 400, 1, 12),
            (35, 10, 10, 10, 10, 10, 100, 12, 0),
            (40, 10, 10, 20, 5, 10, 100, 14, 0),
            (50, 40, 40, 20, 10, 10, 150, 14, 0),
            (20, 5, 10, 20, 10, 10, 100, 3, 6),
            (0, 10, 10, 20, 10, 10, 100, 0, 9),
            (30, 10, 10, 0, 10, 10, 100, 14, 0),
            (20, 10, 10, 10, 1, 10, 100, 9, 0),
            (10, 15, 15, 20, 10, 10, 150, 1, 7),
        ];
        for (at, ah, am, dt, dh, dm, b, ea, ed) in published {
            let got = combat_damage(at, ah, am, dt, dh, dm, b);
            assert_eq!(got, (ea, ed), "published case {at}/{dt}");
            let rf = reference(
                at as f32 / 10.0,
                ah as f32,
                am as f32,
                dt as f32 / 10.0,
                dh as f32,
                dm as f32,
                b as f32 / 100.0,
            );
            assert_eq!(got, rf);
        }

        let units = [
            (20, 10),
            (35, 10),
            (10, 15),
            (40, 10),
            (30, 15),
            (50, 40),
            (0, 10),
            (30, 10),
            (20, 5),
            (15, 10),
        ];
        let bonuses = [100, 150, 400, 75, 50, 200];
        for &(at, ahp) in &units {
            for &(dt, dhp) in &units {
                for ah in [ahp, ahp * 3 / 4, ahp / 2, 1] {
                    if ah <= 0 {
                        continue;
                    }
                    for dh in [dhp, dhp / 2, 1] {
                        if dh <= 0 {
                            continue;
                        }
                        for &b in &bonuses {
                            let got = combat_damage(at, ah, ahp, dt, dh, dhp, b);
                            let rf = reference(
                                at as f32 / 10.0,
                                ah as f32,
                                ahp as f32,
                                dt as f32 / 10.0,
                                dh as f32,
                                dhp as f32,
                                b as f32 / 100.0,
                            );
                            assert_eq!(got, rf, "atk {at}/{ah} def {dt}/{dh} b {b}");
                        }
                    }
                }
            }
        }
    }
}
