# Once, from the CC0 downloads: what the beasts' builders need of a source model, as sources/<name>.json.gz. Run again only to take more:
#   blender -b --factory-startup -Y -P extract_beasts.py -- <folder of the downloads> [name]...
#   ice_dragon   dragon_model.blend   Low poly ice dragon     https://opengameart.org/content/low-poly-ice-dragon
#   tiger        tiger.blend          Tiger                   https://opengameart.org/content/tiger
#   cethiel      dragon-2_80.blend    Cethiel's Dragon (3D)   https://opengameart.org/content/cethiels-dragon-3d
#   werewolf     werewolf.blend       Werewolf                https://opengameart.org/content/werewolf-0
#   cover        ManCover.obj         Man Cover               https://opengameart.org/content/man-cover
# All CC0 1.0. A source has no clips: only the skin, cut to one closed piece a bone group, and the rest joints.
import bpy, bmesh, gzip, hashlib, json, os, sys
from mathutils import Vector as V, Matrix

HERE = os.path.dirname(os.path.abspath(__file__))
src = os.path.abspath(sys.argv[sys.argv.index('--') + 1])
only = sys.argv[sys.argv.index('--') + 2:]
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


def cut(vs, ws, fs, groups, thr, scale, floor, few=0):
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
        if few and len(bm.faces) > few:                                  # a dense sculpt: only as fine as we draw
            me = bpy.data.meshes.new('t')
            bm.to_mesh(me)
            o = bpy.data.objects.new('t', me)
            bpy.context.scene.collection.objects.link(o)
            d = o.modifiers.new('d', 'DECIMATE')
            d.ratio = few / len(bm.faces)
            e = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
            bm.free()
            bm = bmesh.new()
            bm.from_mesh(e)
            lay = bm.faces.layers.int['m']
            bmesh.ops.triangulate(bm, faces=bm.faces[:])
            bpy.data.objects.remove(o)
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


def rigged(name, path, obj, groups, thr, height, credit, few=0):
    """A rigged .blend: `height` is how tall the rest pose becomes (metres)."""
    if only and name not in only:
        return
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
    write(name, path, credit, joints, cut(vs, ws, fs, groups, thr, k, lo, few))



def left(d, dot='.L'):
    return {g: [b + dot for b in bs] for g, bs in d.items()}


# Of a pair only the left one: the other side is its mirror image.
S = [f'spine.{i:03}' for i in range(11)]
rigged('ice_dragon', 'low-poly-ice-dragon/dragon_model.blend', 'Dragon',
       dict(hips=S[2:4] + ['pelvis.L', 'pelvis.R'], chest=S[4:7] + ['shoulder.L', 'shoulder.R'], neck=['neck.001', 'neck.002'], head=['head', 'beak.001.T', 'beak.002.T', 'eye.L', 'eye.R'],
            jaw=['beak_001.B', 'beak.002.B'], tail=['spine', S[1]], tail2=S[7:9], tail3=S[9:],
            **left(dict(ul=['thigh'], ll=['shin'], ft=['foot', 'toe', 'toes_parent'] + [f't_{a}.00{i}' for a in ('ring', 'index', 'middle') for i in (1, 2, 3)]))), .2, 1.5, 'Low Poly Ice Dragon, xTerryx, CC0 1.0')
rigged('tiger', 'tiger/x/tiger.blend', 'Tiger',
       dict(hips=['Bone', 'Bone.012', 'Bone.005'], chest=['Bone.001', 'FrontShoulder_L', 'FrontShoulder_R', 'Neck1'], neck=['Neck2', 'Neck3'], head=['Head', 'Jaw1'], jaw=['Jaw2'],
            **left(dict(fu=['FrontLeg1'], fl=['FrontLeg2'], ff=['FrontLeg3', 'FrontToe'], bu=['BackLeg1'], bl=['BackLeg2'], bf=['BackLeg3', 'BackToe']), '_L')), .2, 1.2, 'Tiger, Micket, CC0 1.0')
rigged('cethiel', 'cethiels-dragon-3d/x/dragon-2_80.blend', 'dragon',
       dict(chest=['back1', 'base', 'leg_front_shoulder.L', 'leg_front_shoulder.R'], hips=['back2', 'leg_back_hip.L', 'leg_back_hip.R'], neck1=['neck1'], neck2=['neck2'], neck3=['neck3'], head=['jaw_upper'], jaw=['jaw_lower'],
            tail1=['tail1'], tail2=['tail2'], tail3=['tail3'],
            **left(dict(fu=['leg_front_upper'], fl=['leg_front_lower'], ff=['leg_front_foot'], bu=['leg_back_upper'], bl=['leg_back_lower'], bf=['leg_back_foot'], wg=['wing_lower', 'wing_upper']))), .2, 1.6, "Cethiel's Dragon 3D, Drummyfish after Cethiel, CC0 1.0")
rigged('werewolf', 'werewolf-0/x7/werewolf.blend', 'Werewolf',
       dict(hips=['base', 'pelvis_L', 'pelvis_R', 'root'], torso=['spine', 'collarbone_L', 'collarbone_R'], neck=['neck'], head=['head', 'jaw_upper'], jaw=['jaw_lower'],
            **left(dict(ua=['arm'], la=['forearm'], hd=['hand'], ul=['thigh'], ll=['shin'], ft=['ankle', 'toe']), '_L')), .2, 2.0, 'Werewolf, CC0 1.0')
if not only or 'cover' in only:
    path = src + '/man-cover/x/Man Cover/ManCover.obj'
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.wm.obj_import(filepath=path)
    o = next(x for x in bpy.data.objects if x.type == 'MESH')
    vs, ws, fs = mesh(o, False)
    lo = min(v.y for v in vs)
    c = [(min(v[i] for v in vs) + max(v[i] for v in vs)) / 2 for i in range(3)]
    k = 1.8 / (max(v.y for v in vs) - lo)
    vs = [v - V((c[0], 0, c[2])) for v in vs]
    write('cover', path, 'Man Cover, plaggy, CC0 1.0', {}, dict(cloth=dict(v=[r(x * k) for v in vs for x in (v - V((0, lo, 0)))], f=[i for t, _ in fs for i in t], m=['skin' for _ in fs])))
