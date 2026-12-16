"""Import local English WAVs and the downloaded CC0/CC BY source packs. No network or synthesis."""
from pathlib import Path
import csv, hashlib, io, json, os, shutil, subprocess, wave, zipfile
import numpy as np
import soundfile as sf
from scipy.signal import resample_poly
from math import gcd

root = Path(__file__).resolve().parents[1]
exp = Path(os.environ["LOCALAPPDATA"]) / "UNFOUND-Expansion"
inbox = exp / "art_inbox/voice"
sources = exp / "SoundSources"
audio = root / "assets/audio"
manifest = root / "assets/ASSET_MANIFEST.csv"
for sub in ("lines", "sfx", "music"):
    (audio / sub).mkdir(parents=True, exist_ok=True)
with manifest.open(encoding="utf-8", newline="") as f:
    rows = list(csv.reader(f))
ids = {row[2]: row for row in rows[1:]}
cc0 = "https://creativecommons.org/publicdomain/zero/1.0/"
by = "https://creativecommons.org/licenses/by/3.0/"
def add(path, kind, src, author, license, link, url, notes):
    file = path.relative_to(root).as_posix()
    ids[file] = [kind + "_" + path.stem, kind, file, src, author, license, link, url,
                 "2026-12-14", hashlib.sha256(path.read_bytes()).hexdigest(), notes]

for p in sorted(inbox.glob("VL-*.wav")):
    if p.stem == "VL-006_alt_home" or (p.stem[3:].isdigit() and 1 <= int(p.stem[3:]) <= 76):
        dest = audio / "lines" / p.name
        shutil.copyfile(p, dest)
        add(dest, "voice", "Google AI Studio / user supplied", "UNFOUND / " + ("Sulafat" if p.stem == "VL-002" else "BoyCustom"),
            "Project-supplied", "", "", f"English. art_inbox/voice/{p.name}")
for speaker, names in [("001", ["Enceladus","Puck"]), ("002", ["Achernar","Vindemiatrix"])]:
    for i, name in enumerate(names, 1):
        p = inbox / f"audition/VL-{speaker}_{name}.wav"
        dest = audio / f"lines/VL-{speaker}_take{i:02d}.wav"
        shutil.copyfile(p, dest)
        add(dest, "voice", "Google AI Studio / user supplied", "UNFOUND / " + name,
            "Project-supplied", "", "", f"Archive only. art_inbox/voice/audition/{p.name}")

def effect(name, source, data, author, note, loop=False, license=cc0):
    path = audio / f"sfx/{name}.wav"
    x, rate = sf.read(data, dtype="float32", always_2d=True, frames=rate_limit(data) if loop else -1)
    x = x.mean(axis=1)
    factor = gcd(32000, rate)
    x = resample_poly(x, 32000 // factor, rate // factor)
    x -= x.mean()
    if loop:
        n = min(len(x)//8, 32000)
        weight = np.linspace(0, 1, n)
        x[-n:] = x[-n:] * (1 - weight) + x[:n] * weight
        x = x[n:]
    else:
        indices = np.where(abs(x) > np.max(abs(x)) * 0.009)[0]
        x = x[max(0, indices[0]-280):indices[-1]+2600]
        edge = min(140, len(x)//4)
        x[:edge] *= np.linspace(0, 1, edge)
        x[-edge:] *= np.linspace(1, 0, edge)
    x *= min(0.79 / np.max(abs(x)), 0.105 / np.sqrt(np.mean(x*x)))
    sf.write(path, x, 32000, subtype="PCM_16")
    url, _, *other = (sources / f"{source}.txt").read_text(encoding="utf-8").splitlines()
    add(path, "effect", "OpenGameArt", author, "CC0 1.0" if license==cc0 else "CC BY 3.0",
        license, url, note + ". Trimmed, levelled and resampled" + (", loop crossfade" if loop else ""))
def rate_limit(p):
    return sf.info(p).samplerate * 32

with zipfile.ZipFile(sources / "fx.zip") as z:
    for name in ("bell cant_open clang_glass clang_metal door_close door_creak_close door_creak_open door_open "
                 "drawer_close drawer_open floor_creak1 floor_creak2 floor_creak3 grind_stone lock switch_on "
                 "switch_off turn_page tap_water").split():
        effect(name.replace("creak1","creak_01").replace("creak2","creak_02").replace("creak3","creak_03"),
               "fx", io.BytesIO(z.read(name+".wav")), "laleksic", name+".wav")
with zipfile.ZipFile(sources / "steps.zip") as z:
    for mat, author in [("wood","swuing"), ("boots","swuing"), ("grass","swuing"), ("water","EminYILDIRIM and swuing"),
                        ("gravel","Ali_6868"),("metal","Eelke")]:
        rights = z.read(f"footsteps/{mat}/license.txt").decode().strip().replace("\n"," ")
        for i in range(4):
            key = f"footsteps/{mat}/{i}.ogg"
            effect(f"step_{mat}_{i:02d}", "step2", io.BytesIO(z.read(key)), "congusbongus / "+author, key + " " + rights, False, by)
for name in ("wind", "river", "birds", "rain", "clock"):
    p = sources / (name + (".ogg" if name in ("clock","rain") else ".wav"))
    effect(name, name if name in ("rain","clock") else "park", p, {"clock":"IgnasD","rain":"XeonFolf"} .get(name, "Thimras"),
           (sources / (p.name+".url.txt")).read_text().strip(), name!="clock")

collection = json.loads((sources / "chopin.json").read_bytes())
for name in ["nocturne","ballade"]:
    mp3 = sources / (name + ".mp3")
    sha = hashlib.sha1(mp3.read_bytes()).hexdigest()
    match = next(f for f in collection["files"] if f.get("sha1")==sha)
    dest = audio / f"music/{name}.wav"
    # Static gain only. Preserve tempo, dynamics, pitch and stereo image.
    raw = subprocess.check_output(["ffmpeg","-v","error","-i",str(mp3),"-vn","-ar","44100","-ac","2","-f","f32le","-"])
    x = np.frombuffer(raw, dtype="<f4").reshape(-1,2)
    gain = 0.96 / np.max(abs(x))
    print(match["name"], "seconds", len(x)/44100, "rms", round(float(gain*np.sqrt(np.mean(x*x))),4))
    with wave.open(str(dest),"wb") as out:
        out.setparams((2,2,44100,0,"NONE","not compressed"))
        for chunk in np.array_split(x, 32):
            out.writeframes((chunk * (32767*gain)).astype("<i2").tobytes())
    del x, raw
    add(dest, "music", "Musopen - The Complete Chopin Collection", "F. Chopin / Musopen (Aaron Dunn)",
        "CC0 1.0", cc0, "https://archive.org/details/musopen-chopin", match["name"]+" SHA1 "+sha+". Stereo PCM, static gain")
for name in ("dialogue.ron", "ui_tr.tsv"):
    p = root / "assets/strings" / name
    if p.is_file():
        add(p, "strings", "Original / supplied script", "UNFOUND project", "Project-owned", "", "", "English and Turkish")
with manifest.open("w", encoding="utf-8", newline="") as f:
    csv.writer(f,lineterminator="\n").writerows([rows[0], *ids.values()])
for group in ("lines", "sfx", "music"):
    shutil.copytree(audio / group, exp / "assets/audio" / group, dirs_exist_ok=True)
shutil.copyfile(manifest, exp / "assets/ASSET_MANIFEST.csv")
print("Imported", len(list(audio.rglob("*.wav"))), "recordings")
