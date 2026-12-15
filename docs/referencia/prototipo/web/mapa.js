'use strict';
// Coordenadas del esquema local. No son coordenadas GPS.
const paths=[
 [[525,379],[492,348],[467,320],[436,310],[395,253],[369,239],[340,199],[298,175]],
 [[91,125],[130,171],[153,196],[184,212],[231,197]],
 [[704,240],[637,245],[570,249],[505,258]],
 [[558,424],[515,412],[459,442],[391,449]],
 [[298,175],[231,197],[184,212],[153,196],[130,171],[91,125]],
 [[558,424],[598,448],[653,423],[689,431],[737,478]],
 [[122,352],[171,355],[234,392],[303,405],[357,429],[391,449]],
 [[533,388],[602,331],[649,282],[704,240]],
 [[298,175],[278,131],[287,81],[252,45],[239,22]]
];
const towns=[[72,107,'León'],[116,225,'Irapuato'],[231,225,'Celaya'],[310,145,'Querétaro'],[366,294,'San Juan del Río'],[518,226,'Tula'],[703,213,'Pachuca'],[112,332,'Morelia'],[365,477,'Toluca'],[572,461,'CDMX'],[727,508,'Puebla'],[247,60,'San Luis Potosí'],[570,365,'Cuautitlán'],[400,92,'Jalpan'],[603,145,'Zimapán'],[244,352,'Maravatío'],[441,373,'Atlacomulco']];
function drawTerrain(){
 let n=95;
 const rnd=()=>((n=n*16807%2147483647)/2147483647);
 let out='<rect width="800" height="520" fill="#efefed"/>';
 function land(x,y,w,h,c){
 let pts=[];
 for(let i=0;i<55;i++){let a=i/55*Math.PI*2;let f=.65+.22*rnd()+.17*Math.cos(5*a)+.12*Math.sin(9*a);pts.push([Math.round(x+Math.cos(a)*w*f),Math.round(y+Math.sin(a)*h*f)])}
 return `<polygon points="${pts.join(' ')}" fill="${c}"/>`;
 }
 for(let i=0;i<75;i++)out+=land(rnd()*800,rnd()*520,20+90*rnd(),16+70*rnd(),['#e6e9e4','#e8ebe5','#ececea','#e4e7e1'][i%4]);
 for(let a of [[120,415,64,22],[588,407,12,30],[391,185,12,17],[470,265,19,8],[47,273,23,11]])out+=land(...a,'#cbdde8');
 let a='',b='';
 for(let i=0;i<78;i++){
 let x=rnd()*880-40,y=rnd()*600-40,ang=rnd()*Math.PI*2,d=`M${~~x} ${~~y}`;
 for(let j=0;j<25;j++){ang+=rnd()-.5;x+=Math.cos(ang)*(5+rnd()*16);y+=Math.sin(ang)*(6+rnd()*13);d+=`L${~~x} ${~~y}`}
 if(i%4)a+=d;else b+=d;
 }
 for(let [[x,y]] of paths){
 out+=land(x,y,63,48,'#e6e6e3');
 for(let j=0;j<14;j++)a+=`M${x-28+j*4} ${y-20}l7 40M${x-30} ${y-24+j*3}l64 -7`;
 }
 const stroke=(d,color,size)=>`<path fill="none" stroke="${color}" stroke-width="${size}" d="${d}"/>`;
 let main=paths.map(p=>'M'+p.join('L')).join('')+'M-10 288L122 352L153 196L90 -5M391 449L449 390L492 348L505 258L587 169L570 110L542 28M-2 134L91 125L150 135L205 83L239 22M737 478L709 363L746 306L704 240L783 85M260 546L307 409L298 329L231 197M290 168L349 143L421 130L553 25M400 250L503 258M640 338L710 363L820 367';
 out+=stroke(a,'#fcfcfa',1.15)+stroke(b,'#d6d6d4',2.6)+stroke(b,'#fff',1.55)+stroke(main,'#c9c9c6',5)+stroke(main,'#ffffff',3.7);
 return `<svg viewBox="0 0 800 520" preserveAspectRatio="none" class="terrain" aria-hidden="true">${out}</svg>`;
}
const terrain=drawTerrain();
function pointAt(pts,pct){
 let lengths=pts.slice(1).map(([x,y],i)=>Math.hypot(x-pts[i][0],y-pts[i][1])),d=lengths.reduce((s,v)=>s+v,0)*pct/100;
 for(let i=0;i<lengths.length;i++){
 let l=lengths[i];
 if(d<=l+.01)return pts[i].map((v,j)=>v+(pts[i+1][j]-v)*d/l);
 d-=l;
 }
 return pts.at(-1);
}
const pos=([x,y])=>`left:${x/8}%;top:${y/5.2}%`;
function mapView(t,kind='wide',group){
 const mini=kind==='mini',single=kind==='single', dispatch=kind==='dispatch';
 if(leg(t).r===-1)return `<div class="card no-map">${ico('MapPinned',28)}<h3>${route(leg(t))}</h3><p>Falta georreferenciar esta ruta personalizada.</p>${dispatch?btn('detail:'+t.id,'Ver viaje','','outline'):''}</div>`;
 const list=single?[t]:[t,...(group||db.trips.filter(active)).filter(v=>v.id!==t.id&&leg(v).r>=0).filter((v,i,l)=>leg(v).r!==leg(t).r&&l.findIndex(o=>leg(o).r===leg(v).r)===i).slice(0,mini?4:6)];
 let wires='',pins='';
 for(let v of list.reverse()){
 let id=v.id,p=paths[leg(v).r],focus=id===t.id,xy=pointAt(p,v.pct);
 if(v.id===heroID&&!v.created)xy=p[4];
 const line=(points,c,w,dash='')=>`<polyline points="${points.join(' ')}" stroke="${c}" stroke-width="${w}" fill="none" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray="${dash}" vector-effect="non-scaling-stroke"/>`;
 let color=({ok:'#24252a',gps:'#797984',riesgo:'#efaa31',retraso:'#e75058',plan:'#8162ef',fin:'#168369'})[v.s];
 wires+=line(p,focus?'#282831':'#575961',focus?2.6:1.5);
 if(v.id===heroID){
 if(!v.rerouted)wires+=line(p.slice(4,7),'#ee5b62',3.5);
 wires+=line([xy,[425,211],[392,162],[330,153],p.at(-1)],'#6743ef',3,v.rerouted?'':'3 6');
 }else if(focus)wires+=line(p,'#6945ef',3.4);
 for(let pt of [p[0],p.at(-1)])pins+=`<i class="endpin" style="${pos(pt)}"></i>`;
 let label=focus&&!single?`<span class="marker-label ${xy[0]>458?'reverse':''}">${face(v.avatar,23)}<span>${v.unit}<small>${v.eta==='—'?'Sin GPS':'ETA '+v.eta}</small></span></span>`:'';
 pins+=`<button data-do="${single?'zoom:reset':mini?'track:'+id:dispatch?'pick:'+id:'track:'+id}" aria-label="${single?'Centrar mapa':`Localizar ${v.unit}`}" class="marker ${focus?'focus':''}" style="${pos(xy)};--pin:${focus&&v.s==='ok'?'#6342ed':color}">${ico(v.s==='gps'?'WifiOff':v.s==='retraso'?'TriangleAlert':'Truck',focus?17:14)}${label}</button>`;
 }
 const place=towns.map(([x,y,name])=>`<span class="city" style="${pos([x,y])}">${name}</span>`).join('');
 const tools=mini?ib('go:mapa','Maximize2','Abrir seguimiento','mapbtn'):ib('zoom:in','Plus','Acercar','mapbtn')+ib('zoom:out','Minus','Alejar','mapbtn')+ib('zoom:reset','LocateFixed','Centrar mapa','mapbtn')+(single?'':ib('layers','Layers','Mostrar u ocultar nombres','mapbtn'));
 return `<section class="map ${kind}" aria-label="Mapa esquemático del centro de México">
 <div class="world">${terrain}<svg class="tracks" viewBox="0 0 800 520" preserveAspectRatio="none">${wires}</svg><div class="cities">${place}</div>${pins}</div>
 <div class="maphead"><i></i>${mini?'Red en vivo':single?'Trayecto':dispatch?'Mapa de despacho':'Red en vivo'}${!single?`<span>${mini?db.trips.filter(moving).length+' en ruta':list.length+' rutas'}</span>`:''}</div>
 <div class="maptools">${tools}</div>
 ${mini||single?'':`<div class="legend"><span>En tiempo</span><span>Riesgo</span><span>Retraso</span><span>Desvío</span></div>`}
 ${dispatch?`<div class="mapnote"><div class="between"><strong>${t.id}</strong>${badge(t)}</div><div class="between">${route(leg(t))}${btn('detail:'+t.id,'Ver viaje','','link')}</div></div>`:''}</section>`;
}
function bindMap(){
 const world=$('.world');if(!world)return;
 const map=world.parentElement;
 let factor=1,dx=0,dy=0,grab;
 function update(){
 const maxX=(factor-1)*map.clientWidth/2,maxY=(factor-1)*map.clientHeight/2;
 dx=Math.max(-maxX,Math.min(dx,maxX));dy=Math.max(-maxY,Math.min(dy,maxY));
 world.style.transform=`translate(${dx}px,${dy}px) scale(${factor})`;
 world.style.setProperty('--scale',1/factor);map.classList.toggle('zoomed',factor>1);
 }
 map.querySelectorAll('[data-do^="zoom:"]').forEach(b=>b.onclick=e=>{
 e.stopPropagation();let a=b.dataset.do.split(':')[1];factor=a==='reset'?1:Math.min(3,Math.max(1,factor+(a==='in'?.5:-.5)));update();
 });
 map.addEventListener('pointerdown',e=>{if(factor>1&&!e.target.closest('button')){grab=[e.clientX-dx,e.clientY-dy];map.setPointerCapture(e.pointerId)}});
 map.addEventListener('pointermove',e=>{if(grab){dx=e.clientX-grab[0];dy=e.clientY-grab[1];update()}});
 map.onlostpointercapture=()=>grab=null;
}
