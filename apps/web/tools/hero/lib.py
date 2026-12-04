# The hero builders' shared half (Blender's Python, run headless by bake-hero.mjs): lofted shells, merged and smoothed where
# a garment is one cloth, with normals from the fine surface, blended bone weights, stroke coordinates and baked shade.
# Figure space: x across (the game's "R" hand is +x), y up, z forward, metres, the soles at 0.
import bpy, json, math, struct, sys
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

# The bones, in the order of hero/pose.ts.
BONES = ['hips', 'chest', 'head', 'uaL', 'uaR', 'faL', 'faR', 'haL', 'haR', 'thL', 'thR', 'shL', 'shR', 'ftL', 'ftR',
         'cape1', 'cape2', 'tail1', 'tail2', 'pony1', 'pony2', 'shield', 'staff']
B = {n: i for i, n in enumerate(BONES)}
# The materials, in the order of hero/surface.ts.
MATS = ['skin', 'hair', 'main', 'legs', 'boots', 'accent', 'metal', 'wood', 'glow', 'leather', 'cloak', 'gold', 'linen', 'ink']
M = {n: i for i, n in enumerate(MATS)}


def v3(*a):
    return np.array(a, float)


def unit(a):
    a = np.asarray(a, float)
    return a / np.maximum(np.linalg.norm(a, axis=-1, keepdims=True), 1e-9)


def ss(a, b, x):
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def curve(table, n):
    """A table's rows through a Catmull-Rom spline, n rows evenly along the arc length of its first three columns."""
    t = np.asarray(table, float)
    k = len(t)
    if k == 2:
        u = np.linspace(0, 1, n)[:, None]
        return t[0] * (1 - u) + t[1] * u
    p = np.vstack([2 * t[0] - t[1], t, 2 * t[-1] - t[-2]])
    fine = []
    for i in range(k - 1):
        a, b, c, d = p[i:i + 4]
        u = np.linspace(0, 1, 24, endpoint=i == k - 2)[:, None]
        fine.append(0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u ** 2 + (3 * b - a - 3 * c + d) * u ** 3))
    f = np.vstack(fine)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(f[:, :3], axis=0), axis=1) + 1e-6)])
    q = np.linspace(0, s[-1], n)
    return np.stack([np.interp(q, s, f[:, j]) for j in range(f.shape[1])], 1)


class Shell:
    """A closed surface: points, triangles, one material, and what its vertices ask for when it is written."""

    def __init__(self, v, f, mat, **opt):
        self.v, self.f, self.mat = np.asarray(v, float), np.asarray(f, int), mat
        # weights: f(points) -> [(bone, array)]; stroke: f(points, normals) -> (s, t) or an array; line: outline weight (or f).
        self.weights, self.stroke, self.line = opt.get('weights'), opt.get('stroke'), opt.get('line', 1.0)
        self.uv, self.tris, self.low = opt.get('uv'), opt.get('tris'), opt.get('low')
        self.fine = None
        # Its level 1, when thinning it out would not do (a cloth whose two sides must keep the same points).
        self.coarse = opt.get('coarse')
        self.strand = opt.get('strand', mat == 'hair')
        a, b, c = (self.v[self.f[:, i]] - self.v.mean(0) for i in range(3))
        if np.sum(a * np.cross(b, c)) < 0:
            self.f = self.f[:, ::-1]

    def copy(self, **o):
        s = Shell(self.v.copy(), self.f.copy(), self.mat, weights=self.weights, stroke=self.stroke, line=self.line, uv=self.uv, tris=self.tris, low=self.low)
        s.fine, s.strand = self.fine, self.strand
        for k, x in o.items():
            setattr(s, k, x)
        return s

    def mirror(self, swap):
        """The same on the other side (x to -x); `swap` renames the bones."""
        s = self.copy()
        s.v = s.v * v3(-1, 1, 1)
        s.f = s.f[:, ::-1]
        if self.fine is not None:
            s.fine = (self.fine[0] * v3(-1, 1, 1), self.fine[1][:, ::-1])
        w, st, ln = self.weights, self.stroke, self.line
        if w:
            s.weights = lambda p: [(swap(b), a) for b, a in w(p * v3(-1, 1, 1))]
        if callable(st):
            s.stroke = lambda p, n: st(p * v3(-1, 1, 1), n * v3(-1, 1, 1))
        if callable(ln):
            s.line = lambda p: ln(p * v3(-1, 1, 1))
        return s


def grid(rings, caps=(True, True)):
    """Triangles of n rings of m points, closed round, with a fan at each end."""
    n, m = len(rings), len(rings[0])
    v = np.concatenate(rings)
    f = []
    for i in range(n - 1):
        for j in range(m):
            a, b, c, d = i * m + j, i * m + (j + 1) % m, (i + 1) * m + j, (i + 1) * m + (j + 1) % m
            f += [(a, b, d), (a, d, c)]
    for i, flip in ((0, False), (n - 1, True)):
        if not caps[0 if i == 0 else 1]:
            continue
        o = len(v)
        v = np.vstack([v, rings[i].mean(0)])
        for j in range(m):
            a, b = i * m + j, i * m + (j + 1) % m
            f.append((o, a, b) if flip else (o, b, a))
    return v, np.array(f)


def superellipse(a, e):
    c, s = np.cos(a), np.sin(a)
    return np.sign(c) * np.abs(c) ** (2 / e), np.sign(s) * np.abs(s) ** (2 / e)


def stack(table, seg, n, mat, e=2.0, shape=None, caps=(True, True), **o):
    """A garment of level rings: rows x, y, z, width, depth ahead, depth behind. shape(angle, ring 0..1, y) swells a ring (1: none).
    Angle 0 is ahead, a quarter turn the +x side."""
    t = curve(table, n)
    a = np.arange(seg) * 2 * math.pi / seg
    cx, cz = superellipse(math.pi / 2 - a, e)
    rings = []
    for i, r in enumerate(t):
        k = shape(a, i / (n - 1), r[1]) if shape else np.ones(seg)
        z = np.where(cz > 0, cz * r[4], cz * r[5])
        rings.append(np.stack([r[0] + cx * r[3] * k, np.full(seg, r[1]), r[2] + z * k], 1))
    v, f = grid(rings, caps)
    return Shell(v, f, mat, **o)


def tube(table, seg, n, mat, up=(0, 0, 1), dome=(1, 1), wave=None, **o):
    """A limb or a strand: rows x, y, z, half width, half depth, across a path; `up` is where its depth points. dome: how round its ends are."""
    seg, n = max(round(seg * .78), 6) if seg > 6 else seg, max(round(n * .8), 2)
    t = curve(table, n)
    p = t[:, :3]
    d = unit(np.gradient(p, axis=0))
    ups = np.asarray(up(p) if callable(up) else np.tile(up, (n, 1)), float)
    side = unit(np.cross(ups, d))
    top = np.cross(d, side)
    a = np.arange(seg) * 2 * math.pi / seg
    rings, us, vs = [], [], []
    arc = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])

    def put(c, i, k, at):
        g = wave(a, i / (n - 1)) if wave else np.ones(seg)
        rings.append(c + np.outer(np.cos(a) * g * k * t[i, 3], side[i]) + np.outer(np.sin(a) * g * k * t[i, 4], top[i]))
        us.append((a / (2 * math.pi) - 0.25 + 0.5) % 1.0 * 2 * math.pi * (t[:, 3].max() + t[:, 4].max()) / 2)
        vs.append(np.full(seg, at))
    if dome[0]:
        for q in (0.35, 0.75):
            r = min(t[0, 3], t[0, 4]) * dome[0]
            put(p[0] - d[0] * r * (1 - q * q) ** 0.5, 0, q, 0)
    for i in range(n):
        put(p[i], i, 1, arc[i])
    if dome[1]:
        for q in (0.75, 0.35):
            r = min(t[-1, 3], t[-1, 4]) * dome[1]
            put(p[-1] + d[-1] * r * (1 - q * q) ** 0.5, n - 1, q, arc[-1])
    v, f = grid(rings)
    uv = np.stack([np.concatenate(us + [[0, 0]]), np.concatenate(vs + [[0, arc[-1]]])], 1)
    return Shell(v, f, mat, uv=uv, **o)


def ball(c, r, mat, seg=12, rings=8, warp=None, **o):
    r = np.broadcast_to(r, 3)
    rows = []
    a = np.arange(seg) * 2 * math.pi / seg
    for i in range(1, rings):
        t = math.pi * i / rings
        d = np.stack([np.sin(t) * np.sin(a), np.full(seg, math.cos(t)), np.sin(t) * np.cos(a)], 1)
        rows.append(d)
    v, f = grid(rows)
    v[-2], v[-1] = (0, 1, 0), (0, -1, 0)
    v = warp(v) if warp else v * r
    return Shell(v + np.asarray(c, float), f, mat, **o)


# ---- Blender's modifiers on a shell ----

def _object(v, f):
    me = bpy.data.meshes.new('m')
    me.from_pydata([tuple(x) for x in v], [], [tuple(int(i) for i in t) for t in f])
    me.update()
    ob = bpy.data.objects.new('m', me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def _result(ob):
    dg = bpy.context.evaluated_depsgraph_get()
    e = ob.evaluated_get(dg)
    me = e.to_mesh()
    me.calc_loop_triangles()
    v = np.array([x.co[:] for x in me.vertices])
    f = np.array([t.vertices[:] for t in me.loop_triangles])
    e.to_mesh_clear()
    me = ob.data
    bpy.data.objects.remove(ob)
    bpy.data.meshes.remove(me)
    return v, f


def merge(shells, voxel, smooth=6, factor=0.5, **o):
    """Overlapping shells as one skin: remeshed, then relaxed so that the joins are round."""
    v, f, at = [], [], 0
    for s in shells:
        v.append(s.v)
        f.append(s.f + at)
        at += len(s.v)
    ob = _object(np.vstack(v), np.vstack(f))
    m = ob.modifiers.new('r', 'REMESH')
    m.mode, m.voxel_size, m.adaptivity = 'VOXEL', voxel, 0
    if smooth:
        m = ob.modifiers.new('s', 'CORRECTIVE_SMOOTH' if False else 'SMOOTH')
        m.factor, m.iterations = factor, smooth
    v, f = _result(ob)
    s = Shell(v, f, shells[0].mat, **{**dict(weights=shells[0].weights, stroke=shells[0].stroke, line=shells[0].line), **o})
    s.fine = (s.v, s.f)
    return s


def reduce(s, tris):
    if len(s.f) <= tris:
        return s.v, s.f
    ob = _object(s.v, s.f)
    m = ob.modifiers.new('d', 'DECIMATE')
    m.ratio = tris / len(s.f)
    return _result(ob)


def normals(v, f):
    n = np.zeros_like(v)
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    fn = np.cross(b - a, c - a)
    for i, (p, q, r) in enumerate(((a, b, c), (b, c, a), (c, a, b))):
        ang = np.arccos(np.clip(np.sum(unit(q - p) * unit(r - p), 1), -1, 1))
        np.add.at(n, f[:, i], unit(fn) * ang[:, None])
    return unit(n)


def bvh(v, f):
    return BVHTree.FromPolygons([tuple(x) for x in v], [tuple(int(i) for i in t) for t in f])


def fine_normals(s, v, f):
    """The normals of the shell's fine surface at the reduced one's points."""
    if s.fine is None or len(s.fine[0]) == len(v):
        return normals(v, f)
    fv, ff = s.fine
    fn = normals(fv, ff)
    tree = bvh(fv, ff)
    out = normals(v, f)
    for i, p in enumerate(v):
        loc, _, t, _ = tree.find_nearest(Vector(p))
        if loc is None:
            continue
        a, b, c = (fv[j] for j in ff[t])
        w = barycentric(np.array(loc), a, b, c)
        n = unit(fn[ff[t][0]] * w[0] + fn[ff[t][1]] * w[1] + fn[ff[t][2]] * w[2])
        if np.dot(n, out[i]) > 0.2:
            out[i] = n
    return out


def barycentric(p, a, b, c):
    u, v, w = b - a, c - a, p - a
    d00, d01, d11, d20, d21 = u @ u, u @ v, v @ v, w @ u, w @ v
    k = max(d00 * d11 - d01 * d01, 1e-12)
    y, z = (d11 * d20 - d01 * d21) / k, (d00 * d21 - d01 * d20) / k
    return np.clip([1 - y - z, y, z], 0, 1)


# ---- weights ----

def rigid(bone):
    return lambda p: [(bone, np.ones(len(p)))]


def pick(p, pairs):
    """The three heaviest of a list of (bone, weights), normalized, as (bone index, weight) arrays."""
    w = np.zeros((len(p), len(BONES)))
    for b, a in pairs:
        w[:, B[b]] += a
    idx = np.argsort(-w, 1)[:, :3]
    top = np.take_along_axis(w, idx, 1)
    top = np.where(top < 0.015, 0, top)
    top /= np.maximum(top.sum(1, keepdims=True), 1e-9)
    return idx, top


# ---- writing ----

def shade_of(v, n, tree, reach=0.22, rays=40):
    """How much of the sky over each point other parts cover, 0 to 1 (1: open)."""
    rng = np.random.default_rng(7)
    g = (math.sqrt(5) - 1) / 2
    k = np.arange(rays)
    z = np.sqrt((k + 0.5) / rays)
    a = 2 * math.pi * ((k * g) % 1)
    d = np.stack([np.sqrt(1 - z * z) * np.cos(a), np.sqrt(1 - z * z) * np.sin(a), z], 1)
    out = np.ones(len(v))
    for i, (p, m) in enumerate(zip(v, n)):
        t = unit(np.cross(m, (0.3, 0.9, 0.2) if abs(m[1]) < 0.9 else (1, 0, 0)))
        b = np.cross(m, t)
        o = Vector(p + m * 0.006)
        hit = 0.0
        for q in d:
            r = tree.ray_cast(o, Vector(q[0] * t + q[1] * b + q[2] * m), reach)
            if r[0] is not None:
                hit += 1 - r[3] / reach
        out[i] = 1 - hit / rays
    return out


class Model:
    """The parts of one style, each a list of shells, written as one file (hero/model.ts reads it)."""

    def __init__(self, joints, info, scale=1.0):
        self.info, self.parts, self.scale = {k: [x * scale for x in v] for k, v in info.items()}, {}, scale
        self.joints = {k: np.asarray(p) * scale for k, p in joints.items()}

    def add(self, name, *shells, shadow=()):
        """`shadow`: the other parts that shade it."""
        self.parts[name] = (list(shells), shadow)

    def write(self, path):
        done = {}
        trees = {}
        rows, blobs = [], []
        for name, (shells, shadow) in self.parts.items():
            done[name] = [(s, *reduce(s, s.tris or 10 ** 9)) for s in shells]
        for lod in (0, 1):
            for name, (shells, shadow) in self.parts.items():
                key = (name, *shadow)
                if key not in trees:
                    vs, fs, at = [], [], 0
                    for k in key:
                        for _, v, f in done[k]:
                            vs.append(v), fs.append(f + at)
                            at += len(v)
                    trees[key] = bvh(np.vstack(vs), np.vstack(fs))
                V, I, at = [], [], 0
                for s, v0, f0 in done[name]:
                    if lod and s.coarse:
                        s = s.coarse
                        v, f, n, uv = s.v, s.f, normals(s.v, s.f), None
                    elif lod:
                        want = s.low if s.low is not None else max(int(len(f0) * 0.24), 12)
                        if want == 0:
                            continue
                        low = s.copy()
                        low.v, low.f = v0, f0
                        v, f = reduce(low, want)
                        low.fine = s.fine or (v0, f0)
                        low.uv = None
                        n = fine_normals(low, v, f)
                        uv = s.uv
                        if uv is not None and len(uv) == len(v0):
                            tree = bvh(v0, f0)
                            near = [f0[tree.find_nearest(Vector(p))[2]] for p in v]
                            uv = np.array([uv[t[np.argmin([np.linalg.norm(v0[j] - p) for j in t])]] for t, p in zip(near, v)])
                    else:
                        v, f, n, uv = v0, f0, fine_normals(s, v0, f0), s.uv
                        if uv is not None and len(uv) != len(v0):
                            uv = None
                    out = normals(v, f)
                    # Strokes of its own (hair along the strand, a blade along its edge); the rest are sliced by the shader.
                    own = s.stroke is not None or (uv is not None and s.strand)
                    st = np.stack(s.stroke(v, n), 1) if s.stroke is not None else uv if own else np.zeros((len(v), 2))
                    idx, w = pick(v, s.weights(v))
                    line = np.broadcast_to(s.line(v) if callable(s.line) else s.line, len(v))
                    ao = shade_of(v, n, trees[key])
                    a = np.zeros((len(v), 28), np.uint8)
                    put = lambda x, o, t: a.__setitem__((slice(None), slice(o, o + np.dtype(t).itemsize * x.shape[1])), np.ascontiguousarray(x.astype(t)).view(np.uint8).reshape(len(v), -1))
                    put(np.round(np.hstack([v * self.scale, line[:, None]]) / 2 * 32767).clip(-32767, 32767), 0, '<i2')
                    put(np.round(np.hstack([n, np.full((len(v), 1), float(own))]) * 127), 8, 'i1')
                    put(np.round(np.hstack([out, np.zeros((len(v), 1))]) * 127), 12, 'i1')
                    put(np.hstack([idx, np.full((len(v), 1), M[s.mat])]), 16, 'u1')
                    wb = np.round(w * 255)
                    wb[:, 0] += 255 - wb.sum(1)
                    put(np.hstack([wb, np.round(ao * 255)[:, None]]), 20, 'u1')
                    put(np.round(st * self.scale / 4 * 32767).clip(-32767, 32767), 24, '<i2')
                    V.append(a)
                    I.append(f + at)
                    at += len(v)
                v, f = np.vstack(V), np.vstack(I)
                rows.append(dict(name=name, lod=lod, vertices=len(v), indices=f.size))
                blobs.append((v, f.reshape(-1)))
                assert len(v) < 65536
        head = json.dumps(dict(bones=BONES, joints={k: [round(float(x), 5) for x in p] for k, p in self.joints.items()}, info=self.info, parts=rows), separators=(',', ':')).encode()
        head += b' ' * (-len(head) % 4)
        with open(path, 'wb') as out:
            out.write(struct.pack('<II', 0x32485742, len(head)) + head)
            out.write(packed(blobs))
        for lod in (0, 1):
            print('PARTS', lod, ' '.join(f"{r['name']}:{r['indices'] // 3}" for r in rows if r['lod'] == lod))


def packed(parts):
    """Every part's vertices and indices as hero/model.ts unpacks them: the form that brotli makes a third smaller."""
    V, I = [], []
    for v, f in parts:
        # The vertices in the order the triangles use them.
        _, first = np.unique(f, return_index=True)
        order = f[np.sort(first)]
        at = np.zeros(len(v), int)
        at[order] = np.arange(len(order))
        V.append(v[order])
        i = at[f]
        top = np.concatenate([[0], np.maximum.accumulate(i)[:-1] + 1])
        I.append((top - i).astype('<u2'))
    v = np.vstack(V)
    out = []
    c = 0
    while c < 28:
        if c in (0, 2, 4, 6, 24, 26):
            x = np.ascontiguousarray(v[:, c:c + 2]).view('<i2')[:, 0].astype(np.int32)
            d = np.diff(x, prepend=0).astype(np.int16).astype(np.int32)
            z = ((d << 1) ^ (d >> 31)) & 0xffff
            out += [(z & 255).astype('u1'), (z >> 8).astype('u1')]
            c += 2
        else:
            out.append((np.diff(v[:, c].astype(np.int32), prepend=0) & 255).astype('u1'))
            c += 1
    i = np.concatenate(I)
    out += [(i & 255).astype('u1'), (i >> 8).astype('u1')]
    return b''.join(x.tobytes() for x in out)


def plane(n, t, o=(0, 0, 0)):
    """Strokes as slices of the form by slanted planes: they bend round it."""
    n, t = unit(n), unit(t)
    return lambda p, _: ((p - np.asarray(o)) @ n, (p - np.asarray(o)) @ t)
