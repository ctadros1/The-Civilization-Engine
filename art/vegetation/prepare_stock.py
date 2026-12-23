"""Derive small stock indicators from the licensed fir meshes in prepare.py."""
import hashlib

import bmesh
import bpy
import numpy as np


def prepare_stock_mesh(tree, variant, folder):
    mesh = tree.data.copy()
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bm.verts.ensure_lookup_table()
    if variant == 'a':
        # One complete, bark-mapped limb from the source's LOD2 mesh.
        keep = {bm.verts[0]}
        stack = list(keep)
        while stack:
            v = stack.pop()
            for e in v.link_edges:
                neighbour = e.other_vert(v)
                if neighbour not in keep:
                    keep.add(neighbour)
                    stack.append(neighbour)
        if not all(tree.data.materials[f.material_index].name == 'fir_tree_01_bark'
                   for v in keep for f in v.link_faces):
            raise ValueError('Expected the scanned bark limb on FirA')
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if v not in keep], context='VERTS')
        vertices = list(bm.verts)
        xyz = np.array([v.co[:] for v in vertices])
        centred = xyz - xyz.mean(axis=0)
        _, _, axes = np.linalg.svd(centred, full_matrices=False)
        if np.linalg.det(axes) < 0:
            axes[2] *= -1
        flat = centred @ axes.T
        flat[:, 2] -= flat[:, 2].min()
        for v, point in zip(vertices, flat, strict=True):
            v.co = point
        name = 'FallenLimb'
    else:
        # Retain the fir's upper leader and crown. The bare length below the
        # first foliage shows the standing stem instead of planting a clipped bush.
        top = max(v.co.z for v in bm.verts)
        crown = top - 2.5
        base = crown - 1.2
        trunk = tree.data.materials.find('fir_tree_01_trunk_b')
        if trunk < 0:
            raise ValueError('Missing fir leader material')
        cut = bmesh.ops.bisect_plane(bm, geom=list(bm.verts) + list(bm.edges) + list(bm.faces),
                                    plane_co=(0, 0, base), plane_no=(0, 0, 1), clear_inner=True)
        ring = [v.co[:] for v in cut['geom_cut'] if isinstance(v, bmesh.types.BMVert)
                and any(f.material_index == trunk for f in v.link_faces)]
        if len(ring) < 3:
            raise ValueError('Missing leader cross-section')
        centre = np.mean(ring, axis=0)
        # Keep complete foliage cards and branch islands above the crown cut.
        # A cut through a card would leave a straight, exposed alpha edge.
        seen = set()
        discard = []
        for seed in bm.verts:
            if seed in seen:
                continue
            island, stack = [], [seed]
            seen.add(seed)
            while stack:
                v = stack.pop()
                island.append(v)
                for edge in v.link_edges:
                    neighbour = edge.other_vert(v)
                    if neighbour not in seen:
                        seen.add(neighbour)
                        stack.append(neighbour)
            if min(v.co.z for v in island) < crown and not any(
                    f.material_index == trunk for v in island for f in v.link_faces):
                discard.extend(island)
        bmesh.ops.delete(bm, geom=discard, context='VERTS')
        for v in bm.verts:
            v.co.x = (v.co.x - centre[0]) * .64
            v.co.y = (v.co.y - centre[1]) * .64
            v.co.z = (v.co.z - base) * .80 - .10
        name = 'StandingStem'
    bm.normal_update()
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    bpy.ops.object.select_all(action='DESELECT')
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    # Prune unused slots so the FBX and Unreal agree on material indices.
    bpy.ops.object.material_slot_remove_unused()
    path = folder / (name + '.fbx')
    bpy.ops.export_scene.fbx(filepath=str(path), use_selection=True, object_types={'MESH'},
        axis_forward='X', axis_up='Z', apply_unit_scale=True, bake_anim=False,
        mesh_smooth_type='FACE', colors_type='LINEAR', prioritize_active_color=True)
    mesh.calc_loop_triangles()
    return {
        'name': name,
        'file': path.name,
        'source_object': tree.name,
        'triangles': len(mesh.loop_triangles),
        'dimensions_m': list(obj.dimensions),
        'materials': [material.name for material in mesh.materials],
        'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
    }
