# Once, from the CC0 download: what the Warden's builder needs of its source model, as sources/cethiel.json.gz.
#   blender -b --factory-startup -Y -P extract_warden.py -- <folder of the download>
#   dragon-2_80.blend   Cethiel's Dragon (3D), Drummyfish after Cethiel, CC0 1.0   https://opengameart.org/content/cethiels-dragon-3d
# No clips are taken: only the skin, cut to one closed piece a bone group, and the rest joints.
import bpy, bmesh, gzip, hashlib, json, os, sys
from mathutils import Vector as V, Matrix

HERE = os.path.dirname(os.path.abspath(__file__))
src = os.path.abspath(sys.argv[sys.argv.index('--') + 1])
C = Matrix(((1, 0, 0), (0, 0, 1), (0, -1, 0)))  # Blender (z up, faces -y) -> figure space
r = lambda x: round(x, 4) + 0.0


def mesh(o, mods=True):
    """The object's skin at rest in figure space: verts, {group: weight} a vertex, triangles with a material's name."""
    for m in o.modifiers:
        m.show_viewport = mods and m.type == 'MIRROR'
    bpy.context.view_layer.update()
    e = o.evaluated_get(bpy.context.evaluated_depsgraph_get())
    me = e.to_mesh()
    me.calc_loop_triangles()
    names = [g.name for g in o.vertex_groups]
    mats = [s.material.name if s.material else '' for s in o.material_slots] or ['']
    return ([C @ (o.matrix_world @ v.co) for v in me.vertices], [{names[g.group]: g.weight for g in v.groups if g.weight > .01} for v in me.vertices],
            [(tuple(t.vertices), mats[min(t.material_index, len(mats) - 1)] or 'skin') for t in me.loop_triangles])


def cut(vs, ws, fs, groups, thr, scale, floor):
    """One closed piece a bone group: the faces it pulls by more than `thr`, so neighbours overlap at a joint; open rims get a cap (material '')."""
    pieces = {}
    for g, bones in groups.items():
        w = [sum(x.get(b, 0) for b in bones) for x in ws]
        bm = bmesh.new()
        lay = bm.faces.layers.int.new('m')
        names, idx = [''], {}
        for tri, mat in fs:
            if sum(w[i] for i in tri) / 3 < thr:
                continue
            if mat not in names:
                names.append(mat)
            try:
                bm.faces.new([idx[i] if i in idx else idx.setdefault(i, bm.verts.new(vs[i])) for i in tri])[lay] = names.index(mat)
            except ValueError:
                pass
        bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-4 / scale)
        old = set(bm.faces)
        bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0)
        new = [f for f in bm.faces if f not in old]
        for f in new:
            f[lay] = 0
            for l in f.loops:
                o = l.link_loop_radial_next
                if o is not l and o.face in old:
                    if o.vert is l.vert:
                        f.normal_flip()
                    break
        bmesh.ops.triangulate(bm, faces=new)
        bm.verts.index_update()
        pieces[g] = dict(v=[r(x * scale) for v in bm.verts for x in (v.co - V((0, floor, 0)))], f=[v.index for f in bm.faces for v in f.verts], m=[names[f[lay]] for f in bm.faces])
        print(' ', g, len(bm.verts), len(bm.faces), 'open', sum(e.is_boundary for e in bm.edges))
        bm.free()
    return pieces


def write(name, path, credit, joints, pieces):
    info = dict(credit=credit, file=os.path.basename(path), sha256=hashlib.sha256(open(path, 'rb').read()).hexdigest())
    data = json.dumps(dict(info=info, joints=joints, pieces=pieces, clips={}), separators=(',', ':')).encode()
    with open(f'{HERE}/sources/{name}.json.gz', 'wb') as f:
        f.write(gzip.compress(data, 9, mtime=0))
    print(name, os.path.getsize(f'{HERE}/sources/{name}.json.gz'), 'joints', json.dumps(joints))


def rigged(name, path, obj, groups, thr, height, credit):
    """A rigged .blend: `height` is how tall the rest pose becomes (metres)."""
    path = f'{src}/{path}'
    bpy.ops.wm.open_mainfile(filepath=path, use_scripts=False)
    o = bpy.data.objects[obj]
    arm = next(x for x in bpy.data.objects if x.type == 'ARMATURE')
    arm.data.pose_position = 'REST'
    vs, ws, fs = mesh(o)
    lo, hi = min(v.y for v in vs), max(v.y for v in vs)
    k = height / (hi - lo)
    joints = {}
    for b in arm.data.bones:
        for n, p in ((b.name, b.head_local), (b.name + '>', b.tail_local)):
            joints[n] = [r(x * k) for x in C @ (arm.matrix_world @ p) - V((0, lo, 0))]
    print(name, 'box', [[r(f(v[i] for v in vs) * k) for i in range(3)] for f in (min, max)])
    write(name, path, credit, joints, cut(vs, ws, fs, groups, thr, k, lo))


def left(d, dot='.L'):
    return {g: [b + dot for b in bs] for g, bs in d.items()}


# Of a pair only the left one: the other side is its mirror image.
rigged('cethiel', 'dragon-2_80.blend', 'dragon',
       dict(chest=['back1', 'base', 'leg_front_shoulder.L', 'leg_front_shoulder.R'], hips=['back2', 'leg_back_hip.L', 'leg_back_hip.R'], neck1=['neck1'], neck2=['neck2'], neck3=['neck3'], head=['jaw_upper'], jaw=['jaw_lower'],
            tail1=['tail1'], tail2=['tail2'], tail3=['tail3'],
            **left(dict(fu=['leg_front_upper'], fl=['leg_front_lower'], ff=['leg_front_foot'], bu=['leg_back_upper'], bl=['leg_back_lower'], bf=['leg_back_foot'], wg=['wing_lower', 'wing_upper']))), .2, 1.6, "Cethiel's Dragon 3D, Drummyfish after Cethiel, CC0 1.0")
