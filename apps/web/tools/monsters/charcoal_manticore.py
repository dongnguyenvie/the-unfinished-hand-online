# Charcoal Manticore (Sư Tử Than Hồng): a four-legged hunter whose mane is smudged charcoal and whose tail ends in a split nib.
# From the Tiger of Micket (CC0 1.0): trunk and legs. Ours: the lion's forequarters and head, the mane, the tail and its nib, every clip.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from beast import *

s = Source('tiger')
j = s.joints
BODY, PALE, APRICOT, INK, MUSTARD, PAPER, LEAD, HORN = range(8)
random.seed(5)
J = dict(hips=(0, .92, -.62), chest=(0, .92, -.12), neck=(0, 1.00, .38), head=(0, 1.02, .66),
         tail=(0, .96, -.92), tail2=(0, 1.18, -1.28), tail3=(0, 1.60, -1.34), nib=(0, 1.92, -1.02),
         fuL=(.20, .84, .26), flL=(.23, .46, .14), buL=(.17, .86, -.72), blL=(.20, .50, -.54), bfL=(.19, .25, -.84))
P = dict(hips='', chest='hips', neck='chest', head='neck', tail='hips', tail2='tail', tail3='tail2', nib='tail3', fuL='chest', flL='fuL', buL='hips', blL='buL', bfL='blL')
for n in [n for n in J if n[-1] == 'L']:
    J[n[:-1] + 'R'] = tuple(mir(J[n]))
    P[n[:-1] + 'R'] = P[n][:-1] + 'R' if P[n][-1] == 'L' else P[n]
b = Beast('charcoal_manticore', J, P)
belly = lambda c, m: PALE if c.y < .70 else BODY
b.limb('hips', s, 'hips', j['Bone'], j['Bone.005>'], (0, .90, -.92), (0, .90, -.22), 1.05, .80, belly, level1=40, shape=lambda u: V((u.x, max(u.y, -.13), u.z)))   # without the root of the tiger's tail
b.limb('chest', s, 'chest', j['Bone.001'], j['Bone.001>'], (0, .90, -.22), (0, .98, .30), 1.45, 1.10, belly, level1=44)
b.limb('neck', s, 'neck', j['Neck2'], j['Neck3>'], (0, 1.00, .30), (0, 1.02, .66), 1.3, 1.1, BODY, level1=16)
# A lion's head: a broad skull, a long square muzzle with a chin, cheeks.
b.tube('head', [((0, 1.04, .52), .17, .17), ((0, 1.08, .70), .195, .185), ((0, 1.05, .86), .170, .145), ((0, .985, .97), .122, .108), ((0, .960, 1.06), .114, .092), ((0, .950, 1.11), .085, .066)], BODY, 9, 10, (3, 5), 1.10)
b.tube('head', [((0, .90, .80), .115, .07), ((0, .875, .98), .092, .060), ((0, .872, 1.05), .064, .044)], PALE, 4, 8, (1, 4), 1.1)
for k in (-1, 1):
    b.p['head'].ball(V((k * .060, .938, 1.055)) - b.J['head'], (.068, .056, .066), PALE, 8, 5, low=(4, 3))     # the pads of its whiskers
    b.p['head'].ball(V((k * .175, 1.225, .62)) - b.J['head'], (.062, .070, .035), BODY, 8, 5, low=None)     # round ears, half sunk in the mane
    b.spike('head', (k * .055, .905, 1.07), (k * .058, .815, 1.085), .018, PAPER, low=None)
for a, c, A2, B2, n, w, l in (('FrontLeg1_L', 'FrontLeg1_L>', J['fuL'], J['flL'], 'fu', 1.55, 18), ('FrontLeg2_L', 'FrontLeg2_L>', J['flL'], (.22, .12, .14), 'fl', 1.45, 16), ('BackLeg1_L', 'BackLeg1_L>', J['buL'], J['blL'], 'bu', 1.25, 18),
                              ('BackLeg2_L', 'BackLeg2_L>', J['blL'], J['bfL'], 'bl', 1.3, 14), ('BackLeg3_L', 'BackLeg3_L>', J['bfL'], (.19, .05, -.72), 'bf', 1.4, 20)):
    # Each piece of the tiger's leg has a flap of the skin above it: it ends at its own joints here, no wider than a leg is there.
    wide = dict(fu=(.13, .17), fl=(.10, .11), bu=(.13, .19), bl=(.09, .11), bf=(.10, .12))[n]
    up = dict(fu=-.22, bu=-.22, fl=-.14, bl=-.14, bf=-.20)[n]
    def shape(u, wide=wide, up=up):
        k = 1 - .30 * smooth(.2, 1, u.y)
        r = math.hypot(u.x / (wide[0] * k), u.z / (wide[1] * k))
        f = 1 / r if r > 1 else 1
        return V((u.x * f, min(max(u.y, up), 1.12), u.z * f))
    b.limb(n + 'L', s, n, j[a], j[c], A2, B2, w, w, BODY, level1=l, shape=shape)
b.limb('flL', s, 'ff', j['FrontLeg3_L'], j['FrontLeg3_L>'], (.22, .13, .14), (.22, .05, .25), 1.7, 1.6, BODY, level1=34)

# The mane: a full ruff of smudged charcoal all round the head, three layers of broad strokes over a dark mass, heaviest on the chest.
N = b.J['neck']
b.p['neck'].ball(V((0, 1.00, .40)) - N, (.40, .43, .25), INK, 14, 9, .10, low=(7, 4))
b.p['neck'].ball(V((0, .74, .40)) - N, (.23, .26, .20), INK, 9, 6, .12, low=(5, 3))
for ring, (z, r0, l, n, fwd, mt) in enumerate(((.60, .25, .27, 13, .35, INK), (.46, .31, .31, 13, -.25, LEAD), (.28, .31, .34, 12, -.95, INK))):
    for i in range(n):
        a = TAU * (i + ring * .5) / n
        d = V((math.sin(a), math.cos(a), 0))
        low_ = max(-d.y, 0)
        o = V((0, 1.02, z)) + V((d.x * r0, d.y * r0 * (1.05 + .25 * low_), 0))
        ll = l * random.uniform(.85, 1.15) * (1 + .45 * low_)
        t = o + V((d.x, d.y, fwd)).normalized() * ll
        b.spike('neck', o, t, .115 * random.uniform(.9, 1.15), mt, side=V((0, 0, 1)).cross(d), thick=.32, low=(o - N, o - N + (t - o) * 1.05, .15) if (i + ring) % 2 == 0 and ring != 1 else None)
for i in range(5):
    a = V((0, 1.12 - .02 * i, .05 - .13 * i))
    b.spike('chest', a, a + V((.05 * (i % 2 * 2 - 1), .16, -.22)), .05, INK, low=i % 2 == 0)
for k in (-1, 1):
    b.p['head'].ball(V((k * .098, 1.118, .915)) - b.J['head'], (.036, .026, .040), APRICOT, 7, 5, low=(4, 3))
    b.spike('head', (k * .165, 1.215, .84), (k * .030, 1.130, .940), .026, INK, side=Y, low=None)
    b.spike('flL' if k > 0 else 'flR', (k * .22, .10, .02), (k * .26, .16, -.14), .03, INK)
b.p['head'].ball(V((0, 1.010, 1.085)) - b.J['head'], (.058, .036, .045), INK, 6, 4, low=(4, 3))
b.p['chest'].ball(V((.255, .88, .02)) - b.J['chest'], (.05, .09, .10), MUSTARD, 7, 5, .2, low=(5, 3))

# The tail, over its back like a raised pen: the nib is brass, split, with ink in the slit.
T = [b.J[n] for n in ('tail', 'tail2', 'tail3', 'nib')]
b.tube('tail', [((0, .92, -.84), .075), ((0, 1.02, -1.10), .062), ((0, 1.21, -1.30), .052)], BODY, 4, 7, (1, 4), 1.14)
b.tube('tail2', [((0, 1.15, -1.27), .054), ((0, 1.38, -1.38), .048), ((0, 1.64, -1.33), .044)], BODY, 4, 7, (1, 4), 1.14)
b.tube('tail3', [((0, 1.57, -1.35), .046), ((0, 1.80, -1.22), .044), ((0, 1.94, -1.00), .050)], INK, 4, 7, (1, 4), 1.14)
a, c = V((0, 1.92, -1.04)), V((0, 1.80, -.44))
d, up = (c - a).normalized(), V((0, .97, .22))
b.tube('nib', [(a, .055, .05), (a + d * .16, .135, .055), (a + d * .32, .105, .036), (c, .006, .006)], HORN, 6, 8, (3, 4), 1.1)
b.tube('nib', [(a + d * .22 + up * .042, .018), (a + d * .50 + up * .012, .010)], INK, 2, 4, (1, 3), 1.2)
b.p['nib'].ball(c - d * .05 - b.J['nib'], (.030, .030, .05), APRICOT, 6, 4, low=(4, 3))

BALL = V((.19, .03, -.70))
PAW = V((.22, .03, .24))
b.feet(dict(bfL=('buL', 'blL', (0, 0, 1), BALL), bfR=('buR', 'blR', (0, 0, 1), mir(BALL))))
b.budget(2940, 760)
b.toe, b.scale = .10, 1.15


def fore(L=None, R=None, up=0):
    """The front paws, (x, z, y): the elbows bend back, or up (0..1) where it crouches behind its paws, which are one piece with the forearms."""
    out = {}
    for q, at in (('L', L), ('R', R)):
        at = at or (SIDE[q] * PAW.x, PAW.z, 0)
        out['fl' + q] = ('fu' + q, PAW if q == 'L' else mir(PAW), V((at[0], PAW.y + at[2], at[1])), V((SIDE[q] * .25, .55 + .95 * up, -1)))
    return out


def tail(t, up=0, side=0, curl=0, w=1):
    """The nib over its back: up raises it, curl brings it forward over the head (degrees)."""
    return dict(tail=rot(up * .5, side + w * 4 * math.sin(TAU * (t - .1))), tail2=rot(up * .3 + curl * .4 + w * 2 * math.sin(TAU * t), side * .6 + w * 6 * math.sin(TAU * (t - .2))), tail3=rot(curl + w * 3 * math.sin(TAU * (t - .2)), side * .6 + w * 8 * math.sin(TAU * (t - .3))), nib=rot(curl * .6 + w * 4 * math.sin(TAU * (t - .35))))


def idle(t):
    s1, c1 = math.sin(TAU * t), math.sin(TAU * (t - .2))
    return b.key((0, .010 * s1 - .015, 0), dict(chest=rot(1 * s1), neck=rot(6 - 2 * c1, 5 * math.sin(TAU * (t - .3))), head=rot(4 + 2 * c1, 6 * math.sin(TAU * (t - .36))), **tail(t)), tips=fore())


def prowl(stride, duty, lift, offs, f2):
    """offs: when each paw lands (front left, front right, hind left, hind right)."""
    def f(t):
        front, hind = [], {}
        for i, q in enumerate('LR'):
            u = (t - offs[i]) % 1
            z, y = step(u, duty, stride * duty, lift)
            front.append((SIDE[q] * .17, PAW.z + z, y))
            u = (t - offs[2 + i]) % 1
            z, y = step(u, duty, stride * duty, lift * .9)
            hind['bf' + q] = (SIDE[q] * .15, BALL.z + z, y, .55 * smooth(duty * .55, duty, u) * (1 - smooth(duty, duty + .25, u)) - .2 * smooth(.8, .98, u), 0)
        root, r = f2(t)
        return b.key(root, r, hind, tips=fore(*front))
    return f


def walk_body(t):
    sw, bob = math.sin(TAU * (t - .06)), math.cos(2 * TAU * (t - .06))
    return (.02 * sw, -.05 - .012 * bob, 0), dict(hips=rot(0, 5 * math.cos(TAU * t), 2 * sw), chest=rot(1 + 1.5 * bob, -8 * math.cos(TAU * t), -3 * sw), neck=rot(16 - 3 * bob, 3 * math.cos(TAU * t)), head=rot(-6 + 3 * bob), **tail(t))


def run_body(t):
    a = TAU * (t - .02)
    return (0, -.07 + .05 * math.sin(a), 0), dict(hips=rot(-11 * math.cos(a)), chest=rot(20 * math.cos(a) + 2), neck=rot(8 - 9 * math.cos(a)), head=rot(-4 + 2 * math.cos(a)), tail=rot(10 * math.cos(a) - 12), tail2=rot(-8 + 7 * math.cos(a - .6)), tail3=rot(-12 + 8 * math.cos(a - 1)), nib=rot(8 * math.cos(a - 1.4)))


# A swipe of the right forepaw, down through the front at half of the clip.
def attack(t):
    w = smooth(0, .30, t) * (1 - smooth(.38, .49, t))
    go = smooth(.39, .50, t) * (1 - smooth(.66, 1, t))
    air = smooth(.04, .16, t) * (1 - smooth(.84, .98, t))
    paw = V((-PAW.x, PAW.z, 0)).lerp(V((-.48, .52, .92)), w).lerp(V((.10, .92, .26)), go)
    if t > .66:
        paw.z += .10 * math.sin(math.pi * clamp01((t - .66) / .34))
    r = dict(hips=rot(-9 * w + 2 * go), chest=rot(-13 * w + 5 * go, -12 * w + 16 * go, 5 * w - 4 * go), neck=rot(-4 * w + 8 * go, 8 * w - 8 * go), head=rot(8 * w - 2 * go, 6 * w - 6 * go), **tail(t, 8 * w, -10 * w + 12 * go, 6 * go, .4))
    return b.key((.04 * air, -.05 * w - .07 * go, -.08 * w + .12 * go), r, tips=fore(None, tuple(paw)))


# Nib Pounce in three. The brace: it goes flat, rump up and swaying, the nib drawn back like an arrow and shaking.
def low_(d, s1=0):
    return dict(hips=rot(13 * d, 5 * s1 * d), chest=rot(-3 * d, -3 * s1 * d), neck=rot(-2 * d), head=rot(-16 * d, -2 * s1 * d), tail=rot(-14 * d), tail2=rot(-10 * d), tail3=rot(34 * d + 4 * s1), nib=rot(26 * d + 5 * s1))


def brace(t):
    d = smooth(0, .36, t)
    coil = smooth(.70, 1, t)
    s1 = math.sin(TAU * 3 * max(t - .34, 0)) * smooth(.34, .45, t) * (1 - .6 * coil)
    return b.key((.02 * s1, -.17 * d - .02 * coil, -.06 * d - .10 * coil), low_(d, s1), tips=fore((PAW.x + .06 * d, PAW.z + .50 * d, 0), (-PAW.x - .06 * d, PAW.z + .50 * d, 0), d))


# The leap: one bound a cycle, all four paws together, stretched as long as it gets; the nib is over its head and points the way.
LEAP = 4.2
def rush(t):
    a = TAU * t
    hop = math.sin(math.pi * clamp01((t - .10) / .78))
    ext = .5 - .5 * math.cos(TAU * clamp01((t - .06) / .86))
    front = [(SIDE[q] * .15, PAW.z - .10 + .62 * ext, .06 + .62 * hop) for q in 'LR']
    hind = {'bf' + q: (SIDE[q] * .16, BALL.z + .42 - .98 * ext, .02 + .50 * hop, .2 + 1.1 * ext, 0) for q in 'LR'}
    r = dict(hips=rot(-10 * math.cos(a) * -1 - 4), chest=rot(-8 + 16 * (1 - ext)), neck=rot(2), head=rot(6), tail=rot(-30), tail2=rot(8), tail3=rot(48 + 8 * ext), nib=rot(30))
    return b.key((0, -.14 + .40 * hop, 0), r, hind, tips=fore(*front))


def winded(t):
    stop, up = smooth(0, .18, t), smooth(.78, 1, t)
    d, skid = stop * (1 - up), 1 - smooth(.06, .24, t)
    puff = math.sin(TAU * 2.5 * max(t - .18, 0)) * d
    r = dict(hips=rot(14 * skid + 3 * d), chest=rot(-8 * skid + 2 * puff), neck=rot(14 * d), head=rot(14 * d - 3 * puff, 6 * math.sin(TAU * 2 * t) * d), tail=rot(-30 * skid - 34 * d), tail2=rot(8 * skid - 26 * d), tail3=rot(40 * skid - 10 * d, 10 * d), nib=rot(20 * skid - 10 * d))
    return b.key((0, -.12 * max(skid, d) + .008 * puff, -.10 * skid), r, tips=fore((PAW.x + .05, PAW.z + .42 * max(skid, d), 0), (-PAW.x - .05, PAW.z + .34 * max(skid, d), 0), max(skid, d)))


def hurt(t):
    h = math.exp(-2.8 * t) * smooth(-.04, .14, t) * (1 - smooth(.72, 1, t)) * 1.25
    return b.key((.03 * h, -.06 * h, -.10 * h), dict(hips=rot(6 * h, -8 * h), chest=rot(-8 * h, 14 * h), neck=rot(-12 * h, 18 * h), head=rot(-6 * h, 14 * h), **tail(t, 14 * h, 14 * h, -10 * h, .3)), tips=fore())


# The legs fold and it rolls onto its side; the nib comes down last.
REST = b.drape(dict(hips=rot(0, 0, 82), chest=rot(0, 6, 4), neck=rot(8, 0, -6), head=rot(10, 8), tail=rot(-60, 0, 0), tail2=rot(-30), tail3=rot(-20), fuL=rot(-40), fuR=rot(-20), flL=rot(20), flR=rot(10), buL=rot(-24), buR=rot(-6), blL=rot(20), blR=rot(8)), root=(.1, 0), sink=.07)
fall = b.fall(REST, bounce=lambda f: dict(tail=rot(14 * math.sin(math.pi * f))))


def death(t):
    return b.key((0, -.05, 0), tail(0, w=.2), tips=fore()) if t == 0 else fall(t)


WALK, WD, RUN, RD = 1.05, .64, 2.3, .30
OW, OR = (.25, .75, 0, .5), (.46, .56, .0, .10)
w_, r_ = b.clip('walk', .95, 16, True, prowl(WALK, WD, .10, OW, walk_body), WALK), b.clip('run', .52, 16, True, prowl(RUN, RD, .20, OR, run_body), RUN)
for c, o, dt in ((w_, OW, WD), (r_, OR, RD)):
    print('REACH fore paws slide (mm)', c['name'], [round(1000 * slide(c, [(n, (PAW if n[-1] == 'L' else mir(PAW)) - b.J[n], lambda t, o=o[i], dt=dt: .04 < (t - o) % 1 < dt - .04)]), 1) for i, n in enumerate(('flL', 'flR'))])
b.finish([b.clip('idle', 2.8, 8, True, idle), w_, r_, b.reach_of(b.clip('attack', .9, 15, False, attack), ['flR']), b.clip('brace', .75, 10, False, brace), b.clip('rush', .32, 12, True, rush, LEAP), b.clip('winded', 1.2, 13, False, winded),
          b.clip('hurt', .4, 7, False, hurt), b.clip('death', .8, 13, False, death, ground=True)], s.info['credit'], dict(walk=[('bfL', 0, WD), ('bfR', .5, WD)], run=[('bfL', 0, RD), ('bfR', -.10, RD)]))
