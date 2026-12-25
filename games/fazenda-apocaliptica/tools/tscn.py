"""Tiny .tscn writer shared by the world generators (placeholder greybox geometry only)."""
import math


def fmt(v):
    return ", ".join(f"{x:.5g}" for x in v)


class Scn:
    def __init__(self):
        self.exts = []
        self.subs = []
        self.sub_keys = {}
        self.nodes = []

    def ext(self, typ, path, eid):
        self.exts.append(f'[ext_resource type="{typ}" path="{path}" id="{eid}"]')
        return eid

    def sub(self, key, typ, body):
        if key not in self.sub_keys:
            sid = f"{typ}_{len(self.sub_keys)}"
            self.sub_keys[key] = sid
            self.subs.append(f'[sub_resource type="{typ}" id="{sid}"]\n{body}\n')
        return self.sub_keys[key]

    def named_sub(self, sid, typ, body):
        self.sub_keys[sid] = sid
        self.subs.append(f'[sub_resource type="{typ}" id="{sid}"]\n{body}\n')
        return sid

    def node(self, name, typ, parent=None, props=None, groups=None):
        head = f'[node name="{name}" type="{typ}"'
        if parent is not None:
            head += f' parent="{parent}"'
        if groups:
            head += " groups=[" + ", ".join(f'"{g}"' for g in groups) + "]"
        head += "]"
        body = "".join(f"{k} = {v}\n" for k, v in (props or {}).items())
        self.nodes.append(head + "\n" + body)

    def text(self):
        steps = len(self.exts) + len(self.subs) + 1
        return (f"[gd_scene load_steps={steps} format=3]\n\n" + "\n".join(self.exts) + "\n\n"
                + "\n".join(self.subs) + "\n" + "\n".join(self.nodes))


def vec(v):
    return f"Vector3({fmt(v)})"


def rot(deg):
    return vec(tuple(math.radians(a) for a in deg))
