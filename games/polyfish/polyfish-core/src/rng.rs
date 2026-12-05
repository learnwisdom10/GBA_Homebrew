//! Knuth subtractive generator from `polyfish-rs/src/dotnet_rng.rs`
//! (`.NET System.Random`). `internal_sample` matches that file exactly.
//! `gen_range` uses integer scaling instead of `f64` so the GBA build stays
//! float-free. Mapgen consumes only this integer stream.

const MBIG: i32 = 2_147_483_647;
const MSEED: i32 = 1_618_033_98;

#[derive(Clone)]
pub struct DotNetRng {
    inext: usize,
    inextp: usize,
    seed_array: [i32; 56],
}

impl DotNetRng {
    pub const fn new(seed: i32) -> Self {
        let mut seed_array = [0i32; 56];
        let subtraction = if seed == i32::MIN {
            i32::MAX
        } else if seed < 0 {
            -seed
        } else {
            seed
        };
        let mut mj = MSEED - subtraction;
        seed_array[55] = mj;
        let mut mk = 1i32;
        let mut i = 1;
        while i < 55 {
            let ii = (21 * i) % 55;
            seed_array[ii] = mk;
            mk = mj.wrapping_sub(mk);
            if mk < 0 {
                mk += MBIG;
            }
            mj = seed_array[ii];
            i += 1;
        }
        let mut round = 1;
        while round <= 4 {
            let mut j = 1;
            while j < 56 {
                let other = 1 + (j + 30) % 55;
                let mut val = seed_array[j].wrapping_sub(seed_array[other]);
                if val < 0 {
                    val += MBIG;
                }
                seed_array[j] = val;
                j += 1;
            }
            round += 1;
        }
        Self {
            inext: 0,
            inextp: 21,
            seed_array,
        }
    }

    pub fn internal_sample(&mut self) -> i32 {
        let mut loc_inext = self.inext + 1;
        if loc_inext >= 56 {
            loc_inext = 1;
        }
        let mut loc_inextp = self.inextp + 1;
        if loc_inextp >= 56 {
            loc_inextp = 1;
        }
        let mut ret_val = self.seed_array[loc_inext] - self.seed_array[loc_inextp];
        if ret_val == MBIG {
            ret_val -= 1;
        }
        if ret_val < 0 {
            ret_val += MBIG;
        }
        self.seed_array[loc_inext] = ret_val;
        self.inext = loc_inext;
        self.inextp = loc_inextp;
        ret_val
    }

    /// Integer analogue of `.NET Random.Next(min, max)` (exclusive max).
    pub fn gen_range(&mut self, min: i32, max: i32) -> i32 {
        let range = (max as i64) - (min as i64);
        if range <= 0 {
            return min;
        }
        let sample = self.internal_sample() as i64;
        (sample * range / MBIG as i64 + min as i64) as i32
    }

    pub fn gen_index(&mut self, len: usize) -> usize {
        if len == 0 {
            0
        } else {
            self.gen_range(0, len as i32) as usize
        }
    }

    pub fn chance(&mut self, num: i32, den: i32) -> bool {
        den > 0 && self.gen_range(0, den) < num
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_sample_matches_dotnet_sequence() {
        let mut rng = DotNetRng::new(1);
        let got = [
            rng.internal_sample(),
            rng.internal_sample(),
            rng.internal_sample(),
            rng.internal_sample(),
            rng.internal_sample(),
            rng.internal_sample(),
            rng.internal_sample(),
            rng.internal_sample(),
        ];
        assert_eq!(
            got,
            [
                534011718, 237820880, 1002897798, 1657007234, 1412011072, 929393559, 760389092,
                2026928803
            ]
        );
        let mut rng = DotNetRng::new(42);
        assert_eq!(
            [
                rng.internal_sample(),
                rng.internal_sample(),
                rng.internal_sample(),
                rng.internal_sample()
            ],
            [1434747710, 302596119, 269548474, 1122627734]
        );
    }
}
