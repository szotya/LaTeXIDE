"""Portable fixture-adapter contracts. Marker inputs are inert models, not Rust runs."""
from pathlib import Path
import importlib.util
import json
import os
import copy
import tempfile
import unittest
from unittest import mock

ROOT=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('p00_fixture_contract',ROOT/'integration/registry/p00_main_fixture.py')
p00=importlib.util.module_from_spec(spec);spec.loader.exec_module(p00)
parser_spec=importlib.util.spec_from_file_location('publication_libtest_parser',ROOT/'integration/registry/p01_ci.py')
parser=importlib.util.module_from_spec(parser_spec);parser_spec.loader.exec_module(parser)
REVIEW_METHODS=tuple('workspace::analysis::publication_review_tests::'+name for name in (
    'publication_unrelated_dirty_buffer_does_not_consume_analysis_overlay_budget',
    'publication_recovery_and_explicit_reopen_qualify_saved_baseline_without_save_ack',
    'publication_section_windows_require_a_verified_frontier_and_mandatory_title',
    'publication_preview_normalizes_crlf_and_rejects_invalid_text_and_retained_total',
    'publication_preview_accounts_for_encoded_bom_crlf_result_size'))

class MainFixtureContracts(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(prefix='p00-fixture-contract-');self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name).resolve()

    def model(self):
        cat=p00.catalog(ROOT,'darwin');s={'nonce':'1'*64,'source_sha256':'2'*64};launch={'expected_Rust_parent':733}
        lines=[f"P00_MAIN_PARENT {s['nonce']} 991 733",f"P00_MAIN_SOURCE {s['nonce']} {s['source_sha256']}"]
        lines += [f"P00_MAIN_FIXTURE {s['nonce']} {x}" for x in p00.FIXTURES]
        for name,oracle in cat['oracles'].items():
            lines += [f'P00_MAIN_ORACLE {name} {oracle}',f"P00_MAIN_DONE {s['nonce']} {name}"]
        return '\n'.join(lines)+'\n',s,launch,cat

    def test_catalog_six_and_nonmac_unavailable(self):
        self.assertEqual(len(p00.catalog(ROOT,'darwin')['methods']),6)
        self.assertIsNone(p00.catalog(ROOT,'win32'))

    def test_missing_registered_source_refuses(self):
        p=self.root/'crates/latexide-ffi/src/runtime.rs';p.parent.mkdir(parents=True);p.write_text('mod main_admission_tests;')
        with self.assertRaisesRegex(ValueError,'carrier missing'):p00.catalog(self.root,'darwin')

    def test_changed_carrier_refuses(self):
        p=self.root/p00.CARRIER;p.parent.mkdir(parents=True);p.write_bytes((ROOT/p00.CARRIER).read_bytes()+b'\n// changed\n')
        with self.assertRaisesRegex(ValueError,'carrier changed'):p00.catalog(self.root,'darwin')

    def test_missing_witness_refuses_before_launch(self):
        # Only model the Mac selection precondition. No backend/process is
        # reached before the missing-witness guard, on any test host.
        with mock.patch.object(p00,'catalog',return_value={'methods':list(p00.METHODS)}), \
                self.assertRaisesRegex(ValueError,'witness not provided'):
            p00.create_context(ROOT,self.root/'unused','a'*32,'b'*64,['cargo','test'],{})
        self.assertFalse((self.root/'unused').exists())

    def test_stale_bound_file_refuses(self):
        p=self.root/'data';p.write_bytes(b'first');row=p00.binding(p);p.write_bytes(b'other')
        with self.assertRaisesRegex(ValueError,'stale bound'):p00.bound(row)

    def test_link_or_unsupported_backend_refuses(self):
        if os.name!='posix':
            with self.assertRaisesRegex(ValueError,'backend unavailable'):p00.private(self.root,True)
            return
        p=self.root/'target';p.write_bytes(b'inert');p.chmod(0o600);link=self.root/'alias';link.symlink_to(p)
        with self.assertRaises(ValueError):p00.private(link)

    def test_mode_or_unsupported_backend_refuses(self):
        if os.name!='posix':
            with self.assertRaisesRegex(ValueError,'backend unavailable'):p00.private(self.root,True)
            return
        self.root.chmod(0o700);self.assertEqual(p00.private(self.root,True)['mode'],0o700)
        self.root.chmod(0o755)
        with self.assertRaises(ValueError):p00.private(self.root,True)

    def test_exact_marker_model_and_inline_header(self):
        raw,s,l,c=self.model();self.assertEqual(p00.marker_observation(raw,s,l,c)['parent'],733)
        raw='test '+p00.METHODS[0]+' ... '+raw
        self.assertEqual(p00.marker_observation(raw,s,l,c)['Rust_pid'],991)

    def test_foreign_parent_model_refuses(self):
        raw,s,l,c=self.model();raw=raw.replace('991 733','991 734')
        with self.assertRaisesRegex(ValueError,'parent marker'):p00.marker_observation(raw,s,l,c)

    def test_stale_source_model_refuses(self):
        raw,s,l,c=self.model();raw=raw.replace('2'*64,'3'*64)
        with self.assertRaisesRegex(ValueError,'source marker'):p00.marker_observation(raw,s,l,c)

    def test_missing_and_duplicate_done_model_refuse(self):
        raw,s,l,c=self.model();line=f"P00_MAIN_DONE {s['nonce']} ma01\n"
        for changed in [raw.replace(line,''),raw+line]:
            with self.subTest(kind='missing' if len(changed)<len(raw) else 'duplicate'):
                with self.assertRaisesRegex(ValueError,'done'):p00.marker_observation(changed,s,l,c)

    def test_changed_oracle_and_unknown_fixture_model_refuse(self):
        raw,s,l,c=self.model()
        for changed in [raw.replace(c['oracles']['ma01'],'wrong-oracle'),raw+f"P00_MAIN_FIXTURE {s['nonce']} unknown\n"]:
            with self.subTest(kind='oracle' if 'wrong-oracle' in changed else 'fixture'):
                with self.assertRaises(ValueError):p00.marker_observation(changed,s,l,c)

    def qualification_body_fixture(self):
        """Inert closing-scope model;archive/process validation is not attested."""
        proof=self.root/'proof.json';context_path=self.root/'context.json';log=self.root/'normal.log'
        catalog=p00.catalog(ROOT,'darwin')
        text='\nrunning 6 tests\n'+'\n'.join('test '+name+' ... ok' for name in catalog['methods'])+'\n'
        text+='test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n'
        log.write_text(text)
        data={'images':[{'target':'latexide_ffi','src_path':str(ROOT/'crates/latexide-ffi/src/lib.rs'),'fresh':False}],
              'normal':[{'inert_role':'normal','log':p00.binding(log)}],'inert_tag':0}
        review=self.publication_presence_fixture()
        data['images']+=review['images'];data['normal']+=review['normal']
        data['discovery']=[{},*review['discovery']]
        p00.write(proof,data)
        ctx={'witness':{'receipt':{'path':str(self.root/'unused-inert-witness')}},'source_sha256':'2'*64}
        p00.write(context_path,ctx);context={'binding':p00.binding(context_path)}
        original=proof.read_bytes();changed=original.replace(b'"inert_tag": 0',b'"inert_tag": 1')
        self.assertNotEqual(original,changed);self.assertEqual(len(original),len(changed))
        def context_model(path):
            self.assertEqual(Path(path),context_path)
            return json.loads(context_path.read_text())
        def observe_model(root,record,image,context):
            return {'process':{'directory':str(self.root/record['inert_role'])}}
        def parse_model(raw):
            return parser.libtest_observation(raw)
        def qualify(returned_witness=None):
            with mock.patch.object(p00,'read',side_effect=context_model), \
                 mock.patch.object(p00,'witness',return_value=ctx['witness'] if returned_witness is None else returned_witness), \
                 mock.patch.object(p00,'catalog',return_value=catalog), \
                 mock.patch.object(p00,'observe_record',side_effect=observe_model), \
                 mock.patch.object(p00,'partition_main_record',side_effect=lambda root,body,index:body['normal'][index]):
                return p00.qualify(ROOT,{'inert_role':'cargo','log':review['cargo_log'],
                    'status':'passed','exit_code':0,'timed_out':False},proof,context,parse_model,parser.parse_discovery)
        return proof,original,changed,qualify

    def publication_presence_fixture(self):
        binary=self.root/'publication_review_contract-inert'
        binary.write_bytes(b'OPAQUE INERT IMAGE; NEVER EXECUTED')
        image={'target':'publication_review_contract',
               'src_path':str(ROOT/'crates/latexide-core/tests/publication_review_contract.rs'),
               'fresh':False,'binary':p00.binding(binary)}
        normal='\nrunning 5 tests\n'+''.join('test '+name+' ... ok\n' for name in REVIEW_METHODS)
        normal+='test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n'
        texts={'normal':normal,'all':''.join(name+': test\n' for name in REVIEW_METHODS)+'\n5 tests, 0 benchmarks\n',
               'ignored':'\n0 tests, 0 benchmarks\n',
               'cargo':'     Running tests/publication_review_contract.rs (target/debug/deps/'+binary.name+')\n'+normal}
        rows={}
        for role,raw in texts.items():
            path=self.root/('publication-'+role+'.log');path.write_bytes(raw.encode('utf-8'))
            rows[role]={'status':'passed','exit_code':0,'timed_out':False,'log':p00.binding(path)}
        return {'images':[image],'normal':[rows['normal']],
                'discovery':[{'all':rows['all'],'ignored':rows['ignored']}],
                'cargo_log':rows['cargo']['log']}

    def test_missing_publication_image_cannot_qualify_main6(self):
        proof,_,_,qualify=self.qualification_body_fixture()
        data=json.loads(proof.read_text());data['images'].pop();data['normal'].pop();data['discovery'].pop()
        proof.write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError,'missing/duplicate publication review image'):
            qualify()

    def test_required_presence_uses_canonical_footerless_terse_discovery(self):
        proof=self.publication_presence_fixture()
        for role,raw in [('all',''.join(name+': test\n' for name in REVIEW_METHODS)),('ignored','')]:
            row=proof['discovery'][0][role];path=Path(row['log']['path'])
            path.write_bytes(raw.encode('utf-8'));row['log']=p00.binding(path)
        self.assertEqual(self.observe_publication(proof)['methods'],list(REVIEW_METHODS))
        path=Path(proof['discovery'][0]['all']['log']['path'])
        path.write_bytes(path.read_bytes()+b'UNKNOWN DISCOVERY OUTPUT\n')
        proof['discovery'][0]['all']['log']=p00.binding(path)
        with self.assertRaisesRegex(ValueError,'Unknown P01 discovery output'):
            self.observe_publication(proof)

    def observe_publication(self,proof):
        record={'status':'passed','exit_code':0,'timed_out':False,'log':proof['cargo_log']}
        return p00.review_presence_observation(ROOT,record,proof,parser.libtest_observation,parser.parse_discovery)

    def test_actual_execute_step_command_log_schema_preserves_review_presence_and_tamper_refusal(self):
        verifier_spec=importlib.util.spec_from_file_location('publication_command_log_verify',ROOT/'integration/registry/verify.py')
        verifier=importlib.util.module_from_spec(verifier_spec);verifier_spec.loader.exec_module(verifier)
        proof=self.publication_presence_fixture()
        def produce(row):
            path=Path(row['log']['path']);raw=path.read_bytes()
            class InertChild:
                pid=7301
                def wait(self,timeout):
                    if timeout!=10:raise AssertionError('Changed model timeout')
                    return 0
            def popen(*args,**kwargs):
                kwargs['stdout'].write(raw)
                return InertChild()
            with mock.patch.object(verifier.p00_main,'prepare_launch',return_value=None), \
                 mock.patch.object(verifier.subprocess,'Popen',side_effect=popen):
                result=verifier.execute_step('inert-presence',['INERT-NEVER-EXECUTED'],self.root,path,10,{})
            self.assertEqual(set(result['log']),{'kind','path','sha256'})
            self.assertEqual(result['log']['kind'],'command_log')
            return result
        proof['normal'][0]=produce(proof['normal'][0])
        for role in ('all','ignored'):
            proof['discovery'][0][role]=produce(proof['discovery'][0][role])
        proof['cargo_log']=produce({'log':proof['cargo_log']})['log']
        self.assertEqual(self.observe_publication(proof)['methods'],list(REVIEW_METHODS))
        row=proof['normal'][0];path=Path(row['log']['path']);raw=path.read_bytes()
        changed=copy.deepcopy(proof)
        changed['normal'][0]['log']['bytes']=len(raw)+1
        with self.assertRaises(ValueError):self.observe_publication(changed)
        path.write_bytes(raw.replace(b' ... ok',b' ... NO',1))
        with self.assertRaises(ValueError):self.observe_publication(proof)

    def test_all_five_publication_ids_are_required_in_discovery_normal_and_cargo(self):
        proof=self.publication_presence_fixture()
        self.assertEqual(self.observe_publication(proof)['methods'],list(REVIEW_METHODS))
        for name in REVIEW_METHODS:
            for role in ('discovery','normal','cargo'):
                with self.subTest(method=name,role=role):
                    changed=copy.deepcopy(proof)
                    row=(changed['discovery'][0]['all'] if role=='discovery' else
                         changed['normal'][0] if role=='normal' else {'log':changed['cargo_log']})
                    path=Path(row['log']['path']);original=path.read_bytes()
                    needle=(name+': test\n' if role=='discovery' else 'test '+name+' ... ok\n').encode()
                    path.write_bytes(original.replace(needle,b''));row['log']=p00.binding(path)
                    if role=='cargo':
                        changed['cargo_log']=row['log']
                    try:
                        with self.assertRaises(ValueError):
                            self.observe_publication(changed)
                    finally:
                        path.write_bytes(original)

    def test_zero_duplicate_ignored_foreign_stale_or_changed_review_evidence_refuses(self):
        proof=self.publication_presence_fixture()
        for field,value in (('fresh',True),('target','another_image'),('src_path',str(self.root/'foreign.rs'))):
            changed=copy.deepcopy(proof);changed['images'][0][field]=value
            with self.subTest(field=field),self.assertRaises(ValueError):
                self.observe_publication(changed)
        changed=copy.deepcopy(proof);changed['images']*=2
        with self.assertRaises(ValueError):self.observe_publication(changed)
        for role,raw in (
                ('all','\n0 tests, 0 benchmarks\n'),
                ('all',REVIEW_METHODS[0]+': test\n'+Path(proof['discovery'][0]['all']['log']['path']).read_text()),
                ('ignored',REVIEW_METHODS[0]+': test\n\n1 test, 0 benchmarks\n')):
            changed=copy.deepcopy(proof);row=changed['discovery'][0][role]
            path=Path(row['log']['path']);original=path.read_bytes();path.write_text(raw);row['log']=p00.binding(path)
            try:
                with self.assertRaises(ValueError):self.observe_publication(changed)
            finally:path.write_bytes(original)
        for state,exit_code,timed in [('failed',1,False),('timed_out',-9,True)]:
            changed=copy.deepcopy(proof);changed['normal'][0].update(status=state,exit_code=exit_code,timed_out=timed)
            with self.assertRaises(ValueError):self.observe_publication(changed)
        for role in ('all','normal','cargo'):
            row=(proof['discovery'][0]['all'] if role=='all' else proof['normal'][0]
                 if role=='normal' else {'log':proof['cargo_log']})
            path=Path(row['log']['path']);original=path.read_bytes();path.write_bytes(original+b'changed')
            try:
                with self.assertRaises(ValueError):self.observe_publication(proof)
            finally:path.write_bytes(original)

    def test_post_bound_pre_read_proof_swap_refuses(self):
        proof,original,changed,qualify=self.qualification_body_fixture()
        admitted=p00.binding(proof);self.assertEqual(qualify()['p01_proof'],admitted)
        real_bound=p00.bound;swapped=False
        def swap_after_bound(row):
            nonlocal swapped
            result=real_bound(row)
            if row['path']==str(proof) and not swapped:
                proof.write_bytes(changed);swapped=True
            return result
        with mock.patch.object(p00,'bound',side_effect=swap_after_bound):
            with self.assertRaisesRegex(ValueError,'P01 proof bytes changed'):
                qualify()
        self.assertTrue(swapped)
        self.assertNotEqual(p00.binding(proof)['sha256'],admitted['sha256'])

    def test_read_return_proof_body_aba_refuses(self):
        proof,original,changed,qualify=self.qualification_body_fixture()
        admitted=p00.binding(proof);identity=(proof.stat().st_dev,proof.stat().st_ino)
        self.assertEqual(qualify()['p01_proof'],admitted)
        real_read=Path.read_bytes;swapped=False;actual_reads=[]
        def read_body_aba(path):
            nonlocal swapped
            if Path(path)==proof and not swapped:
                proof.write_bytes(changed);actual=real_read(path);actual_reads.append(actual)
                proof.write_bytes(original);swapped=True
                return actual
            return real_read(path)
        with mock.patch.object(Path,'read_bytes',new=read_body_aba):
            with self.assertRaisesRegex(ValueError,'P01 proof bytes changed'):
                qualify()
        self.assertTrue(swapped);self.assertEqual(actual_reads,[changed])
        self.assertEqual((proof.stat().st_dev,proof.stat().st_ino),identity)
        self.assertEqual(p00.binding(proof),admitted)

    def test_qualifying_a_replacement_witness_cannot_report_the_admitted_one(self):
        proof,original,changed,qualify=self.qualification_body_fixture()
        self.assertEqual(qualify()['p01_proof'],p00.binding(proof))
        with self.assertRaisesRegex(ValueError,'admitted witness changed'):
            qualify(returned_witness={'receipt':{'path':'different-valid-witness'}})

class CINormalWitnessModels(unittest.TestCase):
    """Inert CI protocol models; no Cargo, rustc, archive or Runtime is executed."""
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(prefix='p00-ci-normal-model-');self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name).resolve()

    def test_ci_entry_refuses_nonhosted_before_any_process(self):
        with mock.patch.dict(os.environ,{},clear=True),mock.patch.object(p00.sys,'platform','darwin'), \
                mock.patch('subprocess.Popen') as launch:
            with self.assertRaisesRegex(ValueError,'hosted macOS'):
                p00._ci_prepare_normal(self.root,self.root/'output',self.root/'environment')
        launch.assert_not_called()

    def test_ci_source_is_bound_to_git_blob_and_declared_eol(self):
        import hashlib,types
        path=self.root/'sample.ps1';blob=b'first\nsecond\n';head='a'*40
        def output(argv,**kw):
            args=argv[3:]
            if args==['rev-parse','HEAD']:return (head+'\n').encode()
            if args==['show','HEAD:sample.ps1']:return blob
            if args[:2]==['ls-tree','-z']:return b'100644 blob '+b'b'*40+b'\tsample.ps1\0'
            if args[:3]==['check-attr','--cached','-z']:return b'sample.ps1\0eol\0crlf\0'
            raise AssertionError(args)
        def identity(root,discover):
            raw=path.read_bytes();files=[{'path':'sample.ps1','sha256':hashlib.sha256(raw).hexdigest(),'bytes':len(raw)}]
            return {'sha256':hashlib.sha256(p00.canonical(files)).hexdigest(),'files':files}
        verify=types.SimpleNamespace(source_identity=identity,discover_sources=lambda r:['sample.ps1'])
        real_binding=p00.binding
        def model_binding(p):return {**real_binding(p),'mode':0o644}
        with mock.patch('subprocess.check_output',side_effect=output), \
                mock.patch('subprocess.run'),mock.patch.object(p00,'binding',side_effect=model_binding):
            for raw,converted in [(blob,False),(blob.replace(b'\n',b'\r\n'),True)]:
                path.write_bytes(raw);data,modes,eol=p00._ci_git_source(self.root,verify,head)
                self.assertEqual(bool(eol),converted);self.assertEqual(modes,{'sample.ps1':0o644})
                self.assertEqual(data['files'][0]['bytes'],len(raw))
            path.write_bytes(b'other bytes\n')
            with self.assertRaisesRegex(ValueError,'pinned Git/EOL'):p00._ci_git_source(self.root,verify,head)
            path.write_bytes(blob)
            with self.assertRaisesRegex(ValueError,'caller HEAD'):p00._ci_git_source(self.root,verify,'c'*40)

    def model_compile(self):
        target=self.root/'target';target.mkdir();records=[];artifacts=[];pinned=[]
        for crate,relative,suffix in [('latexide_core','crates/latexide-core/src/lib.rs','.rlib'),
                                      ('latexide_ffi','crates/latexide-ffi/src/lib.rs','.a')]:
            pin={'path':relative,'sha256':'1'*64,'bytes':17};pinned.append(pin)
            source={str(self.root/relative):{'sha256':pin['sha256'],'bytes':pin['bytes']}}
            records.append({'argv':['inert-rustc','--crate-name',crate],'exit_code':0,
                            'wait_reaped':True,'ppid':733,'source_before':source,'source_after':dict(source)})
            artifacts.append({'target':{'name':crate,'src_path':str(self.root/relative)},
                              'profile':{'test':False},'fresh':False,'filenames':[str(target/(crate+suffix))]})
        return target,records,artifacts,pinned

    def test_ci_normal_selection_requires_non_test_actual_source_and_parent(self):
        import copy
        target,records,artifacts,pinned=self.model_compile()
        self.assertEqual(set(p00._ci_select_normal(records,artifacts,self.root,target,733,pinned)),{'core','ffi'})
        for kind in ['test','cfg-test','cfg-test-equals','parent','source','foreign-stable-source','duplicate']:
            bad=copy.deepcopy(records)
            if kind=='test':bad[0]['argv'].append('--test')
            elif kind=='cfg-test':bad[0]['argv'].extend(['--cfg','test'])
            elif kind=='cfg-test-equals':bad[0]['argv'].append('--cfg=test')
            elif kind=='parent':bad[0]['ppid']=734
            elif kind=='source':bad[0]['source_after']={}
            elif kind=='foreign-stable-source':
                bad[0]['source_before'][str(self.root/pinned[0]['path'])]['sha256']='2'*64
                bad[0]['source_after']=copy.deepcopy(bad[0]['source_before'])
            else:bad.append(copy.deepcopy(bad[0]))
            with self.subTest(kind=kind),self.assertRaises(ValueError):
                p00._ci_select_normal(bad,artifacts,self.root,target,733,pinned)

    def test_ci_artifact_selection_rejects_stale_foreign_and_wrong_role(self):
        import copy
        target,records,artifacts,pinned=self.model_compile()
        for kind in ['test','fresh','source','outside','missing']:
            bad=copy.deepcopy(artifacts)
            if kind=='test':bad[0]['profile']['test']=True
            elif kind=='fresh':bad[0]['fresh']=True
            elif kind=='source':bad[0]['target']['src_path']=str(self.root/'foreign.rs')
            elif kind=='outside':bad[0]['filenames']=[str(self.root/'foreign.rlib')]
            else:bad[0]['filenames']=[]
            with self.subTest(kind=kind),self.assertRaises(ValueError):
                p00._ci_select_normal(records,bad,self.root,target,733,pinned)

    def test_normal_compiler_diagnostics_are_rendered_and_bounded(self):
        raw=b'not JSON\n'+json.dumps({'reason':'compiler-message','message':{'rendered':'error: missing symbol\n'}}).encode()
        self.assertEqual(p00._ci_compiler_diagnostics(raw),b'error: missing symbol\n')
        self.assertEqual(p00._ci_compiler_diagnostics(raw,5),b'error')

class WitnessReceiptModels(unittest.TestCase):
    """Synthetic archives and records exercise readers; no compiler/runtime runs."""
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(prefix='p00-receipt-model-');self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name).resolve()

    def model(self):
        source=self.root/'source.rs';source.write_bytes(b'INERT SOURCE, NOT COMPILED')
        files=[{'path':'source.rs','sha256':p00.binding(source)['sha256'],'bytes':source.stat().st_size}]
        digest=p00.hashlib.sha256(p00.canonical(files)).hexdigest()
        paths={}
        for name in ['Core.rlib','FFI.a','cargo','extern.rmeta']:
            path=self.root/name;path.write_bytes(b'!<arch>\nINERT' if name.endswith(('.rlib','.a')) else b'INERT DATA')
            path.chmod(0o600);paths[name]=path
        records={}
        for role,crate in [('core','latexide_core'),('ffi','latexide_ffi')]:
            path=self.root/(role+'.json');value={'exit_code':0,'wait_reaped':True,'argv':['inert-rustc','--crate-name',crate]}
            if role=='ffi':value['argv'].append('latexide_core='+str(paths['extern.rmeta']))
            p00.write(path,value);records[role]=p00.binding(path)
        data={'schema':'p00-normal-ffi-witness-v1','source_root':str(self.root),'source_sha256':digest,
              'source_files':files,'source_modes':{'source.rs':p00.binding(source)['mode']},
              'normal_Core':p00.binding(paths['Core.rlib']),'normal_FFI':p00.binding(paths['FFI.a']),
              'cargo_tool':p00.binding(paths['cargo']),'compiler_records':records,
              'Core_extern_compiled_path':str(paths['extern.rmeta']),'Core_extern_binding':p00._ci_output_binding(paths['extern.rmeta']),
              'caller_Git_HEAD':'a'*40,'normal_cfg_test':False,'fresh_target':True,'cargo_exit':0}
        receipt=self.root/'receipt.json';p00.write(receipt,data)
        return receipt,digest,data,paths

    def test_metadata_quota_is_applied_to_the_read_request(self):
        source=mock.mock_open(read_data=b'x'*(1024*1024+1))
        with mock.patch.object(p00,'private'),mock.patch.object(Path,'open',source):
            with self.assertRaisesRegex(ValueError,'metadata quota'):p00.read(self.root/'large.json')
        source().read.assert_called_once_with(1024*1024+1)

    def test_witness_rejects_both_explicit_test_cfg_forms(self):
        receipt,digest,data,paths=self.model()
        with mock.patch.object(p00,'private'):  # Inert portable owner/backend boundary.
            p00.witness(self.root,receipt,digest)
            record=Path(data['compiler_records']['core']['path']);original=json.loads(record.read_text())
            for flags in [['--test'],['--cfg=test'],['--cfg','test']]:
                value={**original,'argv':original['argv']+flags};record.write_text(json.dumps(value))
                data['compiler_records']['core']=p00.binding(record);receipt.write_text(json.dumps(data))
                with self.subTest(flags=flags),self.assertRaisesRegex(ValueError,'non-normal compiler'):
                    p00.witness(self.root,receipt,digest)

    def test_hosted_witness_rechecks_the_original_extern_file(self):
        receipt,digest,data,paths=self.model()
        with mock.patch.object(p00,'private'):
            p00.witness(self.root,receipt,digest)
            paths['extern.rmeta'].write_bytes(b'REPLACED INERT EXTERN')
            with self.assertRaisesRegex(ValueError,'retained Core extern changed'):
                p00.witness(self.root,receipt,digest)

class VerifierBoundaryModels(unittest.TestCase):
    def verifier(self):
        spec=importlib.util.spec_from_file_location('p00_boundary_verify',ROOT/'integration/registry/verify.py')
        value=importlib.util.module_from_spec(spec);spec.loader.exec_module(value);return value

    def test_process_wait_clock_excludes_prelaunch_admission_and_retains_its_duration(self):
        v=self.verifier();clock=[0.0]
        def prepare(*args):clock[0]=11.0;return None
        test=self
        class Child:
            pid=7301
            def wait(self,timeout):
                test.assertEqual(timeout,10);clock[0]=11.005;return 0
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory).resolve()
            with mock.patch.object(v.time,'monotonic',side_effect=lambda:clock[0]), \
                 mock.patch.object(v.p00_main,'prepare_launch',side_effect=prepare), \
                 mock.patch.object(v.subprocess,'Popen',return_value=Child()):
                row=v.execute_step('normal-model',['inert-image'],root,root/'normal.log',10,{})
            self.assertEqual(row['status'],'passed');self.assertEqual(row['duration_ms'],5)
            self.assertEqual(row['launch_preparation_ms'],11000)
            row.update(argc=1,requested_timeout=10)
            self.assertEqual(v.p01_ci.command_record(row,['inert-image'],root),'')
            with self.assertRaisesRegex(ValueError,'wait bound'):
                v.p01_ci.command_record({**row,'duration_ms':10001},['inert-image'],root)

    def test_launch_admission_errors_remain_unrun_without_spawning(self):
        v=self.verifier()
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            for index,error in enumerate([OSError('missing selected image'),ValueError('stale admitted witness')]):
                with mock.patch.object(v.p00_main,'prepare_launch',side_effect=error),mock.patch.object(v.subprocess,'Popen') as launch:
                    row=v.execute_step('broken',['inert-cargo'],root,root/f'{index}.log',3,{})
                launch.assert_not_called();self.assertEqual(row['status'],'unrun')
                self.assertIsNone(row['child_pid']);self.assertEqual(row['reason'],str(error))

    def test_final_p00_nested_recheck_catches_late_change_and_io_error(self):
        v=self.verifier();step={'p00_main_cohort':True,'p01_cohort':{'proof':'inert-proof'}}
        for error in [ValueError('late witness changed'),OSError('late context missing')]:
            report={'status':'passed','source_sha256':'a'*64,'checks':[{'status':'passed'}]}
            with mock.patch.object(v,'source_identity',return_value={'sha256':'a'*64,'files':[]}), \
                 mock.patch.object(v.evidence,'revalidate_report',return_value={'status':'current'}), \
                 mock.patch.object(v.readiness,'capability_inventory',return_value={}), \
                 mock.patch.object(v.readiness,'p00_readiness',return_value={}), \
                 mock.patch.object(v.p00_main,'validate',side_effect=[{},error]) as validate:
                result=v.finalize_report(ROOT,report,[step])
            self.assertEqual(validate.call_count,2);self.assertEqual(result['status'],'failed')
            self.assertEqual(result['evidence_validation']['status'],'stale_artifact')


if __name__=='__main__':unittest.main()
