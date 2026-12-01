"""Explicit maintained normal C ABI healthy/slow-client regression (stdlib only).

One caller-pinned receipt binds the immutable compiled source/library and current
three-path test carrier. The CI-corrected sibling lifecycle validator supplies
normal target/feature admission and owned child handling; no private harness is
imported. --guards-only performs six inert admission refusals. Actual mode links
one C11 caller and runs H01/S01 once, with1s B,2s A hold and10s child bounds.
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import importlib.machinery
import importlib.util
import json
import os
from pathlib import Path
import platform
import re
import shlex
import stat
import sys

CASES = ("H01", "S01")
CARRIER_PATHS = frozenset(("tests/ffi_session_progress.c", "tests/contracts/test_session_progress.py",
                           "tests/contracts/test_session_lifecycle.py"))
FIXTURE = b"% own Session progress fixture\n\\documentclass{article}\n\\begin{document}own fixture\\end{document}\n"


def lifecycle_validator(path: Path, expected_sha: str):
    """Import verified sibling source without bytecode or global interpreter flags."""
    metadata = path.lstat()
    if not stat.S_ISREG(metadata.st_mode):
        raise ValueError("validator_not_regular")
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    with os.fdopen(fd, "rb") as stream:
        held = os.fstat(stream.fileno())
        if (held.st_dev, held.st_ino) != (metadata.st_dev, metadata.st_ino):
            raise ValueError("validator_identity_changed")
        source = stream.read()
    if hashlib.sha256(source).hexdigest() != expected_sha:
        raise ValueError("validator_hash")

    class SourceOnly(importlib.machinery.SourceFileLoader):
        def get_code(self, fullname):
            return self.source_to_code(source, str(path))

    loader = SourceOnly("latexide_session_lifecycle", str(path))
    spec = importlib.util.spec_from_file_location(loader.name, path, loader=loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


def source_inventory(lc, row: dict) -> tuple[Path, dict]:
    root = Path(row["root"])
    lc.require(root.is_absolute() and root.resolve() == root and root.is_dir(), "source_root")
    entries = lc.load(lc.checked(row["inventory"]))
    lc.require(len(entries) == row["count"] and len(entries) > 0, "source_count")
    for relative, pin in entries.items():
        lc.require(not Path(relative).is_absolute() and ".." not in Path(relative).parts, "source_path")
        lc.require(lc.identity(root / relative) == pin, "stale_source_bytes")
    actual = {str(p.relative_to(root)) for p in root.rglob("*") if p.is_file() or p.is_symlink()}
    lc.require(actual == set(entries), "source_set")
    return root, entries


def sdk_inputs(lc, receipt: dict) -> tuple[dict, dict]:
    regular = lc.load(lc.checked(receipt["sdk_closure"]))
    links = lc.load(lc.checked(receipt["sdk_links"]))
    for path, pin in regular.items():
        lc.require(lc.identity(Path(path)) == pin, "SDK_dependency_mismatch")
    for path, role in links.items():
        item = Path(path)
        metadata = item.lstat()
        actual = {"kind": "symlink", "mode": stat.S_IMODE(metadata.st_mode), "target": os.readlink(item)}
        lc.require(stat.S_ISLNK(metadata.st_mode) and actual == role["link"], "SDK_link_identity")
        lc.require(role["target"] in regular and regular[role["target"]] == role["target_pin"] and
                   item.resolve() == Path(role["target"]), "SDK_link_target")
        lc.checked({"path": role["target"], "pin": role["target_pin"]})
    return regular, links


def validate(lc, receipt: dict, args) -> dict:
    lc.require(bool(args.select) and len(args.select) == len(set(args.select)) and
               all(case in CASES for case in args.select), "zero_or_invalid_selection")
    lc.require(receipt.get("schema") == "latexide.normal-session-progress.v1", "receipt_schema")
    execution = receipt["execution"]
    lc.require(execution["parent_pid"] == os.getppid() and execution["nonce"] == args.nonce and
               bool(re.fullmatch(r"[0-9a-f]{64}", args.nonce)) and
               execution["work_root"] == str(args.work_root), "parent_or_nonce_mismatch")
    library = receipt["library"]
    lc.require(library["role"] == "normal-ffi-staticlib" and library["cfg_test"] is False and
               library["target"] == "aarch64-apple-darwin", "wrong_library_role")
    lc.require(receipt["source"]["main_tree"] == args.main_tree and
               receipt["source"]["inventory"]["pin"]["sha256"] == args.source_inventory_sha256 and
               receipt["compiled_source"]["inventory"]["pin"]["sha256"] == args.compiled_source_inventory_sha256,
               "stale_source_or_main")
    archive = lc.checked(library)
    compiled_root, compiled = source_inventory(lc, receipt["compiled_source"])
    root, current = source_inventory(lc, receipt["source"])
    lc.require(set(current) == set(compiled) | {"tests/contracts/test_session_progress.py"}, "test_carrier_paths")
    for relative, pin in compiled.items():
        if relative not in CARRIER_PATHS:
            lc.require(current[relative] == pin, "compiled_product_drift")
    validator = lc.checked(receipt["validator"])
    lc.require(validator == root / "tests/contracts/test_session_lifecycle.py" and
               receipt["validator"]["pin"]["sha256"] == args.validator_sha256 and
               validator == Path(__file__).with_name("test_session_lifecycle.py"), "validator_entrypoint")
    consumer = lc.checked(receipt["consumer"])
    header = lc.checked(receipt["header"])
    lifecycle = lc.checked(receipt["lifecycle_consumer"])
    lc.require(consumer == root / "tests/ffi_session_progress.c" and header == root / "include/latexide_core.h" and
               lifecycle == root / "tests/ffi_session_lifecycle.c" and
               Path(__file__).resolve() == root / "tests/contracts/test_session_progress.py", "source_entrypoint")
    build = lc.load(lc.checked(receipt["normal_build"]))
    lc.require(build["Cargo_exit"] == 0 and build["normal_ffi"]["cfg_test"] is False and
               build["normal_core"]["cfg_test"] is False and
               build["normal_ffi"]["pin"] == library["pin"] and
               build["source_freeze"]["pin"]["sha256"] == args.compiled_source_inventory_sha256,
               "unqualified_normal_build")
    lc.checked(build["normal_ffi"])
    lc.checked(build["normal_core"])
    lc.require(lc.load(lc.checked(build["source_freeze"])) == compiled, "compiled_manifest_mismatch")
    view = lc.load(lc.checked(receipt["normal_roles"]))
    lc.require(view["normal_build_original"]["pin"] == receipt["normal_build"]["pin"] and
               view["source_inventory"]["pin"]["sha256"] == args.compiled_source_inventory_sha256 and
               view["ffi_cargo_artifact"] == build["normal_ffi"]["Cargo_artifact"] and
               view["core_cargo_artifact"] == build["normal_core"]["Cargo_artifact"] and
               view["compiler_witnesses"] == build["normal_ffi"]["compiler_witnesses"], "normal_role_view")
    evidence = lc.load(lc.checked(view["architecture_evidence"]))
    lc.require(evidence["archive_MachO_members"] and
               {row["cputype"] for row in evidence["archive_MachO_members"]} == {0x0100000c}, "normal_architecture")
    # The fixed target and feature-vs-actual-argv guard is imported unchanged.
    lc.validate_normal_roles(view, library["target"])
    clang = lc.checked(receipt["compiler"])
    lc.checked(receipt["linker"])
    sdk, links = sdk_inputs(lc, receipt)
    parent = args.work_root.parent
    metadata = parent.lstat()
    lc.require(parent.resolve() == parent and stat.S_ISDIR(metadata.st_mode) and
               metadata.st_uid == os.geteuid() and stat.S_IMODE(metadata.st_mode) == 0o700 and
               args.work_root.name == "run-" + args.nonce and not args.work_root.exists(), "own_work_root")
    return {"root": root, "compiled_root": compiled_root, "library": archive, "consumer": consumer,
            "header": header, "lifecycle": lifecycle, "clang": clang, "sdk": sdk, "links": links}


def admission_guards(lc, receipt: dict, args) -> list:
    rows = []
    for name, code in (("missinglibrary", "missing_input"), ("wronghash", "identity_mismatch"),
                       ("cfgtruewrongrole", "wrong_library_role"), ("stalemain_source", "stale_source_or_main"),
                       ("wrongparent_nonce", "parent_or_nonce_mismatch"), ("zero_selection", "zero_or_invalid_selection")):
        modified, options = copy.deepcopy(receipt), copy.copy(args)
        if name == "missinglibrary":
            modified["library"]["path"] = str(args.work_root / "missing-library.a")
        elif name == "wronghash":
            value = modified["library"]["pin"]["sha256"]
            modified["library"]["pin"]["sha256"] = ("1" if value[0] == "0" else "0") + value[1:]
        elif name == "cfgtruewrongrole":
            modified["library"].update(role="cfgtrue-unit-image", cfg_test=True)
        elif name == "stalemain_source":
            modified["source"]["main_tree"] = "0" * 40
        elif name == "wrongparent_nonce":
            modified["execution"].update(parent_pid=-1, nonce="0" * 64)
        else:
            options.select = []
        try:
            validate(lc, modified, options)
        except lc.Refusal as error:
            lc.require(error.code == code, "unexpected_guard_refusal")
            rows.append({"guard": name, "status": "EXPECTED_REFUSAL", "code": code, "compiler_product_children": 0})
        else:
            raise lc.Refusal("invalid_evidence_admitted")
    return rows


def private_file(path: Path, content: bytes) -> None:
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
    with os.fdopen(fd, "wb") as stream:
        os.fchmod(stream.fileno(), 0o600)
        stream.write(content)
        stream.flush()
        os.fsync(stream.fileno())


def actual(lc, receipt: dict, args, qualified: dict) -> dict:
    work = args.work_root
    work.mkdir(mode=0o700)
    for name in ("raw", "fixtures", "tmp", "cache", "results"):
        (work / name).mkdir(mode=0o700)
    lc.write(work / "receipt-copy.json", receipt)
    lc.write(work / "plan.json", {"nonce": args.nonce, "parent_pid": os.getpid(), "selection": args.select,
                                  "source_pin": args.source_inventory_sha256,
                                  "compiled_source_pin": args.compiled_source_inventory_sha256,
                                  "validator_pin": args.validator_sha256})
    image, depfile, linkmap = (work / name for name in ("ffi_session_progress", "caller.d", "caller.linkmap"))
    xcode = str(qualified["clang"].parent)
    env = {"PATH": xcode + ":/usr/bin:/bin", "LANG": "C", "LC_ALL": "C", "TMPDIR": str(work / "tmp"),
           "TMP": str(work / "tmp"), "TEMP": str(work / "tmp"), "CLANG_MODULE_CACHE_PATH": str(work / "cache")}
    command = [str(qualified["clang"]), "-std=c11", "-Wall", "-Wextra", "-Werror", "-arch", "arm64", "-B" + xcode,
               "-isysroot", receipt["host_sdk"], "-mmacosx-version-min=14.0", "-fvisibility=hidden", "-save-temps=obj",
               "-MD", "-MF", str(depfile), "-v", "-I", str(qualified["header"].parent), str(qualified["consumer"]),
               "-Xlinker", "-force_load", "-Xlinker", str(qualified["library"]), "-liconv", "-lSystem", "-lc", "-lm",
               "-Wl,-map," + str(linkmap), "-o", str(image)]
    compile_row = lc.child(command, work, env, 60, work / "raw", "C-compile-01")
    os.chmod(image, 0o700)
    allowed = {str(qualified["consumer"]): receipt["consumer"]["pin"],
               str(qualified["lifecycle"]): receipt["lifecycle_consumer"]["pin"],
               str(qualified["header"]): receipt["header"]["pin"], **qualified["sdk"]}
    allowed.update({path: role["link"] for path, role in qualified["links"].items()})
    deps = shlex.split(depfile.read_text().replace("\\\n", " "))[1:]
    lc.require(bool(deps), "zero_C_dependencies")
    for path in deps:
        lc.require(path in allowed, "unknown_C_dependency")
        if path not in qualified["links"]:
            lc.require(lc.identity(Path(path)) == allowed[path], "C_dependency_drift")
    sdk_inputs(lc, receipt)
    image_pin = lc.identity(image)
    lc.write(work / "C-compiled-binding.json", {"image": {"path": str(image), "pin": image_pin}, "compile": compile_row,
             "library": receipt["library"], "compiled_source": receipt["compiled_source"], "test_carrier": receipt["source"],
             "validator": receipt["validator"], "dependencies": {path: allowed[path] for path in deps},
             "dependency_count": len(deps), "depfile": lc.identity(depfile), "linkmap": lc.identity(linkmap), "nonce": args.nonce})
    rows = []
    for case in args.select:
        lc.require(lc.identity(image) == image_pin and lc.identity(qualified["library"]) == receipt["library"]["pin"], "image_library_drift")
        project = work / "fixtures" / (case + "-" + args.nonce)
        project.mkdir(mode=0o700)
        private_file(project / "main.tex", FIXTURE)
        private_file(project / "NONCE", args.nonce.encode("ascii"))
        fixture = {name: lc.identity(project / name) for name in ("main.tex", "NONCE")}
        lc.write(work / "results" / (case + "-before.json"), {"project": str(project), "fixture": fixture,
                 "image": image_pin, "parent_pid": os.getpid(), "nonce": args.nonce})
        row = lc.child([str(image), case, str(project), args.nonce, str(os.getpid())], project, env, 10, work / "raw", case)
        lc.require(row["stderr"]["pin"]["size"] == 0, "case_stderr")
        lines = Path(row["stdout"]["path"]).read_text().splitlines()
        lc.require(len(lines) == 1, "case_output_count")
        observed = json.loads(lines[0])
        lc.require(observed["status"] == "PASS" and observed["case"] == case and observed["pid"] == row["pid"] and
                   observed["parent_pid"] == os.getpid() and observed["nonce"] == args.nonce, "case_binding")
        lc.require(observed["B_outcome"] == 0 and 0 < observed["B_elapsed_ns"] <= 1000000000 and
                   observed["runtime_free"] == observed["matching_reply_free"] == observed["owned_endpoints_absent"] ==
                   observed["SIGPIPE_default"] == 1, "healthy_progress_cleanup_oracle")
        if case == "S01":
            lc.require(observed["A_pending_before"] == observed["A_pending_after"] == observed["A_completed_reply"] == 1 and
                       observed["A_hard_expired"] == 0 and observed["B_start_ns"] >= observed["A_ready_ns"] and
                       observed["B_end_ns"] < observed["A_newline_ns"] <= observed["A_close_begin_ns"] <= observed["A_closed_ns"] and
                       0 < observed["A_close_begin_ns"] - observed["A_ready_ns"] < 2000000000, "slow_client_progress_oracle")
        else:
            lc.require(observed["A_ready_ns"] == observed["A_close_begin_ns"] == 0, "healthy_case_isolation")
        lc.require({name: lc.identity(project / name) for name in fixture} == fixture, "fixture_mutated")
        row.update(observation=observed, fixture=fixture, image=image_pin, nonce=args.nonce,
                   cleanup="own socket thread joined before Runtime free; own endpoints absent; matching free; child wait/reap")
        lc.write(work / "results" / (case + ".json"), row)
        rows.append(row)
    lc.require(len(rows) == len(args.select) and len(rows) > 0, "zero_result")
    lc.require(lc.identity(qualified["library"]) == receipt["library"]["pin"], "library_after_drift")
    result = {"status": "PASS", "actual_cases": len(rows), "selected": args.select, "ignored": 0, "filtered": 0, "UNRUN": 0,
              "Rust_Core_builds": 0, "normal_archive_reuse": True, "new_C11_links": 1, "internal_auth_read_position": "UNOBSERVED",
              "Windows_Linux_GUI_AX_SEC_main_release_full_MCP03": "UNRUN", "nonce": args.nonce, "parent_pid": os.getpid(),
              "image": image_pin, "case_results": rows}
    lc.write(work / "RESULT.json", result)
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", required=True, type=Path)
    parser.add_argument("--receipt-sha256", required=True)
    parser.add_argument("--compiled-source-inventory-sha256", required=True)
    parser.add_argument("--source-inventory-sha256", required=True)
    parser.add_argument("--validator-sha256", required=True)
    parser.add_argument("--main-tree", required=True)
    parser.add_argument("--nonce", required=True)
    parser.add_argument("--work-root", type=Path, required=True)
    parser.add_argument("--select", nargs="*", required=True)
    parser.add_argument("--guards-only", action="store_true")
    args = parser.parse_args()
    try:
        lc = lifecycle_validator(Path(__file__).with_name("test_session_lifecycle.py"), args.validator_sha256)
        lc.require(lc.identity(args.receipt)["sha256"] == args.receipt_sha256, "receipt_hash")
        receipt = lc.load(args.receipt)
        qualified = validate(lc, receipt, args)
        if args.guards_only:
            result = {"status": "EXPECTED_REFUSAL", "guards": admission_guards(lc, receipt, args), "compiler_product_children": 0}
        elif sys.platform != "darwin" or platform.machine() != "arm64":
            print(json.dumps({"status": "SKIP", "prerequisite": "Darwin arm64 / own Unix Session / pthread C11 SDK", "actual_cases": 0}))
            return 77
        else:
            result = actual(lc, receipt, args, qualified)
        print(json.dumps({k: v for k, v in result.items() if k != "case_results"}, sort_keys=True))
        return 0
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(json.dumps({"status": "ERROR", "code": getattr(error, "code", type(error).__name__),
                          "detail": str(error), "zero_or_unrun_not_PASS": True}, sort_keys=True))
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
