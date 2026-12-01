"""Strict maintained normal-C-ABI lifecycle admission; no Rust build dispatch.

The normal archive is admitted from an externally pinned frozen Session build
or the existing hosted P00 normal witness. Fresh C link/cases use the maintained
runner unchanged. Internal read/accept timing and full MCP-03 remain unobserved.
"""
from __future__ import annotations
import argparse
import hashlib
import importlib.util
import json
import os
import platform as host_platform
from pathlib import Path
import re
import secrets
import shutil
import stat
import subprocess
import sys
import time

CASES = ("N01", "N02", "N03")
GUARDS = ("missinglibrary", "wronghash", "cfgtruewrongrole", "stalemain_source", "wrongparent_nonce", "zero_selection")
CATALOG = "integration/registry/p03-session-lifecycle.v1.json"
RUNNER = "tests/contracts/test_session_lifecycle.py"
CONSUMER = "tests/ffi_session_lifecycle.c"

def require(value, message):
    if not value:
        raise ValueError(message)

def canonical(data):
    return json.dumps(data, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()

def pin(path):
    path = Path(path); before = path.lstat()
    require(stat.S_ISREG(before.st_mode), "P03 non-regular file")
    fd = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
    with os.fdopen(fd, "rb") as stream:
        opened = os.fstat(stream.fileno())
        require((opened.st_dev, opened.st_ino) == (before.st_dev, before.st_ino), "P03 input replaced")
        digest = hashlib.file_digest(stream, "sha256").hexdigest(); after = os.fstat(stream.fileno())
    require((opened.st_dev, opened.st_ino, opened.st_uid, opened.st_size, opened.st_mode, opened.st_mtime_ns) ==
            (after.st_dev, after.st_ino, after.st_uid, after.st_size, after.st_mode, after.st_mtime_ns), "P03 input changed")
    return {"kind": "file", "mode": stat.S_IMODE(after.st_mode), "size": after.st_size, "sha256": digest}

def record(path):
    return {"path": str(Path(path)), "pin": pin(path)}

def checked(row):
    require(type(row) is dict and set(row) >= {"path", "pin"}, "P03 missing binding")
    path = Path(row["path"])
    require(path.is_absolute() and pin(path) == row["pin"], "P03 stale file")
    return path

def read(path):
    path = Path(path)
    require(path.stat().st_size <= 16 * 1024 * 1024, "P03 metadata quota")
    return json.loads(path.read_bytes())

def write(path, value):
    path = Path(path); path.parent.mkdir(parents=True, mode=0o700, exist_ok=True)
    with path.open("x", encoding="utf-8", newline="\n") as stream:
        json.dump(value, stream, sort_keys=True, indent=2); stream.write("\n")

def module(root, relative, label):
    spec = importlib.util.spec_from_file_location(label, Path(root) / relative)
    value = importlib.util.module_from_spec(spec); spec.loader.exec_module(value)
    return value

def catalog(root):
    path = Path(root) / CATALOG
    if not path.exists():
        return None
    data = read(path)
    require(data.get("schema") == 1 and data.get("cases") == list(CASES) and data.get("guards") == list(GUARDS), "P03 changed selection")
    require(data.get("normal_cfg_test") is False and data.get("C_seconds") == 60 and data.get("case_seconds") == 10, "P03 role or bound")
    require(set(data["source_pins"]) == {RUNNER, CONSUMER}, "P03 exact maintained source roster")
    for name, expected in data["source_pins"].items():
        require(pin(Path(root) / name) == expected, "P03 maintained source changed")
    return data

def selected_source(root):
    verifier = module(root, "integration/registry/verify.py", "p03_source_verifier")
    return verifier.source_identity(root, lambda: verifier.discover_sources(root))

def product_map(root):
    root = Path(root)
    names = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]
    names += [p.relative_to(root).as_posix() for p in (root / "crates").rglob("*")
              if p.is_file() and p.suffix in {".rs", ".toml"} and not {"target", ".local"}.intersection(p.relative_to(root).parts)]
    return {name: pin(root / name) for name in sorted(set(names))}

def validate_normal_shape(data):
    require(data.get("cfg_test") is False and data.get("cargo_exit") == 0 and
            data.get("core_normal", {}).get("cfg_test") is False, "P03 normal cfg(false) build required")
    require(type(data.get("compiler_witnesses")) is list and len(data["compiler_witnesses"]) == 2, "P03 normal compiler roster")
    for role in ["ffi_archive", "core_normal"]:
        path = checked(data[role])
        with path.open("rb") as stream:
            require(stream.read(8) == b"!<arch>\n", "P03 normal archive kind")

def frozen_normal(root, path, expected_sha, origin):
    require(pin(path)["sha256"] == expected_sha, "P03 caller normal receipt hash")
    data = read(path); validate_normal_shape(data); origin = Path(origin).resolve(strict=True)
    source = checked(data["compiled_source_closure"]); closure = read(source)
    require(closure.get("unit_image") is None and closure.get("input_paths"), "P03 missing normal compiled closure")
    freeze = closure["source_freeze"]
    freeze_record = freeze if "path" in freeze else {"path":str(Path(path).with_name("source-freeze.json")), "pin":freeze}
    bound_source = checked(freeze_record); frozen = read(bound_source)
    require(pin(bound_source)["sha256"] == data["source_inventory_sha256"], "P03 original normal source authority")
    # Preserve the entire frozen Rust/manifests, including cfg(test) carrier bytes.
    current_product = product_map(root)
    expected_product = {n: e for n, e in frozen.items() if n in {"Cargo.toml","Cargo.lock","rust-toolchain.toml"} or
                        n.startswith("crates/") and Path(n).suffix in {".rs",".toml"} and not {"target",".local"}.intersection(Path(n).parts)}
    require(expected_product == current_product, "P03 new normal product dependency/source")
    for name, row in closure["input_paths"].items():
        current = Path(name); require(pin(current) == row["pin"], "P03 consumed original input changed")
        if current.is_relative_to(origin):
            relative = current.relative_to(origin)
            require(pin(Path(root) / relative) == row["pin"], "P03 compiled product differs from candidate")
    for item in closure["dep_info"]:
        checked(item)
    compiler_roles = []
    for item in data["compiler_witnesses"]:
        witness = read(checked(item)); argv = witness["actual_argv"]
        require(witness["exit"] == 0 and witness["child_wait_reaped"] is True and "--test" not in argv,
                "P03 non-normal compiler witness")
        require("--crate-name" in argv, "P03 actual normal compiler crate")
        compiler_roles.append(argv[argv.index("--crate-name")+1])
    require(sorted(compiler_roles)==["latexide_core","latexide_ffi"], "P03 normal Core and FFI compiler roles")
    return data, {"variant": "frozen-session-normal", "receipt": record(path), "origin": str(origin),
                  "compiled_closure": record(source), "product": expected_product,
                  "original_source_inventory": record(bound_source), "new_Rust_builds": 0}

def normal_caller_head():
    local=os.environ.get("P00_MAIN_LOCAL_HEAD")
    require(not local or os.environ.get("GITHUB_ACTIONS")!="true", "P03 local/hosted origin conflict")
    return local if local else os.environ.get("GITHUB_SHA")


def hosted_normal(root, path, context):
    source = selected_source(root)
    p00 = module(root, "integration/registry/p00_main_fixture.py", "p03_p00_normal_witness")
    p00.witness(root, path, source["sha256"]); data = read(path)
    require(context and data.get("caller_Git_HEAD") == context, "P03 hosted actual HEAD")
    def translate(row):
        current = pin(row["path"])
        require(current["sha256"] == row["sha256"] and current["size"] == row["bytes"] and current["mode"] == row["mode"], "P03 hosted normal binding")
        return {"path": row["path"], "pin": current}
    result = {"cfg_test": False, "cargo_exit": 0, "ffi_archive": translate(data["normal_FFI"]),
              "core_normal": {**translate(data["normal_Core"]), "cfg_test": False}, "compiler_witnesses": []}
    for role in ["core", "ffi"]:
        original = data["compiler_records"][role]; p00.bound(original); witness = read(original["path"])
        require(witness["exit_code"] == 0 and witness["wait_reaped"] is True and "--test" not in witness["argv"], "P03 hosted compiler")
        result["compiler_witnesses"].append({"original": translate(original), "translated":
            {"actual_argv": witness["argv"], "exit": witness["exit_code"], "child_wait_reaped": witness["wait_reaped"]}})
    build_result_path = data["normal_build_result"]["path"]
    p00.bound(data["normal_build_result"]); build_result = read(build_result_path)
    target_args = build_result["argv"]; require("--target-dir" in target_args, "P03 retained normal target directory")
    target = Path(target_args[target_args.index("--target-dir")+1])
    raw_cargo = Path(build_result_path).with_name("Cargo.stdout")
    raw_before = pin(raw_cargo); artifacts = [json.loads(line) for line in raw_cargo.read_text().splitlines()]
    records = [read(data["compiler_records"][role]["path"]) for role in ["core","ffi"]]
    selected = p00._ci_select_normal(records, [x for x in artifacts if x.get("reason")=="compiler-artifact"],
                                     Path(root), target, build_result["pid"], data["source_files"])
    for role, key in [("core","normal_Core"),("ffi","normal_FFI")]:
        require(pin(selected[role]["archive"])["sha256"] == data[key]["sha256"], "P03 original/archive-copy mismatch")
    result.update(target="aarch64-apple-darwin", ffi_cargo_artifact=selected["ffi"]["artifact"],
                  core_cargo_artifact=selected["core"]["artifact"], retained_Cargo_json=record(raw_cargo))
    require(pin(raw_cargo)==raw_before,"P03 retained Cargo JSON changed")
    origin=data.get("producer_origin","hosted-ci")
    require(origin in {"local-manual","hosted-ci"}, "P03 unknown normal producer origin")
    if origin=="local-manual":
        admission=data["local_admission"];p00.bound(admission)
        authority=p00._local_normal_admission(admission["path"],admission["sha256"],root,check_parent=False)
        require(authority["head"]==context, "P03 local normal caller HEAD")
    return result, {"variant": "local-p00-normal" if origin=="local-manual" else "hosted-p00-normal", "receipt": record(path), "source_sha256": source["sha256"],
                    "caller_HEAD": context, "product": product_map(root), "new_Rust_builds": 0}

def snapshot(root, destination, source):
    destination.mkdir(mode=0o700); entries = {}
    for item in source["files"]:
        name = item["path"]; relative = Path(name)
        require(not relative.is_absolute() and ".." not in relative.parts, "P03 source escape")
        before = pin(Path(root) / relative)
        require(before["sha256"] == item["sha256"] and before["size"] == item["bytes"], "P03 snapshot source mismatch")
        target = destination / relative; target.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
        with (Path(root) / relative).open("rb") as inp, target.open("xb") as out:
            shutil.copyfileobj(inp, out, 1024 * 1024)
        target.chmod(before["mode"])
        require(pin(target) == before == pin(Path(root) / relative), "P03 source before/copy/after")
        entries[name] = before
    require(entries and RUNNER in entries and CONSUMER in entries, "P03 missing source view")
    return entries

def sdk_snapshot_pin(path):
    """Only SDK dependency entries may carry an explicit local header alias."""
    path=Path(path);before=path.lstat()
    if not stat.S_ISLNK(before.st_mode):return pin(path)
    target=os.readlink(path)
    require(not Path(target).is_absolute() and ".." not in Path(target).parts and
            (path.parent/target).resolve(strict=True).is_relative_to(path.parent.resolve(strict=True)),
            "P03 SDK alias escape")
    pin(path.parent/target)
    after=path.lstat()
    require((before.st_dev,before.st_ino,before.st_uid,before.st_mode,before.st_size,before.st_mtime_ns)==
            (after.st_dev,after.st_ino,after.st_uid,after.st_mode,after.st_size,after.st_mtime_ns) and
            os.readlink(path)==target,"P03 SDK alias replaced")
    return {"kind":"symlink","mode":stat.S_IMODE(after.st_mode),"target":target}


def validate_sdk(rows):
    require(type(rows) is dict and rows,"P03 empty SDK closure")
    for name,expected in rows.items():
        if expected.get("kind")=="symlink":
            require(sdk_snapshot_pin(name)==expected,"P03 SDK alias changed")
            target=str(Path(name).parent/expected["target"])
            require(target in rows and rows[target]["kind"]=="file" and pin(target)==rows[target],
                    "P03 SDK alias canonical target missing/changed")
        else:require(pin(name)==expected,"P03 SDK dependency changed")


def platform_receipt(root, args, spec):
    if args.compiler_template:
        require(pin(args.compiler_template)["sha256"] == args.compiler_template_sha256, "P03 compiler template authority")
        template = read(args.compiler_template)
        for name in ["compiler", "linker", "sdk_closure"]:
            checked(template[name])
        validate_sdk(read(checked(template["sdk_closure"])))
        return {k: template[k] for k in ["compiler", "linker", "sdk_closure", "host_sdk"]}
    clang = Path(os.environ.get("P03_CI_CLANG", "")).resolve(strict=True)
    sdk = Path(os.environ.get("P03_CI_SDK", "")).resolve(strict=True)
    resource = Path(os.environ.get("P03_CI_CLANG_RESOURCE", "")).resolve(strict=True)
    require(clang.is_absolute() and clang.name == "clang" and sdk.is_dir() and resource.is_dir(), "P03 missing explicit hosted C prerequisites")
    rows = {}
    for name in spec["sdk_relative_files"]:
        require(not Path(name).is_absolute() and ".." not in Path(name).parts, "P03 SDK relative role")
        path = sdk / name; rows[str(path)] = sdk_snapshot_pin(path)
    for name in spec["clang_resource_files"]:
        require(Path(name).name == name, "P03 compiler-resource role")
        path = resource / name; rows[str(path)] = sdk_snapshot_pin(path)
    sdk_file = args.output_root / "SDK-before.json"; write(sdk_file, rows)
    return {"compiler": record(clang), "linker": record(clang.parent / "ld"),
            "sdk_closure": record(sdk_file), "host_sdk": str(sdk)}

def run_child(argv, cwd, env, prefix, seconds):
    start = time.monotonic()
    with prefix.with_suffix(".stdout").open("xb") as out, prefix.with_suffix(".stderr").open("xb") as err:
        child = subprocess.Popen(argv, cwd=cwd, env=env, stdout=out, stderr=err)
        try:
            code = child.wait(timeout=seconds)
        except subprocess.TimeoutExpired:
            child.kill(); child.wait(); raise ValueError("P03 maintained runner timeout")
    result = {"argv": argv, "cwd": str(cwd), "parent_pid": os.getpid(), "pid": child.pid, "exit": code,
              "seconds": time.monotonic()-start, "wait_reaped": True,
              "stdout": record(prefix.with_suffix(".stdout")), "stderr": record(prefix.with_suffix(".stderr"))}
    write(prefix.with_suffix(".json"), result)
    require(code == 0 and checked(result["stderr"]).stat().st_size == 0, "P03 maintained child failed")
    return result

def validate_case_result(data, nonce, expected_runner):
    require(data.get("status") == "PASS" and data.get("actual_cases") == 3 and data.get("selected") == list(CASES), "P03 exact three actual cases")
    require(all(type(data.get(k)) is int and data[k] == 0 for k in ["ignored", "filtered", "UNRUN"]), "P03 missing/ignored/filtered")
    require(data["normal_cfgfalse_external_CABI"] is True and data["nonce"] == nonce and data["parent_pid"] == expected_runner, "P03 normal parent/nonce")
    rows = data["case_results"]; require(len(rows) == 3, "P03 zero/duplicate child")
    for case, row in zip(CASES, rows):
        require(type(row["pid"]) is int and row["pid"] > 0 and row["exit"] == 0 and row["timeout"] is False and row["wait_reaped"] is True and row["parent_pid"] == expected_runner, "P03 child failure/wait")
        require(0 <= row["end_ns"] - row["start_ns"] <= 10_000_000_000, "P03 case deadline")
        stdout = checked(row["stdout"]); require(checked(row["stderr"]).stat().st_size == 0, "P03 case stderr")
        lines = stdout.read_text().splitlines(); require(len(lines) == 1, "P03 raw one result")
        obs = json.loads(lines[0]); require(obs == row["observation"] and obs["case"] == case and obs["pid"] == row["pid"] and obs["parent_pid"] == expected_runner and obs["nonce"] == nonce and obs["status"] == "PASS", "P03 raw result binding")
        require(all(obs[k] == 1 for k in ["runtime_new", "runtime_free", "matching_reply_free", "own_client_closed", "descriptor_absent", "socket_absent", "sigpipe_default"]), "P03 actual lifecycle oracle")
        require(obs["cabi_calls_after_free"] == 0 and obs["terminal"] in ["EOF", "REFUSED"] and obs["authenticated_roundtrip"] == int(case == "N03") and obs["partial_bytes"] == (12 if case == "N02" else 0), "P03 exact case oracle")
    require(len({r["pid"] for r in rows}) == 3, "P03 reused case child")
    return rows

def validate_lifecycle_result(root, result_path, run_id, source_sha256):
    result = read(result_path)
    require(result["schema"] == 1 and result["suite"] == "p03-session-lifecycle" and
            result["verification_run_id"] == run_id and result["source_sha256"] == source_sha256 and
            result["tests"] == result["passed"] == 3 and all(result[k] == 0 for k in ["skipped", "failures", "errors"]) and result["skipped_ids"] == [], "P03 standard summary")
    proof = read(checked(result["proof"])); require(proof["source_sha256"] == source_sha256 and
        proof["run_id"] == run_id and proof["origin_root"] == str(Path(root).resolve()), "P03 proof source context")
    require(selected_source(root)["sha256"] == source_sha256, "P03 current source changed")
    for row in proof["bound_files"]:
        checked(row)
    normal = read(checked(proof["normal_receipt"])); validate_normal_shape(normal)
    lifecycle = read(checked(proof["lifecycle_receipt"]))
    normal_role_reader(root).validate_linker(checked(lifecycle["compiler"]),lifecycle["linker"])
    validate_sdk(read(checked(lifecycle["sdk_closure"])))
    for witness in normal["compiler_witnesses"]:
        data = read(checked(witness)); require(data["exit"] == 0 and data["child_wait_reaped"] is True and "--test" not in data["actual_argv"], "P03 retained compiler changed")
    view = Path(proof["source_view"]); inventory = read(checked(normal["source_inventory"]))
    for name, expected in inventory.items():
        require(pin(view/name) == expected and pin(Path(root)/name) == expected, "P03 source view stale")
    actual = read(checked(proof["actual_result"])); validate_case_result(actual, proof["nonce"], proof["actual_runner_pid"])
    compiled = read(checked(proof["C_binding"])); command = compiled["compile"]
    require(command["exit"] == 0 and command["timeout"] is False and command["wait_reaped"] is True and
            0 <= command["end_ns"] - command["start_ns"] <= 60_000_000_000 and
            command["parent_pid"] == proof["actual_runner_pid"] and command["pid"] > 0, "P03 retained C compile failed")
    checked(command["stdout"]); checked(command["stderr"]); checked(compiled["image"])
    require(compiled["library"] == lifecycle["library"] and compiled["source"] == lifecycle["source"], "P03 compiled normal/source changed")
    require(all(row["image"] == compiled["image"]["pin"] and case_argv(row)[0] == compiled["image"]["path"] for row in actual["case_results"]), "P03 wrong actual C image")
    guards = read(checked(proof["guards_stdout"])); require(guards["status"] == "EXPECTED_REFUSAL" and guards["product_children"] == 0 and
        [r["guard"] for r in guards["inert_guards"]] == list(GUARDS) and all(r["status"] == "EXPECTED_REFUSAL" and r["product_children"] == 0 for r in guards["inert_guards"]), "P03 required inert refusals")
    return {"actual_cases": 3, "inert_guards": 6, "Rust_methods": 0, "normal_cfgfalse": True, "internal_read_accept_dispatch": "UNOBSERVED"}

def step(root, run_dir, rust_dependency):
    result = Path(run_dir)/"p03-session-lifecycle.json"
    return {"name": "p03-session-lifecycle", "kind": "normal-cabi", "depends_on": [rust_dependency],
        "argv": [sys.executable, "integration/registry/p03_ci.py", "run", "--root", ".",
                 "--normal-witness-env", "P00_MAIN_NORMAL_WITNESS", "--main-tree-env", "P03_CI_MAIN_TREE",
                 "--output-root", str(Path(run_dir)/"p03-lifecycle"), "--result", str(result)],
        "summary_path": result.relative_to(root).as_posix(), "summary_suite": "p03-session-lifecycle",
        "artifact_index": result.relative_to(root).as_posix(), "required_artifact_kinds": ["p03_lifecycle_proof", "p03_C_image"],
        "p03_cohort": {"result": result.relative_to(root).as_posix()}}

def run(args):
    require(sys.platform == "darwin" and host_platform.machine().lower() == "arm64", "P03 actual Darwin arm64 prerequisite missing")
    root = args.root.resolve(strict=True); spec = catalog(root); require(spec is not None, "P03 catalog missing")
    before = selected_source(root); require(re.fullmatch(r"[0-9a-f]{32}", args.run_id), "P03 verification nonce")
    parent = args.output_root.parent; require(parent.resolve(strict=True) == parent and not args.output_root.exists(), "P03 fresh output root")
    args.output_root.mkdir(mode=0o700); require(stat.S_IMODE(args.output_root.stat().st_mode) == 0o700, "P03 private root mode")
    if args.normal_witness_env:
        path = Path(os.environ.get(args.normal_witness_env, "")); require(path.is_absolute(), "P03 normal witness missing")
        normal, provenance = hosted_normal(root, path, normal_caller_head())
    else:
        require(args.normal_receipt and args.normal_receipt_sha256 and args.origin_root, "P03 pinned normal prerequisites")
        normal, provenance = frozen_normal(root, args.normal_receipt, args.normal_receipt_sha256, args.origin_root)
    platform = platform_receipt(root, args, spec)
    source_view = args.output_root/"source"; source_rows = snapshot(root, source_view, before)
    inventory = args.output_root/"source-inventory.json"; write(inventory, source_rows)
    normal = dict(normal)
    if provenance["variant"] in {"hosted-p00-normal","local-p00-normal"}:
        translated = []
        for i,item in enumerate(normal["compiler_witnesses"]):
            path = args.output_root/f"normal-compiler-{i}.json"; write(path, {**item["translated"], "original": item["original"]}); translated.append(record(path))
        normal["compiler_witnesses"] = translated
    normal.update(source_inventory_sha256=pin(inventory)["sha256"], source_inventory=record(inventory),
                  compiled_product_provenance=provenance, reused_normal_build=True, new_Rust_builds=0)
    bound_normal = args.output_root/"normal-build.json"; write(bound_normal, normal)
    nonce = secrets.token_hex(32); work = args.output_root/("run-"+nonce)
    tree = os.environ.get(args.main_tree_env, "") if args.main_tree_env else args.main_tree
    require(type(tree) is str and re.fullmatch(r"[0-9a-f]{40}", tree), "P03 caller tree")
    receipt = {"schema": "latexide.normal-session-lifecycle.v1", "source": {"root": str(source_view), "count": len(source_rows),
        "main_tree": tree, "inventory": record(inventory)}, "library": {**normal["ffi_archive"], "role": "normal-ffi-staticlib", "cfg_test": False, "target": "aarch64-apple-darwin"},
        "normal_build": record(bound_normal), "header": record(source_view/"include/latexide_core.h"),
        "consumer": record(source_view/CONSUMER), **platform, "execution": {"parent_pid": os.getpid(), "nonce": nonce, "work_root": str(work)}}
    receipt_path = args.output_root/"receipt.json"; write(receipt_path, receipt)
    interpreter = Path(sys.executable).resolve(strict=True); python = record(interpreter)
    argv = [str(interpreter), "-B", str(source_view/RUNNER), "--receipt", str(receipt_path), "--receipt-sha256", pin(receipt_path)["sha256"],
            "--source-inventory-sha256", pin(inventory)["sha256"], "--main-tree", tree, "--nonce", nonce, "--work-root", str(work), "--select", *CASES]
    env = {"PATH": "/usr/bin:/bin", "LANG": "C", "LC_ALL": "C", "TMPDIR": str(args.output_root), "PYTHONDONTWRITEBYTECODE": "1"}
    write(args.output_root/"ADMISSION.json", {"source": before, "normal_provenance": provenance, "normal_receipt": record(bound_normal),
        "interpreter": python, "argv": argv, "parent_pid": os.getpid(), "nonce": nonce, "actual_cases": list(CASES), "inert_guards": list(GUARDS), "C_links": 1, "Rust_builds": 0})
    guards = run_child(argv+["--guards-only"], source_view, env, args.output_root/"guards", 60)
    guard_data = read(checked(guards["stdout"])); require(guard_data.get("status") == "EXPECTED_REFUSAL" and len(guard_data.get("inert_guards",[])) == 6, "P03 guards failed")
    actual = run_child(argv, source_view, env, args.output_root/"actual", 120)
    data = read(work/"RESULT.json"); validate_case_result(data, nonce, actual["pid"])
    compiled = read(work/"C-compiled-binding.json"); require(compiled["compile"]["exit"] == 0 and compiled["compile"]["timeout"] is False and compiled["compile"]["wait_reaped"] is True, "P03 C compile failed")
    require(selected_source(root) == before, "P03 candidate changed during cohort")
    bound_files = [record(receipt_path), record(bound_normal), record(inventory), python, platform["compiler"], platform["linker"], platform["sdk_closure"],
        record(work/"C-compiled-binding.json"), record(work/"RESULT.json"), provenance["receipt"], record(source_view/RUNNER), record(source_view/CONSUMER), record(source_view/"include/latexide_core.h")]
    bound_files += [compiled["image"], receipt["library"], normal["core_normal"], *normal["compiler_witnesses"]]
    proof = {"source_sha256": before["sha256"], "run_id": args.run_id, "origin_root": str(root), "source_view": str(source_view),
        "normal_receipt": record(bound_normal), "bound_files": bound_files, "actual_result": record(work/"RESULT.json"),
        "lifecycle_receipt": record(receipt_path), "C_binding": record(work/"C-compiled-binding.json"),
        "actual_runner_pid": actual["pid"], "guards_stdout": guards["stdout"], "nonce": nonce, "provenance": provenance,
        "actual_cases": 3, "inert_guards": 6, "Rust_methods": 0, "normal_build": "REUSE_NOT_REBUILD", "internal_read_accept_dispatch": "UNOBSERVED"}
    proof_path = args.output_root/"proof.json"; write(proof_path, proof)
    def artifact(path, kind):
        path = Path(path); return {"path": path.relative_to(root).as_posix() if path.is_relative_to(root) else str(path), "kind": kind}
    summary = {"schema": 1, "suite": "p03-session-lifecycle", "verification_run_id": args.run_id, "source_sha256": before["sha256"],
        "tests": 3, "passed": 3, "failures": 0, "errors": 0, "skipped": 0, "skipped_ids": [], "inert_guards": 6,
        "proof": record(proof_path), "artifacts": [artifact(proof_path,"p03_lifecycle_proof"),artifact(compiled["image"]["path"],"p03_C_image")]}
    write(args.result, summary); validate_result(root, args.result, args.run_id, before["sha256"])
    print(json.dumps({"status": "PASS", "actual_cases": 3, "inert_guards": 6, "Rust_builds": 0, "result": str(args.result)}))

# The progress cohort is distinct from the retained three lifecycle methods.
PROGRESS_CASES = ("H01", "S01")
PROGRESS_CONSUMER = "tests/ffi_session_progress.c"


def progress_catalog(root):
    base = catalog(root)
    require(base is not None and "progress" in base, "P03 progress catalog missing")
    spec = base["progress"]
    require(spec["cases"] == list(PROGRESS_CASES) and spec["guards"] == list(GUARDS) and
            spec["C_seconds"] == 60 and spec["case_seconds"] == 10 and spec["normal_cfg_test"] is False,
            "P03 progress selection/role/bound")
    require(set(spec["source_pins"]) == {PROGRESS_CONSUMER, PROGRESS_RUNNER}, "P03 progress source roster")
    for name, expected in spec["source_pins"].items():
        require(pin(Path(root)/name) == expected, "P03 progress source changed")
    return {**base, "sdk_relative_files": spec["sdk_relative_files"],
            "clang_resource_files": spec["clang_resource_files"]}


def normal_role_reader(root):
    return module(root, RUNNER, "p03_progress_I08_role_reader")


def frozen_progress_normal(root, path, expected_sha, origin):
    """Admit the producer's exact GREEN proof; mixed unit evidence stays separate."""
    require(pin(path)["sha256"] == expected_sha, "P03 caller GREEN normal hash")
    original = read(path)
    require(original["Cargo_exit"] == 0 and original["normal_and_unit_distinct"] is True,
            "P03 GREEN normal Cargo/image roles")
    origin = Path(origin).resolve(strict=True)
    source = checked(original["source_freeze"]); frozen = read(source)
    current = product_map(root)
    expected = {n: p for n, p in frozen.items() if n in {"Cargo.toml","Cargo.lock","rust-toolchain.toml"} or
                (Path(n).parts[0:1]==("crates",) and Path(n).suffix in {".rs",".toml"} and
                 not {"target",".local"}.intersection(Path(n).parts))}
    require(set(expected) == set(current) and expected == current, "P03 GREEN compiled product differs")
    closure_path = checked(original["compiled_source_closure"]); closure = read(closure_path)
    require(closure["source_freeze"] == original["source_freeze"] and closure["inputs"] and
            closure["normal_and_unit_dep_info"], "P03 GREEN closure/source identity")
    consumed = {}
    for name, row in closure["inputs"].items():
        require(pin(name) == row["pin"], "P03 GREEN consumed input changed")
        if Path(name).is_relative_to(origin):
            relative = Path(name).relative_to(origin)
            require(pin(Path(root)/relative) == row["pin"], "P03 GREEN current consumed source")
            consumed[str(relative)] = row["pin"]
    for name, row in closure["known_generated"].items():
        require(pin(name) == row["pin"], "P03 GREEN generated input changed")
        checked(row["generator"])
    for row in closure["normal_and_unit_dep_info"] + closure["compiler_traces"]:
        checked(row)
    ffi, core = original["normal_ffi"], original["normal_core"]
    witnesses = ffi["compiler_witnesses"]
    normal = {"cfg_test": False, "cargo_exit": 0, "ffi_archive": {k:ffi[k] for k in ["path","pin"]},
              "core_normal": {**{k:core[k] for k in ["path","pin"]}, "cfg_test":False},
              "compiler_witnesses": witnesses, "target":"aarch64-apple-darwin",
              "ffi_cargo_artifact":ffi["Cargo_artifact"], "core_cargo_artifact":core["Cargo_artifact"]}
    require(ffi["cfg_test"] is False and core["cfg_test"] is False, "P03 GREEN cfgfalse role")
    validate_normal_shape(normal)
    require(closure["archive_MachO_members"] and
            all(row["cputype"] == 0x100000c for row in closure["archive_MachO_members"]),
            "P03 GREEN archive target")
    for artifact, crate, archive in [(normal["ffi_cargo_artifact"],"latexide_ffi",ffi),(normal["core_cargo_artifact"],"latexide_core",core)]:
        require(artifact["profile"]["test"] is False and artifact["target"]["name"] == crate and
                artifact["manifest_path"] == str(origin/"crates"/crate.replace("_","-")/"Cargo.toml") and
                archive["path"] in artifact["filenames"], "P03 GREEN actual Cargo artifact")
    for row in witnesses:
        witness = read(checked(row)); argv = witness["actual_argv"]
        require(witness["cwd"] == str(origin) and witness["query"] is False and
                witness["tool_after_sha256"] == pin(argv[0])["sha256"], "P03 GREEN actual compiler source/tool")
        if "--target" in argv:
            require(argv[argv.index("--target")+1] == normal["target"], "P03 GREEN compiler target")
        require(not any(x.startswith("--target=") and x != "--target="+normal["target"] for x in argv),
                "P03 GREEN compiler target")
    normal_role_reader(root).validate_normal_roles(normal, normal["target"])
    return normal, {"variant":"frozen-session-progress-normal", "receipt":record(path), "origin":str(origin),
        "source_freeze":record(source), "compiled_closure":record(closure_path), "product":expected,
        "consumed_project_inputs":consumed, "mixed_closure_unit_role":"READ_HASH_ONLY_NOT_NORMAL_ARCHIVE",
        "target_evidence":"actual normal Cargo/compiler roles and arm64 archive members; explicit targets must agree",
        "new_Rust_builds":0}


def validate_progress_summary(data):
    require(data.get("schema") == 1 and data.get("suite") == "p03-session-progress" and
            type(data.get("tests")) is int and data["tests"] == data.get("passed") == 2 and
            all(type(data.get(k)) is int and data[k] == 0 for k in ["skipped","failures","errors"]) and
            data.get("skipped_ids") == [], "P03 exact two progress cases; no skipped/missing/zero")


def validate_progress_observation(obs, case, pid, parent, nonce):
    require(case in PROGRESS_CASES and obs.get("case") == case and obs.get("status") == "PASS" and
            obs.get("stage") == "progress_oracle" and obs.get("pid") == pid and obs.get("parent_pid") == parent and
            obs.get("nonce") == nonce, "P03 progress raw context")
    numbers = ["pid","parent_pid","B_outcome","B_elapsed_ns","B_start_ns","B_end_ns","B_late_reply","B_late_ns",
        "A_pending_before","A_pending_after","A_completed_reply","A_hard_expired","A_ready_ns","A_newline_ns",
        "A_close_begin_ns","A_closed_ns","runtime_free","matching_reply_free","owned_endpoints_absent","SIGPIPE_default"]
    require(all(type(obs.get(k)) is int and obs[k] >= 0 for k in numbers), "P03 progress raw numeric shape")
    require(all(obs[k] == 1 for k in ["runtime_free","matching_reply_free","owned_endpoints_absent","SIGPIPE_default"]) and
            obs["B_outcome"] == obs["B_late_reply"] == obs["B_late_ns"] == 0 and
            0 < obs["B_elapsed_ns"] == obs["B_end_ns"]-obs["B_start_ns"] <= 1_000_000_000,
            "P03 progress B deadline/free/cleanup oracle")
    if case == "S01":
        require(obs["A_pending_before"] == obs["A_pending_after"] == obs["A_completed_reply"] == 1 and
                obs["A_hard_expired"] == 0 and
                0 < obs["A_ready_ns"] <= obs["B_start_ns"] < obs["B_end_ns"] < obs["A_newline_ns"] <=
                obs["A_close_begin_ns"] <= obs["A_closed_ns"] and
                obs["A_close_begin_ns"]-obs["A_ready_ns"] < 2_000_000_000,
                "P03 slow client A pending/release ordering oracle")
    else:
        require(all(obs[k] == 0 for k in numbers if k.startswith("A_")), "P03 healthy has no held A")








def progress_step(root, run_dir, rust_dependency):
    result=Path(run_dir)/"p03-session-progress.json"
    return {"name":"p03-session-progress","kind":"normal-cabi","depends_on":[rust_dependency,"p03-session-lifecycle"],
        "argv":[sys.executable,"integration/registry/p03_ci.py","run-progress","--root",".",
            "--normal-witness-env","P00_MAIN_NORMAL_WITNESS","--main-tree-env","P03_CI_MAIN_TREE",
            "--output-root",str(Path(run_dir)/"p03-progress"),"--result",str(result)],
        "summary_path":result.relative_to(root).as_posix(),"summary_suite":"p03-session-progress",
        "artifact_index":result.relative_to(root).as_posix(),"required_artifact_kinds":["p03_progress_proof","p03_progress_C_image"],
        "p03_cohort":{"result":result.relative_to(root).as_posix()}}






def validate_result(root, result_path, run_id, source_sha256):
    suite=read(result_path).get("suite")
    if suite=="p03-session-progress":return validate_progress_result(root,result_path,run_id,source_sha256)
    require(suite=="p03-session-lifecycle","P03 unknown suite")
    return validate_lifecycle_result(root,result_path,run_id,source_sha256)


PROGRESS_RUNNER = "tests/contracts/test_session_progress.py"


def progress_carrier(root, destination, compiled_root, compiled_inventory):
    """A proof-only carrier view, not an import of the producer's full product."""
    entries=read(checked(compiled_inventory));destination.mkdir(mode=0o700)
    carriers={PROGRESS_CONSUMER,PROGRESS_RUNNER,RUNNER}
    expected={**entries,**{n:pin(Path(root)/n) for n in carriers}}
    for name,expected_pin in expected.items():
        require(not Path(name).is_absolute() and ".." not in Path(name).parts,"P03 carrier path")
        source=(Path(root) if name in carriers else Path(compiled_root))/name
        before=pin(source);require(before==expected_pin,"P03 carrier source authority")
        target=destination/name;target.parent.mkdir(mode=0o700,parents=True,exist_ok=True)
        with source.open("rb") as inp,target.open("xb") as out:shutil.copyfileobj(inp,out,1024*1024)
        target.chmod(before["mode"])
        require(pin(source)==pin(target)==before,"P03 carrier before/copy/after")
    return expected


def progress_platform(root,args,spec):
    if args.compiler_template:
        require(pin(args.compiler_template)["sha256"]==args.compiler_template_sha256,"P03 progress platform authority")
        data=read(args.compiler_template)
        for key in ["compiler","linker","sdk_closure","sdk_links"]:checked(data[key])
        runner=module(root,PROGRESS_RUNNER,"p03_platform_maintained_progress")
        runner.sdk_inputs(normal_role_reader(root),data)
        return {k:data[k] for k in ["compiler","linker","sdk_closure","sdk_links","host_sdk"]}
    data=platform_receipt(root,args,spec);combined=read(checked(data["sdk_closure"]));validate_sdk(combined)
    regular={n:p for n,p in combined.items() if p["kind"]=="file"};links={}
    for name,p in combined.items():
        if p["kind"]=="symlink":
            target=str(Path(name).parent/p["target"])
            require(target in regular,"P03 declared SDK alias target")
            links[name]={"link":p,"target":target,"target_pin":regular[target]}
    sdk=args.output_root/"SDK-regular.json";aliases=args.output_root/"SDK-links.json"
    write(sdk,regular);write(aliases,links)
    return {**data,"sdk_closure":record(sdk),"sdk_links":record(aliases)}


def archive_architecture(path):
    """Read actual archive member CPU tags; never launch a query tool."""
    data=checked(path).read_bytes();require(data[:8]==b"!<arch>\n","P03 normal archive")
    offset=8;rows=[]
    while offset<len(data):
        header=data[offset:offset+60];require(len(header)==60 and header[58:]==b"`\n","P03 archive header")
        size=int(header[48:58]);body=data[offset+60:offset+60+size];require(len(body)==size,"P03 archive member length")
        name=header[:16].strip()
        if name.startswith(b"#1/"):
            length=int(name[3:]);name,body=body[:length].rstrip(b"\0"),body[length:]
        if name.startswith(b"__.SYMDEF") or name in [b"/",b"//"]:pass
        else:
            require(body[:4]==b"\xcf\xfa\xed\xfe" and len(body)>=8,"P03 normal Mach-O member")
            cpu=int.from_bytes(body[4:8],"little");require(cpu==0x100000c,"P03 normal member target")
            rows.append({"member":name.decode("utf-8"),"cputype":cpu})
        offset+=60+size+(size%2)
    require(rows,"P03 zero normal archive members")
    return {"archive":path,"archive_MachO_members":rows}


def case_argv(row):
    argv=row.get("argv")
    require(type(argv) is list and len(argv)==5 and all(type(v) is str for v in argv),"P03 malformed case command")
    return argv


def progress_fixture_metadata(path):
    return Path(path).lstat(), os.geteuid()


def validate_progress_cases(actual, nonce, parent, image):
    require(actual.get("status")=="PASS" and actual.get("selected")==list(PROGRESS_CASES) and
            actual.get("actual_cases")==2 and len(actual.get("case_results",[]))==2 and
            all(type(actual.get(k)) is int and actual[k]==0 for k in ["ignored","filtered","UNRUN"]) and
            actual.get("Rust_Core_builds")==0 and actual.get("new_C11_links")==1,
            "P03 progress exact maintained case roster")
    rows=actual["case_results"];require(len({r["pid"] for r in rows})==2,"P03 progress duplicate child")
    for case,row in zip(PROGRESS_CASES,rows):
        argv=case_argv(row);project=Path(argv[2]);metadata,owner=progress_fixture_metadata(project)
        require(stat.S_ISDIR(metadata.st_mode) and metadata.st_uid==owner and
                stat.S_IMODE(metadata.st_mode)==0o700 and project.name==case+"-"+nonce,"P03 own progress project")
        require(row["argv"]==[image["path"],case,str(project),nonce,str(parent)] and row["parent_pid"]==parent and
                row["exit"]==0 and row["timeout"] is False and row["wait_reaped"] is True and row["nonce"]==nonce and
                row["image"]==image["pin"] and 0<=row["end_ns"]-row["start_ns"]<=10_000_000_000,
                "P03 maintained child/image/nonce/wait/deadline")
        require(checked(row["stderr"]).stat().st_size==0,"P03 progress stderr")
        lines=checked(row["stdout"]).read_text().splitlines();require(len(lines)==1,"P03 progress raw count")
        obs=json.loads(lines[0]);require(obs==row["observation"],"P03 progress raw body")
        validate_progress_observation(obs,case,row["pid"],parent,nonce)
        require(set(row["fixture"])=={"main.tex","NONCE"},"P03 exact maintained fixture files")
        for name,expected in row["fixture"].items():
            path=project/name;s,owner=progress_fixture_metadata(path)
            require(stat.S_ISREG(s.st_mode) and s.st_uid==owner and s.st_nlink==1 and
                    stat.S_IMODE(s.st_mode)==0o600 and pin(path)==expected,"P03 maintained fixture identity")
        require((project/"NONCE").read_bytes()==nonce.encode("ascii"),"P03 fixture nonce bytes")
    return rows


def run_progress(args):
    require(sys.platform=="darwin" and host_platform.machine().lower()=="arm64","P03 progress native prerequisite")
    root=args.root.resolve(strict=True);spec=progress_catalog(root);before=selected_source(root)
    require(re.fullmatch(r"[0-9a-f]{32}",args.run_id) and not args.output_root.exists() and
            args.output_root.parent.resolve(strict=True)==args.output_root.parent,"P03 fresh standard progress output")
    args.output_root.mkdir(mode=0o700)
    require(stat.S_IMODE(args.output_root.stat().st_mode)==0o700,"P03 private standard progress output")
    if args.normal_witness_env:
        normal,provenance=hosted_normal(root,Path(os.environ.get(args.normal_witness_env,"")),normal_caller_head())
        witnesses=[]
        for index,item in enumerate(normal["compiler_witnesses"]):
            path=args.output_root/f"normal-compiler-{index}.json";write(path,{**item["translated"],"original":item["original"]});witnesses.append(record(path))
        normal["compiler_witnesses"]=witnesses
        view=args.output_root/"carrier";entries=snapshot(root,view,before)
        inventory=args.output_root/"compiled-source-inventory.json";write(inventory,entries)
        compiled_source={"root":str(view),"count":len(entries),"inventory":record(inventory),
            "role":provenance["variant"]+" source-qualified context; exact actual compiled Rust closure remains in original witness"}
        architecture=args.output_root/"architecture.json";write(architecture,archive_architecture(normal["ffi_archive"]))
        build={"Cargo_exit":0,"source_freeze":record(inventory),
            "normal_ffi":{**normal["ffi_archive"],"cfg_test":False,"Cargo_artifact":normal["ffi_cargo_artifact"],"compiler_witnesses":witnesses},
            "normal_core":{**normal["core_normal"],"Cargo_artifact":normal["core_cargo_artifact"]},
            "translated_from_actual_P00_witness":provenance["receipt"]}
        build_path=args.output_root/"normal-build-schema-view.json";write(build_path,build)
        normal_build=record(build_path);architecture_evidence=record(architecture)
    else:
        require(args.normal_receipt and args.normal_receipt_sha256 and args.origin_root,"P03 frozen progress prerequisites")
        normal,provenance=frozen_progress_normal(root,args.normal_receipt,args.normal_receipt_sha256,args.origin_root)
        normal_build=record(args.normal_receipt);build=read(checked(normal_build))
        compiled_source={"root":str(args.origin_root.resolve(strict=True)),"count":len(read(checked(build["source_freeze"]))),
            "inventory":build["source_freeze"],"role":"frozen exact library input; not whole current CI source"}
        view=args.output_root/"carrier"
        entries=progress_carrier(root,view,Path(compiled_source["root"]),compiled_source["inventory"])
        architecture_evidence=build["compiled_source_closure"]
    carrier_inventory=args.output_root/"carrier-inventory.json";write(carrier_inventory,entries)
    roles={k:normal[k] for k in ["target","ffi_cargo_artifact","core_cargo_artifact","compiler_witnesses"]}
    roles.update(normal_build_original=normal_build,source_inventory=compiled_source["inventory"],architecture_evidence=architecture_evidence)
    normal_role_reader(root).validate_normal_roles(roles,normal["target"])
    role_path=args.output_root/"normal-roles.json";write(role_path,roles)
    platform=progress_platform(root,args,spec)
    nonce=secrets.token_hex(32);work=args.output_root/("run-"+nonce)
    tree=os.environ.get(args.main_tree_env,"") if args.main_tree_env else args.main_tree
    require(type(tree) is str and re.fullmatch(r"[0-9a-f]{40}",tree),"P03 current main tree")
    receipt={"schema":"latexide.normal-session-progress.v1","compiled_source":compiled_source,
        "source":{"root":str(view),"count":len(entries),"inventory":record(carrier_inventory),"main_tree":tree},
        "normal_build":normal_build,"normal_roles":record(role_path),
        "library":{**normal["ffi_archive"],"role":"normal-ffi-staticlib","cfg_test":False,"target":"aarch64-apple-darwin"},
        "consumer":record(view/PROGRESS_CONSUMER),"lifecycle_consumer":record(view/CONSUMER),
        "validator":record(view/RUNNER),"header":record(view/"include/latexide_core.h"),**platform,
        "execution":{"parent_pid":os.getpid(),"nonce":nonce,"work_root":str(work)}}
    receipt_path=args.output_root/"receipt.json";write(receipt_path,receipt)
    python=record(Path(sys.executable).resolve(strict=True))
    argv=[python["path"],"-B",str(view/PROGRESS_RUNNER),"--receipt",str(receipt_path),"--receipt-sha256",pin(receipt_path)["sha256"],
        "--compiled-source-inventory-sha256",compiled_source["inventory"]["pin"]["sha256"],
        "--source-inventory-sha256",pin(carrier_inventory)["sha256"],"--validator-sha256",receipt["validator"]["pin"]["sha256"],
        "--main-tree",tree,"--nonce",nonce,"--work-root",str(work),"--select",*PROGRESS_CASES]
    write(args.output_root/"ADMISSION.json",{"current_CI_source":before,"compiled_product":provenance,
        "carrier_source":receipt["source"],"compiled_source":compiled_source,"normal_roles":record(role_path),
        "interpreter":python,"argv":argv,"parent_pid":os.getpid(),"fixture_nonce":nonce,
        "case_ids":list(PROGRESS_CASES),"inert_ids":list(GUARDS),"C11_link":1,"Rust_build":0})
    env={"PATH":"/usr/bin:/bin","LANG":"C","LC_ALL":"C","TMPDIR":str(args.output_root),"PYTHONDONTWRITEBYTECODE":"1"}
    guards=run_child(argv+["--guards-only"],view,env,args.output_root/"guards",60)
    guard_result=read(checked(guards["stdout"]));require(guard_result["status"]=="EXPECTED_REFUSAL" and
        guard_result["compiler_product_children"]==0 and [x["guard"] for x in guard_result["guards"]]==list(GUARDS),"P03 maintained inert6")
    actual=run_child(argv,view,env,args.output_root/"actual",100)
    compiled=read(work/"C-compiled-binding.json");data=read(work/"RESULT.json")
    validate_progress_cases(data,nonce,actual["pid"],compiled["image"])
    require(selected_source(root)==before,"P03 current CI source changed")
    proof={"source_sha256":before["sha256"],"run_id":args.run_id,"origin_root":str(root),"current_CI_source":before,
        "progress_receipt":record(receipt_path),"normal_provenance":provenance,"normal_receipt":normal_build,
        "C_binding":record(work/"C-compiled-binding.json"),"actual_result":record(work/"RESULT.json"),
        "actual_runner":actual,"actual_runner_pid":actual["pid"],"guards":guards,"nonce":nonce,
        "maintained_runner":record(view/PROGRESS_RUNNER),"interpreter":python,
        "actual_cases":2,"inert_refusals":6,"normal_build":"REUSE_NOT_REBUILD"}
    proof_path=args.output_root/"proof.json";write(proof_path,proof)
    def artifact(path,kind):
        path=Path(path);return {"path":path.relative_to(root).as_posix() if path.is_relative_to(root) else str(path),"kind":kind}
    summary={"schema":1,"suite":"p03-session-progress","verification_run_id":args.run_id,"source_sha256":before["sha256"],
        "tests":2,"passed":2,"failures":0,"errors":0,"skipped":0,"skipped_ids":[],"inert_guards":6,"proof":record(proof_path),
        "artifacts":[artifact(proof_path,"p03_progress_proof"),artifact(compiled["image"]["path"],"p03_progress_C_image")]}
    write(args.result,summary);validate_progress_result(root,args.result,args.run_id,before["sha256"])
    print(json.dumps({"status":"PASS_STANDARD_PROGRESS_INGRESS","actual_cases":2,"inert_refusals":6,"Rust_builds":0,"C11_links":1,"result":str(args.result)}))


def linkmap_has_archive(raw, archive):
    # ld64 Object files records: [index] /exact/archive.a(member.o).
    section=False
    for line in raw.splitlines():
        if line==b"# Object files:":section=True;continue
        if section and line.startswith(b"#"):section=False
        if not section:continue
        match=re.fullmatch(rb"\[\s*[0-9]+\] (.*)\([^()\r\n]+\)",line)
        if match and match[1]==os.fsencode(archive):return True
    return False


def validate_progress_result(root,result_path,run_id,source_sha256):
    result=read(result_path);validate_progress_summary(result)
    require(result["verification_run_id"]==run_id and result["source_sha256"]==source_sha256 and
            selected_source(root)["sha256"]==source_sha256,"P03 standard progress current source/run")
    proof=read(checked(result["proof"]));require(proof["origin_root"]==str(Path(root).resolve(strict=True)) and
        proof["source_sha256"]==source_sha256 and proof["run_id"]==run_id and selected_source(root)==proof["current_CI_source"],"P03 progress source proof")
    receipt=read(checked(proof["progress_receipt"]));roles=read(checked(receipt["normal_roles"]))
    validate_normal_shape({"cfg_test":False,"cargo_exit":0,"ffi_archive":{k:receipt["library"][k] for k in ["path","pin"]},
        "core_normal":read(checked(receipt["normal_build"]))["normal_core"],"compiler_witnesses":roles["compiler_witnesses"]})
    normal_role_reader(root).validate_normal_roles(roles,receipt["library"]["target"])
    p=proof["normal_provenance"]
    if p["variant"]=="frozen-session-progress-normal":
        original,_=frozen_progress_normal(root,checked(p["receipt"]),p["receipt"]["pin"]["sha256"],p["origin"])
    elif p["variant"] in {"hosted-p00-normal","local-p00-normal"}:original,_=hosted_normal(root,checked(p["receipt"]),p["caller_HEAD"])
    else:raise ValueError("P03 unknown normal progress provenance")
    require(original["ffi_archive"]["pin"]==receipt["library"]["pin"],"P03 current normal archive")
    progress=module(root,PROGRESS_RUNNER,"p03_retained_maintained_progress");lc=normal_role_reader(root)
    for key in ["source","compiled_source"]:progress.source_inventory(lc,receipt[key])
    progress.sdk_inputs(lc,receipt)
    view=Path(receipt["source"]["root"])
    for n in [PROGRESS_RUNNER,PROGRESS_CONSUMER,RUNNER,CONSUMER,"include/latexide_core.h"]:
        require(pin(view/n)==pin(Path(root)/n),"P03 current consumed carrier component")
    require(proof["maintained_runner"]==record(view/PROGRESS_RUNNER),"P03 maintained entry identity")
    checked(proof["interpreter"])
    normal_role_reader(root).validate_linker(checked(receipt["compiler"]),receipt["linker"])
    compiled=read(checked(proof["C_binding"]));command=compiled["compile"]
    require(command["exit"]==0 and command["timeout"] is False and command["wait_reaped"] is True and
        command["parent_pid"]==proof["actual_runner_pid"] and 0<=command["end_ns"]-command["start_ns"]<=60_000_000_000 and
        compiled["library"]==receipt["library"] and compiled["compiled_source"]==receipt["compiled_source"] and
        compiled["test_carrier"]==receipt["source"] and compiled["validator"]==receipt["validator"],"P03 actual maintained C compile/context")
    checked(command["stdout"]);checked(command["stderr"]);checked(compiled["image"])
    work=Path(receipt["execution"]["work_root"])
    require(pin(work/"caller.d")==compiled["depfile"] and pin(work/"caller.linkmap")==compiled["linkmap"] and
        linkmap_has_archive((work/"caller.linkmap").read_bytes(),receipt["library"]["path"]),"P03 raw linkmap exact normal archive")
    regular,links=progress.sdk_inputs(lc,receipt)
    allowed={receipt[k]["path"]:receipt[k]["pin"] for k in ["consumer","lifecycle_consumer","header"]}
    allowed.update(regular);allowed.update({n:r["link"] for n,r in links.items()})
    import shlex
    deps=shlex.split((work/"caller.d").read_text().replace("\\\n"," "))[1:]
    require(deps and set(deps)==set(compiled["dependencies"]) and all(n in allowed and allowed[n]==compiled["dependencies"][n] for n in deps),"P03 exact maintained C dependency set")
    for n in deps:
        if n not in links:require(pin(n)==allowed[n],"P03 current consumed C dependency")
    require(proof["nonce"]==receipt["execution"]["nonce"]==compiled["nonce"],"P03 receipt/compile/case nonce mismatch")
    actual=read(checked(proof["actual_result"]));validate_progress_cases(actual,proof["nonce"],proof["actual_runner_pid"],compiled["image"])
    require(actual["parent_pid"]==proof["actual_runner_pid"] and receipt["execution"]["parent_pid"]==proof["actual_runner"]["parent_pid"],"P03 exact maintained launcher parent")
    checked(proof["actual_runner"]["stdout"]);checked(proof["actual_runner"]["stderr"])
    guard=read(checked(proof["guards"]["stdout"]));checked(proof["guards"]["stderr"])
    require(proof["guards"]["exit"]==0 and proof["guards"]["wait_reaped"] is True and guard["status"]=="EXPECTED_REFUSAL" and
        guard["compiler_product_children"]==0 and [r["guard"] for r in guard["guards"]]==list(GUARDS) and
        all(r["status"]=="EXPECTED_REFUSAL" and r["compiler_product_children"]==0 for r in guard["guards"]),"P03 exact maintained inert refusals")
    return {"actual_cases":2,"inert_guards":6,"Rust_methods":0,"normal_cfgfalse":True,"entrypoint":PROGRESS_RUNNER,"standard_ingress":"PASS"}


def main():
    parser=argparse.ArgumentParser(description=__doc__); sub=parser.add_subparsers(dest="mode",required=True)
    p=sub.add_parser("run", aliases=["run-progress"]);p.add_argument("--root",type=Path,required=True);p.add_argument("--normal-receipt",type=Path);p.add_argument("--normal-receipt-sha256");p.add_argument("--origin-root",type=Path)
    p.add_argument("--normal-witness-env");p.add_argument("--compiler-template",type=Path);p.add_argument("--compiler-template-sha256");p.add_argument("--main-tree");p.add_argument("--main-tree-env")
    p.add_argument("--output-root",type=Path,required=True);p.add_argument("--result",type=Path,required=True);p.add_argument("--run-id",default=os.environ.get("P00_VERIFICATION_RUN_ID"))
    q=sub.add_parser("recheck");q.add_argument("--root",type=Path,required=True);q.add_argument("--result",type=Path,required=True);q.add_argument("--run-id",required=True);q.add_argument("--source-sha256",required=True)
    args=parser.parse_args();os.umask(0o077)
    try:
        if args.mode=="run":run(args)
        elif args.mode=="run-progress":run_progress(args)
        else:print(json.dumps({"status":"PASS_RETAINED_METADATA",**validate_result(args.root,args.result,args.run_id,args.source_sha256)}))
        return 0
    except (OSError,ValueError,KeyError,TypeError,subprocess.SubprocessError) as error:
        print(json.dumps({"status":"FAIL","error":str(error),"zero_missing_or_partial_not_PASS":True}));return 1

if __name__=="__main__":raise SystemExit(main())
