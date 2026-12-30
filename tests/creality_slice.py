"""Slice local WindCraft Core 3MF files only, with Creality Print 7.3.3 and stock K1 PETG.
Does not connect to a printer. G-code is a test artifact, not a WindCraft deliverable.
"""
import argparse, json, os, re, tempfile
from pathlib import Path
import slicer_imports as check


def run(exe, root):
    pro = exe.parent/'resources'/'profiles'/'Creality'
    printer = pro/'machine'/'Creality K1 0.4 nozzle.json'
    preset = pro/'process'/'0.20mm Standard @Creality K1 0.4 nozzle.json'
    filament = next((pro/'filament').rglob("Generic PETG @Creality K1 0.4 nozzle.json"))
    assert exe.is_file() and printer.is_file() and preset.is_file()
    check.WORK.mkdir(exist_ok=True,parents=True)
    job=Path(tempfile.mkdtemp(dir=check.WORK,prefix='k1-')).resolve()
    print('K1 test',job,flush=True)
    summary=[]
    for plate in sorted(root.rglob('*.3mf')):
        data=plate.read_bytes()
        meshes=check.source_meshes(data)
        names=sorted(n for n,pts in meshes)
        case=job/f'{len(summary)+1:02}'
        out=case/'out'
        out.mkdir(parents=True)
        src=case/'input.3mf'
        src.write_bytes(data)
        args=['--cli','--extruder','1','--wall-filament','1','--solid-infill-filament','1',
              '--sparse-infill-filament','1','--support-filament','1','--support-interface-filament','1',
              '--filament-colour','#EEAB31','--filament-diameter','1.75','--filament-map-mode','Manual',
              '--filament-map','1','--filament-map-2','0','--enable-support=0','--brim-type','no_brim',
              '--need-gcode-file','--slice','0','--outputdir',str(out),'--load-settings',str(printer)+';'+str(preset),
              '--load-filaments',str(filament),str(src)]
        check.launch(exe,case,args,case/'log.txt',150)
        assert [p.name for p in out.glob('*.gcode')]==['plate_1.gcode']
        g=(out/'plate_1.gcode').read_text(encoding="utf-8-sig",errors="replace")
        found={int(i):n for n,i in re.findall(r"^; printing object (.+?) id:(\d+) copy 0",g,re.M)}
        assert sorted(found.values())==names,(found,names)
        assert not re.search('^; *(?:TYPE|FEATURE): *Support',g,re.M|re.I)
        for k,v in [('printer_model','Creality K1'),('enable_support','0'),('nozzle_diameter','0.4'),('brim_type','no_brim'),('layer_height','0.2'),('filament_type','PETG')]:
            assert f'; {k} = {v}\n' in g,(plate,k)
        ext=[float(t) for t in re.search(r'^; OBJECTS_BOUNDING = (.+)$',g,re.M)[1].split(',')]
        margin=min(ext[0],ext[1],220.-ext[3],220.-ext[4])
        assert margin>=4.5 and ext[2]>=-0.01 and 0<ext[5]<=250,(ext,margin)
        grams=float(re.search(r'^; total filament used \[g\] = ([0-9.]+)',g,re.M)[1])
        assert grams>0
        record=dict(file=plate.name,sha256=check.hashlib.sha256(data).hexdigest(),
                    objects=names,margin_mm=round(margin,2),grams=grams,support_features=0)
        print(plate.name,len(names),'parts, edge',record['margin_mm'],'mm, mass',grams,'g',flush=True)
        summary.append(record)
        (job/'report.json').write_text(json.dumps(summary,indent=2,ensure_ascii=False),encoding='utf-8')
    assert summary
    print('Passed',len(summary),'plates,',sum(len(p['objects']) for p in summary),'parts')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source',type=Path)
    parser.add_argument('--exe',type=Path,required=True)
    a=parser.parse_args()
    run(a.exe.resolve(strict=True),a.source.resolve(strict=True))
