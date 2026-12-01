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
        spec=p03.progress_catalog(ROOT)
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


class P03CurrentReceiverLinkmapTests(unittest.TestCase):
    def test_full_receiver_non_utf8_exact_archive_path(self):
        """Full unmocked receiver on inert metadata; no image/tool is executed."""
        import copy
        import secrets
        import shlex
        import shutil
        base=Path(os.environ.get("P03_CI_PYTHON_FIXTURE",ROOT/".local/p03-ci-inert"))
        base.mkdir(mode=0o700,parents=True,exist_ok=True)
        work=Path(tempfile.mkdtemp(prefix="receiver-r15-",dir=base))
        trace=os.environ.get("P03_R15_TRACE_DIR")
        if not trace:self.addCleanup(shutil.rmtree,work)
        def put(path,value):
            p03.write(path,value);return p03.record(path)
        def raw(path,value,mode=0o600):
            path.parent.mkdir(mode=0o700,parents=True,exist_ok=True)
            with path.open("xb") as f:f.write(value)
            path.chmod(mode);return p03.record(path)
        current=p03.selected_source(ROOT);view=work/"source"
        frozen=p03.snapshot(ROOT,view,current);inventory=put(work/"source.json",frozen)
        tool=raw(work/"INERT-tool-never-executed",b"inert metadata fixture; not a compiler\n")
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
            "header":p03.record(view/"include/latexide_core.h"),"compiler":tool,"linker":tool,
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
        }
        outcomes=[]
        for label,archive_bytes in variants.items():
            with self.subTest(label=label):
                case_root=work/label;case_root.mkdir(mode=0o700)
                run=case_root/("run-"+nonce);run.mkdir(mode=0o700)
                rawmap=b"\xffINERT nonUTF8 linkmap\x80\n"+archive_bytes+b"\n"
                with self.assertRaises(UnicodeDecodeError):rawmap.decode("utf-8")
                valid=label=="valid_non_utf8_exact_path"
                self.assertEqual(expected_archive in rawmap,valid)
                linkmap=raw(run/"caller.linkmap",rawmap)
                dependencies={receipt[k]["path"]:receipt[k]["pin"] for k in ["consumer","lifecycle_consumer","header"]}
                depfile=raw(run/"caller.d",("INERT-target: "+" ".join(shlex.quote(p) for p in dependencies)+"\n").encode())
                rc=copy.deepcopy(receipt);rc["execution"]={"parent_pid":outer,"nonce":nonce,"work_root":str(run)}
                rc_record=put(case_root/"receipt.json",rc)
                command={"argv":[tool["path"],"INERT-NOT-EXECUTED"],"cwd":str(run),"pid":903,"parent_pid":parent,
                    "exit":0,"timeout":False,"wait_reaped":True,"start_ns":100,"end_ns":200,"stdout":empty,"stderr":empty}
                compiled=put(case_root/"compiled.json",{"image":image,"compile":command,"library":library,
                    "compiled_source":source,"test_carrier":source,"validator":rc["validator"],
                    "dependencies":dependencies,"dependency_count":len(dependencies),"depfile":depfile["pin"],"linkmap":linkmap["pin"],"nonce":nonce})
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
                    with self.assertRaisesRegex(ValueError,"P03 raw linkmap exact normal archive"):
                        p03.validate_result(ROOT,Path(summary["path"]),run_id,current["sha256"])
                    outcome="EXPECTED_REFUSAL"
                outcomes.append({"subcase":label,"outcome":outcome,"summary":summary,"linkmap":linkmap,
                    "role":"INERT_METADATA_ONLY_NOT_A_NATIVE_CASE_OR_COMPILER_PROOF"})
        self.assertEqual(len(outcomes),6)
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
        with patch.object(helper,"__file__",str(entry)),patch.dict(os.environ,{"GITHUB_ACTIONS":"false"}):
            self.assertEqual(admitted(data,0),data)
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
