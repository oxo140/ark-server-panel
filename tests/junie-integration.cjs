const fs=require('fs'),path=require('path'),assert=require('assert/strict'),{spawn,execFileSync}=require('child_process'),{JSDOM}=require('../.tools/dom/node_modules/jsdom');
const root=path.resolve('.runtime/junie-'+crypto.randomUUID()),key='junie-isolated-integration-test-key-123456',base='http://127.0.0.1:3096',real=process.argv.includes('--real');let child,dom;
fs.mkdirSync(root,{recursive:true});fs.writeFileSync(root+'/access-key.txt',key);
const pause=ms=>new Promise(r=>setTimeout(r,ms));async function until(fn,ms=12000){const end=Date.now()+ms;while(Date.now()<end){if(await fn())return;await pause(80);}throw Error('Timed out');}
async function api(action,values={},error=false){const r=await fetch(base+'/api',{method:'POST',headers:{'Content-Type':'application/json',Authorization:'Bearer '+key},body:JSON.stringify({action,...values})});const j=await r.json();if(!r.ok&&!error)throw Error(j.error);return j;}
(async()=>{try{
const env={...process.env,ARK_PANEL_DATA:root,ARK_PANEL_PORT:'3096',ARK_PANEL_NO_BROWSER:'1',ARK_PANEL_NO_TRAY:'1'};
if(!real){const cli=root+'/cli',bin=cli+'/versions/test/junie/junie.exe';fs.mkdirSync(path.dirname(bin),{recursive:true});fs.writeFileSync(cli+'/current','test');execFileSync(path.resolve('.tools/cargo/bin/rustc.exe'),['--edition','2024','tests/junie-fixture.rs','-o',bin],{windowsHide:true,env:{...process.env,RUSTUP_HOME:path.resolve('.tools/rustup'),CARGO_HOME:path.resolve('.tools/cargo')}});env.JUNIE_DATA_DIR=cli;}
child=spawn(path.resolve('target/debug/ark-server-panel.exe'),['--serve'],{windowsHide:true,stdio:['ignore','pipe','pipe'],env});child.stdout.on('data',b=>process.stdout.write(b));child.stderr.on('data',b=>process.stderr.write(b));child.on('exit',c=>console.log('Panel exit',c));await until(async()=>{try{return(await fetch(base+'/health')).ok}catch{return false}});
const p=(await api('saveProfile',{profile:{name:'PRIVATE NAME',directory:root+'-server',map:'TheIsland_WP',gamePort:19196,rconPort:29196,mods:''}})).profile;
const ini=path.join(p.directory,'ShooterGame/Saved/Config/WindowsServer/GameUserSettings.ini');fs.mkdirSync(path.dirname(ini),{recursive:true});fs.writeFileSync(ini,'[ServerSettings]\nServerAdminPassword=fixture-secret\nTamingSpeedMultiplier=1\n');
const lang=process.argv.find(a=>a.startsWith('--lang='))?.slice(7)||'en';await api('setLanguage',{language:lang});await api('junieConnect');let s;await until(async()=>{s=await api('junieStatus');return ['ready','login','error'].includes(s.connection.phase)},40000);
if(real){await pause(4000);s=await api('junieStatus');if(s.connection.phase!=='ready'){console.log('REAL JUNIE:',s.connection.phase,s.connection.message,'login link available:',Boolean(s.connection.login_url));return;}}
else await until(async()=>(await api('junieStatus')).connection.phase==='ready');
await api('junieSuggest',{id:p.id,goal:real?'Explain taming to a beginner. Suggest only TamingSpeedMultiplier=3. Do not search the web. Return the required JSON in the selected context language.':'Gentler taming'});
if(!real)assert.ok((await api('junieSuggest',{id:p.id,goal:'duplicate'},true)).error);
await until(async()=>{s=await api('junieStatus');return ['complete','error'].includes(s.request.phase)},real?240000:12000);
if(s.request.error)throw Error(s.request.error);assert.ok(s.request.proposal);const id=s.request.proposal.id;
assert.equal(fs.readFileSync(ini,'utf8').includes('TamingSpeedMultiplier=1'),true);
if(real){console.log('REAL JUNIE: validated proposal received',JSON.stringify(s.request.proposal.answer));return;}
const draft=await api('junieDraft',{id:p.id,proposalId:id});assert.equal(draft.changes.TamingSpeedMultiplier,3);assert.equal(fs.readFileSync(ini,'utf8').includes('TamingSpeedMultiplier=1'),true);
dom=new JSDOM(fs.readFileSync('web/index.html','utf8'),{url:base+'/#'+key,runScripts:'outside-only'});const w=dom.window,d=w.document;w.fetch=(url,opt)=>fetch(base+url,opt);w.confirm=()=>true;for(const dialog of d.querySelectorAll('dialog')){dialog.showModal=function(){this.open=true};dialog.close=function(){this.open=false};}
w.eval(await(await fetch(base+'/i18n.js')).text());w.eval(fs.readFileSync('web/app.js','utf8')+'\nwindow.junieControls=()=>tuningControls;');w.eval(fs.readFileSync('web/junie.js','utf8'));await until(()=>d.querySelector('[data-action=detail]'));
d.querySelector('[data-view=assistant]').click();await until(()=>!d.querySelector('#junie-proposal').hidden);assert.equal(d.querySelector('#junie-summary').textContent,'Gentler taming');assert.equal(d.querySelector('[data-view=assistant] span').textContent,'Junie assistant');
d.querySelector('#junie-prepare').click();await until(()=>d.querySelector('#detail-dialog').open&&w.junieControls().get('TamingSpeedMultiplier')?.input.value==='3');assert.equal(fs.readFileSync(ini,'utf8').includes('TamingSpeedMultiplier=1'),true);
fs.appendFileSync(ini,'; another admin changed this\n');assert.ok((await api('junieDraft',{id:p.id,proposalId:id},true)).error);
await api('junieDisconnect');assert.equal((await api('junieStatus')).request.proposal,null);
console.log('PASS: CLI ACP transport, async validated proposal, no secret context, English UI, draft sliders without INI writes, stale rejection and disconnect.');
}finally{dom?.window.close();try{await api('junieDisconnect');await api('quitPanel');await pause(600)}catch{}child?.kill();}})().catch(e=>{console.error(e);process.exitCode=1});
