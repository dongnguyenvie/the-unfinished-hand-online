# Once, from the CC0 download: the Golem Knight's pieces as sources/overdrawn_colossus.json.gz (no bones or clips of it are used).
#   blender -b --factory-startup -Y -P extract_golem.py -- <golem.gltf>
#   golem.gltf   Golem Knight, Q2DENJINDREW, CC0 1.0   https://opengameart.org/content/golem-knight
import bpy, bmesh, gzip, hashlib, json, os, sys
from mathutils import Matrix

HERE = os.path.dirname(os.path.abspath(__file__))
path = sys.argv[sys.argv.index('--') + 1]
C = Matrix(((1, 0, 0), (0, 0, 1), (0, -1, 0)))  # Blender (z up, faces -y) -> figure space
r = lambda x: round(x, 4) + 0.0
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=path)
for o in bpy.context.scene.objects:
    if o.type == 'ARMATURE':
        o.animation_data_clear()
        for pb in o.pose.bones:
            pb.matrix_basis = Matrix()
bpy.context.view_layer.update()
pieces = {}
# One of each pair: the other side is its mirror image.
for name in ('body', 'groin', 'head', 'head.001', 'shoulder.001', 'arm.001', 'hand.001', 'leg', 'ankle.001', 'foot.001'):
    o = bpy.data.objects[name]
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=2e-3)
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bm.verts.index_update()
    pieces[name.split('.')[0] if name != 'head.001' else 'face'] = dict(v=[r(x) for v in bm.verts for x in C @ (o.matrix_world @ v.co)], f=[v.index for f in bm.faces for v in f.verts], m=['' for f in bm.faces])
    print(name, len(bm.verts), len(bm.faces), 'open edges', sum(e.is_boundary for e in bm.edges))
    bm.free()
info = dict(credit='Golem Knight, Q2DENJINDREW, CC0 1.0', file=os.path.basename(path), sha256=hashlib.sha256(open(path, 'rb').read()).hexdigest())
with open(f'{HERE}/sources/overdrawn_colossus.json.gz', 'wb') as f:
    f.write(gzip.compress(json.dumps(dict(info=info, joints={}, pieces=pieces, clips={}), separators=(',', ':')).encode(), 9, mtime=0))
