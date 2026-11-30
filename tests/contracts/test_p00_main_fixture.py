"""Portable fixture-adapter contracts. Marker inputs are inert models, not Rust runs."""
from pathlib import Path
import importlib.util
import json
import os
import tempfile
import unittest
from unittest import mock

ROOT=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('p00_fixture_contract',ROOT/'integration/registry/p00_main_fixture.py')
p00=importlib.util.module_from_spec(spec);spec.loader.exec_module(p00)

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
        if os.name!='posix':
            self.assertIsNone(p00.catalog(ROOT,'win32'));return
        with self.assertRaisesRegex(ValueError,'witness not provided'):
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
        text='\n'.join('test '+name+' ... ok' for name in catalog['methods'])+'\n'
        log.write_text(text)
        data={'images':[{'target':'latexide_ffi','src_path':str(ROOT/'crates/latexide-ffi/src/lib.rs'),'fresh':False}],
              'normal':[{'inert_role':'normal','log':p00.binding(log)}],'inert_tag':0}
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
            self.assertEqual(raw,text)
            return {'events':[(name,'ok') for name in catalog['methods']]}
        def qualify():
            with mock.patch.object(p00,'read',side_effect=context_model), \
                 mock.patch.object(p00,'witness',return_value={}), \
                 mock.patch.object(p00,'catalog',return_value=catalog), \
                 mock.patch.object(p00,'observe_record',side_effect=observe_model):
                return p00.qualify(ROOT,{'inert_role':'cargo'},proof,context,parse_model)
        return proof,original,changed,qualify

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

if __name__=='__main__':unittest.main()
