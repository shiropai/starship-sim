"""C122: how much of the surroundings every place of a close-up engine model sees
(ambient occlusion), baked with Blender's Cycles on the texture layout of the model.
All four levels use the picture, because they share the layout.
Run: blender -b --factory-startup --python tools/blender/bake_ao.py -- IN.glb OUT.png
Processor only, fixed seed, no denoising: the same input gives the same picture.
"""
import sys
from pathlib import Path

import bpy
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "models"))
import pictures  # noqa: E402

SIZE_PX = 1024      # project choice 【本專案自訂】
SAMPLES = 256       # rays per pixel, project choice 【本專案自訂】
FAR = 100.0         # m, beyond every engine: whatever a ray meets, it counts
MARGIN_PX = 2       # the islands lie at least four pixels apart
FILL_PX = 12        # wider than what a left-out ring covers


def without_covered(grey):
    """Places inside another part see nothing at all. A coarser level may leave that part
    out, and a soft edge would show their black beside it: they take the mean of their
    visible neighbours, one pixel further in every round."""
    for _ in range(FILL_PX):
        seen = np.pad((grey > 0).astype(np.float64), 1)
        value = np.pad(grey.astype(np.float64), 1)
        count, total = (sum(np.roll(x, s, a) for a in (0, 1) for s in (1, -1))[1:-1, 1:-1] for x in (seen, value))
        grey = np.where((grey > 0) | (count == 0), grey, total / np.maximum(count, 1))
    return grey


src, dst = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
scene = bpy.context.scene
meshes = [o for o in scene.objects if o.type == "MESH"]
bpy.ops.object.select_all(action="DESELECT")
for o in meshes:
    o.select_set(True)
bpy.context.view_layer.objects.active = meshes[0]
bpy.ops.object.join()
whole = bpy.context.view_layer.objects.active

image = bpy.data.images.new("ao", SIZE_PX, SIZE_PX, float_buffer=True)
image.colorspace_settings.name = "Non-Color"
material = bpy.data.materials.new("bake")
material.use_nodes = True
node = material.node_tree.nodes.new("ShaderNodeTexImage")
node.image = image
material.node_tree.nodes.active = node
whole.data.materials.clear()
whole.data.materials.append(material)

scene.world = bpy.data.worlds.new("world")
scene.world.light_settings.distance = FAR
scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.seed = 0
scene.cycles.samples = SAMPLES
scene.cycles.use_adaptive_sampling = False
scene.cycles.use_denoising = False
scene.render.bake.margin = MARGIN_PX
scene.render.bake.margin_type = "EXTEND"
bpy.ops.object.bake(type="AO")
values = np.empty(SIZE_PX * SIZE_PX * 4, np.float32)
image.pixels.foreach_get(values)
grey = without_covered(values.reshape(SIZE_PX, SIZE_PX, 4)[::-1, :, 0])       # Blender's rows start at the bottom
pictures.write_png(dst, np.round(np.clip(grey, 0.0, 1.0) * 255).astype(np.uint8))
print("ambient occlusion:", dst, "mean", round(float(grey.mean()), 4))
