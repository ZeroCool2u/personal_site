// Night porter. One page per roof. The server owns the things and the landings.
const tau=Math.PI*2,{sin,cos,abs,min,max,round}=Math;
const sat=t=>max(0,min(1,t)), lerp=(a,b,t)=>a+(b-a)*t;
const ramp=(t,a,b)=>sat((t-a)/(b-a));
const smooth=t=>t*t*(3-2*t), go=(t,a,b)=>smooth(ramp(t,a,b));
const jump=t=>4*sat(t)*(1-sat(t));
const ink="#111325",dark="#201b31",paper="#fff5c7",gold="#ffcc65",blue="#9bd9e7";
function random(s){
  return ()=>{s=(Math.imul(s,1664525)+1013904223)>>>0;return s/4294967296;};
}
function tools(g){
  const pen=(p,c,w)=>{g.strokeStyle=c;g.lineWidth=w;g.stroke(p);};
  const fill=(p,c,edge,w)=>{g.fillStyle=c;g.fill(p);if(edge)pen(p,edge,w);};
  const line=(d,c,w=1)=>pen(new Path2D(d),c,w);
  const shape=(d,c,edge,w=2)=>fill(new Path2D(d),c,edge,w);
  const oval=(x,y,r,h,c,edge,w=2)=>{
    const p=new Path2D();p.ellipse(x,y,r,h,0,0,tau);fill(p,c,edge,w);
  };
  const dot=(x,y,r,c,edge,w)=>oval(x,y,r,r,c,edge,w);
  const box=(x,y,w,h,c)=>{g.fillStyle=c;g.fillRect(x,y,w,h);};
  const colors=(p,c)=>{c.forEach((v,i)=>p.addColorStop(i/(c.length-1),v));return p;};
  const grad=(x,y,u,v,...c)=>colors(g.createLinearGradient(x,y,u,v),c);
  const halo=(x,y,r,c)=>dot(x,y,r,colors(g.createRadialGradient(x,y,0,x,y,r),[c,c.slice(0,7)+"00"]));
  const at=(x,y,s=1,a=0,h=s)=>{g.save();g.translate(x,y);g.rotate(a);g.scale(s,h);};
  const pop=()=>g.restore();
  function star(x,y,r,c){
    at(x,y,r/10);shape("M0-14Q1-1 10 0Q1 1 0 14Q-1 1-10 0Q-1-1 0-14",c);pop();
  }
  function shine(x,y,k){
    at(x,y,k);line("M-28 1l-18 -5M-22 -10l-13 -14M-11 -19l-4 -16M28 1l18 -5M22 -10l13 -14M11 -19l4 -16",paper,3);pop();
  }
  g.lineCap=g.lineJoin="round";
  return {g,line,shape,oval,dot,box,grad,halo,at,pop,star,shine};
}

// The far bank is cut once per resize. The nearest bricks, wires and birds
// are separate so the camera can climb past the windows and follow the boots.
function backdrop(layer,L,r,scale){
  const {w,h}=L;
  layer.width=round(w*scale);layer.height=round(h*scale);
  const {g,grad,halo,box,at,pop,star,oval,dot,shape,line}=tools(layer.getContext("2d"));
  g.scale(scale,scale);
  const ri=random(r.seed^353),band=r.zone,mx=w*.595,my=h*.257,R=min(85,w*.105);
  const skies=[
    ["#0d1634","#253d69","#875583","#f8987c"],
    ["#12152f","#483560","#975675","#ffa16c"],
    ["#08152e","#104b60","#437b92","#eca482"],
    ["#180e35","#40316f","#b65489","#ffa783"],
    ["#101d49","#3e538b","#aa7baf","#ffb193"],
    ["#04081a","#151942","#453d7a","#49a9b0"]
  ];
  box(0,0,w,h,grad(0,0,0,h*.78,...skies[band]));
  halo(w*.68,h*.61,w*.51,"#ff986c60");
  for(let i=0;i<245;i++){
    const x=w*ri(), y=h*.56*ri();
    dot(x,y,.3+ri()*.95,i%4?"#ffefcc99":"#fff8bba1");
    if(i%16===2){halo(x,y,11,"#fccea94f");star(x,y,1+ri()*3.7,paper);}
  }
  halo(mx,my,R*2.86,"#ffab5470");halo(mx,my,R*1.55,"#ffc4518c");
  for(const q of [1.054,1.12,1.27]){
    g.beginPath();g.arc(mx,my,R*q,0,tau);g.strokeStyle="#fff8db35";g.lineWidth=1;g.stroke();
  }
  dot(mx,my,R,grad(mx,my-R,mx,my+R,"#fffee1","#ffea96","#ffad61"),paper,2);
  for(const [x,y,d] of [[-41,-21,14],[-36,-44,5],[39,32,18],[12,49,9],[49,-14,5],[-8,-52,7],[-52,7,6],[-21,-12,3]]){
    dot(mx+x*R/77,my+y*R/77,d*R/77,"#df762629");
  }
  for(let i=0;i<19;i++){
    const x=ri()*w,y=ri()*h*.36+h*.12;
    if(abs(x-mx)<R*1.25 && y<my+R*.56)continue;
    at(x,y,.36+ri()*.86,0,.26+ri()*.48);
    shape("M-111 2Q-79-3-59-2Q-31-38-3-7Q22-15 35-3L99 0Z",i%3?"#c99cbb38":"#ffe3be50");
    line("M-129 7h49m12-1h95m-74 8h39","#ffc69b75",1.5);pop();
  }
  if(band>3){
    for(let i=0;i<5;i++){
      at(w*ri(),h*.18+ri()*h*.56,ri()*.48+.35);
      shape("M-14-10C-30-47 30-47 14-10L4 3H-4Z","#d28380",dark);
      line("M-5 0l1 14h8l1-14M0-36V2",dark,2);box(-4,11,8,6,ink);pop();
    }
  }
  const river=h*.79;
  for(let j=0;j<3;j++){
    let x=-42;
    while(x<w+18){
      const width=16+ri()*(18+j*21);
      const y=river-(.32-j*.128)*h-ri()*(.2-j*.027)*h;
      const c=["#685176","#3d395e","#202748"][j],lit=j>0?"#ffbd73d0":"#ffc49590";
      const left=x+width*.5;
      box(x,y,width+.5,river-y,c);
      if(ri()>.37)box(x+3,y-6,width*.47,9,c);
      if(ri()>.72){
        const t=y-15-ri()*41;
        box(left-1,t,1.8,y-t,c);
        if(band===1||ri()>.56){
          box(left-10,t+5,20,2,c);box(left-9,t+9,18,1,c);dot(left,t,1.7,"#ff876b");
        }else{
          shape(`M${left-8} ${y}l8 -${y-t}l8 ${y-t}z`,c);
        }
      }
      if(ri()>.82 || (band===2&&ri()>.6)){
        at(left,y, .44+j*.18);
        line("M-14 0l4-30L14 0l-4-30L-14 0",c,3);
        box(-17,-48,34,31,c);shape("M-22-47L0-60 22-47Z",c);
        line("M10-43v21m-20-15h20","#ffca8033",2);pop();
      }
      for(let a=x+4;a<x+width-5;a+=7+j*2)for(let k=y+7;k<river-4;k+=9+j*2){
        if(ri()>.65)box(a,k,3+j,4+j,ri()>.24?lit:"#acf6ff92");
      }
      x+=width-1;
    }
    if(j!==2)box(0,h*.18,w,h*.62,grad(0,h*.28,0,river,"#ff8c6700","#fd9078aa"));
  }
  box(0,river,w,h-river,grad(0,river,0,h,"#626487","#222e51","#101831"));
  for(let i=0;i<310;i++){
    const x=w*ri(),y=river+(h-river)*ri();
    box(x,y,2+ri()*22,.6+ri()*1.4,abs(mx-x)<ri()*106?"#ffcf809a":i%2?"#99a9d157":"#2a1c5060");
  }
  // Arch bridge, and the last tram.
  at(w*.557,river+21);
  shape("M-192 1H194V67H139C139 13 16 13 16 67H0C0 12-123 12-123 67H-192Z","#161c36");
  box(-200,-3,400,6,"#31233b");line("M-191-3H195","#efab86",1.4);
  for(let i=-3;i<5;i++){
    box(i*42,-16,2,14,ink);halo(i*42,-17,8,"#ffb75663");dot(i*42,-17,1.9,"#ffe098");
  }
  box(-35,-12,31,10,"#aa3529");for(let i=0;i<5;i++)box(i*5-32,-10,3,4,paper);
  pop();
  // Fixed flecks keep the ink from swimming when the camera moves.
  for(let i=0;i<4200;i++)box(ri()*w,ri()*h,1,1,i%2?"#ffebbc21":"#14113230");
}
function brush(t){
  const {g,grad,halo,box,at,pop,star,oval,dot,shape,line,shine}=t;
  function boot(x,y,z,a,k){
    at(x,y,z,a,z*k);
    // Two open rubber tops. The soles and tread hinge with the toe.
    shape("M-22-7Q-18-28-26-70L6-72L4-42Q3-31 14-26L27-21Q36-17 35-6L33-3H-20Z",
      grad(-25,-28,14,-26,"#831728","#e53226","#ff4831","#c91e1f"),ink,3);
    shape("M-22-7L-20-32L-14-38L-6-29Q-9-9 25-13L34-6Z","#9e1729");
    line("M-14-61l2 22m29 16q12 2 13 7","#ff9f6b",3.3);
    line("M-5-28l9 -3M-4-25l11 -3","#780f20",2);
    shape("M-27-73L8-75L8-63Q-5-58-25-61Z","#e62c24",ink,2);
    shape("M-25-68Q-10-66 7-70L7-65Q-10-61-25-63Z","#ffce55");
    oval(-10,-74,17.6,5,"#501526","#ff8162",2.4);
    line("M-25-72q-6-12 1-13q6 0 5 10","#ff5942",4);
    shape("M-23-10Q2-6 17-9L35-11L35-3L30 0H3L-7-3L-9 0H-24Z","#282134",ink,2);
    line("M-22-8L31-9","#ffbd60",2);
    for(let i=-19;i<34;i+=9)box(i,-4,4,5,ink);
    pop();
  }
  function pigeon(open,nod){
    at(0,-4,1,0,.9+open*.1);
    for(let x of [-21,11]){
      line(`M${x} -23l2 22m-10-3l16 6m-7-8l-9 9`,"#fb7588",4.3);
    }
    shape("M17-35l40-15-5 14-36 19Z","#455378",ink);
    oval(2,-38,44,33,grad(0,-69,3,-9,"#59628b","#8ca2b5","#f0ddd1"),ink,3);
    shape("M-7-56C22-72 29-44 43-31Q7-12-7-56","#50557b",ink);
    line("M8-48l9 13m1-16l10 13","#d4ccc3",3);
    at(-19,-57,1,nod*.46);
    shape("M-16 12Q-9 31 8 24Q28 20 20-8Q2-36-16-19Z","#228882",ink);
    line("M-12 9Q8 20 16 3","#65cfac",4);
    oval(0,-14,23,21,"#555578",ink,2.7);
    shape("M-19-17L-38-8L-18-5Z",gold,ink);
    dot(-10,-14,7,ink,paper);dot(-12,-16,2.4,paper);
    at(4,-35,1,.2);shape("M-18-10Q1-22 19-9L16 5H-15Z","#b62831",ink,2.5);
    line("M-15-3h30",gold,3);shape("M-15 2H12Q-15 16-28 7Z",ink);
    dot(-1,-9,3,gold);pop();pop();pop();
  }
  function bell(h){
    const rim=grad(-62,-20,62,-20,"#512339","#e18c3d","#fff7b5","#c57222","#733437","#fff59d","#774024");
    halo(0,-54,102,"#ffae393e");
    oval(0,-9,69,10,"#512438",ink,3);box(-67,-18,134,10,ink);
    oval(0,-18,67,9,rim,ink,3);
    at(0,-18,1,0,1-.12*h);
    box(-5,-75+h*13,10,22,rim);oval(0,-77+h*13,16,5,rim,ink,3);
    line("M-12 -79h19",paper,2);
    shape("M-59-9Q-58-46-23-56L-14-58Q0-65 14-58Q55-46 59-10C51 2-48 3-59-9Z",
      grad(-7,-57,0,0,"#fff6af","#ffc657","#ce6927","#853c2c","#dd8133"),ink,3);
    shape("M-48-19Q-42-48-15-51Q-28-37-29-18Z","#fff6b4");
    shape("M13-54Q38-34 29-13L49-17Q41-43 13-54Z","#94342499");
    line("M-54-12Q2-4 53-13","#ffe792",3);
    line("M-6-60h12",paper,2);pop();
    if(h>.15)shine(0,-78,1+h*.5);
  }
  function dish(v,nod){
    const metal=grad(-64,-26,64,-11,"#3a445d","#9acbdd","#ecfffa","#7499b8","#384862","#c8f6f3");
    if(v>.22){
      at(0,0,1,0,v);pigeon(v,nod);pop();
    }else {
      line("M-29 1l11-6 8 7M22 2l-8-7-6 7","#f77f81",5);
    }
    at(0,-10-108*v,1,v*.27);
    box(-3,-72,6,19,gold);dot(0,-72,8,gold,ink);
    shape("M-58-3Q-58-50-8-60H8Q56-51 58-3Z",metal,ink,3);
    line("M-43-23Q-39-39-20-48",paper,4);
    shape("M-68-12Q0-4 68-12L63-2Q3 9-63-2Z",metal,ink,3);
    line("M-61-10Q0-4 61-10",paper,2);pop();
  }
  function tank(h){
    for(let k=-1;k<=1;k+=2){
      at(0,0,k,0,1);
      line("M35-55L44-2M-36-56L42-8",ink,8);
      line("M35-55L44-2M-36-56L42-8","#648596",3);pop();
    }
    at(0,-49-h*12,1,h*.08);
    const wood=grad(-48,0,49,0,"#594556","#ac5640","#f5a761","#954337","#48293a");
    box(-49,-79,98,78,ink);box(-47,-77,94,73,wood);
    for(let i=-44;i<47;i+=9)box(i,-78,2,74,"#3817308c");
    for(let i of [-70,-55,-22,-10]){
      box(-51,i,102,6,ink);box(-51,i,102,2,"#c8dbce");
    }
    shape("M-61-76L0-108L61-76Z","#48737c",ink,4);line("M-57-77l57-30l56 29",gold,2);
    line("M-9-98L-23-78M6-98L19-78",blue,2);
    line("M41-19h19v55",ink,7);line("M41-19h19v55",blue,3);pop();
    if(h>.01)for(let i=0;i<6;i++)dot(51-i*16,-164-h*(i%3*18+9),2+i%4,blue,paper);
  }
  function cup(h){
    line("M28-64C89-81 70-7 30-18",ink,15);
    line("M28-64C89-81 70-7 30-18",blue,8);
    shape("M-43-68L-33-8Q0 6 35-8L42-67Z",grad(-39,0,36,0,"#316383","#cadae0","#eff7e5","#6599a8"),ink,3);
    oval(0,-67,43,11,"#244569",paper,4);
    line("M-42-70Q0-83 42-70","#256491",3);line("M-37-3Q0 5 37-3",ink,4);
    star(-4,-35,10,"#a43627");
    if(h>.05){at(-39,-67,1,-h*.58);line("M0 0l-43-33",gold,6);dot(-46,-37,9,gold,ink);pop();shine(4,-83,h);}
  }
  function piano(h){
    for(let x of [-45,45])box(x,-30,10,30,ink);
    box(-59,-88,118,68,ink);box(-55,-84,110,30,"#7f3b43");box(-54,-49,108,17,paper);
    for(let i=-51;i<50;i+=9){
      box(i,-49,1.8,17,ink);if(i%4)box(i-2,-49,5,9,ink);
    }
    box(-67,-94-h*15,134,9,"#b76b47");dot(0,-67,7,gold);
    if(h>.1){oval(32,-99-30*h,9,6,gold);box(38,-129-30*h,3,30,gold);}
  }
  // Small clockwork. All parts use the same local coordinates, whether
  // you're looking across the gap, over the chimney or into a boot.
  function toy(key,h){
    const copper="#d77c42",red="#ff5842",iron="#577287",pink="#ff83a4",glass="#85d9ec",teal="#2ea799";
    const brass=grad(-42,0,38,0,"#ab5637",gold,paper,"#b76b3c");
    const tin=grad(-38,0,40,0,"#4c6781","#e1fdff","#9cc1d7","#355668");
    function slab(x,y,w,l,c=copper){
      box(x-2,y-2,w+4,l+4,ink);box(x,y,w,l,c);
      box(x,y,w,2,"#fff7bf92");box(x,y+l-4,w,4,"#2b143756");
    }
    const base=()=>slab(-41,-10,82,9,brass);
    const peg=(x,y,a,b,c=gold,w=5)=>{
      const d=`M${x} ${y}L${a} ${b}`;
      line(d,ink,w+4);line(d,c,w);
    };
    function wheel(x,y,r,c,a=0,n=6){
      at(x,y,1,a);dot(0,0,r,ink);dot(0,0,r-4,c);dot(0,0,r-10,dark);
      for(let i=0;i<n;i++){g.rotate(tau/n);line(`M0 0V-${r-7}`,c,4);}
      dot(0,0,r*.23,paper,ink);pop();
    }
    const sparks=(x,y,c)=>{
      if(h)for(let j=0;j<9;j++)star(x+h*cos(j*7)*54,y-h*(j%4+1)*15,h*(3+j%5),c);
    };
    const lid=(y,c=red)=>{slab(-33,y,66,11,c);dot(0,y-5,6,gold,ink);};
    const foot=()=>{base();slab(-6,-65,12,55,brass);};
    const crank=(x,y)=>{at(x,y,1,4*h);peg(0,0,19,18);dot(20,18,7,red,ink);pop();};
    const ways=["#fff9cc","#7ccee0","#dd6041","#68b29d"];
    switch(key){
    case "water_valve":
      at(-14,0,.8);tank(h);pop();
      wheel(21,-39,32,red,h*2.8);break;
    case "metronome":
      shape("M-51 0L-21-119H20L51 0Z",copper,ink,4);
      shape("M-31-21L-12-113H10L30-21Z",dark);
      for(let i=0;i<9;i++)box(-5,-103+i*9,10,2,gold);
      at(0,-23,1,-.38+h*1.08);peg(0,0,0,-101,paper,3);slab(-11,-57,22,17,brass);pop();
      dot(0,-21,8,gold,ink);base();break;
    case "weathervane":
      foot();peg(-53,-43,55,-43);shape("M69-43L47-55V-30Z",gold,ink);
      at(0,-58,cos(h*6.1));
      shape("M-6-14Q-42-69-52-11Q-40-23-25-14Q-64-28-54 8Q-46 0-31 1Q28 25 29-29L40-37L31-42Q10-60 2-26Z",brass,ink,3);
      dot(22,-40,3,ink);dot(13,-52,6,red,ink);pop();break;
    case "cuckoo":case "pendulum":
      slab(-35,-98,70,92);shape("M-51-87L0-130L51-87Z",red,ink,3);
      dot(0,-66,26,paper,ink);line("M0-85V-66L15-62",ink,4);
      at(0,-38,1,.6-h*1.3);peg(0,0,0,30,ink);dot(0,27,10,gold,ink);pop();
      if(key==="cuckoo"){
        slab(-12,-108,24,17,ink);at(0,-93,1+h*.6);
        line(`M0-3l5 -${h*6}l-6 -${h*7}l5 -${h*7}`,gold,3);
        bird(5,-19*h,0,1);pop();
      }
      break;
    case "periscope":
      base();slab(-13,-117,26,111,tin);
      at(0,-111,1,.51*h);slab(-14,-15,47,32,brass);oval(34,0,8,18,blue,ink);star(42,0,4+16*h,paper);pop();break;
    case "telescope":case "kaleidoscope":
      peg(0,-70,30,0);peg(0,-70,-30,0);peg(0,-70,0,0);
      at(0,-73,1,-.43+.62*h);slab(-63,-6,30,13,tin);slab(-38,-15,64,30,brass);slab(22,-22,29,44,brass);
      oval(52,0,11,23,blue,ink);star(55,-4,5+10*h,paper);
      if(key==="kaleidoscope")for(let j=0;j<8;j++)dot(j*9-30,sin(h*6+j)*7,5,ways[j%4],ink,1);
      pop();break;
    case "megaphone":case "gramophone":case "foghorn":
      if(key==="gramophone"){
        slab(-56,-26,107,24);oval(-10,-31,39,8,ink);oval(-10,-32,16,4,red);
        crank(40,-21);line("M-36-23V-70",gold,8);
      }else foot();
      at(-12,-66,1,-.24-.32*h);
      shape("M-41-7Q15-9 52-42L52 42Q9 5-41 7Z",key==="megaphone"?tin:brass,ink,3);
      oval(51,0,17,42,dark,gold,5);oval(47,0,6,22,copper);
      if(h)oval(76+18*h,0,8,54*h,"#fff1a914",paper,2);
      pop();break;
    case "lantern":case "lamp_hood":
      line("M-29-78Q0-148 29-78",ink,6);
      slab(-37,-84,74,77,tin);slab(-25,-71,50,58,"#127665");
      halo(0,-41,55+h*36,h>.3?"#5cff84de":"#b4ff76aa");
      dot(0,-41+12*h,12+6*h,"#d8ff8e",ink);lid(-90,iron);base();break;
    case "toaster":case "typewriter":case "floppy_drive":
      if(key==="toaster"){
        for(let j=0;j<2;j++){
          at(-23+j*44,-45-(56+j*10)*h,1,(j?1:-1)*h*.3);
          slab(-17,-35,34,38,paper);line("M-10-28L4-9L16-26",iron,2);pop();
        }
        slab(-53,-60,106,55,tin);slab(54,-40+h*25,17,7,red);
        for(let j=0;j<6;j++)slab(j*13-35,-44,5,25,h>.3?red:ink);
      }else if(key==="typewriter"){
        at(16*h,0);slab(-58,-64,117,13,iron);slab(-38,-95-19*h,76,50,paper);
        for(let j=0;j<4;j++)box(-30,-88-19*h+6*j,40+sin(j)*16,2,ink);pop();
        slab(-54,-48,108,47,teal);
        for(let j=0;j<32;j++)dot(-43+j%8*12,-10-10*(j>>3)-(j%11===0?7*h:0),4,paper,ink);
      }else{
        slab(-59,-69,118,66,"#ead5b2");slab(-43,-50,86,11,ink);
        at(16,-42,1,-h*1.5);slab(-6,-9,12,35,iron);pop();
        dot(-40,-20,5,h>.4?"#81ff84":red,ink);
      }
      break;
    case "accordion":{
      const x=43-17*h;
      slab(-x,-74,2*x,64,red);
      for(let j=-4;j<5;j++)slab(j*x/5,-75,3,66,"#ffb273");
      slab(-x-22,-88,26,86,red);slab(x,-88,26,86,paper);
      for(let j=0;j<9;j++){
        dot(-x-9,-78+j*8,3,paper,ink,1);box(x,-79+j*9,14,4,ink);
      }
      break;
    }
    case "jackbox":
      crank(51,-30);slab(-43,-59,86,58,teal);star(0,-30,16,paper);
      at(-44,-60,1,-1.56*h);slab(0,-11,90,11,red);pop();
      if(h>.1){
        slab(-13,-52-50*h,26,50*h,pink);
        oval(0,-55-h*57,20,17,gold,ink);
        for(const a of [-11,11])dot(a,-55-h*57,9,glass,ink,3);
      }
      break;
    case "fan":case "pinwheel":
      foot();at(0,-71,1,h*5.4);
      for(let j=0;j<4;j++){
        g.rotate(tau/4);shape("M0 0L-4-47Q31-35 20-23Z",key==="fan"?brass:ways[j],ink);
      }
      if(key==="fan")dot(0,0,49,"#0000",paper,2);
      dot(0,0,9,red,ink);pop();break;
    case "seesaw":
      shape("M-29 0L0-34L29 0Z",iron,ink);
      at(0,-32,1,.31-.72*h);slab(-66,-6,132,12);dot(0,0,6,paper,ink);
      boot(41,-8-54*h,.51,h,1);pop();break;
    case "bellows":{
      const d=1-.79*h;
      slab(-45,-10,88,10,"#89452c");
      at(31,-18,1,.13);
      shape(`M0 0L-78 ${-62*d}L-78 0Z`,"#722330",ink,4);
      for(let j=1;j<=4;j++){
        const y=-j*12*d;
        line(`M-77 ${y}L-5 0`,"#c35a43",4);
        line(`M-77 ${y+2}L-5 0`,"#3e1c2a",2);
      }
      for(const y of [0,-62*d]){
        peg(-92,y,7,0,copper,10);
        for(let j=1;j<=4;j++)dot(-j*17,y*j*17/92,2.3,paper);
      }
      shape("M3-9L39-4V4L3 9Z",brass,ink);
      slab(35,-7,6,14,brass);dot(0,0,10,gold,ink);dot(0,0,4,ink);pop();
      break;
    }
    case "musicbox":case "abacus":
      slab(-57,-82,114,80,copper);slab(-48,-73,96,61,ink);
      if(key==="musicbox"){
        crank(52,-38);slab(-28,-68,56,32,brass);
        for(let i=0;i<8;i++)slab(-39+10*i,-44,5,22+sin(i+h*6)*6,tin);
      }else for(let j=0;j<4;j++){
        peg(-48,-63+14*j,48,-63+14*j,paper,1);
        for(let i=0;i<5;i++)dot(-39+11*i+33*sat(h*2-j*.3),-63+14*j,5,ways[j],ink,1);
      }
      break;
    case "kite_reel":case "tape_reel":case "pulley_drum":
      foot();wheel(0,-54,43,key==="tape_reel"?tin:copper,4*h);
      if(key==="kite_reel"){
        line(`M0-54Q50 -54 44 ${-163-h*40}`,paper,2);
        at(43,-138-35*h,1,.15*h);shape("M0-29L23-7L0 30L-22-7Z",red,ink);line("M0-29V30M-22-7H23",paper,1.5);pop();
      }else if(key==="tape_reel")line(`M0-93C75 -104 48 ${-17-60*h} 89 ${-12-82*h}`,ink,6);
      else {line(`M-2-93Q54 -97 45 ${-11-h*71}`,gold,4);dot(45,-11-h*71,8,copper,ink);}
      break;
    case "umbrella":
      line("M-22-19Q-10 8 0-20V-118",ink,7);
      at(0,-101,1,0,.7-1.6*h);
      shape("M-71 50Q-43-52 0-21Q63-17 71 50Q51 31 37 49Q17 30 0 50Q-18 31-37 49Q-53 32-71 50",red,ink,3);
      line("M0-21Q23 0 37 49M0-21Q-30 1-37 49",paper,3);pop();break;
    case "thermometer":case "compass":
      base();dot(0,-56,51,brass,ink,4);dot(0,-56,41,paper,ink,3);
      at(0,-56);
      for(let j=0;j<16;j++){g.rotate(tau/16);box(0,30,2,7,ink);}
      g.rotate(-.7+h*(key==="compass"?4:1.6));
      shape("M-5 10L0-36L6 10Z",red,ink);dot(0,0,5,ink);pop();break;
    case "mailbox":
      foot();slab(-55,-99,110,54,iron);
      slab(29,-96,25,48,tin);at(-10,-72,1,h*1.57);peg(0,0,-42,0);slab(-51,-7,21,18,red);pop();
      if(h>.1)dot(50+21*h,-40+33*h,8,copper,ink);
      break;
    case "carousel":
      base();slab(-55,-25,110,18,copper);slab(-5,-116,10,100,brass);
      for(let j=0;j<4;j++){
        const a=h*4+j*tau/4;
        at(46*cos(a),-48+13*sin(a));box(-1,-50,3,65,gold);
        shape("M-14 0L7-1L10-16L20-8L14-3L10 11H-8Z",ways[j],ink);pop();
      }
      shape("M-68-84L0-124L68-84Z",red,ink);
      shape("M-31-85L0-124L30-85Z",paper);dot(0,-124,5,gold);break;
    case "percolator":case "tar_kettle":case "oil_can":case "kettle_42":case "spout_418":
      line("M-33-74Q-87-55-32-19",ink,12);
      shape("M21-9L68-78L55-81L13-45Z",brass,ink,3);
      oval(0,-44,46,41,key==="oil_can"?red:key==="kettle_42"?paper:key==="spout_418"?iron:brass,ink,3);
      if(key==="tar_kettle"){peg(-10,-81,17-52*h,-126,copper,7);oval(0,-80,29,6,ink);}
      else lid(-87-16*h,iron);
      for(let i=0;i<3;i++)if(h||key==="spout_418")dot(59+i*4,-84-i*16-h*45,4+i*3,"#f6faffbc");
      break;
    case "pigeon_coop":
      slab(-44,-86,88,83,copper);slab(-28,-58,56,52,ink);
      shape("M-58-80L0-120L58-80Z",teal,ink);
      for(let j=-1;j<=1;j++){at(j*(8+37*h),-9,.44);pigeon(h,-h);pop();}
      slab(-29,-62-h*26,58,32,copper);break;
    case "wind_chime":
      peg(0,-113,0,0);peg(-51,-112,51,-112);
      for(let i=-2;i<=2;i++){
        at(i*20,-110,1,sin(i*8+h*3)*h*.32);
        box(0,0,2,25,ink);slab(-5,22,13,67-abs(i)*13,tin);pop();
      }break;
    case "magnet_crane":
      base();slab(-40,-125,14,122,iron);slab(-53,-134,106,15,brass);crank(-34,-49);
      at(22,-60+39*h);box(-2,-96+40*(1-h),4,85,ink);
      line("M-14 6V-16Q0-31 14-16V6",red,10);box(-18,4,9,8,paper);box(10,4,9,8,paper);pop();break;
    case "lantern_slide":
      base();slab(-38,-80,75,70,red);slab(31,-60,22,22,tin);
      dot(-11,-46,18,ink,brass,4);star(-11,-46,11,brass);
      if(h>.05){
        at(54,-51,h);
        shape("M0 0L101-78V11Z","#fffebb7d");
        shape("M18-26Q17-58 48-43L65-35L84-52L73-32L94-24L68-25Q23-1 18-26Z",blue,ink);dot(28,-31,2,ink);pop();
      }break;
    case "snowglobe":case "mirror_ball":
      base();at(0,-57,1,key==="snowglobe"?3*h:0);
      dot(0,0,51,iron,ink,3);dot(0,0,48,glass);
      if(key==="mirror_ball"){
        for(let j=-3;j<=3;j++)for(let i=-3;i<=3;i++){
          if(i*i+j*j>11)continue;
          box(i*12-5,j*12-5,11,10,ways[(i+j+8+round(h*9))%4]);
        }
        sparks(0,0,paper);
      }else{
        shape("M-11 34L-5-15H6L13 34Z",red,ink);slab(-9,-26,18,14,gold);
        line("M-9 5H10",paper,7);
        for(let j=0;j<30;j++)dot(39*cos(j*21+h*4),30*sin(j+h*6),2,paper);
      }
      line("M-40-4Q-37-26-17-36",paper,4);pop();break;
    case "pinball_bumper":case "trolley_bell":
      base();slab(-19,-56,38,45,tin);oval(0,-32+12*h,53,9,brass,ink);
      at(0,13*h);oval(0,-62,48,24,key==="trolley_bell"?brass:red,ink,3);
      star(0,-64,17,paper);pop();if(h>.1)shine(0,-68,h*1.2);break;
    case "weatherglass":
      base();oval(-10,-61,35,48,tin,ink,3);
      line("M-9-28Q42-13 46-54V-101",ink,12);
      line("M-9-28Q42-13 46-54V-101",paper,7);
      line(`M-9-28Q42-13 46-54V${-57-h*35}`,teal,5);
      oval(-10,-40,26,19,teal);break;
    case "marionette":
      at(0,-55-h*23,1,.13+h*.2);
      line("M-46-54H46M-31-54L-41 14M31-54L41 14",gold,2);
      for(let j of [-1,1]){
        peg(j*6,22,j*16,47-18*j*h,copper,7);peg(j*10,4,j*40,14,copper,7);
      }
      slab(-14,-4,28,30,teal);
      dot(0,-19,20,gold,ink);dot(-7,-17,3,ink);dot(7,-17,3,ink);
      slab(-19,-45,38,11,paper);pop();break;
    case "thermos":
      slab(-24,-91,48,86,tin);
      slab(-26,-11,52,11,iron);
      slab(-26,-68,52,45,"#258285");
      line("M-1-62v33M-16-54l30 17m0-17l-30 17",paper,3);
      for(let i=0;i<4;i++)dot(-16+11*i,-78+sin(i*5)*4,2,glass,paper);
      at(0,-94-26*h,1,h*.45);
      slab(-27,-17,54,23,iron);
      for(let i=-22;i<24;i+=5)box(i,-14,2,13,glass);
      pop();if(h)halo(17,-98,36*h,"#b9fdffdc");break;
    case "resin_jar":case "brass_siphon":case "flare_tube":
      slab(-25,-82,50,79,key==="flare_tube"?red:tin);slab(-23,-47,46,21,key==="resin_jar"?gold:teal);
      if(key==="brass_siphon"){
        slab(-12,-105,24,23,iron);peg(0,-99,36,-99);if(h)oval(45+h*26,-96,26*h,9,"#d4efffcf");
      }else{
        lid(-96-h*24,red);sparks(0,-90,key==="flare_tube"?red:paper);
        if(key==="resin_jar")for(let i=0;i<3;i++)box(i*10-10,-84-24*h,2,26*h,gold);
      }break;
    case "drawer_pull":
      slab(-54,-79,108,74,copper);slab(-45,-68,90,55,ink);
      at(16*h,16*h);slab(-43,-65,86,48,copper);dot(0,-39,10,gold,ink);pop();break;
    case "spool_phone":
      line(`M-40-36Q0 ${-65+148*h} 40-36`,paper,3);
      for(let j of [-1,1]){at(j*42,-12,.46,j*h);cup(0);pop();}
      break;
    case "flint_wheel":
      base();wheel(0,-42,41,tin,h*6,10);sparks(29,-70,gold);break;
    case "train_whistle":
      for(let i=-2;i<2;i++){slab(22*i+2,-90-i*15,18,89+i*15,brass);box(22*i+5,-68-i*15,12,8,ink);}
      base();sparks(0,-85,paper);break;
    case "ice_scoop":case "suction_cup":
      at(0,-4-h*18,1,.15+h*.31);slab(-5,-121,10,110,brass);
      shape("M-41 0Q-30-68 0-49Q36-60 41 0Z",key==="ice_scoop"?tin:red,ink,3);
      slab(-46,-8,92,8,iron);pop();break;
    case "flamingo":
      peg(-11,-46,-11,-2,pink);peg(-2,-45,20,-26,pink);peg(20,-26,10,-14,pink);
      oval(-8,-54,40,19,pink,ink,3);
      at(13,-51,1,.71*h);
      line("M0 0C-45-49 40-24 6-67",ink,19);
      line("M0 0C-45-49 40-24 6-67",pink,14);
      dot(7,-70,16,pink,ink);dot(11,-73,3,ink);
      shape("M19-74Q43-80 33-52L18-62Z",ink);pop();break;
    case "skillet":
      at(-7,-43,1,-.8+h*.48);slab(28,-6,70,12,iron);
      dot(0,0,42,ink);dot(0,0,38,iron);dot(0,0,34,dark);oval(-9,3,23,9,"#191727");pop();
      if(h>.23)shine(0,-65,h);break;
    case "bottle_organ":
      base();for(let i=-2;i<3;i++){
        at(i*24,-12,1,0,.77+.12*sin(i*4+h*4));
        slab(-10,-66,20,66,glass);slab(-5,-96,10,31,tin);box(-8,-37,16,31,paper);pop();
      }break;
    case "bubble_pipe":
      peg(-34,-13,11,-74,copper,9);
      dot(19,-85,20,"#b2faff66",gold,6);
      for(let i=0;i<3;i++)dot(19+h*(114-i*42),-89-h*(22+i*29),6+i*5,"#91ebef41",paper,2);
      break;
    case "clockwork_bird":
      base();at(-6,-13-57*h,2.4);bird(0,0,.31+h,-1);pop();
      crank(15,-47-57*h);break;
    case "wax_stamp":
      oval(0,-7,48,10,red,ink);at(0,21*h);slab(-34,-42,68,16,brass);
      slab(-7,-87,14,45,tin);dot(0,-88,19,copper,ink);pop();break;
    case "loose_slate":
      at(-53,-6,1,-h*.9);slab(0,-13,91,13,iron);dot(8,-5,4,gold,ink);pop();break;
    case "chalk_ring":case "tar_dimple":case "rust_print":
      oval(0,-7,47,9,dark,key==="chalk_ring"?paper:copper,4);
      for(let j=0;j<6;j++)dot(30*cos(j*7)+h*20,-8+4*sin(j*7)-h*j*6,4,j%2?iron:paper);
      if(key==="rust_print"){slab(-7,-30,14,23,tin);slab(-12,-42,24,11,tin);}
      break;
    case "bare_hook":case "wire_loop":case "nail_stub":
      at(0,-5,1,sin(h*6)*.43);
      line(key==="wire_loop"?"M-6 0C-63-91 65-83 13 0":key==="nail_stub"?"M0 0L-7-37L17-51M13-59L22-44":"M-6 0V-31C-6-88 53-68 29-30",ink,12);
      line(key==="wire_loop"?"M-6 0C-63-91 65-83 13 0":key==="nail_stub"?"M0 0L-7-37L17-51M13-59L22-44":"M-6 0V-31C-6-88 53-68 29-30",gold,5);
      pop();star(-7,-36,h*13,paper);break;
    case "frost_outline":
      slab(-49,-18,98,18,glass);box(-42,-17,84,12,ink);
      dot(30-h*60,-23,6,glass,paper);dot(41-h*29,-20,3,glass,paper);break;
    case "plank_404":
      at(0,-18,1,h*.33);slab(-58,-58,116,64,paper);
      line("M-42-49L-7-80L44-49",ink,3);dot(-42,-50,4,ink);dot(44,-50,4,ink);
      g.textAlign="center";g.font="bold 42px monospace";g.fillStyle=ink;g.fillText("404",0,-10);pop();break;
    case "dome_200":
      base();wheel(0,-54,47,brass,h*6,8);crank(0,-54);
      if(h)for(let j=0;j<4;j++)dot(-42+sin(j*6+h)*33,-104-100*h+j*11,12+j,"#b3f7ff44",paper);
      break;
    default:
      // A parcel until a new kind has its own drawing.
      slab(-42,-60,84,60);slab(-49,-71-h*16,98,18,red);
      box(-6,-70-h*16,12,69+h*16,gold);line("M0-68Q-56-108-27-110Q-10-111 0-68Q6-107 24-102Q46-94 0-68",gold,5);
      if(h>.2)shine(0,-92,1);
    }
  }
  function thing(key,h,near,raised,seed){
    if(!key)return;
    at(0,-(near?3:17)*h,1,h*.085);
    switch(key){
      case "bell":case "hotel-bell":bell(h);break;
      case "dish":case "serving-dish":dish(raised,h);break;
      case "water-tower":tank(h);break;
      case "cup":case "tin-cup":cup(h);break;
      case "piano":piano(h);break;
      default:toy(key,h);
    }
    pop();
  }
  function dent(x,y){
    at(x,y);
    shape("M-14-4l8-3L-5-18L0-8L11-12L8-2L17 5L3 4L-3 11L-6 3Z","#29132ea8");
    line("M-12 2L-6 4L-3 11L2 5L13 6","#fff3b7",2);
    line("M1 2L-4-4L4-3L4-7",ink,2);pop();
  }
  function face(x,y,w,h,z,seed,lit){
    at(x,y,z);
    const rand=random(seed),hi=h/z+444;
    box(0,0,w,hi,grad(0,0,0,220,"#633544","#38233a","#201d35"));
    for(let b=0;b<hi;b+=19)for(let a=-23*((b/19)%2);a<w;a+=46){
      box(max(a,0),b,min(44,w-a-2)+min(0,a),17,rand()<.5?"#fa774318":"#130f2929");
    }
    for(let j=0;j<hi/132;j++){
      for(let k=0;k<w/110-1;k++){
        at(k*108+20,j*132+58);
        const hot=rand()>.38;
        box(-6,-8,80,90,ink);
        box(0,0,66,72,hot?grad(0,3,0,72,"#fff3a2","#e7854c","#a5403e"):"#383650");
        for(let a=20;a<60;a+=22)box(a,0,4,73,ink);
        box(0,27,66,4,ink);
        if(j===0&&k===0){
          shape("M33 74Q23 66 21 53L18 42L26 47L35 46L40 41L39 54Q49 60 48 73Z",ink);
          line("M44 70q14-6 12-15",ink,4);dot(26,51,1.2,gold);dot(32,51,1.2,gold);
        }
        box(-12,76,90,6,"#876072");pop();
      }
    }
    const shaft=w-38;
    box(shaft-6,0,17,hi,ink);box(shaft-3,0,8,hi,"#466777");
    for(let i=16;i<hi;i+=85)box(shaft-7,i,20,7,ink);
    box(0,-23,w,36,ink);box(0,-23,w,22,"#26475d");
    for(let k=3;k<w;k+=26)line(`M${k} -3l9 -19`,"#577d94",2);
    box(-5,-6,w+10,7,"#6b5663");box(-5,-6,w+10,2,"#f39964");
    box(-5,-31,w+10,9,"#324458");box(-5,-31,w+10,2,"#fde5a0");
    for(let j=0;j<15;j++)box((w-19)*rand(),-28+rand()*4,rand()*15,1,blue);
    // A skylight on the outside corner.
    at(w-76,-32);
    shape("M-25 0L-15-22H18L26 0Z",ink,ink,3);
    const glass=lit==="on"?gold:lit==="off"?"#30445a":"#627c8b";
    shape("M-21-2L-14-20H16L22-2Z",glass);
    line("M-5-20L-7-2M7-20L9-2",ink,3);
    if(lit==="on")halo(0,-9,52,"#ffac3577");
    pop();pop();
  }
  function chimney(x,y){
    at(x,y);
    box(-68,-72,136,72,ink);
    for(let b=0;b<4;b++)for(let k=0;k<4;k++){
      const l=max(-65,-65+k*48-b%2*24), e=min(65,-20+k*48-b%2*24);
      if(e>l)box(l,-68+b*17,e-l,15,["#884751","#b9644c","#773949"][(b*2+k)%3]);
    }
    box(-78,-80,156,16,ink);box(-78,-79,156,6,"#ac7666");
    box(-76,-80,152,2,"#ffdc88");pop();
  }
  function ladder(x,y,h){
    at(x,y);
    for(let i=0;i<h;i+=32){
      box(-29,i,58,10,ink);box(-25,i,50,4,"#e38e49");
    }
    for(let k of [-28,28]){
      box(k-7,-5,15,h,ink);box(k-5,-6,9,h,"#a94e33");
      box(k-4,-5,3,h,"#ffbb57");dot(k,-3,6,ink);dot(k,-3,3,gold);
    }
    pop();
  }
  function pennant(x,y,wind){
    at(x,y);box(-3,-92,5,94,ink);
    dot(0,-91,5,gold,ink);
    shape(`M0-87Q-15 -95-34 ${-81+wind}L-25 -74L-35 ${-63+wind}Q-16 -75 0-67Z`,"#eb4333",ink,1.7);pop();
  }
  function bird(x,y,v,dir){
    at(x,y,dir,0,1);
    shape("M-21 0L-9-7Q-3-17 4-14Q10-14 12-9L18-7L11-6Q2 5-10-4L-20 3L-16-2Z",ink);
    shape("M-6-6L10-7Q1 3-6-6","#fbe4bc");
    dot(6,-11,1,paper);
    at(-3,-7,1,v);
    shape("M2 1Q-6 3-18-13Q-4-11 2-4Z","#244062",ink);
    line("M-15-11L-6-8",blue,1.3);pop();pop();
  }
  function mist(x,y,d,a,sec){
    at(x,y,d,0,1);g.globalAlpha*=a;
    for(let i=0;i<19;i++){
      const f=(sec*.33+i*.197)%1;
      const u=4+f*21+sin(i*3+sec)*12;
      const v=-12+f*f*202;
      halo(u,v,30+f*26,"#b2eeff"+round((1-f)*145).toString(16).padStart(2,"0"));
    }
    for(let i=0;i<7;i++)halo(-i*33,-4+sin(i+sec)*8,36,"#c9efff85");
    pop();
  }
  function wire(L,dip,wave,pulses,birds,t,up){
    const {x,y,X,Y}=L;
    const span=X-x,xx=q=>x+q*span;
    const yy=q=>lerp(y,Y,q)+(22+wave*sin(q*tau*1.5))*jump(q)+
      dip*(1-abs(2*q-1))+pulses.reduce((s,v)=>s-18*Math.exp(-((q-v)**2)*268)*sin(Math.PI*v),0);
    let d=`M${x} ${y}`;
    for(let i=1;i<=54;i++)d+=`L${xx(i/54)} ${yy(i/54)}`;
    line(d,ink,6);line(d,"#d48e51",2);
    for(let i=0;i<=1;i++){
      at(i?X:x,i?Y:y);
      box(-6,-8,12,30,ink);box(-3,-6,5,23,"#956252");
      dot(0,-5,9,ink);dot(0,-5,5,gold);dot(-1,-6,2,ink);pop();
    }
    for(let v of pulses){
      const b=yy(v);
      halo(xx(v),b,32,"#ffb239db");star(xx(v),b,11,paper);
    }
    birds.slice(0,10).forEach((p,i)=>{
      const q=lerp(.08+.84*p,.5+(i%2?-1:1)*(.16+.06*(i>>1)),sat(dip/82));
      bird(xx(q)+up*14*i,yy(q)-up*(90+28*i),up*1.6*cos(t*26+i),q>.5?-1:1);
    });
  }
  function breath(x,y,v,dir,icy){
    if(v<=0||v>=1)return;
    at(x,y,dir,0,1);
    g.globalAlpha*=sat(4*(1-v));
    if(icy){
      for(let j=0;j<15;j++){
        const z=v*(1+j/31);
        halo(z*93+sin(j)*22,55*z*z+18*cos(j*4),23+v*24,"#ecffffaa");
      }
    }else{
      const R=7+v*27;
      at(167*v,-71*v,1,-.42*v);
      for(let j=0;j<36;j++){
        const a=j*tau/36;
        dot(.58*R*sin(a),R*cos(a),3+v*3+sin(7*j),j%3?"#221b3688":"#b5acc799");
      }
      pop();
    }
    pop();
  }
  function paint(L,r,f){
    const {w,h,x,y,X,Y,b,m}=L;
    const {sec,life,dip,wave,back,echo,hit,flight,charge,step,pulses,paused}=f;
    const item=r.things[r.index];
    const rand=random(r.seed);
    const left=x+8, right=X-6;
    const k=r.zone;
    const rise=jump(flight);
    const climb=r.arrival==="climb"&&!step?1-go(sec,0,1.35):0;
    const fall=r.arrival==="fell"&&!step?1-go(sec,0,1.1):0;
    const reveal=sec<2.4&&r.arrival==="fell"?jump(sec/2.4):0;
    const slide=climb*246-fall*97;
    // Look out over the landing with the boots.
    const zoom=1+go(flight,.56,1)*.86;
    at(w*.5,h*.5,zoom);
    g.translate(-w*.5-(zoom-1)*.25*w,-h*.5-slide+(zoom-1)*66);
    g.drawImage(back,0,min(slide,slide*.82),w,h);
    // A few lights far behind the boots blink the last two roofs' replies.
    r.lights.forEach((value,i)=>{
      if(value<=0)return;
      const px=w*(.225+.116*i),py=h*(.285-.079*i);
      halo(px,py,38*value,i?"#8ffcffac":"#ffc559d1");
      star(px,py,12*value,i?blue:paper);
    });
    if(r.lost){
      const px=w*.36,py=h*.315;
      at(px,py);
      box(-24,0,48,h*.36,"#343355");
      box(-29,-5,58,6,ink);
      for(let i=0;i<5;i++)box(-14,16+16*i,4,8,gold);
      if(/skillet|pan/.test(r.lost)){
        oval(0,-10,13,6,ink);line("M6-11l20-11",ink,4);
      }else{
        at(0,-5,.24);thing(r.lost,0,false,0,r.seed);pop();
      }
      halo(1,-11,32,"#ffcb5cb2");star(1,-11,7+4*sin(sec*7),paper);pop();
    }
    if(k>1){
      const fog=k>3?"#d0c5ff66":"#e3e0f646";
      box(0,h*.48,w,h*.52,grad(0,h*.48,0,h,"#d9d8fc00",fog));
    }
    const small=.72;
    face(right,Y+20, (w-right+92)/small, h,small,r.farSeed,r.lamp);
    if(r.n===404){
      // One plank, and air where the elevation should be.
      at(0,y+hit*14);
      box(-5,0,left+16,14,"#ad6438");box(0,0,left+9,3,gold);
      for(let i=0;i<8;i++)box(rand()*left*.75,4+rand()*8,60,1,"#653946");
      pop();
    }else if(r.n===200){
      at(left/2,y);
      shape("M-210 0H200Q177 188 0 220Q-170 204-210 0Z","#69829eb0",gold,5);
      line("M-160 0Q-138 170 0 219Q135 173 157 0M-78 0Q-70 143 0 219Q70 159 71 0M0 0V219M-181 72Q0 102 183 72M-122 156Q0 189 119 156",paper,3);
      for(let i=0;i<13;i++){
        const x=rand()*260-130;
        line(`M${x} 0q-15 52 7 ${37+rand()*74}`,"#95bd76",4);
      }
      box(-230,-5,450,12,"#673d42");box(-230,-6,445,3,gold);pop();
    }else face(-30,y+32,left+30,h,1,r.seed,r.lamp);
    // Signs of the district, behind the playable object.
    at(0,y);
    if(k===0){
      const t=-h*.54;
      const c=t+21;
      line(`M-3 ${t} Q44 ${c} 107 ${t-18}`,ink,2);
      line(`M104 0V${t-29}`,ink,4);
      dot(104,t-30,4,gold);
      for(let i=0;i<3;i++){
        at(12+i*29,t+6-i*i*3.8,.83,.12*sin(sec*2+i)-.19);
        if(i!==1)shape("M-10 0H2L3 18Q16 21 9 28H-8Z",i?"#f47863":paper,ink,1.4);
        else shape("M-15 4L-7 0Q0 6 7 0L17 5L12 15L9 12V32H-10V12L-13 14L-19 6Z",blue,ink,1.4);
        box(-6,-4,3,9,"#e5a55b");pop();
      }
    }else if(k===1||k===3){
      line("M36 0V-236M2-218h72m-48-10h28M12-192H61M11-208v-16M58-204v-24",ink,4);
      halo(36,-240,14,"#ffa88f73");dot(36,-240,4,"#ff8562");
    }else if(k===2){
      at(11,0,1.39);tank(0);pop();
    }else{
      line("M0-57Q83-112 12-209L2-290","#48476d",3);
      for(let i=0;i<6;i++)star(7+i*17,-230+rand()*68,rand()*4+2,paper);
    }
    pop();
    if(r.n!==404&&r.n!==200)ladder(b,y+29,h+320);
    // Small distant pedestal. Never put the resident back on a bare roof.
    const ft=X+(w-X)*.49;
    if(r.nextKey){
      at(ft,Y-10,.78*(1-go(flight,.71,1)*.15));
      const puff=r.nextKey==="bellows";
      if(puff){
        const weight=go(flight,.85,.97);
        at(0,0,-1,0,1);thing("bellows",max(echo,weight),true,0,r.farSeed);pop();
        for(const age of f.smoke)breath(-54,-19,age,-1,false);
      }else thing(r.nextKey,echo,false,["dish","serving-dish"].includes(r.nextKey)?go(flight,.78,1):0,r.farSeed);
      pop();
      if(flight<.35){
        const hl=["water-tower","piano"].includes(r.nextKey)?139:83;
        halo(ft+26,Y-hl,22,"#ffeea974");star(ft+26,Y-hl,6+3*sin(sec*4),paper);
      }
    }
    // Catch the handles with the second boot. A pigeon hiding in the
    // gutter gets a free ride through a ring of chimney soot.
    if(r.nextKey==="bellows"&&f.blast>0&&f.blast<1){
      const v=f.blast,scale=.77*go(v,0,.16);
      const puff=go(v,0,.62);
      at(ft-33-199*puff,Y-28-104*puff*.84,1,.32);
      g.globalAlpha*=1-go(v,.52,.78);
      for(let i=0;i<48;i++){
        const a=tau*i/48;
        dot((4+22*puff)*cos(a),(9+47*puff)*sin(a),3+5*puff,"#44405880");
      }
      pop();
      at(ft-14-306*v,Y-29-jump(v)*81+110*v**5,scale,(.5-v)*1.4);
      pigeon(1,.38*sin(12*v));
      at(11,-41,1,sin(27*v)*.97);
      shape("M-19-4Q-2-28 47-20Q42 6 14 9Q-8 12-19-4","#535e82",ink,3);
      line("M18-8L38-12M17-3L34-5","#becbe0",3);
      pop();pop();
    }
    pennant(w-15,Y-10,4*sin(sec*3));
    if(r.bare){
      oval(m,y-2,60,10,"#22203377","#eab98477",2);
      for(let j=0;j<2;j++){
        at(m-22+27*j,y-2-5*j,1,-.08);
        oval(0,0,7,4,"#9b8374");oval(16,0,6,3,"#9b8374");pop();
      }
    }else if(r.n!==404&&r.n!==200)chimney(m,y-1);
    const flat=r.bare||r.n===404||r.n===200;
    if(item){
      const held=(r.arrival==="put"||r.arrival==="swapped")&&item.id!=="bare"&&!item.its_own;
      const p=held?go(sec,0,.74):1;
      const silver=["dish","serving-dish"].includes(item.key);
      const raised=silver?(paused?(hit?1:.02):max(
        go(life,0,.23)*(1-go(life,1.22,1.62)),
        go(sec,.73,.95)*(1-go(sec,1.95,2.28)))):0;
      const z=item.key==="spout_418"?1.38:r.bare? .95:1;
      const floor=flat?y-6:y-81;
      at(lerp(b,m,p),lerp(y-60,floor,p)-jump(p)*96,z, .65*jump(p));
      thing(item.key,hit,true,raised,item.id);
      if(item.key==="bellows")breath(70,-16,life*.89,1,r.hand?.tags?.includes("cold"));
      if(item.dented)dent(19,silver?-31-108*raised:-29);
      // A carried object strikes with its own material.
      if(hit>.12 && r.hand){
        const kind=r.hand.tags?.[0];
        const hue={metal:paper,loud:gold,cold:blue,heavy:"#ff8758",soft:"#fff7ce",bright:"#c5ff8b",weird:"#ff8ade",sticky:"#ffac4b"}[kind]||gold;
        for(let i=0;i<6;i++){
          const d=hit*(56+i*7),a=i*1.3;
          star(d*sin(a),-56+d*cos(a),hit*(i+2),hue);
        }
      }
      pop();
      if(!flat){
        at(m,y-39);
        box(-49,-15,98,29,ink);box(-47,-13,94,25,"#ffdda0");
        dot(-42,-1,1.7,dark);dot(42,-1,1.7,dark);
        g.fillStyle="#49263a";g.textAlign="center";g.font="bold 14px monospace";
        g.fillText(["hotel-bell","bell"].includes(item.key)?"SERVICE":item.verb.toUpperCase(),0,4,77);pop();
      }
      if(r.arrival==="dented"||r.arrival==="swapped"){
        const q=jump(sec/.9);
        if(q)shine(m,floor-62,1.7*q);
      }
    }
    wire(L,dip,wave,pulses,r.birds,sec,min(1,rise*2+echo*.6));
    if(r.ice>0){
      mist(left,y,1,r.ice,sec);mist(right,Y,-1,r.ice*.7,sec+.5);
    }
    // A held stride loads the middle of the wire. The boots leave
    // separately, keep their own angular momentum and don't land in unison.
    const impact=r.arrival==="landed"||r.arrival==="cross"||r.arrival==="fell";
    for(let i=0;i<2;i++){
      const side=i*2-1;
      let px=b+side*24,py=y+2+i,angle=0,squash=1;
      if(r.arrival==="climb"&&sec<1.67&&step===0){
        const t=go(sec-i*.14,.17,1.46);
        px+=side*6*sin(t*tau*2);
        py+=340*(1-t)-25*abs(sin(3*Math.PI*t));angle=side*.21*sin(t*15);
      }else if(impact&&sec<1.75){
        const travel=r.arrival==="fell"?1.02:.63;
        const a=sat((sec-.19*i)/travel);
        px-=w*(1-a)*(r.arrival==="fell"?-.24:.43);
        py-=(h*.81)*(1-a*a);
        angle=side*(a-1)*(r.arrival==="fell"?8:1.1);
        if(a===1){
          const bump=jump((sec-.19*i-travel)/.36);
          py-=bump*31;squash-=.3*sin(Math.PI*bump);
        }
      }else if(hit>0)py-=hit*(i?10:5);
      if(step>0||flight>0){
        const p=step;
        const centre=lerp(x,X,.5), base=lerp(y,Y,.5)+22+dip;
        const f=sat((flight-i*.075)/(.93-i*.025));
        const size=lerp(1,.7,f);
        px=lerp(b+side*24,centre+side*18,p);
        py=lerp(y+1,base,p)-jump(p)*(34+27*i);
        py-=abs(sin(p*Math.PI*2))*16*i;
        const force=jump(f);
        const silver=["dish","serving-dish"].includes(r.nextKey);
        const landing=i?ft+13:X+22;
        px=lerp(px,landing,f);
        py=lerp(py,Y-9-(i&&silver?115*f:i&&r.nextKey==="bellows"?15*f:0),f)-force*(h*.32+charge*31);
        angle=side*(force*.65+sin(p*tau)*.18)-force*.42+f*tau*(i&&charge>.7?1:0);
        squash=size*(1-(1-flight)*charge*.18);
      }
      const scale=(i?1:.91)*(1-.29*flight);
      if(px<x||px>X)oval(px,(px<x?y:Y-10)+1,34*scale,5,"#110f23aa");
      if(i===0&&r.hand){
        const u=r.arrival==="took"||r.arrival==="swapped"?go(sec,.07,.84):1;
        at(lerp(m,px-9,u),lerp(y-72,py-65*squash,u)-jump(u)*136,.35*scale,angle);
        thing(r.hand.key,hit,false,0,r.hand.id);
        if(r.hand.dented)dent(1,-26);pop();
      }
      boot(px,py,scale,angle,squash/(1-.29*flight));
    }
    if(reveal>0)shine(b,y-74,2.6*reveal);
    pop();
  }
  return paint;
}

const skin=`
#roof.r-window{position:relative;isolation:isolate;margin:0 0 .9rem;border-radius:5px;
 box-shadow:0 1px 0 #081128,0 4px 13px #10122524;background:#101830;color:#feebc5;
 overflow:hidden;overflow-anchor:none}
#roof>div{position:relative}
#roof canvas{display:block;width:100%;height:auto;pointer-events:none}
#roof button.r-press{border:0;box-shadow:none;background:none;min-height:0;cursor:pointer;appearance:none}
#roof .r-press{position:absolute;inset:5% auto 0 0;width:29%;display:flex;
 align-items:end;justify-content:center;padding:0 0 2.6%;color:#ffefa9;
 text-decoration:none;touch-action:manipulation;-webkit-touch-callout:none}
#roof .r-away{inset:28% 0 0 40%;width:auto;justify-content:end;padding-right:3%;touch-action:pan-y pinch-zoom}
#roof .r-press::after{display:none}
#roof .r-press span{background:#33202a;color:#ffe391;font:bold clamp(.74rem,2.1vw,.85rem)/1.15 var(--mono);
 border:1px solid #fbd684;border-radius:3px;padding:.49em .8em;box-shadow:0 2px 0 1px #180f24;
 text-shadow:none;text-align:center;overflow-wrap:anywhere}
#roof .r-away span{background:#fbd98a;color:#301925;border-color:#291226;box-shadow:inset 0 0 0 2px #ffeabc,0 2px #2a1a2c}
#roof .r-press:is(:hover,:active,.aim) span{color:#271834;background:#fff6cc;outline:2px solid white;outline-offset:2px}
#roof .r-press:active span{transform:translateY(1px)}
#roof .r-go .r-press,#roof [hidden]{display:none}
#roof .r-said{display:block;font: .92rem/1.44 var(--serif);background:#141d30;color:#fff2d0;padding:.65rem .85rem;border-top:1px solid #8a6b5d}
#roof .r-said:empty{display:none}
.r-street.prose :is(ul.links,form.act){margin:0 .6em .85em 0;display:inline-flex;align-items:baseline;gap:.4rem .85rem;
 padding:0;border:none;box-shadow:none;background:none;flex-wrap:wrap;vertical-align:middle;max-width:100%}
.r-street.prose .links li{margin:0}
.r-street.prose p{margin-bottom:.58em}
.r-street.prose .acts{display:inline;overflow-wrap:anywhere}
.r-street.prose .links a,.r-street.prose button{display:inline-flex;align-items:center;min-height:40px;
 font:600 .83rem/1.3 var(--mono);padding:.4rem .55rem;overflow-wrap:anywhere}
.r-street.prose .links a{padding-inline:.14rem}
.r-street.prose form[action$="/run"] button{background:var(--accent);color:var(--bg)}
.y2k #roof canvas{filter:grayscale(1) sepia(1) saturate(2.4) hue-rotate(84deg)}
.y2k #roof :is(.r-press span,.r-said){color:#d9ff96;border-color:#baff8f;background:#021e0f;box-shadow:none}
@media(max-width:28rem){#roof .r-press span{padding:.4em .53em}#roof .r-press{padding-bottom:3.4%}}
@media(forced-colors:active){#roof .r-press span{border:2px solid LinkText}}
@media print{#roof :is(canvas,.r-press){display:none}}
`;

function street(el){
  const data=JSON.parse(el.dataset.roof);
  const host=el.closest(".prose")||el.parentElement;
  const links=[...host.querySelectorAll("a[href]")].filter(a=>a.origin===location.origin);
  const verbs=links.filter(a=>new URL(a.href).searchParams.has("do"));
  // Keep a lamp we climbed past on the home page in the skylights.
  const history=new URL(location.href).searchParams.get("h");
  if(history&&/^[SsRrB]{1,64}$/.test(history)){
    for(const a of links){
      if(!/^\/roof\/\d+\/?$/.test(a.pathname))continue;
      const dest=new URL(a.href);
      dest.searchParams.set("h",history);a.href=dest;
    }
  }
  const carrier=[...host.querySelectorAll("form")].find(f=>{
    const url=new URL(f.action);
    return f.method==="post"&&url.origin===location.origin&&url.pathname==="/roof/"+data.number+"/cross";
  });
  const exit=carrier?carrier.querySelector('button[type="submit"]'):links.find(a=>a.pathname.replace(/\/$/,"")==="/roof/"+data.next?.number);
  if((data.next&&!exit)||!Array.isArray(data.here)||!Number.isInteger(data.seed))return;
  const all=data.stripped?[...data.here,{...data.stripped,id:"bare"}]:data.here;
  const people=all.map(thing=>{
    const a=verbs.find(l=>{
      const value=new URL(l.href).searchParams.get("do");
      return value===String(thing.id)||value===thing.verb;
    });
    return {...thing,a,does:thing.does||a?.dataset.does,verb:thing.verb||"Look"};
  });
  const n=Number(data.number);
  const r={
    n,seed:data.seed,zone:[16,50,121,300,1000].filter(v=>n>=v).length,
    hand:data.hand,bare:data.bare,things:people,index:0,
    nextKey:data.next?.key,farSeed:data.next?.seed??0,
    lamp:data.lamp,ice:0,birds:[],arrival:data.just||(n===1?"climb":"cross"),
    lost:data.lost?.on===n?null:data.lost?.key
  };
  const style=document.createElement("style");
  style.textContent=skin;
  const reduce=matchMedia("(prefers-reduced-motion: reduce)");
  const canvas=document.createElement("canvas");
  const g=canvas.getContext("2d");
  if(!g)return;
  const back=document.createElement("canvas");
  const paint=brush(tools(g));
  const scene=document.createElement("div");
  scene.setAttribute("aria-hidden","true");
  const said=document.createElement("span");
  said.className="r-said";said.setAttribute("role","status");
  // The two targets over the picture are mouse and touch aliases.
  // The links in the text are the keyboard and screen reader controls.
  function target(where,submit=false){
    const a=document.createElement(submit?"button":"a");
    if(submit)a.type="button";
    a.tabIndex=-1;a.className="r-press "+where;
    a.append(document.createElement("span"));
    return a;
  }
  const button=target("r-here"),far=target("r-away",!!carrier);
  if(exit&&!carrier)far.href=exit.href;
  far.hidden=!exit;far.firstChild.textContent="Cross →";
  function choose(i){
    r.index=i;
    const a=r.things[i];
    button.hidden=!a?.a;
    if(!button.hidden){
      button.href=a.a.href;
      const v=a.verb;
      button.firstChild.textContent=v[0].toUpperCase()+v.slice(1);
    }
  }
  const laid=/^(?:put|swapped)-(\d+)$/.exec(new URL(location.href).searchParams.get("just"));
  choose(max(0,people.findIndex(o=>laid?String(o.id)===laid[1]:data.just==="dented"&&o.dented)));
  scene.append(canvas,button,far);
  const now=()=>performance.now()*.001;
  let L,frame=0,zero=now(),until=zero+4.75,pulse=[],staticPose=false;
  let walk=null,active=true,wetUntil=0,wetTimer,last=0,played=-99;
  const sound=effects();
  // Keep only the shape of the knocks for two crossings. No addresses,
  // tickets, item IDs or raw keystrokes. The next page consumes the handoff.
  const relayKey="roof.echo";
  let behind=[],beats=[],replyAt=Infinity;
  r.lights=[];
  try{
    const text=sessionStorage.getItem(relayKey);
    if(text)sessionStorage.removeItem(relayKey);
    if(text&&text.length<512&&!reduce.matches){
      const pack=JSON.parse(text);
      const left=pack.until-Date.now();
      if(pack.seed===data.seed&&left>0&&left<=20000&&Array.isArray(pack.rows)){
        behind=pack.rows.slice(0,2).filter(a=>Array.isArray(a)&&a.length<=9&&
          a.every(v=>Number.isInteger(v)&&v>=0&&v<=60)&&a[0]<4);
      }
    }
  }catch{}
  function passOn(){
    const beat=beats.map(b=>round((b-beats[0])*40));
    const rows=[[timbre(r.things[r.index]?.key),...beat],...behind.slice(0,1)];
    if(reduce.matches||!rows.some(a=>a.length>1))return;
    try{
      sessionStorage.setItem(relayKey,JSON.stringify({seed:r.farSeed,until:Date.now()+20000,rows}));
    }catch{}
  }
  function draw(){
    const t=now(),quiet=reduce.matches;
    const sec=quiet?6:min(5,t-zero);
    const life=quiet?(staticPose ? .46 : 20):t-played;
    const w=walk;
    const step=w?go(t-w.start,0,.43):0;
    const charge=w?ramp(min(t,w.depart)-w.start,.45,1.23):0;
    const since=w?t-w.depart:-1;
    const flight=go(since,.16,1.16);
    const dip=(r.hand?.tags?.includes("heavy")?62:35)+61*charge;
    const load=step*(1-go(since,0,.22));
    const wave=since<0?0:sin(since*29)*Math.exp(-since*4)*40;
    const pulses=[],smoke=[];
    let hit=0,echo=0;
    if(quiet){
      if(staticPose){hit=echo=.86;pulses.push(.49);smoke.push(.48);}
    }else{
      pulse=pulse.filter(p=>p>t-1.34);
      for(const at of pulse){
        const age=t-at;
        if(age<0)continue;
        if(age<.65)pulses.push(age/.65);
        if(age>.69)smoke.push((age-.69)*1.55);
        if(t-.65>=at&&last-.65<at)sound.hit(r.nextKey,true);
        echo=max(echo,jump((age-.65)/.46));
        hit=max(hit,jump(age/.35));
      }
      if(r.arrival==="dented")hit=max(hit,jump(sec/.59));
      if(r.nextKey && !pulse.length && !w){
        for(const tick of (["dish","serving-dish"].includes(r.nextKey)?[1.68,2.02,2.81]:[2.02])){
          echo=max(echo,jump((sec-tick)/.31)*.7);
          smoke.push((sec-tick-.04)*1.35);
        }
      }
    }
    if(quiet)r.lights=[];
    else if(t>=replyAt){
      r.lights=behind.map(([voice,...notes],i)=>{
        let glow=0;
        for(const note of notes){
          const due=replyAt+.23*i+note/40;
          if(last<due&&t>=due&&t-due<.1)sound.reply(voice);
          glow=max(glow,jump((t-due)/.29));
        }
        return glow;
      });
    }
    last=t;
    if(w&&!w.plucked&&since>=.12){w.plucked=true;sound.pluck(charge);}
    if(w&&since>.12)scene.classList.add("r-go");
    const blast=r.nextKey==="bellows"?ramp(since,1,1.86):0;
    if(w&&since>=(r.nextKey==="bellows"?1.91:1.26)){goOn(w);return;}
    g.setTransform(canvas.width/L.w,0,0,canvas.height/L.h,0,0);
    g.lineJoin=g.lineCap="round";
    g.fillStyle="#131832";g.fillRect(0,0,L.w,L.h);
    paint(L,r,{sec,life,blast,dip:load*dip,wave,back,echo,hit,flight,charge,step,pulses,smoke,paused:quiet});
    // Idle after a few seconds. No perpetual animation or sound loop.
    if(!quiet&&active&&!document.hidden&&(t<until||w))schedule();
  }
  function schedule(){
    if(!frame)frame=requestAnimationFrame(()=>{frame=0;draw();});
  }
  function resize(){
    const width=el.clientWidth||host.clientWidth||646;
    const w=round(lerp(690,900,sat((width-300)/320)));
    const h=round(lerp(570,488,sat((width-300)/320)));
    const y=round(h*.637),Y=round(h*.55)+(r.farSeed%37)-18;
    const d=min(2.5,max(1,devicePixelRatio||1)*width/w);
    const x=w*.421,X=w*.775;
    L={w,h,x,y,X,Y,b:w*.309,m:w*.127};
    canvas.width=round(w*d);canvas.height=round(h*d);
    backdrop(back,L,r,d);
    draw();
  }
  function wake(){
    until=max(until,now()+2.17);
    schedule();
  }
  function ice(ages){
    if(!Array.isArray(ages))return;
    const fresh=ages.filter(a=>Number.isFinite(a)&&a>=0&&a<1200000);
    clearTimeout(wetTimer);
    r.ice=fresh.length?min(1,.7+fresh.length*.1):0;
    if(fresh.length){
      wetUntil=Date.now()+1200000-min(...fresh);
      wetTimer=setTimeout(()=>{r.ice=0;wake();},wetUntil-Date.now());
    }
    wake();
  }
  function plain(e){
    return !e.defaultPrevented&&!e.shiftKey&&!e.metaKey&&!e.ctrlKey&&!e.altKey&&!e.button;
  }
  function knock(i){
    choose(i);
    if(reduce.matches)staticPose=!staticPose;
    else{
      const stamp=now();
      pulse=pulse.slice(-11).concat(stamp);
      beats=beats.filter(b=>stamp-b<=1.5).slice(-7).concat(stamp);
      if(behind.length&&(replyAt===Infinity||stamp>replyAt+2)){
        replyAt=stamp+.38;until=max(until,stamp+2.5);
      }
    }
    played=now();sound.hit(r.things[i].key,false);
    wake();
  }
  function play(e,i){
    const a=r.things[i];
    if(!plain(e)||!a||!a.does)return;
    e.preventDefault();
    if(walk)return;
    sound.arm();
    knock(i);
    said.textContent=a.does;
    const bounds=el.getBoundingClientRect();
    if(bounds.bottom<32||bounds.top>innerHeight)el.scrollIntoView({block:"center"});
  }
  function show(i){
    if(!walk&&r.index!==i){choose(i);beats=[];pulse=[];staticPose=false;wake();}
  }
  for(const [i,item] of r.things.entries()){
    if(!item.a)continue;
    item.a.addEventListener("click",e=>play(e,i));
    item.a.addEventListener("focus",()=>{show(i);button.classList.add("aim");});
    item.a.addEventListener("blur",()=>button.classList.remove("aim"));
    item.a.addEventListener("pointerenter",()=>show(i));
  }
  button.onclick=e=>play(e,r.index);
  // Carriers cross by the form already printed on this page. A GET
  // here would strand the object on the roof just left behind.
  let sending=false;
  function send(){
    if(sending)return;
    sending=true;
    if(carrier.requestSubmit)carrier.requestSubmit(exit);
    else carrier.submit();
    setTimeout(()=>{sending=false;},2600);
  }
  function reset(){
    walk=null;scene.classList.remove("r-go");
    wake();
  }
  function goOn(w){
    if(w!==walk)return;
    walk=null;passOn();
    if(carrier)send();else location.assign(exit.href);
    // A stopped navigation leaves the old page alive.
    setTimeout(()=>{if(!walk&&scene.classList.contains("r-go"))reset();},1500);
  }
  function wind(){
    if(reduce.matches||walk)return;
    walk={start:now(),depart:Infinity,plucked:false};
    sound.arm();wake();
  }
  function release(e){
    if(carrier&&(sending||reduce.matches||!plain(e))){
      if(walk)reset();
      if(sending)e.preventDefault();
      else if(e.currentTarget===far&&!e.defaultPrevented){e.preventDefault();send();}
      return;
    }
    if(!plain(e)||reduce.matches){if(walk)reset();return;}
    e.preventDefault();
    wind();
    if(walk&&walk.depart===Infinity){
      walk.depart=max(now(),walk.start+.48);
      // Let a throttled tab follow the link even if no frame arrives.
      const w=walk;
      setTimeout(()=>goOn(w),2600);
    }
  }
  function drop(){if(walk?.depart===Infinity)reset();}
  for(const a of [exit,far].filter(Boolean)){
    a.addEventListener("pointerdown",e=>{if(plain(e)&&e.isPrimary)wind();});
    a.addEventListener("pointercancel",drop);
    a.addEventListener("dragstart",drop);
    a.addEventListener("click",release);
    a.addEventListener("focus",()=>far.classList.add("aim"));
    a.addEventListener("blur",()=>{far.classList.remove("aim");drop();});
    a.addEventListener("keydown",e=>{
      if(e.key!==" "||reduce.matches||!plain(e))return;
      e.preventDefault();if(!e.repeat)wind();
    });
    a.addEventListener("keyup",e=>{if(e.key===" "&&walk?.depart===Infinity)release(e);});
  }
  window.addEventListener("pointerup",()=>{
    if(!walk)return;
    const w=walk;setTimeout(()=>{if(walk===w)drop();},350);
  });
  window.addEventListener("blur",drop);
  window.addEventListener("keydown",e=>{if(walk&&e.key==="Escape")reset();});
  host.addEventListener("submit",()=>{if(walk)reset();});
  window.addEventListener("pagehide",()=>{walk=null;cancelAnimationFrame(frame);frame=0;});
  window.addEventListener("pageshow",e=>{if(e.persisted){sending=false;reset();if(Date.now()>wetUntil)r.ice=0;}});
  document.addEventListener("visibilitychange",()=>{if(!document.hidden)wake();});
  document.addEventListener("live:here",e=>{
    const ys=e.detail?.ys;
    if(!Array.isArray(ys))return;
    const flock=ys.filter(y=>Number.isFinite(y)&&y>=0&&y<=1).slice(0,10).sort((a,b)=>a-b);
    r.birds=flock.map((y,i)=>lerp(y,(i+.5)/flock.length,min(1,.16*flock.length)));
    wake();
  });
  document.addEventListener("live:disconnect",()=>{r.birds=[];wake();});
  document.addEventListener("live:ice",e=>ice(e.detail?.ages));
  reduce.addEventListener("change",()=>{
    if(reduce.matches&&walk){
      if(walk.depart!==Infinity)goOn(walk);else reset();
    }
    behind=[];beats=[];pulse=[];staticPose=false;zero=now()-6;wake();
  });
  // Only decorate the page after a complete first paint.
  resize();
  document.head.append(style);el.append(scene,said);
  host.classList.add("r-street");el.classList.add("r-window");
  const ages=document.querySelector(".fog[data-ages]")?.dataset.ages;
  if(ages)ice(ages.split(",").map(Number));
  const did=new URL(location.href).searchParams.get("do");
  const which=people.findIndex(a=>String(a.id)===did||a.verb===did);
  if(which>=0){knock(which);beats=[];}
  if(window.ResizeObserver){
    let width=el.clientWidth;
    new ResizeObserver(()=>{if(width!==el.clientWidth){width=el.clientWidth;resize();}}).observe(el);
  }else window.addEventListener("resize",resize);
  if(window.IntersectionObserver){
    let seen=false;
    new IntersectionObserver(([entry])=>{
      active=entry.isIntersecting;
      if(active){
        if(!seen && !reduce.matches && !walk && played<0){
          zero=now();until=zero+4.75;
        }
        seen=true;wake();
      }
    }).observe(el);
  }
}

// Short mechanical effects. No resources, and no context until a gesture
// with the site's Effects switch on. Nothing waits to play on unmute.
const timbre=key=>/^(hotel-)?bell$/.test(key)?1:/dish/.test(key)?2:/cup/.test(key)?3:0;
const pitches=[285,1400,475,1020];
function effects(){
  const enabled=()=>!document.hidden&&document.querySelector("[data-sound]")?.getAttribute("aria-pressed")==="true";
  let ac,level,throttle=0;
  function mute(){
    if(ac){ac.close().catch(()=>{});ac=null;}
  }
  function arm(){
    if(!enabled())return;
    try{
      if(!ac){
        ac=new (window.AudioContext||window.webkitAudioContext)();
        level=ac.createGain();level.gain.value=.13;level.connect(ac.destination);
      }
      if(ac.state==="suspended")ac.resume().catch(mute);
    }catch{mute();}
  }
  function tone(hz,end,volume,span,wave="sine"){
    if(!enabled()||ac?.state!=="running")return;
    const o=ac.createOscillator(),gain=ac.createGain(),t=ac.currentTime;
    o.type=wave;o.frequency.value=hz;
    o.frequency.setValueAtTime(hz,t);o.frequency.exponentialRampToValueAtTime(end,t+span);
    gain.gain.setValueAtTime(.001,t);gain.gain.linearRampToValueAtTime(volume,t+.004);
    gain.gain.exponentialRampToValueAtTime(.0001,t+span);
    o.connect(gain);gain.connect(level);o.start(t);o.stop(t+span+.01);
  }
  function hit(key,far){
    if(!key||performance.now()<throttle)return;
    throttle=performance.now()+35;
    const f=pitches[timbre(key)];
    const a=far? .26:.74;
    tone(f,f*.99,a,.62);tone(f*2.69,f*2.64,a*.33,.23);tone(212,64,a*.28,.08,"triangle");
  }
  function pluck(amount){
    tone(190+90*amount,73,.67,.51,"triangle");
    tone(453,147,.22,.36);tone(1250,255,.17,.065);
  }
  document.addEventListener("click",()=>{if(!enabled())mute();});
  document.addEventListener("visibilitychange",()=>{if(document.hidden)mute();});
  window.addEventListener("pagehide",mute);
  function reply(voice){
    const f=pitches[voice];
    tone(f,f*.91,.1,.37);tone(f*2.69,f*2.63,.032,.16);
  }
  return {arm,hit,pluck,reply};
}
const mount=document.getElementById("roof");
if(mount)street(mount);
