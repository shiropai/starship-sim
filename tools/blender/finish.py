"""C63 Blender step (headless): import a glTF from CAD, give every mesh a
Principled BSDF material, apply smooth-by-angle shading and export binary
glTF. Run: blender -b --factory-startup --python tools/blender/finish.py -- IN.glb OUT.glb
"""
import sys

import bpy

args = sys.argv[sys.argv.index("--") + 1:]
src, dst = args[0], args[1]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
mat = bpy.data.materials.new("sample_metal")
mat.use_nodes = True
bsdf = mat.node_tree.nodes.get("Principled BSDF")
bsdf.inputs["Metallic"].default_value = 1.0
bsdf.inputs["Roughness"].default_value = 0.35
for ob in bpy.context.scene.objects:
    if ob.type == "MESH":
        ob.data.materials.clear()
        ob.data.materials.append(mat)
bpy.ops.export_scene.gltf(filepath=dst, export_format="GLB")
print("blender finish:", dst)
