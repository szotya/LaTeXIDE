#!/usr/bin/env python3
"""Required P18 execution coverage and fresh compiler PDF validation."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import unicodedata

ROOT = Path(__file__).resolve().parents[2]
REQUIRED = ["os_subprocess_boundary_probe", "review_focus_r2",
            "security_service::execution::tests::compiler_adapter_real_tex_offline",
            "security_service::generation::tex_tests::generation_real_tex_offline"]


BASE_ENV = ("LATEXIDE_P18_PHASE2_ROOT", "LATEXIDE_P18_PHASE3_ROOT",
            "LATEXIDE_P18_TEX_PREFIX", "LATEXIDE_P18_TEX_RUN")
DERIVED_ENV = ("LATEXIDE_P18_SOURCE_SHA256", "LATEXIDE_P18_FIXTURE_NONCE",
               "LATEXIDE_P18_PROVISION_SHA256", "LATEXIDE_P18_VERIFICATION_RUN_ID")
FIXTURE_ENV = BASE_ENV + DERIVED_ENV
IDENTITY_SCHEMA = "p18-per-image-method-v1"
IDENTITY_FIELDS = ("schema", "phase", "image_role", "method_role", "method_id",
                   "source_sha256", "verification_run_id", "fixture_nonce",
                   "provision_sha256", "rust_pid", "rust_parent_pid",
                   "binary_path", "run_path", "run_label", "tex_prefix")
METHOD_ROLES = {2: "execution", 3: "generation"}
IMAGE_METHODS = {
    "core-unit": {"target": "latexide_core", "source": "crates/latexide-core/src/lib.rs",
                  "methods": {2: "services::security::execution::tests::compiler_adapter_real_tex_offline",
                              3: "services::security::generation::tex_tests::generation_real_tex_offline"}},
    "security-policy": {"target": "security_policy_contract", "source": "crates/latexide-core/tests/security_policy_contract.rs",
                        "methods": {2: REQUIRED[2], 3: REQUIRED[3]}},
}
CORE_REQUIRED = list(IMAGE_METHODS["core-unit"]["methods"].values())


def require(value, message):
    if not value: raise ValueError(message)


def _canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def file_binding(path):
    path = Path(path); before = path.lstat()
    require(stat.S_ISREG(before.st_mode) and not path.is_symlink(), "P18 regular file required")
    value = sha(path); after = path.lstat()
    require((before.st_dev, before.st_ino, before.st_size, before.st_mode) ==
            (after.st_dev, after.st_ino, after.st_size, after.st_mode), "P18 file changed while hashing")
    return {"path": str(path.resolve()), "sha256": value, "bytes": before.st_size,
            "mode": stat.S_IMODE(before.st_mode), "device": before.st_dev,
            "inode": before.st_ino, "uid": before.st_uid, "kind": "file"}


def fixture_contract():
    return {"schema": IDENTITY_SCHEMA, "fields": list(IDENTITY_FIELDS),
            "image_methods": IMAGE_METHODS, "method_roles": METHOD_ROLES}


def cargo_environment(env, context, command):
    """Trusted pre-dispatch provisioning from the source/nonce/tool caller context."""
    selected = {key: env[key] for key in FIXTURE_ENV if key in env}
    if not selected: return {}
    require(all(key in selected for key in BASE_ENV) and
            all(type(selected[key]) is str for key in selected), "Partial P18 invocation environment")
    require(re.fullmatch(r"[a-zA-Z0-9-]+", selected[BASE_ENV[3]]) is not None, "Invalid P18 run label")
    require(re.fullmatch(r"[0-9a-f]{64}", context["source_sha256"]) is not None and
            re.fullmatch(r"[0-9a-f]{32}", context["verification_run_id"]) is not None,
            "P18 source/run nonce role mismatch")
    provision = validate_toolchain(selected[BASE_ENV[2]])
    identity = {"contract": fixture_contract(), "environment": {key: selected[key] for key in BASE_ENV},
                "source_sha256": context["source_sha256"], "verification_run_id": context["verification_run_id"],
                "tool": context["tool"], "command": list(command), "provision_sha256": provision}
    derived = {DERIVED_ENV[0]: context["source_sha256"],
               DERIVED_ENV[1]: hashlib.sha256(_canonical(identity)).hexdigest(),
               DERIVED_ENV[2]: provision, DERIVED_ENV[3]: context["verification_run_id"]}
    supplied = set(selected) & set(DERIVED_ENV)
    require(not supplied or supplied == set(DERIVED_ENV), "Partial P18 derived context")
    require(not supplied or all(selected[key] == value for key, value in derived.items()),
            "P18 caller source/nonce/provision context changed")
    return {**{key: selected[key] for key in BASE_ENV}, **derived}


def fixture_run(root, label, image_role, phase):
    require(image_role in IMAGE_METHODS and type(phase) is int and phase in METHOD_ROLES,
            "Unknown P18 image/method role")
    require(type(label) is str and re.fullmatch(r"[a-zA-Z0-9-]+", label) is not None,
            "Invalid P18 run label")
    return Path(root) / "artifacts" / (label + "-" + image_role + "-" + METHOD_ROLES[phase])


def image_roles(root, images, binder=file_binding):
    root = Path(root).resolve(); result = {}
    for image in images:
        matches = [(role, spec) for role, spec in IMAGE_METHODS.items() if image["target"] == spec["target"]]
        if not matches: continue
        role, spec = matches[0]
        require(role not in result and Path(image["src_path"]).resolve() == root / spec["source"]
                and image["fresh"] is False, "P18 wrong/duplicate/stale source image role")
        actual = binder(image["binary"]["path"])
        require(actual == image["binary"] and actual["mode"] & 0o111
                and Path(actual["path"]).is_relative_to((root / "target").resolve(strict=True)), "P18 image binding changed")
        result[role] = image
    require(len({(x["binary"]["device"], x["binary"]["inode"]) for x in result.values()}) == len(result),
            "P18 image roles reused one physical image")
    return result


def cargo_images(root, text):
    images = []
    for line in text.splitlines():
        try: item = json.loads(line)
        except ValueError: continue
        if not isinstance(item, dict) or item.get("reason") != "compiler-artifact" or not item.get("executable") or item.get("profile", {}).get("test") is not True: continue
        images.append({"target": item["target"]["name"], "src_path": item["target"]["src_path"],
                       "fresh": item.get("fresh"), "binary": file_binding(item["executable"])})
    roles = image_roles(root, images)
    require(set(roles) == set(IMAGE_METHODS), "Missing actual P18 Cargo image role")
    return list(roles.values())


def validate_workspace_log(text):
    outcomes = {role: [] for role in IMAGE_METHODS}; role = None
    for line in text.splitlines():
        if re.match(r"^\s*(Running |Doc-tests )", line):
            role = ("core-unit" if re.match(r"^\s*Running unittests src/lib\.rs \([^\r\n]*[/\\]latexide_core-[0-9a-z]+\)", line)
                    else "security-policy" if re.match(r"^\s*Running tests/security_policy_contract\.rs \(", line) else None)
        match = re.match(r"^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)(?:,.*)?$", line)
        if role is not None and match: outcomes[role].append(match.groups())
    for role, rows in outcomes.items():
        required = CORE_REQUIRED if role == "core-unit" else REQUIRED
        ids = [name for name, _ in rows]
        require(rows and all(state == "ok" for _, state in rows) and
                all(ids.count(name) == 1 for name in required) and "p18_os_probe_child" not in ids,
                "Required P18 case missing, duplicated, skipped, failed or private helper counted as test")
    return CORE_REQUIRED + REQUIRED


def validate_fixture_runs(root, env, raw, ids, images, *, cargo_parent=None,
                          child_pid=None, driver_pid=None, binder=file_binding):
    selected = {key: env[key] for key in FIXTURE_ENV if key in env}
    require(set(selected) == set(FIXTURE_ENV), "Partial P18 invocation environment")
    for key, length in [(DERIVED_ENV[0], 64), (DERIVED_ENV[1], 64), (DERIVED_ENV[2], 64), (DERIVED_ENV[3], 32)]:
        require(type(selected[key]) is str and re.fullmatch("[0-9a-f]{" + str(length) + "}", selected[key]) is not None,
                "P18 source/nonce/provision role mismatch")
    roles = image_roles(root, images, binder)
    if cargo_parent is not None:
        require(type(cargo_parent) is int and cargo_parent > 0 and set(roles) == set(IMAGE_METHODS),
                "Missing P18 Cargo parent/image witness")
        require(ids == validate_workspace_log(raw), "P18 Cargo selection changed")
    else:
        require(type(child_pid) is int and child_pid > 0 and type(driver_pid) is int and driver_pid > 0,
                "Missing P18 normal process/parent witness")
    required = {(role, phase): method for role in roles for phase, method in IMAGE_METHODS[role]["methods"].items()}
    known_tex = {method for spec in IMAGE_METHODS.values() for method in spec["methods"].values()}
    require(set(ids) & known_tex == set(required.values()), "Missing/foreign P18 image method selection")
    markers = re.findall(r"^P18_PHASE([23])_TEX_IDENTITY=([^\r\n]*)$", raw, re.M)
    paths = re.findall(r"^P18_PHASE([23])_TEX_ARTIFACTS=([^\r\n]+)$", raw, re.M)
    require(len(markers) == len(paths) == len(required), "Missing/stale P18 invocation proof")
    observations = {}; expected_paths = []; observed_pids = {}
    for phase_text, body in markers:
        fields = body.split("\t"); require(len(fields) == len(IDENTITY_FIELDS), "Malformed P18 identity field count")
        row = dict(zip(IDENTITY_FIELDS, fields)); phase = int(phase_text); role = row["image_role"]; key = (role, phase)
        require(key in required and key not in observations and row["schema"] == IDENTITY_SCHEMA
                and row["phase"] == phase_text and row["method_role"] == METHOD_ROLES[phase]
                and row["method_id"] == required[key], "Unknown/duplicate P18 image/method identity")
        run = fixture_run(selected[f"LATEXIDE_P18_PHASE{phase}_ROOT"], selected[BASE_ENV[3]], role, phase)
        for p in (run.parent.parent, run.parent, run): require(p.is_dir() and not p.is_symlink(), "P18 fixture directory changed")
        if os.name == "posix": require(stat.S_IMODE(run.stat().st_mode) == 0o700 and run.stat().st_uid == os.getuid(), "P18 private fixture owner/mode")
        require(row["source_sha256"] == selected[DERIVED_ENV[0]] and
                row["verification_run_id"] == selected[DERIVED_ENV[3]] and
                row["fixture_nonce"] == selected[DERIVED_ENV[1]] and
                row["provision_sha256"] == selected[DERIVED_ENV[2]] and
                row["run_label"] == selected[BASE_ENV[3]] and
                row["tex_prefix"] == str(Path(selected[BASE_ENV[2]]).resolve()) and
                row["run_path"] == str(run.resolve()) and
                row["binary_path"] == roles[role]["binary"]["path"], "P18 source/image/nonce/run/provision identity changed")
        for field in ("rust_pid", "rust_parent_pid"):
            require(re.fullmatch(r"[1-9][0-9]*", row[field]) is not None, "P18 process identity type")
        pid, parent = int(row["rust_pid"]), int(row["rust_parent_pid"])
        require(parent == cargo_parent if cargo_parent is not None else (pid == child_pid and parent == driver_pid),
                "P18 process/parent identity changed")
        require(pid != parent and (role not in observed_pids or observed_pids[role] == pid), "P18 process role reused")
        observed_pids[role] = pid
        identity = run / "RUN-IDENTITY.tsv"; before = binder(identity); contents = identity.read_bytes()
        require(len(contents) <= 16384 and contents == (body + "\n").encode() and
                hashlib.sha256(contents).hexdigest() == before["sha256"] and len(contents) == before["bytes"]
                and before["mode"] == 0o600 and binder(identity) == before, "P18 identity file changed")
        observations[key] = {"image_role": role, "phase": phase, "method_id": required[key],
                             "run": str(run.resolve()), "identity": row, "identity_file": before,
                             "identity_raw": contents.decode('utf-8'),
                             "image": roles[role]["binary"]}
        expected_paths.append((phase_text, str(run.resolve())))
    require(set(observations) == set(required) and sorted(paths) == sorted(expected_paths),
            "Missing/foreign P18 artifact path marker")
    require(len(set(observed_pids.values())) == len(observed_pids), "P18 image roles shared one process")
    return observations


def validate_pdf_record(data, phase):
    if type(data.get("pages")) is not int or data["pages"] != 1 or not isinstance(data.get("text"), str):
        raise ValueError("Expected exactly one parsed PDF page")
    text = unicodedata.normalize("NFC", data["text"])
    if any(s not in text for s in (f"P18 Phase{phase}", "Árvíztűrő tükörfúrógép", "Második fájl")) or not re.search(r"A képlet száma:\s*\(1\)", text):
        raise ValueError("PDF text or resolved reference differs")


def validate_render_pair(a, b):
    first, second = Path(a).read_bytes(), Path(b).read_bytes()
    if not first or first != second: raise ValueError("Control/protected PDF render differs or is empty")


def sha(path):
    with Path(path).open("rb") as stream: return hashlib.file_digest(stream, "sha256").hexdigest()


def toolchain_state(prefix):
    prefix = Path(prefix).resolve(strict=True)
    files, links = {}, {}
    for path in sorted(prefix.rglob("*")):
        name = path.relative_to(prefix).as_posix()
        if path.is_symlink():
            if not path.resolve(strict=False).is_relative_to(prefix): raise ValueError("TeX symlink escaped its private prefix")
            links[name] = os.readlink(path)
        elif path.is_file(): files[name] = {"sha256": sha(path), "mode": path.stat().st_mode & 0o7777}
    if not files: raise ValueError("Empty TeX fixture")
    return {"files": files, "links": links}


def validate_toolchain(prefix):
    prefix = Path(prefix).resolve(strict=True)
    receipt = prefix.parent / "provision.json"
    data = json.loads(receipt.read_text(encoding="utf-8"))
    if data.get("schema") != 1 or data.get("prefix") != str(prefix) or data.get("toolchain") != toolchain_state(prefix):
        raise ValueError("Provisioned TeX fixture changed or belongs to another prefix")
    return sha(receipt)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--rust-log", type=Path, required=True)
    parser.add_argument("--result", type=Path, required=True)
    args = parser.parse_args()
    env = os.environ;toolchain_receipt = validate_toolchain(env["LATEXIDE_P18_TEX_PREFIX"])
    require(toolchain_receipt == env["LATEXIDE_P18_PROVISION_SHA256"], "P18 PDF provision changed")
    raw = args.rust_log.read_text(encoding="utf-8", errors="strict");cases = validate_workspace_log(raw)
    parent_text = env["LATEXIDE_P18_CARGO_PID"]
    require(re.fullmatch(r"[1-9][0-9]*", parent_text) is not None, "P18 PDF Cargo parent witness missing")
    images = cargo_images(ROOT, raw)
    runs = validate_fixture_runs(ROOT, env, raw, cases, images, cargo_parent=int(parent_text))
    require(len(runs) == 4, "P18 PDF image/method role count")
    directory = args.result.parent / "p18-pdfs";directory.mkdir(mode=0o700, exist_ok=False)
    binary = directory / "pdf-check"
    subprocess.run(["xcrun", "swiftc", "-module-cache-path", str(directory / "module-cache"),
                    str(ROOT / "tests/contracts/P18PDFCheck.swift"), "-o", str(binary)], check=True)
    artifacts = [{"path": str(binary), "kind": "p18_pdf_checker"}];records = []
    for (image_role, phase), observed in sorted(runs.items()):
        run = Path(observed["run"]);renders = []
        for role in ("control", "protected"):
            pdf = run / (role if phase == 2 else role + "-generation") / "output/main.pdf"
            require(not pdf.is_symlink() and pdf.is_file(), "Fresh P18 compiler PDF missing")
            before = sha(pdf);png = directory / f"{image_role}-phase{phase}-{role}.png"
            result = subprocess.run([str(binary), str(pdf), str(png)], check=True, capture_output=True, text=True)
            data = json.loads(result.stdout);validate_pdf_record(data, phase)
            require(sha(pdf) == before, "PDF changed during parser/render validation")
            record = {"image_role": image_role, "phase": phase, "role": role,
                      "method_id": observed["method_id"], "image": observed["image"],
                      "identity": observed["identity"], "identity_file": observed["identity_file"],
                      "identity_raw": observed["identity_raw"],
                      "pdf_sha256": before, "render_sha256": sha(png), "pages": data["pages"]}
            copy = directory / f"{image_role}-phase{phase}-{role}.pdf"
            with copy.open("xb") as output:output.write(pdf.read_bytes())
            require(sha(copy) == before, "PDF changed during evidence capture")
            records.append(record);renders.append(png)
            artifacts.extend([{"path": str(copy), "kind": "p18_compiler_pdf"}, {"path": str(png), "kind": "p18_pdf_render"}])
        validate_render_pair(*renders)
    require(len(records) == 8, "P18 PDF validation observation count")
    receipt = directory / "validation.json"
    receipt.write_text(json.dumps({"cases": cases, "logical_TeX_methods": 2, "actual_image_method_roles": 4,
        "PDF_observations": 8, "source_sha256": env["LATEXIDE_P18_SOURCE_SHA256"],
        "Rust_verification_run_id": env["LATEXIDE_P18_VERIFICATION_RUN_ID"],
        "fixture_nonce": env["LATEXIDE_P18_FIXTURE_NONCE"], "Cargo_parent_pid": int(parent_text),
        "toolchain_receipt_sha256": toolchain_receipt, "rust_log_sha256": sha(args.rust_log), "pdfs": records}, indent=2) + "\n", encoding="utf-8")
    artifacts.append({"path": str(receipt), "kind": "p18_pdf_validation"})
    summary = {"schema": 1, "verification_run_id": env["P00_VERIFICATION_RUN_ID"], "suite": "p18-pdfs",
               "tests": 8, "passed": 8, "skipped": 0, "failures": 0, "errors": 0, "skipped_ids": [], "artifacts": artifacts}
    args.result.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"status": "passed", "required_named_cases": cases, "logical_TeX_methods": 2,
                      "actual_image_method_roles": 4, "PDF_observations": records}))


if __name__ == "__main__": main()
