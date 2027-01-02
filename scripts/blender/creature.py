# creature.py - the soft shapes an animal is made of, beside hos_model.py's (docs/design/blender-models.md): a body grown
# together from balls along its bones, and feathers laid over it, each pointing the way they grow.
#
# An animal is written standing square on its feet, its face to MINUS Y like every model's front. What bends is not said
# here: data/livestock/bodies.ron has its bones, and the game binds each corner to the ones it is near.

import math
import random

import bmesh
import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree


def _take(m, mesh, name):
    o = bpy.data.objects.new(name, mesh)
    m.scene.collection.objects.link(o)
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    return o


def grown(m, surface, limbs, voxel, smooth=6, triangles=1500, squash=None):
    """One skin round `limbs`, each ((x, y, z), radius, (x, y, z), radius): a ball at each end and as many between as it
    takes. `squash(point)` moves the corners of the finished skin. Gives the part and a tree to lay things on it."""
    bm = bmesh.new()
    for a, ra, b, rb in limbs:
        a, b = Vector(a), Vector(b)
        steps = max(1, int(math.ceil((b - a).length / (0.35 * max(0.25 * voxel, min(ra, rb))))))
        for k in range(steps + 1):
            t = k / steps
            r = ra + (rb - ra) * t
            at = a.lerp(b, t)
            made = bmesh.ops.create_icosphere(bm, subdivisions=3, radius=r)
            bmesh.ops.translate(bm, verts=made["verts"], vec=at)
    mesh = bpy.data.meshes.new("grown")
    bm.to_mesh(mesh)
    bm.free()
    o = _take(m, mesh, "grown")
    r = o.modifiers.new("one", "REMESH")
    r.mode, r.voxel_size, r.adaptivity = "VOXEL", voxel, 0.0
    bpy.ops.object.modifier_apply(modifier="one")
    s = o.modifiers.new("soft", "SMOOTH")
    s.factor, s.iterations = 0.5, smooth
    bpy.ops.object.modifier_apply(modifier="soft")
    if squash:
        for v in o.data.vertices:
            v.co = Vector(squash(v.co.copy()))
    tree = BVHTree.FromPolygons([v.co.copy() for v in o.data.vertices], [tuple(p.vertices) for p in o.data.polygons])
    area = sum(p.area for p in o.data.polygons)
    points = [(p.center.copy(), p.normal.copy(), p.area) for p in o.data.polygons]
    faces = sum(len(p.vertices) - 2 for p in o.data.polygons)
    d = o.modifiers.new("fewer", "DECIMATE")
    d.ratio = min(1.0, triangles / faces)
    bpy.ops.object.modifier_apply(modifier="fewer")
    return m._finish(surface), Skin(tree, points, area)


class Skin:
    """The whole skin, as it was before it had fewer corners."""

    def __init__(self, tree, points, area):
        self.tree, self.points, self.area = tree, points, area

    def on(self, p):
        """The nearest spot of the skin to `p`, and which way it faces."""
        at, normal, _, _ = self.tree.find_nearest(Vector(p))
        return at, normal


def _feather(verts, faces, at, along, up, long, wide, lift, cup=0.18, droop=0.0, fine=False, back=False, hair=False):
    """One feather from its root `at`, `long` the way `along`, its face to `up`: pointed at the root, round at the tip. A lock
    of `hair` is wide at the root and runs to a point."""
    along = (along - up * along.dot(up)).normalized()
    side = up.cross(along).normalized()
    rows = ((0.0, 0.30), (0.34, 0.85), (0.68, 1.0), (0.90, 0.62)) if fine else ((0.0, 0.45), (0.55, 1.0), (0.86, 0.66))
    if hair:
        rows = ((0.0, 0.8), (0.45, 1.0), (0.8, 0.42))
    first = len(verts)
    for t, w in rows:
        mid = at + along * (long * t) + up * (long * (lift * t - droop * t * t))
        half = 0.5 * wide * w
        verts += [mid - side * half, mid + up * (cup * half), mid + side * half]
    verts.append(at + along * long + up * (long * (lift - droop)))
    n = len(rows)
    own = []
    for r in range(n - 1):
        a = first + 3 * r
        own += [(a, a + 1, a + 4, a + 3), (a + 1, a + 2, a + 5, a + 4)]
    a, tip = first + 3 * (n - 1), first + 3 * n
    own += [(a, a + 1, tip), (a + 1, a + 2, tip)]
    faces += own
    if back:
        # A feather seen from both sides: its back a hair's breadth under it.
        shift = len(verts) - first
        verts += [v - up * 0.0006 for v in verts[first:]]
        faces += [tuple(i + shift for i in reversed(f)) for f in own]


class Plumage:
    """Feathers, gathered by their colour and laid as one part a colour."""

    def __init__(self, m, seed=1):
        self.m, self.dice, self.by = m, random.Random(seed), {}

    def one(self, surface, at, along, up, long, wide, lift=0.0, **how):
        verts, faces = self.by.setdefault(surface, ([], []))
        _feather(verts, faces, Vector(at), Vector(along), Vector(up).normalized(), long, wide, lift, **how)

    def over(self, skin, kind, wide=1.75, lift=0.20, **how):
        """Feathers all over `skin`. `kind(point, normal)` says what grows there: None, or (surface, spacing, length, way).
        The roots keep `spacing` apart, and each tip lies over the roots behind it."""
        spots = skin.points[:]
        self.dice.shuffle(spots)
        kept = []
        cell = 0.02
        grid = {}
        for at, normal, _ in spots:
            what = kind(at, normal)
            if not what:
                continue
            surface, apart, long, way = what
            key = tuple(int(math.floor(c / cell)) for c in at)
            reach = int(math.ceil(apart / cell))
            near = (q for dx in range(-reach, reach + 1) for dy in range(-reach, reach + 1) for dz in range(-reach, reach + 1)
                    for q in grid.get((key[0] + dx, key[1] + dy, key[2] + dz), ()))
            if any((q - at).length < apart for q in near):
                continue
            grid.setdefault(key, []).append(at)
            kept.append(at)
            way = Vector(way) + Vector([self.dice.uniform(-0.16, 0.16) for _ in range(3)])
            self.one(surface, at - normal * 0.0015, way, normal, long * self.dice.uniform(0.9, 1.12), apart * wide, lift, droop=0.10, **how)
        return len(kept)

    def done(self):
        for surface, (verts, faces) in self.by.items():
            mesh = bpy.data.meshes.new("feathers")
            mesh.from_pydata(verts, [], faces)
            o = _take(self.m, mesh, "feathers")
            assert o.type == "MESH"
            self.m._finish(surface)


def patched(m, o, where):
    """Colour the part `o` face by face: `where(point, normal)` names a surface, or None to leave the part's own."""
    slots = {}
    for p in o.data.polygons:
        surface = where(p.center, p.normal)
        if surface is None:
            continue
        if surface not in slots:
            slots[surface] = len(o.data.materials)
            o.data.materials.append(m.mats[surface] if surface in m.mats else m.surface(surface))
        p.material_index = slots[surface]


def horn(m, surface, points, radii, sides=9):
    """A horn through `points`, as thick at each as `radii` says, closed at its end."""
    pts = [Vector(p) for p in points]
    verts, faces = [], []
    up = Vector((1, 0, 0))
    for k, (p, r) in enumerate(zip(pts, radii)):
        along = (pts[min(k + 1, len(pts) - 1)] - pts[max(k - 1, 0)]).normalized()
        up = (up - along * up.dot(along)).normalized()
        side = along.cross(up)
        verts += [p + (up * math.cos(a) + side * math.sin(a)) * r for a in (2 * math.pi * i / sides for i in range(sides))]
    for k in range(len(pts) - 1):
        a, b = k * sides, (k + 1) * sides
        faces += [(a + i, a + (i + 1) % sides, b + (i + 1) % sides, b + i) for i in range(sides)]
    faces += [tuple(range(len(verts) - sides, len(verts))), tuple(reversed(range(sides)))]
    mesh = bpy.data.meshes.new("horn")
    mesh.from_pydata(verts, [], faces)
    _take(m, mesh, "horn")
    return m._finish(surface)


def fleece(m, surface, limbs, voxel, triangles, deep=0.016, lock=0.045, seed=3):
    """A woolly skin round `limbs`: grown as any other, then in locks `lock` across that stand out by `deep`."""
    from mathutils import noise
    shift = Vector((seed * 7.1, seed * 3.3, seed * 5.7))

    def woolly(tree, v, n):
        # Cells of a noise (F1) make round locks with creases between them; a broad one makes the coat uneven.
        near = noise.voronoi((v + shift) / lock)[0][0]
        broad = noise.noise((v + shift) / (4.0 * lock))
        return v + n * (deep * (0.9 - 1.5 * near) + 0.5 * deep * broad)

    o, skin = grown(m, surface, limbs, voxel, 4, 10 ** 9)
    me = o.data
    normals = [v.normal.copy() for v in me.vertices]
    for v, n in zip(me.vertices, normals):
        v.co = woolly(skin.tree, v.co.copy(), n)
    me.update()
    bpy.context.view_layer.objects.active = o
    o.select_set(True)
    faces = sum(len(p.vertices) - 2 for p in me.polygons)
    d = o.modifiers.new("fewer", "DECIMATE")
    d.ratio = min(1.0, triangles / faces)
    bpy.ops.object.modifier_apply(modifier="fewer")
    bpy.ops.object.shade_smooth()
    o.select_set(False)
    return o, skin
