//! Short PSG phrases. Channel 2 carries pitched notes and channel 4 adds percussion.
//! Length/envelope hardware handles the tail without a sample buffer or audio IRQ.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Select,
    Step,
    Strike,
    Fall,
    Grow,
    Claim,
    Buy,
    Deny,
    Turn,
    Win,
    Loss,
    Draw,
}

pub struct Voice {
    phrase: &'static [(u16, u8)],
    next: usize,
    wait: u8,
}

fn reg(offset: usize, value: u16) {
    // Only sound registers owned by this module are written.
    unsafe { ((0x04000000 + offset) as *mut u16).write_volatile(value) }
}

impl Voice {
    pub fn new() -> Self {
        reg(0x84, 0x80);
        reg(0x80, 0xaa55);
        reg(0x82, 2);
        Self {
            phrase: &[],
            next: 0,
            wait: 0,
        }
    }

    pub fn play(&mut self, cue: Cue) {
        use Cue::*;
        self.phrase = match cue {
            Select => &[(1714, 2)],
            Step => &[(1411, 2), (1516, 2)],
            Strike => &[(1373, 4), (1000, 3)],
            Fall => &[(1500, 3), (1289, 4), (1000, 6)],
            Grow => &[(1714, 4), (1783, 4), (1825, 4), (1881, 7)],
            Claim => &[(1547, 4), (1714, 4), (1797, 7)],
            Buy => &[(1650, 3), (1797, 4)],
            Deny => &[(1200, 3), (1130, 4)],
            Turn => &[(1547, 4), (1714, 6)],
            Win => &[(1547, 5), (1649, 5), (1714, 5), (1797, 9), (1881, 12)],
            Loss => &[(1714, 6), (1627, 6), (1547, 6), (1373, 12)],
            Draw => &[(1649, 6), (1547, 8)],
        };
        if matches!(cue, Strike | Fall | Step) {
            reg(0x78, if cue == Step { 0x413b } else { 0x8234 });
            reg(0x7c, if cue == Step { 0xc033 } else { 0xc045 });
        }
        self.wait = 0;
        self.next = 0;
        self.tick();
    }

    pub fn tick(&mut self) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        if let Some(&(frequency, duration)) = self.phrase.get(self.next) {
            reg(0x68, 0x7180 | (64u16.saturating_sub(duration as u16 * 3)));
            reg(0x6c, 0xc000 | frequency);
            self.wait = duration;
            self.next += 1;
        }
    }
}
