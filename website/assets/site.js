(function(){
  var d=document,reduce=matchMedia('(prefers-reduced-motion: reduce)').matches,EN=d.documentElement.lang==='en';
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
  // Lichtschein auf Karten (ein Zuhörer für alle Seiten)
  d.addEventListener('pointermove',function(e){var c=e.target.closest&&e.target.closest('.card');if(!c)return;var r=c.getBoundingClientRect();c.style.setProperty('--mx',(e.clientX-r.left)+'px');c.style.setProperty('--my',(e.clientY-r.top)+'px')});
  // Parallax der Hintergrundlichter
  if(!reduce){var bl=d.querySelectorAll('.aurora i'),ticking=false;
    addEventListener('scroll',function(){if(ticking)return;ticking=true;requestAnimationFrame(function(){
      bl.forEach(function(x,i){x.style.translate='0 '+(scrollY*(.05+i*.04))+'px'});ticking=false})},{passive:true});}
  // Ausklappbare Kästen (FAQ, Neues): Höhe fährt auf und zu, Inhalt blendet weich ein und aus. Ein Zuhörer für alle Seiten,
  // gilt also auch für nachgeladene Kästen und nach dem Seitenwechsel. Natives details/summary bleibt (Tastatur, Screenreader).
  d.addEventListener('click',function(e){
    var sm=e.target.closest&&e.target.closest('summary');
    if(!sm||e.defaultPrevented||!sm.parentNode||sm.parentNode.tagName!=='DETAILS'||!sm.animate||reduce)return;
    var det=sm.parentNode;e.preventDefault();
    if(det._anim){det._anim.forEach(function(a){a.cancel()});det._anim=null}
    var kids=Array.prototype.filter.call(det.children,function(c){return c!==sm});
    var h0=det.getBoundingClientRect().height,opening=!det.open,h1;
    det.style.overflow='hidden';det.style.boxSizing='border-box';
    if(opening){det.open=true;h1=det.getBoundingClientRect().height}
    else{det.style.height='';h1=sm.getBoundingClientRect().height+(det.offsetHeight-det.clientHeight)}
    var opt={duration:opening?380:300,easing:'cubic-bezier(.22,1,.36,1)',fill:'both'};
    var anims=[det.animate({height:[h0+'px',h1+'px']},opt)];
    kids.forEach(function(k){anims.push(k.animate({opacity:opening?[0,1]:[1,0],transform:opening?['translateY(-6px)','none']:['none','translateY(-6px)']},{duration:opt.duration,easing:opening?'ease-out':'ease-in',fill:'both',delay:opening?60:0}))});
    det._anim=anims;
    anims[0].finished.then(function(){
      if(det._anim!==anims)return;
      det._anim=null;if(!opening)det.open=false;
      anims.forEach(function(a){a.cancel()});det.style.overflow=det.style.boxSizing=det.style.height='';
    },function(){});
  });
  // Nach oben (ein Zuhörer für alle Seiten)
  var topRaf=0;
  function toTop(){
    var y0=scrollY,root=d.documentElement;
    if(topRaf){cancelAnimationFrame(topRaf);topRaf=0}
    var done=function(){var m=d.getElementById('top');if(m){m.setAttribute('tabindex','-1');m.focus({preventScroll:true})}};
    if(reduce||y0<2){scrollTo({top:0,behavior:'instant'});done();return}
    var dur=1000,t0=null,last=y0,prev=root.style.scrollBehavior;
    root.style.scrollBehavior='auto';
    function stop(){if(topRaf){cancelAnimationFrame(topRaf);topRaf=0}root.style.scrollBehavior=prev;['wheel','touchstart','keydown','mousedown'].forEach(function(n){removeEventListener(n,stop)})}
    ['wheel','touchstart','keydown','mousedown'].forEach(function(n){addEventListener(n,stop,{passive:true})});
    function ease(t){return t<.5?16*t*t*t*t*t:1-Math.pow(-2*t+2,5)/2}/* Quint in-out: symmetrisch */
    function step(ts){
      if(t0===null)t0=ts;
      var t=Math.min(1,(ts-t0)/dur);
      if(Math.abs(scrollY-last)>2&&t>0){stop();return}/* Nutzer hat selbst gescrollt */
      var y=y0*(1-ease(t));scrollTo(0,y);last=scrollY;
      if(t<1)topRaf=requestAnimationFrame(step);else{stop();done()}
    }
    topRaf=requestAnimationFrame(step);
  }
  d.addEventListener('click',function(e){var a=e.target.closest&&e.target.closest('.to-top');if(!a)return;e.preventDefault();toTop()});

  // ---- Inhalt einer Seite einrichten; läuft beim Laden und nach jedem Seitenwechsel
  var cleanups=[];
  function initPage(){
    var main=d.querySelector('main');
    // Einblenden
    var io=new IntersectionObserver(function(es){es.forEach(function(e){if(e.isIntersecting){e.target.classList.add('in');io.unobserve(e.target)}})},{threshold:.12,rootMargin:'0px 0px -6% 0px'});
    d.querySelectorAll('.rv,.shot').forEach(function(el){io.observe(el)});
    cleanups.push(function(){io.disconnect()});
  // Tipp-Demo
  var demo=d.getElementById('typedemo');
  if(demo){
    var sets={
      rechnen:{t:EN?'Mental math':'Kopfrechnen',lines:[['12*3= ','36'],['a = 5',''],['a*4= ','20'],['5 km in m= ','5000 m']]},
      gleichung:{t:EN?'Equations':'Gleichungen',lines:[['2x+3=7 => ','x = 2'],['x^2=16 => ',EN?'x = −4 or x = 4':'x = −4 oder x = 4']]},
      markdown:EN?{t:'Writing',lines:[['# Weekly plan',''],['- Groceries',''],['[ ] Call Anna',''],['brb ','Be right back']]}:{t:'Schreiben',lines:[['# Wochenplan',''],['- Einkaufen',''],['[ ] Anruf bei Anna',''],['mfg ','Mit freundlichen Grüßen']]}
    };
    var ln=demo.querySelector('.lines'),tt2=demo.querySelector('.t'),tabs=d.querySelectorAll('.demo .tabs button'),run=0;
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
    tabs.forEach(function(b){b.addEventListener('click',function(){tabs.forEach(function(x){x.classList.remove('on')});b.classList.add('on');started=true;play(b.dataset.k)})});
    var started=false,dio=new IntersectionObserver(function(es,o){if(es[0].isIntersecting&&!started){started=true;play('rechnen');o.disconnect()}},{threshold:.3});dio.observe(demo);
    cleanups.push(function(){run++;dio.disconnect()});
  }
  // Inhaltsverzeichnis
  var toc=d.querySelectorAll('.toc a[href^="#"]');
  if(toc.length){
    var map={};toc.forEach(function(a){map[a.getAttribute('href').slice(1)]=a});
    var so=new IntersectionObserver(function(es){es.forEach(function(e){if(e.isIntersecting){toc.forEach(function(a){a.classList.remove('on')});var a=map[e.target.id];if(a)a.classList.add('on')}})},{rootMargin:'-20% 0px -70% 0px'});
    Object.keys(map).forEach(function(id){var el=d.getElementById(id);if(el)so.observe(el)});
    cleanups.push(function(){so.disconnect()});
  }
  // Suche in Anleitungen/FAQ
  var s=d.querySelector('.search');
  if(s){var items=d.querySelectorAll('[data-search]');
    s.addEventListener('input',function(){var q=s.value.trim().toLowerCase();
      items.forEach(function(it){var hit=!q||it.textContent.toLowerCase().indexOf(q)>-1;it.style.display=hit?'':'none';if(q&&hit&&it.tagName==='DETAILS')it.open=true;});});}
  // Download: Betriebssystem erkennen, neueste Version holen
  var ua=navigator.userAgent,pf=(navigator.userAgentData&&navigator.userAgentData.platform)||navigator.platform||'';
  var mobile=/Android|iPhone|iPad|iPod/.test(ua)||(/Mac/.test(pf)&&navigator.maxTouchPoints>1);
  var os=mobile?'':/Win/i.test(pf)?'win':/Mac/i.test(pf)?'mac':/Linux|X11/i.test(pf+ua)?'linux':'';
  d.querySelectorAll('[data-os]').forEach(function(el){if(el.dataset.os===os)el.classList.add('mine')});
  var OS={
    mac:{n:'macOS',a:'-arm64.zip',h:'installation.html#mac',s:EN?'Free and open source (GPL 3) · Apple Silicon (M1 or newer)':'Kostenlos und quelloffen (GPL 3) · Apple Silicon (M1 oder neuer)'},
    win:{n:'Windows',a:'-windows-x64.zip',h:'installation.html#windows',s:EN?'Free and open source (GPL 3) · Windows 10 and 11 (64-bit) · Preview':'Kostenlos und quelloffen (GPL 3) · Windows 10 und 11 (64 Bit) · Vorabversion'},
    linux:{n:'Linux',a:'-linux-x64.tar.gz',h:'installation.html#linux',s:EN?'Free and open source (GPL 3) · Linux x86-64 · Work in progress':'Kostenlos und quelloffen (GPL 3) · Linux x86-64 · Entwicklungsstand'}};
  var cur=OS[os]||OS.mac,dmain=d.getElementById('dl-main'),note=d.getElementById('dl-note');
  if(dmain){dmain.textContent=EN?'Download for '+cur.n:'Für '+cur.n+' laden';dmain.href='download.html#'+(os==='win'?'windows':OS[os]?os:'mac');}
  if(note&&OS[os]){note.textContent=cur.s+' · ';var ia=d.createElement('a');ia.href=cur.h;ia.textContent=EN?'Installation guide':'Installationsanleitung';note.appendChild(ia);}
  function release(cb){
    try{var c=sessionStorage.getItem('nb-rel');if(c)return cb(JSON.parse(c))}catch(e){}
    fetch('https://api.github.com/repos/eliasheese/notizbuch/releases/latest',{headers:{Accept:'application/vnd.github+json'}})
      .then(function(r){return r.ok?r.json():null}).then(function(r){
        if(!r||!r.tag_name)return;
        var o={tag:r.tag_name,assets:(r.assets||[]).map(function(x){return{n:x.name,u:x.browser_download_url}})};
        try{sessionStorage.setItem('nb-rel',JSON.stringify(o))}catch(e){}
        cb(o)}).catch(function(){});
  }
  function asset(o,suffix){for(var i=0;i<o.assets.length;i++)if(o.assets[i].n.slice(-suffix.length)===suffix)return o.assets[i].u;return''}
  if(dmain||d.querySelector('[data-ver],[data-asset]'))release(function(o){
    d.querySelectorAll('[data-ver],#dl-ver').forEach(function(el){el.textContent=o.tag});
    d.querySelectorAll('[data-asset]').forEach(function(el){var u=asset(o,el.dataset.asset);if(u)el.href=u});
    if(dmain){var u=asset(o,cur.a);if(u)dmain.href=u}
  });
    // Neues: Release-Notes von GitHub holen und anstelle des beim Bau erzeugten Stands zeigen
    var rl=d.getElementById('rel-list');
    if(rl)loadReleases(rl);
  }

  // ---- Release-Notes: sicheres Markdown (nur DOM-Knoten und textContent, kein innerHTML)
  var REPO='https://github.com/eliasheese/notizbuch';
  function safeHref(u){return /^https?:\/\//i.test(u)?u:''}
  function el(tag,cls,txt){var e=d.createElement(tag);if(cls)e.className=cls;if(txt!=null)e.textContent=txt;return e}
  function link(href,txt,cls){var a=el('a',cls,txt);a.href=href;a.rel='noopener noreferrer';return a}
  var INL=/(`[^`\n]+`)|\[([^\]\n]+)\]\(([^)\s]+)\)|\*\*([^*\n]+)\*\*|(?<![\w*])\*([^*\s][^*\n]*?)\*(?![\w*])|(https?:\/\/[^\s)<]+)|(?<![\w\/&])#(\d+)\b|\b((?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{7,40})\b/g;
  function inline(parent,t){
    var pos=0,m;INL.lastIndex=0;
    while((m=INL.exec(t))){
      if(m.index>pos)parent.appendChild(d.createTextNode(t.slice(pos,m.index)));
      if(m[1])parent.appendChild(el('code',null,m[1].slice(1,-1)));
      else if(m[2]!=null){var h=safeHref(m[3]);if(h)parent.appendChild(link(h,m[2]));else parent.appendChild(d.createTextNode(m[2]))}
      else if(m[4])parent.appendChild(el('b',null,m[4]));
      else if(m[5])parent.appendChild(el('i',null,m[5]));
      else if(m[6])parent.appendChild(link(m[6],m[6]));
      else if(m[7])parent.appendChild(link(REPO+'/issues/'+m[7],'#'+m[7],'ref'));
      else if(m[8]){var a=link(REPO+'/commit/'+m[8],'','ref');a.appendChild(el('code',null,m[8].slice(0,7)));parent.appendChild(a)}
      pos=m.index+m[0].length;
    }
    if(pos<t.length)parent.appendChild(d.createTextNode(t.slice(pos)));
  }
  function markdown(md){
    var root=d.createDocumentFragment(),L=md.replace(/\r/g,'').split('\n'),i=0,first=true,m;
    var LI=/^\s*([-*+]|\d+\.)\s+/;
    while(i<L.length){
      var s=L[i].trim();
      if(!s){i++;continue}
      if((m=/^(#{1,6})\s+(.*)/.exec(s))){
        if(first&&m[1].length===1){i++;first=false;continue}
        var h=el(m[1].length<=2?'h3':'h4');inline(h,m[2]);root.appendChild(h);i++;first=false;continue}
      first=false;
      if(s.indexOf('```')===0){var buf=[];i++;while(i<L.length&&L[i].trim().indexOf('```')!==0)buf.push(L[i++]);i++;var pre=el('pre');pre.appendChild(el('code',null,buf.join('\n')));root.appendChild(pre);continue}
      if(LI.test(L[i])){
        var ord=/^\d+\./.test(s),items=[];
        while(i<L.length&&(LI.test(L[i])&&!(/^ {2}/.test(L[i])&&items.length)||(/^ {2}/.test(L[i])&&L[i].trim()&&items.length))){
          if(LI.test(L[i])&&!(/^ {2}/.test(L[i])&&items.length))items.push(L[i].replace(LI,''));else items[items.length-1]+=' '+L[i].trim();i++}
        var ul=el(ord?'ol':'ul');items.forEach(function(x){var li=el('li');inline(li,x);ul.appendChild(li)});root.appendChild(ul);continue}
      if(s[0]==='>'){var q=[];while(i<L.length&&L[i].trim()[0]==='>')q.push(L[i++].trim().replace(/^>\s?/,''));var bq=el('blockquote');inline(bq,q.join(' '));root.appendChild(bq);continue}
      if(/^-{3,}$/.test(s)){i++;continue}
      var pb=[];while(i<L.length&&L[i].trim()&&!/^(#{1,6}\s|```|([-*+]|\d+\.)\s|>)/.test(L[i].trim()))pb.push(L[i++].trim());
      var p=el('p');inline(p,pb.join(' '));root.appendChild(p);
    }
    return root;
  }
  function verKey(t){return (t.replace(/^v/,'').match(/\d+/g)||[]).map(Number)}
  function cmpVer(a,b){var x=verKey(a.tag_name),y=verKey(b.tag_name);for(var i=0;i<Math.max(x.length,y.length);i++){var d1=(y[i]||0)-(x[i]||0);if(d1)return d1}return 0}
  function fmtDate(iso){var t=new Date(iso);return isNaN(t)?'':(EN?t.toLocaleDateString('en-US',{month:'long',day:'numeric',year:'numeric'}):t.toLocaleDateString('de-DE',{day:'2-digit',month:'2-digit',year:'numeric'}))}
  function loadReleases(list){
    function get(cb){
      try{var c=sessionStorage.getItem('nb-rels');if(c)return cb(JSON.parse(c))}catch(e){}
      fetch('https://api.github.com/repos/eliasheese/notizbuch/releases?per_page=100',{headers:{Accept:'application/vnd.github+json'}})
        .then(function(r){return r.ok?r.json():null}).then(function(r){
          if(!r)return;
          var o=r.filter(function(x){return !x.draft&&!x.prerelease&&/^v?\d+\.\d+/.test(x.tag_name)&&x.body})
                 .map(function(x){return{tag_name:x.tag_name,published_at:x.published_at,body:x.body}});
          try{sessionStorage.setItem('nb-rels',JSON.stringify(o))}catch(e){}
          cb(o)}).catch(function(){});
    }
    get(function(rels){
      if(!rels||!rels.length||!list.isConnected)return;
      rels=rels.slice().sort(cmpVer);
      var open={},had=list.querySelectorAll('details');
      Array.prototype.forEach.call(had,function(x){open[x.dataset.tag]=x.open});
      var anyHad=had.length>0,frag=d.createDocumentFragment();
      rels.forEach(function(r,idx){
        var tag=r.tag_name.replace(/^v/,''),det=el('details','rel');det.dataset.tag=tag;
        det.open=anyHad&&(tag in open)?open[tag]:idx===0;
        var sm=el('summary');sm.appendChild(el('span','rv-title','Version '+tag));sm.appendChild(el('span','rv-date',fmtDate(r.published_at)));det.appendChild(sm);
        var body=el('div','rel-body');body.appendChild(markdown(r.body));det.appendChild(body);frag.appendChild(det)});
      list.replaceChildren(frag);
    });
  }

  // ---- Seitenwechsel ohne Neuladen: Seiten kommen aus dem Speicher (vorgeladen), sonst per fetch
  var pages={},pending={};
  function key(u){var p=u.pathname;if(p.slice(-1)==='/')p+='index.html';else if(!/\.[^/]*$/.test(p))p+='.html';return p}
  function internal(u){return u.origin===location.origin&&/(\.html|\/|^[^.]*)$/.test(u.pathname)&&!/\.[a-z0-9]+$/i.test(u.pathname.replace(/\.html$/,''))}
  function load(u){
    var k=key(u);
    if(pages[k])return Promise.resolve(pages[k]);
    if(pending[k])return pending[k];
    return pending[k]=fetch(k,{credentials:'same-origin'}).then(function(r){
      if(!r.ok||!/html/.test(r.headers.get('content-type')||''))throw 0;return r.text();
    }).then(function(t){delete pending[k];return pages[k]=t},function(e){delete pending[k];throw e});
  }
  function markNav(){
    var cur=key(location);
    d.querySelectorAll('header.nav nav a').forEach(function(a){
      var u=new URL(a.getAttribute('href'),location.href);
      if(!a.classList.contains('cta')&&!a.classList.contains('gh-link')&&key(u)===cur)a.setAttribute('aria-current','page');else a.removeAttribute('aria-current');
    });
  }
  function show(html,hash,y){
    var doc=new DOMParser().parseFromString(html,'text/html'),nm=doc.querySelector('main');
    if(!nm)throw 0;
    cleanups.splice(0).forEach(function(f){f()});
    d.title=doc.title;
    var sw0=d.querySelector('.lang-sw'),sw1=doc.querySelector('.lang-sw');if(sw0&&sw1)sw0.setAttribute('href',sw1.getAttribute('href'));  // Umschalter zeigt auf die gleiche Seite in der anderen Sprache
    var md=doc.querySelector('meta[name=description]'),cd=d.querySelector('meta[name=description]');
    if(md&&cd)cd.content=md.content;
    d.querySelector('main').replaceWith(d.importNode(nm,true));
    if(nav)nav.classList.remove('open');if(b)b.setAttribute('aria-expanded','false');
    markNav();initPage();
    var t=hash&&d.getElementById(decodeURIComponent(hash.slice(1)));
    if(t)t.scrollIntoView({behavior:'instant'});else scrollTo({top:y||0,behavior:'instant'});
    // Seitenwechsel: Was schon im Bild ist, startet sofort sichtbar (ab 60 % Deckkraft, ohne Verzögerung)
    // und läuft dann in voller Länge ein; Einblenden beim Scrollen bleibt für alles darunter.
    var nm2=d.querySelector('main');nm2.classList.add('swapped');
    var vis=[];nm2.querySelectorAll('.rv').forEach(function(el){var r=el.getBoundingClientRect();if(r.top<innerHeight&&r.bottom>0){el.style.transition='none';el.classList.add('now');vis.push(el)}});
    void nm2.offsetWidth;vis.forEach(function(el){el.style.transition='';el.classList.add('in')});
  }
  var busy=0;
  function go(u,push){
    var id=++busy,y0=scrollY;
    load(u).then(function(html){
      if(id!==busy)return;
      if(push){history.replaceState({y:y0},'');history.pushState({y:0},'',u.href)}
      show(html,u.hash,push?0:(history.state&&history.state.y));
    }).catch(function(){location.href=u.href});
  }
  d.addEventListener('click',function(e){
    if(e.defaultPrevented||e.button||e.metaKey||e.ctrlKey||e.shiftKey||e.altKey)return;
    var a=e.target.closest&&e.target.closest('a[href]');
    if(!a||(a.target&&a.target!=='_self')||a.hasAttribute('download')||a.rel==='external')return;
    if(a.classList.contains('lang-sw')){try{localStorage.setItem('nb-lang',a.dataset.lang)}catch(_){}return}  // Sprachwechsel: normal laden, Wahl merken
    var u=new URL(a.href,location.href);
    if(!internal(u))return;
    if(key(u)===key(location)&&(u.hash||u.search===location.search)&&u.hash)return; // Sprung innerhalb der Seite: Browser erledigt das
    e.preventDefault();go(u,true);
  });
  addEventListener('popstate',function(){go(new URL(location.href),false)});
  if('scrollRestoration' in history)history.scrollRestoration='manual';
  history.replaceState({y:scrollY},'');
  addEventListener('beforeunload',function(){history.replaceState({y:scrollY},'')});
  markNav();initPage();

  // Alle Unterseiten nach dem Laden still im Hintergrund holen
  function warm(){
    var c=navigator.connection||{};if(c.saveData||/(^|-)2g$/.test(c.effectiveType||''))return;
    var list=[];
    d.querySelectorAll('header.nav nav a[href]:not(.lang-sw),footer a[href]').forEach(function(a){
      var u=new URL(a.getAttribute('href'),location.href);
      if(!internal(u))return;var k=key(u);
      if(k!==key(location)&&list.indexOf(k)<0)list.push(k);
    });
    (function next(){var k=list.shift();if(!k)return;
      load(new URL(k,location.href)).catch(function(){}).then(function(){idle(next)});})();
  }
  function idle(f){window.requestIdleCallback?requestIdleCallback(f,{timeout:3000}):setTimeout(f,300)}
  function start(){idle(warm)}
  if(d.readyState==='complete')setTimeout(start,500);else addEventListener('load',function(){setTimeout(start,500)});
  // eigene Startseite gleich merken
  pages[key(location)]='<!DOCTYPE html>'+d.documentElement.outerHTML;
})();
