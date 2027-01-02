# hos_model.py - the shared half of HumanityOS's model scripts (docs/design/blender-models.md).
#
# A model is one small file in scripts/blender/models/ that says what the thing is made of, in
# metres, and nothing else; everything the game needs of a model is done here: the shapes, the
# surfaces (surfaces.json), one joined mesh, one set of pictures, the .glb. It runs inside the
# person's own Blender, in the background, with no window and no add-on:
#
#   just blender-models washer            build one model into assets/models/machines/washer/
#   just blender-models washer --preview  also draw it, a quick look before the game
#
# THE AXES. Write a model the way it stands in a room: x is left to right, y is front to back, z is
# up, the floor is z = 0 and the middle of the footprint is x = y = 0. THE FRONT IS MINUS Y (what a
# person standing before it sees), which the export turns into the game's front, +Z.
#
# WHAT COMES OUT, for the game's model reader (src/assets/, docs/game/model-pipeline.md): one mesh
# with one material and up to four pictures: the base colour; "ORM", the glTF packing of three
# grey pictures in one (red: how open a spot is to the light round it, green: roughness, blue:
# metal); only when a surface has a bump, a normal map; and only when one gives off light, where. A
# "clear" surface is a second material with no picture: what is behind it shows through.

import json
import math
import os
import random
import sys
import time

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(HERE, "surfaces.json"), encoding="utf-8") as f:
    SURFACES = json.load(f)["surfaces"]

ARGS = json.loads(sys.argv[sys.argv.index("--") + 1])
T0 = time.time()


def say(*words):
    print("[model] " + " ".join(str(w) for w in words) + " (%.0f s)" % (time.time() - T0), flush=True)


class Model:
    """One model: `size` is its width, height and depth in metres, the same numbers as its row's
    `size` in data/machines/*.ron. `px` is the side of its colour picture. Its triangles are held to
    its size's budget (docs/design/simready-props.md, section 9)."""

    def __init__(self, name, size, px=1024):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.name, self.px = name, px
        self.max_triangles = 3000 if max(size) < 0.4 else 10000 if max(size) <= 1.2 else 25000
        self.w, self.h, self.d = size
        self.front = -self.d / 2
        self.parts, self.clear, self.mats, self.bumpy, self.glow = [], [], {}, False, 0.0
        self.boards, self.fine = 0, False  # parts of wood so far; whether a colour is finer than its picture
        self.scene = bpy.context.scene
        self.seen_from = "left"  # the side the preview looks from

    # ---- Surfaces -------------------------------------------------------------------------------

    def surface(self, key, long=None):
        """The Blender material for a row of surfaces.json. A row with a `grain` (wood) is made anew for
        each part, its grain running along the part's `long` side (0, 1 or 2: x, y or z), as a board is
        sawn, and starting somewhere else in the tree."""
        s = SURFACES[key]
        name = key
        if "grain" in s:
            self.boards += 1
            name = "%s %d" % (key, self.boards)
        if name in self.mats:
            return self.mats[name]
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        b = nt.nodes.get("Principled BSDF")
        b.inputs["Base Color"].default_value = (*s["color"], 1)
        b.inputs["Metallic"].default_value = s.get("metal", 0.0)
        b.inputs["Roughness"].default_value = s["rough"]
        where = nt.nodes.new("ShaderNodeTexCoord").outputs["Object"]
        long = long or 0
        if "grain" in s:
            where = self._grain(nt, b, s, where, long)
        if "vary" in s:
            # Patches of a little more and a little less gloss, in the thing's own metres.
            n = nt.nodes.new("ShaderNodeTexNoise")
            n.inputs["Scale"].default_value = 1.0 / s["vary"]["size_m"]
            n.inputs["Detail"].default_value = 4.0
            r = nt.nodes.new("ShaderNodeMapRange")
            r.inputs["From Min"].default_value, r.inputs["From Max"].default_value = 0.3, 0.7
            r.inputs["To Min"].default_value = max(0.02, s["rough"] - s["vary"]["amount"])
            r.inputs["To Max"].default_value = min(1.0, s["rough"] + s["vary"]["amount"])
            nt.links.new(where, n.inputs["Vector"])
            nt.links.new(n.outputs[0], r.inputs["Value"])
            nt.links.new(r.outputs["Result"], b.inputs["Roughness"])
        if "streaks" in s:
            # A coat: hairs paler and darker than the next, each streak as long as `size_m` says along x, y and z.
            mix = nt.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.inputs[6].default_value, mix.inputs[7].default_value = (*s["color"], 1), (*s["streaks"]["to"], 1)
            spread = nt.nodes.new("ShaderNodeMapRange")
            spread.inputs["From Min"].default_value, spread.inputs["From Max"].default_value = 0.34, 0.68
            fine, broad = nt.nodes.new("ShaderNodeTexNoise"), nt.nodes.new("ShaderNodeTexNoise")
            for noise, times in ((fine, 1.0), (broad, 9.0)):
                stretch = nt.nodes.new("ShaderNodeMapping")
                stretch.inputs["Scale"].default_value = [1.0 / (v * times) for v in s["streaks"]["size_m"]]
                noise.inputs["Scale"].default_value, noise.inputs["Detail"].default_value = 1.0, 3.0
                nt.links.new(where, stretch.inputs["Vector"])
                nt.links.new(stretch.outputs[0], noise.inputs["Vector"])
            both = nt.nodes.new("ShaderNodeMath")
            both.operation = "MULTIPLY_ADD"
            both.inputs[1].default_value = 0.5
            half = nt.nodes.new("ShaderNodeMath")
            half.operation = "MULTIPLY"
            half.inputs[1].default_value = 0.5
            nt.links.new(broad.outputs[0], half.inputs[0])
            nt.links.new(fine.outputs[0], both.inputs[0])
            nt.links.new(half.outputs[0], both.inputs[2])
            nt.links.new(both.outputs[0], spread.inputs["Value"])
            nt.links.new(spread.outputs["Result"], mix.inputs[0])
            nt.links.new(mix.outputs[2], b.inputs["Base Color"])
        if "bump" in s:
            # A fine relief (cloth, a textured plastic, brushed steel): baked into the normal map.
            n = nt.nodes.new("ShaderNodeTexNoise")
            n.inputs["Detail"].default_value = 2.0
            stretch = nt.nodes.new("ShaderNodeMapping")
            size = list(s["bump"]["size_m"])
            size[0], size[long] = size[long], size[0]
            stretch.inputs["Scale"].default_value = [1.0 / v for v in size]
            n.inputs["Scale"].default_value = 1.0
            bump = nt.nodes.new("ShaderNodeBump")
            bump.inputs["Strength"].default_value = 1.0
            bump.inputs["Distance"].default_value = s["bump"]["height_m"]
            nt.links.new(where, stretch.inputs["Vector"])
            nt.links.new(stretch.outputs[0], n.inputs["Vector"])
            nt.links.new(n.outputs[0], bump.inputs["Height"])
            nt.links.new(bump.outputs["Normal"], b.inputs["Normal"])
            self.bumpy = True
        self.mats[name] = m
        return m

    def _grain(self, nt, b, s, where, long):
        """Wood's colour: the year's rings, cut lengthwise into long arches (a stretched noise read as a
        contour map: pale at a ring's start, dark at its end), and short dark pores. Each board a little
        paler or darker than the last. Gives back where the surface is read from, moved for this board."""
        g, dice = s["grain"], random.Random("%s %d" % (self.name, self.boards))
        move = nt.nodes.new("ShaderNodeVectorMath")
        move.operation = "ADD"
        move.inputs[1].default_value = [dice.uniform(-20, 20) for _ in range(3)]
        nt.links.new(where, move.inputs[0])

        def noise(along, across, detail):
            stretch = nt.nodes.new("ShaderNodeMapping")
            size = [across] * 3
            size[long] = along
            stretch.inputs["Scale"].default_value = [1.0 / v for v in size]
            n = nt.nodes.new("ShaderNodeTexNoise")
            n.inputs["Scale"].default_value, n.inputs["Detail"].default_value = 1.0, detail
            nt.links.new(move.outputs["Vector"], stretch.inputs["Vector"])
            nt.links.new(stretch.outputs[0], n.inputs["Vector"])
            return n.outputs[0]

        def sum_of(op, a, v):
            n = nt.nodes.new("ShaderNodeMath")
            n.operation = op
            nt.links.new(a, n.inputs[0])
            if hasattr(v, "links"):
                nt.links.new(v, n.inputs[1])
            else:
                n.inputs[1].default_value = v
            return n.outputs[0]

        rings = nt.nodes.new("ShaderNodeMath")
        rings.operation = "FRACT"
        nt.links.new(sum_of("MULTIPLY", noise(g["long_m"], g["wide_m"], 1.0), g["rings"]), rings.inputs[0])
        year = sum_of("MULTIPLY", sum_of("POWER", rings.outputs[0], 2.0), 0.5)
        pores = nt.nodes.new("ShaderNodeMapRange")
        pores.inputs["From Min"].default_value, pores.inputs["From Max"].default_value = 0.52, 0.72
        pores.inputs["To Max"].default_value = 0.5
        nt.links.new(noise(0.05, 0.0022, 2.0), pores.inputs["Value"])
        ramp = nt.nodes.new("ShaderNodeValToRGB")
        tint = dice.uniform(0.90, 1.08)
        ramp.color_ramp.elements[0].color = (*[c * tint for c in s["color"]], 1)
        ramp.color_ramp.elements[1].color = (*[c * tint for c in g["dark"]], 1)
        nt.links.new(sum_of("ADD", year, pores.outputs["Result"]), ramp.inputs[0])
        nt.links.new(ramp.outputs["Color"], b.inputs["Base Color"])
        self.fine = True
        return move.outputs["Vector"]

    def rings(self, name, key, at, stops):
        """A surface called `name`: the row `key`, its colour painted in rings round the front to
        back line through `at`. `stops` are (metres from that line, colour), nearest first. For what
        is seen THROUGH a thing the game draws solid: a washing machine's drum behind its glass."""
        m = self.surface(key).copy()
        m.name = name
        self.mats[name] = m
        nt = m.node_tree
        off = nt.nodes.new("ShaderNodeVectorMath")
        off.operation = "SUBTRACT"
        off.inputs[1].default_value = at
        flat = nt.nodes.new("ShaderNodeVectorMath")
        flat.operation = "MULTIPLY"
        flat.inputs[1].default_value = (1, 0, 1)
        far = nt.nodes.new("ShaderNodeVectorMath")
        far.operation = "LENGTH"
        share = nt.nodes.new("ShaderNodeMath")
        share.operation = "DIVIDE"
        share.inputs[1].default_value = stops[-1][0]
        ramp = nt.nodes.new("ShaderNodeValToRGB")
        for i, (r, colour) in enumerate(stops):
            e = ramp.color_ramp.elements[0] if i == 0 else ramp.color_ramp.elements.new(r / stops[-1][0])
            e.position, e.color = r / stops[-1][0], (*colour, 1)
        # The ramp starts with an element at 1 of its own, now beside the last stop.
        ramp.color_ramp.elements.remove(ramp.color_ramp.elements[-1])
        nt.links.new(nt.nodes.new("ShaderNodeTexCoord").outputs["Object"], off.inputs[0])
        nt.links.new(off.outputs["Vector"], flat.inputs[0])
        nt.links.new(flat.outputs["Vector"], far.inputs[0])
        nt.links.new(far.outputs["Value"], share.inputs[0])
        nt.links.new(share.outputs[0], ramp.inputs[0])
        nt.links.new(ramp.outputs["Color"], nt.nodes.get("Principled BSDF").inputs["Base Color"])

    # ---- Shapes ---------------------------------------------------------------------------------

    def _finish(self, surface, bevel=0.0, segs=None):
        segs = segs or (2 if bevel < 0.006 else 3)  # a small edge is a pixel or two: two steps round it
        o = bpy.context.object
        if "clear" in SURFACES.get(surface, {}) or SURFACES.get(surface, {}).get("apart"):
            self.clear.append(o)
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        side = list(o.dimensions)
        o.data.materials.clear()
        o.data.materials.append(self.mats[surface] if surface in self.mats else self.surface(surface, side.index(max(side))))
        if bevel:
            b = o.modifiers.new("bevel", "BEVEL")
            b.width, b.segments, b.limit_method = bevel, segs, "ANGLE"
            bpy.ops.object.modifier_apply(modifier="bevel")
        bpy.ops.object.shade_smooth_by_angle(angle=math.radians(35))
        o.select_set(False)
        self.parts.append(o)
        return o

    def box(self, surface, size, at, bevel=0.0, segs=None):
        """A box, `size` along x, y and z, its middle at `at`, its edges rounded by `bevel`."""
        bpy.ops.mesh.primitive_cube_add(size=1, location=at)
        bpy.context.object.scale = size
        return self._finish(surface, bevel, segs)

    def face(self, surface, wide, tall, at, side=-1):
        """An upright flat face with one picture's room on it, `side` -1 looking out at the front, 1 at the back: a
        picture put on its surface fills it from corner to corner, upright. Its surface is one that stands `apart`
        (surfaces.json), so that it keeps a material of its own in the .glb."""
        bpy.ops.mesh.primitive_plane_add(size=1, location=at, rotation=(math.radians(90), 0, 0 if side < 0 else math.pi))
        bpy.context.object.scale = (wide, tall, 1)
        return self._finish(surface)

    def cut(self, o, size, at):
        """Take a box out of the part `o`: a worktop's hole for its bowl, an oven's mouth."""
        bpy.ops.mesh.primitive_cube_add(size=1, location=at)
        hole = bpy.context.object
        hole.scale = size
        hole.data.materials.append(o.data.materials[0])
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        b = o.modifiers.new("cut", "BOOLEAN")
        b.operation, b.object, b.solver = "DIFFERENCE", hole, "EXACT"
        bpy.ops.object.select_all(action="DESELECT")
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.modifier_apply(modifier="cut")
        bpy.data.objects.remove(hole)
        bpy.ops.object.shade_smooth_by_angle(angle=math.radians(35))
        o.select_set(False)
        return o

    def cyl(self, surface, r, length, at, along="y", verts=48, bevel=0.0, r2=None):
        """A round bar (a cone with `r2`) of radius `r`, lying `along` x, y or z."""
        turn = {"x": (0, math.radians(90), 0), "y": (math.radians(90), 0, 0), "z": (0, 0, 0)}[along]
        if r2 is None:
            bpy.ops.mesh.primitive_cylinder_add(radius=r, depth=length, location=at, vertices=verts, rotation=turn)
        else:
            bpy.ops.mesh.primitive_cone_add(radius1=r, radius2=r2, depth=length, location=at, vertices=verts, rotation=turn)
        return self._finish(surface, bevel, 2)

    def ring(self, surface, r, thick, at, along="y", seg=56, tube=12, flat=1.0):
        """A ring of radius `r` made of a bar `thick` in radius, facing `along` x, y or z; `flat`
        presses it thinner that way."""
        turn = {"x": (0, math.radians(90), 0), "y": (math.radians(90), 0, 0), "z": (0, 0, 0)}[along]
        bpy.ops.mesh.primitive_torus_add(major_radius=r, minor_radius=thick, location=at,
                                         major_segments=seg, minor_segments=tube, rotation=turn)
        bpy.context.object.scale = (1, 1, flat)
        return self._finish(surface)

    def dome(self, surface, r, deep, at, along="y", seg=48, rings=24):
        """A round pillow of radius `r` standing out `deep` from `at`, facing `along`: its front half (y
        is the way to the front); the back would be inside the thing it stands on."""
        turn = {"x": (0, math.radians(90), 0), "y": (math.radians(90), 0, 0), "z": (0, 0, 0)}[along]
        bpy.ops.mesh.primitive_uv_sphere_add(radius=r, location=at, segments=seg, ring_count=rings, rotation=turn)
        back = bpy.context.object.data
        cut = bmesh.new()
        cut.from_mesh(back)
        bmesh.ops.delete(cut, geom=[v for v in cut.verts if v.co.z < -1e-4], context="VERTS")
        cut.to_mesh(back)
        cut.free()
        bpy.context.object.scale = (1, 1, deep / r)
        return self._finish(surface)

    def turned(self, surface, profile, at=(0, 0, 0), along="z", seg=64):
        """A shape turned on a lathe: `profile` is its outline as (radius, height) pairs from the
        bottom up, spun round the line through `at` (a tank with ribs, a bowl, a knob)."""
        mesh = bpy.data.meshes.new("turned")
        verts, faces, rows = [], [], []
        for r, z in profile:
            if r < 1e-6:
                rows.append([len(verts)])
                verts.append((0, 0, z))
            else:
                rows.append(list(range(len(verts), len(verts) + seg)))
                verts += [(r * math.cos(2 * math.pi * k / seg), r * math.sin(2 * math.pi * k / seg), z) for k in range(seg)]
        for low, high in zip(rows, rows[1:]):
            for k in range(seg):
                n = (k + 1) % seg
                ring = [low[k % len(low)], low[n % len(low)], high[n % len(high)], high[k % len(high)]]
                faces.append([v for i, v in enumerate(ring) if v not in ring[:i]])
        for row, up in ((rows[0], False), (rows[-1], True)):
            if len(row) > 1:
                faces.append(row if up else row[::-1])
        mesh.from_pydata(verts, [], faces)
        o = bpy.data.objects.new("turned", mesh)
        o.location = at
        o.rotation_euler = {"x": (0, math.radians(90), 0), "y": (math.radians(90), 0, 0), "z": (0, 0, 0)}[along]
        self.scene.collection.objects.link(o)
        bpy.ops.object.select_all(action="DESELECT")
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        return self._finish(surface)

    def cushion(self, surface, size, at, puff=0.6, square=0.3, seg=48, rings=16):
        """Something stuffed: `size` along x, y and z, its middle at `at`. `puff` is how round it is
        from the side (1 an egg, 0.2 nearly a box), `square` the same seen from above."""
        def bend(v, e):
            return math.copysign(abs(v) ** e, v)
        verts, faces = [], []
        for i in range(rings + 1):
            up = -math.pi / 2 + math.pi * i / rings
            for k in range(seg):
                a = 2 * math.pi * k / seg
                wide = bend(math.cos(up), puff)
                verts.append((size[0] / 2 * wide * bend(math.cos(a), square), size[1] / 2 * wide * bend(math.sin(a), square), size[2] / 2 * bend(math.sin(up), puff)))
        for i in range(rings):
            for k in range(seg):
                n = (k + 1) % seg
                faces.append((i * seg + k, i * seg + n, (i + 1) * seg + n, (i + 1) * seg + k))
        mesh = bpy.data.meshes.new("cushion")
        mesh.from_pydata(verts, [], faces)
        o = bpy.data.objects.new("cushion", mesh)
        self.scene.collection.objects.link(o)
        bpy.ops.object.select_all(action="DESELECT")
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.remove_doubles(threshold=1e-5)
        bpy.ops.mesh.normals_make_consistent(inside=False)
        bpy.ops.object.mode_set(mode="OBJECT")
        o.location = at
        return self._finish(surface)

    def pipe(self, surface, r, points, bend=0.02, seg=8, sides=12):
        """A round pipe of radius `r` through `points`, each corner turned in `seg` steps on a curve
        that starts `bend` before it (a tap's neck, a hose, a drain)."""
        pts = [Vector(p) for p in points]
        way = [pts[0]]
        for a, b, c in zip(pts, pts[1:], pts[2:]):
            reach = min(bend, (b - a).length / 2, (c - b).length / 2)
            start, end = b + (a - b).normalized() * reach, b + (c - b).normalized() * reach
            for i in range(seg + 1):
                t = i / seg
                way.append(start.lerp(b, t).lerp(b.lerp(end, t), t))
        way.append(pts[-1])
        curve = bpy.data.curves.new("pipe", "CURVE")
        curve.dimensions, curve.bevel_depth, curve.use_fill_caps = "3D", r, True
        curve.bevel_resolution = max(0, sides // 4 - 1)
        line = curve.splines.new("POLY")
        line.points.add(len(way) - 1)
        for p, at in zip(line.points, way):
            p.co = (*at, 1)
        o = bpy.data.objects.new("pipe", curve)
        self.scene.collection.objects.link(o)
        bpy.ops.object.select_all(action="DESELECT")
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.convert(target="MESH")
        return self._finish(surface)

    def sheet(self, surface, rows, thick=0.004):
        """Cloth, or a thin board that is no box: `rows` of points, each row as long as the next, joined into
        a skin `thick` metres through, so that it is there from both sides (an awning, a parasol, a gable)."""
        n = len(rows[0])
        mesh = bpy.data.meshes.new("sheet")
        mesh.from_pydata([p for row in rows for p in row], [],
                         [(i * n + k, i * n + k + 1, (i + 1) * n + k + 1, (i + 1) * n + k) for i in range(len(rows) - 1) for k in range(n - 1)])
        o = bpy.data.objects.new("sheet", mesh)
        self.scene.collection.objects.link(o)
        bpy.ops.object.select_all(action="DESELECT")
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.remove_doubles(threshold=1e-5)
        bpy.ops.mesh.normals_make_consistent(inside=False)
        bpy.ops.object.mode_set(mode="OBJECT")
        s = o.modifiers.new("skin", "SOLIDIFY")
        s.thickness, s.offset = thick, 0.0
        bpy.ops.object.modifier_apply(modifier="skin")
        return self._finish(surface)

    def lean(self, o, degrees, along="x", about=None):
        """Turn the finished part `o` about a line `along` x, y or z, through its own middle (a leg that
        stands at a slant) or through the point `about` (a crate and all that is in it, tipped forward)."""
        co = [v.co for v in o.data.vertices]
        mid = Vector(about or [(min(c[k] for c in co) + max(c[k] for c in co)) / 2 for k in range(3)])
        o.data.transform(Matrix.Translation(mid) @ Matrix.Rotation(math.radians(degrees), 4, along.upper()) @ Matrix.Translation(-mid))
        return o

    # ---- Done -----------------------------------------------------------------------------------

    def done(self):
        """Join, unwrap, bake and write <out>/<name>.glb, and tell the build what came out."""
        if ARGS.get("preview"):
            self._preview()
        o = self._joined([p for p in self.parts if p not in self.clear], self.name)
        # The clear parts stay apart until the pictures are done: they need none, and must not shade
        # what is behind them.
        glass = self._joined(self.clear, self.name + "_clear") if self.clear else None
        if glass:
            glass.hide_render = True
        tris = len(o.data.polygons) + (len(glass.data.polygons) if glass else 0)
        say(len(self.parts), "parts,", tris, "triangles")
        if tris > self.max_triangles:
            raise SystemExit("%s has %d triangles, over its %d" % (self.name, tris, self.max_triangles))
        bpy.ops.object.select_all(action="DESELECT")
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.004)
        bpy.ops.object.mode_set(mode="OBJECT")
        pictures = self._bake(o)
        self._export(o, pictures, glass)
        lo = [min(v.co[k] for v in o.data.vertices) for k in range(3)]
        hi = [max(v.co[k] for v in o.data.vertices) for k in range(3)]
        with open(os.path.join(ARGS["out"], self.name + ".json"), "w", encoding="utf-8") as f:
            json.dump({
                "triangles": tris, "px": self.px, "pictures": sorted(pictures),
                "size_m": [round(hi[0] - lo[0], 3), round(hi[2] - lo[2], 3), round(hi[1] - lo[1], 3)],
                "row_size_m": [self.w, self.h, self.d], "blender": bpy.app.version_string,
            }, f)
        say("written")

    def _joined(self, parts, name):
        bpy.ops.object.select_all(action="DESELECT")
        for p in parts:
            p.select_set(True)
        bpy.context.view_layer.objects.active = parts[0]
        if len(parts) > 1:
            bpy.ops.object.join()
        o = bpy.context.view_layer.objects.active
        o.name = o.data.name = name
        # Flat faces stay flat and only the rounded edges turn the light: without it a large panel
        # is shaded by its corners, and a reflection across it bends.
        wn = o.modifiers.new("wn", "WEIGHTED_NORMAL")
        wn.mode, wn.weight, wn.keep_sharp = "FACE_AREA", 100, True
        bpy.ops.object.modifier_apply(modifier="wn")
        o.modifiers.new("tri", "TRIANGULATE").keep_custom_normals = True
        bpy.ops.object.modifier_apply(modifier="tri")
        return o

    def _bake(self, o):
        """The pictures, each baked from the surfaces' own settings with Cycles on the processor. Each
        part's colour runs on far past its own edge (the EXTEND margin): the game's smaller copies
        average what lies beside a part, and black there would draw a dark line round it."""
        sc = self.scene
        sc.render.engine, sc.cycles.device, sc.cycles.seed = "CYCLES", "CPU", 0
        sc.cycles.use_denoising = False
        sc.render.threads_mode, sc.render.threads = "FIXED", ARGS["threads"]
        mats = [m for m in o.data.materials]
        emits, targets = {}, {}
        for m in mats:
            nt = m.node_tree
            emits[m.name] = nt.nodes.new("ShaderNodeEmission")
            targets[m.name] = nt.nodes.new("ShaderNodeTexImage")

        def bake(name, colour, samples, feed, px=self.px):
            """Bake what `feed(material, its emission's colour input)` plugs in."""
            img = bpy.data.images.new(self.name + "_" + name, px, px, float_buffer=not colour)
            img.colorspace_settings.name = "sRGB" if colour else "Non-Color"
            sc.cycles.samples = samples
            for m in mats:
                nt = m.node_tree
                out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
                em = emits[m.name].inputs["Color"]
                for l in list(em.links):
                    nt.links.remove(l)
                feed(m, em)
                nt.links.new(emits[m.name].outputs[0], out.inputs["Surface"])
                targets[m.name].image = img
                nt.nodes.active = targets[m.name]
            bpy.ops.object.bake(type="EMIT", margin=px // 8, margin_type="EXTEND")
            say("baked", name)
            return img

        def from_input(socket):
            def feed(m, em):
                inp = m.node_tree.nodes.get("Principled BSDF").inputs[socket]
                if inp.links:
                    m.node_tree.links.new(inp.links[0].from_socket, em)
                else:
                    v = inp.default_value
                    em.default_value = tuple(v) if hasattr(v, "__len__") else (v, v, v, 1)
            return feed

        def openness(m, em):
            ao = m.node_tree.nodes.new("ShaderNodeAmbientOcclusion")
            ao.samples = 8
            ao.inputs["Distance"].default_value = 0.08
            m.node_tree.links.new(ao.outputs["AO"], em)

        base = bake("base", True, 8 if self.fine else 1, from_input("Base Color"))
        # Half the colour's size: the game keeps no more of these three (model_materials.rs,
        # SURFACE_PX), and they change slowly over a part.
        half = self.px // 2
        grey = [bake("open", False, 16, openness, half), bake("rough", False, 4, from_input("Roughness"), half),
                bake("metal", False, 1, from_input("Metallic"), half)]
        n = half * half * 4
        orm = np.ones(n, dtype=np.float32)
        for k, g in enumerate(grey):
            v = np.empty(n, dtype=np.float32)
            g.pixels.foreach_get(v)
            orm[k::4] = v[0::4]
        packed = bpy.data.images.new(self.name + "_orm", half, half)
        packed.colorspace_settings.name = "Non-Color"
        packed.pixels.foreach_set(orm)
        packed.update()
        pictures = {"base": base, "orm": packed}
        # Where it gives off light, and what colour: each lit surface's own colour, the brightest at
        # full and the rest by their share of it (_export gives the material that strength).
        self.glow = max([SURFACES.get(m.name, {}).get("glow", 0.0) for m in mats])
        if self.glow > 0.0:
            def lit(m, em):
                s = SURFACES.get(m.name, {})
                share = s.get("glow", 0.0) / self.glow
                em.default_value = (*[c * share for c in s.get("color", (0, 0, 0))], 1)
            pictures["glow"] = bake("glow", True, 1, lit, half)
        if self.bumpy:
            img = bpy.data.images.new(self.name + "_normal", half, half)
            img.colorspace_settings.name = "Non-Color"
            sc.cycles.samples = 8
            for m in mats:
                nt = m.node_tree
                out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
                nt.links.new(nt.nodes.get("Principled BSDF").outputs[0], out.inputs["Surface"])
                targets[m.name].image = img
                nt.nodes.active = targets[m.name]
            bpy.ops.object.bake(type="NORMAL", normal_space="TANGENT", margin=half // 8, margin_type="EXTEND")
            say("baked normal")
            pictures["normal"] = img
        return pictures

    def _export(self, o, pictures, glass):
        game = bpy.data.materials.new(self.name)
        game.use_nodes = True
        nt = game.node_tree
        b = nt.nodes.get("Principled BSDF")

        def picture(key):
            t = nt.nodes.new("ShaderNodeTexImage")
            t.image = pictures[key]
            pictures[key].pack()
            return t.outputs["Color"]

        nt.links.new(picture("base"), b.inputs["Base Color"])
        split = nt.nodes.new("ShaderNodeSeparateColor")
        nt.links.new(picture("orm"), split.inputs["Color"])
        nt.links.new(split.outputs["Green"], b.inputs["Roughness"])
        nt.links.new(split.outputs["Blue"], b.inputs["Metallic"])
        # The exporter reads the openness from a node group of this name (glTF's own "occlusion").
        group = bpy.data.node_groups.new("glTF Material Output", "ShaderNodeTree")
        group.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
        gn = nt.nodes.new("ShaderNodeGroup")
        gn.node_tree = group
        nt.links.new(split.outputs["Red"], gn.inputs["Occlusion"])
        if "normal" in pictures:
            nm = nt.nodes.new("ShaderNodeNormalMap")
            nt.links.new(picture("normal"), nm.inputs["Color"])
            nt.links.new(nm.outputs["Normal"], b.inputs["Normal"])
        if "glow" in pictures:
            nt.links.new(picture("glow"), b.inputs["Emission Color"])
            b.inputs["Emission Strength"].default_value = self.glow
        o.data.materials.clear()
        o.data.materials.append(game)
        for p in o.data.polygons:
            p.material_index = 0
        if glass:
            # One mesh, its clear parts keeping their own materials, "clear" how solid each looks.
            for m in glass.data.materials:
                m.node_tree.nodes.get("Principled BSDF").inputs["Alpha"].default_value = SURFACES[m.name].get("clear", 1.0)
            o.select_set(True)
            glass.select_set(True)
            bpy.context.view_layer.objects.active = o
            bpy.ops.object.join()
        bpy.ops.object.select_all(action="DESELECT")
        o.select_set(True)
        bpy.ops.export_scene.gltf(
            filepath=os.path.join(ARGS["out"], self.name + ".glb"), export_format="GLB", use_selection=True,
            export_apply=True, export_yup=True, export_image_format="AUTO", export_animations=False,
            export_copyright="The HumanityOS contributors, CC0 1.0 (public domain). Made by scripts/blender/models/%s.py" % self.name)

    def _preview(self):
        """A quick picture of the model with its real surfaces, in the build's own folder."""
        sc = self.scene
        sc.render.engine, sc.cycles.device = "CYCLES", "CPU"
        sc.cycles.samples, sc.cycles.use_denoising = 12, True
        sc.render.threads_mode, sc.render.threads = "FIXED", ARGS["threads"]
        sc.render.resolution_x, sc.render.resolution_y = 560, 600
        world = sc.world = bpy.data.worlds.new("w")
        world.use_nodes = True
        world.node_tree.nodes["Background"].inputs[0].default_value = (0.32, 0.34, 0.38, 1)
        world.node_tree.nodes["Background"].inputs[1].default_value = 0.55
        extra = []
        for key in {p.active_material.name for p in self.clear}:
            self.mats[key].node_tree.nodes.get("Principled BSDF").inputs["Alpha"].default_value = SURFACES[key].get("clear", 1.0)

        def plain(name, rgb, rough):
            m = bpy.data.materials.new(name)
            m.use_nodes = True
            m.node_tree.nodes.get("Principled BSDF").inputs["Base Color"].default_value = (*rgb, 1)
            m.node_tree.nodes.get("Principled BSDF").inputs["Roughness"].default_value = rough
            return m

        def add(m):
            ob = bpy.context.object
            ob.data.materials.append(m)
            extra.append(ob)
            return ob

        big = max(self.w, self.h, self.d)
        bpy.ops.mesh.primitive_plane_add(size=12 * big)
        add(plain("floor", (0.20, 0.17, 0.14), 0.55))
        bpy.ops.mesh.primitive_plane_add(size=12 * big, location=(0, self.d / 2 + 0.3, 0), rotation=(math.radians(90), 0, 0))
        add(plain("wall", (0.46, 0.47, 0.46), 0.80))
        aim = bpy.data.objects.new("aim", None)
        aim.location = (0, 0, self.h / 2)
        cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
        cam.data.lens = 50
        cam.location = ({"left": -1.1, "front": 0.1, "right": 1.1}[self.seen_from] * big, -2.0 * big, self.h / 2 + 0.75 * big)
        lamps = []
        for at, energy, wide in (((-1.8, -2.2, 2.5), 70, 1.1), ((2.2, -1.6, 1.5), 24, 0.8)):
            lamp = bpy.data.objects.new("l", bpy.data.lights.new("l", "AREA"))
            lamp.data.energy, lamp.data.size = energy * big * big, wide * big
            lamp.location = [v * big for v in at]
            lamps.append(lamp)
        for ob in [aim, cam] + lamps:
            sc.collection.objects.link(ob)
            extra.append(ob)
            if ob is not aim:
                k = ob.constraints.new("TRACK_TO")
                k.target, k.track_axis, k.up_axis = aim, "TRACK_NEGATIVE_Z", "UP_Y"
        sc.camera = cam

        sc.render.filepath = os.path.join(ARGS["out"], "preview.png")
        bpy.ops.render.render(write_still=True)
        say("drew the preview")
        for ob in extra:
            bpy.data.objects.remove(ob)
