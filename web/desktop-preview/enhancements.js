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
/* Interactive AuriFiles virtual filesystem. All entries are local demo data. */
var fs={
"/":{
"Documents":{type:"dir"},
"Downloads":{type:"dir"},
"Pictures":{type:"dir"},
"Welcome.txt":{type:"file",content:"Welcome to AURIX!\\n\\nThis is the AuriFiles virtual filesystem preview.\\nYour real host files are not accessed."},
"aurix-notes.md":{type:"file",content:"# AURIX Notes\\n\\nA lightweight, Rust-first operating system project.\\n\\nThis file exists only in the browser preview."}
},
"/Documents":{
"Project brief.txt":{type:"file",content:"AURIX OS — Project Brief\\n\\nA Rust-first userspace with a lightweight desktop, native apps and a universal virtual GPU layer."},
"Ideas.txt":{type:"file",content:"Ideas for AURIX\\n\\n• Native Wayland applications\\n• Fast startup\\n• Hardware acceleration with safe fallbacks"}
},
"/Downloads":{},
"/Pictures":{}
};
function cleanName(value){return String(value||"").trim().replace(/[\\\\/\\x00-\\x1f]/g,"").slice(0,80)}
function joinPath(base,name){return (base==="/"?"":base)+"/"+name}
var filesObserver=new MutationObserver(function(records){
records.forEach(function(rec){rec.addedNodes.forEach(function(node){
if(!node.querySelector||node.id!=="win-files")return;
var w=node,body=$(".body",w);if(!body||w.dataset.filesReady)return;w.dataset.filesReady="1";
var path="/",selected="";
body.innerHTML='<div class="toolbar" style="flex-wrap:wrap"><button id="file-up">← Back</button><button id="file-new-folder">＋ Folder</button><button id="file-new-text">＋ Text file</button><input id="file-search" class="search" style="flex:1;min-width:120px;margin:0" placeholder="Search this folder…"></div><div id="file-path" class="muted" style="margin:4px 0 12px">Home</div><div id="file-list"></div><div id="file-preview" style="display:none;margin-top:14px;padding:14px;border:1px solid var(--line);border-radius:10px"><div style="display:flex;justify-content:space-between;gap:8px;align-items:center"><b id="file-preview-name"></b><button id="file-preview-close">Close</button></div><pre id="file-preview-text" style="white-space:pre-wrap;overflow-wrap:anywhere;font:13px/1.6 ui-monospace,monospace"></pre></div><p class="muted" style="margin-top:14px">Virtual demo filesystem · changes reset when this page reloads.</p>';
var list=$("#file-list",w),crumb=$("#file-path",w),search=$("#file-search",w),preview=$("#file-preview",w);
function render(){
crumb.textContent="Home"+(path==="/"?"":path);
var entries=fs[path]||{},q=search.value.trim().toLowerCase();
list.innerHTML="";
var names=Object.keys(entries).filter(function(name){return name.toLowerCase().includes(q)}).sort(function(a,b){var ad=entries[a].type==="dir",bd=entries[b].type==="dir";return ad===bd?a.localeCompare(b):ad?-1:1});
if(!names.length){var empty=document.createElement("p");empty.className="muted";empty.textContent=q?"No matching items.":"This folder is empty.";list.appendChild(empty)}
names.forEach(function(name){
var item=entries[name],button=document.createElement("button");button.type="button";button.className="row";button.style.width="100%";button.style.textAlign="left";button.style.borderRadius="0";button.style.background=selected===name?"#91a3ff22":"transparent";button.dataset.fileName=name;
var glyph=document.createElement("span");glyph.textContent=item.type==="dir"?"📁":"📄";
var label=document.createElement("b");label.textContent=name;
var meta=document.createElement("span");meta.className="right";meta.textContent=item.type==="dir"?"Folder":"Text file";
button.appendChild(glyph);button.appendChild(label);button.appendChild(meta);
button.addEventListener("click",function(){
selected=name;
if(item.type==="dir"){path=joinPath(path,name);selected="";preview.style.display="none";search.value="";render();return}
$("#file-preview-name",w).textContent=name;
$("#file-preview-text",w).textContent=item.content||"";
preview.style.display="block";
renderSelection();
});
list.appendChild(button);
});
}
function renderSelection(){list.querySelectorAll("[data-file-name]").forEach(function(el){el.style.background=el.dataset.fileName===selected?"#91a3ff22":"transparent"})}
$("#file-up",w).onclick=function(){if(path==="/"){toast2("Already at Home");return}path=path.slice(0,path.lastIndexOf("/"))||"/";selected="";preview.style.display="none";search.value="";render()};
$("#file-new-folder",w).onclick=function(){var name=cleanName(prompt("Folder name"));if(!name)return;var entries=fs[path];if(Object.prototype.hasOwnProperty.call(entries,name)){toast2("An item with that name already exists");return}entries[name]={type:"dir"};fs[joinPath(path,name)]={};render();toast2("Folder created")};
$("#file-new-text",w).onclick=function(){var name=cleanName(prompt("Text file name","New file.txt"));if(!name)return;var entries=fs[path];if(Object.prototype.hasOwnProperty.call(entries,name)){toast2("An item with that name already exists");return}entries[name]={type:"file",content:""};render();$("#file-preview-name",w).textContent=name;$("#file-preview-text",w).textContent="";preview.style.display="block";toast2("Text file created")};
$("#file-preview-close",w).onclick=function(){preview.style.display="none";selected="";render()};
search.addEventListener("input",render);
render();
})})});
var winRoot=$("#windows");if(winRoot)filesObserver.observe(winRoot,{childList:true});
/* Add a workspace selector and notification toast entry point. */
var topRight=$("#topbar .top-right");if(topRight){var notify=document.createElement("button");notify.className="topbtn";notify.title="Notifications";notify.textContent="♧";notify.onclick=function(){toast2("You're all caught up")};topRight.insertBefore(notify,topRight.firstChild)}
})();
