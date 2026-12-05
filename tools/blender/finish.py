"""C63 (M0) Blender step, headless: import the CAD glTF (metres, Y-up), keep
the named node hierarchy and pivots, and for every mesh object
  * weld coincident vertices (merge by distance 1e-6 m: CAD exports every
    B-rep face separately),
  * give it the shared Principled BSDF material (one primitive per material,
    so one draw call per object instead of one per CAD face),
  * smooth shading by angle (30 deg),
  * a UV layout inside [0, 1] (Smart UV Project, island margin 0.002),
then export binary glTF with tangents, transforms kept on the nodes.
Run: blender -b --factory-startup --python tools/blender/finish.py -- IN.glb OUT.glb
"""
import math
import sys

import bmesh
import bpy

args = sys.argv[sys.argv.index("--") + 1:]
src, dst = args[0], args[1]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
mat = bpy.data.materials.new("metal")
bsdf = mat.node_tree.nodes.get("Principled BSDF")
bsdf.inputs["Metallic"].default_value = 1.0
bsdf.inputs["Roughness"].default_value = 0.35
for ob in list(bpy.context.scene.objects):
    if ob.type != "MESH":
        continue
    me = ob.data
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bm.to_mesh(me)
    bm.free()
    me.materials.clear()
    me.materials.append(mat)
    for p in me.polygons:
        p.material_index = 0
    bpy.ops.object.select_all(action="DESELECT")
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.shade_smooth_by_angle(angle=math.radians(30.0))
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(island_margin=0.002)
    bpy.ops.object.mode_set(mode="OBJECT")
bpy.ops.export_scene.gltf(filepath=dst, export_format="GLB", export_tangents=True, export_yup=True)
print("blender finish:", dst)
