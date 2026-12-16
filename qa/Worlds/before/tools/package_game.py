"""Bundle only the release binary, registered game assets, shaders, guide and licences."""
import csv, hashlib, os, pathlib, shutil, zipfile
root=pathlib.Path(__file__).resolve().parents[1]
exp=pathlib.Path(os.environ["LOCALAPPDATA"])/"UNFOUND-Expansion"
target=pathlib.Path(os.environ.get("CARGO_TARGET_DIR",str(exp/"target")))
out=exp/"Play"
out.mkdir(parents=True,exist_ok=True)
manifest=root/"assets/ASSET_MANIFEST.csv"
paths=[root/"OYUN.md", root/"DEMO.cmd",root/"CREDITS.md",manifest]
paths.extend(sorted((root/"shaders").glob("*.wgsl")))
with manifest.open(encoding="utf-8") as f:
    for asset in csv.DictReader(f):
        p=root/asset["path"]
        if not p.is_relative_to(root/"assets") or hashlib.sha256(p.read_bytes()).hexdigest()!=asset["sha256"]:
            raise ValueError(p)
        paths.append(p)
for src in paths:
    dest=out/src.relative_to(root)
    dest.parent.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(src,dest)
exe=target/"release/unfound.exe"
shutil.copyfile(exe,out/"UNFOUND.exe")
with zipfile.ZipFile(exp/"UNFOUND-Windows.zip","w",compression=zipfile.ZIP_DEFLATED,compresslevel=2) as archive:
    for p in [out/"UNFOUND.exe",*(out/path.relative_to(root) for path in paths)]:
        archive.write(p,"UNFOUND/"+p.relative_to(out).as_posix())
print(out/"UNFOUND.exe")
