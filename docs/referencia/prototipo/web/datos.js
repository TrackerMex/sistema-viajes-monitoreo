'use strict';
// El reloj de la simulación se mantiene fijo para poder repetir cada escenario.
const DIA='2026-12-15', HORA='11:58', CLAVE='tracker-mex-demo-v1', empresa='Transportes del Norte';
const estados={riesgo:'En riesgo',retraso:'Con retraso',gps:'Sin GPS',ok:'En tiempo',plan:'Programado',fin:'Completado'};
const rutas=[
 ['Tepotzotlán','Querétaro','57D',182,'San Juan del Río'],
 ['León','Celaya','45D',108,'Silao'],
 ['Pachuca','Tula','Arco Norte',94,'Ajacuba'],
 ['CDMX','Toluca','15D',67,'La Marquesa'],
 ['Querétaro','León','45D',178,'Irapuato'],
 ['CDMX','Puebla','150D',132,'Río Frío'],
 ['Morelia','Toluca','15D',230,'Zitácuaro'],
 ['Cuautitlán','Pachuca','85D',91,'Tecámac'],
 ['Querétaro','San Luis Potosí','57',205,'San José Iturbide']
];
const personas=[['TN-101','Juan Pérez Martínez',0],['LB-201','Carlos Ramírez',1],['TN-205','Ana Torres',2],['TN-102','Luis Hernández',3],['LB-207','Miguel Soto',4],['TN-118','Rosa Delgado',5],['TN-125','Arturo Vargas',8],['TN-132','Pedro Acosta',1]];
const propuestas=[
 {id:'TN-48291',icon:'Route',title:'Cambiar la ruta de TN-48291',short:'Desviar por el libramiento',body:'El tráfico en la 57D pone en riesgo la cita de descarga en Querétaro.',benefit:'31 min de ahorro',ok:'Desvío aprobado',submit:'Aprobar desvío'},
 {id:'LB-31077',icon:'UserRoundCheck',title:'Reasignar LB-31077',short:'Reasignar monitorista',body:'GEO-05 atiende 41 viajes. GEO-04 tiene capacidad para dar seguimiento a esta unidad detenida.',benefit:'GEO-05 a GEO-04',ok:'Monitorista reasignado',submit:'Aprobar reasignación'},
 {id:'TN-48311',icon:'MessageSquareText',title:'Solicitar ubicación a TN-205',short:'Verificar la señal GPS',body:'La unidad lleva 38 minutos sin reportar. Pide a Ana Torres que confirme su ubicación al detenerse.',benefit:'Sin señal desde las 11:20',ok:'Solicitud registrada',submit:'Simular solicitud'}
];
function mins(t){return t&&t.includes(':')?Number(t.split(':')[0])*60+Number(t.split(':')[1]):0}
function hora(m){return [Math.floor(m/60)%24,m%60].map(n=>String(n).padStart(2,'0')).join(':')}
function fecha(f){return new Intl.DateTimeFormat('es-MX',{day:'numeric',month:'short'}).format(new Date(f+'T12:00:00'))}
function tramo(r,prog,real=[],extra={}){
 let [a,b,via,km,lugar]=rutas[r];
 return {a,b,via,km,lugar,r,patio:r===0?'Cuautitlán':a,carga:a,prog,real,...extra};
}
function seed(){
 const base=[
 ['TN-48291',0,0,'riesgo',53,58,'13:25','11:51',3,['06:00','07:30','09:00','12:30'],['06:12','07:41','09:52']],
 ['LB-31077',1,1,'retraso',31,0,'12:52','11:57',5,['07:00','08:00','09:20','11:30'],['07:04','08:13','09:43']],
 ['TN-48311',2,2,'gps',44,null,'—','11:20',2,['08:00','09:00','10:00','13:00'],['08:10','09:06','10:20']],
 ['TN-48305',3,3,'ok',64,71,'13:50','11:58',3,['07:00','08:00','10:30','14:00'],['07:02','08:05','10:41']],
 ['LB-31082',4,4,'ok',67,76,'13:12','11:56',6,['08:10','08:40','09:38','13:20'],['08:15','08:41','09:40']]
 ];
 const trips=base.map(([id,p,r,s,pct,vel,eta,gps,g,prog,real])=>({
 id,unit:personas[p][0],name:personas[p][1],avatar:p,company:id.startsWith('TN')?empresa:'Logística Bajío',date:DIA,s,pct,vel,eta,gps,geo:'GEO-0'+g,legs:[tramo(r,prog,real)]
 }));
 trips[0].legs.push(tramo(4,['14:15','14:35','15:20','18:45']));
 let names=['Javier','Claudia','Andrés','Alejandra','Enrique','Luis','Patricia','Moisés','Daniela','Marco','Lucas','Eduardo','Daniel','Adrián','Cristina','Eva'];
 let surnames=['Rojas','Sánchez','López','Méndez','García','Ortega','Romo','Sierra','Morales','Gómez','Reyes','Chávez','Torres','Sosa','Rosales','Medina','Reyna','Montes','Núñez'];
 const clients=[['LB','Logística Bajío'],['FC','Fletes del Centro'],['TR','Transportes Rivera'],['AV','Autotransportes Valle']];
 for(let j=0;j<270;j++){
  let fin=j>=209;
  let s=fin?'fin':j<17?'riesgo':j<39?'retraso':j<43?'gps':'ok',r=(j*5+5)%9;
  let [code,company]=j>=43&&j<=48||j>=209&&j<=212?['TN',empresa]:clients[j%4];
  let end=(fin?552:s==='retraso'?650:770)+j%(fin?154:s==='retraso'?53:93);
  let eta=end+(fin?-3:s==='riesgo'?35+s.length:s==='retraso'?85:-(j%14));
  let prog=[end-302,end-251,end-180,end].map(hora);
  trips.push({id:code+'-'+(50000+j),unit:code+'-'+(300+j),name:names[j%16]+' '+surnames[Math.floor(j/16)],avatar:[4,5,8,2,0,3,5,1,2,0,4,8,1,3,2,5][j%16],company,date:DIA,s,pct:fin?100:Math.round(100*(718-end+180)/(eta-end+180)),vel:fin||s==='retraso'?0:s==='gps'?null:45+j%41,eta:s==='gps'?'—':hora(eta),gps:hora(fin?eta:s==='gps'?665+j%15:718-j%8),geo:'GEO-0'+(j%6+1),legs:[tramo(r,prog,fin?[...prog.slice(0,3),hora(eta)]:prog.slice(0,3))]});
 }
 const issues=trips.slice(0,9).map((t,i)=>({id:t.id,title:['Salida de carga tardía','Detención fuera de geocerca','Pérdida de señal GPS','Cambio de andén','Demora en caseta','Tránsito lento','Cierre parcial','Desvío reportado','Demora en carga'][i],severity:i===1||i===2?'Alta':'Media',when:['09:52','11:16','11:20','10:41','10:38','10:23','09:59','09:47','09:28'][i],state:i<4?'Abierta':'En seguimiento',note:['La unidad salió 52 minutos después de lo previsto.','Sin movimiento desde las 11:16.','El último reporte fue a las 11:20.'][i]||'Pendiente de confirmación con el operador.'}));
 return {trips,issues,decisions:{},events:[],drafts:[],links:{},notices:{},seen:false};
}
function loadData(){try{return JSON.parse(localStorage.getItem(CLAVE))||seed()}catch{return seed()}}
let db=loadData();
function save(){try{localStorage.setItem(CLAVE,JSON.stringify(db))}catch{toast('Cambios disponibles solo en esta pestaña.')}}
const trip=id=>db.trips.find(t=>t.id===id),leg=t=>t.legs[t.step||0],active=t=>!['plan','fin'].includes(t.s),moving=t=>active(t)&&t.vel>0;
const pending=()=>propuestas.filter(p=>!db.decisions[p.id]), openIssues=()=>db.issues.filter(i=>i.state!=='Resuelta');
function record(id,title,note='',actor='Andrea M.'){db.events.unshift({id,title,note,actor,when:HORA});db.seen=false;save()}
function events(t){
 const e=db.events.filter(x=>x.id===t.id);
 if(t.id==='TN-48291')return [...e,{title:'Tráfico lento en la 57D',note:'Se propuso un desvío por el libramiento.',when:'11:32',actor:'Motor de reglas'},{title:'Salida de carga tardía',when:'09:52',actor:'GEO-03',note:'52 minutos después de la hora programada.'},{title:'Llegada a carga',when:'07:41',actor:'GPS',note:'Planta Tepotzotlán'},{title:'Salida de patio',when:'06:12',actor:'GPS',note:'Patio Cuautitlán'}];
 if(t.created)return e;
 return [...e,...leg(t).real.map((when,i)=>({when,title:['Salida de patio','Llegada a carga','Salida de carga','Descarga completada'][i],note:[leg(t).patio,leg(t).carga,leg(t).carga,leg(t).b][i],actor:'GPS'})).reverse()];
}
