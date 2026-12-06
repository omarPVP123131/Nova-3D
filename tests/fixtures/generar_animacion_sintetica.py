import json,struct,pathlib
blob=bytearray();views=[];accessors=[]
def acc(values,fmt,typ,count,extra={}):
 while len(blob)%4:blob.append(0)
 off=len(blob); blob.extend(struct.pack('<'+fmt,*values)); size=len(blob)-off; v=len(views);views.append({'buffer':0,'byteOffset':off,'byteLength':size}); component={'f':5126,'H':5123,'B':5121}[fmt[-1]];a={'bufferView':v,'componentType':component,'count':count,'type':typ};a.update(extra);accessors.append(a);return len(accessors)-1
pos=acc([0,0,0,1,0,0,0,1,0],'9f','VEC3',3,{'min':[0,0,0],'max':[1,1,0]})
normal=acc([0,0,1]*3,'9f','VEC3',3);uv=acc([0,0,1,0,0,1],'6f','VEC2',3)
joints=acc([0,0,0,0]*3,'12B','VEC4',3);weights=acc([1,0,0,0]*3,'12f','VEC4',3)
idx=acc([0,1,2],'3H','SCALAR',3);ib=acc([1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1],'16f','MAT4',1)
time=acc([0,1],'2f','SCALAR',2,{'min':[0],'max':[1]});translations=acc([0,0,0,1,0,0],'6f','VEC3',2)
j={'asset':{'version':'2.0'},'scene':0,'scenes':[{'nodes':[3]}], 'nodes':[{'name':'joint','children':[2]},{'name':'mesh','mesh':0,'skin':0},{'name':'rigid','translation':[0,0,1],'mesh':1},{'name':'root','translation':[2,0,0],'children':[0,1]}], 'meshes':[{'primitives':[{'attributes':{'POSITION':pos,'NORMAL':normal,'TEXCOORD_0':uv,'JOINTS_0':joints,'WEIGHTS_0':weights},'indices':idx}]},{'primitives':[{'attributes':{'POSITION':pos,'NORMAL':normal,'TEXCOORD_0':uv},'indices':idx}]}],'skins':[{'joints':[0],'inverseBindMatrices':ib}],'animations':[{'name':'slide','channels':[{'sampler':0,'target':{'node':0,'path':'translation'}}],'samplers':[{'input':time,'output':translations,'interpolation':'LINEAR'}]}],'buffers':[{'byteLength':len(blob)}],'bufferViews':views,'accessors':accessors}
a=json.dumps(j,separators=(',',':')).encode();a+=b' '*((-len(a))%4);blob+=b'\0'*((-len(blob))%4);result=struct.pack('<III',0x46546c67,2,12+8+len(a)+8+len(blob))+struct.pack('<II',len(a),0x4e4f534a)+a+struct.pack('<II',len(blob),0x004e4942)+blob
path=pathlib.Path(__file__).with_name('animacion-sintetica.glb');path.write_bytes(result);print('fixture bytes',len(result))
