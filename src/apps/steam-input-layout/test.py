"""python3 test.py"""

import copy
import unittest

from steam_input_layout.__main__ import files

GAME = {
    "app": 1, "name": "Game", "description": "", "layout": "game.vdf", "version": "1.0", "revision": 1,
    "sets": {
        "Play": {
            "Aim": {"mouse": ["X", "Y"], "scale": [0.5, -0.5], "title": "Aim"},
            "Jump": {"pad": "A", "title": "Jump", "on": ["left-grip", "left-pad-1"]},
            "Map": {"game": "OpenMap", "title": "Map"},
        },
        "Menu": {"Move": {"pad": "LS", "title": "Move"}},
    },
    "vr": {"layer": "PlayVR", "title": "VR", "over": "Play",
           "inputs": {"left-pad-up": {"press": "Map", "hold": {"key": "F9", "title": "Recenter"}}}},
}


def changed(change):
    game = copy.deepcopy(GAME)
    change(game["sets"]["Play"], game)
    return game


class Test(unittest.TestCase):
    def test_makes_each_file(self):
        made = files(GAME)
        self.assertEqual(sorted(made), ["game.vdf", "game_actions_1.vdf", "xinput_bridge.txt"])
        for line in ("vr-layer PlayVR", "Aim game-axes X Y 0.5 -0.5", "Jump A", "Map game OpenMap", "Move LS"):
            self.assertIn(line + "\n", made["xinput_bridge.txt"])
        for text in ('"button_a"', '"button_back_left"', '"touch_menu_button_0"', "game_action Play Map, , ",
                     "key_press F9, Recenter, ", '"Long_Press"'):
            self.assertIn(text, made["game.vdf"])

    def test_refuses_mistakes(self):
        def another(name, **says):
            return lambda play, _: play.update({name: {"title": "x", **says}})
        for says, change in {
            "Hop has|on button_a": another("Hop", pad="A"),
            "isn't one of": another("Hop", pad="Z"),
            "needs one of pad, game or mouse": another("Hop"),
            "can't have no": another("Hop", pad="B", no=1),
            "needs title": lambda play, _: play.update(Hop={"pad": "B"}),
            "both a menu and 4-way": another("Hop", pad="B", on=["left-pad-up"]),
            "differs between sets": another("Move", pad="RS"),
            "can't be on others": another("Look", pad="RS", on=["left-grip"]),
            "can't have quotes": lambda _, game: game.update(name='"'),
            "Steam allows": lambda play, _: play.update({f"A{i}": {"game": "a", "title": ""} for i in range(256)}),
            "isn't one of Aim, Jump, Map": lambda _, game: game["vr"]["inputs"].update({"X": {"press": "Move"}}),
        }.items():
            with self.subTest(says), self.assertRaisesRegex(ValueError, says.split(" has|")[-1]):
                files(changed(change))


if __name__ == "__main__":
    unittest.main()
