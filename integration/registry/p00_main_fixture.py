"""Caller-bound P00 main-admission fixtures for maintained macOS verification.

Ordinary admission consumes the caller's retained normal-FFI witness and never
authenticates a Session or changes selection. The explicit hosted CI and caller-pinned local producers
below builds the witness under the caller's Git HEAD and pinned toolchain.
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
REVIEW_SOURCE = 'crates/latexide-core/tests/publication_review_contract.rs'
REVIEW_METHODS = tuple('workspace::analysis::publication_review_tests::'+name for name in (
    'publication_unrelated_dirty_buffer_does_not_consume_analysis_overlay_budget',
    'publication_recovery_and_explicit_reopen_qualify_saved_baseline_without_save_ack',
    'publication_section_windows_require_a_verified_frontier_and_mandatory_title',
    'publication_preview_normalizes_crlf_and_rejects_invalid_text_and_retained_total',
    'publication_preview_accounts_for_encoded_bom_crlf_result_size'))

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
    with Path(path).open('rb') as source:
        raw=source.read(1024*1024+1)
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
        require(r['exit_code']==0 and r['wait_reaped'] is True and _normal_compiler_args(a)
                and '--crate-name' in a and a[a.index('--crate-name')+1]==crate,
                'P00 non-normal compiler witness')
    ffi=read(data['compiler_records']['ffi']['path'])
    require('latexide_core='+data['Core_extern_compiled_path'] in ffi['argv'],
            'P00 normal Core extern linkage mismatch')
    if 'caller_Git_HEAD' in data:
        require(_ci_output_binding(data['Core_extern_compiled_path'])==data['Core_extern_binding'],
                'P00 retained Core extern changed')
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
    require(witness(root,ctx['witness']['receipt']['path'],ctx['source_sha256'])==ctx['witness'],
            'P00 admitted witness changed')
    bound(ctx['helper'])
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
    bound(spec['executable'])
    require(witness(ctx['root'],ctx['witness']['receipt']['path'],spec['source_sha256'])==ctx['witness'],
            'P00 admitted witness changed')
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

def review_presence_observation(root, record, proof, parse_outcomes, parse_discovery):
    """Required Mac Main6 review coverage, in addition to P01's generic runner."""
    images=proof['images']
    matches=[(i,image) for i,image in enumerate(images) if image['target']=='publication_review_contract']
    require(len(matches)==1,'P00 missing/duplicate publication review image')
    index,image=matches[0]
    require(image['fresh'] is False and Path(image['src_path']).resolve()==Path(root).resolve()/REVIEW_SOURCE,
            'P00 wrong/stale publication review source')
    bound_image(image['binary'])
    require(type(proof.get('discovery')) is list and len(proof['discovery'])==len(images)
            and type(proof.get('normal')) is list and len(proof['normal'])==len(images),
            'P00 missing publication review discovery/normal records')
    def log(row, limit=1024*1024):
        require(row.get('status')=='passed' and type(row.get('exit_code')) is int
                and row['exit_code']==0 and row.get('timed_out') is False,
                'P00 publication review process failed')
        expected=row['log'];bound_image(expected)
        # execute_step's command_log pins path/hash. Retain all supplied fields,
        # and freeze read length/mode from that already hash-admitted file.
        admitted=binding(expected['path'])
        require(admitted['sha256']==expected['sha256'],
                'P00 publication review log changed before read')
        with Path(expected['path']).open('rb') as stream:
            raw=stream.read(limit+1)
        require(len(raw)<=limit and len(raw)==admitted['bytes']
                and hashlib.sha256(raw).hexdigest()==expected['sha256'],
                'P00 publication review log bytes/quota changed')
        require(binding(expected['path'])==admitted,
                'P00 publication review log changed after read')
        bound_image(expected)
        return raw.decode('utf-8')
    pair=proof['discovery'][index]
    discovered=log(pair['all']);ignored=log(pair['ignored'])
    require(Counter(parse_discovery(discovered))==Counter(REVIEW_METHODS),
            'P00 missing/duplicate/unknown publication review discovery')
    require(parse_discovery(ignored)==[],
            'P00 ignored publication review method')
    expected=Counter((name,'ok') for name in REVIEW_METHODS)
    normal=proof['normal'][index]
    require(Counter(parse_outcomes(log(normal))['events'])==expected,
            'P00 missing/duplicate/failed publication review normal method')
    cargo=log(record,16*1024*1024)
    header=re.compile(r'^\s*Running tests/publication_review_contract\.rs \((?:[^\r\n]*[/\\])?'
                      +re.escape(Path(image['binary']['path']).name)+r'\)\s*$')
    sections=[];selected=None
    for line in cargo.splitlines(keepends=True):
        if re.match(r'^\s*(Running |Doc-tests )',line):
            if selected is not None:
                sections.append(''.join(selected));selected=None
            if header.fullmatch(line):
                selected=[]
        elif selected is not None:
            selected.append(line)
    if selected is not None:
        sections.append(''.join(selected))
    require(len(sections)==1 and Counter(parse_outcomes(sections[0])['events'])==expected,
            'P00 missing/duplicate/failed publication review Cargo method')
    bound_image(image['binary'])
    return {'image':image,'methods':list(REVIEW_METHODS),'unique_methods':5,
            'discovery':pair,'normal_log':normal['log'],'cargo_log':record['log']}

def partition_main_record(root,proof,index):
    require(type(proof.get('schema')) is int and proof['schema']==4,'P00 current partition proof schema')
    import importlib.util
    spec=importlib.util.spec_from_file_location('p00_partition_p01',Path(__file__).with_name('p01_ci.py'))
    p01=importlib.util.module_from_spec(spec);spec.loader.exec_module(p01)
    image=proof['images'][index];scratch=Path(proof['scratch']);context=proof['context']
    rows=p01.ffi_partition_records(root,image,proof['discovery'][index],proof['normal'][index],index,scratch,proof['driver_nonce'],context)
    _,observed=p01.ffi_partition_observation(root,image,proof['discovery'][index],proof['normal'][index],index,scratch,proof['driver_nonce'],context,proof['p18'])
    require(observed==proof['normal_observations'][index],'P00 partition observation changed')
    main=catalog(root)['methods'];selected=[row for group,row in rows if group['family']=='main6' and Counter(group['methods'])==Counter(main)]
    require(len(selected)==1,'P00 missing/duplicate complete Main6 child')
    return selected[0]

def qualify(root, record, p01_proof, context, parse_outcomes, parse_discovery):
    ctx=read(bound(context['binding'])['path'])
    require(witness(root,ctx['witness']['receipt']['path'],ctx['source_sha256'])==ctx['witness'],
            'P00 admitted witness changed')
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
    normal=partition_main_record(root,proof,i);cat=catalog(root)
    raw=Path(bound(normal['log'])['path']).read_text()
    events=[(name,status) for name,status in parse_outcomes(raw)['events'] if name.startswith(PREFIX)]
    require(Counter(events)==Counter((name,'ok') for name in cat['methods']), 'P00 unknownskip/missing named outcome')
    rows=[observe_record(root,record,image,ctx),observe_record(root,normal,image,ctx)]
    require(rows[0]['process']['directory']!=rows[1]['process']['directory'],'P00 reused process fixture')
    review=review_presence_observation(root,record,proof,parse_outcomes,parse_discovery)
    require(binding(proof_path)==proof_before,'P00 P01 proof changed during qualification')
    return {'schema':1,'context':context,'witness':ctx['witness'],'methods':cat['methods'],
            'Cargo_and_normal_are_separate_process_observations':True,'unique_methods':6,
            'method_observations':12,'PASS_observations':12,'FAIL':0,'ignored':0,'UNRUN':0,'records':rows,
            'p01_proof':proof_before,'source_sha256':ctx['source_sha256'],'publication_review':review}

def validate(root, record, p01_proof, parse_outcomes, parse_discovery):
    require('p00_context' in record and 'p00_main_admission' in record,'P00 qualification missing')
    expected=qualify(root,record,p01_proof,record['p00_context'],parse_outcomes,parse_discovery)
    require(expected==record['p00_main_admission'],'P00 retained qualification changed')
    return expected

def _ci_output_binding(path):
    """Cargo output role permits its own hardlink aliases; witness copies do not."""
    path=Path(path);before=path.lstat()
    require(stat.S_ISREG(before.st_mode) and not path.is_symlink(), 'P00 CI output file kind')
    with path.open('rb') as f:
        digest=hashlib.file_digest(f,'sha256').hexdigest();opened=os.fstat(f.fileno())
    after=path.lstat()
    fields=lambda s:(s.st_dev,s.st_ino,s.st_size,s.st_mode,s.st_uid,s.st_nlink)
    require(fields(before)==fields(opened)==fields(after),'P00 CI output changed')
    return {'path':str(path.resolve()),'sha256':digest,'bytes':after.st_size,
            'mode':stat.S_IMODE(after.st_mode),'device':after.st_dev,'inode':after.st_ino,
            'uid':after.st_uid,'links':after.st_nlink}

def _ci_git_source(root, verify, expected_head):
    """Bind physical checkout bytes to caller Git HEAD and declared checkout EOL."""
    import subprocess
    def git(*args):
        return subprocess.check_output(['git','-C',str(root),*args],timeout=30)
    require(re.fullmatch('[0-9a-f]{40}',expected_head) and
            git('rev-parse','HEAD').decode().strip()==expected_head,'P00 CI caller HEAD')
    subprocess.run(['git','-C',str(root),'diff','--cached','--exit-code','HEAD'],
                   check=True,capture_output=True,timeout=30)
    actual=verify.source_identity(root,lambda:verify.discover_sources(root));modes={};eol=[]
    for row in actual['files']:
        name=row['path'];blob=git('show','HEAD:'+name)
        entry=git('ls-tree','-z','HEAD','--',name).split(b'\t',1)[0].split()
        require(len(entry)==3 and entry[1]==b'blob' and entry[0] in (b'100644',b'100755'),
                'P00 CI source must be a caller-pinned Git blob')
        attr=git('check-attr','--cached','-z','eol','--',name).split(b'\0')
        require(len(attr)==4 and attr[0].decode()==name and attr[1]==b'eol','P00 CI EOL attribute')
        checkout=(blob.replace(b'\r\n',b'\n').replace(b'\n',b'\r\n') if attr[2]==b'crlf'
                  else blob.replace(b'\r\n',b'\n') if attr[2]==b'lf' else blob)
        observed=binding(root/name);raw=(root/name).read_bytes()
        require(raw==blob or raw==checkout,'P00 CI worktree differs from pinned Git/EOL bytes')
        expected=blob if raw==blob else checkout
        require(observed['sha256']==row['sha256']==hashlib.sha256(expected).hexdigest()
                and observed['bytes']==row['bytes']==len(expected)
                and observed['mode']==(0o755 if entry[0]==b'100755' else 0o644),
                'P00 CI source hash/length/mode')
        modes[name]=observed['mode']
        if raw!=blob:eol.append({'path':name,'attribute':attr[2].decode(),
                                 'Git_blob_sha256':hashlib.sha256(blob).hexdigest(),
                                 'checkout_sha256':observed['sha256']})
    return actual,modes,eol

def _normal_compiler_args(argv):
    return type(argv) is list and all(type(x) is str for x in argv) and '--test' not in argv and not any(
        x=='--cfg=test' or x=='--cfg' and i+1<len(argv) and argv[i+1]=='test'
        for i,x in enumerate(argv))

def _ci_select_normal(records, artifacts, root, target, cargo_pid, source_files):
    """Select actual non-test compiler invocations and fresh Cargo archives."""
    result={}
    for role,crate,relative,suffix in (
            ('core','latexide_core','crates/latexide-core/src/lib.rs','.rlib'),
            ('ffi','latexide_ffi','crates/latexide-ffi/src/lib.rs','.a')):
        rows=[r for r in records if '--crate-name' in r['argv'] and
              r['argv'][r['argv'].index('--crate-name')+1]==crate]
        require(len(rows)==1,'P00 CI unique normal compiler record')
        r=rows[0];a=r['argv']
        pinned=[f for f in source_files if (root/f['path']).resolve()==(root/relative).resolve()]
        require(len(pinned)==1,'P00 CI missing/duplicate Git-bound crate root')
        source=r['source_before'].get(str((root/relative).resolve()),{})
        require(r['exit_code']==0 and r['wait_reaped'] is True and
                         _normal_compiler_args(a) and r['ppid']==cargo_pid and
                         r['source_before']==r['source_after'] and
                         source.get('sha256')==pinned[0]['sha256'] and source.get('bytes')==pinned[0]['bytes'],
                         'P00 CI real normal compiler/source/parent')
        candidates=[a for a in artifacts if a['target']['name']==crate and
                    a['profile'].get('test') is False and a.get('fresh') is False and
                    Path(a['target']['src_path']).resolve()==root/relative]
        require(len(candidates)==1,'P00 CI fresh actual normal artifact')
        paths=[Path(p) for p in candidates[0]['filenames'] if p.endswith(suffix)]
        require(len(paths)==1 and paths[0].is_absolute() and
                paths[0].resolve().is_relative_to(target), 'P00 CI normal archive path')
        result[role]={'record':r,'artifact':candidates[0],'archive':paths[0]}
    return result

def _ci_compiler_diagnostics(stdout, limit=65536):
    rendered=[];remaining=limit
    for line in stdout.splitlines():
        try: row=json.loads(line)
        except (ValueError,UnicodeError):continue
        if type(row) is not dict or row.get('reason')!='compiler-message':continue
        message=row.get('message',{})
        raw=message.get('rendered') if type(message) is dict else None
        if type(raw) is not str:continue
        body=raw.encode()[:remaining];rendered.append(body);remaining-=len(body)
        if remaining==0:break
    return b''.join(rendered)

def _local_normal_admission(path, expected_sha, root, destination=None, env_file=None, check_parent=True):
    """Explicit local caller authority; never impersonates a hosted Actions run."""
    path=Path(path);before=binding(path)
    require(re.fullmatch('[0-9a-f]{64}',expected_sha) is not None and
            before['sha256']==expected_sha, 'P00 local admission hash')
    private(path)
    named=path.lstat()
    fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW)
    with os.fdopen(fd,'rb') as stream:
        opened=os.fstat(stream.fileno());raw=stream.read(1024*1024+1)
        after=os.fstat(stream.fileno())
    identity=lambda s:(s.st_dev,s.st_ino,s.st_uid,s.st_mode,s.st_nlink,s.st_size,s.st_mtime_ns,s.st_ctime_ns)
    require(identity(named)==identity(opened)==identity(after)==identity(path.lstat()) and
            len(raw)<=1024*1024 and len(raw)==before['bytes'] and
            hashlib.sha256(raw).hexdigest()==expected_sha, 'P00 local admission body changed')
    data=json.loads(raw)
    require(type(data) is dict and set(data)=={
        'schema','purpose','owner_root','source_root','destination','environment_file',
        'caller_pid','nonce','head','tools','entrypoint'}, 'P00 local admission shape')
    require(sys.platform=='darwin' and os.environ.get('GITHUB_ACTIONS')!='true' and
            data['schema']=='p00-local-normal-admission-v1' and
            data['purpose']=='normal-ffi-witness-only', 'P00 local admission origin')
    owner=Path(data['owner_root']['path'])
    require(private(owner,True)==data['owner_root'] and path.is_relative_to(owner),
            'P00 local owner identity')
    root=Path(root).resolve(strict=True)
    require(str(root)==data['source_root'] and root.is_relative_to(owner), 'P00 local source scope')
    private(root,True)
    for key in ('destination','environment_file'):
        p=Path(data[key])
        require(p.is_absolute() and p.is_relative_to(owner) and
                p.parent.resolve(strict=True)==p.parent and not p.is_symlink(), 'P00 local output scope')
    require(destination is None or str(destination)==data['destination'], 'P00 local destination')
    require(env_file is None or str(env_file)==data['environment_file'], 'P00 local environment file')
    require(type(data['caller_pid']) is int and data['caller_pid']>0 and
            (not check_parent or data['caller_pid']==os.getppid()), 'P00 local exact parent')
    require(type(data['nonce']) is str and re.fullmatch('[0-9a-f]{64}',data['nonce']) is not None and
            type(data['head']) is str and re.fullmatch('[0-9a-f]{40}',data['head']) is not None,
            'P00 local nonce/HEAD')
    require(type(data['tools']) is dict and set(data['tools'])=={'cargo','rustc'}, 'P00 local tool roles')
    for role,row in data['tools'].items():
        bound(row);p=Path(row['path'])
        require(p.is_absolute() and p.resolve(strict=True)==p and p.name==role and row['mode']==0o755,
                'P00 local canonical executable')
    bound(data['entrypoint'])
    require(data['entrypoint']==binding(Path(__file__).resolve()), 'P00 local entrypoint')
    require(binding(path)==before, 'P00 local admission changed')
    return data

def _ci_record_rustc(argv):
    import subprocess,time,uuid
    require(len(argv)>1,'P00 CI wrapper argc')
    local_path=os.environ.get('P00_LOCAL_NORMAL_ADMISSION')
    local_sha=os.environ.get('P00_LOCAL_NORMAL_ADMISSION_SHA256')
    require(bool(local_path)==bool(local_sha),'P00 partial local wrapper authority')
    if local_path:
        local=_local_normal_admission(local_path,local_sha,Path(os.environ['P00_LOCAL_NORMAL_SOURCE_ROOT']),check_parent=False)
        require(str(Path(argv[0]).resolve(strict=True))==local['tools']['rustc']['path'] and
                Path(os.environ['P00_CI_NORMAL_RECORDS'])==Path(local['destination'])/'compiler',
                'P00 local wrapper tool/output scope')
    else:
        require(os.environ.get('GITHUB_ACTIONS')=='true','P00 CI wrapper caller')
    directory=Path(os.environ['P00_CI_NORMAL_RECORDS']);private(directory,True)
    tool=Path(argv[0]).resolve(strict=True)
    require(str(tool)==os.environ['P00_CI_REAL_RUSTC'],'P00 CI actual rustc locator')
    tool_before=binding(tool);source={}
    for a in argv[1:]:
        if a.endswith('.rs'):
            p=Path(a);p=(p if p.is_absolute() else Path.cwd()/p).resolve()
            if p.is_file():source[str(p)]=binding(p)
    out=directory/uuid.uuid4().hex;out.mkdir(mode=0o700)
    row={'argv':[str(tool),*argv[1:]],'cwd':str(Path.cwd()),'pid':os.getpid(),
         'ppid':os.getppid(),'tool':tool_before,'source_before':source}
    write(out/'STARTED.json',row);start=time.monotonic()
    child=subprocess.Popen([str(tool),*argv[1:]],stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    stdout,stderr=child.communicate()
    (out/'stdout.raw').write_bytes(stdout);(out/'stderr.raw').write_bytes(stderr)
    require(binding(tool)==tool_before,'P00 CI compiler tool changed')
    row.update(exit_code=child.returncode,wait_reaped=True,child_pid=child.pid,
               seconds=time.monotonic()-start,source_after={p:binding(p) for p in source})
    write(out/'terminal.json',row)
    sys.stdout.buffer.write(stdout);sys.stdout.buffer.flush()
    sys.stderr.buffer.write(stderr);sys.stderr.buffer.flush()
    raise SystemExit(child.returncode)

def _ci_prepare_normal(root, destination, github_env, local_admission=None):
    import importlib.util,subprocess,time,signal
    local=(_local_normal_admission(*local_admission,root,destination,github_env)
           if local_admission is not None else None)
    if local is None:
        require(sys.platform=='darwin' and os.environ.get('GITHUB_ACTIONS')=='true',
                'P00 normal build is an explicit hosted macOS CI entry')
    root=Path(root).resolve(strict=True);destination=Path(destination)
    require(destination.is_absolute() and destination.parent.resolve(strict=True)==destination.parent
            and not destination.exists(),'P00 CI fresh canonical destination')
    require(not os.environ.get('RUSTC_WORKSPACE_WRAPPER') and not os.environ.get('RUSTC_WRAPPER')
            and not os.environ.get('RUSTC_BOOTSTRAP'),'P00 CI unknown compiler wrapper/bootstrap')
    if local is None:
        require(Path(os.environ['GITHUB_WORKSPACE']).resolve()==root,'P00 CI caller workspace')
    os.umask(0o077);destination.mkdir(mode=0o700);private(destination,True)
    module=root/'integration/registry/verify.py'
    spec=importlib.util.spec_from_file_location('p00_ci_verify',module)
    verify=importlib.util.module_from_spec(spec);spec.loader.exec_module(verify)
    expected_head=local['head'] if local is not None else os.environ['GITHUB_SHA']
    before,modes,eol=_ci_git_source(root,verify,expected_head)
    tools={}
    for name in ['cargo','rustc']:
        value=(local['tools'][name]['path'] if local is not None else
               subprocess.check_output(['rustup','which','--toolchain','1.99.1',name],text=True,timeout=30).strip())
        tools[name]=Path(value).resolve(strict=True);binding(tools[name])
    records=destination/'compiler';records.mkdir(mode=0o700);wrapper=destination/'rustc-wrapper'
    wrapper.write_text('#!'+sys.executable+'\nimport runpy,sys\nsys.argv=['+repr(str(Path(__file__).resolve()))+
                       ',"--record-normal-rustc",*sys.argv[1:]]\nrunpy.run_path('+repr(str(Path(__file__).resolve()))+
                       ',run_name="__main__")\n');wrapper.chmod(0o700)
    target=destination/'target';env=dict(os.environ);env.update(RUSTC_WRAPPER=str(wrapper),
            RUSTC=str(tools['rustc']),P00_CI_REAL_RUSTC=str(tools['rustc']),P00_CI_NORMAL_RECORDS=str(records),
            CARGO_BUILD_JOBS='1',CARGO_INCREMENTAL='0')
    if local is not None:
        env.update(P00_LOCAL_NORMAL_ADMISSION=str(local_admission[0]),P00_LOCAL_NORMAL_SOURCE_ROOT=str(root),
                   P00_LOCAL_NORMAL_ADMISSION_SHA256=local_admission[1],CARGO_NET_OFFLINE='true')
    argv=[str(tools['cargo']),'build','-p','latexide-ffi','--locked',*(['--offline'] if local is not None else []),'--jobs','1',
          '--target-dir',str(target),'--message-format','json']
    start=time.monotonic();child=subprocess.Popen(argv,cwd=root,env=env,stdout=subprocess.PIPE,
                                                stderr=subprocess.PIPE,start_new_session=True)
    try:stdout,stderr=child.communicate(timeout=300)
    except subprocess.TimeoutExpired:
        os.killpg(child.pid,signal.SIGTERM)
        try:stdout,stderr=child.communicate(timeout=5)
        except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL);stdout,stderr=child.communicate()
        (destination/'Cargo.stdout').write_bytes(stdout);(destination/'Cargo.stderr').write_bytes(stderr)
        write(destination/'Cargo-timeout.json',{'argv':argv,'pid':child.pid,'exit':child.returncode,
                                              'wait_reaped':True,'timeout_seconds':300})
        raise ValueError('P00 CI normal build timeout')
    (destination/'Cargo.stdout').write_bytes(stdout);(destination/'Cargo.stderr').write_bytes(stderr)
    write(destination/'Cargo-result.json',{'argv':argv,'pid':child.pid,'exit':child.returncode,
              'wait_reaped':True,'seconds':time.monotonic()-start,'caller_HEAD':expected_head})
    if child.returncode:
        sys.stderr.buffer.write(stderr[-65536:])
        sys.stderr.buffer.write(_ci_compiler_diagnostics(stdout))
        raise ValueError('P00 CI normal Cargo failed')
    after,after_modes,after_eol=_ci_git_source(root,verify,expected_head)
    require(before==after and modes==after_modes and eol==after_eol,'P00 CI source changed during normal build')
    artifacts=[]
    for line in stdout.decode().splitlines():
        value=json.loads(line)
        if value.get('reason')=='compiler-artifact':artifacts.append(value)
    terminal_files=list(records.glob('*/terminal.json'));rows=[read(p) for p in terminal_files]
    require(len(terminal_files)==len(list(records.glob('*/STARTED.json'))),'P00 CI compiler wait/reap closure')
    selected=_ci_select_normal(rows,artifacts,root,target,child.pid,before['files']);archives={};compiler={}
    for role,label in [('core','normal-Core.rlib'),('ffi','normal-FFI.a')]:
        value=selected[role];original=_ci_output_binding(value['archive']);path=destination/label
        shutil.copyfile(value['archive'],path);path.chmod(0o600);saved=binding(path)
        require(saved['sha256']==original['sha256'] and saved['bytes']==original['bytes']
                and _ci_output_binding(value['archive'])==original,'P00 CI normal archive copy binding')
        with path.open('rb') as f:require(f.read(8)==b'!<arch>\n','P00 CI normal archive magic')
        archives[role]=saved
        matches=[p for p in terminal_files if read(p)==value['record']]
        require(len(matches)==1,'P00 CI compiler record path');compiler[role]=binding(matches[0])
    extern=[a[len('latexide_core='):] for a in selected['ffi']['record']['argv'] if a.startswith('latexide_core=')]
    require(len(extern)==1,'P00 CI actual normal Core extern')
    extern_path=Path(extern[0]);core_path=selected['core']['archive']
    require(extern_path==core_path or extern_path.suffix=='.rmeta' and
            extern_path.with_suffix('.rlib')==core_path,'P00 CI Core extern/archive identity')
    external=_ci_output_binding(extern_path)
    data={'schema':'p00-normal-ffi-witness-v1','source_root':str(root),'source_sha256':before['sha256'],
          'source_files':before['files'],'source_modes':modes,'normal_Core':archives['core'],
          'normal_FFI':archives['ffi'],'cargo_tool':binding(tools['cargo']),'compiler_records':compiler,
          'Core_extern_compiled_path':str(extern_path),'Core_extern_binding':external,
          'normal_cfg_test':False,'fresh_target':True,'cargo_exit':0,'caller_Git_HEAD':expected_head,
          'checkout_EOL':eol,'normal_build_result':binding(destination/'Cargo-result.json')}
    data['producer_origin']='local-manual' if local is not None else 'hosted-ci'
    if local is not None:
        _local_normal_admission(*local_admission,root,destination,github_env)
        data['local_admission']=binding(Path(local_admission[0]))
    receipt=destination/'receipt.json';write(receipt,data);witness(root,receipt,before['sha256'])
    with Path(github_env).open('a',encoding='utf-8') as f:f.write(WITNESS_ENV+'='+str(receipt)+'\n')
    print(json.dumps({'status':'PASS_NORMAL_FFI_WITNESS','source_sha256':before['sha256'],
                     'caller_HEAD':expected_head,'receipt_sha256':binding(receipt)['sha256']}))

if __name__=='__main__':
    if sys.argv[1:2]==['--ci-normal-witness']:
        require(len(sys.argv)==5,'P00 CI normal argc')
        _ci_prepare_normal(Path(sys.argv[2]),Path(sys.argv[3]),Path(sys.argv[4]))
    elif sys.argv[1:2]==['--local-normal-witness']:
        require(len(sys.argv)==7,'P00 local normal argc')
        _ci_prepare_normal(Path(sys.argv[2]),Path(sys.argv[3]),Path(sys.argv[4]),
                           (Path(sys.argv[5]),sys.argv[6]))
    elif sys.argv[1:2]==['--record-normal-rustc']:
        _ci_record_rustc(sys.argv[2:])
    else:
        require(len(sys.argv)>5 and sys.argv[1]=='--exec' and sys.argv[3]=='--','P00 explicit launcher argc')
        launch_main(Path(sys.argv[2]),sys.argv[4:])
