const fs=require('node:fs'),path=require('node:path');
const src=__dirname,dep=path.resolve('lab','node_modules');
let read=n=>fs.readFileSync(path.resolve(src,n),'utf8');
const script=read('movie.js')+`
window.captureHead=m=>{
    setMode(m);
    draw(1.7);
    const table=getScene(m);
    for(const n of ["pole","tail","mast","swivel","tail1","tail2","socket","yoke","nut","washer","key"])for(const obj of table[n]||[])if(obj)obj.visible=false;
    render.setSize(716,716,false);
    camera.left=-94;camera.right=94;camera.top=94;camera.bottom=-94;
    camera.position.copy(V(.59,.31,1).normalize().multiplyScalar(700)).add(V(0,0,14));camera.lookAt(V(0,0,14));
    camera.updateProjectionMatrix();camera.updateMatrixWorld();
    render.render(scene,camera);
    return render.domElement.toDataURL('image/png').split(',')[1];
};`;
let built=require('esbuild').buildSync({stdin:{contents:script,resolveDir:dep},bundle:true,format:'iife',minify:true,write:false,nodePaths:[dep],legalComments:'inline',target:'es2022',define:{BINARY:JSON.stringify(read('model-data.txt').trim())}});
const js=built.outputFiles[0].text.replaceAll('</script','<\\/script');
const html=read('player.html').replace('/*FILM*/',()=>js);
(async()=>{
 const b=await require('playwright').chromium.launch({channel:'msedge',headless:true,args:['--disable-background-networking','--disable-sync','--enable-unsafe-swiftshader']});
 try{
 const pg=await b.newPage();
 await pg.route('**/*',r=>r.abort());
 pg.on('pageerror',e=>console.error(e.message));
 await pg.setContent(html);
 for(let m of ['plain','keyed','steel']){
 const png=await pg.evaluate(m=>captureHead(m),m);
 fs.writeFileSync(path.join(src,'head-'+m+'.png'),Buffer.from(png,'base64'));
 }
 }finally{await b.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
