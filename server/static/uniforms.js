// NeoRealX Bingo ユニフォーム27種(デザインシステム「ユニフォーム」と同じ定義)
const UNIFORMS=[{"pattern": "solid", "base": "#d7263d", "accent": "#d7263d", "ink": "#ffffff", "trim": "#ffffff"}, {"pattern": "stripes", "base": "#d7263d", "accent": "#14213d", "ink": "#ffd23f", "trim": "#ffd23f"}, {"pattern": "stripes", "base": "#7cc6f2", "accent": "#ffffff", "ink": "#14213d", "trim": "#14213d"}, {"pattern": "hoops", "base": "#1f8a4c", "accent": "#ffffff", "ink": "#111111", "trim": "#ffffff"}, {"pattern": "solid", "base": "#ffd23f", "accent": "#ffd23f", "ink": "#14213d", "trim": "#14213d"}, {"pattern": "halves", "base": "#ffffff", "accent": "#111111", "ink": "#d7263d", "trim": "#d7263d"}, {"pattern": "sash", "base": "#ffffff", "accent": "#d7263d", "ink": "#111111", "trim": "#d7263d"}, {"pattern": "center", "base": "#f28c28", "accent": "#111111", "ink": "#ffffff", "trim": "#111111"}, {"pattern": "sleeves", "base": "#ffffff", "accent": "#d7263d", "ink": "#d7263d", "trim": "#d7263d"}, {"pattern": "chevron", "base": "#14213d", "accent": "#ffd23f", "ink": "#ffffff", "trim": "#ffd23f"}, {"pattern": "pin", "base": "#111111", "accent": "#c9a227", "ink": "#c9a227", "trim": "#c9a227"}, {"pattern": "solid", "base": "#7cc6f2", "accent": "#7cc6f2", "ink": "#ffffff", "trim": "#14213d"}, {"pattern": "stripes", "base": "#ffd23f", "accent": "#111111", "ink": "#ffffff", "trim": "#111111"}, {"pattern": "hoops", "base": "#d7263d", "accent": "#ffd23f", "ink": "#14213d", "trim": "#14213d"}, {"pattern": "solid", "base": "#6a3fb5", "accent": "#6a3fb5", "ink": "#ffffff", "trim": "#ffffff"}, {"pattern": "halves", "base": "#1e4fd8", "accent": "#d7263d", "ink": "#ffffff", "trim": "#ffffff"}, {"pattern": "sash", "base": "#111111", "accent": "#c9a227", "ink": "#ffffff", "trim": "#c9a227"}, {"pattern": "stripes", "base": "#1f8a4c", "accent": "#111111", "ink": "#ffffff", "trim": "#ffffff"}, {"pattern": "solid", "base": "#f06292", "accent": "#f06292", "ink": "#14213d", "trim": "#14213d"}, {"pattern": "sleeves", "base": "#d9d9d9", "accent": "#14213d", "ink": "#14213d", "trim": "#14213d"}, {"pattern": "chevron", "base": "#ffffff", "accent": "#d7263d", "ink": "#14213d", "trim": "#d7263d"}, {"pattern": "pin", "base": "#ffffff", "accent": "#14213d", "ink": "#14213d", "trim": "#14213d"}, {"pattern": "center", "base": "#ffffff", "accent": "#1f8a4c", "ink": "#1f8a4c", "trim": "#1f8a4c"}, {"pattern": "hoops", "base": "#14213d", "accent": "#ffffff", "ink": "#d7263d", "trim": "#d7263d"}, {"pattern": "solid", "base": "#f28c28", "accent": "#f28c28", "ink": "#14213d", "trim": "#14213d"}, {"pattern": "sash", "base": "#ffd23f", "accent": "#111111", "ink": "#111111", "trim": "#111111"}, {"pattern": "stripes", "base": "#7a1f3d", "accent": "#7cc6f2", "ink": "#ffffff", "trim": "#7cc6f2"}];
const J_BODY=[[128, 20], [86, 26], [6, 82], [34, 152], [64, 130], [64, 322], [272, 322], [272, 130], [302, 152], [330, 82], [250, 26], [208, 20]], J_CUFF=[[330, 82], [302, 152], [290, 146], [317, 76]], J_SLV=[[250, 26], [330, 82], [302, 152], [272, 130], [272, 60]];
function jersey(index,number,uid){
  const u=UNIFORMS[(index-1+UNIFORMS.length)%UNIFORMS.length]; uid=uid||('u'+Math.random().toString(36).slice(2,8));
  const pts=a=>a.map(p=>p.join(',')).join(' '), mir=a=>a.map(([x,y])=>[336-x,y]);
  const lum=h=>{const c=[1,3,5].map(i=>parseInt(h.substr(i,2),16)/255);return .2126*c[0]+.7152*c[1]+.0722*c[2]};
  const r=(x,y,w,h)=>`<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${u.accent}"/>`;
  let pat='';
  switch(u.pattern){
    case 'stripes': for(let x=51;x<300;x+=52) pat+=r(x,0,26,340); break;
    case 'pin': for(let x=70;x<272;x+=22) pat+=r(x,0,5,340); break;
    case 'hoops': for(let y=60;y<330;y+=48) pat+=r(0,y,336,24); break;
    case 'sash': pat=`<polygon points="40,40 90,40 300,330 250,330" fill="${u.accent}"/>`; break;
    case 'halves': pat=r(168,0,168,340); break;
    case 'center': pat=r(140,0,56,340); break;
    case 'sleeves': pat=`<polygon points="${pts(J_SLV)}" fill="${u.accent}"/><polygon points="${pts(mir(J_SLV))}" fill="${u.accent}"/>`+r(64,130,16,200)+r(256,130,16,200); break;
    case 'chevron': pat=`<polygon points="0,60 168,150 336,60 336,100 168,190 0,100" fill="${u.accent}"/>`; break;
  }
  const st=`fill="${u.ink}" stroke="${u.base}" stroke-width="10" paint-order="stroke" stroke-linejoin="round"`;
  let s=`<svg viewBox="-12 0 360 340" xmlns="http://www.w3.org/2000/svg"><defs><clipPath id="c${uid}"><polygon id="b${uid}" points="${pts(J_BODY)}"/></clipPath><path id="a${uid}" d="M76 118 Q168 66 260 118"/></defs>`;
  if(lum(u.base)<.2) s+=`<use href="#b${uid}" fill="none" stroke="#fff" stroke-width="18" stroke-linejoin="round"/>`;
  s+=`<use href="#b${uid}" fill="${u.base}" stroke="${u.base}" stroke-width="10" stroke-linejoin="round"/><g clip-path="url(#c${uid})">${pat}</g>`;
  for(const c of [J_CUFF,mir(J_CUFF)]) s+=`<polygon points="${pts(c)}" fill="${u.trim}" stroke="${u.trim}" stroke-width="6" stroke-linejoin="round"/>`;
  s+=`<path d="M124 19 Q168 42 212 19" fill="none" stroke="${u.trim}" stroke-width="12" stroke-linecap="round"/>`;
  s+=`<text font-family="'Noto Sans JP','Hiragino Sans',sans-serif" font-style="normal" font-weight="900" font-size="25" letter-spacing="2" text-anchor="middle" ${st}><textPath href="#a${uid}" startOffset="50%">NeoRealX</textPath></text>`;
  if(number!=null) s+=`<text x="168" y="238" text-anchor="middle" font-family="'Noto Sans JP','Hiragino Sans',sans-serif" font-style="normal" font-weight="900" font-size="150" letter-spacing="-4" ${st}>${number}</text>`;
  return s+'</svg>';
}
