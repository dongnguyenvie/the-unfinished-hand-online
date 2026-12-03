# Sketch-Wyvern (Rồng Cánh Phác): a two-legged study of a winged beast; one wing was inked, the other left as bare wire.
# From the Low Poly Ice Dragon of xTerryx (CC0 1.0): trunk, neck, head, tail, legs. Ours: the proportions and the stance, both wings, every clip.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from beast import *

s = Source('ice_dragon')
j = s.joints
BODY, PALE, SLATE, INK, MUSTARD, PAPER, LEAD, HORN = range(8)
J = dict(hips=(0, .80, -.22), chest=(0, .88, -.05), neck=(0, 1.08, .30), neck2=(0, 1.34, .46), head=(0, 1.50, .66), tail=(0, .74, -.46), tail2=(0, .66, -.95), tail3=(0, .74, -1.45),
         ulL=(.17, .76, -.18), llL=(.25, .48, .16), ftL=(.25, .27, -.18),
         waL=(.14, 1.12, .12), wbL=(.62, 1.62, .06), wcL=(.62, 1.62, .06))
P = dict(hips='', chest='hips', neck='chest', neck2='neck', head='neck2', tail='hips', tail2='tail', tail3='tail2', ulL='hips', llL='ulL', ftL='llL', waL='chest', wbL='waL', wcL='wbL')
for n in [n for n in J if n[-1] == 'L']:
    J[n[:-1] + 'R'] = tuple(mir(J[n]))
    P[n[:-1] + 'R'] = P[n][:-1] + 'R' if P[n][-1] == 'L' else P[n]
J['wbR'] = J['wcR'] = (-.62, 1.60, .06)
b = Beast('sketch_wyvern', J, P)

under = lambda y: lambda c, m: PALE if c.y < y else BODY
b.limb('hips', s, 'hips', j['spine.002'], j['spine.004'], (0, .70, -.52), (0, .86, -.06), 1.15, 1.15, BODY, level1=34)
b.limb('chest', s, 'chest', j['spine.004'], j['spine.006'], (0, .84, -.14), (0, 1.10, .34), 1.25, 1.30, lambda c, m: PALE if c.y < .86 + c.z * .5 else BODY, level1=46)
b.limb('neck', s, 'neck', j['neck.001'], j['neck.002>'], (0, 1.04, .24), (0, 1.36, .49), 1.45, 1.35, BODY, level1=24)
b.limb('neck2', s, 'neck', j['neck.001'], j['neck.002>'], (0, 1.32, .43), (0, 1.51, .68), 1.15, 1.10, BODY, level1=20)
b.limb('head', s, 'head', j['head'], j['beak.002.T>'], (0, 1.50, .62), (0, 1.40, 1.16), 1.65, 1.60, BODY, level1=48)
b.limb('head', s, 'jaw', j['beak_001.B'], j['beak.002.B>'], (0, 1.40, .70), (0, 1.22, 1.06), 1.5, 1.25, SLATE)
b.limb('tail', s, 'tail', j['spine.001>'], j['spine'], (0, .76, -.38), (0, .66, -.98), 1.25, 1.25, BODY, level1=22)
b.limb('tail2', s, 'tail2', j['spine.007'], j['spine.008>'], (0, .68, -.90), (0, .73, -1.48), 1.25, 1.25, BODY, level1=20)
b.limb('tail3', s, 'tail3', j['spine.009'], j['spine.010>'], (0, .72, -1.40), (0, 1.02, -1.98), 1.3, 1.3, BODY, level1=18)
b.limb('ulL', s, 'ul', j['thigh.L'], j['thigh.L>'], J['ulL'], J['llL'], 1.5, 1.5, BODY, level1=16)
b.limb('llL', s, 'll', j['shin.L'], j['shin.L>'], J['llL'], J['ftL'], 1.35, 1.35, BODY, level1=16)
b.limb('ftL', s, 'ft', j['foot.L'], j['foot.L>'], J['ftL'], (.25, .05, -.10), 1.5, 1.5, SLATE, level1=24)

for k in (-1, 1):                                                       # horns swept back, one of them only begun
    b.tube('head', [((k * .07, 1.58, .70), .035), ((k * .13, 1.68, .56), .027), ((k * .15, 1.72, .36), .006)], INK if k > 0 else LEAD, 4, 5, (2, 3))
    b.p['head'].ball(V((k * .088, 1.515, .86)) - b.J['head'], (.022, .026, .035), MUSTARD, 7, 5, low=(4, 3))
b.p['chest'].ball(V((.10, .99, .30)) - b.J['chest'], (.085, .10, .085), MUSTARD, 8, 6, .2, low=(5, 4))

# The wings: the left one finished in ink, its edge in slate; the right one the lines it was planned with.
ARM = [(.14, 1.12, .12), (.44, 1.36, -.10), (.62, 1.62, .06)]
TIPS = [(1.50, 1.98, -.34), (1.46, 1.42, -.92), (1.02, 1.02, -1.14), (.56, .90, -1.02)]
wing(b, ['waL', 'wbL', 'wcL'], ARM, TIPS, (.12, .86, -.44), INK, INK, SLATE, (.042, .028), tears={1: .12}, seed=4)
wing(b, ['waR', 'wbR', 'wcR'], [mir(v) for v in ARM], [mir(v) for v in TIPS], (-.12, .86, -.44), LEAD, LEAD, None, wire=True, seed=9)
b.line('waR', [mir(v) for v in ((.50, 1.30, -.02), (.56, 1.06, -.50), (.60, .80, -.98))], .010, LEAD, low=0)

b.feet(dict(ftL=('ulL', 'llL', (.1, 0, 1), (.25, .05, -.10)), ftR=('ulR', 'llR', (-.1, 0, 1), (-.25, .05, -.10))))


b.budget(2940, 785)


def wings(L, R):
    """(lift, forward, fold) of each wing in degrees, then maybe how far its trailing edge is raised; a fold brings the hand back along the body, the fan half closed."""
    r = {}
    for side, (lift, fwd, fold, *tw) in (('L', L), ('R', R)):
        k = SIDE[side]
        r['wa' + side], r['wb' + side], r['wc' + side] = rot(*(tw or [0]), -k * fwd, k * lift), rot(0, k * fold), rot(0, k * fold * .45)
    return r


def idle(t):
    s1, c1 = math.sin(TAU * t), math.sin(TAU * (t - .18))
    return b.key((0, .014 * s1 - .01, 0), dict(chest=rot(2 * s1), neck=rot(-3 * c1), neck2=rot(1 * c1), head=rot(4 * c1, 7 * math.sin(TAU * (t - .3))), tail=rot(2 * s1, 6 * c1), tail2=rot(0, 8 * math.sin(TAU * (t - .3))), tail3=rot(0, 9 * math.sin(TAU * (t - .42))),
                 **wings((4 * s1, 0, 5 * c1), (4 * c1, 0, 5 * s1))))


def gait(stride, duty, lift, lean, run):
    def f(t):
        feet = {}
        for s_, off in (('L', 0), ('R', .5)):
            u = (t + off) % 1
            z, y = step(u, duty, stride * duty, lift)
            push = smooth(duty * .5, duty, u) * (1 - smooth(duty, duty + .25, u))
            feet['ft' + s_] = (SIDE[s_] * (.15 if not run else .11), z - .05, y, .55 * push - .30 * smooth(duty + .25, .98, u), 0)
        sw, bob = math.cos(TAU * (t - .05)), math.cos(2 * TAU * (t - .08))
        roll = math.sin(TAU * (t - .06))
        r = dict(hips=rot(lean, 5 * sw, -3 * roll), chest=rot(1 * bob, -7 * sw, 3 * roll), neck=rot(-lean * .6 - 3 * bob, -2 * sw), neck2=rot(-3 * bob), head=rot(-lean * .3 + 6 * bob, 4 * sw), tail=rot(-lean * .5, -7 * sw), tail2=rot(0, -9 * math.cos(TAU * (t - .18))), tail3=rot(0, -11 * math.cos(TAU * (t - .30))))
        flap = math.sin(TAU * 2 * t) if run else math.sin(TAU * t)
        r.update(wings((4 * flap - (8 if run else 4), -14 if run else -4, 30 if run else 14), (-4 * flap - (8 if run else 4), -14 if run else -4, 30 if run else 14)))
        return b.key((.025 * roll, -.045 - .022 * bob - (.02 if run else 0), .02), r, feet)
    return f


# A snap of the beak: the neck draws back, then is as long as it gets, at half of the clip.
def attack(t):
    back = smooth(0, .30, t) * (1 - smooth(.38, .50, t))
    bite = smooth(.38, .50, t) * (1 - smooth(.62, .95, t))
    r = dict(hips=rot(-6 * back + 12 * bite), chest=rot(-6 * back + 8 * bite), neck=rot(-26 * back + 34 * bite), neck2=rot(-10 * back + 22 * bite), head=rot(30 * back - 34 * bite), tail=rot(6 * back - 14 * bite), tail2=rot(-8 * bite), tail3=rot(-10 * bite))
    r.update(wings((14 * back + 8 * bite, -10 * back, 10 * bite), (14 * back + 8 * bite, -10 * back, 10 * bite)))
    return b.key((0, -.03 * back - .05 * bite, -.05 * back + .12 * bite), r)


# Charcoal Gust: the inked wing goes up and back behind it, as far as it will, and hangs there; then it sweeps the page in front, at half of the clip.
def gust(t):
    up = smooth(0, .26, t)
    cut = clamp01((t - .385) / .13) ** 1.4
    home = smooth(.72, 1, t)
    w = up * (1 - cut)
    go = cut * (1 - home)
    shake = math.sin(t * 150) * smooth(.2, .28, t) * (1 - smooth(.38, .42, t))
    r = dict(hips=rot(-4 * w + 4 * go, -16 * w * -1 - 14 * go), chest=rot(-8 * w + 8 * go, 22 * w - 30 * go, 8 * w - 6 * go), neck=rot(4 * w - 4 * go, -20 * w + 18 * go), neck2=rot(6 * w, -10 * w + 8 * go), head=rot(8 * w - 4 * go, -6 * w + 6 * go),
             tail=rot(0, -14 * w + 18 * go), tail2=rot(0, -12 * w + 16 * go), tail3=rot(0, -10 * w + 16 * go))
    L = (46 * w - 16 * go + 2 * shake, -38 * w + 88 * go, 14 * w)
    R = (-6 * w + 16 * go, -22 * w - 18 * go, 46 * w + 30 * go)
    r.update(wings(L, R))
    return b.key((0, -.05 * w - .07 * go, -.04 * w + .05 * go), r)


def hurt(t):
    h = math.exp(-2.8 * t) * smooth(-.04, .14, t) * (1 - smooth(.72, 1, t)) * 1.25
    r = dict(hips=rot(-8 * h), chest=rot(-12 * h, 10 * h), neck=rot(-16 * h, 12 * h), neck2=rot(14 * h), head=rot(22 * h, 16 * h), tail=rot(14 * h), tail2=rot(8 * h))
    r.update(wings((16 * h, -16 * h, 24 * h), (20 * h, -10 * h, 24 * h)))
    return b.key((0, -.06 * h, -.10 * h), r)


# The legs go and it drops on its belly; the wings come down after it and lie open on the page, the inked one and the planned one. Down by 45 %: a corpse
# is taken away at 0.4 s.
REST = b.drape(dict(hips=rot(20, 0, 12), chest=rot(6, 0, -8), neck=rot(40, 16), neck2=rot(10, 16), head=rot(-30, 20, 14), tail=rot(0, 14), tail2=rot(0, 16), tail3=rot(-20, 16), ulL=rot(-58, 22), ulR=rot(-40, -26), llL=rot(88), llR=rot(66),
                    **wings((-15, 0, 0), (-15, 0, 0))), sink=.05)
death = b.fall(REST, bounce=lambda f: wings((26 * math.sin(math.pi * f), 0, 0), (26 * math.sin(math.pi * f), 0, 0)))


WALK, RUN = 1.05, 1.9
b.finish([b.clip('idle', 2.8, 8, True, idle), b.clip('walk', .78, 16, True, gait(WALK, .60, .13, 2, False), WALK), b.clip('run', .60, 16, True, gait(RUN, .36, .20, 12, True), RUN), b.reach_of(b.clip('attack', .8, 13, False, attack), ['head']),
          b.reach_of(b.clip('gust', 1.7, 25, False, gust), ['waL', 'wbL', 'wcL']), b.clip('hurt', .4, 7, False, hurt), b.clip('death', .8, 13, False, death, ground=True)], s.info['credit'],
         dict(walk=[('ftL', 0, .60), ('ftR', .5, .60)], run=[('ftL', 0, .36), ('ftR', .5, .36)]))
