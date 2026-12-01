#!/usr/bin/env python3
"""Matriz 0–36: ejecuciones acotadas y clasificación explícita de cada casilla.
No convierte ausencia de pruebas ni una comparación entre motores en un PASS.
"""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import resource
import signal
import subprocess
import time
from catalogo import catalogo
from casos import CASOS
from numericos import CASOS_NUMERICOS
from compuestos import CASOS_COMPUESTOS
from concurrencia import CASOS_CONCURRENCIA
from fuzz_cargas import CASOS_CARGAS

ROOT=Path(__file__).resolve().parents[2]
MODES=['vm','jit','c','rust','llvm']


def limits():
    resource.setrlimit(resource.RLIMIT_CPU,(30,30))
    resource.setrlimit(resource.RLIMIT_AS,(768*1024*1024,768*1024*1024))
    resource.setrlimit(resource.RLIMIT_FSIZE,(32*1024*1024,32*1024*1024))
    resource.setrlimit(resource.RLIMIT_CORE,(0,0))


def run(command,cwd,tag,timeout=35):
    start=time.monotonic(); ram=cwd/(tag+'.ram'); wrapped=command
    if Path('/usr/bin/time').exists(): wrapped=['/usr/bin/time','-f','%M','-o',str(ram),*command]
    # glibc can reserve 64 MiB arenas per contending worker. Keep that
    # reservation explicit under RLIMIT_AS; this is test configuration,
    # not a global-memory promise or a change to the language allocator.
    env=dict(os.environ, MALLOC_ARENA_MAX='2')
    p=subprocess.Popen(wrapped,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,
                       env=env, start_new_session=True,preexec_fn=limits if os.name=='posix' else None)
    timed_out=False
    try: stdout,stderr=p.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        timed_out=True;os.killpg(p.pid,signal.SIGKILL);stdout,stderr=p.communicate()
    try: peak=int(ram.read_text().splitlines()[-1])
    except (OSError,ValueError,IndexError): peak=None
    return dict(command=command,exit=p.returncode,stdout=stdout,stderr=stderr,
                seconds=time.monotonic()-start,peak_ram_kib=peak,timeout=timed_out)


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--lumen',type=Path,required=True);p.add_argument('--out',type=Path,required=True)
    p.add_argument('--evidence',type=Path,help='Directorio con resultados específicos de cabeceras/respuesta/opciones/tls/herramientas')
    p.add_argument('--http-server-evidence',type=Path,help='HTTP mínimo, mismo CLI y cinco motores; sólo HTTP server 15/29, no sin imports.')
    p.add_argument('--server-evidence',type=Path,help='resultado.json del servidor TCP, mismo CLI y cinco motores; sólo casillas servidor/accept concretas.')
    p.add_argument('--tcp-evidence',type=Path,help='Directorio con subcarpetas tcp/presion/transicion; solo mismo CLI y cinco modos.')
    p.add_argument('--fuzz-evidence',type=Path,help='resultado.json del runner 0010; solo evidencia con el mismo CLI')
    p.add_argument('--bloque',choices=['todos','base','numerico','compuestos','concurrencia','cargas'],default='todos',help='Ejecución aislada por bloque; todos incluye base, numérico, compuestos, concurrencia y cargas.')
    p.add_argument('--caso',action='append',help='Ejecutar solo casos nombrados del bloque elegido; no hereda evidencia de otros casos.')
    a=p.parse_args();out=a.out.resolve();out.mkdir(parents=True,exist_ok=True);cli=str(a.lumen.resolve());results=[]
    selected = {'base':CASOS,'numerico':CASOS_NUMERICOS,'compuestos':CASOS_COMPUESTOS,'concurrencia':CASOS_CONCURRENCIA,'cargas':CASOS_CARGAS,'todos':CASOS+CASOS_NUMERICOS+CASOS_COMPUESTOS+CASOS_CONCURRENCIA+CASOS_CARGAS}[a.bloque]
    if a.caso:
        unknown=set(a.caso)-{c['name'] for c in selected}
        if unknown: p.error('Casos desconocidos para el bloque: '+', '.join(sorted(unknown)))
        selected=[c for c in selected if c['name'] in a.caso]
    for case in selected:
        source=out/(case['name']+'.nv');source.write_text(case['code'],encoding='utf-8')
        for mode in MODES:
            name=case['name']+'_'+mode;build=None;size=None
            if mode in ['vm','jit']:
                command=[cli,'run','--no-jit' if mode=='vm' else '--jit','-L',str(ROOT/'stdlib'),str(source)]
            else:
                exe=out/(name+'.bin');build=run([cli,'build','--aot',mode,'-L',str(ROOT/'stdlib'),str(source),'-o',str(exe)],out,name+'_build')
                if build['exit']!=0:
                    results.append(dict(case=case['name'],mode=mode,status='FAIL',build=build,expected=case['expected'],coverage=case['coverage']));print('FAIL build',name,flush=True);continue
                command=[str(exe)];size=exe.stat().st_size
            actual=run(command,out,name)
            ok=actual['exit']==0 and actual['stdout']==case['expected'] and not actual['stderr'] and not actual['timeout']
            results.append(dict(case=case['name'],mode=mode,status='PASS' if ok else 'FAIL',expected=case['expected'],actual=actual,build=build,executable_bytes=size,coverage=case['coverage']))
            print(results[-1]['status'],name,flush=True)
    rows=catalogo()
    # Explicit scope decisions, not inferred support from lack of execution.
    excluded_sections={18:'FFI arbitraria pública fuera de la superficie estándar; módulos nativos tipados no equivalen a esta prueba.',
                       19:'ABI/punteros/syscalls/layout público no forman parte del contrato de este lenguaje de alto nivel.'}
    meta_sections={33,34,35}
    for row in rows:
        if row['section'] in excluded_sections:
            row.update(status='NO SOPORTADO',reason=excluded_sections[row['section']])
        elif row['section'] in meta_sections:
            row.update(status='NO APLICA',reason='Plantilla de registro o taxonomía; no es una prueba funcional. Ver ejecuciones.json y reporte.')
        elif a.bloque!='base' and row['section']==1 and row['label'] in ['i8','i16','i32','i128','u8','u16','u32','u64','u128','f32']:
            row.update(status='NO SOPORTADO',reason='La superficie estándar ofrece entero/integer i64 y decimal/float f64; no este ancho o signo independiente. No se emula ni se considera PASS.')
        elif row['section']==7 and row['label'] in ['Free normal','Free repetido','Double free','Uso después de liberar']:
            row.update(status='NO APLICA',reason='No hay free ni punteros públicos; no implica ausencia de fallos internos de memoria.')
        matches=[(i,r) for i,r in enumerate(results) if [row['section'],row['label']] in [list(c) for c in r['coverage']]]
        if matches:
            row.update(status='PASS' if all(r['status']=='PASS' for _,r in matches) else 'FAIL',
                       reason='Casos pequeños identificados; no extrapolar a otros tamaños, entradas o plataformas.',
                       evidence=[f'ejecuciones.json#/results/{i}' for i,_ in matches])
        if (row['section']==28 and not matches) or any(x in row['label'] for x in ['1 GB','Out of memory','stack overflow','1 hora']):
            row.update(status='NO EJECUTADO',reason='Carga extrema no ejecutada en este entorno compartido; requiere aislamiento y presupuesto específico.')
    external={}
    if a.evidence:
        for name in ['cabeceras','respuesta','opciones','tls','herramientas']:
            path=a.evidence/name/'resultado.json'
            if path.exists():
                data=json.loads(path.read_text());external[name]=dict(path=str(path),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),counts=data.get('counts') or {state:sum(r.get('status')==state for r in data.get('results',[])) for state in ['PASS','FAIL','NO EJECUTADO']},binary_matches=data.get('cli_sha256',data.get('binary_sha256'))==hashlib.sha256(a.lumen.read_bytes()).hexdigest())
    for section,label,names in [(15,'HTTP client',['cabeceras','respuesta','opciones']),(15,'TLS',['tls']),
                                 (29,'HTTP client',['cabeceras','respuesta']),(0,'Con std',['cabeceras','respuesta'])]:
        if all(name in external and external[name]['binary_matches'] for name in names):
            passed=all(external[name]['counts'].get('PASS',0)>0 and external[name]['counts'].get('FAIL',0)==0 and external[name]['counts'].get('NO EJECUTADO',0)==0 for name in names)
            for row in rows:
                if row['section']==section and row['label']==label:
                    row.update(status='PASS' if passed else 'FAIL',reason='Contrato acotado de cliente HTTP/TLS local en cinco modos; no servicio externo ni todas las variantes del protocolo.',evidence=[f'ejecuciones.json#/external/{name}' for name in names])
    if a.fuzz_evidence:
        path=a.fuzz_evidence.resolve(); data=json.loads(path.read_text())
        matches=(data.get('cli_sha256')==hashlib.sha256(a.lumen.read_bytes()).hexdigest()
                 and data.get('binary_unchanged') is True)
        external['fuzz']=dict(path=str(path),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                              counts=data.get('counts',{}),binary_matches=matches)
        if matches:
            rs=data.get('results',[])
            mappings={'Tokens aleatorios':('frontend','tokens_'),
                      'Strings aleatorios':('frontend','texto_'),
                      'Unicode':('frontend','valido_unicode'),
                      'Código truncado':('frontend','truncado_'),
                      'Expresiones aleatorias':('generated','semilla_')}
            for row in rows:
                if row['section']!=25 or row['label'] not in mappings: continue
                kind,prefix=mappings[row['label']]
                subset=[(i,r) for i,r in enumerate(rs) if r.get('kind')==kind and r.get('case','').startswith(prefix)]
                if not subset: continue
                row.update(status='PASS' if all(r['status']=='PASS' for _,r in subset) else 'FAIL',
                           reason=('Corpus frontend acotado: solo robustez/salida normal salvo oráculos de aceptación explícitos; no corrección completa de diagnóstico.'
                                   if kind=='frontend' else 'Semillas reproducibles con oráculo Python independiente en cinco motores; no ausencia universal de wrong-code.'),
                           evidence=['ejecuciones.json#/external/fuzz'])
    if a.tcp_evidence:
        for name in ['tcp','presion','transicion']:
            path=a.tcp_evidence/name/'resultado.json'
            if path.exists():
                data=json.loads(path.read_text())
                external['tcp_'+name]=dict(path=str(path),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                    counts=data.get('counts',{}),binary_matches=data.get('cli_sha256')==hashlib.sha256(a.lumen.read_bytes()).hexdigest(),
                    modes=sorted({r.get('mode') for r in data.get('results',[])}))
        def tcp_pass(name):
            item=external.get('tcp_'+name,{})
            return (item.get('binary_matches') and item.get('counts',{}).get('PASS',0)>0
                    and item.get('counts',{}).get('FAIL',0)==0 and item.get('modes')==sorted(MODES))
        mappings=[(15,label,['tcp','transicion']) for label in ['TCP client','Connect','Send','Receive','Disconnect','1 conexión']]
        mappings += [(15,'100 conexiones',['presion']),(16,'API nativa',['presion']),
                     (22,'Networking',['tcp','presion']),(24,'Networking',['tcp','presion']),
                     (30,'TCP client',['presion'])]
        for section,label,names in mappings:
            if all('tcp_'+name in external for name in names):
                for row in rows:
                    if row['section']==section and row['label']==label:
                        row.update(status='PASS' if all(tcp_pass(n) for n in names) else 'FAIL',
                            reason='Cliente TCP opaco Linux/loopback en cinco motores; presión con exactamente 100 recursos simultáneos y 200 ecos, sin imports. No servidor LÚMEN, FFI pública, DNS, benchmark o ausencia universal de fugas.',
                            evidence=[f'ejecuciones.json#/external/tcp_{n}' for n in names])
    if a.server_evidence:
        path=a.server_evidence
        data=json.loads(path.read_text())
        matches=data.get('cli_sha256')==hashlib.sha256(a.lumen.read_bytes()).hexdigest()
        rs=data.get('results',[])
        modes=sorted({r.get('mode') for r in rs})
        # No basta una cuenta declarada: exigir fixture y GC explícitos por motor.
        required=all(any(r.get('mode')==mode and r.get('program')==program and r.get('case')=='fixture_independiente' and r.get('status')=='PASS' for r in rs)
                     for mode in MODES for program in ['basico-v4','presion'])
        required=required and all(any(r.get('mode')==mode and r.get('program')=='presion' and r.get('case')=='gc_observado' and r.get('status')=='PASS' for r in rs) for mode in ['c','rust','llvm'])
        passed=matches and modes==sorted(MODES) and required and data.get('counts',{}).get('PASS',0)>0 and not data.get('counts',{}).get('FAIL',0) and all(r.get('status')=='PASS' for r in rs)
        external['servidor_tcp']=dict(path=str(path),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),binary_matches=matches,counts=data.get('counts',{}),modes=modes)
        for row in rows:
            if (row['section'],row['label']) in [(15,'TCP server'),(15,'Accept'),(30,'TCP server')]:
                row.update(status='PASS' if passed else 'FAIL',reason='Servidor TCP opaco Linux/loopback: Python cliente independiente, cinco motores, 100 conexiones aceptadas y 32 escuchas vivas bajo GC sin imports. No HTTP/TLS/DNS, syscalls/FFI públicas, benchmark ni garantía global de memoria.',evidence=['ejecuciones.json#/external/servidor_tcp'])
    if a.http_server_evidence:
        path=a.http_server_evidence;data=json.loads(path.read_text());rs=data.get('results',[])
        matches=data.get('cli_sha256')==hashlib.sha256(a.lumen.read_bytes()).hexdigest()
        required=['stdout_completo','fragmentos','post_binario','cabeceras_limite','cuerpo_limite','linea_limite','64_campos','65_campos','cabeceras_exceso','cuerpo_exceso','linea_exceso','slow_cabecera','slow_cuerpo','relectura','respond_sin_leer','inyeccion']
        passed=matches and sorted(data.get('modes',[]))==sorted(MODES) and not data.get('sanitize') and all(r.get('status')=='PASS' for r in rs) and all(any(r.get('mode')==m and r.get('case')==c and r.get('status')=='PASS' for r in rs) for m in MODES for c in required)
        external['http_servidor']=dict(path=str(path),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),binary_matches=matches,counts=data.get('counts',{}),modes=data.get('modes',[]))
        for row in rows:
            if (row['section'],row['label']) in [(15,'HTTP server'),(29,'HTTP server')]:
                row.update(status='PASS' if passed else 'FAIL',reason='HTTP/1.1 mínimo GET/POST Linux, una petición/cierre: programas LÚMEN con módulo http_minimo, peers/oráculos Python independientes, cinco motores. Bytes/límites/deadlines/errores/framing. Sin TLS/framework/keep-alive; no acredita reto sin imports.',evidence=['ejecuciones.json#/external/http_servidor'])
    counts={s:sum(r['status']==s for r in rows) for s in ['PASS','FAIL','NO SOPORTADO','NO APLICA','NO EJECUTADO']}
    metadata=dict(block=a.bloque,cases=[c['name'] for c in selected],version=(ROOT/'VERSION').read_text().strip(),platform=platform.platform(),machine=platform.machine(),cpu=platform.processor(),
                  binary_sha256=hashlib.sha256(a.lumen.read_bytes()).hexdigest(),allocator_environment={'MALLOC_ARENA_MAX':'2'},limits='CPU 30 s; RAM virtual 768 MiB; archivos 32 MiB; timeout 35 s por subproceso.',
                  timing_note='Wall-clock observado: CLI debug. VM/JIT incluyen parseo/sema/codegen/startup; no son tiempos de ejecución puros. Pico RAM de GNU time por proceso; sin garantía global de memoria. No es benchmark de release ni prueba de fugas.')
    (out/'ejecuciones.json').write_text(json.dumps(dict(metadata=metadata,results=results,external=external),ensure_ascii=False,indent=2)+'\n')
    (out/'matriz.json').write_text(json.dumps(dict(counts=counts,rows=rows),ensure_ascii=False,indent=2)+'\n')
    with (out/'matriz.csv').open('w',newline='') as f:
        w=csv.writer(f);w.writerow(['id','section','title','group','label','status','reason','evidence'])
        for r in rows:w.writerow([r.get(k,'') for k in ['id','section','title','group','label','status','reason','evidence']])
    lines=['# Torture & Compatibility — pasada acotada','', '**No es una certificación completa de las secciones 0–36.** Cada casilla conserva una clasificación explícita.','','## Casillas', '',*[f'- {k}: {v}' for k,v in counts.items()], '',f"Ejecuciones concretas: {len(results)}; PASS: {sum(r['status']=='PASS' for r in results)}; FAIL: {sum(r['status']=='FAIL' for r in results)}.", '', metadata['limits'], '',metadata['timing_note'],'','## Estado por sección','', '| Sección | Título | PASS | FAIL | No soportado | No aplica | No ejecutado |','|---|---|---:|---:|---:|---:|---:|']
    for section in range(37):
        subset=[r for r in rows if r['section']==section]
        lines.append('| '+str(section)+' | '+subset[0]['title']+' | '+' | '.join(str(sum(r['status']==s for r in subset)) for s in counts)+' |')
    lines+=['','## Evidencia','', '- `matriz.csv` / `matriz.json`: cada punto del catálogo, sin omitir los no ejecutados.', '- `ejecuciones.json`: comandos, fuentes `.nv`, stdout, stderr, exit, tiempos, RAM y tamaños cuando están disponibles.', '- El bloque numérico usa oráculos Python de precisión arbitraria para wrap/división/módulo/bits; los booleanos decimales usan valores binarios exactos, no tolerancias elegidas después del resultado.', '- Los informes HTTP/herramientas externos se referencian con hash; casillas concretas se vinculan al contrato HTTP/TLS o TCP local cuando coincide el binario, nunca toda una sección.', '', '## Pendientes', '', 'Fuzzing específico adicional, concurrencia no cubierta por los casos acotados, tamaños extremos, benchmarks comparativos, bootstrap, HTTP servidor sin imports/TLS/otras variantes, variantes TCP no cubiertas y plataformas distintas de Linux requieren pasadas propias. No se declara seguridad absoluta, ausencia de fugas ni cancelación garantizada.']
    (out/'reporte.md').write_text('\n'.join(lines)+'\n');print(counts)
    return 1 if any(r['status']=='FAIL' for r in results) else 0

if __name__=='__main__':raise SystemExit(main())
