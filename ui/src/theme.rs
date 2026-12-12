//! The look of the interface (CSS) and its small amount of browser script (JS).
//!
//! Plain constants sent inside every page: no other files, nothing loaded from
//! the internet. The layout follows the usual "dark sidebar, light content"
//! pattern of job-search tools; only the colours are our own.

pub const CSS: &str = r#"
:root{--brand:#0f766e;--brand-dark:#115e59;--brand-soft:#e6f4f2;--ink:#1f2937;--muted:#5b6472;--line:#e3e6ea;--bg:#f6f7f9;
--side:#111827;--star:#f59e0b;--good:#047857;--warn:#92400e;--bad:#b91c1c;
--font:ui-sans-serif,system-ui,-apple-system,'Segoe UI',Roboto,sans-serif}
*{box-sizing:border-box}
body{margin:0;font-family:var(--font);color:var(--ink);background:var(--bg);line-height:1.5;font-size:16px}
a{color:var(--brand);text-decoration:none}a:hover{text-decoration:underline}
:focus-visible{outline:2px solid var(--brand);outline-offset:2px}
.app{display:grid;grid-template-columns:240px minmax(0,1fr);min-height:100vh}
.side{background:var(--side);color:#cbd5e1;padding:20px 14px;display:flex;flex-direction:column;gap:18px;position:sticky;top:0;height:100vh}
.logo{color:#fff;font-weight:700;font-size:1.15rem;padding:0 8px}
.new{display:block;text-align:center;background:var(--brand);color:#fff;border-radius:8px;padding:9px 12px;font-weight:600}
.new:hover{background:var(--brand-dark);text-decoration:none}
.nav{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:2px}
.nav a,.nav span{display:block;padding:9px 12px;border-radius:8px;color:#cbd5e1}
.nav a:hover{background:#1f2937;color:#fff;text-decoration:none}
.nav .on{background:#1f2937;color:#fff;font-weight:600;box-shadow:inset 3px 0 0 #2dd4bf}
.nav .off{opacity:.45}
.loc{margin-top:auto;display:flex;flex-direction:column;gap:8px;font-size:.85rem}
.loc label{color:#94a3b8}
.loc select{width:100%;padding:7px 8px;border-radius:8px;border:1px solid #374151;background:#1f2937;color:#e5e7eb;font:inherit}
.langs{display:flex;gap:6px}
.langs a{flex:1;text-align:center;padding:5px 0;border:1px solid #374151;border-radius:8px;color:#cbd5e1;font-weight:600;font-size:.8rem}
.langs a.on{background:#e5e7eb;color:#111827;border-color:#e5e7eb}
.langs a:hover{text-decoration:none;border-color:#9ca3af}
.privacy{font-size:.75rem;color:#94a3b8}
.main{padding:40px 32px 64px;width:100%}
.col{max-width:680px;margin:0 auto}
.col.wide{max-width:900px}
h1{font-size:1.75rem;line-height:1.25;margin:4px 0 8px;font-weight:700}
h2{font-size:1.1rem;margin:28px 0 10px}
h3{margin:0;font-size:1rem}
.eyebrow{font-size:.8rem;color:var(--muted);font-weight:600}
.lead{color:var(--muted);margin:0 0 24px}
.card{background:#fff;border:1px solid var(--line);border-radius:10px;padding:18px 20px;margin-bottom:16px}
label,.lab{display:block;font-weight:600;margin:0 0 6px}
.hint{color:var(--muted);font-size:.9rem;font-weight:400}
textarea,input[type=text]{width:100%;font:inherit;color:var(--ink);background:#fff;border:1px solid #cfd4da;border-radius:8px;padding:10px 12px;resize:vertical}
textarea:focus,input[type=text]:focus{outline:none;border-color:var(--brand);box-shadow:0 0 0 3px rgba(15,118,110,.18)}
.drop{display:grid;place-items:center;text-align:center;gap:2px;padding:26px 16px;margin-bottom:10px;cursor:pointer;
border:1.5px dashed #94a3b8;border-radius:10px;background:#fafbfc}
.drop:hover,.drop.over{border-color:var(--brand);background:var(--brand-soft)}
.drop input{position:absolute;width:1px;height:1px;opacity:0}
.drop strong{color:var(--brand)}
.status{font-size:.88rem;color:var(--good);min-height:1.3em;margin:4px 0}.status.bad{color:var(--bad)}
.btn{display:inline-block;font:600 1rem var(--font);color:#fff;background:var(--brand);border:0;border-radius:8px;padding:10px 20px;cursor:pointer}
.btn:hover{background:var(--brand-dark);text-decoration:none;color:#fff}
.btn.ghost{background:#fff;color:var(--ink);border:1px solid #cfd4da}
.btn.ghost:hover{background:#f3f4f6;color:var(--ink)}
.btn.small{padding:7px 14px;font-size:.9rem}
.row{display:flex;gap:12px;flex-wrap:wrap;align-items:center}
.chips{display:flex;flex-wrap:wrap;gap:6px;margin:6px 0 12px}
.chip{font-size:.82rem;padding:2px 10px;border-radius:999px;border:1px solid var(--line);background:#fff;color:var(--ink)}
button.chip{cursor:pointer;font-family:var(--font)}button.chip:hover{border-color:var(--brand);color:var(--brand)}
.chip.ok{background:#ecfdf5;border-color:#a7f3d0;color:var(--good)}
.chip.gap{border-style:dashed;color:var(--muted)}
.chip.warn{background:#fffbeb;border-color:#fde68a;color:var(--warn)}
.badge{font-size:.75rem;font-weight:600;padding:2px 8px;border-radius:6px;background:#eef0f3;color:var(--muted)}
.badge.good{background:#ecfdf5;color:var(--good)}.badge.maybe{background:#fffbeb;color:var(--warn)}.badge.poor{background:#fef2f2;color:var(--bad)}
.err,.notice{border-radius:8px;padding:10px 14px;margin:0 0 16px;font-size:.95rem}
.err{background:#fef2f2;border:1px solid #fecaca;color:#991b1b}
.notice{background:#fffbeb;border:1px solid #fde68a;color:#78350f}
.notice.ok{background:#ecfdf5;border-color:#a7f3d0;color:#065f46}
.ask{display:flex;gap:16px;align-items:center;justify-content:space-between;flex-wrap:wrap;border-color:#99d5cf;background:var(--brand-soft)}
.ask h2{margin:0 0 2px}.ask p{margin:0;color:var(--muted)}
.job{display:flex;gap:16px;align-items:center}
.job .body{flex:1;min-width:0}.job .meta{color:var(--muted);font-size:.92rem}
.score{text-align:right;min-width:118px}
.stars{display:inline-block;font-size:1.25rem;letter-spacing:2px;line-height:1;
background:linear-gradient(90deg,var(--star) calc(var(--s)/5*100%),#d4d8de 0);-webkit-background-clip:text;background-clip:text;color:transparent}
.stars.big{font-size:2.2rem}
.pct{display:block;font-size:.8rem;color:var(--muted)}
.help{counter-reset:h;list-style:none;padding:0;margin:0 0 16px;display:grid;gap:8px}
.help li{counter-increment:h;display:flex;gap:10px}
.help li::before{content:counter(h);flex:none;width:24px;height:24px;border-radius:50%;display:grid;place-items:center;font-size:.8rem;font-weight:600;background:var(--brand-soft);color:var(--brand)}
.checks{list-style:none;margin:0;padding:0;display:grid;gap:8px}
.checks li{display:flex;gap:10px}.checks .y{color:var(--good)}.checks .n{color:var(--bad)}
pre.letter,.box{white-space:pre-wrap;font:inherit;background:#fafbfc;border:1px solid var(--line);border-radius:8px;padding:14px;margin:0 0 10px}
.cols2{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:16px;align-items:start}
.field{margin-bottom:14px}
.overlay{position:fixed;inset:0;z-index:50;display:none;place-items:center;text-align:center;background:rgba(255,255,255,.9)}
.overlay.on{display:grid}
.spin{width:44px;height:44px;border-radius:50%;border:4px solid #d1e7e4;border-top-color:var(--brand);margin:0 auto 14px;animation:spin 1s linear infinite}
@keyframes spin{to{transform:rotate(360deg)}}
@media (max-width:860px){.app{grid-template-columns:1fr}.side{position:static;height:auto}.nav{flex-direction:row;flex-wrap:wrap}
.loc{margin-top:0}.privacy{display:none}.main{padding:22px 16px 48px}.cols2{grid-template-columns:1fr}.job{flex-wrap:wrap}.score{text-align:left}}
@media (prefers-reduced-motion:reduce){.spin{animation:none}}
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
