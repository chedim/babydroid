# Writes tests/golden/phone.json: the frames of the Python reference renderer (graphlink-face/reference/faceparam.py) at the grids this app draws on a phone, for the poses of the console's moods.
# The Rust frames must equal them cell for cell (tests/golden.rs). A frame is two layers of rows: `g` (the head's cells; an accent cell is a space) and `a` (the accent cells; every other cell is a space).
# Run: python3 -I face/tools/gen_golden.py   (FACEDIR names the folder with faceparam.py; the default is the graphlink checkout next to this one)
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
d = os.environ.get('FACEDIR', os.path.join(here, '..', '..', '..', 'graphlink', 'graphlink-face', 'reference'))
sys.path.insert(0, d); os.environ['FACE_CHARACTERS'] = os.path.join(here, '..', 'assets', 'characters.json')
import faceparam as F
GRIDS = [(67, 33), (60, 30), (48, 24), (80, 40), (51, 25)]      # columns, rows: the width of a phone in 8 px cells with the box square (rows = columns / 2), and a few more
POSES = {'neutral': (0.55, 0, 0, 0, 0, 0.1, 0), 'happy': (0.8, 0, 0, 0.3, 0, 1.0, 0.3), 'blink': (0, 0, 0, 0, 0, 0.1, 0), 'open': (0.55, 0, 0, 0, 0, 0.1, 0.9),
         'sad': (0.5, 0, 0, 0, 1.0, -0.8, 0), 'glance': (0.9, 0.6, -0.3, 0.4, 0.2, 0.1, 0.2)}
def layers(rows):
    g = [''.join(' ' if ord(c) >= F.ACC0 else c for c in r) for r in rows]
    a = [''.join(F.RAMP[ord(c) - F.ACC0] if ord(c) >= F.ACC0 else ' ' for c in r) for r in rows]
    return g, a
F.set_character('baby'); out = {}
for w, h in GRIDS:
    fr = F.FaceR(w, h)
    for pn, p in POSES.items():
        g, a = layers(fr.render(p)); out['%dx%d:%s' % (w, h, pn)] = {'g': g, 'a': a}
json.dump({'ramp': F.RAMP, 'poses': POSES, 'frames': out}, open(os.path.join(here, '..', 'tests', 'golden', 'phone.json'), 'w'), separators=(',', ':'))
print('ok', len(out))
