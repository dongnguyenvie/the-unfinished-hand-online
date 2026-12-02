# A contact sheet of baked models next to the raymarched pictures, in Blender, headless (issue 338, optional, no build
# needs it). The PR of the P3 bake used it:
#   blender -b --factory-startup --python apps/web/tools/bake/preview-glb.py -- <out.png> <yaw-deg> <pitch-deg> \
#     <name>=<model.plain.glb>[=<raymarched.png>] ...
# Each model is imported at rest, coloured by its `_MATERIAL` id (0, 1, 2 the three pencils, 3 ink, 4 glow), lit by
# Blender's Workbench studio light, drawn from the given yaw (0: from in front of the figure, +z) and pitch, and put in
# a column: the raymarched picture (cropped by `compare:mesh`) above when given, the mesh below. Not the game's shading: the pencil look
# is the drawing phase's, this shows the shapes.
import sys

import bpy
import numpy as np

argv = sys.argv[sys.argv.index("--") + 1 :]
out, yaw, pitch = argv[0], float(argv[1]) * 3.14159265 / 180, float(argv[2]) * 3.14159265 / 180
items = [a.split("=") for a in argv[3:]]
TILE = 192
PALETTE = {0: (0.82, 0.27, 0.2), 1: (0.3, 0.45, 0.78), 2: (0.88, 0.76, 0.5), 3: (0.06, 0.06, 0.06), 4: (0.98, 0.9, 0.35)}


def render(path: str, png: str) -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=path)
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH" and not o.name.endswith("_lod1")]
    for o in bpy.context.scene.objects:
        if o.type == "MESH" and o.name.endswith("_lod1"):
            o.hide_render = True
    lo = np.array([1e9] * 3)
    hi = np.array([-1e9] * 3)
    for ob in meshes:
        mesh = ob.data
        attr = mesh.attributes.get("_MATERIAL")
        col = mesh.color_attributes.new("c", "FLOAT_COLOR", "POINT")
        for i, v in enumerate(mesh.vertices):
            m = int(round(attr.data[i].value)) if attr else 0
            col.data[i].color = (*PALETTE.get(m, PALETTE[0]), 1.0)
        for v in mesh.vertices:
            w = np.array(ob.matrix_world @ v.co)
            lo = np.minimum(lo, w)
            hi = np.maximum(hi, w)
    centre = (lo + hi) / 2
    size = float(np.max(hi - lo))
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "VERTEX"
    scene.display.shading.show_cavity = False
    scene.view_settings.view_transform = "Standard"
    scene.display.shading.background_type = "VIEWPORT"
    scene.display.shading.background_color = (0.93, 0.9, 0.83)
    scene.render.resolution_x = scene.render.resolution_y = TILE
    scene.render.film_transparent = False
    scene.world = bpy.data.worlds.new("w")
    scene.world.color = (0.93, 0.9, 0.83)
    scene.display.render_aa = "8"
    # glTF is Y up with the figure's front at +z; Blender is Z up: (x, y, z) -> (x, -z, y).
    d = size * 2.6
    cam_gltf = np.array([np.sin(yaw) * np.cos(pitch), np.sin(pitch), np.cos(yaw) * np.cos(pitch)]) * d
    cam = bpy.data.cameras.new("cam")
    cam.type = "ORTHO"
    cam.ortho_scale = size * 1.25
    ob = bpy.data.objects.new("cam", cam)
    scene.collection.objects.link(ob)
    ob.location = (centre[0] + cam_gltf[0], centre[1] - cam_gltf[2], centre[2] + cam_gltf[1])
    direction = np.array(centre) - np.array(ob.location)
    from mathutils import Vector

    ob.rotation_euler = Vector(tuple(direction)).to_track_quat("-Z", "Y").to_euler()
    scene.camera = ob
    scene.render.filepath = png
    bpy.ops.render.render(write_still=True)


def load(png: str) -> np.ndarray:
    img = bpy.data.images.load(png)
    w, h = img.size
    px = np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)
    bpy.data.images.remove(img)
    return px


def fit(px: np.ndarray) -> np.ndarray:
    """The picture centred on a TILE square, scaled down by whole steps if it is larger (nearest neighbour)."""
    h, w = px.shape[:2]
    if max(h, w) > TILE:
        k = int(np.ceil(max(h, w) / TILE))
        px = px[::k, ::k]
    else:
        k = max(1, TILE // max(h, w))
        px = np.repeat(np.repeat(px, k, axis=0), k, axis=1)
    h, w = px.shape[:2]
    tile = np.ones((TILE, TILE, 4), dtype=np.float32)
    tile[..., :3] = (0.93, 0.9, 0.83)
    y0, x0 = (TILE - h) // 2, (TILE - w) // 2
    tile[y0 : y0 + h, x0 : x0 + w] = px
    return tile


tiles = []
for item in items:
    name, glb = item[0], item[1]
    png = f"/tmp/preview-{name}.png"
    render(glb, png)
    mesh = load(png)
    old = fit(load(item[2])) if len(item) > 2 else None
    tiles.append(np.concatenate([mesh, old], axis=0) if old is not None else mesh)
    print(f"preview {name}")
sheet = np.concatenate(tiles, axis=1)
img = bpy.data.images.new("sheet", sheet.shape[1], sheet.shape[0])
img.pixels = sheet.reshape(-1).tolist()
img.filepath_raw = out
img.file_format = "PNG"
img.save()
print(f"sheet {out}")
