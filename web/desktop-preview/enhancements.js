/* AURIX Desktop Preview 0.2 enhancements */
(function(){
"use strict";
var $=function(s,r){return (r||document).querySelector(s)};
var $$=function(s,r){return Array.prototype.slice.call((r||document).querySelectorAll(s))};
var extra=[
["notes","Notes","📝"],["calculator","Calculator","🧮"],["calendar-app","Calendar","▦"],["browser","Web Browser","🌐"]
];
var z=60,notesText="Welcome to AURIX Notes.\n\nWrite something here…",calcText="",currentMonth=new Date();
function toast2(s){var t=$("#toast");if(!t)return;t.textContent=s;t.classList.add("show");clearTimeout(window._aurixToast2);window._aurixToast2=setTimeout(function(){t.classList.remove("show")},2200)}
function makeWindow(id,title,icon,body){
var old=$("#win-"+id);if(old){old.classList.remove("hidden");old.style.zIndex=++z;return}
var w=document.createElement("section");w.className="window";w.id="win-"+id;w.style.zIndex=++z;w.style.width="min(680px, calc(100vw - 28px))";
w.innerHTML='<div class="titlebar"><span class="wtitle">'+icon+'　'+title+'</span><div class="wactions"><button data-min>−</button><button data-max>□</button><button class="close" data-close>×</button></div></div><div class="body">'+body+'</div>';
$("#windows").appendChild(w);
w.addEventListener("pointerdown",function(){w.style.zIndex=++z});
w.querySelector("[data-close]").onclick=function(){w.remove()};
w.querySelector("[data-min]").onclick=function(){w.classList.add("hidden")};
w.querySelector("[data-max]").onclick=function(){w.classList.toggle("max")};
var bar=w.querySelector(".titlebar");
bar.addEventListener("pointerdown",function(e){if(e.target.closest("button")||w.classList.contains("max"))return;var r=w.getBoundingClientRect(),sx=e.clientX,sy=e.clientY;function move(ev){w.style.left=(r.left+ev.clientX-sx+r.width/2)+"px";w.style.top=(r.top+ev.clientY-sy+r.height/2)+"px";w.style.transform="translate(-50%,-50%)"}function up(){window.removeEventListener("pointermove",move);window.removeEventListener("pointerup",up)}window.addEventListener("pointermove",move);window.addEventListener("pointerup",up)});
$("#activeName").textContent=title;
return w;
}
function openExtra(id){
if(id==="notes"){
var w=makeWindow("notes","Notes","📝",'<textarea id="aurix-notes" style="width:100%;height:100%;min-height:280px;resize:none;background:#080e1d;border:0;border-radius:0;padding:17px;font:14px/1.7 ui-monospace,monospace"></textarea>');
var a=$("#aurix-notes",w);a.value=notesText;a.oninput=function(){notesText=a.value};
}
if(id==="calculator"){
var keys=["C","±","%","÷","7","8","9","×","4","5","6","−","1","2","3","+","0",".","="];
var w=makeWindow("calculator","Calculator","🧮",'<div style="max-width:340px;margin:auto"><input id="calc-display" readonly value="0" style="width:100%;height:65px;text-align:right;font-size:26px;margin-bottom:9px"><div id="calc-keys" style="display:grid;grid-template-columns:repeat(4,1fr);gap:7px"></div></div>');
var grid=$("#calc-keys",w),display=$("#calc-display",w),expr="";
grid.innerHTML=keys.map(function(k){return '<button data-key="'+k+'" style="height:51px;font-size:17px">'+k+'</button>'}).join("");
grid.addEventListener("click",function(e){var b=e.target.closest("[data-key]");if(!b)return;var k=b.dataset.key;if(k==="C"){expr="";display.value="0";return}if(k==="="){var parts=expr.match(/-?\d+(?:\.\d+)?|[+×÷−]/g)||[];if(parts.length>=3){var n=Number(parts[0]),i=1;while(i<parts.length){var op=parts[i],v=Number(parts[i+1]);if(op==="+")n+=v;else if(op==="−")n-=v;else if(op==="×")n*=v;else if(op==="÷")n=v===0?NaN:n/v;i+=2}expr=Number.isFinite(n)?String(n):"";display.value=expr||"Error"}return}if(k==="±"){if(expr.charAt(0)==="-")expr=expr.slice(1);else expr="-"+expr;display.value=expr;return}expr+=k;display.value=expr});
}
if(id==="calendar-app"){
var w=makeWindow("calendar-app","Calendar","▦",'<div style="display:flex;gap:8px;align-items:center;margin-bottom:14px"><button id="cal-prev">←</button><b id="cal-title" style="flex:1;text-align:center"></b><button id="cal-next">→</button></div><div id="cal-grid" style="display:grid;grid-template-columns:repeat(7,1fr);gap:5px;text-align:center"></div><p class="muted" id="cal-info"></p>');
function draw(){var y=currentMonth.getFullYear(),m=currentMonth.getMonth(),first=new Date(y,m,1).getDay(),days=new Date(y,m+1,0).getDate(),today=new Date();$("#cal-title",w).textContent=currentMonth.toLocaleDateString(undefined,{month:"long",year:"numeric"});var h=["S","M","T","W","T","F","S"].map(function(x){return '<span class="muted">'+x+'</span>'}).join("");for(var i=0;i<first;i++)h+="<span></span>";for(var d=1;d<=days;d++)h+='<button style="padding:7px 0" '+(y===today.getFullYear()&&m===today.getMonth()&&d===today.getDate()?'class="today"':'')+' data-day="'+d+'">'+d+"</button>";$("#cal-grid",w).innerHTML=h;$("#cal-info",w).textContent=today.toLocaleDateString(undefined,{weekday:"long",month:"long",day:"numeric",year:"numeric"})}
$("#cal-prev",w).onclick=function(){currentMonth.setMonth(currentMonth.getMonth()-1);draw()};$("#cal-next",w).onclick=function(){currentMonth.setMonth(currentMonth.getMonth()+1);draw()};$("#cal-grid",w).onclick=function(e){var b=e.target.closest("[data-day]");if(b)$("#cal-info",w).textContent=new Date(currentMonth.getFullYear(),currentMonth.getMonth(),Number(b.dataset.day)).toDateString()};draw();
}
if(id==="browser"){
var w=makeWindow("browser","Web Browser","🌐",'<div style="display:flex;gap:7px;margin-bottom:12px"><button id="browser-back">←</button><input id="browser-url" value="aurix://welcome" style="flex:1"><button id="browser-go">Go</button></div><div id="browser-content" style="background:#f1f5fb;color:#1b2940;border-radius:10px;padding:24px;min-height:230px"><div style="font-size:30px">✦ AURIX</div><h2>Welcome to AURIX Web</h2><p>This is a local browser mockup, not an internet-connected browser.</p></div>');
$("#browser-go",w).onclick=function(){$("#browser-content",w).innerHTML="<h2>Local preview</h2><p>This browser prototype does not fetch external websites.</p><p></p>";$("p:last-child",w).textContent="Address: "+$("#browser-url",w).value};
$("#browser-back",w).onclick=function(){$("#browser-url",w).value="aurix://welcome";$("#browser-content",w).innerHTML="<h2>Welcome to AURIX Web</h2><p>Local mock page.</p>"};
}
}
var appGrid=$("#appgrid");if(appGrid){extra.forEach(function(a){var b=document.createElement("button");b.className="apptile";b.dataset.extraApp=a[0];b.innerHTML="<span>"+a[2]+"</span><b>"+a[1]+"</b><small>Open app</small>";appGrid.appendChild(b)});appGrid.addEventListener("click",function(e){var b=e.target.closest("[data-extra-app]");if(b){openExtra(b.dataset.extraApp);$("#launcher").style.display="none"}})}
var dock=$("#dock");if(dock){extra.forEach(function(a){if(a[0]==="calendar-app")return;var b=document.createElement("button");b.className="dockbtn";b.dataset.extraApp=a[0];b.title=a[1];b.textContent=a[2];dock.appendChild(b)});dock.addEventListener("click",function(e){var b=e.target.closest("[data-extra-app]");if(b)openExtra(b.dataset.extraApp)})}
var icons=$("#icons");if(icons){var n=document.createElement("button");n.className="deskicon";n.dataset.extraApp="notes";n.innerHTML="<b>📝</b>Notes";icons.appendChild(n);icons.addEventListener("click",function(e){var b=e.target.closest("[data-extra-app]");if(b)openExtra(b.dataset.extraApp)})}
document.addEventListener("keydown",function(e){if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==="n"){e.preventDefault();openExtra("notes")}});
/* Upgrade Files preview with a local, in-memory virtual folder list. */
var fs={"/":["Documents","Downloads","Pictures","Welcome.txt","aurix-notes.md"],"/Documents":["Project brief.txt","Ideas.txt"],"/Downloads":[],"/Pictures":[]};
var filesObserver=new MutationObserver(function(records){records.forEach(function(rec){rec.addedNodes.forEach(function(node){if(!node.querySelector||!node.id||node.id!=="win-files")return;var w=node,body=$(".body",w);if(!body)return;var path="/";function render(){var list=$("#file-list",w);if(!list){list=document.createElement("div");list.id="file-list";body.appendChild(list)}list.innerHTML="";$("#file-path",w).textContent="Home "+(path==="/"?"":path);(fs[path]||[]).forEach(function(name){var isDir=!!fs[path+(path==="/"? "":"/")+name],row=document.createElement("div");row.className="row";row.innerHTML='<span>'+ (isDir?"📁":"📄")+'</span><b></b><span class="right">'+(isDir?"Folder":"Text file")+'</span>';$("b",row).textContent=name;row.ondblclick=function(){if(isDir){path+=(path==="/"?"":"/")+name;render()}else toast2("Previewing "+name+" (virtual file)")};list.appendChild(row)})}var oldList=$("#fileList",w);if(oldList)oldList.style.display="none";var up=$("#file-up",w)||$("#back",w),nf=$("#file-new-folder",w)||$("#newfolder",w),nt=$("#file-new-text",w),search=$("#file-search",w);if(!nt){nt=document.createElement("button");nt.textContent="＋ Text file";var toolbar=$(".toolbar",w);if(toolbar)toolbar.appendChild(nt)}if(!search){search=document.createElement("input");search.id="file-search";search.placeholder="Search";search.style.maxWidth="150px";var toolbar2=$(".toolbar",w);if(toolbar2)toolbar2.appendChild(search)}if(up)up.onclick=function(){path=path==="/"?"/":path.slice(0,path.lastIndexOf("/"))||"/";render()};if(nf)nf.onclick=function(){var name=prompt("New folder name");if(!name)return;var key=path+(path==="/"? "":"/")+name;if(fs[key])return toast2("Folder already exists");fs[key]=[];fs[path].push(name);render()};if(nt)nt.onclick=function(){var name=prompt("New text file name","New file.txt");if(!name)return;fs[path].push(name);render()};if(search)search.oninput=function(){render()};render()})})});
var winRoot=$("#windows");if(winRoot)filesObserver.observe(winRoot,{childList:true});
/* Add a workspace selector and notification toast entry point. */
var topRight=$("#topbar .top-right");if(topRight){var notify=document.createElement("button");notify.className="topbtn";notify.title="Notifications";notify.textContent="♧";notify.onclick=function(){toast2("You're all caught up")};topRight.insertBefore(notify,topRight.firstChild)}
})();
