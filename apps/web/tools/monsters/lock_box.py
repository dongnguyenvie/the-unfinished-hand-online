# Lock-Box (Rương Khóa Miệng): a travelling trunk that learned to bite after being left unpacked for a century.
# From the chest of KayKit's Dungeon Remastered (Kay Lousberg, CC0 1.0): its body, arched lid, bands and lock. Ours: the size of the
# game's own chest, the brass corners, the dark inside, the saw-tooth paper flaps, the parchment tongue that unrolls, level 1, and
# every motion. Closed, all of the monster is inside the box.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

OUT = sys.argv[sys.argv.index('--') + 1]
src = Source('lock_box')
g = .66                                                                 # 1.06 m wide, .86 high: the chest prop of the game (props.js)
HINGE = src.joints['lid'] * g
RIM = .6 * g                                                            # the body's top edge
SEGS, SEG = 6, .17                                                      # the tongue's pieces, and a piece's length
J = dict(box=(0, 0, 0), lid=HINGE, flapL=(0, RIM - .03, .285), flapU=(0, .37, .315))
P = dict(box='', lid='box', flapL='box', flapU='lid')
for i in range(SEGS):
    J[f't{i}'], P[f't{i}'] = (0, .2, -.1 + i * .02), 'box'
J['roll'], P['roll'] = (0, .2, .1), 'box'
p = {n: Part(n, P[n], J[n]) for n in J}
WOOD, BRASS, PAPER, INK, SEAL, STRAP = range(6)

# ---- the chest ----
def quad(pts, mat, part):
    part.add(pts, [(0, 1, 2), (0, 2, 3)], mat)


def inside(name, c, n):
    """Whether a face of the chest looks into it."""
    x, z = (.76, .41) if name == 'box' else (.81, .47)
    return abs(c.x) < x and abs(c.z) < z and c.y < 1.08 and n.dot(V((c.x * .6, c.y - .5, c.z))) < -.02

for name, (vs, f, m) in src.pieces.items():
    ts = [f[i:i + 3] for i in range(0, len(f), 3)]
    y_top = max(v.y for v in vs)
    def rivet(a, b, c):
        return max((a - b).length, (b - c).length, (c - a).length) < .1
    def paint(i, name=name, vs=vs, ts=ts, m=m, y_top=y_top):
        a, b, c = (vs[j] for j in ts[i])
        if inside(name, (a + b + c) / 3, (b - a).cross(c - a).normalized()):
            return INK
        if m[i] == 'wood':
            return WOOD
        return BRASS if abs((a + b + c).x / 3) < .3 or min(a.z, b.z, c.z) > (.69 if y_top > 1 else .59) and rivet(a, b, c) else STRAP     # the lock and the rivets; the bands are darker wood
    q = p[name]
    q.mode = 0
    q.add([v * g - q.joint for v in vs], ts, paint)
    q.mode = 2


def solid(part, v, t, mat):
    """A convex solid, every face turned outwards."""
    mid = sum(v, V((0, 0, 0))) / len(v)
    part.add(v, [(a, b, c) if (v[a] - mid).dot((v[b] - v[a]).cross(v[c] - v[a])) > 0 else (a, c, b) for a, b, c in t], mat)


def slab(part, lo, hi, mat):
    """A box from corner to corner, in figure space."""
    v = [V((x, y, z)) - part.joint for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])]
    solid(part, v, [(0, 1, 3), (0, 3, 2), (4, 6, 7), (4, 7, 5), (0, 4, 5), (0, 5, 1), (2, 3, 7), (2, 7, 6), (0, 2, 6), (0, 6, 4), (1, 5, 7), (1, 7, 3)], mat)


def arch(part, prof, x0, x1, mat, under=None):
    """A bar of a cross-section (z, y from the front bottom over the top to the back), closed below; `under` the paint of its bottom."""
    n = len(prof)
    v = [V((x, y, z)) * g - part.joint for x in (x0, x1) for z, y in prof]
    t = []
    for i in range(n):
        j = (i + 1) % n
        t += [(i, n + j, n + i), (i, j, n + j)]
    t += [(0, i + 1, i) for i in range(1, n - 1)] + [(n, n + i, n + i + 1) for i in range(1, n - 1)]
    k = 2 * (n - 1)
    solid(part, v, t, lambda i: under if under is not None and i in (k, k + 1) else mat)

# Level 1, built on purpose: plain slabs that keep the bands, the lock and the corners, and a dark hollow.
body, lid = p['box'], p['lid']
body.mode = lid.mode = 1
X0, Z0 = .8 * g, .5 * g
slab(body, (-X0, 0, -Z0), (X0, .3, Z0), WOOD)
for a, b in (((-X0, .3, Z0 - .06), (X0, RIM, Z0)), ((-X0, .3, -Z0), (X0, RIM, -Z0 + .06)), ((-X0, .3, -Z0 + .06), (-X0 + .05, RIM, Z0 - .06)), ((X0 - .05, .3, -Z0 + .06), (X0, RIM, Z0 - .06))):
    slab(body, a, b, WOOD)
for s in (-1, 1):
    for z in (-1, 1):
        a, b = sorted((s * .35 * g, s * .65 * g)), sorted((z * Z0, z * .59 * g))
        slab(body, (a[0], 0, b[0]), (a[1], .52 * g, b[1]), STRAP)
PROF = [(.6, .5), (.6, .77), (.48, 1.04), (.26, 1.19), (-.26, 1.19), (-.48, 1.04), (-.6, .77), (-.6, .5)]
BAND = [(.7, .52), (.7, .8), (.58, 1.11), (.29, 1.3), (-.29, 1.3), (-.58, 1.11), (-.7, .8), (-.7, .52)]
arch(lid, PROF, -.85, .85, WOOD, INK)
for s in (-1, 1):
    a = sorted((s * .36, s * .64))
    arch(lid, BAND, a[0], a[1], STRAP, INK)
slab(lid, (-.2 * g, .36 * g, .6 * g), (.2 * g, .68 * g, .7 * g), BRASS)
body.mode = lid.mode = 2
# The dark: a floor of black well up in the box, and one in the lid, so an open mouth is a hole at any distance.
well = lambda y: quad([V((x, y, z)) for x, z in ((-.46, .27), (.46, .27), (.46, -.27), (-.46, -.27))], INK, body)
body.both(lambda: well(.27), lambda: well(.302))
lid.both(lambda: quad([V((x, .78 * g, z)) - lid.joint for x, z in ((-.5, -.3), (.5, -.3), (.5, .3), (-.5, .3))], INK, lid), None)
# Keyhole: the one thing that looks at you.
lock = lambda seg, low: lid.hair(lambda: (lid.ball(V((0, .585 * g, .702 * g)) - lid.joint, (.028, .030, .012), INK, seg, 5, low=low),
                                          lid.prism([(-.012, -.07), (.012, -.07), (.006, 0), (-.006, 0)], .02, INK, Matrix.Translation(V((0, .585 * g, .702 * g)) - lid.joint))))
lock(9, (5, 3))


def corner(part, at, d, r):
    """A brass corner: a three-sided cap over the corner `at`, its legs `r` along the directions `d` into the box."""
    e = .016
    c = V(at) - part.joint + V([-x * e for x in d])
    a, b, h = (V([(-d[k] * 0 + (d[k] * r[k] if k == i else 0)) for k in range(3)]) for i in range(3))
    t = e + .004
    vs = [c, c + a, c + b, c + h]
    for u, w in ((1, 2), (2, 3), (3, 1)):                               # each side a thin triangle plate
        n = (vs[u] - c).cross(vs[w] - c).normalized()
        n = n if n.dot(V(d)) > 0 else -n
        q = [c, vs[u], vs[w]]
        o = q + [x + n * t for x in q]
        ts = [(0, 1, 2), (3, 5, 4), (0, 3, 4), (0, 4, 1), (1, 4, 5), (1, 5, 2), (2, 5, 3), (2, 3, 0)]
        solid(part, o, ts, BRASS)

for s in (-1, 1):
    for z in (-1, 1):
        f = lambda: (corner(body, (s * X0, 0, z * Z0), (-s, 1, -z), (.15, .17, .15)), corner(body, (s * X0, RIM, z * Z0), (-s, -1, -z), (.13, .10, .13)))
        body.both(f, (lambda: corner(body, (s * X0, 0, z * Z0), (-s, 1, -z), (.16, .18, .16))) if z > 0 else None)
        h = lambda: corner(lid, (s * .85 * g, .5 * g, z * .6 * g), (-s, 1, -z), (.14, .17, .15))
        lid.both(h, h if z > 0 else None)

# ---- the mouth ----
rnd = random.Random(5)
def saw(part, at, along, up, width, n, hi, lo, curl=(0, 0, 0)):
    """A flap of paper torn to saw teeth: `n` of them over `width`, between `lo` and `hi` long, leaning along `curl` at the tips."""
    at, along, up = V(at) - part.joint, V(along), V(up)
    out = along.cross(up)
    def draw(n, h, thick):
        w = width / n
        for i in range(n):
            x = -width / 2 + w * i
            l = h[i % len(h)]
            tip = x + w * (.5 + .22 * ((i * 7) % 3 - 1))
            a, b, c = at + along * (x - w * .06) - up * .04, at + along * (x + w * 1.06) - up * .04, at + along * tip + up * l + V(curl) * l
            m0, m1 = a.lerp(c, .45) - V(curl) * l * .12, b.lerp(c, .45) - V(curl) * l * .12
            t = out * thick / 2
            vs = [q + s for s in (t, -t) for q in (a, b, m1, c, m0)]
            ts = [(0, 1, 2), (0, 2, 4), (4, 2, 3), (5, 7, 6), (5, 9, 7), (9, 8, 7)] + [x for i_ in range(5) for x in ((i_, 5 + i_, 5 + (i_ + 1) % 5), (i_, 5 + (i_ + 1) % 5, (i_ + 1) % 5))]
            solid(part, vs, ts, PAPER)
    def rough(n, h):                                                    # a tooth a triangle thick
        w = width / n
        for i in range(n):
            x = -width / 2 + w * i
            l = h[i % len(h)] * 1.3
            solid(part, [at + along * x - up * .04, at + along * (x + w) - up * .04, at + along * (x + w * .5) + up * l + V(curl) * l, at + along * (x + w * .5) - up * .04 - out * .03],
                     [(0, 1, 2), (1, 3, 2), (3, 0, 2)], PAPER)
    h = [rnd.uniform(lo, hi) for _ in range(n)]
    part.both(lambda: draw(n, h, .014), lambda: rough(max(2, round(n * .62)), [hi, (hi + lo) / 2]))

# Lower lip in front, lower sides on the body; upper lip in front, upper sides on the lid, a little further in, so the rows pass.
# Level 1's teeth are fewer and a third longer: they have to read at 15 m.
saw(p['flapL'], (0, RIM - .03, .285), X, Y, .84, 7, .21, .14, (0, 0, .2))
saw(p['flapU'], (0, .37, .315), -X, -Y, .94, 7, .22, .14, (0, 0, .2))
for s in (-1, 1):
    saw(body, (s * .405, RIM - .03, -.01), Z * -s, Y, .5, 4, .13, .08, (s * .15, 0, 0))
    saw(lid, (s * .385, .37, .0), Z * s, -Y, .56, 4, .15, .09, (s * .2, 0, 0))

# The tongue: a strip of parchment with deckled edges, the rest of it still rolled up at its end.
W = .155
R = .088
for i in range(SEGS):
    t = p[f't{i}']
    k = 1 - .012 * i
    j = [.006 * math.sin(i * 2.3 + q * 1.9) for q in range(6)]
    t.prism([(-W * k + j[0], -.012), (W * k + j[1], -.012), (W * k + j[2], SEG * .5), (W * k + j[1], SEG + .012), (-W * k + j[0], SEG + .012), (-W * k + j[3], SEG * .5)], .016, PAPER,
            Matrix(((1, 0, 0, 0), (0, 0, 1, 0), (0, 1, 0, 0), (0, 0, 0, 1))), low=lambda t=t, k=k: t._prism([(-W * k, -.012), (W * k, -.012), (W * k, SEG + .012), (-W * k, SEG + .012)], .018, PAPER,
            Matrix(((1, 0, 0, 0), (0, 0, 1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))))
roll = p['roll']
roll.tube([(-W - .012, 0, 0), (W + .012, 0, 0)], R, PAPER, 14, 7)
for s in (-1, 1):                                                       # the spiral of its end: rings of ink
    for r in (.35, .68):
        roll.hair(lambda: roll.both(lambda: roll._tube([(s * (W + .014), math.cos(a) * R * r, math.sin(a) * R * r) for a in [2 * math.pi * q / 12 for q in range(12)]], [.006] * 12, INK, 4, True, X), None))
roll.tube([(-.035, 0, 0), (.035, 0, 0)], R + .008, SEAL, 14, 7)         # the mustard ribbon that should have kept it shut: what hurts
roll.ball((0, R * .35, R + .004), (.038, .038, .016), SEAL, 9, 5, low=(5, 3))

parts = [p[n] for n in J]

# ---- motion ----
Q0 = Quaternion()
rot = lambda a, d: Quaternion(a, math.radians(d))
FRONT, BACK = .5 * g, -.5 * g


def clamp(x, a=0, b=1):
    return min(max(x, a), b)


def curve(pts, s):
    """A place and direction s metres along a line of points; past its end it goes on straight."""
    for i, (a, b) in enumerate(zip(pts, pts[1:])):
        d = b - a
        if s <= d.length or i == len(pts) - 2:
            return a + d.normalized() * s, d.normalized()
        s -= d.length


def smoothed(pts, n=3):
    """Corners cut (Chaikin), so the paper bends and does not fold."""
    for _ in range(n):
        out = [pts[0]]
        for a, b in zip(pts, pts[1:]):
            out += [a.lerp(b, .25), a.lerp(b, .75)]
        pts = out + [pts[-1]]
    return pts


def build_pose(place, turn, lid_open, lower=0, upper=0, tongue=0, path=None, spin=None):
    """A key: the box at `place` turned by `turn`, the lid `lid_open` degrees open, the flaps folded out by their degrees (0: straight; they
    are laid in when the box shuts), and `tongue` metres of parchment out along `path` (points in the box's space, or the figure's with path = (points, True))."""
    k = {}
    place = V(place)
    place.y += max(0, -min((turn @ v).y for v in CORE) - place.y)       # nothing of the box through the page
    k['box'] = (turn, place)
    at = lambda n, q, par: (k[par][0] @ q, k[par][1] + k[par][0] @ (p[n].joint - p[par].joint))
    k['lid'] = at('lid', rot(X, -lid_open), 'box')
    k['flapL'] = at('flapL', rot(X, lower), 'box')
    k['flapU'] = at('flapU', rot(X, 86 * (1 - smooth(5, 24, lid_open)) - upper), 'lid')       # shut, the upper teeth are folded back over the tongue
    world = False
    if isinstance(path, tuple):
        path, world = path
    path = smoothed([V(q) for q in (path or INSIDE)])
    put = (lambda q, o: (q, o)) if world else (lambda q, o: (turn @ q, V(place) + turn @ o))
    def along(s):
        o, d = curve(path, s)
        x = X
        y = d.cross(x).normalized()                                     # the strip's outer face
        return o, Matrix((x, y, x.cross(y))).transposed().to_quaternion() if x.cross(y).dot(d) > 0 else Matrix((-x, y, (-x).cross(y))).transposed().to_quaternion(), y
    end, qe, ye = along(tongue)
    centre = end + (ye if ye.y > 0 or abs(ye.y) < .2 else -ye) * R * .86
    for i in range(SEGS):
        s0 = i * SEG
        if s0 + SEG * .5 < tongue:                                      # out: a straight piece from here to the next
            a, b = along(s0)[0], along(min(s0 + SEG, max(tongue, s0 + SEG * .5)))[0]
            d = (b - a).normalized()
            y = d.cross(X).normalized()
            k[f't{i}'] = put(Matrix((X.copy(), y, X.cross(y))).transposed().to_quaternion() if X.cross(y).dot(d) > 0 else Matrix((-X, y, (-X).cross(y))).transposed().to_quaternion(), a)
        else:                                                           # still in the roll
            k[f't{i}'] = put(qe, centre - qe @ V((0, 0, SEG / 2)))
    k['roll'] = put(rot(X, math.degrees(tongue / R) if spin is None else spin), centre)
    return k


CORE = [V((x, y, z)) for x in (-X0, X0) for y in (0, RIM) for z in (BACK, FRONT)]
INSIDE = [(0, .20, -.20), (0, .20, 0), (0, .20, .2)]
OVER = [(0, .28, -.16), (0, .34, .06), (0, .47, .26), (0, .42, .42), (0, .20, .50), (0, -.4, .55)]         # over the lower lip and down
LICK = [(0, .28, -.16), (0, .38, .06), (0, .56, .26), (0, .60, .48), (0, .50, .68), (0, .40, .86)]           # straight out, in the bite


def blend_path(a, b, t):
    return [V(x).lerp(V(y), t) for x, y in zip(a, b)]


def rock(pitch, z=0.0, y=0.0, roll_=0.0, yaw=0.0):
    """The box turned on its edge on the ground: pitch > 0 tips it forward over its front edge, < 0 back over the rear one."""
    q = rot(Y, yaw) @ rot(Z, roll_) @ rot(X, pitch)
    e = V((-math.copysign(X0, roll_) if roll_ else 0, 0, FRONT if pitch > 0 else BACK if pitch < 0 else 0))
    flat = V((e.x, 0, e.z))
    return (flat - q @ e + V((0, y, z)), q)


def bump(a, b, t):
    """0 to 1 to 0 over a .. b, as a thrown thing rises and falls."""
    x = clamp((t - a) / (b - a))
    return 4 * x * (1 - x)


# The idle is a chest: shut and still for 9 s but for one small tell of 1.6 s, when the lid lifts a crack and something looks out.
IDLE, KEYS = 9.0, 64
def idle(t):
    s = t * IDLE - 5.0
    up = smooth(0, .35, s) * (1 - smooth(1.15, 1.32, s))
    peek = smooth(.3, .6, s) * (1 - smooth(.95, 1.15, s))
    hop = bump(1.28, 1.5, s) * .6
    o, q = rock(-2.5 * hop)
    return build_pose(o, q, 16 * up + 5 * peek * math.sin(s * 9) * .4 + 2 * hop, 12 * up, 0, .12 * peek, [(0, .26, -.1), (0, .31, .1), (0, .41, .28), (0, .43, .45)])


# Two short hops a cycle, a rock to one side and to the other; the lid claps as it lands.
STRIDE, DUTY = 1.10, .36
def walk(t):
    h = (t * 2) % 1
    side = 1 if t < .5 else -1
    z, y = step(h, DUTY, STRIDE / 2 * DUTY, .19)
    land = math.exp(-h * 14) if h < DUTY else 0
    crouch = smooth(DUTY * .35, DUTY * .95, h) * (1 - smooth(DUTY, DUTY + .15, h))
    air = bump(DUTY, 1, h)
    late = smooth(.75, 1, h)
    pitch = 9 * crouch - 12 * smooth(DUTY, DUTY + .2, h) * (1 - smooth(.7, .95, h)) + 3 * late
    o, q = rock(pitch, z, y, 0, side * 4 * air)
    q2 = rot(Z, side * 5 * air)
    o = o + V((side * .02 * air, .02 * air, 0))
    gape = 20 * smooth(DUTY - .04, DUTY + .25, h) * (1 - smooth(.80, 1, h)) + 7 * math.sin(math.pi * clamp(h / DUTY)) * math.exp(-h * 5)
    return build_pose(o, q2 @ q, gape, 15 * gape / 20, 10 * gape / 20)


# Snap-Shut. It leans back on its rear edge and throws the lid wide, holds that a moment (the warning), hops once and comes down
# on its front edge; the lid is shut at half the clip, when the game lands the hit (ai.rs HIT_AT). Then it bounces and hops back.
def attack(t):
    wind = smooth(.02, .20, t) * (1 - smooth(.35, .47, t))
    shake = wind * smooth(.18, .24, t) * math.sin(t * 95) * 1.6
    open_ = 106 * smooth(.02, .20, t) * (1 - smooth(.405, .492, t) ** 1.4)
    up = bump(.34, .50, t)
    out = .46 * smooth(.33, .49, t) - .46 * smooth(.74, .92, t)
    home = bump(.74, .92, t)
    after = max(t - .5, 0)
    ring = math.exp(-after * 11) * smooth(.49, .51, t)
    tip = 24 * smooth(.40, .495, t) * (1 - smooth(.55, .70, t))         # on its front edge at the bite
    pitch = -22 * wind + tip + shake - 6 * home
    o, q = rock(pitch, out, .34 * up ** .8 + .10 * home)
    jar = 15 * ring * abs(math.sin(after * 26)) + 10 * home
    tongue = .70 * smooth(.08, .24, t) * (1 - smooth(.40, .48, t))
    path = blend_path(OVER, LICK, smooth(.12, .30, t) * .75 + .06 * math.sin(t * 60) * wind)
    return build_pose(o, q, max(open_, 0) + jar, 42 * smooth(.05, .2, t) * (1 - smooth(.42, .49, t)), 30 * smooth(.05, .2, t) * (1 - smooth(.42, .49, t)), tongue, path if tongue > .02 else INSIDE)


def hurt(t):
    hit = smooth(-.02, .16, t) * math.exp(-2.6 * t) * (1 - smooth(.75, 1, t)) * 1.4
    o, q = rock(-16 * hit, -.12 * hit, 0, 0, 10 * hit)
    return build_pose(o, q, 52 * hit * (1 + .25 * math.sin(t * 26)), 30 * hit, 25 * hit, .34 * hit, OVER if hit > .02 else INSIDE)


def lowest(k, names):
    return min((k[n][1] + k[n][0] @ v).y for n in names for v in p[n].verts)


# The catch gives: the lid falls back until it lies on the ground behind, the flaps drop and the tongue runs out over the page. Most of it
# has happened by half of the clip (.4 s: the life of a corpse in the sim, respawn.rs CORPSE_TIME); then the roll runs on a little and stops.
def rest_angle():
    a = 100
    while a < 200 and lowest(build_pose(V(), Q0, a + 1), ['lid']) > 0:
        a += 1
    return a
FLAT = rest_angle()
SPILL = [(0, .28, -.16), (0, .36, .06), (.0, .455, .24), (.0, .40, .41), (.0, .13, .46), (.0, .010, .60), (.0, .010, .9), (.0, .010, 1.4)]

def death(t):
    fall = clamp(t / .40) ** 1.7
    b = max(t - .40, 0)
    bounce = abs(math.sin(b * 16)) * math.exp(-b * 9) * 14
    jolt = bump(0, .30, t)
    thud = bump(.40, .56, t)
    o, q = rock(-9 * jolt + 0 * thud, -.02 * smooth(0, .3, t), .05 * jolt, 0, 7 * smooth(0, .35, t))
    run = 1 - (1 - clamp((t - .06) / .80)) ** 2.6
    return build_pose(o, q, 20 + (FLAT - 20) * fall - bounce, 24 * smooth(.05, .5, t) - 14 * thud, 20 * smooth(.1, .5, t) - 25 * thud, .10 + (SEGS * SEG - .10) * run, SPILL)


def build(name, seconds, n, loop, f, stride=0):
    return dict(name=name, seconds=seconds, loop=loop, stride=stride, keys=[f(i / n if loop else i / (n - 1)) for i in range(n)])

clips = [build('idle', IDLE, KEYS, True, idle), build('walk', .8, 16, True, walk, STRIDE),
         build('attack', 1.1, 21, False, attack), build('hurt', .45, 7, False, hurt), build('death', .8, 13, False, death)]
# Checks: nothing of it under the page, nothing of the mouth outside a shut box.
under = {c['name']: round(min(lowest(k, p) for k in c['keys']) * 1000, 1) for c in clips}
shut = clips[0]['keys'][0]
poke = (-1, '')
for n in p:
    if n not in ('box', 'lid'):
        for v in p[n].verts:
            w = shut[n][1] + shut[n][0] @ v
            poke = max(poke, (abs(w.x) - .8 * g, n), (abs(w.z) - .5 * g, n), (-w.y, n), (w.y - 1.1 * g, n))
info = dict(title='Lock-Box', credit=src.info['credit'], materials=['wood', 'brass', 'parchment', 'ink', 'mustard', 'strap'])
export('lock_box', parts, clips, info, OUT + '/lock_box.json')
save_blend(parts, clips, [('wood', (.6, .4, .22)), ('brass', (.9, .68, .25)), ('parchment', (.94, .88, .72)), ('ink', (.04, .04, .06)), ('mustard', (.9, .7, .1)), ('strap', (.35, .2, .12))], OUT + '/lock_box.blend')
print('REACH lid lies at', FLAT, 'degrees; lowest point of a clip (mm)', under, '; the mouth outside a shut box (mm, 0 or less)', round(poke[0] * 1000, 1), poke[1])
