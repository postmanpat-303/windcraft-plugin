"""Rebuild WindCraft and optionally its offline Studio. No live install."""
from pathlib import Path
import argparse, os, shutil, subprocess, hashlib
import air_release

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / 'work'
WASM = ROOT / 'target/wasm32-unknown-unknown/release/windcraft.wasm'

def run(*args, folder=ROOT):
    subprocess.run([str(x) for x in args], cwd=folder, check=True)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--studio', action='store_true', help='Bundle Studio using the dependencies installed in lab.')
    parser.add_argument('--verify', action='store_true', help='Compare both archives with the reviewed package fingerprints.')
    opt = parser.parse_args()
    wasm_tools = os.environ.get('WASM_TOOLS') or shutil.which('wasm-tools')
    if not wasm_tools or not shutil.which('solidcraft-cli'):
        raise SystemExit('Provide WASM_TOOLS or wasm-tools on PATH and add solidcraft-cli to PATH.')
    # Keep local paths out of Rust panic messages embedded in the three Wasm builds.
    # Rust uses the last matching prefix, so specific mappings follow the home path.
    mappings=[(Path.home(),'/user'), (Path(os.environ.get('CARGO_HOME', Path.home()/'.cargo')),'/cargo'),
              (Path(os.environ.get('RUSTUP_HOME', Path.home()/'.rustup')),'/rustup'), (ROOT,'/windcraft')]
    flags=os.environ.get('CARGO_ENCODED_RUSTFLAGS')
    flags=flags.split(chr(31)) if flags is not None else os.environ.get('RUSTFLAGS','').split()
    for path, name in mappings:
        for src in dict.fromkeys((str(path.resolve()), path.resolve().as_posix())):
            flags.append('--remap-path-prefix='+src+'='+name)
    os.environ['CARGO_ENCODED_RUSTFLAGS']=chr(31).join(flags)
    WORK.mkdir(exist_ok=True)
    env_target = os.environ.get('CARGO_TARGET_DIR')
    binary = Path(env_target).resolve()/WASM.relative_to(ROOT/'target') if env_target else WASM
    cargo = ['cargo','build','--locked','--lib','--release','--target','wasm32-unknown-unknown']
    if opt.studio:
        run(*cargo)
        shutil.copyfile(binary,WORK/'air-core.wasm')
        run('node','bundle.mjs','--air',folder=ROOT/'lab')
    if opt.verify:
        pins=ROOT/'tools'/f'windcraft-{air_release.VERSION}.sha256'
        expected={row.split()[1]:row.split()[0] for row in pins.read_text(encoding='ascii').splitlines() if row.strip()}
    for feature,component,archive in [('plugin','air-plugin.wasm',air_release.OUT),
                                       ('save-as','save-as.wasm',air_release.SAVE_AS)]:
        run(*cargo,'--features',feature)
        run(wasm_tools,'component','new',binary,'-o',WORK/component)
        air_release.run(test=True,choose=feature=='save-as')
        if opt.verify:
            built=hashlib.sha256(archive.read_bytes()).hexdigest()
            if built!=expected.get(archive.name):
                raise SystemExit(f'Different digest for {archive.name}. Check the toolchain versions, source and artwork.')
            print('Matches the reviewed',archive.name,flush=True)
if __name__=='__main__':
    main()
