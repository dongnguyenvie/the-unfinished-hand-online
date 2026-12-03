# Crosshatch Fiend (Ác Quỷ Nét Gạch): a brute built from angry, overlapping pen strokes that refuse to stay inside the lines.
# From the Werewolf of br-n518 (CC0 1.0): trunk, arms, hands, thighs and shins. Ours: the proportions (one shoulder twice the other, a waist, a bent beast's
# leg), the horned head, the ribs, the strokes it frays into, every clip.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from beast import *

s = Source('werewolf')
j = s.joints
BODY, PALE, BRICK, INK, MUSTARD, PAPER, LEAD, HORN = range(8)
J = dict(hips=(0, 1.02, -.16), chest=(0, 1.16, -.12), head=(0, 1.80, .34),
         uaL=(.50, 1.76, .06), laL=(.76, 1.28, .02), hdL=(.80, .76, .24), ulL=(.19, .98, -.16), llL=(.33, .64, .16), ftL=(.33, .38, -.22))
P = dict(hips='', chest='hips', head='chest', uaL='chest', laL='uaL', hdL='laL', ulL='hips', llL='ulL', ftL='llL')
for n in [n for n in J if n[-1] == 'L']:
    J[n[:-1] + 'R'] = tuple(mir(J[n]))
    P[n[:-1] + 'R'] = P[n][:-1] + 'R' if P[n][-1] == 'L' else P[n]
J.update(uaR=(-.60, 1.86, .06), laR=(-.92, 1.32, .00), hdR=(-.96, .70, .24))
b = Beast('crosshatch_fiend', J, P)

# The trunk: wide over a waist, bent far forward.
b.tube('hips', [((0, 1.30, -.10), .17, .14), ((0, 1.14, -.14), .145, .13), ((0, .98, -.18), .20, .18), ((0, .84, -.15), .18, .17), ((0, .72, -.10), .08, .08)], BODY, 6, 9, (3, 5), 1.08)
b.limb('chest', s, 'torso', j['spine'], j['spine>'], (0, 1.14, -.16), (0, 1.88, .12), 1.45, 1.75, BODY, level1=46)
b.p['chest'].ball(V((-.42, 1.88, -.02)) - b.J['chest'], (.38, .30, .34), BODY, 12, 8, .22, low=(6, 4))    # the heavy shoulder
b.p['chest'].ball(V((.36, 1.76, .02)) - b.J['chest'], (.25, .22, .25), BODY, 9, 6, .2, low=(5, 4))
for side, g in (('L', 1.0), ('R', 1.3)):
    k = SIDE[side]
    A, B, C = b.J['ua' + side], b.J['la' + side], b.J['hd' + side]
    o = dict(sref=Y, dref=X * k, both=False)
    q = (A - B).normalized()
    b.tube('ua' + side, [(A + q * .06, .10 * g), (A, .165 * g), (A.lerp(B, .4), .160 * g), (A.lerp(B, .8), .115 * g), (B, .100 * g)], BODY, 7, 8, (2, 5), 1.10)
    b.tube('la' + side, [(B + q * .04, .085 * g), (B, .115 * g), (B.lerp(C, .28), .165 * g), (B.lerp(C, .7), .120 * g), (C, .085 * g)], BODY, 7, 8, (2, 5), 1.10)
    b.limb('hd' + side, s, 'hd', j['hand_L'], j['hand_L>'], C, C + V((0, -.17, .05)) * g, 2.2 * g, 2.0 * g, INK, level1=30, **o)
    # strokes that ran past the line of the forearm and the shoulder
    for i in range(5):
        a = B.lerp(C, .1 + .17 * i) + V((k * .10 * g, 0, -.06))
        b.spike('la' + side, a, a + V((k * .16, .20, -.14)) * g, .035 * g, INK, low=i in (1, 3))
for i in range(7):
    a = V((-.42, 1.88, -.02)) + V((math.sin(i * .9 - 2.6) * .26, .20 + .03 * (i % 2), math.cos(i * .9 - 2.6) * .24))
    b.spike('chest', a, a + V(((a.x + .40) * .5 - .10, .24 + .05 * (i % 3), -.16 + (a.z) * .3)), .055, INK, low=i in (1, 3, 5))
for i in range(3):
    a = V((.26 + .09 * i, 1.92 - .04 * i, -.06))
    b.spike('chest', a, a + V((.07, .16, -.14)), .04, INK, low=i == 1)

# Between the ribs it burns, in rose brick.
at = V((0, 1.47, .31))
b.p['chest'].ball(at - b.J['chest'], (.27, .27, .20), BRICK, 10, 7, low=(5, 3))
for k in (-1, 1):
    for i, y in enumerate((1.62, 1.50, 1.38)):
        w = .27 - .03 * i
        b.tube('chest', [((0, y - .06, .555 - .035 * i), .030), ((k * w * .66, y - .01, .490 - .035 * i), .032), ((k * w * 1.15, y + .06, .32 - .05 * i), .024)], INK, 3, 5, (1, 3) if i == 1 else None, 1.4)
b.tube('chest', [((0, 1.64, .54), .03), ((0, 1.26, .44), .022)], INK, 2, 5, (1, 3), 1.2)

# The same down its back, where the camera sees it.
b.p['chest'].ball(V((-.02, 1.70, -.10)) - b.J['chest'], (.24, .30, .20), BRICK, 10, 7, low=(5, 3))
for i, (y, z, w) in enumerate(((1.90, -.18, .26), (1.72, -.28, .31), (1.53, -.28, .27))):
    for k in (-1, 1):
        b.tube('chest', [((-.02, y + .05, z - .05), .030), ((-.02 + k * w * .6, y + .02, z - .01), .036), ((-.02 + k * w, y - .07, z + .13), .020)], INK, 3, 5, (1, 3) if i < 2 else None, 1.4)

# The head: a wedge hung low between the shoulders; the horns are wider than it is.
H = b.J['head']
b.tube('head', [((0, 1.79, 0.20), .12, .13), ((0, 1.85, 0.38), .145, .14), ((0, 1.77, 0.56), .10, .10), ((0, 1.68, 0.74), .062, .055)], BODY, 7, 8, (3, 5), 1.08)
b.tube('head', [((0, 1.73, 0.40), .09, .05), ((0, 1.62, 0.66), .045, .03)], INK, 3, 6, (1, 4))
for k in (-1, 1):
    b.spike('head', (k * .15, 1.95, 0.44), (k * .02, 1.80, 0.64), .035, INK, side=Y)
    b.p['head'].ball(V((k * .088, 1.81, 0.55)) - H, (.026, .022, .03), BRICK, 7, 5, low=(4, 3))
    b.spike('head', (k * .035, 1.67, 0.68), (k * .045, 1.58, 0.72), .016, PAPER, low=None)
# Both horns go up before they curve: from the game's camera they stand clear of the face. The left one is half as long again.
b.tube('head', [((.09, 1.92, .40), .100), ((.30, 2.06, .28), .112), ((.50, 2.34, .18), .096), ((.55, 2.68, .18), .070), ((.42, 2.96, .30), .038), ((.24, 3.08, .42), .006)], INK, 12, 7, (4, 4), 1.10)
b.tube('head', [((-.09, 1.92, .40), .095), ((-.28, 2.04, .28), .104), ((-.46, 2.26, .20), .086), ((-.50, 2.50, .24), .056), ((-.38, 2.66, .36), .006)], INK, 9, 7, (3, 4), 1.10)
b.p['chest'].ball(V((.24, 1.82, .20)) - b.J['chest'], (.075, .06, .05), MUSTARD, 7, 5, .2, low=(4, 3))

# The werewolf's thigh and shin reach far into each other: each ends at its own joint here, narrower there.
END = lambda u: V((u.x * (1 - .35 * clamp01(u.y)), min(max(u.y, -.12), 1.06), u.z * (1 - .35 * clamp01(u.y))))
b.limb('ulL', s, 'ul', j['thigh_L'], j['thigh_L>'], J['ulL'], J['llL'], 1.45, 1.9, BODY, level1=18, shape=END)
b.limb('llL', s, 'll', j['shin_L'], j['shin_L>'], J['llL'], J['ftL'], 1.15, 1.25, BODY, level1=16, shape=END)
# Below the shin it frays: strokes that cross, and stop at the ground.
for side in 'LR':
    k = SIDE[side]
    h = b.J['ft' + side]
    n = 'ft' + side
    for i, (dx, dz, tx, tz, w) in enumerate(((.05, .02, -.07, .16, .048), (-.05, .02, .08, .13, .045), (0, -.05, .02, -.02, .042), (.02, .05, .11, .05, .036), (-.03, .04, -.11, .04, .036))):
        b.spike(n, h + V((k * dx, .06, dz)), V((h.x + k * tx, .0, h.z + .22 + tz)), w, INK if i < 3 else BODY, thick=.9, low=i < 3)
    for i in range(3):
        a = b.J['ll' + side].lerp(h, .35 + .2 * i) + V((0, 0, -.06))
        b.spike('ll' + side, a, a + V((k * (.06 - .06 * i), -.16, -.14)), .03, INK, low=i == 1)

b.feet(dict(ftL=('ulL', 'llL', (.25, 0, 1), (.33, .0, .06)), ftR=('ulR', 'llR', (-.25, 0, 1), (-.33, .0, .06))))


b.budget(2940, 785)
b.scale, b.toe = 1.15, .17
HAND = {q: b.J['hd' + q].copy() for q in 'LR'}


def arms(L, R, elbow=None):
    """The wrists, in figure space; the elbows stand out behind."""
    return {'hd' + q: ('ua' + q, 'la' + q, at, (elbow or {}).get(q) or V((SIDE[q] * .8, .1, -.7))) for q, at in (('L', L), ('R', R))}


def idle(t):
    s1, c1 = math.sin(TAU * t), math.sin(TAU * (t - .2))
    return b.key((0, .014 * s1 - .02, 0), dict(chest=rot(2 * s1), head=rot(-3 * c1, 9 * math.sin(TAU * (t - .3))), hdL=rot(6 * c1), hdR=rot(6 * s1)),
                 reach=arms(HAND['L'] + V((.02 * s1, .03 * s1, .02)), HAND['R'] + V((-.02 * c1, .03 * c1, .02))))


# On bent legs, knees up, the big arm swinging low.
WALK, DUTY = 1.15, .60
def walk(t):
    feet = {}
    for q, off in (('L', 0), ('R', .5)):
        u = (t + off) % 1
        z, y = step(u, DUTY, WALK * DUTY, .17)
        feet['ft' + q] = (SIDE[q] * .24, z + .02, y, .50 * smooth(DUTY * .55, DUTY, u) * (1 - smooth(DUTY, DUTY + .25, u)) - .25 * smooth(.80, .98, u), SIDE[q] * .1)
    sw, bob, sway = math.cos(TAU * (t - .05)), math.cos(2 * TAU * (t - .08)), math.sin(TAU * (t - .06))
    return b.key((.05 * sway, -.07 - .03 * bob, .02), dict(hips=rot(4, 6 * sw, -4 * sway), chest=rot(6 + 2 * bob, -14 * sw, 6 * sway), head=rot(-6 - 3 * bob, 8 * sw)), feet,
                 arms(V((.80, .84 + .05 * abs(sw), .22 - .36 * math.cos(TAU * (t - .10)))), V((-.98, .74 + .05 * abs(sw), .22 + .40 * math.cos(TAU * (t - .14))))))


# Jagged Cleave: both arms drawn back round its right side, then the two of them across the whole front; in the middle of it at half of the clip.
def attack(t):
    w = smooth(0, .28, t) * (1 - smooth(.38, .48, t))
    cut = smooth(.36, .63, t)
    back = smooth(.74, 1, t)
    go = smooth(.38, .46, t) * (1 - back)
    shake = math.sin(t * 140) * .012 * smooth(.2, .28, t) * (1 - smooth(.34, .38, t))
    a = math.radians(-118 + 225 * cut)
    def on(r, y, lag):
        q = a - math.radians(lag)
        return V((math.sin(q) * r, y, math.cos(q) * r + .10))
    R0, L0 = V((-1.10, 1.50, -.50)), V((-.30, 1.36, .56))
    way = lambda rest, cock, now: track(t, (0, rest), (.28, cock), (.37, cock)) if t < .37 else (mix(cock, now, smooth(.37, .43, t)) if t < .74 else mix(now, rest, back) + V((0, 0, .15)) * math.sin(math.pi * back))
    R = way(HAND['R'], R0, on(1.22, 1.02 - .16 * math.sin(math.pi * cut), 0)) + V((shake, shake, 0))
    L = way(HAND['L'], L0, on(.86, 1.20 - .10 * math.sin(math.pi * cut), -22))
    yaw = -40 * w + 36 * smooth(.40, .60, t) * (1 - back)
    out = smooth(.34, .46, t) * (1 - smooth(.80, .96, t))
    feet = dict(ftR=(-.33, .06 + .26 * out, .10 * math.sin(math.pi * clamp01((t - .34) / .12)) + .06 * math.sin(math.pi * clamp01((t - .80) / .16)), 0, 0))
    return b.key((.03 * w, -.07 * w - .13 * go, -.05 * w + .12 * go), dict(hips=rot(4 * go, yaw * .3), chest=rot(4 * w + 18 * go, yaw * .7, 6 * w - 6 * go), head=rot(-4 * w - 12 * go, -yaw * .55)), feet, arms(L, R, dict(R=V((-.8, .5, -.6)), L=V((.5, .6, -.5)))))


# Ink-Crack Slam: it rears, both fists as high as they go between the horns and held there; both on the page at half of the clip, and it stays down over them.
UP = dict(L=V((.34, 2.62, -.10)), R=V((-.40, 2.74, -.12)))
HIT = dict(L=V((.30, .24, .92)), R=V((-.32, .24, .94)))
def slam(t):
    up = smooth(0, .24, t)
    fall_ = clamp01((t - .42) / .08) ** 1.6
    back = smooth(.72, 1, t)
    push = smooth(.24, .42, t) * (1 - fall_)
    shake = math.sin(t * 200) * .012 * push
    jolt = math.exp(-max(t - .5, 0) * 24) * math.sin(max(t - .5, 0) * 80) * 5 if t > .5 else 0
    rear, bend = up * (1 - fall_), fall_ * (1 - back)
    hands = {}
    for q in 'LR':
        k = SIDE[q]
        if t < .42:
            side = V((k * 1.25, 1.75, .35))
            hands[q] = mix(mix(HAND[q], side, up), mix(side, UP[q], up), up) + V((shake, .04 * push, shake))
        elif t < .72:
            c = V((UP[q].x, 2.2, 1.1))
            hands[q] = mix(mix(UP[q], c, fall_), mix(c, HIT[q], fall_), fall_)
        else:
            hands[q] = mix(HIT[q], HAND[q], back) + V((k * .10, .08, 0)) * math.sin(math.pi * back)
    r = dict(hips=rot(-8 * rear + 20 * bend), chest=rot(-20 * rear - 4 * push + 44 * bend + jolt), head=rot(2 * rear - 52 * bend), hdL=rot(-60 * bend), hdR=rot(-60 * bend))
    return b.key((0, .04 * rear - .30 * bend, -.14 * rear + .02 * bend), r, None, arms(hands['L'], hands['R'], {q: V((SIDE[q], .2 + .3 * rear, -.1)) for q in 'LR'}))


def hurt(t):
    h = math.exp(-2.8 * t) * smooth(-.04, .14, t) * (1 - smooth(.72, 1, t)) * 1.25
    return b.key((.02 * h, -.06 * h, -.12 * h), dict(hips=rot(-8 * h), chest=rot(-18 * h, -22 * h, -6 * h), head=rot(-18 * h, 26 * h)), None, arms(HAND['L'] + V((.20, .40, .05)) * h, HAND['R'] + V((-.10, .16, -.22)) * h))


# It goes down on its face, horns first.
REST = b.drape(dict(hips=rot(64, 0, 4), chest=rot(22, 0, -6), head=rot(-20, 10), uaL=rot(-110, 0, 30), uaR=rot(-120, 0, -40), laL=rot(-20), laR=rot(-10), ulL=rot(-6, 20), ulR=rot(10, -24), llL=rot(40), llR=rot(20), ftL=rot(20), ftR=rot(30)), root=(0, .25), sink=.08)
death = b.fall(REST)

b.finish([b.clip('idle', 2.6, 8, True, idle), b.clip('walk', .95, 16, True, walk, WALK), b.reach_of(b.clip('attack', 1.2, 21, False, attack), ['hdL', 'hdR']), b.reach_of(b.clip('slam', 2.0, 29, False, slam), ['hdL', 'hdR']),
          b.clip('hurt', .45, 7, False, hurt), b.clip('death', .8, 13, False, death, ground=True)], s.info['credit'], dict(walk=[('ftL', 0, DUTY), ('ftR', .5, DUTY)]))
