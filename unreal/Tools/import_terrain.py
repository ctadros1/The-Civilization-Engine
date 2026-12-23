"""Compile shared CC0 terrain surfaces. Runtime data selects their appearance."""
import hashlib
import json
from pathlib import Path
import unreal

root = Path(__file__).resolve().parents[2]
source = root / 'art/terrain'
manifest = json.loads((source / 'manifest.json').read_text())
assets = unreal.AssetToolsHelpers.get_asset_tools()
library = unreal.EditorAssetLibrary
edit = unreal.MaterialEditingLibrary
destination = '/Game/Terrain'
textures = {}

for surface in manifest['surfaces']:
    for entry in surface['maps']:
        path = source / entry['file']
        if hashlib.sha256(path.read_bytes()).hexdigest() != entry['sha256']:
            raise RuntimeError('Terrain source checksum mismatch: ' + entry['file'])
        texture = unreal.load_asset(destination + '/' + path.stem)
        digest = 'terrain-texture-v1:' + entry['sha256']
        if not texture or str(library.get_metadata_tag(texture, 'TCE.SourceSHA256')) != digest:
            task = unreal.AssetImportTask()
            task.filename = str(path)
            task.destination_path = destination
            task.destination_name = path.stem
            task.automated = True
            task.replace_existing = True
            task.save = True
            assets.import_asset_tasks([task])
            texture = unreal.load_asset(destination + '/' + path.stem)
            if not texture:
                raise RuntimeError('Terrain import failed: ' + path.stem)
            texture.set_editor_property('srgb', entry['kind'] == 'Color')
            texture.set_editor_property('max_texture_size', 2048)
            if entry['kind'] == 'Normal':
                texture.set_editor_property('compression_settings', unreal.TextureCompressionSettings.TC_NORMALMAP)
                texture.set_editor_property('flip_green_channel', True)
            elif entry['kind'] == 'Roughness':
                texture.set_editor_property('compression_settings', unreal.TextureCompressionSettings.TC_MASKS)
            library.set_metadata_tag(texture, 'TCE.SourceSHA256', digest)
            library.save_loaded_asset(texture)
        textures[surface['name'] + entry['kind']] = texture

def build_surface(asset_name, shader_file, surfaces):
    code = (Path(__file__).parent / shader_file).read_text()
    marker = '// TCE_GROUND_PATCHES\n'
    if code.count(marker) != 1:
        raise RuntimeError('Missing shared ground sampler in ' + shader_file)
    code = code.replace(marker, Path(__file__).with_name('ground_patches.hlsl').read_text())
    snow_surface = asset_name in ('Ground', 'FieldSoil')
    if snow_surface:
        marker = '// TCE_GROUND_SNOW\n'
        if code.count(marker) != 1:
            raise RuntimeError('Missing shared snow surface in ' + shader_file)
        code = code.replace(marker, Path(__file__).with_name('ground_snow.hlsl').read_text())
    digest = hashlib.sha256((code + json.dumps(surfaces) + Path(__file__).read_text()).encode()).hexdigest()
    mat = unreal.load_asset(destination + '/' + asset_name)
    if not mat:
        mat = assets.create_asset(asset_name, destination, unreal.Material, unreal.MaterialFactoryNew())
    if str(library.get_metadata_tag(mat, 'TCE.SurfaceVersion')) == digest:
        return
    # Reconnect outputs; avoid deleting rooted expressions from a loaded UE 5.8 material.
    def expression(kind, **properties):
        node = edit.create_material_expression(mat, kind)
        for key, value in properties.items():
            node.set_editor_property(key, value)
        return node

    bound_textures = {surface['name'] + entry['kind']: textures[surface['name'] + entry['kind']]
                      for surface in surfaces for entry in surface['maps']}
    inputs = {name: expression(unreal.MaterialExpressionTextureObject, texture=texture,
                              sampler_type=unreal.MaterialSamplerType.SAMPLERTYPE_NORMAL if name.endswith('Normal') else
                              unreal.MaterialSamplerType.SAMPLERTYPE_COLOR if name.endswith('Color') else
                              unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
              for name, texture in bound_textures.items()}
    inputs['Position'] = expression(unreal.MaterialExpressionWorldPosition)
    inputs['CameraPosition'] = expression(unreal.MaterialExpressionCameraPositionWS)
    inputs['SurfaceNormal'] = expression(unreal.MaterialExpressionVertexNormalWS)
    parameters = [('SnowLine', 1e10)]
    if snow_surface:
        parameters.append(('ValleySnowMm', 0.0))
    if asset_name == 'DaubMaterial':
        parameters.extend([('SoilSaturation', 0.0), ('PrecipitationMm', 0.0), ('MeanTemperature', 0.0)])
        inputs['Wind'] = expression(unreal.MaterialExpressionVectorParameter, parameter_name='Wind')
        for index, name in enumerate(('Loss', 'FoundationCm')):
            data = expression(unreal.MaterialExpressionPerInstanceCustomData, data_index=index)
            inputs[name] = expression(unreal.MaterialExpressionVertexInterpolator)
            if not edit.connect_material_expressions(data, '', inputs[name], ''):
                raise RuntimeError('Missing wall instance input: ' + name)
    elif asset_name == 'FieldSoil':
        # UV0 carries root-zone water and the kernel's field stage on each polygon.
        inputs['FieldWater'] = expression(unreal.MaterialExpressionTextureCoordinate)
        inputs['CropState'] = expression(unreal.MaterialExpressionTextureCoordinate, coordinate_index=1)
        inputs['Harvest'] = expression(unreal.MaterialExpressionTextureCoordinate, coordinate_index=2)
        inputs['Plot'] = expression(unreal.MaterialExpressionTextureCoordinate, coordinate_index=3)
        parameters.append(('GroundPatchBlend', 1.0))
    else:
        inputs['Woodland'] = expression(unreal.MaterialExpressionVertexColor)
        # Disabled until a kernel raster arrives; use an existing linear texture as fallback.
        inputs['RiverMask'] = expression(unreal.MaterialExpressionTextureObjectParameter,
            parameter_name='RiverMask', texture=textures['GrassRoughness'],
            sampler_type=unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
        inputs['RiverMapSize'] = expression(unreal.MaterialExpressionVectorParameter,
            parameter_name='RiverMapSize', default_value=unreal.LinearColor(1, 1, 0, 0))
        inputs['BankMask'] = expression(unreal.MaterialExpressionTextureObjectParameter,
            parameter_name='BankMask', texture=textures['GrassRoughness'],
            sampler_type=unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
        inputs['BankRegion'] = expression(unreal.MaterialExpressionVectorParameter,
            parameter_name='BankRegion', default_value=unreal.LinearColor(0, 0, 1, 0))
        parameters.append(('BankReady', 0.0))
        inputs['WalkWear'] = expression(unreal.MaterialExpressionTextureObjectParameter,
            parameter_name='WalkWear', texture=textures['GrassRoughness'],
            sampler_type=unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
        inputs['WearRegion'] = expression(unreal.MaterialExpressionVectorParameter,
            parameter_name='WearRegion', default_value=unreal.LinearColor(0, 0, 1, 0))
        inputs['TrailMask'] = expression(unreal.MaterialExpressionTextureObjectParameter,
            parameter_name='TrailMask', texture=textures['GrassRoughness'],
            sampler_type=unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
        inputs['TrailOrigin'] = expression(unreal.MaterialExpressionVectorParameter,
            parameter_name='TrailOrigin', default_value=unreal.LinearColor(0, 0, 0, 0))
        parameters.extend([('TrailExtent', 102400.0), ('TrailMaskReady', 0.0)])
        inputs['EarthworkMask'] = expression(unreal.MaterialExpressionTextureObjectParameter,
            parameter_name='EarthworkMask', texture=textures['GrassRoughness'],
            sampler_type=unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
        inputs['EarthworkOrigin'] = expression(unreal.MaterialExpressionVectorParameter,
            parameter_name='EarthworkOrigin', default_value=unreal.LinearColor(0, 0, 0, 0))
        parameters.extend([('EarthworkExtent', 51200.0), ('EarthworkMaskReady', 0.0),
                           ('WorkedSurfaceDetail', 1.0)])
        inputs['CoverMask'] = expression(unreal.MaterialExpressionTextureObjectParameter,
            parameter_name='CoverMask', texture=textures['GrassRoughness'],
            sampler_type=unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
        inputs['CoverRegion'] = expression(unreal.MaterialExpressionVectorParameter,
            parameter_name='CoverRegion', default_value=unreal.LinearColor(0, 0, 1, 0))
        parameters.extend([('CoverRadius', 1.0), ('CoverMaskReady', 0.0), ('VergeDetail', 1.0)])
        parameters.extend([('Dormancy', 0.0), ('GroundPatchBlend', 1.0), ('FreshGroundEnabled', 1.0),
                           ('RiverMaskReady', 0.0), ('SoilSaturation', 0.0),
                           ('PrecipitationMm', 0.0), ('MeanTemperature', 0.0)])
    for name, value in parameters:
        inputs[name] = expression(unreal.MaterialExpressionScalarParameter, parameter_name=name, default_value=value)
    for surface in surfaces:
        inputs[surface['name'] + 'Tile'] = expression(unreal.MaterialExpressionConstant, r=surface['tile_metres'] * 100)
        inputs[surface['name'] + 'Average'] = expression(unreal.MaterialExpressionConstant3Vector,
            constant=unreal.LinearColor(*surface['average_linear_rgb'], 1))
    shader = expression(unreal.MaterialExpressionCustom, code=code,
                        output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3,
                        description=asset_name + ' surface')
    custom_inputs = []
    for name in inputs:
        pin = unreal.CustomInput()
        pin.set_editor_property('input_name', name)
        custom_inputs.append(pin)
    shader.set_editor_property('inputs', custom_inputs)
    custom_outputs = []
    for name, kind in [('Normal', unreal.CustomMaterialOutputType.CMOT_FLOAT3),
                       ('Roughness', unreal.CustomMaterialOutputType.CMOT_FLOAT1)]:
        pin = unreal.CustomOutput()
        pin.set_editor_property('output_name', name)
        pin.set_editor_property('output_type', kind)
        custom_outputs.append(pin)
    if asset_name == 'FieldSoil':
        pin = unreal.CustomOutput()
        pin.set_editor_property('output_name', 'Worked')
        pin.set_editor_property('output_type', unreal.CustomMaterialOutputType.CMOT_FLOAT1)
        custom_outputs.append(pin)
    shader.set_editor_property('additional_outputs', custom_outputs)
    for name, node in inputs.items():
        if not edit.connect_material_expressions(node, 'R' if name == 'Woodland' else '', shader, name):
            raise RuntimeError('Terrain input connection failed: ' + name)
    for name, prop in [('', unreal.MaterialProperty.MP_BASE_COLOR),
                       ('Normal', unreal.MaterialProperty.MP_NORMAL),
                       ('Roughness', unreal.MaterialProperty.MP_ROUGHNESS)]:
        if not edit.connect_material_property(shader, name, prop):
            raise RuntimeError('Terrain output connection failed: ' + name)
    if asset_name == 'FieldSoil':
        mat.set_editor_property('blend_mode', unreal.BlendMode.BLEND_MASKED)
        if not edit.connect_material_property(shader, 'Worked', unreal.MaterialProperty.MP_OPACITY_MASK):
            raise RuntimeError('Field edge mask connection failed')
    mat.set_editor_property('tangent_space_normal', False)
    mat.set_editor_property('two_sided', asset_name != 'DaubMaterial')
    if asset_name == 'DaubMaterial':
        mat.set_editor_property('used_with_nanite', True)
    mat.set_editor_property('shading_model', unreal.MaterialShadingModel.MSM_DEFAULT_LIT)
    edit.disconnect_material_property(mat, unreal.MaterialProperty.MP_EMISSIVE_COLOR)
    errors = edit.recompile_material(mat)
    if errors:
        raise RuntimeError('Terrain shader compilation failed: ' + '; '.join(errors))
    library.set_metadata_tag(mat, 'TCE.SurfaceVersion', digest)
    mat.set_editor_property('used_with_instanced_static_meshes', True)
    library.save_loaded_asset(mat)


build_surface('Ground', 'terrain_surface.hlsl',
              manifest['surfaces'])
earth = [s for s in manifest['surfaces'] if s['name'] == 'FieldSoil']
build_surface('FieldSoil', 'field_soil.hlsl', earth)
build_surface('DaubMaterial', 'daub_surface.hlsl', earth)
unreal.log('TCE_TERRAIN_MATERIAL_OK maps=' + str(len(textures)))
