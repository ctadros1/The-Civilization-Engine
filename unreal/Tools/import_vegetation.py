"""Compile the permission-cleared vegetation kit; source hashes are mandatory."""
import hashlib
import json
from pathlib import Path
import unreal

root = Path(__file__).resolve().parents[2] / 'art/vegetation'
assets = unreal.AssetToolsHelpers.get_asset_tools()
library = unreal.EditorAssetLibrary
edit = unreal.MaterialEditingLibrary
destination = '/Game/Vegetation'


def import_file(entry, mesh=False):
    source = root / entry['file']
    if hashlib.sha256(source.read_bytes()).hexdigest() != entry['sha256']:
        raise RuntimeError('Vegetation source changed: ' + str(source))
    name = entry['name'] if mesh else source.stem
    path = destination + '/' + name
    result = unreal.load_asset(path)
    digest = ('vertex-color-import-v2:' if mesh else 'fir-import-v1:') + entry['sha256']
    if not result or str(library.get_metadata_tag(result, 'TCE.SourceSHA256')) != digest:
        task = unreal.AssetImportTask()
        task.filename = str(source)
        task.destination_path = destination
        task.destination_name = name
        task.automated = True
        task.replace_existing = True
        task.save = True
        if mesh:
            # FBX reimport uses the mesh's saved options even with a new task factory.
            if result:
                result.get_editor_property('asset_import_data').set_editor_property(
                    'vertex_color_import_option', unreal.VertexColorImportOption.REPLACE)
            task.replace_existing_settings = True
            task.factory = unreal.FbxFactory()
            options = unreal.FbxImportUI()
            options.import_mesh = True
            options.import_materials = False
            options.import_textures = False
            options.mesh_type_to_import = unreal.FBXImportType.FBXIT_STATIC_MESH
            options.static_mesh_import_data.combine_meshes = True
            options.static_mesh_import_data.auto_generate_collision = False
            options.static_mesh_import_data.vertex_color_import_option = unreal.VertexColorImportOption.REPLACE
            task.options = options
        assets.import_asset_tasks([task])
        result = unreal.load_asset(path)
        if not result:
            raise RuntimeError('Vegetation import failed: ' + name)
        if mesh:
            # The commandlet has no live editor subsystem. This read-only query only
            # inspects the mesh description, so it can run on the class default object.
            inspector = unreal.get_default_object(unreal.StaticMeshEditorSubsystem)
            if not inspector.has_vertex_colors(result):
                raise RuntimeError('Vegetation mesh lost its source vertex colors: ' + name)
        library.set_metadata_tag(result, 'TCE.SourceSHA256', digest)
    return result


def seasonal_material(mat, fresh, detail_normal, roughness, alpha, dry_texture, definition):
    def node(kind, **properties):
        result = edit.create_material_expression(mat,kind)
        for key,value in properties.items(): result.set_editor_property(key,value)
        return result
    def custom(code, inputs):
        result = node(unreal.MaterialExpressionCustom,code=code,
            output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
        pins = []
        for name in inputs:
            pin = unreal.CustomInput(); pin.set_editor_property('input_name',name); pins.append(pin)
        result.set_editor_property('inputs',pins)
        for name,(expression,output) in inputs.items():
            if not edit.connect_material_expressions(expression,output,result,name):
                raise RuntimeError('Ground-cover material input: '+name)
        return result
    if dry_texture:
        dry = node(unreal.MaterialExpressionTextureSample,texture=dry_texture,
            sampler_type=unreal.MaterialSamplerType.SAMPLERTYPE_COLOR)
        dry_output = 'RGB'
    else:
        # Presentation tint, not an additional photographed seasonal state.
        dry = custom('return dot(Fresh,float3(.2126,.7152,.0722))*float3(1.5,.88,.36);',
            {'Fresh':(fresh,'RGB')})
        dry_output = ''
    dormancy = node(unreal.MaterialExpressionScalarParameter,parameter_name='Dormancy',default_value=0)
    snow = node(unreal.MaterialExpressionScalarParameter,parameter_name='SnowLine',default_value=1e10)
    position = node(unreal.MaterialExpressionWorldPosition)
    normal = node(unreal.MaterialExpressionVertexNormalWS)
    variation = node(unreal.MaterialExpressionPerInstanceCustomData,data_index=0,const_default_value=0)
    interpolated = node(unreal.MaterialExpressionVertexInterpolator)
    edit.connect_material_expressions(variation,'',interpolated,'')
    soil = node(unreal.MaterialExpressionScalarParameter,parameter_name='SoilSaturation',default_value=1)
    stress = '.45*(1.-smoothstep(.1,.35,Soil))' if definition.get('soil_response') else '0.'
    color = custom('''
        float3 color = lerp(Fresh,Dry,saturate(Dormancy+Variation*.25+STRESS));
        float snow = smoothstep(-25.,25.,Position.z-SnowLine)*saturate(abs(Normal.z));
        return lerp(color,float3(.82,.86,.9),snow);
    '''.replace('STRESS',stress),{'Fresh':(fresh,'RGB'),'Dry':(dry,dry_output),'Dormancy':(dormancy,''),
        'Soil':(soil,''),'Variation':(interpolated,''),'Position':(position,''),'Normal':(normal,''),'SnowLine':(snow,'')})
    edit.connect_material_property(color,'',unreal.MaterialProperty.MP_BASE_COLOR)
    edit.connect_material_property(color,'',unreal.MaterialProperty.MP_SUBSURFACE_COLOR)
    # Card faces need a broad upward lighting normal; retain scanned fine detail.
    world_normal = node(unreal.MaterialExpressionTransform,
        transform_source_type=unreal.MaterialVectorCoordTransformSource.TRANSFORMSOURCE_TANGENT,
        transform_type=unreal.MaterialVectorCoordTransform.TRANSFORM_WORLD)
    edit.connect_material_expressions(detail_normal,'RGB',world_normal,'')
    facing = node(unreal.MaterialExpressionTwoSidedSign)
    upward = float(definition.get('upward_normal',.65))
    lighting_normal = custom(f'return normalize(float3(0,0,{upward})+Detail*{1-upward})*Facing;',
        {'Detail':(world_normal,''),'Facing':(facing,'')})
    mat.set_editor_property('tangent_space_normal',False)
    edit.connect_material_property(lighting_normal,'',unreal.MaterialProperty.MP_NORMAL)
    rough = node(unreal.MaterialExpressionClamp,min_default=.65,max_default=1.0)
    edit.connect_material_expressions(roughness,'R',rough,'')
    edit.connect_material_property(rough,'',unreal.MaterialProperty.MP_ROUGHNESS)
    specular = node(unreal.MaterialExpressionConstant,r=.2)
    edit.connect_material_property(specular,'',unreal.MaterialProperty.MP_SPECULAR)
    camera = node(unreal.MaterialExpressionCameraPositionWS)
    fade = custom('return 1.-smoothstep(2500.,6500.,length(Position-Camera));',
        {'Position':(position,''),'Camera':(camera,'')})
    # Fade coverage over time instead of eroding every blade's alpha silhouette.
    dither = node(unreal.MaterialExpressionMaterialFunctionCall)
    function = unreal.load_asset('/Engine/Functions/Engine_MaterialFunctions02/Utility/DitherTemporalAA')
    if not function or not dither.set_material_function(function):
        raise RuntimeError('Ground-cover temporal fade function is unavailable')
    inputs = [name for name in edit.get_material_expression_input_names(dither) if name.startswith('Alpha')]
    if len(inputs) != 1 or not edit.connect_material_expressions(fade,'',dither,inputs[0]):
        raise RuntimeError('Ground-cover temporal fade input is incompatible')
    opacity = node(unreal.MaterialExpressionMultiply)
    if not edit.connect_material_expressions(alpha,'R',opacity,'A') or not edit.connect_material_expressions(dither,'',opacity,'B'):
        raise RuntimeError('Ground-cover opacity connection failed')
    edit.connect_material_property(opacity,'',unreal.MaterialProperty.MP_OPACITY_MASK)
    wind = node(unreal.MaterialExpressionVectorParameter,parameter_name='Wind',
        default_value=unreal.LinearColor(0,0,0,0))
    time = node(unreal.MaterialExpressionTime)
    weights = node(unreal.MaterialExpressionVertexColor)
    motion = custom('''
        float phase=Time*2.1+dot(Position.xy,float2(.013,.019));
        return float3(Wind.xy*(.55+.45*sin(phase))*Weight*Weight,0);
    ''',{'Wind':(wind,'RGB'),'Time':(time,''),'Position':(position,''),'Weight':(weights,'R')})
    edit.connect_material_property(motion,'',unreal.MaterialProperty.MP_WORLD_POSITION_OFFSET)
    mat.set_editor_property('max_world_position_offset_displacement',16)


def woodland_material(mat, samples, definition):
    """Tree surfaces share kernel snow/wind; leafy trees also read calendar dormancy."""
    foliage = definition.get('foliage', False)
    deciduous = definition.get('deciduous', False)
    def node(kind, **properties):
        result = edit.create_material_expression(mat, kind)
        for key, value in properties.items():
            result.set_editor_property(key, value)
        return result
    inputs = {
        'Color': (samples['diff'], 'RGB'),
        'Rough': (samples['rough'], 'R'),
        'Position': (node(unreal.MaterialExpressionWorldPosition), ''),
        'Normal': (node(unreal.MaterialExpressionVertexNormalWS), ''),
        'SnowLine': (node(unreal.MaterialExpressionScalarParameter,
                          parameter_name='SnowLine', default_value=1e10), ''),
    }
    # Needle cards represent both sides of a branch; vertical trunks stay exposed.
    facing = 'abs(Normal.z)' if foliage else 'Normal.z'
    surface = 'float3 diffuse = Color; Transmission = 0;'
    if foliage and not deciduous:
        inputs['Tint'] = (node(unreal.MaterialExpressionVertexColor), 'R')
        inputs['Mask'] = (samples['mask'], 'R')
        inputs['Alpha'] = (samples['alpha'], 'R')
        # The source Mix Multiply varies across the crown. Only its mask transmits light.
        surface = '''
            float3 diffuse = Color * .8 * lerp(1.0, float3(.086015,.138287,.026397), saturate(Tint));
            float value = max(diffuse.r, max(diffuse.g, diffuse.b));
            float chroma = value - min(diffuse.r, min(diffuse.g, diffuse.b));
            float saturationGain = min(1.1, value / max(chroma, 1e-6));
            float3 transmitted = value + (diffuse - value) * saturationGain;
            Transmission = transmitted * saturate(2.0 * Mask * Alpha) * (1.0 - snow);'''
    elif deciduous:
        inputs['Variation'] = (node(unreal.MaterialExpressionVertexColor), 'R')
        inputs['Alpha'] = (samples['alpha'], 'R')
        inputs['Dormancy'] = (node(unreal.MaterialExpressionScalarParameter,
                                  parameter_name='Dormancy', default_value=0), '')
        surface = '''
            float luminance = dot(Color,float3(.2126,.7152,.0722));
            float3 diffuse = lerp(Color,luminance*float3(1.5,.85,.3),saturate(Dormancy*1.5));
            Transmission = diffuse * .65 * (1.0-snow);
            LeafCoverage = Alpha * saturate((Variation-Dormancy)/.08);'''
    shader = node(unreal.MaterialExpressionCustom,
        code=f'''float snow = smoothstep(-25.,25.,Position.z-SnowLine)
            * smoothstep(.15,.85,{facing});
            SurfaceRoughness = lerp(Rough,.9,snow);
            {surface}
            return lerp(diffuse,float3(.82,.86,.9),snow);''',
        output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
    pins = []
    for name in inputs:
        pin = unreal.CustomInput(); pin.set_editor_property('input_name', name); pins.append(pin)
    shader.set_editor_property('inputs', pins)
    outputs = []
    for name, kind in [('SurfaceRoughness', unreal.CustomMaterialOutputType.CMOT_FLOAT1),
                       ('Transmission', unreal.CustomMaterialOutputType.CMOT_FLOAT3)]:
        pin = unreal.CustomOutput()
        pin.set_editor_property('output_name', name)
        pin.set_editor_property('output_type', kind)
        outputs.append(pin)
    shader.set_editor_property('additional_outputs', outputs)
    if deciduous:
        pin = unreal.CustomOutput()
        pin.set_editor_property('output_name', 'LeafCoverage')
        pin.set_editor_property('output_type', unreal.CustomMaterialOutputType.CMOT_FLOAT1)
        outputs.append(pin)
        shader.set_editor_property('additional_outputs', outputs)
    for name, (expression, output) in inputs.items():
        if not edit.connect_material_expressions(expression, output, shader, name):
            raise RuntimeError('Woodland material input: ' + name)
    edit.connect_material_property(shader, '', unreal.MaterialProperty.MP_BASE_COLOR)
    edit.connect_material_property(shader, 'SurfaceRoughness', unreal.MaterialProperty.MP_ROUGHNESS)
    if foliage:
        edit.connect_material_property(shader, 'Transmission', unreal.MaterialProperty.MP_SUBSURFACE_COLOR)
        if deciduous:
            edit.connect_material_property(shader, 'LeafCoverage', unreal.MaterialProperty.MP_OPACITY_MASK)
        # The source fir's Principled shader has Specular IOR Level zero.
        specular = node(unreal.MaterialExpressionConstant, r=.5 if deciduous else 0.0)
        edit.connect_material_property(specular, '', unreal.MaterialProperty.MP_SPECULAR)

    motion = node(unreal.MaterialExpressionCustom,
        code=Path(__file__).with_name('tree_wind.hlsl').read_text(),
        output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3)
    wind_inputs = {
        'Wind': node(unreal.MaterialExpressionVectorParameter, parameter_name='TreeWind',
                     default_value=unreal.LinearColor(0,0,0,0)),
        'RootZ': node(unreal.MaterialExpressionPerInstanceCustomData, data_index=0),
        'TreeHeight': node(unreal.MaterialExpressionPerInstanceCustomData, data_index=1),
        'Position': node(unreal.MaterialExpressionWorldPosition),
        'Camera': node(unreal.MaterialExpressionCameraPositionWS),
        'Time': node(unreal.MaterialExpressionTime),
    }
    pins = []
    for name in wind_inputs:
        pin = unreal.CustomInput(); pin.set_editor_property('input_name', name); pins.append(pin)
    motion.set_editor_property('inputs', pins)
    for name, expression in wind_inputs.items():
        if not edit.connect_material_expressions(expression, '', motion, name):
            raise RuntimeError('Tree wind input: ' + name)
    if not edit.connect_material_property(motion, '', unreal.MaterialProperty.MP_WORLD_POSITION_OFFSET):
        raise RuntimeError('Tree wind displacement connection failed')
    mat.set_editor_property('max_world_position_offset_displacement', 48)


def import_bundle(manifest):
    textures = {}
    for entry in manifest['textures']:
        texture = import_file(entry)
        kind = entry['kind']
        properties = {'srgb': kind in ('diff','dry_diff'), 'max_texture_size': 1024}
        if kind == 'nor_gl':
            properties.update(compression_settings=unreal.TextureCompressionSettings.TC_NORMALMAP,
                              flip_green_channel=True)
        elif kind == 'mask':
            properties['compression_settings'] = unreal.TextureCompressionSettings.TC_MASKS
        for key, value in properties.items():
            if texture.get_editor_property(key) != value:
                texture.set_editor_property(key, value)
        library.save_loaded_asset(texture)
        textures[entry['family'], kind] = texture

    definitions = manifest.get('materials', [
        {'name':'fir_tree_01_'+family,'family':family,'foliage':family=='twig'}
        for family in ('bark','trunk_a','trunk_b','twig')])
    for definition in definitions:
        family, name = definition['family'], definition['name']
        seasonal = definition.get('seasonal',False)
        version = hashlib.sha256(Path(__file__).read_bytes() +
            Path(__file__).with_name('tree_wind.hlsl').read_bytes() +
            json.dumps(definition,sort_keys=True).encode()).hexdigest()
        mat = unreal.load_asset(destination + '/' + name)
        if not mat:
            mat = assets.create_asset(name, destination, unreal.Material, unreal.MaterialFactoryNew())
        if str(library.get_metadata_tag(mat, 'TCE.MaterialVersion')) != version:
            samples = {}
            for kind, prop in [('diff', unreal.MaterialProperty.MP_BASE_COLOR),
                               ('nor_gl', unreal.MaterialProperty.MP_NORMAL),
                               ('rough', unreal.MaterialProperty.MP_ROUGHNESS)]:
                node = edit.create_material_expression(mat, unreal.MaterialExpressionTextureSample)
                node.set_editor_property('texture', textures[family, kind])
                samples[kind] = node
                node.set_editor_property('sampler_type',
                    unreal.MaterialSamplerType.SAMPLERTYPE_NORMAL if kind == 'nor_gl' else
                    unreal.MaterialSamplerType.SAMPLERTYPE_COLOR if kind == 'diff' else
                    unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
                if not edit.connect_material_property(node, 'RGB' if kind != 'rough' else 'R', prop):
                    raise RuntimeError('Vegetation material connection failed: ' + name)
                if definition.get('foliage') and kind == 'diff':
                    edit.connect_material_property(node, 'RGB', unreal.MaterialProperty.MP_SUBSURFACE_COLOR)
            if definition.get('foliage'):
                mat.set_editor_property('blend_mode', unreal.BlendMode.BLEND_MASKED)
                mat.set_editor_property('two_sided', True)
                mat.set_editor_property('shading_model', unreal.MaterialShadingModel.MSM_TWO_SIDED_FOLIAGE)
                alpha = edit.create_material_expression(mat, unreal.MaterialExpressionTextureSample)
                alpha.set_editor_property('texture', textures[family, 'alpha'])
                alpha.set_editor_property('sampler_type', unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
                edit.connect_material_property(alpha, 'R', unreal.MaterialProperty.MP_OPACITY_MASK)
                samples['alpha'] = alpha
                if not seasonal and not definition.get('deciduous', False):
                    mask = edit.create_material_expression(mat, unreal.MaterialExpressionTextureSample)
                    mask.set_editor_property('texture', textures[family, 'mask'])
                    mask.set_editor_property('sampler_type', unreal.MaterialSamplerType.SAMPLERTYPE_MASKS)
                    samples['mask'] = mask
            if seasonal:
                seasonal_material(mat,samples['diff'],samples['nor_gl'],samples['rough'],alpha,
                    textures.get((family,'dry_diff')),definition)
            else:
                woodland_material(mat, samples, definition)
            mat.set_editor_property('used_with_instanced_static_meshes', True)
            mat.set_editor_property('used_with_nanite', True)
            errors = edit.recompile_material(mat)
            if errors: raise RuntimeError('Vegetation material errors: '+str(errors))
            library.set_metadata_tag(mat, 'TCE.MaterialVersion', version)
            library.save_loaded_asset(mat)

    for entry in manifest['meshes']:
        mesh = import_file(entry, mesh=True)
        inspector = unreal.get_default_object(unreal.StaticMeshEditorSubsystem)
        if inspector.get_num_uv_channels(mesh, 0) < 1 or not inspector.has_vertex_colors(mesh):
            raise RuntimeError('Vegetation UVs or vertex weights missing: ' + entry['name'])
        if len(mesh.get_editor_property('static_materials')) != len(entry['materials']):
            raise RuntimeError('Vegetation material slot count differs: ' + entry['name'])
        settings = mesh.get_editor_property('nanite_settings')
        area = unreal.NaniteShapePreservation.PRESERVE_AREA
        if not settings.get_editor_property('enabled') or settings.get_editor_property('shape_preservation') != area:
            settings.set_editor_property('enabled', True)
            settings.set_editor_property('shape_preservation', area)
            mesh.set_editor_property('nanite_settings', settings)
        for index, slot in enumerate(mesh.get_editor_property('static_materials')):
            name = entry['materials'][index]
            if name == 'fir_tree_01_dead_branches':
                name = 'fir_tree_01_bark'
            mat = unreal.load_asset(destination + '/' + name)
            if not mat:
                raise RuntimeError('Unresolved vegetation material: ' + name)
            if mesh.get_material(index) != mat:
                mesh.set_material(index, mat)
        size = mesh.get_bounding_box().max - mesh.get_bounding_box().min
        if abs(size.z - entry['dimensions_m'][2] * 100) > 5:
            raise RuntimeError('Vegetation scale mismatch: ' + entry['name'])
        if 'root_fixed_m' in entry and abs(mesh.get_bounding_box().min.z) > .1:
            raise RuntimeError('Vegetation root pivot differs: ' + entry['name'])
        library.save_loaded_asset(mesh)
        unreal.log('TCE_VEGETATION_IMPORT_OK ' + entry['name'] + ' height_cm=' + str(size.z))


for filename in ('manifest.json', 'grass-manifest.json', 'understory-manifest.json', 'broadleaf-manifest.json'):
    import_bundle(json.loads((root / filename).read_text()))
