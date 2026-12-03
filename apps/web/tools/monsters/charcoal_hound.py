# Charcoal Hound: fast, smudged, always in a pack; charcoal dragged over a rust-red ground.
# From the Wolf of Quaternius' Ultimate Animated Animals (CC0 1.0): body, skull and the spine, neck and head of its clips. Ours: the
# heavy forequarters and long jaw, the mane, chest and tail of torn strokes, the dust behind the paws, the hind foot rubbed
# away, every paw's path, and the way it falls.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

OUT = sys.argv[sys.argv.index('--') + 1]
src = Source('charcoal_hound')
random.seed(11)
P = dict(hips='', chest='hips', neck='chest', head='neck', tail='hips', tail2='tail')
LEAD = dict(hips='Back', chest='Torso2', neck='Neck1', head='Neck3', tail='Tail1', tail2='Tail4')
for s in 'LR':
    P.update({'fu' + s: 'chest', 'fl' + s: 'fu' + s, 'pw' + s: 'fl' + s, 'bt' + s: 'hips', 'bu' + s: 'bt' + s, 'bl' + s: 'bu' + s})
    LEAD.update({'fu' + s: 'FrontUpperLeg.' + s, 'fl' + s: 'FrontLowerLeg.' + s, 'pw' + s: 'FrontLowerLeg.' + s, 'bt' + s: 'BackLeg.' + s, 'bu' + s: 'BackUpperLeg.' + s, 'bl' + s: 'BackLowerLeg.' + s})
g = .46
STEP = dict(neck=(1, 1.9, .95), head=(1, 1.1, 1), tail2=(1, 1, .8), fuL=(1.25, .95, 1), fuR=(1.25, .95, 1))
sj = {n: src.joints['Torso' if n == 'chest' else LEAD[n]] for n in P}
J = {}
for n, par in P.items():
    d, k = sj[n] - (sj[par] if par else V((0, 0, 0))), STEP.get(n, (1, 1, 1))
    J[n] = (J[par] if par else V((0, 0, 0))) + V((d.x * k[0], d.y * k[1], d.z * k[2])) * g
SC = dict(hips=(.95, .95, 1), chest=(1.38, 1.24, 1.02), neck=(1.45, 1.35, 1.1), head=(1.28, 1.12, 1.42), tail=(1.1, 1.1, .8))
LEVEL1 = dict(hips=68, chest=74, neck=48, head=104, tail=18)
Part.fine = .75
for s in 'LR':
    SC.update({'fu' + s: (1.5, 1, 1.35), 'fl' + s: (1.45, 1, 1.35), 'bt' + s: (1.2, 1, 1.15), 'bu' + s: (1.15, 1, 1.05), 'bl' + s: (1.3, 1, 1.2)})
    LEVEL1.update({'fu' + s: 20, 'fl' + s: 18, 'pw' + s: 24, 'bt' + s: 20, 'bu' + s: 20, 'bl' + s: 30})
# The front leg bends at its wrist too: the model's lower leg cut in two, WRIST of the way down to the ground.
WRIST, at = .50, {}
for s in 'LR':
    n = 'fl' + s
    vs = [V((v.x - sj[n].x, v.y - sj[n].y, v.z - sj[n].z)) for v in src.pieces[n][0]]
    vs = [V((v.x * SC[n][0], v.y * SC[n][1], v.z * SC[n][2])) * g for v in vs]
    y = min(v.y for v in vs) * WRIST
    near = [v for v in vs if abs(v.y - y) < .05]
    at[s] = V((sum(v.x for v in near) / len(near), y, sum(v.z for v in near) / len(near)))
    J['pw' + s] = J[n] + at[s]
p = {n: Part(n, P[n], J[n]) for n in P}
# The thigh and the shank keep to their bones: the skin cut with them reaches far over the rump and the flank, and swung out with the leg.
LIMB = {}
for s in 'LR':
    LIMB['bt' + s] = (J['bu' + s] - J['bt' + s], .145, .11)
    LIMB['bu' + s] = (J['bl' + s] - J['bu' + s], .11, .075)


def keep_to(n, v):
    b, r0, r1 = LIMB[n]
    b = V((0, b.y, b.z))
    q = V((0, v.y, v.z))
    t = min(max(q.dot(b) / b.length_squared, 0), 1)
    d, r_ = q - b * t, r0 + (r1 - r0) * t
    if d.length > r_:
        d *= (r_ + (d.length - r_) * .12) / d.length
    return V((v.x, (b * t + d).y, (b * t + d).z))


# Materials: 0 charcoal, 1 rust ground (muzzle, throat, belly, the legs below the joint), 2 dust, 3 ink, 4 amber.
for n, (vs, f, m) in src.pieces.items():
    o, sc = sj[n], SC[n]
    L = []
    for v in vs:
        d = v - o
        k = 1 + .10 * noise.noise(v * 1.7)                              # a chiselled, uneven outline
        q = V((d.x * sc[0] * k, d.y * sc[1] * k, d.z * sc[2])) * g
        L.append(keep_to(n, q) if n in LIMB else q)
    ts = [f[i:i + 3] for i in range(0, len(f), 3)]
    def paint(i, n=n, vs=vs, ts=ts, m=m):
        c = sum((vs[j] for j in ts[i]), V((0, 0, 0))) / 3
        if 'Nose' in m[i]:
            return 3
        if n[:2] == 'bt':
            return 0
        if 'Light' in m[i] or n[:2] in ('fl', 'bl'):
            return 1
        return 1 if n in ('chest', 'hips') and c.y < 1.45 + .12 * math.sin(c.z * 9) else 0
    if n[:2] == 'fl':
        w = at[n[2]]
        tag = lambda i, m=m: (paint(i), not m[i])
        for part, (pv, pt, pm), o2 in ((p['pw' + n[2]], split(L, ts, tag, w.y + .012)[0], w), (p[n], split(L, ts, tag, w.y - .012)[1], V())):
            part.add([v - o2 for v in pv], pt, lambda i: pm[i][0] if pm[i] else 1, lambda i: pm[i] is None or pm[i][1])
            part.level1 = LEVEL1[part.name]
        near = [(v - w) for v in L if abs(v.y - w.y) < .05]
        p['pw' + n[2]].ball((0, 0, 0), (max(abs(v.x) for v in near) * .92, .04, max(abs(v.z) for v in near) * .92), 1, 9, 6, low=(4, 3))
        continue
    p[n].add(L, ts, paint, lambda i, m=m: not m[i])
    p[n].level1, p[n].level0 = LEVEL1[n], 320 if n == 'head' else 0

# ---- strokes ----
def mane(part, n, z0, z1, y, xw, lo, hi, back, up, w, keep):
    """n strokes along the spine; level 1 draws every `keep`th, bigger."""
    for i in range(n):
        t = (i + random.random() * .6) / n
        x = random.uniform(-xw, xw)
        a = V((x, y - abs(x) * .55, z0 + (z1 - z0) * t))
        tip = V((x * 1.1, up * random.uniform(.6, 1.1), -back)).normalized() * random.uniform(lo, hi)
        ww = w * random.uniform(.8, 1.4)
        part.shard(a, a + tip, ww, 0, thick=.55, low=(a, a + tip * 1.12, ww * 1.7) if i % keep == 0 else None)
mane(p['neck'], 15, -.06, .26, .15, .11, .30, .46, .8, 1.0, .04, 2)
mane(p['chest'], 16, -.04, .52, .12, .13, .28, .42, .9, .8, .04, 2)
mane(p['hips'], 7, -.12, .2, .09, .05, .16, .26, 1, .5, .04, 2)
for k in range(5):
    x = (k - 2) * .05
    p['neck'].shard((x, -.16, .05), (x * 1.3, -.36 - .05 * (k % 2), .02 + .03 * (k % 3)), .03, 1, low=k % 2 == 0)
for i in range(9):                                                      # the tail ends as a brush
    a = 2 * math.pi * i / 9
    d = V((math.cos(a) * .22, math.sin(a) * .22 + .05, -1)).normalized()
    p['tail2'].shard(V((math.cos(a) * .03, math.sin(a) * .03, .05)), d * random.uniform(.34, .52), .038, 0, low=i % 2 == 0)
low = {n: min(v.y for v in p[n].verts) for n in ('pwL', 'pwR', 'blL')}
def smudge(part, y, n, l):
    for i in range(n):
        a = V((random.uniform(-.05, .05), y + random.uniform(0, .06), -.02))
        part.shard(a, a + V((random.uniform(-.04, .04), random.uniform(.02, .09), -1)).normalized() * l * random.uniform(.7, 1.2), .016, 2, low=i == 0)
smudge(p['pwL'], low['pwL'] + .03, 4, .2); smudge(p['pwR'], low['pwR'] + .03, 4, .2); smudge(p['blL'], low['blL'] + .03, 4, .22)
# The rubbed-out hind foot: a torn stump, then only strokes down to where the paw was.
foot = low['blL']
zf = sum(v.z for v in p['blL'].verts) / len(p['blL'].verts)
b = p['blR']
b.ball((0, 0, 0), (.05, .06, .06), 0, 8, 6, .3, low=(5, 3))
for i in range(6):
    a = 2 * math.pi * i / 6
    b.shard((math.cos(a) * .03, -.02, math.sin(a) * .03), (math.cos(a) * .035, foot * random.uniform(.45, .7), zf * .5 + math.sin(a) * .04), .022, 0 if i % 2 else 1, low=i % 2 == 0)
b.shard((0, foot * .78, zf * .7), (0, foot, zf * 1.2), .016, 2)
b.shard((.02, foot * .8, zf * .9), (.03, foot + .01, zf * 1.9), .016, 2)
# Eyes: amber, the part that hurts, under a heavy stroke of brow.
vs, f, m = src.pieces['head']
eye = [vs[f[i * 3 + j]] for i, name in enumerate(m) if 'Eyes' in name for j in range(3)]
e = V((sum(abs(v.x) for v in eye), sum(v.y for v in eye), sum(v.z for v in eye))) / len(eye) - V((0, sj['head'].y, sj['head'].z))
for q in (-1, 1):
    c = V((q * (e.x * SC['head'][0] * g + .010), e.y * SC['head'][1] * g + .030, e.z * SC['head'][2] * g + .010))
    p['head'].ball(c, (.026, .030, .042), 4, 8, 6, low=(5, 3))
    p['head'].shard(c + V((-q * .01, .062, .08)), c + V((q * .035, .12, -.12)), .022, 0)

parts = [p[n] for n in P]

# ---- motion ----
def sole(n):
    """A paw's contact point in its part: the middle of what touches the ground at rest."""
    y = min(v.y for v in paws[n])
    on = [v for v in paws[n] if v.y < y + .03]
    return V((0, y, sum(v.z for v in on) / len(on)))
paws = {n: [V((0, (v.y - sj[n].y) * SC[n][1] * g, (v.z - sj[n].z) * SC[n][2] * g)) for v in src.pieces[n][0]] for n in ('flL', 'flR', 'blL')}
SOLE = dict(flL=sole('flL'), flR=sole('flR'), blL=sole('blL'), blR=sole('blL'))
TOE = {}                                                                # a front paw turns on its toes, and lives in its own part
for n in ('flL', 'flR'):
    y = min(v.y for v in paws[n])
    TOE[n] = V((0, y, max(v.z for v in paws[n] if v.y < y + .03) * .9)) - V((0, at[n[2]].y, at[n[2]].z))
    SOLE[n] -= V((0, at[n[2]].y, at[n[2]].z))
JP = lambda n: J['pw' + n[2]] if n[0] == 'f' else J[n]
HOME = {n: (J[n].x, JP(n).z + SOLE[n].z) for n in SOLE}
BODY = ('hips', 'chest', 'neck', 'head', 'tail', 'tail2')
DROP = .035
MIN_HIND = .47


def spine(pose, root, turn=None):
    t = {q.name: pose[LEAD[q.name]][0].copy() for q in parts}
    for n, q in (turn or {}).items():
        below = [n]
        for x in parts:
            if x.parent in below:
                below.append(x.name)
        for x in below:
            t[x] = q @ t[x]
    return fk(parts, t, root)


def stand(k, paw):
    """Legs by IK onto paws {part: (x, y, z, pitch of the paw, heel up)}; the largest reach missed."""
    miss = 0
    carry(k, parts, ['fuL', 'fuR', 'btL', 'btR'])
    for n, (x, y, z, pitch) in paw.items():
        s = n[2]
        if n[0] == 'f':
            q = Quaternion(X, pitch)
            k['pw' + s] = (q, V())
            miss = max(miss, leg(k, p, 'fu' + s, n, 'pw' + s, V((x, y, z)) + TOE[n] - SOLE[n] - q @ TOE[n], k['chest'][0] @ V((0, -.1, -1)), k['chest'][0] @ X))
        else:
            q = Quaternion(X, pitch)
            k[n] = (q, V())
            # A lifted hind foot drawn up too far would push the knee over the rump: its hock stays MIN_HIND from the hip.
            hock, hip = V((x, y, z)) - q @ SOLE[n], k['bt' + s][1]
            d = hock - hip
            if d.length < MIN_HIND:
                more = d * (MIN_HIND / d.length - 1) * smooth(0, .03, y)
                more.y = max(more.y, -y)
                hock += more
            miss = max(miss, leg(k, p, 'bt' + s, 'bu' + s, n, hock, k['hips'][0] @ V((0, -.8, 1)), k['hips'][0] @ X))
    return miss


worst = {}
def build(name, seconds, n, loop, f, stride=0):
    keys = []
    for i in range(n):
        k, miss = f(i / n if loop else i / (n - 1))
        worst[name] = max(worst.get(name, 0), miss)
        keys.append(k)
    return dict(name=name, seconds=seconds, loop=loop, stride=stride, keys=keys)


def root(pose, dy=0, dz=0, k=1.0):
    d = (pose['Back'][1] - src.joints['Back']) * g * k
    return J['hips'] + V((d.x, d.y - DROP + dy, d.z + dz))


home = {n: (x, 0, z, 0) for n, (x, z) in HOME.items()}

def idle(t):
    pose = src.pose('Idle_2_HeadLow', t, True)
    k = spine(pose, root(pose, .004 * math.sin(4 * math.pi * t)))
    return k, stand(k, home)


def gait(clip, stride, duty, lift, contact, dy, spread, fold):
    """Every paw runs back under the body at the ground's speed while it stands; `contact` is when each comes down."""
    def f(t):
        pose = src.pose(clip, t, True)
        k = spine(pose, root(pose, dy, 0, .7))
        paw = {}
        for n, c in contact.items():
            u = (t - c) % 1
            z, y = step(u, duty, stride * duty, lift[n[0]])
            pitch = .45 * smooth(duty * .45, duty, u) * (1 - smooth(duty + .25 * (1 - duty), .97, u)) * fold
            if n[0] == 'f':                                             # the wrist gives as the leg trails, folds in the air and is straight to land
                pitch = (.35 * smooth(duty * .55, duty, u) + .75 * math.sin(math.pi * min(max((u - duty) / (.93 - duty), 0), 1))) * (1 - smooth(.80, .95, u))
            x, z0 = HOME[n]
            paw[n] = (x * spread, y, z0 + z + (.04 if n[0] == 'f' else .02), pitch)
        return k, stand(k, paw)
    return f

WALK, RUN = (.94, .62), (2.2, .25)
CW = dict(flL=.0, blR=.38, flR=.5, blL=.88)
CR = dict(flL=.07, flR=.21, blL=.50, blR=.62)


# The source bites at SNAP of its clip; the game lands the hit at half (ai.rs HIT_AT).
SNAP = .27
BITE = warp([(0, 0), (.38, SNAP - .12), (.5, SNAP), (.66, SNAP + .28), (1, 1)])
def attack(t):
    pose = src.pose('Attack', BITE(t))
    load = smooth(.05, .36, t) * (1 - smooth(.38, .48, t))              # down on its haunches, then through the target
    go = smooth(.38, .50, t) * (1 - smooth(.64, .92, t))
    k = spine(pose, root(pose, -.11 * load - .02 * go, -.16 * load + .30 * go, .5),
              {'hips': Quaternion(X, .14 * load - .10 * go), 'tail': Quaternion(X, -.5 * load + .35 * go), 'neck': Quaternion(X, -.10 * load)})
    hop = math.sin(math.pi * min(max((t - .37) / .12, 0), 1))
    back = math.sin(math.pi * min(max((t - .66) / .24, 0), 1))
    paw = {}
    for n, (x, z) in HOME.items():
        if n[0] == 'f':
            u = smooth(.37, .49, t) - smooth(.66, .90, t)
            paw[n] = (x * (1 + .15 * u), .16 * hop + .05 * back, z + .27 * u, .8 * hop + .5 * back)
        else:
            paw[n] = (x, 0, z, .30 * go)
    return k, stand(k, paw)


def hurt(t):
    pose = src.pose('Idle_HitReact_Left', .08 + .92 * t)
    hit = math.exp(-3 * t) * smooth(-.05, .10, t) * (1 - smooth(.8, 1, t))
    k = spine(pose, root(pose, -.06 * hit, -.10 * hit, .5), {'hips': Quaternion(Z, -.12 * hit), 'chest': Quaternion(Z, -.10 * hit), 'neck': Quaternion(Y, -.35 * hit) @ Quaternion(X, -.25 * hit),
                                                             'tail': Quaternion(X, .6 * hit)})
    return k, stand(k, home)


def death(seconds=.8, n=13):
    """The legs go and it drops on its side: down by .4 s, the life of a corpse in the sim (respawn.rs CORPSE_TIME), then the mane settles."""
    to = warp([(0, 0), (.30, .42), (.50, .80), (.72, 1), (1, 1)])
    first, _ = hurt(.12)
    keys = []
    for i in range(n):
        t = i / (n - 1)
        pose = src.pose('Death', to(t))
        k = spine(pose, root(pose, 0, 0), {'pwL': Quaternion(X, .45), 'pwR': Quaternion(X, .75)})
        e = smooth(0, .16, t)
        for q in parts:
            a, o = first[q.name]
            z = k[q.name][0]
            k[q.name] = (a.slerp(z if z.dot(a) > 0 else -z, e), o.lerp(k[q.name][1], e))
        k = fk(parts, {q.name: k[q.name][0] for q in parts}, k['hips'][1])
        keys.append(k)
    settle(keys, parts)
    for i, k in enumerate(keys):
        t = i / (n - 1)
        # one bounce off the page, as it lands
        y = .04 * math.sin(math.pi * min(max((t - .5) / .18, 0), 1))
        for m_ in k:
            k[m_] = (k[m_][0], k[m_][1] + V((0, y, 0)))
    return dict(name='death', seconds=seconds, loop=False, stride=0, keys=keys)


clips = [build('idle', 3.2, 8, True, idle),
         build('walk', .85, 16, True, gait('Walk', *WALK, dict(f=.09, b=.08), CW, -.03, .9, 1), WALK[0]),
         build('run', .5, 16, True, gait('Gallop', *RUN, dict(f=.24, b=.20), CR, -.05, .8, 1.3), RUN[0]),
         build('attack', .8, 16, False, attack), build('hurt', .4, 7, False, hurt), death()]
drift = {}
for c, (stride, duty), at in ((clips[1], WALK, CW), (clips[2], RUN, CR)):
    for n in at:
        drift[f"{c['name']} {n}"] = slide(c, [('pw' + n[2] if n[0] == 'f' else n, TOE.get(n, SOLE[n]), lambda t, a=at[n], d=duty: .04 < (t - a) % 1 < d - .04)])
info = dict(title='Charcoal Hound', credit=src.info['credit'], materials=['charcoal', 'rust', 'dust', 'ink', 'amber'])
export('charcoal_hound', parts, clips, info, OUT + '/charcoal_hound.json')
save_blend(parts, clips, [('charcoal', (.16, .12, .12)), ('rust', (.5, .22, .1)), ('dust', (.55, .5, .46)), ('ink', (.03, .03, .04)), ('amber', (.95, .65, .1))], OUT + '/charcoal_hound.blend')
print('REACH missed (mm)', {k: round(v * 1000, 1) for k, v in worst.items()}, 'SLIDE (mm over a stand)', {k: round(v * 1000, 1) for k, v in drift.items()})
