"""Import three staged base-color maps into optional local materials, outside the shared kit.

No private binary is committed. Normal maps remain staged until their packing is verified.
"""
import json
import hashlib
from pathlib import Path
import unreal

root = Path(__file__).resolve().parents[2]
incoming = root/'dist/local-assets/incoming'
inventory = json.loads((incoming/'beamng/manifests/manifest.json').read_text(encoding='utf-8'))
selection = [('timber','TimberMaterial','beamng:4830f3b72bb97a41'), ('stone','StoneMaterial','beamng:10677c06caaa0288'), ('brick','BrickMaterial','beamng:40fbf1dbd17690fa')]
report = []
assets = unreal.AssetToolsHelpers.get_asset_tools()
library = unreal.EditorAssetLibrary
edit = unreal.MaterialEditingLibrary
for family, material, asset_id in selection:
    record = next(s for s in inventory['assets'] if s['asset_id']==asset_id)
    if record['status'] != 'verified': raise RuntimeError('Unverified source: '+asset_id)
    converted = record['converted_files'][0]
    source = (incoming/converted['path']).resolve()
    if not source.is_relative_to(incoming.resolve()): raise RuntimeError('Source outside incoming')
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    if digest != converted['sha256']: raise RuntimeError('Source checksum mismatch: '+asset_id)
    fingerprint = 'triplanar-wear-v3:'+digest
    task=unreal.AssetImportTask()
    task.filename=str(source); task.destination_path='/Game/LocalAssets'; task.destination_name=family+'Color'
    task.automated=True; task.replace_existing=True; task.save=True
    assets.import_asset_tasks([task])
    texture=unreal.load_asset('/Game/LocalAssets/'+family+'Color')
    if not texture: raise RuntimeError('Texture import failed: '+family)
    texture.set_editor_property('srgb',True); texture.set_editor_property('max_texture_size',1024)
    library.save_loaded_asset(texture)
    destination='/Game/LocalAssets/'+material
    mat=unreal.load_asset(destination)
    if not mat: mat=assets.create_asset(material,'/Game/LocalAssets',unreal.Material,unreal.MaterialFactoryNew())
    report.append({'asset_id':asset_id,'source':converted,'unreal':destination,'status':'imported and compiled'})
    if str(library.get_metadata_tag(mat,'TCE.SourceSHA256')) == fingerprint: continue
    def node(kind, **props):
        n=edit.create_material_expression(mat,kind)
        for key,value in props.items(): n.set_editor_property(key,value)
        return n
    def link(a,b,pin,output=''):
        if not edit.connect_material_expressions(a,output,b,pin):
            raise RuntimeError('Material connection failed: '+family+' / '+pin)
    position=node(unreal.MaterialExpressionWorldPosition)
    scale=node(unreal.MaterialExpressionMultiply,const_b=.005); link(position,scale,'A')
    normal=node(unreal.MaterialExpressionPixelNormalWS)
    absolute=node(unreal.MaterialExpressionAbs); link(normal,absolute,'')
    products=[]; weights=[]
    for uv,axis in [((False,True,True),(True,False,False)),((True,False,True),(False,True,False)),((True,True,False),(False,False,True))]:
        coords=node(unreal.MaterialExpressionComponentMask,r=uv[0],g=uv[1],b=uv[2],a=False); link(scale,coords,'')
        weight=node(unreal.MaterialExpressionComponentMask,r=axis[0],g=axis[1],b=axis[2],a=False); link(absolute,weight,''); weights.append(weight)
        sample=node(unreal.MaterialExpressionTextureSample,texture=texture); link(coords,sample,'')
        product=node(unreal.MaterialExpressionMultiply); link(sample,product,'A','RGB'); link(weight,product,'B'); products.append(product)
    def sum3(values):
        first=node(unreal.MaterialExpressionAdd); link(values[0],first,'A'); link(values[1],first,'B')
        result=node(unreal.MaterialExpressionAdd); link(first,result,'A'); link(values[2],result,'B'); return result
    color=node(unreal.MaterialExpressionDivide); link(sum3(products),color,'A'); link(sum3(weights),color,'B')
    loss=node(unreal.MaterialExpressionPerInstanceCustomData,data_index=0,const_default_value=0.0)
    pixel=node(unreal.MaterialExpressionVertexInterpolator); link(loss,pixel,'')
    worn=node(unreal.MaterialExpressionConstant3Vector,constant=unreal.LinearColor(.13,.12,.095,1))
    surface=node(unreal.MaterialExpressionLinearInterpolate)
    link(color,surface,'A'); link(worn,surface,'B'); link(pixel,surface,'Alpha')
    edit.connect_material_property(surface,'',unreal.MaterialProperty.MP_BASE_COLOR)
    rough=node(unreal.MaterialExpressionConstant,r=.9)
    edit.connect_material_property(rough,'',unreal.MaterialProperty.MP_ROUGHNESS)
    mat.set_editor_property('used_with_instanced_static_meshes',True)
    mat.set_editor_property('used_with_nanite',True)
    edit.recompile_material(mat)
    library.set_metadata_tag(mat,'TCE.SourceSHA256',fingerprint)
    library.set_metadata_tag(mat,'TCE.Provenance',record['source_game']+' / '+record['internal_member'])
    library.save_loaded_asset(mat)
    unreal.log('TCE_LOCAL_MATERIAL_OK '+family+' '+digest)
(root/'dist/local-assets/unreal-import.json').write_text(json.dumps(report,indent=2),encoding='utf-8')
