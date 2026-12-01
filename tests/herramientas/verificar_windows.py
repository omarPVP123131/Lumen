from pathlib import Path
import os,subprocess,json,hashlib,time,sys
import argparse
ROOT=Path(__file__).resolve().parents[2]
ap=argparse.ArgumentParser(description="Smoke test del CLI Windows real; no suite completa de plataforma")
ap.add_argument('--lumen',type=Path,required=True);ap.add_argument('--out',type=Path,required=True);ap.add_argument('--runner',type=Path)
a=ap.parse_args();OUT=a.out.resolve();B=a.lumen.resolve();W=a.runner
if OUT==ROOT or ROOT in OUT.parents:ap.error('--out debe estar fuera del repositorio')
if OUT.exists():ap.error('--out debe ser un directorio nuevo para no heredar artefactos')
OUT.mkdir(parents=True)
VERSION=(ROOT/'VERSION').read_text(encoding='utf-8').strip()
ENV=dict(os.environ)
PREFIX=[str(W),str(B)] if W else [str(B)]
CASES={
 'aritmetica':('imprimir(20+22); imprimir(-17%5);','42\n3\n'),
 'closure':('entero base=10; sea f=|entero x| x+base; imprimir(f(5));','15\n'),
 'copias':('lista<entero> a=[1,2]; lista<entero> b=a; b[0]=7; imprimir(a[0]); imprimir(b[0]);','1\n7\n'),
 'recursion':('funcion entero fib(entero n) { si n<2 { retornar n; } retornar fib(n-1)+fib(n-2); } imprimir(fib(12));','144\n'),
 'bucle_caliente':('funcion entero doble(entero x) { retornar x*2; } entero total=0; para (entero i=0; i<100; i=i+1) { total=total+doble(i); } imprimir(total);','9900\n'),
 'unicode':('imprimir("Hola, México 🚀");','Hola, México 🚀\n'),
 'stdlib_texto':('importar texto; imprimir(texto_es_digito("7"));','true\n'),
 'http_servidor_no_soportado':('importar http_minimo; imprimir(http_minimo_leer_peticion(0));','error(HTTP_SERV_NO_SOPORTADO)\n'),
 'resultado':('imprimir(exito(42)); imprimir(error("fallo"));','exito(42)\nerror(fallo)\n'),
}
def win(p):return 'Z:'+str(Path(p).resolve()).replace('/','\\') if W and os.name!='nt' else str(Path(p).resolve())
def run(args,tag,cwd=ROOT):
 start=time.monotonic()
 try:
  p=subprocess.run([*PREFIX,*args],env=ENV,cwd=cwd,capture_output=True,text=True,encoding='utf-8',errors='replace',timeout=90)
  result=dict(command=[*PREFIX,*args],exit=p.returncode,stdout=p.stdout,stderr=p.stderr,seconds=round(time.monotonic()-start,3))
 except subprocess.TimeoutExpired:result=dict(command=args,exit=None,timeout=True)
 (OUT/(tag+'.json')).write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf-8');return result
results=[]
def record(name,actual,ok):
 results.append(dict(case=name,status='PASS' if ok else 'FAIL',actual=actual));print(results[-1]['status'],name,flush=True)
def persist():
 report=dict(scope=('Windows vía runner: no Windows físico' if W else 'Windows directo')+'; smoke CLI, no suite nativa AOT/GUI/TLS completa.',exe_sha256=hashlib.sha256(B.read_bytes()).hexdigest(),results=results,counts={s:sum(r['status']==s for r in results) for s in ['PASS','FAIL']})
 (OUT/'resultado.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
 return report
info=run(['--build-info'],'build-info')
try:parsed=json.loads(info['stdout'])
except (KeyError,ValueError):parsed={}
record('identidad',info,info['exit']==0 and parsed==dict(version=VERSION,legacy=False,debug=False,os='windows',arch='x86_64'));persist()
a=run(['--version'],'version');record('version',a,a['exit']==0 and VERSION in a.get('stdout',''));persist()
folder=OUT/'casos con espacios';folder.mkdir(exist_ok=True)
for name,(source,expected) in CASES.items():
 f=folder/(name+'_ñ.nv');f.write_text(source,encoding='utf-8')
 for mode in ['vm','jit']:
  a=run(['run','--no-jit' if mode=='vm' else '--jit','-L',win(ROOT/'stdlib'),win(f)],name+'-'+mode)
  record(name+'-'+mode,a,a['exit']==0 and a.get('stdout')==expected and not a.get('stderr'));persist()
f=folder/'invalido.nv';f.write_text('entero x = ;',encoding='utf-8')
a=run(['check',win(f)],'syntax-rejected');record('sintaxis_invalida',a,a['exit']==1 and 'E0' in (a.get('stdout','')+a.get('stderr','')));persist()
f=folder/'ok.nv';f.write_text('imprimir(42);',encoding='utf-8');bc=folder/'ok.nvc'
a=run(['build',win(f),'-o',win(bc)],'build-bytecode');record('build_bytecode',a,a['exit']==0 and bc.exists() and bc.read_bytes()[:4]==b'LUMN');persist()
a=run(['run','--no-jit',win(bc)],'run-bytecode');record('run_bytecode',a,a['exit']==0 and a.get('stdout')=='42\n');persist()
a=run(['disasm',win(bc)],'disasm');record('disasm',a,a['exit']==0 and 'Ret' in a.get('stdout',''));persist()
f=folder/'truncado.nvc';f.write_bytes(b'LUMN'+(7).to_bytes(4,'little'))
a=run(['disasm',win(f)],'truncated');record('bytecode_truncado',a,a['exit']==1 and 'falta contador' in a.get('stderr','') and 'panic' not in a.get('stderr',''));persist()
f=folder/'comptime.nv';f.write_text('comptime { imprimir(1); }',encoding='utf-8')
a=run(['check',win(f)],'comptime-rejected');record('comptime_rechazado',a,a['exit']==1 and 'E091' in (a.get('stdout','')+a.get('stderr','')));persist()
print(persist()['counts']);sys.exit(int(any(r['status']=='FAIL' for r in results)))
