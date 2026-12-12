# Fixed application-owned conversion script; never execute mod scripts.
import bpy
import sys
from pathlib import Path

source, output = map(Path, sys.argv[sys.argv.index("--") + 1:])
bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete(use_global=False)
ext = source.suffix.lower()
if ext == ".dae":
    if not hasattr(bpy.ops.wm, "collada_import"):
        raise RuntimeError("This Blender version lacks COLLADA import")
    bpy.ops.wm.collada_import(filepath=str(source))
elif ext == ".obj":
    bpy.ops.wm.obj_import(filepath=str(source))
elif ext == ".fbx":
    bpy.ops.import_scene.fbx(filepath=str(source))
elif ext == ".glb":
    bpy.ops.import_scene.gltf(filepath=str(source))
else:
    raise RuntimeError("Unsupported format")
if not any(o.type == "MESH" for o in bpy.context.scene.objects):
    raise RuntimeError("No mesh")
bpy.ops.export_scene.gltf(filepath=str(output), export_format="GLB")
