# Writes assets/poses.json from the console player's POSES table (graphlink-face/reference/live_player.py): word -> [eyes, brow raise, brow tilt, mouth curve, mouth open, look mode, blink rate].
# Every number in that table is a proposal of the console's player, not approved. Run: python3 -I face/tools/gen_poses.py [path of live_player.py]
import ast, json, os, sys
src = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'graphlink', 'graphlink-face', 'reference', 'live_player.py')
text = open(src).read(); a = text.index('POSES = {'); b = text.index('\n}\n', a) + 2
poses = ast.literal_eval(text[a + len('POSES = '):b])
json.dump({k: list(v) for k, v in poses.items()}, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'poses.json'), 'w'), separators=(',', ':'), sort_keys=True)
print('ok', len(poses))
