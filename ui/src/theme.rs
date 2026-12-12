//! The look of the interface (CSS) and its small amount of browser script (JS).
//!
//! Plain constants sent inside every page: no other files, nothing loaded from
//! the internet. Layout: top bar, centred hero, cards, dark footer. Colours:
//! waxed black, electric blue and gold.

pub const CSS: &str = r#"
:root{color-scheme:light;--surface:#fff;--surface2:#fafbfd;--line2:#cdd2da;--tool:#f4f5f7;--link:#1f5eff;--ask-line:#b9ccff;--blue:#1f5eff;--blue-dark:#1747c7;--blue-soft:#eaf0ff;--ink:#12141a;--muted:#5a6272;--line:#e2e5ea;--bg:#f4f5f7;
--black:#0d0f14;--black2:#1a1d25;--gold:#e0b13a;--gold-soft:#f6e7bb;--good:#047857;--warn:#92400e;--bad:#b91c1c;
--overlay:rgba(255,255,255,.92);--font:ui-sans-serif,system-ui,-apple-system,'Segoe UI',Roboto,sans-serif}
*{box-sizing:border-box}
html{scroll-behavior:smooth}
body{margin:0;font-family:var(--font);color:var(--ink);background:var(--bg);line-height:1.55;font-size:17px;display:flex;flex-direction:column;min-height:100vh}
a{color:var(--link);text-decoration:none}a:hover{text-decoration:underline}
:focus-visible{outline:2px solid var(--blue);outline-offset:2px}
.wrap{width:100%;max-width:1200px;margin:0 auto;padding:0 28px}
.top{background:var(--surface);border-bottom:1px solid var(--line);position:sticky;top:0;z-index:20}
.bar{display:flex;align-items:center;justify-content:space-between;gap:20px;min-height:68px}
.brand{font-weight:800;font-size:1.45rem;color:var(--black);letter-spacing:-.02em}.brand span{color:var(--link)}
.brand:hover{text-decoration:none}
.nav ul{list-style:none;margin:0;padding:0;display:flex;gap:4px;flex-wrap:wrap;justify-content:center}
.nav a,.nav span{display:block;padding:8px 14px;border-radius:8px;color:var(--ink)}
.nav a:hover{background:var(--bg);text-decoration:none}
.nav .on{color:var(--link);font-weight:600;box-shadow:inset 0 -2px 0 var(--gold)}
.nav .off{color:#9aa1ad}
.main{flex:1;padding:44px 0 72px}
.col{max-width:700px;margin:0 auto}.col.wide{max-width:980px}
h1{font-size:1.9rem;line-height:1.2;margin:4px 0 10px;font-weight:700;letter-spacing:-.01em}
h2{font-size:1.15rem;margin:30px 0 12px}
h3{margin:0;font-size:1.02rem}
.eyebrow{font-size:.82rem;color:var(--muted);font-weight:600}
.lead{color:var(--muted);margin:0 0 26px}
.card{background:var(--surface);border:1px solid var(--line);border-radius:14px;padding:20px 22px;margin-bottom:16px}
label,.lab{display:block;font-weight:600;margin:0 0 6px}
.hint{color:var(--muted);font-size:.92rem;font-weight:400}
textarea,input[type=text]{width:100%;font:inherit;color:var(--ink);background:var(--surface);border:1px solid var(--line2);border-radius:10px;padding:11px 13px;resize:vertical}
textarea:focus,input[type=text]:focus{outline:none;border-color:var(--blue);box-shadow:0 0 0 3px rgba(31,94,255,.18)}
.drop{display:grid;place-items:center;text-align:center;gap:2px;padding:28px 16px;margin-bottom:10px;cursor:pointer;
border:1.5px dashed #9aa6bd;border-radius:12px;background:var(--surface2)}
.drop:hover,.drop.over{border-color:var(--blue);background:var(--blue-soft)}
.drop input{position:absolute;width:1px;height:1px;opacity:0}
.drop strong{color:var(--link)}
.status{font-size:.88rem;color:var(--good);min-height:1.3em;margin:4px 0}.status.bad{color:var(--bad)}
.btn{display:inline-flex;align-items:center;gap:8px;font:600 1rem var(--font);color:#fff;background:var(--blue);border:0;border-radius:8px;padding:12px 22px;cursor:pointer}
.btn:hover{background:var(--blue-dark);text-decoration:none;color:#fff}
.btn.ghost{background:var(--surface);color:var(--ink);border:1px solid var(--line2)}
.btn.ghost:hover{background:var(--bg);color:var(--ink)}
.btn.light{background:#fff;color:var(--blue)}.btn.light:hover{background:var(--gold-soft);color:var(--blue-dark)}
.btn.small{padding:8px 16px;font-size:.92rem}
.btn.big{padding:16px 30px;font-size:1.1rem}
.row{display:flex;gap:12px;flex-wrap:wrap;align-items:center}
.chips{display:flex;flex-wrap:wrap;gap:6px;margin:6px 0 12px}
.chip{font-size:.82rem;padding:2px 10px;border-radius:999px;border:1px solid var(--line);background:var(--surface);color:var(--ink)}
button.chip{cursor:pointer;font-family:var(--font)}button.chip:hover{border-color:var(--link);color:var(--link)}
.chip.ok{background:#ecfdf5;border-color:#a7f3d0;color:var(--good)}
.chip.gap{border-style:dashed;color:var(--muted)}
.chip.warn{background:#fffbeb;border-color:#f3d98a;color:var(--warn)}
.badge{font-size:.75rem;font-weight:600;padding:2px 8px;border-radius:6px;background:#eceef2;color:var(--muted)}
.badge.good{background:#ecfdf5;color:var(--good)}.badge.maybe{background:#fffbeb;color:var(--warn)}.badge.poor{background:#fef2f2;color:var(--bad)}
.err,.notice{border-radius:10px;padding:11px 15px;margin:0 0 16px;font-size:.95rem}
.err{background:#fef2f2;border:1px solid #fecaca;color:#991b1b}
.notice{background:#fffbeb;border:1px solid #f3d98a;color:#78350f}
.notice.ok{background:#ecfdf5;border-color:#a7f3d0;color:#065f46}
.ask{display:flex;gap:16px;align-items:center;justify-content:space-between;flex-wrap:wrap;border-color:var(--ask-line);background:var(--blue-soft)}
.ask h2{margin:0 0 2px}.ask p{margin:0;color:var(--muted)}
.job{display:flex;gap:16px;align-items:center}
.job .body{flex:1;min-width:0}.job .meta{color:var(--muted);font-size:.92rem}
.score{text-align:right;min-width:122px}
.stars{display:inline-block;font-size:1.25rem;letter-spacing:2px;line-height:1;
background:linear-gradient(90deg,var(--gold) calc(var(--s)/5*100%),#d3d7de 0);-webkit-background-clip:text;background-clip:text;color:transparent}
.stars.big{font-size:2.2rem}
.pct{display:block;font-size:.8rem;color:var(--muted)}
.help{counter-reset:h;list-style:none;padding:0;margin:0 0 16px;display:grid;gap:8px}
.help li{counter-increment:h;display:flex;gap:10px}
.help li::before{content:counter(h);flex:none;width:24px;height:24px;border-radius:50%;display:grid;place-items:center;font-size:.8rem;font-weight:600;background:var(--blue-soft);color:var(--link)}
.checks{list-style:none;margin:0;padding:0;display:grid;gap:8px}
.checks li{display:flex;gap:10px}.checks .y{color:var(--good)}.checks .n{color:var(--bad)}
pre.letter,.box{white-space:pre-wrap;font:inherit;background:var(--surface2);border:1px solid var(--line);border-radius:10px;padding:14px;margin:0 0 10px}
.picks{display:flex;flex-wrap:wrap;gap:8px;margin:8px 0 16px}.pick{display:flex;align-items:center;gap:8px;padding:8px 14px;border:1px solid var(--line2);border-radius:999px;background:var(--surface);cursor:pointer}.pick:hover{border-color:var(--blue)}.pick input{accent-color:var(--blue)}
.cols2{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:16px;align-items:start}
.field{margin-bottom:14px}
.overlay{position:fixed;inset:0;z-index:50;display:none;place-items:center;text-align:center;background:var(--overlay)}
.overlay.on{display:grid}
.spin{width:44px;height:44px;border-radius:50%;border:4px solid #d6e0fb;border-top-color:var(--blue);margin:0 auto 14px;animation:spin 1s linear infinite}
@keyframes spin{to{transform:rotate(360deg)}}
/* landing page */
.hero{text-align:center;padding:76px 0 70px}
.hero h1{font-size:clamp(2.3rem,5.5vw,3.7rem);line-height:1.1;font-weight:600;margin:0 0 20px;letter-spacing:-.02em}
.hero h1 em{font-style:normal;color:var(--link)}
.hero p{max-width:640px;margin:0 auto 32px;color:var(--muted);font-size:1.15rem}
.band{background:var(--surface);padding:64px 0}
.band h2.title{text-align:center;font-size:2rem;font-weight:600;margin:0 0 36px}
.tools{display:grid;grid-template-columns:3fr 2fr;gap:24px;margin-bottom:24px}
.tools.second{grid-template-columns:2fr 3fr}
.tool{border-radius:22px;padding:32px;min-height:340px;position:relative;overflow:hidden;border:1px solid var(--line);background:var(--tool)}
.tool h3{font-size:1.25rem;font-weight:500;margin-bottom:12px}
.tool p{margin:0 0 16px;font-size:1.1rem;max-width:30rem}
.tool .go{font-weight:500;font-size:1.05rem}
.tool.blue{background:var(--blue);color:#fff;border-color:var(--blue)}.tool.blue .go{color:#fff}
.tool.black{background:linear-gradient(150deg,#1d2029,var(--black) 55%);color:#fff;border-color:#000}
.tool.black .go{color:var(--gold)}
.pill{display:inline-block;background:#fff;color:#12141a;border-radius:999px;padding:7px 16px;font-size:.92rem;font-weight:600;box-shadow:0 2px 8px rgba(0,0,0,.18)}
.pill b{color:var(--gold-text,#9a6b00)}
.papers{position:absolute;left:32px;right:-20px;bottom:-40px;height:150px;display:flex;gap:14px;align-items:flex-end}
.paper{flex:1;height:150px;border-radius:10px 10px 0 0;background:#fff;padding:14px;display:grid;gap:7px;align-content:start;box-shadow:0 -6px 20px rgba(0,0,0,.18);transform:rotate(-2deg)}
.paper:nth-child(2){transform:translateY(-14px) rotate(1deg)}.paper:nth-child(3){transform:rotate(3deg)}
.paper i{display:block;height:7px;border-radius:4px;background:#dfe3ea}.paper i:first-child{width:55%;background:var(--blue);height:9px}
.paper i:nth-child(3n){width:80%}
.tool .pill{position:absolute;left:32px;bottom:20px;z-index:2}
.mini{display:grid;gap:10px;margin-top:20px}
.mini .it{display:flex;justify-content:space-between;align-items:center;gap:12px;background:#fff;color:#12141a;border:1px solid var(--line);border-radius:12px;padding:11px 14px}
.mini .it strong{display:block;font-size:.98rem}.mini .it span.s{font-size:.82rem;color:#566074}
.mini .it .stars{font-size:1rem}
.mini .tag{font-size:.7rem;font-weight:700;letter-spacing:.08em;color:var(--gold);text-transform:uppercase;margin-top:4px}
.steps4{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:18px}
.steps4 .card{margin:0;text-align:left}
.steps4 b{display:grid;place-items:center;width:34px;height:34px;border-radius:50%;background:var(--black);color:var(--gold);margin-bottom:12px;border:1px solid var(--gold)}
.cta{margin:64px 0 0;border-radius:26px;padding:56px 52px;color:#fff;display:flex;align-items:center;justify-content:space-between;gap:24px;flex-wrap:wrap;
background:linear-gradient(110deg,var(--black) 0%,#101a3a 45%,var(--blue) 130%) 0 0/170% 100%}
.cta h2{font-size:clamp(1.8rem,4vw,2.6rem);font-weight:600;margin:0 0 8px}
.cta p{margin:0;font-size:1.1rem;color:#d8def0}
.cta .btn.light{border:2px solid var(--gold)}
.after-cta{height:88px}
.foot{background:var(--black);color:#c3c8d4;padding:52px 0 28px;margin-top:auto}
.foot .cols{display:grid;grid-template-columns:2fr 1fr 1fr;gap:32px}
.foot h4{margin:0 0 12px;color:var(--gold);font-size:.95rem;font-weight:600}
.foot a{color:#c3c8d4;display:block;padding:3px 0}.foot a:hover{color:#fff}
.foot .brand{color:#fff}.foot .brand span{color:#6f9bff}
.foot .copy{text-align:center;margin-top:36px;font-size:.9rem;color:#8e95a5}
.foot .privacy{font-size:.85rem;color:#98a0b0;margin-top:12px;max-width:26rem}
.loc{display:flex;flex-direction:column;gap:8px;font-size:.88rem;max-width:260px;margin-top:16px}
.loc label{color:#98a0b0;font-weight:400;margin:0}
.loc select{width:100%;padding:9px 10px;border-radius:8px;border:1px solid #3a3f4b;background:var(--black2);color:#e5e7eb;font:inherit}
.langs{display:flex;gap:6px}
.langs a{flex:1;text-align:center;padding:6px 0;border:1px solid #3a3f4b;border-radius:8px;font-weight:600;font-size:.82rem;display:block}
.langs a.on{background:var(--gold);color:#12141a;border-color:var(--gold)}
@media (max-width:900px){.tools,.tools.second{grid-template-columns:1fr}.steps4{grid-template-columns:repeat(2,minmax(0,1fr))}.foot .cols{grid-template-columns:1fr}
.cols2{grid-template-columns:1fr}.job{flex-wrap:wrap}.score{text-align:left}.bar{flex-wrap:wrap;padding:10px 0}.cta{padding:36px 26px}.hero{padding:48px 0}}
@media (max-width:560px){.wrap{padding:0 18px}.steps4{grid-template-columns:1fr}.tool{padding:24px}}
@media (prefers-reduced-motion:reduce){*,*::before,*::after{animation:none!important;transition:none!important}html{scroll-behavior:auto}}

/* dark mode: chosen with the round button in the top bar */
html[data-theme=dark]{color-scheme:dark;--bg:#0a0c11;--surface:#14171e;--surface2:#10131a;--line:#272c38;--line2:#363c4a;--ink:#e9ecf2;--muted:#a0a9bb;--tool:#171b23;
--link:#7aa2ff;--blue-soft:#14213f;--ask-line:#2c4a9a;--overlay:rgba(10,12,17,.92)}
html[data-theme=dark] .hero{background:radial-gradient(800px 300px at 50% 0,rgba(31,94,255,.18),transparent 70%)}
html[data-theme=dark] .tool.blue .go{color:#fff}
html[data-theme=dark] .drop{border-color:#4a5570}
html[data-theme=dark] .btn.ghost:hover{background:#1c2029}
html[data-theme=dark] .chip.ok,html[data-theme=dark] .badge.good{background:#0f2e25;border-color:#1b6b53;color:#6ee7b7}
html[data-theme=dark] .chip.warn,html[data-theme=dark] .badge.maybe{background:#352a0c;border-color:#7a5d12;color:#f6d77a}
html[data-theme=dark] .badge.poor{background:#3a1416;color:#fca5a5}
html[data-theme=dark] .badge{background:#1d212b}
html[data-theme=dark] .err{background:#3a1416;border-color:#7f2a2f;color:#fecaca}
html[data-theme=dark] .notice{background:#352a0c;border-color:#7a5d12;color:#f6e3a1}
html[data-theme=dark] .notice.ok{background:#0f2e25;border-color:#1b6b53;color:#a7f3d0}
html[data-theme=dark] .status{color:#6ee7b7}
html[data-theme=dark] .status.bad{color:#fca5a5}
html[data-theme=dark] .stars{background:linear-gradient(90deg,var(--gold) calc(var(--s)/5*100%),#3a4150 0);-webkit-background-clip:text;background-clip:text}
html[data-theme=dark] .nav .off{color:#6b7385}
.theme{width:44px;height:44px;border-radius:50%;border:1px solid var(--line2);background:var(--surface);color:var(--ink);
display:grid;place-items:center;cursor:pointer;padding:0;transition:transform .3s,background .2s,border-color .2s}
.theme svg{width:20px;height:20px;fill:none;stroke:currentColor;stroke-width:2;stroke-linecap:round;stroke-linejoin:round}
.theme .sun{display:none}
html[data-theme=dark] .theme .sun{display:block}html[data-theme=dark] .theme .moon{display:none}
.theme:hover{border-color:var(--gold);transform:rotate(25deg) scale(1.08)}
.actions{display:flex;align-items:center;gap:10px}
/* hover animations (only where a pointer can hover) */
@media (hover:hover){
.btn{position:relative;overflow:hidden;transition:transform .2s,box-shadow .25s,background .2s}
.btn::after{content:'';position:absolute;top:0;left:-130%;width:60%;height:100%;background:linear-gradient(100deg,transparent,rgba(255,255,255,.5),transparent);transform:skewX(-20deg);transition:left .7s}
.btn:hover{transform:translateY(-3px);box-shadow:0 12px 28px rgba(31,94,255,.42)}
.btn:hover::after{left:150%}
.btn.ghost:hover{box-shadow:0 10px 24px rgba(15,23,42,.18)}
.btn.light:hover{box-shadow:0 12px 30px rgba(224,177,58,.5)}
.nav a{position:relative}
.nav a::after{content:'';position:absolute;left:14px;right:14px;bottom:3px;height:2px;border-radius:2px;background:var(--gold);transform:scaleX(0);transform-origin:left;transition:transform .3s}
.nav a:hover::after{transform:scaleX(1)}
.tool{transition:transform .4s cubic-bezier(.2,.8,.2,1),box-shadow .4s,border-color .4s}
.tool:hover{transform:translateY(-10px);box-shadow:0 28px 56px rgba(15,23,42,.22)}
.tool.blue:hover{box-shadow:0 28px 64px rgba(31,94,255,.5)}
.tool.black:hover{box-shadow:0 28px 64px rgba(224,177,58,.28);border-color:var(--gold)}
.tool .go{display:inline-block;transition:transform .3s}
.tool:hover .go{transform:translateX(10px)}
.paper{transition:transform .5s cubic-bezier(.2,.8,.2,1)}
.tool:hover .paper:nth-child(1){transform:translate(-8px,-28px) rotate(-7deg)}
.tool:hover .paper:nth-child(2){transform:translateY(-50px) rotate(0)}
.tool:hover .paper:nth-child(3){transform:translate(10px,-28px) rotate(8deg)}
.pill{transition:transform .35s}
.tool:hover .pill{transform:translateY(-8px) scale(1.08)}
.mini .it{transition:transform .3s,box-shadow .3s}
.mini .it:hover{transform:translateX(10px) scale(1.02);box-shadow:0 10px 26px rgba(224,177,58,.45)}
.job{transition:transform .3s,box-shadow .3s,border-color .3s}
.job:hover{transform:translateY(-4px);border-color:var(--blue);box-shadow:0 16px 36px rgba(31,94,255,.2);text-decoration:none}
.job:hover .stars{animation:pop .6s}
.steps4 .card{transition:transform .35s,box-shadow .35s,border-color .35s}
.steps4 .card:hover{transform:translateY(-8px);border-color:var(--gold);box-shadow:0 20px 40px rgba(224,177,58,.22)}
.steps4 b{transition:transform .6s,background .3s,color .3s}
.steps4 .card:hover b{transform:rotate(360deg) scale(1.15);background:var(--blue);color:#fff}
.cta{transition:background-position 1s,box-shadow .4s}
.cta:hover{background-position:100% 0;box-shadow:0 24px 60px rgba(31,94,255,.35)}
.foot a{transition:transform .25s,color .25s}
.foot a:hover{transform:translateX(8px);color:var(--gold);text-decoration:none}
.foot .brand:hover,.foot .langs a:hover{transform:none}
.chip{transition:transform .2s,border-color .2s}
button.chip:hover{transform:translateY(-2px)}
.drop{transition:transform .25s,border-color .25s,background .25s,box-shadow .25s}
.drop:hover{transform:scale(1.01);box-shadow:0 10px 28px rgba(31,94,255,.18)}
.hero .btn.big:hover{transform:translateY(-4px) scale(1.04)}
}
@keyframes pop{50%{transform:scale(1.22)}}
"#;

pub const JS: &str = r##"
(function(){
  function $(s){return document.querySelector(s);}
  var drop=$('#drop'), file=$('#cvfile'), area=$('#cvtext'), status=$('#cvstatus');
  function say(text,bad){ if(status){ status.textContent=text; status.className='status'+(bad?' bad':''); } }
  function msg(name,vals){
    var t=(drop&&drop.getAttribute('data-'+name))||'';
    Object.keys(vals||{}).forEach(function(k){ t=t.replace('{'+k+'}',vals[k]); });
    return t;
  }
  function upload(f){
    if(!f||!area){return;}
    if(f.size>5000000){ say(msg('m-big'),true); return; }
    say(msg('m-reading',{f:f.name}));
    var reader=new FileReader();
    reader.onload=function(){
      var b64=String(reader.result).split(',')[1]||'';
      fetch('/cv-extract',{method:'POST',headers:{'content-type':'application/json'},
        body:JSON.stringify({filename:f.name,data_base64:b64})})
      .then(function(res){return res.json().then(function(j){return {ok:res.ok,j:j};});})
      .then(function(o){
        if(o.ok){ area.value=o.j.text; say(msg('m-done',{n:o.j.text.length,f:f.name})); }
        else { say(o.j.error||msg('m-net'),true); }
      })
      .catch(function(){ say(msg('m-net'),true); });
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
  var tt=document.getElementById('theme-toggle');
  if(tt){
    var root=document.documentElement;
    tt.setAttribute('aria-pressed',root.getAttribute('data-theme')==='dark'?'true':'false');
    tt.addEventListener('click',function(){
      var dark=root.getAttribute('data-theme')!=='dark';
      if(dark){root.setAttribute('data-theme','dark');}else{root.removeAttribute('data-theme');}
      tt.setAttribute('aria-pressed',dark?'true':'false');
      try{localStorage.setItem('jr-theme',dark?'dark':'light');}catch(e){}
    });
  }
  document.querySelectorAll('select[data-submit]').forEach(function(s){
    s.addEventListener('change',function(){ s.form.submit(); });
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
      if(navigator.clipboard){ navigator.clipboard.writeText(text).then(function(){ b.textContent=b.getAttribute('data-done')||'OK'; }); }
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
