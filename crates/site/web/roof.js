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

// Keep the same silhouette when the far bank becomes the near bank.
// The gap belongs to the departure, never to the thing lying there.
function lot(n,seed,district){
  const zone=Number.isInteger(district)&&district>=1&&district<=6?
    district-1:[16,50,121,300,1000].filter(v=>n>=v).length;
  const randomLot=random(seed^0xc0ffee);
  const local=[
    ["slate","arcade","staves","gable","tiles"],
    ["wheel","mill","saw","trestle"],
    ["staves","trestle","buoy","wheel"],
    ["spire","rose","arcade","chimes"],
    ["buoy","trestle","chimes","saw"],
    ["shard","orrery","spire"]
  ][zone];
  const known={1:"inn",2:"slate",3:"staves",4:"arcade",42:"tea",100:"arch",101:"china",1337:"asphalt",200:"glass",404:"plank",418:"pot"};
  const street=local.filter((_,i)=>i%2===n%2);
  const kind=known[n]||street[Math.floor(randomLot()*street.length)];
  const height=({1:.637,2:.565,3:.714,4:.596,100:.671,101:.604,1337:.65})[n]??(.54+.186*randomLot());
  return {n,kind,zone,seed,height,breadth:.39+.102*randomLot(),tone:randomLot()};
}
function layout(w,h,r){
  const near=lot(r.n,r.seed,r.district),far=lot(r.n+1,r.farSeed);
  const x=round(w*(r.n===101? .372:r.n===100? .42:r.wide? .355:r.n===1? .421:near.breadth));
  const X=round(w*(r.n===101? .786:r.n===100? .69:r.wide? .835:.665+far.tone*.098));
  const y=round(h*near.height),Y=round(h*(far.height-.067));
  const m=max(75,x*.30),b=x-65-max(0,x-270)*.17;
  const sag=round(12+((X-x)/w-.17)*55);
  return {w,h,x,X,y,Y,b,m,near,far,sag};
}

function water(h,wide){return h*(wide? .696:.79);}

// The far bank is cut once per resize. The nearest bricks, wires and birds
// are separate so the camera can climb past the windows and follow the boots.
function backdrop(layer,L,r,scale){
  const {w,h}=L;
  layer.width=round(w*scale);layer.height=round(h*scale);
  const {g,grad,halo,box,at,pop,star,oval,dot,shape,line}=tools(layer.getContext("2d"));
  g.scale(scale,scale);
  const ri=random(r.seed^353),band=L.near.zone;
  if(r.n===1337){
    // The back of a building goes right on past the top of the frame.
    box(0,0,w,h,"#484351");
    for(let j=0;j<h/22;j++)for(let k=-1;k<w/66;k++){
      const x=k*66+(j%2)*33;
      box(x,j*22,63,19,["#745556","#6e5457","#775858","#6d5155"][Math.floor(ri()*4)]);
    }
    box(0,0,w,h,grad(0,0,0,h,"#b0b9cb30","#171c34b0"));
    return;
  }
  const R=r.n===1?min(85,w*.105):42+ri()*41;
  const mx=w*(r.n===1? .595:.228+ri()*.538),my=r.n===1?h*.257:R+16+ri()*.144*h;
  const skies=[
    ["#0d1634","#253d69","#875583","#f8987c"],
    ["#12152f","#483560","#975675","#ffa16c"],
    ["#08152e","#104b60","#437b92","#eca482"],
    ["#180e35","#40316f","#b65489","#ffa783"],
    ["#101d49","#3e538b","#aa7baf","#ffb193"],
    ["#04081a","#151942","#453d7a","#6c80c9"]
  ];
  box(0,0,w,h,grad(0,0,0,h*.78,...skies[band]));
  halo(w*.68,h*.61,w*.51,"#ff986c60");
  for(let i=0;i<245;i++){
    const x=w*ri(), y=h*.56*ri();
    dot(x,y,.3+ri()*.95,i%4?"#ffefcc99":"#fff8bba1");
    if(i%16===2){halo(x,y,11,"#fccea94f");star(x,y,1+ri()*3.7,paper);}
  }
  if(r.n!==100&&r.n!==101){
    halo(mx,my,R*2.86,"#ffab5470");halo(mx,my,R*1.55,"#ffc4518c");
    for(const q of [1.054,1.12,1.27]){
      g.beginPath();g.arc(mx,my,R*q,0,tau);g.strokeStyle="#fff8db35";g.lineWidth=1;g.stroke();
    }
    dot(mx,my,R,grad(mx,my-R,mx,my+R,"#fffee1","#ffea96","#ffad61"),paper,2);
    for(const [x,y,d] of [[-41,-21,14],[-36,-44,5],[39,32,18],[12,49,9],[49,-14,5],[-8,-52,7],[-52,7,6],[-21,-12,3]]){
      dot(mx+x*R/77,my+y*R/77,d*R/77,"#df762629");
    }
  }
  for(let i=0;i<19;i++){
    const x=ri()*w,y=ri()*h*.36+h*.12;
    if(abs(x-mx)<R*1.25 && y<my+R*.56)continue;
    at(x,y,.36+ri()*.86,0,.26+ri()*.48);
    shape("M-111 2Q-79-3-59-2Q-31-38-3-7Q22-15 35-3L99 0Z",i%3?"#c99cbb38":"#ffe3be50");
    line("M-129 7h49m12-1h95m-74 8h39","#ffc69b75",1.5);pop();
  }
  // Behind the last spires even the ground goes away.
  const ocean=band>=4;
  const river=water(h,r.wide);
  const tower=(x,y,s,c,kind)=>{
    at(x,y,s);
    if(kind===0){
      shape("M-24 0L-8-33L10-41L24 0Z",c);
      box(-6,-39,4,40,c);box(6,-53,6,43,c);box(4,-53,10,4,c);
      box(-9,-17,8,9,"#ffcd9188");
    }else if(kind===1){
      shape("M-10 0L-6-87H6L10 0Z",c);
      box(-9,-87,18,6,c);box(-7,-78,14,8,"#e8998766");
      for(let j=0;j<9;j++)dot(3+j*j*1.3,-98-j*5,9+j*1.8,"#f5ad8e20");
    }else if(kind===2){
      line("M-14 0l4-30L14 0l-4-30L-14 0",c,3);
      box(-17,-48,34,31,c);shape("M-22-47L0-60 22-47Z",c);
      line("M10-43v21m-20-15h20","#ffca8033",2);
    }else{
      box(-14,-52,28,58,c);
      shape("M-22-51Q-7-68 0-116Q7-68 22-51Z",c);
      if(kind===3)shape("M-19-49Q-32-73 0-86Q32-73 19-49Z",c);
      dot(0,-115,2.4,gold);
      for(let j=-1;j<=1;j++)box(j*8-2,-42,4,19,"#ffcb82a0");
    }
    pop();
  };
  if(!ocean)for(let j=0;j<3;j++){
    let x=-42;
    while(x<w+18){
      const width=16+ri()*(18+j*21);
      const y=river-(.3-j*.12)*h-ri()*(.162-j*.019)*h;
      const c=["#725476","#3d395e","#202748"][j],lit=j>0?"#ffbd73d0":"#ffc49590";
      const left=x+width*.5;
      box(x,y,width+.5,river-y,c);
      if(ri()>.37)box(x+3,y-6,width*.47,9,c);
      if(ri()>(band===3? .38:band===1? .79:.64))tower(left,y,.39+j*.23+ri()*.33,c,ri()>.84?(r.seed+j)%5:band);
      else if(ri()>.58){
        const t=y-15-ri()*41;
        box(left-1,t,1.8,y-t,c);
        box(left-10,t+5,20,2,c);box(left-9,t+9,18,1,c);dot(left,t,1.7,"#ff876b");
      }
      for(let a=x+4;a<x+width-5;a+=7+j*2)for(let k=y+7;k<river-4;k+=9+j*2)
        if(ri()>.65)box(a,k,3+j,4+j,ri()>.24?lit:"#acf6ff92");
      x+=width-1;
    }
    if(j!==2)box(0,h*.18,w,h*.62,grad(0,h*.28,0,river,"#ff8c6700","#fd9078aa"));
  }
  if(band===1){
    at(w*(.28+ri()*.45),river,.85);
    line("M-15 0L-7-248H7L16 0M-138-191H117L4-249Z M-138-191V-176H117V-191M-82-178V-119","#322441",5);
    line("M-10-190L11-146L-14-99L12-46 M-82-121q12 11 14 0","#322441",4);
    for(let j=-130;j<112;j+=22)line(`M${j} -178l11-13 11 13`,"#322441",3);
    dot(0,-249,2.7,gold);pop();
  }
  if(band>=2){
    if(ocean){
      for(let i=0;i<(band===4?7:3);i++){
        const x=w*ri(),y=h*(.48+.42*ri());
        tower(x,y,.51+ri(),"#28294d",4);box(x-16,y,32,h-y,"#28294d");
      }
    }
    if(band===4){
      for(let i=0;i<5;i++){
        at(w*ri(),h*.18+ri()*h*.56,ri()*.69+.36);
        shape("M-14-10C-30-47 30-47 14-10L4 3H-4Z","#c86764",dark);
        line("M-5 0l1 14h8l1-14",dark,2);
        line("M0-36Q-13-27-2 1M0-36Q13-27 2 1","#ffcb77",4);
        box(-4,11,8,6,ink);pop();
      }
    }
    if(band===5){
      at(mx,my,1,-.31);
      g.beginPath();g.ellipse(0,0,R*1.82,R*.33,0,-.32,Math.PI+.33);
      g.strokeStyle="#ffebaf";g.lineWidth=5;g.stroke();
      line(`M${-2*R} 0q${2*R} ${1.05*R} ${4*R} 0`,"#f9868977",3);pop();
      for(let i=0;i<4;i++){
        const x=ri()*w;
        halo(x,h*.58,120,"#9fb6ff39");
        star(x,h*ri(),ri()*7+3,"#ddf9ff");
      }
    }
    const top=ocean? .48:.61;
    box(0,h*top,w,h*(1-top),grad(0,h*top,0,h,"#caa6e900",ocean?"#8979b2":"#d0b8db85","#e5c7cb97"));
    for(let i=0;i<(ocean?160:65);i++){
      const x=w*ri(),y=h*(ri()*.35+top+.06);
      oval(x,y,ri()*95+24,ri()*16+4,i%4?"#fffada19":"#f8c3a827");
    }
  }
  if((!ocean||r.wide)&&r.n!==101){
    box(0,river,w,h-river,grad(0,river,0,h,"#626487","#222e51","#101831"));
    for(let i=0;i<350;i++){
      const x=w*ri(),y=river+(h-river)*ri();
      box(x,y,2+ri()*22,.6+ri()*1.4,abs(mx-x)<ri()*106?"#ffcf809a":i%2?"#99a9d157":"#2a1c5060");
    }
    if(r.wide||band===2){
      // A tug a very long way down.
      at(.505*w,river+66,.82);
      shape("M-55-5Q-7 1 61-11L45 10H-46Z","#231e37",ink);
      line("M-55-4Q-7 2 61-10","#ff8263",3);
      box(-13,-24,37,20,ink);box(-20,-25,49,4,gold);
      for(let i=-9;i<24;i+=9)box(i,-18,5,8,paper);
      box(-32,-32,10,27,ink);box(-33,-32,12,6,"#ba4442");
      for(let i=0;i<14;i++)dot(-26-i*i*.8,-41-i*3,6+i*.6,"#c8bce242");
      line("M-86 14h114m-44 6h64m-86 7h20",blue,2);pop();
    }else if(!band||r.seed%2){
      // Arch bridge, and the last tram.
      at(w*.557,river+21);
      shape("M-192 1H194V67H139C139 13 16 13 16 67H0C0 12-123 12-123 67H-192Z","#161c36");
      box(-200,-3,400,6,"#31233b");line("M-191-3H195","#efab86",1.4);
      for(let i=-3;i<5;i++){
        box(i*42,-16,2,14,ink);halo(i*42,-17,8,"#ffb75663");dot(i*42,-17,1.9,"#ffe098");
      }
      box(-35,-12,31,10,"#aa3529");for(let i=0;i<5;i++)box(i*5-32,-10,3,4,paper);
      pop();
    }
  }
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
    shape("M-16 12Q-9 31 8 24Q28 20 20-8Q2-36-16-19Z","#3565a6",ink);
    line("M-12 9Q8 20 16 3","#9bb8ff",4);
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
    for(let x of [-45,45]){
      box(x,-30,10,30,ink);
      dot(x,-2,4,gold,ink,2);
    }
    box(-59,-88,118,68,ink);box(-55,-84,110,30,"#7f3b43");box(-54,-49,108,17,paper);
    for(let i=-51;i<50;i+=9){
      box(i,-49,1.8,17,ink);if(i%4)box(i-2,-49,5,9,ink);
    }
    box(-67,-94-h*15,134,9,"#b76b47");dot(0,-67,7,gold);
    for(let i=-1;i<=1;i++){
      at(i*27,-59,1,0,1);
      const u=h*(1+.25*i);
      line(`M0 0l${7*i*u} ${-20-50*u}`,"#d69861",4);
      box(7*i*u-6,-26-50*u,12,9,"#fce1ae");
      box(-2,11,6,18,h>.1?gold:ink);pop();
    }
  }
  // Small clockwork. All parts use the same local coordinates, whether
  // you're looking across the gap, over the chimney or into a boot.
  function toy(key,h){
    const copper="#d77c42",red="#ff5842",iron="#577287",pink="#ff83a4",glass="#9ebeff",teal="#537ad6";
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
    const ways=["#fff9cc","#98b5ea","#dd6041","#89bb61"];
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
      slab(-37,-84,74,77,tin);slab(-25,-71,50,58,"#4a731d");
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
    case "carousel":{
      base();slab(-56,-21,112,13,copper);slab(-4,-118,8,100,brass);
      for(let j=-4;j<=4;j++)dot(11*j,-15,2,paper);
      const riders=[0,1,2].map(j=>h*tau+.32+j*tau/3).sort((a,b)=>sin(a)-sin(b));
      for(const a of riders){
        const x=46*cos(a),z=sin(a);
        box(x-1,-88,3,64+6*z,gold);
        at(x,-48+8*z+6*sin(2*a)-h**6*18*max(0,z),.95+.14*z);
        line("M-9-4Q-24-13-20 4",copper,5);
        shape("M-15 1L-10-8L2-6L7-17L7-23L16-17L22-11L18-7L12-9L10 0L18 5L14 10L7 5L-4 6L-14 14L-19 11L-11 5Z",z<-.45?glass:paper,ink);
        shape("M-11-9H3L0 0H-8Z",red,ink);dot(13,-14,1.5,ink);pop();
      }
      shape("M-68-89L0-124L68-89Z",red,ink);
      shape("M-48-89L0-124L-21-89ZM21-89L0-124L48-89Z",paper);
      for(let j=-3;j<=3;j++)oval(j*19,-88,10,6,j%2?red:gold,ink);
      dot(0,-125,5,gold,ink);break;
    }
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
      slab(-26,-68,52,45,"#4f6095");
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
      for(let i=0;i<3;i++)dot(19+h*(114-i*42),-89-h*(22+i*29),6+i*5,"#adc8ff41",paper,2);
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
  // Draw in local coordinates, 360 across. Mirror the same cut on
  // the opposite bank so the eave always faces the wire.
  function elevation(lot,x,y,width,height,far,lamp,guest=false){
    const {kind,tone,seed}=lot;
    if(kind==="asphalt"){
      at(x,y,far?-1:1,0,far?.71:1);flat(width,guest);pop();return;
    }
    if(kind==="inn"){face(-30,y+32,width+30,height,1,seed,lamp);return;}
    const rand=random(seed^1530),copper="#c57247",trim="#ffd889",steel="#618397";
    const coat=grad(0,0,0,247,"#83434a","#3a2336",ink);
    const brass=grad(0,0,351,0,"#742f37","#ffb04e","#ffe3a0","#a34836","#6c3943");
    const glass=grad(0,17,0,150,"#fff2b2","#ffaf56","#c84b37");
    const light=lamp==="off"?"#36536c":lamp==="on"?glass:"#f3c786";
    const high=far? .72:1;
    at(x,y,(far?-1:1)*width/360,0,high);
    const rim=(d,w=12,c=steel)=>{line(d,ink,w+6);line(d,c,w);};
    function port(x,y,r,hot){
      dot(x,y,r+8,ink);dot(x,y,r+4,"#bac4bf");
      dot(x,y,r,hot?glass:"#314d68",ink,4);
      line(`M${x} ${y-r}v${r*2}M${x-r} ${y}h${r*2}`,ink,4);
    }
    function spine(y){
      box(-9,y,376,14,ink);box(-7,y+2,371,6,brass);
      for(let i=9;i<362;i+=32)dot(i,y+6,2.3,ink);
    }
    function struts(){
      for(let i of [53,272]){
        rim(`M${i} 12l-19 416M${i+48} 12l20 416`,9);
        for(let j=25;j<320;j+=76)
          line(`M${i-8} ${j}l64 74h-64l64-74`,ink,6);
      }
      rim("M49 13L306 242M313 13L40 242M52 86H321",6);
    }
    function arches(){
      box(-5,0,361,365,coat);
      for(let i=0;i<3;i++){
        at(56+116*i,0);
        shape("M-47 301V83A47 48 0 0 1 47 83V301Z",ink,copper,4);
        shape("M-38 250V86A38 41 0 0 1 38 86V250Z",i===1?light:rand()>.37?glass:"#373550");
        line("M-39 89H39M-39 129H39M0 45V220M-17 66V211M17 66V211M-34 65L0 88L33 65",ink,5);
        pop();
      }
      spine(147);
    }
    if(kind==="plank"){
      box(-5,0,378,18,"#ad6438");box(0,0,368,4,gold);
      for(let i=0;i<15;i++)box(rand()*274,5+rand()*11,60,1.3,"#542a37");
      for(const a of [31,316])dot(a,7,4,ink);
    }else if(kind==="glass"){
      at(180,0);
      shape("M-184 0H182Q174 188 0 220Q-170 204-184 0Z","#69829eb0",gold,5);
      line("M-146 0Q-138 170 0 219Q135 173 143 0M-78 0Q-70 143 0 219Q70 159 71 0M0 0V219M-162 72Q0 102 163 72M-116 156Q0 189 116 156",paper,3);
      for(let i=0;i<13;i++){
        const a=rand()*260-130;
        line(`M${a} 0q-15 52 7 ${37+rand()*74}`,"#95bd76",4);
      }
      pop();spine(0);
    }else if(kind==="slate"||kind==="gable"||kind==="tiles"){
      const clay=kind==="tiles",pitch=kind==="gable"?99:kind==="slate"?42:66;
      box(-7,60,337,338,coat);
      shape(`M-8 2H${360-pitch}L366 144H-8Z`,clay?"#802d37":"#192641",ink,5);
      for(let j=0;j<7;j++){
        at(0,4+j*20);
        for(let a=-22*j%36;a<333-pitch*(1-j/7);a+=36){
          at(a,0);
          shape("M0 0H34V14Q18 28 0 14Z",clay?(rand()>.4?"#b45241":"#90363a"):(rand()>.45?"#416079":"#354764"));
          line("M1 15Q18 29 32 15",clay?"#f48755":"#7299aa",2.5);pop();
        }
        pop();
      }
      rim(`M${360-pitch} 1L364 148H-9`,8,clay?copper:steel);
      box(17,160,93,128,ink);
      at(kind==="slate"?177:121,0);
      const radius=kind==="gable"?74:59;
      shape(`M${-radius-6} 142V67L-1 4L${radius+6} 66V144Z`,clay?"#954048":"#294456",ink,5);
      rim(`M${-radius-13} 68L-1 7L${radius+13} 68`,6,trim);
      port(0,88,40,true);pop();
      for(let i=0;i<6;i++)box(25+i*53,173,33,71,rand()>.39?"#bf7650":ink);
      box(0,-3,362,7,"#3e4762");box(0,-5,362,3,blue);
    }else if(kind==="staves"||kind==="pot"){
      struts();
      if(kind==="pot"){
        rim("M290 94Q373 103 391 37L397 25",32,brass);
        oval(177,102,164,113,grad(29,0,322,0,ink,"#355466",ink),ink,7);
        oval(177,34,136,31,"#25384c",brass,6);
        line("M52 112Q176 161 301 111",brass,12);
      }else{
        box(12,7,329,119,grad(12,0,341,0,"#472237","#d47344","#ffb865","#b3513d","#56263a"));
        oval(176,126,164,25,"#462439",ink,4);
        for(let i=15;i<340;i+=18){
          box(i,10,4,99+jump(i/357)*31,"#39182780");
          box(i+4,10,2,91+jump(i/357)*33,"#ffeb984b");
        }
        for(let i of [13,43,99]){
          const arc=`M11 ${i}q164 44 329 0`;
          rim(arc,8,"#2d3c51");line(arc,blue,1.6);
          for(let a=24;a<338;a+=43)dot(a,i+22*jump((a-11)/329),2.4,trim);
        }
        rim("M335 39h26q12 0 12 14v116q0 19-20 19h-18",11,copper);
        line("M335 36h26q14 0 14 17v106",trim,2);
        port(206,91,19,false);
      }
      spine(0);
    }else if(kind==="wheel"||kind==="mill"||kind==="saw"){
      box(-4,13,337,340,"#462337");
      for(let i=0;i<3;i++){
        at(i*110,0);
        shape("M-4 117L99 19V117Z",i===1?light:glass,ink,7);
        line("M18 97h80M49 65h50M32 87v31M69 48v71",ink,5);
        rim("M-4 117L100 18",6,steel);
        for(let k=0;k<6;k++)box(k*17,125,13,196,k%2?"#67434a":"#402037");
        pop();
      }
      if(kind!=="saw")for(const x of kind==="mill"?[37,279]:[180]){
        at(x,98,kind==="mill"? .87:1,tone);
        dot(0,0,64,"#171731",brass,9);
        for(let j=0;j<12;j++){
          g.rotate(tau/12);box(-4,0,8,64,copper);box(-8,63,16,10,"#da8352");
        }
        dot(0,0,21,copper,ink,4);dot(0,0,8,ink,trim,3);pop();
      }
      spine(0);
    }else if(kind==="trestle"||kind==="buoy"){
      if(kind==="trestle")struts();
      else{
        rim("M33 7L130 104M327 7L229 104",5);
        oval(176,112,122,77,"#bc3b37",ink,4);
        shape("M54 113Q156 162 298 113L285 76Q167 119 67 76Z",paper);
        for(let i=-1;i<=1;i++)port(178+57*i,104-i*i*4,12,true);
        rim("M142 38l-20 137M216 38l25 139",3,ink);
        oval(178,183,54,13,ink,brass,4);halo(179,201,44,"#ffd455af");
      }
      spine(0);
      for(let i=0;i<6;i++)line(`M${60*i} 14l30 28 30-28`,ink,6);
      spine(39);
    }else if(kind==="spire"||kind==="chimes"||kind==="rose"){
      for(let i=-1;i<=1;i++){
        at(176+110*i,0);
        shape("M-46 290V78L0 8L49 78V290H28V85L0 43L-28 85V290Z","#764556",ink,9);
        line("M-52 76L0 8L52 77",trim,3);
        if(kind==="chimes"||(!i&&kind==="spire")){
          line("M0 25V91",ink,5);dot(0,128,8,copper,ink);
          shape("M-36 119Q-23 111-21 90Q0 55 21 90Q23 111 36 119Z",
            grad(-35,0,34,0,copper,trim,copper),ink,4);
        }else{
          shape("M-26 190V86L0 43L27 86V190Z",light);
          line("M0 53V196M-28 107H26M-28 84L28 131M28 84L-28 131",ink,6);
        }
        pop();
      }
      spine(0);spine(160);
    }else if(kind==="shard"||kind==="orrery"){
      shape("M10 5L335 8L267 64L188 178L61 83Z","#131432",ink,6);
      shape("M28 18L163 48L188 176L91 89Z","#343767");
      shape("M208 141L221 37L303 28Z","#426985");
      line("M8 4L165 48L329 5M165 48L188 178",blue,2);
      at(184,98,1,-.22);
      oval(0,0,164,30,"#27304d20",brass,4);dot(98,23,10,trim);
      if(kind==="orrery"){
        g.rotate(.57);oval(0,0,186,32,"#27294133",blue,3);
        dot(177,10,17,"#abbafd",dark,3);dot(0,0,40,ink,brass,5);
      }
      halo(0,0,63,"#a9bdff94");star(0,0,29,paper);pop();spine(0);
    }else{
      arches();
      if(kind==="arcade"){
        box(0,-1,360,7,ink);box(0,-2,360,2,trim);
        rim("M-10 37L180 0L355 37",9,trim);
        line("M-1 37H349",ink,5);
        dot(172,26,17,ink,copper,3);star(172,26,10,gold);
      }else spine(0);
    }
    pop();
  }
  function perch(L,r,sec){
    const {m,y,h,near}=L;
    const {kind,zone,seed}=near;
    if(kind==="asphalt"||kind==="china")return y-3;
    if(kind==="arch")return y-2;
    at(0,y);
    if(kind==="inn"){
      const t=-h*.54;
      line(`M-3 ${t} Q44 ${t+21} 107 ${t-18}`,ink,2);
      line(`M104 0V${t-29}`,ink,4);dot(104,t-30,4,gold);
      for(let i=0;i<3;i++){
        at(12+i*29,t+6-i*i*3.8,.83,.12*sin(sec*2+i)-.19);
        if(i!==1)shape("M-10 0H2L3 18Q16 21 9 28H-8Z",i?"#f47863":paper,ink,1.4);
        else shape("M-15 4L-7 0Q0 6 7 0L17 5L12 15L9 12V32H-10V12L-13 14L-19 6Z",blue,ink,1.4);
        box(-6,-4,3,9,"#e5a55b");pop();
      }
    }else if(kind==="slate"||kind==="tiles"){
      line("M14 0v-144M-4-133h46m-45 10h42M23-148v35",ink,4);
      line("M15-112Q28-45 0-18",ink,2);
      bird(19,-132,0,.7);
    }else if(kind==="wheel"||kind==="mill"||kind==="saw"){
      for(let i=0;i<2;i++){
        at(8+22*i,0,1,0,1-i*.4);
        box(-9,-202,18,202,ink);box(-6,-195,9,195,"#b35439");
        for(let j=0;j<4;j++)box(-8,-201+42*j,16,12,"#fdd489");
        pop();
      }
    }else if(zone===3&&kind!=="glass"){
      line("M24 0V-221M4-200H50",ink,3);dot(24,-218,7,gold,ink);
      at(22,-207,.71);bird(0,0,0,.8);pop();
    }else if(zone>3&&!["pot","plank"].includes(kind)){
      line("M1 0Q63-122 0-211","#48476d",3);
      for(let i=0;i<6;i++)star(7+i*17,-230+sin(i*14)*31,3+sin(i),paper);
    }
    pop();
    if(r.bare){
      oval(m,y-2,60,10,"#22203377","#eab98477",2);
      for(let j=0;j<2;j++){
        at(m-22+27*j,y-2-5*j,1,-.08);
        oval(0,0,7,4,"#9b8374");oval(16,0,6,3,"#9b8374");pop();
      }
      return y-6;
    }
    if(kind==="inn"){chimney(m,y-1);return y-81;}
    if(kind==="tea"){
      at(m,y);line("M0-66V-16L-37 0M0-16L37 0",ink,10);
      oval(0,-64,82,10,ink);oval(0,-70,82,8,"#c66242",ink);
      line("M-76-67Q0-55 75-67",gold,2);pop();return y-72;
    }
    if(["plank","glass","pot","arcade","trestle"].includes(kind))return y-6;
    const tall=kind==="slate"?41:33+seed%39;
    at(m,y);
    if(["wheel","staves","mill","saw"].includes(kind)){
      for(let i of [-40,40]){
        box(i-8,-tall,16,tall,ink);box(i-5,-tall,6,tall,"#bf765b");
      }
      line(`M-41 -5L41 ${4-tall}M41 -5L-41 ${4-tall}`,ink,6);
    }else{
      box(-55,-tall,110,tall,ink);box(-49,-tall,98,tall-6,grad(-49,0,49,0,"#415d71","#69868d","#254051"));
      for(let i=-41;i<=41;i+=10)box(i,-tall,3,tall-10,"#18233e");
    }
    box(-69,-tall,138,11,ink);box(-67,1-tall,134,3,gold);pop();
    return y-tall;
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
  // A pair of shutters, one pane for the whole street.
  function signal(L,f){
    const {x,X,y,Y,h,near}=L;
    const u=near.n===101?X-30:(x+X)*.5;
    const v=near.n===101?h*.47:min(y,Y)-93;
    const foot=near.n===101?h*.726+(u-(x+X)*.5)*Math.tan(f.turn*.66):
      near.n===1337?h:water(h,f.wide);
    const t=f.greeting;
    const blink=f.paused?Number(t<1.55):max(jump((t-.14)/.46),jump((t-.86)/.46));
    at(u,v);
    const z=1+blink;
    halo(0,0,z*61,"#ffb04ce0");
    if(!f.paused&&blink)for(let j of [0,1]){
      const p=sat((t-.14-.72*j)/.52);
      dot(0,0,29+p*58,"#ffffff00",`rgba(255,244,188,${jump(p)})`,3);
    }
    const depth=foot-v;
    box(-27,-19,54,depth+19,grad(0,0,0,depth,ink,"#212445","#34385a"));
    box(-26,33,4,depth-33,"#58577a");
    for(let j=52;j<depth-5;j+=33){
      box(-17,j,34,2,"#151632");
      for(let k=-1;k<=1;k++)box(k*12-3,j-10,6,9,"#151934");
    }
    if((near.zone<4||f.wide)&&near.n!==101){
      line(`M-35 ${depth}h70`,"#faad77",2);
      for(let j=0;j<6;j++)box(-15+8*sin(j*3),depth+5+j*5,26-j*2,2,"#ffbb6066");
    }
    shape("M-37-15L-6-48H6L37-15Z","#343359",ink,3);
    line("M-31-18L0-48L31-18","#ed9369",4);
    line("M-24 31H24M-20 37H20","#c47063",3);
    box(-19,-20,38,46,ink);
    box(-16,-17,32,40,blink>.1?paper:gold);
    if(!f.paused){
      // Shut once per beat, then shine through the open shutters.
      const shut=t<1.35?jump((t% .72)/.21):0;
      for(let dir of [-1,1])box(16*dir,-17,-16*dir*shut,40,"#365472");
    }
    line("M0-19V24M-17-3H17",ink,3);
    halo(0,0,45*z,"#ffca674c");
    if(blink>0)star(0,-2,blink*29,paper);
    pop();
  }
  function flat(w,guest){
    box(0,0,w,350,"#343645");
    box(0,0,w,35,"#77747c");box(0,33,w,4,ink);
    box(0,1,w,2,"#b6b4ae");
    const ri=random(1337);
    for(let i=0;i<320;i++)box(ri()*w,ri()*31,ri()*4,1.6,i%2?"#544f62":"#a39ca0");
    const x=guest?w*.14:w*.34;
    at(x,0,min(.96,w/226));
    box(-46,-6,91,9,"#464555");
    shape("M-36-61H36V-4H-36Z","#757780",ink,3);
    box(-31,-55,51,46,"#a4a3a2");
    for(let i=0;i<5;i++)box(-26,-49+i*8,40,4,"#343749");
    box(-41,-65,81,9,ink);box(-39,-64,77,4,"#bdbdb9");pop();
    at(w*.64,17,w/342,0,.7);
    shape("M-89-2Q-70-12-25-10L-2-14Q41-13 63-8Q108-3 72 4L30 9Q6 16-18 9Q-93 8-89-2","#505666");
    line("M-48 3H-20M-32-1H-9M31-4H50","#a7adba",2);
    pop();
  }
  // Cut on the same curve as the wire. The weft follows the load, even
  // halfway through a jump. Stop drawing the cloth at the moving spindle.
  function runner(u,v,begin,end,depth){
    if(end<=begin)return;
    const span=u(end)-u(begin),n=max(2,Math.ceil(span/9));
    let edge="";
    for(let j=0;j<=n;j++){
      const q=lerp(begin,end,j/n);
      edge+=(j?"L":"M")+u(q)+" "+v(q);
    }
    at(0,depth/2);
    line(edge,"#241127",depth+6);
    line(edge,"#ee9946",depth+2);
    line(edge,"#8c1732",depth);
    line(edge,"#d0273b",depth*.69);
    line(edge,"#a71632",depth*.46);
    for(const side of [-1,1]){
      at(0,side*depth*.37);line(edge,"#ffc15a",1.6);pop();
    }
    for(let x=u(begin)+15;x<u(end)-8;x+=31){
      const a=(x-u(begin))/span;
      const q=lerp(begin,end,a);
      at(x,v(q),depth/28,Math.atan2(v(q+.005)-v(q-.005),u(q+.005)-u(q-.005)));
      shape("M-9 0L0-6L9 0L0 6Z","#f5ab56");dot(0,0,2.4,"#911531");pop();
    }
    pop();
  }
  function spool(x,y,r,angle){
    at(x,y,r/24);
    shape("M-22-14Q-28-42 0-47L22-45Q40-38 34-11L17 7Z",
      grad(0,-38,0,9,"#fa5538","#b20c28","#3e112d"),ink,3);
    line("M8-45Q29-36 22-14",gold,4);
    dot(-3,-16,24,"#871831",ink,3);
    at(-3,-16,1,angle);
    line("M20-5C11-33-32-16-17 8S25 10 11-7Q1-18-7-7Q-14 2-4 6","#ffbb62",3.1);
    dot(0,0,4,gold,ink,2);pop();pop();
  }
  function braid(L,xx,yy,f,r){
    const shift=f.surprise?.ahead;
    if(!r.next.carpet&&!shift)return;
    const p=shift?go(f.surprise.age,.06,1.16):1;
    const start=shift===-1?p:1-p;
    const a=xx(start),b=yy(start);
    runner(xx,yy,start,1,24);
    if(start<.99){
      for(let j=0;j<11;j++){
        const x=L.X+j*2.5;
        line(`M${x} ${L.Y+3}q-4 14 2 ${26+3*sin(j*2)}`,j%2?gold:"#ff8346",2.4);
      }
      box(L.X-4,L.Y-1,34,16,"#9b2031");
      for(let j of [3,24])dot(L.X+j,L.Y+5,4,gold,ink,1.7);
    }
    if(start>.01&&start<.99){
      spool(a,b+6,23-start*6,-15*start);
    }else if(start<=.01){
      for(let j=0;j<11;j++){
        line(`M${a-j*2} ${b+8}q-4 8 1 ${25+5*sin(j*2)}`,j%2?gold:"#ff9959",2);
      }
      box(a-25,b,25,18,"#af1437");box(a-27,b,4,18,gold);
    }
  }
  function treads(x,y,width,count){
    const ri=random(475);
    at(x,y,width/250,0,1);
    for(let i=0;i<min(12,count);i++){
      const px=32+((i*67+84)%180);
      at(px,4*ri(),.87+ri()*.2,-.1+.24*ri(),.77);
      g.globalAlpha*=.51+ri()*.44;
      for(const s of [-1,1]){
        at(6*s,s*9,.94,s*.13);
        shape("M-12-5Q9-9 14-4Q18 2 10 5Q-5 8-12 5ZM-19-5H-14V5H-19Q-23 1-19-5","#fce7c4");
        line("M-6-5l3 5-3 5M0-6l3 6-3 5M6-5l3 5-3 5","#884653",1.5);pop();
      }
      for(let j=0;j<24;j++)dot(ri()*69-35,ri()*27-15,ri()*1.6,"#fff3cf");
      pop();
    }
    pop();
  }
  function lip(L,r,f){
    const {b,y,x}=L,{sec,surprise}=f;
    const age=surprise?.behind?surprise.age:r.arrival==="stamped"?sec:4;
    const tight=r.behind.carpet;
    const flat=tight?go(age,.16,.64):1-go(age,0,.6);
    const lift=(1-flat)*(1.1+sin(sec*5)*.1);
    // Fold the far edge up to show the backing and a loose fringe.
    at(0,y+1);
    box(0,0,x-7,53,"#231a32");
    box(0,1,x-11,47,grad(0,1,0,48,"#9e5749","#492430"));
    box(0,47,x-10,2,"#df9b5a");
    const end=b+31;
    runner(u=>-21+u*(end+21),()=>3,0,1,43);
    for(let i=0;i<13;i++){
      const a=end-4+2*sin(i*2);
      line(`M${a} ${i*3.1+6}l${14+5*sin(i+sec)*lift} ${3+8*lift}`,i%2?gold:"#ff9340",2.6);
    }
    if(lift>0){
      at(end-7,46,.92,0,lift);
      shape("M-48 0Q-23-4-31-24Q-35-44-6-50L23-48Q-3-34 8-20Q17-6-4 0Z",
        grad(0,-47,0,0,"#ff9653","#c61939","#68132b"),ink,2);
      line("M-39-2Q-18-9-24-23Q-30-43 7-48M-2-4Q7-9 1-20Q-11-36 15-46",gold,3);
      pop();
    }
    treads(0,25,end-14,max(0,r.behind.pinned-(tight&&age<.53?1:0)));
    if(!tight)for(const u of [b-56,b-33]){
      at(u,34,1,.55);
      line("M-6 0H9",ink,5);line("M-6 0H9",paper,2);
      oval(-6,0,4.5,7,gold,ink,1.7);dot(-7,-2,2,paper);pop();
    }
    if(tight)for(let i=0;i<2;i++){
      const a=age-.34-i*.19,u=b-40+i*48;
      if(a<0)continue;
      const j=jump(a/.35);
      at(u,12,1+.17*j);
      dot(0,0,7,ink);dot(0,-1,5.8,"#d98638");dot(-1,-3,4,gold);dot(-2,-4,2,paper);
      if(j)shine(0,-2,j*.87);pop();
    }
    pop();
  }
  function rollIn({b,y},s){
    // The address says we rode a carpet, never which gap. It follows
    // the boots into frame, separate from any real carpet on this lip.
    if(s>=1.68)return;
    const lead=go(s,0,.84),tail=go(s,.36,1.13);
    const u=q=>lerp(-52,b+58,q),v=q=>y+6+76*(1-q)**2;
    runner(u,v,tail,lead,31);
    const toss=ramp(s,1.13,1.68);
    const px=lerp(u(tail),-48,toss),py=v(tail)+5-118*jump(toss);
    spool(px,py,15+12*tail,tail*15-toss*13);
    for(let j=0;j<7;j++){
      const a=j*2.4;
      line(`M${px+a} ${py-29}q${-18+55*toss} ${-5-j} ${-30+93*toss} ${17*sin(s*21+j*.2)}`,gold,2);
    }
  }
  // The end of the line. The sights point a little higher than the bunting.
  function arch(width,height,hit){
    const trim=grad(-116,0,116,0,"#b96939",gold,paper,gold,"#b2693b");
    at(width/2,0,width/280,0,height/280);
    const arc="M-126 0V-140A126 112 0 0 1 126-140V0";
    line(arc,ink,26);line(arc,"#406073",18);line(arc,trim,3);
    line("M-116-134A116 101 0 0 1 116-134",ink,4);
    for(let i of [-1,1]){
      at(126*i,0,i,0,1);
      for(let dy of [-151,-144,-16])box(-18,dy,36,6,trim);
      line("M-6-38v-88M6-38v-88",ink,2);
      shape("M-11-146V-197Q-9-206 0-209Q8-206 11-197V-146Z",ink);
      dot(0,-209,6,trim,ink);box(-13,-183,26,3,gold);pop();
    }
    for(let i=0;i<17;i++){
      const a=i*Math.PI/16;
      dot(cos(a)*126,-140-112*sin(a),3,trim,ink,1);
    }
    dot(0,-251,19,ink,gold,2);star(0,-251,12,trim);
    const low=30+hit*14;
    line(`M-134-174q134 ${low*2} 268 0`,ink,2.5);
    for(let j=-5;j<=5;j++){
      const x=22*j;
      at(x,-174+low*(1-(x/134)**2),1,-j*.08+hit*.12);
      const c=["#cb4253","#ffc36c","#537ab7"][(j+6)%3];
      shape("M-10 0H10L7 10L-3 31Z",c,ink,1.7);
      line("M-7 3L5 3L2 11","#ffefbd99",2);pop();
    }
    pop();
  }
  function transit(hit){
    const alloy=grad(0,-20,0,19,"#93492a","#ffe6aa","#ffbd54","#ad4f29","#6b3132");
    const rim=grad(-21,0,34,0,"#9d5536","#ffdf7a","#cd642a","#f8c667");
    for(let x of [-49,40,4]){
      const foot=`M0-65L${x} 0`;
      line(foot,ink,12);line(foot,"#ac6743",6);
      box(x-6,-6,13,6,gold);
    }
    at(0,-65);
    oval(0,0,36,7,rim,ink,3);box(-21,-12,42,11,rim);
    shape("M-25-10V-37L-17-51H13L24-39V-10Z",rim,ink,3);
    at(0,-40,1,-.16-.15*hit);
    shape("M-61-9H-35L51-18V18L-35 9H-61Z",alloy,ink,3);
    for(const [x,h] of [[-65,13],[-46,11],[32,18],[47,22]]){
      box(x-1,-h-2,12,2*h+4,ink);box(x+1,-h,8,h*2,rim);
    }
    oval(56,0,9,20,"#d28c47",ink,3);
    oval(57,0,7,16,"#27546d",ink,2);oval(59,-5,3.5,7,"#a1bfff");
    star(59,-7,3+6*hit,paper);
    dot(-9,0,19,rim,ink,3);dot(-9,0,12,dark);dot(-9,0,7,rim);
    at(-9,0,1,hit*3.5);line("M-5 0H6",ink,2);pop();pop();pop();
  }
  function stack(x,y,s,depth,shade=ink){
    at(x,y,s);
    shape(`M-20 ${depth}L-14 3H14L21 ${depth}Z`,shade);
    box(-19,-5,38,8,shade);box(-17,9,34,5,shade);
    box(-12,4,5,depth-6,"#667da44d");
    box(-16,-5,31,2,"#ffbc7866");
    line("M-13 28H15M-14 97H16M-16 142H17","#ce877533",3);pop();
  }
  function disc(x,y,R){
    halo(x,y,R*2.4,"#ffce7380");halo(x,y,R*1.46,"#ffce73aa");
    dot(x,y,R,grad(x,y-R,x,y+R,"#fffefa","#fff7d5","#c7dce2"),paper,2);
    dot(x,y,R*.91,"#fff6ca20","#fffbdc77",1.5);
  }
  function through(L,f){
    const t=f.life;
    const open=f.paused?Number(f.hit>0):go(t,.06,.48)*(1-go(t,2.47,2.93));
    if(!open)return;
    const {w,h}=L,rad=h*.427;
    at(0,0);g.globalAlpha*=open*.96;box(0,0,w,h,"#080c20");pop();
    at(lerp(w*.76,w/2,open),lerp(h*.27,h*.47,open),open*rad/200);
    g.globalAlpha*=open;
    dot(0,0,218,ink,gold,3);
    dot(0,0,211,grad(0,-200,0,205,paper,"#b6693a","#512940","#fcb95c"));
    dot(0,0,202,ink);
    g.save();
    g.beginPath();g.arc(0,0,194,0,tau);g.clip();
    box(-201,-201,402,402,grad(0,-181,0,165,"#071430","#126079","#ef9a78","#53496c"));
    const pan=f.paused?1:go(t,.42,2.13);
    disc(0,13-65*pan,181-48*pan);
    const mist=grad(0,7,0,194,"#f8ca9500","#ffcf8bcd");
    for(let i=14;i>=0;i--){
      const d=i+1-pan*.46,z=.91/(1+.24*d);
      const y=-184+185*(1-z)+25*sin(i*16);
      for(let s of [-1,1]){
        stack(s*(239*z-9),y+9*s,z*1.6,348/z,i>6?"#975d66":i>3?"#4d3b5b":ink);
      }
      if(i===3||i===7)box(-198,7,396,191,mist);
    }
    for(let i=0;i<60;i++){
      at(0,0,1,i*tau/60);
      line(i%5?"M0-189v6":"M0-190v16",paper,2);pop();
    }
    if(f.canted)g.rotate(.09);
    line("M0-193V-19M0 19V193M-193 0H-19M19 0H193","#191927bb",1.5);
    dot(0,0,12,"#fff7ba11","#191927bb",1.6);
    g.restore();pop();
  }

  // Viewpoint shifts by a boot's width. Distant chimneys barely move.
  // Only the crockery crosses the field, and it takes the tide with it.
  function tableware(L,f){
    const {w,h}=L;
    const {reveal,turn}=f;
    const x=w*(.434-.274*go(reveal,0,.39)+.595*go(reveal,.39,1));
    const y=h*(.242+.021*jump(reveal)+.012*reveal);
    const R=min(h*.148,w*.093)*(1+.24*reveal);
    f.plateX=x-R*(.75+sin(turn));f.plateY=y+R*.61;
    if(reveal<1)disc(x,y,R);
    if(!reveal)return;
    const hem=y-R+4;
    at(0,0);
    g.globalAlpha*=go(reveal,.06,.56);
    line(`M-15 ${hem-24}Q${x*.74} ${hem-18} ${x} ${hem}Q${x+(w-x)*.65} ${hem+9} ${w+15} ${hem-13}`,ink,4);
    line(`M-15 ${hem-26}Q${x*.74} ${hem-20} ${x} ${hem-2}Q${x+(w-x)*.65} ${hem+7} ${w+15} ${hem-15}`,"#d9b280",1.5);
    // A very small sock, on the same line.
    at(x-R*1.72,hem-10,.91,-.16+turn*.85);
    shape("M-17 0H12V31Q8 44 26 45Q38 57 24 68H-8Q-22 66-17 42Z","#d04535",ink,3);
    line("M-14 10H9M-14 16H9M25 48L18 65",paper,4);
    box(-5,-10,8,18,gold);pop();
    at(x,hem,R/100,turn);
    g.translate(0,96);
    const c="#235381";
    dot(0,0,101,grad(0,-96,0,98,"#fffdf1","#f4f4d9","#86b9c6"),ink,4);
    dot(0,0,94,"#fff4dd88",c,3);
    dot(0,0,87,"#fff7ea","#76959e",1.6);
    dot(0,0,69,grad(29,-69,0,65,"#83afb7","#fffceb","#fbf0d0"),c,3);
    dot(0,0,60,"#fcfae4","#649caf",2);
    // A small two-funnel tug fired into the glaze.
    at(0,0,.61);
    shape("M-41 2H40L24 21H-22Z",c);
    box(-19,-14,35,19,c);box(-26,-18,43,5,c);
    box(-10,-35,8,21,c);box(4,-35,8,21,c);
    line("M-14-7H8","#fff5d7",5);
    for(let v of [25,33])line(`M-32 ${v}q8-6 16 0t16 0t16 0t16 0`,c,3);
    pop();
    line("M-49-67Q-31-85-6-84","#ffffffbe",6);pop();
    at(x,hem,1,-.13);
    shape("M-7-19H6L4 18H-7L-3 1Z","#ea9f4b",ink,2.4);
    dot(0,-1,3,ink);pop();pop();
  }
  function tide(L,f){
    const {w,h,x,X}=L;
    const c=(x+X)*.5;
    const y=h*.726,a=f.turn*.66;
    const ri=random(101);
    at(c,y,1,a);
    box(-w,0,2*w,h,grad(0,0,0,h*.4,"#4a7694","#132747","#091631"));
    line(`M${-w} 0H${w}`,"#f0bca3",2);
    for(let i=0;i<170;i++){
      const k=ri()*.56*w-w*.28;
      box(k,ri()*.4*h,3+ri()*23,ri()*2,abs(k)<ri()*86?"#ffce80a1":"#c1dae45c");
    }
    const s=sin(a)*4.1;
    at(s*48,53,.95);
    const side=s<0?-1:1;
    if(abs(s)>.05){
      at(0,0,side,0,1);
      const q=min(1,abs(s)*1.45);
      line(`M31 4q${59*q} ${-36*q} ${43*q} ${22*q}h${14*q}`,ink,6);
      at(76*q+30*(1-q),24*q,.38*q,-.28);boot(0,0,1,0,1);pop();
      line("M66 27l-19 6M63 33l-9 3",paper,2);pop();
    }
    shape("M-54-6Q5 0 57-10L43 13H-33Z","#782638",ink,4);
    line("M-49-4Q-5 1 54-8",gold,3);
    box(-17,-25,38,20,ink);box(-23,-28,48,6,"#fdf2bc");
    for(let i=-12;i<17;i+=10)box(i,-19,6,8,gold);
    for(let j of [-34,-22]){
      box(j,-39,9,31,ink);box(j,-38,9,8,"#e54837");
      for(let k=0;k<4;k++)dot(j+5-3*k*k,-47-k*5,5+k,"#ffd8cb4a");
    }
    line("M-65 13h112m-98 7h35m-62 4h18","#a1bfff",2);
    pop();pop();
  }
  function wire(L,dip,wave,pulses,birds,t,up,f,r){
    const {x,y,X,Y}=L;
    const span=X-x,xx=q=>x+q*span;
    const yy=q=>lerp(y,Y,q)+(L.sag+wave*sin(q*tau*1.5))*jump(q)+
      dip*(1-abs(2*q-1))+pulses.reduce((s,v)=>s-18*Math.exp(-((q-v)**2)*268)*sin(Math.PI*v),0);
    let d=`M${x} ${y}`;
    for(let i=1;i<=54;i++)d+=`L${xx(i/54)} ${yy(i/54)}`;
    line(d,ink,6);line(d,"#d48e51",2);
    if(r.wide)braid(L,xx,yy,f,r);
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
  // One loose stone makes it off the roof. The tug tries on a boot.
  function skipStone({w,h,x,y},t){
    const u=w*.505-27,v=water(h,true)+40;
    if(t<.96){
      for(let i=4;i>=0;i--){
        const p=(t-.16-i*.022)/.72;
        if(p<0||p>1)continue;
        const a=lerp(x+16,u,p),b=lerp(y-14,v,p)-jump(p)*53;
        if(i)dot(a,b,4-i*.6,gold);
        else{halo(a,b,18,"#ffb047cb");dot(a,b,5,paper,ink,1.6);}
      }
    }
    const p=sat((t-.88)/1.42);
    if(!p||p===1)return;
    const puff=go(p,0,.24);
    for(let i=1;i<=4;i++)dot(u+i*5*p,v-20*i*p,(7-i)*jump(p),"#fff6ccab");
    at(u+29*p,v-105*p,puff*(.56+.43*p),-.21*cos(9*p));
    g.globalAlpha=1-go(p,.63,1);
    for(let j=0;j<9;j++)dot(sin(j*3.4)*19,-j*9,11,blue+"44");
    shape("M-21-67Q-33-86 0-77Q17-74 6-63L4-37Q4-24 24-22Q43-21 36-3Q20 4-21-2Q-27-4-21-19Z",
      "#fff7cecc",paper,3);
    oval(-7,-72,15,5,"#917682",paper,2);
    line("M-23-11Q8-7 36-12","#cc9268",3);
    pop();
  }
  // Spin about the middle of the thing, not the point where it stands.
  function tumble(key,x,y,z,angle,hit){
    at(x,y-46*z,z,angle);
    g.translate(0,46);
    thing(key,hit,false,0);
    pop();
  }
  function trail(point,p){
    for(let j=13;j>0;j--){
      const t=p-.021*j;
      if(t<0)continue;
      const [x,y]=point(t),r=(14-j)*.49;
      if(j%3)dot(x,y,r,j%2?"#ffb344b0":"#ffec9fbb");
      else star(x+(j%4?1:-1)*15,y+5,r*1.7,paper);
    }
  }
  // A boot squeezes its cargo out like a cork. Its mate volleys it.
  function volley(L,key,k){
    const {b,y,w}=L;
    const toss=ramp(k,.20,.52),p=ramp(k,.52,1);
    const foot=b+50;
    if(k<.52){
      tumble(key,lerp(b-33,foot,toss),y-60-79*jump(toss),.32+.13*toss,-.34*jump(toss),0);
      return;
    }
    const point=t=>[lerp(foot,w*.51,t),lerp(y-80,-94,t)-jump(t)*37];
    trail(point,p);
    const [x,v]=point(p);
    const z=.45+.28*jump(p);
    halo(x,v,68,"#ffbb574d");
    tumble(key,x,v+46*z,z,p*tau,0);
    if(p<.42)shine(foot,y-62,jump(p/.42));
  }
  // The answer names the roof. Further along, a whole building wakes up
  // one floor at a time, from the noise upstairs.
  function catchRoof(x,y,base,age){
    at(x,y);
    const h=base-y;
    box(-40,0,80,h,grad(0,0,0,h,"#533042","#29233f","#202748"));
    box(28,0,12,h,"#1113258a");
    for(let row=0;row*21+48<h;row++){
      const awake=age>.09*row,dy=34+21*row;
      box(-41,dy+13,81,2,"#141831");
      for(let j=-2;j<=2;j++){
        const lit=awake&&(row+j*3)%7!==2;
        box(14*j-4,dy,8,12,lit?(j%2?gold:paper):"#141831");
      }
      if(awake&&age<.09*row+.38)halo(0,dy,48,"#ffbd557d");
    }
    // The last sleeper to wake checks the roof.
    const up=go(age,.5,.89);
    if(up){
      at(-32,-14*up);
      shape("M-8 0L-2 4H4L9 0L8 14H-8Z",ink);
      dot(-3,8,1.6,gold);dot(4,8,1.6,gold);pop();
    }
    box(-46,-3,92,7,ink);box(-46,-3,92,2,"#ffc672");pop();
  }
  function delivery(L,drop,travel,age,x,y,z,hit){
    const p=sat(1+age/travel);
    const point=a=>[lerp(L.w*.51,x,a),lerp(-22,y-46*z,a*a)];
    const [u,v]=point(p),bounce=jump(age/.33)+jump((age-.33)/.21)*.34;
    const size=lerp(.65,z,p);
    if(age<0)trail(point,p);
    const rest=v-32*bounce;
    halo(u,rest,68,"#ffba535a");
    tumble(drop.key,u,rest+46*size,size,(p-1)*tau+.22*bounce,max(hit,bounce*.58));
    if(age<0)return;
    if(age<.64)shine(x,y-14,jump(age/.64));
    // An enamel street number swings down from the coping.
    const text=String(drop.on),half=max(26,7*text.length+10);
    const unfold=go(age,0,.18);
    if(!unfold)return;
    at(min(x,L.w-half-4),y+5,1,.19*bounce,unfold);
    box(-half,0,half*2,29,ink);
    box(2-half,2,2*half-4,25,"#ffdf94");
    dot(6-half,14,2,ink);dot(half-6,14,2,ink);
    g.fillStyle=ink;g.font="bold 21px monospace";g.textAlign="center";
    g.fillText(text,0,22);pop();
  }
  // Rings of dust take the footprint of an object that's no longer here.
  function puff(x,y,t,z){
    if(t<=0||t>=1)return;
    at(x,y,z);g.globalAlpha*=1-t*t;
    for(let i=0;i<13;i++){
      const a=i*2.4,d=32+58*t;
      const px=d*sin(a),py=9*cos(a)-t*(18+i*4);
      if(i%3)dot(px,py,(3+i%6)*jump(t),i%2?"#fff1c3b3":"#fda786b0");
      else star(px,py,11*jump(t),paper);
    }
    pop();
  }
  function snatch(item,x,y,z,t,dir=1){
    if(t>.94)return;
    const u=ramp(t,.11,.74),curl=jump(u),squeeze=jump(t/.2);
    const a=x+dir*curl*55,v=y-18*curl-(y+30)*u*u;
    puff(x,y,ramp(t,.14,.94),z);
    if(u===1)return;
    for(let i=0;i<4;i++){
      box(a+(i-1.5)*18*z,v+11,2,55*curl, i%2?gold:paper);
    }
    at(a,v,z*(1+.16*squeeze),.36*curl,z*(1-.19*squeeze+.13*curl));
    thing(item.key,0,true,0,item.id);
    if(item.dented)dent(19,-29);
    pop();
  }
  function clang(x,y,t,z){
    if(t<0||t>.82)return;
    at(x,y,z);
    const u=t/.82,d=jump(u);
    halo(0,0,118*d,"#ff8148aa");
    if(t<.2){
      const flash=jump(t/.2);
      star(0,0,49*flash,paper);
      shine(0,0,1.45*flash);
    }
    for(let j=0;j<13;j++){
      const a=j*2.4,r=(80+17*(j%4))*(1-(1-u)**4);
      const px=r*sin(a),py=r*cos(a)+85*u*u;
      if(j%3===0)star(px,py,10*d,paper);
      else line(`M${px} ${py}l${sin(a)*16*d} ${cos(a)*16*d}`,j%2?gold:"#ff825a",4*d+.1);
    }
    pop();
  }
  // The front boot catches it on the toe and volleys it backwards.
  function catchIt(L,floor,item,t,z){
    const {b,y,m,w}=L;
    const toe=b+49,contact=y-62;
    const point=p=>[lerp(w*.65,toe,p),lerp(-74,contact-42,p*p)];
    const p=sat(t/.62),q=ramp(t,.62,1.22);
    let [x,v]=point(p);
    if(p<1)trail(point,p);
    const arc=jump(q);
    x=lerp(x,m,q);
    v=lerp(v,floor-46*z,q)-arc*min(155,floor-118);
    const size=lerp(.48,.91,p)+.24*arc+(z-.91)*q;
    halo(x,v,96,"#ffbe5c73");
    const hop=jump((t-1.22)/.29)+jump((t-1.51)/.16)*.29;
    at(x,v-29*hop,size,(p-1)*4.8+q*tau+.21*hop);
    g.translate(0,46);
    thing(item.key,.6*hop,true,0,item.id);
    if(item.dented)dent(19,-29);
    pop();
    if(t>.6&&t<.91)shine(toe,contact,jump((t-.6)/.31)*1.3);
    puff(m,floor,(t-1.22)/.61,1);
  }
  function paint(L,r,f){
    const {w,h,x,y,X,Y,b,m}=L;
    const {sec,life,dip,wave,back,echo,hit,flight,charge,step,pulses,paused}=f;
    const item=r.things[r.index];
    const event=f.surprise,t=event?.age??3;
    const caught=event?.arrived;
    const ding=event?.dented;
    const snag=event?.left;
    const far=event?.far;
    const impactAt=caught?1.22:far==="drop"? .66:.20;
    const impulse=event&&(caught||ding||snag||far)?jump((t-impactAt)/.41):0;
    const left=x+8, right=X-6;
    const k=L.near.zone;
    const rise=jump(flight);
    const drop=r.thrown,local=drop?.on===r.n+1;
    const travel=local? .68:1.03,age=sec-travel;
    const bump=local?jump(age/.32):0;
    const beside=local&&!drop.in_view;
    const makeRoom=beside?go(sec,.23,.64):0;
    const shake=bump*12*sin(32*age);
    const distantX=lerp(x,X,.54),distantY=min(y,Y)-80;
    const climb=r.arrival==="climb"&&!step?1-go(sec,0,1.35):0;
    const fall=r.arrival==="fell"&&!step?1-go(sec,0,1.1):0;
    const reveal=sec<2.4&&r.arrival==="fell"?jump(sec/2.4):0;
    const slide=climb*246-fall*97;
    // Look out over the landing with the boots.
    const zoom=1+go(flight,.56,1)*.86;
    at(w*.5,h*.5,zoom);
    g.translate(-w*.5-(zoom-1)*(X-w*.5),-h*.5-slide+(zoom-1)*(h*.68-Y));
    g.drawImage(back,0,min(slide,slide*.82),w,h);
    // A few lights far behind the boots blink the last two roofs' replies.
    r.lights.forEach((value,i)=>{
      if(value<=0)return;
      const px=w*(.225+.116*i),py=h*(.285-.079*i);
      halo(px,py,38*value,i?"#c6ceffac":"#ffc559d1");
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
    if(k>1&&r.n!==1337){
      const fog=k>3?"#d0c5ff66":"#e3e0f646";
      box(0,h*.48,w,h*.52,grad(0,h*.48,0,h,"#d9d8fc00",fog));
    }
    if(drop&&!local)catchRoof(distantX,distantY,k<4||r.wide?water(h,r.wide):h,age);
    if(r.n===101){
      if(f.company)signal(L,f);
      tide(L,f);
      for(const side of [-1,1]){
        const u=w*(.434+side*.151-.074*f.reveal);
        stack(u,h*.114,1.36, (h*.726-h*.114+(u-(x+X)*.5)*Math.tan(f.turn*.66))/1.36);
      }
    }
    if(f.company&&r.n!==101)signal(L,f);
    if(r.n===100){
      const mid=(X+w)/2,base=Y-9;
      for(const s of [-1,1])stack(mid+s*(w-X)*.38,h*.113,.76,(base-h*.113)/.76);
      disc(mid,h*.26,(w-X)*.255);
      if(r.nextDent)dent(mid+24,h*.26+24);
    }
    if(r.n===99){
      at(X,Y-8);arch(w-X,Y*.77,0);pop();
    }
    if(r.next)elevation(L.far,w,Y-10+shake,w-right,h,true,r.lamp);
    elevation(L.near,0,y+(r.n===404?hit*10:0),left,h,false,r.lamp,r.things.length>0);
    if(r.n===1){
      ladder(b,y+29,h+320);
      for(let i=0;i<2;i++){
        at(b+46+i*17,y-2-i*4,1,-.09);
        oval(-8,0,4,2,"#262637");oval(3,0,6,2,"#262637");
        line("M-9 2h3M1 2h4",blue,1);pop();
      }
    }
    if(r.n===100){
      at(0,y);arch(x,y*.91,hit);pop();
    }
    if(r.n===101)tableware(L,f);
    if(r.behind?.wide)lip(L,r,f);
    const floor=perch(L,r,sec);
    // The guest gets the plinth. Make room for the other thing on the
    // coping, so the arrival doesn't make the resident vanish.
    const spare=r.n!==1&&r.things.find(o=>o!==item&&o.id!=="bare");
    const shelf=m+.45*(b-m),small=min(.55,(b-m)/267);
    const second=spare&&spare.id===event?.previous;
    const aside=second?go(t,0,.52):1;
    if(spare&&!(r.n===101&&spare.its_own)&&spare.id!==caught?.id){
      const base=y+6,scale=lerp(1,small,aside);
      at(lerp(m,shelf,aside),lerp(floor,base,aside)-38*jump(aside),scale,.26*jump(aside));
      oval(0,0,58,8,"#130f24b3");
      if(r.n===100&&spare.its_own)transit(0);else thing(spare.key,0,true,0,spare.id);
      if(spare.dented)dent(19,-29);
      pop();
    }
    r.floor=floor;
    // Small distant pedestal. Never put the resident back on a bare roof.
    const ft=X+(w-X)*(.49+.235*makeRoom);
    if(far==="lift"&&visible(event.former))snatch(event.former,ft,Y-10,.78,t,-1);
    if(r.n!==100&&r.nextKey&&!drop?.in_view){
      if(far==="lift"||far==="drop"){
        const lift=far==="lift";
        const p=sat(t/.66);
        at(0,lift?0:-(Y+30)*(1-p*p)-jump((t-.66)/.31)*23);
        if(lift)g.globalAlpha*=go(p,.55,1);
        else puff(ft,Y-10,(t-.66)/.65,.72);
      }
      const aside=lerp(.78,min(.69,(w-X)/236),makeRoom);
      at(ft,Y-10-35*bump,aside*(1-go(flight,.71,1)*.15),-.32*bump);
      if(r.nextKey==="bellows"){
        const weight=go(flight,.85,.97);
        at(0,0,-1,0,1);thing("bellows",max(echo,weight),true,0,r.farSeed);pop();
        for(const age of f.smoke)breath(-54,-19,age,-1,false);
      }else if(r.n===99)transit(echo);
      else thing(r.nextKey,r.nextKey==="piano"?max(echo,go(flight,.78,.98)):echo,false,["dish","serving-dish"].includes(r.nextKey)?go(flight,.78,1):0,r.farSeed);
      if(r.nextDent&&(far!=="dent"||t>=.2))dent(19,-29);
      pop();
      if(far==="lift"||far==="drop")pop();
      if(far==="dent")clang(ft+14,Y-33,t-.2,.68);
      if(r.n!==1337&&flight<.35&&(!far||t>.7)){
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
    if(drop){
      const size=beside?min(.7,(w-X)/242):.78;
      const landing=beside?X+(w-X)*.26:ft;
      delivery(L,drop,travel,age,local?landing:distantX,local?Y-10+shake:distantY,local?size:.5,drop.in_view?echo:0);
    }
    if(r.nextKey&&![100,1336,1337].includes(r.n))pennant(w-15,Y-10+shake,4*sin(sec*3)+12*bump);
    if(snag){
      const side=event.previous!==snag.id;
      snatch(snag,side?shelf:m,side?y+6:event.floor??floor,side?small:event.wasBare? .95:1,t);
    }
    if(r.n===101&&r.things.some(a=>a.its_own&&a.dented)){
      if(ding?.id===101)clang(f.plateX,f.plateY,t-.2,1);
      if(ding?.id!==101||t>.2)dent(f.plateX,f.plateY);
    }
    if(item&&!(r.n===101&&item.its_own)){
      const held=(r.arrival==="put"||r.arrival==="swapped")&&item.id!=="bare"&&!item.its_own;
      const p=held?go(sec,0,.74):1;
      const silver=["dish","serving-dish"].includes(item.key);
      const raised=silver?(paused?(hit?1:.02):max(
        go(life,0,.23)*(1-go(life,1.22,1.62)),
        go(sec,.73,.95)*(1-go(sec,1.95,2.28)))):0;
      const z=item.key==="spout_418"?1.38:r.bare? .95:1;
      const struck=ding&&ding.id===item.id;
      const ring=struck?impulse*sin(t*57):0;
      at(lerp(b,m,p),lerp(y-60,floor,p)-jump(p)*96,z, .65*jump(p)+.21*ring);
      if(caught?.id===item.id&&t<1.87)g.globalAlpha=0;
      else if(snag&&snag.id===event.previous&&!caught)g.globalAlpha*=go(t,.26,.66);
      if(r.n===100&&item.its_own)transit(hit);else thing(item.key,hit,true,raised,item.id);
      if(item.key==="bellows")breath(70,-16,life*.89,1,r.hand?.tags?.includes("cold"));
      if(item.dented&&(!struck||t>=.2))dent(19,r.n===100&&item.its_own?-108:silver?-31-108*raised:-29);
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
      if(struck)clang(m+19,floor-29,t-.2,1);
      if(r.n===1){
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
    if(r.next)wire(L,dip,wave+shake*1.4+impulse*sin(t*28)*20,pulses,r.birds,sec,min(1,rise*2+echo*.6+bump*2+impulse),f,r);
    if(r.ice>0){
      if(r.wide){
        for(let i=0;i<27;i++){
          const a=(i*.227+sec*.4)%1;
          const u=lerp(x,X,.66)+sin(5*a+i)*a*47,v=h-204*a;
          halo(u,v,22+32*a,"#99efff68");
          if(i%3===1)star(u,v,3.7*jump(a),paper);
        }
      }
      mist(left,y,1,r.ice,sec);if(r.nextKey)mist(right,Y,-1,r.ice*.7,sec+.5);
    }
    const stop=r.arrival==="balked"&&r.wide&&!step&&!f.sprint&&!f.kick;
    const skid=paused?1.39:sec;
    if(stop)skipStone(L,skid);
    // A held stride loads the middle of the wire. The boots leave
    // separately, keep their own angular momentum and don't land in unison.
    const rolled=r.arrival==="rolled";
    if(rolled&&!step&&!f.sprint&&!f.kick)rollIn(L,sec);
    const impact=r.arrival==="landed"||r.arrival==="short"||r.arrival==="cross"||r.arrival==="fell";
    for(let i=0;i<2;i++){
      const side=i*2-1;
      let px=b+side*24,py=y+2+i,angle=0,squash=1;
      if(r.arrival==="climb"&&sec<1.67&&step===0){
        const t=go(sec-i*.14,.17,1.46);
        px+=side*6*sin(t*tau*2);
        py+=340*(1-t)-25*abs(sin(3*Math.PI*t));angle=side*.21*sin(t*15);
      }else if(r.arrival==="stamped"&&sec<1.12){
        const t=sec-i*.19;
        const p=jump(t/.34),press=jump((t-.34)/.27);
        py-=p*62-press*6;angle=p*-.28+press*.17;squash-=press*.28;
      }else if(rolled&&sec<1.68){
        const run=go(sec,.06+(1-i)*.09,.89+(1-i)*.09);
        const hop=jump((sec-1.01-i*.09)/.4);
        const lift=abs(sin(2*Math.PI*run));
        px=lerp(-84,px,run);
        py+=76*(1-run)**2-lift*34-hop*43;
        angle=lift*(i?.31:-.32)+side*hop*.26;
        squash-=.22*jump((sec-.89)/.27);
      }else if(impact&&sec<1.75){
        const travel=r.arrival==="fell"?1.02:.63;
        const a=sat((sec-.19*i)/travel);
        px-=w*(1-a)*(r.arrival==="fell"?-.24:r.returning?-.72:.43);
        py-=(h*.81)*(1-a*a);
        angle=side*(a-1)*(r.arrival==="fell"?8:1.1);
        if(a===1){
          const bump=jump((sec-.19*i-travel)/.36);
          py-=bump*31;squash-=.3*sin(Math.PI*bump);
        }
      }else if(stop&&skid<1.94){
        const t=skid-(i?0:.11),lean=1-go(t,1.36,1.81);
        const lurch=jump(t/.46);
        px=lerp(px,x-(i?16:74),lean)+9*lurch;
        // Rock on a heel. The other boot hops up behind to catch it.
        angle=lean*((i?-.28:.16)+.27*sin(t*15)*Math.exp(-3*max(0,t)));
        py-=abs(angle)*(i?24:32)+jump((t-1.36)/.45)*20;
        if(!i)py-=23*lurch;
      }else if(hit>0)py-=hit*(i?10:5);
      if(r.n===101&&f.reveal){
        const shift=ramp(f.reveal,i?.39:0,i?1:.56);
        px-=38*shift;py-=jump(shift)*25;
      }
      if(step>0||flight>0){
        const p=step;
        const centre=lerp(x,X,.5), base=lerp(y,Y,.5)+L.sag+dip;
        const f=sat((flight-i*.075)/(.93-i*.025));
        const size=lerp(1,.7,f);
        px=lerp(b+side*24,centre+side*18,p);
        py=lerp(y+1,base,p)-jump(p)*(34+27*i);
        py-=abs(sin(p*Math.PI*2))*16*i;
        const force=jump(f);
        const silver=["dish","serving-dish"].includes(r.nextKey);
        const landing=i?ft+13:X+22;
        px=lerp(px,landing,f);
        py=lerp(py,Y-9-(i&&silver?115*f:i&&r.nextKey==="bellows"?15*f:i&&r.nextKey==="piano"?35*f:0),f)-force*(h*.32+charge*31);
        angle=side*(force*.65+sin(p*tau)*.18)-force*.42+f*tau*(i&&charge>.7?1:0);
        squash=size*(1-(1-flight)*charge*.18);
      }
      const speed=abs(f.sprint),dir=f.sprint<0?-1:1;
      const stride=go(speed,.14,1),flurry=sin(stride*15+i*Math.PI);
      if(speed&&dir===1&&r.next?.carpet&&!r.hand?.tags?.includes("heavy")){
        // The take-off ends on the wire. Only the landing knows whether
        // a carpet was actually used or someone beat us to it.
        const q=go(speed,.1,1),p=.72*q;
        const bound=abs(sin(q*9+i*Math.PI*.5));
        px=lerp(b+side*24,lerp(x,X,p),q)+side*19*q;
        py=lerp(y,lerp(y,Y,p)+L.sag*jump(p),q)-jump(q)*bound*42-q**6*52;
        angle=.45*sin(q*9+i*Math.PI)*jump(q)-.2*q;
      }else if(speed&&dir===1&&r.wide){
        // Wait for the landing page to say if the run cleared the gap.
        const p=go(speed,.25,.99),spring=jump(speed/.43);
        px=lerp(px,x-(i?16:74),p)-8*spring;
        angle=.24*spring+(i?-.28:.16)*p;
        py-=jump(p)*(i?28:12)+abs(angle)*24;
        squash-=.34*spring;
      }else if(speed){
        const spring=jump(speed/.28);
        const reach=dir===1?w-b+103:b+103;
        px=b+side*24+dir*(stride*reach-17*spring+flurry*25*jump(stride));
        py=y+2+lerp(0,Y-y,stride)-jump(stride)*min(dir<0?172:87,y-(r.hand?153:117))-abs(flurry)*jump(stride)*22;
        angle=dir*(.23*spring+.64*flurry*jump(stride));squash=1-.38*spring;
        if(stride>0){
          for(let j=0;j<7;j++){
            const d=(stride*3+j*.16)%1;
            const u=px-dir*(40+156*d),v=py-15+(j-4)*8;
            line(`M${u} ${v}h${dir*jump(d)*43}`,j%2?"#ff8d54cc":"#ffdd8dcc",2);
            if(j%3===0)star(u,v,jump(d)*7,paper);
          }
        }
      }
      if(caught){
        const toe=jump((t-.445)/.37);
        const load=jump((t-.23)/.31);
        angle+=i?-.85*toe:.3*toe;
        py-=i?37*toe:12*toe;
        px+=side*toe*12;
        squash-=load*.3;
      }
      if(event&&(caught||ding||snag||far)){
        const j=jump((t-impactAt-.065*i)/.44);
        py-=j*(far?8:25);angle+=j*side*.25;
      }
      if(f.kick){
        const k=f.kick,spring=jump(k/.26),snap=jump((k-.35)/.38);
        px=b+side*24+(i?16*snap:-10*spring);
        py=y+2-(i?34*snap:22*jump((k-.15)/.32));
        squash=1-.39*spring;
        angle=i?-.86*snap:.22*spring;
      }
      const scale=(i?1:.91)*(1-.29*flight);
      if(px<x||px>X)oval(px,(px<x?y:Y-10)+1,34*scale,5,"#110f23aa");
      if(i===0&&r.hand&&f.kick<.20){
        const u=!f.kick&&(r.arrival==="took"||r.arrival==="swapped")?go(sec,.07,.84):1;
        at(lerp(m,px-9,u),lerp(y-72,py-65*squash,u)-jump(u)*136,.35*scale,angle);
        thing(r.hand.key,hit,false,0,r.hand.id);
        if(r.hand.dented)dent(1,-26);pop();
      }
      at(px,py,dir,0,1);boot(0,0,scale,angle*dir,squash/(1-.29*flight));pop();
    }
    if(caught&&t<1.87){
      // Keep a different object selected under a reader's pointer.
      const side=spare&&spare.id===caught.id;
      const a=side?go(t,1.22,1.85):0;
      at(0,0);
      if(side){
        g.translate(a*(shelf-small*m),a*(y+6-small*floor));
        g.scale(lerp(1,small,a),lerp(1,small,a));
      }else if(item?.id!==caught.id)g.globalAlpha*=1-go(t,1.38,1.87);
      catchIt(L,floor,caught,t,r.bare? .95:1);
      pop();
    }
    if(f.kick>=.20)volley(L,r.hand.key,f.kick);
    if(reveal>0)shine(b,y-74,2.6*reveal);
    if(r.n===100&&item?.its_own&&!step&&!f.sprint&&!f.kick)through(L,{...f,canted:item.dented||r.hand?.tags?.includes("heavy")});
    pop();
  }
  return Object.assign(paint,{thing,dent});
}

const skin=`
#roof :is(.r-wave,.r-tilt,.r-stamp){
 position:absolute;z-index:2;display:flex;align-items:center;justify-content:center;min-height:38px;
 margin:0;padding:.45em .8em;border:1px solid #ffca78;border-radius:4px;
 background:#7c1d37;color:#ffefbc;box-shadow:0 2px 0 1px #180f24;
 cursor:pointer;font:bold clamp(.74rem,2.1vw,.85rem)/1.15 var(--mono);touch-action:manipulation}
#roof :is(.r-tilt,.r-stamp){bottom:2.6%;left:50%;transform:translateX(-50%)}
#roof .r-tilt{background:#23486a;border-color:#ceeeff;color:#fff5da}
#roof .r-wave{right:2%;top:3%;background:#211f3a;gap:.46em;color:#ffe7a6}
#roof .r-sky100 .r-wave{right:40%}
#roof .r-sky101 .r-wave{right:auto;left:2%}
#roof .r-sky101 .r-tilt{left:38%}
#roof .r-sky101 .r-moon{top:8%;left:32.5%;width:22%;bottom:59%;padding:0;border-radius:50%}
#roof .r-sky101 .r-moon.r-pegged{left:61%;width:25%;top:6%;bottom:56%}
#roof .r-moon span{display:none}
#roof .r-wave::before{content:"";width:.83em;height:1.13em;
 background:linear-gradient(transparent 38%,#513344 38% 50%,transparent 50%),
 linear-gradient(to right,#ffe7a6 43%,#513344 43% 57%,#ffe7a6 57%);
 box-shadow:0 0 8px #ffad53;border-radius:.4em .4em 0 0}
#roof .r-wave[aria-disabled]{background:#40374d;cursor:default}
#roof .r-wave[aria-disabled]::before{background:#413156;outline:1px solid #faae62;box-shadow:none}
#roof :is(.r-tilt,.r-stamp,.r-wave):is(:hover,:focus-visible){
 outline:2px solid white;outline-offset:2px;background:#452440}
#roof :is(.r-wave,.r-tilt,.r-stamp)[hidden]{display:none}
.y2k #roof :is(.r-wave,.r-tilt,.r-stamp){filter:grayscale(1) sepia(1) saturate(2.4) hue-rotate(84deg)}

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
.y2k #roof canvas{filter:grayscale(1) sepia(1) saturate(2.4) hue-rotate(84deg)}
.y2k #roof :is(.r-press span,.r-said){color:#d9ff96;border-color:#baff8f;background:#021e0f;box-shadow:none}
@media(max-width:28rem){#roof .r-press span{padding:.4em .53em}#roof .r-press{padding-bottom:3.4%}}
@media(forced-colors:active){#roof .r-press span{border:2px solid LinkText}}
#roof .r-rail,#roof .r-steps{margin:0;max-width:none;border:0;border-radius:0;box-shadow:none}
#roof .r-rail{padding-top:0;background:linear-gradient(90deg,#251a29,#492837,#281a29);
 border-top:2px solid #150e20}
#roof .r-rail>*{min-width:0;display:flex;align-items:center;position:relative;flex-direction:column;padding:0;
 background:linear-gradient(#e6a960 1px,#7c4042 2px,#7c4042 7px,#190e1b 8px,#190e1b 10px,transparent 11px);
 border:0;border-radius:0;box-shadow:none;margin:0}
#roof .r-rail i{width:11px;height:16px;box-sizing:border-box;border:2px solid #efb35d;
 border-top:0;border-radius:1px 0 8px 8px;transform:rotate(-17deg);margin:5px auto 0;
 box-shadow:0 2px 0 1px #180f22;clip-path:polygon(-45% -25%,70% -25%,70% 56%,145% 56%,145% 135%,-45% 135%)}
#roof .r-rail i::after{content:"";width:6px;height:6px;background:#fcdf8f;border-radius:50%;
 position:absolute;top:-3px;left:-4px;box-shadow:0 0 0 1px #2b1221}
#roof .r-rail canvas{margin:-6px auto 1px;width:min(100%,48px);height:auto;transform-origin:50% 0}
#roof .r-peg{color:inherit;cursor:pointer;appearance:none;touch-action:manipulation;padding-bottom:5px}
#roof .r-peg span{background:#ffdc9e;color:#48212b;white-space:nowrap;
 padding:.13em .41em;border-radius:2px;font:700 .74rem/1.14 var(--mono);box-shadow:0 2px 1px #170b1b;
 transform:rotate(-4deg)}
#roof .r-peg:nth-child(3n) span{transform:rotate(5deg)}
#roof .r-peg:nth-child(-n+4) span{background:#ffd477}
#roof .r-peg:first-child i{border-color:#fff4b3;filter:drop-shadow(0 0 3px #ffbf51)}
#roof .r-peg:first-child::before{content:"";position:absolute;left:10%;top:19px;width:12px;height:16px;
 background:#fff3ac;clip-path:polygon(50% 0,62% 39%,100% 50%,62% 61%,50% 100%,38% 61%,0 50%,38% 39%)}
#roof .r-peg[aria-pressed=true],#roof .r-peg:is(:hover,:focus-visible){
 background-color:#9d563f;box-shadow:inset 0 -3px 0 #ffc95b}
#roof .r-peg[aria-pressed=true] span{background:#fff7d5;transform:rotate(0deg)}
#roof .r-peg:focus-visible,#roof .r-steps button:focus-visible{outline:2px solid white;outline-offset:-2px;z-index:1}
#roof .r-steps{display:flex;align-items:stretch;justify-content:flex-end;flex-wrap:wrap;
 border-top:1px solid #996045;background:#1c1a2d}
#roof .r-steps button{cursor:pointer;justify-content:center;appearance:none;touch-action:manipulation;
 font:bold .82rem/1.08 var(--mono);margin:0;border-radius:0;border:0;padding:.46rem .8rem;
 color:#ffe29c;background:transparent;min-height:44px;box-shadow:none;max-width:100%}
#roof .r-steps :is(.r-inn,.r-take,.r-hang,.r-throw){display:block}
#roof .r-steps .r-throw{position:relative;color:#ffefd5;background:#6b2932;
 border-inline:1px solid #ac594e;padding-inline:.78rem;min-width:4.9em;text-wrap:balance}
#roof .r-throw::after{content:"";position:absolute;top:4px;left:25%;width:50%;height:10px;
 border-top:2px dotted #ffb36b;border-radius:50%;transform:rotate(-8deg)}
#roof .r-steps .r-throw:hover,#roof .r-steps .r-throw:focus-visible{background:#9a393d}
#roof .r-notice,#roof .r-steps .r-origin,#roof .r-throw .r-rest,
#roof .r-steps:has(.r-throw) :is(.r-inn,.r-hang) .r-rest{
 position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
@container (max-width:30rem){
 #roof .r-steps .r-take{padding-inline:.14rem}
 #roof .r-steps:has(.r-throw) .r-take .r-rest{
  position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
}
@container (max-width:21rem){
 #roof .r-steps .r-take .r-rest{
  position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
 #roof .r-steps:has(.r-throw) button{padding-inline:.2rem;min-width:3.6em}
}
#roof .r-steps .r-take{color:#c0ff60;flex:1 1 0;min-width:0;text-wrap:balance}
#roof .r-steps .r-inn[aria-pressed=true],#roof .r-steps .r-dash:first-child{margin-right:auto}
#roof .r-steps .r-hang{color:#c0ff60;margin-right:auto}
#roof .r-steps .r-inn[aria-pressed=true]{color:#edbd91}
#roof .r-steps .r-dash{border-inline:1px solid #634044;background:#38212f;min-width:5.8em}
#roof .r-steps .r-inn:not([aria-pressed=true]){font-size:.76rem}
#roof .r-steps .r-stretch{position:relative}
#roof .r-stretch::before{content:"";position:absolute;bottom:4px;left:10%;width:80%;height:9px;
 border-bottom:2px solid #dc925a;border-radius:50%;border-inline:4px solid #f6c871}
#roof.r-ice .r-stretch::before{border-color:#b2c9ff;box-shadow:0 4px 6px -2px #98afff}
#roof .r-steps button:hover,#roof .r-steps button:focus-visible{background:#67364a;color:#fff7ce}
#roof :is(.r-steps,.r-rail) [hidden]{display:none}
@media(max-width:30rem){#roof .r-steps button{font-size:.76rem;padding:.4rem .55rem}}
@media(prefers-reduced-motion:no-preference){
 #roof .r-rail.r-knock canvas,#roof .r-peg[aria-pressed=true] canvas{animation:r-swing .65s ease-out}
 @keyframes r-swing{25%{transform:rotate(22deg)}60%{transform:rotate(-14deg)}85%{transform:rotate(4deg)}}
}
.y2k #roof :is(.r-rail,.r-steps){filter:grayscale(1) sepia(1) saturate(2.4) hue-rotate(84deg)}
.y2k #roof .r-rail canvas{filter:none}
@media print{#roof.r-window{display:none}}

`;

// Rebuild only the roof's paragraphs, links and forms, in the order the
// page sent them. Text stays text. No ticket goes into the drawing.
function story(blocks,n){
  // Keep the same column as the first server render when the room changes.
  const fragment=document.createElement("div");
  fragment.className="roof-story";
  const add=(parent,name,css,text)=>{
    const el=document.createElement(name);
    if(css)el.className=css;
    if(text!==undefined)el.textContent=text;
    parent.append(el);return el;
  };
  const local=address=>{
    const url=new URL(address,location.href);
    if(url.origin!==location.origin)throw Error("Foreign roof");
    return url;
  };
  for(const block of blocks){
    if(typeof block.text==="string")add(fragment,"p","",block.text);
    else if(block.links){
      const list=add(fragment,"ul","links");
      for(const link of block.links){
        const u=local(link.url);
        // A JSON rendering points to other JSON renderings.
        u.searchParams.delete("format");
        if(document.documentElement.classList.contains("y2k"))u.searchParams.set("theme","2001");
        const path=u.pathname==="/index.json"?"/":u.pathname.replace(/\.json$/,"");
        if(path!=="/"&&!/^\/roof\/\d+$/.test(path))throw Error("Unexpected link");
        add(add(list,"li"),"a","",link.label).href=path+u.search;
      }
    }else if(block.actions){
      const group=add(fragment,"div","acts");
      for(const a of block.actions){
        const path=local(a.url).pathname;
        if(a.method!=="POST"||!path.startsWith("/roof/"+n+"/"))throw Error("Unexpected step");
        const f=add(group,"form","act");
        f.method="post";f.action=path;
        for(const [name,value] of new URLSearchParams(a.body)){
          if(name!=="thing"&&name!=="hand")throw Error("Unexpected field");
          const field=add(f,"input");
          field.type="hidden";field.name=name;field.value=value;
        }
        add(f,"button","",a.action).type="submit";
      }
    }else throw Error("Unexpected block");
  }
  return fragment;
}

// Compare the things actually in sight. If a full shelf hides its oldest
// member, that isn't evidence that someone took it.
function difference(old,fresh,selected){
  const before=id=>old.here.find(t=>t.id===id);
  const after=id=>fresh.here.find(t=>t.id===id);
  // In a deep pile, a newly visible tail can just be the old thirteenth.
  const head=fresh.here.find(t=>!t.its_own);
  const arrived=fresh.here.find(t=>!before(t.id)&&(t.its_own||!old.more||t===head));
  const dented=fresh.here.find(t=>t.dented&&before(t.id)?.dented===false);
  const gone=t=>!after(t.id)&&(t.its_own||!fresh.more&&!t.hung);
  const left=old.here.find(t=>t.id===selected&&gone(t))||old.here.find(gone);
  const a=old.next,b=fresh.next;
  const roll=(a,b)=>Number(!!b?.carpet)-Number(!!a?.carpet);
  const ahead=roll(a,b),behind=roll(old.back,fresh.back);
  const change=a&&b&&(a.key!==b.key||a.id!=null&&b.id!=null&&a.id!==b.id);
  // If the neighbour's own thing has gone, what is revealed underneath
  // might already have been there. Show it uncovered, never a second toss.
  const far=change?(b.bare||!visible(b)||a.id===b.number?"lift":"drop"):b?.dented&&!a?.dented?"dent":null;
  return {arrived,dented,left,far,ahead,behind,former:a,wasBare:old.bare};
}

function signature(d){
  const item=o=>o&&[o.id,o.key,!!o.dented];
  const cloth=s=>s&&[s.carpet,s.pinned];
  return JSON.stringify([cloth(d.back),cloth(d.next),d.here.map(item),item(d.next),d.stripped?.key,!!d.bare,!!d.more,item(d.hand),d.just]);
}

function read(host,data){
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
  const other=links.find(a=>{
    const params=new URL(a.href).searchParams;
    return params.has("hand")&&!params.has("do");
  });
  return {people,carrier,exit,elsewhere:other?Number(other.pathname.split("/").pop()):null};
}

// Roof 1337 has no native thing. Its empty glimpse can supply an
// unused trace key, but only an actual object has an ID here.
const visible=next=>next?.empty||next?.number===1337&&next.id==null?null:next?.key;
function street(el){
  let data=JSON.parse(el.dataset.roof);
  const host=el.closest(".prose")||el.parentElement;
  const initial=read(host,data);
  if(!initial)return;
  let {people,carrier,exit,elsewhere}=initial;
  const n=Number(data.number);
  const r={
    n,seed:data.seed,district:data.district,wide:data.next?.wide===true,
    thrown:data.just==="threw"?data.thrown:null,
    hand:data.hand,bare:data.bare,things:people,index:0,
    nextDent:data.next?.dented,nextKey:visible(data.next),next:data.next,behind:data.back,farSeed:data.next?.seed??0,
    lamp:data.lamp,ice:0,birds:[],arrival:data.just||(n===1?"climb":"cross"),
    returning:data.just==="landed"&&Number(/\/roof\/(\d+)/.exec(document.referrer)?.[1])>n,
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
  canvas.setAttribute("aria-hidden","true");
  if(n===100||n===101)scene.className="r-sky"+n;
  const said=document.createElement("span");
  said.className="r-said";said.setAttribute("role","status");
  // The two targets over the picture are mouse and touch aliases.
  // The links in the text are the keyboard and screen reader controls.
  function target(where,submit=false){
    const a=document.createElement(submit?"button":"a");
    if(submit)a.type="button";
    a.setAttribute("aria-hidden","true");a.tabIndex=-1;a.className="r-press "+where;
    a.append(document.createElement("span"));
    return a;
  }
  const button=target("r-here");
  const notice=document.createElement("span");
  notice.setAttribute("role","status");
  notice.className="r-notice";
  let far,actions,inn,surprise;
  // The hotel keeps a row of coat hooks. The origin is printed in full,
  // even when several guests bring back the same kind of thing.
  const rail=document.createElement("section");
  rail.className="r-rail";rail.setAttribute("aria-label","On the hooks");
  const hung=[];
  function control(name,label){
    const node=document.createElement("button");
    node.type="button";node.className=name;node.textContent=label;
    return node;
  }
  // A direct tap on the disc must never start a crossing underneath it.
  const moon=target("r-moon",true);
  moon.onclick=e=>{
    if(tilt.hidden)play(e,people.findIndex(o=>o.its_own));
    else tilt.click();
  };
  const stamp=control("r-stamp","Stamp");
  const tilt=control("r-tilt","Tilt");
  const waveTo=control("r-wave","Wave");
  const answer=document.createElement("span");
  answer.className="r-notice";answer.setAttribute("role","status");
  waveTo.hidden=tilt.hidden=stamp.hidden=true;
  let company=false,waved=-10,rest,opened=-10,lean=0,tipped=-10,was=0;
  const angle=t=>lerp(was,lean,go(t-tipped,0,.61));
  function sidestep(){
    opened=now();
    lean=.28;
    was=0;tipped=opened+.92;
    tilt.hidden=false;
    tilt.setAttribute("aria-pressed","false");
    moon.classList.add("r-pegged");
  }
  tilt.onclick=()=>{
    if(walk||dash||sending)return;
    was=angle(now());tipped=now();lean=-lean;
    tilt.setAttribute("aria-pressed",String(lean<0));
    wake();
  };
  function companyOf(others){
    company=others;
    if(!others){
      if(document.activeElement===waveTo){
        el.tabIndex=-1;el.focus({preventScroll:true});
      }
      waved=-10;answer.textContent="";
    }
    waveTo.hidden=!others;
    wake();
  }
  waveTo.onclick=()=>{
    if(!company||waveTo.hasAttribute("aria-disabled"))return;
    waveTo.setAttribute("aria-disabled","true");
    document.dispatchEvent(new Event("live:wave"));
    answer.textContent="You wave.";
    clearTimeout(rest);
    rest=setTimeout(()=>{
      waveTo.removeAttribute("aria-disabled");
      if(answer.textContent==="You wave.")answer.textContent="";
    },3100);
  };
  document.addEventListener("live:waved",()=>{
    if(!company||now()-waved<1.55)return;
    waved=now();
    answer.textContent="A window blinks twice.";
    wake();
    // Reduced motion gets one still gleam, then a single redraw.
    setTimeout(()=>{
      if(now()-waved<1.55)return;
      if(answer.textContent==="A window blinks twice.")answer.textContent="";
      if(reduce.matches)wake();
    },1650);
  });
  function arrange(){
    if(n!==1||!rail.isConnected)return;
    // Read the grid that CSS already laid out. Fill only the unused hooks.
    const columns=getComputedStyle(rail).gridTemplateColumns.split(" ").length;
    const total=min(12,columns*max(1,Math.ceil(hung.length/columns)));
    while(rail.childElementCount>total)rail.lastChild.remove();
    while(rail.childElementCount<total){
      const empty=document.createElement("span");
      empty.setAttribute("aria-hidden","true");
      empty.append(document.createElement("i"));rail.append(empty);
    }
  }
  // Shortcuts are handles on the page's real controls. The page supplies
  // every action, the ticket, and which moves are possible on this roof.
  const bar=document.createElement("div");
  bar.className="r-steps";
  const original=(key,id)=>{
    const form=actions.find(f=>new URL(f.action).pathname==="/roof/"+n+"/"+key&&
      (id===undefined||f.elements.namedItem("thing")?.value===String(id)));
    return form?.querySelector('button[type="submit"],button:not([type])');
  };
  const returnBell=control("r-inn","Ring the bell");
  caption(returnBell,returnBell.textContent);
  returnBell.onclick=e=>play(e,inn);
  const take=control("r-take","");
  // Keep the complete name when only the verb fits between the two runs.
  function caption(node,label){
    const tail=document.createElement("span");
    const first=label.split(" ",1)[0];
    // Keep the separator with the verb across the inline boundary.
    // The same text names the control at every width.
    tail.className="r-rest";
    tail.textContent=label.slice(first.length+1);
    node.replaceChildren(first+" ",tail);
  }
  function legs(key,dir,label){
    const source=original(key);
    if(!source)return;
    const button=control("r-dash",label);
    if(dir>0&&r.wide)button.classList.add("r-stretch");
    button.onclick=()=>launch(source,dir);
    bar.append(button);
  }
  function highlight(i,item){
    if(i!==inn)rail.classList.remove("r-knock");
    for(const h of hung)h.peg.setAttribute("aria-pressed",String(h.index===i));
    returnBell.hidden=n!==1||inn<0||!hung.length;
    returnBell.setAttribute("aria-pressed",String(i===inn));
    const source=item&&original("take",item.id);
    take.hidden=!source;
    take.onclick=null;
    if(source){
      caption(take,source.textContent);
      if(!item.its_own&&item.from){
        const origin=document.createElement("span");
        origin.className="r-origin";origin.textContent=" from roof "+item.from;
        take.append(origin);
      }
      take.onclick=()=>source.click();
    }
  }
  function choose(i){
    r.index=i;
    const a=r.things[i];
    highlight(i,a);
    button.hidden=!a?.a;
    if(!button.hidden){
      button.href=a.a.href;
      const v=a.verb;
      button.firstChild.textContent=v[0].toUpperCase()+v.slice(1);
    }
  }
  const laid=/^(?:put|swapped)-(\d+)$/.exec(new URL(location.href).searchParams.get("just"));
  function rig(id){
    inn=people.findIndex(o=>Number(o.id)===1);
    far=target("r-away",!!carrier);
    if(exit&&!carrier)far.href=exit.href;
    far.hidden=!exit;far.firstChild.textContent="Cross →";
    scene.replaceChildren(canvas,button,far,stamp,tilt,waveTo);
    if(n===101)scene.append(moon);
    hung.length=0;rail.replaceChildren();
    bar.replaceChildren();
    if(n===1)hooks();
    shortcuts();
    bindLinks();
    choose(max(0,people.findIndex(o=>o.id===id)));
  }
  function hooks(){
    for(const [index,item] of people.entries()){
      const home=item.from??item.id;
      if(item.its_own||Number(home)===1||!Number.isSafeInteger(home)||home<2||!item.a||hung.length>=12)continue;
      const peg=control("r-peg","");
      peg.title=item.a.textContent+" · From roof "+home;
      peg.setAttribute("aria-label",peg.title);
      const hook=document.createElement("i");
      const token=document.createElement("canvas");
      token.width=178;token.height=170;
      const mini=tools(token.getContext("2d")),art=brush(mini);
      mini.line("M87 9Q80 40 94 103M94 106L87 168","#e5ad68",4);
      mini.at(89,157,1.01,(index%3-1)*.105);
      art.thing(item.key,0,false,0,item.id);
      if(item.dented)art.dent(19,-29);
      mini.pop();
      const tag=document.createElement("span");
      tag.textContent=home;
      peg.append(hook,token,tag);
      token.style.animationDelay=hung.length*.039+"s";
      peg.onclick=e=>{
        if(!item.does){item.a.click();return;}
        play(e,index);
      };
      hung.push({index,peg});
      rail.append(peg);
    }
    rail.style.setProperty("--digits",String(max(1,...hung.map(h=>h.peg.lastChild.textContent.length))));
    arrange();
  }
  function shortcuts(){
    actions=[...host.querySelectorAll("form")].filter(f=>{
      const url=new URL(f.action);
      return f.method==="post"&&url.origin===location.origin;
    });
    const pin=original("stamp");
    stamp.hidden=!pin;
    stamp.onclick=pin?()=>{if(!walk&&!dash&&!sending)pin.click();}:null;
    legs("runback",-1,"← Run back");
    if(n===1&&data.hand){
      const source=original("put");
      if(source){
        const hang=control("r-hang",source.textContent.replace(/^Put (.+) down$/, "Hang $1"));
        caption(hang,hang.textContent);
        hang.onclick=()=>source.click();
        bar.append(hang);
      }
    }
    bar.append(returnBell,take);
    const pitch=data.hand&&original("throw");
    if(pitch){
      const fling=control("r-throw","");
      caption(fling,pitch.textContent);
      fling.title=pitch.textContent;
      fling.onclick=()=>launch(pitch,0);
      bar.append(fling);
      // Keep the printed form immediate when the picture is out of sight.
      pitch.addEventListener("click",e=>{
        if(dash||sending){e.preventDefault();return;}
        if(!plain(e)||reduce.matches||!active||document.hidden)return;
        e.preventDefault();launch(pitch,0);
      });
    }
    legs("run",1,"Run →");
  }
  function bindLinks(){
    for(const [i,item] of r.things.entries()){
      if(!item.a)continue;
      item.a.addEventListener("click",e=>play(e,i));
      item.a.addEventListener("focus",()=>{show(i);button.classList.add("aim");});
      item.a.addEventListener("blur",()=>button.classList.remove("aim"));
      item.a.addEventListener("pointerenter",()=>show(i));
    }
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
  }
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
    applyWaiting();
    if(sending&&scene.classList.contains("r-go"))return;
    const t=now(),quiet=reduce.matches;
    el.classList.toggle("r-ice",r.ice>0);
    const sec=quiet?6:min(5,t-zero);
    const life=quiet?(staticPose ? .46 : 20):t-played;
    const w=walk;
    const step=w?go(t-w.start,0,.43):0;
    const charge=w?ramp(min(t,w.depart)-w.start,.45,1.23):0;
    const since=w?t-w.depart:-1;
    const flight=go(since,.16,1.16);
    const room=L.h-(L.y+L.Y)/2-L.sag-17;
    const dip=min(room,(r.hand?.tags?.includes("heavy")?62:35)+61*charge);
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
    const progress=dash?sat((t-dash.at)/dash.span):0;
    const kick=dash?.dir===0?progress:0;
    if(kick>=.52&&!dash.kicked){dash.kicked=true;sound.pluck(.92);}
    if(progress===1){finish(dash);return;}
    g.setTransform(canvas.width/L.w,0,0,canvas.height/L.h,0,0);
    g.lineJoin=g.lineCap="round";
    g.fillStyle="#131832";g.fillRect(0,0,L.w,L.h);
    if(surprise){
      surprise.age=t-surprise.start;
      const {age,arrived,left,dented,far}=surprise;
      const at=arrived? .62:far==="drop"? .66:.20;
      if(!quiet&&active&&!document.hidden&&!surprise.rang&&age>=at){
        surprise.rang=true;
        if(age-at<.13){
          if(arrived||left)sound.pluck(.65);
          else if(dented||far)sound.hit(dented?.key||r.nextKey,!dented);
        }
      }
      if(age>=2||quiet)surprise=null;
    }
    const reveal=opened<0?0:quiet?1:go(t-opened,.04,1.15);
    const turn=quiet?lean:angle(t)+.12*jump((t-tipped)/1.4)*sin(13*(t-tipped))*reveal;
    paint(L,r,{company,wide:r.wide,greeting:t-waved,reveal,turn,surprise,kick,sprint:dash?dash.dir*progress:0,sec,life,blast,dip:load*dip,wave,back,echo,hit,flight,charge,step,pulses,smoke,paused:quiet});
    // Idle after a few seconds. No perpetual animation or sound loop.
    if(!quiet&&active&&!document.hidden&&(t<until||w||dash))schedule();
  }
  function schedule(){
    if(!frame)frame=requestAnimationFrame(()=>{frame=0;draw();});
  }
  function resize(){
    const width=el.clientWidth||host.clientWidth||646;
    const w=round(lerp(690,900,sat((width-300)/320)));
    const h=round(lerp(570,488,sat((width-300)/320)));
    const d=min(2.5,max(1,devicePixelRatio||1)*width/w);
    L=layout(w,h,r);arrange();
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
    const changed=r.index!==i;
    if(n===101&&people[i].its_own)sidestep();
    choose(i);
    if(reduce.matches)staticPose=changed||!staticPose;
    else{
      const stamp=now();
      pulse=pulse.slice(-11).concat(stamp);
      beats=beats.filter(b=>stamp-b<=1.5).slice(-7).concat(stamp);
      if(behind.length&&(replyAt===Infinity||stamp>replyAt+2)){
        replyAt=stamp+.38;until=max(until,stamp+2.5);
      }
    }
    if(n===1&&i===inn&&!reduce.matches){
      rail.classList.remove("r-knock");
      void rail.offsetWidth;
      rail.classList.add("r-knock");
    }
    if(n===100)until=max(until,now()+3.12);
    surprise=null;played=now();sound.hit(r.things[i].key,false);
    wake();
  }
  let revealTimer;
  function play(e,i){
    const a=r.things[i];
    if(!plain(e)||!a||!a.does)return;
    e.preventDefault();
    if(walk||dash||sending)return;
    sound.arm();
    knock(i);
    clearTimeout(revealTimer);
    if(n===101&&a.its_own&&!reduce.matches){
      said.style.visibility="hidden";
      revealTimer=setTimeout(()=>{said.style.visibility="";},860);
    }else said.style.visibility="";
    said.textContent=a.does;
    const bounds=el.getBoundingClientRect();
    if(bounds.bottom<32||bounds.top>innerHeight)el.scrollIntoView({block:"center"});
  }
  function show(i){
    if(!walk&&!dash&&r.index!==i){choose(i);said.textContent="";beats=[];pulse=[];staticPose=false;wake();}
  }
  button.onclick=e=>play(e,r.index);
  // Carriers cross by the form already printed on this page. A GET
  // here would strand the object on the roof just left behind.
  let sending=false,dash=null;
  // A signed direction for a run, zero for a kick. The cut between
  // launch and landing is a single normal form submission.
  function launch(source,dir){
    if(sending||dash||walk&&walk.depart!==Infinity)return;
    surprise=null;walk=null;
    const move=dash={source,dir,at:now(),span:dir? .58:.82};
    if(reduce.matches||!active||document.hidden){finish(move);return;}
    scene.classList.add("r-go");
    setTimeout(()=>finish(move),move.span*1000+80);
    sound.arm();
    if(dir)sound.pluck(.32);
    wake();
  }
  function finish(move){
    if(dash!==move)return;
    dash=null;
    sending=true;
    if(move.dir)move.source.click();
    else if(move.source.form.requestSubmit)move.source.form.requestSubmit(move.source);
    else move.source.form.submit();
    setTimeout(()=>{sending=false;reset();},1500);
  }
  function send(){
    if(sending)return;
    sending=true;
    if(carrier.requestSubmit)carrier.requestSubmit(exit);
    else carrier.submit();
    setTimeout(()=>{sending=false;applyWaiting();},2600);
  }
  function reset(){
    dash=null;walk=null;scene.classList.remove("r-go");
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
    if(reduce.matches||walk||dash||sending)return;
    surprise=null;walk={start:now(),depart:Infinity,plucked:false};
    sound.arm();wake();
  }
  function release(e){
    if(dash||sending){e.preventDefault();return;}
    if(carrier&&(reduce.matches||!plain(e))){
      if(walk)reset();
      if(e.currentTarget===far&&!e.defaultPrevented){e.preventDefault();send();}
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
  window.addEventListener("pointerup",()=>{
    if(!walk)return;
    const w=walk;setTimeout(()=>{if(walk===w)drop();},350);
  });
  window.addEventListener("blur",drop);
  window.addEventListener("keydown",e=>{if((walk||dash)&&e.key==="Escape")reset();});
  host.addEventListener("submit",e=>{
    if(!e.defaultPrevented&&(walk||dash))reset();
  });
  window.addEventListener("pagehide",()=>{
    companyOf(false);away=true;reading?.abort();waiting=null;dirty=false;
    walk=null;dash=null;cancelAnimationFrame(frame);frame=0;
  });
  window.addEventListener("pageshow",e=>{if(e.persisted){away=false;sending=false;reset();if(Date.now()>wetUntil)r.ice=0;}});
  document.addEventListener("visibilitychange",()=>{if(!document.hidden)wake();});
  document.addEventListener("live:here",e=>{
    companyOf(e.detail?.n>0);
    const ys=e.detail?.ys;
    if(!Array.isArray(ys)||!company){r.birds=[];return;}
    const flock=ys.filter(y=>Number.isFinite(y)&&y>=0&&y<=1).slice(0,10).sort((a,b)=>a-b);
    r.birds=flock.map((y,i)=>lerp(y,(i+.5)/flock.length,min(1,.16*flock.length)));
    wake();
  });
  document.addEventListener("live:disconnect",()=>{r.birds=[];companyOf(false);});
  document.addEventListener("live:ice",e=>ice(e.detail?.ages));
  reduce.addEventListener("change",()=>{
    if(reduce.matches)surprise=null;
    if(reduce.matches&&dash)finish(dash);
    if(reduce.matches&&walk){
      if(walk.depart!==Infinity)goOn(walk);else reset();
    }
    behind=[];beats=[];pulse=[];staticPose=false;zero=now()-6;wake();
  });
  // Make a second reading in place. Keep the wire, canvas, keyboard
  // position and the two knocks from further down the street.
  function refresh({roof:q,blocks}){
    if(!q||q.unread||q.number!==n||q.seed!==r.seed||!Array.isArray(q.here)||
        q.next?.number!==data.next?.number||typeof q.bare!=="boolean"||
        !Array.isArray(blocks)||!blocks.length)return;
    if((q.elsewhere?.number??null)===elsewhere&&signature(data)===signature(q))return;
    const words=story(blocks,n);
    const fresh=read(words,q);
    if(!fresh||fresh.people.some(o=>!o.key||!o.a)||
       q.here.some(t=>!Number.isSafeInteger(t.id)||typeof t.dented!=="boolean"))return;
    const current=people[r.index]?.id;
    const change=difference(data,q,current);
    const chosen=change.arrived||change.dented;
    const focused=document.activeElement;
    const inside=host.contains(focused);
    const keep=inside||bar.matches(":hover")||button.matches(":hover");
    const pick=keep&&fresh.people.some(t=>t.id===current)?current:chosen?.id??current;
    const identity=a=>a.form?[a.form.action,a.form.elements.namedItem("thing")?.value]:
      [a.href||a.className,a.getAttribute("aria-label")||a.textContent];
    const focusKey=inside&&JSON.stringify(identity(focused));
    const was=inside?focused.getBoundingClientRect().top:0;

    // Match the compact HTML snapshot without copying any action URLs.
    const {here,bare,more,just,hand,next,back,stripped}=q;
    data={...data,here:here.map(({id,from,key,verb,dented,its_own,hung,does})=>
      ({id,from,key,verb,dented,its_own,hung,does})),bare,more,just,lost:q.lost,thrown:null,
      hand:hand&&{id:hand.id,key:hand.key,tags:hand.tags},
      back:back&&{number:back.number,wide:back.wide,carpet:back.carpet,pinned:back.pinned},
      next:next&&{number:next.number,id:next.id,dented:next.dented,key:next.key,seed:next.seed,wide:next.wide,empty:next.empty,carpet:next.carpet,pinned:next.pinned},
      stripped:stripped&&{key:stripped.key,verb:stripped.verb,does:stripped.does}};
    el.dataset.roof=JSON.stringify(data);
    while(el.nextSibling)el.nextSibling.remove();
    host.append(words);
    ({carrier,exit,people,elsewhere}=fresh);
    Object.assign(r,{things:people,arrival:"",hand,bare,lost:null,thrown:null,
      nextKey:visible(next),next:data.next,behind:data.back,nextDent:next?.dented});
    zero=now()-6;played=-99;pulse=[];staticPose=false;
    said.textContent="";
    rig(pick);
    if(inside&&document.activeElement!==focused){
      const target=[...host.querySelectorAll("a[href],button:not([hidden])")]
        .find(a=>JSON.stringify(identity(a))===focusKey);
      if(!target)el.tabIndex=-1;
      (target||el).focus({preventScroll:true});
      if(target&&was>=0&&was<innerHeight){
        const dy=target.getBoundingClientRect().top-was;
        if(dy)scrollBy(0,dy);
      }
    }
    // Announce the new close-up in the words of the page. A ping
    // alone says nothing about who came or what they did.
    notice.textContent=chosen?.revealed||(change.left?q.stripped?.revealed||q.here[0]?.revealed||"":
      change.far?next.distant:change.ahead||change.behind?
        (change.ahead?next.carpet:back.carpet)?"The carpet lies flat.":"The carpet curls back.":"");
    surprise=null;
    if(!reduce.matches&&active&&!document.hidden){
      surprise={...change,previous:current,floor:r.floor,start:now()};
    }
    wake();
  }

  // One reader at a time. An event during a read requests one fresher
  // answer. Never replay a superseded snapshot or interrupt a step.
  let reading=null,dirty=false,waiting=null,away=false;
  function applyWaiting(){
    if(!waiting||walk||dash||sending||away)return;
    const answer=waiting;waiting=null;
    try{refresh(answer);}catch{}
  }
  async function listen(){
    if(reading||away||!dirty)return;
    dirty=false;
    const request=reading=new AbortController();
    const timeout=setTimeout(()=>request.abort(),10000);
    try{
      const url=location.pathname.replace(/\/+$/,"")+".json"+location.search;
      const res=await fetch(url,{cache:"no-store",signal:request.signal,redirect:"error"});
      if(!res.ok)return;
      const answer=await res.json();
      if(!dirty&&!request.signal.aborted){waiting=answer;applyWaiting();}
    }catch{}finally{
      clearTimeout(timeout);reading=null;
      if(dirty)listen();
    }
  }
  document.addEventListener("live:roof",e=>{
    const ns=e.detail?.ns;
    if(away||!Array.isArray(ns)||!(ns.includes(n)||data.next&&ns.includes(n+1)))return;
    dirty=true;waiting=null;listen();
  });

  rig(people.find(o=>laid?String(o.id)===laid[1]:data.just==="dented"&&o.dented)?.id);
  // Only decorate the page after a complete first paint.
  resize();
  document.head.append(style);
  el.replaceChildren(scene);
  if(n===1)el.append(rail);
  if(bar.querySelector("button:not([hidden])"))el.append(bar);
  el.append(said,notice,answer);
  el.classList.add("r-window");arrange();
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
        if(!seen && r.arrival && !reduce.matches && !walk && !dash && played<0){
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
if(mount){
  try{street(mount);}
  finally{if(!mount.classList.contains("r-window"))mount.remove();}
}
