'use strict';
(()=>{
const $=s=>document.querySelector(s),{api,escape,run,toast}=window.ArkPanel;
let state=null,groups=[],dirty=false;
function uuid(){const b=crypto.getRandomValues(new Uint8Array(16));b[6]=(b[6]&15)|64;b[8]=(b[8]&63)|128;const h=Array.from(b,n=>n.toString(16).padStart(2,'0')).join('');return h.slice(0,8)+'-'+h.slice(8,12)+'-'+h.slice(12,16)+'-'+h.slice(16,20)+'-'+h.slice(20);}
function render(){
const profiles=window.ArkPanel.snapshot()?.profiles||[];
$('#clusters-directory').textContent=state?.baseDirectory||'';
$('#clusters-list').innerHTML=groups.map((g,i)=>`<article class="panel" data-cluster="${i}"><label>Nom du cluster<input data-cluster-name maxlength="100" value="${escape(g.name)}"></label><p class="muted small mono">ID : ${escape(g.id)}</p><h3>Serveurs membres</h3><div class="cluster-members">${profiles.map(r=>{const other=groups.some((o,j)=>j!==i&&o.members.includes(r.profile.id));return `<label><input type="checkbox" data-member="${escape(r.profile.id)}" ${g.members.includes(r.profile.id)?'checked':''} ${other?'disabled':''}><span data-no-i18n>${escape(r.profile.name)}</span>${other?' · Autre cluster':''}${r.running?' · En ligne':''}</label>`}).join('')}</div><h3>Transferts autorisés</h3><div class="cluster-members"><label><input type="checkbox" data-policy="allowItems" ${g.allowItems?'checked':''}>Objets</label><label><input type="checkbox" data-policy="allowDinos" ${g.allowDinos?'checked':''}>Dinos</label><label><input type="checkbox" data-policy="allowSurvivors" ${g.allowSurvivors?'checked':''}>Personnages</label></div><button data-cluster-remove="${i}" class="danger">Retirer ce cluster</button></article>`).join('')||'<p class="muted">Aucun cluster configuré.</p>';
}
window.loadClusters=async()=>{if(dirty)return;try{state=await api('clusters');groups=structuredClone(state.clusters);render();}catch(e){$('#clusters-message').textContent=e.message;}};
$('#clusters-add').addEventListener('click',async()=>{if(!state)await window.loadClusters();if(!state)return;groups.push({id:uuid(),name:'Cluster '+(groups.length+1),members:[],allowItems:true,allowDinos:true,allowSurvivors:true});dirty=true;render();});
$('#clusters-list').addEventListener('input',e=>{const box=e.target.closest('[data-cluster]');if(!box)return;const g=groups[Number(box.dataset.cluster)],t=e.target;dirty=true;if(t.hasAttribute('data-cluster-name'))g.name=t.value;if(t.dataset.policy)g[t.dataset.policy]=t.checked;if(t.dataset.member){g.members=g.members.filter(id=>id!==t.dataset.member);if(t.checked)g.members.push(t.dataset.member);render();}});
$('#clusters-list').addEventListener('click',e=>{const b=e.target.closest('[data-cluster-remove]');if(!b)return;if(!confirm('Retirer ce cluster ? Les transferts des anciens membres seront bloqués après enregistrement.'))return;groups.splice(Number(b.dataset.clusterRemove),1);dirty=true;render();});
$('#clusters-save').addEventListener('click',e=>run(e.currentTarget,async()=>{if(!state)throw Error('Rechargez les clusters avant de les enregistrer.');const r=await api('saveClusters',{clusters:groups,revision:state.revision});dirty=false;state=r.state;groups=structuredClone(state.clusters);render();$('#clusters-message').textContent=r.message;toast(r.message);}));
$('#clusters-reload').addEventListener('click',()=>{if(dirty&&!confirm('Abandonner les modifications des clusters ?'))return;dirty=false;void window.loadClusters();});
window.addEventListener('beforeunload',e=>{if(dirty){e.preventDefault();e.returnValue='';}});
})();
