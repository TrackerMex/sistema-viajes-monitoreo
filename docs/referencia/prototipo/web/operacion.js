'use strict';
function matches(t,f){
 return f==='todos'||f==='activos'&&active(t)||f==='ruta'&&moving(t)||f==='alertas'&&['gps','riesgo','retraso'].includes(t.s)||f===t.s||f==='hoy'&&t.date===DIA||f==='futuros'&&t.date>DIA
}
const filtered=()=>db.trips.filter(t=>ui.client?t.company===empresa:ui.view==='mapa'?active(t)||t.id===ui.id:ui.view==='despacho'?t.s!=='fin':true).filter(t=>matches(t,ui.filter));
const filters=opts=>`<div class="filters">${opts.map(([k,n])=>btn('filter:'+k,n,'',ui.filter===k?'dark sm':'sm outline',`aria-pressed="${k===ui.filter}"`)).join('')}</div>`;
const prog=t=>`<div class="progress"><i style="width:${t.pct}%"></i></div>`;
function tripCard(t,map){
 let l=leg(t);
 return `<button class="tripcard ${t.id===ui.id?'sel':''}" data-do="${map?'track':'pick'}:${t.id}"><div class="between"><strong>${map?face(t.avatar,29)+' '+driver(t):t.id}</strong>${map?`<strong>${t.vel==null?'—':t.vel+' km/h'}</strong>`:badge(t)}</div><small>${map?t.unit+' · '+t.id:esc(t.company)+' · '+fecha(t.date)}</small>
 <div class="route">${map?badge(t):route(l)}<small>${map?t.pct+'%':l.prog[3]+' h'}</small></div>
 ${map?prog(t):`<div class="flow">${face(t.avatar,24)}${driver(t)} · ${t.unit}</div>`}</button>`;
}
function queue(list,map=false){
 let data=list.slice(0,ui.limit);
 if(list.length&&!data.find(t=>t.id===ui.id))data=[list.find(t=>t.id===ui.id),...data].filter(Boolean);
 return `<div class="queue stack"><h3>${ui.client?'Viajes de la empresa':map?'Unidades':'Cola de viajes'} <span class="muted">${list.length}</span></h3>
 ${filters(ui.client?[['todos','Todos'],['hoy','Hoy'],['futuros','Próximos']]:map?[['todos','Todas'],['ruta','En ruta'],['alertas','Alertas']]:[['todos','Todos'],['alertas','Alertas'],['plan','Programados']])}
 <div class="qscroll">${data.map(t=>tripCard(t,map)).join('')||empty('Sin resultados para este filtro.')}${list.length>ui.limit?btn('more','Mostrar más','','outline'):''}</div></div>`;
}
function actions(){
 return `<div class="reviewlist card stack"><div class="flow">${orb}<div><h3>Acciones propuestas</h3><small>${pending().length} por aprobar</small></div></div>
 ${propuestas.map(p=>`<section class="action"><div class="flow violet">${ico(p.icon)}${p.id}</div><h4>${p.title}</h4><p>${p.body}</p><span class="badge ok">${p.benefit}</span>
 ${db.decisions[p.id]?`<div class="flow">${ico('CircleCheck')}${db.decisions[p.id]==='ok'?p.ok:'Descartada'}</div>`:`<div class="flow wrap">${btn('review:'+p.id,'Revisar','','dark sm')}${btn('pick:'+p.id,'Ubicar','','outline sm')}${btn('discard:'+p.id,'Descartar','','plain')}</div>`}</section>`).join('')}</div>`;
}
function dispatch(){
 const list=filtered(), t=current();
 return `<div class="opgrid">${queue(list)}<div class="stack dispatch-center">${list.length?mapView(t,'dispatch',list):empty('No hay viajes seleccionados.')}${timeline(true)}</div>${actions()}</div>`;
}
function unitPanel(t,inline=false){
 const l=leg(t);
 return `<div class="unitpanel stack ${inline?'float':''}"><div class="between"><div><div class="eyebrow green">${t.id} · ${t.gps==='—'?'Programado':'GPS '+t.gps}</div><h2>${t.unit} · Caja seca</h2></div>${ib(inline?'closepanel':'close','X','Cerrar ficha')}</div>
 <div class="smalltruck">${badge(t)}<img src="assets/tracto.webp" alt="Unidad ${t.unit}"></div>
 <div class="flow">${face(t.avatar,38)}<div><strong>${esc(t.name)}</strong><small>${t.geo} · ${t.unit}</small></div></div>
 <div class="pair">${[['Velocidad',t.vel==null?'—':t.vel+' km/h'],['Último GPS',t.gps],['Avance',t.pct+'%'],['ETA',t.eta]].map(([a,b])=>`<div><small>${a}</small><h2>${b}</h2></div>`).join('')}</div>
 <div><div class="between"><strong>${route(l)}</strong><small>${t.pct}%</small></div>${prog(t)}<small>${l.via} · ${esc(l.lugar)}</small></div>
 <div class="pairbuttons">${btn('detail:'+t.id,'Ver viaje','Package','dark')}${btn('share:'+t.id,'Compartir','Share2','outline')}</div></div>`;
}
function tracking(){
 const list=filtered(),t=current();
 return `<div class="tracking ${ui.mode}">${ui.mode!=='lista'?queue(list,true):''}
 ${ui.mode==='lista'?listPage(true):list.length?`<div class="trackbox">${mapView(t,'wide',list)}${ui.panel||ui.mode==='mixta'?unitPanel(t,true):''}</div>`:empty('No hay ubicaciones disponibles.')}</div>`;
}
function listPage(fromMap=false){
 const list=filtered();
 return `<section class="stack tablearea"><div class="between wrap">${filters(fromMap?[['todos','Todas'],['ruta','En ruta'],['alertas','Alertas']]:[['todos','Todos'],['activos','Activos'],['ruta','En ruta'],['riesgo','En riesgo'],['retraso','Con retraso'],['gps','Sin GPS'],['plan','Programados'],['fin','Completados']])}<small>${list.length} viajes</small></div>
 <div class="scroll"><table><thead><tr>${['Folio','Ruta','Operador','Unidad','Cita','ETA','Estado',''].map(n=>`<th>${n}</th>`).join('')}</tr></thead><tbody>${list.slice(0,ui.limit).map(t=>`<tr data-do="${fromMap?'track':'detail'}:${t.id}"><td>${btn((fromMap?'track:':'detail:')+t.id,t.id,'','link')}<small>${fecha(t.date)}</small></td><td><strong>${route(leg(t))}</strong><small>${esc(t.company)}</small></td><td><div class="flow">${face(t.avatar,27)}${driver(t)}</div></td><td>${t.unit}</td><td>${leg(t).prog[3]}</td><td>${t.eta}</td><td>${badge(t)}</td><td>${ico('ChevronRight')}</td></tr>`).join('')}</tbody></table></div>${list.length>ui.limit?btn('more','Cargar más viajes','','outline'):list.length?'':empty('No hay viajes para este filtro.')}</section>`;
}
function schedule(t,client=false){
 const l=t.legs[ui.leg]||leg(t),n=t.legs.indexOf(l);
 return `<section class="card sheet"><div class="between wrap"><h3>Programado vs. real</h3>${tabs(t.legs.map((_,i)=>[i,'Tramo '+(i+1)]),n,'leg')}</div><p>${route(l)} · ${esc(l.via)}</p>
 <div class="scroll"><table><thead><tr><th>Hito</th><th>Programado</th><th>Real</th><th>Diferencia</th></tr></thead><tbody>
 ${['Salida de patio','Llegada a carga','Salida de carga','Descarga'].map((h,i)=>{
 let time=l.real[i],d=mins(time)-mins(l.prog[i]);
 return `<tr><td>${h}<small>${esc([l.patio,l.carga,l.carga,l.b][i])}</small></td><td>${l.prog[i]}</td><td>${time||'—'}</td><td class="${!time?'muted':d>0?'red':'green'}">${time?`${d>0?'+':''}${d} min`:'Pendiente'}</td></tr>`}).join('')}</tbody></table></div>
 ${l.instr&&ui.view!=='compartido'?`<div class="notice">${esc(l.instr)}</div>`:''}
 ${!client&&t.created&&n===(t.step||0)&&t.s!=='fin'?btn('milestone:'+t.id,'Registrar horario real','Clock3','dark'):''}</section>`;
}
function logRows(rows){
 return `<div class="logs">${rows.map((e,i)=>`<div class="log"><i>${ico(i?'Check':'Activity',15)}</i><div><div class="between"><strong>${esc(e.title)}</strong><small>${e.when}</small></div><small>${esc(e.actor)}${e.note?' · '+esc(e.note):''}</small></div></div>`).join('')}</div>`;
}
function detail(){
 const t=current(),l=leg(t),p=propuestas.find(p=>p.id===t.id),decision=db.decisions[t.id];
 const explanation=t.rerouted?'Se aprobó el desvío por el libramiento. La nueva llegada estimada está dentro de la ventana de 12:00 a 13:00.':p?p.body:t.s==='plan'?'El viaje está en la cola de despacho. Registra la salida de patio para iniciar el seguimiento.':t.s==='fin'?'La descarga quedó registrada. El viaje concluyó.':t.s==='riesgo'||t.s==='retraso'?'La llegada estimada supera la cita de descarga. Revisa el avance con el operador.':t.s==='gps'?'Falta confirmar la ubicación de la unidad.':'La unidad se encuentra dentro del horario previsto.';
 return `<div class="focusgrid details"><div class="stack">${vehicle(t,true)}${schedule(t)}</div><div class="stack">
 <div class="card reviewlist stack"><div class="flow">${orb}<h3>Motor de reglas</h3></div><h2>${t.rerouted?'Desvío aprobado':t.s==='riesgo'?'Riesgo de entrega':estados[t.s]}</h2><p>${explanation}</p>
 <div class="pair"><div><small>Monitorista</small><strong>${t.geo}</strong></div><div><small>Incidencias abiertas</small><strong>${openIssues().filter(i=>i.id===t.id).length}</strong></div></div>
 ${p&&!decision?btn('review:'+t.id,'Revisar propuesta','Route','dark'):''}
 ${db.notices[t.id]?`<div class="notice green">${ico('CheckCheck')} Aviso registrado para el cliente</div>`:btn('notify:'+t.id,'Avisar al cliente','MessageSquareText','outline')}</div>
 <section class="card sheet"><div class="between"><h3>Bitácora del viaje</h3>${btn('note:'+t.id,'Añadir nota','Plus','link')}</div>${logRows(events(t))}</section></div></div>`;
}
function issues(){
 const items=db.issues.map((x,i)=>({...x,i})).filter(o=>ui.filter==='todos'||(ui.filter==='activos'?o.state!=='Resuelta':o.state===ui.filter));
 return `<div class="stack"><div class="between wrap">${filters([['activos','Activas'],['Abierta','Abiertas'],['En seguimiento','En seguimiento'],['Resuelta','Resueltas'],['todos','Todas']])}${btn('issuepick','Nueva incidencia','Plus','dark')}</div><div class="issuegrid">${items.map(i=>`<section class="card sheet stack"><div class="between">${btn('detail:'+i.id,i.id,'Truck','link')}<span class="badge ${i.state==='Resuelta'?'ok':i.severity==='Alta'?'retraso':'riesgo'}">${i.state==='Resuelta'?'Resuelta':'Prioridad '+i.severity.toLowerCase()}</span></div><div><h3>${esc(i.title)}</h3><p>${esc(i.note)}</p></div><div class="between wrap"><small>${i.when} · ${i.state}</small>${i.state==='Resuelta'?'':btn('resolve:'+i.i,i.state==='Abierta'?'Dar seguimiento':'Resolver','Check','outline sm')}</div></section>`).join('')||empty('No hay incidencias en esta vista.')}</div></div>`;
}
function logPage(){
 const rows=[...db.events,...db.issues.filter(i=>!i.created).map(i=>({id:i.id,title:i.title,when:i.when,note:i.note,actor:'Monitoreo'})).sort((a,b)=>mins(b.when)-mins(a.when))];
 return `<section class="stack logbook"><div class="between wrap"><h3>Actividad de la operación</h3>${btn('note:','Añadir nota','NotebookPen','dark')}</div>${rows.map(e=>`<button class="logrow" data-do="detail:${e.id}"><span>${e.when}</span><span class="violet">${e.id}</span><div><strong>${esc(e.title)}</strong><small>${esc(e.actor)} · ${esc(e.note)}</small></div>${ico('ChevronRight')}</button>`).join('')}</section>`;
}
