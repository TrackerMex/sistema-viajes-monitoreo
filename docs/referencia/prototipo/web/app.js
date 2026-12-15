'use strict';
const ui={view:'inicio',client:false,id:heroID,filter:'todos',limit:25,mode:'mapa',leg:0,panel:false};
const current=()=>trip(ui.id)||trip(heroID);
let timer,previous=null,linkKey='';
const dlg=$('#dialog'), app=$('#app');
const pop=$('#toast');dlg.onclose=()=>document.body.appendChild(pop);
function toast(msg){
 clearTimeout(timer);let el=pop;(dlg.open?dlg:document.body).appendChild(el);el.textContent=msg;el.classList.add('show');timer=setTimeout(()=>el.classList.remove('show'),3400);
}
function go(view,id=heroID,filter='todos',add=true){
 if(add){previous={...ui};try{history.pushState({view,id,filter,client:ui.client},'','#'+view+'/'+id+'/'+encodeURIComponent(filter)+(ui.client?'/cliente':''))}catch{}}
 Object.assign(ui,{view,id,filter,limit:25,panel:false,mode:'mapa',leg:trip(id)?.step||0});
 if(view==='cliente')ui.client=true;
 render();
}
function render(top=true){
 let list=filtered();
 if(['cliente','despacho','mapa'].includes(ui.view)&&list.length&&!list.some(t=>t.id===ui.id))ui.id=list[0].id;
 document.title=pages[ui.view]+' · TrackerMex';
 let views={inicio:dashboard,despacho:dispatch,mapa:tracking,viajes:listPage,viaje:detail,incidencias:issues,bitacora:logPage,planificar:planPage,cliente:clientPage};
 let pos=$('.qscroll')?.scrollTop||0, left=$('.qscroll')?.scrollLeft||0;
 app.innerHTML=ui.view==='compartido'?publicTrip():`${sidebar()}<main><div class="container">${header()}<div class="${top?'page':'content'}">${views[ui.view]()}</div><footer><span>TrackerMex · Datos de demostración</span><button data-do="${ui.client?'monitor':'client'}">${ui.client?'Ir a monitoreo':'Vista cliente'}</button></footer></div></main>`;
 if(top)window.scrollTo(0,0);
 else if($('.qscroll')){ $('.qscroll').scrollTop=pos;$('.qscroll').scrollLeft=left; }
 bindMap();
}
function readRoute(){
 let [v,id,filter,role]=location.hash.slice(1).split('/');
 if(v==='s'){linkKey=id;ui.leg=trip(db.links[linkKey]?.id)?.step||0;ui.view='compartido';render();return}
 if(!Object.hasOwn(pages,v)||v==='compartido'||!trip(id)){v='inicio';id=heroID}
 ui.client=v==='cliente'||v==='planificar'&&role==='cliente';
 go(v,id,filter&&/^[a-zA-Z%0-9]+$/.test(filter)?filter.replaceAll('%20',' '):'todos',false);
}
window.onpopstate=()=>{dlg.close();readRoute()};
window.addEventListener('storage',evt=>{if(evt.key===CLAVE){db=loadData();if(ui.view==='compartido')render(false)}});

function modal(title,body,foot='',kicker='',cls=''){
 dlg.removeAttribute('aria-label');dlg.className=cls;
 dlg.innerHTML=`<div class="dialogue"><div class="between"><div>${kicker?`<div class="eyebrow violet">${kicker}</div>`:''}<h2 id="modalTitle">${title}</h2></div>${ib('close','X','Cerrar')}</div>${body}${foot?`<div class="dialog-actions">${foot}</div>`:''}</div>`;
 dlg.setAttribute('aria-labelledby','modalTitle');if(!dlg.open)dlg.showModal();dlg.scrollTop=0;dlg.querySelector('[autofocus]')?.focus();
}
dlg.addEventListener('click',e=>{if(e.target===dlg)dlg.close()});
const cancel=()=>btn('close','Cancelar','','outline');
function review(id){
 let p=propuestas.find(x=>x.id===id),t=trip(id),rr=id===heroID;
 let comp=rr?`<div class="pair compare"><div><small>Ruta actual · 57D</small><h2>13:25</h2><span class="badge retraso">25 min fuera</span></div><div><small>Por el libramiento</small><h2>12:54</h2><span class="badge lime">En ventana</span></div></div>`:'';
 let rows=rr?[['Tiempo recuperado','31 minutos'],['Distancia adicional','7 km'],['Ventana de entrega','12:00 – 13:00'],['Operador',driver(t)]]:[['Unidad',t.unit],['Operador',driver(t)],['Acción',p.benefit]];
 modal(rr?'¿Aprobar cambio de ruta?':p.title,`<p>${p.body}</p>${comp}<div class="keyrows">${rows.map(([a,b])=>`<div class="between"><span>${a}</span><strong>${b}</strong></div>`).join('')}</div>
 ${id==='TN-48311'?'<label>Mensaje al operador<textarea id="message" rows="3">Ana, cuando estés estacionada en un lugar seguro, confirma tu ubicación al centro de monitoreo.</textarea></label>':''}
 <div class="notice">${ico('ShieldCheck')} La decisión se guardará en la bitácora de la demo. No se enviarán mensajes reales.</div>`,
 btn('discard:'+id,'Descartar','X','outline red')+`<span class="fill"></span>`+btn('detail:'+id,'Ver viaje','','outline')+btn('approve:'+id,p.submit,'Check','dark'),'Motor de reglas · '+id);
}
function decision(id,ok){
 if(db.decisions[id])return;
 const p=propuestas.find(x=>x.id===id),t=trip(id);
 db.decisions[id]=ok?'ok':'omitida';
 if(ok&&id===heroID){t.rerouted=true;t.s='ok';t.eta='12:54';t.legs[0].km=189;t.legs[0].via='Libramiento'}
 if(ok&&id==='LB-31077')t.geo='GEO-04';
 const title=ok?p.ok:'Propuesta descartada';
 record(id,title,ok&&id===heroID?'Nueva ETA de 12:54 · Se recuperan 31 min.':$('#message')?.value||p.title);
 dlg.close();if(ok&&id===heroID&&ui.view!=='viaje')go('viaje',id);else render(false);toast(title+' · '+id);
}
function searchUI(){
 modal('Buscar viajes',`<div class="find">${ico('Search')}<input type="search" id="lookup" placeholder="Folio, operador, ciudad o unidad" aria-label="Buscar" autofocus autocomplete="off"></div><div id="results"></div>`,'','','searchbox');
 const input=$('#lookup');
 input.oninput=()=>{
 const norm=s=>s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'');
 const items=db.trips.filter(t=>(!ui.client||t.company===empresa)&&norm([t.id,t.company,t.unit,t.name,leg(t).a,leg(t).b].join(' ')).includes(norm(input.value.trim()))).slice(0,10);
 $('#results').innerHTML=items.map(t=>`<button class="result" data-do="${ui.client?'clienttrip':ui.view==='mapa'?'track':'detail'}:${t.id}">${face(t.avatar)}<div><strong>${t.id} · ${t.unit}</strong><small>${driver(t)} · ${route(leg(t))}</small></div>${badge(t)}</button>`).join('')||empty('No se encontraron viajes.');
 };
 input.onkeydown=e=>{if(e.key==='Enter')$('#results button')?.click()};input.oninput();
}
function roles(){
 modal('Cambiar vista',`<div class="choices">${[['monitor','Monitoreo','Andrea Martínez · Centro de monitoreo',6],['client','Vista cliente','Rosa García · Transportes del Norte',7]].map(([a,b,c,n])=>`<button data-do="${a}">${face(n,41)}<div><h3>${b}</h3><small>${c}</small></div>${ico((n===7)===ui.client?'Check':'ChevronRight')}</button>`).join('')}</div><small>Perfiles de demostración. Los cambios se guardan en este navegador.</small>`,'','TrackerMex');
}
function share(t){
 let exists=Object.entries(db.links).find(([,o])=>o.id===t.id&&o.until>Date.now());
 linkKey=exists?.[0]||Array.from(crypto.getRandomValues(new Uint8Array(8)),x=>x.toString(16).padStart(2,'0')).join('');
 const link=location.href.split('#')[0]+'#s/'+linkKey;
 let o=exists?.[1]||{map:true,schedule:true,who:false,days:'1'};
 modal('Compartir seguimiento',`<p>${t.id} · ${route(leg(t))}</p><div class="copyline">${ico('Link2')}<input aria-label="Enlace de la demo" readonly value="${esc(link)}" id="url">${btn('copy:'+t.id,'Copiar','Copy','outline sm')}</div>
 <h4>Destinatarios</h4><div class="choices recipients"><label><input type="checkbox" value="cliente" name="dest" checked>${face(7,31)}<span>${t.company===empresa?'Rosa García':'Coordinación de viajes'}<small>${esc(t.company)}</small></span></label><label><input type="checkbox" value="recepcion" name="dest">${face(8,31)}<span>Recepción de mercancía<small>${esc(leg(t).b)}</small></span></label></div>
 <h4>Información visible</h4><div class="choices">${[['map','Mapa de la ruta'],['schedule','Horarios programados y reales'],['who','Nombre del operador']].map(([k,n])=>`<label class="switch">${n}<input type="checkbox" id="${k}" ${o[k]?'checked':''}></label>`).join('')}</div>
 ${select('Vigencia del enlace','valid',[['1','24 horas'],['7','7 días'],['30','30 días']],o.days)}
 <div class="notice">${ico('Info')} Enlace de prueba para este navegador. No se envían correos ni mensajes.</div>`,
 (exists?btn('revoke:'+linkKey,'Desactivar','','plain red'):cancel())+'<span class="fill"></span>'+btn('preview:'+t.id,'Vista previa','Eye','outline')+btn('sendlink:'+t.id,'Simular envío','Send','primary'));
 dlg.querySelectorAll('[name=dest]').forEach(c=>c.onchange=()=>{
 const b=dlg.querySelector('[data-do^="sendlink"]');
 b.innerHTML=dlg.querySelector('[name=dest]:checked')?ico('Send',17)+'Simular envío':ico('Check',17)+'Guardar enlace';
 });
}
function keepLink(id){
 let days=$('[name="valid"]').value,old=db.links[linkKey];
 db.links[linkKey]={id,days,map:$('#map').checked,schedule:$('#schedule').checked,who:$('#who').checked,until:old?.days===days?old.until:Date.now()+Number(days)*86400000};
 if(old&&['days','map','schedule','who'].every(k=>old[k]===db.links[linkKey][k]))return;
 record(id,old?'Permisos de seguimiento actualizados':'Enlace de seguimiento creado','Vigencia de '+days+' día(s)',ui.client?'Rosa García':'Andrea M.');
}
function publicTrip(){
 const o=Object.hasOwn(db.links,linkKey)?db.links[linkKey]:null,t=trip(o?.id);
 if(!t||o.until<=Date.now())return `<div class="public">${empty('Este enlace venció o no está disponible en este navegador.')}</div>`;
 return `<div class="public stack"><div class="flow"><img class="brand" src="assets/tracker.svg" alt="">TrackerMex · Seguimiento de prueba</div><div class="between wrap"><h2>${route(leg(t))}</h2>${badge(t)}</div>
 <div class="between"><strong>${t.id} · ${t.unit}</strong><h3>ETA ${t.eta}</h3></div>${o.who?`<div class="flow">${face(t.avatar)}${esc(t.name)}</div>`:''}${prog(t)}${o.map?mapView(t,'single'):''}${o.schedule?schedule(t,true):''}<small>Datos simulados · Vigencia de ${o.days} día(s)</small></div>`;
}
function editRecord(type,id){
 const t=trip(id),incident=type==='issue',notify=type==='notify',contact=type==='contact',key=t?t.id:'';
 modal(({issue:'Registrar incidencia',note:'Nota de bitácora',notify:'Avisar al cliente',contact:'Escribir a monitoreo'})[type],`<form id="edit">
 ${!t?select('Viaje','folio',db.trips.filter(t=>t.s!=='fin').map(t=>[t.id,t.id+' · '+t.unit]),heroID):`<strong>${key} · ${route(leg(t))}</strong>`}
 ${incident?`<label>Incidencia<input name="subject" required maxlength="100" placeholder="Ej. Demora en la descarga"></label>${select('Prioridad','priority',['Alta','Media','Baja'].map(v=>[v,v]),'Media')}`:''}
 <label>${notify||contact?'Mensaje':'Descripción'}<textarea required name="text" rows="4" maxlength="500" placeholder="Escribe aquí…" autofocus>${notify?esc(`La llegada estimada de ${t.id} a ${leg(t).b} ${t.eta==='—'?'está por confirmarse.':'es a las '+t.eta+' h.'}`):''}</textarea></label>${notify||contact?'<div class="notice">El aviso solo aparecerá en la demo.</div>':''}</form>`,
 cancel()+btn('saveRecord',notify||contact?'Simular envío':'Guardar','Check','primary'));
 $('#edit').onsubmit=e=>{
 e.preventDefault();let f=Object.fromEntries(new FormData(e.target));let target=key||f.folio;
 if(!f.text.trim()||(incident&&!f.subject.trim())){toast('Completa los campos con texto.');return}
 if(incident)db.issues.unshift({created:true,id:target,title:f.subject,note:f.text,severity:f.priority,state:'Abierta',when:HORA});
 if(notify)db.notices[target]=f.text;
 record(target,incident?f.subject:notify?'Aviso al cliente':contact?'Mensaje del cliente':'Nota de monitoreo',f.text,contact?'Rosa García':'Andrea M.');
 dlg.close();render(false);toast('Registro guardado en la bitácora de '+target);
 };
}
function milestone(t){
 const l=leg(t),i=l.real.length;
 modal('Registrar horario real',`<strong>${t.id} · ${['Salida de patio','Llegada a carga','Salida de carga','Descarga'][i]}</strong>${field('Hora real de la demo','real',l.prog[i],'time','required')}<small>Fecha de operación · ${fecha(t.date)}</small>`,cancel()+btn('stamp:'+t.id,'Registrar','Check','primary'));
}
function stamp(t){
 const l=leg(t),input=$('[name=real]'),when=input.value,prev=l.real.at(-1)||t.legs[t.step-1]?.real.at(-1);
 if(!input.reportValidity())return;
 if(prev&&mins(prev)>=mins(when)){toast('La hora debe ser posterior a '+prev);return}
 const title=['Salida de patio','Llegada a carga','Salida de carga','Descarga'][l.real.length];
 l.real.push(when);t.gps=when;t.s='ok';t.pct=[0,5,12,19,100][l.real.length];t.vel=[0,37,0,52,0][l.real.length];
 if(t.pct===100){
 if((t.step||0)<t.legs.length-1){t.step=(t.step||0)+1;ui.leg=t.step;t.s='plan';t.pct=0;t.eta=leg(t).prog[3]}
 else{t.s='fin';t.eta=when}
 }
 record(t.id,title,`${fecha(t.date)} · ${when} h`);dlg.close();render(false);toast('Horario registrado');
}
function extra(a){
 if(a==='rules')modal('Reglas de monitoreo',`<p>Estas condiciones de ejemplo generan avisos para el equipo.</p><div class="keyrows">${[['Salida de carga','Más de 30 min tarde'],['Señal GPS','30 min sin reporte'],['Entrega','ETA fuera de ventana'],['Citas','Horarios empalmados'],['Unidad detenida','Más de 40 min'],['Carga por monitorista','Más de 40 viajes']].map(([x,y])=>`<div class="between"><span>${x}</span><strong>${y}</strong></div>`).join('')}</div>`,btn('go:despacho','Ir a despacho','','primary'));
 if(a==='alerts'){
 db.seen=true;save();$('.bell b')?.remove();modal('Notificaciones',`<div class="choices">${[...db.events.slice(0,3),...openIssues().slice(0,5)].map(e=>`<button data-do="detail:${e.id}">${ico('BellRing')}<div><strong>${esc(e.title)}</strong><small>${e.id} · ${e.when} h</small></div>${ico('ChevronRight')}</button>`).join('')||empty('Sin novedades')}</div>`,btn('go:incidencias','Ver incidencias','','dark'));
 }
 if(a==='help')modal('Guía rápida',`<p>Abre el viaje TN-48291 para comparar la ruta y aprobar el desvío. Revisa la bitácora y prueba el enlace de seguimiento.</p><p>En Vista cliente puedes crear un viaje y enviarlo a despacho. Cambia a Monitoreo para registrar los horarios reales.</p><div class="notice">Ctrl + K para buscar · Esc para cerrar<br>Los mapas, las posiciones y los envíos son simulados.</div>`,ui.client?btn('go:planificar','Planificar viaje','','primary'):btn('go:despacho','Abrir despacho','','primary'));
 if(a==='prefs')modal('Ajustes de la demo',`<p>Los cambios se guardan en este navegador. El escenario parte del 15 de diciembre de 2026 a las 11:58 h, hora de CDMX.</p><div class="choices"><button data-do="role">${ico('UsersRound')}Cambiar vista ${ico('ChevronRight')}</button><button class="red" data-do="reset">${ico('RotateCcw')}Restablecer datos de ejemplo</button></div>`);
 if(a==='reset')modal('¿Restablecer la demo?','<p>Se eliminarán los cambios locales, los borradores y los enlaces de esta demo.</p>',cancel()+btn('resetok','Restablecer','','dark'));
}
document.addEventListener('input',e=>{if(e.target.closest('#fields'))onField(e.target)});
document.addEventListener('keydown',e=>{
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'&&ui.view!=='compartido'){e.preventDefault();searchUI()}
 if(e.key==='Escape'&&!dlg.open&&ui.panel){ui.panel=false;ui.mode='mapa';render(false)}
});
document.addEventListener('click',async e=>{
 const el=e.target.closest('[data-do]');if(!el)return;
 const [a,v]=el.dataset.do.split(':'),t=trip(v);
 if(['go','detail','map','track','role','back','clienttrip','client','monitor','resetok'].includes(a))dlg.close();
 switch(a){
 case 'go':go(v,heroID,v==='incidencias'?'activos':'todos');break;
 case 'back':if(previous&&previous.view!==ui.view)go(previous.view,previous.id,previous.filter);else go(ui.client?'cliente':'inicio');break;
 case 'metric':v==='incidencias'?go(v,heroID,'activos'):go('viajes',heroID,v);break;
 case 'detail':go('viaje',v);break;
 case 'map':go('mapa',v);break;
 case 'track':if(ui.view!=='mapa')go('mapa',v);ui.id=v;ui.panel=true;if(ui.mode==='lista'||!filtered().includes(t)){ui.mode='mapa';ui.filter='todos'}render(false);if(innerWidth<761)document.querySelector('.unitpanel')?.scrollIntoView({behavior:'smooth'});break;
 case 'closepanel':ui.mode='mapa';ui.panel=false;render(false);break;
 case 'mode':ui.panel=false;ui.mode=v;render(false);break;
 case 'layers':$('.cities').toggleAttribute('hidden');break;
 case 'pick':ui.id=v;ui.leg=t.step||0;if(!filtered().includes(t))ui.filter='todos';render(false);if(innerWidth<761)document.querySelector('.dispatch-center,.client > .stack:last-child')?.scrollIntoView({behavior:'smooth'});break;
 case 'filter':ui.filter=v;ui.limit=25;ui.leg=0;ui.panel=false;render(false);if($('.qscroll'))$('.qscroll').scrollTo(0,0);break;
 case 'more':ui.limit+=30;render(false);break;
 case 'leg':ui.leg=+v;render(false);break;
 case 'search':searchUI();break;
 case 'role':roles();break;
 case 'monitor':ui.client=false;go('inicio');break;
 case 'client':case 'clienttrip':ui.client=true;go('cliente',v||heroID);break;
 case 'close':dlg.close();break;
 case 'unit':dlg.className='unit';dlg.removeAttribute('aria-labelledby');dlg.setAttribute('aria-label','Ficha de unidad');dlg.innerHTML=unitPanel(t);dlg.showModal();break;
 case 'review':review(v);break;
 case 'approve':decision(v,true);break;
 case 'discard':decision(v,false);break;
 case 'issue':case 'notify':case 'note':case 'contact':editRecord(a,v);break;
 case 'issuepick':editRecord('issue');break;
 case 'saveRecord':$('#edit').requestSubmit();break;
 case 'resolve':{let o=db.issues[+v];o.state=o.state==='Abierta'?'En seguimiento':'Resuelta';record(o.id,'Incidencia · '+o.state,o.title);render(false);toast('Incidencia actualizada');break}
 case 'share':share(t);break;
 case 'copy':{
 keepLink(v);const inp=$('#url');try{await navigator.clipboard.writeText(inp.value);el.textContent='Copiado';toast('Enlace de prueba copiado')}catch{inp.focus();inp.select();if(document.execCommand('copy'))el.textContent='Copiado';else el.textContent='Usa Ctrl+C'}break}
 case 'preview':keepLink(v);dlg.close();location.hash='s/'+linkKey;break;
 case 'sendlink':{
 const to=Array.from(dlg.querySelectorAll('[name=dest]:checked'),el=>el.value);
 keepLink(v);
 if(to.length){
 if(!ui.client&&to.includes('cliente'))db.notices[v]='Se compartió el seguimiento de '+v+'. '+(t.eta==='—'?'Ubicación por confirmar.':'Llegada estimada a las '+t.eta+' h.');
 record(v,'Seguimiento compartido en la demo',to.map(x=>x==='cliente'?t.company:'Recepción de '+leg(t).b).join(' · '),ui.client?'Rosa García':'Andrea M.');
 }
 dlg.close();render(false);toast((to.length?'Envío simulado':'Enlace guardado')+' · '+v);break}
 case 'revoke':{let id=db.links[v].id;delete db.links[v];record(id,'Enlace desactivado');dlg.close();render(false);toast('Enlace desactivado');break}
 case 'addleg':{let last=form.legs.at(-1),start=mins(last.prog.at(-1))+30;
 if(start>1319){toast('El nuevo tramo debe terminar el mismo día.');return}
 let r=rutas.findIndex(([a])=>a===last.b);let l=tramo(Math.max(r,0),[0,20,45,120].map(x=>hora(x+start)));
 if(r<0)Object.assign(l,{a:last.b,patio:last.b,carga:last.b,b:'',r:-1,via:'',lugar:'Ruta personalizada'});
 form.legs.push(l);render(false);$('#fields section:last-of-type').scrollIntoView({behavior:'smooth'});break}
 case 'removeleg':form.legs.splice(+v,1);render(false);break;
 case 'draft':db.drafts=[structuredClone(form),...db.drafts.filter(d=>d.id!==form.id)];save();render(false);toast('Borrador guardado · '+form.id);break;
 case 'newplan':form=blankPlan();render();break;
 case 'resume':form=structuredClone(db.drafts.find(d=>d.id===v));render();break;
 case 'create':submitPlan();break;
 case 'milestone':milestone(t);break;
 case 'stamp':stamp(t);break;
 case 'resetok':db=seed();form=null;ui.client=false;save();go('inicio');toast('Demo restablecida');break;
 default:extra(a);
 }
});
readRoute();
