# Blot-Ogre (Khổng Lồ Vết Mực): too much ink in one place, shaped into shoulders and a bad temper.
# From the Yeti of Quaternius' Ultimate Monsters (CC0 1.0): trunk, legs, feet and upper limbs, and the sway of its idle, walk and hit.
# Ours: the proportions (hump, tiny head, one club arm), the slabs of cross-hatching laid over it like a flat brush's strokes, the fists, the
# drips, every path of hand and foot, the slam, and the blot it sinks into.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

OUT = sys.argv[sys.argv.index('--') + 1]
src = Source('blot_ogre')
BODY, PALE, MID, INK, SEAL, PAPER = range(6)
LOBES = 6
J = dict(hips=(0, .80, -.06), torso=(0, 1.02, -.04), head=(.04, 1.50, .70), uaL=(.60, 1.50, .06), laL=(.60, 1.04, .06), uaR=(-.66, 1.60, .04), laR=(-.66, 1.02, .04),
         ulL=(.27, .76, -.06), llL=(.27, .43, -.03), ftL=(.27, .11, -.07), ulR=(-.27, .76, -.06), llR=(-.27, .43, -.03), ftR=(-.27, .11, -.07))
P = dict(hips='', torso='hips', head='torso', uaL='torso', laL='uaL', uaR='torso', laR='uaR', ulL='hips', llL='ulL', ftL='llL', ulR='hips', llR='ulR', ftR='llR')
for i in range(LOBES):
    J[f'b{i}'], P[f'b{i}'] = (0, 1.40, -.05), 'torso'
p = {n: Part(n, P[n], J[n]) for n in J}
LEAD = dict(hips='Hips', torso='Torso')
for s in 'LR':
    LEAD.update({'ua' + s: 'UpperArm.' + s, 'la' + s: 'LowerArm.' + s, 'ul' + s: 'UpperLeg.' + s, 'll' + s: 'LowerLeg.' + s, 'ft' + s: 'Foot.' + s})

# ---- the yeti's limbs, in our proportions; its arms are turned from a T to hang down ----
SC = dict(hips=(.86, .62, .84), torso=(.92, .60, .90), uaL=(.95, .60, .95), laL=(.95, .60, .95), uaR=(1.15, .74, 1.15), laR=(1.35, .86, 1.35),
          ulL=(.82, .78, .80), ulR=(.82, .78, .80), llL=(1.10, .70, 1.05), llR=(1.10, .70, 1.05), ftL=(1.15, .92, 1.05), ftR=(1.15, .92, 1.05))
LEVEL1 = dict(hips=32, uaL=20, laL=22, uaR=22, laR=30, ulL=20, ulR=20, llL=22, llR=22, ftL=20, ftR=20)
LEVEL0 = dict(hips=90, torso=170, uaL=56, laL=56, uaR=64, laR=90, ulL=56, ulR=56, llL=60, llR=60, ftL=50, ftR=50)
for n, (vs, f, m) in src.pieces.items():
    o, s = src.joints[LEAD[n]], SC[n]
    if n == 'torso':
        o = V((0, 1.50, -.27))
    L = []
    for v in vs:
        d = v - o
        if n[1:] == 'aR':
            d = V((-d.y, d.x, d.z))
        elif n[1:] == 'aL':
            d = V((d.y, -d.x, d.z))
        if n == 'torso':
            d.y = min(d.y, .62)
        L.append(V((d.x * s[0], d.y * s[1], d.z * s[2])) * (1 + .12 * noise.noise(v * 1.7 + V((3, 1, 2)))))
    p[n].mode = 3 if n == 'torso' else 2                                # far away the hump below stands for the whole trunk
    p[n].add(L, [f[i:i + 3] for i in range(0, len(f), 3)], BODY, lambda i, m=m: not m[i])
    p[n].mode = 2
    p[n].level1 = LEVEL1.get(n, 60)
    p[n].level0 = LEVEL0[n]

# ---- masses of ink ----
Part.fine = .64
t, h = p['torso'], p['head']
HUMP, HR = V((-.06, .45, -.10)), V((.70, .50, .50))                     # the hump: high on the club's side, the head is under it
t.ball(HUMP, HR, BODY, 18, 11, .10, low=(8, 5))
t.ball((0, .06, .02), (.56, .34, .42), BODY, 14, 8, .12, low=(7, 3))
for s, a, r in (('R', (0, .02, 0), (.29, .31, .30)), ('L', (0, 0, 0), (.21, .22, .22))):
    p['ua' + s].ball(a, r, BODY, 12, 8, .15, low=(6, 4))
CLUB, FIST = V((0, -.82, .02)), V((0, -.46, .02))                       # the middles of the fists, in the forearms
CR, FR = .43, .21
c, l = p['laR'], p['laL']
c.ball((0, -.38, 0), (.25, .34, .25), BODY, 12, 8, .18, low=None)
c.ball(CLUB, (CR, CR * .95, CR), INK, 16, 10, .16, low=(7, 5))
c.ball(CLUB + V((-.18, .20, .14)), (.24, .22, .24), BODY, 10, 7, .2, low=None)
l.ball(FIST, (FR, FR * .95, FR), INK, 12, 8, .14, low=(6, 4))


def slab(part, at, n, up, size, mat, seed, th=.075, lift=12, far=True):
    """A stroke of a flat brush laid on the body at `at` (figure space), facing `n`: square where it starts, ragged where it ends, its end off the skin."""
    r = random.Random(seed)
    n, up = V(n).normalized(), V(up)
    x = up.cross(n).normalized()
    y = n.cross(x)
    q = Quaternion(x, math.radians(lift))                               # the lower end stands out
    n, y = q @ n, q @ y
    f = Matrix((x, y, n)).transposed().to_4x4()
    f.translation = V(at) - part.joint
    w, hh = size
    end = [(w * (1 - i / 2) + (0 if i in (0, 4) else r.uniform(-.03, .03)), -hh * (1 - (.22 if i % 2 else 0)) + r.uniform(-.03, .02)) for i in range(5)]
    out = [(-w * .94, hh), (w * .96, hh * .95)] + end
    rough = lambda: part._prism([(-w * .94, hh), (w * .96, hh * .95), (w, -hh), (0, -hh * .86), (-w, -hh)], th, mat, f)
    part.prism(out, th, mat, f, low=rough if far else None)


def on(c, r, az, el):
    """A place on an ellipsoid and the way it faces: `az` round from the front (z) to +x, `el` up, in degrees."""
    a, e = math.radians(az), math.radians(el)
    d = V((math.cos(e) * math.sin(a), math.sin(e), math.cos(e) * math.cos(a)))
    return V(c) + V((d.x * r[0], d.y * r[1], d.z * r[2])), V((d.x / r[0], d.y / r[1], d.z / r[2])).normalized()

# Shingles over the hump, the lowest row first; every other one pale. The gaps between them are the ink below.
seed = 1
C = HUMP + t.joint
for el, rows, size, grow in ((6, (84, 142, 200, 262), (.31, .31), .045), (44, (52, 122, 192, 262, 326), (.31, .30), .085), (84, (180,), (.33, .31), .105)):
    for i, az in enumerate(rows):
        at, n = on(C, HR + V((grow, grow, grow)), az, el)
        slab(t, at, n, (0, 1, 0) if el < 70 else (.25, 0, 1), size, PALE if el == 84 or (i + (el == 44)) % 2 else MID, seed)
        seed += 1
for x, y, z, w, mat in ((-.28, 1.18, .40, .20, MID), (.27, 1.16, .40, .19, PALE)):     # the chest, either side of the seal
    slab(t, (x, y, z), (x * .7, .05, 1), (0, 1, 0), (w, .22), mat, seed); seed += 1
# The arms: the club's are plates, the other has one.
for part, at, n, size, mat in (('uaR', (-.93, 1.62, .04), (-1, .75, 0), (.25, .26), PALE), ('uaR', (-.74, 1.52, .33), (-.3, .25, 1), (.20, .24), MID), ('uaR', (-.72, 1.52, -.27), (-.2, .25, -1), (.20, .24), MID),
                               ('laR', (-.93, .76, .04), (-1, .15, 0), (.21, .27), MID), ('laR', (-.64, .74, .30), (0, .15, 1), (.21, .25), PALE), ('laR', (-.66, .74, -.24), (0, .15, -1), (.20, .25), PALE),
                               ('uaL', (.80, 1.50, .06), (1, .6, 0), (.18, .20), MID), ('laL', (.80, .84, .06), (1, .1, 0), (.14, .20), PALE),
                               ('ulL', (.30, .64, .20), (.25, 0, 1), (.15, .17), MID), ('ulR', (-.30, .64, .20), (-.25, 0, 1), (.15, .17), PALE)):
    slab(p[part], at, n, (0, 1, 0), size, mat, seed); seed += 1
# Knuckles: paler stumps on the club, so the biggest thing it has does not close up to a black ball.
for i, a in enumerate((-58, -20, 20, 58)):
    a = math.radians(a)
    c.ball(CLUB + V((math.sin(a) * .36, -.10, math.cos(a) * .37)), (.11, .135, .11), PALE if i % 2 else MID, 8, 6, .15, low=(5, 3) if i in (0, 2) else None)
for i, a in enumerate((-35, 5, 45)):
    a = math.radians(a)
    l.ball(FIST + V((math.sin(a) * .17, -.05, math.cos(a) * .17)), (.06, .075, .06), MID, 7, 5, .1, low=(4, 3) if i == 1 else None)
# The shine of wet ink: a stroke of bare paper along the top of each fist.
for part, m, r, w in ((c, CLUB, CR, .050), (l, FIST, FR, .032)):
    for a0, a1, e in ((150, 245, 34), (262, 285, 34)):
        pts = [on(m, (r * 1.02, r * .97, r * 1.02), a0 + (a1 - a0) * i / 4, e)[0] for i in range(5)]
        rad = [w * (.35 + .65 * math.sin(math.pi * (i + .5) / 5)) for i in range(5)]
        part.tube(pts, rad, PAPER, 6, 3 if a0 == 150 else None)
# What has not dried: drips under the club, the belly and the left forearm.
rnd = random.Random(9)
for part, at, n, r, l0, l1 in ((c, CLUB + V((0, -.20, -.06)), 5, .27, .14, .24), (l, FIST + V((0, -.08, 0)), 3, .10, .08, .14), (p['hips'], V((0, -.12, .12)), 5, .24, .14, .26), (t, V((0, .02, -.36)), 4, .26, .16, .28)):
    for i in range(n):
        a = 2 * math.pi * i / n + .4
        b = at + V((math.cos(a) * r, 0, math.sin(a) * r * .8))
        part.shard(b, b + V((0, -rnd.uniform(l0, l1), 0)), .045, INK, side=X, thick=1, low=i % 2 == 0)

# The head: a thumbprint under the hump, all of it brow.
h.tube([(-.03, -.02, -.34), (0, 0, 0)], [.17, .12], BODY, 9, 5)                     # a neck, such as it is
h.ball((0, 0, 0), (.175, .165, .17), PALE, 12, 8, .10, low=(7, 4))
h.ball((0, -.085, .065), (.145, .080, .125), PALE, 10, 6, .1, low=(6, 3))         # a jaw stuck out
for x in (-1, 1):                                                       # one heavy stroke of brow each side, down to the middle
    h.shard((x * .155, .125, .115), (x * .004, .045, .188), .034, INK, side=V((x * .5, 1, .3)), thick=.7)
for x, r in ((-.072, .030), (.076, .026)):
    h.ball((x, .022, .160), (r, r, .02), INK, 8, 5, low=(5, 3))
h.shard((-.10, -.048, .172), (.11, -.056, .172), .015, INK, side=Y, low=True)    # a mouth ruled shut
for x in (-.06, .055):
    h.shard((x, -.05, .172), (x * 1.1, .015, .19), .022, PAPER, side=X, low=None)    # and two teeth over it
t.ball((.0, .08, .42), (.145, .165, .09), SEAL, 12, 8, .22, low=(7, 4))          # mustard: the blot that never dried, what hurts

# The blot: lobes of a splash, folded away in the hump until it dies.
for i in range(LOBES):
    r = random.Random(40 + i)
    b = p[f'b{i}']
    def splash(n, spike):
        o = []
        for k in range(n):
            a = 2 * math.pi * k / n
            o.append((math.cos(a) * .40 * (1 + (spike if k % 2 else -.10) * r.uniform(.5, 1)), math.sin(a) * .40 * (1 + (spike if k % 2 else -.10) * r.uniform(.5, 1))))
        return o
    flat = Matrix(((1, 0, 0, 0), (0, 0, 1, 0), (0, -1, 0, 0), (0, 0, 0, 1)))
    o, o1 = splash(10, .16), splash(7, .08)
    b.prism(o, .07, INK, flat, low=lambda: b._prism(o1, .07, INK, flat))            # thick enough to lie on ground that is not quite even

parts = [p[n] for n in J]

# ---- motion ----
SIDE = dict(L=1, R=-1)
HEEL = V((0, -.11, min(v.z for v in p['ftL'].verts) * .9))
TOE = V((0, -.11, max(v.z for v in p['ftL'].verts) * .9))
HANG = dict(R=V((-1.13, CR - .03, .26)), L=V((.80, .56, .30)))           # where the fists are at rest: the club lies on the page
FEET = dict(L=(.31, .04), R=(-.31, -.10))
DOWN = .055
worst = {}


def pose(clip, t, k, loop=True):
    """The source's sway: turns of the hips and torso, `k` of them."""
    s = src.pose(clip, t, loop)
    return {n: Quaternion().slerp(s[LEAD[n]][0] if s[LEAD[n]][0].w > 0 else -s[LEAD[n]][0], k) for n in ('hips', 'torso')}


def key(root, hips, torso, head, fists, feet, elbow=None):
    """Body from its turns, then hands and feet by IK. fists {side: middle of the fist}, feet {side: (x, z, y, pitch, yaw)}. -> (key, reach missed)"""
    turn = {n: Quaternion() for n in J}
    turn['hips'] = hips
    for n in J:
        if n == 'torso' or P[n] == 'torso':
            turn[n] = torso
    turn['head'] = head @ torso
    k = fk(parts, turn, root)
    miss = 0
    for s, (x, z, y, pitch, yaw) in feet.items():
        q = Quaternion(Y, yaw) @ Quaternion(X, pitch)
        pivot = TOE if pitch > 0 else HEEL
        ankle = V((x, .11 + y, z)) + Quaternion(Y, yaw) @ pivot - q @ pivot
        k['ft' + s] = (q, ankle)
        miss = max(miss, leg(k, p, 'ul' + s, 'll' + s, 'ft' + s, ankle, hips @ V((SIDE[s] * .35, .1, 1)), hips @ X))
    for s, at in fists.items():
        pole = (elbow or {}).get(s) or V((SIDE[s] * .9, .15, -.6))
        miss = max(miss, leg(k, p, 'ua' + s, 'la' + s, CLUB if s == 'R' else FIST, at, torso @ pole, torso @ X))
    return k, miss


def build(name, seconds, n, loop, f, stride=0):
    keys = []
    for i in range(n):
        k, m = f(i / n if loop else i / (n - 1))
        worst[name] = max(worst.get(name, 0), m)
        keys.append(k)
    return dict(name=name, seconds=seconds, loop=loop, stride=stride, keys=keys)


HIPS = V((0, .80 - DOWN, -.04))
STOOP = Quaternion(X, .16)
stand = {s: (x, z, 0, 0, SIDE[s] * .30) for s, (x, z) in FEET.items()}

def idle(t):
    b = math.sin(2 * math.pi * t)
    s = pose('Idle', t, .5)
    return key(HIPS + V((0, .012 * b, 0)), s['hips'], Quaternion(X, .03 * b) @ STOOP @ s['torso'], Quaternion(X, -.10 - .05 * b) @ Quaternion(Y, .10 * math.sin(2 * math.pi * (t - .2))),
               dict(R=HANG['R'], L=HANG['L'] + V((.02 * b, .03 * b, 0))), stand)

# A short, heavy step, and the club behind: it sticks to the page for half of the cycle while he walks on, then he hauls it after him.
STRIDE, DUTY = 1.0, .62
def walk(t):
    w = 2 * math.pi
    s = pose('Walk', t, .35)
    sway = math.sin(w * (t - .06))                                      # over the left foot in the first half
    bob = math.cos(2 * w * (t - .07))
    haul = smooth(.48, .62, t) * (1 - smooth(.80, 1, t))
    feet = {}
    for q, off in (('L', 0), ('R', .5)):
        u = (t + off) % 1
        z, y = step(u, DUTY, STRIDE * DUTY, .13)
        pitch = -.25 * (1 - smooth(0, .10, u)) + .38 * smooth(DUTY * .50, DUTY, u) * (1 - smooth(DUTY, DUTY + .2, u)) - .25 * smooth(.84, 1, u)
        feet[q] = (SIDE[q] * .25, z - .03, y, pitch, SIDE[q] * .14)
    stuck = .46
    z = .06 - STRIDE * t if t < stuck else .06 - STRIDE * stuck * (1 - smooth(stuck, 1, t))
    fists = dict(R=V((-1.08 - .04 * haul, CR - .03 + .02 * haul, z + .08)), L=V((.84, .62 + .05 * abs(sway), .24 - .30 * math.cos(w * (t - .08)))))
    return key(HIPS + V((.07 * sway, -.045 - .025 * bob, .02 + .03 * haul)), Quaternion(Z, -.07 * sway) @ s['hips'],
               Quaternion(Y, .16 * math.cos(w * t) - .22 * haul) @ Quaternion(Z, -.10 * sway + .06 * haul) @ Quaternion(X, .24 + .08 * haul + .03 * bob) @ s['torso'],
               Quaternion(Y, -.10 * math.cos(w * t) + .14 * haul) @ Quaternion(X, -.18), fists, feet)


def bez(a, b, c, t):
    return a.lerp(b, t).lerp(b.lerp(c, t), t)

# Paper-Tear Slam. Both fists go up past his head and stay there (the warning), then come down together in front; they land at half of
# the clip, with the game's hit (ai.rs HIT_AT). He stays bent over them a moment, then drags himself upright.
UP = dict(R=V((-.50, 2.88, -.12)), L=V((.42, 2.36, -.05)))
HIT = dict(R=V((-.46, CR - .05, 1.02)), L=V((.36, FR - .02, .94)))
def attack(t):
    up = smooth(.0, .25, t)
    fall = clamp01((t - .39) / .11) ** 1.8
    back = smooth(.66, 1, t)
    shake = math.sin(t * 120) * .012 * smooth(.22, .28, t) * (1 - smooth(.36, .40, t))
    rear, bend = up * (1 - fall), fall * (1 - back)
    jolt = math.exp(-max(t - .5, 0) * 16) * math.sin(max(t - .5, 0) * 55) * .06
    fists = {}
    for s in 'LR':
        a, u, h = HANG[s], UP[s], HIT[s]
        if t < .39:
            q = bez(a, V((SIDE[s] * 1.5, 1.7, .45)), u, up) + V((shake, 0, shake))
        elif t < .66:
            q = bez(u, V((u.x, 2.3, 1.15)), h, fall) + V((0, max(jolt, 0), 0))
        else:
            q = bez(h, V((a.x * 1.15, .62 if s == 'R' else .75, .75)), a, back)
        fists[s] = q
    feet = dict(stand)
    out = smooth(.30, .46, t) * (1 - smooth(.80, .95, t))               # a foot goes out with it
    lift = .10 * math.sin(math.pi * clamp01((t - .30) / .16)) + .05 * math.sin(math.pi * clamp01((t - .80) / .15))
    feet['L'] = (.31, .04 + .22 * out, lift, 0, .30)
    feet['R'] = (-.31, -.10, 0, .28 * bend, -.30)
    over = {s: V((SIDE[s], .1, .3)).lerp(V((SIDE[s] * .9, .15, -.6)), 1 - rear) for s in 'LR'}
    return key(HIPS + V((0, .035 * rear - .16 * bend - abs(jolt) * .5, -.10 * rear + .24 * bend)), Quaternion(X, -.12 * rear + .22 * bend),
               Quaternion(X, .16 - .50 * rear + .78 * bend + jolt), Quaternion(X, .28 * rear - .62 * bend), fists, feet, over)


def clamp01(x):
    return min(max(x, 0), 1)


def hurt(t):
    hit = math.exp(-2.8 * t) * smooth(-.04, .14, t) * (1 - smooth(.75, 1, t)) * 1.25
    s = pose('HitReact', t, .5 * (1 - smooth(.6, 1, t)), False)
    return key(HIPS + V((.03 * hit, -.05 * hit, -.12 * hit)), Quaternion(X, -.10 * hit) @ s['hips'], Quaternion(Y, -.42 * hit) @ Quaternion(Z, -.12 * hit) @ Quaternion(X, .16 - .36 * hit) @ s['torso'],
               Quaternion(X, -.30 * hit) @ Quaternion(Y, .35 * hit) @ Quaternion(Z, .25 * hit),
               dict(R=HANG['R'] + V((-.06 * hit, .10 * hit, -.16 * hit)), L=HANG['L'] + V((.16 * hit, .40 * hit, .10 * hit))), stand)

# The ink remembers that it is wet: it runs out under him, and he goes down into it, the head last. The ground hides what is under it. The
# splash is out and he is in it to the chest by half of the clip (.4 s: the life of a corpse, respawn.rs CORPSE_TIME).
TOP = {q.name: max(v.y for v in q.verts) for q in parts}
def death(t):
    e = smooth(0, .12, t)
    sink = clamp01((t - .04) / .88) ** 1.25
    k, m = key(HIPS + V((0, -.50 * smooth(0, .35, t), .05 * e)), Quaternion(Z, .10 * e), Quaternion(Z, .16 * smooth(0, .4, t)) @ Quaternion(X, .16 + .30 * smooth(0, .45, t)), Quaternion(X, -.75 * smooth(.1, .5, t)),
               dict(R=HANG['R'] + V((-.12 * e, 0, .25 * e)), L=HANG['L'] + V((.20 * e, -.36 * smooth(0, .35, t), .05))),
               {s: (x * (1 + .2 * e), z, 0, 0, SIDE[s] * .5) for s, (x, z) in FEET.items()})
    for n in k:
        if n[0] == 'b':
            i = int(n[1])
            a = 2 * math.pi * i / (LOBES - 1) + .35                      # the last one in the middle
            go = 1 - (1 - smooth(.02, .48, t)) ** 1.6
            reach = (.60 + .09 * (i % 2)) * (i < LOBES - 1)
            at = V((math.cos(a) * reach * go, 0, math.sin(a) * reach * go + .05))
            y = max((1 - smooth(0, .22, t)) * .9, 0) + .035 + .004 * i
            k[n] = (Quaternion(Y, a + .5 * go), V((at.x, y, at.z)))
        else:
            q, o = k[n]
            y = o.y - 2.1 * sink * (1.0 if n != 'head' else .92)
            high = max((q @ v).y for v in p[n].verts)
            k[n] = (q, V((o.x * (1 - .45 * sink), max(y, -high - .03), o.z * (1 - .35 * sink))))     # no deeper than it needs to be gone
    return k, 0


clips = [build('idle', 3.0, 8, True, idle), build('walk', 1.15, 16, True, walk, STRIDE), build('attack', 1.4, 21, False, attack), build('hurt', .5, 7, False, hurt), build('death', .8, 13, False, death)]
drift = {s: slide(clips[1], [('ft' + s, (0, -.11, .02), lambda t, o=o: .11 < (t + o) % 1 < .30)]) for s, o in (('L', 0), ('R', .5))}
low = {c['name']: round(1000 * min((k[q.name][1] + k[q.name][0] @ v).y for k in c['keys'] for q in parts for v in q.verts)) for c in clips[:-1]}
info = dict(title='Blot-Ogre', credit=src.info['credit'], materials=['ink body', 'pale slab', 'mid slab', 'ink', 'mustard', 'paper'])
export('blot_ogre', parts, clips, info, OUT + '/blot_ogre.json')
save_blend(parts, clips, [('body', (.17, .16, .30)), ('pale', (.62, .66, .78)), ('mid', (.38, .42, .60)), ('ink', (.03, .03, .05)), ('mustard', (.9, .7, .1)), ('paper', (.95, .92, .84))], OUT + '/blot_ogre.blend')
print('REACH missed (mm)', {k: round(v * 1000, 1) for k, v in worst.items()}, 'SLIDE (mm over a stand)', {k: round(v * 1000, 1) for k, v in drift.items()}, 'lowest point (mm)', low)
