"""P01 parent-owned crash cohorts. No child entry is a standalone test.

The driver is only called by the trusted P00 step runner. Stored receipts and
manifest commands are data. Revalidation performs no process execution.
"""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import importlib.util
import json
import os
from pathlib import Path, PureWindowsPath
import re
import secrets
import stat
import sys

# Filled from the explicitly frozen, reviewed P01 input by the candidate builder.
SOURCE_PINS = {'crates/latexide-core/tests/recovery_contract.rs': {'sha256': '969fa145f611a4017875c7ee0350421ee495da08d43138004521f2f9e3b51709', 'bytes': 15497, 'mode': 420}, 'crates/latexide-core/src/services/recovery/durable_tests.rs': {'sha256': '12d99f121a6df6c9573f159b7acafa0ee54617c5201698227b4515f1c64673e3', 'bytes': 31208, 'mode': 420}, 'crates/latexide-core/src/services/recovery/runtime_tests.rs': {'sha256': '1dc038a399488e3b043502011612d85ca6282e7ebaefb9f2e1e66dca7d42bfa3', 'bytes': 22538, 'mode': 420}}
SENTINELS = ("crates/latexide-core/src/services/recovery/durable_tests.rs",
             "crates/latexide-core/src/services/recovery/runtime_tests.rs")
PARENTS = {
    "durable": "durable_contract::durable_own_child_exit_matrix_preserves_last_caller_observed_ack",
    "runtime": "runtime_contract::runtime_own_process_exit_restores_committed_state_save_intent_and_undo",
}
CHILDREN = {"durable": "durable_contract::durable_crash_child",
            "runtime": "runtime_contract::runtime_crash_child"}
EXCLUDED = tuple(sorted([*PARENTS.values(), *CHILDREN.values()]))
APPEND = ("JournalWrite", "JournalPartiallyWritten", "JournalWritten", "JournalFlushed",
          "JournalSync", "JournalSynced", "JournalParentSync", "JournalParentSynced",
          "BeforeAck", "after_return")
CHECKPOINT = ("CheckpointWrite", "CheckpointPartiallyWritten", "CheckpointWritten",
              "CheckpointFlushed", "CheckpointSync", "CheckpointSynced", "CheckpointRename",
              "CheckpointRenamed", "CheckpointParentSync", "CheckpointParentSynced",
              "JournalWrite", "JournalPartiallyWritten", "JournalWritten", "JournalFlushed",
              "JournalSync", "JournalSynced", "JournalRename", "JournalRenamed",
              "JournalParentSync", "JournalParentSynced", "BeforeAck", "after_return")
RUNTIME = {
    "edit_before_publish": ("BeforePublish", 2),
    "edit_after_publish": ("Published", 2),
    "save_intent_published": ("Published", 3),
    "save_final_prepared": ("Prepared", 4),
    "undo_after_save": ("Published", 5),
}
OWN_ENV = ("P01_CHILD_ROOT", "P01_CHILD_MODE", "P01_CHILD_PHASE", "P01_CHILD_PROJECT",
           "P01_CHILD_STORAGE", "P01_CHILD_CASE", "P01_CHILD_NONCE", "P01_RUN_NONCE",
           "P01_DURABLE_SCRATCH", "P01_RUNTIME_SCRATCH")
P18_ENV = ("LATEXIDE_P18_PHASE2_ROOT", "LATEXIDE_P18_PHASE3_ROOT",
           "LATEXIDE_P18_TEX_PREFIX", "LATEXIDE_P18_TEX_RUN",
           "LATEXIDE_P18_SOURCE_SHA256", "LATEXIDE_P18_FIXTURE_NONCE",
           "LATEXIDE_P18_PROVISION_SHA256", "LATEXIDE_P18_VERIFICATION_RUN_ID")


_p02_adapter = None


def _p02_module():
    global _p02_adapter
    if _p02_adapter is None:
        spec = importlib.util.spec_from_file_location("latexide_p02_ci", Path(__file__).with_name("p02_ci.py"))
        _p02_adapter = importlib.util.module_from_spec(spec); spec.loader.exec_module(_p02_adapter)
    return _p02_adapter


def require(ok, message):
    if not ok:
        raise ValueError(message)


def same(a, b):
    return json.dumps(a, sort_keys=True, separators=(",", ":"), allow_nan=False) == json.dumps(
        b, sort_keys=True, separators=(",", ":"), allow_nan=False)


def uint(value, message, maximum=None):
    require(type(value) is int and value >= 0 and (maximum is None or value <= maximum), message)
    return value


def unique(pairs):
    result = {}
    for k, v in pairs:
        require(k not in result, "Duplicate P01 evidence field")
        result[k] = v
    return result


def read(path, limit=1024 * 1024):
    with Path(path).open("rb") as f:
        raw = f.read(limit + 1)
    require(len(raw) <= limit, "P01 evidence quota")
    return json.loads(raw, object_pairs_hook=unique)


def text(path, limit=1024 * 1024):
    with Path(path).open("rb") as f:
        raw = f.read(limit + 1)
    require(len(raw) <= limit, "P01 raw log quota")
    return raw.decode("utf-8", errors="strict")


def _mode(path):
    """Actual filesystem permission observation; synthetic tests may model this boundary."""
    return stat.S_IMODE(Path(path).stat().st_mode)


def binding(path):
    path = Path(path)
    s = path.lstat()
    require(stat.S_ISREG(s.st_mode) and not path.is_symlink(), "P01 regular file required")
    with path.open("rb") as f:
        sha = hashlib.file_digest(f, "sha256").hexdigest()
    return {"path": str(path.resolve()), "sha256": sha, "bytes": s.st_size,
            "mode": _mode(path), "device": s.st_dev, "inode": s.st_ino,
            "uid": s.st_uid, "kind": "file"}


def scratch_binding(scratch):
    s = scratch.lstat()
    require(stat.S_ISDIR(s.st_mode) and not scratch.is_symlink(), "P01 scratch directory type")
    return {"path": str(scratch.resolve()), "device": s.st_dev, "inode": s.st_ino,
            "uid": s.st_uid, "mode": _mode(scratch),
            "marker": binding(scratch / "COHORT")}


def private_path(path, parent, directory=False):
    path, owner = Path(path), Path(parent)
    require(path.is_absolute() and owner.is_absolute() and ".." not in path.parts
            and ".." not in owner.parts, "Absolute lexical owned P01 output required")
    require(path.is_relative_to(owner), "P01 output is not lexically under its owner")
    require(path.resolve(strict=True).is_relative_to(owner.resolve(strict=True)), "P01 output escaped owned scratch")
    require(not owner.is_symlink(), "P01 owner symlink")
    current = owner
    for part in path.relative_to(owner).parts:
        current /= part
        require(not current.is_symlink(), "P01 output symlink")
    require(path.is_dir() if directory else path.is_file(), "Missing P01 output")
    return path


def catalog(root):
    root = Path(root)
    present = [p for p in SENTINELS if (root / p).exists()]
    if not present:
        return None  # The current committed main has only the read-only first slice.
    require(len(present) == len(SENTINELS) and bool(SOURCE_PINS), "Partial P01 cohort source")
    observed = {}
    for name, expected in SOURCE_PINS.items():
        row = binding(root / name)
        require(same({k: row[k] for k in ("sha256", "bytes", "mode")}, expected),
                "Unreviewed P01 child/parent source contract")
        observed[name] = row
    return observed


def skipped_arguments():
    return [v for name in EXCLUDED for v in ("--skip", name)]


def prepare_record(record, expected_argv, run_id, source_sha256, tool):
    """Detach the actual step record; types/status are checked again on readback."""
    require(isinstance(run_id, str) and re.fullmatch("[0-9a-f]{32}", run_id) is not None, "P01 step nonce")
    require(isinstance(source_sha256, str) and re.fullmatch("[0-9a-f]{64}", source_sha256) is not None, "P01 source digest")
    require(same(record.get("command"), expected_argv), "P01 parent driver command changed")
    require(record.get("status") == "passed" and type(record.get("exit_code")) is int
            and record["exit_code"] == 0 and record.get("timed_out") is False,
            "P01 parent driver did not pass")
    require(record.get("name") == "rust-workspace", "P01 parent driver identity")
    require(record.get("log", {}).get("kind") == "command_log", "P01 parent log kind")
    require(binding(record["log"]["path"])["sha256"] == record["log"]["sha256"],
            "P01 parent driver log changed")
    require(same(binding(tool["path"]), tool), "P01 build tool changed")
    context = {"name": record["name"], "command": record["command"],
            "exit_code": record["exit_code"], "timed_out": record["timed_out"],
            "status": record["status"], "log": binding(record["log"]["path"]),
            "verification_run_id": run_id, "source_sha256": source_sha256, "tool": tool}
    if "p18_environment" in record:
        context["p18_environment"] = record["p18_environment"]
        if record["p18_environment"]:
            require(type(record.get("child_pid")) is int and record["child_pid"] > 0,
                    "P18 Cargo parent process identity")
            context["p18_cargo_pid"] = record["child_pid"]
    if "f05_namespace" in record:
        context["f05_namespace"] = record["f05_namespace"]
    if "p00_context" in record or "p00_process" in record:
        require("p00_context" in record and "p00_process" in record and type(record.get("child_pid")) is int,"Partial P00 compile admission")
        context["compiled_invocation"]=json.loads(json.dumps({"context":record["p00_context"],"process":record["p00_process"],"cargo_pid":record["child_pid"]}))
    return context


def build_images(root, context, target):
    """Read Cargo messages captured by this exact successful step, never glob old bins."""
    require(same(binding(context["log"]["path"]), context["log"]), "Stale P01 Rust log")
    raw = text(context["log"]["path"], 16 * 1024 * 1024)
    images = []
    for line in raw.splitlines():
        try:
            item = json.loads(line)
        except ValueError:
            continue
        if not isinstance(item, dict) or item.get("reason") != "compiler-artifact":
            continue
        if not item.get("executable") or item.get("profile", {}).get("test") is not True:
            continue
        binary = Path(item["executable"])
        require(type(item.get("fresh")) is bool, "Cargo fresh flag type")
        require(binary.resolve(strict=True).is_relative_to(Path(target).resolve(strict=True)),
                "P01 binary outside actual target")
        b = binding(binary)
        require(b["mode"] & 0o111, "P01 test image is not executable")
        images.append({"target": item["target"]["name"], "src_path": item["target"]["src_path"],
                       "fresh": item.get("fresh"), "binary": b})
    require(images and len({x["binary"]["path"] for x in images}) == len(images),
            "Missing or duplicate captured Cargo test images")
    owned = [x for x in images if x["target"] == "recovery_contract"
             and Path(x["src_path"]).resolve() == (Path(root) / "crates/latexide-core/tests/recovery_contract.rs").resolve()]
    require(len(owned) == 1 and owned[0]["fresh"] is False, "No fresh current P01 test artifact")
    return images, owned[0], raw


def parse_discovery(raw):
    ids = []
    for line in raw.splitlines():
        if not line.strip():
            continue
        m = re.fullmatch(r"([A-Za-z_][A-Za-z_0-9:]*)\: test", line)
        if m:
            ids.append(m[1])
        else:
            footer = re.fullmatch(r"(\d+) tests?, (\d+) benchmarks?", line)
            require(footer is not None and int(footer[1]) == len(ids) and int(footer[2]) == 0,
                    "Unknown P01 discovery output")
    require(len(ids) == len(set(ids)), "Duplicate P01 discovery ID")
    return ids


def libtest_observation(raw, allow_empty=False):
    """Complete named outcomes partitioned by actual libtest summaries.

    A summary never completes an unfinished named test. Unknown/interleaved
    terminal formats fail closed; this is not a doctest/bench format fallback.
    """
    require(type(raw) is str and len(raw.encode("utf-8")) <= 16 * 1024 * 1024,
            "Libtest raw input quota/type")
    events, partitions, current = [], [], []
    pending = None
    declared = None
    summary_pattern = (r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; "
                       r"(\d+) measured; (\d+) filtered out;(?: finished in [0-9.]+s)?")
    def terminal(value):
        if value in ("ok", "FAILED"): return value
        if value == "ignored" or value.startswith("ignored, "): return "ignored"
        return None
    for line in raw.splitlines():
        if line.startswith("test result:"):
            found = re.fullmatch(summary_pattern, line)
            require(found is not None and pending is None, "Missing named terminal outcome or malformed libtest summary")
            status, passed, failed, ignored, measured, filtered = found.groups()
            counts = Counter(outcome for name, outcome in current)
            require(declared is None or declared == len(current), "Running header disagrees with named methods")
            require(int(measured) == 0 and (counts["ok"], counts["FAILED"], counts["ignored"])
                    == (int(passed), int(failed), int(ignored)), "Named outcomes disagree with libtest counts")
            require(len({name for name, outcome in current}) == len(current), "Duplicate named method in one partition")
            require((status == "ok") == (int(failed) == 0), "Libtest result status disagrees with failures")
            partitions.append({"status": status, "passed": int(passed), "failed": int(failed),
                               "ignored": int(ignored), "filtered": int(filtered), "events": list(current)})
            current = []; declared = None
        elif re.fullmatch(r"running (\d+) tests?", line):
            require(pending is None and not current and declared is None, "Unexpected running header in a test partition")
            declared = int(re.fullmatch(r"running (\d+) tests?", line).group(1))
        elif line.startswith("test "):
            found = re.fullmatch(r"test ([A-Za-z_][A-Za-z_0-9:]*)(?: - should panic)? \.\.\.(?: (.*))?", line)
            require(found is not None and pending is None, "Unknown or unfinished named libtest method")
            name, tail = found.groups()
            # A display qualifier must not hide a reserved child ID from evidence guards.
            require(not (line.startswith(f"test {name} - should panic ...")
                         and name.split("::")[-1] in {method.split("::")[-1] for method in CHILDREN.values()}),
                    "Private P01 crash child cannot use should-panic reporting")
            state = terminal((tail or "").strip())
            if state is None: pending = name
            else: current.append((name, state)); events.append((name, state))
        elif terminal(line.strip()) is not None:
            require(pending is not None, "Unowned libtest terminal outcome")
            item = (pending, terminal(line.strip())); current.append(item); events.append(item); pending = None
    require(pending is None and declared is None and not current and partitions, "Missing libtest terminal outcome or summary")
    require(allow_empty or bool(events), "Zero named libtest methods")
    return {"events": events, "partitions": partitions}


def phase_binding(record, name, image, context, scratch, nonce):
    require(record.get("name") == name, "P01 phase identity changed")
    require(record.get("log", {}).get("path") == str(Path(scratch) / (name + ".log")),
            "P01 phase log partition changed")
    require(same(record.get("context_binding"), {"phase": name,
        "verification_run_id": context["verification_run_id"], "source_sha256": context["source_sha256"],
        "binary": image["binary"], "driver_nonce": nonce}), "P01 phase binary/source/run binding changed")


FFI_NORMAL_VARIANT = "p01-ffi-normal-partitions-v1"
FFI_NORMAL_GROUP_SIZE = 16
SECURITY_NORMAL_VARIANT = "p01-security-normal-partitions-v1"
CORE_NORMAL_VARIANT = "p01-core-normal-partitions-v1"

def _partition_main_module():
    spec=importlib.util.spec_from_file_location("p01_partition_main",Path(__file__).with_name("p00_main_fixture.py"))
    value=importlib.util.module_from_spec(spec);spec.loader.exec_module(value);return value

def ffi_partitioned_image(root, image):
    return image["target"]=="latexide_ffi" and Path(image["src_path"]).resolve()==Path(root).resolve()/"crates/latexide-ffi/src/lib.rs"

def security_partitioned_image(root, image):
    return (image["target"] == "security_policy_contract" and
            Path(image["src_path"]).resolve() == Path(root).resolve()/"crates/latexide-core/tests/security_policy_contract.rs")

def core_partitioned_image(root, image):
    return (image["target"] == "latexide_core" and
            Path(image["src_path"]).resolve() == Path(root).resolve()/"crates/latexide-core/src/lib.rs")

def p18_partition_role(root, image):
    if security_partitioned_image(root, image): return "security-policy"
    if core_partitioned_image(root, image): return "core-unit"
    return None

def p18_partition_family(root, image):
    role = p18_partition_role(root, image)
    return {"security-policy": "security-p18", "core-unit": "core-p18"}.get(role)

def partitioned_image(root, image):
    return ffi_partitioned_image(root, image) or p18_partition_role(root, image) is not None

def partition_variant(root, image):
    require(partitioned_image(root, image), "Unknown partition image role")
    return (CORE_NORMAL_VARIANT if core_partitioned_image(root, image) else
            SECURITY_NORMAL_VARIANT if security_partitioned_image(root, image) else FFI_NORMAL_VARIANT)

def normal_phase_index(name):
    match=re.fullmatch(r"normal-(0|[1-9][0-9]*)(?:-p([0-9]{3}))?",name)
    require(match is not None,"Unknown normal phase variant")
    return int(match[1])

def normal_image_phase(name):
    # P02 retains its per-image role; the full child binding stays in its parent.
    return "normal-" + str(normal_phase_index(name))

def ffi_partition_plan(root, image, discovered, index):
    require(partitioned_image(root,image) and image["fresh"] is False,"Current fresh partition image required")
    require(type(discovered) is list and len(discovered)==len(set(discovered)) and
            all(type(n) is str and re.fullmatch(r"[A-Za-z_][A-Za-z_0-9:]*",n) for n in discovered),"Invalid FFI discovery")
    wanted=sorted(set(discovered)-set(EXCLUDED));require(wanted,"Zero FFI normal methods")
    groups=[];claimed=set()
    def family(label,methods):
        methods=sorted(methods)
        require(methods and set(methods).issubset(wanted) and not claimed.intersection(methods),"Missing/overlapping FFI family")
        claimed.update(methods);groups.append({"family":label,"methods":methods})
    if p18_partition_role(root, image) is not None:
        # The unchanged P18 reader admits the complete phase2/phase3 pair for
        # one actual image/child. Keep that pair in a dedicated exact group.
        role = p18_partition_role(root, image)
        tex=sorted(_p18_module().IMAGE_METHODS[role]["methods"].values())
        if set(tex).intersection(wanted):
            family(p18_partition_family(root, image), tex)
        rest=sorted(set(wanted)-claimed)
        for offset in range(0, len(rest), FFI_NORMAL_GROUP_SIZE):
            family(("core-methods-" if role == "core-unit" else "security-methods-")+str(offset//FFI_NORMAL_GROUP_SIZE), rest[offset:offset+FFI_NORMAL_GROUP_SIZE])
        require(groups and len(groups)<1000 and claimed==set(wanted), "Incomplete security plan")
        for number, group in enumerate(groups):
            group["phase"]="normal-"+str(index)+"-p"+f"{number:03}"
        return groups
    main=_partition_main_module().catalog(root)
    if main is not None:family("main6",main["methods"])
    f05=f05_methods(root)
    if any(n.startswith(F05_PREFIX) for n in wanted):
        f05_case_ids(root,wanted);family("f05",f05)
    p02=_p02_module()
    if p02.catalog(root) is not None:
        p02.selected(root,image,wanted);family("p02",p02.methods(root)["ffi"])
    rest=sorted(set(wanted)-claimed)
    for offset in range(0,len(rest),FFI_NORMAL_GROUP_SIZE):family("methods-"+str(offset//FFI_NORMAL_GROUP_SIZE),rest[offset:offset+FFI_NORMAL_GROUP_SIZE])
    require(groups and len(groups)<1000 and [n for n in wanted if n not in claimed]==[],"Incomplete FFI plan")
    for number,group in enumerate(groups):group["phase"]="normal-"+str(index)+"-p"+f"{number:03}"
    return groups

def ffi_partition_command(image, methods):
    require(type(methods) is list and methods and len(methods)==len(set(methods)),"Zero/duplicate FFI child selection")
    return [image["binary"]["path"],"--include-ignored","--nocapture","--test-threads=1","--exact",*methods]

def ffi_compile_binding(root, context):
    p00=_partition_main_module();present=p00.catalog(root) is not None
    compiled=context.get("compiled_invocation")
    if compiled is None:
        require(not present,"Missing actual Main6 compile admission")
        return {"role":"generic-Cargo-run32","nonce":context["verification_run_id"]}
    require(type(compiled) is dict and set(compiled)=={"context","process","cargo_pid"},"Unknown compile admission shape")
    p00.bound(compiled["context"]["binding"]);ctx=p00.read(compiled["context"]["path"])
    require(ctx["root"]==str(Path(root).resolve()) and ctx["source_sha256"]==context["source_sha256"] and
            ctx["run_id"]==context["verification_run_id"] and ctx["command"]==context["command"],"Compile source/nonce/command changed")
    process=p00.process_observation(compiled["process"],compiled["cargo_pid"],context["command"])
    spec=p00.read(p00.bound(process["spec"])["path"])
    require(spec["mode"]=="cargo" and re.fullmatch(r"[0-9a-f]{64}",spec["nonce"]) and
            process["context"]==compiled["context"]["binding"],"Actual Cargo compile nonce/context changed")
    return {"role":"p00-actual-Cargo-launch64","nonce":spec["nonce"],"parent_pid":spec["controller_pid"],"context":compiled["context"]["binding"]}

def ffi_partition_header(root, image, context, nonce, driver_pid):
    require(type(driver_pid) is int and driver_pid>0,"FFI actual driver parent")
    compile_binding=ffi_compile_binding(root,context)
    if "parent_pid" in compile_binding:require(driver_pid==compile_binding["parent_pid"],"FFI compile/normal driver parent changed")
    return {"variant":partition_variant(root,image),"image":image["binary"],"source_sha256":context["source_sha256"],
            "compile_binding":compile_binding,"driver_nonce":nonce,"driver_pid":driver_pid}

def ffi_partition_process_admission(root, record, image, plan, header, context):
    require(same(record.get("partition_binding"),{**header,**plan}),"FFI partition source/image/compile/parent/nonce binding changed")
    if p18_partition_role(root, image) is not None:
        require(header["variant"]==partition_variant(root,image) and "p00_process" not in record,
                "Security child cannot impersonate Main6 image admission")
        require(type(record.get("parent_pid")) is int and record["parent_pid"]==header["driver_pid"] and
                type(record.get("child_pid")) is int and record["child_pid"]>0,
                "Security direct child/parent identity changed")
        require(same(binding(image["binary"]["path"]),image["binary"]), "Security image replaced")
        return None
    if header["compile_binding"]["role"]=="p00-actual-Cargo-launch64":
        p00=_partition_main_module();process=record.get("p00_process");require(type(process) is dict,"FFI per-child admission missing")
        observed=p00.process_observation(process,record["child_pid"],record["command"])
        spec=p00.read(p00.bound(observed["spec"])["path"])
        require(spec["mode"]=="image" and spec["controller_pid"]==header["driver_pid"] and
                observed["context"]==header["compile_binding"]["context"] and
                spec["source_sha256"]==context["source_sha256"] and spec["command"]==ffi_partition_command(image,plan["methods"]),"FFI child source/parent/command admission changed")
        p00.bound_image(image["binary"])
        require(spec["executable"]=={k:image["binary"][k] for k in ("path","sha256","bytes","mode")} and
                p00.private(spec["fixture"]["path"],True)==spec["fixture"],"FFI child image/fixture replaced")
        require(re.fullmatch(r"[0-9a-f]{64}",spec["nonce"]) is not None,"FFI child fixture nonce")
        return {"directory":spec["directory"],"fixture":spec["fixture"],"nonce":spec["nonce"]}
    require(_partition_main_module().catalog(root) is None and "p00_process" not in record,"Unqualified generic FFI child origin")
    return None

def _ffi_record_reference(reference, scratch, phase):
    path=Path(scratch)/(phase+".json");private_path(path,scratch)
    require(reference.get("path")==str(path) and same(reference,binding(path)),"Stale/foreign FFI partition record binding")
    st=path.lstat();require(st.st_nlink==1 and _mode(path)==(0o600 if os.name=="posix" else 0o666),"FFI private record mode/link")
    require(same(binding(path),reference),"FFI partition original reference changed")
    with path.open("rb") as f:raw=f.read(1024*1024+1)
    require(len(raw)<=1024*1024 and len(raw)==reference["bytes"] and hashlib.sha256(raw).hexdigest()==reference["sha256"] and
            same(binding(path),reference),"FFI partition record body changed while reading")
    record=json.loads(raw,object_pairs_hook=unique)
    require(same(binding(path),reference),"FFI partition record changed after parsing")
    return record

def ffi_partition_records(root,image,discovery,envelope,index,scratch,nonce,context):
    require(type(envelope) is dict and set(envelope)=={"variant","binding","plan","records"} and
            envelope["variant"]==partition_variant(root,image),"Unknown/missing FFI partition variant")
    ids=parse_discovery(text(discovery["all"]["log"]["path"]));plan=ffi_partition_plan(root,image,ids,index)
    require(type(envelope["plan"]) is list and same(envelope["plan"],plan),"FFI plan missing/duplicate/unknown/reordered methods")
    require(type(envelope["binding"]) is dict and type(envelope["binding"].get("driver_pid")) is int,"FFI driver type")
    header=ffi_partition_header(root,image,context,nonce,envelope["binding"]["driver_pid"])
    require(same(envelope["binding"],header) and type(envelope["records"]) is list and len(envelope["records"])==len(plan),"FFI envelope source/image/compile/nonce or record count")
    rows=[];admissions=[]
    for group,reference in zip(plan,envelope["records"]):
        row=_ffi_record_reference(reference,scratch,group["phase"])
        admissions.append(ffi_partition_process_admission(root,row,image,group,header,context));rows.append((group,row))
    actual=[a for a in admissions if a is not None]
    require(len({a["directory"] for a in actual})==len(actual) and len({a["nonce"] for a in actual})==len(actual),"FFI reused child fixture/nonce")
    return rows

def ffi_partition_observation(root,image,discovery,envelope,index,scratch,nonce,context,p18):
    rows=ffi_partition_records(root,image,discovery,envelope,index,scratch,nonce,context);identities=[];parts=[]
    for group,record in rows:
        current,observations=normal_observation([image],[discovery],[record],scratch,nonce,context,p18,ffi_child=group)
        require(len(observations)==1,"FFI child observation cardinality")
        identities.extend(current)
        parts.append({"phase":group["phase"],"record":binding(Path(scratch)/(group["phase"]+".json")),
            "observation_sha256":hashlib.sha256(json.dumps(observations[0],sort_keys=True,separators=(",",":"),allow_nan=False).encode()).hexdigest()})
    discovered=parse_discovery(text(discovery["all"]["log"]["path"]));wanted=sorted(set(discovered)-set(EXCLUDED))
    require(Counter(x["method_id"] for x in identities)==Counter(wanted),"FFI complete disjoint method coverage")
    return identities,{"variant":partition_variant(root,image),"binary":image["binary"],"method_ids":wanted,"partitions":parts}

def _normal_p02_selected(root,image,ids,partitioned=False):
    if partitioned and not any(n.startswith(_p02_module().FFI) for n in ids):return False
    return _p02_module().selected(root,image,ids)

def run_ffi_partitions(root,image,discovery,index,scratch,nonce,context,invoke,p18=None):
    ids=parse_discovery(text(discovery["all"]["log"]["path"]));plan=ffi_partition_plan(root,image,ids,index)
    header=ffi_partition_header(root,image,context,nonce,os.getpid());references=[]
    for group in plan:
        row=invoke(group["phase"],ffi_partition_command(image,group["methods"]),image,
                   normal_ids=group["methods"],partition_binding={**header,**group})
        ffi_partition_process_admission(root,row,image,group,header,context)
        normal_observation([image],[discovery],[row],scratch,nonce,context,p18,ffi_child=group)
        references.append(binding(Path(scratch)/(group["phase"]+".json")))
    return {"variant":partition_variant(root,image),"binding":header,"plan":plan,"records":references}


def normal_command(image, ids):
    return [image["binary"]["path"], "--include-ignored", "--nocapture", "--test-threads=1",
            *[value for name in EXCLUDED if name in ids for value in ("--skip", name)]]


def _p18_module():
    path = Path(__file__).with_name("p18_ci.py")
    spec = importlib.util.spec_from_file_location("p01_p18_contract", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def _directory_binding(path, private=False, *, owner=None):
    path = Path(path)
    # System aliases above the declared owner are not fixture symlinks.
    private_path(path, path if owner is None else owner, directory=True)
    s = path.lstat()
    require(stat.S_ISDIR(s.st_mode), "P18 directory object required")
    require(not private or _mode(path) == 0o700, "P18 namespace must be private")
    return {"path": str(path), "device": s.st_dev, "inode": s.st_ino,
            "uid": s.st_uid, "mode": _mode(path)}


def p18_cargo_environment(env, context, command):
    return _p18_module().cargo_environment(env, context, command)


def _p18_outputs(env, raw, ids, images, context, execution=None, *, cargo=False, driver_pid=None, fixture_only=False):
    """Seal only predeclared image/method runs;never select paths from observed markers."""
    p18 = _p18_module()
    require(env["LATEXIDE_P18_SOURCE_SHA256"] == context["source_sha256"] and
            env["LATEXIDE_P18_VERIFICATION_RUN_ID"] == context["verification_run_id"],
            "P18 source/run context changed")
    if fixture_only:
        role = p18_partition_role(Path(context["cwd"]),images[0]) if len(images)==1 else None
        require(not cargo and role is not None and
                set(p18.image_roles(context["cwd"],images,binding))=={role},
                "Unknown P18 fixture-only image role")
        known={method for spec in p18.IMAGE_METHODS.values() for method in spec["methods"].values()}
        require(not set(ids).intersection(known), "Required TeX method cannot use fixture-only admission")
        require(not re.search(r"P18_PHASE[23]_TEX_(?:ARTIFACTS|IDENTITY)=",raw),
                "Unexpected P18 output from fixture-only child")
        require(type(execution.get("child_pid")) is int and execution["child_pid"]>0 and
                type(driver_pid) is int and execution.get("parent_pid")==driver_pid,
                "P18 fixture-only direct child/parent changed")
        return {}
    runs = p18.validate_fixture_runs(context["cwd"], env, raw, ids, images,
        cargo_parent=context.get("p18_cargo_pid") if cargo else None,
        child_pid=None if cargo else execution.get("child_pid"),
        driver_pid=driver_pid, binder=binding)
    outputs = {}
    for (image_role, phase), observed in runs.items():
        root = Path(env[f"LATEXIDE_P18_PHASE{phase}_ROOT"])
        run = p18.fixture_run(root, env["LATEXIDE_P18_TEX_RUN"], image_role, phase)
        require(str(run.resolve(strict=True)) == observed["run"], "P18 canonical run identity changed")
        private_path(run, root, directory=True)
        directories, files = [_directory_binding(run, owner=root)], []
        for path in sorted(run.rglob("*")):
            require(not path.is_symlink(), "P18 proof symlink")
            if path.is_dir():directories.append(_directory_binding(path, owner=run))
            else:files.append(binding(private_path(path, run)))
        for role in ("control", "protected"):
            directory = role if phase == 2 else role + "-generation"
            pdf = private_path(run / directory / "output/main.pdf", run)
            require(pdf.stat().st_size > 0, "Missing P18 compiler PDF bytes")
        if phase == 3:binding(private_path(run / "generation-publication.receipt", run))
        key = image_role + ":" + str(phase) if cargo else str(phase)
        outputs[key] = {"directories": directories, "files": files, "identity": observed["identity"],
                        "image": observed["image"], "method_id": observed["method_id"], "image_role": image_role}
    return outputs


def _p18_inherited(env, raw, images, context):
    selected = {key: env[key] for key in P18_ENV if key in env}
    if not selected:
        require(not re.search(r"P18_PHASE[23]_TEX_(?:ARTIFACTS|IDENTITY)=", raw), "Missing P18 Cargo namespace proof")
        return None
    require(set(selected) == set(P18_ENV) and all(type(v) is str for v in selected.values()),
            "Partial P18 invocation environment")
    p18 = _p18_module()
    require(same(selected, p18.cargo_environment(selected, context, context["command"])),
            "P18 caller source/nonce/provision context changed")
    ids = p18.validate_workspace_log(raw)
    roots = []
    for phase in (2, 3):
        root = Path(selected[f"LATEXIDE_P18_PHASE{phase}_ROOT"])
        roots.extend((_directory_binding(root, True), _directory_binding(root / "artifacts", True, owner=root)))
    first, second = (Path(selected[key]).resolve(strict=True) for key in P18_ENV[:2])
    require(not first.is_relative_to(second) and not second.is_relative_to(first), "P18 phase roots overlap")
    prefix = Path(selected["LATEXIDE_P18_TEX_PREFIX"]);private_path(prefix, prefix.parent, directory=True)
    receipt = binding(prefix.parent / "provision.json")
    require(p18.validate_toolchain(prefix) == receipt["sha256"] == selected["LATEXIDE_P18_PROVISION_SHA256"],
            "P18 toolkit/provision changed")
    return {"environment": selected, "directories": roots, "provision": receipt,
            "validator": binding(Path(p18.__file__)),
            "outputs": _p18_outputs(selected, raw, ids, images, context, cargo=True)}


def _p18_namespace(scratch, name, image, context, nonce, command, inherited, create=False, *, driver_pid=None):
    directory = Path(scratch) / ("p18-" + name)
    if create:driver_pid = os.getpid()
    require(type(driver_pid) is int and driver_pid > 0, "P18 normal driver identity")
    identity = {"phase": name, "verification_run_id": context["verification_run_id"],
                "source_sha256": context["source_sha256"], "binary": image["binary"],
                "driver_nonce": nonce, "driver_pid": driver_pid, "command": command,
                "inherited_sha256": hashlib.sha256(json.dumps(inherited, sort_keys=True,
                    separators=(",", ":")).encode()).hexdigest()}
    digest = hashlib.sha256(json.dumps(identity, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    env = {"LATEXIDE_P18_TEX_PREFIX": inherited["environment"]["LATEXIDE_P18_TEX_PREFIX"],
           "LATEXIDE_P18_TEX_RUN": "p01-" + digest,
           "LATEXIDE_P18_SOURCE_SHA256": context["source_sha256"],
           "LATEXIDE_P18_VERIFICATION_RUN_ID": context["verification_run_id"],
           "LATEXIDE_P18_FIXTURE_NONCE": digest,
           "LATEXIDE_P18_PROVISION_SHA256": inherited["environment"]["LATEXIDE_P18_PROVISION_SHA256"],
           **{f"LATEXIDE_P18_PHASE{phase}_ROOT": str(directory / ("phase" + str(phase))) for phase in (2, 3)}}
    expected = {"schema": 1, "identity": identity, "environment": env}
    marker = directory / "NAMESPACE.json"
    if create:
        directory.mkdir(mode=0o700)
        for phase in (2, 3):
            root = Path(env[f"LATEXIDE_P18_PHASE{phase}_ROOT"]);root.mkdir(mode=0o700)
            for child in ("artifacts", "fixtures"):(root / child).mkdir(mode=0o700)
        with marker.open("x", encoding="utf-8") as stream:json.dump(expected, stream, sort_keys=True, indent=2)
        marker.chmod(0o600)
    private_path(directory, scratch, directory=True)
    require(_mode(marker) == 0o600 and not marker.is_symlink() and same(read(marker), expected),
            "P18 invocation source/binary/nonce/argv/proof changed")
    directories = [_directory_binding(directory, True, owner=scratch)]
    for phase in (2, 3):
        root = Path(env[f"LATEXIDE_P18_PHASE{phase}_ROOT"])
        directories.extend(_directory_binding(path, True, owner=directory) for path in (root, root / "artifacts", root / "fixtures"))
    return {"environment": env, "metadata": binding(marker), "directories": directories, "driver_pid": driver_pid}


def normal_observation(images, discoveries, records, scratch, nonce, context, p18=None, *, ffi_child=None):
    require(type(records) is list and len(records) == len(images), "Missing normal image partition")
    identities, observations = [], []
    for index, (image, discovery, record) in enumerate(zip(images, discoveries, records)):
        if ffi_child is None and partitioned_image(Path(context["source_root"] if context.get("suite")=="p01-build-only-cohorts" else context["cwd"]),image):
            selected,observed=ffi_partition_observation(Path(context["cwd"]),image,discovery,record,index,scratch,nonce,context,p18)
            identities.extend(selected);observations.append(observed);continue
        name = ffi_child["phase"] if ffi_child is not None else "normal-" + str(index)
        phase_binding(record, name, image, context, scratch, nonce)
        require(same(record.get("owned_environment"), owned_environment(scratch, nonce)), "Normal nonce/environment changed")
        discovered = parse_discovery(text(discovery["all"]["log"]["path"]))
        selected_ids=ffi_child["methods"] if ffi_child is not None else discovered
        expected_command=ffi_partition_command(image,selected_ids) if ffi_child is not None else normal_command(image,discovered)
        # Keep the original child/capture failure. A secondary namespace reader
        # must not hide a timeout/nonzero exit or an earlier capture error.
        raw = command_record(record, expected_command, scratch)
        for error_field in ("p18_namespace_error", "f05_namespace_error", "p02_namespace_error"):
            require(error_field not in record,
                    f"P01 {name} {error_field}: {record.get(error_field)!r}")
        if ffi_child is not None:
            if ffi_child["family"]!=p18_partition_family(Path(context["cwd"]),image):
                require(not re.search(r"P18_PHASE[23]_TEX_(?:ARTIFACTS|IDENTITY)=",raw),"Unbound P18 output in FFI partition")
            if ffi_child["family"]!="main6":require(not re.search(r"P00_MAIN_(?:PARENT|SOURCE|FIXTURE|DONE|ORACLE) ",raw),"Main6 marker outside its partition")
            if ffi_child["family"]!="p02":require(not re.search(r"P02_(?:RUNTIME|WORKSPACE)_FIXTURE ",raw),"P02 marker outside its partition")
            if ffi_child["family"]!="f05":require("PR68_CASE\t" not in raw,"F05 marker outside its partition")
        namespace = None
        if p18 is not None and (ffi_child is None or p18_partition_role(Path(context["cwd"]),image) is not None):
            retained = record.get("p18_namespace", {})
            namespace = _p18_namespace(scratch, name, image, context, nonce,
                                       expected_command, p18, driver_pid=retained.get("driver_pid"))
            namespace["outputs"] = _p18_outputs(namespace["environment"], text(record["log"]["path"]),
                selected_ids, [image], context, record, driver_pid=namespace["driver_pid"],
                fixture_only=ffi_child is not None and ffi_child["family"]!=p18_partition_family(Path(context["cwd"]),image))
            require(same(record.get("p18_namespace"), namespace), "P18 normal namespace/proof changed")
            require(same(read(Path(scratch) / (name + ".json")), record), "P18 normal execution record changed")
        else:
            require("p18_namespace" not in record, "Unbound P18 normal namespace")
        f05 = None
        if context.get("suite") != "p01-build-only-cohorts" and f05_case_ids(Path(context["cwd"]), selected_ids):
            f05 = f05_observe(Path(context["cwd"]), record.get("f05_namespace"),
                text(record["log"]["path"]), Path(scratch) / (name + "-f05"), name,
                context, expected_command, image["binary"], nonce)
        else:
            require("f05_namespace" not in record, "Unbound F05 normal namespace")
        p02 = None
        p02_root = Path(context["source_root"] if context.get("suite") == "p01-build-only-cohorts" else context["cwd"])
        if _normal_p02_selected(p02_root,image,selected_ids,ffi_child is not None):
            require(type(record.get("child_pid")) is int and record["child_pid"] > 0, "P02 normal child identity")
            observation = _p02_module().image_observation(Path(context["cwd"]), image, discovery,
                text(record["log"]["path"]), record["p02_namespace"]["environment"], record["child_pid"])
            parent = _p02_module().normal_parent(scratch, nonce, context, discovery)
            phase_role = name
            if ffi_child is not None:
                phase_role = normal_image_phase(name)
                require(record.get("p02_phase_role") == phase_role, "P02 partition image role changed")
                parent = {**parent, "normal_partition": record["partition_binding"]}
            else:
                require("p02_phase_role" not in record, "Unbound P02 partition image role")
            p02 = _p02_module().observe(Path(context["cwd"]), record.get("p02_namespace"),
                Path(scratch) / (name + "-p02"), phase_role, context, expected_command,
                parent, [observation], image["binary"])
        else:
            require("p02_namespace" not in record and "p02_phase_role" not in record,
                    "Unbound P02 normal namespace/partition image role")
        wanted = sorted(ffi_child["methods"]) if ffi_child is not None else sorted(set(discovered) - set(EXCLUDED))
        observed = libtest_observation(raw, allow_empty=True)
        require(len(observed["partitions"]) == 1, "Normal image has multiple or reused partitions")
        partition = observed["partitions"][0]
        require(partition["status"] == "ok" and partition["failed"] == partition["ignored"] == 0
                and partition["filtered"] == (len(discovered)-len(wanted) if ffi_child is not None else len(set(discovered) & set(EXCLUDED))), "Normal image outcomes/filters differ")
        require(sorted(name for name, status in observed["events"]) == wanted
                and all(status == "ok" for name, status in observed["events"]), "Normal raw method identity differs from discovery")
        for method in wanted:
            identities.append({"binary_path": image["binary"]["path"], "binary_sha256": image["binary"]["sha256"],
                "method_id": method, "source_sha256": context["source_sha256"],
                "verification_run_id": context["verification_run_id"]})
        observations.append({"binary": image["binary"], "method_ids": wanted, "log": binding(record["log"]["path"])})
        if namespace is not None:
            observations[-1]["p18_namespace"] = namespace
        if f05 is not None:
            observations[-1]["f05_namespace"] = f05
        if p02 is not None:
            observations[-1]["p02_namespace"] = p02
    require(identities and len({(row["binary_path"], row["method_id"]) for row in identities}) == len(identities),
            "Zero or duplicate compound normal identity")
    return identities, observations


def command_record(record, expected, scratch, timeout=10):
    require(same(record.get("command"), expected), "P01 command/argc mismatch")
    require(record.get("status") == "passed" and type(record.get("exit_code")) is int
            and record["exit_code"] == 0 and record.get("timed_out") is False,
            "P01 discovery/parent process did not pass: "
            f"{record.get('name')} status={record.get('status')!r} "
            f"exit_code={record.get('exit_code')!r} timed_out={record.get('timed_out')!r} "
            f"duration_ms={record.get('duration_ms')!r} image={Path(expected[0]).name!r}")
    uint(record.get("duration_ms"),
         f"P01 wait bound/type: {record.get('name')} duration_ms={record.get('duration_ms')!r} bound_ms={timeout * 1000}",
         timeout * 1000)
    require(type(record.get("argc")) is int and record["argc"] == len(expected), "P01 argc binding")
    require(type(record.get("requested_timeout")) is int and record["requested_timeout"] == timeout,
            "P01 finite own wait required")
    p = private_path(record["log"]["path"], scratch)
    require(binding(p)["sha256"] == record["log"]["sha256"], "Stale P01 process log")
    return text(p)


def require_parent_command(actual, expected):
    require(same(actual, expected), "Wrong P01 parent/child relationship")


def owned_environment(scratch, nonce):
    return {"P01_RUN_NONCE": nonce, "P01_DURABLE_SCRATCH": str(scratch / "durable"),
            "P01_RUNTIME_SCRATCH": str(scratch / "runtime"), "TMPDIR": str(scratch / "tmp")}


def discovery_observation(images, image, records, scratch, nonce, context):
    require(isinstance(records, list) and len(records) == len(images), "Missing P01 discovery")
    exclusions = []
    owned_ids = None
    discovered = 0
    for index, (img, pair) in enumerate(zip(images, records)):
        require(set(pair) == {"all", "ignored"}, "Unknown discovery role")
        for record in pair.values():
            require(same(record.get("owned_environment"), owned_environment(scratch, nonce)),
                    "Discovery nonce/environment binding changed")
        phase_binding(pair["all"], "discovery-all-" + str(index), img, context, scratch, nonce)
        phase_binding(pair["ignored"], "discovery-ignored-" + str(index), img, context, scratch, nonce)
        binary = img["binary"]["path"]
        ids = parse_discovery(command_record(pair["all"], [binary, "--list", "--format", "terse"], scratch))
        ignored = parse_discovery(command_record(pair["ignored"], [binary, "--ignored", "--list", "--format", "terse"], scratch))
        require(set(ignored).issubset(ids), "Ignored discovery differs from all discovery")
        matches = [(name, skip) for name in ids for skip in EXCLUDED if skip in name]
        if img == image:
            require(ids and all(name in ids for name in EXCLUDED)
                    and set(ignored) == set(CHILDREN.values()), "Unknown/missing P01 helper or parent discovery")
            owned_ids = ids
        exclusions.extend((binary, name, skip) for name, skip in matches)
        discovered += len(ids)
    require(len(exclusions) == 4 and set(exclusions) == {(image["binary"]["path"], n, n) for n in EXCLUDED},
            "Skip collision/unknown P01 exclusion")
    if context.get("suite") != "p01-build-only-cohorts":
        f05_discovery(Path(context["cwd"]), records)
    return owned_ids, discovered


def child_entry_evidence(raw, child_id):
    # P01_CHILD_RESULT_GUARD: an exit73 helper never completes libtest successfully.
    raw = raw.replace("\r\n", "\n")
    if raw == "\nrunning 1 test\n":
        return False  # Source/parent-bound role, not a raw ID observation.
    incomplete = r"\n?running 1 test\ntest " + re.escape(child_id) + r" \.\.\.[ \t\r\n]*"
    require(re.fullmatch(incomplete, raw) is not None,
            "Child PASS or unknown/missing entry transcript is not parent coverage")
    return True


def parent_observation(kind, record, image, scratch, driver_nonce, discovered, context, timeout=10):
    parent_id, child_id = PARENTS[kind], CHILDREN[kind]
    expected = [image["binary"]["path"], parent_id, "--exact", "--nocapture", "--test-threads=1"]
    require_parent_command(record.get("command"), expected)
    phase_binding(record, "parent-" + kind, image, context, scratch, driver_nonce)
    require(same(record.get("owned_environment"), owned_environment(scratch, driver_nonce)),
            "Parent nonce/environment binding changed")
    raw = command_record(record, expected, scratch, timeout)
    # P01_PARENT_TERMINAL_GUARD: counters never complete a named parent.
    parsed = libtest_observation(raw)
    require(parsed["events"] == [(parent_id, "ok")] and len(parsed["partitions"]) == 1,
            "Exact parent did not have an actual terminal PASS")
    require(re.findall(r"^test (\S+) \.\.\.", raw, re.M) == [parent_id],
            "P01 parent selection is missing/duplicated/wrong")
    outcomes = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;", raw)
    require(len(outcomes) == 1 and outcomes[0][0:5] == ("ok", "1", "0", "0", "0"),
            "P01 exact parent result missing or failed")
    require(outcomes[0][5] == str(discovered - 1), "P01 parent result/discovery mismatch")
    if kind == "durable":
        marker = re.findall(r"P01_CHILD_CASES=32 PASS=32 FAIL=0 ERROR=0 SKIP=0 nonce=([0-9a-f]{64}) evidence=([^\r\n]+)", raw)
    else:
        marker = re.findall(r"P01_RUNTIME_CHILD_CASES=5 PASS=5 FAIL=0 ERROR=0 nonce=([0-9a-f]{64}) evidence=([^\r\n]+)", raw)
    require(len(marker) == 1, "Missing/duplicate P01 parent case summary")
    nonce, summary = marker[0]
    require(kind != "durable" or nonce == driver_nonce, "Durable child nonce differs from own driver")
    table = Path(summary) / "32-process-boundary-cases.txt" if kind == "durable" else Path(summary)
    private_path(table, scratch)
    table_raw = text(table)
    cases = []
    if kind == "durable":
        expected_keys = [(mode, phase) for mode, phases in (("append", APPEND), ("checkpoint", CHECKPOINT)) for phase in phases]
        pattern = (r"mode=(\w+) phase=(\w+) exit=(\d+) observed_sequence=(\d+) recovered_sequence=(\d+) "
                   r"strict_rejected=(true|false) duration_ms=(\d+) binary_sha256=([0-9a-f]{64}) nonce=([0-9a-f]{64}) fixture=(.+)")
        for line in table_raw.splitlines():
            m = re.fullmatch(pattern, line)
            require(m is not None, "Malformed durable child row")
            mode, phase, code, observed, recovered, rejected, elapsed, binary, case_nonce, place = m.groups()
            key = (mode, phase)
            require(key in expected_keys and int(code) == 73 and int(elapsed) < 10000,
                    "Unknown durable phase/exit/wait")
            require(binary == image["binary"]["sha256"] and case_nonce == nonce, "Durable binary/nonce mismatch")
            want = 8 if key == ("append", "after_return") else 7
            require(int(observed) == int(recovered) == want, "Durable ack/restore relationship")
            place = private_path(place, scratch, directory=True)
            require(_mode(place) == 0o700, "Nonprivate durable fixture")
            child = private_path(place / "child.log", scratch)
            child_text = text(child)
            raw_id_observed = child_entry_evidence(child_text, child_id)
            trace = private_path(place / "phases.log", scratch)
            stream = text(trace).splitlines()
            phases = APPEND if mode == "append" else CHECKPOINT
            want_trace = list(phases[:-1]) if phase == "after_return" else list(phases[:phases.index(phase) + 1])
            require(stream == want_trace, "Durable phase transcript differs")
            ack = private_path(place / "observed-r7.receipt", scratch)
            after = place / "observed-after-return.receipt"
            require(after.exists() == (phase == "after_return"), "Unexpected after-return ack")
            cases.append({"key": [mode, phase], "exit": 73, "duration_ms": int(elapsed),
                          "binary_sha256": binary, "nonce": nonce, "fixture": str(place),
                          "observed_sequence": int(observed), "recovered_sequence": int(recovered),
                          "strict_rejected": rejected == "true",
                          "raw_child_ID_observed": raw_id_observed,
                          "child_role_evidence": "libtest-prefix" if raw_id_observed else "source-bound parent argv and fixture",
                          "files": [binding(child), binding(trace), binding(ack)] + ([binding(after)] if after.exists() else [])})
        require([tuple(x["key"]) for x in cases] == expected_keys, "Missing/duplicate/reordered durable cases")
    else:
        pattern = r"case=(\w+) exit=(\d+) duration_ms=(\d+) binary_sha256=([0-9a-f]{64}) nonce=([0-9a-f]{64}) project=(.+)"
        for line in table_raw.splitlines():
            m = re.fullmatch(pattern, line)
            require(m is not None, "Malformed runtime child row")
            case, code, elapsed, binary, case_nonce, project = m.groups()
            require(case in RUNTIME and int(code) == 73 and int(elapsed) < 10000, "Unknown runtime case/exit/wait")
            require(binary == image["binary"]["sha256"] and case_nonce == nonce, "Runtime binary/nonce mismatch")
            project = private_path(project, scratch, directory=True)
            require(project.name == "project" and _mode(project.parent) == 0o700,
                    "Runtime private project owner missing")
            storage = private_path(project.parent / "recovery", scratch, directory=True)
            child = private_path(project.parent / "child.log", scratch)
            child_text = text(child)
            raw_id_observed = child_entry_evidence(child_text, child_id)
            phase, occurrence = RUNTIME[case]
            cases.append({"key": case, "exit": 73, "duration_ms": int(elapsed),
                          "binary_sha256": binary, "nonce": nonce, "project": str(project),
                          "storage": str(storage), "source_defined_phase": phase,
                          "source_defined_occurrence": occurrence, "files": [binding(child)]})
            cases[-1].update(raw_child_ID_observed=raw_id_observed,
                             child_role_evidence="libtest-prefix" if raw_id_observed else "source-bound parent argv and fixture")
        require([x["key"] for x in cases] == list(RUNTIME), "Missing/duplicate/reordered runtime cases")
    return {"parent_id": parent_id, "child_id": child_id, "parent_methods": 1,
            "helper_entries": 1, "child_passes": 0, "subcases": len(cases), "nonce": nonce,
            "nonce_origin": "driver" if kind == "durable" else "Rust-parent-generated",
            "source_defined_child_argv": ["--ignored", "--exact", child_id, "--nocapture"],
            "direct_child_argv_attestation": False,
            "phase_evidence": "retained hook transcript" if kind == "durable" else "source-defined ExitPoint + parent assertions",
            "table": binding(table), "parent_log": binding(record["log"]["path"]), "cases": cases}


def _normal_final(proof):
    """Rebind sealed observations after other source/artifact/parent reads."""
    for index, row in enumerate(proof["normal_observations"]):
        require(same(row["binary"], binding(row["binary"]["path"])), "Late normal image changed")
        if row.get("variant") in (FFI_NORMAL_VARIANT,SECURITY_NORMAL_VARIANT,CORE_NORMAL_VARIANT):
            _,observed=ffi_partition_observation(Path(proof["context"]["cwd"]),proof["images"][index],proof["discovery"][index],proof["normal"][index],index,
                Path(proof["scratch"]),proof["driver_nonce"],proof["context"],proof["p18"])
            require(same(row,observed),"Late FFI partition observation changed");continue
        require(same(row["log"], binding(row["log"]["path"])), "Late normal raw observation changed")
        if row.get("f05_namespace") is not None:
            phase = "normal-" + str(index)
            image = proof["images"][index]
            discovered = parse_discovery(text(proof["discovery"][index]["all"]["log"]["path"]))
            f05_observe(Path(proof["context"]["cwd"]), row["f05_namespace"],
                text(row["log"]["path"]), Path(proof["scratch"]) / (phase + "-f05"),
                phase, proof["context"], normal_command(image, discovered), image["binary"], proof["driver_nonce"])
        if row.get("p02_namespace") is not None:
            image = proof["images"][index]; pair = proof["discovery"][index]
            phase = "normal-" + str(index); context = proof["context"]
            discovered = parse_discovery(text(pair["all"]["log"]["path"]))
            record = proof["normal"][index]
            observation = _p02_module().image_observation(Path(context["cwd"]), image, pair,
                text(row["log"]["path"]), row["p02_namespace"]["environment"], record["child_pid"])
            _p02_module().observe(Path(context["cwd"]), row["p02_namespace"], Path(proof["scratch"]) / (phase + "-p02"),
                phase, context, normal_command(image, discovered),
                _p02_module().normal_parent(proof["scratch"], proof["driver_nonce"], context, pair), [observation], image["binary"])
        namespace = row.get("p18_namespace")
        if namespace:
            require(same(namespace["outputs"], _p18_outputs(namespace["environment"],
                text(row["log"]["path"]), row["method_ids"], [proof["images"][index]],
                proof["context"], proof["normal"][index], driver_pid=namespace["driver_pid"])),
                "Late P18 output inventory changed")
            require(same(namespace["metadata"], binding(namespace["metadata"]["path"])), "Late P18 namespace proof changed")
            for directory in namespace["directories"]:
                require(same(directory, _directory_binding(directory["path"], True,
                    owner=Path(namespace["metadata"]["path"]).parent)), "Late P18 namespace directory changed")
            for output in namespace["outputs"].values():
                for directory in output["directories"]:
                    require(same(directory, _directory_binding(directory["path"],
                        owner=output["directories"][0]["path"])), "Late P18 output directory changed")
                for file in output["files"]:
                    require(same(file, binding(file["path"])), "Late P18 output proof changed")


def rebuild(root, context, proof, target):
    require(isinstance(proof, dict) and set(proof) == {
        "schema", "suite", "context", "scratch", "driver_nonce", "source_before",
        "source_after", "adapter", "images", "discovery", "normal", "normal_observations", "parents", "observations", "scratch_binding", "p18"},
        "Unknown/missing P01 proof field")
    require(type(proof.get("schema")) is int and proof["schema"] == 4
            and proof.get("suite") == "p01-parent-cohorts", "Unknown P01 cohort proof")
    require(same(proof.get("context"), context), "Stale/mismatched P01 parent driver")
    scratch = Path(proof["scratch"])
    require(scratch == Path(context["log"]["path"]).parent / ("p01-cohort-" + context["verification_run_id"]),
            "P01 scratch binding")
    require(scratch.is_dir() and not scratch.is_symlink() and _mode(scratch) == 0o700,
            "P01 private scratch required")
    nonce = proof["driver_nonce"]
    require(isinstance(nonce, str) and re.fullmatch("[0-9a-f]{64}", nonce) is not None, "P01 fresh nonce")
    require((scratch / "COHORT").read_bytes() == nonce.encode()
            and not (scratch / "COHORT").is_symlink()
            and _mode(scratch / "COHORT") == 0o600, "P01 nonce marker")
    require(same(proof["scratch_binding"], scratch_binding(scratch)), "P01 fixture/nonce object replaced")
    f05_validate_cargo(root, context)
    sources = catalog(root)
    require(sources is not None and same(proof["source_before"], sources)
            and same(proof["source_after"], sources), "P01 source changed")
    require(same(proof["adapter"], binding(Path(__file__))), "P01 adapter changed")
    require(same(binding(context["tool"]["path"]), context["tool"]), "P01 tool changed")
    images, image, raw = build_images(root, context, target)
    p18 = proof["p18"]
    require(same(context.get("p18_environment"), p18["environment"] if p18 is not None else {}),
            "P18 Cargo process environment observation changed")
    require(same(p18, _p18_inherited(context["p18_environment"], raw, images, context)),
            "P18 inherited Cargo namespace/toolkit/proof changed")
    require(same(proof["images"], images), "P01 emitted image identity changed")
    owned_ids, discovered_total = discovery_observation(images, image, proof["discovery"], scratch, nonce, context)
    normal_ids, normal_outputs = normal_observation(images, proof["discovery"], proof["normal"], scratch, nonce, context, p18)
    require(same(proof["normal_observations"], normal_outputs), "Normal raw observation changed; reobservation required")
    normal_records=[]
    for index,(current_image,pair,normal) in enumerate(zip(images,proof["discovery"],proof["normal"])):
        if partitioned_image(root,current_image):
            normal_records.extend(row for _,row in ffi_partition_records(root,current_image,pair,normal,index,scratch,nonce,context))
        else:normal_records.append(normal)
    commands = [r for pair in proof["discovery"] for r in pair.values()] + normal_records + list(proof["parents"].values())
    require(all(r.get("cwd") == str(Path(root).resolve()) for r in commands), "P01 process cwd changed")
    skipped = []
    cmd = context["command"]
    for i, arg in enumerate(cmd):
        if arg == "--skip":
            require(i + 1 < len(cmd), "P01 skip argc")
            skipped.append(cmd[i + 1])
    require(skipped == list(EXCLUDED) and "--include-ignored" in cmd and "--test-threads=1" in cmd
            and "--message-format=json" in cmd, "Rust driver did not explicitly isolate P01 parents/helpers")
    normal = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;", raw)
    require(normal and all(r[0] == "ok" and r[2:5] == ("0", "0", "0") for r in normal)
            and sum(int(r[5]) for r in normal) == 4 and sum(int(r[1]) for r in normal) > 0,
            "Wrong normal Rust/filtered outcomes")
    require(sum(int(r[1]) for r in normal) == discovered_total - 4, "Missing or extra normal Rust outcomes")
    cargo = libtest_observation(raw)
    require(all(status == "ok" for name, status in cargo["events"]), "Cargo named normal outcome did not pass")
    require(Counter(name for name, status in cargo["events"]) == Counter(row["method_id"] for row in normal_ids)
            and len(cargo["events"]) == discovered_total - 4, "Cargo raw normal identities differ from fresh image observations")
    require(not any(re.search(r"^test " + re.escape(n) + r" \.\.\.", raw, re.M) for n in EXCLUDED),
            "Private P01 entry or parent unexpectedly ran in normal selection")
    observations = []
    for kind in ("durable", "runtime"):
        observations.append(parent_observation(kind, proof["parents"][kind], image, scratch, nonce, len(owned_ids), context,
                                               PARENT_ONLY_DEADLINES[kind]))
    require(set(proof["parents"]) == {"durable", "runtime"}, "Unknown P01 parent")
    require(same(proof["observations"], observations), "P01 parent/case result changed")
    require(same(proof["source_after"], catalog(root)), "Late cohort source changed")
    require(same(proof["adapter"], binding(Path(__file__))), "Late cohort adapter changed")
    require(same(context["tool"], binding(context["tool"]["path"])), "Late cohort tool changed")
    require(same(p18, _p18_inherited(context["p18_environment"], raw, images, context)),
            "Late P18 Cargo namespace/toolkit/proof changed")
    f05_validate_cargo(root, context)
    _normal_final(proof)
    return {"parent_methods": 2, "helper_entries": 2, "child_passes": 0,
            "parent_subcases": 37, "normal_filtered_observations": 4,
            "normal_methods": len(normal_ids), "normal_identities": normal_ids,
            "normal_identity_sha256": hashlib.sha256(json.dumps(normal_ids, sort_keys=True, separators=(",", ":")).encode()).hexdigest(),
            "normal_observations": normal_outputs,
            "proof_sha256": None, "scope": "bound parent controls; not direct child PASS or production/recovery acceptance"}


def qualify(root, record, expected_argv, run_id, source_sha256, target, proof_path, env, execute, tool):
    """Run only fixed parent/discovery commands, never receipt-provided commands."""
    root, proof_path = Path(root), Path(proof_path)
    context = prepare_record(record, expected_argv, run_id, source_sha256, tool)
    context["cwd"] = str(root.resolve())
    f05_validate_cargo(root, context)
    sources = catalog(root)
    require(sources is not None, "No P01 provider to qualify")
    images, image, raw = build_images(root, context, target)
    require(same(context.get("p18_environment"), {key: env[key] for key in P18_ENV if key in env}),
            "Missing/mismatched P18 Cargo process environment observation")
    p18 = _p18_inherited(env, raw, images, context)
    scratch = Path(context["log"]["path"]).parent / ("p01-cohort-" + run_id)
    scratch.mkdir(mode=0o700)  # exclusive; a stale directory is never reused
    nonce = secrets.token_hex(32)
    with (scratch / "COHORT").open("x", encoding="ascii") as f:
        f.write(nonce)
    (scratch / "COHORT").chmod(0o600)
    clean = dict(env)
    for name in (*OWN_ENV, *F05_ENV, *_p02_module().ENV):
        clean.pop(name, None)
    for name in ("durable", "runtime", "tmp"):
        (scratch / name).mkdir(mode=0o700)
        if name != "tmp":
            (scratch / name / "tmp").mkdir(mode=0o700)
    clean.update(P01_RUN_NONCE=nonce, P01_DURABLE_SCRATCH=str(scratch / "durable"),
                 P01_RUNTIME_SCRATCH=str(scratch / "runtime"), TMPDIR=str(scratch / "tmp"))
    def invoke(name, argv, bound_image, timeout=10, *, normal_ids=None, partition_binding=None):
        invocation_env = dict(clean)
        namespace = None
        if name.startswith("normal-"):
            pair=discovery[normal_phase_index(name)]
            ids=normal_ids if normal_ids is not None else parse_discovery(text(pair["all"]["log"]["path"]))
        if p18 is not None and name.startswith("normal-") and (partition_binding is None or p18_partition_role(root,bound_image) is not None):
            namespace = _p18_namespace(scratch, name, bound_image, context, nonce, argv, p18, create=True)
            invocation_env.update(namespace["environment"])
        f05_namespace = None
        if name.startswith("normal-"):
            if f05_case_ids(root, ids):
                f05_namespace = f05_create(root, scratch / (name + "-f05"), name,
                    context, argv, bound_image["binary"], nonce)
                invocation_env.update(f05_namespace["environment"])
        p02_namespace = None
        if name.startswith("normal-") and _normal_p02_selected(root,bound_image,ids,partition_binding is not None):
            parent = _p02_module().normal_parent(scratch, nonce, context, pair)
            phase_role = name
            if partition_binding is not None:
                phase_role = normal_image_phase(name)
                parent = {**parent, "normal_partition": partition_binding}
            p02_namespace = _p02_module().create(root, scratch / (name + "-p02"), phase_role,
                context, argv, parent, bound_image["binary"])
            invocation_env.update(p02_namespace["environment"])
        result = execute(name, argv, root, scratch / (name + ".log"), timeout, env=invocation_env)
        result["requested_timeout"] = timeout
        result["argc"] = len(argv)
        result["cwd"] = str(root.resolve())
        result["owned_environment"] = owned_environment(scratch, nonce)
        result["context_binding"] = {"phase": name, "verification_run_id": run_id,
            "source_sha256": source_sha256, "binary": bound_image["binary"], "driver_nonce": nonce}
        if namespace is not None:
            try:
                namespace["outputs"] = _p18_outputs(namespace["environment"], text(result["log"]["path"]),
                    ids,
                    [bound_image], context, result, driver_pid=namespace["driver_pid"],
                    fixture_only=partition_binding is not None and partition_binding["family"]!=p18_partition_family(root,bound_image))
            except (OSError, ValueError) as error:
                result["p18_namespace_error"] = str(error)
            result["p18_namespace"] = namespace
        if f05_namespace is not None:
            try:
                f05_namespace = f05_observe(root, f05_namespace, text(result["log"]["path"]),
                    scratch / (name + "-f05"), name, context, argv, bound_image["binary"], nonce, capture=True)
            except (OSError, ValueError) as error:
                result["f05_namespace_error"] = str(error)
            result["f05_namespace"] = f05_namespace
        if p02_namespace is not None:
            try:
                observation = _p02_module().image_observation(root, bound_image, pair,
                    text(result["log"]["path"]), p02_namespace["environment"], result.get("child_pid"))
                p02_namespace = _p02_module().observe(root, p02_namespace, scratch / (name + "-p02"),
                    phase_role, context, argv, parent, [observation], bound_image["binary"], capture=True)
            except (OSError, ValueError) as error:
                result["p02_namespace_error"] = str(error)
            result["p02_namespace"] = p02_namespace
            if partition_binding is not None:result["p02_phase_role"] = phase_role
        if partition_binding is not None:result["partition_binding"]=partition_binding
        with (scratch / (name + ".json")).open("x", encoding="utf-8") as f:
            json.dump(result, f, sort_keys=True, indent=2)
        if partition_binding is not None:(scratch/(name+".json")).chmod(0o600)
        return result
    discovery = []
    for i, img in enumerate(images):
        binary = img["binary"]["path"]
        discovery.append({"all": invoke("discovery-all-" + str(i), [binary, "--list", "--format", "terse"], img),
                          "ignored": invoke("discovery-ignored-" + str(i), [binary, "--ignored", "--list", "--format", "terse"], img)})
    owned_ids, _ = discovery_observation(images, image, discovery, scratch, nonce, context)
    normals = [run_ffi_partitions(root,img,discovery[i],i,scratch,nonce,context,invoke,p18) if partitioned_image(root,img) else
               invoke("normal-" + str(i), normal_command(img, parse_discovery(text(discovery[i]["all"]["log"]["path"]))), img)
               for i, img in enumerate(images)]
    _, normal_outputs = normal_observation(images, discovery, normals, scratch, nonce, context, p18)
    parents = {}
    for kind in ("durable", "runtime"):
        parents[kind] = invoke("parent-" + kind, [image["binary"]["path"], PARENTS[kind], "--exact", "--nocapture", "--test-threads=1"],
                               image, PARENT_ONLY_DEADLINES[kind])
    observations = [parent_observation(k, parents[k], image, scratch, nonce, len(owned_ids), context, PARENT_ONLY_DEADLINES[k])
                    for k in ("durable", "runtime")]
    proof = {"schema": 4, "suite": "p01-parent-cohorts", "context": context, "p18": p18,
             "scratch": str(scratch), "driver_nonce": nonce, "source_before": sources,
             "source_after": catalog(root), "adapter": binding(Path(__file__)),
             "images": images, "discovery": discovery, "normal": normals, "normal_observations": normal_outputs,
             "parents": parents, "observations": observations,
             "scratch_binding": scratch_binding(scratch)}
    rebuild(root, context, proof, target)
    proof_path.parent.mkdir(parents=True, exist_ok=True)
    with proof_path.open("x", encoding="utf-8", newline="\n") as f:
        json.dump(proof, f, sort_keys=True, separators=(",", ":"))
        f.write("\n")
    return context


def validate(root, proof_path, record, expected_argv, run_id, source_sha256, target, tool):
    proof_before = binding(proof_path)
    context = prepare_record(record, expected_argv, run_id, source_sha256, tool)
    context["cwd"] = str(Path(root).resolve())
    result = rebuild(root, context, read(proof_path), target)
    require(same(proof_before, binding(proof_path)), "Cohort proof changed during revalidation")
    result["proof_sha256"] = proof_before["sha256"]
    return result


def combine_summary(normal, qualification):
    require(type(normal.get("tests")) is int and normal["tests"] > 0
            and type(normal.get("passed")) is int and normal["passed"] == normal["tests"]
            and all(type(normal.get(k)) is int and normal[k] == 0 for k in ("skipped", "failures", "errors")),
            "Normal Rust summary is not qualified")
    require(same({k: qualification[k] for k in ("parent_methods", "helper_entries", "child_passes", "parent_subcases")},
                 {"parent_methods": 2, "helper_entries": 2, "child_passes": 0, "parent_subcases": 37}),
            "P01 coverage units mismatch")
    count = uint(qualification.get("normal_methods"), "Missing normal identity coverage")
    ids = qualification.get("normal_identities")
    require(type(ids) is list and len(ids) == count and count == normal["tests"]
            and len({json.dumps(row, sort_keys=True) for row in ids}) == count,
            "Normal summary differs from observed compound identities")
    for row in ids:
        require(type(row) is dict and set(row) == {"binary_path", "binary_sha256", "method_id", "source_sha256", "verification_run_id"}
                and all(type(value) is str for value in row.values()), "Invalid normal identity shape/type")
        require(Path(row["binary_path"]).is_absolute() and ".." not in Path(row["binary_path"]).parts
                and re.fullmatch(r"[A-Za-z_][A-Za-z_0-9:]*", row["method_id"]) is not None
                and re.fullmatch("[0-9a-f]{64}", row["binary_sha256"]) is not None
                and re.fullmatch("[0-9a-f]{64}", row["source_sha256"]) is not None
                and re.fullmatch("[0-9a-f]{32}", row["verification_run_id"]) is not None,
                "Invalid normal identity binding")
    require(qualification.get("normal_identity_sha256") == hashlib.sha256(
        json.dumps(ids, sort_keys=True, separators=(",", ":")).encode()).hexdigest(), "Normal identity digest changed")
    return {**normal, "tests": normal["tests"] + 2, "passed": normal["passed"] + 2,
            "p01_parent_cohorts": qualification}


PARENT_ONLY_DEADLINES = {"durable": 330, "runtime": 60}  # <=10s/case plus bounded startup


def depfile_inputs(raw):
    """Rust dep-info prerequisites; preserve escaped spaces/backslashes in paths."""
    require("\x00" not in raw, "NUL in compiler depfile")
    result = set()
    for line in re.sub(r"\\\r?\n", "", raw).splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        require(":" in line, "Malformed compiler depfile")
        rhs = line.split(":", 1)[1]
        words, current, escaped = [], [], False
        for ch in rhs:
            if escaped:
                current.append(ch); escaped = False
            elif ch == "\\":
                escaped = True
            elif ch.isspace():
                if current:
                    words.append("".join(current)); current = []
            else:
                current.append(ch)
        require(not escaped, "Truncated compiler depfile escape")
        if current:
            words.append("".join(current))
        result.update(words)
    require(result, "Empty compiler depfile input set")
    return sorted(result)


def _record_file(row):
    actual = binding(row["path"])
    require(same({k: v for k, v in actual.items() if k != "kind"}, row),
            "Stale compiled file/tool/object")
    return actual


def _compiler_snapshot(root, build, spec):
    root, target, home = Path(root), Path(spec["target"]), Path(spec["cargo_home"])
    require(isinstance(spec["source"], dict) and spec["source"]
            and isinstance(spec["registry"], dict) and spec["registry"], "Missing compiler source/cache map")
    sources = {}
    for name, want in spec["source"].items():
        require(not Path(name).is_absolute() and ".." not in Path(name).parts, "Compiler source escape")
        value = binding(private_path(root / name, root))
        facts = {k: value[k] for k in ("sha256", "bytes", "mode")}
        require(same(facts, want), "Compiled project source changed")
        sources[name] = facts
    tools = {}
    for name in ("cargo", "rustc", "rustdoc"):
        row = build["tools"][name]
        require(Path(row["path"]) == Path(spec["tool_root"]) / name, "Wrong compiler tool path")
        value = _record_file(row)
        require(same({k: value[k] for k in ("sha256", "bytes", "mode")}, spec["tools"][name]),
                "Wrong compiler tool bytes")
        tools[name] = value
    require(isinstance(build["compiler_libraries"], dict) and build["compiler_libraries"],
            "Missing compiler library bindings")
    libraries = {}
    for name, row in build["compiler_libraries"].items():
        require(Path(name).is_relative_to(Path(spec["tool_root"]).parent / "lib"), "Wrong compiler library root")
        libraries[name] = _record_file(row)
    require(isinstance(build["depfiles"], dict) and build["depfiles"], "Missing compiler depfiles")
    deps, inputs = {}, {}
    for name, row in build["depfiles"].items():
        path = private_path(name, target)
        require(path.suffix == ".d", "Wrong compiler depfile kind")
        deps[name] = _record_file(row)
        for token in depfile_inputs(text(path)):
            path = Path(token)
            path = (path if path.is_absolute() else root / path).resolve(strict=True)
            if path.is_relative_to(root):
                name = path.relative_to(root).as_posix(); want = spec["source"].get(name)
                kind = "project"
            elif path.is_relative_to(home / "registry"):
                name = path.relative_to(home / "registry").as_posix(); want = spec["registry"].get(name)
                kind = "private-registry"
            else:
                require(path.is_relative_to(target), "Unbound external compiler input")
                want = None; kind = "generated"
            value = binding(path)
            if kind != "generated":
                require(want is not None and same({k: value[k] for k in ("sha256", "bytes", "mode")}, want),
                        "Compiler dependency differs from pinned copy")
            inputs[str(path)] = {"origin": kind, "file": value}
    require(all(str((root / name).resolve()) in inputs for name in SOURCE_PINS),
            "Parent/child source is absent from actual compiled input set")
    require(isinstance(build["emitted_artifacts"], list) and build["emitted_artifacts"],
            "Missing actual compiler artifacts")
    artifacts = []
    for row in build["emitted_artifacts"]:
        private_path(row["path"], target); artifacts.append(_record_file(row))
    return {"source": sources, "tools": tools, "libraries": libraries,
            "depfiles": deps, "compiled_inputs": inputs, "artifacts": artifacts}


def _parent_only_context(root, build, expected_argv, run_id, spec):
    require(isinstance(run_id, str) and re.fullmatch(r"[0-9a-f]{32}", run_id), "Parent-only run nonce")
    require(same(build.get("command"), expected_argv), "Parent-only build argv changed")
    required = ["test", "-p", "latexide-core", "--test", "recovery_contract", "--no-run",
                "--locked", "--offline", "--jobs", "1", "--message-format=json", "--verbose", "--verbose",
                "--target-dir", spec["target"]]
    require(expected_argv == [str(Path(spec["tool_root"]) / "cargo"), *required], "Wrong scoped build selection")
    require(build.get("name") == "p01-parent-only-build" and build.get("status") == "passed"
            and type(build.get("exit_code")) is int and build["exit_code"] == 0
            and build.get("timed_out") is False and build.get("target_was_absent") is True,
            "Parent-only build did not freshly pass")
    require(sys.platform == "darwin", "P01 actual parent fixture is macOS-only")
    require(build.get("cwd") == str(Path(root).resolve()) and build.get("target") == spec["target"],
            "Wrong parent-only source/target")
    require(same(build["source_before"], spec["source"]) and same(build["source_after"], spec["source"]),
            "Wrong parent-only source cohort")
    uint(build.get("duration_ms"), "Invalid parent-only build duration", 180000)
    require(build["log"].get("kind") == "command_log", "Wrong parent-only build log")
    log = _record_file({k: v for k, v in build["log"].items() if k != "kind"})
    return {"suite": "p01-build-only-cohorts", "build_name": build["name"], "command": expected_argv,
            "log": log, "run_id": run_id, "verification_run_id": run_id,
            "source_sha256": hashlib.sha256(json.dumps(spec["source"], sort_keys=True, separators=(",", ":")).encode()).hexdigest(),
            "source_root": str(Path(root).resolve()),
            "spec_sha256": hashlib.sha256(json.dumps(spec, sort_keys=True, separators=(",", ":")).encode()).hexdigest()}


def _fixture_inventory(scratch):
    files, dirs = {}, {}
    for path in sorted(scratch.rglob("*")):
        require(not path.is_symlink(), "Symlink in actual parent fixture")
        name = path.relative_to(scratch).as_posix()
        if path.is_dir():
            s = path.lstat()
            dirs[name] = {"device": s.st_dev, "inode": s.st_ino, "uid": s.st_uid, "mode": _mode(path)}
        else:
            files[name] = binding(path)
    require(files, "Empty actual parent fixture")
    return {"files": files, "directories": dirs}



def _normal_negative_link_role(scratch, relative, pid, raw_target):
    """Compare inert native path components; never resolve or follow a link."""
    uint(pid, "Actual normal fixture PID type", 2**31 - 1)
    require(pid > 0 and isinstance(raw_target, str) and "\0" not in raw_target,
            "Invalid normal negative-link identity")
    target = raw_target
    if isinstance(scratch, PureWindowsPath) and target.startswith("\\\\?\\"):
        target = target[4:]
        if target.upper().startswith("UNC\\"):
            target = "\\\\" + target[4:]
        else:
            require(re.match(r"[A-Za-z]:[\\/]", target), "Unsupported Windows link target prefix")
    target = type(scratch)(target)
    require(target.is_absolute() and ".." not in target.parts, "Nonabsolute/traversing normal link target")
    path = scratch / relative
    role, wanted = None, None
    if re.fullmatch(r"durable/tmp/path-fixture-" + str(pid) + r"-\d+/alias", relative):
        role, wanted = "durable-alias", path.parent
    elif re.fullmatch(r"durable/tmp/ancestor-initial-directory-" + str(pid) + r"-\d+/parent", relative):
        role, wanted = "durable-ancestor", path.parent / "outside"
    elif re.fullmatch(r"durable/tmp/(checkpoint|journal)-" + str(pid) + r"-\d+/store/(checkpoint|journal)-1.rec", relative):
        kind = relative.split('/')[2].split('-')[0]
        require(path.name == kind + "-1.rec", "Mismatched normal corrupt-store role")
        parent = scratch / "durable/tmp"
        require(target.is_relative_to(parent), "Normal corrupt-store target escaped its fixture owner")
        parts = target.relative_to(parent).parts
        require(len(parts) == 2 and re.fullmatch(r"path-fixture-" + str(pid) + r"-\d+", parts[0])
                and parts[1] == "own-sentinel", "Wrong normal corrupt-store link target")
        role, wanted = "durable-" + kind, target
    elif re.fullmatch(r"runtime/tmp/runtime-" + str(pid) + r"-\d+/project/main.tex", relative):
        role, wanted = "runtime-project", path.parent.parent / "own-outside-sentinel"
    require(role is not None and target == wanted, "Unknown/parent or misbound normal fixture symlink")
    return role


def _actual_fixture_inventory(scratch, normals):
    """Custody of five source-defined normal negative-fixture links, no following.

    Parent fixtures and unknown links remain invalid. These inert link nodes
    are raw test data, never executable paths or successful helper evidence.
    SOURCE_PINS/catalog and the normal phase are checked by the caller first.
    """
    scratch = Path(scratch)
    require(type(normals) is list and len(normals) == 1 and normals[0].get("name") == "normal-0",
            "Actual normal fixture owner missing")
    record = normals[0]
    pid = uint(record.get("own_pid"), "Actual normal fixture PID type", 2**31 - 1)
    require(pid > 0 and same(record, read(private_path(scratch / "normal-0.json", scratch))),
            "Actual normal fixture PID/record changed")
    files, dirs, links, roles = {}, {}, {}, Counter()
    for base, directories, names in os.walk(scratch, followlinks=False):
        for name in sorted(directories + names):
            path = Path(base) / name
            relative = path.relative_to(scratch).as_posix()
            s = path.lstat()
            if stat.S_ISLNK(s.st_mode):
                if name in directories:
                    directories.remove(name)
                target = os.readlink(path)
                role = _normal_negative_link_role(scratch, relative, pid, target)
                raw = os.fsencode(target)
                links[relative] = {"path": str(path), "kind": "symlink", "target": target,
                    "sha256": hashlib.sha256(raw).hexdigest(), "bytes": len(raw),
                    "device": s.st_dev, "inode": s.st_ino, "uid": s.st_uid,
                    "mode": stat.S_IMODE(s.st_mode), "role": role, "normal_own_pid": pid}
                roles[role] += 1
            elif stat.S_ISDIR(s.st_mode):
                dirs[relative] = {"device": s.st_dev, "inode": s.st_ino, "uid": s.st_uid, "mode": _mode(path)}
            else:
                files[relative] = binding(path)
    require(roles == Counter({"durable-alias": 1, "durable-ancestor": 1, "durable-checkpoint": 1,
                              "durable-journal": 1, "runtime-project": 1}),
            "Missing/duplicate source-defined normal negative-fixture link")
    require(files, "Empty actual fixture inventory")
    return {"files": files, "directories": dirs, "normal_negative_symlinks": links}


def _parent_only_final(proof, scratch):
    for role in ("compiler", "fixture"):
        require(same(proof[role], binding(proof[role]["path"])), "Late actual " + role + " receipt changed")
    inventory = (_actual_fixture_inventory(scratch, proof["normal"])
                 if proof.get("suite") == "p01-build-only-cohorts" else _fixture_inventory(scratch))
    require(same(read(proof["fixture"]["path"]), inventory),
            "Late nested actual parent fixture change")


def _execution_binding(spec, run_id, expected_argv):
    path = Path(spec["execution_receipt"]); execution = read(path)
    require(execution.get("run_id") == run_id and execution.get("source_copied_equal") is True
            and same(execution.get("expected_build_argv"), expected_argv)
            and same(execution.get("parent_IDs"), PARENTS) and same(execution.get("helper_IDs"), CHILDREN)
            and same(execution.get("parent_deadlines"), PARENT_ONLY_DEADLINES)
            and same(execution.get("normal_policy"), {"required": True, "timeout": 10, "excluded": list(EXCLUDED)}),
            "Wrong retained execution provenance")
    source = {}
    for name, want in execution["adapter_source"].items():
        require(not Path(name).is_absolute() and ".." not in Path(name).parts, "Execution source escape")
        value = binding(Path(execution["adapter_root"]) / name)
        require(same({k: value[k] for k in ("sha256", "bytes", "mode")}, want),
                "Retained execution adapter source changed")
        source[name] = value
    require(source, "Missing retained execution adapter source")
    driver = binding(execution["argv"][2])
    require(same({k: driver[k] for k in ("sha256", "bytes", "mode")}, execution["script"]),
            "Retained execution driver changed")
    return {"receipt": binding(path), "adapter_source": source, "driver": driver}


def _actual_bundle_path(proof_path, role, run_id):
    """Each validator seal owns new receipts while retained raw data stays fixed."""
    proof_path = Path(proof_path)
    require(role in ("compiler", "fixture") and re.fullmatch(r"[0-9a-f]{32}", run_id)
            and re.fullmatch(r"[A-Za-z0-9_-]{1,96}", proof_path.stem), "Invalid actual bundle identity")
    return proof_path.parent / (role + "-" + run_id + "-" + proof_path.stem + ".json")


def parent_only_validate(root, build, expected_argv, run_id, spec, proof_path):
    """Read/hash/parse a build-only image's fresh normal and parent cohorts.

    This distinct private schema has no Cargo normal-summary claim. Old parent-
    only proofs are historical inputs and are never upgraded by validation.
    """
    proof_path = Path(proof_path); proof_before = binding(proof_path); proof = read(proof_path)
    require(isinstance(proof, dict) and set(proof) == {
        "schema", "suite", "context", "adapter", "sources", "scratch", "nonce", "scratch_binding",
        "compiler", "fixture", "images", "discovery", "normal", "normal_observations",
        "parents", "observations", "execution"}, "Unknown build-only cohort proof fields")
    require(type(proof["schema"]) is int and proof["schema"] == 2
            and proof["suite"] == "p01-build-only-cohorts", "Wrong build-only cohort proof scope")
    context = _parent_only_context(root, build, expected_argv, run_id, spec)
    require(same(proof["context"], context) and same(proof["adapter"], binding(Path(__file__))),
            "Build-only context/adapter changed")
    require(same(proof["execution"], _execution_binding(spec, run_id, expected_argv)),
            "Retained execution provenance changed")
    sources = catalog(root); require(sources is not None and same(proof["sources"], sources), "P01 source contract changed")
    scratch = proof_path.parent / ("p01-parent-only-" + run_id)
    require(proof["scratch"] == str(scratch) and _mode(scratch) == 0o700, "Wrong actual scratch root")
    nonce = proof["nonce"]
    require(isinstance(nonce, str) and re.fullmatch(r"[0-9a-f]{64}", nonce), "Wrong actual nonce")
    require((scratch / "COHORT").read_bytes() == nonce.encode()
            and _mode(scratch / "COHORT") == 0o600
            and same(proof["scratch_binding"], scratch_binding(scratch)), "Actual root/nonce object changed")
    for role in ("compiler", "fixture"):
        expected = _actual_bundle_path(proof_path, role, run_id)
        require(proof[role]["path"] == str(expected.resolve()) and same(proof[role], binding(expected)),
                "Stale actual " + role + " receipt")
    compiler = read(proof["compiler"]["path"])
    require(same(compiler, _compiler_snapshot(root, build, spec)), "Actual compiled input changed")
    images, image, _ = build_images(root, context, spec["target"])
    require(len(images) == 1 and same(proof["images"], images), "Actual image changed")
    ids, total = discovery_observation(images, image, proof["discovery"], scratch, nonce, context)
    normal_ids, normal_outputs = normal_observation(images, proof["discovery"], proof["normal"], scratch, nonce, context)
    require(same(proof["normal_observations"], normal_outputs), "Normal raw observation changed; reobservation required")
    records = [r for pair in proof["discovery"] for r in pair.values()] + proof["normal"] + list(proof["parents"].values())
    require(all(r.get("cwd") == str(Path(root).resolve()) for r in records), "Wrong actual process cwd")
    require(set(proof["parents"]) == {"durable", "runtime"}, "Missing actual parent")
    observations = [parent_observation(k, proof["parents"][k], image, scratch, nonce, len(ids), context, PARENT_ONLY_DEADLINES[k])
                    for k in ("durable", "runtime")]
    require(same(proof["observations"], observations), "Actual parent observation changed")
    require(same(read(proof["fixture"]["path"]), _actual_fixture_inventory(scratch, proof["normal"])), "Actual nested fixture changed")
    require(same(compiler, _compiler_snapshot(root, build, spec)), "Late compiled input change")
    require(same(proof["execution"], _execution_binding(spec, run_id, expected_argv)),
            "Late retained execution provenance change")
    require(same(proof["adapter"], binding(Path(__file__))), "Late actual validator source change")
    _normal_final(proof)
    # P01_PARENT_ONLY_FINAL_GUARD: after the final compiler/source/normal read.
    _parent_only_final(proof, scratch)
    require(same(proof_before, binding(proof_path)), "Actual proof changed during revalidation")
    return {"suite": "p01-build-only-cohorts", "parent_methods": 2, "helper_entries": 2,
            "parent_subcases": 37, "child_passes": 0, "ordinary_Rust_methods": len(normal_ids),
            "normal_methods": len(normal_ids), "normal_identities": normal_ids,
            "normal_identity_sha256": hashlib.sha256(json.dumps(normal_ids, sort_keys=True, separators=(",", ":")).encode()).hexdigest(),
            "normal_observations": normal_outputs, "normal_filtered_observations": total - len(normal_ids),
            "discovered_test_IDs": total, "exact_selection_filtered_observations": 2 * (len(ids) - 1),
            "proof_sha256": proof_before["sha256"], "Cargo_normal_summary_observed": False,
            "scope": "actual targeted normal and parent cohorts; not full-workspace, platform or product acceptance"}

def _write_parent_bundle(path, value):
    raw = (json.dumps(value, sort_keys=True, indent=2) + "\n").encode()
    require(len(raw) <= 1024 * 1024, "Actual evidence bundle quota")
    with path.open("xb") as f:
        f.write(raw)


def parent_only_qualify(root, build, expected_argv, run_id, spec, proof_path, env, execute):
    """Execute fixed discovery, normal selection and two parents from one fresh image."""
    root, proof_path = Path(root), Path(proof_path)
    context = _parent_only_context(root, build, expected_argv, run_id, spec)
    _execution_binding(spec, run_id, expected_argv)
    compiler = _compiler_snapshot(root, build, spec)
    images, image, _ = build_images(root, context, spec["target"])
    require(len(images) == 1, "Scoped parent-only build emitted extra test images")
    scratch = proof_path.parent / ("p01-parent-only-" + run_id)
    scratch.mkdir(mode=0o700)
    nonce = secrets.token_hex(32)
    with (scratch / "COHORT").open("x") as f:
        f.write(nonce)
    (scratch / "COHORT").chmod(0o600)
    for name in ("durable", "runtime", "tmp"):
        (scratch / name).mkdir(mode=0o700)
        if name != "tmp":
            (scratch / name / "tmp").mkdir(mode=0o700)
    clean = dict(env)
    for name in OWN_ENV:
        clean.pop(name, None)
    clean.update(owned_environment(scratch, nonce))
    def invoke(name, argv, timeout=10):
        value = execute(name, argv, root, scratch / (name + ".log"), timeout, env=clean)
        value.update(argc=len(argv), cwd=str(root.resolve()), requested_timeout=timeout,
                     owned_environment=owned_environment(scratch, nonce),
                     context_binding={"phase": name, "verification_run_id": run_id,
                         "source_sha256": context["source_sha256"], "binary": image["binary"], "driver_nonce": nonce})
        with (scratch / (name + ".json")).open("x") as f:
            json.dump(value, f, sort_keys=True, indent=2)
        return value
    discovery = [{"all": invoke("discovery-all-0", [image["binary"]["path"], "--list", "--format", "terse"]),
                  "ignored": invoke("discovery-ignored-0", [image["binary"]["path"], "--ignored", "--list", "--format", "terse"])}]
    ids, _ = discovery_observation(images, image, discovery, scratch, nonce, context)
    normals = [invoke("normal-0", normal_command(image, ids))]
    _, normal_outputs = normal_observation(images, discovery, normals, scratch, nonce, context)
    parents = {k: invoke("parent-" + k, [image["binary"]["path"], PARENTS[k], "--exact", "--nocapture", "--test-threads=1"],
                         PARENT_ONLY_DEADLINES[k]) for k in ("durable", "runtime")}
    observations = [parent_observation(k, parents[k], image, scratch, nonce, len(ids), context, PARENT_ONLY_DEADLINES[k])
                    for k in ("durable", "runtime")]
    compiler_path = _actual_bundle_path(proof_path, "compiler", run_id)
    fixture_path = _actual_bundle_path(proof_path, "fixture", run_id)
    _write_parent_bundle(compiler_path, compiler)
    _write_parent_bundle(fixture_path, _actual_fixture_inventory(scratch, normals))
    proof = {"schema": 2, "suite": "p01-build-only-cohorts", "context": context, "adapter": binding(Path(__file__)),
             "sources": catalog(root), "scratch": str(scratch), "nonce": nonce,
             "scratch_binding": scratch_binding(scratch), "compiler": binding(compiler_path),
             "fixture": binding(fixture_path), "images": images, "discovery": discovery,
             "normal": normals, "normal_observations": normal_outputs,
             "parents": parents, "observations": observations,
             "execution": _execution_binding(spec, run_id, expected_argv)}
    _write_parent_bundle(proof_path, proof)
    return parent_only_validate(root, build, expected_argv, run_id, spec, proof_path)


def parent_only_seal(root, build, expected_argv, run_id, spec, proof_path):
    """Seal retained own raw records without running/replaying a process.

    The execution adapter and this validator may be different versions; both
    are retained and bound. Header-only child output is never a raw-ID claim.
    """
    root, proof_path = Path(root), Path(proof_path)
    context = _parent_only_context(root, build, expected_argv, run_id, spec)
    execution = _execution_binding(spec, run_id, expected_argv)
    compiler = _compiler_snapshot(root, build, spec)
    images, image, _ = build_images(root, context, spec["target"])
    require(len(images) == 1, "Scoped parent-only build emitted extra test images")
    scratch = proof_path.parent / ("p01-parent-only-" + run_id)
    require(not scratch.is_symlink() and _mode(scratch) == 0o700, "Missing retained own scratch")
    nonce = (scratch / "COHORT").read_text()
    require(re.fullmatch(r"[0-9a-f]{64}", nonce), "Missing retained nonce")
    discovery = [{"all": read(scratch / "discovery-all-0.json"),
                  "ignored": read(scratch / "discovery-ignored-0.json")}]
    ids, _ = discovery_observation(images, image, discovery, scratch, nonce, context)
    normals = [read(scratch / "normal-0.json")]
    _, normal_outputs = normal_observation(images, discovery, normals, scratch, nonce, context)
    parents = {k: read(scratch / ("parent-" + k + ".json")) for k in ("durable", "runtime")}
    observations = [parent_observation(k, parents[k], image, scratch, nonce, len(ids), context, PARENT_ONLY_DEADLINES[k])
                    for k in ("durable", "runtime")]
    compiler_path = _actual_bundle_path(proof_path, "compiler", run_id)
    fixture_path = _actual_bundle_path(proof_path, "fixture", run_id)
    _write_parent_bundle(compiler_path, compiler)
    _write_parent_bundle(fixture_path, _actual_fixture_inventory(scratch, normals))
    proof = {"schema": 2, "suite": "p01-build-only-cohorts", "context": context, "adapter": binding(Path(__file__)),
             "sources": catalog(root), "scratch": str(scratch), "nonce": nonce,
             "scratch_binding": scratch_binding(scratch), "compiler": binding(compiler_path),
             "fixture": binding(fixture_path), "images": images, "discovery": discovery,
             "normal": normals, "normal_observations": normal_outputs,
             "parents": parents, "observations": observations, "execution": execution}
    _write_parent_bundle(proof_path, proof)
    return parent_only_validate(root, build, expected_argv, run_id, spec, proof_path)


def main():
    p = argparse.ArgumentParser(description="Read-only P01 cohort source inspection; no provider execution")
    p.add_argument("--inspect", type=Path, required=True)
    a = p.parse_args()
    try:
        found = catalog(a.inspect)
        print(json.dumps({"schema": 1, "applicable": found is not None,
                          "source_files": found or {}, "execution_performed": False,
                          "scope": "source inspection only, not cohort acceptance"}, sort_keys=True))
        return 0
    except (OSError, ValueError, KeyError, TypeError) as e:
        print(json.dumps({"status": "failed", "reason": str(e)}))
        return 1


F05_PATHS = ('crates/latexide-core/src/workspace.rs', 'crates/latexide-core/src/services/recovery/runtime_binding.rs', 'crates/latexide-core/src/services/recovery/ffi_runtime_tests.rs', 'crates/latexide-core/src/services/recovery/runtime_delta.rs', 'crates/latexide-core/src/services/recovery/review_followup_tests.rs', 'crates/latexide-ffi/src/runtime.rs', 'crates/latexide-core/src/workspace_document_close.rs', 'crates/latexide-core/tests/document_close_recovery.rs', 'crates/latexide-core/src/services/recovery/pr68_runtime_tests.rs')
F05_SOURCE_PINS = {'crates/latexide-core/src/workspace.rs': {'sha256': 'fa6508e6c751e6024a2af8d7526061138c9c30ef0ac1e04c490dce0564241218', 'bytes': 37729, 'mode': 420}, 'crates/latexide-core/src/services/recovery/runtime_binding.rs': {'sha256': 'd6a6a5c3b8d571d1661d2b629f2e1769277926c0b8b3e1dc4b665b936fbb6876', 'bytes': 38004, 'mode': 420}, 'crates/latexide-core/src/services/recovery/ffi_runtime_tests.rs': {'sha256': '9a199bb837ecb7dc158268f119f2c896c5192e9d1c75d72e34d68afbc5528a63', 'bytes': 4267, 'mode': 420}, 'crates/latexide-core/src/services/recovery/runtime_delta.rs': {'sha256': 'eedfe6e0335d3623a70ebf2fe05a2a1a0adbc0e6874852c75cd60fe38d1c88f4', 'bytes': 24470, 'mode': 420}, 'crates/latexide-core/src/services/recovery/review_followup_tests.rs': {'sha256': 'da03dfc7fc3ee756822fba929cef3da68f6f90c7e8138b9f48e3e6f5e0423f9b', 'bytes': 22944, 'mode': 420}, 'crates/latexide-ffi/src/runtime.rs': {'sha256': 'dc7dff5da25bcf0ef4bffa204e94a945a55e21031540387d0fedef6ef050c3ff', 'bytes': 20462, 'mode': 420}, 'crates/latexide-core/src/services/recovery/pr68_runtime_tests.rs': {'sha256': 'bdce3dfa5fa70cdc87fea1f7a3feab4fe1490c7f04daa11f9e2193774f1c4b9c', 'bytes': 40761, 'mode': 420}, 'crates/latexide-core/src/workspace_document_close.rs': {'sha256': '00596788c4d3d2c8e7031344cdda62bff9a803ea631f9f8364224a94d02ae445', 'bytes': 3712, 'mode': 420}, 'crates/latexide-core/tests/document_close_recovery.rs': {'sha256': '0292c9c0a373051f0fae17e3da332036ae1d99fa96c1e6f87cbaf325e823a02a', 'bytes': 33407, 'mode': 420}}


F05_ENV = ("P00_PR68_TASK_ROOT", "P00_PR68_ROOT", "P00_PR68_NONCE")
F05_PREFIX = "runtime::recovery_tests::pr68_review::"
F05_CASE_IDS = tuple("r%02d" % n for n in range(1, 27))

def f05_sources(root):
    root = Path(root)
    if not F05_SOURCE_PINS:
        require(not any((root / p).exists() for p in F05_PATHS), "Unregistered F05 source")
        return None
    require(set(F05_SOURCE_PINS) == set(F05_PATHS), "Partial F05 pin contract")
    rows = {}
    for name, expected in F05_SOURCE_PINS.items():
        row = binding(root / name)
        require(same({k: row[k] for k in ("sha256", "bytes", "mode")}, expected), "Unreviewed F05 source")
        rows[name] = row
    return rows

def f05_methods(root):
    if f05_sources(root) is None:
        return {}
    source = text(Path(root) / F05_PATHS[-1])
    names = re.findall(r"\bfn (r\d\d_[A-Za-z0-9_]+)\(", source)
    require(len(names) == len(set(names)) == 26, "Missing/duplicate F05 source methods")
    result = {F05_PREFIX + name: name[:3] for name in names}
    require(set(result.values()) == set(F05_CASE_IDS), "Unknown/zero F05 source cases")
    return result

def f05_case_ids(root, methods):
    wanted = f05_methods(root)
    actual = [m for m in methods if m.startswith(F05_PREFIX)]
    if not actual:
        return []
    require(wanted and set(actual) == set(wanted) and len(actual) == len(wanted), "Partial/unknown F05 image")
    return sorted(wanted.values())

def f05_discovery(root, records):
    wanted = f05_methods(root)
    actual, ignored = [], []
    for pair in records:
        actual.extend(n for n in parse_discovery(text(pair["all"]["log"]["path"])) if n.startswith(F05_PREFIX))
        ignored.extend(n for n in parse_discovery(text(pair["ignored"]["log"]["path"])) if n.startswith(F05_PREFIX))
    require(Counter(actual) == Counter(wanted.keys()) and not ignored, "Missing/zero/duplicate/ignored F05 discovery")

def _f05_spec(root, phase, context, command, binary, nonce):
    require(type(nonce) is str and re.fullmatch("[0-9a-f]{64}", nonce) is not None, "F05 nonce")
    require(type(phase) is str and (phase == "cargo" or re.fullmatch(r"normal-\d+(?:-p[0-9]{3})?", phase)), "F05 phase")
    require(type(command) is list and command and all(type(v) is str for v in command), "F05 fixed command")
    require(re.fullmatch("[0-9a-f]{32}", context["verification_run_id"]) is not None, "F05 run identity")
    require(re.fullmatch("[0-9a-f]{64}", context["source_sha256"]) is not None, "F05 source identity")
    if binary is not None:
        require(same(binary, binding(binary["path"])), "F05 image changed")
    require(same(context["tool"], binding(context["tool"]["path"])), "F05 build tool changed")
    return {"phase": phase, "verification_run_id": context["verification_run_id"],
        "source_sha256": context["source_sha256"], "command": command, "binary": binary,
        "tool": context["tool"], "nonce": nonce, "sources": f05_sources(root)}

CORE5_FIXTURE_ENV = ("BUG274_COMPAT_ROOT", "BUG274_COMPAT_NONCE")
CORE5_RESULT_IDS = tuple("R%d" % n for n in range(1, 7))


def core5_fixture_environment(directory, phase, nonce):
    """The Cargo integration target gets a fresh private namespace only once."""
    if phase != "cargo":
        return {}
    require(type(nonce) is str and re.fullmatch("[0-9a-f]{64}", nonce), "Core5 nonce")
    path = Path(directory) / "core5"
    _directory_binding(path, True, owner=Path(directory))
    require(not path.is_symlink() and path.resolve(strict=True) == path,
            "Core5 canonical private fixture")
    return {"BUG274_COMPAT_ROOT": str(path), "BUG274_COMPAT_NONCE": nonce}


def core5_fixture_observation(directory, phase, nonce, raw):
    if phase != "cargo":
        return None
    env = core5_fixture_environment(directory, phase, nonce)
    results = re.findall(r"BUG274_COMPAT_RESULT\tcase=([^\t\r\n]+)\tstatus=([^\t\r\n]+)", raw)
    require(Counter(results) == Counter((case, "PASS") for case in CORE5_RESULT_IDS), "Missing/duplicate/unknown Core5 outcome")
    require(not re.search(r"BUG274_COMPAT_(?:RESULT|CLEANUP)[^\r\n]*status=(?:FAIL|REFUSED)", raw),
            "Core5 result or cleanup refusal")
    starts = re.findall(r"BUG274_COMPAT_START\ttask=BUG274-DIRECT-EDIT-GUARD-20261204-73b2d8a4\tcase=([^\t\r\n]+)\tnonce=([0-9a-f]{64})\tpid=([0-9]+)(?=[\r\n])", raw)
    require(len(starts) == len({case for case, _, _ in starts}), "Core5 repeated fixture identity")
    require({case.split("-")[0] for case, _, _ in starts} == {"r%d" % n for n in range(1, 7)}
            and all(n == nonce and int(pid) > 0 for _, n, pid in starts),
            "Core5 process/nonce marker")
    require(len({pid for _, _, pid in starts}) == 1, "Core5 integration image process changed")
    cleanup = re.findall(r"BUG274_COMPAT_CLEANUP\ttask=BUG274-DIRECT-EDIT-GUARD-20261204-73b2d8a4\tpath=([^\r\n]+)\tstatus=PASS(?=[\r\n])", raw)
    wanted = [str(Path(env["BUG274_COMPAT_ROOT"]) / (case + "-" + nonce)) for case, _, _ in starts]
    require(Counter(cleanup) == Counter(wanted), "Core5 missing/foreign/duplicate cleanup")
    require(not any(Path(env["BUG274_COMPAT_ROOT"]).iterdir()), "Core5 own cleanup incomplete")
    return {"environment": env, "fixture": _directory_binding(Path(env["BUG274_COMPAT_ROOT"]), True, owner=Path(directory)),
            "result_ids": list(CORE5_RESULT_IDS), "raw_sha256": hashlib.sha256(raw.encode("utf-8")).hexdigest(),
            "image_pid_marker": int(starts[0][2]), "role": "Cargo integration target; not a separate Runtime or C ABI cohort"}


def f05_create(root, directory, phase, context, command, binary=None, nonce=None):
    if f05_sources(root) is None:
        return None
    directory = Path(directory).resolve()
    nonce = secrets.token_hex(32) if nonce is None else nonce
    spec = _f05_spec(root, phase, context, command, binary, nonce)
    directory.mkdir(mode=0o700)  # exclusive; never reuse an earlier phase
    (directory / "tmp").mkdir(mode=0o700)
    if phase == "cargo":
        (directory / "core5").mkdir(mode=0o700)
    marker = directory / "NAMESPACE.json"
    with marker.open("x", encoding="utf-8", newline="\n") as f:
        json.dump(spec, f, sort_keys=True); f.write("\n")
    marker.chmod(0o600)
    return {"environment": {"P00_PR68_TASK_ROOT": str(directory),
        "P00_PR68_ROOT": str(directory / "tmp"), "P00_PR68_NONCE": nonce,
        **core5_fixture_environment(directory, phase, nonce)},
        "metadata": binding(marker), "spec": spec}

def _f05_native_target(target):
    if os.name == "nt":
        prefix = chr(92) * 2 + "?" + chr(92)
        unc = prefix + "UNC" + chr(92)
        if target.startswith(unc):
            target = chr(92) * 2 + target[len(unc):]
        elif target.startswith(prefix):
            target = target[len(prefix):]
    path = Path(target)
    require(path.is_absolute() and ".." not in path.parts, "F05 negative target is not absolute/bounded")
    return path

def _f05_inventory(directory):
    directory = Path(directory)
    phase = read(directory / "NAMESPACE.json")["phase"]
    require({p.name for p in directory.iterdir()} == {"NAMESPACE.json", "tmp"} | ({"core5"} if phase == "cargo" else set()), "Unknown F05 namespace entry")
    require({p.name for p in (directory / "tmp").iterdir()} == set(F05_CASE_IDS), "Missing/unknown F05 fixture case")
    files, directories, links, roles = {}, {}, {}, Counter()
    for base, ds, ns in os.walk(directory, followlinks=False):
        for name in sorted(ds + ns):
            path = Path(base) / name; relative = path.relative_to(directory).as_posix(); s = path.lstat()
            if stat.S_ISLNK(s.st_mode):
                if name in ds: ds.remove(name)
                raw_target = os.readlink(path); target = _f05_native_target(raw_target)
                if relative == "tmp/r06/project/main.tex":
                    require(target == directory / "tmp/r06/outside-project.tex", "F05 symlink source/target changed")
                    role = "r06-project"
                elif re.fullmatch(r"tmp/r18/project/\.latexide/recovery/cohort-[0-9a-f]{32}/runtime-state\.bin", relative):
                    require(target == directory / "tmp/r18/own-outside-state.bin", "F05 state target changed")
                    role = "r18-state"
                else:
                    raise ValueError("Unknown F05 fixture symlink")
                raw = os.fsencode(raw_target)
                links[relative] = {"target": raw_target, "sha256": hashlib.sha256(raw).hexdigest(),
                    "bytes": len(raw), "device": s.st_dev, "inode": s.st_ino, "uid": s.st_uid,
                    "mode": stat.S_IMODE(s.st_mode), "role": role}
                roles[role] += 1
            elif stat.S_ISDIR(s.st_mode):
                directories[relative] = {"device": s.st_dev, "inode": s.st_ino, "uid": s.st_uid, "mode": _mode(path)}
            else:
                require(stat.S_ISREG(s.st_mode) and s.st_nlink == 1, "F05 nonregular/hardlink fixture")
                files[relative] = binding(path)
    require(roles == Counter({"r06-project": 1, "r18-state": 1}), "Missing/duplicate F05 negative-link fixture")
    return {"files": files, "directories": directories, "negative_symlinks": links}

def f05_observe(root, namespace, raw, directory, phase, context, command, binary=None, nonce=None, *, capture=False):
    fields = {"environment", "metadata", "spec"} | (set() if capture else {"inventory"})
    require(type(namespace) is dict and set(namespace) == fields, "Missing/unknown F05 namespace proof")
    directory = Path(directory).resolve()
    env = namespace["environment"]
    require(type(env) is dict and set(env) == set(F05_ENV) | (set(CORE5_FIXTURE_ENV) if phase == "cargo" else set()), "Missing/unknown F05 environment")
    if nonce is None: nonce = env["P00_PR68_NONCE"]
    require(same(env, {"P00_PR68_TASK_ROOT": str(directory), "P00_PR68_ROOT": str(directory / "tmp"),
                      "P00_PR68_NONCE": nonce, **core5_fixture_environment(directory, phase, nonce)}), "F05 owner/nonce environment changed")
    spec = _f05_spec(root, phase, context, command, binary, nonce)
    require(spec["sources"] is not None, "Unbound F05 namespace")
    _directory_binding(directory, True, owner=directory.parent)
    _directory_binding(directory / "tmp", True, owner=directory)
    marker = private_path(directory / "NAMESPACE.json", directory)
    require(_mode(marker) == 0o600 and same(namespace["metadata"], binding(marker))
            and same(namespace["spec"], spec) and same(read(marker), spec), "F05 phase/source/tool/binary/marker changed")
    markers = re.findall(r"PR68_CASE\t([0-9a-f]{64})\t(r\d\d)(?=[\r\n])", raw)
    require(Counter(markers) == Counter((nonce, case) for case in F05_CASE_IDS), "Missing/zero/foreign/duplicate F05 case nonce")
    core5_fixture_observation(directory, phase, nonce, raw)
    inventory = _f05_inventory(directory)
    inventory_path = directory.with_name(directory.name + ".inventory.json")
    if capture:
        raw_inventory = (json.dumps(inventory, sort_keys=True, separators=(",", ":")) + "\n").encode("utf-8")
        require(len(raw_inventory) <= 1024 * 1024, "F05 inventory manifest quota")
        with inventory_path.open("xb") as stream:
            stream.write(raw_inventory)
        inventory_path.chmod(0o600)
    inventory_path = private_path(inventory_path, directory.parent)
    require(_mode(inventory_path) == 0o600 and inventory_path.lstat().st_nlink == 1,
            "F05 private regular inventory manifest required")
    reference = binding(inventory_path)
    if not capture:
        require(same(namespace["inventory"], reference), "Late F05 inventory manifest changed")
    require(same(read(inventory_path), inventory), "Late F05 fixture inventory changed")
    require(same(reference, binding(inventory_path)) and inventory_path.lstat().st_nlink == 1,
            "Late F05 inventory manifest changed during readback")
    return {**namespace, "inventory": reference}

def f05_validate_cargo(root, context):
    if f05_sources(root) is None:
        require("f05_namespace" not in context, "Unbound F05 Cargo namespace")
        return
    require("f05_namespace" in context, "Missing F05 Cargo namespace")
    f05_observe(root, context["f05_namespace"], text(context["log"]["path"], 16 * 1024 * 1024),
        Path(context["log"]["path"]).parent / ("f05-cargo-" + context["verification_run_id"]),
        "cargo", context, context["command"])

if __name__ == "__main__":
    raise SystemExit(main())
