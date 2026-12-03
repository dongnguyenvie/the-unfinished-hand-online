# Tatter-Cloak (Sứ Giả Áo Choàng Rách): a tall hooded figure whose cloak is torn page-edges. Nobody is in it.
# From the Man Cover of plaggy (CC0 1.0): the folds of the cloth. Ours: the A of its shape, the hood, the strips of its hem, the sleeves and the quill, every clip.
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from beast import *
import bpy

s = Source('cover')
BODY, PALE, GOLD, INK, MUSTARD, PAPER, LEAD, HORN = range(8)
STRIPS = 8
YC = 1.02                                                               # where the cloth is cut: strips hang below
J = dict(body=(0, 1.30, 0), hood=(0, 1.86, .02), uaL=(.24, 1.62, .04), laL=(.46, 1.30, .22), uaR=(-.24, 1.62, .04), laR=(-.46, 1.30, .22), quill=(-.50, 1.10, .50))
P = dict(body='', hood='body', uaL='body', laL='uaL', uaR='body', laR='uaR', quill='laR')
ang = lambda i: TAU * (i + .5) / STRIPS
for i in range(STRIPS):
    J[f'h{i}'], P[f'h{i}'] = (math.sin(ang(i)) * .30, YC, math.cos(ang(i)) * .26), 'body'
b = Beast('tatter_cloak', J, P)

# The cloth: drawn taller and narrower, thinned out, cut into the upper cloak and the strips, and given two sides.
vs, f, _ = s.pieces['cloth']
me = bpy.data.meshes.new('c')
me.from_pydata(vs, [], [f[i:i + 3] for i in range(0, len(f), 3)])
o = bpy.data.objects.new('c', me)
bpy.context.scene.collection.objects.link(o)
w = o.modifiers.new('w', 'WELD'); w.merge_threshold = 1e-3
d = o.modifiers.new('d', 'DECIMATE'); d.ratio = .22
low = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
def shape(v):
    y = v.y / 1.8
    k = .44 + .78 * (1 - y) ** 1.1                                       # an A: narrow shoulders, a wide hem
    r = math.hypot(v.x, v.z)
    k *= min(1, .20 + .80 * (max(1 - y, 0) / .12) ** .6) if y > .88 else 1
    return V((v.x * k * 1.05, .22 + y * 1.78, v.z * k))
base = bmesh.new()
base.from_mesh(low)
for v in base.verts:
    v.co = shape(v.co)


def cloth(part, keep, mat, thick=.022, mode=2, n1=None):
    """What `keep`s of the cloth [(point, outward normal)], with an inside."""
    bm = base.copy()
    for at, nr in keep:
        bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], dist=1e-5, plane_co=at, plane_no=nr, clear_outer=True)
    if not bm.faces:
        return
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.verts.index_update()
    bm.normal_update()
    out = sum((1 if f.normal.dot(f.calc_center_median() - V((0, f.calc_center_median().y, 0))) > 0 else -1) * f.calc_area() for f in bm.faces)
    g = 1 if out > 0 else -1
    n = len(bm.verts)
    a = [v.co + v.normal * g * thick / 2 for v in bm.verts]
    c = [v.co - v.normal * g * thick / 2 for v in bm.verts]
    fs = []
    for q in bm.faces:
        i = [v.index for v in q.verts]
        i = i if g > 0 else i[::-1]
        fs += [tuple(i), (n + i[2], n + i[1], n + i[0])]
    for e in bm.edges:
        if e.is_boundary:
            l = e.link_loops[0]
            x, y = l.vert.index, l.link_loop_next.vert.index
            if g < 0:
                x, y = y, x
            fs += [(x, n + x, y), (y, n + x, n + y)]
    b.raw(part, a + c, fs, (lambda i, fs=fs: mat(sum(((a + c)[q] for q in fs[i]), V((0, 0, 0))) / 3)) if callable(mat) else mat, mode)
    bm.free()


cloth('body', [((0, YC - .10, 0), (0, -1, 0)), ((0, 1.80, 0), (0, 1, 0))], BODY)
b.p['body'].level1 = 90
b.tube('body', [((0, 1.74, 0), .15, .13), ((0, 1.40, 0), .24, .21), ((0, 1.04, 0), .30, .27), ((0, .86, 0), .25, .22)], BODY, 5, 9, (1, 6), 1.0)    # a lining: where the cloth opens at the waist there is more cloth, not a hole
for i in range(STRIPS):
    n = f'h{i}'
    a = ang(i)
    u, t = V((math.sin(a), 0, math.cos(a) * .92)), V((math.cos(a), 0, -math.sin(a) * .92))
    L = .06 + .22 * ((i * 5) % 3) / 2
    o = .015 * (i % 2)                                                  # every other strip lies over its neighbours
    # the cloth, a long tooth of it
    top = [u * (.345 + o) + V((0, 1.12, 0)) + t * x for x in (-.15, 0, .15)]
    mid = [u * (.425 + o) + V((0, .76, 0)) + t * x for x in (-.185, .01, .185)]
    end = [u * (.50 + o) + V((0, y, 0)) + t * x for x, y in ((-.15, L + .42), (.02 + .05 * (i % 2 * 2 - 1), L + .20), (.15, L + .46))]
    b.sheet(n, top, mid, BODY, .02, 0)
    b.sheet(n, mid, end, BODY, .02, 0)
    b.tooth(n, [top[0], top[2], end[2], end[1], end[0]], BODY, .03)
    # and a slip of torn page under it, longer
    top = [u * .40 + V((0, .74, 0)) + t * x for x in (-.15, 0, .15)]
    mid = [u * .47 + V((0, .40, 0)) + t * x for x in (-.19, .01, .18)]
    end = [u * .55 + V((0, y, 0)) + t * x for x, y in ((-.15, L + .14), (.01 - .06 * (i % 2 * 2 - 1), L), (.14, L + .18))]
    b.sheet(n, top, mid, PALE, .018, 0)
    b.sheet(n, mid, end, PALE, .018, 0)
    q = end[1]
    b.tooth(n, [top[0], top[2], end[2], q, end[0]], PALE, .026)
    b.line(n, [end[0] + u * .02 + V((0, .04, 0)), q + u * .02 + V((0, .07, 0)), end[2] + u * .02 + V((0, .02, 0))], .014, GOLD, low=1.5)

# The hood: a wide cowl, open in front, its tip fallen over behind; nothing inside but two eyes.
H = b.J['hood']
b.tube('hood', [((0, 1.64, -.02), .30, .24), ((0, 1.80, .00), .25, .24), ((0, 1.98, .02), .235, .255), ((0, 2.14, -.06), .17, .20), ((.03, 2.18, -.26), .105, .11), ((.09, 2.02, -.46), .070, .07), ((.13, 1.78, -.54), .012, .012)], BODY, 11, 10, (6, 6), 1.08)
rim = []
for i in range(11):                                                     # the mouth of it: a torn edge of page, deep at the top
    a = TAU * i / 10
    rim.append((V((math.sin(a) * .205, 1.93 + math.cos(a) * .235, .20 + .12 * max(math.cos(a), 0) - .03 * abs(math.sin(a)))), .030))
b.tube('hood', rim, BODY, 14, 5, None, ref=Z)
b.p['hood'].ball(V((0, 1.92, .145)) - H, (.200, .225, .125), INK, 11, 7, low=(6, 4))
for k in (-1, 1):
    b.spike('hood', (k * .125, 1.955 + .012 * k, .235), (k * .030, 1.915, .270), .030, GOLD, side=Y, thick=.7, low=True)
b.p['body'].ball(V((.04, 1.53, .335)) - b.J['body'], (.065, .075, .05), MUSTARD, 7, 5, .2, low=(5, 3))      # the nick, on the cape

# A short cape over the shoulders, torn all round, so that from above it is one triangle.
n = 10
for i in range(n):
    a0, a1 = TAU * i / n, TAU * (i + 1) / n
    r = lambda a, w, y: V((math.sin(a) * w, y, math.cos(a) * w * .82))
    b.sheet('body', [r(a0, .19, 1.76), r((a0 + a1) / 2, .19, 1.78), r(a1, .19, 1.76)], [r(a0, .40, 1.46), r((a0 + a1) / 2, .45, 1.24 + .10 * (i % 2)), r(a1, .40, 1.46)], BODY, .02, 0)
q = b.p['body']
q.mode = 1
q._tube([V((0, 1.78, 0)) - q.joint, V((0, 1.36, 0)) - q.joint], [.19, .44], BODY, 7)
q.mode = 2

# Sleeves: wide, empty, torn at the cuff; fingers of ink. The right one holds a quill.
for side in 'LR':
    k = SIDE[side]
    A, B = b.J['ua' + side], b.J['la' + side]
    C = B + V((k * .04, -.18, .26))
    b.tube('ua' + side, [(A + V((-k * .06, .06, 0)), .10, .13), (A.lerp(B, .5), .10, .12), (B, .105, .12)], BODY, 4, 8, (2, 5), 1.08)
    b.tube('la' + side, [(A.lerp(B, .88), .09, .10), (B.lerp(C, .4), .115, .13), (C, .145, .17)], BODY, 4, 8, (2, 5), 1.08)
    for q in range(4):
        a = C + V((k * (.10 - .07 * q), -.06, -.02))
        b.spike('la' + side, a, a + V((0, -.24 - .07 * (q % 2), -.04)), .055, PALE, thick=.25, low=q % 2 == 0)
    for q in range(3):
        a = C + V((k * .045 * (q - 1), 0, .02))
        b.spike('la' + side, a, a + V((k * .02 * (q - 1), -.05, .17)), .020, INK, thick=.9, low=q == 1)
Q = b.J['quill']
b.line('quill', [Q + V((.02, -.12, .22)), Q + V((0, .02, .02)), Q + V((-.06, .22, -.18)), Q + V((-.16, .40, -.34))], .016, INK, low=1.5)
for k in (-1, 1):
    b.sheet('quill', [Q + V((-.02, .08, -.06)), Q + V((-.06, .22, -.18)), Q + V((-.16, .42, -.36))], [Q + V((-.02 + k * .05, .12, -.10)), Q + V((-.06 + k * .10, .30, -.24)), Q + V((-.18 + k * .03, .46, -.40))], PAPER, .014)
b.feet({})


b.budget(2940, 770)
b.scale = 1.1


def strips(t, sway=6, flare=0, back=0, turn=0, w=1):
    """The hem: each strip swings in its turn; flare lifts them all outwards, back trails them behind, turn winds them round (degrees)."""
    r = {}
    for i in range(STRIPS):
        a = ang(i)
        out = flare + sway * math.sin(TAU * (t * w - i * .11))
        q = Quaternion(V((-math.cos(a), 0, math.sin(a))), math.radians(out))
        r[f'h{i}'] = rot(back * (1 - .35 * math.cos(a)) + .4 * sway * math.sin(TAU * (t * w - .3))) @ Quaternion(V((math.sin(a), 0, math.cos(a))), math.radians(turn)) @ q
    return r


def idle(t):
    s1, c1 = math.sin(TAU * t), math.sin(TAU * (t - .2))
    return b.key((0, .06 + .05 * s1, 0), dict(body=rot(1.5 * c1, 2 * c1), hood=rot(3 * c1, 7 * math.sin(TAU * (t - .3))), uaL=rot(-4 * s1, 0, 3 * c1), uaR=rot(-4 * c1, 0, -3 * s1), laL=rot(-5 * c1), laR=rot(-5 * s1), quill=rot(4 * c1), **strips(t)))


# It does not walk: it leans and is carried, the hem behind it.
DRIFT = 1.8
def walk(t):
    s1, c1 = math.sin(TAU * t), math.sin(TAU * (t - .2))
    return b.key((.03 * c1, .08 + .035 * s1, 0), dict(body=rot(15 + 2 * c1, 0, 2 * c1), hood=rot(-8 + 2 * s1, 4 * c1), uaL=rot(16 + 5 * s1, 0, 8), uaR=rot(10 + 5 * c1, 0, -8), laL=rot(12 - 5 * c1), laR=rot(8 - 5 * s1), quill=rot(5 * c1), **strips(t, 8, 2, 22)))


# Quill-Dart: the arm with the quill goes back past the hood, then flicks; it leaves at half of the clip.
def attack(t):
    w = smooth(0, .30, t) * (1 - smooth(.40, .50, t))
    go = smooth(.41, .50, t) * (1 - smooth(.66, 1, t))
    r = dict(body=rot(-7 * w + 11 * go, -26 * w + 24 * go), hood=rot(2 * w - 4 * go, 20 * w - 18 * go), uaR=rot(-108 * w - 62 * go, -14 * w + 16 * go, 8 * w), laR=rot(-62 * w + 18 * go), quill=rot(-70 * w + 80 * go), uaL=rot(-34 * w + 18 * go, 0, 14 * w + 10 * go), laL=rot(-10 * w))
    r.update(strips(t, 5, 3 * w + 8 * go, -10 * w + 14 * go, 6 * w - 8 * go))
    return b.key((0, .06 + .05 * w - .04 * go, -.06 * w + .10 * go), r)


# Redline Seal: both arms up, the quill draws one whole ring over its head while the hem winds up with it; then it is stabbed down, and the ring is closed, at half of the clip.
def seal(t):
    up = smooth(0, .14, t)
    f = clamp01((t - .43) / .07) ** 1.5
    back = smooth(.74, 1, t)
    a = TAU * smooth(.10, .42, t) * 1.0
    w, go = up * (1 - f), f * (1 - back)
    r = dict(body=rot(-9 * w + 20 * go + 3 * math.cos(a) * w, 10 * math.sin(a) * w), hood=rot(-12 * w + 2 * go + 4 * math.cos(a) * w, 6 * math.sin(a) * w), uaR=rot(-138 * w - 38 * go + 24 * math.cos(a) * w, 0, -4 * w + 24 * math.sin(a) * w), laR=rot(-8 * w + 30 * go),
             quill=rot(-30 * w + 100 * go), uaL=rot(-96 * w - 22 * go, 0, 44 * w + 40 * go), laL=rot(-34 * w - 10 * go))
    r.update(strips(t, 3, 20 * w + 24 * go, 0, 26 * math.sin(a * .5) * w - 8 * go, 2))
    return b.key((0, .06 + .24 * w - .06 * go, .03 * go), r)


def hurt(t):
    h = math.exp(-2.8 * t) * smooth(-.04, .14, t) * (1 - smooth(.72, 1, t)) * 1.25
    return b.key((0, .06 + .03 * h, -.14 * h), dict(body=rot(-16 * h, 12 * h), hood=rot(-18 * h, 14 * h, 8 * h), uaL=rot(-40 * h, 0, 26 * h), uaR=rot(-20 * h, 0, -30 * h), laL=rot(-20 * h), **strips(t, 4, 12 * h, -16 * h)))


# Nobody was in it: the cloth comes down in a heap, and the hood last, on top. What is thicker than a heap of cloth goes into the page.
FLAT = {}
def lay(n, x, z, y, q):
    FLAT[n] = (q, V((x, y, z)))
lay('body', 0, -.10, .02, rot(84, 6))
for i in range(STRIPS):
    a = ang(i)
    lay(f'h{i}', math.sin(a) * .26, math.cos(a) * .24 - .05, .10 + .012 * (i % 3), Quaternion(V((-math.cos(a), 0, math.sin(a))), math.radians(84 - 4 * (i % 2))))
lay('hood', .10, .30, .16, rot(74, 24, 10))
lay('uaL', .34, .10, .10, rot(30, 30, 62)); lay('uaR', -.34, .06, .10, rot(40, -20, -62))
lay('laL', .66, .26, .10, rot(20, 40, 70)); lay('laR', -.70, .20, .10, rot(20, -50, -70))
lay('quill', -.62, .62, .05, rot(96, 60))


def death(t):
    k, m = b.key((0, .06 * (1 - clamp01(t / .2)), 0), strips(t, 3))
    for i, (n, (q, at)) in enumerate(FLAT.items()):
        late = .10 if n == 'hood' else .05 if n in ('uaL', 'uaR', 'quill') else .06 * ((int(n[1]) * 3) % 4) / 3 if n[0] == 'h' and n != 'hood' else 0
        w = clamp01((t - late) / (.44 - .10)) ** 1.8
        out = math.sin(math.pi * w) * .10
        k[n] = (mix(k[n][0], q, smooth(0, .95, w)), mix(k[n][1], at, w) + V((k[n][1].x, 0, k[n][1].z)) * out)
    return k, m


b.finish([b.clip('idle', 3.2, 10, True, idle), b.clip('walk', 1.1, 12, True, walk, DRIFT), b.reach_of(b.clip('attack', 1.0, 17, False, attack), ['laR', 'quill']), b.reach_of(b.clip('seal', 2.0, 31, False, seal), ['quill']),
          b.clip('hurt', .4, 7, False, hurt), b.clip('death', .8, 17, False, death)], s.info['credit'])
