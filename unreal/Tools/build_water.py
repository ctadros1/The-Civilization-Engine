"""Build TCE's water material on the existing kernel-fed water mesh."""
import hashlib
from pathlib import Path
import unreal

edit = unreal.MaterialEditingLibrary
library = unreal.EditorAssetLibrary
code = Path(__file__).with_name('water_surface.hlsl').read_text(encoding='utf-8')
version = 'water-v1:' + hashlib.sha256(Path(__file__).read_bytes() + code.encode('utf-8')).hexdigest()
mat = unreal.load_asset('/Game/Kit/Water')
if not mat:
    mat = unreal.AssetToolsHelpers.get_asset_tools().create_asset(
        'Water', '/Game/Kit', unreal.Material, unreal.MaterialFactoryNew())

if str(library.get_metadata_tag(mat, 'TCE.WaterVersion')) != version:
    unreal.log('TCE_WATER_REFRACTION_PRIOR ' + str(mat.get_editor_property('refraction_method')))
    def node(kind, **props):
        result = edit.create_material_expression(mat, kind)
        for key, value in props.items():
            result.set_editor_property(key, value)
        return result

    def link(source, target, pin):
        if not edit.connect_material_expressions(source, '', target, pin):
            raise RuntimeError('Water material connection failed: ' + pin)

    def output(source, prop, pin=''):
        if not edit.connect_material_property(source, pin, prop):
            raise RuntimeError('Water material output failed: ' + str(prop))

    mat.set_editor_property('shading_model', unreal.MaterialShadingModel.MSM_SINGLE_LAYER_WATER)
    mat.set_editor_property('blend_mode', unreal.BlendMode.BLEND_OPAQUE)
    mat.set_editor_property('tangent_space_normal', False)
    # Refraction defaults to None in UE 5.8. Only perturb the background by the
    # surface normal detail, avoiding a constant screen offset across a flat river.
    mat.set_editor_property('refraction_method', unreal.RefractionMode.RM_PIXEL_NORMAL_OFFSET)
    # Reuse the custom output on revisions; duplicate water outputs cannot compile.
    volume = next((x for x in edit.get_material_expressions(mat)
                   if isinstance(x, unreal.MaterialExpressionSingleLayerWaterMaterialOutput)), None)
    # Revisions replace the graph, so stale parameter nodes cannot accumulate.
    for expression in list(edit.get_material_expressions(mat)):
        if expression != volume:
            edit.delete_material_expression(mat, expression)
    if volume is None:
        volume = node(unreal.MaterialExpressionSingleLayerWaterMaterialOutput)
    # Coefficients are per centimetre (the engine's material input units).
    # These are presentation parameters, not simulated sediment concentrations.
    for name, color, pin in [
        ('WaterScattering', (.0006, .0009, .00065, 1), 'ScatteringCoefficients'),
        ('WaterAbsorption', (.006, .002, .001, 1), 'AbsorptionCoefficients'),
    ]:
        value = node(unreal.MaterialExpressionVectorParameter,
                     parameter_name=name, default_value=unreal.LinearColor(*color))
        link(value, volume, pin)
    link(node(unreal.MaterialExpressionConstant, r=.2), volume, 'PhaseG')
    # Attenuate direct bed light where the single-layer water mesh is visible.
    # A shallow reach retains its gravel detail. No tint outside the wet mesh.
    link(node(unreal.MaterialExpressionScalarParameter, parameter_name='BedLight',
              default_value=.57), volume, 'ColorScaleBehindWater')
    output(node(unreal.MaterialExpressionConstant3Vector,
                constant=unreal.LinearColor(.01, .025, .03, 1)), unreal.MaterialProperty.MP_BASE_COLOR)
    output(node(unreal.MaterialExpressionConstant, r=0), unreal.MaterialProperty.MP_OPACITY)
    output(node(unreal.MaterialExpressionConstant, r=0), unreal.MaterialProperty.MP_METALLIC)
    # Water's dielectric reflectance is about 2%, or .25 on Unreal's specular scale.
    output(node(unreal.MaterialExpressionConstant, r=.25), unreal.MaterialProperty.MP_SPECULAR)
    # Pixel-normal-offset strength: 1 is no distortion. This is a presentation
    # control, not a second physical index-of-refraction or water-state model.
    output(node(unreal.MaterialExpressionScalarParameter, parameter_name='NormalRefraction',
                default_value=1.06), unreal.MaterialProperty.MP_REFRACTION)
    shader = node(unreal.MaterialExpressionCustom, code=code,
                  output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3,
                  description='Wind ripples and kernel-current detail without displacement')
    inputs = {
        'Position': node(unreal.MaterialExpressionWorldPosition),
        'Seconds': node(unreal.MaterialExpressionTime, override_period=True, period=256.0),
        'Wind': node(unreal.MaterialExpressionVectorParameter, parameter_name='Wind',
                     default_value=unreal.LinearColor(0, 0, 0, 0)),
        'Current': node(unreal.MaterialExpressionTextureCoordinate, coordinate_index=1),
        'CurrentDetail': node(unreal.MaterialExpressionScalarParameter,
                              parameter_name='CurrentDetail', default_value=1.0),
    }
    pins = []
    for name in inputs:
        pin = unreal.CustomInput()
        pin.set_editor_property('input_name', name)
        pins.append(pin)
    shader.set_editor_property('inputs', pins)
    roughness = unreal.CustomOutput()
    roughness.set_editor_property('output_name', 'Roughness')
    roughness.set_editor_property('output_type', unreal.CustomMaterialOutputType.CMOT_FLOAT1)
    shader.set_editor_property('additional_outputs', [roughness])
    for name, value in inputs.items():
        link(value, shader, name)
    output(shader, unreal.MaterialProperty.MP_NORMAL)
    output(shader, unreal.MaterialProperty.MP_ROUGHNESS, 'Roughness')
    edit.recompile_material(mat)
    library.set_metadata_tag(mat, 'TCE.WaterVersion', version)
    library.save_loaded_asset(mat)
if mat.get_editor_property('refraction_method') != unreal.RefractionMode.RM_PIXEL_NORMAL_OFFSET:
    raise RuntimeError('Water surface-normal refraction is not enabled')
unreal.log('TCE_WATER_MATERIAL_OK normal_refraction=enabled ' + version)
