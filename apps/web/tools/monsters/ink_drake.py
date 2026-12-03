# Ink-Drake (Giao Long Mực Loang): a wingless river-drake drawn in one long, wet brushstroke that never quite dried.
# From Cethiel's Dragon 3D of Drummyfish (CC0 1.0): skull, jaw and forelegs. Ours: the stroke of a body, the fin, the gills, every clip.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from beast import *

s = Source('cethiel')
j = s.joints
BODY, PALE, LEAF, INK, MUSTARD, PAPER, LEAD, HORN = range(8)
# The stroke: where the brush went, and how hard it pressed.
LINE = [((.02, 1.22, 1.06), .105), ((-.08, 1.18, .80), .13), ((-.10, .88, .62), .155), ((.02, .52, .50), .19), ((.22, .30, .24), .215), ((.36, .23, -.10), .21), ((.16, .21, -.42), .195), ((-.24, .19, -.60), .172),
        ((-.54, .17, -.90), .146), ((-.42, .15, -1.26), .118), ((.02, .13, -1.46), .090), ((.40, .16, -1.72), .062), ((.36, .38, -2.06), .030)]
NAMES = ['n1', 'n2', 'chest', 's1', 's2', 's3', 's4', 's5', 's6', 'tip']
CUT = [1, 2, 3, 4.2, 5.4, 6.6, 7.8, 9, 10.2, 11.2, 12]
at = lambda x: (lambda i, t: tuple(q for q in (V(LINE[i][0]).lerp(V(LINE[min(i + 1, 12)][0]), t), LINE[i][1] * (1 - t) + LINE[min(i + 1, 12)][1] * t)))(min(int(x), 11), x - min(int(x), 11))
curve = spline([(V(q), r) for q, r in LINE], 120)
on = lambda x: curve[round(x * 10)]
J, P = dict(chest=tuple(on(4.2)[0])), dict(chest='')
for i, n in enumerate(NAMES):                                           # the chest is the root: the neck hangs on its front, the body on its back
    if n == 'n2':
        J[n], P[n] = tuple(on(3.4)[0]), 'chest'
    elif n == 'n1':
        J[n], P[n] = tuple(on(2)[0]), 'n2'
    elif n != 'chest':
        J[n], P[n] = tuple(on(CUT[i])[0]), NAMES[i - 1]
J = {n: J[n] for n in ('chest', 'n2', 'n1', 's1', 's2', 's3', 's4', 's5', 's6', 'tip')}
J['head'], P['head'] = tuple(on(1)[0]), 'n1'
J['jaw'], P['jaw'] = (0, 1.10, 1.12), 'head'
c0 = on(4.2)[0]
J.update(fuL=(.36, .30, .34), flL=(.50, .22, .16), fuR=(.06, .30, .44), flR=(-.10, .22, .34))
P.update(fuL='chest', flL='fuL', fuR='chest', flR='fuR')
b = Beast('ink_drake', J, P)
for i, n in enumerate(NAMES):
    a, c = CUT[i] - (.35 if i else .2), CUT[i + 1] + .35 if n != 'tip' else 12
    k = 5 if n != 'tip' else 4
    ring = [on(min(max(a + (c - a) * q / k, 0), 12)) for q in range(k + 1)]
    ring = [(v, r * (.80 if 0 < i and q == 0 else .86 if q == k and n != 'tip' else 1)) for q, (v, r) in enumerate(ring)]
    b.tube(n, [(v, r * 1.08, r * .95) for v, r in ring], BODY, k, 8, (2, 5), 1.10)
    # the belly, paler; the fin, a row of wet flicks
    for q in range(2 if n != 'tip' else 1):
        x = CUT[i] + (CUT[i + 1] - CUT[i]) * (.25 + .5 * q)
        v, r = on(min(x, 12))
        w = on(min(x + .5, 12))[0]
        d = (w - v).normalized()
        up = (Y - d * Y.dot(d)).normalized()
        h = (.15 + .55 * r) * (1 if n not in ('n1',) else .9)
        b.spike(n, v + up * r * .75 - d * .02, v + up * (r + h) + d * h * .75, .085 if r > .1 else .05, LEAF, side=d, thick=.28, low=True)
for q in range(5):                                                      # where the brush lifted: split hairs
    v, r = on(11.6)
    e = on(12)[0]
    b.spike('tip', v, e + V((.07 * (q - 2), .10 + .05 * (q % 2), -.18 - .05 * (q % 3))), .028, INK, low=q % 2 == 0)

b.limb('head', s, 'head', j['jaw_upper'], j['jaw_upper>'], (0, 1.18, 1.02), (0, 1.08, 1.34), 1.05, 1.05, BODY, level1=60)
b.limb('jaw', s, 'jaw', j['jaw_lower'], j['jaw_lower>'], (0, 1.08, 1.06), (0, .95, 1.28), 1.0, 1.0, PALE, level1=20)
for k in (-1, 1):
    for q in range(3):                                                  # gills, still wet
        a = V((k * .09, 1.16 - .05 * q, 1.02 - .04 * q))
        b.spike('head', a, a + V((k * (.22 - .03 * q), .10 - .10 * q, -.20)), .045, LEAF, side=Y, thick=.3, low=q != 1)
    b.p['head'].ball(V((k * .085, 1.20, 1.16)) - b.J['head'], (.022, .028, .032), MUSTARD, 6, 4, low=(4, 3))
b.p['chest'].ball(V((.20, .16, .42)) - b.J['chest'], (.09, .07, .09), MUSTARD, 7, 5, .2, low=(5, 3))
for side in 'LR':
    k = SIDE[side]
    A, B = b.J['fu' + side], b.J['fl' + side]
    E_ = B + V((k * .06, -.17, .14))
    o = dict(both=False, dref=X)
    b.limb('fu' + side, s, 'fu', (.21, .50, .22), (.27, .30, .22), A, B, .75, .75, BODY, level1=18, **o)
    b.tube('fl' + side, [(B, .062), (B.lerp(E_, .6), .048), (E_, .045)], BODY, 3, 6, (1, 4), 1.1)
    for q in range(3):
        b.spike('fl' + side, E_ + V((0, 0, -.01)), E_ + V((k * (.05 * (q - 1) + .02), -.045, .13)), .025, INK, low=q != 1)
b.feet({})


b.budget(2940, 785)
SEG = ('s1', 's2', 's3', 's4', 's5', 's6', 'tip')
HEAD = {}                                                               # which way each piece points at rest (round y, its front end ahead)
for i, n in enumerate(NAMES):
    d = on(CUT[i])[0] - on(min(CUT[i + 1], 12))[0]
    HEAD[n] = math.degrees(math.atan2(d.x, d.z))
WAVE = 2.6                                                              # metres of body to one bend and back
LEN = {n: sum((on(CUT[j + 1])[0] - on(CUT[j])[0]).length for j in range(3, i)) + (on(CUT[i + 1])[0] - on(CUT[i])[0]).length / 2 for i, n in enumerate(NAMES) if i > 2}
TIPS = {q: b.J['fl' + q] + V((SIDE[q] * .06, -.17, .14)) for q in 'LR'}


AMP, TAB = 40, [(0, 0, 0)]                                             # the path by its length: (length, how far ahead, how far aside)
for i in range(400):
    a, h = TAB[-1], WAVE / 400
    th = math.radians(AMP) * math.sin(TAU * (a[0] + h / 2) / WAVE)
    TAB.append((a[0] + h, a[1] + h * math.cos(th), a[2] + h * math.sin(th)))
STRIDE = TAB[-1][1]
mean = sum(q[2] for q in TAB) / len(TAB)
def ahead(z):
    z %= STRIDE
    return min(TAB, key=lambda q: abs(q[1] - z))
arc = lambda t: ahead(STRIDE * t)[0]                                    # it covers ground evenly, so it runs along the path faster where that bends


def slither(t, amp, live=1):
    """Every piece turned to lie on one travelling wave (amp degrees to each side), `live` of the way there from the stroke it was drawn as. -> ({part: turn}, the chest's heading)."""
    s0 = arc(t)
    want = lambda n, s: amp * math.sin(TAU * (s0 - s) / WAVE)
    head = {n: HEAD[n] + (want(n, LEN[n]) - HEAD[n]) * live for n in SEG}
    c = (want('chest', 0) - HEAD['s1'] * 0) * live
    yaw = {n: head[n] - HEAD[n] for n in SEG}                           # turns from rest, in figure space
    r, prev = dict(chest=rot(0, c)), c
    for n in SEG:
        r[n] = rot(0, yaw[n] - prev)
        prev = yaw[n]
    return r, c


def paws(L=(0, 0, 0), R=(0, 0, 0), chest=None):
    """The forepaws from where they stand at rest: (x, z, y)."""
    return {'fl' + q: ('fu' + q, TIPS[q], V((TIPS[q].x + d[0], TIPS[q].y + d[2], TIPS[q].z + d[1])), V((SIDE[q], .5, -.6))) for q, d in (('L', L), ('R', R))}


def idle(t):
    s1, c1 = math.sin(TAU * t), math.sin(TAU * (t - .2))
    r = {n: rot(0, 4 * math.sin(TAU * (t - .14 * i)) * (1 + .15 * i)) for i, n in enumerate(SEG)}
    r['tip'] = r['tip'] @ rot(6 * c1)
    r.update(n2=rot(2 * s1, 3 * c1), n1=rot(-3 * s1, 4 * c1), head=rot(3 * c1, 7 * math.sin(TAU * (t - .3))), jaw=rot(4 + 3 * s1))
    return b.key((0, .004 * s1, 0), r, tips=paws())


# The whole body goes through the bend the chest has just left.
def walk(t):
    r, c = slither(t, AMP)
    x = ahead(STRIDE * t)[2] - mean
    s1 = math.sin(TAU * (t - .05))
    r.update(n2=rot(2, -c * .62), n1=rot(-2, -c * .30), head=rot(2, -c * .10 + 3 * s1), jaw=rot(4))
    r['tip'] = r['tip'] @ rot(-4)
    lift = lambda o: (lambda u: (0, .20 - .40 * u / .6 if u < .6 else -.20 + .40 * smooth(.6, 1, u), 0 if u < .6 else .10 * math.sin(math.pi * (u - .6) / .4)))((t * 2 + o) % 1)
    sh = V((x, 0, 0))
    turn = Quaternion(Y, math.radians(c))
    k = {}
    for q, o in (('L', 0), ('R', .5)):
        d = lift(o)
        at = b.J['chest'] + sh + turn @ (TIPS[q] - b.J['chest']) - TIPS[q]
        k[q] = (at.x, at.z + d[1], d[2])
    return b.key(sh, r, tips=paws(k['L'], k['R']))


# A bite: the neck folds back, and is straight at half of the clip.
def attack(t):
    w = smooth(0, .30, t) * (1 - smooth(.39, .49, t))
    go = smooth(.40, .50, t) * (1 - smooth(.64, 1, t))
    r = dict(chest=rot(-4 * w + 3 * go), n2=rot(-34 * w + 40 * go), n1=rot(18 * w + 10 * go), head=rot(20 * w - 40 * go), jaw=rot(34 * w + 30 * go * (1 - smooth(.49, .53, t))), s1=rot(4 * w - 3 * go, 8 * w - 6 * go), s2=rot(0, -8 * w + 8 * go))
    return b.key((0, 0, -.04 * w + .12 * go), r, tips=paws())


# Wet Ink Spit: it rears on its tail with its throat full, then throws its head: the drop leaves at half of the clip, up and forward.
def spit(t):
    w = smooth(0, .28, t) * (1 - smooth(.41, .50, t))
    go = smooth(.42, .50, t) * (1 - smooth(.68, 1, t))
    gulp = math.sin(TAU * 3 * t) * smooth(.12, .24, t) * (1 - smooth(.34, .42, t))
    r = dict(chest=rot(-20 * w + 2 * go), n2=rot(-30 * w + 12 * go + 3 * gulp), n1=rot(-6 * w + 8 * go - 4 * gulp), head=rot(40 * w - 44 * go + 4 * gulp), jaw=rot(-4 * w + 44 * go), s1=rot(22 * w - 2 * go, 6 * w), s2=rot(0, -10 * w), s5=rot(0, 10 * w - 8 * go), tip=rot(16 * w, 14 * w - 14 * go))
    return b.key((0, .16 * w, -.06 * w + .06 * go), r, tips=paws((.02 * w, .08 * w, .22 * w), (-.02 * w, .10 * w, .26 * w)))


def hurt(t):
    h = math.exp(-2.8 * t) * smooth(-.04, .14, t) * (1 - smooth(.72, 1, t)) * 1.25
    r = dict(chest=rot(-3 * h, 8 * h), n2=rot(-22 * h, 16 * h), n1=rot(8 * h, 14 * h), head=rot(-14 * h, 20 * h), jaw=rot(26 * h), s1=rot(3 * h, -14 * h), s2=rot(0, 16 * h), s3=rot(0, -12 * h), s5=rot(0, 12 * h), tip=rot(-14 * h, 20 * h))
    return b.key((0, 0, -.08 * h), r, tips=paws())


# The stroke runs out: the neck falls along the page, every piece rolls over and sinks until only the top of the line shows.
REST = b.drape(dict(chest=rot(0, 8, 12), n2=rot(40, 14), n1=rot(26, 10), head=rot(-30, 10), jaw=rot(8), s1=rot(0, -10, -12), s2=rot(0, 10), s4=rot(0, 12), s6=rot(0, -10)), sink=.13, limit=110, stiff=SEG[:-1])
fall_ = b.fall(REST, bounce=lambda f: {n: rot(0, 10 * math.sin(TAU * (f - .2 * i)) * (1 - f)) for i, n in enumerate(SEG)})


def death(t):
    if t == 0:
        return b.key(tips=paws())
    k, m = fall_(t)
    return k, m


w_ = b.clip('walk', 1.0, 16, True, walk, STRIDE)
# How far the body is from sliding sideways: each piece's middle must come to the place the chest's was at.
off = 0
for i, k in enumerate(w_['keys']):
    for n in SEG[:-1]:
        v = k[n][1]
        off = max(off, abs(v.x - b.J['chest'].x - (ahead(v.z - b.J['chest'].z + STRIDE * i / 16)[2] - mean)))
print('REACH off the path (mm)', round(off * 1000))
b.finish([b.clip('idle', 3.2, 12, True, idle), w_, b.reach_of(b.clip('attack', .8, 13, False, attack), ['head']), b.reach_of(b.clip('spit', 1.8, 25, False, spit), ['head']), b.clip('hurt', .4, 7, False, hurt), b.clip('death', .8, 13, False, death)], s.info['credit'])
