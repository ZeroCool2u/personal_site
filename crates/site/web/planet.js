// One bit for a whole city. The radius of curvature changes while the length
// of the bank stays fixed. Doors stand on its tangent, chimneys on its normal.
const tau=Math.PI*2, {sin,cos}=Math;
const sat=t=>Math.min(1,Math.max(0,t));
const smooth=t=>(t=sat(t), t*t*(3-2*t));
const mix=(a,b,t)=>a+(b-a)*t;
const within=(p,a,b)=>smooth((p-a)/(b-a));
const size=412, start=-2.29;
const brass="#efb569", deep="#091b2c", cream="#ffedc0";
function paint(g){
  function dot(x,y,r,color){
    g.beginPath();g.arc(x,y,r,0,tau);g.fillStyle=color;g.fill();
  }
  function line(d,color,width=1){
    g.strokeStyle=color;g.lineWidth=width;g.stroke(new Path2D(d));
  }
  function fill(d,color){g.fillStyle=color;g.fill(new Path2D(d));}
  function box(x,y,w,h,color){g.fillStyle=color;g.fillRect(x,y,w,h);}
  function grad(p,...colors){
    colors.forEach((c,i)=>p.addColorStop(i/(colors.length-1),c));return p;
  }
  function wash(x,y,r,c){
    dot(x,y,r,grad(g.createRadialGradient(x,y,0,x,y,r),c,c.slice(0,7)+"00"));
  }
  function star(x,y,r,c){
    g.save();g.translate(x,y);g.scale(r,r);
    fill("M0-1Q.08-.1.72 0Q.08.1 0 1Q-.08.1-.72 0Q-.08-.1 0-1",c);
    g.restore();
  }
  function night(w,h,r,green){
    const c=green?["#011c16","#05412c","#2b8453"]:["#071427","#1b384f","#8a5e64"];
    box(-w,-h,2*w,2*h,grad(g.createLinearGradient(0,-h,0,h),...c));
    wash(0,0,r*1.05,green?"#3ff47154":"#de784870");
    wash(-r*.63,-r*.4,r*.81,green?"#57ac693d":"#fd9e5633");
    for(let i=0;i<233;i++){
      const x=sin(i*17.657)*w, y=cos(i*39.67)*h;
      if(i%22)dot(x,y,(.18+i%7*.092)*r/190,i%3?"#fff0c692":"#91dbe0ae");
      else star(x,y,3*r/190,"#ffe9b8");
    }
    g.save();g.scale(r/190,r/190);
    g.translate(-114,-104);
    wash(0,0,39,"#ffda8857");
    fill("M7-12 A14 14 0 1 0 13 6 Q-4 8-4-4 Q-4-11 7-12",cream);
    star(13,-8,3,cream);
    g.restore();
  }

  // The last square of glass. A bevel, a turned lip and four slotted screws.
  function bezel(green){
    const metal=grad(g.createLinearGradient(-53,-198,53,198),
      "#fff3b9","#b77843","#f7c474","#5e3829","#ab6535","#ffdfa0");
    dot(0,0,205,"#0009");dot(0,0,202,metal);dot(0,0,199,"#201d1d");
    dot(0,0,197,metal);dot(0,0,195,"#422922");dot(0,0,188,"#e5ad69");
    for(let i=0;i<120;i++){
      g.rotate(tau/120);
      box(-.6,189,1.2,i%5?2.8:5.2,i%5?"#b37848":"#fff1b3");
    }
    for(let i=0;i<4;i++){
      g.save();g.rotate(tau*(i+.5)/4);g.translate(0,-195);
      dot(0,0,4.4,"#35252a");dot(0,0,3,brass);g.rotate(1.4*i);box(-2.9,-.7,5.8,1.4,"#4f3329");
      g.restore();
    }
    g.beginPath();g.arc(0,0,186,0,tau);g.clip();
    night(187,187,190,green);
  }
  function shine(){
    dot(0,0,186,grad(g.createRadialGradient(0,0,140,0,0,187),
      "#00000000","#00000005","#00051245","#030917b0"));
    fill("M-167 53A174 174 0 0 1 91-149Q-95-157-167 53","#d1fdff15");
    line("M-153-84A175 175 0 0 1-86-152","#fff3cd80",3);
    line("M-79-156l8-4M156 80a176 176 0 0 1-39 50","#fff3cd65",2);
  }

  // The water fills the segment behind the chord, which becomes a disc as
  // the two quays meet. The little steamer always rights itself in the glass.
  function water(r,angle,bend,sea,lit,wake,turn){
    g.save();
    g.beginPath();g.arc(0,r-100,r,-angle-Math.PI/2,angle-Math.PI/2);
    g.closePath();g.clip();
    const blue=grad(g.createLinearGradient(0,-100,0,100),"#174255","#349394","#17627b","#0a354f","#122238");
    box(-320,-101,640,320,sea);
    g.globalAlpha*=within(bend,.04,.48);
    box(-320,-101,640,320,blue);
    // A curl of reflected lights runs round the waterline.
    g.save();g.translate(0,r-100);
    g.strokeStyle="#9df1d5";g.lineWidth=1.9;
    g.beginPath();g.arc(0,0,r-2,0,tau);g.stroke();
    for(let i=0;i<174;i++){
      const a=sin(i*31.7)*Math.PI;
      const d=r-4-(i%19)**1.26;
      g.beginPath();g.arc(0,0,d,a,a+.016+(i%12)*.014);
      g.lineWidth=i%4 ? .76 : 1.4;
      g.strokeStyle=lit&&i%3===0?"#ffdb86c7":i%4?"#c7f7e654":"#061e3844";g.stroke();
    }
    g.restore();
    g.globalAlpha*=within(bend,.29,.63);
    wash(-16,-7,112,lit?"#ffd37f70":"#a7f5c84d");
    // Lines of current, with room for the wake below the hull.
    for(let k=-11;k<12;k++){
      for(let j=-4;j<=4;j++){
        const i=k*19+j;
        const x=j*21+sin(i*78.5)*9, y=k*7+3*sin(i*3.26);
        if(x*x+y*y>6500)continue;
        g.fillStyle=i%3?"#07324d61":"#bafbe686";
        g.fillRect(x,y,3+6*(1+sin(i)),.8);
      }
    }
    for(let n=Math.floor(turn);n<=Math.ceil(turn);n++){
      g.save();
      g.translate(180*(turn-n)+6*sin(wake),4+2*sin(wake*2));
      g.rotate(.025*cos(wake));
      vessel((n%4+4)%4,wake);
      g.restore();
    }
    g.restore();
  }
  // The water carries a little procession. The position of each vessel
  // follows the angle of the ring, including while the visitor turns it.
  function vessel(i,wake){
    line("M-63 6h31m-44 4h42m-24 4h27m56-3h16m-12-3h9","#c4ffe8",1.4);
    const sign=["#ef6a3abb","#ffe9b1a8","#ffe07bbb","#6cb9ddaa"][i];
    for(let k=0;k<8;k++)box(-29+sin(1.2*k+wake)*7,12+k*3,56-k*6,1.25,k%3?"#070e28a9":sign);
    if(i===0){
      for(let j=0;j<6;j++){
        const a=(j+wake/tau)%6;
        dot(-11-6*a,-21-4*a+1.5*sin(a*2),2+a,`rgba(228,252,231,${.52-.08*a})`);
      }
      fill("M-32-2H36L24 10H-24Z",deep);
      fill("M-32-2H36L30 4H-28Z","#f45f3a");
      line("M-32-2H36",cream,1.6);
      box(-23,-10,45,8,cream);box(-12,-19,6,9,deep);box(-12,-17,6,3,"#eb542b");
      box(0,-19,15,9,cream);box(-3,-20,21,2,deep);
      for(let j=-20;j<=18;j+=6)box(j,-8,3.8,4,deep);
      box(2,-16,4.5,4,deep);box(8,-16,4.5,4,deep);
      box(6,-31,1.2,12,deep);fill("M6-31l-11 3 11 3Z","#f74f23");
      dot(7,-31,1.5,cream);dot(-18,0,3,deep);dot(17,0,3,deep);
    }else if(i===1){
      fill("M-38-13 0-6 37-13 21 9H-21Z","#c14325");
      fill("M-22 3 2-32 22 1Z",cream);
      fill("M2-32 2 0 22 2Z","#ffbd60");
      fill("M-38-13 21 9H-21Z","#f27135");
      fill("M37-13-21 9H21Z","#ffac51");
      line("M-38-13 0 1 37-13M-21 9H21",cream,1.3);
      line("M-22 8 0 1","#af3624");
    }else if(i===2){
      line("M-5-17v-10q0-5 5-5h6",deep,3);box(5,-35,4,6,"#ff6a37");
      box(-13,-20,20,12,deep);box(-11,-18,16,8,brass);
      fill("M-34-2-45-12V8Z",deep);
      const sub="M-23-12H19C41-12 41 11 20 11H-24Q-42-1-23-12";
      fill(sub,"#ffbd30");line(sub,deep,2);
      for(const j of [-17,0,17]){dot(j,-2,6,deep);dot(j,-2,4,"#598899");dot(j-1,-3,1.6,cream);}
      for(let j=0;j<4;j++)dot(-37+sin(wake+j)*6,-14-j*8,1+j*.6,"#acffedb6");
    }else{
      fill("M-41 4Q-34-2-42-19Q-36-20-31-11Q-30-24-20-26Q-20-15-28-7Q-24-3-16 0Q-7-20 21-17Q46-15 41 8H-41Z",deep);
      fill("M4 8Q10 2 40-1L41 8Z","#9adbdc");
      line("M-13 0Q-4-14 9-14L0-3Z","#517ea0",2);
      dot(27,-8,2.5,cream);
      line("M9-22q0-19-15-14m16 12q4-23 19-19M9-24q-4-14-2-19","#c9fcfa",2);
      dot(-5,-32,1.5,cream);dot(30,-39,1.8,cream);
    }
    line("M-8 11h29m-43 3h7m10 3h16","#fff0b2",1.6);
  }
  function arch(){
    // A suspension bridge across the gap in the houses below the sun.
    line("M-53-1Q-41-5-28-34Q0 7 28-34Q41-5 53-1",deep,1.7);
    for(let j=-24;j<=24;j+=4)box(j,-13-20*j*j/784,1,30,deep);
    for(const x of [-28,28]){
      box(x-2,-34,5,36,deep);box(x-3,-35,7,3,brass);
      box(x-1,-29,1,19,"#577580");dot(x+.5,-37,1.28,"#f96d49");
    }
    box(-54,-9,108,4,deep);
    box(-53,-10,106,1,"#edb874");
  }
  function tank(){
    line("M-10 0v-22h20V0M-10-17 10-2M10-17-10-2",deep,2.5);
    fill("M-12-18h24v-20h-24ZM-15-38 0-48 15-38Z",deep);
    fill("M-10-21h7v-15h-7ZM-11-39l10-7-3 7Z","#a15538");
    line("M-12-32H12M-12-25H12M7-36v16M-15-38 0-48 15-38",brass,.95);
    dot(0,-48,1.5,"#dc5738");
  }
  function city(map,p,turn,volts,wake,pal,ships){
    const {w,far,near}=map;
    const k=100*tau/w, a=Math.PI*Math.max(.0001,p), r=Math.PI*100/a;
    const m=within(p,0,.72),sy=mix(k,1.36,m);
    g.save();g.rotate(turn);
    // Anchor each separate building to its own stretch of waterfront.
    function at(pos){
      const t=(2*pos/w-1)*a;
      g.translate(r*sin(t),2*r*sin(t*.5)**2-100);
      g.rotate(t);
    }
    for(const [x,b,h] of far){
      g.save();at(x+b/2);
      box(-b*k/2,-(h+2)*sy,b*k,(h+4)*sy,p<.25?pal.ridge:"#687e8b");
      g.restore();
    }
    if(m){
      g.save();at(w*.686);g.globalAlpha=m;arch();g.restore();
    }
    const spire=near.find(([x,b])=>x/w>.14 && x/w<.35 && b>=12);
    for(const [x,b,h] of near){
      const wide=b*k, top=-(h-1)*sy, v=x/w;
      const on=volts>0&&volts>=v*.93;
      g.save();at(x+b/2);
      const bkg=p<.2?pal.brick:["#182535","#233649","#293749","#112c3a"][x%4];
      box(-wide/2,top,wide,2*sy-top,bkg);
      box(-wide/2,top,wide*.16,2*sy-top,"#101e309a");
      box(-wide/2+3*k,top-4*sy,4*k,4*sy,bkg);
      box(-wide/2-1,top,wide+2,1.35,m>.5?"#de9e60":pal.roof);
      if(m>.5 && x===spire?.[0]){
        box(-wide*.28,top-9,wide*.56,10,deep);box(-wide*.13,top-15,wide*.26,6,deep);
        box(-wide*.28,top-10,wide*.56,1.5,brass);box(-wide*.15,top-16,wide*.3,1.5,brass);
        line(`M0 ${top}v-28`,deep,1.6);dot(0,top-28,1.35,"#ff7851");
      }
      if(m>.5 && x%7===1)line(`M0 ${top}v-11m-5 2h10`,deep,1.3);
      for(let i=5;i<b-1;i+=5)for(let j=4;j<=h-3;j+=6){
        const left=(i-b/2)*k, up=top+j*sy;
        if(on)wash(left+k,up+1.5,6,"#ff994c8c");
        box(left,up,2.45*k,3.3*sy,on?(i%2?"#ffe779":"#fff2bc"):p<.2?pal.roof:"#577180");
      }
      g.restore();
    }
    // The two end roofs join at the water tower. Keep the little tank tall
    // even on a narrow screen, where there are fewer, wider houses.
    for(const east of [true,false]){
      g.save();at(east?w-20:22);
      const ww=(east?40:44)*mix(k,Math.min(k,1.18),m),h=(east?18:33)*mix(k,1,m);
      box(-ww/2,-h,ww,h+6,deep);box(-ww/2,-h,ww,2,"#915e42");
      for(let i=-ww/2+4;i<ww/2-4;i+=9)for(let j=-h+7;j<-1;j+=9)
        box(i,j,4,5,volts>(east ? .91 : .01)?"#ffcf7b":"#667787");
      g.translate(0,-h);
      if(east)tank();
      else{
        box(-ww*.35,-5,ww*.55,5,deep);
        line("M12 0v-20m-5 6h10",deep,2);dot(12,-20,2,"#f8b563");
      }
      g.restore();
    }
    // Cancel the roll of the sea inside the turning ring of streets.
    if(p>.001){
      g.save();g.translate(0,r-100);g.rotate(-turn);g.translate(0,100-r);
      water(r,a,p,pal.water,volts>.5,wake,ships);
      g.restore();
    }
    g.restore();
  }
  function bird(theta,beat){
    g.save();
    g.rotate(theta);g.translate(0,-164);
    line("M-43 6q10-5 20-4m-32 9 5-2","#ffeebb98",1.2);
    g.rotate(-.1);
    fill(`M4 0 Q-2 ${5+11*beat} -18 ${4+21*beat} L-6 2Z`,"#668099");
    const body="M16-1l-5 2Q7 8-5 3L-21 8L-14 1L-22-3L-4 0Q0-1 4-5Q10-8 12-2Z";
    line(body,"#e6d9ad",1.25);fill(body,deep);
    fill("M11 1Q4 7-4 2L6 0Z",cream);fill("M6-1h6l-3 4Z","#ff7142");
    dot(8,-3,.9,"#fffef2");
    const wing=`M4 1Q-6 ${-6-16*beat} -24 ${-5-18*beat}Q-14 ${3-8*beat}-8 ${3-beat*5}Z`;
    line(wing,"#bfd0c8",1.2);fill(wing,"#254762");
    g.restore();
  }
  return {bezel,shine,night,city,bird};
}

const skin=`
.lamp-line.pg{
 --enamel:#112632;--gold:#ffd696;--rail:#647073;
 display:flex;align-items:center;gap:1rem;justify-content:center;
 padding:1rem;color:#fff8de;border:1px solid #13252a;border-radius:6px;
 background:radial-gradient(ellipse at 15% 41%,#2c4854,transparent 60%),var(--enamel);
 box-shadow:inset 0 0 0 3px var(--enamel),inset 0 0 0 4px #b69a666b;
 scroll-margin-block:1rem;overflow-anchor:none}
.pg .pg-body{display:flex;flex:1 1 13rem;min-width:0;flex-direction:column;gap:.8rem}
.pg .pg-state{display:flex;gap:.5rem;align-items:center;flex:none}
.pg .pg-state span{flex:1 1 auto}
.pg .lampette{overflow:visible}
.pg .lampette .lamp{fill:#080e12;stroke:var(--gold)}
.pg .lampette .lamp.on{fill:#ffe174;filter:drop-shadow(0 0 5px #ffaf3b)}
.pg .pg-say{color:var(--gold);flex:none}
.pg .pg-keys,.pg .pg-spin{display:flex;flex:none;gap:.45rem;flex-wrap:wrap}
.pg .pg-spin{border-top:1px solid var(--rail);padding-top:.6rem}
.pg .pg-spin button,.pg .pg-keys .move{
 flex:auto;min-height:40px;font:600 .81rem/1.2 var(--mono);text-align:center;
 border:1px solid #ffc880;border-radius:3px;padding:.5rem .54rem;background:var(--gold);
 display:inline-grid;place-items:center;color:#2b2118;text-shadow:none}
.pg .pg-spin button,.pg .pg-keys .quiet{background:#142b37;color:#ffedcc;border-color:#83918e}
.pg .pg-spin button{padding:.45rem;font-weight:400}
.pg .pg-spin button:is(:first-child,:last-child){flex:0 0 44px;font-size:1.3rem}
.pg .pg-spin button:hover,.pg .pg-keys .move:hover{background:#fff6d7;color:#162830}
.pg :focus-visible{outline:2px solid #fff;outline-offset:2px}
.pg .pg-orb{
 display:block;flex:0 1 auto;max-width:100%;padding:0;background:none;touch-action:pan-y pinch-zoom;
 width:min(19rem,100%,60vh);border:0;border-radius:50%;cursor:grab}
.pg .pg-orb:active{cursor:grabbing}
.pg-orb canvas{display:block;width:100%;aspect-ratio:1;pointer-events:none}
.pg-flight{position:fixed;inset:0;z-index:5;touch-action:pan-y pinch-zoom;width:100%;height:100%;display:block}
.y2k .pg{--enamel:#002914;--gold:#e6ff78;color:#bdffc0;background:#021e0f;border-color:#47e774}
.y2k .pg-spin button,.y2k .pg-keys .quiet{background:#0a2915;color:#cdffb7}
.y2k .pg-keys .move{border-color:#78d884}
.y2k .pg .lampette .lamp.on{fill:var(--gold);filter:drop-shadow(0 0 5px #6aff62)}
.y2k .pg-orb canvas,.y2k .pg-flight{filter:grayscale(1) sepia(1) saturate(2.4) hue-rotate(84deg)}
.pg-unfolding{overflow-anchor:none}
.flyway.pg-returned{margin:.65rem 0}
@media(max-width:37rem){
 .lamp-line.pg{gap:.6rem;padding:.85rem}
 .pg .pg-body{flex-basis:100%;gap:.5rem}
 .pg .pg-orb{width:min(16rem,100%,49vh)}
}
@media(max-width:23rem){
 .pg .pg-keys:has(a:nth-child(4)) .move{flex-basis:43%}
}
@media(forced-colors:active){.pg .pg-keys .move,.pg .pg-spin button{border:1px solid ButtonText}}
@media print{.pg-flight,.pg .pg-spin,.pg .pg-keys{display:none}.lamp-line.pg,.pg .pg-say{color:#111;background:white;box-shadow:none}}
`;

export function glass({lamp,strip,ring,sky,reduce,plan,cancel}){
  const style=document.createElement("style");
  style.textContent=skin;
  document.head.append(style);
  const green=document.documentElement.classList.contains("y2k");
  const power=lamp.querySelector(".lamp").classList.contains("on");
  const saved=[...lamp.childNodes], led=lamp.querySelector(".lampette"), words=lamp.querySelector("span");
  const links=[...lamp.querySelectorAll("a")];
  // Set, Reset and Start again lead home. How leaves for the circuit.
  // Only the switches have rel=nofollow, and a held switch has no presses.
  const switches=links.some(a=>a.relList.contains("nofollow"));
  const moves=links.filter(a=>a.origin===location.origin&&(a.pathname==="/"||a.pathname===location.pathname));
  const source=moves.map(a=>a.getAttribute("href"));
  const button=document.createElement("button");
  button.className="pg-orb";button.type="button";
  button.setAttribute("aria-label","Unfold the city. Left and right arrows turn the glass.");
  button.title="Drag to turn. Press to unfold.";
  button.innerHTML='<canvas width="824" height="824" aria-hidden="true"></canvas>';
  const disk=button.firstChild.getContext("2d");
  const body=document.createElement("span");
  body.className="pg-body";
  body.innerHTML=`<span class="pg-state"></span><span class="pg-keys"></span>
    <span class="pg-say" role="status"></span>
    <span class="pg-spin"><button type="button" aria-label="Turn left" title="Turn left">↶</button>
    <button type="button">Unfold the city</button>
    <button type="button" aria-label="Turn right" title="Turn right">↷</button></span>`;
  const [state,keys,say,spin]=body.children;
  const seen=document.createElement("span");
  seen.id="pg-passing";button.setAttribute("aria-describedby",seen.id);
  seen.className="fw-sr";seen.setAttribute("role","status");
  body.append(seen);
  const stage=document.createElement("canvas");stage.setAttribute("aria-hidden","true");
  stage.className="pg-flight";
  const g=stage.getContext("2d",{alpha:true});
  if(!g||!disk)throw Error("Canvas unavailable");
  const small=paint(disk), large=paint(g);
  const palette=()=>Object.fromEntries(["water","brick","roof","ridge"].map(k=>
    [k,getComputedStyle(strip).getPropertyValue("--"+k).trim()]));
  let folded=false,launch=null,frame=0,play=0,drift=0,turn=start,lap=0,light=power?1:0,drag=null;
  const focus=el=>el.focus({preventScroll:true});
  const rect=el=>el.getBoundingClientRect();
  const scroll=y=>window.scrollTo({top:y,behavior:"instant"});
  const toMiddle=el=>scroll(scrollY+rect(el).top+(rect(el).height-innerHeight)/2);
  const describe=()=>{
    say.textContent=power?"Every window is lit.":switches?"Set lights every window.":"The city is waiting for the lamp.";
  };
  function mount(){
    if(folded)return;
    folded=true;
    lamp.style.minHeight="";

    state.replaceChildren(led,words);keys.replaceChildren(...links);
    moves.forEach((a,i)=>a.setAttribute("href",source[i]+"#under-glass"));
    lamp.replaceChildren(button,body);
    lamp.classList.add("pg");
    ring.title="Find the city in the lamp";
    ring.dataset.tag="Find";
    ring.setAttribute("aria-label",ring.title);
    describe();
  }
  function unmount(keep=false){
    if(!folded)return;
    folded=false;
    moves.forEach((a,i)=>a.setAttribute("href",source[i]));
    lamp.classList.remove("pg");lamp.replaceChildren(...saved);
    if(document.documentElement.classList.contains("pg-unfolding")){
      // On short screens Tab can already have taken the reader past
      // the top of the lamp. Leave just enough of it above the wire.
      const top=rect(ring).top;
      if(top<6)lamp.style.minHeight=Math.ceil(rect(lamp).height+6-top)+"px";
    }
    ring.title="Pull the skyline up";
    ring.dataset.tag="Pull";
    ring.setAttribute("aria-label","Pull the brass ring to fold the skyline into the lamp");
    if(!keep && location.hash==="#under-glass"){
      try{history.replaceState(history.state,"",location.pathname+location.search);}catch{}
    }
  }
  function show(){
    if(!folded)return;
    disk.clearRect(0,0,824,824);disk.save();disk.scale(2,2);disk.translate(206,206);
    small.bezel(green);
    small.city(plan(),1,turn,light,lap,palette(),(turn-start)*4/tau);
    small.bird(1.29+lap,.63+.33*sin(lap*10));
    small.shine();disk.restore();
    const i=(Math.round((turn-start)*4/tau)%4+4)%4;
    const text=[green?"A ferry crosses the river.":"A red ferry crosses the river.",
      "A folded paper boat sails by.",green?"A submarine comes up.":"A yellow submarine comes up.",
      "A whale sends up a spout."][i];
    if(seen.textContent!==text)seen.textContent=text;
  }
  function snap(){
    turn=start+Math.round((turn-start)*4/tau)*tau/4;
  }
  function stopSpin(){
    cancelAnimationFrame(play);play=0;light=power?1:0;
  }
  function rotate(delta,ignite=false){
    if(!folded||launch)return;
    stopSpin();
    const now=performance.now(),from=turn,old=lap%tau;
    function step(t){
      const p=reduce.matches?1:sat((t-now)/(ignite?1180:960));
      turn=from+delta*smooth(p);
      lap=old+tau*smooth(p);
      if(ignite)light=power?within(p,0,.81):1-within(p,0,.81);
      show();
      play=p<1?requestAnimationFrame(step):0;
    }
    step(now);
  }
  function release(){
    button.style.visibility=body.style.opacity=lamp.style.overflow=lamp.style.height="";
  }
  function settle(inside,navigate){
    const root=document.documentElement;
    const returning=root.classList.contains("pg-unfolding");
    cancelAnimationFrame(frame);frame=0;launch=null;
    stage.remove();stage.width=stage.height=1;
    release();
    if(inside){mount();show();}
    else unmount();
    if(navigate){
      if(inside){
        if(!returning){
          if(rect(lamp).height>innerHeight)lamp.scrollIntoView({block:"start",behavior:"instant"});
          else toMiddle(lamp);
        }
        focus(button);
      }else{
        // Complete this layout while scroll anchoring is still off.
        rect(ring);
        focus(ring);
      }
    }
    if(returning)requestAnimationFrame(()=>{
      if(launch?.back)return;
      root.classList.remove("pg-unfolding");
      // A hidden control can reject focus. Retry after layout only if
      // focus fell to the document and the reader has not moved on.
      if(navigate&&!launch&&!folded&&document.activeElement===document.body)focus(ring);
    });
  }

  const end=3.58;
  // One clock in either direction. 0..1 rolls up the waterfront, 1..2
  // gives the bird a lap, 2..3 rolls the world into the original little
  // lamp. Only then does the glass expand to let the reader look inside.
  function draw(t){
    const f=launch;
    f.t=t;
    const travel=within(t,1.93,2.85), zoom=within(t,3,end);
    stage.style.pointerEvents=zoom>.86?"none":"";
    if(zoom){
      if(!folded){
        scroll(f.bead);
        f.point=rect(led);f.low=rect(lamp).height;
        mount();f.high=rect(lamp).height;
        button.style.visibility="hidden";
      }
      lamp.style.overflow="hidden";
      lamp.style.height=mix(f.low,f.high,zoom)+"px";
      body.style.opacity=within(zoom,.25,1);
      if(!f.back)toMiddle(lamp);
    }else{
      if(folded){release();unmount();}
      if(!f.back&&t>1.93)scroll(mix(f.bank,f.bead,travel));
    }
    const w=document.documentElement.clientWidth,h=innerHeight;
    const d=Math.min(devicePixelRatio||1,2,Math.sqrt(2250000/(w*h)));
    const cw=Math.round(w*d),ch=Math.round(h*d);
    if(stage.width!==cw||stage.height!==ch){stage.width=cw;stage.height=ch;}
    g.setTransform(d,0,0,d,0,0);g.clearRect(0,0,w,h);
    const p=smooth(t), curve=sin(Math.PI*travel);
    const ledBox=zoom?f.point:rect(led), b=zoom?rect(button):ledBox,s=rect(sky);
    const bx=mix(ledBox.left+ledBox.width/2,b.left+b.width/2,zoom);
    // Aim at the lamp's landing position. Chasing its current position
    // would pull the globe out of sight on a long phone page.
    const dock=ledBox.top+ledBox.height/2+(zoom?0:scrollY-f.bead);
    const by=mix(dock,b.top+b.height/2,zoom);
    const rise=within(t,0,.76), land=within(t,2.07,2.78);
    const big=Math.min(1.38,Math.min(w,h)/410);
    const x=mix(mix(s.left+s.width*.5,w*.5,rise),bx,travel)+curve*w*.07;
    const y=mix(mix(s.top+98+s.width/tau,h*.5,rise),by,travel)-curve*h*.057;
    const span=s.width/(tau*100);
    const reach=mix(span,big,rise);
    const fit=w/(2*(100*sin(Math.min(p,.5)*Math.PI)/Math.max(.001,p)+66));
    const scale=mix(mix(reach,Math.min(reach,fit),within(t,.03,.28)),
      mix(ledBox.width,b.width,zoom)/size,within(t,2.23,2.85));
    const angle=mix(0,turn,within(t,.91,2.93));
    const phase=within(t,.72,2.61)*tau+lap%tau*within(t,2,3);
    g.save();g.translate(w/2,h/2);
    g.globalAlpha=within(t,0,.28)*(1-land);
    large.night(w/2,h/2,Math.min(w,h)*.47,green);g.restore();
    g.save();g.translate(x,y);g.scale(scale,scale);
    if(land){
      g.save();g.globalAlpha=land;large.bezel(green);g.restore();
    }
    large.city(f.map,p,angle,light,phase,f.pal,(turn-start)*4/tau*within(t,1.37,2.65));
    g.globalAlpha=within(t,.57,.91);
    large.bird(1.29+phase,.63+.33*sin(phase*10));
    if(land){
      g.beginPath();g.arc(0,0,186,0,tau);g.clip();
      g.globalAlpha=land;large.shine();
    }
    g.restore();
  }
  function open(back){
    stopSpin();drag=null;
    if(back){
      snap();turn%=tau;
      const high=rect(lamp).height;
      unmount(true);
      const point=rect(led),low=rect(lamp).height,bead=scrollY;
      mount();button.style.visibility="hidden";
      launch={back,high,low,point,bead,map:plan(),pal:palette(),t:end};
    }else{
      turn=start;lap=0;
      const bead=scrollY+rect(lamp).top+(rect(lamp).height-innerHeight)/2;
      launch={back,bank:scrollY,bead,map:plan(),pal:palette(),t:0};
    }
    document.body.append(stage);
  }
  function fly(back){
    if(launch?.running)return;
    if(reduce.matches){turn=start;lap=0;settle(!back,true);return;}
    if(!launch)open(back);
    const from=launch.t,now=performance.now(),to=back?0:end;
    const duration=Math.abs(to-from)*(back?740:1180);
    launch.running=true;
    function step(ts){
      if(!launch)return;
      const p=sat((ts-now)/duration);
      if(p>=1)settle(!back,true);
      else{draw(mix(from,to,p));frame=requestAnimationFrame(step);}
    }
    step(now);
  }
  function unfold(){
    if(!folded||launch)return;
    // Return the real crossing beside the lamp. Its original slot can be
    // several screens away. Pass focus before removing the glass controls.
    document.documentElement.classList.add("pg-unfolding");
    strip.classList.add("pg-returned");
    if(lamp.nextElementSibling!==strip)lamp.after(strip);
    focus(ring);
    fly(true);
  }
  function pull(){
    if(launch?.running)return;
    if(folded&&!launch){settle(true,true);return;}
    fly(false);
  }
  function lift(dy){
    if(reduce.matches||launch?.running||(folded&&!launch))return;
    if(!launch)open(false);
    draw(sat(dy/Math.min(174,innerHeight*.32)));
  }
  function seat(){
    const h=new URLSearchParams(location.search).get("h")||"";
    const anim=!reduce.matches && (/(?:^|Rr)Ss$/.test(h) || /SsRr$/.test(h));
    settle(true,true);
    if(anim)rotate(0,true);
  }
  // Leave native vertical touch panning and all wheel gestures alone.
  // Turning the seated globe takes only the horizontal part of a drag.
  const spinBy=dir=>{
    const quarter=(turn-start)*4/tau;
    rotate((Math.round(quarter)+dir-quarter)*tau/4);
  };
  spin.firstChild.onclick=()=>spinBy(-1);
  spin.lastElementChild.onclick=()=>spinBy(1);
  spin.children[1].onclick=unfold;
  button.onkeydown=e=>{
    if(e.key==="ArrowLeft"||e.key==="ArrowRight"){
      e.preventDefault();spinBy(e.key==="ArrowRight"?1:-1);
    }
  };
  button.onpointerdown=e=>{
    if(!e.isPrimary||e.button||launch)return;
    button.setPointerCapture(e.pointerId);drift=0;
    drag={id:e.pointerId,x:e.clientX,y:e.clientY,angle:turn,lap};
  };
  button.onpointermove=e=>{
    if(!drag||drag.id!==e.pointerId)return;
    const dx=e.clientX-drag.x;
    if(!drift && (Math.abs(dx)<6 || Math.abs(dx)<Math.abs(e.clientY-drag.y)))return;
    stopSpin();drift=Math.sign(dx)||drift;
    if(reduce.matches)return;
    turn=drag.angle+dx*4/rect(button).width;
    lap=drag.lap+Math.abs(dx)*.024;show();
  };
  button.onpointercancel=()=>{
    if(drag&&drift){turn=drag.angle;snap();lap=drag.lap;drag=null;show();}
  };
  button.onlostpointercapture=()=>{
    if(drag&&drift&&!launch){
      const diff=Math.round((turn-start)*4/tau)*tau/4+start-turn;
      if(reduce.matches)spinBy(drift);else rotate(diff);
    }
    drag=null;
  };
  button.onclick=e=>{if(!drift||!e.detail)unfold();};
  function interrupt(){
    if(launch){cancel();settle(folded,false);}
  }
  for(const name of ["wheel","touchstart","pointerdown","pagehide","blur","pointercancel"])
    window.addEventListener(name,interrupt,{passive:true});
  window.addEventListener("keydown",e=>{
    if(launch && ["Tab","Escape","PageUp","PageDown","ArrowUp","ArrowDown","Home","End"," "].includes(e.key)){
      cancel();
      const back=e.key==="Escape"?launch.back:folded;
      settle(back,e.key==="Escape");focus(back?button:ring);
    }
  });
  document.addEventListener("visibilitychange",()=>{if(document.hidden)interrupt();});
  function still(){
    if(!reduce.matches)return;
    stopSpin();
    if(launch){cancel();settle(!launch.back,true);}
    else{snap();show();}
  }
  if(reduce.addEventListener)reduce.addEventListener("change",still);
  else reduce.addListener(still);
  window.addEventListener("resize",()=>{
    if(folded&&!launch)requestAnimationFrame(show);
  });
  return {pull,seat,lift};
}
