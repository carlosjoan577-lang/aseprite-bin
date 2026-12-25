#!/usr/bin/env python3
"""as3_mapper.py - turn ffdec-exported ActionScript 3 into a scene graph (JSON).

Input : <game_dir>/scripts   (ffdec -export script output; scripts/scripts/*.as)
        <game_dir>/catalog/catalog.json  (from swf_scan.py)
Output: <out.json>  { classes: { <Class>: { symbol, frames:{n:[ops]}, handlers:[...], ... } }, ... }

An "op" is [callee, [args...]] with args kept as raw AS3 literals/paths.  The
game scripts only use a tiny call vocabulary (DriveSub, ShowFail, SetPath,
StartScene, SetUpMapButton, gotoAndPlay/Stop, stop/play, Unlock, ...), so the
runtime interprets ops instead of emulating AVM2.

Usage: python3 -I as3_mapper.py <game_dir> <out.json> [-v]
"""
import argparse
import json
import logging
import os
import re
import sys

log = logging.getLogger("as3_mapper")

SKIP_CALLS = {
    "if", "for", "while", "switch", "catch", "function", "return", "new", "super", "trace", "Boolean", "int",
    "String", "Number", "Array", "Object", "Math.max", "Math.min", "Math.floor", "parseInt", "Dictionary",
    "Embed", "addFrameScript", "MovieClip", "ByteArray", "FileStream", "Class", "Sprite", "TextField",
}
CALL_RE = re.compile(r"((?:[A-Za-z_]\w*)(?:\.[A-Za-z_]\w*|\[[^\]]+\])*)\s*\(")
CLASS_RE = re.compile(r"public\s+(?:dynamic\s+)?class\s+(\w+)(?:\s+extends\s+(\w+))?")
EMBED_RE = re.compile(r'\[Embed\(source="([^"]+)",\s*symbol="symbol(\d+)"\)\]')
FRAMESCRIPT_RE = re.compile(r"addFrameScript\(([^;]*)\);")
FUNC_RE = re.compile(r"(?:public|internal|private|protected)\s+(?:static\s+)?function\s+(\w+)\s*\(([^)]*)\)\s*(?::\s*\*?\w*)?\s*\{")
FIELD_RE = re.compile(r"public\s+var\s+(\w+):(\w+)")
LISTENER_RE = re.compile(r"(?P<tgt>(?:this\.)?[\w\.]*?)\.?addEventListener\(\s*(?P<ev>[\w\.]+)\s*,\s*(?P<h>function\b|[\w\.]+)")


def match_brace(s, i):
    """s[i] == '{' -> index one past the matching '}' (string/comment aware)."""
    depth, n, j = 0, len(s), i
    while j < n:
        c = s[j]
        if c == '"' or c == "'":
            q = c
            j += 1
            while j < n and s[j] != q:
                j += 2 if s[j] == "\\" else 1
        elif c == "/" and j + 1 < n and s[j + 1] == "/":
            j = s.find("\n", j)
            if j < 0:
                return n
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return j + 1
        j += 1
    raise ValueError("unbalanced braces")


def split_args(a):
    out, depth, cur, q = [], 0, [], None
    for ch in a:
        if q:
            cur.append(ch)
            if ch == q:
                q = None
            continue
        if ch in "\"'":
            q = ch
            cur.append(ch)
        elif ch in "([{":
            depth += 1
            cur.append(ch)
        elif ch in ")]}":
            depth -= 1
            cur.append(ch)
        elif ch == "," and depth == 0:
            out.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    if cur or out:
        out.append("".join(cur).strip())
    return [x for x in out if x != ""]


def call_args(s, open_idx):
    """s[open_idx]=='(' -> (raw arg text, index after ')')"""
    depth, j, n = 0, open_idx, len(s)
    while j < n:
        c = s[j]
        if c in "\"'":
            q = c
            j += 1
            while j < n and s[j] != q:
                j += 2 if s[j] == "\\" else 1
        elif c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                return s[open_idx + 1:j], j + 1
        j += 1
    return s[open_idx + 1:], n


def strip_str(x):
    x = x.strip()
    return x[1:-1] if len(x) >= 2 and x[0] in "\"'" and x[-1] == x[0] else x


def ops_in(body):
    """Ordered call list inside a function body; inline handlers are summarised separately."""
    ops = []
    for m in CALL_RE.finditer(body):
        name = m.group(1)
        if name in SKIP_CALLS or name.split(".")[-1] in ("addEventListener", "hasEventListener", "removeEventListener"):
            continue
        if re.match(r"^frame\d+$", name):
            continue
        raw, _ = call_args(body, m.end() - 1)
        ops.append([name, [strip_str(x) for x in split_args(raw)]])
    return ops


def parse_class(text, fname):
    cm = CLASS_RE.search(text)
    if not cm:
        return None
    cls = {"name": cm.group(1), "extends": cm.group(2), "file": fname}
    em = EMBED_RE.search(text)
    cls["symbol"] = int(em.group(2)) if em else None
    cls["fields"] = {n: t for n, t in FIELD_RE.findall(text)}
    funcs = {}
    for m in FUNC_RE.finditer(text):
        b0 = m.end() - 1
        b1 = match_brace(text, b0)
        funcs[m.group(1)] = text[b0 + 1:b1 - 1]
    fs = FRAMESCRIPT_RE.search(text)
    frames = {}
    if fs:
        parts = split_args(fs.group(1))
        for i in range(0, len(parts) - 1, 2):
            frames[int(parts[i]) + 1] = parts[i + 1].replace("this.", "")
    cls["frame_scripts"] = {}
    for fr, fn in sorted(frames.items()):
        body = funcs.get(fn, "")
        cls["frame_scripts"][str(fr)] = describe(body, funcs)
    other = {k: describe(v, funcs) for k, v in funcs.items()
             if not re.match(r"^frame\d+$", k) and k != cls["name"]}
    if other:
        cls["methods"] = other
    return cls


def describe(body, funcs):
    """ops + click/key handlers + raw text when control flow exists."""
    d = {}
    handlers = []
    # blank out inline handler bodies so their calls are not attributed to the frame itself
    masked = body
    for m in LISTENER_RE.finditer(body):
        ev, h = m.group("ev"), m.group("h")
        entry = {"target": m.group("tgt").replace("this.", "") or "this", "event": ev.split(".")[-1]}
        if h == "function":
            b0 = body.find("{", m.end())
            b1 = match_brace(body, b0)
            hb = body[b0 + 1:b1 - 1]
            entry["ops"] = ops_in(hb)
            masked = masked.replace(body[m.start():b1], " ")
        else:
            nm = h.replace("this.", "")
            entry["handler"] = nm
            if nm in funcs:
                entry["ops"] = ops_in(funcs[nm])
        handlers.append(entry)
    d["ops"] = ops_in(masked)
    if handlers:
        d["handlers"] = handlers
    if re.search(r"\b(if|switch)\s*\(", body):
        d["conditional"] = True
        conds = re.findall(r"\bif\s*\((.*)\)\s*$", body, re.M)
        if conds:
            d["conds"] = [c.strip() for c in conds][:6]
    return d


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("game_dir")
    ap.add_argument("out_json")
    ap.add_argument("-v", "--verbose", action="store_true")
    a = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if a.verbose else logging.INFO, format="%(levelname)s %(message)s")

    root = os.path.join(a.game_dir, "scripts")
    if not os.path.isdir(root):
        log.error("missing %s", root)
        return 2
    cat_path = os.path.join(a.game_dir, "catalog", "catalog.json")
    cat = json.load(open(cat_path)) if os.path.exists(cat_path) else {"sprites": {}}
    classes, errors = {}, 0
    for r, _, fs in os.walk(root):
        for f in sorted(fs):
            if not f.endswith(".as"):
                continue
            p = os.path.join(r, f)
            try:
                text = open(p, errors="replace").read()
                c = parse_class(text, os.path.relpath(p, root))
            except Exception as e:  # keep going; report at the end
                log.warning("%s: %s", p, e)
                errors += 1
                continue
            if not c:
                continue
            sp = cat["sprites"].get(str(c["symbol"])) if c["symbol"] else None
            if sp:
                c["timeline"] = {"frames": sp["frames"], "labels": sp["labels"], "children": len(sp["children"])}
                if "stream" in sp:
                    c["timeline"]["stream"] = {k: sp["stream"].get(k) for k in ("seconds", "file")}
            classes[c["name"]] = c
    out = {"game_dir": os.path.basename(a.game_dir.rstrip("/")), "fps": cat.get("fps"), "stage_px": cat.get("stage_px"),
           "classes": classes}
    os.makedirs(os.path.dirname(os.path.abspath(a.out_json)), exist_ok=True)
    with open(a.out_json, "w") as f:
        json.dump(out, f, indent=1)
    log.info("%s: %d classes, %d parse errors -> %s", out["game_dir"], len(classes), errors, a.out_json)
    return 0 if not errors else 1


if __name__ == "__main__":
    sys.exit(main())
