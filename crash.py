"""Short reading of the newest crash reports of the game on a Mac: python3 crash.py OUT"""
import glob, json, os, sys
o = open(sys.argv[1], "w")
for f in sorted(glob.glob(os.path.expanduser("~/Library/Logs/DiagnosticReports/BeagleGame*.ips")), key=os.path.getmtime)[-3:]:
    h, b = open(f).read().split("\n", 1); j = json.loads(b)
    print("====", f, j.get("exception"), j.get("termination"), json.dumps(j.get("asi")), json.dumps(j.get("lastExceptionBacktrace"))[:1500], file=o)
    t = j["threads"][j.get("faultingThread", 0)]
    for x in t["frames"][:40]: print("  ", j["usedImages"][x["imageIndex"]].get("name"), x.get("symbol"), x.get("symbolLocation"), file=o)
