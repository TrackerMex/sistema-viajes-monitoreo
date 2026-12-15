'use strict';
let form=null;
function blankPlan(){
 let id=48340;while(trip('TN-'+id)||db.drafts.some(d=>d.id==='TN-'+id))id++;
 return {id:'TN-'+id,date:'2026-12-16',unit:'TN-118',name:'Rosa Delgado',legs:[tramo(0,['05:30','07:00','08:30','11:45'])]};
}
function problems(){
 let errors=[],prev=-1;
 if(!form.date||form.date<DIA)errors.push('Elige una fecha a partir del 15 de diciembre.');
 form.legs.forEach((l,i)=>{
 if(![l.a,l.b,l.carga,l.patio,l.via,...l.prog].every(x=>x?.trim()))errors.push(`Completa los datos del tramo ${i+1}.`);
 if(l.a.trim().toLowerCase()===l.b.trim().toLowerCase())errors.push(`El origen y el destino deben ser distintos en el tramo ${i+1}.`);
 const times=l.prog.map(mins);
 if(times.some((m,j)=>m<=(j?times[j-1]:prev)))errors.push(`Revisa el orden de los horarios del tramo ${i+1}.`);
 prev=times.at(-1);
 });
 for(const t of db.trips){
 if(t.date!==form.date||t.s==='fin'||(t.unit!==form.unit&&t.name!==form.name))continue;
 const end=Math.max(mins(t.legs.at(-1).prog[3]),mins(t.eta));
 if(mins(form.legs[0].prog[0])<end&&prev>mins(t.legs[0].prog[0]))errors.push(`${t.unit===form.unit?t.unit:t.name} ya tiene el viaje ${t.id} hasta las ${hora(end)}.`);
 }
 return errors;
}
const opts=(values,selected)=>values.map(([v,label])=>`<option value="${esc(v)}" ${v==selected?'selected':''}>${esc(label)}</option>`).join('');
const field=(label,key,value,type='text',attrs='')=>`<label>${label}<input type="${type}" name="${esc(key)}" value="${esc(value)}" maxlength="80" ${attrs}></label>`;
const select=(label,key,values,selected)=>`<label>${label}<select name="${key}">${opts(values,selected)}</select></label>`;
function planSummary(){
 let errors=problems();
 return `<h3>Resumen del viaje</h3><small>${form.id} · ${form.date?fecha(form.date):'Sin fecha'} · ${form.unit}</small>
 ${form.legs.map((l,i)=>`<div class="item"><small>Tramo ${i+1}</small><strong>${route(l)}</strong><small>${l.prog[0]} – ${l.prog[3]}</small></div>`).join('')}
 <hr><h4>Validaciones</h4>${errors.length?errors.map(e=>`<p class="error">${ico('CircleAlert',16)} ${esc(e)}</p>`).join(''):`<p class="green">${ico('Check',17)} Horarios en orden</p><p class="green">${ico('Check',17)} Unidad y operador disponibles</p>`}
 <hr><p>Al enviar, el viaje aparecerá en despacho y en la vista del cliente. Monitoreo registrará los horarios reales.</p>`;
}
function planPage(){
 form??=blankPlan();
 let people=personas.filter(a=>a[0].startsWith('TN'));
 return `<div class="planlayout"><div class="stack" id="fields"><section class="card sheet stack">
 <div class="between"><h3>Datos generales</h3><span class="badge plan">${form.id}</span></div><p>${empresa} · Horarios de CDMX</p>
 <div class="fields three">${field('Fecha de inicio','date',form.date,'date','min="'+DIA+'"')}${select('Unidad','unit',people.map(([u])=>[u,u]),form.unit)}${select('Operador','name',people.map(([,n])=>[n,n]),form.name)}</div></section>
 ${form.legs.map((l,i)=>`<section class="card sheet stack">
 <div class="between wrap"><h3>Tramo ${i+1}</h3>${form.legs.length>1?btn('removeleg:'+i,'Quitar tramo','Trash2','plain red'):''}</div>
 ${select('Ruta frecuente',i+'.r',[...rutas.map(([a,b],j)=>[j,a+' → '+b]),[-1,'Personalizada']],l.r)}
 <div class="fields">${field('Origen',i+'.a',l.a)}${field('Destino',i+'.b',l.b)}${field('Patio de salida',i+'.patio',l.patio)}${field('Punto de carga',i+'.carga',l.carga)}${field('Carretera',i+'.via',l.via)}${field('Distancia en km',i+'.km',l.km,'number','min="1" max="5000" required')}</div>
 <h4>Horarios programados</h4><div class="fields four">${['Salida de patio','Cita de carga','Salida de carga','Descarga'].map((a,j)=>field(a,i+'.prog.'+j,l.prog[j],'time')).join('')}</div>
 <label>Instrucciones para el operador<textarea rows="2" name="${i}.instr" placeholder="Sellos, acceso, contacto en patio…" maxlength="400">${esc(l.instr)}</textarea></label>
 </section>`).join('')}<div class="between wrap">${btn('addleg','Agregar tramo','Plus','outline')}${btn('create','Enviar a monitoreo','Send','primary')}</div></div>
 <div class="stack sticky"><section class="card reviewlist" id="preview" aria-live="polite">${planSummary()}</section>${db.drafts.length?`<section class="card sheet stack"><h3>Borradores</h3>${db.drafts.map(d=>btn('resume:'+d.id,d.id+' · '+d.unit,'FileText','outline')).join('')}${btn('newplan','Nuevo borrador','Plus','link')}</section>`:''}</div></div>`;
}
function onField(el){
 let [i,k,j]=el.name.split('.'),v=el.value;
 if(!k)form[i]=v;
 else if(k==='r'){
 let l=form.legs[i];form.legs[i]=v==='-1'?{...l,r:-1,lugar:'Ruta personalizada'}:tramo(+v,l.prog,[],{instr:l.instr});render(false);return;
 }else if(k==='prog')form.legs[i].prog[j]=v;
 else{
 form.legs[i][k]=k==='km'?Number(v):v;
 if(['a','b'].includes(k)){form.legs[i].r=-1;form.legs[i].lugar='Ruta personalizada';$(`[name="${i}.r"]`).value='-1'}
 }
 $('#preview').innerHTML=planSummary();
}
function submitPlan(){
 let err=problems();
 if(err.length){toast(err[0]);return}
 for(let el of document.querySelectorAll('#fields input'))if(!el.reportValidity())return;
 let t={...structuredClone(form),company:empresa,avatar:personas.find(p=>p[1]===form.name)[2],s:'plan',pct:0,vel:null,eta:form.legs[0].prog[3],gps:'—',geo:'GEO-04',created:true};
 db.trips.unshift(t);db.drafts=db.drafts.filter(d=>d.id!==t.id);record(t.id,'Planificación recibida',`${t.legs.length} tramo(s) · ${t.unit}`,ui.client?'Rosa García':'Andrea M.');form=null;go(ui.client?'cliente':'despacho',t.id);toast(t.id+' enviado a la cola de despacho');
}
function clientPage(){
 let list=filtered(),t=current(),l=leg(t);
 return `<div class="splitgrid client">${queue(list)}${list.length?`<div class="stack"><section class="card stack"><div class="between wrap"><div><div class="eyebrow">${t.id} · ${t.unit}</div><h2>${route(l)}</h2></div>${badge(t)}</div>
 <div class="between wrap"><div class="flow">${face(t.avatar)}${driver(t)}</div><div class="flow">Cita ${l.prog[3]} <strong>ETA ${t.eta}</strong></div></div>${prog(t)}
 ${db.notices[t.id]?`<div class="notice"><strong>Aviso de monitoreo</strong><p>${esc(db.notices[t.id])}</p></div>`:''}
 <div class="flow wrap">${btn('share:'+t.id,'Compartir con mi equipo','Share2','primary')}${btn('contact:'+t.id,'Escribir a monitoreo','MessageSquareText','outline')}</div></section>${schedule(t,true)}
 ${mapView(t,'single')}</div>`:empty('Sin viajes para este periodo.')}</div>`;
}
