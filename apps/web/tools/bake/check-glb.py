# A look at a baked model in Blender, headless (issue 338, optional, no build needs it):
#   blender -b --factory-startup --python apps/web/tools/bake/check-glb.py -- .local/bake/models/humanoid-sword.plain.glb
# Imports the .glb and prints one line per part: triangles, world bounds and the mesh's attributes. Prints a line
# starting "glb error" and exits 1 if the import fails. `pnpm bake:models --blender=<path>` runs it on its output.
import sys

import bpy

path = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else None
if not path:
    print("glb error: give the file after --")
    sys.exit(1)
bpy.ops.wm.read_factory_settings(use_empty=True)
try:
    bpy.ops.import_scene.gltf(filepath=path)
except Exception as e:  # noqa: BLE001 - report any import failure as one line
    print(f"glb error: {e}")
    sys.exit(1)

total = 0
lo_all = [float("inf")] * 3
hi_all = [float("-inf")] * 3
for ob in sorted((o for o in bpy.context.scene.objects if o.type == "MESH"), key=lambda o: o.name):
    mesh = ob.data
    mesh.calc_loop_triangles()
    tris = len(mesh.loop_triangles)
    world = [ob.matrix_world @ v.co for v in mesh.vertices]
    lo = [min(p[a] for p in world) for a in range(3)]
    hi = [max(p[a] for p in world) for a in range(3)]
    for a in range(3):
        lo_all[a] = min(lo_all[a], lo[a])
        hi_all[a] = max(hi_all[a], hi[a])
    if not ob.name.endswith("_lod1"):
        total += tris
    attrs = sorted(a.name for a in mesh.attributes if not a.name.startswith("."))
    fmt = lambda v: "(" + ", ".join(f"{x:.3f}" for x in v) + ")"  # noqa: E731
    print(f"glb part {ob.name}: {tris} tris, {len(mesh.vertices)} vertices, bounds {fmt(lo)} to {fmt(hi)}, attributes {attrs}")
print(f"glb total: level 0 {total} tris, figure bounds {fmt(lo_all)} to {fmt(hi_all)}")
