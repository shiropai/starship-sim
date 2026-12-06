"""C63 end-to-end self-test, Blender part (ruling 23): render a GLB from a
known camera with the Workbench engine (flat colours, no lighting), so that
the image is exact geometry:
  * mask.png     - the model white on black (silhouette);
  * markers.png  - the model black, small red marker spheres at feature
                   points (occluded markers are hidden by the model).
The feature points are built from the imported model's world bounding box
(Blender world frame, Z up): the 4 corners of the top and bottom of the
body at 45 deg azimuths on its radius, and points at mid height; they are
written with the camera to scene.json.

Run: blender -b --factory-startup --python tools/blender/render_views.py -- IN.glb OUT_DIR CAMERA.json [markers]
CAMERA.json: {"position": [x,y,z], "R_world_cam": 3x3 (columns: camera x right,
y down, z forward in world), "f_px": f, "size": [w,h]}
With "markers" the marker render is made and scene.json lists the points;
without it only mask.png is rendered (used for the solved camera).
"""
import json
import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

args = sys.argv[sys.argv.index("--") + 1:]
src, out, cam_file = args[0], Path(args[1]), args[2]
with_markers = len(args) > 3 and args[3] == "markers"
out.mkdir(parents=True, exist_ok=True)
cam = json.load(open(cam_file))

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
lo = Vector((1e18, 1e18, 1e18))
hi = Vector((-1e18, -1e18, -1e18))
for o in meshes:
    for c in o.bound_box:
        w = o.matrix_world @ Vector(c)
        lo = Vector(map(min, lo, w))
        hi = Vector(map(max, hi, w))

scene = bpy.context.scene
scene.render.engine = "BLENDER_WORKBENCH"
scene.display.shading.light = "FLAT"
scene.display.shading.color_type = "OBJECT"
scene.display.shading.show_object_outline = False
scene.render.film_transparent = False
scene.world = bpy.data.worlds.new("w")
scene.world.color = (0, 0, 0)
scene.display_settings.display_device = "sRGB"
scene.view_settings.view_transform = "Standard"
scene.render.resolution_x, scene.render.resolution_y = cam["size"]
scene.render.resolution_percentage = 100
scene.render.filter_size = 0.0  # no pixel filter: exact edges

c = bpy.data.cameras.new("cam")
c.sensor_fit = "HORIZONTAL"
c.sensor_width = 36.0
c.lens = cam["f_px"] * 36.0 / cam["size"][0]
co = bpy.data.objects.new("cam", c)
scene.collection.objects.link(co)
# "R_world_cam": rotation from the computer-vision camera frame (x right,
# y down, z forward) to the world; Blender's camera looks along -Z with +Y up.
from mathutils import Matrix
R = Matrix(cam["R_world_cam"]) @ Matrix(((1, 0, 0), (0, -1, 0), (0, 0, -1)))
co.matrix_world = Matrix.Translation(Vector(cam["position"])) @ R.to_4x4()
scene.camera = co

points = []
if with_markers:
    cx, cy = (lo.x + hi.x) / 2, (lo.y + hi.y) / 2
    r = min(hi.x - lo.x, hi.y - lo.y) / 2
    for z in (lo.z, (lo.z + hi.z) / 2, hi.z):
        for az in (45, 135, 225, 315):
            a = math.radians(az)
            points.append([cx + r * math.cos(a), cy + r * math.sin(a), z])
    rad = 0.004 * (hi - lo).length
    for p in points:
        bpy.ops.mesh.primitive_uv_sphere_add(radius=rad, location=p, segments=16, ring_count=8)
        bpy.context.active_object.color = (1, 0, 0, 1)
        bpy.context.active_object.name = "marker"

def render(path, model_rgba, markers_visible):
    for o in meshes:
        o.color = model_rgba
    for o in scene.objects:
        if o.name.startswith("marker"):
            o.hide_render = not markers_visible
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)

render(out / "mask.png", (1, 1, 1, 1), False)
if with_markers:
    render(out / "markers.png", (0, 0, 0, 1), True)
json.dump({"camera": cam, "points": points, "bbox": [list(lo), list(hi)]}, open(out / "scene.json", "w"), indent=1)
print("rendered", out)
