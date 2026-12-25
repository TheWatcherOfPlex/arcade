"""Offline contrast checks for Arcade's desktop and controller palettes."""

import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


def rgb(value):
    return tuple(int(value[i:i + 2], 16) / 255 for i in (1, 3, 5))


def contrast(a, b):
    def luminance(channels):
        def linear(c):
            return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
        return sum(linear(c) * weight for c, weight in zip(channels, (0.2126, 0.7152, 0.0722)))
    a, b = sorted((luminance(a), luminance(b)))
    return (b + 0.05) / (a + 0.05)


class ArcadeThemeContrast(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.desktop = json.loads((ROOT / 'assets/themes/arcade.json').read_text(encoding='utf-8'))['themes']
        cls.screen = json.loads((ROOT / 'crates/ui-bigpicture/themes/arcade.irori-theme.json').read_text(encoding='utf-8'))

    def reads(self, foreground, background, floor=4.5):
        self.assertGreaterEqual(contrast(rgb(foreground), rgb(background)), floor, f'{foreground} on {background}')

    def test_text_and_primary_states_read_in_both_modes(self):
        for theme in self.desktop:
            c = theme['colors']
            with self.subTest(theme=theme['name']):
                for ink in ('foreground', 'muted.foreground', 'link'):
                    for surface in ('background', 'panel.background', 'secondary.background', 'popover.background'):
                        self.reads(c[ink], c[surface])
                for state in ('primary.background', 'primary.hover.background', 'primary.active.background'):
                    self.reads(c['primary.foreground'], c[state])
                for semantic in ('success', 'warning', 'danger', 'info'):
                    self.reads(c[semantic + '.foreground'], c[semantic + '.background'])

    def test_dark_page_text_exceeds_seven_to_one(self):
        c = next(t['colors'] for t in self.desktop if t['mode'] == 'dark')
        self.reads(c['foreground'], c['background'], 7)
        self.reads(c['muted.foreground'], c['background'], 7)

    def test_focus_is_visible_on_navigation_surfaces(self):
        for theme in self.desktop:
            c = theme['colors']
            with self.subTest(theme=theme['name']):
                for surface in ('background', 'sidebar.background', 'secondary.background', 'panel.background', 'popover.background', 'list.active.background'):
                    self.reads(c['ring'], c[surface], 3)

    def test_big_screen_gradient_stays_readable_end_to_end(self):
        c = self.screen['colors']
        background = self.screen['background']
        start, end = rgb(background['from']), rgb(background['to'])
        for step in range(21):
            point = tuple(a + (b - a) * step / 20 for a, b in zip(start, end))
            with self.subTest(step=step):
                self.assertGreaterEqual(contrast(rgb(c['foreground']), point), 7)
                self.assertGreaterEqual(contrast(rgb(c['accent']), point), 3)
        self.reads(c['foreground'], c['surface'], 7)
        self.reads(c['accent'], c['surface'], 3)


if __name__ == '__main__':
    unittest.main()
