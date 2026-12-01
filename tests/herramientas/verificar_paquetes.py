#!/usr/bin/env python3
"""Contrato 0006: productor sin tar externo y publicación con rollback de errores."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import time


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--lumen',required=True,type=Path)
    parser.add_argument('--out',required=True,type=Path)
    args=parser.parse_args();args.out.mkdir(parents=True,exist_ok=True)
    cli=str(args.lumen.resolve());results=[]
    with tempfile.TemporaryDirectory(prefix='lumen_pkg_0006_') as directory:
        root=Path(directory);env=os.environ.copy();env['HOME']=str(root/'home');env.pop('APPDATA',None)
        def run(*arguments,cwd=None,no_path=False):
            setting=env.copy()
            if no_path:setting['PATH']=''
            start=time.monotonic()
            try:
                p=subprocess.run([cli,*map(str,arguments)],cwd=cwd or root,env=setting,capture_output=True,text=True,timeout=20)
                return dict(command=[cli,*map(str,arguments)],cwd=str(cwd or root),exit=p.returncode,stdout=p.stdout,stderr=p.stderr,seconds=time.monotonic()-start)
            except subprocess.TimeoutExpired:
                return dict(exit=None,stdout='',stderr='TIMEOUT',seconds=time.monotonic()-start)
        def record(name,actual,passed):
            results.append(dict(case=name,status='PASS' if passed else 'FAIL',actual=actual));print(results[-1]['status'],name,flush=True)
        source=root/'source';r=run('new',source);record('proyecto_origen',r,r['exit']==0)
        (source/'target').mkdir();(source/'target/stale.nv').write_text('bad');(source/'stale.o').write_bytes(b'compiled');(source/'old.lmp').write_bytes(b'archive');(source/'bare_binary').write_bytes(b'\x7fELFcompiled')
        output=root/'one.lmp';r=run('pack',source,'-o',output,no_path=True);record('pack_sin_tar_en_PATH',r,r['exit']==0 and output.exists())
        other=root/'two.lmp';r=run('pack',source,'-o',other);record('pack_determinista',r,r['exit']==0 and output.read_bytes()==other.read_bytes())
        with tarfile.open(output,'r:gz') as archive:
            names=archive.getnames();safe=not any(n in names for n in ['target','target/stale.nv','stale.o','old.lmp','bare_binary']) and 'src/main.nv' in names
        record('sin_compilados_ni_paquetes',dict(names=names),safe)
        before=output.read_bytes();r=run('pack',source,'-o',output);record('pack_no_sobrescribe',r,r['exit']!=0 and output.read_bytes()==before)
        r=run('pack',source,'-o',source/'self.lmp');record('pack_rechaza_salida_dentro_origen',r,r['exit']!=0 and not (source/'self.lmp').exists())
        extracted=root/'extracted';r=run('unpack',output,extracted);record('roundtrip_bytes',r,r['exit']==0 and (source/'src/main.nv').read_bytes()==(extracted/'src/main.nv').read_bytes())
        if os.name=='posix':
            (source/'linked.nv').symlink_to(source/'src/main.nv');bad=root/'bad.lmp';r=run('pack',source,'-o',bad);record('pack_rechaza_enlace_sin_salida',r,r['exit']!=0 and not bad.exists());(source/'linked.nv').unlink()
        project=root/'project';run('new',project)
        local=root/'local_pkg';local.mkdir();(local/'main.nv').write_text('imprimir(42);\n')
        cache=root/'home/.lumen/lumen_cache'
        manifest=project/'lumen.toml';original=manifest.read_bytes();manifest.write_text('invalido [')
        r=run('install',local,cwd=project);record('manifest_invalido_sin_publicar',r,r['exit']!=0 and not (project/'pkgs/local_pkg').exists() and not (cache/'local_pkg').exists() and manifest.read_text()=='invalido [')
        manifest.write_bytes(original);lock=project/'lumen.lock';lock.write_text('paquete=1\n')
        r=run('install',local,cwd=project);record('lock_invalido_sin_publicar',r,r['exit']!=0 and not (project/'pkgs/local_pkg').exists() and not (cache/'local_pkg').exists() and manifest.read_bytes()==original and lock.read_text()=='paquete=1\n');lock.unlink()
        r=run('install',local,cwd=project);record('install_confirma_dos_destinos',r,r['exit']==0 and (project/'pkgs/local_pkg/main.nv').read_bytes()==(cache/'local_pkg/main.nv').read_bytes())
        record('lock_sha256_no_fnv',dict(lock=lock.read_text()),'sha256-tree-v1:' in lock.read_text() and 'formato = 2' in lock.read_text() and 'fnv64:' not in lock.read_text())
        before_manifest=manifest.read_bytes();before_lock=lock.read_bytes();r=run('install',local,cwd=project);record('repeticion_no_cambia_metadatos',r,r['exit']!=0 and manifest.read_bytes()==before_manifest and lock.read_bytes()==before_lock)
        r=run('install',output,cwd=project);record('install_formato_lmp',r,r['exit']==0 and (project/'pkgs/one/src/main.nv').exists() and (cache/'one/src/main.nv').exists())
        r=run('install','git+file://'+str(root/'absent_repo'),cwd=project);record('git_fallido_sin_publicar',r,r['exit']!=0 and not (project/'pkgs/absent_repo').exists() and not (cache/'absent_repo').exists())
        r=run('install','git+ext::malicious',cwd=project);record('git_rechaza_protocolo_ext',r,r['exit']!=0)
        pending=list(root.rglob('.lumen-transaccion-*'));record('sin_staging_abandonado',dict(paths=[str(p) for p in pending]),not pending)
    counts={status:sum(r['status']==status for r in results) for status in ['PASS','FAIL']}
    (args.out/'resultado.json').write_text(json.dumps(dict(counts=counts,cli_sha256=hashlib.sha256(args.lumen.read_bytes()).hexdigest(),results=results),ensure_ascii=False,indent=2)+'\n')
    print(counts);return bool(counts['FAIL'])

if __name__=='__main__':raise SystemExit(main())
