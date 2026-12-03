# Once, from the CC0 downloads: what the builders need of a source model, as sources/<name>.json.gz (committed). Run again only
# to take another clip or bone group:  blender -b --factory-startup -Y -P extract.py -- <folder of the downloads> [name]...
#   plumb_knight    Skeleton_Minion.glb, KayKit Character Pack: Skeletons 1.0, Kay Lousberg, CC0 1.0
#                   https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Skeletons-1.0
#   charcoal_hound  Wolf, Ultimate Animated Animals, Quaternius, CC0 1.0   https://poly.pizza/m/P1gU3Qkr9r
#   blot_ogre       Yeti, Ultimate Monsters, Quaternius, CC0 1.0   https://poly.pizza/m/ceRHrn8HHE
#   lock_box        chest.glb (the chest and its lid), KayKit Dungeon Remastered 1.0, Kay Lousberg, CC0 1.0
#                   https://github.com/KayKit-Game-Assets/KayKit-Dungeon-Remastered-1.0
import bpy, bmesh, glob, gzip, hashlib, json, os, sys
from mathutils import Vector as V, Matrix

HERE = os.path.dirname(os.path.abspath(__file__))
src = os.path.abspath(sys.argv[sys.argv.index('--') + 1])
only = sys.argv[sys.argv.index('--') + 2:]
C = Matrix(((1, 0, 0), (0, 0, 1), (0, -1, 0)))  # Blender (z up, faces -y) -> figure space
r = lambda x: round(x, 4) + 0.0
SAMPLES = 33


def extract(name, path, groups, thr, clips, skip=(), credit=''):
    if only and name not in only:
        return
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=path)
    sc = bpy.context.scene
    arm = next(o for o in sc.objects if o.type == 'ARMATURE')
    arm.animation_data_clear()
    for pb in arm.pose.bones:
        pb.matrix_basis = Matrix()
    bpy.context.view_layer.update()
    W = arm.matrix_world.copy()
    meshes = []
    for o in sc.objects:
        if o.type != 'MESH' or o.name.startswith('Icosphere') or any(s in o.name for s in skip):
            continue
        names = [g.name for g in o.vertex_groups]
        o.data.calc_loop_triangles()
        mats = [s.material.name if s.material else '' for s in o.material_slots]
        meshes.append(([C @ (o.matrix_world @ v.co) for v in o.data.vertices],
                       [{names[g.group]: g.weight for g in v.groups if g.weight > 0.01} for v in o.data.vertices],
                       [(tuple(t.vertices), mats[t.material_index] if mats else '') for t in o.data.loop_triangles]))
    joints = {b.name: [r(x) for x in C @ (W @ b.head_local)] for b in arm.data.bones}
    # The skin as one closed piece a group of bones: it keeps the faces its bones pull by more than `thr`, so neighbours overlap at a
    # joint, and its open rims are closed by a cap (material '') that sits inside the neighbour.
    pieces = {}
    for g, bones in groups.items():
        bm = bmesh.new()
        lay = bm.faces.layers.int.new('m')
        names = ['']
        for vs, ws, fs in meshes:
            w = [sum(x.get(b, 0) for b in bones) for x in ws]
            idx = {}
            for tri, mat in fs:
                if sum(w[i] for i in tri) / 3 < thr:
                    continue
                if mat not in names:
                    names.append(mat)
                try:
                    bm.faces.new([idx[i] if i in idx else idx.setdefault(i, bm.verts.new(vs[i])) for i in tri])[lay] = names.index(mat)
                except ValueError:
                    pass
        bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-4)
        before = set(bm.faces)
        bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0)
        new = [f for f in bm.faces if f not in before]
        for f in new:
            f[lay] = 0
            for l in f.loops:  # wound as the skin it closes: along a shared edge the two run opposite ways
                o = l.link_loop_radial_next
                if o is not l and o.face in before:
                    if o.vert is l.vert:
                        f.normal_flip()
                    break
        bmesh.ops.triangulate(bm, faces=new)
        bm.verts.index_update()
        pieces[g] = dict(v=[r(x) for v in bm.verts for x in v.co], f=[v.index for f in bm.faces for v in f.verts], m=[names[f[lay]] for f in bm.faces])
        bm.free()
    out = {}
    ad = arm.animation_data_create()
    R = C @ W.to_quaternion().to_matrix()
    for clip, bones in clips.items():
        act = next(a for a in bpy.data.actions if a.name == clip or a.name.endswith('|' + clip))
        ad.action = act
        ad.action_slot = act.slots[0]
        a, b = act.frame_range
        keys = []
        for i in range(SAMPLES):
            f = a + (b - a) * i / (SAMPLES - 1)
            sc.frame_set(int(f), subframe=f - int(f))
            row = []
            for n in bones:
                pb = arm.pose.bones[n]
                d = pb.matrix.to_quaternion().to_matrix() @ pb.bone.matrix_local.to_quaternion().to_matrix().transposed()
                row.append([r(x) for x in (*(R @ d @ R.transposed()).to_quaternion(), *(C @ (W @ pb.matrix.translation)))])
            keys.append(row)
        out[clip] = dict(seconds=r((b - a) / sc.render.fps), bones=bones, keys=keys)
    write(name, path, credit, joints, pieces, out)


def write(name, path, credit, joints, pieces, clips):
    info = dict(credit=credit, file=os.path.basename(path), sha256=hashlib.sha256(open(path, 'rb').read()).hexdigest())
    data = json.dumps(dict(info=info, joints=joints, pieces=pieces, clips=clips), separators=(',', ':')).encode()
    os.makedirs(HERE + '/sources', exist_ok=True)
    with open(f'{HERE}/sources/{name}.json.gz', 'wb') as f:
        f.write(gzip.compress(data, 9, mtime=0))
    print(name, len(data), os.path.getsize(f'{HERE}/sources/{name}.json.gz'))


def still(name, path, names, credit):
    """A model without bones: a piece an object, its origin the joint; a face is 'metal' where the texture is grey, else 'wood'."""
    if only and name not in only:
        return
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=path)
    joints, pieces = {}, {}
    for g, obj in names.items():
        o = next(x for x in bpy.context.scene.objects if x.name == obj)
        im = next(n.image for n in o.data.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE')
        w, h = im.size
        px = im.pixels[:]
        bm = bmesh.new()
        bm.from_mesh(o.data)
        uv = bm.loops.layers.uv[0]
        lay = bm.faces.layers.int.new('m')
        for f in bm.faces:
            u = sum((l[uv].uv for l in f.loops), V((0, 0))) / len(f.loops)
            c = px[(int(u.y * h) % h * w + int(u.x * w) % w) * 4:][:3]
            f[lay] = int(c[0] < c[2] * 1.25)
        bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-4)
        bmesh.ops.triangulate(bm, faces=bm.faces[:])
        bm.verts.index_update()
        W = o.matrix_world
        joints[g] = [r(x) for x in C @ W.translation]
        pieces[g] = dict(v=[r(x) for v in bm.verts for x in C @ (W @ v.co)], f=[v.index for f in bm.faces for v in f.verts], m=[('wood', 'metal')[f[lay]] for f in bm.faces])
        bm.free()
    write(name, path, credit, joints, pieces, {})


still('lock_box', glob.glob(src + '/kaykit-dungeon/**/gltf/chest.glb', recursive=True)[0], dict(box='chest', lid='chest_lid'),
      'chest, KayKit Dungeon Remastered 1.0, Kay Lousberg, CC0 1.0')
B = ['hips', 'chest', 'head', 'upperarm.l', 'lowerarm.l', 'upperarm.r', 'lowerarm.r', 'upperleg.l', 'lowerleg.l', 'foot.l', 'upperleg.r', 'lowerleg.r', 'foot.r']
extract('plumb_knight', glob.glob(src + '/**/Skeleton_Minion.glb', recursive=True)[0],
        dict(chest=['chest', 'spine'], head=['head'], uaL=['upperarm.l'], uaR=['upperarm.r'], laR=['lowerarm.r', 'wrist.r', 'hand.r'],
             ulL=['upperleg.l'], ulR=['upperleg.r'], ftL=['foot.l', 'toes.l'], ftR=['foot.r', 'toes.r']), .45,
        {c: B for c in ('Idle', 'Walking_A', '1H_Melee_Attack_Slice_Horizontal', '2H_Melee_Attack_Slice', 'Hit_A')}, ('Cloak', 'Eyes'),
        'Skeleton Minion, KayKit Character Pack: Skeletons 1.0, Kay Lousberg, CC0 1.0')
G = dict(hips=['Back', 'Body', 'Torso', 'BackShoulder.L', 'BackShoulder.R'], chest=['Torso2', 'Torso3', 'FrontShoulder.L', 'FrontShoulder.R'],
         neck=['Neck1', 'Neck2'], head=['Neck3', 'Head'] + [f'Ear{i}.{s}' for i in '1234' for s in 'LR'], tail=['Tail1', 'Tail2', 'Tail3'])
B = ['Back', 'Torso2', 'Neck1', 'Neck3', 'Tail1', 'Tail4']
for s in 'LR':
    G.update({'fu' + s: ['FrontUpperLeg.' + s], 'fl' + s: ['FrontLowerLeg.' + s, 'FF.' + s], 'bt' + s: ['BackLeg.' + s], 'bu' + s: ['BackUpperLeg.' + s]})
    B += [f'{b}.{s}' for b in ('FrontUpperLeg', 'FrontLowerLeg', 'BackLeg', 'BackUpperLeg', 'BackLowerLeg')]
G['blL'] = ['BackLowerLeg.L', 'FFB.L']
extract('charcoal_hound', src + '/polypizza/wolf2.glb', G, .16,
        {c: B for c in ('Idle_2_HeadLow', 'Walk', 'Gallop', 'Attack', 'Idle_HitReact_Left', 'Death')},
        credit='Wolf, Ultimate Animated Animals, Quaternius, CC0 1.0')
G, B = dict(hips=['Hips', 'Body', 'Abdomen'], torso=['Torso', 'Shoulder.L', 'Shoulder.R']), ['Hips', 'Torso', 'Head']
for s in 'LR':
    G.update({n + s: [b + '.' + s] for n, b in (('ua', 'UpperArm'), ('la', 'LowerArm'), ('ul', 'UpperLeg'), ('ll', 'LowerLeg'), ('ft', 'Foot'))})
extract('blot_ogre', src + '/polypizza/yeti2.glb', G, .2, {c: B for c in ('Idle', 'Walk', 'HitReact')}, credit='Yeti, Ultimate Monsters, Quaternius, CC0 1.0')
