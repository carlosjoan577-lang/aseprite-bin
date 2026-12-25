"""jitterforge: PS1-style low-poly models from Python, no Blender needed."""
from .asset import BUDGETS, Asset, Pack
from .mesh import Mesh, merge
from .palette import PALETTE
from .shapes import (arc, blob, box, cone, cylinder, extrude, lathe, loft, plane, prism, ring, rock, sphere, torus,
                     tube)

__version__ = "0.1.0"
__all__ = ["Asset", "Pack", "BUDGETS", "Mesh", "merge", "PALETTE", "arc", "blob", "box", "cone", "cylinder", "extrude",
           "lathe", "loft", "plane", "prism", "ring", "rock", "sphere", "torus", "tube"]
