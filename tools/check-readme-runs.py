#!/usr/bin/env python3
"""Check the run and job ids the README cites against GitHub (ROADMAP row 30).

Usage: python tools/check-readme-runs.py [README.md]   (needs the `gh` CLI, authenticated)

Three checks; each prints one line, and the script exits 1 if any fails:
  1. every `run <id>` in the README exists in ThinkersJournal/dirty-ranges, and where the same clause (up to the
     next `;`, `)`, " and " or full stop) names a commit as "at `<sha>`", the run's head SHA starts with it;
  2. every `job <id>` in the README exists, and (for the pairs in JOB_RUN) belongs to the run listed there;
  3. the "Re-read" claims in CHECKS: the README text still matches, every job of that run and attempt is
     `success`, and where the README states a job count it equals the number of jobs GitHub lists.
A number the README states and this script does not list is NOT checked; the script prints how many it read.
"""
import json
import re
import subprocess
import sys

REPO = "ThinkersJournal/dirty-ranges"
# (run id, attempt, regex the README must match; group 1, when present, is the job count the README states)
CHECKS = [
    (51471498301, 2, r"run 51471498301, attempt 2: (\d+) jobs, \1 success"),
    (51471497664, None, r"run 51471497664: FreeBSD, OpenBSD and NetBSD (\d+) of \1 success"),
    (51772060838, None, r"run 51772060838: AddressSanitizer success"),
    (51899938286, None, r"run 51899938286: 7 test executables, 118 tests, 0 failed"),
]
# job id -> the run the README puts it in
JOB_RUN = {
    117838534836: 39182659564,
    160460878821: 51471498301,
    160754713963: 51992801481,
    118179352523: 39287647738,
    121086781674: 40165909272,
    160460836739: 51899938286,
}
_cache = {}


def gh(path):
    if path not in _cache:
        p = subprocess.run(["gh", "api", path], capture_output=True, text=True)
        _cache[path] = json.loads(p.stdout) if p.returncode == 0 else None
    return _cache[path]


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "README.md"
    flat = " ".join(open(path, encoding="utf-8").read().split())
    bad = []
    n = 0
    for m in re.finditer(r"\brun (\d{8,})", flat):
        rid = int(m.group(1))
        n += 1
        r = gh(f"repos/{REPO}/actions/runs/{rid}")
        if r is None:
            bad.append(f"run {rid}: not found")
            continue
        clause = re.split(r"[;)]|\. | and ", flat[m.end():m.end() + 120])[0]
        sha = re.search(r"\bat `([0-9a-f]{7,40})`", clause)
        if sha and not r["head_sha"].startswith(sha.group(1)):
            bad.append(f"run {rid}: README says at {sha.group(1)}, GitHub head_sha {r['head_sha'][:7]}")
    print(f"check 1: {n} run mentions read")
    jobs = sorted(set(int(x) for x in re.findall(r"\bjobs? (\d{9,})", flat)))
    for jid in jobs:
        j = gh(f"repos/{REPO}/actions/jobs/{jid}")
        if j is None:
            bad.append(f"job {jid}: not found")
        elif jid in JOB_RUN:
            if j["run_id"] != JOB_RUN[jid]:
                bad.append(f"job {jid}: belongs to run {j['run_id']}, expected {JOB_RUN[jid]}")
            if not re.search(rf"run {JOB_RUN[jid]}\b.{{0,250}}?\bjobs? {jid}\b", flat):
                bad.append(f"job {jid}: README does not put it within 250 characters after run {JOB_RUN[jid]}")
    print(f"check 2: {len(jobs)} job ids read, {sum(1 for j in jobs if j in JOB_RUN)} tied to a run")
    for rid, attempt, rx in CHECKS:
        m = re.search(rx, flat)
        if not m:
            bad.append(f"README no longer matches: {rx}")
            continue
        stated = int(m.group(1)) if m.groups() else None
        base = f"repos/{REPO}/actions/runs/{rid}" + (f"/attempts/{attempt}" if attempt else "")
        d = gh(base + "/jobs?per_page=100")
        if d is None:
            bad.append(f"{base}: jobs not readable")
            continue
        js = d["jobs"]
        ok = [x for x in js if x["conclusion"] == "success"]
        if len(ok) != len(js):
            bad.append(f"run {rid}: {len(js) - len(ok)} of {len(js)} jobs are not success; README says success")
        if stated is not None and stated != len(js):
            bad.append(f"run {rid}: README says {stated} jobs, GitHub has {len(js)}")
    print(f"check 3: {len(CHECKS)} Re-read claims compared with the jobs lists")
    for b in bad:
        print("FAIL", b)
    print("RESULT", "FAIL" if bad else "OK")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
