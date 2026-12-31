#!/usr/bin/env python3
"""Build the r21 per-user x64 NSIS installer, using the verified portable ZIP."""
import argparse
import hashlib
from pathlib import Path, PurePosixPath
import subprocess
import zipfile

ZIP_SHA = "4249cae5a1af34f5529e7c552071979d56d80ebfd34e4d531daa7f4957af2280"
EXE_SHA = "e6f347ced2193610cefb00cac0f73469c7625e1ac37f81ce7e8d0960ba4a68ee"
NAME = "MG-Whiteboard-Setup-v2.01.27-r21-win-x64.exe"
def sha(data): return hashlib.sha256(data).hexdigest()
def quote(s): return '"' + str(s).replace('$', '$$').replace('"', '$\\"') + '"'
def main():
    a = argparse.ArgumentParser(__doc__)
    a.add_argument('--portable', type=Path, required=True)
    a.add_argument('--work', type=Path, required=True)
    a.add_argument('--out', type=Path, required=True)
    a.add_argument('--license', type=Path, required=True)
    a.add_argument('--nsis-notice', type=Path, required=True)
    a.add_argument('--makensis', default='makensis')
    args = a.parse_args()
    assert sha(args.portable.read_bytes()) == ZIP_SHA, "Unexpected portable ZIP hash"
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    payload = work/'payload'
    payload.mkdir(exist_ok=False)
    with zipfile.ZipFile(args.portable) as z:
        assert not z.testzip(), "Corrupt portable ZIP"
        entries = z.infolist()
        names = [i.filename for i in entries]
        assert len(names)==len(set(names)), "Duplicate ZIP entries"
        assert len(entries)<1000 and sum(i.file_size for i in entries)<64*1024*1024
        for i in entries:
            p = PurePosixPath(i.filename)
            assert not p.is_absolute() and not any(x in ('..','.','') for x in p.parts)
            assert not any(c in i.filename for c in '$\"\\:')
            assert p.name in ('MG-Whiteboard.exe','README.txt','SHA256SUMS.txt') or p.parts[0]=='THIRD-PARTY'
            assert not i.is_dir()
            dest=payload.joinpath(*p.parts)
            dest.parent.mkdir(parents=True,exist_ok=True)
            dest.write_bytes(z.read(i))
    assert sha((payload/'MG-Whiteboard.exe').read_bytes()) == EXE_SHA
    (payload/'LICENSE').write_bytes(args.license.read_bytes())
    (payload/'THIRD-PARTY'/'NSIS-LICENSE.txt').write_bytes(args.nsis_notice.read_bytes())
    files = sorted(x.relative_to(payload) for x in payload.rglob('*') if x.is_file() and x.name!='MG-Whiteboard.exe')
    nsis_paths = lambda p: str(p).replace('/','\\')
    write_lines, delete_lines, dirs = [], [], set()
    for p in files:
        folder = nsis_paths(p.parent)
        write_lines.append('SetOutPath "$INSTDIR'+ ('\\'+folder if folder!='.' else '')+'"')
        write_lines.append('File '+quote(payload/p))
        delete_lines.append('Delete "$INSTDIR\\'+nsis_paths(p)+'"')
        dirs.update(d for d in p.parents if d!=Path('.'))
    delete_lines += ['RMDir "$INSTDIR\\'+nsis_paths(d)+'"' for d in sorted(dirs,key=lambda d:(-len(d.parts),str(d)))]
    (work/'files.nsh').write_text('\n'.join(write_lines)+'\n',encoding='utf-8')
    (work/'delete.nsh').write_text('\n'.join(delete_lines)+'\n',encoding='utf-8')
    out=args.out.resolve(); out.mkdir(parents=True,exist_ok=True)
    script=Path(__file__).resolve().with_name('setup.nsi')
    ico=script.parent.parent/'assets'/'app.ico'
    defs={'PAYLOAD':payload,'OUTPUT':out/NAME,'APPICON':ico,'FILES_INCLUDE':work/'files.nsh','DELETE_INCLUDE':work/'delete.nsh'}
    subprocess.run([args.makensis,'-V3',*[f'-D{k}={v}' for k,v in defs.items()],str(script)],check=True)
    result=out/NAME
    print(f"{sha(result.read_bytes())}  {result.name}")
    print(f"{len(files)+1} payload files")
if __name__=='__main__': main()
