# Ink-Horned Warden (Chúa Tể Sừng Mực): an unfinished guardian of the deep Spills, one horn inked hard, the other still a pencil outline.
# From Cethiel's Dragon 3D of Drummyfish (CC0 1.0): plated throat and trunk, skull, limbs and tail, stood up on its hind legs.
# It stands in for the Overdrawn Colossus (content/monsters/p23_bosses.json): its size, its moves and their times, its clips' names.
# Ours: the stance, the two horns, the breastplate of scales, the torn wings, every clip.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from beast import *

s = Source('cethiel')
j = s.joints
BODY, PALE, BRICK, INK, MUSTARD, PAPER, LEAD, HORN = range(8)
J = dict(hips=(0, 1.06, -.26), chest=(0, 1.22, -.20), neck=(0, 1.80, .14), head=(0, 2.02, .44), horn=(.12, 2.16, .40), wire=(-.12, 2.16, .40), tail=(0, .94, -.46), tail2=(0, .50, -1.02),
         uaL=(.46, 1.68, .12), laL=(.66, 1.26, .10), ulL=(.28, 1.02, -.24), llL=(.42, .64, .14), ftL=(.40, .34, -.30),
         waL=(.22, 1.74, -.16), wbL=(.86, 2.34, -.34), wcL=(.86, 2.34, -.34))
P = dict(hips='', chest='hips', neck='chest', head='neck', horn='head', wire='head', tail='hips', tail2='tail', uaL='chest', laL='uaL', ulL='hips', llL='ulL', ftL='llL', waL='chest', wbL='waL', wcL='wbL')
for n in [n for n in J if n[-1] == 'L']:
    J[n[:-1] + 'R'] = tuple(mir(J[n]))
    P[n[:-1] + 'R'] = P[n][:-1] + 'R' if P[n][-1] == 'L' else P[n]
b = Beast('ink_horned_warden', J, P)

# The trunk stood up: what was its back is behind it, its plated throat in front.
b.limb('hips', s, 'hips', j['back2>'], j['back2'], (0, .86, -.34), (0, 1.30, -.18), 1.05, .95, BODY, level1=70)
b.tube('chest', [((0, 1.10, -.22), .27, .23), ((0, 1.36, -.12), .37, .31), ((0, 1.64, .00), .42, .33), ((0, 1.86, .10), .24, .22)], BODY, 7, 12, (4, 7), 1.06)
b.limb('neck', s, 'neck2', j['neck2'], j['neck2>'], (0, 1.70, .06), (0, 2.06, .40), 2.1, 1.9, BODY, level1=40)
# The skull without its own horns: it has two of ours.
def BARE(u):
    r = math.hypot(u.x, u.z)
    k = 1 if r < .20 else (.20 + (r - .20) * .18) / r
    return V((u.x * k, max(u.y, -.22) if u.y < 0 else u.y, u.z * k))
b.limb('head', s, 'head', j['jaw_upper'], j['jaw_upper>'], (0, 2.08, .34), (0, 1.94, .86), 2.0, 1.9, BODY, level1=90, shape=BARE)
b.limb('head', s, 'jaw', j['jaw_lower'], j['jaw_lower>'], (0, 1.94, .44), (0, 1.74, .80), 1.9, 1.7, PALE)
b.limb('tail', s, 'tail1', j['tail1'], j['tail1>'], (0, 1.00, -.40), (0, .48, -1.06), 1.7, 1.7, BODY, level1=50)
b.limb('tail2', s, 'tail3', j['tail3'], j['tail3>'], (0, .52, -.98), (0, .30, -1.82), 1.9, 1.9, BODY, level1=50)
b.limb('uaL', s, 'fu', j['leg_front_upper.L'], j['leg_front_upper.L>'], J['uaL'], J['laL'], 1.75, 1.75, BODY, level1=44)
b.limb('laL', s, 'fl', j['leg_front_lower.L'], j['leg_front_lower.L>'], J['laL'], (.68, .86, .34), 1.5, 1.5, BODY, level1=36)
b.limb('ulL', s, 'bu', j['leg_back_upper.L'], j['leg_back_upper.L>'], J['ulL'], J['llL'], 1.8, 1.9, BODY, level1=44)
b.limb('llL', s, 'bl', j['leg_back_lower.L'], j['leg_back_lower.L>'], J['llL'], J['ftL'], 1.3, 1.3, BODY, level1=36)
b.tube('ftL', [((.40, .36, -.30), .105), ((.41, .18, -.20), .095), ((.42, .08, .00), .13, .08), ((.42, .05, .12), .10, .05)], BODY, 6, 8, (3, 5), 1.08, both=True)
for q in range(3):
    b.spike('ftL', (.42 + .09 * (q - 1), .06, .08), (.42 + .13 * (q - 1), .0, .32), .05, INK, thick=.8, both=True)
    a = V((.68 + .06 * (q - 1), .82, .38))
    b.spike('laL', a, a + V((.05 * (q - 1) + .02, -.22, .10)), .045, INK, thick=.8, both=True)
b.spike('laL', (.60, .86, .30), (.52, .74, .42), .04, INK, thick=.8, both=True)

# The breastplate: scales of ink, each a crescent laid over the one below it.
for i, (y, w, h, z, bow) in enumerate(((1.16, .25, .15, .10, .07), (1.34, .33, .17, .20, .09), (1.54, .39, .19, .27, .11), (1.74, .36, .18, .30, .13))):
    n = 7
    top = [V((math.sin(a) * w, y + h * .55 - .03 * math.cos(a), z - (1 - math.cos(a)) * w * .95 - .05)) for a in (math.radians(-78 + 156 * q / (n - 1)) for q in range(n))]
    low = [V((math.sin(a) * w * 1.04, y - h * .5 - bow * math.cos(a) ** 3 + (.025 if q % 2 else 0), z + .05 - (1 - math.cos(a)) * w * .95)) for q, a in enumerate(math.radians(-78 + 156 * q / (n - 1)) for q in range(n))]
    b.sheet('chest', top, low, INK, .035, 0)
    b.sheet('chest', top[::2], low[::2], INK, .05, 1)
    b.line('chest', [v + V((0, .012, .022)) for v in low], .012, BRICK, low=1.6, low_every=2)
b.p['chest'].ball(V((.10, 1.62, .33)) - b.J['chest'], (.075, .095, .05), MUSTARD, 8, 6, .2, low=(6, 4))
for k, g in ((1, 1.0), (-1, .8)):                                       # shoulders that bristle, the inked side more
    S = V((k * .44, 1.80, .04))
    b.p['chest'].ball(V((k * .42, 1.72, .04)) - b.J['chest'], (.22 * g, .20 * g, .22 * g), BODY, 9, 6, .15, low=(6, 4))
    for q in range(4 if k > 0 else 2):
        a = S + V((k * (.03 * q - .02), .02 - .04 * q, .10 - .09 * q))
        b.spike('chest', a, a + V((k * (.14 + .05 * q), .28 - .05 * q, -.08 - .04 * q)), .06, INK)
for q in range(5):
    a = V((0, 1.86 - .16 * q, -.14 - .08 * q + (.05 if q > 3 else 0)))
    b.spike('chest' if q < 4 else 'hips', a, a + V((.03 * (q % 2 * 2 - 1), .16, -.26)), .06, INK, low=q % 2 == 0)

# The face.
for k in (-1, 1):
    b.p['head'].ball(V((k * .125, 2.065, .60)) - b.J['head'], (.03, .035, .05), BRICK, 7, 5, low=(5, 3))

# One horn inked hard: a crescent as long as its arm, veined in brick. The other: the lines it was planned with.
HN = [((.10, 2.15, .40), .125), ((.40, 2.26, .30), .120), ((.74, 2.50, .28), .100), ((.92, 2.86, .40), .074), ((.86, 3.20, .62), .044), ((.66, 3.42, .82), .006)]
b.tube('horn', HN, INK, 14, 8, (6, 5), 1.06)
for x0, x1, up in ((.12, .62, .6), (.36, .86, -.5)):
    ring = spline([(V(v), r) for v, r in HN], 40)
    pts = [ring[round((x0 + (x1 - x0) * q / 6) * 40)] for q in range(7)]
    b.line('horn', [v + V((.1 * up, .35, .93)).normalized() * r * .97 + V((0, .02 * (q % 2 * 2 - 1), 0)) for q, (v, r) in enumerate(pts)], .022, BRICK, low=1.4, low_every=2)
WR = [(mir(v), r * .92) for v, r in HN]
ring = spline([(v, r) for v, r in WR], 8)
for q in range(4):
    a = TAU * q / 4 + .4
    b.line('wire', [v + V((math.sin(a) * .4, math.cos(a) * .7, math.sin(a + .5) * .6)).normalized() * r for v, r in ring], .017, LEAD, low=1.5 if q % 2 == 0 else 0, low_every=2)
for q in (0, 2, 4, 6):
    v, r = ring[q]
    d = (ring[q + 1][0] - v).normalized()
    x = d.cross(Z).normalized(); z = x.cross(d)
    b.line('wire', [v + (x * math.cos(a) + z * math.sin(a)) * r for a in (TAU * i / 6 for i in range(7))], .013, LEAD, low=1.6 if q % 4 == 0 else 0, low_every=2)

# The wings: paper thin, torn, with veins of brick.
ARM = [(.22, 1.74, -.16), (.58, 1.92, -.44), (.86, 2.34, -.34)]
TIPS = [(2.02, 2.96, -.52), (2.10, 2.06, -.90), (1.72, 1.36, -1.08), (1.14, .94, -1.02)]
wing(b, ['waL', 'wbL', 'wcL'], ARM, TIPS, (.20, 1.04, -.46), PALE, BRICK, None, (.060, .036), th=.03, dip=.22, tears={0: .18, 2: .20}, seed=2)
wing(b, ['waR', 'wbR', 'wcR'], [mir(v) for v in ARM], [mir(v) for v in TIPS], (-.20, 1.04, -.46), PALE, BRICK, None, (.060, .036), th=.03, dip=.22, tears={1: .24, 3: .16}, seed=7)

b.feet(dict(ftL=('ulL', 'llL', (.2, 0, 1), (.42, .0, .08)), ftR=('ulR', 'llR', (-.2, 0, 1), (-.42, .0, .08))))


b.budget(5900, 1960)
b.scale, b.toe, b.size = 2.8, .24, 1.8 / 2.8                              # its crown is at 4 m, its horn's point at 6
CLAW = V((.68, .66, .44))                                               # the left hand's claws at rest


def wings(L, R, open=0):
    """(lift, forward, fold[, how far the trailing edge is raised]) of each wing in degrees. They are carried shut behind its shoulders, so that the ground and the
    players beside it can be seen; open: how far they are spread."""
    r = {}
    for side, (lift, fwd, fold, *tw) in (('L', L), ('R', R)):
        k, c = SIDE[side], 1 - open
        r['wa' + side], r['wb' + side], r['wc' + side] = rot(*(tw or [0]), -k * (fwd - 38 * c), k * (lift + 12 * c)), rot(0, k * (fold + 34 * c)), rot(0, k * (fold * .45 + 22 * c))
    return r


def idle(t):
    s1, c1 = math.sin(TAU * t), math.sin(TAU * (t - .2))
    return b.key((0, .018 * s1 - .02, 0), dict(chest=rot(2 * s1), neck=rot(-2 * c1), head=rot(3 * c1, 8 * math.sin(TAU * (t - .3))), tail=rot(0, 5 * c1), tail2=rot(0, 9 * math.sin(TAU * (t - .35))), uaL=rot(-4 + 3 * s1, 0, 2 * c1), uaR=rot(-4 + 3 * c1), laL=rot(-6 * s1), laR=rot(-6 * c1),
                 **wings((4 * s1, 0, 4 * c1), (4 * c1, 0, 4 * s1))))


def gait(stride, duty, lift, f2):
    def f(t):
        feet = {}
        for q, off in (('L', 0), ('R', .5)):
            u = (t + off) % 1
            z, y = step(u, duty, stride * duty, lift)
            feet['ft' + q] = (SIDE[q] * .30, z + .02, y, .45 * smooth(duty * .55, duty, u) * (1 - smooth(duty, duty + .25, u)) - .22 * smooth(.80, .98, u), SIDE[q] * .12)
        return b.key(*f2(t, math.cos(TAU * (t - .05)), math.cos(2 * TAU * (t - .08)), math.sin(TAU * (t - .06))), feet)
    return f


def stride_walk(t, sw, bob, sway):
    late = math.cos(TAU * (t - .12))
    return (.06 * sway, -.06 - .03 * bob, 0), dict(hips=rot(3, 5 * sw, -4 * sway), chest=rot(4 + 2 * bob, -10 * sw, 5 * sway), neck=rot(-3 * bob), head=rot(-2 + 3 * bob, 6 * sw), tail=rot(0, -8 * sw), tail2=rot(0, -12 * late), uaL=rot(-8 + 22 * late), uaR=rot(-8 - 22 * late),
                                                   laL=rot(-16 + 6 * late), laR=rot(-16 - 6 * late), **wings((3 * bob, 0, 2 * sw), (3 * bob, 0, -2 * sw)))

# A claw from above, the right one: the arm goes up and back over the shoulder, then a long step and the whole reach of it, down across the front at half of the clip.
def attack(t):
    w = smooth(0, .30, t) * (1 - smooth(.38, .49, t))
    go = smooth(.39, .50, t) * (1 - smooth(.72, 1, t))
    r = dict(hips=rot(-4 * w + 12 * go, -12 * w + 16 * go), chest=rot(-10 * w + 24 * go, -30 * w + 34 * go, -4 * w), neck=rot(-4 * w - 14 * go, 10 * w - 14 * go), head=rot(-6 * w - 20 * go, 14 * w - 18 * go), uaR=rot(-178 * w - 106 * go, 10 * go, 24 * w + 6 * go), laR=rot(-44 * w + 12 * go), uaL=rot(14 * w + 34 * go, 0, 14 * w + 14 * go),
             tail=rot(0, 14 * w - 16 * go), tail2=rot(0, 14 * w - 18 * go), **wings((14 * w + 6 * go, 10 * w, -6 * w), (14 * w + 6 * go, 4 * w + 10 * go, -6 * w), .25 * max(w, go)))
    out = smooth(.34, .47, t) * (1 - smooth(.78, .96, t))
    return b.key((0, -.06 * w - .20 * go, -.10 * w + .40 * go), r, dict(ftR=(-.42, .08 + .66 * out, .14 * math.sin(math.pi * clamp01((t - .34) / .13)) + .09 * math.sin(math.pi * clamp01((t - .78) / .18)), 0, 0)))


# Horned Charge in three: the brace (the inked horn comes down and points along the lane), a run that loops, the winded stop.
DIP = 1.0
def couched(d):
    return dict(hips=rot(16 * d, -8 * d), chest=rot(26 * d, -10 * d, -6 * d), neck=rot((14 - DIP) * d, -4 * d), head=rot((26 - DIP) * d, -14 * d, -20 * d), tail=rot(2 * d, 4 * d), tail2=rot(4 * d), uaL=rot(26 * d, 0, 20 * d), uaR=rot(26 * d, 0, -20 * d), laL=rot(-40 * d), laR=rot(-40 * d))


def brace(t):
    d = smooth(0, .42, t)
    coil = smooth(.66, 1, t)
    s1 = math.sin(math.pi * clamp01((t - .34) / .22)) + math.sin(math.pi * clamp01((t - .62) / .22))    # the right foot scrapes back, twice
    s2 = smooth(.40, .56, t) * .5 + smooth(.68, .84, t) * .5
    r = couched(d)
    r.update(wings((8 * coil, 0, 6 * d), (8 * coil, 0, 6 * d)))
    return b.key((0, -.16 * d - .06 * coil, -.04 * d - .12 * coil), r, dict(ftL=(.42, .08 + .10 * d, 0, 0, 0), ftR=(-.42, .08 - .24 * s2, .07 * s1, .25 * d, 0)))


while min((k['horn'][1] + k['horn'][0] @ v).y for k in (brace(1)[0],) for v in b.p['horn'].verts) < .16 and DIP < 40:
    DIP += 1                                                            # as low as the horn goes with its point still clear of the page


def stride_run(t, sw, bob, sway):
    r = couched(1)
    r['chest'] = r['chest'] @ rot(3 * bob, 4 * sw)
    r['tail'] = r['tail'] @ rot(0, -8 * sw)
    r.update(wings((5 * bob, 0, 6), (5 * bob, 0, 6)))
    return (0, -.15 - .05 * bob, .02), r


def winded(t):
    stop, up = smooth(0, .16, t), smooth(.80, 1, t)
    d = stop * (1 - up)
    skid = 1 - smooth(0, .14, t)
    puff = math.sin(TAU * 2.5 * max(t - .16, 0)) * d
    r = {n: mix(q, I, stop) for n, q in couched(1).items()}
    hang = dict(hips=rot(8), chest=rot(26 + 0), neck=rot(16), head=rot(-6), uaL=rot(-24), uaR=rot(-24), laL=rot(-10), laR=rot(-10), tail=rot(6), tail2=rot(8))
    for n, q in hang.items():
        r[n] = r.get(n, I) @ mix(I, q, d)
    r['chest'] = r['chest'] @ rot(4 * puff)
    r['head'] = r['head'] @ rot(-5 * puff)
    r.update(wings((-30 * d + 3 * puff, 8 * d, 6 * skid), (-34 * d + 3 * puff, 8 * d, 6 * skid)))
    return b.key((0, -.15 * max(d, skid) + .015 * puff, -.10 * skid), r, dict(ftL=(.46, .16, 0, 0, 0), ftR=(-.46, .02, 0, 0, 0)))


# Wing-Tear Slam: it rears up with arms and wings over its head, holds it, and brings all four down at half of the clip; then it has to pull them out again.
def slam(t):
    up = smooth(0, .24, t)
    f = clamp01((t - .42) / .08) ** 1.6
    back = smooth(.72, 1, t)
    push = smooth(.24, .42, t) * (1 - f)
    shake = math.sin(t * 190) * .8 * push
    jolt = math.exp(-max(t - .5, 0) * 22) * math.sin(max(t - .5, 0) * 80) * 4 if t > .5 else 0
    rear, bend = up * (1 - f), f * (1 - back)
    r = dict(hips=rot(-10 * rear + 22 * bend), chest=rot(-16 * rear - 4 * push + 34 * bend + jolt), neck=rot(-8 * rear - 8 * bend), head=rot(-10 * rear - 34 * bend), tail=rot(18 * rear - 16 * bend), tail2=rot(10 * rear - 6 * bend),
             uaL=rot(-172 * rear - 84 * bend + shake, 0, 10 * rear + 14 * bend), uaR=rot(-172 * rear - 84 * bend - shake, 0, -10 * rear - 14 * bend), laL=rot(-14 * rear + 8 * bend), laR=rot(-14 * rear + 8 * bend))
    W = (34 * rear + 6 * push - 62 * bend + shake, -10 * rear + 34 * bend, -8 * rear, 24 * bend)
    r.update(wings(W, W, max(rear, bend)))
    return b.key((0, .05 * rear - .30 * bend, -.14 * rear + .02 * bend), r)


# Call the Unfinished (the clip 'rip', which the game plays at 55 % health): the head goes down to one side, then the inked horn is thrown up to the sky with the wings as wide as they go, at half of the clip, and stays.
def summon(t):
    low = smooth(0, .28, t) * (1 - smooth(.36, .50, t))
    up = smooth(.36, .50, t) * (1 - smooth(.78, 1, t))
    ring = math.sin(TAU * 4 * max(t - .5, 0)) * up * math.exp(-max(t - .5, 0) * 4)
    r = dict(hips=rot(8 * low - 8 * up), chest=rot(18 * low - 16 * up + 2 * ring, -10 * low + 6 * up), neck=rot(12 * low - 18 * up, -10 * low), head=rot(20 * low - 26 * up + 3 * ring, -20 * low + 8 * up, -8 * low - 16 * up), tail=rot(-10 * low + 14 * up), tail2=rot(8 * up),
             uaL=rot(-20 * low + 22 * up, 0, 48 * up), uaR=rot(-20 * low + 22 * up, 0, -48 * up), laL=rot(-30 * low - 24 * up), laR=rot(-30 * low - 24 * up))
    W = (-14 * low + 26 * up + 3 * ring, 8 * low - 2 * up, -14 * up)
    r.update(wings(W, W, up))
    return b.key((0, -.16 * low + .05 * up, .04 * low - .06 * up), r)


# The stomp at 25 %: the left leg goes up with the wings half open, and comes down once, at half of the clip.
def stomp(t):
    up = smooth(0, .34, t) * (1 - clamp01((t - .40) / .10) ** 2)
    hit = smooth(.46, .52, t) * (1 - smooth(.66, 1, t))
    jolt = math.exp(-max(t - .5, 0) * 16) * math.sin(max(t - .5, 0) * 55) * 3 if t > .5 else 0
    r = dict(hips=rot(-4 * up + 8 * hit, 0, 5 * up), chest=rot(-8 * up + 20 * hit + jolt, 0, 6 * up), neck=rot(-6 * up), head=rot(-4 * up - 14 * hit), uaL=rot(-30 * up + 10 * hit, 0, 40 * up + 22 * hit), uaR=rot(-30 * up + 10 * hit, 0, -40 * up - 22 * hit), laL=rot(-30 * up), laR=rot(-30 * up), tail=rot(10 * up - 8 * hit))
    W = (16 * up - 8 * hit, 14 * up + 6 * hit, -6 * up)
    r.update(wings(W, W, .45 * max(up, hit)))
    return b.key((-.12 * up, -.10 * hit, .04 * hit), r, dict(ftL=(.44, .10 + .10 * smooth(.2, .5, t) * (1 - smooth(.75, 1, t)), .52 * up + .05 * math.sin(math.pi * clamp01((t - .75) / .25)), .20 * up, 0)))


# Enraged: what its idle becomes after 50 s below 25 %: low, wings half up and beating, the head never still.
def wild(t):
    s1, s2 = math.sin(TAU * t), math.sin(TAU * 2 * t)
    c1 = math.sin(TAU * (t - .2))
    W = (20 + 8 * s2, 10, -4 + 5 * s2)
    return b.key((.03 * s1, -.14 + .03 * s2, .06), dict(hips=rot(8, 4 * s1), chest=rot(10 + 4 * s2, 6 * s1), neck=rot(-6 - 3 * s2), head=rot(-6 + 6 * math.sin(TAU * 2 * (t - .12)), 16 * c1, 8 * s1), tail=rot(6, 14 * c1), tail2=rot(6, 20 * math.sin(TAU * (t - .35))),
                 uaL=rot(-34 + 8 * s2, 0, 30), uaR=rot(-34 - 8 * s2, 0, -30), laL=rot(-34 + 8 * s1), laR=rot(-34 - 8 * s1), **wings(W, W, .35)))


def hurt(t):
    h = math.exp(-2.8 * t) * smooth(-.04, .14, t) * (1 - smooth(.72, 1, t)) * 1.25
    r = dict(hips=rot(-5 * h), chest=rot(-12 * h, 16 * h), neck=rot(-10 * h, 8 * h), head=rot(-10 * h, 20 * h, 8 * h), uaL=rot(-26 * h, 0, 20 * h), uaR=rot(10 * h, 0, -20 * h), tail=rot(8 * h), **wings((14 * h, 10 * h, -10 * h), (18 * h, 6 * h, -10 * h), .2 * h))
    return b.key((0, -.06 * h, -.12 * h), r)


# The inked horn breaks off and is let into the page, the wings shut over it like a sketchbook, and the body goes down under them.
REST = b.drape(dict(hips=rot(70, 0, 4), chest=rot(14, 0, -4), neck=rot(-10, 6), head=rot(-40, 10), tail=rot(-60, 10), tail2=rot(0, 14), uaL=rot(-100, 0, 40), uaR=rot(-100, 0, -40), laL=rot(-20), laR=rot(-20), ulL=rot(-10, 24), ulR=rot(0, -24), llL=rot(40), llR=rot(30), ftL=rot(20), ftR=rot(30),
                    horn=rot(-30, 30, 30), wire=rot(-20, -10, -20), **wings((-30, 0, 24), (-30, 0, 24), 1)), root=(0, -.2), sink=.28)
body = b.fall(REST, start=wings((0, 0, 0), (0, 0, 0)), bounce=lambda f: wings((24 * math.sin(math.pi * f), 0, 0), (24 * math.sin(math.pi * f), 0, 0), 1))


def death(t):
    k, m = body(t)
    q = clamp01((t - .10) / .34) ** 1.8                                 # what breaks off: it falls out to the side by itself
    for n, to, turn in (('horn', V((1.15, .10, .55)), rot(78, 30, -40)), ('wire', V((-1.05, .05, .60)), rot(78, -30, 40))):
        k[n] = (mix(k[n][0], turn, q), mix(k[n][1], to, q))
    return k, m


WALK, WD, RUN, RD = 1.36, .62, 4 / 1.8, .36                              # the rush: 4 m a cycle, as horned-warden-moves.ts counts it
b.finish([b.clip('idle', 3.2, 10, True, idle), b.clip('walk', 1.48, 16, True, gait(WALK, WD, .16, stride_walk), WALK), b.reach_of(b.clip('attack', 1.3, 21, False, attack), ['laR']), b.reach_of(b.clip('slam', 2.4, 33, False, slam), ['laL', 'laR']),
          b.clip('brace', .85, 11, False, brace), b.clip('rush', .286, 12, True, gait(RUN, RD, .26, stride_run), RUN), b.clip('winded', 1.3, 14, False, winded), b.clip('rip', 1.4, 19, False, summon), b.clip('stomp', .8, 13, False, stomp), b.clip('wild', 1.5, 12, True, wild),
          b.clip('hurt', .5, 7, False, hurt), b.clip('death', .8, 17, False, death, ground=False)], s.info['credit'], dict(walk=[('ftL', 0, WD), ('ftR', .5, WD)], rush=[('ftL', 0, RD), ('ftR', .5, RD)]))
