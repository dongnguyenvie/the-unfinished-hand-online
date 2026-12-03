# The Overdrawn Colossus (Gã Khổng Lồ Vẽ Quá Tay): drawn too large for the page, so it was drawn off the edge.
# From the Golem Knight of Q2DENJINDREW (OpenGameArt, CC0 1.0): its faceted trunk, visor, pauldron, palm, pillar leg, ankle and boot.
# Ours: the proportions (the trunk stands on its head, so what was its skirt is the chest), the pauldrons and the right fist sheared off flat
# where the page ended, the plates drawn again on top, the fingers, the inked edges, every clip.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

OUT = sys.argv[sys.argv.index('--') + 1]
FAR = os.environ.get('LEVEL2') == '1'                                   # bakes level 2 in level 1's place (lib.py has two levels)
src = Source('overdrawn_colossus')
SLATE, RUST, CUT, INK, MUSTARD, PALE = range(6)
EDGE = .015                                                             # an inked edge is a bevel this far in (4 cm at the game's scale of 2.8)
SIDE = dict(L=1, R=-1)
J = dict(hips=(0, .84, -.02), torso=(0, 1.00, -.03), head=(0, 1.70, .26), plate=(0, 1.40, .30),
         padL=(.64, 1.78, -.02), uaL=(.74, 1.74, -.01), laL=(.82, 1.20, -.01), fsL=(.84, .74, .02),
         padR=(-.66, 1.80, -.02), uaR=(-.76, 1.74, -.01), laR=(-.86, 1.18, -.01), fsR=(-.88, .68, .02),
         ulL=(.27, .80, -.02), llL=(.29, .46, .00), ftL=(.30, .14, -.03), ulR=(-.27, .80, -.02), llR=(-.29, .46, .00), ftR=(-.30, .14, -.03))
P = dict(hips='', torso='hips', head='torso', plate='torso')
for s in 'LR':
    P.update({'pad' + s: 'torso', 'ua' + s: 'torso', 'la' + s: 'ua' + s, 'fs' + s: 'la' + s, 'ul' + s: 'hips', 'll' + s: 'ul' + s, 'ft' + s: 'll' + s})
p = {n: Part(n, P[n], J[n]) for n in J}


# ---- shapes ----
def box(lo, hi, top=(1, 1), shift=(0, 0)):
    """A slab from `lo` to `hi`, its upper face scaled (x, z) and shifted: (verts, polygons)."""
    c, h = (V(lo) + V(hi)) / 2, (V(hi) - V(lo)) / 2
    vs = []
    for y in (-1, 1):
        k = top if y > 0 else (1, 1)
        o = shift if y > 0 else (0, 0)
        vs += [c + V((x * h.x * k[0] + o[0], y * h.y, z * h.z * k[1] + o[1])) for x, z in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    return vs, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)]


def piece(name, lo, hi, turn=None, mirror=False):
    """A piece of the golem, stretched to fill `lo` to `hi`."""
    vs, f, _ = src.pieces[name]
    vs = [turn @ v if turn else v.copy() for v in vs]
    if mirror:
        vs = [V((-v.x, v.y, v.z)) for v in vs]
        f = [f[i + k] for i in range(0, len(f), 3) for k in (0, 2, 1)]
    a = V([min(v[k] for v in vs) for k in range(3)])
    b = V([max(v[k] for v in vs) for k in range(3)])
    return [V([lo[k] + (v[k] - a[k]) / (b[k] - a[k]) * (hi[k] - lo[k]) for k in range(3)]) for v in vs], [tuple(f[i:i + 3]) for i in range(0, len(f), 3)]


def add(name, shape, mat, cuts=(), edge=EDGE, weld=.012, paint=None, low=True, sharp=24, turn=None):
    """A shape onto a part, in figure space: sheared off flat at `cuts` (point, outward normal), its hard edges bevelled and the bevels inked.
    Level 1 is the same shape without the bevels; low=False: nothing there."""
    vs, fs = shape
    part = p[name]
    bm = bmesh.new()
    bv = [bm.verts.new(turn @ v if turn else v) for v in vs]
    for f in fs:
        try:
            bm.faces.new([bv[i] for i in f])
        except ValueError:
            pass
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=weld)
    bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    for f in bm.faces:
        f.material_index = mat
    for at, n in cuts:
        bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], dist=1e-5, plane_co=at, plane_no=n, clear_outer=True)
        rim = [e for e in bm.edges if e.is_boundary]
        for f in bmesh.ops.holes_fill(bm, edges=rim, sides=0)['faces']:
            f.material_index = CUT
            if f.normal.dot(V(n)) < 0:
                f.normal_flip()
    bmesh.ops.dissolve_limit(bm, angle_limit=math.radians(5), verts=bm.verts[:], edges=bm.edges[:], delimit={'MATERIAL'})
    if paint:
        for f in bm.faces:
            f.material_index = paint(f.calc_center_median(), f.normal, f.material_index)

    def put(mode):
        t = bm.copy()
        bmesh.ops.triangulate(t, faces=t.faces[:])
        t.verts.index_update()
        part.mode = mode
        ms = [f.material_index for f in t.faces]
        part.add([v.co - part.joint for v in t.verts], [tuple(v.index for v in f.verts) for f in t.faces], lambda i: ms[i])
        part.mode = 2
        t.free()
    if low:
        put(1)
    if edge:
        hard = [e for e in bm.edges if e.is_manifold and e.calc_face_angle(0) > math.radians(sharp)]
        bmesh.ops.bevel(bm, geom=hard, offset=edge, offset_type='OFFSET', segments=1, profile=.5, affect='EDGES', clamp_overlap=True, material=INK)
        bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=2e-3)
    put(0)
    bm.free()


FLIP = Quaternion(Z, math.pi) @ Quaternion(Y, math.pi)                  # head over heels, the face still forward
# The trunk, standing on its head: the skirt is now the shoulders.
add('torso', piece('body', (-.60, .86, -.40), (.60, 1.98, .34), Quaternion(Z, math.pi)), SLATE, weld=.03)
add('hips', box((-.30, .70, -.22), (.30, .98, .20), (1.15, 1.1)), SLATE)
add('hips', piece('groin', (-.36, .58, -.27), (.36, .96, .27)), RUST, weld=.02)

# The head: a visor, low between the shoulders, with a brow drawn on twice.
add('head', piece('head', (-.17, 1.56, .14), (.17, 1.98, .62)), SLATE, weld=.02, edge=.010)
add('head', box((-.125, 1.66, .30), (.125, 1.80, .53)), INK, edge=0)
add('head', box((-.22, 1.80, .34), (.20, 1.90, .66), (.9, .86), (0, -.03)), RUST, edge=.010)
for x, w in ((-.064, .032), (.064, .032)):
    add('head', box((x - w, 1.705, .50), (x + w, 1.755, .545)), PALE, edge=0)

# The chest, drawn again bigger: two plates over the slate, neither of them where the first one was.
add('plate', box((-.43, 1.24, .20), (.33, 1.60, .42), (1.10, .92), (0, .03)), RUST)
add('plate', box((-.28, 1.06, .18), (.42, 1.32, .37), (1.06, 1), (.02, .05)), RUST, turn=None)

# The pauldrons: huge, square, and cut off flat where the page ended. The right one is the bigger.
add('padL', piece('shoulder', (.34, 1.46, -.42), (1.36, 2.52, .42)), RUST, weld=.03, cuts=[((1.06, 0, 0), (1, 0, 0)), ((0, 2.18, 0), (-.10, 1, 0))])
add('padR', piece('shoulder', (-1.50, 1.42, -.46), (-.34, 2.72, .46), mirror=True), RUST, weld=.03, cuts=[((-1.16, 0, 0), (-1, 0, 0)), ((0, 2.27, 0), (.10, 1, 0))])
# The nick: a scrape over the left collarbone, down to the first draft's mustard.
add('torso', box((.30, 1.90, .02), (.56, 2.06, .36), (.8, .7)), MUSTARD, edge=0)

for s in 'LR':
    k, m = SIDE[s], s == 'R'
    X0 = lambda x, w: (min(k * (x - w), k * (x + w)), max(k * (x - w), k * (x + w)))
    def put(part, name, x, w, y0, y1, z0, z1, mat, **a):
        lo, hi = X0(x, w)
        add(part, piece(name, (lo, y0, z0), (hi, y1, z1), mirror=m), mat, **a)
    # arms
    put('ua' + s, 'leg', .78, .15, 1.10, 1.84, -.16, .15, SLATE, weld=.02)
    r = .24 if m else .18
    e, w = J['la' + s][1], J['fs' + s][1]
    put('la' + s, 'hand', .845, r, w - .04, e + .10, -r, r * .95, RUST if m else SLATE, weld=.02)
    # the fist: the golem's palm, and fingers of our own
    h = .27 if m else .19                                               # half as wide as deep
    x, y, z = J['fs' + s]
    put('fs' + s, 'hand', abs(x), h * .82, y - h * 1.55, y + .04, z - h * .95, z + h * .55, SLATE, weld=.02)
    f = h * 2 / 4
    out = [((-1.12, 0, 0), (-1, 0, 0))] if m else []
    for i in range(4):
        a = z - h + i * f
        drop = (0, .03, .035, .01)[i] * h / .2
        # knuckles: across the bottom, over the outer side and curled in
        add('fs' + s, box(((x - h * .95) if not m else x - h * 1.25, y - h * 1.72 - drop, a + .008), ((x + h * 1.25) if not m else x + h * .95, y - h * .75, a + f - .008), (.94, .9)), RUST if m else SLATE, edge=.010, cuts=out)
    add('fs' + s, box((x - k * h * 1.05 - .05, y - h * 1.25, z + h * .25), (x - k * h * 1.05 + .06, y - h * .35, z + h * 1.05)), SLATE, edge=.010)
    # legs
    put('ul' + s, 'leg', .27, .17, .40, .90, -.19, .16, SLATE, weld=.02)
    put('ll' + s, 'leg', .295, .16, .14, .54, -.17, .15, SLATE, weld=.02)
    put('ll' + s, 'ankle', .30, .185, .14, .30, -.20, .17, RUST, weld=.03)
    put('ft' + s, 'foot', .30, .19, 0, .22, -.24, .36, SLATE, weld=.02)

parts = [p[n] for n in J]

# ---- motion ----
TAU = 2 * math.pi
HEEL, TOE = V((0, -.14, -.20)), V((0, -.14, .36))
HIPS = V((0, .79, -.04))
STOOP = Quaternion(X, .20)
HANG = dict(L=V((.92, .72, .24)), R=V((-.98, .66, .22)))                # the wrists at rest
FEET = dict(L=(.33, .06), R=(-.33, -.10))
stand = {s: (x, z, 0, 0, SIDE[s] * .26) for s, (x, z) in FEET.items()}
worst = {}


def clamp01(x):
    return min(max(x, 0), 1)


def key(root, hips, torso, head, hands, feet, elbow=None, fist=None):
    """Body from its turns, then hands and feet by IK. hands {side: wrist}, feet {side: (x, z, y, pitch, yaw)}, fist {side: (turn, how much of it)}."""
    turn = {n: torso for n in J}
    turn['hips'] = hips
    turn['head'] = head @ torso
    k = fk(parts, turn, root)
    miss = 0
    for s, (x, z, y, pitch, yaw) in feet.items():
        q = Quaternion(Y, yaw) @ Quaternion(X, pitch)
        pivot = TOE if pitch > 0 else HEEL
        ankle = V((x, .14 + y, z)) + Quaternion(Y, yaw) @ pivot - q @ pivot
        k['ft' + s] = (q, ankle)
        miss = max(miss, leg(k, p, 'ul' + s, 'll' + s, 'ft' + s, ankle, hips @ V((SIDE[s] * .35, .1, 1)), hips @ X))
    for s, at in hands.items():
        pole = (elbow or {}).get(s) or V((SIDE[s] * .9, .05, -.7))
        miss = max(miss, leg(k, p, 'ua' + s, 'la' + s, 'fs' + s, at, torso @ pole, torso @ X))
        q = k['la' + s][0]
        if fist and s in fist:
            f, w = fist[s]
            q = q.slerp(f if q.dot(f) > 0 else -f, w)
        k['fs' + s] = (q, k['fs' + s][1])
        # The pauldron rides up as the arm is raised, sideways or forward, so the arm never goes through it.
        d = torso.conjugated() @ (k['la' + s][1] - k['ua' + s][1]).normalized()
        up = smooth(-.65, .9, d.y)
        k['pad' + s] = (torso @ Quaternion(Z, SIDE[s] * .62 * up) @ Quaternion(X, -.25 * smooth(.2, 1, d.z)), k['pad' + s][1] + torso @ V((-SIDE[s] * .05 * up, .12 * up, -.02 * up)))
    return k, miss


def build(name, seconds, n, loop, f, stride=0):
    keys = []
    for i in range(n):
        k, m = f(i / n if loop else i / (n - 1))
        worst[name] = max(worst.get(name, 0), m)
        keys.append(k)
    return dict(name=name, seconds=seconds, loop=loop, stride=stride, keys=keys)


def mix(a, b, t):
    return a.lerp(b, t)


def track(t, *pts):
    """Eased through (time, place) points."""
    for (a, x), (b, y) in zip(pts, pts[1:]):
        if t <= b:
            return mix(x, y, smooth(a, b, t)) if hasattr(x, 'lerp') else x + (y - x) * smooth(a, b, t)
    return pts[-1][1]


def idle(t):
    b = math.sin(TAU * t)
    look = math.sin(TAU * (t - .2))
    return key(HIPS + V((0, .012 * b, 0)), Quaternion(), Quaternion(X, .025 * b) @ STOOP, Quaternion(Y, .22 * look) @ Quaternion(X, -.12 - .04 * b),
               dict(L=HANG['L'] + V((.015 * b, .025 * b, 0)), R=HANG['R'] + V((-.01 * b, .018 * b, 0))), stand)

# A door frame on the march: the weight falls from one pillar to the other, the big fist swings late.
STRIDE, DUTY = .92, .62
def walk(t):
    sway = math.sin(TAU * (t - .06))
    bob = math.cos(2 * TAU * (t - .07))
    feet = {}
    for s, off in (('L', 0), ('R', .5)):
        u = (t + off) % 1
        z, y = step(u, DUTY, STRIDE * DUTY, .15)
        pitch = -.20 * (1 - smooth(0, .10, u)) + .34 * smooth(DUTY * .55, DUTY, u) * (1 - smooth(DUTY, DUTY + .2, u)) - .20 * smooth(.84, 1, u)
        feet[s] = (SIDE[s] * .29, z - .04, y, pitch, SIDE[s] * .10)
    swing = math.cos(TAU * (t - .06))
    late = math.cos(TAU * (t - .13))
    hands = dict(L=V((.94, .74 + .03 * abs(swing), .20 - .30 * swing)), R=V((-1.00, .68 + .03 * abs(late), .20 + .26 * late)))
    return key(HIPS + V((.075 * sway, -.035 - .028 * bob, .02)), Quaternion(Y, -.08 * swing) @ Quaternion(Z, -.06 * sway),
               Quaternion(Y, .15 * swing) @ Quaternion(Z, -.10 * sway) @ Quaternion(X, .26 + .03 * bob), Quaternion(Y, -.13 * swing) @ Quaternion(X, -.18), hands, feet)

# Margin Hook: the right fist low and back behind the hip, the shoulder hunched forward, then flat across in front, at half of the clip.
def attack(t):
    wind = smooth(0, .24, t) * (1 - smooth(.37, .50, t))
    cut = smooth(.36, .64, t)                                           # the sweep's way, the hit in its middle
    back = smooth(.72, 1, t)
    go = smooth(.36, .46, t) * (1 - back)
    shake = math.sin(t * 130) * .010 * smooth(.20, .26, t) * (1 - smooth(.33, .37, t))
    a = math.radians(-128 + 210 * cut)                                  # round him, from the front towards his left
    sweep = V((math.sin(a) * 1.12 - .12, .86 - .10 * math.sin(math.pi * cut), math.cos(a) * 1.18))
    BACK = V((-1.02, .62, -.72))
    if t < .36:
        R = track(t, (0, HANG['R']), (.24, BACK), (.36, BACK)) + V((shake, shake, 0))
    elif t < .72:
        R = mix(BACK, sweep, smooth(.36, .42, t))
    else:
        R = mix(sweep, HANG['R'], back) + V((0, 0, .22 * math.sin(math.pi * back)))
    L = track(t, (0, HANG['L']), (.24, V((.80, .98, .62))), (.36, V((.80, .98, .62))), (.52, V((1.10, .92, -.30))), (.72, V((1.10, .90, -.30))), (1, HANG['L']))
    yaw = -.78 * wind + .80 * smooth(.38, .58, t) * (1 - back)
    feet = dict(stand)
    out = smooth(.32, .46, t) * (1 - smooth(.80, .96, t))
    feet['R'] = (-.33, -.10 + .30 * out, .10 * math.sin(math.pi * clamp01((t - .32) / .14)) + .05 * math.sin(math.pi * clamp01((t - .80) / .16)), 0, -.26 + .2 * out)
    feet['L'] = (.33, .06, 0, 0, .26)
    return key(HIPS + V((.02 * wind, -.06 * wind - .09 * go, -.06 * wind + .12 * go)), Quaternion(Y, yaw * .35),
               Quaternion(Y, yaw) @ Quaternion(Z, .12 * wind - .10 * go) @ Quaternion(X, .24 + .16 * wind + .10 * go), Quaternion(Y, -yaw * .7) @ Quaternion(X, -.22 - .10 * wind),
               dict(R=R, L=L), feet, dict(R=V((-.9, .45 * go, -.6 - .3 * go))))

# Doorframe Stamp: 1.2 s with both arms locked overhead as if a lintel lay on them, then both fists flat on the page at half of the clip
# (the moment the game deals the blow), then 1.2 s spent: the shoulders slump, the head hangs.
LINTEL = dict(L=V((.66, 2.50, -.12)), R=V((-.70, 2.56, -.14)))
STAMP = dict(L=V((.44, .33, 1.00)), R=V((-.46, .45, 1.02)))
def slam(t):
    up = smooth(0, .17, t)
    fall = clamp01((t - .435) / .065) ** 1.7
    back = smooth(.74, 1, t)
    jolt = math.exp(-max(t - .5, 0) * 26) * math.sin(max(t - .5, 0) * 90) * .07 if t > .5 else 0
    push = smooth(.17, .42, t) * (1 - fall)                             # he leans on the lintel harder and harder
    shake = math.sin(t * 210) * .010 * push
    rear, bend = up * (1 - fall), fall * (1 - back)
    slump = smooth(.56, .70, t) * (1 - back)
    hands = {}
    for s in 'LR':
        a, u, h = HANG[s], LINTEL[s], STAMP[s]
        if t < .435:
            q = mix(a, V((SIDE[s] * 1.5, 1.7, .40)), up).lerp(mix(V((SIDE[s] * 1.5, 1.7, .40)), u, up), up) + V((shake, .04 * push, shake))
        elif t < .74:
            c = V((u.x, 2.2, 1.25))
            q = mix(mix(u, c, fall), mix(c, h, fall), fall) + V((0, max(jolt, 0), 0)) + V((SIDE[s] * .05, 0, -.06)) * slump
        else:
            q = mix(h + V((SIDE[s] * .05, 0, -.06)), a, back) + V((SIDE[s] * .12, .06, .05)) * math.sin(math.pi * back)
        hands[s] = q
    flat = smooth(.47, .50, t) * (1 - smooth(.72, .86, t))
    fist = {s: (Quaternion(Y, SIDE[s] * .25), flat) for s in 'LR'}
    lint = smooth(.10, .2, t) * (1 - smooth(.43, .46, t))
    if lint:
        fist = {s: (Quaternion(X, -math.pi * .98) @ Quaternion(Y, 0), lint * .0) for s in 'LR'}
    feet = {s: (stand[s][0] * 1.08, stand[s][1] * .6, 0, 0, stand[s][4]) for s in 'LR'}
    over = {s: V((SIDE[s], .1, .2)).lerp(V((SIDE[s] * .9, .05, -.7)), 1 - rear) for s in 'LR'}
    return key(HIPS + V((0, .03 * up * (1 - fall) - .05 * push - .19 * bend - abs(jolt) * .5, -.13 * rear + .20 * bend)), Quaternion(X, -.12 * rear + .28 * bend),
               Quaternion(X, .20 - .46 * rear - .06 * push + .74 * bend + .10 * slump + jolt), Quaternion(X, .10 * rear - .62 * bend + .85 * slump), hands, feet, over, fist)

# The Bull-Rush in three: the brace (0.85 s), a run that loops, and the winded stop (1.3 s).
def lowered(t):
    """The charging body: the left shoulder down and forward, the nick with it."""
    return Quaternion(Y, -.50 * t) @ Quaternion(Z, -.34 * t) @ Quaternion(X, .20 + .48 * t)
def brace(t):
    d = smooth(0, .40, t)
    s1 = math.sin(math.pi * clamp01((t - .34) / .50))                   # the right heel scrapes back, once
    s2 = smooth(.40, .70, t)
    feet = dict(L=(.35, .06 + .16 * d, 0, 0, .14), R=(-.36, -.10 - .18 * d - .16 * s2, 0, .30 * d + .2 * s1, -.30))
    coil = smooth(.70, 1, t)
    return key(HIPS + V((.04 * d, -.16 * d - .03 * coil, -.05 * d - .08 * coil)), Quaternion(Y, -.15 * d) @ Quaternion(X, .18 * d), lowered(d),
               Quaternion(Y, .42 * d) @ Quaternion(X, -.55 * d), dict(L=mix(HANG['L'], V((.58, .60, .78)), d), R=mix(HANG['R'], V((-1.06, .72, -.50)), d) + V((0, 0, -.05 * coil))), feet)

RUN, RDUTY = 4.0 / 2.8, .36                                             # 4 m a cycle in the game: three cycles in its 12 m
def rush(t):
    sw = math.cos(TAU * (t - .02))
    bob = math.cos(2 * TAU * (t - .10))
    feet = {}
    for s, off in (('L', 0), ('R', .5)):
        u = (t + off) % 1
        z, y = step(u, RDUTY, RUN * RDUTY, .24)
        pitch = .62 * smooth(RDUTY * .4, RDUTY, u) * (1 - smooth(.60, .85, u)) - .12 * smooth(.88, 1, u)
        feet[s] = (SIDE[s] * .27, z - .08, y, pitch, SIDE[s] * .06)
    return key(HIPS + V((0, -.12 - .035 * bob, 0)), Quaternion(Y, -.15) @ Quaternion(X, .22), Quaternion(Y, .10 * sw) @ lowered(1) @ Quaternion(X, .04 * bob), Quaternion(Y, .42) @ Quaternion(X, -.55),
               dict(L=V((.58, .66 + .03 * bob, .80)), R=V((-1.06, .76, -.34 + .26 * sw))), feet)

KNEE = dict(L=V((.46, .64, .52)), R=V((-.50, .68, .50)))
def winded(t):
    stop = smooth(0, .16, t)
    up = smooth(.84, 1, t)
    d = stop * (1 - up)
    puff = math.sin(TAU * 2.5 * max(t - .16, 0)) * d
    skid = (1 - smooth(0, .14, t))
    feet = dict(L=(.37, .16, 0, -.20 * skid, .22), R=(-.37, -.06, 0, .25 * skid, -.30))
    b = lowered(1 - stop).slerp(Quaternion(X, .20 + .58 * d + .05 * puff), stop)
    hands = {s: track(t, (0, V((.58, .66, .80)) if s == 'L' else V((-1.06, .76, -.20))), (.20, KNEE[s]), (.84, KNEE[s]), (1, HANG[s])) + V((0, .015 * puff, 0)) for s in 'LR'}
    return key(HIPS + V((0, -.12 * max(d, skid) + .015 * puff, -.10 * d - .06 * skid)), Quaternion(X, .20 * max(d, skid)), b, Quaternion(X, .28 * d - .05 * puff) @ Quaternion(Y, .42 * skid), hands, feet)

# At 55 %: the left hand rips outward across the chest.
def rip(t):
    grab = smooth(0, .30, t)
    tear = smooth(.36, .56, t)
    back = smooth(.74, 1, t)
    yaw = -.42 * grab * (1 - tear) + .62 * tear * (1 - back)
    L = track(t, (0, HANG['L']), (.30, V((-.24, 1.36, .98))), (.36, V((-.24, 1.36, .98))), (.56, V((1.48, 1.58, .42))), (.74, V((1.48, 1.54, .36))), (1, HANG['L']))
    return key(HIPS + V((0, -.05 * grab * (1 - back), 0)), Quaternion(Y, yaw * .25), Quaternion(Y, yaw) @ Quaternion(X, .24 - .20 * tear * (1 - back)), Quaternion(Y, -yaw * .4) @ Quaternion(X, -.16),
               dict(L=L, R=HANG['R'] + V((-.10, .12, -.20)) * (tear * (1 - back))), stand, dict(L=V((.9, .1 + .6 * grab * (1 - back), -.5))))

# At 25 %: one foot goes up and down, once, at half of the clip.
def stomp(t):
    up = smooth(0, .34, t) * (1 - clamp01((t - .40) / .10) ** 2)
    hit = smooth(.46, .52, t) * (1 - smooth(.66, 1, t))
    jolt = math.exp(-max(t - .5, 0) * 16) * math.sin(max(t - .5, 0) * 55) * .05 if t > .5 else 0
    feet = dict(L=(.33, .06 + .10 * smooth(.2, .5, t) * (1 - smooth(.75, 1, t)), .44 * up + (.04 * math.sin(math.pi * clamp01((t - .75) / .25))), -.25 * up, .22), R=stand['R'])
    return key(HIPS + V((-.16 * up, .02 * up - .10 * hit - abs(jolt), 0)), Quaternion(Z, .10 * up), Quaternion(Z, .18 * up) @ Quaternion(X, .16 - .10 * up + .26 * hit + jolt), Quaternion(X, -.12 * hit),
               dict(L=HANG['L'] + V((.22, .30, .05)) * up + V((.10, .05, .0)) * hit, R=HANG['R'] + V((-.14, .22, .05)) * up + V((-.10, .05, 0)) * hit), feet)


def hurt(t):
    h = math.exp(-2.8 * t) * smooth(-.04, .14, t) * (1 - smooth(.72, 1, t)) * 1.25
    return key(HIPS + V((.02 * h, -.04 * h, -.10 * h)), Quaternion(X, -.08 * h), Quaternion(Y, -.38 * h) @ Quaternion(Z, -.10 * h) @ Quaternion(X, .20 - .32 * h), Quaternion(X, -.22 * h) @ Quaternion(Y, .30 * h),
               dict(L=HANG['L'] + V((.16, .36, .06)) * h, R=HANG['R'] + V((-.08, .10, -.16)) * h), stand)

# Folded Back: the knees go, the pauldrons and arms come off, and everything is pressed flat on the page as if a heavy book shut on it. Flat by
# half of the clip (0.4 s: the life of a corpse). What is thicker than a sheet goes into the page: the ground hides it.
FLAT = {}
def lay(name, x, z, yaw, axis, top):
    """`name` lies at (x, z) with its own `axis` up and `top` of it above the page."""
    up = V(axis).normalized()
    q = Quaternion(Y, yaw) @ up.rotation_difference(Y)
    c = sum((v for v in p[name].verts), V((0, 0, 0))) / len(p[name].verts)
    r = [q @ (v - c) for v in p[name].verts]
    FLAT[name] = (q, V((x, top - max(v.y for v in r), z)) - q @ c)
lay('hips', 0, -.42, 0, (0, 0, 1), .10)
lay('torso', 0, .10, 0, (0, 0, -1), .14)
lay('plate', .06, .22, .18, (0, 0, 1), .20)
lay('head', .05, 1.02, .30, (0, 0, -1), .14)
lay('padL', 1.02, .62, -.35, (1, 0, 0), .13)
lay('padR', -1.10, .58, .40, (-1, 0, 0), .15)
lay('uaL', 1.06, -.06, .55, (0, 0, 1), .10)
lay('laL', 1.34, -.46, .75, (0, 0, 1), .11)
lay('fsL', 1.60, -.02, .30, (0, 0, 1), .12)
lay('uaR', -1.08, -.10, -.50, (0, 0, 1), .10)
lay('laR', -1.36, -.52, -.80, (0, 0, 1), .13)
lay('fsR', -1.66, .06, -.35, (0, 0, 1), .15)
for s in 'LR':
    k = SIDE[s]
    lay('ul' + s, k * .34, -.72, k * .25, (0, 0, 1), .09)
    lay('ll' + s, k * .46, -1.08, k * .30, (0, 0, 1), .10)
    lay('ft' + s, k * .60, -1.42, k * .45, (0, 1, 0), .09)
def death(t):
    sag = smooth(0, .22, t)
    k, m = key(HIPS + V((0, -.34 * sag, -.02)), Quaternion(X, .10 * sag), Quaternion(X, .20 + .34 * sag), Quaternion(X, .30 * sag), {s: HANG[s] + V((SIDE[s] * .06, -.22, .16)) * sag for s in 'LR'},
               {s: (x * (1 + .15 * sag), z, 0, .35 * sag, SIDE[s] * .5) for s, (x, z) in FEET.items()})
    for i, n in enumerate(k):
        d = dict(pad=0, ua=.02, la=.03, fs=.04).get(n[:-1], .06)
        w = clamp01((t - .14 - d) / (.34 - d)) ** 1.9                   # a press coming down: slow, then shut
        q, o = k[n]
        f, at = FLAT[n]
        f = f if q.dot(f) > 0 else -f
        out = math.sin(math.pi * clamp01(w)) * .10
        k[n] = (q.slerp(f, smooth(0, .9, w)), mix(o, at, w) + V((0, out, 0)))
    return k, m


clips = [build('idle', 3.2, 8, True, idle), build('walk', 1.55, 16, True, walk, STRIDE), build('attack', 1.3, 21, False, attack), build('slam', 2.4, 33, False, slam),
         build('brace', .85, 9, False, brace), build('rush', .286, 12, True, rush, RUN), build('winded', 1.3, 14, False, winded), build('rip', .9, 12, False, rip), build('stomp', .8, 13, False, stomp),
         build('hurt', .5, 7, False, hurt), build('death', .8, 17, False, death)]
drift = {c['name'] + s: slide(c, [('ft' + s, (0, -.14, .05), lambda t, o=o, a=a, b=b: a < (t + o) % 1 < b)]) for c, a, b in ((clips[1], .11, .32), (clips[5], .02, .14)) for s, o in (('L', 0), ('R', .5))}
low = {c['name']: round(1000 * min((k[q.name][1] + k[q.name][0] @ v).y for k in c['keys'] for q in parts for v in q.verts)) for c in clips[:-1]}
size = {c['name']: round(max(math.hypot(w.x, w.z) for k in c['keys'] for q in parts for w in [k[q.name][1] + k[q.name][0] @ v for v in q.verts]), 2) for c in clips}
fists = {c['name']: [round(x, 2) for x in max(((q[1] + q[0] @ V((0, -.3, 0))) for k in c['keys'] for q in [k['fsR'], k['fsL']]), key=lambda w: w.z)] for c in clips[2:4]}
info = dict(title='Overdrawn Colossus', credit=src.info['credit'], materials=['slate', 'sanguine', 'cut edge', 'ink', 'mustard', 'paper'],
            bounds={c['name']: bounds(parts, [c], ()) for c in clips}, across=size)
for c in clips:                                                         # the game's walk counts metres of the world, so the file has them at scale 2.8
    c['stride'] = round(c['stride'] * 2.8, 3)
name = 'overdrawn_colossus'
export(name, parts, clips, info, f'{OUT}/{name}.json')
save_blend(parts, clips, [('slate', (.29, .30, .37)), ('sanguine', (.70, .29, .20)), ('cut', (.95, .92, .84)), ('ink', (.03, .03, .05)), ('mustard', (.89, .69, .19)), ('paper', (.95, .92, .84))], f'{OUT}/{name}.blend')
tri = {q.name: [sum(t[5] == l for t in q.tris) for l in (0, 1)] for q in parts}
print('REACH missed (mm)', {k: round(v * 1000, 1) for k, v in worst.items()}, 'SLIDE (mm)', {k: round(v * 1000, 1) for k, v in drift.items()}, 'lowest (mm)', low, 'across', size, 'fists', fists, 'TRIS', tri,
      'BOUNDS', info['bounds'], 'all', [sum(x[l] for x in tri.values()) for l in (0, 1)])
