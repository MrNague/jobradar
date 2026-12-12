//! The look of the interface (CSS) and its small amount of browser script (JS).
//!
//! Both are plain text constants: the server sends them inside every page, so
//! the app needs no other files and loads nothing from the internet.

pub const CSS: &str = r#"
:root{--bg:#07070f;--panel:rgba(255,255,255,.045);--line:rgba(255,255,255,.09);--text:#ececf8;--muted:#9a9ab8;
--brand:#6d6df7;--violet:#a855f7;--cyan:#22d3ee;--good:#34d399;--maybe:#fbbf24;--low:#f87171;
--mono:ui-monospace,'Cascadia Code','SF Mono',Consolas,monospace;--sans:ui-sans-serif,system-ui,'Segoe UI',Roboto,sans-serif}
*{box-sizing:border-box}
html{color-scheme:dark}
body{margin:0;min-height:100vh;font-family:var(--sans);color:var(--text);line-height:1.55;background:var(--bg);
background-image:radial-gradient(900px 500px at 8% -10%,rgba(109,109,247,.22),transparent 60%),
radial-gradient(700px 500px at 100% 110%,rgba(168,85,247,.16),transparent 60%),
linear-gradient(rgba(255,255,255,.025) 1px,transparent 1px),linear-gradient(90deg,rgba(255,255,255,.025) 1px,transparent 1px);
background-size:auto,auto,44px 44px,44px 44px;background-attachment:fixed}
a{color:#a5b4fc;text-decoration:none}a:hover{color:#fff}
:focus-visible{outline:2px solid var(--cyan);outline-offset:2px;border-radius:6px}
.app{display:grid;grid-template-columns:268px minmax(0,1fr);min-height:100vh}
.side{position:sticky;top:0;height:100vh;padding:22px 18px;display:flex;flex-direction:column;gap:22px;
background:rgba(8,8,18,.82);backdrop-filter:blur(14px);border-right:1px solid var(--line)}
.logo{display:flex;align-items:center;gap:11px;font-weight:700;font-size:1.15rem;letter-spacing:.2px;color:#fff}
.logo i{width:30px;height:30px;border-radius:50%;border:1px solid rgba(34,211,238,.55);flex:none;
background:conic-gradient(from 0deg,transparent 0 62%,rgba(34,211,238,.9));animation:spin 4s linear infinite;
box-shadow:0 0 18px rgba(34,211,238,.35)}
.new{display:block;text-align:center;padding:10px 14px;border-radius:12px;font-weight:600;color:#fff;
background:linear-gradient(135deg,var(--brand),var(--violet));box-shadow:0 8px 28px rgba(109,109,247,.35)}
.new:hover{filter:brightness(1.12)}
.steps{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:4px;position:relative}
.steps li{position:relative}
.step{display:flex;align-items:center;gap:12px;padding:9px 10px;border-radius:12px;color:var(--muted);font-weight:500}
.step b{width:26px;height:26px;border-radius:50%;display:grid;place-items:center;font:600 .78rem var(--mono);
border:1px solid var(--line);background:rgba(255,255,255,.03);flex:none}
a.step:hover{background:var(--panel);color:#fff}
.step.done{color:#d9d9ee}.step.done b{background:rgba(52,211,153,.14);border-color:rgba(52,211,153,.5);color:var(--good)}
.step.on{color:#fff;background:linear-gradient(90deg,rgba(109,109,247,.24),transparent)}
.step.on b{background:linear-gradient(135deg,var(--brand),var(--violet));border-color:transparent;color:#fff;box-shadow:0 0 16px rgba(109,109,247,.7)}
.step.off{opacity:.45}
.privacy{margin-top:auto;font-size:.8rem;color:var(--muted);border-top:1px solid var(--line);padding-top:14px}
.main{padding:42px clamp(18px,4vw,56px) 70px;max-width:1120px;width:100%}
h1{font-size:clamp(1.8rem,4vw,2.7rem);line-height:1.12;margin:.2em 0 .35em;letter-spacing:-.02em}
h2{font-size:1.25rem;margin:1.6em 0 .6em}
h3{margin:0;font-size:1.05rem}
.grad{background:linear-gradient(100deg,#fff,#a5b4fc 45%,var(--cyan));-webkit-background-clip:text;background-clip:text;color:transparent}
.lead{color:var(--muted);font-size:1.08rem;max-width:46rem;margin:0 0 1.6rem}
.eyebrow{font:600 .75rem var(--mono);letter-spacing:.16em;text-transform:uppercase;color:var(--cyan)}
.card{background:var(--panel);border:1px solid var(--line);border-radius:18px;padding:20px 22px;backdrop-filter:blur(8px)}
.grid2{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:18px}
label,.lab{display:block;font-weight:600;margin:0 0 8px}
.hint{color:var(--muted);font-size:.88rem;font-weight:400}
textarea,input[type=text]{width:100%;font:inherit;color:var(--text);background:rgba(5,5,12,.7);border:1px solid var(--line);
border-radius:12px;padding:12px 14px;resize:vertical;min-height:46px}
textarea:focus,input[type=text]:focus{outline:none;border-color:var(--brand);box-shadow:0 0 0 3px rgba(109,109,247,.28)}
.drop{display:grid;place-items:center;text-align:center;gap:6px;padding:26px 16px;margin-bottom:12px;cursor:pointer;
border:1.5px dashed rgba(165,180,252,.45);border-radius:16px;background:rgba(109,109,247,.06);transition:.2s}
.drop:hover,.drop.over{border-color:var(--cyan);background:rgba(34,211,238,.08);box-shadow:0 0 30px rgba(34,211,238,.15)}
.drop input{position:absolute;width:1px;height:1px;opacity:0}
.drop strong{font-size:1.02rem}
.status{font-size:.88rem;color:var(--good);min-height:1.3em;margin:6px 0}.status.bad{color:var(--low)}
.btn{display:inline-flex;align-items:center;gap:8px;font:600 1rem var(--sans);color:#fff;cursor:pointer;border:0;
padding:12px 22px;border-radius:13px;background:linear-gradient(135deg,var(--brand),var(--violet));
box-shadow:0 10px 30px rgba(109,109,247,.38);transition:transform .15s,filter .15s}
.btn:hover{transform:translateY(-1px);filter:brightness(1.1);color:#fff}
.btn.ghost{background:var(--panel);border:1px solid var(--line);box-shadow:none;color:#dcdcf5}
.btn.small{padding:8px 14px;font-size:.9rem;border-radius:10px}
.row{display:flex;gap:12px;flex-wrap:wrap;align-items:center}
.chips{display:flex;flex-wrap:wrap;gap:7px;margin:8px 0}
.chip{font:500 .8rem var(--mono);padding:3px 10px;border-radius:999px;border:1px solid var(--line);background:rgba(255,255,255,.04);color:#cfcfea}
button.chip{cursor:pointer;font-family:var(--sans);font-size:.85rem}button.chip:hover{border-color:var(--cyan);color:#fff}
.chip.ok{border-color:rgba(52,211,153,.5);color:var(--good);background:rgba(52,211,153,.08)}
.chip.gap{border-style:dashed;color:var(--muted)}
.chip.warn{border-color:rgba(251,191,36,.5);color:var(--maybe);background:rgba(251,191,36,.08)}
.badge{font:600 .72rem var(--mono);letter-spacing:.06em;text-transform:uppercase;padding:3px 9px;border-radius:999px;border:1px solid}
.badge.good{color:var(--good);border-color:rgba(52,211,153,.5)}.badge.maybe{color:var(--maybe);border-color:rgba(251,191,36,.5)}
.badge.poor{color:var(--low);border-color:rgba(248,113,113,.5)}.badge.live{color:var(--cyan);border-color:rgba(34,211,238,.5)}
.err,.notice{border-radius:14px;padding:12px 16px;margin:0 0 18px}
.err{background:rgba(248,113,113,.1);border:1px solid rgba(248,113,113,.4);color:#fecaca}
.notice{background:rgba(251,191,36,.09);border:1px solid rgba(251,191,36,.35);color:#fde68a}
.ask{display:flex;gap:22px;align-items:center;justify-content:space-between;flex-wrap:wrap;margin:26px 0;
background:linear-gradient(120deg,rgba(109,109,247,.2),rgba(34,211,238,.1));border-color:rgba(165,180,252,.35);
box-shadow:0 0 50px rgba(109,109,247,.16)}
.ask h2{margin:0 0 4px}.ask p{margin:0;color:#c9c9e6}
.list{display:flex;flex-direction:column;gap:12px}
.job{display:flex;gap:18px;align-items:center;animation:rise .5s both;animation-delay:calc(var(--i,0)*45ms);transition:.2s}
.job:hover{border-color:rgba(165,180,252,.5);transform:translateY(-2px);box-shadow:0 14px 40px rgba(0,0,0,.4),0 0 30px rgba(109,109,247,.14)}
.job .body{flex:1;min-width:0}.job .meta{color:var(--muted);font-size:.92rem}
.ring{--c:var(--good);--p:0;width:68px;height:68px;border-radius:50%;display:grid;place-items:center;flex:none;position:relative;
background:conic-gradient(var(--c) calc(var(--p)*1%),rgba(255,255,255,.09) 0);box-shadow:0 0 22px color-mix(in srgb,var(--c) 30%,transparent)}
.ring::before{content:'';position:absolute;inset:6px;border-radius:50%;background:#0b0b18}
.ring b{position:relative;font:700 1.05rem var(--mono)}
.ring.mid{--c:var(--maybe)}.ring.low{--c:var(--low)}.ring.big{width:120px;height:120px}.ring.big::before{inset:9px}.ring.big b{font-size:1.9rem}
.steps-help{counter-reset:h;list-style:none;padding:0;margin:0 0 18px;display:grid;gap:10px}
.steps-help li{counter-increment:h;display:flex;gap:12px;align-items:flex-start}
.steps-help li::before{content:counter(h);flex:none;width:26px;height:26px;border-radius:50%;display:grid;place-items:center;
font:600 .8rem var(--mono);background:rgba(34,211,238,.12);color:var(--cyan);border:1px solid rgba(34,211,238,.4)}
.checks{list-style:none;margin:0;padding:0;display:grid;gap:8px}
.checks li{display:flex;gap:10px}.checks .y{color:var(--good)}.checks .n{color:var(--low)}
pre.letter,.mono{white-space:pre-wrap;font:.95rem/1.65 var(--sans);background:rgba(5,5,12,.7);border:1px solid var(--line);border-radius:14px;padding:18px}
details summary{cursor:pointer;color:var(--muted)}
.field{margin-bottom:16px}
.overlay{position:fixed;inset:0;z-index:50;display:none;place-items:center;text-align:center;background:rgba(5,5,12,.88);backdrop-filter:blur(10px)}
.overlay.on{display:grid}
.radar{width:210px;height:210px;border-radius:50%;margin:0 auto 22px;position:relative;border:1px solid rgba(34,211,238,.5);
background:repeating-radial-gradient(circle,transparent 0 33px,rgba(34,211,238,.28) 34px 35px)}
.radar::before{content:'';position:absolute;inset:0;border-radius:50%;background:conic-gradient(from 0deg,transparent 0 70%,rgba(34,211,238,.75));animation:spin 2.2s linear infinite}
.radar::after{content:'';position:absolute;width:9px;height:9px;border-radius:50%;background:var(--cyan);top:48px;left:140px;box-shadow:0 0 14px var(--cyan);animation:blip 2.2s ease-in-out infinite}
@keyframes spin{to{transform:rotate(360deg)}}
@keyframes rise{from{opacity:0;transform:translateY(14px)}to{opacity:1;transform:none}}
@keyframes blip{0%,100%{opacity:.15}50%{opacity:1}}
@media (max-width:860px){.app{grid-template-columns:1fr}.side{position:static;height:auto;flex-direction:row;flex-wrap:wrap;align-items:center;padding:14px}
.steps{flex-direction:row;flex-wrap:wrap}.step span{display:none}.step.on span{display:inline}.privacy{display:none}
.grid2{grid-template-columns:1fr}.job{flex-wrap:wrap}.main{padding-top:24px}}
@media (prefers-reduced-motion:reduce){*{animation:none!important;transition:none!important}}
"#;

pub const JS: &str = r##"
(function(){
  function $(s){return document.querySelector(s);}
  var drop=$('#drop'), file=$('#cvfile'), area=$('#cvtext'), status=$('#cvstatus');
  function say(text,bad){ if(status){ status.textContent=text; status.className='status'+(bad?' bad':''); } }
  function upload(f){
    if(!f||!area){return;}
    if(f.size>5000000){ say('This file is larger than 5 MB.',true); return; }
    say('Reading '+f.name+' ...');
    var reader=new FileReader();
    reader.onload=function(){
      var b64=String(reader.result).split(',')[1]||'';
      fetch('/cv-extract',{method:'POST',headers:{'content-type':'application/json'},
        body:JSON.stringify({filename:f.name,data_base64:b64})})
      .then(function(res){return res.json().then(function(j){return {ok:res.ok,j:j};});})
      .then(function(o){
        if(o.ok){ area.value=o.j.text; say('Read '+o.j.text.length+' characters from '+f.name+'. Check the text below.'); }
        else { say(o.j.error||'This file could not be read.',true); }
      })
      .catch(function(){ say('JobRadar could not be reached.',true); });
    };
    reader.readAsDataURL(f);
  }
  if(file){ file.addEventListener('change',function(){ upload(file.files[0]); }); }
  if(drop){
    drop.addEventListener('dragover',function(e){e.preventDefault();drop.classList.add('over');});
    drop.addEventListener('dragleave',function(){drop.classList.remove('over');});
    drop.addEventListener('drop',function(e){e.preventDefault();drop.classList.remove('over');upload(e.dataTransfer.files[0]);});
  }
  document.querySelectorAll('[data-fill]').forEach(function(b){
    b.addEventListener('click',function(){ var t=$('#'+b.getAttribute('data-into')); if(t){t.value=b.getAttribute('data-fill');t.focus();} });
  });
  document.querySelectorAll('form[data-busy]').forEach(function(f){
    f.addEventListener('submit',function(){
      var o=$('#overlay'); if(!o){return;}
      $('#overlay-text').textContent=f.getAttribute('data-busy'); o.classList.add('on');
    });
  });
  document.querySelectorAll('[data-copy]').forEach(function(b){
    b.addEventListener('click',function(){
      var el=document.getElementById(b.getAttribute('data-copy')); if(!el){return;}
      var text=el.value||el.textContent;
      if(navigator.clipboard){ navigator.clipboard.writeText(text).then(function(){ b.textContent='Copied'; }); }
    });
  });
  document.querySelectorAll('[data-download]').forEach(function(b){
    b.addEventListener('click',function(){
      var el=document.getElementById(b.getAttribute('data-download')); if(!el){return;}
      var blob=new Blob([el.value||el.textContent],{type:'text/plain;charset=utf-8'});
      var a=document.createElement('a'); a.href=URL.createObjectURL(blob); a.download=b.getAttribute('data-name')||'letter.txt'; a.click();
    });
  });
})();
"##;
