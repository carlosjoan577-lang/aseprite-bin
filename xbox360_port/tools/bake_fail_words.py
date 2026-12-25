#!/usr/bin/env python3
"""bake_fail_words.py - emit fail_words.tsv: label -> [first,last] frame span of the FailScreen word clip.

The word clip is the sprite whose frame labels include "ftc_dead" (FtC) - FtC_0_FailScreen.failLabel.
Each label owns the frames up to the next label.  Usage: bake_fail_words.py <catalog.json> <out.tsv> [--probe ftc_dead]
"""
import argparse
import json
import sys


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("catalog"); ap.add_argument("out")
    ap.add_argument("--probe", default="ftc_dead")
    a = ap.parse_args()
    cat = json.load(open(a.catalog))
    hits = [(int(k), v) for k, v in cat["sprites"].items() if any(l[0] == a.probe for l in v["labels"])]
    if len(hits) != 1:
        print("expected exactly one sprite with label %r, found %d" % (a.probe, len(hits)), file=sys.stderr)
        return 1
    sym, v = hits[0]
    labels = sorted(v["labels"], key=lambda l: l[1])
    with open(a.out, "w") as f:
        f.write("#symbol %d\n" % sym)
        for i, (name, fr) in enumerate(labels):
            last = labels[i + 1][1] - 1 if i + 1 < len(labels) else v["frames"]
            f.write("%s\t%d\t%d\n" % (name, fr, last))
    print("fail words: symbol %d, %d labels -> %s" % (sym, len(labels), a.out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
