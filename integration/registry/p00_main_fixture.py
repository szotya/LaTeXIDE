"""Caller-bound P00 main-admission fixtures for maintained macOS verification.

This adapter never builds a library, discovers a tool, authenticates a Session or
changes a test selection. The caller supplies a retained normal-FFI witness.
"""
from __future__ import annotations
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import shutil
import stat
import sys

CARRIER = 'crates/latexide-ffi/src/runtime_main_admission_tests.rs'
CARRIER_SHA256 = 'f2654898d86d22e49834c3b7d6e7282b64ec4cb14b8dc724bdb160309ea9309b'
CONTEXT_ENV = 'P00_MAIN_VERIFICATION_CONTEXT'
WITNESS_ENV = 'P00_MAIN_NORMAL_WITNESS'
ENV = ('P00_MAIN_ADMISSION_FIXTURES', 'P00_MAIN_ADMISSION_NONCE',
       'P00_MAIN_EXPECTED_PARENT', 'P00_MAIN_SOURCE_SHA256')
PREFIX = 'runtime::main_admission_tests::'
METHODS = tuple(PREFIX+n for n in (
    'main_admission_retained_replace_apply_undo_redo',
    'main_admission_dirty_capture_explicit_save',
    'main_admission_composition_refusal_consumption',
    'main_admission_observer_history_pending_failure',
    'main_admission_stale_foreign_aba_preservation',
    'main_admission_bom_crlf_unicode_save_history'))
FIXTURES = ('ma01', 'ma02', 'ma03', 'ma04-definite', 'ma04-uncertain', 'ma05', 'ma06')

def require(ok, message):
    if not ok:
        raise ValueError(message)

def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':')).encode()

def binding(path):
    path=Path(path)
    s=path.lstat()
    require(stat.S_ISREG(s.st_mode) and not path.is_symlink() and s.st_nlink==1,
            'P00 file kind/link changed')
    h=hashlib.sha256()
    with path.open('rb') as f:
        for raw in iter(lambda:f.read(1024*1024),b''):h.update(raw)
    after=path.lstat()
    require((s.st_dev,s.st_ino,s.st_size,s.st_mode)==(after.st_dev,after.st_ino,after.st_size,after.st_mode),
            'P00 file changed while hashing')
    return {'path':str(path), 'sha256':h.hexdigest(), 'bytes':s.st_size, 'mode':stat.S_IMODE(s.st_mode)}

def bound(row):
    require(type(row) is dict and {'path','sha256'}.issubset(row)
            and set(row).issubset({'path','sha256','bytes','mode','kind'}), 'P00 invalid file binding')
    actual=binding(row['path'])
    require(all(actual[k]==v for k,v in row.items() if k!='kind')
            and row.get('kind','file') in ('file','command_log'), 'P00 stale bound file')
    return row

def bound_image(row):
    # P01 images additionally bind device/inode/uid; retain every supplied field.
    require(type(row) is dict, 'P00 invalid image binding')
    base={'path','sha256','bytes','mode','kind'}
    identities={'device','inode','uid'}
    extra=set(row)-base
    require(not extra or extra==identities, 'P00 unknown/incomplete image identity')
    if not extra:
        return bound(row)
    require(row.get('kind')=='file' and all(type(row[k]) is int for k in identities),
            'P00 invalid image identity')
    path=Path(row['path']);before=path.lstat()
    bound({k:v for k,v in row.items() if k in base})
    after=path.lstat()
    require((before.st_dev,before.st_ino,before.st_uid,before.st_size,before.st_mode,before.st_nlink)
            ==(after.st_dev,after.st_ino,after.st_uid,after.st_size,after.st_mode,after.st_nlink)
            and (after.st_dev,after.st_ino,after.st_uid)==(row['device'],row['inode'],row['uid']),
            'P00 image identity changed')
    return row

def private(path, directory=False):
    require(os.name=='posix','P00 private descriptor backend unavailable')
    path=Path(path)
    require(path.is_absolute() and path.resolve(strict=True)==path, 'P00 noncanonical private path')
    s=path.lstat()
    require(s.st_uid==os.getuid() and not path.is_symlink()
            and stat.S_IMODE(s.st_mode)==(0o700 if directory else 0o600)
            and (stat.S_ISDIR(s.st_mode) if directory else stat.S_ISREG(s.st_mode)),
            'P00 private owner/kind/mode changed')
    if not directory:
        require(s.st_nlink==1, 'P00 private hardlink')
    return {'path':str(path), 'device':s.st_dev, 'inode':s.st_ino,
            'uid':s.st_uid, 'mode':stat.S_IMODE(s.st_mode)}

def read(path):
    private(path)
    raw=Path(path).read_bytes()
    require(len(raw)<=1024*1024, 'P00 metadata quota')
    return json.loads(raw)

def write(path, value):
    path=Path(path)
    with path.open('x', encoding='utf-8') as f:
        json.dump(value,f,sort_keys=True,indent=2);f.write('\n')
    path.chmod(0o600)

def catalog(root, platform=sys.platform):
    root=Path(root)
    if platform!='darwin':
        return None
    path=root/CARRIER
    if not path.exists():
        registration=root/'crates/latexide-ffi/src/runtime.rs'
        require(not registration.is_file() or 'mod main_admission_tests;' not in registration.read_text(),
                'P00 registered carrier missing')
        return None
    require(binding(path)['sha256']==CARRIER_SHA256, 'P00 caller-pinned carrier changed')
    source=path.read_text()
    names=tuple(PREFIX+x for x in re.findall(r'#\[test\]\s*fn\s+(main_admission_\w+)\s*\(',source))
    require(names==METHODS, 'P00 incomplete/changed method catalog')
    oracles=dict(re.findall(r'done\("([^"]+)","([^"]+)"\)',source))
    require(len(oracles)==6 and set(oracles)=={'ma01','ma02','ma03','ma04','ma05','ma06'},
            'P00 oracle catalog missing')
    return {'carrier':binding(path), 'methods':list(METHODS), 'oracles':oracles}

def witness(root, path, source_sha256):
    row=bound(binding(path));data=read(path)
    require(data.get('schema')=='p00-normal-ffi-witness-v1' and data.get('cargo_exit')==0
            and data.get('normal_cfg_test') is False and data.get('fresh_target') is True,
            'P00 missing fresh normal-FFI witness')
    require(data.get('source_root')==str(Path(root).resolve())
            and data.get('source_sha256')==source_sha256
            and re.fullmatch('[0-9a-f]{64}',source_sha256), 'P00 witness source mismatch')
    files=data['source_files']
    require(type(files) is list and files and hashlib.sha256(canonical(files)).hexdigest()==source_sha256,
            'P00 external source catalog mismatch')
    for f in files:
        relative=Path(f['path'])
        require(not relative.is_absolute() and '..' not in relative.parts, 'P00 source escape')
        require(not any((Path(root)/parent).is_symlink() for parent in (relative,*relative.parents)),
                'P00 source parent symlink')
        current=binding(Path(root)/relative)
        require(current['sha256']==f['sha256'] and current['bytes']==f['bytes']
                and current['mode']==data['source_modes'][f['path']], 'P00 stale source')
    for name in ('normal_Core','normal_FFI','cargo_tool'):
        bound(data[name])
    for name in ('normal_Core','normal_FFI'):
        with Path(data[name]['path']).open('rb') as f:
            require(f.read(8)==b'!<arch>\n','P00 normal archive kind mismatch')
    for role,crate in [('core','latexide_core'),('ffi','latexide_ffi')]:
        r=read(bound(data['compiler_records'][role])['path'])
        a=r['argv']
        require(r['exit_code']==0 and r['wait_reaped'] is True and '--test' not in a
                and '--crate-name' in a and a[a.index('--crate-name')+1]==crate,
                'P00 non-normal compiler witness')
    ffi=read(data['compiler_records']['ffi']['path'])
    require('latexide_core='+data['Core_extern_compiled_path'] in ffi['argv'],
            'P00 normal Core extern linkage mismatch')
    return {'receipt':row, 'source_sha256':source_sha256,
            'normal_Core':data['normal_Core'], 'normal_FFI':data['normal_FFI'],
            'cargo_tool':data['cargo_tool']}

def create_context(root, directory, run_id, source_sha256, command, env):
    require(catalog(root) is not None, 'P00 empty selection')
    require(re.fullmatch('[0-9a-f]{32}',run_id) is not None, 'P00 run nonce')
    require(WITNESS_ENV in env, 'P00 normal-FFI witness not provided')
    w=witness(root, Path(env[WITNESS_ENV]), source_sha256)
    executable=shutil.which(command[0],path=env.get('PATH'))
    require(executable and binding(Path(executable).resolve(strict=True))==w['cargo_tool'],
            'P00 witness/current Cargo tool mismatch')
    directory=Path(directory);directory.mkdir(mode=0o700)
    private(directory,True)
    value={'schema':1,'root':str(Path(root).resolve()),'run_id':run_id,
           'source_sha256':source_sha256,'command':command,'witness':w,
           'helper':binding(Path(__file__).resolve()),'controller_pid':os.getpid(),
           'directory':str(directory),'catalog':catalog(root)}
    path=directory/'context.json';write(path,value)
    return {'path':str(path),'binding':binding(path)}

def prepare_launch(name, argv, root, log, env):
    if CONTEXT_ENV not in env:
        return None
    ctx=read(env[CONTEXT_ENV]);require(ctx['root']==str(Path(root).resolve()), 'P00 wrong launch root')
    mode=None
    if name=='rust-workspace':
        require(argv==ctx['command'],'P00 Cargo command changed');mode='cargo'
    elif name.startswith('normal-') and '--list' not in argv and re.fullmatch(r'latexide_ffi-[0-9a-f]+',Path(argv[0]).name):
        require(Path(argv[0]).resolve(strict=True).is_relative_to(Path(root).resolve()/'target'),
                'P00 image outside current target');mode='image'
    if mode is None:
        return None
    witness(root,ctx['witness']['receipt']['path'],ctx['source_sha256']);bound(ctx['helper'])
    require(ctx['controller_pid']==os.getpid(),'P00 controller changed')
    directory=Path(ctx['directory'])/('process-'+secrets.token_hex(16));directory.mkdir(mode=0o700)
    fixture=directory/'fixtures';fixture.mkdir(mode=0o700);nonce=secrets.token_hex(32)
    executable=Path(shutil.which(argv[0],path=env.get('PATH'))).resolve(strict=True)
    spec={'schema':1,'context':binding(env[CONTEXT_ENV]),'context_path':env[CONTEXT_ENV],
          'controller_pid':os.getpid(),'mode':mode,'command':argv,'executable':binding(executable),
          'fixture':private(fixture,True),'nonce':nonce,'source_sha256':ctx['source_sha256'],
          'directory':str(directory),'raw_log':str(log)}
    path=directory/'spec.json';write(path,spec)
    return {'spec':binding(path),'context':binding(env[CONTEXT_ENV]),'directory':str(directory),
            'launcher':[sys.executable,str(Path(__file__).resolve()),'--exec',str(path),'--',*argv]}

def launch_main(spec_path, argv):
    spec=read(spec_path);ctx=read(bound(spec['context'])['path']);bound(ctx['helper'])
    require(argv==spec['command'] and spec['controller_pid']==os.getppid(), 'P00 argv/parent changed')
    require(re.fullmatch('[0-9a-f]{64}',spec['nonce']) is not None,'P00 invalid nonce')
    require(private(spec['fixture']['path'],True)==spec['fixture'],'P00 fixture replaced')
    bound(spec['executable']);witness(ctx['root'],ctx['witness']['receipt']['path'],spec['source_sha256'])
    expected=os.getpid() if spec['mode']=='cargo' else spec['controller_pid']
    require(spec['mode'] in ('cargo','image') and expected>0,'P00 invalid process role')
    env=dict(os.environ)
    for key in (*ENV,CONTEXT_ENV,WITNESS_ENV):env.pop(key,None)
    env.update(P00_MAIN_ADMISSION_FIXTURES=spec['fixture']['path'],P00_MAIN_ADMISSION_NONCE=spec['nonce'],
               P00_MAIN_EXPECTED_PARENT=str(expected),P00_MAIN_SOURCE_SHA256=spec['source_sha256'])
    write(Path(spec['directory'])/'launch.json',{'spec':binding(spec_path),'pid':os.getpid(),
          'controller_pid':os.getppid(),'expected_Rust_parent':expected,'mode':spec['mode'],
          'command':argv,'executable':spec['executable'],'environment':{k:env[k] for k in ENV}})
    os.execve(spec['executable']['path'],argv,env)

def process_observation(process, child_pid, command):
    spec=read(bound(process['spec'])['path']);bound(process['context'])
    launch=read(Path(process['directory'])/'launch.json')
    require(launch['spec']==process['spec'] and launch['pid']==child_pid
            and launch['command']==command==spec['command'] and launch['controller_pid']==spec['controller_pid'],
            'P00 launch receipt mismatch')
    expected=child_pid if spec['mode']=='cargo' else spec['controller_pid']
    require(launch['expected_Rust_parent']==expected,'P00 expected parent mismatch')
    return {**process,'launch':binding(Path(process['directory'])/'launch.json'),
            'child_pid':child_pid,'expected_Rust_parent':expected}

def marker_observation(raw, spec, launch, cat):
    # --nocapture places the first stdout marker after a libtest header.
    raw=re.sub(r'^test ('+'|'.join(re.escape(n) for n in METHODS)+r') \.\.\. (?=P00_MAIN_)','',raw,flags=re.M)
    parents=re.findall(r'^P00_MAIN_PARENT ([0-9a-f]{64}) (\d+) (\d+)$',raw,re.M)
    require(len(parents)==1 and parents[0][0]==spec['nonce'] and int(parents[0][2])==launch['expected_Rust_parent']
            and int(parents[0][1])>0, 'P00 missing/foreign parent marker')
    sources=re.findall(r'^P00_MAIN_SOURCE ([0-9a-f]{64}) ([0-9a-f]{64})$',raw,re.M)
    require(sources==[(spec['nonce'],spec['source_sha256'])],'P00 source marker mismatch')
    fixtures=re.findall(r'^P00_MAIN_FIXTURE ([0-9a-f]{64}) ([A-Za-z0-9-]+)$',raw,re.M)
    require(Counter(fixtures)==Counter((spec['nonce'],name) for name in FIXTURES),'P00 incomplete fixture markers')
    dones=re.findall(r'^P00_MAIN_DONE ([0-9a-f]{64}) (ma\d\d)$',raw,re.M)
    require(Counter(dones)==Counter((spec['nonce'],name) for name in cat['oracles']),'P00 zero/missing/duplicate done')
    oracles=re.findall(r'^P00_MAIN_ORACLE (ma\d\d) (\S+)$',raw,re.M)
    require(Counter(oracles)==Counter(cat['oracles'].items()),'P00 exact oracle mismatch')
    return {'Rust_pid':int(parents[0][1]),'parent':int(parents[0][2]),'source_sha256':spec['source_sha256'],
            'fixture_labels':list(FIXTURES),'oracle_ids':sorted(cat['oracles'])}

def observe_record(root, record, image, context):
    require(record['status']=='passed' and record['exit_code']==0 and not record['timed_out'], 'P00 process failed')
    process=record.get('p00_process');require(type(process) is dict,'P00 missing per-process admission')
    obs=process_observation(process,record['child_pid'],record['command'])
    spec=read(process['spec']['path']);launch=read(obs['launch']['path'])
    require(spec['source_sha256']==context['source_sha256'],'P00 phase source changed')
    if spec['mode']=='image':
        bound_image(image['binary'])
        require(spec['executable']=={k:image['binary'][k] for k in ('path','sha256','bytes','mode')},
                'P00 actual unit image changed')
    require(image['target']=='latexide_ffi' and Path(image['src_path']).resolve()==Path(root).resolve()/'crates/latexide-ffi/src/lib.rs',
            'P00 wrong compiler-emitted unit target')
    raw=Path(bound(record['log'])['path']).read_text()
    markers=marker_observation(raw,spec,launch,catalog(root))
    return {'process':obs,'image':image,'markers':markers,'raw':record['log']}

def qualify(root, record, p01_proof, context, parse_outcomes):
    ctx=read(bound(context['binding'])['path']);witness(root,ctx['witness']['receipt']['path'],ctx['source_sha256'])
    proof_before=bound(binding(p01_proof))
    proof_path=Path(proof_before['path']);proof_raw=proof_path.read_bytes()
    require(len(proof_raw)<=1024*1024,'P00 P01 proof quota')
    require(len(proof_raw)==proof_before['bytes']
            and hashlib.sha256(proof_raw).hexdigest()==proof_before['sha256'],
            'P00 P01 proof bytes changed during admission/read')
    require(binding(proof_path)==proof_before,'P00 P01 proof changed during admission/read')
    proof=json.loads(proof_raw);images=proof['images']
    matches=[(i,x) for i,x in enumerate(images) if x['target']=='latexide_ffi' and Path(x['src_path']).resolve()==Path(root).resolve()/'crates/latexide-ffi/src/lib.rs']
    require(len(matches)==1,'P00 missing/duplicate emitted FFI image')
    i,image=matches[0];require(image['fresh'] is False,'P00 stale compiled unit image')
    normal=proof['normal'][i];cat=catalog(root)
    raw=Path(bound(normal['log'])['path']).read_text()
    events=[(name,status) for name,status in parse_outcomes(raw)['events'] if name.startswith(PREFIX)]
    require(Counter(events)==Counter((name,'ok') for name in cat['methods']), 'P00 unknownskip/missing named outcome')
    rows=[observe_record(root,record,image,ctx),observe_record(root,normal,image,ctx)]
    require(rows[0]['process']['directory']!=rows[1]['process']['directory'],'P00 reused process fixture')
    require(binding(proof_path)==proof_before,'P00 P01 proof changed during qualification')
    return {'schema':1,'context':context,'witness':ctx['witness'],'methods':cat['methods'],
            'Cargo_and_normal_are_separate_process_observations':True,'unique_methods':6,
            'method_observations':12,'PASS_observations':12,'FAIL':0,'ignored':0,'UNRUN':0,'records':rows,
            'p01_proof':proof_before,'source_sha256':ctx['source_sha256']}

def validate(root, record, p01_proof, parse_outcomes):
    require('p00_context' in record and 'p00_main_admission' in record,'P00 qualification missing')
    expected=qualify(root,record,p01_proof,record['p00_context'],parse_outcomes)
    require(expected==record['p00_main_admission'],'P00 retained qualification changed')
    return expected

if __name__=='__main__':
    require(len(sys.argv)>5 and sys.argv[1]=='--exec' and sys.argv[3]=='--','P00 explicit launcher argc')
    launch_main(Path(sys.argv[2]),sys.argv[4:])
