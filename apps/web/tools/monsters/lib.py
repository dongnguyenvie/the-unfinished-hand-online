# The monster builders' shared half (Blender's Python, run headless by bake-monsters.mjs): a source file (sources/*.json.gz,
# made once from the CC0 downloads by extract.py) in, a model's parts at two levels and its clips out, as JSON.
# Figure space: x right, y up, z forward, metres. Every part's rest frame is the figure's axes at its joint.
import bmesh, gzip, json, math, os, random, sys
from mathutils import Vector, Matrix, Quaternion, Euler, noise

V = Vector
HERE = os.path.dirname(os.path.abspath(__file__))
X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))


class Source:
    """sources/<name>.json.gz: rest joints, the skin cut to one closed piece a bone group, and clips as dense samples."""

    def __init__(self, name):
        d = json.load(gzip.open(f'{HERE}/sources/{name}.json.gz', 'rt'))
        self.info = d['info']
        self.joints = {k: V(v) for k, v in d['joints'].items()}
        self.pieces = {k: ([V(p['v'][i:i + 3]) for i in range(0, len(p['v']), 3)], p['f'], p['m']) for k, p in d['pieces'].items()}
        self.clips = d['clips']

    def pose(self, clip, t, loop=False):
        """{bone: (turn from rest, joint place)} at t (0 to 1) of a clip."""
        c = self.clips[clip]
        n = len(c['keys'])
        x = (t % 1) * (n - 1) if loop else min(max(t, 0), 1) * (n - 1)
        i = min(int(x), n - 2)
        f = x - i
        out = {}
        for b, name in enumerate(c['bones']):
            a, z = c['keys'][i][b], c['keys'][i + 1][b]
            qa, qz = Quaternion(a[:4]), Quaternion(z[:4])
            out[name] = (qa.slerp(qz, f), V(a[4:]).lerp(V(z[4:]), f))
        return out


class Part:
    """A rigid piece: its mesh at two levels. mode 0: level 0 only, 1: level 1 only, 2: both (level 1 is simplified from it), 3: as 2,
    but level 0 only.
    `fine`: how many of the sides and rings that a builder writes level 0 gets. A part's `level0` is its skin's triangle count there (0: all)."""
    fine = 1

    def __init__(self, name, parent, joint):
        self.name, self.parent, self.joint = name, parent, V(joint)
        self.verts, self.tris, self.mode, self.cap = [], [], 2, False

    def add(self, verts, tris, mat, cap=None):
        o = len(self.verts)
        self.verts += [V(v) for v in verts]
        for i, (a, b, c) in enumerate(tris):
            self.tris.append((a + o, b + o, c + o, mat(i) if callable(mat) else mat,
                              int(cap(i) if callable(cap) else self.cap), self.mode))

    def both(self, hi, lo):
        """Two drawings of the same thing, a level each."""
        for self.mode, f in ((0, hi), (1, lo)):
            if f:
                f()
        self.mode = 2

    def hair(self, f):
        """What f draws gets no contour: a hairline (the cap flag of the mesh pass)."""
        self.cap = True
        f()
        self.cap = False

    def ball(self, c, r, mat=0, seg=10, rings=6, warp=0.0, low=(6, 4)):
        k = self.fine
        self.both(lambda: self._ball(c, r, mat, max(round(seg * k), 4), max(round(rings * k), 3), warp), low and (lambda: self._ball(c, r, mat, low[0], low[1], warp)))

    def _ball(self, c, r, mat, seg, rings, warp):
        r = r if hasattr(r, '__len__') else (r, r, r)
        vs, ts = [V((0, 1, 0))], []
        for i in range(1, rings):
            t = math.pi * i / rings
            for j in range(seg):
                p = 2 * math.pi * j / seg
                vs.append(V((math.sin(t) * math.cos(p), math.cos(t), math.sin(t) * math.sin(p))))
        vs.append(V((0, -1, 0)))
        at = lambda i, j: 1 + (i - 1) * seg + j % seg
        for j in range(seg):
            ts += [(0, at(1, j + 1), at(1, j)), (len(vs) - 1, at(rings - 1, j), at(rings - 1, j + 1))]
            for i in range(1, rings - 1):
                a, b, d, e = at(i, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + 1)
                ts += [(a, b, d), (b, e, d)]
        self.add([V(c) + V((v.x * r[0], v.y * r[1], v.z * r[2])) * (1 + warp * noise.noise(v * 2.1 + V(c) * 7)) for v in vs], ts, mat)

    def tube(self, pts, rad, mat=0, seg=7, low=4, fat=1.0):
        rad = rad if hasattr(rad, '__len__') else [rad] * len(pts)
        self.both(lambda: self._tube(pts, rad, mat, max(round(seg * self.fine), 3)), low and (lambda: self._tube(pts, [r * fat for r in rad], mat, low)))

    def _tube(self, pts, rad, mat, seg, closed=False, up=Z):
        n = len(pts)
        pts = [V(p) for p in pts]
        vs, ts = [], []
        for i in range(n):
            a, b = (pts[i - 1], pts[(i + 1) % n]) if closed else (pts[max(i - 1, 0)], pts[min(i + 1, n - 1)])
            d = (b - a).normalized()
            s = d.cross(up)
            s = (s if s.length > 1e-3 else d.cross(V((1, 0, 0.1)))).normalized()
            t = s.cross(d)
            for j in range(seg):
                p = 2 * math.pi * j / seg
                vs.append(pts[i] + (s * math.cos(p) + t * math.sin(p)) * rad[i])
        for i in range(n if closed else n - 1):
            for j in range(seg):
                a, b = i * seg + j, i * seg + (j + 1) % seg
                c, d = (i + 1) % n * seg + j, (i + 1) % n * seg + (j + 1) % seg
                ts += [(a, c, b), (b, c, d)]
        if not closed:
            for i, flip in ((0, False), (n - 1, True)):
                o = len(vs)
                vs.append(pts[i])
                for j in range(seg):
                    a, b = i * seg + j, i * seg + (j + 1) % seg
                    ts.append((o, b, a) if flip else (o, a, b))
        mid = sum(vs, V((0, 0, 0))) / len(vs)
        if sum((vs[a] - mid).dot((vs[b] - mid).cross(vs[c] - mid)) for a, b, c in ts) < 0:
            ts = [(a, c, b) for a, b, c in ts]
        self.add(vs, ts, mat)

    def ring(self, c, rx, ry, rad, mat, axis='z', seg=22, arc=(0, 1), low=10, fat=1.7):
        """An ellipse of wire: a construction oval, `arc` of it drawn."""
        def draw(seg, rad, sides):
            full = arc == (0, 1)
            n = seg if full else max(4, int(seg * (arc[1] - arc[0])))
            pts = []
            for i in range(n if full else n + 1):
                p = 2 * math.pi * (arc[0] + (arc[1] - arc[0]) * i / n)
                x, y = math.cos(p) * rx, math.sin(p) * ry
                pts.append(V(c) + V({'z': (x, y, 0), 'x': (0, y, x), 'y': (x, 0, y)}[axis]))
            self._tube(pts, [rad] * len(pts), mat, sides, full, {'z': Z, 'x': X, 'y': Y}[axis])
        self.both(lambda: draw(round(seg * self.fine), rad, 5 if self.fine == 1 else 3), low and (lambda: draw(low, rad * fat, 3)))

    def prism(self, outline, thick, mat, frame=None, low=True):
        """A flat sheet cut to an outline (x, y), its thickness along z; frame a 4x4 into the part's space. low: True the same at
        level 1, None nothing, or a function that draws it."""
        go = lambda: self._prism(outline, thick, mat, frame)
        self.both(go, go if low is True else low)

    def _prism(self, outline, thick, mat, frame=None):
        bm = bmesh.new()
        f = frame or Matrix()
        n = len(outline)
        vs = [bm.verts.new((x, y, z)) for z in (thick / 2, -thick / 2) for x, y in outline]
        bm.faces.new(vs[:n])
        bm.faces.new(list(reversed(vs[n:])))
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((vs[j], vs[i], vs[n + i], vs[n + j]))
        bmesh.ops.triangulate(bm, faces=bm.faces[:])
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        bm.verts.index_update()
        pts = [f @ v.co for v in bm.verts]
        ts = [tuple(v.index for v in fc.verts) for fc in bm.faces]
        bm.free()
        if f.determinant() < 0:
            ts = [(a, c, b) for a, b, c in ts]
        self.add(pts, ts, mat)

    def shard(self, base, tip, w, mat, side=X, thick=0.5, low=True):
        """A torn stroke: a four-sided spike, widest a third of the way out. low: at level 1 a three-sided one without the waist (True,
        or its own (base, tip, width)), or nothing (None)."""
        a, b = V(base), V(tip)
        d = b - a
        s = (side - d * side.dot(d) / d.length_squared).normalized()
        t = d.normalized().cross(s)
        m = a + d * 0.28
        hi = lambda: self.add([a - d * 0.12, m + s * w, m + t * w * thick, m - s * w, m - t * w * thick, b],
                              [(0, 2, 1), (0, 3, 2), (0, 4, 3), (0, 1, 4), (5, 1, 2), (5, 2, 3), (5, 3, 4), (5, 4, 1)], mat)
        self.both(hi, low and (lambda: self._spike(*(low if low is not True else (a, b, w)), mat, side)))

    def _spike(self, base, tip, w, mat, side=X):
        a, b = V(base), V(tip)
        d = b - a
        s = (side - d * side.dot(d) / d.length_squared).normalized()
        t = d.normalized().cross(s)
        self.add([a + s * w, a - s * w * 0.5 + t * w * 0.9, a - s * w * 0.5 - t * w * 0.9, b], [(0, 1, 3), (1, 2, 3), (2, 0, 3), (0, 2, 1)], mat)


def split(verts, tris, tag, y):
    """A closed piece cut level at `y`: (verts, tris, tags) below and above it, each closed again by a cap (tag None)."""
    out = []
    for keep in (-1, 1):
        bm = bmesh.new()
        lay = bm.faces.layers.int.new('m')
        vs = [bm.verts.new(v) for v in verts]
        for t, i in zip(tris, range(len(tris))):
            try:
                bm.faces.new([vs[j] for j in t])[lay] = i + 1
            except ValueError:
                pass
        g = bm.verts[:] + bm.edges[:] + bm.faces[:]
        bmesh.ops.bisect_plane(bm, geom=g, dist=1e-5, plane_co=(0, y, 0), plane_no=(0, -keep, 0), clear_outer=True)
        rim = [e for e in bm.edges if e.is_boundary and all(abs(v.co.y - y) < 1e-4 for v in e.verts)]
        for x in bmesh.ops.holes_fill(bm, edges=rim, sides=0)['faces']:
            x[lay] = 0
            if x.normal.y * keep > 0:
                x.normal_flip()
        bmesh.ops.triangulate(bm, faces=bm.faces[:])
        bm.verts.index_update()
        out.append(([v.co.copy() for v in bm.verts], [tuple(v.index for v in x.verts) for x in bm.faces], [tag(x[lay] - 1) if x[lay] else None for x in bm.faces]))
        bm.free()
    return out


# ---- motion ----

def smooth(a, b, x):
    x = min(max((x - a) / (b - a), 0), 1)
    return x * x * (3 - 2 * x)


def warp(points):
    """A time map through (out, in) points, piecewise linear: which source moment a key shows."""
    def f(t):
        for (a, x), (b, y) in zip(points, points[1:]):
            if t <= b:
                return x + (y - x) * (t - a) / (b - a)
        return points[-1][1]
    return f


def fk(parts, turn, root):
    """Joint places from turns (each from rest, in figure space) and the root's place."""
    k = {}
    by = {p.name: p for p in parts}
    for p in parts:
        k[p.name] = (turn[p.name], V(root) if not p.parent else k[p.parent][1] + k[p.parent][0] @ (p.joint - by[p.parent].joint))
    return k


def frame(d, x):
    y = d.normalized()
    x = (x - y * x.dot(y)).normalized()
    return Matrix((x, y, x.cross(y))).transposed()


def leg(k, by, upper, lower, end, target, pole, lateral):
    """Two-bone IK: turns `upper` and `lower` so that `end`'s joint comes to `target`, the middle joint towards `pole`.
    Returns how far short it falls (metres)."""
    H = k[upper][1]
    r1, r2 = by[lower].joint - by[upper].joint, by[end].joint - by[lower].joint if isinstance(end, str) else V(end)
    l1, l2 = r1.length, r2.length
    d = V(target) - H
    L = d.length
    c = min(max(L, abs(l1 - l2) + 1e-4), l1 + l2 - 1e-4)
    u = d.normalized()
    p = (pole - u * pole.dot(u)).normalized()
    a = (l1 * l1 - l2 * l2 + c * c) / (2 * c)
    knee = H + u * a + p * math.sqrt(max(l1 * l1 - a * a, 0))
    foot = H + u * c
    k[upper] = ((frame(knee - H, lateral) @ frame(r1, X).transposed()).to_quaternion(), H)
    k[lower] = ((frame(foot - knee, lateral) @ frame(r2, X).transposed()).to_quaternion(), knee)
    if isinstance(end, str):
        k[end] = (k[end][0], foot)
    return abs(L - c)


def carry(k, parts, names):
    """Joint places of `names` again from their parents' (after a parent moved)."""
    by = {p.name: p for p in parts}
    for n in names:
        p = by[n]
        k[n] = (k[n][0], k[p.parent][1] + k[p.parent][0] @ (p.joint - by[p.parent].joint))


def step(t, duty, travel, lift):
    """A foot's path over a cycle that covers travel / duty metres: straight back at the ground's speed while it stands
    (the first `duty` of the cycle), then forward through the air. (z, y)."""
    t %= 1
    if t < duty:
        return travel * (0.5 - t / duty), 0.0
    s = (t - duty) / (1 - duty)
    # A cubic that leaves and lands at the ground's speed, so a key before and after contact does not jerk.
    v = -travel / duty * (1 - duty)
    h = s * s * (3 - 2 * s)
    z = -travel / 2 * (1 - h) + travel / 2 * h + v * (s * (1 - s) ** 2 - s * s * (1 - s))
    return z, lift * math.sin(math.pi * min(s * 1.06, 1)) ** 1.2


def signs(parts, keys):
    """Neighbouring keys' quaternions on one side, so a plain mix is the short way round."""
    for p in parts:
        prev = None
        for k in keys:
            q, o = k[p.name]
            if prev is not None and q.dot(prev) < 0:
                q = -q
                k[p.name] = (q, o)
            prev = q
    return keys


def settle(keys, parts):
    """Lifts each key so that nothing is below the ground."""
    for k in keys:
        low = min((k[p.name][1] + k[p.name][0] @ v).y for p in parts for v in p.verts)
        for n in k:
            k[n] = (k[n][0], k[n][1] - V((0, low, 0)))
    return keys


def pendulum(parts, keys, name, seconds, loop, length=.55, damp=3.0, limit=1.1):
    """`name` hangs true from its joint and swings with the joint's own acceleration, as a plumb-line does."""
    n = len(keys)
    span = n if loop else n - 1
    dt = seconds / span / 16
    pos = [k[name][1] for k in keys]
    at = lambda x: pos[int(x) % n].lerp(pos[(int(x) + 1) % n], x % 1) if loop else pos[min(int(x), n - 1)].lerp(pos[min(int(x) + 1, n - 1)], x % 1)
    a, w = V((0, 0, 0)), V((0, 0, 0))
    out = {}
    for c in range(6 if loop else 1):
        for i in range(span * 16 + (0 if loop else 1)):
            x = i / 16
            if i % 16 == 0:
                out[i // 16] = a.copy()
            acc = (at(x + .5) - at(x) * 2 + at(x - .5 if x >= .5 or loop else 0)) / (seconds / span * .5) ** 2
            f = V((-acc.x, 0, -acc.z)) / length - a * (9.8 / length) - w * damp
            w += f * dt
            a += w * dt
            if a.length > limit:
                a *= limit / a.length
                w *= .5
    for i, k in enumerate(keys):
        s = out[i]
        k[name] = (Quaternion(Z, s.x) @ Quaternion(X, -s.z), k[name][1])


def slide(clip, feet):
    """The worst speed error of a standing foot between keys, as metres per cycle of drift (what still slides)."""
    keys, stride, n = clip['keys'], clip['stride'], len(clip['keys'])
    worst = 0
    for name, local, stands in feet:
        pts = []
        for i in range(n * 8):
            x = i / 8
            a, b = keys[int(x) % n][name], keys[(int(x) + 1) % n][name]
            qb = b[0] if a[0].dot(b[0]) > 0 else -b[0]
            q = Quaternion([u + (v - u) * (x % 1) for u, v in zip(a[0], qb)]).normalized()
            pts.append((i / (n * 8), a[1].lerp(b[1], x % 1) + q @ V(local)))
        on = [(t, p) for t, p in pts if stands(t)]
        if on:
            # unrolled: a stand may cross the end of the cycle
            t0 = on[0][0]
            g = [p.z + stride * t for t, p in on] if on[-1][0] - t0 < .9 else [p.z + stride * (t - (t > .5)) for t, p in on]
            worst = max(worst, max(g) - min(g))
    return worst


def bounds(parts, clips, skip=('death',)):
    """The sphere on the figure's axis that holds every key of every clip but the death: (its height, its radius), as ARCHETYPES wants it."""
    pts = [k[p.name][1] + k[p.name][0] @ v for c in clips if c['name'] not in skip for k in c['keys'] for p in parts for v in p.verts]
    pts = [v for v in pts if v.y > -.05]                                # the ground hides what sinks into it
    best = None
    for i in range(30, 130, 5):
        r2 = max(v.x * v.x + (v.y - i / 100) ** 2 + v.z * v.z for v in pts)
        if best is None or r2 < best[1]:
            best = (i / 100, r2)
    return best[0], math.ceil(math.sqrt(best[1]) * 100) / 100


def export(name, parts, clips, info, path):
    """clips: [{name, seconds, loop, stride (0: not a gait), keys: [{part: (quat, place)}]}] -> JSON for bake-monsters.mjs."""
    y, r_ = bounds(parts, clips)
    data = dict(name=name, info=dict(info, boundY=y, boundR=r_, whole=bounds(parts, clips, ()), still=[bounds(parts, [c])[1] for c in clips if c['name'] in ('idle', 'walk', 'run', 'attack', 'hurt')]), parts=[], clips=[])
    r = lambda x, n=5: round(x, n) + 0.0
    for p in parts:
        data['parts'].append(dict(name=p.name, parent=p.parent, joint=[r(x) for x in p.joint], verts=[r(x) for v in p.verts for x in v],
                                  tris=[x for t in p.tris for x in t[:3]], mats=[t[3] for t in p.tris], caps=[t[4] for t in p.tris], mode=[t[5] for t in p.tris],
                                  level0=getattr(p, 'level0', 0), level1=getattr(p, 'level1', 60)))
    for c in clips:
        signs(parts, c['keys'])
        data['clips'].append(dict(name=c['name'], seconds=c['seconds'], loop=c['loop'], stride=c['stride'],
                                  keys=[[[r(x, 6) for x in (k[p.name][0].x, k[p.name][0].y, k[p.name][0].z, k[p.name][0].w, *k[p.name][1])] for p in parts] for k in c['keys']]))
    with open(path, 'w') as f:
        json.dump(data, f)


def save_blend(parts, clips, colours, path):
    """The same as a .blend for people: an object a part, both levels, keyed through the clips at 12 drawings a second."""
    import bpy
    C = Matrix(((1, 0, 0), (0, 0, -1), (0, 1, 0)))  # figure space -> Blender
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.fps = 12
    mats = []
    for mn, col in colours:
        m = bpy.data.materials.new(mn)
        m.diffuse_color = (*col, 1)
        mats.append(m)
    obs = []
    for p in parts:
        for lod in (0, 1):
            me = bpy.data.meshes.new(f'{p.name}_level{lod}')
            ts = [t for t in p.tris if t[5] in (lod, 2)]
            me.from_pydata([C @ v for v in p.verts], [], [t[:3] for t in ts])
            for m in mats:
                me.materials.append(m)
            for f, t in zip(me.polygons, ts):
                f.material_index = t[3]
            o = bpy.data.objects.new(p.name + ('' if not lod else '_level1'), me)
            o.rotation_mode = 'QUATERNION'
            o.hide_viewport = o.hide_render = bool(lod)
            sc.collection.objects.link(o)
            obs.append((p.name, o))
    f = 1
    for c in clips:
        sc.timeline_markers.new(c['name'], frame=f)
        for k in c['keys'] + ([c['keys'][0]] if c['loop'] else []):
            for n, o in obs:
                q, pos = k[n]
                o.location = C @ pos
                o.rotation_quaternion = (C @ q.to_matrix() @ C.transposed()).to_quaternion()
                o.keyframe_insert('location', frame=f)
                o.keyframe_insert('rotation_quaternion', frame=f)
            f += 1
        f += 4
    sc.frame_end = f
    sc.frame_set(1)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=path)
