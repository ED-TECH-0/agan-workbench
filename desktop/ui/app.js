"use strict";
const $ = id => document.getElementById(id);
const invoke = request => window.__TAURI__.core.invoke("submit",{request});
const note = text => $("notice").textContent = text;
const bind = (id,fn) => $(id).onclick=fn;
let settings={service:"local",endpoint:"http://127.0.0.1:11434/v1",model:""};
let sessions=[[]], active=0, busy=false, save=false;
try {
 const stored=JSON.parse(localStorage.getItem("sessions"));
 if(stored?.length){sessions=stored;save=true;}
 settings=JSON.parse(localStorage.getItem("settings"))||settings;
} catch {note("Storage unavailable. Sessions are temporary.");}
function store(){
 try {
  localStorage.setItem("settings",JSON.stringify(settings));
  if(save)localStorage.setItem("sessions",JSON.stringify(sessions));
  else localStorage.removeItem("sessions");
 }catch{note("Could not update local storage. Check disk space.");}
}
const label = session => session[0]?.q.slice(0,54)||"New session";
function draw(){
 const turns=sessions[active];
 $("sessions").replaceChildren();
 sessions.forEach((s,i)=>{
  const el=document.createElement("button");
  el.textContent=label(s);el.title=label(s);
  if(i===active)el.className="current";
  el.onclick=()=>{if(!busy){active=i;reset();draw();}};
  $("sessions").append(el);
 });
 $("title").textContent=label(turns);
 $("connection").textContent=settings.model?settings.service+" · "+settings.model+" ⌄":"Choose model ⌄";
 $("privacy").textContent=save?"Saved on device":"In memory only";
 $("feed").hidden=!turns.length;$("welcome").hidden=!!turns.length;
 $("feed").replaceChildren();
 for(const turn of turns){
  for(const [who,text] of [["You",turn.q],["Agan · "+turn.model,turn.a]]){
   const el=document.createElement("article"), name=document.createElement("b");
   el.className=who==="You"?"user":turn.mode==="agent"?"diff":"";
   name.textContent=who;el.append(name,document.createTextNode(text));$("feed").append(el);
  }
 }
 $("feed").scrollTop=$("feed").scrollHeight;
}
function drop(){ $("file").value="";$("remove").hidden=true;}
function reset(){drop();$("prompt").value="";note("");$("sidebar").classList.remove("open");}
bind("menu",()=>$("sidebar").classList.add("open"));
bind("close",()=>$("sidebar").classList.remove("open"));
bind("fresh",()=>{if(busy)return;if(sessions[0].length)sessions.unshift([]);active=0;reset();draw();store();$("prompt").focus();});
function instructions(){
 const local=$("service").value==="local";
 $("local").hidden=!local;
 $("instructions").textContent=local?"Use a trusted OpenAI-compatible loopback server. Set AGAN_LOCAL_KEY before launch if required.":"Set AGAN_"+$("service").value.toUpperCase()+"_KEY before launch. Requests may incur charges.";
 $("choices").replaceChildren();$("result").textContent="";
}
$("service").onchange=()=>{$("model").value="";instructions();};
function openConfig(){
 if(busy)return;
 for(const k of Object.keys(settings))$(k).value=settings[k];
 $("persist").checked=save;instructions();$("config").showModal();
}
bind("settings",openConfig);bind("connection",openConfig);bind("cancel",()=>$("config").close());
const draft=()=>({service:$("service").value,endpoint:$("endpoint").value.trim(),model:$("model").value.trim()});
$("preferences").onsubmit=e=>{
 e.preventDefault();const next=draft();
 if(next.service==="local"&&!/^http:\/\/127\.0\.0\.1:\d{1,5}\/v1\/?$/.test(next.endpoint)){$("result").textContent="Use http://127.0.0.1:PORT/v1";return;}
 if(next.service!=="local")next.endpoint="http://127.0.0.1:11434/v1";
 settings=next;save=$("persist").checked;note("");store();draw();$("config").close();$("sidebar").classList.remove("open");
};
function approve(text){
 return new Promise(resolve=>{
  const d=$("confirm");$("details").textContent=text;
  d.returnValue="";d.onclose=()=>resolve(d.returnValue==="yes");
  bind("deny",()=>d.close());bind("approve",()=>d.close("yes"));d.showModal();
 });
}
bind("discover",async()=>{
 const c=draft();const online=c.service!=="local";
 if(online&&!await approve("Contact "+c.service+" to list models using the configured API key?"))return;
 $("discover").disabled=true;$("result").textContent="Finding models…";
 try{
 const ids=(await invoke({...c,mode:"models",task:"",history:[],source:null,consent:online})).split("\n").filter(Boolean);
 if(c.service!==$("service").value||c.endpoint!==$("endpoint").value.trim())return;
 $("choices").replaceChildren(...ids.map(id=>new Option(id,id)));
 $("model").value=ids[0]||"";$("result").textContent=ids.length+" models found. Choose a model ID above.";
 }catch(e){$("result").textContent=String(e);}finally{$("discover").disabled=false;}
});
$("mode").onchange=()=>{
 if($("mode").value==="chat")drop();
 $("scope").textContent=$("mode").value==="chat"?"Chat uses prior chat turns in this session.":"Agent uses this task only · Up to 4 requests";
};
bind("attach",()=>$("file").click());bind("remove",drop);
$("file").onchange=()=>{
 const f=$("file").files[0];if(!f)return;
 if(f.size>32768||/^(\.)|secret|credential|\.pem$|\.key$/i.test(f.name)){drop();note("Select a non-sensitive text file up to 32 KiB.");return;}
 $("mode").value="agent";$("mode").onchange();$("remove").hidden=false;$("remove").textContent=f.name+" ×";note("");
};
document.querySelectorAll(".ideas button").forEach(el=>el.onclick=()=>{
 $("prompt").value=el.dataset.text;$("mode").value=el.dataset.mode||"chat";$("mode").onchange();$("prompt").focus();
});
$("prompt").onkeydown=e=>{if(e.key==="Enter"&&!e.shiftKey&&!e.isComposing){e.preventDefault();$("compose").requestSubmit();}};
$("compose").onsubmit=async e=>{
 e.preventDefault();if(busy)return;
 const task=$("prompt").value.trim(), mode=$("mode").value;
 if(!task){$("prompt").focus();return;}
 if(!settings.model){openConfig();return;}
 const f=$("file").files[0], online=settings.service!=="local";
 const history=mode==="chat"?sessions[active].filter(t=>t.mode==="chat").map(t=>[t.q,t.a]):[];
 if((online||f)&&!await approve("Send this message"+(f?" and all of "+f.name:"")+" with "+history.length+" prior chat turns to "+(online?settings.service:settings.endpoint)+" / "+settings.model+"? "+(mode==="agent"?"Up to four requests. ":"")+(online?"Provider charges may apply.":"")))return;
 busy=true;document.querySelectorAll("main button,aside button,textarea,main select").forEach(b=>b.disabled=true);
 note("Waiting for "+settings.model+"…");
 try{
 const source=f?new TextDecoder("utf-8",{fatal:true}).decode(await f.arrayBuffer()):null;
 const answer=await invoke({...settings,mode,task,history,source,consent:online});
 sessions[active].push({q:task,a:answer,model:settings.model,mode});reset();store();draw();
 }catch(err){note(String(err));}
 finally{busy=false;document.querySelectorAll("main button,aside button,textarea,main select").forEach(b=>b.disabled=false);$("prompt").focus();}
};
draw();$("mode").onchange();
