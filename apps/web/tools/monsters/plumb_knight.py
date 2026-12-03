# Plumb-Knight: a practice-pose knight that never got its armour, swinging a broken ruler.
# From KayKit's Skeleton Minion (Kay Lousberg, CC0 1.0): skull, ribs, upper arms, right hand, thighs, feet and parts of its clips. Ours:
# the proportions, pelvis, shins, wooden joints, construction ovals, plumb-line, ruler, set-square guard, torn pauldron, the
# rubbed-out forearm, every foot's path, the follow-through, the plumb-line's swing and the death.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

OUT = sys.argv[sys.argv.index('--') + 1]
src = Source('plumb_knight')
J = dict(hips=(0, .88, 0), chest=(0, 1.04, 0), head=(0, 1.47, .02), plumb=(0, 1.71, .185),
         uaL=(.215, 1.37, 0), laL=(.505, 1.37, 0), uaR=(-.215, 1.37, 0), laR=(-.505, 1.37, 0),
         ulL=(.105, .85, 0), llL=(.105, .48, 0), ftL=(.105, .085, 0), ulR=(-.105, .85, 0), llR=(-.105, .48, 0), ftR=(-.105, .085, 0))
P = dict(hips='', chest='hips', head='chest', plumb='head', uaL='chest', laL='uaL', uaR='chest', laR='uaR',
         ulL='hips', llL='ulL', ftL='llL', ulR='hips', llR='ulR', ftR='llR')
LEAD = dict(hips='hips', chest='chest', head='head', uaL='upperarm.l', laL='lowerarm.l', uaR='upperarm.r', laR='lowerarm.r',
            ulL='upperleg.l', llL='lowerleg.l', ftL='foot.l', ulR='upperleg.r', llR='lowerleg.r', ftR='foot.r')
p = {n: Part(n, P[n], J[n]) for n in J}

# ---- the skin, in our proportions ----
SC = dict(chest=(.62, .98, .62), head=(.345, .47, .42), uaL=(1.22, .56, .56), uaR=(1.22, .56, .56), laR=(1.06, .66, .66),
          ulL=(.52, 1.62, .52), ulR=(.52, 1.62, .52), ftL=(.62, .55, .78), ftR=(.62, .55, .78))
AT = dict(chest=(0, .87, 0), head=(0, 1.24, 0))
LEVEL1 = dict(chest=120, head=60, uaL=12, uaR=12, laR=26, ulL=16, ulR=16, ftL=18, ftR=18)
LEVEL0 = dict(chest=530, head=260, uaL=50, uaR=50, laR=130, ulL=70, ulR=70, ftL=80, ftR=80)
Part.fine = .68
for n, (vs, f, m) in src.pieces.items():
    o, s = V(AT[n]) if n in AT else src.joints[LEAD[n]], SC[n]
    p[n].add([V(((v - o).x * s[0], (v - o).y * s[1], (v - o).z * s[2])) for v in vs], [f[i:i + 3] for i in range(0, len(f), 3)], 0, lambda i, m=m: not m[i])
    p[n].level1, p[n].level0 = LEVEL1[n], LEVEL0[n]

# ---- what we draw on it ----
for n, r in (('uaL', .068), ('uaR', .068), ('laR', .056), ('laL', .056), ('ulL', .074), ('ulR', .074), ('llL', .066), ('llR', .066), ('ftL', .045), ('ftR', .045)):
    p[n].ball((0, 0, 0), r, 1, 9, 6, low=(4, 3) if n[:2] in ('ua', 'll') else None)     # mannequin joints, in ruler wood
p['hips'].ball((0, 0, 0), (.13, .075, .085), 0, 12, 7, .25, low=(6, 3))         # the pelvis: one posing oval
p['hips'].tube([(0, .03, -.02), (0, .1, -.035), (0, .2, -.02)], [.035, .042, .035], 0, 7, 3)
p['chest'].tube([(0, .33, -.01), (0, .45, 0)], [.04, .035], 0, 7, 3)
for n in ('llL', 'llR'):                                                        # shins
    hi = [(0, -.03, 0), (0, -.09, 0), (0, -.2, .004), (0, -.33, 0), (0, -.375, 0)], [.045, .033, .026, .032, .042]
    lo = [(0, -.02, 0), (0, -.2, .004), (0, -.385, 0)], [.045, .028, .042]
    p[n].both(lambda: p[n]._tube(*hi, 0, 7), lambda: p[n]._tube(*lo, 0, 4))
# Hairlines: construction ovals, the cross of a head study. Level 1 keeps the ones that say what he is, a little fatter.
p['chest'].hair(lambda: p['chest'].ring((0, .2, 0), .235, .27, .0065, 3, 'z', 26, (.02, .83), low=8))
p['chest'].hair(lambda: p['chest'].ring((0, .2, 0), .20, .27, .0065, 3, 'x', 26, (.1, .9), low=None))
p['hips'].hair(lambda: p['hips'].ring((0, 0, 0), .19, .14, .0065, 3, 'y', 22, (.1, .8), low=None))
p['head'].hair(lambda: p['head'].ring((0, .2, 0), .235, .255, .0065, 3, 'x', 26, (0, .72), low=7))
p['head'].hair(lambda: p['head'].ring((0, .262, 0), .19, .235, .0065, 3, 'y', 26, (.04, .9), low=None))
for x in (-.058, .058):
    p['head'].ball((x, .178, .135), (.042, .046, .032), 3, 9, 6, low=(4, 3))    # sockets filled with ink
p['chest'].ball((.085, .335, .085), (.055, .03, .032), 4, 9, 6, low=(4, 3))     # mustard: the part that hurts, a nick at the collarbone
# The missing hand: a stub with a torn rim, dashes, and an oval where a hand was going to be.
la = p['laL']
la.tube([(.03, 0, 0), (.095, 0, 0)], [.036, .03], 0, 7, 4)
for a, b in (((.095, .02, .01), (.15, .03, 0)), ((.09, -.02, 0), (.135, -.028, .012)), ((.09, 0, -.02), (.145, -.004, -.03))):
    la.shard(a, b, .014, 0)
def dashes(rad, sides):
    for a, b in ((.15, .2), (.225, .275)):
        for y in (.019, -.019) if sides > 3 else (0,):
            la._tube([(a, y, 0), (b, y, 0)], [rad] * 2, 3, sides)
la.hair(lambda: la.both(lambda: dashes(.006, 5), lambda: dashes(.011, 3)))
la.hair(lambda: la.ring((.35, 0, 0), .075, .05, .0065, 3, 'z', 18, low=6))
la.hair(lambda: la.ring((.35, 0, 0), .075, .05, .0065, 3, 'y', 18, (0, .7), low=None))
# The ruler: forward out of the fist, one edge inked, the end broken off; a set square for a guard.
lr = p['laR']
h = V(((-.88 + .45) * 1.06, (1.05 - 1.11) * .66, 0))
F = Matrix.Translation(h) @ Matrix(((0, 0, 1, 0), (1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
w = .052
lr.prism([(-w, -.02), (w, -.02), (w, .78), (w * .55, .80), (w * .4, .86), (-w * .1, .84), (-w * .35, .9), (-w, .875)], .026, 1, F,
         low=lambda: lr._prism([(-w, -.02), (w, -.02), (w, .80), (-w * .35, .9), (-w, .875)], .026, 1, F))
lr.prism([(-w - .006, .02), (-w + .012, .02), (-w + .012, .87), (-w - .006, .85)], .034, 3, F)
lr.prism([(-.12, -.03), (.12, -.03), (-.12, .085)], .034, 2, F)
lr.tube([h + V((0, 0, -.13)), h], [.022, .02], 3, 7, 3)
# The armour he never got: one sheet of a pauldron, torn off half way.
torn = [(-.13, .1), (.12, .11), (.13, -.02), (.09, -.07), (.07, -.02), (.03, -.11), (0, -.05), (-.05, -.13), (-.07, -.06), (-.12, -.09)]
rough = [(-.13, .1), (.12, .11), (.12, -.05), (-.02, -.14), (-.12, -.09)]
def sheet(at, rot, k):
    u = p['uaR']
    f = Matrix.Translation(V(at)) @ Euler([math.radians(a) for a in rot], 'ZYX').to_matrix().to_4x4()
    cut_ = lambda o: [(x * k[0], y * k[1]) for x, y in o]
    u.prism(cut_(torn), .018, 2, f, low=lambda: u._prism(cut_(rough), .018, 2, f))     # level 1: without its small tears
for a in (((-.045, .075, 0), (-82, 0, 90), (1, 1)), ((-.085, .035, .055), (-38, 0, 8), (.85, .95)), ((-.085, .035, -.055), (38, 0, -6), (.85, .95))):
    sheet(*a)
# The plumb-line from the brow.
pl = p['plumb']
pl.hair(lambda: pl.tube([(0, 0, 0), (0, -.50, 0)], .0065, 3, 5, 3, 1.7))
pl.tube([(0, -.48, 0), (0, -.5, 0), (0, -.55, 0), (0, -.64, 0)], [.014, .034, .04, .004], 3, 8, 4)
pl.ball((0, 0, -.006), .018, 1, 7, 5, low=None)

parts = [p[n] for n in J]
SIDES = dict(L=1, R=-1)
FLAT = .085                    # an ankle's height over a flat foot
HEEL, TOE = V((0, -.085, -.07)), V((0, -.085, .115))


def upper(pose, root, turn=None, square=0):
    """The figure above the legs from a source pose; `turn` {part: quaternion} on top, parents first. `square`: how much of the turn
    of the hips is taken out again (the chest keeps its own), so that the legs do not cross under a wide twist."""
    t = {}
    for q in parts:
        t[q.name] = pose[LEAD[q.name]][0].copy() if q.name in LEAD else Quaternion()
    for n, q in (turn or {}).items():
        below = [n]
        for x in parts:
            if x.parent in below:
                below.append(x.name)
        for x in below:
            t[x] = q @ t[x]
    if square:
        f = t['hips'] @ Z
        t['hips'] = Quaternion(Y, -square * math.atan2(f.x, f.z)) @ t['hips']
    return fk(parts, t, root)


def stand(k, feet):
    """Legs by IK onto feet {side: (x, z, height, pitch, yaw)}: pitch > 0 heel up on the ball, < 0 toe up on the heel. Returns the
    largest reach missed."""
    miss = 0
    carry(k, parts, ['ulL', 'ulR'])
    for s, (x, z, y, pitch, yaw) in feet.items():
        q = Quaternion(Y, yaw) @ Quaternion(X, pitch)
        pivot = TOE if pitch > 0 else HEEL
        ankle = V((x, FLAT + y, z)) + Quaternion(Y, yaw) @ pivot - q @ pivot
        k['ft' + s] = (q, ankle)
        pole = k['hips'][0] @ V((SIDES[s] * .22, .1, 1))
        miss = max(miss, leg(k, p, 'ul' + s, 'll' + s, 'ft' + s, ankle, pole, k['hips'][0] @ X))
    return miss


worst = {}
def build(name, seconds, n, loop, f, stride=0):
    keys = []
    for i in range(n):
        t = i / n if loop else i / (n - 1)
        k, miss = f(t)
        worst[name] = max(worst.get(name, 0), miss)
        keys.append(k)
    pendulum(parts, keys, 'plumb', seconds, loop)
    return dict(name=name, seconds=seconds, loop=loop, stride=stride, keys=keys)


HOME = dict(L=(.15, .05), R=(-.15, -.05))
home = {s: (x, z, 0, 0, SIDES[s] * .22) for s, (x, z) in HOME.items()}

def idle(t):
    k = upper(src.pose('Idle', t, True), V((0, .835 + .006 * math.sin(2 * math.pi * t), 0)), {'uaR': Quaternion(Z, .12), 'uaL': Quaternion(Z, -.10)})
    return k, stand(k, home)

# The walk covers 1.4 m a cycle, a foot on the ground for 60% of it, so a foot passes .84 m under him.
STRIDE, DUTY = 1.40, .60
def walk(t):
    sway = math.sin(2 * math.pi * t)
    bob = math.cos(4 * math.pi * (t - .05))
    k = upper(src.pose('Walking_A', t, True), V((.02 * sway, .775 - .022 * bob, .02)),
              {'hips': Quaternion(X, .10), 'uaR': Quaternion(Z, .25) @ Quaternion(Y, -.25)})
    feet = {}
    for s, off in (('L', 0), ('R', .5)):
        u = (t + off) % 1
        z, y = step(u, DUTY, STRIDE * DUTY, .13)
        pitch = -.30 * (1 - smooth(0, .10, u)) + .62 * smooth(DUTY * .58, DUTY, u) * (1 - smooth(DUTY, DUTY + .22, u)) - .30 * smooth(.82, 1, u)
        feet[s] = (SIDES[s] * .085, z - .02, y, pitch, SIDES[s] * .06)
    return k, stand(k, feet)

# Crosshatch Cleave. The body of the two-handed slice (its wind-up, hip turn and long follow-through), the arm of the one-handed
# one, both timed so that the ruler crosses the front at half the attack, when the hit lands (ai.rs HIT_AT).
BODY = warp([(0, 0), (.36, .26), (.45, .34), (.5, .385), (.58, .47), (.76, .70), (1, 1)])
ARM = warp([(0, 0), (.38, .155), (.47, .20), (.52, .235), (.60, .31), (.76, .72), (1, 1)])
def attack(t):
    b, a = src.pose('2H_Melee_Attack_Slice', BODY(t)), src.pose('1H_Melee_Attack_Slice_Horizontal', ARM(t))
    i = src.pose('Idle', 0)
    ease = smooth(0, .12, t) * (1 - smooth(.84, 1, t))          # in from the idle and back to it
    mix = {n: (i[n][0].slerp(b[n][0] if b[n][0].dot(i[n][0]) > 0 else -b[n][0], ease * (.78 if n in ('hips', 'chest', 'head') else 0)), V()) for n in LEAD.values()}
    hung = lambda arm, c, ref: (mix['chest'][0] @ (c['chest'][0].inverted() @ c[arm][0]), V())
    for n in ('upperarm.r', 'lowerarm.r'):
        q0, q1 = hung(n, i, 0)[0], hung(n, a, 0)[0]
        mix[n] = (q0.slerp(q1 if q1.dot(q0) > 0 else -q1, ease), V())
    # The free arm is thrown the other way; after the hit the blade drags the arm past its end, the head comes after the chest,
    # and the whole of him rocks back twice as it dies away.
    over = max(t - .54, 0)
    ring = math.exp(-over * 6.5) * math.sin(over * 19) * smooth(.54, .58, t)
    swing = smooth(.36, .56, t) * (1 - smooth(.66, .98, t))
    lean = -.10 * smooth(.08, .36, t) * (1 - smooth(.40, .5, t)) + .26 * smooth(.40, .54, t) * (1 - smooth(.66, .98, t))
    turn = {'hips': Quaternion(X, lean), 'chest': Quaternion(Y, -.30 * ring) @ Quaternion(X, .10 * ring), 'head': Quaternion(Y, .22 * swing + .30 * ring),
            'uaR': Quaternion(Y, -.45 * ring), 'laR': Quaternion(Y, -.60 * ring) @ Quaternion(Z, .20 * swing),
            'uaL': Quaternion(Y, .75 * swing) @ Quaternion(Z, .35 * swing - .25 * smooth(.1, .36, t) * (1 - swing) * ease)}
    # The wind-up: he coils to his left with the ruler across him, eyes still on you.
    wind = smooth(.05, .34, t) * (1 - smooth(.43, .53, t))
    for n, q in (('hips', Quaternion(Y, .30 * wind)), ('chest', Quaternion(Y, .45 * wind)), ('head', Quaternion(Y, -.65 * wind)),
                 ('uaR', Quaternion(Y, .35 * wind)), ('laR', Quaternion(Y, .45 * wind)), ('uaL', Quaternion(Y, -.45 * wind))):
        turn[n] = q @ turn[n]
    down = .05 * wind + .03 * smooth(.2, .4, t) * (1 - smooth(.74, 1, t)) + .055 * smooth(.40, .56, t) * (1 - smooth(.70, 1, t))
    fwd = -.05 * smooth(.05, .36, t) * (1 - smooth(.36, .5, t)) + .17 * smooth(.36, .54, t) * (1 - smooth(.68, .96, t))
    k = upper(mix, V((0, .835 - down, fwd)), turn, .75 * smooth(.36, .50, t) * (1 - smooth(.80, 1, t)))
    # He steps into it with the left foot, plants it before the hit, and draws it back; the right stays and comes up on its ball.
    out, back = smooth(.26, .43, t), smooth(.74, .92, t)
    lift = .07 * math.sin(math.pi * min(max((t - .26) / .17, 0), 1)) + .05 * math.sin(math.pi * min(max((t - .74) / .18, 0), 1))
    feet = dict(L=(.15, .05 + .30 * (out - back), lift, 0, .22), R=(-.15, -.05, 0, .50 * smooth(.42, .56, t) * (1 - smooth(.68, .9, t)), -.22 - .25 * swing))
    return k, stand(k, feet)

def hurt(t):
    a, i = src.pose('Hit_A', .06 + .94 * t), src.pose('Idle', 0)
    e = 1 - smooth(.55, 1, t)
    mix = {n: (i[n][0].slerp(a[n][0] if a[n][0].dot(i[n][0]) > 0 else -a[n][0], e), V()) for n in LEAD.values()}
    hit = math.exp(-3.2 * t) * smooth(-.05, .10, t) * (1 - smooth(.8, 1, t))
    k = upper(mix, V((0, .835 - .07 * hit, -.11 * hit)), {'hips': Quaternion(X, -.22 * hit), 'chest': Quaternion(Y, .30 * hit), 'head': Quaternion(X, .35 * hit) @ Quaternion(Z, .25 * hit),
                                                          'uaL': Quaternion(Z, .5 * hit), 'uaR': Quaternion(Z, -.45 * hit)})
    return k, stand(k, home)

def death(seconds=.8, n=13):
    """He was only ever lines laid one over another: the pose lets go and the pieces drop where they are. Down by .4 s, the life of
    a corpse in the sim (respawn.rs CORPSE_TIME); the rest is the settling."""
    start, _ = hurt(.10)
    rnd = random.Random(3)
    g = 25.0
    delay = dict(plumb=.0, head=.05, laL=.0, uaL=.03, laR=.02, uaR=.05, chest=.06, hips=.08, ulL=.07, ulR=.10, llL=.09, llR=.12, ftL=.0, ftR=.0)
    # How each lies: turn about its own long axis down to the ground, and which way it rolls.
    lie = dict(plumb=Quaternion(X, -1.45), head=Quaternion(Y, .7) @ Quaternion(Z, .5) @ Quaternion(X, -.5), laL=Quaternion(Y, .5), uaL=Quaternion(Y, -.4), laR=Quaternion(Y, .35),
               uaR=Quaternion(Y, -.5), chest=Quaternion(Y, -.35) @ Quaternion(X, 1.42), hips=Quaternion(Z, .25), ulL=Quaternion(Y, .5) @ Quaternion(X, -1.5), ulR=Quaternion(Y, -.6) @ Quaternion(X, 1.5),
               llL=Quaternion(Y, 1.2) @ Quaternion(X, -1.53), llR=Quaternion(Y, -1.0) @ Quaternion(X, 1.53), ftL=Quaternion(Y, .5), ftR=Quaternion(Y, -.7) @ Quaternion(Z, -.9))
    drift = dict(plumb=(.10, .30), head=(.16, .46), laL=(.42, .10), uaL=(.26, -.08), laR=(-.40, .12), uaR=(-.22, -.14), chest=(-.02, .05), hips=(0, -.14), ulL=(.16, .10), ulR=(-.14, .02),
                 llL=(.20, -.02), llR=(-.24, -.10), ftL=(.05, .02), ftR=(-.06, .0))
    rest = {}
    for q in parts:
        low = min((lie[q.name] @ v).y for v in q.verts)
        rest[q.name] = V((start[q.name][1].x + drift[q.name][0], -low, start[q.name][1].z + drift[q.name][1]))
    keys = []
    for i in range(n):
        t = seconds * i / (n - 1)
        k = {}
        for q in parts:
            a, o = start[q.name]
            z = lie[q.name] if lie[q.name].dot(a) > 0 else -lie[q.name]
            u = max(t - delay[q.name], 0)
            h = max(o.y - rest[q.name].y, .0)
            T = max(math.sqrt(2 * h / g), .10)
            x = min(u / T, 1)
            y = o.y + (rest[q.name].y - o.y) * x * x
            # one small bounce, and the slide runs out on the ground
            b = max(u - T, 0)
            T2 = .16
            if 0 < b < T2 and h > .2:
                y += .055 * 4 * (b / T2) * (1 - b / T2) * min(h, 1)
            s = 1 - math.exp(-u * 9)
            k[q.name] = (a.slerp(z, min(x * .85 + .15 * min(b / T2, 1), 1)), V((o.x + (rest[q.name].x - o.x) * s, y, o.z + (rest[q.name].z - o.z) * s)))
        # nothing pokes through the page while it turns over
        for q in parts:
            r_, o = k[q.name]
            low = min((r_ @ v).y for v in q.verts) + o.y
            if low < 0:
                k[q.name] = (r_, o - V((0, low, 0)))
        keys.append(k)
    return dict(name='death', seconds=seconds, loop=False, stride=0, keys=keys)

clips = [build('idle', 2.4, 8, True, idle), build('walk', .75, 16, True, walk, STRIDE),
         build('attack', 1.0, 18, False, attack), build('hurt', .45, 7, False, hurt), death()]
on = lambda a, b: lambda t: a <= t <= b
w_ = clips[1]
drift_ = dict(left=slide(w_, [('ftL', (0, -.085, 0), on(.12, .33))]), right=slide(w_, [('ftR', (0, -.085, 0), on(.62, .83))]))
info = dict(title='Plumb-Knight', credit=src.info['credit'], materials=['bone', 'ruler', 'paper', 'ink', 'mustard'])
export('plumb_knight', parts, clips, info, OUT + '/plumb_knight.json')
save_blend(parts, clips, [('bone', (.93, .89, .8)), ('ruler', (.8, .6, .35)), ('paper', (.75, .78, .8)), ('ink', (.05, .05, .07)), ('mustard', (.9, .7, .1))], OUT + '/plumb_knight.blend')
print('REACH missed (mm)', {k: round(v * 1000, 1) for k, v in worst.items()}, 'SLIDE (mm over a stand)', {k: round(v * 1000, 1) for k, v in drift_.items()})
