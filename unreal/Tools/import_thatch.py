"""Import reusable CC0 roof surfaces without changing saved building designs."""
import hashlib
import json
from pathlib import Path
import unreal

root = Path(__file__).resolve().parents[2]
source = root / 'art/vernacular/thatch'
manifest = json.loads((source / 'manifest.json').read_text())
assets = unreal.AssetToolsHelpers.get_asset_tools()
library = unreal.EditorAssetLibrary
edit = unreal.MaterialEditingLibrary
textures = {}
for entry in manifest['maps']:
    path = source / entry['file']
    if hashlib.sha256(path.read_bytes()).hexdigest() != entry['sha256']:
        raise RuntimeError('Thatch source checksum mismatch: ' + path.name)
    texture = unreal.load_asset('/Game/Kit/' + path.stem)
    digest = 'thatch-v1:' + entry['sha256']
    if not texture or str(library.get_metadata_tag(texture, 'TCE.SourceSHA256')) != digest:
        task = unreal.AssetImportTask()
        task.filename = str(path)
        task.destination_path = '/Game/Kit'
        task.destination_name = path.stem
        task.automated = True
        task.replace_existing = True
        task.save = True
        assets.import_asset_tasks([task])
        texture = unreal.load_asset('/Game/Kit/' + path.stem)
        if not texture:
            raise RuntimeError('Thatch texture import failed: ' + path.name)
        texture.set_editor_property('srgb', entry['kind'] == 'Color')
        texture.set_editor_property('max_texture_size', 2048)
        if entry['kind'] == 'Normal':
            texture.set_editor_property('compression_settings', unreal.TextureCompressionSettings.TC_NORMALMAP)
            texture.set_editor_property('flip_green_channel', True)
        elif entry['kind'] == 'Roughness':
            texture.set_editor_property('compression_settings', unreal.TextureCompressionSettings.TC_MASKS)
        library.set_metadata_tag(texture, 'TCE.SourceSHA256', digest)
        library.save_loaded_asset(texture)
    textures[entry['kind']] = texture

code = '\n'.join(Path(__file__).with_name(name).read_text()
                 for name in ('ground_patches.hlsl', 'thatch_surface.hlsl'))
digest = hashlib.sha256((code + json.dumps(manifest) + Path(__file__).read_text()).encode()).hexdigest()
mat = unreal.load_asset('/Game/Kit/ThatchMaterial')
if not mat:
    raise RuntimeError('Build the kit before importing roof surfaces')
if str(library.get_metadata_tag(mat, 'TCE.SurfaceVersion')) != digest:
    def expression(kind, **props):
        node = edit.create_material_expression(mat, kind)
        for key, value in props.items(): node.set_editor_property(key, value)
        return node

    inputs = {name: expression(unreal.MaterialExpressionTextureObject, texture=texture,
                              sampler_type=unreal.MaterialSamplerType.SAMPLERTYPE_NORMAL if name == 'NormalMap' else
                              unreal.MaterialSamplerType.SAMPLERTYPE_COLOR if name == 'Color' else
                              unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
              for name, texture in [('Color', textures['Color']), ('NormalMap', textures['Normal']),
                                    ('RoughMap', textures['Roughness'])]}
    inputs['UV'] = expression(unreal.MaterialExpressionTextureCoordinate, coordinate_index=0)
    inputs['Position'] = expression(unreal.MaterialExpressionWorldPosition)
    inputs['SurfaceNormal'] = expression(unreal.MaterialExpressionVertexNormalWS)
    inputs['SnowLine'] = expression(unreal.MaterialExpressionScalarParameter, parameter_name='SnowLine', default_value=1e10)
    inputs['FuelMoisture'] = expression(unreal.MaterialExpressionScalarParameter, parameter_name='FuelMoisture', default_value=.08)
    for name, index, default in [('Loss', 0, 0.0), ('UTiles', 1, 1.0), ('VTiles', 2, 1.0),
                                 ('UOffset', 3, 0.0), ('RoofShape', 4, 0.0), ('Course', 5, 0.0)]:
        value = expression(unreal.MaterialExpressionPerInstanceCustomData, data_index=index, const_default_value=default)
        inputs[name] = expression(unreal.MaterialExpressionVertexInterpolator)
        if not edit.connect_material_expressions(value, '', inputs[name], ''):
            raise RuntimeError('Roof instance input failed: ' + name)
    shader = expression(unreal.MaterialExpressionCustom, code=code,
                        output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3,
                        description='Scanned thatch with authoritative wear, exposed fuel moisture and snow')
    pins = []
    for name in inputs:
        pin = unreal.CustomInput(); pin.set_editor_property('input_name', name); pins.append(pin)
    shader.set_editor_property('inputs', pins)
    outputs = []
    for name, kind in [('Normal', unreal.CustomMaterialOutputType.CMOT_FLOAT3),
                       ('Roughness', unreal.CustomMaterialOutputType.CMOT_FLOAT1)]:
        pin = unreal.CustomOutput(); pin.set_editor_property('output_name', name)
        pin.set_editor_property('output_type', kind); outputs.append(pin)
    shader.set_editor_property('additional_outputs', outputs)
    for name, node in inputs.items():
        if not edit.connect_material_expressions(node, '', shader, name):
            raise RuntimeError('Roof shader connection failed: ' + name)
    for name, prop in [('', unreal.MaterialProperty.MP_BASE_COLOR),
                       ('Normal', unreal.MaterialProperty.MP_NORMAL),
                       ('Roughness', unreal.MaterialProperty.MP_ROUGHNESS)]:
        if not edit.connect_material_property(shader, name, prop):
            raise RuntimeError('Roof shader output failed: ' + name)
    mat.set_editor_property('tangent_space_normal', True)
    mat.set_editor_property('two_sided', True)
    mat.set_editor_property('used_with_instanced_static_meshes', True)
    mat.set_editor_property('used_with_nanite', True)
    errors = edit.recompile_material(mat)
    if errors: raise RuntimeError('Thatch shader compilation failed: ' + '; '.join(errors))
    library.set_metadata_tag(mat, 'TCE.SurfaceVersion', digest)
    library.save_loaded_asset(mat)
unreal.log('TCE_THATCH_MATERIAL_OK maps=' + str(len(textures)))
