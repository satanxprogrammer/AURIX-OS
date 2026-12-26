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
var w=makeWindow("browser","AURIX Web Browser","🌐",'<div style="display:flex;gap:6px;align-items:center;flex-wrap:wrap;margin-bottom:8px"><button id="browser-back" title="Back">←</button><button id="browser-forward" title="Forward">→</button><button id="browser-reload" title="Reload">⟳</button><button id="browser-home" title="Home">⌂</button><input id="browser-url" value="" aria-label="Website address" placeholder="Search DuckDuckGo or enter a website address" style="flex:1;min-width:160px"><button id="browser-go">Go</button><button id="browser-external" title="Open current page in a separate tab">↗</button></div><div id="browser-status" class="muted" style="font-size:11px;margin:0 0 8px">AURIX Browser · Ready</div><div id="browser-content" style="height:calc(100% - 58px);min-height:260px;background:#fff;color:#17243a;border-radius:9px;overflow:hidden"><div id="browser-homepage" style="height:100%;min-height:260px;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:24px;background:radial-gradient(ellipse at 50% 20%,#dce8ff,#f7f9ff 65%)"><div style="font-size:46px">✦</div><h1 style="margin:8px 0;color:#182544">AURIX Web</h1><p style="color:#52617c">Browse the web inside your desktop window.</p><div style="display:flex;gap:8px;flex-wrap:wrap;justify-content:center;margin-top:12px"><button data-browser-site="https://duckduckgo.com/">DuckDuckGo</button><button data-browser-site="https://wikipedia.org/">Wikipedia</button><button data-browser-site="https://github.com/">GitHub</button></div></div><iframe id="browser-frame" title="Web page" style="display:none;width:100%;height:100%;min-height:260px;border:0;background:white" referrerpolicy="strict-origin-when-cross-origin" allow="fullscreen; clipboard-read; clipboard-write"></iframe></div><p class="muted" style="font-size:10px;margin:7px 0 0">Some websites block being shown inside other sites. If a page refuses to load, use ↗ to open it separately. This preview uses your host browser engine; it is not a standalone browser engine.</p>');
var address=$("#browser-url",w),status=$("#browser-status",w),frame=$("#browser-frame",w),home=$("#browser-homepage",w),history=[],index=-1,currentUrl="";
function setStatus(s){status.textContent=s}
function normalise(value){
var target;
try{
if(!/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(value)&&/\s/.test(value)){target=new URL("https://duckduckgo.com/?q="+encodeURIComponent(value))}
else{target=new URL(/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(value)?value:"https://"+value)}
}catch(_){return null}
if(target.protocol!=="https:"&&target.protocol!=="http:")return null;
if(target.username||target.password)return null;
return target.href;
}
function showHome(){currentUrl="";address.value="";frame.style.display="none";frame.removeAttribute("src");home.style.display="flex";setStatus("AURIX Browser · Home")}
function load(url,add){
if(!url){setStatus("Enter a valid HTTP or HTTPS address.");return}
currentUrl=url;address.value=url;home.style.display="none";frame.style.display="block";
if(add!==false){history=history.slice(0,index+1);history.push(url);index=history.length-1}
setStatus("Loading inside AURIX Browser: "+url);
frame.src=url;
}
frame.addEventListener("load",function(){if(currentUrl)setStatus("Page loaded · "+currentUrl+" · Some sites may restrict embedded browsing.")});
$("#browser-go",w).onclick=function(){var url=normalise(address.value.trim());if(!url){setStatus("That address is invalid. Use an HTTP or HTTPS website.");return}load(url,true)};
address.addEventListener("keydown",function(e){if(e.key==="Enter")$("#browser-go",w).click()});
$("#browser-home",w).onclick=showHome;
$("#browser-back",w).onclick=function(){if(index>0){index--;load(history[index],false)}else setStatus("No previous page in this browser session.")};
$("#browser-forward",w).onclick=function(){if(index<history.length-1){index++;load(history[index],false)}else setStatus("No forward page in this browser session.")};
$("#browser-reload",w).onclick=function(){if(currentUrl)load(currentUrl,false);else showHome()};
$("#browser-external",w).onclick=function(){if(currentUrl)window.open(currentUrl,"_blank","noopener,noreferrer");else setStatus("Open a website first.")};
$("#browser-content",w).addEventListener("click",function(e){var b=e.target.closest("[data-browser-site]");if(b)load(b.dataset.browserSite,true)});
setStatus("Network: "+(navigator.onLine?"online":"offline")+" · Start with a search or website address.");
window.addEventListener("online",function(){if(w.isConnected)setStatus("Network online.")});
window.addEventListener("offline",function(){if(w.isConnected)setStatus("Network offline.")});
}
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
body.innerHTML='<div class="toolbar" style="flex-wrap:wrap"><button id="file-up">← Back</button><button id="file-new-folder">＋ Folder</button><button id="file-new-text">＋ Text file</button><input id="file-search" class="search" style="flex:1;min-width:120px;margin:0" placeholder="Search this folder…"></div><div id="file-path" class="muted" style="margin:4px 0 12px">Home</div><div id="file-list"></div><div id="file-preview" style="display:none;margin-top:14px;padding:14px;border:1px solid var(--line);border-radius:10px"><div style="display:flex;justify-content:space-between;gap:8px;align-items:center;flex-wrap:wrap"><b id="file-preview-name"></b><div class="toolbar"><button id="file-rename">Rename</button><button id="file-delete">Delete</button><button id="file-preview-close">Close</button></div></div><textarea id="file-preview-text" style="width:100%;min-height:190px;margin-top:10px;resize:vertical;white-space:pre-wrap;overflow-wrap:anywhere;font:13px/1.6 ui-monospace,monospace;background:#080e1d;color:inherit;border:1px solid var(--line);border-radius:8px;padding:12px"></textarea><div style="display:flex;justify-content:flex-end;margin-top:8px"><button id="file-save">Save changes</button></div></div><p class="muted" style="margin-top:14px">Virtual demo filesystem · changes reset when this page reloads.</p>';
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
$("#file-preview-text",w).value=item.content||"";
preview.style.display="block";
renderSelection();
});
list.appendChild(button);
});
}
function renderSelection(){list.querySelectorAll("[data-file-name]").forEach(function(el){el.style.background=el.dataset.fileName===selected?"#91a3ff22":"transparent"})}
$("#file-up",w).onclick=function(){if(path==="/"){toast2("Already at Home");return}path=path.slice(0,path.lastIndexOf("/"))||"/";selected="";preview.style.display="none";search.value="";render()};
$("#file-new-folder",w).onclick=function(){var name=cleanName(prompt("Folder name"));if(!name)return;var entries=fs[path];if(Object.prototype.hasOwnProperty.call(entries,name)){toast2("An item with that name already exists");return}entries[name]={type:"dir"};fs[joinPath(path,name)]={};render();toast2("Folder created")};
$("#file-new-text",w).onclick=function(){var name=cleanName(prompt("Text file name","New file.txt"));if(!name)return;var entries=fs[path];if(Object.prototype.hasOwnProperty.call(entries,name)){toast2("An item with that name already exists");return}entries[name]={type:"file",content:""};render();$("#file-preview-name",w).textContent=name;$("#file-preview-text",w).value="";selected=name;preview.style.display="block";toast2("Text file created")};
$("#file-preview-close",w).onclick=function(){preview.style.display="none";selected="";render()};
$("#file-save",w).onclick=function(){if(!selected||!fs[path][selected]||fs[path][selected].type!=="file")return;fs[path][selected].content=$("#file-preview-text",w).value;toast2("File saved in preview")};
$("#file-rename",w).onclick=function(){if(!selected)return;var name=cleanName(prompt("New name",selected));if(!name||name===selected)return;var entries=fs[path];if(Object.prototype.hasOwnProperty.call(entries,name)){toast2("An item with that name already exists");return}entries[name]=entries[selected];delete entries[selected];if(entries[name].type==="dir"){fs[joinPath(path,name)]=fs[joinPath(path,selected)]||{};delete fs[joinPath(path,selected)]}selected=name;$("#file-preview-name",w).textContent=name;render();toast2("Renamed")};
$("#file-delete",w).onclick=function(){if(!selected)return;var name=selected;if(!confirm("Delete "+name+" from this preview?"))return;var item=fs[path][name];if(item&&item.type==="dir"&&Object.keys(fs[joinPath(path,name)]||{}).length){toast2("Folder must be empty before deleting");return}delete fs[path][name];if(item&&item.type==="dir")delete fs[joinPath(path,name)];selected="";preview.style.display="none";render();toast2("Deleted from preview")};
search.addEventListener("input",render);
render();
})})});
var winRoot=$("#windows");if(winRoot)filesObserver.observe(winRoot,{childList:true});
/* Add a workspace selector and notification toast entry point. */
var topRight=$("#topbar .top-right");if(topRight){var notify=document.createElement("button");notify.className="topbtn";notify.title="Notifications";notify.textContent="♧";notify.onclick=function(){toast2("You're all caught up")};topRight.insertBefore(notify,topRight.firstChild)}

/* Desktop interaction polish: context menu, window focus, shortcuts and live sliders. */
var desktop=$("#desktop");
if(desktop){
var menu=document.createElement("div");menu.id="desktop-menu";menu.style.cssText="display:none;position:absolute;z-index:1600;min-width:190px;padding:7px;border:1px solid var(--line);border-radius:12px;background:var(--glass);backdrop-filter:blur(24px);box-shadow:0 15px 45px #0008";
menu.innerHTML='<button data-menu="launcher" style="display:block;width:100%;text-align:left">Applications</button><button data-menu="files" style="display:block;width:100%;text-align:left">Open Home</button><button data-menu="settings" style="display:block;width:100%;text-align:left">Display settings</button><button data-menu="refresh" style="display:block;width:100%;text-align:left">Refresh desktop</button>';
desktop.appendChild(menu);
function hideMenu(){menu.style.display="none"}
desktop.addEventListener("contextmenu",function(e){if(e.target.closest(".window,.panel,#dock,#top"))return;e.preventDefault();menu.style.display="block";menu.style.left=Math.min(e.clientX,innerWidth-205)+"px";menu.style.top=Math.min(e.clientY,innerHeight-185)+"px"});
menu.addEventListener("click",function(e){var b=e.target.closest("[data-menu]");if(!b)return;hideMenu();if(b.dataset.menu==="launcher")$("#appsBtn").click();else if(b.dataset.menu==="files")openApp("files");else if(b.dataset.menu==="settings")openApp("settings");else{toast2("Desktop refreshed")}});
document.addEventListener("pointerdown",function(e){if(!menu.contains(e.target))hideMenu()});
}
$$(".qtoggle").forEach(function(b){b.addEventListener("click",function(){var small=$("small",b);if(small)small.textContent=b.classList.contains("on")?"Enabled · Preview":"Disabled · Preview"})});
var sliders=$$("#quick input[type=range]");
sliders.forEach(function(slider){var label=slider.previousElementSibling;if(label){var base=label.textContent;var update=function(){label.textContent=base+": "+slider.value+"%"};slider.addEventListener("input",update);update()}});
document.addEventListener("keydown",function(e){
if(e.key==="F2"&&document.activeElement.tagName!=="INPUT"&&document.activeElement.tagName!=="TEXTAREA"){var active=$$(".window").filter(function(w){return !w.classList.contains("hidden")}).pop();if(active&&active.id==="win-files")$("#file-new-text",active)?.click()}
if(e.altKey&&e.key==="Tab"){e.preventDefault();var wins=$$(".window").filter(function(w){return !w.classList.contains("hidden")});if(wins.length){var current=wins.reduce(function(a,b){return Number(a.style.zIndex||0)>Number(b.style.zIndex||0)?a:b});current.style.zIndex=++z;toast2("Switched to "+(current.querySelector(".wtitle")?.textContent||"window"))}}
});
/* Keep windows within the visible work area when the viewport changes. */
window.addEventListener("resize",function(){$$(".window").forEach(function(w){if(w.classList.contains("max"))return;var r=w.getBoundingClientRect();if(r.right>innerWidth)w.style.left=(innerWidth-r.width/2-8)+"px";if(r.bottom>innerHeight)w.style.top=(innerHeight-r.height/2-65)+"px"})});
var networkBadge=$("#network-state");
function refreshNetworkBadge(){if(networkBadge)networkBadge.textContent=navigator.onLine?"Online":"Offline"}
refreshNetworkBadge();
window.addEventListener("online",refreshNetworkBadge);
window.addEventListener("offline",refreshNetworkBadge);
})();
