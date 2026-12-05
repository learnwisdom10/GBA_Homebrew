"""Exercise weapon rules in the same simulation used by the GBA build."""
import importlib
import unittest

import game

class Weapons(unittest.TestCase):
    def setUp(self):
        importlib.reload(game)
        self.state = [0] * 256
        game.get = lambda i: self.state[i]
        game.setv = lambda i, v: self.state.__setitem__(i, v)
        game.sine = lambda a: round(127 * __import__('math').sin(__import__('math').radians(a)))
        game.ground = lambda x, y: 0 <= x < 240 and 120 <= y < 160
        game.floorat = lambda x: 120
        game.noise = lambda big: None
        self.blasts = []
        game.blast = lambda x, y, r, build: self.blasts.append((x, y, r, build))
        self.state[1] = 0
        self.state[5] = 45
        self.state[6] = 72
        self.state[21] = 116

    def resolve_at(self, weapon, x, y):
        self.state[7] = weapon
        self.state[11] = x << 8
        self.state[12] = y << 8
        game.resolve(1)
        return self.state[22]

    def test_building_never_scores_and_miss_is_not_rewarded(self):
        self.assertEqual(self.resolve_at(5, 210, 116), 0)
        self.assertEqual(self.blasts[-1][3], 1)
        self.assertEqual(self.resolve_at(0, 180, 116), 0)
        self.assertGreater(self.resolve_at(0, 210, 116), 0)

    def test_big_shot_trades_score_for_radius(self):
        shell = self.resolve_at(0, 210, 116)
        big = self.resolve_at(1, 210, 116)
        self.assertLess(big, shell)
        self.assertGreater(self.resolve_at(1, 229, 116), 0)
        self.assertEqual(self.resolve_at(0, 229, 116), 0)

    def test_skipper_bounces_three_times_before_impact(self):
        self.state[11] = 100 << 8
        self.state[12] = 120 << 8
        self.state[13] = 0
        for n in range(3):
            self.state[12] = 120 << 8
            self.state[14] = 256
            self.assertEqual(game.advance(0, 2), 0)
            self.assertEqual(self.state[16], n + 1)
            self.assertLess(self.state[14], 0)
        self.state[12] = 120 << 8
        self.state[14] = 256
        self.assertEqual(game.advance(0, 2), 1)

    def test_trident_has_three_independent_shots_then_changes_turn(self):
        self.state[7] = 3
        game.fire()
        velocities = [self.state[13]]
        for n in range(2):
            self.state[0] = 4
            self.state[18] = 1
            game.step(0, 0)
            self.assertEqual(self.state[0], 3)
            self.assertEqual(self.state[32], n + 1)
            velocities.append(self.state[13])
        self.assertEqual(len(set(velocities)), 3)
        self.state[0] = 4
        self.state[18] = 1
        game.step(0, 0)
        self.assertEqual(self.state[1], 1)
        self.assertEqual(self.state[0], 2)

if __name__ == '__main__':
    unittest.main()
