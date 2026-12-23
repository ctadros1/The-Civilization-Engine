"""Import the Blender kit and compile its materials; no Python in the cooked game."""
import unreal
import hashlib
import json
import math
import runpy
from pathlib import Path

assets = unreal.AssetToolsHelpers.get_asset_tools()
library = unreal.EditorAssetLibrary

def material(name, color, emissive=False):
    path = '/Game/Kit/' + name
    mat = unreal.load_asset(path)
    if not mat:
        mat = assets.create_asset(name, '/Game/Kit', unreal.Material, unreal.MaterialFactoryNew())
    version = '4'
    crowd = name in ('CitizenMaterial', 'HeadMaterial', 'LimbMaterial')
    if crowd:
        crowd_code = Path(__file__).with_name('crowd_colour.hlsl').read_text()
        if name != 'CitizenMaterial':
            crowd_code = Path(__file__).with_name('resident_skin.hlsl').read_text() + crowd_code
        crowd_code = '#define TCE_' + name[:-8].upper() + ' 1\n' + crowd_code
        version = '1-' + hashlib.sha256(crowd_code.encode()).hexdigest()
    if name in ('PackedEarth', 'HearthFinish'):
        grain = Path(__file__).with_name('interior_grain.hlsl').read_text()
        if name == 'PackedEarth':
            grain = '#define TCE_EARTH_FLOOR 1\n' + grain
        version = '1-' + hashlib.sha256(grain.encode()).hexdigest()
    if name == 'LoadMaterial':
        surface_code = Path(__file__).with_name('load_surface.hlsl').read_text()
        version = '3-' + hashlib.sha256(surface_code.encode()).hexdigest()
    if name == 'CropMaterial':
        canopy = Path(__file__).with_name('crop_canopy.hlsl').read_text()
        motion_code = Path(__file__).with_name('crop_wind.hlsl').read_text()
        version = '12-' + hashlib.sha256((canopy + motion_code).encode()).hexdigest()
    if name == 'FibreMaterial':
        weave = Path(__file__).with_name('cloth_surface.hlsl').read_text()
        hem_code = Path(__file__).with_name('tunic_hem.hlsl').read_text()
        version = '7-' + hashlib.sha256((weave + hem_code).encode()).hexdigest()
    if name == 'HandMaterial':
        grip = Path(__file__).with_name('resident_grip.hlsl').read_text()
        skin = Path(__file__).with_name('resident_skin.hlsl').read_text()
        skin += Path(__file__).with_name('hand_surface.hlsl').read_text()
        version = '3-' + hashlib.sha256((grip + skin).encode()).hexdigest()
    if name == 'PortraitMaterial':
        lids = Path(__file__).with_name('resident_lids.hlsl').read_text()
        portrait = lids + Path(__file__).with_name('resident_skin.hlsl').read_text()
        portrait += Path(__file__).with_name('resident_hair.hlsl').read_text()
        shape = lids + Path(__file__).with_name('resident_shape.hlsl').read_text()
        version = '11-' + hashlib.sha256((portrait + shape).encode()).hexdigest()
    if str(library.get_metadata_tag(mat, 'TCE.MaterialVersion')) != version:
        # Reconnect outputs without deleting rooted expressions in a loaded UE 5.8 material.
        node = unreal.MaterialEditingLibrary.create_material_expression(mat, unreal.MaterialExpressionConstant3Vector)
        node.set_editor_property('constant', unreal.LinearColor(*color))
        base = node
        unreal.MaterialEditingLibrary.connect_material_property(node, '', unreal.MaterialProperty.MP_BASE_COLOR)
        if name in ('Ground', 'Soil', 'ThatchMaterial', 'EarthWallMaterial', 'TimberMaterial', 'Water'):
            noise = unreal.MaterialEditingLibrary.create_material_expression(mat, unreal.MaterialExpressionNoise)
            noise.set_editor_property('scale', .001 if name == 'Ground' else .025)
            noise.set_editor_property('levels', 2)
            noise.set_editor_property('quality', 1)
            noise.set_editor_property('output_min', 0)
            noise.set_editor_property('output_max', 1)
            dark = unreal.MaterialEditingLibrary.create_material_expression(mat, unreal.MaterialExpressionConstant3Vector)
            dark.set_editor_property('constant', unreal.LinearColor(*(c*.6 for c in color[:3]), 1))
            blend = unreal.MaterialEditingLibrary.create_material_expression(mat, unreal.MaterialExpressionLinearInterpolate)
            unreal.MaterialEditingLibrary.connect_material_expressions(dark, '', blend, 'A')
            unreal.MaterialEditingLibrary.connect_material_expressions(node, '', blend, 'B')
            unreal.MaterialEditingLibrary.connect_material_expressions(noise, '', blend, 'Alpha')
            unreal.MaterialEditingLibrary.connect_material_property(blend, '', unreal.MaterialProperty.MP_BASE_COLOR)
            base = blend
        if not emissive:
            def expression(kind, **props):
                result = unreal.MaterialEditingLibrary.create_material_expression(mat, kind)
                for key, value in props.items(): result.set_editor_property(key, value)
                return result
            def link(a, b, pin):
                if not unreal.MaterialEditingLibrary.connect_material_expressions(a, '', b, pin):
                    raise RuntimeError('Material connection failed: '+name+' / '+pin)
            if crowd:
                base = expression(unreal.MaterialExpressionCustom,code=crowd_code,
                                  output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                nodes = {'Pigment': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                data_index=0)}
                if name == 'HeadMaterial':
                    nodes['Grey'] = expression(unreal.MaterialExpressionPerInstanceCustomData,
                                               data_index=1)
                if name == 'LimbMaterial':
                    nodes['SleeveDye'] = expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                    data_index=1, const_default_value=-1.0)
                nodes['Rest'] = expression(unreal.MaterialExpressionPreSkinnedPosition)
                inputs = []
                for pin in nodes:
                    item = unreal.CustomInput()
                    item.set_editor_property('input_name',pin)
                    inputs.append(item)
                base.set_editor_property('inputs',inputs)
                for pin, source in nodes.items():
                    varying = expression(unreal.MaterialExpressionVertexInterpolator)
                    link(source,varying,'')
                    link(varying,base,pin)
            if name == 'LoadMaterial':
                point = expression(unreal.MaterialExpressionVertexInterpolator)
                link(expression(unreal.MaterialExpressionPreSkinnedPosition),point,'')
                base = expression(unreal.MaterialExpressionCustom,code=surface_code,
                                  output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                pins = []
                for pin in ('Rest','Dye','Litres','Up','World','RegionUV'):
                    item = unreal.CustomInput()
                    item.set_editor_property('input_name',pin)
                    pins.append(item)
                base.set_editor_property('inputs',pins)
                link(point,base,'Rest')
                link(expression(unreal.MaterialExpressionTextureCoordinate),base,'RegionUV')
                link(expression(unreal.MaterialExpressionVertexColor),base,'Dye')
                for pin, node in [('Litres',expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                       data_index=0,const_default_value=0.)),
                                  ('Up',expression(unreal.MaterialExpressionVertexNormalWS))]:
                    interp = expression(unreal.MaterialExpressionVertexInterpolator)
                    link(node,interp,'')
                    link(interp,base,pin)
                link(expression(unreal.MaterialExpressionWorldPosition),base,'World')
                outputs = []
                for pin, kind in (('Normal',unreal.CustomMaterialOutputType.CMOT_FLOAT3),
                                  ('Roughness',unreal.CustomMaterialOutputType.CMOT_FLOAT1)):
                    item = unreal.CustomOutput()
                    item.set_editor_property('output_name',pin)
                    item.set_editor_property('output_type',kind)
                    outputs.append(item)
                base.set_editor_property('additional_outputs',outputs)
                mat.set_editor_property('tangent_space_normal',False)
                if not unreal.MaterialEditingLibrary.connect_material_property(
                        base,'Normal',unreal.MaterialProperty.MP_NORMAL):
                    raise RuntimeError('Could not connect load normal')
            if name in ('PackedEarth', 'HearthFinish'):
                tint = base
                if name == 'HearthFinish':
                    tint = expression(unreal.MaterialExpressionVertexColor)
                surface = expression(unreal.MaterialExpressionCustom, code=grain,
                                     output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                inputs = []
                room_pins = ('RoomXY', 'WallLimits', 'DoorXY') if name == 'PackedEarth' else ()
                for pin in ('Position', 'Tint') + room_pins:
                    item = unreal.CustomInput()
                    item.set_editor_property('input_name', pin)
                    inputs.append(item)
                surface.set_editor_property('inputs', inputs)
                link(expression(unreal.MaterialExpressionWorldPosition), surface, 'Position')
                link(tint, surface, 'Tint')
                for index, pin in enumerate(room_pins, 1):
                    link(expression(unreal.MaterialExpressionTextureCoordinate, coordinate_index=index), surface, pin)
                base = surface
            if name in ('FibreMaterial', 'PortraitMaterial', 'HandMaterial'):
                def with_history(current, index):
                    previous = expression(unreal.MaterialExpressionPerInstanceCustomData,
                                          data_index=index, const_default_value=0.0)
                    switch = expression(unreal.MaterialExpressionPreviousFrameSwitch)
                    link(current, switch, 'Current Frame')
                    link(previous, switch, 'Previous Frame')
                    return switch

                if name == 'FibreMaterial':
                    dye = expression(unreal.MaterialExpressionPerInstanceCustomData, data_index=0)
                    tint = expression(unreal.MaterialExpressionVertexInterpolator)
                    link(dye, tint, '')
                    warm = expression(unreal.MaterialExpressionConstant3Vector,
                                      constant=unreal.LinearColor(.49,.30,.15,1))
                    cloth = expression(unreal.MaterialExpressionLinearInterpolate)
                    link(base,cloth,'A'); link(warm,cloth,'B'); link(tint,cloth,'Alpha')
                    base=cloth
                    # Sleeves use their own UV interval and carry a local
                    # shoulder correction instead of the two hem angles.
                    hem = expression(unreal.MaterialExpressionCustom,
                                     code=hem_code,
                                     output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                    pins = {'Rest': expression(unreal.MaterialExpressionPreSkinnedPosition)}
                    pins['RegionUV'] = expression(unreal.MaterialExpressionTextureCoordinate)
                    # One layout for both instances. The sleeve reuses the
                    # first three channels for its shoulder correction.
                    motion = ('LeftLeg','RightLeg','LeftReach','LeftLift','RightReach','RightLift')
                    for index, pin in enumerate(motion, 1):
                        value = expression(unreal.MaterialExpressionPerInstanceCustomData,
                                           data_index=index, const_default_value=0.0)
                        pins[pin] = with_history(value, index + len(motion))
                    inputs = []
                    for pin in pins:
                        item = unreal.CustomInput()
                        item.set_editor_property('input_name',pin)
                        inputs.append(item)
                    hem.set_editor_property('inputs',inputs)
                    for pin, source in pins.items(): link(source,hem,pin)
                    world = expression(unreal.MaterialExpressionTransform,
                        transform_source_type=unreal.MaterialVectorCoordTransformSource.TRANSFORMSOURCE_INSTANCE,
                        transform_type=unreal.MaterialVectorCoordTransform.TRANSFORM_WORLD)
                    link(hem,world,'')
                    if not unreal.MaterialEditingLibrary.connect_material_property(world,'',unreal.MaterialProperty.MP_WORLD_POSITION_OFFSET):
                        raise RuntimeError('Could not connect tunic motion')
                    mat.set_editor_property('max_world_position_offset_displacement',28)
                shade=expression(unreal.MaterialExpressionVertexColor)
                shaded=expression(unreal.MaterialExpressionMultiply)
                link(base,shaded,'A'); link(shade,shaded,'B'); base=shaded
                if name in ('FibreMaterial', 'PortraitMaterial', 'HandMaterial'):
                    rest = expression(unreal.MaterialExpressionVertexInterpolator)
                    link(expression(unreal.MaterialExpressionPreSkinnedPosition), rest, '')
                    up = expression(unreal.MaterialExpressionVertexInterpolator)
                    if name == 'FibreMaterial':
                        link(expression(unreal.MaterialExpressionVertexNormalWS), up, '')
                    sources = {'Rest': rest, 'Up': up, 'World': expression(unreal.MaterialExpressionWorldPosition)}
                    if name == 'FibreMaterial':
                        code = weave
                        sources.update(Albedo=base, Tint=tint, Shade=shade,
                                       RegionUV=expression(unreal.MaterialExpressionTextureCoordinate))
                    elif name == 'HandMaterial':
                        code = skin
                        sources['Pigment'] = expression(unreal.MaterialExpressionVertexInterpolator)
                        link(expression(unreal.MaterialExpressionPerInstanceCustomData,
                                        data_index=4, const_default_value=0.0), sources['Pigment'], '')
                        sources.update(Albedo=base, RegionUV=expression(unreal.MaterialExpressionTextureCoordinate))
                    else:
                        code = 'float Lid = BlinkPose<0. ? -1.-BlinkPose : BlinkPose;\n' + portrait

                        sources['EyeView'] = expression(unreal.MaterialExpressionCameraVectorWS)
                        sources.update(Tint=base, RegionUV=expression(unreal.MaterialExpressionTextureCoordinate))
                        for index, pin in enumerate(('Pigment', 'Grey', 'Closed', 'Lid', 'Stubble',
                                                     'GazeY', 'GazeZ', 'OpenJaw', 'FaceKey', 'AgeFraction')):
                            # Keep eight pixel interpolants. A sleeper already has Lid=1.
                            # Shape only needs the vertex stage. Two more scalars would
                            # collide with TEXCOORD4 in the lightmap density pass.
                            if pin in ('Closed', 'FaceKey'):
                                continue
                            data = expression(unreal.MaterialExpressionPerInstanceCustomData,
                                              data_index=index, const_default_value=0.0)
                            if pin == 'GazeY':
                                # Each eye is a separate island. Apply vergence on
                                # its vertices, sharing one interpolator for both.
                                inward = expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                    data_index=10, const_default_value=0.0)
                                delta_eye = expression(unreal.MaterialExpressionCustom,
                                    code='return Across - sign(Position.y) * Inward;',
                                    output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT1)
                                eye_inputs = []
                                for label in ('Across', 'Position', 'Inward'):
                                    item = unreal.CustomInput()
                                    item.set_editor_property('input_name', label)
                                    eye_inputs.append(item)
                                delta_eye.set_editor_property('inputs', eye_inputs)
                                link(with_history(data, 12), delta_eye, 'Across')
                                link(expression(unreal.MaterialExpressionPreSkinnedPosition), delta_eye, 'Position')
                                link(with_history(inward, 15), delta_eye, 'Inward')
                                data = delta_eye
                            sources[pin] = expression(unreal.MaterialExpressionVertexInterpolator)
                            link(data, sources[pin], '')
                        morph = expression(unreal.MaterialExpressionCustom, code=shape,
                                           output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                        pins = {'Rest': expression(unreal.MaterialExpressionPreSkinnedPosition),
                                'RegionUV': sources['RegionUV'],
                                'Pigment': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                      data_index=0, const_default_value=0.0),
                                'Lid': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                  data_index=3, const_default_value=0.0),
                                'GazeZ': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                    data_index=6, const_default_value=0.0),
                                'OpenJaw': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                      data_index=7, const_default_value=0.0),
                                'FaceKey': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                       data_index=8, const_default_value=0.0),
                                'AgeFraction': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                           data_index=9, const_default_value=0.0)}
                        # Carry fast-changing lid coverage in the sign of the existing
                        # interpolant. The surface still receives the exact pose, even
                        # on the first open frame. The vertex path uses raw channels.
                        temporal = unreal.MaterialExpressionTemporalResponsivenessOutput
                        output = next((node for node in unreal.MaterialEditingLibrary.get_material_expressions(mat)
                                       if isinstance(node, temporal)), None)
                        if output is None:
                            output = expression(temporal)

                        def pair(code, a, b):
                            value = expression(unreal.MaterialExpressionCustom, code=code,
                                               output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT1)
                            inputs = []
                            for label in ('First', 'Second'):
                                item = unreal.CustomInput()
                                item.set_editor_property('input_name', label)
                                inputs.append(item)
                            value.set_editor_property('inputs', inputs)
                            link(a, value, 'First')
                            link(b, value, 'Second')
                            return value

                        active = pair('return abs(First-Second)>.035 ? -1.-First : First;',
                                      pins['Lid'], expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                              data_index=11, const_default_value=0.0))
                        link(active, sources['Lid'], '')
                        sources['BlinkPose'] = sources.pop('Lid')
                        response = pair('return First<0. && (Second.x>=2. || '
                                        '(Second.x>.69 && Second.x<1. && abs(Second.y-.5)>.75)) ? 1. : 0.;',
                                        sources['BlinkPose'], sources['RegionUV'])
                        link(response, output, '')
                        # The same per-eye vergence drives the moving lid rim.
                        pins['RestNormal'] = expression(unreal.MaterialExpressionPreSkinnedNormal)
                        pins['GazeY'] = delta_eye
                        for key, index in (('Lid',11), ('GazeZ',13), ('OpenJaw',14)):
                            pins[key] = with_history(pins[key], index)
                        for index, axis in enumerate(('HairWindX','HairWindY','HairWindZ'),11):
                            pins[axis] = expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                    data_index=index, const_default_value=0.0)
                        inputs = []
                        for pin in pins:
                            item = unreal.CustomInput()
                            item.set_editor_property('input_name', pin)
                            inputs.append(item)
                        morph.set_editor_property('inputs', inputs)
                        # Retain imported normals on the other portrait regions and
                        # limbs. Add the lower face correction in world space to
                        # the same vertex interpolator used by the skin shader.
                        change = unreal.CustomOutput()
                        change.set_editor_property('output_name', 'NormalDelta')
                        change.set_editor_property('output_type', unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                        morph.set_editor_property('additional_outputs', [change])
                        correction = expression(unreal.MaterialExpressionTransform,
                            transform_source_type=unreal.MaterialVectorCoordTransformSource.TRANSFORMSOURCE_INSTANCE,
                            transform_type=unreal.MaterialVectorCoordTransform.TRANSFORM_WORLD)
                        if not unreal.MaterialEditingLibrary.connect_material_expressions(
                                morph, 'NormalDelta', correction, ''):
                            raise RuntimeError('Could not connect resident cheek normals')
                        posed = expression(unreal.MaterialExpressionAdd)
                        link(expression(unreal.MaterialExpressionVertexNormalWS), posed, 'A')
                        link(correction, posed, 'B')
                        link(posed, up, '')
                        for pin, source in pins.items():
                            link(source, morph, pin)
                        delta = expression(unreal.MaterialExpressionTransform,
                            transform_source_type=unreal.MaterialVectorCoordTransformSource.TRANSFORMSOURCE_INSTANCE,
                            transform_type=unreal.MaterialVectorCoordTransform.TRANSFORM_WORLD)
                        link(morph, delta, '')
                        if not unreal.MaterialEditingLibrary.connect_material_property(
                                delta, '', unreal.MaterialProperty.MP_WORLD_POSITION_OFFSET):
                            raise RuntimeError('Could not connect portrait shape')
                        mat.set_editor_property('max_world_position_offset_displacement', 15)
                    surface = expression(unreal.MaterialExpressionCustom, code=code,
                                         output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                    inputs = []
                    for pin in sources:
                        item = unreal.CustomInput()
                        item.set_editor_property('input_name', pin)
                        inputs.append(item)
                    surface.set_editor_property('inputs', inputs)
                    outputs = []
                    pins = [('Normal', unreal.CustomMaterialOutputType.CMOT_FLOAT3),
                            ('Roughness', unreal.CustomMaterialOutputType.CMOT_FLOAT1)]
                    if name in ('PortraitMaterial', 'HandMaterial'):
                        pins.append(('Scatter', unreal.CustomMaterialOutputType.CMOT_FLOAT1))
                    for pin, kind in pins:
                        item = unreal.CustomOutput()
                        item.set_editor_property('output_name', pin)
                        item.set_editor_property('output_type', kind)
                        outputs.append(item)
                    surface.set_editor_property('additional_outputs', outputs)
                    for pin, source in sources.items():
                        link(source, surface, pin)
                    if name in ('PortraitMaterial', 'HandMaterial'):
                        # UE uses profile opacity as a scattering mask on opaque skin.
                        mat.set_editor_property('shading_model',
                                                unreal.MaterialShadingModel.MSM_SUBSURFACE_PROFILE)
                        if not unreal.MaterialEditingLibrary.connect_material_property(
                                surface, 'Scatter', unreal.MaterialProperty.MP_OPACITY):
                            raise RuntimeError('Could not connect resident skin profile')
                    mat.set_editor_property('tangent_space_normal', False)
                    if not unreal.MaterialEditingLibrary.connect_material_property(
                            surface, 'Normal', unreal.MaterialProperty.MP_NORMAL):
                        raise RuntimeError('Could not connect normals for '+name)
                    base = surface
                if name == 'HandMaterial':
                    curl = expression(unreal.MaterialExpressionCustom, code=grip,
                                      output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                    pins = {'Rest': expression(unreal.MaterialExpressionPreSkinnedPosition),
                            'RestNormal': expression(unreal.MaterialExpressionPreSkinnedNormal),
                            'RegionUV': expression(unreal.MaterialExpressionTextureCoordinate),
                            'WristX': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                 data_index=2, const_default_value=0.0),
                            'WristY': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                 data_index=3, const_default_value=0.0),
                            'Opposition': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                                     data_index=1, const_default_value=0.0),
                            'Grip': expression(unreal.MaterialExpressionPerInstanceCustomData,
                                               data_index=0, const_default_value=0.0)}
                    for index, pin in enumerate(('IndexCurl','MiddleCurl','RingCurl','LittleCurl'),5):
                        pins[pin] = expression(unreal.MaterialExpressionPerInstanceCustomData,
                                               data_index=index, const_default_value=0.0)
                    inputs = []
                    for pin in pins:
                        item = unreal.CustomInput()
                        item.set_editor_property('input_name', pin)
                        inputs.append(item)
                    curl.set_editor_property('inputs', inputs)
                    bent = unreal.CustomOutput()
                    bent.set_editor_property('output_name', 'BentNormal')
                    bent.set_editor_property('output_type', unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                    curl.set_editor_property('additional_outputs', [bent])
                    for pin, source in pins.items():
                        link(source, curl, pin)
                    offset = expression(unreal.MaterialExpressionTransform,
                        transform_source_type=unreal.MaterialVectorCoordTransformSource.TRANSFORMSOURCE_INSTANCE,
                        transform_type=unreal.MaterialVectorCoordTransform.TRANSFORM_WORLD)
                    link(curl, offset, '')
                    normal = expression(unreal.MaterialExpressionTransform,
                        transform_source_type=unreal.MaterialVectorCoordTransformSource.TRANSFORMSOURCE_INSTANCE,
                        transform_type=unreal.MaterialVectorCoordTransform.TRANSFORM_WORLD)
                    if not unreal.MaterialEditingLibrary.connect_material_expressions(
                            curl, 'BentNormal', normal, ''):
                        raise RuntimeError('Could not connect posed hand normals')
                    link(normal, up, '')
                    if not unreal.MaterialEditingLibrary.connect_material_property(
                            offset, '', unreal.MaterialProperty.MP_WORLD_POSITION_OFFSET):
                        raise RuntimeError('Could not connect finger motion')
                    mat.set_editor_property('max_world_position_offset_displacement', 10)
            if name in ('TimberMaterial','ThatchMaterial','EarthWallMaterial','StoneMaterial','BrickMaterial','TileMaterial'):
                loss = expression(unreal.MaterialExpressionPerInstanceCustomData, data_index=0, const_default_value=0.0)
                pixel = expression(unreal.MaterialExpressionVertexInterpolator)
                link(loss, pixel, '')
                worn = expression(unreal.MaterialExpressionConstant3Vector, constant=unreal.LinearColor(.13,.12,.095,1))
                age = expression(unreal.MaterialExpressionLinearInterpolate)
                link(base, age, 'A'); link(worn, age, 'B'); link(pixel, age, 'Alpha')
                base = age
            if name == 'CropMaterial':
                ripe = expression(unreal.MaterialExpressionPerInstanceCustomData, data_index=0, const_default_value=0.0)
                pixel = expression(unreal.MaterialExpressionVertexInterpolator); link(ripe,pixel,'')
                gold = expression(unreal.MaterialExpressionConstant3Vector, constant=unreal.LinearColor(.55,.34,.07,1))
                water = expression(unreal.MaterialExpressionPerInstanceCustomData, data_index=2, const_default_value=1.0)
                supply = expression(unreal.MaterialExpressionVertexInterpolator); link(water,supply,'')
                dry_leaf = expression(unreal.MaterialExpressionConstant3Vector, constant=unreal.LinearColor(.25,.225,.075,1))
                leaf = expression(unreal.MaterialExpressionLinearInterpolate)
                link(dry_leaf,leaf,'A'); link(base,leaf,'B'); link(supply,leaf,'Alpha')
                crop = expression(unreal.MaterialExpressionLinearInterpolate)
                link(leaf,crop,'A'); link(gold,crop,'B'); link(pixel,crop,'Alpha'); base=crop
                shade = expression(unreal.MaterialExpressionVertexColor)
                shaded = expression(unreal.MaterialExpressionMultiply)
                link(base,shaded,'A'); link(shade,shaded,'B'); base=shaded
                variation = expression(unreal.MaterialExpressionCustom, code=canopy,
                                       output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                position = expression(unreal.MaterialExpressionWorldPosition)
                inputs = []
                for pin in ('Position','Albedo','Margin','Supply'):
                    item = unreal.CustomInput()
                    item.set_editor_property('input_name',pin)
                    inputs.append(item)
                variation.set_editor_property('inputs',inputs)
                link(position,variation,'Position')
                link(base,variation,'Albedo')
                margin = expression(unreal.MaterialExpressionPerInstanceCustomData, data_index=12, const_default_value=0.)
                rim = expression(unreal.MaterialExpressionVertexInterpolator)
                link(margin,rim,'')
                link(rim,variation,'Margin')
                link(supply,variation,'Supply')
                base=variation
                # Backlit leaves transmit their water- and maturity-dependent colour.
                mat.set_editor_property('shading_model', unreal.MaterialShadingModel.MSM_TWO_SIDED_FOLIAGE)
                mat.set_editor_property('two_sided', True)
                # The static material serves the cut stalks. The live crop
                # instance supplies the stronger transmission of intact leaves.
                light = expression(unreal.MaterialExpressionScalarParameter,
                                   parameter_name='CropTransmission', default_value=.12)
                transmission = expression(unreal.MaterialExpressionMultiply)
                link(base,transmission,'A')
                link(light,transmission,'B')
                if not unreal.MaterialEditingLibrary.connect_material_property(
                        transmission,'',unreal.MaterialProperty.MP_SUBSURFACE_COLOR):
                    raise RuntimeError('Could not connect crop transmission')
                wind = expression(unreal.MaterialExpressionVectorParameter, parameter_name='CropWind',
                                  default_value=unreal.LinearColor(0,0,0,0))
                height_scale = expression(unreal.MaterialExpressionPerInstanceCustomData, data_index=3, const_default_value=1.0)
                motion = expression(unreal.MaterialExpressionCustom,
                                    code=motion_code,
                                    output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
                pins = {'Wind': wind, 'HeightScale': height_scale, 'Position': position, 'Margin': margin,
                        'Rest': expression(unreal.MaterialExpressionPreSkinnedPosition),
                        'Camera': expression(unreal.MaterialExpressionCameraPositionWS),
                        'Time': expression(unreal.MaterialExpressionTime)}
                for index in range(8):
                    key = 'CropContact' + str(index)
                    pins[key] = expression(unreal.MaterialExpressionVectorParameter, parameter_name=key,
                                           default_value=unreal.LinearColor(0,0,0,0))
                for index, pin in enumerate(('Hsw','Hs','Hse','Hw','He','Hnw','Hn','Hne'),4):
                    pins[pin] = expression(unreal.MaterialExpressionPerInstanceCustomData,
                                           data_index=index, const_default_value=0.0)
                inputs = []
                for pin in pins:
                    item = unreal.CustomInput(); item.set_editor_property('input_name',pin); inputs.append(item)
                motion.set_editor_property('inputs',inputs)
                for pin, source in pins.items(): link(source,motion,pin)
                if not unreal.MaterialEditingLibrary.connect_material_property(motion,'',unreal.MaterialProperty.MP_WORLD_POSITION_OFFSET):
                    raise RuntimeError('Could not connect crop wind to vertex displacement')
                mat.set_editor_property('max_world_position_offset_displacement',42)
            if name in ('Ground','GrassMaterial'):
                season = expression(unreal.MaterialExpressionScalarParameter, parameter_name='Dormancy', default_value=0.0)
                dry = expression(unreal.MaterialExpressionConstant3Vector, constant=unreal.LinearColor(.28,.22,.09,1))
                tint = expression(unreal.MaterialExpressionLinearInterpolate)
                link(base,tint,'A'); link(dry,tint,'B'); link(season,tint,'Alpha'); base=tint
            if name in ('Ground','Soil','GrassMaterial','ThatchMaterial','TileMaterial'):
                snow = expression(unreal.MaterialExpressionScalarParameter, parameter_name='SnowLine', default_value=1e10)
                position = expression(unreal.MaterialExpressionWorldPosition)
                z = expression(unreal.MaterialExpressionComponentMask, r=False,g=False,b=True,a=False); link(position,z,'')
                above = expression(unreal.MaterialExpressionSubtract); link(z,above,'A'); link(snow,above,'B')
                sharp = expression(unreal.MaterialExpressionClamp); link(above,sharp,'')
                normal = expression(unreal.MaterialExpressionPixelNormalWS)
                nz = expression(unreal.MaterialExpressionComponentMask,r=False,g=False,b=True,a=False); link(normal,nz,'')
                up = expression(unreal.MaterialExpressionClamp); link(nz,up,'')
                mask = expression(unreal.MaterialExpressionMultiply); link(up,mask,'A'); link(sharp,mask,'B')
                white = expression(unreal.MaterialExpressionConstant3Vector,constant=unreal.LinearColor(.82,.86,.9,1))
                cover = expression(unreal.MaterialExpressionLinearInterpolate)
                link(base,cover,'A'); link(white,cover,'B'); link(mask,cover,'Alpha'); base=cover
            unreal.MaterialEditingLibrary.connect_material_property(base,'',unreal.MaterialProperty.MP_BASE_COLOR)
        if emissive:
            unreal.MaterialEditingLibrary.connect_material_property(node, '', unreal.MaterialProperty.MP_EMISSIVE_COLOR)
        if name in ('FibreMaterial', 'PortraitMaterial', 'HandMaterial', 'LoadMaterial'):
            if not unreal.MaterialEditingLibrary.connect_material_property(
                    base, 'Roughness', unreal.MaterialProperty.MP_ROUGHNESS):
                raise RuntimeError('Could not connect roughness for '+name)
        else:
            rough = unreal.MaterialEditingLibrary.create_material_expression(mat, unreal.MaterialExpressionConstant)
            rough.set_editor_property('r', .18 if name == 'Water' else .9)
            unreal.MaterialEditingLibrary.connect_material_property(rough, '', unreal.MaterialProperty.MP_ROUGHNESS)
        unreal.MaterialEditingLibrary.recompile_material(mat)
        library.set_metadata_tag(mat, 'TCE.MaterialVersion', version)
        library.save_loaded_asset(mat)
    flags = ['used_with_instanced_static_meshes', 'used_with_nanite']
    if name in ('Ground', 'ThatchMaterial'):
        flags.append('two_sided')
    missing = [flag for flag in flags if not mat.get_editor_property(flag)]
    if missing:
        for flag in missing:
            mat.set_editor_property(flag, True)
        unreal.MaterialEditingLibrary.recompile_material(mat)
        library.save_loaded_asset(mat)
    return mat

def configure_nanite(mesh, preserve=False):
    settings = mesh.get_editor_property('nanite_settings')
    area = unreal.NaniteShapePreservation.PRESERVE_AREA
    if settings.get_editor_property('enabled') and (
            not preserve or settings.get_editor_property('shape_preservation') == area):
        return
    settings.set_editor_property('enabled', True)
    if preserve:
        settings.set_editor_property('shape_preservation', area)
    mesh.set_editor_property('nanite_settings', settings)

for name, source, color in [
    ('Timber', 'Cylinder', (.17,.08,.035,1)),
    ('EarthWall', 'Cube', (.48,.31,.16,1)),
    ('Thatch', 'Cone', (.39,.27,.07,1)),
    ('Citizen', 'Cylinder', (.22,.32,.44,1)),
    ('Grass', 'Cone', (.12,.20,.055,1)),
    ('Head', 'Sphere', (.52,.34,.21,1)),
    ('Limb', 'Cylinder', (.29,.18,.10,1)),
]:
    path = '/Game/Kit/' + name
    mesh = unreal.load_asset(path)
    if not mesh:
        mesh = library.duplicate_asset('/Engine/BasicShapes/' + source, path)
    if not mesh:
        raise RuntimeError('Could not create kit mesh: ' + name)
    mat = material(name + 'Material', color)
    if mesh.get_material(0) != mat:
        mesh.set_material(0, mat)
    if name != 'Citizen':
        configure_nanite(mesh)
    library.save_loaded_asset(mesh)

material('Ground', (.20,.28,.105,1))
material('Soil', (.19,.115,.055,1))
material('PackedEarth', (.148,.087,.043,1))
material('HearthFinish', (.16,.14,.12,1))
runpy.run_path(str(Path(__file__).with_name('build_water.py')))
material('StoneMaterial', (.22,.20,.17,1))
material('BrickMaterial', (.39,.19,.095,1))
material('TileMaterial', (.40,.16,.065,1))
material('CropMaterial', (.12,.27,.045,1))
material('HearthGlow', (5,1.3,.12,1), emissive=True)
material('FibreMaterial', (.081,.142,.145,1))
material('PortraitMaterial', (1,1,1,1))
material('HandMaterial', (1,1,1,1))
material('LoadMaterial', (1,1,1,1))

kit_root=Path(__file__).resolve().parents[2] / 'art' / 'vernacular'
if (kit_root/'kit.json').exists():
    kit=json.loads((kit_root/'kit.json').read_text(encoding='utf-8'))
    residents={'CrowdHead':('HeadMaterial',100.,-50.),
               'CrowdBody':('CitizenMaterial',100.,-50.),
               'CrowdLimb':('LimbMaterial',100.,-50.),
               'Toolstone':('StoneMaterial',4.6,-2.3),
               'ResidentNeck':('PortraitMaterial',100.,-50.),
               'LooseHair':('PortraitMaterial',18.14,-4.92),
               'ResidentHead':('PortraitMaterial',25.0,-11.1),'WorkTunic':('FibreMaterial',68.1,-14.),
               'WorkSleeve':('FibreMaterial',30.2,-23.9),
               'LeftFoot':('PortraitMaterial',10.8,-5.),'RightFoot':('PortraitMaterial',10.8,-5.),
               'LeftHand':('PortraitMaterial',18.,-6.8),'RightHand':('PortraitMaterial',18.,-6.8),
               'UpperLimb':('PortraitMaterial',120.,-60.),'LowerLimb':('PortraitMaterial',112.,-60.)}
    for name in ('WaterSkin','WrappedLoad','SplitWood','ReedBundle'):
        residents[name]=('LoadMaterial',100.,-50.)
    for name in residents:
        kit['modules'].append({'name':name,'file':'export/'+name+'.fbx'})
    for entry in kit['modules']:
        source=kit_root/entry['file']
        roof_normals=entry['name'] in ('ThatchCone','ThatchWedge')
        head_normals=entry['name'] in ('ResidentHead','LooseHair')
        joints=entry['name'] in ('UpperLimb','LowerLimb')
        method='FbxFactory-head-normals-v1:' if head_normals else 'FbxFactory-v1:'
        if joints:
            method='FbxFactory-joint-normals-v1:'
        digest=('FbxFactory-roof-normals-v2:' if roof_normals else method)+hashlib.sha256(source.read_bytes()).hexdigest()
        destination='/Game/Kit/'+entry['name']
        mesh=unreal.load_asset(destination)
        if not mesh or str(library.get_metadata_tag(mesh,'TCE.SourceSHA256')) != digest:
            task=unreal.AssetImportTask()
            task.filename=str(source)
            task.destination_path='/Game/Kit'
            task.destination_name=entry['name']
            task.automated=True
            task.replace_existing=True
            task.save=True
            task.factory=unreal.FbxFactory()
            options=unreal.FbxImportUI()
            options.import_mesh=True
            options.import_materials=False
            options.import_textures=False
            options.mesh_type_to_import=unreal.FBXImportType.FBXIT_STATIC_MESH
            options.static_mesh_import_data.combine_meshes=True
            options.static_mesh_import_data.auto_generate_collision=False
            options.static_mesh_import_data.vertex_color_import_option=unreal.VertexColorImportOption.REPLACE
            if roof_normals or head_normals or joints:
                options.static_mesh_import_data.normal_import_method=unreal.FBXNormalImportMethod.FBXNIM_IMPORT_NORMALS
            task.options=options
            assets.import_asset_tasks([task])
            mesh=unreal.load_asset(destination)
            if not mesh:
                raise RuntimeError('Kit import failed: '+entry['name'])
            library.set_metadata_tag(mesh,'TCE.SourceSHA256',digest)
        if entry['name']=='WattlePanel' or entry['name'] in residents:
            # Nanite drops entire rods on the far side of even a small workshop.
            # Only exposed weave is submitted. Keep these short-lived instances intact.
            settings=mesh.get_editor_property('nanite_settings')
            if settings.get_editor_property('enabled'):
                settings.set_editor_property('enabled', False)
                mesh.set_editor_property('nanite_settings', settings)
        else:
            configure_nanite(mesh, entry['name'].startswith('Crop'))
        for index,slot in enumerate(mesh.get_editor_property('static_materials')):
            name=str(slot.material_slot_name)
            if entry['name'] in residents and name!=residents[entry['name']][0]:
                raise RuntimeError('Unexpected resident material slot: '+name)
            mat=unreal.load_asset('/Game/Kit/'+name)
            if not mat:
                mat=unreal.load_asset('/Game/Kit/TimberMaterial')
            if mesh.get_material(index) != mat:
                mesh.set_material(index,mat)
        library.save_loaded_asset(mesh)
        bounds=mesh.get_bounding_box()
        extent=bounds.max-bounds.min
        # Roots occupy one-metre cells. Leaves can overhang into neighbouring cells.
        # Check each source stage's measured canopy extent and grounded pivot in cm.
        crop_extents={'CropSeedlings':(117.6,117.63,23.7),'CropLeafy':(131.1,131.18,82),
                      'CropClump':(131.1,131.18,99.24),'CropStubble':(96.14,96.70,14)}
        if entry['name'] in ('LeftFoot','RightFoot'):
            description=mesh.get_static_mesh_description(0)
            for i in range(description.get_vertex_instance_count()):
                index=unreal.VertexInstanceID()
                index.set_editor_property('id_value',i)
                tip=description.get_vertex_position(description.get_vertex_instance_vertex(index))
                if abs(tip.x-12.25)<.01 and abs(tip.z+4)<.01:
                    break
            else:
                raise RuntimeError('Missing tucked toe contact on '+entry['name'])
            if (abs(tip.y-(3.72 if entry['name']=='LeftFoot' else -3.72))>.01 or
                    abs(bounds.min.x+12.25)>.01 or extent.y>11.5 or abs(extent.x-24.5)>.01):
                raise RuntimeError('Wrong foot orientation or bounds: '+str(tip)+' '+str(extent))
        if entry['name']=='ThatchCrown':
            if (abs(bounds.max.z-9.9)>.2 or abs(bounds.min.z+46.6)>2 or
                    abs(extent.x-100)>4 or abs(extent.y-100)>4 or
                    mesh.get_material(0)!=unreal.load_asset('/Game/Kit/ThatchMaterial')):
                raise RuntimeError('Invalid fitted crown pivot, dimensions or material')
        if entry['name']=='ThatchWedge':
            # Baking FBX into Unreal mirrors the azimuth. Confirm the sign
            # assumed when a partial roof advances from one sector to the next.
            description=mesh.get_static_mesh_description(0)
            samples=set()
            cuts=set()
            for i in range(description.get_vertex_instance_count()):
                index=unreal.VertexInstanceID()
                index.set_editor_property('id_value',i)
                point=description.get_vertex_position(description.get_vertex_instance_vertex(index))
                uv=description.get_vertex_instance_uv(index,0)
                if abs(uv.y-1)>.00001 or math.hypot(point.x,point.y)<49:
                    continue
                azimuth=math.atan2(point.y,point.x)/math.tau
                # The two exposed radial cut faces use radius for U.
                # At either end of the eave their outermost corner is (.5,1).
                if abs(uv.x-.5)<.00001 and abs(point.z+50)<.001:
                    cuts.add(round(azimuth*512))
                    continue
                delta=azimuth+uv.x
                if abs(delta-round(delta))>.00001:
                    raise RuntimeError('Thatch wedge U does not run clockwise along the eave')
                corner=round(uv.x*512)
                # Check every contact point against ThatchEave.h after FBX import.
                phase=math.tau*corner/32
                bundle=.005*math.sin(phase)+.003*math.sin(3*phase)
                tips=math.sin(4*phase)*(.0028*math.sin(7*phase)+.0022*math.cos(9*phase)+.0018*math.sin(2*phase))
                drift=max(-.008,min(.008,bundle+tips))
                radius=50*(1-drift)
                theta=-math.tau*corner/512
                expected=(radius*math.cos(theta),radius*math.sin(theta),-50+100*drift)
                if math.dist((point.x,point.y,point.z),expected)>.01:
                    raise RuntimeError(f'Thatch wedge corner {corner} no longer matches ThatchEave.h')
                samples.add(corner)
            if samples!=set(range(33)) or cuts!={0,-32}:
                raise RuntimeError('Expected a 1/16 turn of thatch between two radial cuts')
            unreal.log('TCE_WEDGE_U_OK points=33 clockwise=1')
        if entry['name'] in ('LeftHand','RightHand'):
            # Check the actual imported vertices, including the lateral
            # reflection between Blender and Unreal. Bounds miss swapped hands.
            desc=mesh.get_static_mesh_description(0)
            sign=1 if entry['name']=='RightHand' else -1
            required={(1.7,-5.8*sign,2.4),(2.,0.,-.8),(2.,0.,-4.6)}
            for digit,z in enumerate((10.4,11.2,10.6,8.8)):
                y=round((digit*2-3)*1.08*sign,3)
                required.update(((1.8,y,z),(1.9,y,z-.5)))
            for i in range(desc.get_vertex_instance_count()):
                index=unreal.VertexInstanceID()
                index.set_editor_property('id_value',i)
                p=desc.get_vertex_position(desc.get_vertex_instance_vertex(index))
                required.discard((round(p.x,3),round(p.y,3),round(p.z,3)))
                if not required:
                    break
            if required:
                raise RuntimeError(f"Missing imported {entry['name']} contacts: {sorted(required)}")
            unreal.log('TCE_HAND_CONTACT_OK '+entry['name'])
        if entry['name'] in residents:
            _,height,pivot=residents[entry['name']]
            if abs(extent.z-height)>.5 or abs(bounds.min.z-pivot)>.5:
                raise RuntimeError('Resident scale/pivot mismatch: '+entry['name']+' '+str(extent))
            unreal.log('TCE_RESIDENT_OK '+entry['name']+' '+str(extent))
        elif entry['name'] in crop_extents:
            expected=crop_extents[entry['name']]
            if (any(abs(actual-wanted)>2 for actual,wanted in zip((extent.x,extent.y,extent.z),expected))
                    or abs(bounds.min.z)>1):
                raise RuntimeError('Crop stage scale/pivot mismatch: '+entry['name']+' '+str(extent))
        elif entry['name'] in ('EarthReturn','FlushInfill','FlushGable'):
            low=-100/3 if entry['name']=='FlushGable' else -50
            if (max(abs(n-100) for n in (extent.x,extent.y,extent.z))>.1 or
                    abs(bounds.min.z-low)>.1 or mesh.get_material(0)!=unreal.load_asset('/Game/Kit/EarthWallMaterial')):
                raise RuntimeError('Invalid infill profile, pivot or material: '+entry['name'])
        elif entry['name']=='ThatchFold':
            if (abs(extent.x-100)>4 or abs(extent.y-100)>.1 or abs(bounds.min.z+118)>1 or
                    abs(bounds.max.z-112)>4 or mesh.get_material(0)!=unreal.load_asset('/Game/Kit/ThatchMaterial')):
                raise RuntimeError('Invalid folded thatch profile or material')
        elif max(extent.x,extent.y,extent.z)<95 or max(extent.x,extent.y,extent.z)>106:
            raise RuntimeError('Kit module is not in centimetres: '+entry['name']+' '+str(extent))
    unreal.log('TCE_KIT_IMPORT_OK '+str(len(kit['modules'])))
if not unreal.load_asset('/Game/Kit/Ambient'):
    source = unreal.load_asset('/Engine/MapTemplates/Sky/DaylightAmbientCubemap')
    if not source:
        raise RuntimeError('Missing ambient cubemap in engine installation')
    ambient = assets.duplicate_asset('Ambient', '/Game/Kit', source)
    library.save_loaded_asset(ambient)
unreal.log('TCE_ASSETS_OK')
