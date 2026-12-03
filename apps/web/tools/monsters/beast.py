# What a beast's builder has on top of lib.py: a skeleton of rigid parts, pieces of an outside model stretched onto its limbs, tapered tubes,
# wings (a membrane between fingers, or only its pencil lines), and poses from turns and planted feet.
from lib import *

TAU = 2 * math.pi
SIDE = dict(L=1, R=-1)
OUT = sys.argv[sys.argv.index('--') + 1]
I = Quaternion()


def rot(x=0, y=0, z=0):
    """Turns in degrees: round y (the yaw), then x (the nod, down is +), then z."""
    r = math.radians
    return Quaternion(Y, r(y)) @ Quaternion(X, r(x)) @ Quaternion(Z, r(z))


def mir(v):
    return V((-v[0], v[1], v[2]))


def clamp01(x):
    return min(max(x, 0), 1)


def mix(a, b, t):
    if isinstance(a, Quaternion):
        return a.slerp(b if a.dot(b) > 0 else -b, t)
    return a.lerp(b, t) if hasattr(a, 'lerp') else a + (b - a) * t


def track(t, *pts):
    """Eased through (time, value) points."""
    if t <= pts[0][0]:
        return pts[0][1]
    for (a, x), (b, y) in zip(pts, pts[1:]):
        if t <= b:
            return mix(x, y, smooth(a, b, t))
    return pts[-1][1]


def spline(pts, n):
    """n + 1 points along a Catmull-Rom curve through `pts`: each a tuple (place and whatever else) of vectors or numbers."""
    out = []
    k = len(pts) - 1
    for i in range(n + 1):
        x = i / n * k
        j = min(int(x), k - 1)
        t = x - j
        a, b, c, d = (pts[min(max(j + o, 0), k)] for o in (-1, 0, 1, 2))
        out.append(tuple(b[m] * 1.0 + ((c[m] - a[m]) * t + (a[m] * 2 - b[m] * 5 + c[m] * 4 - d[m]) * t * t + (b[m] * 3 - a[m] - c[m] * 3 + d[m]) * t ** 3) * .5 for m in range(len(b))))
    return out


class Beast:
    def __init__(self, name, joints, parents):
        self.name, self.J, self.P = name, {k: V(v) for k, v in joints.items()}, parents
        self.p = {n: Part(n, parents[n], self.J[n]) for n in joints}
        self.parts = [self.p[n] for n in joints]
        self.worst, self.stand = {}, {}

    # ---- shapes (all in figure space) ----
    def raw(self, part, vs, ts, mat, mode=2, cap=None):
        q = self.p[part]
        q.mode = mode
        q.add([V(v) - q.joint for v in vs], ts, mat, cap)
        q.mode = 2

    def limb(self, part, src, piece, a, b, A, B, rx=1, rz=1, mat=0, sref=X, dref=X, both=True, rough=.0, level1=None, mode=2, shape=None, flip=True):
        """A source's piece that lies along a -> b, laid along A -> B: as much longer, and `rx`, `rz` as thick. A name ending in L is built again
        for the other side. shape(v): a last change of a vertex in the bone's own frame (x, 0..1 along it, z)."""
        vs, f, m = src.pieces[piece]
        a, b, A, B = V(a), V(b), V(A), V(B)
        if part[-1] == 'R' and flip:                                    # a right limb of its own size: the left piece, turned over
            vs, a, b, sref = [mir(v) for v in vs], mir(a), mir(b), mir(sref)
            f = [f[i + o] for i in range(0, len(f), 3) for o in (0, 2, 1)]
        def fr(d, ref):
            y = d.normalized()
            x = (V(ref) - y * V(ref).dot(y)).normalized()
            return x, y, x.cross(y)
        S, D = fr(b - a, sref), fr(B - A, dref)
        k = (B - A).length / (b - a).length
        out = []
        for v in vs:
            d = v - a
            u = V((d.dot(S[0]) * rx, d.dot(S[1]) * k, d.dot(S[2]) * rz))
            if shape:
                u.y /= (B - A).length
                u = V(shape(u))
                u.y *= (B - A).length
            w = A + D[0] * u.x + D[1] * u.y + D[2] * u.z
            out.append(w * 1.0 if not rough else w + (w - A).normalized() * rough * noise.noise(v * 4))
        ts = [tuple(f[i:i + 3]) for i in range(0, len(f), 3)]
        mt = (lambda i: mat(sum((out[j] for j in ts[i]), V((0, 0, 0))) / 3, m[i])) if callable(mat) else mat
        cap = lambda i: not m[i]
        self.raw(part, out, ts, mt, mode, cap)
        if level1:
            self.p[part].level1 = level1
        if both and part[-1] == 'L':
            o = part[:-1] + 'R'
            self.raw(o, [mir(v) for v in out], [(x, z, y) for x, y, z in ts], mt, mode, cap)
            if level1:
                self.p[o].level1 = level1

    def tube(self, part, pts, mat=0, n=8, seg=8, low=(3, 4), fat=1.1, ref=X, both=False, ends=True):
        """A tapered tube through pts [(place, rx, rz)]; rx is across `ref`. low: (rings, sides) at level 1, None: not there."""
        pts = [(V(q[0]), q[1], q[2] if len(q) > 2 else q[1]) for q in pts]
        def draw(mode, n, seg, k):
            ring = spline(pts, n)
            vs, ts = [], []
            for i, (c, rx, rz) in enumerate(ring):
                d = (ring[min(i + 1, n)][0] - ring[max(i - 1, 0)][0]).normalized()
                x = (V(ref) - d * V(ref).dot(d)).normalized()
                z = x.cross(d)
                vs += [c + x * (math.cos(TAU * j / seg) * max(rx, .001) * k) + z * (math.sin(TAU * j / seg) * max(rz, .001) * k) for j in range(seg)]
            for i in range(n):
                for j in range(seg):
                    a, b, c, d = i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + j, (i + 1) * seg + (j + 1) % seg
                    ts += [(a, b, c), (b, d, c)]
            for i in (0, n):
                o = len(vs)
                vs.append(ring[i][0] + (ring[i][0] - ring[1 if i == 0 else n - 1][0]).normalized() * (min(ring[i][1], ring[i][2]) * .5))
                ts += [(o, i * seg + (j + 1) % seg, i * seg + j) if i == 0 else (o, i * seg + j, i * seg + (j + 1) % seg) for j in range(seg)]
            mid = sum(vs, V((0, 0, 0))) / len(vs)
            if sum((vs[a] - mid).dot((vs[b] - mid).cross(vs[c] - mid)) for a, b, c in ts) < 0:
                ts = [(a, c, b) for a, b, c in ts]
            self.raw(part, vs, ts, mat, mode)
            if both:
                self.raw(part[:-1] + 'R', [mir(v) for v in vs], [(a, c, b) for a, b, c in ts], mat, mode)
        draw(0, n, seg, 1)
        if low:
            draw(1, low[0], low[1], fat)

    def line(self, part, pts, r, mat, low=1.5, low_every=1, both=False):
        """A pencil line: three sides, thicker far away (low: how much; 0: not there)."""
        pts = [V(q) for q in pts]
        for mode, k, ps in ((0, 1, pts), (1, low, pts[::low_every] + ([pts[-1]] if (len(pts) - 1) % low_every else []))):
            if not k:
                continue
            q = self.p[part]
            for s in (part,) + ((part[:-1] + 'R',) if both else ()):
                q = self.p[s]
                q.mode = mode
                q._tube([(v if s == part else mir(v)) - q.joint for v in ps], [r * k] * len(ps), mat, 3)
                q.mode = 2

    def spike(self, part, a, b, w, mat, side=X, thick=.5, low=True, both=False):
        for s in (part,) + ((part[:-1] + 'R',) if both else ()):
            q, f = self.p[s], (V if s == part else mir)
            q.shard(f(a) - q.joint, f(b) - q.joint, w, mat, side=f(side), thick=thick, low=low)

    def sheet(self, part, top, bottom, mat, thick=.02, mode=2):
        """A thin closed sheet between two lines of points (as many each): a piece of membrane or cloth."""
        n = len(top)
        pts = [V(v) for v in list(top) + list(bottom)]
        nr = V((0, 0, 0))
        for i in range(n - 1):
            nr += (pts[i + 1] - pts[i]).cross(pts[n + i] - pts[i]) + (pts[n + i] - pts[n + i + 1]).cross(pts[i + 1] - pts[n + i + 1])
        nr.normalize()
        vs = [v + nr * thick / 2 for v in pts] + [v - nr * thick / 2 for v in pts]
        m = 2 * n
        fs = []
        for i in range(n - 1):
            fs += [(i, i + 1, n + i), (i + 1, n + i + 1, n + i), (m + i, m + n + i, m + i + 1), (m + i + 1, m + n + i, m + n + i + 1)]
        rim = list(range(n)) + list(range(2 * n - 1, n - 1, -1))
        for a, b in zip(rim, rim[1:] + rim[:1]):
            fs += [(a, m + a, b), (b, m + a, m + b)]
        bm = bmesh.new()
        bv = [bm.verts.new(v) for v in vs]
        for f in fs:
            try:
                bm.faces.new([bv[i] for i in f])
            except ValueError:
                pass
        bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-5)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        bm.verts.index_update()
        self.raw(part, [v.co.copy() for v in bm.verts], [tuple(v.index for v in f.verts) for f in bm.faces], mat, mode)
        bm.free()

    def tooth(self, part, ring, mat, thick=.022, mode=1):
        """A thin closed sheet with this outline (a fan from its first point)."""
        ring = [V(q) for q in ring]
        n = (ring[1] - ring[0]).cross(ring[-1] - ring[0]).normalized() * thick / 2
        m = len(ring)
        fs = [(0, i, i + 1) for i in range(1, m - 1)] + [(m, m + i + 1, m + i) for i in range(1, m - 1)]
        for i in range(m):
            k = (i + 1) % m
            fs += [(i, m + i, k), (k, m + i, m + k)]
        self.raw(part, [q + n for q in ring] + [q - n for q in ring], fs, mat, mode)

    def budget(self, n0, n1):
        """Shares out a level's triangles: what is drawn for that level alone is kept, the skins (mode 2) get the rest by their size."""
        for l, n in ((0, n0), (1, n1)):
            n -= sum(t[5] == l for q in self.parts for t in q.tris)
            size = {q.name: (sum(t[5] == 2 for t in q.tris), sum((q.verts[b] - q.verts[a]).cross(q.verts[c] - q.verts[a]).length / 2 for a, b, c, _, _, m in q.tris if m == 2)) for q in self.parts}
            w = {k: (c ** .5 * a ** .35 if c else 0) for k, (c, a) in size.items()}
            left, todo = n, {k for k in w if w[k]}
            while todo:                                                 # a part that has fewer than its share keeps all it has
                s = sum(w[k] for k in todo)
                full = {k for k in todo if size[k][0] <= left * w[k] / s}
                if not full:
                    for k in todo:
                        setattr(self.p[k], f'level{l}', max(int(left * w[k] / s), 8))
                    break
                for k in full:
                    setattr(self.p[k], f'level{l}', size[k][0])
                    left -= size[k][0]
                todo -= full

    # ---- motion ----
    toe, scale, size = .15, 1, 1

    def feet(self, spec):
        """spec {foot part: (upper, lower, pole, ball of the foot in figure space at rest)}."""
        self.F = {k: (u, l, V(pole), V(ball)) for k, (u, l, pole, ball) in spec.items()}

    def key(self, root=(0, 0, 0), rel=None, feet=None, reach=None, tips=None, place=None):
        """One drawing. root: the first part's shift from rest. rel {part: turn in its parent's frame}. feet {foot: (x, z, y, pitch, yaw) of its ball, or None:
        hangs on its leg}; a foot not named stands where it does at rest. reach {end part: (upper, lower, place, pole)}: an arm by its wrist. tips {lower part: (upper, its tip at rest, place, pole)}: a limb of two parts by its tip."""
        rel = rel or {}
        turn = {}
        for q in self.parts:
            turn[q.name] = (turn[q.parent] if q.parent else I) @ rel.get(q.name, I)
        k = fk(self.parts, turn, self.J[self.parts[0].name] + V(root))
        miss = 0
        for n, (u, l, pole, ball) in self.F.items():
            f = (feet or {}).get(n, 0)
            if f is None:
                continue
            x, z, y, pitch, yaw = f or (ball.x, ball.z, 0, 0, 0)
            y += self.toe * math.sin(max(pitch, 0))                     # it rolls over its toes: they stay on the ground, not in it
            q = Quaternion(Y, yaw) @ Quaternion(X, pitch)
            hock = V((x, ball.y + y, z)) + q @ (self.J[n] - ball)
            par = turn[self.P[u]]
            miss = max(miss, leg(k, self.p, u, l, n, hock, par @ pole, par @ X))
            k[n] = (q, k[n][1])
        for n, (u, l, at, pole) in (reach or {}).items():
            par = turn[self.P[u]]
            miss = max(miss, leg(k, self.p, u, l, n, V(at), V(pole), par @ X))
            k[n] = (k[l][0] @ rel.get(n, I), k[n][1])
            self.follow(k, n, rel)
        for l, (u, tip, at, pole) in (tips or {}).items():
            par = turn[self.P[u]]
            miss = max(miss, leg(k, self.p, u, l, V(tip) - self.J[l], V(at), V(pole), par @ X))
        if place:
            place(k)
        return k, miss

    def drape(self, rel, root=(0, 0), sink=.03, stiff=None, limit=100):
        """Where a body comes to rest: the first part lies on the ground as `rel` turns it, then each part, from the trunk outwards, turns on its joint (and round its
        own length) from what `rel` says until it is as low as it gets without going more than `sink` into the page. -> (root's shift, rel). stiff: not those."""
        out, turn, place = {}, {}, {}
        for q in self.parts:
            base = (turn[q.parent] if q.parent else I) @ rel.get(q.name, I)
            vs = q.verts if len(q.verts) < 90 else q.verts[::len(q.verts) // 80]
            if not q.parent:
                y = -min((base @ v).y for v in q.verts) - sink
                turn[q.name], place[q.name] = base, V((self.J[q.name].x + root[0], y, self.J[q.name].z + root[1]))
                out[q.name] = rel.get(q.name, I)
                continue
            o = place[q.parent] + turn[q.parent] @ (q.joint - self.J[q.parent])
            kids = {tuple(self.J[x.name]) for x in self.parts if x.parent == q.name}
            trunk = len(kids) > 1                                       # the trunk lies as it fell: it does not roll over
            c = V(kids.pop()) - q.joint if len(kids) == 1 else sum(vs, V((0, 0, 0))) / len(vs)
            best = (1e9, base)
            if q.name not in (stiff or ()):
                d = base @ c
                ax = V((d.x, 0, d.z)).cross(Y)
                ax = ax.normalized() if ax.length > 1e-4 else X
                for i in range(-limit // 8, limit // 8 + 1):
                    a = Quaternion(ax, math.radians(8 * i)) @ base
                    for w in (range(-6, 7) if len(kids) == 0 and not trunk else (0,)):
                        g = Quaternion((a @ c).normalized(), math.radians(15 * w)) @ a
                        ys = [(g @ v).y + o.y for v in vs]
                        under = max(-sink - min(ys), 0)
                        h = g @ c
                        away = 1 - (h.x * d.x + h.z * d.z) / (math.hypot(h.x, h.z) * math.hypot(d.x, d.z) + 1e-6)   # it falls the way it points
                        cost = 2 * away + sum(ys) / len(ys) + .5 * max(ys) + 12 * under + .0006 * abs(8 * i) + .0004 * abs(15 * w)
                        if cost < best[0]:
                            best = (cost, g)
            turn[q.name], place[q.name] = best[1], o
            out[q.name] = turn[q.parent].conjugated() @ best[1]
        first = self.parts[0].name
        return place[first] - self.J[first], out

    def reach_of(self, clip, parts, t=.5):
        """Where the foremost point of `parts` is at t of a clip (figure units): what the report says about a hit."""
        k = clip['keys'][round((len(clip['keys']) - 1) * t)]
        clip['hit'] = max((k[n][1] + k[n][0] @ v for n in parts for v in self.p[n].verts), key=lambda v: v.z)
        return clip

    def fall(self, end, down=.42, power=1.8, bounce=None, start=None):
        """A death clip's drawing at t: from the stand to `end` (a drape), all of it down by `down`. start: the turns it stands in. bounce(f): turns on the way, added."""
        shift, rel = end
        def f(t):
            g = clamp01(t / down)
            d = g ** power
            r = {n: mix((start or {}).get(n, I), q, d) for n, q in rel.items()}
            for n, q in (bounce(g) if bounce else {}).items():
                r[n] = r.get(n, I) @ q
            return self.key(V(shift) * d, r, {n: None for n in self.F} if t > 0 else None)
        return f

    def follow(self, k, n, rel):
        for q in self.parts:
            if q.parent == n:
                k[q.name] = (k[n][0] @ rel.get(q.name, I), k[n][1] + k[n][0] @ (q.joint - self.J[n]))
                self.follow(k, q.name, rel)

    def clip(self, name, seconds, n, loop, f, stride=0, ground=False):
        """ground: every drawing is let down, or lifted, until its lowest point is on the ground (a fall)."""
        keys = []
        for i in range(n):
            k, m = f(i / n if loop else i / (n - 1))
            self.worst[name] = max(self.worst.get(name, 0), m)
            keys.append(k)
            if ground:
                low = min((k[q.name][1] + k[q.name][0] @ v).y for q in self.parts for v in q.verts)
                for x in k:
                    k[x] = (k[x][0], k[x][1] - V((0, low, 0)))
        return dict(name=name, seconds=seconds, loop=loop, stride=stride, keys=keys)

    def finish(self, clips, credit, stands=None):
        """Writes it out, with the numbers for the report."""
        drift = {}
        for c in clips:
            if c['stride'] and stands and c['name'] in stands:
                for n, off, duty in stands[c['name']]:
                    ball = self.F[n][3] - self.J[n]
                    drift[c['name'] + ' ' + n] = round(1000 * slide(c, [(n, ball, lambda t: .04 < (t + off) % 1 < duty - .04)]), 1)
        low = {c['name']: (lambda m: f'{round(1000 * m[0])} {m[1]}')(min(((k[q.name][1] + k[q.name][0] @ v).y, q.name) for k in c['keys'] for q in self.parts for v in q.verts)) for c in clips}
        down = {}
        for c in clips:
            if c['name'] == 'death':
                for t in (.25, .5, 1):
                    k = c['keys'][round((len(c['keys']) - 1) * t)]
                    down[t] = round(max((k[q.name][1] + k[q.name][0] @ v).y for q in self.parts for v in q.verts), 2)
        if self.size != 1:                                              # built in our own metres, written so that the game's scale gives its size
            for q in self.parts:
                q.joint *= self.size
                for v in q.verts:
                    v *= self.size
            for c in clips:
                for k in c['keys']:
                    for n in k:
                        k[n] = (k[n][0], k[n][1] * self.size)
                if c.get('hit'):
                    c['hit'] = c['hit'] * self.size
        for c in clips:                                                 # the game's walk counts metres of the world: the file has them at the figure's scale
            c['stride'] = round(c['stride'] * self.scale * self.size, 3)
        still = bounds(self.parts, [c for c in clips if c['name'] == 'idle'], ())
        hits = {c['name']: [round(x, 2) for x in c['hit']] for c in clips if c.get('hit')}
        info = dict(credit=credit, hits=hits, bounds={c['name']: bounds(self.parts, [c], ()) for c in clips}, idle=still)
        export(self.name, self.parts, clips, info, f'{OUT}/{self.name}.json')
        save_blend(self.parts, clips, [('body', (.5, .5, .5)), ('second', (.7, .6, .5)), ('accent', (.8, .4, .3)), ('ink', (.03, .03, .05)), ('mustard', (.89, .69, .19)), ('paper', (.95, .92, .84)), ('graphite', (.4, .4, .45)), ('horn', (.8, .75, .65))], f'{OUT}/{self.name}.blend')
        print('REACH missed (mm)', {k: round(v * 1000, 1) for k, v in self.worst.items()}, 'SLIDE (mm)', drift, 'lowest (mm)', low, 'death height (m)', down, 'TRIS raw', {q.name: [sum(t[5] in (l, 2) for t in q.tris) for l in (0, 1)] for q in self.parts})


def wing(b, parts, arm, fingers, trail, mat, vein, tip=None, bone=(.035, .022), th=.022, wire=False, dip=.20, tears=(), seed=1):
    """A wing as three rigid parts (arm, hand, outer hand). arm: shoulder, elbow, wrist. fingers: tips from the wrist, the leading edge first; trail: where the
    membrane ends on the body. wire: only its lines. dip: how deep the trailing edge is scalloped. tears {gap: deeper}. Seam: every gap belongs to one part."""
    rnd = random.Random(seed)
    sh, el, wr = (V(v) for v in arm)
    tips = [V(t) for t in fingers] + [V(trail)]
    n = len(fingers)
    roots = [wr] * n + [sh]
    owner = lambda i: parts[2] if i == 0 else parts[1] if i < n - 1 else parts[0]
    def edge(i, k=0):
        """The trailing edge of gap i, from tip i to tip i + 1: torn teeth."""
        a, c = tips[i], tips[i + 1]
        inn = (roots[i] + roots[min(i + 1, n)]) / 2
        out = []
        m = 6
        for j in range(m + 1):
            t = j / m
            q = a.lerp(c, t)
            d = math.sin(math.pi * t) * (dip + tears.get(i, 0) if isinstance(tears, dict) else dip)
            if 0 < j < m:
                d += (.10 if j % 2 else -.05) * rnd.uniform(.6, 1.2)
            out.append(q.lerp(inn, max(d, 0)))
        return out
    for i in range(n):
        e = edge(i)
        part = owner(i)
        if not wire:
            r0, r1 = roots[i], roots[min(i + 1, n)]
            top = [r0.lerp(r1, j / 6) for j in range(7)] if i == n - 1 else [wr + (e[j] - wr).normalized() * .01 for j in range(7)]
            mid = [a.lerp(c, .72) for a, c in zip(top, e)]
            for lo, hi, mm in (((top, mid, mat), (mid, e, tip if tip is not None else mat)) if True else ()):
                b.sheet(part, lo, hi, mm, th, 0)
            if tip is None:
                b.sheet(part, [top[j] for j in (0, 2, 4, 6)], [e[j] for j in ((0, 3, 4, 6) if i != n - 1 else (0, 2, 4, 6))], mat, th * 1.2, 1)
            else:
                b.sheet(part, [top[j] for j in (0, 3, 6)], [mid[j] for j in (0, 3, 6)], mat, th * 1.2, 1)
                b.sheet(part, [mid[j] for j in (0, 3, 6)], [e[j] for j in (0, 3, 6)], tip, th * 1.2, 1)
        else:
            b.line(part, e, .013, vein, low=1.7, low_every=2)
    bow = lambda a, c, k: [a, a.lerp(c, .5) + V((0, k, 0)), c]
    for i in range(n):
        part = owner(i) if i else parts[2]
        if wire:
            q = bow(wr, tips[i], .05)
            b.line(part, [x[0] for x in spline([(v,) for v in q], 3)], .020 if i else .026, vein, low=1.5, low_every=3 if i else 1)
        else:
            q = bow(wr, tips[i], .05)
            b.tube(part, [(q[0], bone[1] * 1.3), (q[1], bone[1]), (q[2], bone[1] * .35)], vein, 4, 5, (1, 3), 1.2)
    if wire:
        b.line(parts[0], [sh, el, wr], .032, vein, low=1.4)
        b.line(parts[0], [sh + V((0, .05, .03)), el + V((.02, .06, .02)), wr + V((0, .04, .01))], .013, vein, low=0)
    else:
        b.tube(parts[0], [(sh, bone[0] * 1.5), (el, bone[0]), (wr, bone[0] * .85)], vein, 6, 6, (2, 4), 1.1)
