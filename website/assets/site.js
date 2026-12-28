(function(){
  var d=document,reduce=matchMedia('(prefers-reduced-motion: reduce)').matches;
  // Theme
  var saved=localStorage.getItem('nb-theme');if(saved)d.documentElement.dataset.theme=saved;
  var tt=d.querySelector('.theme-toggle');
  if(tt)tt.addEventListener('click',function(){
    var cur=d.documentElement.dataset.theme||(matchMedia('(prefers-color-scheme: dark)').matches?'dark':'light');
    var n=cur==='dark'?'light':'dark';d.documentElement.dataset.theme=n;localStorage.setItem('nb-theme',n);
  });
  // Menü
  var b=d.querySelector('.burger'),nav=d.querySelector('.nav nav');
  if(b)b.addEventListener('click',function(){var o=nav.classList.toggle('open');b.setAttribute('aria-expanded',o)});
  var hd=d.querySelector('header.nav');
  addEventListener('scroll',function(){hd.classList.toggle('scrolled',scrollY>8)},{passive:true});
  // Einblenden
  var io=new IntersectionObserver(function(es){es.forEach(function(e){if(e.isIntersecting){e.target.classList.add('in');io.unobserve(e.target)}})},{threshold:.12,rootMargin:'0px 0px -6% 0px'});
  d.querySelectorAll('.rv,.shot').forEach(function(el){io.observe(el)});
  // Lichtschein auf Karten
  d.querySelectorAll('.card').forEach(function(c){c.addEventListener('pointermove',function(e){var r=c.getBoundingClientRect();c.style.setProperty('--mx',(e.clientX-r.left)+'px');c.style.setProperty('--my',(e.clientY-r.top)+'px')})});
  // Parallax der Hintergrundlichter
  if(!reduce){var bl=d.querySelectorAll('.aurora i'),ticking=false;
    addEventListener('scroll',function(){if(ticking)return;ticking=true;requestAnimationFrame(function(){
      bl.forEach(function(x,i){x.style.translate='0 '+(scrollY*(.05+i*.04))+'px'});ticking=false})},{passive:true});}
  // Tipp-Demo
  var demo=d.getElementById('typedemo');
  if(demo){
    var sets={
      rechnen:{t:'Kopfrechnen',lines:[['12*3= ','36'],['a = 5',''],['a*4= ','20'],['5 km in m= ','5000 m']]},
      gleichung:{t:'Gleichungen',lines:[['2x+3=7 => ','x = 2'],['x^2=16 => ','x = −4 oder x = 4']]},
      markdown:{t:'Schreiben',lines:[['# Wochenplan',''],['- Einkaufen',''],['[ ] Anruf bei Anna',''],['mfg ','Mit freundlichen Grüßen']]}
    };
    var ln=demo.querySelector('.lines'),tt2=demo.querySelector('.t'),tabs=demo.querySelectorAll('.tabs button'),run=0;
    function sleep(ms){return new Promise(function(r){setTimeout(r,ms)})}
    async function play(key){
      var id=++run,s=sets[key];tt2.textContent=s.t;ln.innerHTML='';
      for(var i=0;i<s.lines.length;i++){
        var row=d.createElement('div');row.className='ln';ln.appendChild(row);
        var txt=d.createElement('span'),car=d.createElement('span');car.className='caret';row.append(txt,car);
        var src=s.lines[i][0];
        for(var j=0;j<=src.length;j++){if(id!==run)return;txt.textContent=src.slice(0,j);if(!reduce)await sleep(55);}
        if(s.lines[i][1]){await sleep(reduce?0:260);if(id!==run)return;var r=d.createElement('span');r.className='res';r.textContent=s.lines[i][1];car.before(r);}
        car.remove();await sleep(reduce?0:380);
      }
      await sleep(3200);if(id===run)play(key);
    }
    tabs.forEach(function(b){b.addEventListener('click',function(){tabs.forEach(function(x){x.classList.remove('on')});b.classList.add('on');play(b.dataset.k)})});
    var started=false;new IntersectionObserver(function(es,o){if(es[0].isIntersecting&&!started){started=true;play('rechnen');o.disconnect()}},{threshold:.3}).observe(demo);
  }
  // Inhaltsverzeichnis
  var toc=d.querySelectorAll('.toc a[href^="#"]');
  if(toc.length){
    var map={};toc.forEach(function(a){map[a.getAttribute('href').slice(1)]=a});
    var so=new IntersectionObserver(function(es){es.forEach(function(e){if(e.isIntersecting){toc.forEach(function(a){a.classList.remove('on')});var a=map[e.target.id];if(a)a.classList.add('on')}})},{rootMargin:'-20% 0px -70% 0px'});
    Object.keys(map).forEach(function(id){var el=d.getElementById(id);if(el)so.observe(el)});
  }
  // Suche in Anleitungen/FAQ
  var s=d.querySelector('.search');
  if(s){var items=d.querySelectorAll('[data-search]');
    s.addEventListener('input',function(){var q=s.value.trim().toLowerCase();
      items.forEach(function(it){var hit=!q||it.textContent.toLowerCase().indexOf(q)>-1;it.style.display=hit?'':'none';if(q&&hit&&it.tagName==='DETAILS')it.open=true;});});}
  // Download: Betriebssystem erkennen
  var os=/Mac/.test(navigator.platform)?'mac':/Win/.test(navigator.platform)?'win':/Linux/.test(navigator.platform)?'linux':'';
  d.querySelectorAll('[data-os]').forEach(function(el){if(el.dataset.os===os)el.classList.add('mine')});
  var lab=d.getElementById('oslabel');
  if(lab){lab.textContent=os==='mac'?'Für macOS laden':os==='win'?'Windows ist in Planung':os==='linux'?'Für Linux (Entwicklungsstand)':'Für macOS laden'}
  // Nach oben
  var up=d.querySelector('.to-top');
  if(up)up.addEventListener('click',function(e){e.preventDefault();scrollTo({top:0,behavior:reduce?'auto':'smooth'})});
  // Unterseiten nach dem Laden still im Hintergrund vorladen
  function warm(){
    var c=navigator.connection||{};if(c.saveData||/(^|-)2g$/.test(c.effectiveType||''))return;
    var seen={},here=location.pathname.split('/').pop()||'index.html',list=[];
    d.querySelectorAll('a[href]').forEach(function(a){
      var u=new URL(a.getAttribute('href'),location.href);
      if(u.origin!==location.origin||!/\.html$/.test(u.pathname))return;
      var n=u.pathname.split('/').pop();if(n===here||seen[n])return;seen[n]=1;list.push(u.pathname);
    });
    (function next(){var p=list.shift();if(!p)return;
      fetch(p,{credentials:'same-origin',priority:'low'}).catch(function(){}).then(function(){idle(next)});})();
  }
  function idle(f){window.requestIdleCallback?requestIdleCallback(f,{timeout:3000}):setTimeout(f,300)}
  function start(){idle(warm)}
  if(d.readyState==='complete')setTimeout(start,500);else addEventListener('load',function(){setTimeout(start,500)});
})();
