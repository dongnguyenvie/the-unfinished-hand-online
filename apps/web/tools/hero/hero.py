# The modelled hero (docs/decisions.md "The heroes are modelled"), about 2.9 heads tall: `pnpm bake:hero` runs it as
#   blender -b --factory-startup -P hero.py -- <out.bin>
# The parts and which look wears them: packages/renderer-three/src/pencil/hero/looks.ts.
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

path = sys.argv[sys.argv.index('--') + 1]
bpy.ops.wm.read_factory_settings(use_empty=True)
pi = math.pi

J = dict(hips=(0, .53, 0), chest=(0, .765, 0), neck=(0, .925, -.005), head=(0, 1.19, .005), shR=(.15, .868, -.005), elR=(.222, .727, -.015),
         haR=(.262, .585, .03), hjR=(.076, .50, 0), knR=(.084, .295, .012), anR=(.093, .09, -.005))
skull = (.256, .243, .243)
eye = (.094, -.052, .041, .057)
J = {k: v3(*x) for k, x in J.items()}
hips, chest, neck, head = J['hips'], J['chest'], J['neck'], J['head']
sh, el, ha, hj, kn, an = (J[k] for k in ('shR', 'elR', 'haR', 'hjR', 'knR', 'anR'))
SK = v3(*skull)
J['cape'] = v3(0, neck[1] - .035, -.095)
J['cape2'] = J['cape'] + v3(0, -.34, -.05)
J['tail'] = v3(.045, neck[1] - .03, -.115)
J['tail2'] = J['tail'] + v3(.02, -.17, -.035)
J['pony'] = head + SK * v3(0, .42, -1.05)
J['pony2'] = J['pony'] + v3(0, -.17, -.07)

d1, d2 = unit(el - sh), unit(ha - el)
wrist = ha - d2 * (.048)
swap = lambda b: b[:-1] + {'L': 'R', 'R': 'L'}[b[-1]] if b[-1] in 'LR' else b


def both(s):
    return [s, s.mirror(swap)]


def toseg(p, a, b):
    d = b - a
    t = np.clip((p - a) @ d / (d @ d), 0, 1)
    return np.linalg.norm(p - a - t[:, None] * d, axis=1)


# ---- weights ----

def arm_split(p, hand=0.0):
    f = ss(-.045, .045, (p - el) @ unit(d1 + d2))
    h = hand * ss(-.03, .01, (p - wrist) @ d2)
    return [('uaR', 1 - f), ('faR', f * (1 - h)), ('haR', f * h)]


def arm_w(hand=0.0):
    def w(p):
        u = ss(-.055, .04, (p - sh) @ unit(v3(1, -.45, 0)))
        return [('chest', 1 - u)] + [(b, u * a) for b, a in arm_split(p, hand)]
    return w


def leg_split(p, follow):
    """A skirt's share of each leg."""
    r = ss(-.1, .1, p[:, 0])
    knee = ss(kn[1] + .12, kn[1] - .08, p[:, 1])
    out = []
    for side, s in (('R', r), ('L', 1 - r)):
        out += [('th' + side, follow * s * (1 - knee)), ('sh' + side, follow * s * knee)]
    return out


def trunk_w(hem, most, arms=True):
    """Chest over hips over a skirt that follows the legs by up to `most` at `hem`; sleeves by how near the arms are."""
    def w(p):
        y = p[:, 1]
        c = ss(hips[1] + .03, chest[1] + .01, y)
        follow = most * ss(hips[1] + .0, hem, y)
        out = [('chest', c), ('hips', (1 - c) * (1 - follow))] + [(b, (1 - c) * a) for b, a in leg_split(p, follow)]
        if arms:
            for q, name in ((p, lambda b: b), (p * v3(-1, 1, 1), swap)):
                r = np.minimum(toseg(q, sh, el), toseg(q, el, ha))
                a = ss(-.05, .045, (q - sh) @ unit(v3(1, -.45, 0))) * (1 - ss(.065, .105, r - .04 * ss(chest[1], wrist[1], q[:, 1])))
                a = np.where(q[:, 0] > 0, a, 0)
                out = [(b, k * (1 - a)) for b, k in out] + [(name(b), a * k) for b, k in arm_split(q)]
        return out
    return w


def leg_w(p):
    h = ss(.06, -.03, p[:, 1] - hj[1])
    k = ss(.055, -.055, p[:, 1] - kn[1])
    f = ss(.045, -.03, p[:, 1] - an[1])
    return [('hips', 1 - h), ('thR', h * (1 - k)), ('shR', h * k * (1 - f)), ('ftR', h * k * f)]


def neck_w(p):
    k = ss(neck[1] - .03, neck[1] + .05, p[:, 1])
    return [('chest', 1 - k), ('head', k)]


def chain(a, b, ja, jb, up=None):
    """Two bones one below the other."""
    def w(p):
        k = ss(.09, -.09, p[:, 1] - jb[1])
        out = [(a, 1 - k), (b, k)]
        if up:
            u = ss(ja[1] - .05, ja[1] + .02, p[:, 1])
            out = [(up, u)] + [(n, x * (1 - u)) for n, x in out]
        return out
    return w


# ---- profiles: the trunk's half width and depth by height ----
TORSO = [(0, .948, -.006, .060, .056, .056), (0, .925, -.006, .088, .066, .066), (0, .893, -.006, .139, .086, .084), (0, .845, -.004, .156, .105, .098), (0, .78, -.002, .150, .112, .099),
         (0, .70, 0, .133, .105, .095), (0, .635, 0, .122, .099, .092)]
SKIRT = [(0, .60, 0, .124, .102, .095), (0, .555, 0, .138, .114, .108), (0, .50, 0, .158, .131, .128), (0, .44, 0, .178, .149, .148), (0, .385, 0, .194, .163, .165)]


def at_y(table, y):
    t = sorted(table, key=lambda r: r[1])
    return [np.interp(y, [r[1] for r in t], [r[k] for r in t]) for k in (3, 4, 5)]


def hollow(rows, thick=.014, depth=.09):
    """A skirt's rows with its inside: back up from the hem."""
    last = rows[-1]
    inner = [(last[0], last[1] + .006, last[2], *(max(x - thick, .01) for x in last[3:]))]
    up = last[1] + depth
    w = at_y(rows, up)
    return rows + inner + [(0, up, 0, *(max(x - thick * 1.6, .01) for x in w))]


def folds(n, amp, top, hem, phase=0.0):
    """Folds that grow from `top` down to the hem; by height, so a trim on them lies on the same folds."""
    return lambda a, k, y: 1 + amp * ss(top, hem, y) * (np.cos(n * a + phase) + .35 * np.cos((n * 2 - 1) * a + 1.3))


def edging(table, y0, y1, out, mat, seg, n, **o):
    """A trim along a hem: a band a little outside the cloth, its edges turned in."""
    rows = [(y1, -.004)] + [(y, out) for y in np.linspace(y1, y0, n)] + [(y0, -.004)]
    t = sorted(table, key=lambda r: r[1])
    rows = [(0, y, np.interp(y, [r[1] for r in t], [r[2] for r in t]), *(x + e for x in at_y(table, y))) for y, e in rows]
    s = stack(rows, seg, len(rows), mat, caps=(False, False), **o)
    return s


def band(table, y0, y1, out, mat, seg=40, n=5, **o):
    """A belt round the trunk: it bulges a little."""
    rows = []
    for k in np.linspace(0, 1, n):
        y = y0 + (y1 - y0) * k
        w = at_y(table, y)
        e = out * (.45 + .55 * math.sin(pi * (.12 + .76 * k)))
        rows.append((0, y, 0, *(x + e for x in w)))
    return stack(rows, seg, n, mat, caps=(False, False), **o)


# ---- the head ----

def face(d):
    """The skull: full cheeks, a small chin, a flat nape."""
    x, y, z = d[:, 0], d[:, 1], d[:, 2]
    jaw = ss(-.15, -1, y)
    k = 1 - (.30) * jaw ** 1.3 + (.05) * np.exp(-((y + .34) / .26) ** 2)
    zz = np.where(z > 0, z * (1 - .03 * jaw) + .05 * jaw, z * (1 - .30 * jaw))
    # Between the eyes and the mouth the face is a little flat; the nose a small rise.
    nose = .055 * np.exp(-(x / .09) ** 2 - ((y + .40) / .10) ** 2) * (z > 0)
    chin = .035 * np.exp(-(x / .25) ** 2 - ((y + .82) / .16) ** 2) * (z > 0)
    return np.stack([x * k, y * (1 - .02 * jaw), zz + nose + chin], 1) * SK


def on_head(az, y, r=1.0):
    """A place on the skull: azimuth in degrees (0 ahead, 90 the +x side), height -1 to 1, r times out."""
    a = math.radians(az)
    c = math.sqrt(max(1 - min(abs(y), 1) ** 2, 0))
    d = v3(math.sin(a) * c, y, math.cos(a) * c)
    return head + d * SK * r


def lock(points, width, depth, mat='hair', seg=8, n=9, tip=.12, bone=None, weights=None, root=.30, lift=None, **o):
    """A strand of hair through places on the head (az, y, r): flat against it, full in the middle, pointed."""
    c = curve([(*on_head(*q), 0) for q in points], n)[:, :3]
    k = np.linspace(0, 1, n)
    prof = np.minimum(root + (1 - root) * ss(0, .30, k), 1) * (tip + (1 - tip) * (1 - np.clip((k - .35) / .65, 0, 1) ** 1.8))
    rows = np.column_stack([c, prof * width, prof * depth])
    up = lambda p: unit((p - (head + v3(0, -.02, 0))) * v3(1, 1, 1))
    return tube(rows, seg, n, mat, up=up, dome=(.5, .9), weights=weights or rigid(bone or 'head'), line=lambda p: .85, **o)


def sphere_shell(m, mat, seg, rings, lowc=0, tris=None, centre=None, **o):
    """A closed ball round the head whose radius a direction gives."""
    def warp(d):
        # m: how far out, and how much of the place is outside at all; the rest lies under the skin.
        out, k = m(d)
        return face(d) * .93 * (1 - k)[:, None] + d * SK * out[:, None] * k[:, None]
    s = ball(head if centre is None else centre, 1, mat, seg, rings, warp=warp, **o)
    s.tris = tris
    s.fine = (s.v.copy(), s.f.copy())
    return s


def az_of(d):
    return np.degrees(np.arctan2(d[:, 0], d[:, 2]))


# Both stand about as tall as the old figure (1.53 to the crown).
model = Model(J, dict(skull=list(skull), eye=list(eye)), 1.055)

skin_head = ball(head, 1, 'skin', 40, 30, warp=face, weights=rigid('head'))
skin_head.tris = 1150
skin_head.fine = (skin_head.v.copy(), skin_head.f.copy())
ear = ball((0, 0, 0), (.017, .042, .030), 'skin', 10, 7, weights=rigid('head'), line=.6)
tilt = math.radians(18)
ear.v = np.stack([ear.v[:, 0], ear.v[:, 1] * math.cos(tilt) + ear.v[:, 2] * math.sin(tilt), ear.v[:, 2] * math.cos(tilt) - ear.v[:, 1] * math.sin(tilt)], 1) + head + SK * v3(1.0, -.2, -.06)
nw = .052
throat = tube([(0, neck[1] - .06, -.008, nw * 1.25, nw * 1.2), (0, neck[1], -.006, nw, nw), (0, head[1] - skull[1] * .7, .0, nw * .98, nw * .98)], 16, 6, 'skin', dome=(0, 0), weights=neck_w)
model.add('head', skin_head, *both(ear), throat)

# ---- hair ----

def capped(line_at, out, soft=.10):
    def m(d):
        az = np.abs(az_of(d))
        edge = np.interp(az, *line_at)
        k = ss(edge - soft, edge + soft, d[:, 1])
        return out(d), k
    return m


cap_line = ([0, 40, 75, 100, 130, 180], [.50, .42, .12, -.1, -.46, -.58])
vol = 1.10
hair_cap = sphere_shell(capped(cap_line, lambda d: vol + .03 * ss(.2, 1, d[:, 1]) + .03 * ss(.2, -1, d[:, 2])), 'hair', 44, 30, tris=760, weights=rigid('head'),
                        stroke=lambda p, n: (np.arctan2(p[:, 0] - head[0], np.abs(p[:, 2] - head[2] + .02) + .0) * .24, p[:, 1]))
W, D = (.058, .020)
v = vol
short_front = [
    # The fringe: a parting on the +x side, swept across, the tips over the brows.
    lock([(24, .93, v), (2, .70, v + .05), (-22, .34, v + .07), (-38, .10, v + .03)], W * 1.12, D * 1.15),
    lock([(26, .92, v), (12, .66, v + .06), (-4, .32, v + .07), (-14, .13, v + .04)], W * 1.0, D * 1.1),
    lock([(28, .9, v), (22, .62, v + .05), (14, .33, v + .06), (9, .17, v + .03)], W * .86, D),
    lock([(28, .92, v), (40, .68, v + .05), (46, .36, v + .06), (38, .10, v + .03)], W * .95, D * 1.1),
    lock([(16, .95, v), (-22, .78, v + .05), (-48, .42, v + .06), (-58, .05, v + .02)], W * 1.1, D * 1.1),
    # Beside the face.
    lock([(50, .80, v - .03), (66, .42, v + .05), (72, -.05, v + .04), (64, -.42, v - .01)], W * .86, D),
    lock([(-52, .80, v - .03), (-68, .42, v + .05), (-73, -.06, v + .04), (-64, -.46, v - .01)], W * .86, D),
]
ears = [
    lock([(70, .74, v - .03), (90, .30, v + .05), (94, -.12, v + .05), (88, -.40, v + .03)], W * .9, D),
    lock([(-72, .74, v - .03), (-92, .30, v + .05), (-96, -.12, v + .05), (-88, -.42, v + .03)], W * .9, D),
]
short_back = [hair_cap, *ears]
for i, (az, y, w) in enumerate([(100, -.35, 1.0), (124, -.58, 1.05), (150, -.74, 1.1), (178, -.80, 1.1), (206, -.74, 1.1), (234, -.58, 1.05), (258, -.36, 1.0)]):
    out = .10 + .04 * (i % 2)
    short_back.append(lock([(az + (180 - az) * .25, .72, v - .04), (az + (180 - az) * .15, .45, v + .02), (az, .05, v + .05), (az, y * .7, v + .03), (az + 3, y, v + out)], W * 1.15 * w, D * 1.15, n=8))
# The crown: a few tufts that lift, for the silhouette.
for az, y, l in ((150, .90, .2), (205, .86, .24)):
    short_back.append(lock([(az + 160, .97, v - .02), (az, .985, v + .05), (az, y, v + .09), (az + 8, y - .22, v + .09 + l * .6)], W * .95, D * 1.2, n=8))
under_ears = [lock([(s * 72, .50, v - .06), (s * 88, .15, v - .03), (s * 92, -.2, v - .02), (s * 86, -.45, v - .02)], W * 1.1, D * .8) for s in (1, -1)]
nape = under_ears + [lock([(az, .0, v - .02), (az, -.35, v), (az, -.62, v - .03), (az + 4, -.82, v + .06)], W * 1.1, D, n=7) for az in (112, 140, 180, 220, 248)]
model.add('hairShortFront', *short_front, shadow=('head',))
model.add('hairCap', hair_cap, shadow=('head',))
model.add('hairShortTop', *short_back[1:], shadow=('head',))
model.add('hairShortUnder', *nape, shadow=('head',))
# Under a hat the locks are the edge only: this close cap is what shows between them.
model.add('hairClose', sphere_shell(capped(([0, 60, 78, 100, 130, 180], [.60, .50, .12, -.1, -.50, -.66]), lambda d: 1.03 + 0 * d[:, 1], .06), 'hair', 40, 26, tris=420, weights=rigid('head'), stroke=hair_cap.stroke, line=.5), shadow=('head',))

# Long: a middle parting with two long sides, the rest tied high in a tail.
long_front = [
    lock([(4, .95, v), (-16, .74, v + .05), (-36, .40, v + .07), (-54, .06, v + .05), (-62, -.30, v + .02)], W * 1.12, D * 1.15, n=10),
    lock([(-4, .95, v), (16, .74, v + .05), (36, .40, v + .07), (54, .06, v + .05), (62, -.30, v + .02)], W * 1.12, D * 1.15, n=10),
    lock([(-2, .93, v), (-9, .66, v + .06), (-16, .36, v + .06), (-12, .14, v + .03)], W * .78, D),
    lock([(3, .93, v), (11, .68, v + .05), (19, .42, v + .06), (24, .24, v + .03)], W * .70, D),
    lock([(60, .7, v), (74, .25, v + .04), (74, -.3, v + .04), (66, -.82, v + .04), (60, -1.0, v + .34)], W * .74, D * 1.1, n=11),
    lock([(-60, .7, v), (-74, .25, v + .04), (-74, -.3, v + .04), (-66, -.82, v + .04), (-60, -1.0, v + .34)], W * .74, D * 1.1, n=11),
]
pony_w = chain('pony1', 'pony2', J['pony'], J['pony2'], None)
p0, p1 = J['pony'], J['pony2']
L = .34
strand = lambda dx, w, dz, l, tw: tube([(*(p0 + v3(dx * .3, .015, .02)), w * .5, w * .42), (*(p0 + v3(dx, .02, -.055 + dz)), w * .9, w * .72), (*(p0 + v3(dx * 1.6, -.10, -.10 + dz)), w * 1.12, w * .85),
                                        (*(p0 + v3(dx * 1.7 + tw, -.22 * l, -.105 + dz)), w * .92, w * .7), (*(p0 + v3(dx + tw * 2, -L * l, -.07 + dz)), w * .14, w * .14)],
                                       9, 11, 'hair', up=(0, 0, -1), weights=pony_w, line=.9)
tie = tube([(*(p0 + v3(0, -.005, .03)), .042, .042), (*(p0 + v3(0, .012, -.028)), .038, .038)], 14, 4, 'accent', up=(0, 1, 0), weights=rigid('pony1'), dome=(.3, .3))
sweep = [lock([(az * .3, .9, v - .03), (az, .6, v + .02), (az + (180 - az) * .35, .30, v + .04), (180 + (az - 180) * .25, .40, v + .06)], W * 1.25, D, n=9, tip=.5) for az in (62, 95, 265, 298)]
low_sweep = [lock([(az, -.1, v - .02), (az + (180 - az) * .3, -.2, v + .02), (180 + (az - 180) * .3, .2, v + .05)], W * 1.2, D, n=7, tip=.5) for az in (95, 265)]
model.add('hairLongFront', *long_front, shadow=('head',))
model.add('hairLongTop', *sweep, *low_sweep, tie, strand(0, .066, 0, 1, .015), strand(.034, .046, .018, .86, .02), strand(-.034, .046, .02, .78, -.02), shadow=('head',))
model.add('hairLongUnder', *under_ears, *[lock([(az, .0, v - .02), (az, -.45, v), (az, -.8, v), (az, -1.0, v + .30 + .1 * abs(math.cos(az)))], W * 1.1, D, n=8) for az in (118, 150, 180, 210, 242)], shadow=('head',))

# The topknot: swept up to a knot on the crown, tied. Under a helm it is tucked away.
knot_at = head + SK * v3(0, 1.30, -.30)
up_sweep = [lock([(az, .05, v - .02), (az, .45, v + .03), (az, .80, v + .06), (az, .97, v + .08)], W * 1.25, D, n=9, tip=.6) for az in (64, 96, 128, 160, 200, 232, 264, 296)]
low_up = [lock([(az, -.48, v - .04), (az, -.15, v + .02), (az, .30, v + .04)], W * 1.2, D, n=7, tip=.5) for az in (118, 148, 180, 212, 242)]
bun = ball(knot_at, 1, 'hair', 20, 14, warp=lambda d: d * v3(.088, .074, .088) * (1 + .07 * np.sin(3 * np.arctan2(d[:, 0], d[:, 2]) + 5 * d[:, 1]))[:, None], weights=rigid('head'),
           stroke=lambda p, n: (np.arctan2(p[:, 0] - knot_at[0], p[:, 2] - knot_at[2]) * .08 + p[:, 1] * .6, p[:, 1]))
knot_tie = stack([(0, knot_at[1] - .066, knot_at[2], .050, .050, .050), (0, knot_at[1] - .050, knot_at[2], .062, .062, .062), (0, knot_at[1] - .036, knot_at[2], .054, .054, .054)], 18, 5, 'accent', weights=rigid('head'), line=.7)
tuft = [tube([(*(knot_at + v3(x * .3, .04, -.02)), .020, .014), (*(knot_at + v3(x, .10, -.05)), .018, .012), (*(knot_at + v3(x * 1.7, .12, -.11)), .004, .004)], 8, 7, 'hair', up=(0, 0, -1), weights=rigid('head'), line=.8) for x in (-.03, .025)]
model.add('hairKnotTop', *up_sweep, *low_up, bun, knot_tie, *tuft, shadow=('head',))


# Two plaits, from behind the ears down over the shoulders' front.
def plait(side):
    path = [on_head(side * 96, -.30, v + .0), on_head(side * 92, -.62, v + .12), v3(side * .190, .925, .052), v3(side * .186, .845, .098), v3(side * .172, .765, .122), v3(side * .165, .700, .126)]
    c = curve([(*q, 0) for q in path], 30)[:, :3]
    k = np.linspace(0, 1, 30)
    r = .034 * (1 - .28 * k) * (.80 + .26 * np.abs(np.sin(k * pi * 6.5)))
    w = lambda p: [('head', ss(neck[1] - .06, neck[1] + .10, p[:, 1])), ('chest', 1 - ss(neck[1] - .06, neck[1] + .10, p[:, 1]))]
    end = path[-1]
    return [tube(np.column_stack([c, r, r * .82]), 10, 38, 'hair', up=(0, 0, 1), weights=w, line=.8),
            ball(end + v3(0, .004, 0), (.027, .019, .025), 'accent', 10, 8, weights=w, line=.6),
            tube([(*(end - v3(0, .006, 0)), .016, .014), (*(end - v3(side * .004, .040, -.004)), .024, .018), (*(end - v3(side * .006, .078, -.004)), .004, .004)], 8, 7, 'hair', up=(0, 0, 1), weights=w, line=.8)]


part_back = [lock([(az * .12, .93, v - .02), (az * .7, .70, v + .02), (az, .25, v + .03), (az * .97, -.35, v + .0)], W * 1.3, D * .9, n=9, tip=.5) for az in (70, 104, -70, -104)]
part_back += [lock([(178 * s_, .88, v - .02), (166 * s_, .40, v + .03), (140 * s_, -.10, v + .03), (106 * s_, -.42, v + .02)], W * 1.35, D * .9, n=9, tip=.5) for s_ in (1, -1)]
model.add('hairBraidTop', *part_back, shadow=('head',))
model.add('hairPlaits', *plait(1), *plait(-1), shadow=('head', 'wBody'))

# The crop: close to the skull, a short fringe pushed forward.
crop_v = 1.055
crop_line = ([0, 40, 75, 100, 130, 180], [.56, .46, .10, -.14, -.44, -.54])
crop_cap = sphere_shell(capped(crop_line, lambda d: crop_v + .02 * ss(.2, 1, d[:, 1]), .07), 'hair', 44, 30, tris=700, weights=rigid('head'), stroke=hair_cap.stroke)
crop = [lock([(az * .45, .90, crop_v - .03), (az * .8, .72, crop_v + .03), (az, .50 - .10 * (i % 2), crop_v + .07)], W * .78, D * .95, n=7) for i, az in enumerate((-56, -38, -20, -3, 14, 31, 48))]
crop += [lock([(az, .62, crop_v - .04), (az * 1.04, .25, crop_v + .01), (az * 1.04, -.12, crop_v + .02)], W * .8, D * .7, n=6) for az in (66, -66, 84, -84)]
crop_top = [lock([(az, .60, crop_v - .03), (az * .8, .86, crop_v + .03), (az * .5, .99, crop_v + .06)], W * .9, D, n=7) for az in (120, 160, 200, 240)]
model.add('hairCrop', crop_cap, *crop, shadow=('head',))
model.add('hairCropTop', *crop_top, shadow=('head',))

# Shaved round the sides, the top long and combed back.
shave = sphere_shell(capped(([0, 40, 75, 100, 130, 180], [.58, .50, .12, -.12, -.40, -.50]), lambda d: 1.018 + 0 * d[:, 1], .05), 'hair', 44, 30, tris=620, weights=rigid('head'), stroke=hair_cap.stroke, line=.5)
comb = [lock([(a, .56, 1.03), (a * .85, .80, 1.17), (a * .5, .97, 1.21), (180 - a * .6, .90, 1.17), (180 - a * .8, .58, 1.09)], W * 1.05, D * 1.15, n=13, root=.5, tip=.18) for a in (-50, -32, -14, 4, 22, 40, 54)]
model.add('hairShave', shave, shadow=('head',))
model.add('hairShaveTop', *comb, shadow=('head',))


# Curls: one springy mass of balls.
def curls(places, r, tris, base=()):
    balls = [ball(on_head(az, y, 1.06), r * (1 + .16 * math.sin(i * 2.4)), 'hair', 12, 9) for i, (az, y) in enumerate(places)]
    return merge([*base, *balls], .011, 2, weights=rigid('head'), tris=tris, strand=True,
                 stroke=lambda p, n: (np.arctan2(p[:, 0] - head[0], p[:, 2] - head[2]) * .16 + p[:, 1] * .55, p[:, 1] - p[:, 0] * .3))


gold_ = pi * (3 - math.sqrt(5))
whole = []
for i in range(64):
    y = 1 - 2 * (i + .5) / 64
    az = math.degrees((i * gold_) % (2 * pi))
    az = az - 360 if az > 180 else az
    whole.append((az, y))
line_ = lambda az: np.interp(abs(az), [0, 40, 75, 100, 180], [.50, .42, -.05, -.35, -.62])
over = [(az, y) for az, y in whole if y > line_(az) and not (abs(az) < 78 and y < .70)]
edge_ = [(-66, .28), (-50, .46), (-30, .55), (-9, .60), (12, .56), (32, .57), (52, .44), (67, .24), (74, -.06), (-74, -.04)]
model.add('hairCurlFront', curls(edge_, .062, 1000), shadow=('head',))
model.add('hairCurlTop', curls(over, .074, 1900, [hair_cap.copy()]), shadow=('head',))
model.add('hairCurlUnder', curls([(s_ * az, y) for s_ in (1, -1) for az, y in ((88, .05), (92, -.28), (112, -.10), (116, -.46), (140, -.30), (146, -.62), (170, -.46), (168, -.74))], .058, 1000), shadow=('head',))

# The bob: a straight fringe and a curtain to the chin.
bob_front = [lock([(az * .35, .93, v), (az * .8, .66, v + .05), (az, .34, v + .06), (az * 1.02, .10 + .03 * abs(az) / 50, v + .03)], W * .86, D, n=8, tip=.55) for az in (-52, -36, -20, -4, 12, 28, 44, 57)]
bob_side = [lock([(az, .62, v - .05), (az, .20, v + .04), (az, -.30, v + .10), (az, -.72, v + .17), (az * .99 + 1.8 * (az > 180), -.96, v + .20)], W * 1.18, D * 1.2, n=10, tip=.62) for az in (66, 86, 107, 128, 150, 171, 192, 213, 234, 254, 275, 294)]
model.add('hairBobFront', *bob_front, shadow=('head',))
model.add('hairBobSide', *bob_side, shadow=('head',))

# ---- legs and boots ----
leg = tube([(*(hj + v3(-.008, .035, 0)), .046, .056), (*(hj + v3(0, -.04, 0)), .064, .070), (*((hj + kn) / 2 + v3(.002, 0, .004)), .062, .066), (*kn, .054, .056),
            (*((kn + an) / 2 + v3(0, .02, -.008)), .054, .055), (*(an + v3(0, .06, 0)), .046, .048)], 18, 14, 'legs', weights=leg_w)
top = an[1] + (.115)
foot = tube([(an[0] - .003, .046, an[2] - .052, .034, .036), (an[0], .052, an[2] - .022, .046, .044), (an[0] + .005, .05, an[2] + .05, .052, .043), (an[0] + .012, .044, an[2] + .105, .055, .036), (an[0] + .014, .036, an[2] + .140, .040, .025)],
            20, 14, 'boots', up=(0, 1, 0), weights=leg_w)
shaft = tube([(an[0], .05, an[2], .044, .047), (an[0], an[1] + .02, an[2] - .002, .047, .051), (an[0] - .001, (an[1] + top) / 2 + .02, an[2] - .002, .054, .057), (an[0] - .002, top, an[2] + .002, .066, .069)], 20, 10, 'boots', weights=leg_w, dome=(1, .2))
boot = merge([foot, shaft], .007, 7, weights=leg_w, tris=620)
cuff = tube([(an[0] - .002, top - .032, an[2] + .002, .067, .070), (an[0] - .002, top - .012, an[2] + .002, .076, .079), (an[0] - .002, top + .012, an[2] + .002, .076, .079), (an[0] - .002, top + .020, an[2] + .002, .066, .069)], 20, 6, 'leather', weights=leg_w, dome=(0, .05))
sole = stack([(0, .0, 0, .5, .5, .5), (0, .003, 0, .96, .96, .96), (0, .020, 0, 1, 1, 1), (0, .030, 0, .9, .9, .9)], 28, 5, 'leather', weights=rigid('ftR'), e=2.2)
zl, zw = .104, .060
t = sole.v[:, 2]
wide = 1 - .22 * ss(.1, -1, t) + .02 * t
sole.v = np.stack([an[0] + .006 + .006 * t + sole.v[:, 0] * zw * wide, sole.v[:, 1], an[2] + .046 + t * zl], 1)
strap = tube([(an[0] - .001, an[1] + .012, an[2], .054, .058), (an[0] - .001, an[1] + .034, an[2], .056, .060)], 18, 4, 'leather', weights=leg_w, dome=(.05, .05))
model.add('legs', *both(leg))
model.add('boots', *both(boot), *both(cuff), *both(sole), *both(strap))

# ---- hands ----

def hand(grip):
    """The +x hand at `ha`: closed round z (grip 1), or at ease."""
    o = ha
    k = 1.0
    r = .0150 * k
    w = lambda p: [('faR', 1 - ss(.055, .02, (p - o)[:, 1])), ('haR', ss(.055, .02, (p - o)[:, 1]))]
    parts = []
    if grip:
        parts.append(ball(o + v3(.017, .014, 0), (.024 * k, .035 * k, .043 * k), 'skin', 16, 12))
        for i, z in enumerate((.034, .012, -.010, -.031)):
            rr = r * (1.02, 1.06, 1.0, .86)[i]
            R = .027 * k
            arc = [(o[0] + math.cos(a) * R * 1.05, o[1] + math.sin(a) * R, o[2] + z * k, rr, rr) for a in np.radians([40, 0, -45, -90, -135, -178])]
            parts.append(tube(arc, 10, 12, 'skin', up=(0, 0, 1)))
        parts.append(tube([(*(o + v3(.004, .034, .026) * k), .016, .016), (*(o + v3(-.014, .027, .034) * k), .0155, .0155), (*(o + v3(-.026, .008, .030) * k), .013, .013)], 10, 8, 'skin', up=(0, 0, 1)))
    else:
        parts.append(ball(o + v3(.003, .012, 0), (.021 * k, .036 * k, .037 * k), 'skin', 16, 12))
        for i, (z, l) in enumerate(((.027, .9), (.009, 1.0), (-.010, .95), (-.027, .74))):
            rr = r * (.94, .98, .94, .82)[i]
            a = o + v3(.006, -.010, z) * k
            parts.append(tube([(*a, rr, rr), (*(a + v3(.003, -.026 * l, z * .08) * k), rr, rr), (*(a + v3(-.008, -.050 * l, z * .05) * k), rr * .9, rr * .9)], 10, 8, 'skin', up=(0, 0, 1)))
        parts.append(tube([(*(o + v3(-.004, .022, .028) * k), .016, .016), (*(o + v3(-.012, .002, .045) * k), .0145, .0145), (*(o + v3(-.018, -.018, .046) * k), .012, .012)], 10, 8, 'skin', up=(0, 0, 1)))
    parts.append(tube([(*(wrist - d2 * .03), .024 * k, .028 * k), (*(wrist + d2 * .03), .025 * k, .029 * k)], 14, 8, 'skin', up=(0, 0, 1)))
    for s in parts:
        s.weights, s.line = w, .5
        s.tris = 110 if s is not parts[0] else 170
        s.fine = (s.v.copy(), s.f.copy())
    return parts


fist, ease = hand(True), hand(False)
model.add('handR', *fist)
model.add('fistL', *[s.mirror(swap) for s in fist])
model.add('handL', *[s.mirror(swap) for s in ease])


def along(k):
    """A place on the arm: 0 the shoulder, 1 the elbow, 2 the wrist."""
    return sh + (el - sh) * k if k <= 1 else el + (wrist - el) * (k - 1)


def sleeve(rows, seg, n, mat, inside=0, **o):
    t = [(*along(k), w, d) for k, w, d in rows]
    s = tube(t, seg, n, mat, up=(0, 0, 1), dome=o.pop('dome', (1, .3)), **o)
    return s


# ---- the tunic (Warden, Strider, Tamer) ----
hem = SKIRT[-1][1]
w_w = trunk_w(hem, .62)
coat = [stack(TORSO + SKIRT[:1], 44, 22, 'main')]
up_sleeve = sleeve([(-.12, .052, .056), (.12, .062, .064), (.5, .057, .060), (.92, .052, .055), (1.08, .054, .057)], 20, 12, 'main', dome=(1, .15))
shell = merge([coat[0], *both(up_sleeve)], .0085, 9, weights=w_w, tris=1500)
skirt = stack(hollow(SKIRT), 56, 22, 'main', shape=folds(7, .034, SKIRT[0][1], hem, .4), weights=trunk_w(hem, .62, False), tris=900, low=420)
skirt.fine = (skirt.v.copy(), skirt.f.copy())
skirts = [skirt]
trim = edging(SKIRT, hem + .002, hem + .038, .007, 'accent', 56, 3, shape=folds(7, .034, SKIRT[0][1], hem, .4), weights=trunk_w(hem, .62, False), low=200, line=.7)
skirts.append(trim)


def sheet(fn, nu, nv, thick, mat, round_=.0, **o):
    """A cloth with two sides: fn(u, q) its outer side, the inner one `thick` nearer the middle (the normal)."""
    U, V = np.linspace(0, 1, nu), np.linspace(0, 1, nv)
    P = np.array([[fn(u, q) for u in U] for q in V])
    du, dv = np.gradient(P, axis=1), np.gradient(P, axis=0)
    N = unit(np.cross(du, dv))
    if np.sum(N * (P - v3(0, P[..., 1].mean(), .0)) * v3(1, 0, 1)) < 0:
        N = -N
    edge = np.minimum(np.minimum(U, 1 - U)[None, :] * 14, np.minimum(1, (1 - V)[:, None] * 14 + .0)).clip(.25, 1)
    outer, inner = P + N * (thick / 2 * edge)[..., None], P - N * (thick / 2 * edge)[..., None]
    v = np.vstack([outer.reshape(-1, 3), inner.reshape(-1, 3)])
    m = nu * nv
    f = []
    at = lambda i, j: i * nu + j
    for i in range(nv - 1):
        for j in range(nu - 1):
            a, b, c, d = at(i, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + 1)
            f += [(a, b, d), (a, d, c), (m + a, m + d, m + b), (m + a, m + c, m + d)]
    rim = [at(0, j) for j in range(nu)] + [at(i, nu - 1) for i in range(1, nv)] + [at(nv - 1, j) for j in range(nu - 2, -1, -1)] + [at(i, 0) for i in range(nv - 2, 0, -1)]
    for a, b in zip(rim, rim[1:] + rim[:1]):
        f += [(b, a, m + a), (b, m + a, m + b)]
    s = Shell(v, np.array(f), mat, **o)
    return s


belt_y = (SKIRT[0][1] - .004, SKIRT[0][1] + .038)
ALL = TORSO + SKIRT
belt = band(ALL, belt_y[0], belt_y[1], .013, 'leather', weights=trunk_w(hem, 0, False), line=.8)
bw = at_y(ALL, sum(belt_y) / 2)
buckle = tube([(0, sum(belt_y) / 2, bw[1] + .010, .026, .026), (0, sum(belt_y) / 2, bw[1] + .022, .024, .024)], 4, 3, 'gold', up=(0, 1, 0), dome=(0, .15), weights=trunk_w(hem, 0, False), line=.6)
a = pi / 4
buckle.v = (buckle.v - buckle.v.mean(0)) @ np.array([[math.cos(a), math.sin(a), 0], [-math.sin(a), math.cos(a), 0], [0, 0, 1]]) + buckle.v.mean(0)
pouch = ball((bw[0] * .80, belt_y[0] - .020, bw[1] * .62 + .018), (.030, .032, .022), 'leather', 12, 9, weights=trunk_w(hem, .3, False), line=.7)
flap = ball((bw[0] * .80, belt_y[0] - .008, bw[1] * .62 + .022), (.033, .019, .023), 'boots', 12, 8, weights=trunk_w(hem, .3, False), line=.6)
under = sleeve([(.9, .036, .038), (1.05, .041, .043), (1.5, .040, .042), (1.98, .031, .034)], 16, 9, 'linen', weights=arm_w(.6))
bracer = sleeve([(1.28, .046, .048), (1.34, .0475, .0495), (1.66, .0425, .0445), (1.94, .0385, .041), (1.99, .0375, .040)], 16, 7, 'leather', dome=(.1, .1), weights=arm_w(.5))
sl_cuff = sleeve([(.98, .055, .058), (1.0, .0585, .0615), (1.12, .0585, .0615), (1.14, .054, .057)], 18, 5, 'accent', dome=(.05, .05), weights=arm_w())


def sash_over(half, tilt, yc, mat, out=.010, **o):
    """A strap from the -x shoulder to the +x hip, round the trunk."""
    n = 40
    rings = []
    for i in range(n):
        a = i * 2 * pi / n
        y = yc
        for _ in range(8):
            w = at_y(ALL, y)
            x = math.sin(a) * w[0]
            y = max(yc - tilt * x, belt_y[1] - .012)
        w = at_y(ALL, y)
        c, s_ = math.cos(a), math.sin(a)
        p = v3(s_ * w[0], y, c * (w[1] if c > 0 else w[2]))
        nrm = unit(v3(s_ / w[0], 0, c / (w[1] if c > 0 else w[2])))
        up = unit(v3(tilt * .75, 1, 0))
        rings.append([p + up * half * x + nrm * h for x, h in ((1, -.004), (.92, out), (-.92, out), (-1, -.004))])
    v = np.array(rings).reshape(-1, 3)
    f = []
    for i in range(n):
        for j in range(4):
            a, b, c, d = i * 4 + j, i * 4 + (j + 1) % 4, ((i + 1) % n) * 4 + j, ((i + 1) % n) * 4 + (j + 1) % 4
            f += [(a, d, b), (a, c, d)]
    return Shell(v, np.array(f), mat, **o)


strap_over = sash_over(.0165, .88, (chest[1] + belt_y[1]) / 2 + (.036), 'leather', weights=trunk_w(hem, 0, False), line=.7, low=110)
model.add('wBody', shell, *skirts, belt, buckle, pouch, flap, *both(under), *both(bracer), *both(sl_cuff), shadow=('head', 'legs', 'boots'))

model.add('wStrap', strap_over, shadow=('wBody',))
ny = neck[1]
scarf = merge([
    stack([(0, ny - .058, .004, .098, .084, .076), (0, ny - .045, .006, .118, .104, .090), (0, ny - .020, .006, .122, .108, .092), (0, ny + .004, .003, .106, .094, .080), (0, ny + .014, 0, .080, .070, .064)], 36, 12, 'accent',
          shape=lambda a, k, y: 1 + .05 * np.cos(a - .5) + .025 * np.cos(5 * a + 9 * k)),
    stack([(0, ny - .012, 0, .076, .068, .064), (0, ny + .008, -.002, .098, .084, .078), (0, ny + .030, -.004, .096, .080, .078), (0, ny + .044, -.006, .074, .062, .062)], 36, 10, 'accent',
          shape=lambda a, k, y: 1 + .04 * np.cos(a + 1.1)),
], .0075, 4, weights=lambda p: [('chest', 1 - .35 * ss(ny - .01, ny + .04, p[:, 1])), ('head', .35 * ss(ny - .01, ny + .04, p[:, 1]))], tris=620)
model.add('wScarf', scarf, shadow=('head', 'wBody'))
ta, tb = J['tail'], J['tail2']
tail_w = chain('tail1', 'tail2', ta, tb)


def ribbon(dx, l, w):
    rows = [(*(ta + v3(dx * .2, .02, .012)), w * .5, .012), (*(ta + v3(dx * .6, -.05, -.02)), w * .85, .013), (*(ta + v3(dx, -.17 * l, -.036)), w, .011), (*(ta + v3(dx * 1.5, -.30 * l, -.040)), w * 1.12, .010), (*(ta + v3(dx * 1.7, -.36 * l, -.038)), w * 1.1, .009)]
    return tube(rows, 12, 12, 'accent', up=(0, 0, -1), dome=(.5, .3), weights=tail_w, line=.8, strand=True)


knot = ball(ta + v3(-.004, .006, .006), (.030, .026, .022), 'accent', 12, 9, weights=rigid('chest'), line=.8)
model.add('wTail', knot, ribbon(.022, 1.0, .036), ribbon(-.052, .78, .032), shadow=('wBody',))


def pad(scale, layers):
    """A shoulder guard on the -x side (the shield arm): overlapping plates."""
    out = []
    for i in range(layers):
        c = sh + v3(.016 + .014 * i, .028 - .032 * i, 0)
        r = v3(.070, .048, .078) * scale * (1 - .06 * i)

        def warp(d, r=r):
            low = ss(.15, -.5, d[:, 1])
            return d * r * (1 - .25 * low[:, None]) * np.stack([np.ones(len(d)), 1 - .75 * low, np.ones(len(d))], 1)
        s = ball(c, 1, 'metal' if not i else 'leather', 18, 12, warp=warp, weights=lambda p: [('chest', np.full(len(p), .45)), ('uaR', np.full(len(p), .55))])
        q = -.55
        v_ = s.v - c
        s.v = np.stack([v_[:, 0] * math.cos(q) - v_[:, 1] * math.sin(q), v_[:, 0] * math.sin(q) + v_[:, 1] * math.cos(q), v_[:, 2]], 1) + c
        s.tris = 190
        s.fine = (s.v.copy(), s.f.copy())
        out.append(s)
    return out


pads = [p.mirror(swap) for p in pad(1.04, 2)]
model.add('wPad', *pads, shadow=('wBody',))


def sword(length, wide, guard, grip_back, weights):
    """Along z from the hand: the blade's edges up and down."""
    o = ha
    z0 = .052
    blade = []
    n = 9
    rings = []
    for k in np.linspace(0, 1, n):
        w = wide * (1 - .18 * k) * (1 - ss(.80, 1.0, k) ** 1.5 * .97)
        t = .0165 * (1 - .45 * k) * (1 - .8 * ss(.85, 1, k))
        z = z0 + length * k
        rings.append(np.array([(o[0] + t * x, o[1] + w * y, o[2] + z) for x, y in ((0, 1), (-.8, .34), (-1, 0), (-.8, -.34), (0, -1), (.8, -.34), (1, 0), (.8, .34))]))
    v_, f_ = grid(rings)
    out = [Shell(v_, f_, 'metal', weights=weights, line=.85, low=60, stroke=plane((.1, .75, .66), (0, -.6, .8)))]
    out.append(tube([(*(o + v3(0, -guard, z0 + .004)), .013, .012), (*(o + v3(0, -guard * .5, z0 - .004)), .012, .014), (*(o + v3(0, guard * .5, z0 - .004)), .012, .014), (*(o + v3(0, guard, z0 + .004)), .013, .012)], 8, 8, 'gold', up=(1, 0, 0), weights=weights, line=.7, low=40))
    out.append(tube([(*(o + v3(0, 0, -grip_back)), .0125, .0125), (*(o + v3(0, 0, z0)), .0125, .0125)], 8, 4, 'leather', up=(0, 1, 0), weights=weights, line=.7, low=20))
    out.append(ball(o + v3(0, 0, -grip_back - .010), .0195, 'gold', 10, 7, weights=weights, line=.7, low=30))
    return out


def twist(parts, a=.80):
    """Turned in the fist, so that the blade's flat shows from above as from the side."""
    c, s_ = math.cos(a), math.sin(a)
    for s in parts:
        q = s.v - ha
        s.v = np.stack([q[:, 0] * c + q[:, 1] * s_, q[:, 1] * c - q[:, 0] * s_, q[:, 2]], 1) + ha
    return parts


model.add('wSword', *twist(sword(.54, .041, .084, .058, rigid('haR'))))
model.add('wGreat', *twist(sword(.76, .058, .115, .20, rigid('haR'))))

haL = ha * v3(-1, 1, 1)


def shield():
    c = haL + v3(-.040, .02, .058)
    nrm = unit(v3(-.50, .05, .86))
    side = unit(np.cross((0, 1, 0), nrm))
    upv = np.cross(nrm, side)
    R = .185
    out = []

    def outline(a):
        return np.cos(a) * R, np.sin(a) * R
        # A heater: flat top, pointed foot.
        x, y = np.cos(a), np.sin(a)
        wide = np.where(y > 0, 1, 1 - .62 * np.abs(y) ** 2.2)
        return np.sign(x) * np.abs(x) ** .55 * R * .86 * wide, np.where(y > 0, np.abs(y) ** .6 * R * .92, y * R * 1.32)

    def disc(rows, mat, seg=32, **o):
        a_ = np.arange(seg) * 2 * pi / seg
        ox, oy = outline(a_)
        rings = [c + np.outer(ox * k, side) + np.outer(oy * k, upv) + nrm * h for k, h in rows]
        v_, f_ = grid(rings)
        return Shell(v_, f_, mat, weights=rigid('shield'), **o)
    dome = lambda k: .040 * (1 - k * k)
    out.append(disc([(.2, -.012 + dome(.2)), (.93, -.012 + dome(.93)), (.95, .004), (.80, .006 + dome(.80)), (.5, .006 + dome(.5)), (.15, .006 + dome(.15))], 'accent', low=90))
    out.append(disc([(.86, -.014), (.99, -.016), (1.03, -.004), (1.0, .012), (.93, .016 + dome(.93)), (.87, .010 + dome(.87)), (.86, 0)], 'metal', low=150, line=.8))
    out.append(disc([(.02, .0), (.30, .030), (.27, .046), (.17, .062), (.06, .068)], 'gold', 20, low=50, line=.8))
    out.append(disc([(.48, .034), (.55, .042), (.62, .034)], 'gold', low=70, line=.5))
    return out


model.add('wShield', *shield())

# ---- the Emberwright ----
low = .045
ROBE = SKIRT[:3] + ([(0, .40, -.002, .186, .156, .160), (0, .27, -.006, .212, .180, .190), (0, .14, -.010, .232, .198, .214), (0, low, -.012, .246, .212, .230)])
r_w = trunk_w(low, .92)
k_ = .88
bell = sleeve([(-.12, .050, .054), (.14, .061, .063), (.55, .058, .061), (1.0, .060 * k_ + .004, .064 * k_ + .004), (1.45, .078 * k_, .088 * k_), (1.80, .094 * k_, .108 * k_)], 24, 16, 'main', dome=(1, 0))
# The sleeve's mouth: a ring that turns in.
trunk = merge([stack(TORSO + SKIRT[:1], 44, 22, 'main'), *both(bell)], .0085, 8, weights=r_w, tris=1900)
robe = stack(hollow(ROBE, .016, .08), 64, 34, 'main', shape=folds(8, .040, SKIRT[1][1], low, .2), weights=trunk_w(low, .92, False), tris=1500, low=700)
robe.fine = (robe.v.copy(), robe.f.copy())
robe_trim = edging(ROBE, low + .002, low + .050, .011, 'accent', 64, 3, shape=folds(8, .040, SKIRT[1][1], low, .2), weights=trunk_w(low, .92, False), low=300, line=.7)
mouth = sleeve([(1.70, .090 * k_, .104 * k_), (1.72, .098 * k_, .112 * k_), (1.84, .101 * k_, .116 * k_), (1.86, .095 * k_, .109 * k_)], 26, 5, 'accent', dome=(0, 0), weights=arm_w())
hole = sleeve([(1.855, .088 * k_, .102 * k_), (1.868, .086 * k_, .100 * k_)], 24, 2, 'ink', dome=(0, 0), weights=arm_w(), line=.2)
inner = sleeve([(1.6, .036, .038), (1.97, .030, .033)], 14, 5, 'linen', weights=arm_w(.6))
sash = band(ALL, belt_y[0] - .012, belt_y[1] + .012, .012, 'accent', weights=trunk_w(hem, 0, False), line=.8)
sash_end = [tube([(.045 + dx, belt_y[0] + .01, bw[1] + .012, .018, .009), (.050 + dx * 1.5, belt_y[0] - .08, bw[1] + .032, .024, .009), (.054 + dx * 2, belt_y[0] - .19 * l, bw[1] + .058, .029, .008)], 10, 8, 'accent', up=(0, 0, 1), weights=trunk_w(hem, .7, False), line=.7) for dx, l in ((-.012, 1.0), (.024, .78))]
clasp = ball((.044, sum(belt_y) / 2, bw[1] + .014), (.020, .022, .012), 'gold', 12, 8, weights=trunk_w(hem, 0, False), line=.6)
model.add('eBody', trunk, robe, robe_trim, *both(mouth), *both(hole), *both(inner), sash, *sash_end, clasp, shadow=('head', 'boots'))

# The mantle over the shoulders.
my = ny - .0
MANT = [(0, my + .018, -.004, .070, .064, .066), (0, my - .004, -.004, .104, .086, .086), (0, my - .035, -.004, .158, .112, .110), (0, my - .085, -.004, .205, .138, .134), (0, my - .135, -.004, .226, .155, .152)]
mshape = lambda a, k, y: 1 + .024 * ss(MANT[2][1], MANT[-1][1], y) * np.cos(9 * a)


def mantle_w(p):
    out = [('chest', np.ones(len(p)))]
    for q, name in ((p, lambda b: b), (p * v3(-1, 1, 1), swap)):
        a = .62 * ss(.07, .20, q[:, 0])
        out = [(b, k * (1 - a)) for b, k in out] + [(name('uaR'), a)]
    return out


mantle = stack(hollow(MANT, .013, .05), 60, 22, 'accent', shape=mshape, weights=mantle_w, tris=1000, low=420)


def points(s, rows, n, drop, at):
    """The hem in points: the lower the ring, the more it follows them."""
    y1, y0 = rows[-1][1], rows[-1][1] + at
    a_ = np.arctan2(s.v[:, 0], s.v[:, 2])
    k = ss(y0, y1, s.v[:, 1])
    s.v[:, 1] -= drop * k * (np.abs(np.cos(a_ * n / 2)) ** 1.3 - .35)
    return s


def longer(s, rows, drop):
    """Longer behind than ahead."""
    back = ss(-.2, 1, -np.cos(np.arctan2(s.v[:, 0], s.v[:, 2])))
    k = ss(rows[1][1], rows[-1][1], s.v[:, 1])
    s.v[:, 1] -= drop * k * back
    s.v[:, 2] -= drop * .22 * k * back
    return s


mantle = points(mantle, MANT, 6, .030, .09)
mantle = longer(mantle, MANT, .12)
mantle.fine = (mantle.v.copy(), mantle.f.copy())
mtrim = points(edging(MANT, MANT[-1][1] + .001, MANT[-1][1] + .020, .007, 'gold', 60, 3, shape=mshape, weights=mantle_w, low=220, line=.5), MANT, 6, .030, .09)
mtrim = longer(mtrim, MANT, .12)
brooch = ball((0, my - .030, .118), (.021, .021, .012), 'glow', 12, 8, weights=rigid('chest'), line=.6)
model.add('eMantle', mantle, mtrim, brooch, shadow=('head', 'eBody'))


def hood():
    tip = unit(v3(0, .52, -.85))
    rim = 1.27

    def m(d):
        z = d[:, 2]
        # The opening: an egg ahead, wider low down.
        ex = d[:, 0] / (.82)
        ey = (d[:, 1] + .12) / np.where(d[:, 1] > -.12, .76, 1.02)
        r = np.sqrt(ex ** 2 + ey ** 2)
        k = np.where(z > -.1, ss(.90, 1.04, r), 1)
        out = rim + .06 * np.exp(-((r - 1.12) / .12) ** 2) * (z > 0) + (.30) * ss(.74, 1, d @ tip) ** 1.4 + .03 * ss(.2, 1, d[:, 1])
        return out, k
    s = sphere_shell(m, 'accent', 72, 52)
    # The point: it droops back.
    far = np.linalg.norm((s.v - head) / SK, axis=1)
    # It falls to the shoulders and closes under the chin.
    top = head[1] - SK[1] * .55
    cowl = stack([(0, top + .03, -.055, SK[0] * .86, .02, SK[2] * .92), (0, top - .05, -.03, SK[0] * .80, .07, SK[2] * .84), (0, ny + .012, -.012, SK[0] * .68, .096, SK[2] * .66), (0, ny - .020, -.006, SK[0] * .70, .108, SK[2] * .60), (0, ny - .045, -.004, SK[0] * .60, .098, SK[2] * .5)], 48, 14, 'accent')
    w = lambda p: [('head', ss(ny - .01, ny + .10, p[:, 1])), ('chest', 1 - ss(ny - .01, ny + .10, p[:, 1]))]
    out = merge([s, cowl], .0075, 5, weights=w, tris=1500)
    return out


model.add('eHood', hood(), shadow=('head', 'eMantle'))


def staff():
    o = ha
    w = rigid('staff')
    b, t_ = .02, (1.16)
    x, z = o[0], o[2]
    out = [tube([(x - .006, b, z, .011, .011), (x + .006, .3, z, .014, .014), (x, o[1], z, .0135, .0135), (x - .004, t_ - .10, z, .015, .015), (x, t_, z, .019, .019)], 10, 14, 'wood', weights=w, line=.8, low=90)]
    c = v3(x, t_ + .075, z)
    for side, l in ((1, 1.0), (-1, .86)):
        out.append(tube([(*(c + v3(0, -.085, 0)), .018, .018), (*(c + v3(side * .052, -.050, 0)), .0165, .0165), (*(c + v3(side * .066, .010, 0)), .014, .014), (*(c + v3(side * .040, .062 * l, 0)), .010, .010), (*(c + v3(side * .012, .084 * l, 0)), .005, .005)], 9, 12, 'wood', up=(0, 0, 1), weights=w, line=.8, low=60))
    out.append(ball(c, .036, 'glow', 14, 10, weights=w, line=.7, warp=lambda d: d * .036 * np.stack([np.ones(len(d)), 1 + .25 * ss(.2, 1, d[:, 1]), np.ones(len(d))], 1)))
    out.append(tube([(x, o[1] - .055, z, .0165, .0165), (x, o[1] + .055, z, .0165, .0165)], 10, 4, 'leather', weights=w, line=.6, dome=(.2, .2), low=24))
    return out


model.add('eStaff', *staff())



def round_head(parts, tilt_x=0.0, tilt_z=0.0):
    """Turned about the head's middle: a hat worn at an angle."""
    cx, sx, cz, sz = math.cos(tilt_x), math.sin(tilt_x), math.cos(tilt_z), math.sin(tilt_z)
    R = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]]) @ np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    for s in parts:
        s.v = (s.v - head) @ R.T + head
        if s.fine is not None:
            s.fine = ((s.fine[0] - head) @ R.T + head, s.fine[1])
    return parts


def feather(path, wide, mat='linen', bone='head', **o):
    """A quill: a vane, full in the middle and pointed, with its shaft on it."""
    c = curve([(*q, 0) for q in path], 12)[:, :3]
    k = np.linspace(0, 1, 12)
    vane = wide * (ss(0, .28, k) * .9 + .1) * (1 - ss(.55, 1.0, k) ** 1.4 * .96)
    up = o.pop('up', (1, .1, .3))
    return [tube(np.column_stack([c, vane, np.full(12, .0075) * (1 - .5 * k)]), 8, 13, mat, up=up, weights=rigid(bone), line=.7, strand=True),
            tube(np.column_stack([c, np.full(12, .0055), .0105 * (1 - .5 * k)]), 6, 8, 'wood', up=up, weights=rigid(bone), line=.3, low=16)]


def bag(c, r, flap_mat, bone='hips', e=3.4):
    """A soft box on the hip: rows up its height, the flap over its upper half."""
    x, y, z = c
    rows = lambda k, y0, y1: [(x, y0, z, r[0] * .7 * k, r[2] * .8 * k, r[2] * .8 * k), (x, y0 + (y1 - y0) * .12, z, r[0] * k, r[2] * k, r[2] * k), (x, y0 + (y1 - y0) * .8, z, r[0] * .92 * k, r[2] * .95 * k, r[2] * .95 * k), (x, y1, z, r[0] * .6 * k, r[2] * .8 * k, r[2] * .8 * k)]
    side = 1 if x > 0 else -1
    return [stack(rows(1, y - r[1], y + r[1]), 22, 10, 'leather', e=e, weights=rigid(bone), line=.8, low=90),
            stack(rows(1.10, y + r[1] * .05, y + r[1] * 1.12), 22, 8, flap_mat, e=e, weights=rigid(bone), line=.7, low=80),
            ball((x + side * r[0] * 1.10, y + r[1] * .10, z), (.010, .013, .013), 'gold', 8, 6, weights=rigid(bone), line=.5, low=16)]


# ---- the Strider: a hunting hood over a short pointed cape, wrapped shins, two knives ----
SMANT = [(0, my + .018, -.004, .070, .064, .066), (0, my - .004, -.004, .104, .086, .086), (0, my - .035, -.004, .158, .112, .110), (0, my - .080, -.004, .198, .134, .130), (0, my - .110, -.004, .212, .146, .142)]
sshape = lambda a, k, y: 1 + .018 * ss(SMANT[2][1], SMANT[-1][1], y) * np.cos(6 * a)


def peaked(s):
    """One long point ahead and one behind."""
    a_ = np.arctan2(s.v[:, 0], s.v[:, 2])
    k = ss(SMANT[1][1], SMANT[-1][1], s.v[:, 1])
    s.v[:, 1] -= k * (.10 * np.exp(-(a_ / .55) ** 2) + .15 * np.exp(-((pi - np.abs(a_)) / .6) ** 2))
    s.v[:, 2] += k * (.010 * np.exp(-(a_ / .55) ** 2) - .022 * np.exp(-((pi - np.abs(a_)) / .6) ** 2))
    return s


cape = peaked(stack(hollow(SMANT, .013, .05), 60, 20, 'accent', shape=sshape, weights=mantle_w, tris=800, low=340))
cape.fine = (cape.v.copy(), cape.f.copy())
cape_trim = peaked(edging(SMANT, SMANT[-1][1] + .001, SMANT[-1][1] + .022, .007, 'leather', 60, 3, shape=sshape, weights=mantle_w, low=200, line=.5))
model.add('sMantle', cape, cape_trim, ball((0, my - .030, .118), (.020, .020, .011), 'gold', 10, 8, weights=rigid('chest'), line=.6), shadow=('head', 'wBody'))
shin = lambda k: an + (kn - an) * k
wrap = tube([(*shin(.50), .061, .064), (*shin(.62), .067, .070), (*shin(.86), .064, .067), (*shin(.97), .066, .068)], 18, 9, 'leather', weights=leg_w, dome=(.05, .05), tris=170)
bands = [tube([(*shin(q), .069, .072), (*shin(q + .07), .070, .073)], 16, 4, 'boots', weights=leg_w, dome=(.05, .05), line=.6, tris=90) for q in (.62, .80)]
model.add('sWraps', *both(wrap), *[x for b in bands for x in both(b)], shadow=('legs',))
knife = sword(.26, .038, .052, .050, rigid('haR'))
model.add('sKnife', *twist(knife))
model.add('sKnifeL', *[q.mirror(swap) for q in twist(sword(.26, .038, .052, .050, rigid('haR')))])

# ---- the Tamer: a field hat with a quill, a kerchief, a satchel of sketches, the lash ----
hy = head[1] + .098
brim = stack([(0, hy - .004, -.004, .20, .20, .20), (0, hy - .008, -.004, .30, .30, .30), (0, hy - .014, -.004, .385, .375, .385), (0, hy - .006, -.004, .398, .388, .398), (0, hy + .006, -.004, .380, .370, .380), (0, hy + .014, -.004, .30, .30, .30), (0, hy + .020, -.004, .22, .22, .22)], 48, 20, 'accent', weights=rigid('head'), low=240, tris=900)
brim.v[:, 1] += .055 * (np.abs(brim.v[:, 0]) / .398) ** 2.4 - .030 * (np.clip(np.abs(brim.v[:, 2]) / .39, 0, 1)) ** 2.2
brim.fine = (brim.v.copy(), brim.f.copy())
crown = stack([(0, hy - .006, -.004, .292, .288, .290), (0, hy + .030, -.004, .288, .284, .286), (0, hy + .105, -.006, .262, .258, .262), (0, hy + .175, -.010, .214, .206, .214), (0, hy + .205, -.012, .130, .110, .130), (0, hy + .196, -.012, .02, .02, .02)], 40, 20, 'accent', weights=rigid('head'), low=200, tris=760,
              shape=lambda a, k, y: 1 - .10 * ss(hy + .11, hy + .20, y) * (np.exp(-((np.abs(a - 0) ) / .5) ** 2) + np.exp(-((2 * pi - a) / .5) ** 2)))
hat_band = stack([(0, hy + .016, -.004, .286, .282, .284), (0, hy + .020, -.004, .300, .296, .298), (0, hy + .052, -.005, .293, .289, .291), (0, hy + .056, -.005, .276, .272, .274)], 40, 6, 'leather', weights=rigid('head'), low=120, line=.7, caps=(False, False))
plume = feather([(.268, hy + .020, -.06), (.300, hy + .110, -.11), (.306, hy + .215, -.19), (.268, hy + .300, -.31)], .040)
model.add('tHat', *round_head([brim, crown, hat_band, *plume], -.07, .05), shadow=('head',))
kb = [stack([(0, ny - .050, .004, .104, .088, .080), (0, ny - .036, .004, .116, .098, .088), (0, ny - .006, .002, .108, .092, .082), (0, ny + .012, 0, .082, .070, .066)], 34, 9, 'accent', shape=lambda a, k, y: 1 + .030 * np.cos(7 * a + 6 * k), weights=rigid('chest'), low=150),
      tube([(0, ny - .020, .088, .078, .013), (0, ny - .060, .112, .060, .012), (0, ny - .105, .124, .030, .011), (0, ny - .135, .126, .006, .008)], 14, 10, 'accent', up=(0, 0, 1), weights=rigid('chest'), line=.8, low=60)]
model.add('tKerchief', *kb, shadow=('head', 'wBody'))
sat = v3(-.205, hips[1] - .010, .020)
model.add('tSatchel', *bag(sat, (.040, .066, .078), 'boots'), tube([(sat[0] - .046, sat[1] + .03, sat[2] + .02, .011, .034), (sat[0] - .046, sat[1] + .115, sat[2] + .03, .010, .032)], 8, 4, 'linen', up=(0, 0, 1), weights=rigid('hips'), line=.6), shadow=('wBody',))
model.add('tStrap', strap_over.mirror(swap), shadow=('wBody',))
o = ha
lash_path = [o + v3(0, 0, .16), o + v3(0, -.010, .25), o + v3(0, -.085, .335), o + v3(.01, -.205, .365), o + v3(.02, -.300, .315), o + v3(.015, -.345, .225), o + v3(0, -.335, .150)]
model.add('tLash', tube([(*(o + v3(0, 0, -.075)), .0185, .0185), (*(o + v3(0, 0, 0)), .0145, .0145), (*(o + v3(0, 0, .165)), .0165, .0165)], 9, 7, 'leather', up=(0, 1, 0), weights=rigid('haR'), line=.7, low=40),
          ball(o + v3(0, 0, -.085), .022, 'gold', 9, 7, weights=rigid('haR'), line=.6, low=24),
          tube([(*q, .0125 - .0014 * i, .0125 - .0014 * i) for i, q in enumerate(lash_path)], 8, 24, 'wood', up=(1, 0, 0), weights=rigid('haR'), line=.7, low=70))

# ---- the Glossator: a scribe's flat cap with a feather, a stole, a satchel, the long quill and its pot ----
cap_y = head[1] + .105
beret = stack([(0, cap_y - .008, -.004, .276, .270, .276), (0, cap_y + .014, -.004, .290, .284, .290), (0, cap_y + .050, -.004, .340, .322, .345), (0, cap_y + .100, -.006, .322, .304, .329), (0, cap_y + .152, -.008, .215, .205, .220), (0, cap_y + .166, -.008, .03, .03, .03)], 44, 20, 'accent', weights=rigid('head'), low=220, tris=820,
              shape=lambda a, k, y: 1 + .022 * ss(cap_y + .01, cap_y + .06, y) * np.cos(9 * a))
cap_band = stack([(0, cap_y - .020, -.004, .272, .266, .272), (0, cap_y - .014, -.004, .288, .282, .288), (0, cap_y + .016, -.004, .292, .286, .292), (0, cap_y + .022, -.004, .272, .266, .272)], 40, 6, 'gold', weights=rigid('head'), low=110, line=.7, caps=(False, False))
cap_plume = feather([(.270, cap_y + .010, .05), (.345, cap_y + .100, .00), (.372, cap_y + .215, -.10), (.330, cap_y + .290, -.24)], .046)
model.add('gCap', *round_head([beret, cap_band, *cap_plume], -.10, -.11), shadow=('head',))
stole = []
for s_ in (1, -1):
    line_of = [(y, at_y(ALL + ROBE[3:], y)) for y in (ny - .035, .80, .68, .56, .43, .33)]
    xs = (.070, .072, .060, .058, .070, .078)
    rows = [(s_ * x, y, w_[1] * math.sqrt(max(1 - (x / w_[0]) ** 2, 0)) + (.012 if y > .6 else .024), .024, .007) for x, (y, w_) in zip(xs, line_of)]
    stole.append(tube(rows, 10, 18, 'linen', up=(0, 0, 1), dome=(.2, .2), weights=trunk_w(low, .92, False), line=.7, low=60))
    stole.append(tube([(s_ * .078, .352, rows[-1][2] - .001, .0245, .0085), (s_ * .078, .325, rows[-1][2] + .004, .0250, .0090)], 10, 4, 'gold', up=(0, 0, 1), dome=(.1, .1), weights=trunk_w(low, .92, False), line=.6, low=24))
ruff = stack([(0, ny - .045, .000, .112, .092, .086), (0, ny - .030, .002, .140, .118, .108), (0, ny - .006, .002, .134, .114, .104), (0, ny + .010, 0, .078, .068, .064)], 54, 9, 'linen', shape=lambda a, k, y: 1 + .035 * np.cos(13 * a), weights=rigid('chest'), low=220, tris=700)
model.add('gStole', *stole, shadow=('eBody',))
model.add('gRuff', ruff, shadow=('head', 'eBody'))
model.add('gSatchel', *bag(v3(.212, hips[1] + .030, .000), (.034, .058, .068), 'boots'), shadow=('eBody',))
pot = v3(-.200, hips[1] + .020, .070)
model.add('gPot', stack([(pot[0], pot[1] - .040, pot[2], .030, .030, .030), (pot[0], pot[1] - .030, pot[2], .042, .042, .042), (pot[0], pot[1] + .012, pot[2], .040, .040, .040), (pot[0], pot[1] + .030, pot[2], .022, .022, .022), (pot[0], pot[1] + .040, pot[2], .024, .024, .024)], 14, 9, 'ink', weights=rigid('hips'), line=.8, low=70),
          ball(pot + v3(0, .052, 0), (.018, .014, .018), 'wood', 9, 7, weights=rigid('hips'), line=.6, low=24), shadow=('eBody',))
model.add('gQuill', *feather([o + v3(0, 0, -.40), o + v3(0, .012, -.26), o + v3(0, .010, -.12), o + v3(0, 0, -.01)][::-1], .060, 'accent', 'haR', up=(1, 0, 0)),
          tube([(*(o + v3(0, 0, -.06)), .0130, .0130), (*(o + v3(0, 0, .46)), .0125, .0125)], 9, 5, 'wood', up=(0, 1, 0), weights=rigid('haR'), line=.7, low=30),
          tube([(*(o + v3(0, 0, .44)), .0170, .0170), (*(o + v3(0, 0, .49)), .0200, .0150), (*(o + v3(0, 0, .60)), .0030, .0030)], 9, 7, 'metal', up=(0, 1, 0), weights=rigid('haR'), line=.7, low=36),
          ball(o + v3(0, 0, .595), .011, 'ink', 8, 6, weights=rigid('haR'), line=.6, low=16))

# ---- the cloaks, on their own two bones: long (also a house's, its band drawn by surface.ts), ragged, short ----
cy, clow = J['cape'][1] + .012, (.20)


def cloak(u, q, clow=clow, torn=0.0):
    a = pi * (.36 + 1.28 * u)
    y = cy - q * (cy - clow)
    flare = ss(0, .18, q)
    w = (.095 + .105 * flare + .085 * q) * (1)
    d = (.078 + .055 * flare + .115 * q) * (1)
    g = 1 + .055 * q * math.cos(u * 2 * pi * 4.5 + .4)
    front = max(math.cos(a), 0)
    y += torn * ss(.55, 1, q) * (1 + .5 * math.sin(u * 21)) * abs(((u * 9) % 1) * 2 - 1)
    return v3(math.sin(a) * w * g, y + .012 * math.cos(u * 2 * pi * 4.5) * q, math.cos(a) * d * g * (1 - .35 * front) - .02 * q - .006)


def cloak_w(p):
    k = ss(.24, -.22, p[:, 1] - J['cape2'][1])
    u = ss(J['cape'][1] - .10, J['cape'][1] - .01, p[:, 1])
    return [('chest', u), ('cape1', (1 - u) * (1 - k)), ('cape2', (1 - u) * k)]


ck = sheet(cloak, 37, 18, .018, 'cloak', weights=cloak_w, coarse=sheet(cloak, 19, 9, .018, 'cloak', weights=cloak_w))
collar = stack([(0, cy - .020, -.004, .124, .104, .106), (0, cy - .002, -.004, .132, .110, .114), (0, cy + .022, -.006, .112, .094, .100), (0, cy + .034, -.006, .088, .074, .084)], 32, 7, 'cloak', weights=rigid('chest'), line=.8)
pin = ball((0, cy - .004, .112), (.020, .020, .011), 'gold', 10, 8, weights=rigid('chest'), line=.6)
model.add('cloak', ck, shadow=('wBody',))
for name, hang, torn, rows in (('cloakShort', .555, 0, 12), ('cloakRag', .17, .085, 18)):
    fn = lambda u, q, hang=hang, torn=torn: cloak(u, q, hang, torn)
    model.add(name, sheet(fn, 37, rows, .018, 'cloak', weights=cloak_w, coarse=sheet(fn, 19, rows // 2, .018, 'cloak', weights=cloak_w)), shadow=('wBody',))
model.add('cloakTop', collar, pin, shadow=('wBody',))

model.write(path)
