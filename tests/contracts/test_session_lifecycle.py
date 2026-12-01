"""Receipt-bound external normal C ABI lifecycle runner (stdlib only).

Explicit entrypoint, not implicit unittest discovery. The caller supplies one
SHA-pinned receipt, source-inventory SHA, main tree, own work root and nonce.
`--guards-only` qualifies six inert refusals without a compiler/product child.
Actual mode builds one C11 caller and runs selected N01/N02/N03 once each.
Darwin/arm64 is the named native prerequisite; missing evidence is an error.
A PASS observes external free return, terminal connection and own path absence.
It does not prove internal accept/read/dispatch or a causal free-to-peer-close.
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import signal
import stat
import subprocess
import sys
import time

CASES = ("N01", "N02", "N03")
FIXTURE = b"% normal C ABI lifecycle\n\\documentclass{article}\n\\begin{document}lifecycle\\end{document}\n"


class Refusal(ValueError):
    def __init__(self, code: str):
        super().__init__(code)
        self.code = code


def require(condition: bool, code: str) -> None:
    if not condition:
        raise Refusal(code)


def read_identity(path: Path, limit=None):
    try:
        before = path.lstat()
        require(stat.S_ISREG(before.st_mode) and not
                (getattr(before, "st_file_attributes", 0) &
                 getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400)), "non_regular_input")
        # O_NOFOLLOW stays mandatory where the OS supplies it. The portable
        # retained-data reader also rejects Windows reparse nodes before open.
        fd = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_BINARY", 0))
        with os.fdopen(fd, "rb") as stream:
            opened = os.fstat(stream.fileno())
            same = lambda s: (s.st_dev, s.st_ino, s.st_uid, s.st_mode, s.st_nlink,
                              s.st_size, s.st_mtime_ns, s.st_ctime_ns)
            require((opened.st_dev, opened.st_ino, opened.st_size) ==
                    (before.st_dev, before.st_ino, before.st_size), "input_replaced")
            raw = None if limit is None else stream.read(limit + 1)
            require(raw is None or len(raw) <= limit, "receipt_quota")
            digest = hashlib.file_digest(stream, "sha256").hexdigest() if raw is None else hashlib.sha256(raw).hexdigest()
            after = os.fstat(stream.fileno())
        # Named-path and open-descriptor metadata are separate OS roles. Some
        # Windows stat fields differ between them; each role must stay unchanged.
        require(same(opened) == same(after) and same(before) == same(path.lstat()), "input_changed")
        return {"kind": "file", "mode": stat.S_IMODE(after.st_mode), "size": after.st_size, "sha256": digest}, raw
    except OSError as error:
        raise Refusal("missing_input") from error


def identity(path: Path) -> dict:
    return read_identity(path)[0]


def verified_receipt(path: Path, expected_sha: str):
    metadata, raw = read_identity(path, 1024 * 1024)
    require(metadata["sha256"] == expected_sha and len(raw) == metadata["size"], "receipt_hash")
    return json.loads(raw)


def validate_linker(clang: Path, record: dict):
    linker = checked(record)
    require(linker.resolve(strict=True) == (clang.parent / "ld").resolve(strict=True), "linker_selection")
    return linker


def checked(record: dict) -> Path:
    path = Path(record["path"])
    require(path.is_absolute(), "relative_input")
    require(identity(path) == record["pin"], "identity_mismatch")
    return path


def load(path: Path):
    return json.loads(path.read_text())


def write(path: Path, value) -> None:
    with path.open("x") as stream:
        json.dump(value, stream, indent=2, sort_keys=True)
        stream.write("\n")


def validate_normal_roles(build: dict, library_target: str, loader=None) -> None:
    """Metadata role guard only; no compiler/product execution or origin attestation."""
    if loader is None:
        loader = lambda row: load(checked(row))
    require(library_target == "aarch64-apple-darwin", "unqualified_normal_build")
    require(build["target"] == library_target, "unqualified_normal_build")
    artifacts = {"latexide_ffi": build["ffi_cargo_artifact"],
                 "latexide_core": build["core_cargo_artifact"]}
    witnessed_features = {}
    for row in build["compiler_witnesses"]:
        witness = loader(row)
        require(witness["exit"] == 0 and "--test" not in witness["actual_argv"] and
                witness["child_wait_reaped"] is True, "compiler_witness")
        argv = witness["actual_argv"]
        require(type(argv) is list and all(type(v) is str for v in argv), "compiler_witness")
        require("--crate-name" in argv and argv.index("--crate-name") + 1 < len(argv),
                "unqualified_normal_build")
        crate = argv[argv.index("--crate-name") + 1]
        require(crate in artifacts and crate not in witnessed_features, "unqualified_normal_build")
        features = set()
        for index, arg in enumerate(argv):
            if arg == "--cfg":
                require(index + 1 < len(argv), "unqualified_normal_build")
                value = argv[index + 1]
            elif arg.startswith("--cfg="):
                value = arg[len("--cfg="):]
            else:
                continue
            require(value != "test", "compiler_witness")
            if value.startswith("feature="):
                matched = re.fullmatch(r'feature="([^"\\]+)"', value)
                require(matched is not None, "unqualified_normal_build")
                features.add(matched.group(1))
        witnessed_features[crate] = features
    require(set(witnessed_features) == set(artifacts), "unqualified_normal_build")
    for crate, artifact in artifacts.items():
        require(artifact["target"]["name"] == crate and type(artifact["features"]) is list and all(type(v) is str for v in artifact["features"]) and len(artifact["features"]) == len(set(artifact["features"])), "unqualified_normal_build")
        require(artifact["profile"]["test"] is False and
                set(artifact["features"]) == witnessed_features[crate], "unqualified_normal_build")


def validate(receipt: dict, args) -> dict:
    require(bool(args.select) and len(args.select) == len(set(args.select)) and
            all(case in CASES for case in args.select), "zero_or_invalid_selection")
    require(receipt.get("schema") == "latexide.normal-session-lifecycle.v1", "receipt_schema")
    execution = receipt["execution"]
    require(execution["parent_pid"] == os.getppid() and
            execution["nonce"] == args.nonce and bool(re.fullmatch(r"[0-9a-f]{64}", args.nonce)) and
            execution["work_root"] == str(args.work_root), "parent_or_nonce_mismatch")
    require(receipt["library"]["role"] == "normal-ffi-staticlib" and
            receipt["library"]["cfg_test"] is False and
            receipt["library"]["target"] == "aarch64-apple-darwin", "wrong_library_role")
    source = receipt["source"]
    require(source["main_tree"] == args.main_tree and
            source["inventory"]["pin"]["sha256"] == args.source_inventory_sha256,
            "stale_source_or_main")
    library = checked(receipt["library"])
    inventory_path = checked(source["inventory"])
    entries = load(inventory_path)
    root = Path(source["root"])
    require(root.is_absolute() and root.resolve() == root and root.is_dir(), "source_root")
    require(len(entries) == source["count"] and len(entries) > 0, "source_count")
    for rel, pin in entries.items():
        require(not Path(rel).is_absolute() and ".." not in Path(rel).parts, "source_path")
        require(identity(root / rel) == pin, "stale_source_bytes")
    actual_paths = {str(p.relative_to(root)) for p in root.rglob("*") if p.is_file() or p.is_symlink()}
    require(actual_paths == set(entries), "source_set")
    header = checked(receipt["header"])
    consumer = checked(receipt["consumer"])
    require(header == root / "include/latexide_core.h" and consumer == root / "tests/ffi_session_lifecycle.c" and
            Path(__file__).resolve() == root / "tests/contracts/test_session_lifecycle.py", "source_entrypoint")
    build = load(checked(receipt["normal_build"]))
    require(build["cfg_test"] is False and build["cargo_exit"] == 0 and
            build["source_inventory_sha256"] == args.source_inventory_sha256 and
            build["ffi_archive"]["pin"] == receipt["library"]["pin"] and
            build["ffi_archive"]["path"] == str(library) and build["core_normal"]["cfg_test"] is False,
            "unqualified_normal_build")
    checked(build["core_normal"])
    validate_normal_roles(build, receipt["library"]["target"])
    clang = checked(receipt["compiler"])
    validate_linker(clang, receipt["linker"])
    sdk_rows = load(checked(receipt["sdk_closure"]))
    for path, pin in sdk_rows.items():
        require(identity(Path(path)) == pin, "SDK_dependency_mismatch")
    parent = args.work_root.parent
    metadata = parent.lstat()
    require(parent.resolve() == parent and stat.S_ISDIR(metadata.st_mode) and
            metadata.st_uid == os.geteuid() and stat.S_IMODE(metadata.st_mode) == 0o700 and
            args.work_root.name == "run-" + args.nonce and not args.work_root.exists(), "own_work_root")
    return {"root": root, "header": header, "consumer": consumer, "library": library,
            "clang": clang, "sdk_rows": sdk_rows}


def inert_guards(receipt: dict, args) -> list:
    rows = []
    for name, code in (("missinglibrary", "missing_input"), ("wronghash", "identity_mismatch"),
                       ("cfgtruewrongrole", "wrong_library_role"), ("stalemain_source", "stale_source_or_main"),
                       ("wrongparent_nonce", "parent_or_nonce_mismatch"), ("zero_selection", "zero_or_invalid_selection")):
        modified = copy.deepcopy(receipt)
        options = copy.copy(args)
        if name == "missinglibrary":
            modified["library"]["path"] = str(args.work_root / "missing-library.a")
        elif name == "wronghash":
            original = modified["library"]["pin"]["sha256"]
            modified["library"]["pin"]["sha256"] = ("1" if original[0] == "0" else "0") + original[1:]
        elif name == "cfgtruewrongrole":
            modified["library"].update(role="cfgtrue-unit-image", cfg_test=True)
        elif name == "stalemain_source":
            modified["source"]["main_tree"] = "0" * 40
        elif name == "wrongparent_nonce":
            modified["execution"].update(parent_pid=-1, nonce="0" * 64)
        else:
            options.select = []
        try:
            validate(modified, options)
        except Refusal as error:
            require(error.code == code, "unexpected_guard_refusal")
            rows.append({"guard": name, "status": "EXPECTED_REFUSAL", "code": code, "product_children": 0})
        else:
            raise Refusal("guard_admitted_invalid_evidence")
    return rows


def child(argv: list[str], cwd: Path, env: dict, seconds: int, raw: Path, label: str) -> dict:
    start = time.time_ns()
    with (raw / (label + ".stdout")).open("xb") as stdout, (raw / (label + ".stderr")).open("xb") as stderr:
        process = subprocess.Popen(argv, cwd=cwd, env=env, stdout=stdout, stderr=stderr, start_new_session=True)
        timed_out = False
        try:
            exit_code = process.wait(timeout=seconds)
        except subprocess.TimeoutExpired:
            timed_out = True
            os.killpg(process.pid, signal.SIGKILL)
            exit_code = process.wait()
    row = {"argv": argv, "cwd": str(cwd), "parent_pid": os.getpid(), "pid": process.pid,
           "start_ns": start, "end_ns": time.time_ns(), "exit": exit_code, "timeout": timed_out,
           "wait_reaped": True, "stdout": {"path": str(raw / (label + ".stdout")), "pin": identity(raw / (label + ".stdout"))},
           "stderr": {"path": str(raw / (label + ".stderr")), "pin": identity(raw / (label + ".stderr"))}}
    write(raw / (label + ".json"), row)
    require(not timed_out and exit_code == 0, "child_timeout" if timed_out else "child_failed")
    return row


def actual(receipt: dict, args, qualified: dict) -> dict:
    work = args.work_root
    work.mkdir(mode=0o700)
    for name in ("raw", "fixtures", "tmp", "cache", "results"):
        (work / name).mkdir(mode=0o700)
    write(work / "receipt-copy.json", receipt)
    write(work / "plan.json", {"parent_pid": os.getpid(), "nonce": args.nonce, "selection": args.select,
                               "receipt_sha256": args.receipt_sha256, "fixture_sha256": hashlib.sha256(FIXTURE).hexdigest()})
    image, depfile, linkmap = (work / name for name in ("ffi_session_lifecycle", "caller.d", "caller.linkmap"))
    sdk = receipt["host_sdk"]
    xcode_bin = str(qualified["clang"].parent)
    env = {"PATH": xcode_bin + ":/usr/bin:/bin", "LANG": "C", "LC_ALL": "C",
           "TMPDIR": str(work / "tmp"), "TMP": str(work / "tmp"), "TEMP": str(work / "tmp"),
           "CLANG_MODULE_CACHE_PATH": str(work / "cache")}
    argv = [str(qualified["clang"]), "-std=c11", "-Wall", "-Wextra", "-Werror", "-arch", "arm64",
            "-B" + xcode_bin, "-isysroot", sdk, "-mmacosx-version-min=14.0", "-fvisibility=hidden",
            "-save-temps=obj", "-MD", "-MF", str(depfile), "-v", "-I", str(qualified["header"].parent),
            str(qualified["consumer"]), "-Xlinker", "-force_load", "-Xlinker", str(qualified["library"]),
            "-liconv", "-lSystem", "-lc", "-lm", "-Wl,-map," + str(linkmap), "-o", str(image)]
    compile_row = child(argv, work, env, 60, work / "raw", "C-compile-01")
    os.chmod(image, 0o700)
    allowed = {str(qualified["consumer"]): receipt["consumer"]["pin"],
               str(qualified["header"]): receipt["header"]["pin"], **qualified["sdk_rows"]}
    deps = shlex.split(depfile.read_text().replace("\\\n", " "))[1:]
    require(bool(deps), "zero_C_dependencies")
    for path in deps:
        require(path in allowed, "unknown_C_dependency")
        require(identity(Path(path)) == allowed[path], "C_dependency_drift")
    image_pin = identity(image)
    write(work / "C-compiled-binding.json", {"image": {"path": str(image), "pin": image_pin}, "compile": compile_row,
          "library": receipt["library"], "header": receipt["header"], "consumer": receipt["consumer"],
          "source": receipt["source"], "dependency_count": len(deps), "dependencies": {p: allowed[p] for p in deps},
          "depfile": identity(depfile), "linkmap": identity(linkmap), "nonce": args.nonce})
    rows = []
    for case in args.select:
        require(identity(image) == image_pin and identity(qualified["library"]) == receipt["library"]["pin"], "image_or_library_drift")
        project = work / "fixtures" / (case + "-" + args.nonce)
        project.mkdir(mode=0o700)
        (project / "main.tex").write_bytes(FIXTURE)
        fixture_pin = identity(project / "main.tex")
        write(work / "results" / (case + "-before.json"), {"project": str(project), "fixture": fixture_pin,
              "nonce": args.nonce, "runner_pid": os.getpid(), "caller_image": image_pin})
        row = child([str(image), case, str(project), args.nonce, str(os.getpid())], project, env, 10, work / "raw", case)
        require(row["stderr"]["pin"]["size"] == 0, "case_stderr")
        lines = Path(row["stdout"]["path"]).read_text().splitlines()
        require(len(lines) == 1, "case_output_count")
        observed = json.loads(lines[0])
        require(observed["case"] == case and observed["status"] == "PASS" and observed["pid"] == row["pid"] and
                observed["parent_pid"] == os.getpid() and observed["nonce"] == args.nonce, "case_binding")
        for key in ("runtime_new", "runtime_free", "matching_reply_free", "own_client_closed", "descriptor_absent", "socket_absent", "sigpipe_default"):
            require(observed[key] == 1, "case_oracle_" + key)
        require(observed["cabi_calls_after_free"] == 0 and observed["terminal"] in ("EOF", "REFUSED") and
                observed["authenticated_roundtrip"] == int(case == "N03") and
                observed["partial_bytes"] == (12 if case == "N02" else 0), "case_oracle")
        require(identity(project / "main.tex") == fixture_pin, "fixture_mutated")
        row.update(observation=observed, fixture=fixture_pin, nonce=args.nonce, image=image_pin,
                   cleanup="own C client closed; normal Runtime free returned; owned descriptor/socket absent; child wait/reaped")
        write(work / "results" / (case + ".json"), row)
        rows.append(row)
    require(identity(qualified["library"]) == receipt["library"]["pin"], "library_after_drift")
    result = {"status": "PASS", "actual_cases": len(rows), "selected": args.select, "ignored": 0, "filtered": 0, "UNRUN": 0,
              "normal_cfgfalse_external_CABI": True, "internal_accept_read_dispatch": "UNOBSERVED",
              "free_causes_peer_close": "NOT_CLAIMED", "Windows_Linux_native_GUI_main_release_SEC": "UNRUN",
              "nonce": args.nonce, "parent_pid": os.getpid(), "image": image_pin, "case_results": rows}
    write(work / "RESULT.json", result)
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--receipt-sha256", required=True)
    parser.add_argument("--source-inventory-sha256", required=True)
    parser.add_argument("--main-tree", required=True)
    parser.add_argument("--nonce", required=True)
    parser.add_argument("--work-root", type=Path, required=True)
    parser.add_argument("--select", nargs="*", required=True)
    parser.add_argument("--guards-only", action="store_true")
    args = parser.parse_args()
    os.umask(0o077)
    try:
        receipt = verified_receipt(args.receipt, args.receipt_sha256)
        qualified = validate(receipt, args)
        if args.guards_only:
            result = {"status": "EXPECTED_REFUSAL", "inert_guards": inert_guards(receipt, args), "product_children": 0}
        elif sys.platform != "darwin" or platform.machine() != "arm64":
            result = {"status": "SKIP", "prerequisite": "Darwin arm64 normal Session C11 runner", "actual_cases": 0}
            print(json.dumps(result, sort_keys=True))
            return 77
        else:
            result = actual(receipt, args, qualified)
        print(json.dumps({k: v for k, v in result.items() if k != "case_results"}, sort_keys=True))
        return 0
    except (Refusal, OSError, KeyError, ValueError) as error:
        print(json.dumps({"status": "ERROR", "code": error.code if isinstance(error, Refusal) else type(error).__name__,
                          "detail": str(error), "actual_cases_not_implicitly_PASS": True}, sort_keys=True))
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
