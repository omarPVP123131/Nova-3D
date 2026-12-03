#!/usr/bin/env python3
"""Build controlled shader ablations from a CLEAN base, then restore the source.
Run from motor root: python3 examples/construir_variantes_lod.py NEW_OUTPUT_DIR
Requires Cargo/Rust and sufficient build space. Builds in release with gpu.
This temporarily changes src/gpu_backend.rs in place; do not interrupt it or run
other builds concurrently. It refuses pre-existing source edits. Its finally
block restores the exact original even on ordinary errors. It never commits.
"""
from pathlib import Path
import hashlib, json, shutil, subprocess, sys
src=Path('src/gpu_backend.rs');out=Path(sys.argv[1]).resolve();out.mkdir(parents=True,exist_ok=False)
subprocess.run(['git','diff','--quiet','--','src/gpu_backend.rs'],check=True)
subprocess.run(['git','diff','--cached','--quiet','--','src/gpu_backend.rs'],check=True)
original=src.read_text()
start='    var tex = textureSample(t_diffuse, s_diffuse, uv_flipped);'
end='    let base = tex.rgb * in.color.rgb;'
assert original.count(start)==1 and original.count(end)==1
p=original.index(start);q=original.index(end,p);block=original[p:q]
# Production-like variants preserve the original optional anisotropic branch.
variants={
 'base':block,
 'lod':block.replace(start,'    var tex = textureSampleLevel(t_diffuse, s_diffuse, uv_flipped, log2(max(major_len, 1.0)));'),
 'grad':block.replace(start,'    var tex = textureSampleGrad(t_diffuse, s_diffuse, uv_flipped, vec2<f32>(major_len / dimensions.x, 0.0), vec2<f32>(0.0, major_len / dimensions.y));'),
 # Diagnostic-only isotropic ablations: remove the conditional anisotropic
 # branch for ALL these variants. Different outputs can change shader/backend
 # behavior, so differences are whole-render alternatives, not additive costs.
 'iso_implicit': '    var tex = textureSample(t_diffuse, s_diffuse, uv_flipped);\n',
 'iso_level0': '    var tex = textureSampleLevel(t_diffuse, s_diffuse, uv_flipped, 0.0);\n',
 'iso_white': '    var tex = vec4<f32>(1.0, 1.0, 1.0, 1.0);\n',
 'iso_lod_color': '    let cost_lod = log2(max(major_len, 1.0));\n    var tex = vec4<f32>(cost_lod / (1.0 + cost_lod), 0.25, 0.5, 1.0);\n',
}
meta={}
try:
 for name,replacement in variants.items():
  data=original[:p]+replacement+original[q:];src.write_text(data)
  print('BUILD',name,flush=True)
  command=['cargo','build','-j1','--release','--features','gpu','--example','medir_movimiento_multiple','--example','diagnosticar_textura_movimiento']
  run=subprocess.run(command,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
  (out/f'{name}-build.log').write_text(run.stdout);run.check_returncode()
  target=Path(__import__('os').environ['CARGO_TARGET_DIR'])/'release/examples'
  for example in ('medir_movimiento_multiple','diagnosticar_textura_movimiento'):
   dest=out/f'{name}-{example}';shutil.copyfile(target/example,dest);dest.chmod(0o755)
  meta[name]={'source_sha256':hashlib.sha256(data.encode()).hexdigest(),'replacement':replacement,'benchmark_sha256':hashlib.sha256((out/f'{name}-medir_movimiento_multiple').read_bytes()).hexdigest(),'capture_sha256':hashlib.sha256((out/f'{name}-diagnosticar_textura_movimiento').read_bytes()).hexdigest()}
  (out/f'{name}-shader-block.wgsl').write_text(replacement)
finally:
 src.write_text(original)
 assert src.read_text()==original
(out/'variantes.json').write_text(json.dumps(meta,indent=2)+'\n')
print('RESTORED',flush=True)
