'use strict';
const $=s=>document.querySelector(s);
const esc=x=>String(x??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const ico=(key,size=18)=>`<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${icons[key]||''}</svg>`;
const btn=(a,txt,ic='',cls='',att='')=>`<button type="button" class="btn ${cls}" data-do="${esc(a)}" ${att}>${ic?ico(ic,17):''}${txt}</button>`;
const ib=(a,ic,label,cls='',size=19)=>`<button type="button" class="ib ${cls}" data-do="${esc(a)}" aria-label="${esc(label)}" title="${esc(label)}">${ico(ic,size)}</button>`;
const face=(n,size=32)=>`<span class="face" style="width:${size}px;height:${size}px;background-position:${(n%3)*50}% ${Math.floor(n/3)*50}%" aria-hidden="true"></span>`;
const badge=t=>`<span class="badge ${t.s}">${ico(({riesgo:'TriangleAlert',ok:'Check',gps:'WifiOff',retraso:'Clock3',plan:'CalendarDays',fin:'CircleCheck'})[t.s],14)}${estados[t.s]}</span>`;
const empty=msg=>`<div class="empty">${ico('CircleCheck',23)}${esc(msg)}</div>`;
const route=l=>`${esc(l.a)} <span class="arrow">→</span> ${esc(l.b)}`;
const driver=t=>esc(t.name.split(' ').slice(0,2).join(' '));
const orb='<span class="orb" aria-hidden="true"><i></i></span>';
const heroID='TN-48291';
const pages={inicio:'Buenos días, Andrea',despacho:'Despacho',mapa:'Seguimiento en vivo',viajes:'Viajes',viaje:'Viaje',incidencias:'Incidencias',bitacora:'Bitácora',planificar:'Planificar viaje',cliente:'Mis viajes',compartido:'Seguimiento'};
const navItems=[['inicio','LayoutGrid','Inicio'],['viajes','Package','Viajes'],['despacho','Send','Despacho'],['mapa','MapPinned','Seguimiento en vivo'],['planificar','CalendarDays','Planificar viaje'],['incidencias','TriangleAlert','Incidencias'],['bitacora','BookOpenText','Bitácora']];
function sidebar(){
 const list=ui.client?[['cliente','LayoutGrid','Mis viajes'],['planificar','CalendarPlus','Planificar viaje']]:navItems;
 let real=ui.view==='viaje'?'viajes':ui.view;
 return `<aside class="rail"><button title="TrackerMex · Inicio" aria-label="TrackerMex · Inicio" data-do="go:${ui.client?'cliente':'inicio'}"><img class="brand" src="assets/tracker.svg" alt=""></button><nav>${list.map(([v,k,n],i)=>`${i===4?'<hr>':''}<button type="button" data-do="go:${v}" class="navbtn ${real===v?'selected':''}" aria-label="${n}" ${real===v?'aria-current="page"':''}>${ico(k,21)}${v==='incidencias'&&openIssues().length?`<b>${openIssues().length}</b>`:''}<span>${n}</span></button>`).join('')}</nav>
 <div class="bottomnav">${ib('help','CircleHelp','Ayuda')}${ib('prefs','Settings','Ajustes')}<button class="profile" aria-label="Cambiar perfil" data-do="role">${face(ui.client?7:6,37)}</button></div></aside>`;
}
function header(){
 const v=ui.view, t=current(), home=v==='inicio', detail=v==='viaje';
 const subtitle=home?'Martes, 15 de diciembre · 11:58 h · CDMX':detail?`Viajes / ${t.company}`:ui.client?empresa:`Operación / ${pages[v]}`;
 const title=detail?'Viaje '+t.id:pages[v];
 const search=`<button class="search" data-do="search" aria-label="Buscar viajes">${ico('Search')}<span>Buscar viaje, unidad…</span><kbd>Ctrl K</kbd></button>`;
 const roles=`<button class="roles" data-do="role" aria-label="${ui.client?'Vista cliente':'Monitoreo'}">${ui.client?face(7,24):orb}<span>${ui.client?'Vista cliente':'Monitoreo'}</span>${ico('ChevronDown',15)}</button>`;
 const alert=`<button class="ib border bell" data-do="alerts" aria-label="Notificaciones">${ico('Bell',19)}${!db.seen&&openIssues().length?`<b>${openIssues().length}</b>`:''}</button>`;
 let tools=search+roles+btn('go:planificar',ui.client?'Planificar viaje':'Nuevo viaje','Plus','primary');
 if(detail)tools=btn('map:'+t.id,'Ver en mapa','MapPin','outline')+btn('issue:'+t.id,'Registrar incidencia','TriangleAlert','outline')+btn('share:'+t.id,'Compartir seguimiento','Share2','primary');
 if(v==='mapa')tools=search+tabs([['mapa','Mapa'],['mixta','Mixta'],['lista','Lista']],ui.mode,'mode')+btn('share:'+t.id,'Compartir ETA','Share2','outline');
 if(v==='planificar')tools=roles+btn('draft','Guardar borrador','Save','outline')+btn('create','Enviar a monitoreo','Send','primary');
 return `<header><div class="h-title">${detail||v==='planificar'?ib('back','ChevronLeft','Volver','border'):''}<div><div class="eyebrow">${esc(subtitle)}</div><h1>${esc(title)}</h1></div></div><div class="tools">${tools}${ui.client||v==='planificar'?'':alert}</div></header>`;
}
const tabs=(choices,val,a)=>`<div class="tabs">${choices.map(([x,label])=>btn(a+':'+x,label,'',val===x?'on':'',`aria-pressed="${val===x}"`)).join('')}</div>`;
function metrics(){
 const all=db.trips, n=state=>all.filter(t=>t.s===state).length,N=all.filter(active).length,M=all.filter(moving).length;
 let items=[['Viajes activos',N,'+'+((N/197-1)*100).toFixed(1)+'%','lime','vs. 197 el martes pasado','activos'],['En ruta',M,Math.round(100*M/N)+'%','neutral','unidades en movimiento','ruta'],['Completados',n('fin'),'+'+Math.round(100*(n('fin')/55-1))+'%','lime','entregas de hoy','fin'],['Con retraso',n('retraso'),'+6','retraso','desde las 09:00 h','retraso'],['En riesgo',n('riesgo'),'ETA','riesgo','fuera de ventana','riesgo'],['Incidencias',openIssues().length,openIssues().filter(i=>i.severity==='Alta').length+' altas','retraso','pendientes de cierre','incidencias']];
 return `<div class="metrics">${items.map(([title,num,delta,color,sub,filter])=>`<button data-do="metric:${filter}"><div class="eyebrow">${title}</div><div class="metric">${num}<span class="badge ${color}">${color==='lime'?ico('TrendingUp',14):''}${delta}</span></div><small>${sub}</small></button>`).join('')}</div>`;
}
function journey(t){
 const l=leg(t), time=(n)=>l.real[n]||l.prog[n];
 const steps=[[l.patio,time(0)],[l.carga,time(1)],[t.s==='plan'?'Salida de carga':t.created&&active(t)&&l.real.length<3?(l.real.length===1?'Salida de patio':'En carga'):l.lugar,t.s==='plan'?time(2):t.s==='fin'?'Paso validado':l.via+' · '+t.gps],[l.b,t.s==='fin'?time(3):t.s==='plan'?time(3):t.eta==='—'?'Por confirmar':'ETA '+t.eta]];
 return `<div class="journey ${t.s}route"><div class="road"></div>${steps.map(([a,b],j)=>`<div class="stop ${j===2&&active(t)?'now':''}"><i>${j===2&&active(t)?ico('Truck',17):''}</i><strong title="${esc(a)}">${a==='San Juan del Río'?'San Juan<span class="fullcity"> del Río</span>':esc(a)}</strong><small>${esc(b)}</small></div>`).join('')}</div>`;
}
function vehicle(t,detail=false){
 const l=leg(t), time=l.prog[3], delta=mins(t.eta)-mins(time);
 const delay=t.eta==='—'?'Sin señal':t.s==='plan'?'Por iniciar':t.rerouted?'En ventana':delta>0?'+'+delta+' min':delta===0?'Puntual':delta+' min';
 const focus=t.id===heroID;
 let velocity=t.vel==null?'—':t.vel+' km/h';
 return `<section class="vehicle card">
 <div class="vtop"><div class="vname"><div class="flow wrap">${btn((detail?'unit:':'detail:')+t.id,`${t.id}${detail?' · '+t.unit:' · Ver viaje'}`,'Package','taglink')}${badge(t)}</div>
 <h2>${route(l)}</h2><p>${esc(t.company)} · Tramo ${(t.step||0)+1} de ${t.legs.length}</p></div>
 <div class="arrivals"><div><span>Cita</span><strong>${time}</strong><small>Descarga</small></div><div class="${t.s==='ok'||t.s==='fin'?'green':t.s==='plan'?'violet':'red'}"><span>${t.s==='fin'?'Entrega':'ETA actual'}</span><strong>${t.eta}</strong><small>${delay}</small></div></div></div>
 <div class="stage"><div class="callouts left"><button data-do="unit:${t.id}" class="bubble driver">${face(t.avatar,32)}<div><strong>${driver(t)}</strong><small>${t.unit}</small></div></button>
 <div class="bubble"><span>${ico('Gauge',14)}Velocidad</span><strong>${velocity}</strong></div></div>
 <button class="truck" data-do="unit:${t.id}" aria-label="Ver ficha de ${t.unit}"><img src="assets/tracto.webp" alt="Tractocamión con caja seca"></button>
 <div class="callouts right"><div class="bubble"><span>${ico('Satellite',14)}Último GPS</span><strong>${t.gps}${t.gps==='—'?'':' h'}</strong></div>
 <div class="bubble"><span>${ico('Route',14)}Restante</span><strong>${t.s==='gps'?'—':Math.round(l.km*(100-t.pct)/100)+' km'}</strong></div></div></div>
 <div class="understage"><button data-do="${focus&&!db.decisions[t.id]?'review:'+t.id:'map:'+t.id}" class="routechip">${ico(focus?'Route':'MapPin',15)}${focus&&!db.decisions[t.id]?'Desvío sugerido · −31 min':t.rerouted?'Desvío aprobado · −31 min':'Ver recorrido'}</button></div>${journey(t)}</section>`;
}
function summary(){
 let q=pending(),risk=db.trips.filter(t=>t.s==='riesgo').length;
 const causes=[[risk-11,'Salidas de carga tardías'],[5,'Unidades sin señal GPS'],[4,'Citas de carga empalmadas'],[2,'Incidencias de prioridad alta']];
 return `<section class="summary card"><div class="between"><div class="flow">${orb}<div><h3>Resumen operativo</h3><small>Motor de reglas · 11:56 h</small></div></div>${ib('rules','Ellipsis','Ver reglas')}</div>
 <h2>${risk} viajes podrían llegar tarde.</h2>
 <div class="causes">${causes.map(([n,label])=>`<div><b>${String(n).padStart(2,'0')}</b><span>${label}</span><i><em style="width:${n*13}%"></em></i></div>`).join('')}</div>
 <div class="eyebrow">Por aprobar <span>· ${q.length}</span></div>
 <div class="proposals">${q.map(p=>`<button data-do="review:${p.id}">${ico(p.icon,17)}<span>${p.short}</span><small>${p.id}</small>${ico('ChevronRight',15)}</button>`).join('')||empty('Todas las propuestas están atendidas.')}</div>
 <div class="flow wrap">${btn('go:despacho',q.length?'Revisar propuestas':'Ver despacho','','primary')}${btn('go:bitacora','Ver bitácora','','plain')}</div></section>`;
}
function timeline(compact=false){
 let trips=['TN-48291','LB-31077','TN-48305','TN-48311'].map(trip);
 trips=trips.slice(0,3);
 return `<section class="timeline card ${compact?'compact':''}"><div class="between"><h3>${compact?'Turno de operadores':'Cronograma de viajes'}</h3>${btn(compact?'go:viajes':'go:despacho',compact?'Ver viajes':'Abrir despacho','','link')}</div>
 <div class="gantt"><span>Operador</span><div class="axis">${['06:00','08:00','10:00','11:58','14:00','16:00','18:00'].map((h,i)=>`<span style="left:${i*100/6}%">${h}</span>`).join('')}</div>
 ${trips.map(t=>{
 const l=leg(t),start=Math.max(0,(mins(l.real[2])-360)/7.2),end=(mins(t.eta==='—'?l.prog[3]:t.eta)-360)/7.2;
 return `<button class="flow who" data-do="detail:${t.id}">${face(t.avatar,29)}<span><strong>${driver(t)}</strong><small>${t.unit}</small></span></button><div class="barline"><i style="left:${Math.max(0,(mins(l.real[0])-360)/7.2)}%;width:${(mins(l.real[2])-mins(l.real[0]))/7.2-1}%"></i><button class="bar ${t.s}" style="left:${start}%;width:${Math.max(15,end-start)}%" data-do="detail:${t.id}">${t.id}<span>${t.rerouted?'−31 min':t.s==='riesgo'?'+55 min':t.s==='retraso'?'Detenido':estados[t.s]}</span></button></div>`}).join('')}</div></section>`;
}
function dashboard(){
 return metrics()+`<div class="focusgrid">${vehicle(trip(heroID))}${summary()}</div><div class="lowgrid">${mapView(trip(heroID),'mini')}${timeline()}</div>`;
}
