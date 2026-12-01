#!/usr/bin/env python3
"""Regresiones de fmt/fix/lint/test/proyectos/paquetes; workspace temporal aislado."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import time


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--lumen',type=Path,required=True)
    p.add_argument('--out',type=Path,required=True)
    a=p.parse_args(); a.out.mkdir(parents=True,exist_ok=True)
    cli=str(a.lumen.resolve()); results=[]
    with tempfile.TemporaryDirectory(prefix='lumen_tools_') as d:
        root=Path(d); env=os.environ.copy();env['HOME']=str(root/'home');env.pop('APPDATA',None)
        def run(*args):
            start=time.monotonic()
            try:
                r=subprocess.run([cli,*map(str,args)],cwd=root,env=env,capture_output=True,text=True,timeout=20)
                return dict(command=[cli,*map(str,args)],exit=r.returncode,stdout=r.stdout,stderr=r.stderr,seconds=time.monotonic()-start)
            except subprocess.TimeoutExpired:
                return dict(exit=None,stdout='',stderr='TIMEOUT',seconds=time.monotonic()-start)
        def record(name,actual,ok):
            results.append(dict(case=name,status='PASS' if ok else 'FAIL',actual=actual));print(results[-1]['status'],name,flush=True)
        source='// URL y símbolos de comentario en texto\ntexto url = "https://host/a//b;{x}";\nimprimir(url);\n'
        path=root/'source.nv';path.write_text(source)
        r=run('fix',path);record('fix_no_modifica_fuente_valida',r,r['exit']==0 and path.read_text()==source)
        r=run('fmt',path);first=path.read_bytes();record('fmt_fuente_valida',r,r['exit']==0)
        r=run('fmt',path);record('fmt_idempotente',r,r['exit']==0 and path.read_bytes()==first)
        r=run('run','--no-jit',path);record('fmt_conserva_literal',r,r['exit']==0 and r['stdout']=='https://host/a//b;{x}\n')
        r=run('fmt','--check',path);record('fmt_check_formateado',r,r['exit']==0 and path.read_bytes()==first)
        bad='texto url = "https://host/a"\nimprimir(url)\n';path.write_text(bad)
        r=run('fix',path);record('fix_url_invalida_no_corrompe',r,path.read_text()==bad or (r['exit']==0 and '"https://host/a"' in path.read_text()))
        path.write_text('sea x = ;\n');before=path.read_bytes()
        r=run('fix',path);record('fix_rechaza_sin_escribir',r,r['exit']!=0 and path.read_bytes()==before)
        r=run('fmt',path);record('fmt_rechaza_sin_escribir',r,r['exit']!=0 and path.read_bytes()==before)
        r=run('lint',root/'missing.nv');record('lint_archivo_inexistente',r,r['exit']!=0)
        path.write_text('sea x = ;\n');r=run('lint',path);record('lint_sintaxis_invalida',r,r['exit']!=0)
        for name,code,expected in [('test_ok','funcion booleano test_uno() { retornar verdadero; }\n',True),('test_falla','funcion booleano test_uno() { retornar falso; }\n',False),('test_error','funcion booleano test_uno() { sea x = ; }\n',False),('test_globales','entero valor = 7;\nfuncion booleano test_uno() { retornar valor == 7; }\n',True),('test_aislamiento','entero valor=7;\nfuncion booleano test_uno() { booleano ok=valor==7; valor=8; retornar ok; }\nfuncion booleano test_dos() {booleano ok=valor==7; valor=9; retornar ok;}\n',True),('test_no_ejecuta_main','entero valor=7;\nfuncion entero main() {entero z=0; retornar 1/z;}\nfuncion booleano test_uno() {retornar valor==7;}\n',True)]:
            path.write_text(code);r=run('test',path);record(name,r,(r['exit']==0)==expected)
        r=run('new','proyecto_prueba');record('proyecto_crear',r,r['exit']==0 and (root/'proyecto_prueba'/'lumen.toml').exists())
        project=root/'proyecto_prueba';main=project/'src/main.nv'
        if main.exists():
            r=run('check',main);record('proyecto_main_valido',r,r['exit']==0)
        if os.name=='posix':
            tree=root/'tree';tree.mkdir();(tree/'cycle').symlink_to(tree,target_is_directory=True)
            r=run('fmt',tree);record('fmt_rechaza_ciclo_symlink',r,r['exit']!=0 and r['stderr']!='TIMEOUT')
            r=run('new','proyecto"comillas');quoted=root/'proyecto"comillas'
            record('proyecto_nombre_escapado',r,r['exit']==0)
            r=run('pack',quoted,'-o',root/'quoted.lmp');record('pack_manifest_nombre_escapado',r,r['exit']==0 and (root/'quoted.lmp').exists())
            r=run('unpack',root/'quoted.lmp',root/'unpacked');record('pack_unpack_proyecto',r,r['exit']==0 and (root/'unpacked/lumen.toml').exists())
        r=run('install','paquete_que_no_existe_123');record('install_desconocido_exit_no_cero',r,r['exit']!=0)
        src=root/'local';src.mkdir();(src/'main.nv').write_text('imprimir(42);\n')
        r=run('install',src);dest=root/'home/.lumen/lumen_cache/local/main.nv';record('install_local',r,r['exit']==0 and dest.exists() and dest.read_text()=='imprimir(42);\n')
        r=run('install',src);record('install_no_sobrescribe',r,r['exit']!=0)
        if os.name=='posix':
            linked=root/'linked';linked.mkdir();(linked/'cycle').symlink_to(linked,target_is_directory=True)
            r=run('install',linked);record('install_rechaza_enlaces',r,r['exit']!=0 and not (root/'home/.lumen/lumen_cache/linked').exists())
        pkg=root/'bad.tgz'
        with tarfile.open(pkg,'w:gz') as tar:
            info=tarfile.TarInfo('../escape');info.size=3;tar.addfile(info,io.BytesIO(b'bad'))
        r=run('unpack',pkg,root/'dest');record('unpack_rechaza_traversal',r,r['exit']!=0 and not (root/'escape').exists() and not (root/'dest').exists())
    counts={s:sum(r['status']==s for r in results) for s in ['PASS','FAIL']}
    (a.out/'resultado.json').write_text(json.dumps(dict(counts=counts,cli_sha256=hashlib.sha256(a.lumen.read_bytes()).hexdigest(),results=results),ensure_ascii=False,indent=2)+'\n')
    print(counts);return bool(counts['FAIL'])

if __name__=='__main__':raise SystemExit(main())
