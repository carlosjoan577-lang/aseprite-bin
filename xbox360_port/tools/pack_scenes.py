#!/usr/bin/env python3
"""pack_scenes.py - bake <Game>_scenes.json (as3_mapper) into a big-endian .hsp scene pack.

The pack is what the Xenon runtime loads.  Every integer is BIG-ENDIAN on disk
(native for PowerPC); the C++ reader decodes with explicit helpers so the same
file also loads on little-endian dev hosts.

Layout (u32 unless noted):
  magic 'HSP1' | version=1 | fps_x256 | strCount | strBlobSize | sceneCount | aliasCount | registryCount
  strOffsets[strCount]      (offset into blob)
  blob                      (UTF-8, NUL terminated)
  scenes[sceneCount]:  nameStr symbol frames | u16 labelCount u16 scriptCount
      labels[labelCount]:  nameStr frame
      scripts[scriptCount]: frame | u16 opCount u16 handlerCount | ops | handlers
         op      : u16 opcode u16 argc | argStr[argc]
         handler : targetStr | u16 event u16 opCount | ops
  aliases[aliasCount]:   keyStr classStr     (FtCMain.sceneKeys: "storagesolo" -> "FtCStorageSolo")
  registry[registryCount]: keyStr classStr   (MainFtC obj.X = Class: "FtCStorageSolo" -> "FtC_A1_Storage")

Also writes engine/include/hsp_opcodes.inc so C++ and baker share one opcode table.

Usage: python3 -I pack_scenes.py <game_dir> <scenes.json> <out.hsp> [--inc <opcodes.inc>] [-v]
"""
import argparse
import json
import logging
import os
import re
import struct
import sys

log = logging.getLogger("pack_scenes")

OPCODES = [  # (name, comment)  index == opcode value
    ("NOP", ""), ("DRIVE_SUB", "subtitle key"), ("SHOW_FAIL", "label,lastLabel[,failName]"),
    ("SET_PATH", "path,value"), ("START_SCENE", "scene key or class key"), ("GOTO_PLAY", "label|frame"),
    ("GOTO_STOP", "label|frame"), ("STOP", ""), ("PLAY", ""), ("NAILED_IT", "name"),
    ("UNLOCK_ACH", "id"), ("MAIN_MENU", ""), ("TOGGLE_MAP", ""), ("TOGGLE_ACH", ""), ("TOGGLE_BIOS", ""),
    ("NEXT_GAME", ""), ("MUSIC_START", "name,..."), ("MUSIC_STOP", "name"), ("SETUP_BUTTON", "target"),
    ("SETUP_MAP_BUTTON", "button,bg[,label]"), ("BIO_UNLOCKER", "target,id"), ("BIO_SILENT", "id"),
    ("SETUP_GMAN", "target"), ("SHOOP_CLICK", "name"), ("OPEN_URL", "target,url"),
    ("CHILD_GOTO_PLAY", "path,label"), ("CHILD_GOTO_STOP", "path,label"), ("CHILD_STOP", "path"),
    ("CHILD_PLAY", "path"), ("SAVE_STATE", ""), ("STOP_ALL_SOUNDS", "SoundMixer.stopAll"),
    ("SETUP_PAINTING", "target"), ("SETUP_DONUT", "target"), ("SETUP_MAP_BUTTON2", "target,bg,scene"),
    ("UNKNOWN", "callee,args..."),
]
OP = {n: i for i, (n, _) in enumerate(OPCODES)}
EVENTS = {"CLICK": 1, "MOUSE_DOWN": 2, "ROLL_OVER": 3, "ROLL_OUT": 4, "MOUSE_UP": 5}
PREFIXES = ("FtCMain.instance.", "CtMMain.instance.", "ItAMain.instance.", "AchMain.instance.", "BiosMain.instance.",
            "MainScene.instance.", "Helpers.")
# Launcher/menu/cosmetic calls the original made on MainScene, BiosMain or the stage; the port has its own launcher and chrome.
HOST_ONLY = {"ScrollBackground", "SetMenuUnlockedFrame", "GetMenuUnlockedFrame", "GotoGamePage", "GotoSubPage", "UnlockItA", "RefreshMap",
             "removeChild", "Mouse.show", "Mouse.hide", "show", "hide", "EvalArrows", "ScrollLeft", "ScrollRight", "PlayGame", "SetupBg",
             "UpdateBorder", "PopBackground", "FrameDelta", "SetButtonState", "CurrentFrameString", "SetVolume", "StopFaderMusic"}
TRIVIAL_ARG = re.compile(r"^\s*$")


class Strings:
    def __init__(self):
        self.idx, self.items = {}, []

    def id(self, s):
        if s not in self.idx:
            self.idx[s] = len(self.items)
            self.items.append(s)
        return self.idx[s]


def encode_op(op, S, stats):
    callee, args = op
    base = callee
    for p in PREFIXES:
        if base.startswith(p):
            base = base[len(p):]
            break
    last = base.split(".")[-1]
    path = ".".join(base.split(".")[:-1])
    if path.startswith("this."):
        path = path[5:]
    if path == "this":
        path = ""
    a = list(args)
    code = None
    if last == "DriveSub":
        code = "DRIVE_SUB"
    elif last == "ShowFail":
        code = "SHOW_FAIL"
    elif last == "SetPath":
        code = "SET_PATH"
    elif last == "StartScene":
        code = "START_SCENE"
    elif last in ("gotoAndPlay", "gotoAndStop", "play", "stop") and path:
        code = {"gotoAndPlay": "CHILD_GOTO_PLAY", "gotoAndStop": "CHILD_GOTO_STOP", "play": "CHILD_PLAY", "stop": "CHILD_STOP"}[last]
        a = [path] + a
    elif last == "gotoAndPlay":
        code = "GOTO_PLAY"
    elif last == "gotoAndStop":
        code = "GOTO_STOP"
    elif last == "stop":
        code = "STOP"
    elif last == "play":
        code = "PLAY"
    elif last == "NailedIt":
        code = "NAILED_IT"
    elif last == "Unlock" and callee.startswith("AchMain"):
        code, a = "UNLOCK_ACH", a[1:] if len(a) > 1 else a
    elif last == "GotoMainMenu":
        code = "MAIN_MENU"
    elif last == "ToggleMap":
        code, a = "TOGGLE_MAP", []
    elif last == "Toggle" and callee.startswith("AchMain"):
        code, a = "TOGGLE_ACH", []
    elif last == "Toggle" and callee.startswith("BiosMain"):
        code, a = "TOGGLE_BIOS", []
    elif last == "GotoNextGame":
        code = "NEXT_GAME"
    elif last == "StartMusic":
        code = "MUSIC_START"
    elif last == "StopMusic":
        code = "MUSIC_STOP"
    elif last == "CreateButton":
        code, a = "SETUP_BUTTON", a[:3]
    elif last == "SetupPainting":
        code = "SETUP_PAINTING"
    elif last == "SetupDonut":
        code = "SETUP_DONUT"
    elif last == "SetupMapButton":
        code = "SETUP_MAP_BUTTON2"
    elif last == "SetBiggoronStage":
        code, a = "SET_PATH", ["goron"] + a
    elif last in HOST_ONLY:
        code, a = "NOP", []
    elif last == "SetUpMapButton":
        code = "SETUP_MAP_BUTTON"
    elif last == "SetupUnlocker":
        code = "BIO_UNLOCKER"
    elif last == "SilentUnlock":
        code = "BIO_SILENT"
    elif last == "SetupGMan":
        code = "SETUP_GMAN"
    elif last == "ShoopClick":
        code = "SHOOP_CLICK"
    elif last in ("UrlButton",):
        code = "OPEN_URL"
    elif callee == "SoundMixer.stopAll":
        code, a = "STOP_ALL_SOUNDS", []
    elif last in ("TryGotoAndStop", "TryGotoAndStopInside") and callee.startswith("Helpers."):
        code, a = "CHILD_GOTO_STOP", [x[5:] if x.startswith("this.") else x for x in a]
    elif last == "SaveToDisk":
        code, a = "SAVE_STATE", []
    if code is None:
        code, a = "UNKNOWN", [callee] + a
    stats[code] = stats.get(code, 0) + 1
    a = [x[5:] if x.startswith("this.") else x for x in a]
    out = struct.pack(">HH", OP[code], len(a))
    return out + b"".join(struct.pack(">I", S.id(x)) for x in a)


def extract_registry(game_dir):
    """MainXxx.as obj.Key = Class;  and FtCMain/CtMMain sceneKeys["a"]="B"."""
    reg, alias = {}, {}
    for r, _, fs in os.walk(os.path.join(game_dir, "scripts")):
        for f in fs:
            if not f.endswith(".as"):
                continue
            t = open(os.path.join(r, f), errors="replace").read()
            if re.match(r"Main(FtC|CtM2?)?\.as$", f):
                for k, v in re.findall(r"obj\.(\w+)\s*=\s*(\w+)\s*;", t):
                    reg[k] = v
            if f in ("FtCMain.as", "CtMMain.as"):
                for k, v in re.findall(r'sceneKeys\["(\w+)"\]\s*=\s*"(\w+)"', t):
                    alias[k] = v
    return reg, alias


def extract_game_registry(game_dir, game):
    """Henry.swf hosts four games: Main.StartBtB/EtP/StD/ItA each build their own obj.X = Class table, and <G>Main.StartScene
    carries that game's sceneKeys. Returns (registry, aliases) for one game. alias value 'Class@label' = start at that label."""
    reg, alias = {}, {}
    root = os.path.join(game_dir, "scripts")
    mains = []
    for r, _, fs in os.walk(root):
        for f in fs:
            if f == "Main.as" and "innersloth/henry" in r.replace("\\", "/"):
                mains.append(os.path.join(r, f))
            if f == game + "Main.as":
                t = open(os.path.join(r, f), errors="replace").read()
                for k, v in re.findall(r'sceneKeys\["(\w+)"\]\s*=\s*"(\w+)"', t):
                    alias[k] = v
    for m in mains:
        t = open(m, errors="replace").read()
        blocks = re.split(r"public function (Start\w+)\s*\(", t)
        for i in range(1, len(blocks) - 1, 2):
            if blocks[i] == "Start" + game:
                for k, v in re.findall(r"obj\.(\w+)\s*=\s*(\w+)\s*;", blocks[i + 1]):
                    reg[k] = v
                m2 = re.search(r'skipIntro\s*\?\s*"(\w+)"\s*:\s*"(\w+)"', blocks[i + 1])
                if m2 and game == "BtB":
                    alias[m2.group(1)] = "BtBIntro@main"  # BtBMain.StartScene("btb_main"): new Intro; gotoAndPlay("main")
    return reg, alias


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("game_dir")
    ap.add_argument("scenes_json")
    ap.add_argument("out_hsp")
    ap.add_argument("--inc")
    ap.add_argument("--game", help="BtB|EtP|StD|ItA: registry/aliases of one embedded game of Henry.swf")
    ap.add_argument("-v", "--verbose", action="store_true")
    a = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if a.verbose else logging.INFO, format="%(levelname)s %(message)s")
    try:
        data = json.load(open(a.scenes_json))
    except Exception as e:
        log.error("cannot read %s: %s", a.scenes_json, e)
        return 2
    if a.inc:
        with open(a.inc, "w") as f:
            f.write("// generated by tools/pack_scenes.py - do not edit\n")
            for n, c in OPCODES:
                f.write("HSP_OP(%s, %d) // %s\n" % (n, OP[n], c))
    S, stats = Strings(), {}
    scenes = []
    for cn in sorted(data["classes"]):
        c = data["classes"][cn]
        tl = c.get("timeline")
        if not tl and not c["frame_scripts"]:
            continue  # pure data class / no timeline
        b = bytearray()
        labels = tl["labels"] if tl else []
        scripts = sorted(c["frame_scripts"].items(), key=lambda kv: int(kv[0]))
        b += struct.pack(">III", S.id(cn), c["symbol"] or 0, tl["frames"] if tl else 0)
        b += struct.pack(">HH", len(labels), len(scripts))
        for name, fr in labels:
            b += struct.pack(">II", S.id(name), fr)
        for fr, sc in scripts:
            ops = [encode_op(o, S, stats) for o in sc.get("ops", [])]
            hs = sc.get("handlers", [])
            b += struct.pack(">IHH", int(fr), len(ops), len(hs))
            for o in ops:
                b += o
            for h in hs:
                hops = [encode_op(o, S, stats) for o in h.get("ops", [])]
                b += struct.pack(">IHH", S.id(h["target"]), EVENTS.get(h["event"], 0), len(hops))
                for o in hops:
                    b += o
        scenes.append(bytes(b))
    reg, alias = extract_game_registry(a.game_dir, a.game) if a.game else extract_registry(a.game_dir)
    reg_b = b"".join(struct.pack(">II", S.id(k), S.id(v)) for k, v in sorted(reg.items()))
    ali_b = b"".join(struct.pack(">II", S.id(k), S.id(v)) for k, v in sorted(alias.items()))
    blob = b"".join(s.encode("utf-8") + b"\0" for s in S.items)
    offs, o = [], 0
    for s in S.items:
        offs.append(o)
        o += len(s.encode("utf-8")) + 1
    fps = int(round((data.get("fps") or 24) * 256))
    hdr = struct.pack(">4sIIIIIII", b"HSP1", 1, fps, len(S.items), len(blob), len(scenes), len(alias), len(reg))
    os.makedirs(os.path.dirname(os.path.abspath(a.out_hsp)), exist_ok=True)
    with open(a.out_hsp, "wb") as f:
        f.write(hdr)
        f.write(b"".join(struct.pack(">I", x) for x in offs))
        f.write(blob)
        for s in scenes:
            f.write(s)
        f.write(ali_b)
        f.write(reg_b)
    log.info("%s: %d scenes, %d strings, %d aliases, %d registry -> %s (%d bytes)", data["game_dir"], len(scenes),
             len(S.items), len(alias), len(reg), a.out_hsp, os.path.getsize(a.out_hsp))
    log.info("opcode histogram: %s", ", ".join("%s=%d" % kv for kv in sorted(stats.items(), key=lambda kv: -kv[1])))
    return 0


if __name__ == "__main__":
    sys.exit(main())
