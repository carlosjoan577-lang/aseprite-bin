"""Minimal .glb writer: flat-shaded triangles, one node per part, one material per colour,
optional nearest-filtered textures (TEXCOORD_0) and baked vertex shade (COLOR_0)."""
import io
import json
import struct

import numpy as np
from PIL import Image

from .palette import linear


def write_glb(path, name, parts, textures=None, generator="jitterforge", emissive_strength=3.0):
    """parts: list of {name, pivot (3,), groups: {(key, rgb, glow, kind): {"pos": (k,3,3), "uv": (k,3,2)|None,
    "shade": (k,3)|None}}}. textures: {(key, kind): uint8 image} for textured materials."""
    textures = textures or {}
    bin_ = bytearray()
    views, accessors, meshes, nodes, materials, images, gl_textures = [], [], [], [], [], [], []
    mat_index, tex_index = {}, {}

    def view(data, target=None):
        while len(bin_) % 4:
            bin_.append(0)
        v = {"buffer": 0, "byteOffset": len(bin_), "byteLength": len(data)}
        if target:
            v["target"] = target
        views.append(v)
        bin_.extend(data)
        return len(views) - 1

    def accessor(arr, typ, minmax=False):
        arr = np.ascontiguousarray(arr, np.float32)
        a = {"bufferView": view(arr.tobytes(), 34962), "componentType": 5126, "count": len(arr), "type": typ}
        if minmax:
            a["min"], a["max"] = arr.min(0).tolist(), arr.max(0).tolist()
        accessors.append(a)
        return len(accessors) - 1

    def texture(tkey):
        if tkey not in tex_index:
            buf = io.BytesIO()
            Image.fromarray(textures[tkey]).save(buf, "PNG")
            images.append({"bufferView": view(buf.getvalue()), "mimeType": "image/png", "name": "_".join(tkey)})
            gl_textures.append({"sampler": 0, "source": len(images) - 1})
            tex_index[tkey] = len(gl_textures) - 1
        return tex_index[tkey]

    def material(key, rgb, glow, kind):
        tkey = (key, kind)
        mk = (key, glow, kind if tkey in textures else None)
        if mk not in mat_index:
            pbr = {"metallicFactor": 0.0, "roughnessFactor": 1.0}
            if tkey in textures and not glow:
                pbr["baseColorFactor"] = [1.0, 1.0, 1.0, 1.0]
                pbr["baseColorTexture"] = {"index": texture(tkey)}
            else:
                pbr["baseColorFactor"] = [*linear(rgb), 1.0]
            m = {"name": key if mk[2] is None else f"{key}_{kind}", "pbrMetallicRoughness": pbr}
            if glow:
                m["emissiveFactor"] = list(linear(rgb))
                m["extensions"] = {"KHR_materials_emissive_strength": {"emissiveStrength": emissive_strength}}
            materials.append(m)
            mat_index[mk] = len(materials) - 1
        return mat_index[mk]

    for part in parts:
        prims = []
        for (key, rgb, glow, kind), g in part["groups"].items():
            pos = (np.asarray(g["pos"], np.float32) - np.asarray(part["pivot"], np.float32)).reshape(-1, 3)
            a, b, c = pos[0::3], pos[1::3], pos[2::3]
            n = np.cross(b - a, c - a)
            n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
            attrs = {"POSITION": accessor(pos, "VEC3", True), "NORMAL": accessor(np.repeat(n, 3, axis=0), "VEC3")}
            textured = (key, kind) in textures and not glow
            if textured and g.get("uv") is not None:
                uv = np.asarray(g["uv"], np.float32).reshape(-1, 2)
                attrs["TEXCOORD_0"] = accessor(uv, "VEC2")
            if g.get("shade") is not None and not glow:
                s = np.asarray(linear(np.asarray(g["shade"], float)), np.float32).reshape(-1, 1)  # COLOR_0 is linear
                attrs["COLOR_0"] = accessor(np.repeat(s, 3, axis=1), "VEC3")
            prims.append({"attributes": attrs, "material": material(key, rgb, glow, kind)})
        meshes.append({"name": part["name"], "primitives": prims})
        node = {"name": part["name"], "mesh": len(meshes) - 1}
        if any(part["pivot"]):
            node["translation"] = [float(x) for x in part["pivot"]]
        nodes.append(node)

    nodes.append({"name": name, "children": list(range(len(nodes)))})
    bin_ += b"\0" * (-len(bin_) % 4)
    gltf = {"asset": {"version": "2.0", "generator": generator},
            "scene": 0, "scenes": [{"name": name, "nodes": [len(nodes) - 1]}],
            "nodes": nodes, "meshes": meshes, "materials": materials,
            "accessors": accessors, "bufferViews": views, "buffers": [{"byteLength": len(bin_)}]}
    if images:
        gltf.update(images=images, textures=gl_textures,
                    samplers=[{"magFilter": 9728, "minFilter": 9728, "wrapS": 10497, "wrapT": 10497}])
    if any("extensions" in m for m in materials):
        gltf["extensionsUsed"] = ["KHR_materials_emissive_strength"]
    js = json.dumps(gltf, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    with open(path, "wb") as f:
        f.write(struct.pack("<III", 0x46546C67, 2, 28 + len(js) + len(bin_)))
        f.write(struct.pack("<II", len(js), 0x4E4F534A))
        f.write(js)
        f.write(struct.pack("<II", len(bin_), 0x004E4942))
        f.write(bin_)
