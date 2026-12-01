"""Six inert admission regressions; no compiler, C image or Session child."""
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("p03_inert_admission", ROOT / "integration/registry/p03_ci.py")
p03 = importlib.util.module_from_spec(spec); spec.loader.exec_module(p03)


class P03CIAdmissionTests(unittest.TestCase):
    def setUp(self):
        base = Path(os.environ.get("P03_CI_PYTHON_FIXTURE", ROOT / ".local/p03-ci-inert"))
        base.mkdir(mode=0o700, parents=True, exist_ok=True)
        self.root = Path(tempfile.mkdtemp(prefix="guard-", dir=base))
        import shutil
        self.addCleanup(shutil.rmtree,self.root)

    def test_01_exact_standard_step_and_three_case_accounting(self):
        data = json.loads((ROOT / p03.CATALOG).read_bytes())
        self.assertEqual(data["cases"], ["N01", "N02", "N03"])
        self.assertEqual(len(data["guards"]), 6)
        step = p03.step(ROOT, ROOT/".local/inert-run", "rust-workspace")
        self.assertEqual(step["depends_on"], ["rust-workspace"])
        self.assertEqual(step["summary_suite"], "p03-session-lifecycle")
        self.assertIn("p03_C_image", step["required_artifact_kinds"])

    def test_02_cfgtrue_library_refused_before_any_file_or_child(self):
        with patch.object(p03, "checked", side_effect=AssertionError("must refuse role first")):
            with self.assertRaisesRegex(ValueError, "normal cfg"):
                p03.validate_normal_shape({"cfg_test": True, "cargo_exit": 0, "core_normal": {"cfg_test": False}})

    def test_03_wrong_caller_normal_hash_refused(self):
        inert = {"kind":"file", "mode":0o600, "size":4, "sha256":"1"*64}
        with patch.object(p03, "pin", return_value=inert):
            with self.assertRaisesRegex(ValueError, "caller normal receipt hash"):
                p03.frozen_normal(self.root, self.root/"inert-normal.json", "0"*64, self.root)

    def test_04_source_swap_refused_before_copy(self):
        inert = {"kind":"file", "mode":0o644, "size":4, "sha256":"1"*64}
        source = {"files":[{"path":"inert.txt", "sha256":"0"*64, "bytes":4}]}
        with patch.object(p03, "pin", return_value=inert):
            with self.assertRaisesRegex(ValueError, "snapshot source mismatch"):
                p03.snapshot(self.root, self.root/"new-view", source)

    def test_05_zero_actual_cases_refused(self):
        with self.assertRaisesRegex(ValueError, "exact three actual cases"):
            p03.validate_case_result({"status":"PASS", "actual_cases":0, "selected":[]}, "a"*64, 1)

    def test_06_wrong_actual_parent_nonce_refused(self):
        model = {"status":"PASS", "actual_cases":3, "selected":["N01","N02","N03"],
                 "ignored":0, "filtered":0, "UNRUN":0, "normal_cfgfalse_external_CABI":True,
                 "nonce":"a"*64, "parent_pid":1}
        with self.assertRaisesRegex(ValueError, "normal parent/nonce"):
            p03.validate_case_result(model, "b"*64, 2)


class P03I08NormalRoleTests(unittest.TestCase):
    """Two role guards. Default data is inert; caller-pinned normal data is optional."""
    def setUp(self):
        module_spec = importlib.util.spec_from_file_location("p03_i08_reader", ROOT/"tests/contracts/test_session_lifecycle.py")
        self.reader = importlib.util.module_from_spec(module_spec); module_spec.loader.exec_module(self.reader)
        path = os.environ.get("P03_I08_NORMAL_REFERENCE")
        if path:
            expected = os.environ["P03_I08_NORMAL_REFERENCE_SHA256"]
            self.assertEqual(self.reader.identity(Path(path))["sha256"], expected)
            self.data = self.reader.load(Path(path)); self.loader = None
        else:
            self.data = {"target":"aarch64-apple-darwin", "ffi_cargo_artifact":{"target":{"name":"latexide_ffi"},"profile":{"test":False},"features":[]},
                "core_cargo_artifact":{"target":{"name":"latexide_core"},"profile":{"test":False},"features":["inert_feature"]},
                "compiler_witnesses":[{"inert":{"exit":0,"child_wait_reaped":True,"actual_argv":["INERT NEVER EXECUTED","--crate-name","latexide_core","--cfg",'feature="inert_feature"']}},
                                      {"inert":{"exit":0,"child_wait_reaped":True,"actual_argv":["INERT NEVER EXECUTED","--crate-name","latexide_ffi"]}}]}
            self.loader = lambda row: row["inert"]

    def test_I08_valid_normal_role_admission(self):
        self.assertIsNone(self.reader.validate_normal_roles(self.data,"aarch64-apple-darwin",self.loader))

    def test_I08_contradictory_target_and_features_refused(self):
        from copy import deepcopy
        for field in ["target","ffi_cargo_artifact","core_cargo_artifact"]:
            with self.subTest(field=field):
                data = deepcopy(self.data)
                if field == "target":data[field]="x86_64-pc-windows-msvc"
                else:data[field]["features"]=list(data[field]["features"])+["I08_injected_contradictory_feature"]
                with self.assertRaisesRegex(ValueError,"unqualified_normal_build"):
                    self.reader.validate_normal_roles(data,"aarch64-apple-darwin",self.loader)


class P03ProgressCIAdmissionTests(unittest.TestCase):
    """Six progress/normal-role contracts; inert models do not execute a product."""
    def setUp(self):
        P03I08NormalRoleTests.setUp(self)

    @staticmethod
    def observation(case):
        fields=["A_pending_before","A_pending_after","A_completed_reply","A_hard_expired","A_ready_ns","A_newline_ns","A_close_begin_ns","A_closed_ns"]
        row={key:0 for key in fields}
        row.update(case=case,status="PASS",stage="progress_oracle",pid=2,parent_pid=1,nonce="a"*64,
            B_outcome=0,B_elapsed_ns=10,B_start_ns=20,B_end_ns=30,B_late_reply=0,B_late_ns=0,
            runtime_free=1,matching_reply_free=1,owned_endpoints_absent=1,SIGPIPE_default=1)
        if case=="S01":row.update(A_pending_before=1,A_pending_after=1,A_completed_reply=1,A_ready_ns=10,A_newline_ns=40,A_close_begin_ns=50,A_closed_ns=60)
        return row

    def test_progress_01_exact_standard_selection_and_dependency(self):
        spec=json.loads((ROOT/p03.CATALOG).read_bytes())
        self.assertEqual(spec["progress"]["cases"],["H01","S01"])
        step=p03.progress_step(ROOT,ROOT/".local/inert-progress","rust-workspace")
        self.assertEqual(step["depends_on"],["rust-workspace","p03-session-lifecycle"])
        self.assertEqual(step["summary_suite"],"p03-session-progress")
        self.assertIn("run-progress",step["argv"])

    def test_progress_02_healthy_and_slow_complete_oracles(self):
        for case in ["H01","S01"]:
            p03.validate_progress_observation(self.observation(case),case,2,1,"a"*64)

    def test_progress_03_slow_reply_after_A_release_refused(self):
        row=self.observation("S01");row["A_newline_ns"]=row["B_end_ns"]
        with self.assertRaisesRegex(ValueError,"pending/release ordering"):
            p03.validate_progress_observation(row,"S01",2,1,"a"*64)

    def test_progress_04_zero_or_missing_actual_summary_refused(self):
        with self.assertRaisesRegex(ValueError,"exact two progress cases"):
            p03.validate_progress_summary({"schema":1,"suite":"p03-session-progress","tests":0,"passed":0,
                "skipped":0,"failures":0,"errors":0,"skipped_ids":[]})

    def test_progress_05_valid_normal_target_feature_roles(self):
        self.reader.validate_normal_roles(self.data,"aarch64-apple-darwin",self.loader)

    def test_progress_06_I08_target_and_both_features_refused(self):
        from copy import deepcopy
        for field in ["target","ffi_cargo_artifact","core_cargo_artifact"]:
            with self.subTest(field=field):
                data=deepcopy(self.data)
                if field=="target":data[field]="x86_64-pc-windows-msvc"
                else:data[field]["features"]=list(data[field]["features"])+["I08_injected_contradictory_feature"]
                with self.assertRaisesRegex(ValueError,"unqualified_normal_build"):
                    self.reader.validate_normal_roles(data,"aarch64-apple-darwin",self.loader)


    def test_progress_07_portable_retained_identity_and_reparse_refusal(self):
        from types import SimpleNamespace
        import stat
        reader = self.reader
        base = Path(os.environ.get("P03_CI_PYTHON_FIXTURE", ROOT/".local/p03-ci-inert"))
        base.mkdir(mode=0o700, parents=True, exist_ok=True)
        path = Path(tempfile.mkdtemp(prefix="identity-",dir=base))/"data"
        import shutil
        self.addCleanup(shutil.rmtree,path.parent)
        path.write_bytes(b"inert retained metadata")
        expected = reader.identity(path)
        native_os = reader.os
        class NoNoFollow:
            def __getattr__(self, name):
                if name == "O_NOFOLLOW": raise AttributeError(name)
                return getattr(native_os, name)
        with patch.object(reader, "os", NoNoFollow()):
            self.assertEqual(reader.identity(path), expected)
            actual_fstat=native_os.fstat
            def descriptor_role(fd):
                row=actual_fstat(fd)
                fields={n:getattr(row,n) for n in dir(row) if n.startswith("st_")}
                fields.update(st_ctime_ns=row.st_ctime_ns+1,st_nlink=row.st_nlink+1)
                return SimpleNamespace(**fields)
            with patch.object(native_os,"fstat",side_effect=descriptor_role):
                self.assertEqual(reader.identity(path),expected)
            actual_lstat = Path.lstat
            row = actual_lstat(path)
            fields = {n:getattr(row,n) for n in dir(row) if n.startswith("st_")}
            fields["st_file_attributes"] = getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0x400)
            with patch.object(Path,"lstat",return_value=SimpleNamespace(**fields)), self.assertRaisesRegex(ValueError,"non_regular_input"), patch.object(native_os,"open",side_effect=AssertionError("reparse must refuse before open")):
                reader.identity(path)
            with patch.object(Path,"lstat",side_effect=[row,SimpleNamespace(**{**fields,"st_ino":row.st_ino+1})]), self.assertRaisesRegex(ValueError,"input_changed"):
                reader.identity(path)


    def test_progress_08_receipt_buffer_and_exact_linker(self):
        from types import SimpleNamespace
        import hashlib,shutil
        reader=self.reader
        base=Path(os.environ.get("P03_CI_PYTHON_FIXTURE",ROOT/".local/p03-ci-inert"))
        base.mkdir(mode=0o700,parents=True,exist_ok=True)
        work=Path(tempfile.mkdtemp(prefix="receipt-reader-",dir=base));self.addCleanup(shutil.rmtree,work)
        path=work/"receipt.json";raw=b'{"nonce":"original"}';path.write_bytes(raw)
        sha=hashlib.sha256(raw).hexdigest()
        with patch.object(reader,"load",side_effect=AssertionError("second pathname read")):
            self.assertEqual(reader.verified_receipt(path,sha),{"nonce":"original"})
        path.write_bytes(b'{"nonce":"replaced"}')
        with self.assertRaisesRegex(ValueError,"receipt_hash"):
            reader.verified_receipt(path,sha)
        path.write_bytes(raw)
        clang=work/"clang";clang.write_bytes(b"inert compiler; never executed")
        linker=work/"ld";linker.write_bytes(b"inert linker; never executed")
        other=work/"other-ld";other.write_bytes(linker.read_bytes())
        bound=lambda p:{"path":str(p),"pin":reader.identity(p)}
        self.assertEqual(reader.validate_linker(clang,bound(linker)),linker)
        with self.assertRaisesRegex(ValueError,"linker_selection"):reader.validate_linker(clang,bound(other))

    def test_progress_09_deleted_unconsumed_product_and_malformed_commands(self):
        import hashlib,shutil
        base=Path(os.environ.get("P03_CI_PYTHON_FIXTURE",ROOT/".local/p03-ci-inert"))
        base.mkdir(mode=0o700,parents=True,exist_ok=True)
        work=Path(tempfile.mkdtemp(prefix="deleted-product-",dir=base));self.addCleanup(shutil.rmtree,work)
        root=work/"source";root.mkdir(mode=0o700)
        for name in ("Cargo.toml","Cargo.lock","rust-toolchain.toml"):
            (root/name).write_bytes(b"inert manifest")
        frozen={**p03.product_map(root),"crates/unused.rs":{"kind":"file","mode":0o644,"size":1,"sha256":"a"*64}}
        manifest=work/"source.json";p03.write(manifest,frozen)
        original=work/"normal.json";p03.write(original,{"Cargo_exit":0,"normal_and_unit_distinct":True,"source_freeze":p03.record(manifest)})
        with self.assertRaisesRegex(ValueError,"compiled product differs"):
            p03.frozen_progress_normal(root,original,p03.pin(original)["sha256"],root)
        for argv in [[],None,"short",["one"],["a","b","c",4,"e"]]:
            with self.subTest(argv=argv),self.assertRaisesRegex(ValueError,"malformed case command"):
                p03.case_argv({"argv":argv})


class P03CurrentReceiverLinkmapTests(unittest.TestCase):
    def test_full_receiver_non_utf8_exact_archive_path(self):
        """Real receiver/bytes; Windows models only owned POSIX fixture stat facts."""
        import copy
        import secrets
        import shlex
        import shutil
        base=Path(os.environ.get("P03_CI_PYTHON_FIXTURE",ROOT/".local/p03-ci-inert"))
        base.mkdir(mode=0o700,parents=True,exist_ok=True)
        work=Path(tempfile.mkdtemp(prefix="receiver-r15-",dir=base))
        trace=os.environ.get("P03_R15_TRACE_DIR")
        if not trace:self.addCleanup(shutil.rmtree,work)
        if os.name=="nt":
            from types import SimpleNamespace
            import stat
            def fixture_stat(path):
                path=Path(path)
                self.assertTrue(path.resolve(strict=True).is_relative_to(work.resolve(strict=True)))
                row=path.lstat()
                fields={n:getattr(row,n) for n in dir(row) if n.startswith("st_")}
                fields.update(st_uid=0,st_mode=stat.S_IFMT(row.st_mode)|(0o700 if path.is_dir() else 0o600))
                return SimpleNamespace(**fields),0
            self.enterContext(patch.object(p03,"progress_fixture_metadata",side_effect=fixture_stat))
        def put(path,value):
            p03.write(path,value);return p03.record(path)
        def raw(path,value,mode=0o600):
            path.parent.mkdir(mode=0o700,parents=True,exist_ok=True)
            with path.open("xb") as f:f.write(value)
            path.chmod(mode);return p03.record(path)
        current=p03.selected_source(ROOT);view=work/"source"
        frozen=p03.snapshot(ROOT,view,current);inventory=put(work/"source.json",frozen)
        tool=raw(work/"toolchain/clang",b"inert metadata fixture; not a compiler\n")
        linker=raw(work/"toolchain/ld",b"inert metadata fixture; not a linker\n")
        ffi=raw(work/"normal/liblatexide_ffi.a",b"!<arch>\n")
        core=raw(work/"normal/liblatexide_core.rlib",b"!<arch>\n")
        empty=raw(work/"empty.raw",b"");image=raw(work/"INERT-image-never-executed",b"inert metadata fixture; not native code\n")
        witnesses=[];artifacts={}
        for crate,archive in [("latexide_core",core),("latexide_ffi",ffi)]:
            witnesses.append(put(work/(crate+"-compiler.json"),{"cwd":str(view),"query":False,"exit":0,
                "child_wait_reaped":True,"actual_argv":[tool["path"],"--crate-name",crate],"tool_after_sha256":tool["pin"]["sha256"]}))
            artifacts[crate]={"target":{"name":crate},"profile":{"test":False},"features":[],
                "manifest_path":str(view/"crates"/crate.replace("_","-")/"Cargo.toml"),"filenames":[archive["path"]]}
        dummy_dep=raw(work/"INERT-normal.d",b"inert dep-info fixture\n")
        closure=put(work/"closure.json",{"source_freeze":inventory,
            "inputs":{str(view/n):{"pin":pin} for n,pin in p03.product_map(view).items()},"known_generated":{},
            "normal_and_unit_dep_info":[dummy_dep],"compiler_traces":witnesses,
            "archive_MachO_members":[{"member":"INERT-only.o","cputype":0x100000c}]})
        build=put(work/"normal-build.json",{"Cargo_exit":0,"normal_and_unit_distinct":True,"source_freeze":inventory,
            "compiled_source_closure":closure,"normal_ffi":{**ffi,"cfg_test":False,"Cargo_artifact":artifacts["latexide_ffi"],"compiler_witnesses":witnesses},
            "normal_core":{**core,"cfg_test":False,"Cargo_artifact":artifacts["latexide_core"]}})
        roles=put(work/"roles.json",{"target":"aarch64-apple-darwin","ffi_cargo_artifact":artifacts["latexide_ffi"],
            "core_cargo_artifact":artifacts["latexide_core"],"compiler_witnesses":witnesses,
            "normal_build_original":build,"source_inventory":inventory,"architecture_evidence":closure})
        sdk=put(work/"sdk.json",{});links=put(work/"sdk-links.json",{})
        source={"root":str(view),"count":len(frozen),"inventory":inventory,"main_tree":"a"*40}
        library={**ffi,"role":"normal-ffi-staticlib","cfg_test":False,"target":"aarch64-apple-darwin"}
        receipt={"schema":"latexide.normal-session-progress.v1","source":source,"compiled_source":source,
            "normal_build":build,"normal_roles":roles,"library":library,"validator":p03.record(view/p03.RUNNER),
            "consumer":p03.record(view/p03.PROGRESS_CONSUMER),"lifecycle_consumer":p03.record(view/p03.CONSUMER),
            "header":p03.record(view/"include/latexide_core.h"),"compiler":tool,"linker":linker,
            "sdk_closure":sdk,"sdk_links":links,"host_sdk":str(work/"INERT-SDK")}
        nonce="1"*64;parent=902;outer=901
        expected_archive=ffi["path"].encode()
        archive=Path(ffi["path"])
        variants={
            "valid_non_utf8_exact_path":expected_archive,
            "missing_exact_path":b"no archive path",
            "R15_same_basename_other_target":str(archive.parent/"other-target"/archive.name).encode(),
            "prefix_archive_basename":str(archive.with_name("prefix-"+archive.name)).encode(),
            "suffix_archive_basename":str(archive.with_name(archive.stem+"-suffix"+archive.suffix)).encode(),
            "changed_archive_extension":str(archive.with_suffix(".different")).encode(),
            "archive_extension_suffix":expected_archive+b".backup",
            "archive_in_comment_only":expected_archive,
            "receipt_nonce_mismatch":expected_archive,
            "compile_nonce_mismatch":expected_archive,
            "empty_case_argv":expected_archive,
        }
        outcomes=[]
        for label,archive_bytes in variants.items():
            with self.subTest(label=label):
                case_root=work/label;case_root.mkdir(mode=0o700)
                run=case_root/("run-"+nonce);run.mkdir(mode=0o700)
                rawmap=b"# Object files:\n[  0] linker synthesized\n[  1] "+archive_bytes+b"(member.o)\n# Sections:\n# nonUTF8 \xff\x80\n"
                if label=="archive_in_comment_only":rawmap=b"# Object files:\n# "+archive_bytes+b"\n# nonUTF8 \xff\x80\n"
                with self.assertRaises(UnicodeDecodeError):rawmap.decode("utf-8")
                valid=label=="valid_non_utf8_exact_path"
                link_valid=valid or label in {"receipt_nonce_mismatch","compile_nonce_mismatch","empty_case_argv"}
                self.assertEqual(p03.linkmap_has_archive(rawmap,ffi["path"]),link_valid)
                linkmap=raw(run/"caller.linkmap",rawmap)
                dependencies={receipt[k]["path"]:receipt[k]["pin"] for k in ["consumer","lifecycle_consumer","header"]}
                depfile=raw(run/"caller.d",("INERT-target: "+" ".join(shlex.quote(p) for p in dependencies)+"\n").encode())
                rc=copy.deepcopy(receipt);rc["execution"]={"parent_pid":outer,"nonce":nonce,"work_root":str(run)}
                if label=="receipt_nonce_mismatch":rc["execution"]["nonce"]="2"*64
                rc_record=put(case_root/"receipt.json",rc)
                command={"argv":[tool["path"],"INERT-NOT-EXECUTED"],"cwd":str(run),"pid":903,"parent_pid":parent,
                    "exit":0,"timeout":False,"wait_reaped":True,"start_ns":100,"end_ns":200,"stdout":empty,"stderr":empty}
                compiled=put(case_root/"compiled.json",{"image":image,"compile":command,"library":library,
                    "compiled_source":source,"test_carrier":source,"validator":rc["validator"],
                    "dependencies":dependencies,"dependency_count":len(dependencies),"depfile":depfile["pin"],"linkmap":linkmap["pin"],"nonce":"2"*64 if label=="compile_nonce_mismatch" else nonce})
                rows=[]
                for number,case in enumerate(["H01","S01"],1001):
                    project=run/"fixtures"/(case+"-"+nonce);project.mkdir(mode=0o700,parents=True)
                    fixture={"main.tex":raw(project/"main.tex",b"INERT own fixture\n")["pin"],"NONCE":raw(project/"NONCE",nonce.encode())["pin"]}
                    obs={key:0 for key in ["A_pending_before","A_pending_after","A_completed_reply","A_hard_expired",
                        "A_ready_ns","A_newline_ns","A_close_begin_ns","A_closed_ns"]}
                    obs.update(case=case,status="PASS",stage="progress_oracle",pid=number,parent_pid=parent,nonce=nonce,
                        B_outcome=0,B_elapsed_ns=10,B_start_ns=20,B_end_ns=30,B_late_reply=0,B_late_ns=0,
                        runtime_free=1,matching_reply_free=1,owned_endpoints_absent=1,SIGPIPE_default=1)
                    if case=="S01":obs.update(A_pending_before=1,A_pending_after=1,A_completed_reply=1,A_ready_ns=10,
                        A_newline_ns=40,A_close_begin_ns=50,A_closed_ns=60)
                    stdout=raw(run/(case+".stdout"),(json.dumps(obs)+"\n").encode())
                    rows.append({"pid":number,"parent_pid":parent,"argv":[image["path"],case,str(project),nonce,str(parent)],
                        "exit":0,"timeout":False,"wait_reaped":True,"start_ns":100,"end_ns":200,"stdout":stdout,"stderr":empty,
                        "observation":obs,"fixture":fixture,"image":image["pin"],"nonce":nonce})
                if label=="empty_case_argv":rows[0]["argv"]=[]
                actual=put(case_root/"actual.json",{"status":"PASS","actual_cases":2,"selected":["H01","S01"],
                    "case_results":rows,"ignored":0,"filtered":0,"UNRUN":0,"Rust_Core_builds":0,"new_C11_links":1,"parent_pid":parent})
                guards=put(case_root/"guards.json",{"status":"EXPECTED_REFUSAL","compiler_product_children":0,
                    "guards":[{"guard":g,"status":"EXPECTED_REFUSAL","compiler_product_children":0} for g in p03.GUARDS]})
                run_id=secrets.token_hex(16)
                proof=put(case_root/"proof.json",{"origin_root":str(ROOT.resolve()),"source_sha256":current["sha256"],
                    "run_id":run_id,"current_CI_source":current,"progress_receipt":rc_record,"normal_receipt":build,
                    "normal_provenance":{"variant":"frozen-session-progress-normal","receipt":build,"origin":str(view)},
                    "C_binding":compiled,"actual_result":actual,"actual_runner_pid":parent,"nonce":nonce,
                    "maintained_runner":p03.record(view/p03.PROGRESS_RUNNER),"interpreter":tool,
                    "actual_runner":{"pid":parent,"parent_pid":outer,"stdout":empty,"stderr":empty},
                    "guards":{"exit":0,"wait_reaped":True,"stdout":guards,"stderr":empty}})
                summary=put(case_root/"summary.json",{"schema":1,"suite":"p03-session-progress","verification_run_id":run_id,
                    "source_sha256":current["sha256"],"tests":2,"passed":2,"failures":0,"errors":0,"skipped":0,"skipped_ids":[],"proof":proof})
                if valid:
                    self.assertEqual(p03.validate_result(ROOT,Path(summary["path"]),run_id,current["sha256"])["actual_cases"],2)
                    outcome="INERT_ADMISSION"
                else:
                    reason="nonce mismatch" if label in {"receipt_nonce_mismatch","compile_nonce_mismatch"} else "malformed case command" if label=="empty_case_argv" else "P03 raw linkmap exact normal archive"
                    with self.assertRaisesRegex(ValueError,reason):
                        p03.validate_result(ROOT,Path(summary["path"]),run_id,current["sha256"])
                    outcome="EXPECTED_REFUSAL"
                outcomes.append({"subcase":label,"outcome":outcome,"summary":summary,"linkmap":linkmap,
                    "role":"INERT_METADATA_ONLY_NOT_A_NATIVE_CASE_OR_COMPILER_PROOF"})
        self.assertEqual(len(outcomes),len(variants))
        if trace:
            trace_root=Path(trace);trace_root.mkdir(mode=0o700,parents=True,exist_ok=True)
            put(trace_root/(work.name+".json"),{"tests":1,"subcases":outcomes,"fixture_root":str(work),"native_children":0,
                "compiler_calls":0,"role":"portable receiver schema/byte regression; synthetic C/compiler outcomes are data, never executed"})



class P00ExplicitLocalNormalAdmissionTests(unittest.TestCase):
    """Local authority shapes only: no Cargo, compiler or product children."""
    def test_local_normal_authority_positive_and_strict_refusals(self):
        import copy
        import hashlib
        helper=p03.module(ROOT,"integration/registry/p00_main_fixture.py","p03_local_normal_guard")
        base=Path(os.environ.get("P03_CI_PYTHON_FIXTURE",ROOT/".local/p03-ci-inert"))
        base.mkdir(mode=0o700,parents=True,exist_ok=True)
        owner=Path(tempfile.mkdtemp(prefix="local-normal-",dir=base)).resolve()
        import shutil
        self.addCleanup(shutil.rmtree,owner)
        if os.name != "posix":
            with self.assertRaisesRegex(ValueError, "private descriptor backend unavailable"):
                helper.private(owner, True)
            return  # Actual Windows backend refusal, never local-Mac admission.
        source=owner/"source";source.mkdir(mode=0o700)
        entry=source/"inert-entry.py";entry.write_bytes(b"INERT DATA; NEVER EXECUTED");entry.chmod(0o644)
        tools={}
        for name in ("cargo","rustc"):
            tool=owner/name;tool.write_bytes(b"INERT TOOL DATA; NEVER EXECUTED");tool.chmod(0o755)
            tools[name]=helper.binding(tool)
        data={"schema":"p00-local-normal-admission-v1","purpose":"normal-ffi-witness-only",
              "owner_root":helper.private(owner,True),"source_root":str(source),
              "destination":str(owner/"new-normal"),"environment_file":str(owner/"env"),
              "caller_pid":os.getppid(),"nonce":"a"*64,"head":"b"*40,
              "tools":tools,"entrypoint":helper.binding(entry)}
        def admitted(body,index,expected=None):
            path=owner/("admission-"+str(index)+".json");path.write_text(json.dumps(body));path.chmod(0o600)
            sha=hashlib.sha256(path.read_bytes()).hexdigest()
            return helper._local_normal_admission(path,expected or sha,source,owner/"new-normal",owner/"env")
        with patch.object(helper,"__file__",str(entry)), patch.object(helper.sys,"platform","darwin"), patch.dict(os.environ,{"GITHUB_ACTIONS":"false"}):
            with patch.object(helper.sys,"platform","linux"), self.assertRaisesRegex(ValueError,"local admission origin"):
                admitted(data,"non-mac")
            with patch.dict(os.environ,{"GITHUB_ACTIONS":"true"}), self.assertRaisesRegex(ValueError,"local admission origin"):
                admitted(data,"hosted")
            self.assertEqual(admitted(data,0),data)
            with patch.object(helper,"read",side_effect=AssertionError("must parse admitted bytes")):
                self.assertEqual(admitted(data,"single-buffer"),data)
            real_fdopen=helper.os.fdopen
            class SwappedBody:
                def __init__(self,*args,**kw):self.inner=real_fdopen(*args,**kw)
                def __enter__(self):self.inner.__enter__();return self
                def __exit__(self,*args):return self.inner.__exit__(*args)
                def fileno(self):return self.inner.fileno()
                def read(self,limit):
                    original=self.inner.read(limit)
                    return original.replace(b'"nonce": "'+b'a'*64+b'"',b'"nonce": "'+b'c'*64+b'"')
            with patch.object(helper.os,"fdopen",side_effect=SwappedBody), self.assertRaisesRegex(ValueError,"admission body changed"):
                admitted(data,"body-swap")
            with self.assertRaisesRegex(ValueError,"admission hash"):admitted(data,1,"0"*64)
            for index,field in enumerate(("shape","parent","parent-bool","nonce","HEAD","scope","tool","entry"),2):
                mutant=copy.deepcopy(data)
                if field=="shape":mutant["unknown"]=True
                elif field=="parent":mutant["caller_pid"]=os.getppid()+1000000
                elif field=="parent-bool":mutant["caller_pid"]=True
                elif field=="nonce":mutant["nonce"]="a"*32
                elif field=="HEAD":mutant["head"]="b"*39
                elif field=="scope":mutant["destination"]="/private/tmp/outside-inert"
                elif field=="tool":mutant["tools"]["rustc"]["sha256"]="0"*64
                else:mutant["entrypoint"]["sha256"]="0"*64
                with self.subTest(field=field),self.assertRaises(ValueError):admitted(mutant,index)

if __name__ == "__main__":
    unittest.main()
