import argparse
import io
import json
import re
import sys
import tarfile
import time
import urllib.error
import urllib.request
import zipfile

UNITY_API = "https://services.api.unity.com/unity/editor/release/v1/releases?limit=25&order=RELEASE_DATE_DESC&stream=LTS"
HUB = "https://public-cdn.cloud.unity3d.com/hub/prod/"
GODOT_API = "https://api.github.com/repos/godotengine/godot/releases/latest"
UA = {"User-Agent": "playset-rival-sizes"}


def retry(f):
    for attempt in range(4):
        try:
            return f()
        except (urllib.error.URLError, TimeoutError, ConnectionError):
            if attempt == 3:
                raise
            time.sleep(2 + 4 * attempt)


def fetch(url):
    def go():
        with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=60) as r:
            return r.read()
    return retry(go)


def head(url):
    def go():
        req = urllib.request.Request(url, headers=UA, method="HEAD")
        with urllib.request.urlopen(req, timeout=60) as r:
            return int(r.headers["Content-Length"]), r.geturl()
    return retry(go)


class RangeFile(io.RawIOBase):
    def __init__(self, url):
        self.size, self.url = head(url)
        self.pos = 0

    def seekable(self):
        return True

    def readable(self):
        return True

    def tell(self):
        return self.pos

    def seek(self, off, whence=0):
        self.pos = off if whence == 0 else self.pos + off if whence == 1 else self.size + off
        return self.pos

    def read(self, n=-1):
        if n is None or n < 0:
            n = self.size - self.pos
        if n == 0 or self.pos >= self.size:
            return b""
        end = min(self.size, self.pos + n) - 1
        req = urllib.request.Request(self.url, headers={**UA, "Range": f"bytes={self.pos}-{end}"})

        def go():
            with urllib.request.urlopen(req, timeout=60) as r:
                return r.read()
        data = retry(go)
        self.pos += len(data)
        return data

    def readinto(self, b):
        data = self.read(len(b))
        b[: len(data)] = data
        return len(data)


def zip_unpacked(url):
    z = zipfile.ZipFile(RangeFile(url))
    return sum(i.file_size for i in z.infolist() if not i.is_dir()), z


def stream_tar_xz(url):
    total = files = 0
    start = time.time()
    with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=120) as r:
        with tarfile.open(fileobj=r, mode="r|xz") as t:
            for m in t:
                if m.isreg():
                    total += m.size
                    files += 1
    return total, files, time.time() - start


def gb(b):
    return f"{b / 1e9:.2f} GB"


def mb(b):
    return f"{b / 1e6:.1f} MB"


def unity(stream, saved):
    d = json.loads(open(saved).read() if saved else fetch(UNITY_API))
    rel = next(r for r in d["results"] if r.get("recommended"))
    print(f"## Unity {rel['version']} ({rel['stream']}, released {rel['releaseDate'][:10]})\n")
    print("| platform | editor download | editor installed (Unity API) | Web Build Support download | installed (Unity API) |")
    print("|---|---|---|---|---|")
    linux = None
    for dl in rel["downloads"]:
        got, _ = head(dl["url"])
        api = dl["downloadSize"]["value"]
        note = "" if got == api else f" (CDN says {got})"
        web = next((m for m in dl["modules"] if m["id"] == "webgl"), None)
        wcol = f"{gb(web['downloadSize']['value'])} | {gb(web['installedSize']['value'])}" if web else "- | -"
        print(f"| {dl['platform']} {dl['architecture']} | {gb(got)} ({got} B){note} | {gb(dl['installedSize']['value'])} | {wcol} |")
        if dl["platform"] == "LINUX":
            linux = (dl, web)
    print()
    if stream and linux:
        dl, web = linux
        for name, url in (("Linux editor", dl["url"]), ("Linux Web Build Support", web["url"] if web else None)):
            if url:
                total, files, secs = stream_tar_xz(url)
                print(f"- {name}, measured by streaming the tar.xz and summing regular files: {gb(total)} ({total} B, {files} files, {secs:.0f} s)")
        print()
    hub_files = []
    for name in ("latest.yml", "latest-mac.yml", "latest-linux.yml"):
        text = fetch(HUB + name).decode()
        version = re.search(r"^version: (\S+)", text, re.M).group(1)
        for url, size in re.findall(r"- url: (\S+)\n\s+sha512: \S+\n\s+size: (\d+)", text):
            hub_files.append((version, url, int(size)))
    print("## Unity Hub\n")
    for version, url, size in hub_files:
        print(f"- {version} {url.split('/')[-1]}: {mb(size)} ({size} B)")
    for name in ("UnityHubSetup-x64.exe", "UnityHubSetup-arm64.dmg", "UnityHubSetup-x64.dmg"):
        try:
            size, _ = head(HUB + name)
            print(f"- {HUB}{name}: {mb(size)} ({size} B)")
        except Exception as e:
            print(f"- {HUB}{name}: {e}")
    print()


def godot():
    rel = json.loads(fetch(GODOT_API))
    print(f"## Godot {rel['tag_name']} (released {rel['published_at'][:10]})\n")
    print("| asset | download | unpacked |")
    print("|---|---|---|")
    for a in rel["assets"]:
        n = a["name"]
        if "mono" in n:
            continue
        if re.search(r"(linux\.x86_64|macos\.[a-z0-9_]+|win64\.exe)\.zip$", n):
            unpacked, _ = zip_unpacked(a["browser_download_url"])
            print(f"| {n} | {mb(a['size'])} ({a['size']} B) | {mb(unpacked)} ({unpacked} B) |")
        if n.endswith("export_templates.tpz"):
            unpacked, z = zip_unpacked(a["browser_download_url"])
            print(f"| {n} | {mb(a['size'])} ({a['size']} B) | {mb(unpacked)} ({unpacked} B) |")
            for inner in ("templates/web_nothreads_release.zip", "templates/web_release.zip"):
                if inner in z.namelist():
                    iz = zipfile.ZipFile(io.BytesIO(z.read(inner)))
                    for i in iz.infolist():
                        if i.filename.endswith(".wasm"):
                            print(f"| {inner} {i.filename} | | {mb(i.file_size)} ({i.file_size} B) |")
    print()


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--stream", action="store_true")
    p.add_argument("--unity-json")
    a = p.parse_args()
    print(f"measured {time.strftime('%Y-%m-%d %H:%M UTC', time.gmtime())}; 1 MB = 10^6 bytes, 1 GB = 10^9 bytes\n")
    unity(a.stream, a.unity_json)
    godot()


main()
