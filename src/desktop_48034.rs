//! 48034 合并了速度、分区和会话操作模块，活动视图按工作模式解析。
//! 仅在原版双归档指纹匹配后应用，每个替换串必须唯一。
use crate::asar::Archive;
use anyhow::Result;

pub(crate) fn apply(
    build: &str,
    renderer: &Archive,
    renderer_edits: &mut Vec<(String, Vec<u8>)>,
    main: &Archive,
    main_edits: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    let (activity, bootstrap, install_key) = match build {
        "48034" => (
            "webview/assets/async/509236.9d5822ab29.js",
            ".vite/build/early-bootstrap-601-123723b3f74b8be0.js",
            "26.1218.51550-48034-v0.4.18",
        ),
        "49173" => (
            "webview/assets/async/509236.6d399853fc.js",
            ".vite/build/early-bootstrap-601-25fd1694ab86a9a9.js",
            "26.1218.102019-49173-v0.4.19",
        ),
        "49946" => (
            "webview/assets/async/509236.6e82c07a65.js",
            ".vite/build/early-bootstrap-601-393cae427ba07c6b.js",
            "26.1218.151242-49946-v0.4.20",
        ),
        _ => anyhow::bail!("Unsupported desktop build {build}"),
    };
    renderer.add_javascript_edits(activity, &[
        crate::desktop_41015::HISTORY_ACCESS,
        (r#"let _=t,v=m?.authMethod??null;"#, r#"let _=t||(f==="local"&&m?.authMethod==null&&m?.requiresAuth===false),v=m?.authMethod??null;"#),
        (r#"if("chatgpt"!==n&&"personalAccessToken"!==n&&"amazonBedrock"!==n)return null;"#, r#"if("chatgpt"!==n&&"personalAccessToken"!==n&&"amazonBedrock"!==n&&"apikey"!==n&&!(n==null&&t==="local"))return null;"#),
        (r#"OwuU:(function(e,t,n){n.d(t,{m:()=>T,"#, r#"OwuU:(function(e,t,n){n.d(t,{m:()=>T,localDesktop:()=>localDesktop,privateThread:()=>privateThread,localAvailable:()=>localAvailable});
function localDesktop(get,host="local"){
if(host!=="local"||get(n("rsx3").I)!=="macOS"||get(D).status!=="allowed")return false;
const auth=get(n("rJaI").P);
return !auth.authLoading&&(auth.authMethod==="apikey"||auth.authMethod==null&&auth.requiresAuth===false)}
function privateThread(get,host,id,access){
if(!id||host!=="local"||access==="shared"||!localDesktop(get,host))return false;
const state=n("qFGj");
return get(state.V,{hostId:host,threadId:id})!=="shared"&&get(state.ol,id)!=="shared"}
n.d(t,{"#),
        (r#"var r=n("fsOb"),i=n("KQsa"),a=n("jx4Q"),o=n("Qld3")"#, r#"var localAvailable=n("KQsa").u(n("K9HU").u,({get})=>localDesktop(get));var r=n("fsOb"),i=n("KQsa"),a=n("jx4Q"),o=n("Qld3")"#),
        (r#"kgfs:(function(e,t,n){"#, r#"kgfs:(function(e,t,n){const localAccess=n("OwuU");"#),
        (r#"DoHp:(function(e,t,n){"#, r#"DoHp:(function(e,t,n){const localAccess=n("OwuU");"#),
        (r#"U6Fv:(function(e,t,n){"#, r#"U6Fv:(function(e,t,n){const localAccess=n("OwuU");"#),
        (r#"if(!I(n)||!t(u.J,"1304276663")"#, r#"if(!I(n)||!(t(u.J,"1304276663")||localAccess.localDesktop(t,e))"#),
        (r#"if(!I(r)||!u.i(e,"1304276663")"#, r#"if(!I(r)||!(u.i(e,"1304276663")||localAccess.localDesktop(e.get,t))"#),
        (r#"if(!t(g))return"unavailable";if("readingFocusFollowMouse"===e)"#, r#"if(!t(g)&&(!["focusCompletedResponses","highContrast","readingFocus","readingFocusFollowMouse","plainLanguageReplies","explainSelection"].includes(e)||!localAccess.localDesktop(t)))return"unavailable";if("readingFocusFollowMouse"===e)"#),
        (r#"...n.statsig.map(n=>{let r=e.disableGateExposure?"#, r#"...n.statsig.map(n=>{if(n==="1485025891"&&localAccess.localDesktop(t,e.hostId??"local"))return{isLoading:false,isError:false,isCapable:true};let r=e.disableGateExposure?"#),
        (r#"n.d(t,{},{A:s,W:u})"#, r#"const localOwner="freedom-codex-local-sidebar-sections-v1",
sidebarOwner=r.u(l.u,({get})=>{
const current=get(u);
if(current!=null||!o.x({electron:true}))return current;
return get(i.P).authenticatedAccountId==null&&a.localDesktop(get)?localOwner:null});
n.d(t,{},{A:s,W:u,L:sidebarOwner,D:localOwner})"#),
        (r#"Q=G.K(e=>e,void 0),X=c.T(E.u,e=>new Set)"#, r#"Q=G.K(e=>e,void 0),localState=G.K(e=>e,void 0),
readLocal=get=>{const parsed=h.E.safeParse(get(localState,S.D));
return parsed.success?parsed.data:{...z,sectionOrder:get(Q,Y)??[]}},
rejectItem=(scope,key)=>{
if(scope.get(S.L)!==S.D)return false;
if(!key.startsWith("codex:project:"))return true;
const projects=n("UDwz").F(scope.get,d.h6.LOCAL_PROJECTS)??{},id=key.slice(14);
return !Object.hasOwn(projects,id)||projects[id].chatGptBacking!=null},
X=c.T(E.u,e=>new Set)"#),
        (r#"ee=a.l(E.u,(e,{get:t})=>e.derived$(null,()=>{let e=t(B.v);"#, r#"ee=a.l(E.u,(e,{get:t})=>e.derived$(null,()=>{if(t(S.L)===S.D)return readLocal(t);let e=t(B.v);"#),
        (r#"eo=c.u(E.u,({get:e})=>{let t=e(S.W);if(null==t)return z;"#, r#"eo=c.u(E.u,({get:e})=>{if(e(S.L)===S.D)return readLocal(e);let t=e(S.W);if(null==t)return z;"#),
        (r#"if(0===a.length||e_(e)||null==e.get(S.W))return null;let o=crypto.randomUUID()"#, r#"if(0===a.length||n.some(key=>rejectItem(e,key))||e_(e)||null==e.get(S.L))return null;let o=crypto.randomUUID()"#),
        (r#"let r=e.get(S.W),i=e.get(_.h),a=e.get(ea).sections"#, r#"let r=e.get(S.L),i=e.get(_.h),a=e.get(r===S.D?eo:ea).sections"#),
        (r#"a.name===o||e_(e))return null;let l=e.get(B.v);"#, r#"a.name===o||e_(e))return null;if(r===S.D)return eR(e,state=>h.v(state,t,o),x.J.sectionUpdated)??null;let l=e.get(B.v);"#),
        (r#"if(null==e.get(S.W))return void l?.(!1);let s=eN(e,n);"#, r#"if(rejectItem(e,n)||null==e.get(S.L))return void l?.(!1);let s=eN(e,n);"#),
        (r#"s=e.get(o?S.A:S.W);if(null==s)return void a?.(!1);let u=e.get(O.n)"#, r#"s=e.get(o?S.A:S.L);if(null==s)return void a?.(!1);
if(s===S.D){
if(e_(e)||r?.kind==="move"&&rejectItem(e,r.itemKey))return void a?.(!1);
const previous=readLocal(e.get),next=t(previous);
if(l()(previous,next))return void a?.(!1);
const save=(from,to)=>{
if(e.get(S.L)!==S.D||!l()(readLocal(e.get),from))return false;
e.set(localState,S.D,to);return true};
const write=()=>{if(!save(previous,next))return void a?.(!1);
g.S(e,()=>({undo:()=>{save(next,previous)},redo:()=>{save(previous,next)}}));a?.(!0)};
return null==n?write():g.p(e,{label:n,transitionQueueKey:S.D},write).value}
let u=e.get(O.n)"#),
        (r#"a=e.get(S.A),o=e.get(O.n),s=e.get(B.v),u=s??(null==a?void 0:o[a])"#, r#"a=e.get(S.L)===S.D?S.D:e.get(S.A),o=e.get(O.n),s=a===S.D?null:e.get(B.v),u=a===S.D?readLocal(e.get):s??(null==a?void 0:o[a])"#),
        (r#"else l()(u,r)||O.N(e,{...o,[a]:r})"#, r#"else if(a===S.D)eR(e,()=>r);else l()(u,r)||O.N(e,{...o,[a]:r})"#),
        (r#"s:es,t:ek,u:ea,w:ed,y:ep,z:em"#, r#"s:es,t:ek,u:ea,w:ed,y:ep,z:em,rejectItem"#),
        (r#"let n=e.get(i.W);if(null==t||null==n)return;let r=e.get(a.Q)"#, r#"let n=e.get(i.L);if(null==t||null==n)return;let r=e.get(a.Q)"#),
        (r#"return()=>{e.get(i.W)===n&&a.Y(e,r.id,t,o)}"#, r#"return()=>{e.get(i.L)===n&&a.Y(e,r.id,t,o)}"#),
        (r#"r=n?t($.W):null,i=null==r?void 0:n?.hiddenCustomByAccount"#, r#"r=n?t($.L):null,i=null==r?void 0:n?.hiddenCustomByAccount"#),
        (r#"e.get(p.W),_=()=>null!=m&&e.get(p.W)===m&&e.get(h.Q)"#, r#"e.get(p.L),_=()=>null!=m&&e.get(p.L)===m&&!h.rejectItem(e,n)&&e.get(h.Q)"#),
        (r#"L.get(_.W);if(null==t||null!=k&&!await k()||L.get(_.W)"#, r#"L.get(_.L);if(null==t||D.some(key=>v.rejectItem(L,key))||null!=k&&!await k()||L.get(_.L)"#),
        (r#"if(null==e.get(_.W))return[];let c=s??e.get(v.Q),d=Array.isArray(t)?t:[t],"#, r#"if(null==e.get(_.L))return[];let c=s??e.get(v.Q),d=Array.isArray(t)?t:[t];if(d.some(key=>v.rejectItem(e,key)))return[];let "#),
        (r#"eE=!C&&em.i(r,"459748632")"#, r#"eE=!C&&(em.i(r,"459748632")||localWindow.privateThread(r.get,E,v,e.historyAccess))"#),
        (r#"if(l.j(t)&&null!=d&&e.get(I.J,"459748632")){let n=i.cb(d),r=o.getAttribute("data-app-action-sidebar-thread-host-id"),a=_.p(e,r??c.f,d);f.v(e,t,r&&r!==c.f||null!=a?C.C(n,r??c.f,a):n);return}"#, r#"if(l.j(t)&&null!=d){let n=i.cb(d),r=o.getAttribute("data-app-action-sidebar-thread-host-id"),a=_.p(e,r??c.f,d);if(f.v(e,t,r&&r!==c.f||null!=a?C.C(n,r??c.f,a):n,{id:d,host:r,access:a}))return}"#),
        (r#"o=n("zEAl");n.d(t,{},{v:function(e,t,n){return!!r.j(t)&&!!e.get(o.J,"459748632")&&"#, r#"o=n("zEAl"),localWindow=n("OwuU");n.d(t,{},{v:function(e,t,n,thread){return!!r.j(t)&&(!!e.get(o.J,"459748632")||thread&&localWindow.privateThread(e.get,thread.host,thread.id,thread.access))&&"#),
        (r#"em=n("zEAl"),eg=n("lUsc")"#, r#"localWindow=n("OwuU"),em=n("zEAl"),eg=n("lUsc")"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/950469.01942da596.js", &[
        (r#"if(null==a||null==r)return null;let o=e(p.b"#, r#"if(void 0===a||void 0===r)return null;let o=e(p.b"#),
        (r#"("authLoading"in s?s.authLoading:s.isLoading))return null;let{authMethod:a}=s;return x.E(a,"chatgpt","personalAccessToken","amazonBedrock")?a:null"#, r#"("authLoading"in s?s.authLoading:s.isLoading))return void 0;let{authMethod:a}=s;return x.E(a,"chatgpt","personalAccessToken","amazonBedrock","apikey")?a:"local"===t&&a==null&&e(o.b,t)?.account?.requiresOpenaiAuth===false?null:void 0"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/210604.3d30f3a878.js", &[
        (r#"if(null==i||null==o)return null;let d=e(g.b"#, r#"if(void 0===i||void 0===o)return null;let d=e(g.b"#),
        (r#"("authLoading"in a?a.authLoading:a.isLoading))return null;let{authMethod:i}=a;return y.E(i,"chatgpt","personalAccessToken","amazonBedrock")?i:null"#, r#"("authLoading"in a?a.authLoading:a.isLoading))return void 0;let{authMethod:i}=a;return y.E(i,"chatgpt","personalAccessToken","amazonBedrock","apikey")?i:"local"===t&&i==null&&e(d.b,t)?.account?.requiresOpenaiAuth===false?null:void 0"#),
        (r#"Hu5Z(e,t,a){var "#, r#"Hu5Z(e,t,a){var localMini=a("OwuU").localAvailable,"#),
        (r#"!e(y.R)&&e(y.J,"2635985366")"#, r#"(!e(y.R)&&e(y.J,"2635985366")||e(localMini))"#),
        (r#"!e(y.R)&&e(M.P,"2635985366")"#, r#"(!e(y.R)&&e(M.P,"2635985366")||e(localMini))"#),
        (r#"...r?[v.customFolder]:[]];"#, r#"...r?[v.customFolder]:[],...e(localMini)?[v.visibility]:[]];"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/946952.edf0b1fbea.js", &[
        (r#"eC=eV.Z("3009531526"),ej=eV.Z("983842163")"#, r#"localDesktop=ti.L(tr.L(tu.localAvailable)),eC=eV.Z("3009531526")||localDesktop,ej=eV.Z("983842163")||localDesktop"#),
        (r#"t=_,r=(0,h.c)(5),i=eV.Z("2635985366"),s=ti.L(tr.L(cL.Q)),"#, r#"s=ti.L(tr.L(cL.Q)),t=_&&!(localDesktop&&s==="enabled"),r=(0,h.c)(5),i=eV.Z("2635985366")||localDesktop&&s==="enabled","#),
        (r#"ex=s.y(y.W),eI=s.y(eo&&null!=ex?b.$:null)"#, r#"ex=s.y(y.L),eI=s.y(eo&&null!=ex?b.$:null)"#),
        (r#"let R=t;y[3]!==x||y[4]!==w"#, r#"let R=l.y(localSectionAccount.W)==null?null:t;y[3]!==x||y[4]!==w"#),
        (r#"f=(0,r.jsx)(hk,{newChatMessage:R"#, r#"f=R==null?null:(0,r.jsx)(hk,{newChatMessage:R"#),
        (r#"(0,p.useEffect)(n,a),x[2]!==B?.enabled"#, r#"(0,p.useEffect)(()=>{if(I)nL.r(v.appServices?.desktopApplication?.setFeatures({localCodexNewWindow:localDesktop}))},[I,localDesktop]),(0,p.useEffect)(n,a),x[2]!==B?.enabled"#),
        (r#"function ma(e){let t,n,a,s,o,c,u,h,f,m,g,v,y=(0,i.c)(41)"#, r#"const localSectionAccount=n("frCs");function ma(e){let t,n,a,s,o,c,u,h,f,m,g,v,y=(0,i.c)(41)"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/582401.c3475e7c2b.js", &[
        (r#"e(I.J,"983842163")"#, r#"(e(I.J,"983842163")||localShortcut)"#),
        (r#"e(I.J,"3009531526")"#, r#"(e(I.J,"3009531526")||localShortcut)"#),
        (r#"let t=e(p.W);return C.filter(a=>"#, r#"let t=e(p.W),localShortcut=t.codexLocal&&a("OwuU").localDesktop(e);return C.filter(a=>"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/700306.b90d6ee388.js", &[
        (r#"e(O.J,"983842163")"#, r#"(e(O.J,"983842163")||localShortcut)"#),
        (r#"e(O.J,"3009531526")"#, r#"(e(O.J,"3009531526")||localShortcut)"#),
        (r#"let t=e(m.W);return I.filter(r=>"#, r#"let t=e(m.W),localShortcut=t.codexLocal&&r("OwuU").localDesktop(e);return I.filter(r=>"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/193643.a83ed1265d.js", &[
        (r#"Hu5Z(e,t,r){var "#, r#"Hu5Z(e,t,r){var localMini=r("OwuU").localAvailable,"#),
        (r#"!e(f.R)&&e(f.J,"2635985366")"#, r#"(!e(f.R)&&e(f.J,"2635985366")||e(localMini))"#),
        (r#"!e(f.R)&&e(T.P,"2635985366")"#, r#"(!e(f.R)&&e(T.P,"2635985366")||e(localMini))"#),
        (r#"...o?[A.customFolder]:[]];"#, r#"...o?[A.customFolder]:[],...e(localMini)?[A.visibility]:[]];"#),
        (r#"children:(0,i.jsx)(eS,{})}),t[0]=e"#, r#"children:[(0,i.jsx)(e2,{rowOnly:true},"visibility"),(0,i.jsx)(eS,{},"pets")]}),t[0]=e"#),
        (r#"function e2(){let e,t,r,l,c,d,u,p=(0,n.c)(12)"#, r#"function e2({rowOnly}){let e,t,r,l,c,d,u,p=(0,n.c)(12)"#),
        (r#"u=p[11],u}function e4(e)"#, r#"u=p[11],rowOnly?c:u}function e4(e)"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/465127.f17369cce3.js", &[
        (r#"tq=n("WSBH"),tB=n("aE7S");"#, r#"tq=n("WSBH"),tB=n("aE7S");const localWindow=n("OwuU"),windowSignals=n("KQsa");
const privateConversation=windowSignals.i(v.u,(id,{get})=>id!=null&&localWindow.privateThread(get,get(f.n9,id),id));"#),
        (r#"openThreadInNewWindow:K}=function(e){let t,n,l=(0,r.c)(8),{conversationId:s}=e,i=a.g(v.u),[c]=u.Ll(),d=tq.Z("459748632")&&null!=s;l[0]!==d||l[1]!==s||l[2]!==i||l[3]!==c?(t=()=>{if(!d||null==s)return;"#, r#"openThreadInNewWindow:K}=function(e){let t,n,l=(0,r.c)(9),{conversationId:s}=e,i=a.g(v.u),[c]=u.Ll(),stock=tq.Z("459748632"),privateLocal=windowSignals._(privateConversation,s),d=(stock||privateLocal&&["local-thread","client-local-thread"].includes(y.value.routeKind)&&(y.value.hostId==null||y.value.hostId===x.f)&&tB.$(c)!=="shared")&&null!=s;l[8]!==stock||l[0]!==d||l[1]!==s||l[2]!==i||l[3]!==c?(t=()=>{if(!d||null==s||!stock&&!i.get(privateConversation,s))return;"#),
        (r#"path:t===x.f?e:tB.C(e,t,n)}))},l[0]=d,l[1]=s"#, r#"path:t===x.f?e:tB.C(e,t,n)}))},l[8]=stock,l[0]=d,l[1]=s"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/10713.df7dec2e3e.js", &[
        (r#"g=a.Q(l.u,(e,t,{get:r})=>e.derived$(null,()=>{if(!r(f))return!1;"#, r#"localActivity=r("KQsa").u(l.u,({get})=>!get(f)&&n.localDesktop(get)),g=a.Q(l.u,(e,t,{get:r})=>e.derived$(null,()=>{if(!r(f))return t==="codex"&&r(localActivity);"#),
        (r#"a:function(e){return i.L(a.W(g,e))?"header_icon":"off"}"#, r#"localActivity,a:function(e){return i.L(a.W(g,e))?"header_icon":"off"}"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/267761.2210f9f7a9.js", &[
        (r#"O=T.Q(E.u,(e,_,{get:t})=>e.derived$(null,()=>{if(!t(C))return!1;"#, r#"localActivity=t("KQsa").u(E.u,({get})=>!get(C)&&r.localDesktop(get)),O=T.Q(E.u,(e,_,{get:t})=>e.derived$(null,()=>{if(!t(C))return _==="codex"&&t(localActivity);"#),
        (r#"a:function(e){return n.L(T.W(O,e))?"header_icon":"off"}"#, r#"localActivity,a:function(e){return n.L(T.W(O,e))?"header_icon":"off"}"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/657527.841353d60c.js", &[
        (r#"g=r.Q(l.u,(e,t,{get:n})=>e.derived$(null,()=>{if(!n(f))return!1;"#, r#"localActivity=n("KQsa").u(l.u,({get})=>!get(f)&&a.localDesktop(get)),g=r.Q(l.u,(e,t,{get:n})=>e.derived$(null,()=>{if(!n(f))return t==="codex"&&n(localActivity);"#),
        (r#"a:function(e){return i.L(r.W(g,e))?"header_icon":"off"}"#, r#"localActivity,a:function(e){return i.L(r.W(g,e))?"header_icon":"off"}"#),
        (r#"let n=e(eE);if("codex"===t&&!e(eh.z,t))"#, r#"let n=e(eE);if(t==="codex"&&e(ei.localActivity))return n.filter(({item})=>tf(e,item,t));if("codex"===t&&!e(eh.z,t))"#),
        (r#"function tf(e,t,n){"use owl ic1:123";"#, r#"function tf(e,t,n){"use owl ic1:123";if(n==="codex"&&e(ei.localActivity))return t.kind==="task"&&m.privateThread(e,t.threadEntry.hostId??"local",t.threadEntry.conversationId);"#),
        (r#"if(!t(eh.z,e))return!1;"#, r#"if(e==="codex"&&t(ei.localActivity)||!t(eh.z,e))return!1;"#),
        (r#",e.get(eh.z,t)){if("#, r#",!(t==="codex"&&e.get(ei.localActivity))&&e.get(eh.z,t)){if("#),
        (r#"if(!e.get(eh.z,t)||r<=l)"#, r#"if(t==="codex"&&e.get(ei.localActivity)||!e.get(eh.z,t)||r<=l)"#),
        (r#"return e.hostIds.flatMap(e=>{let t=r?.[e];"#, r#"const localOnly=t==="codex"&&n(d.localActivity);return e.hostIds.flatMap(e=>{if(localOnly&&e!=="local")return[];let t=r?.[e];"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/799781.06f9053f40.js", &[
        (r#"g=r.Q(o.u,(e,t,{get:n})=>e.derived$(null,()=>{if(!n(p))return!1;"#, r#"localActivity=n("KQsa").u(o.u,({get})=>!get(p)&&a.localDesktop(get)),g=r.Q(o.u,(e,t,{get:n})=>e.derived$(null,()=>{if(!n(p))return t==="codex"&&n(localActivity);"#),
        (r#"a:function(e){return i.L(r.W(g,e))?"header_icon":"off"}"#, r#"localActivity,a:function(e){return i.L(r.W(g,e))?"header_icon":"off"}"#),
    ], renderer_edits)?;
    main.add_javascript_edits(
        ".vite/build/early-bootstrap-53-c5c94f90bfb1877f.js",
        &[
            (
                r#"multiWindow:u.e$(),pageCreation:u.e$()"#,
                r#"multiWindow:u.e$(),localCodexNewWindow:u.e$(),pageCreation:u.e$()"#,
            ),
            (
                r#"multiWindow:!1,pageCreation:!1"#,
                r#"multiWindow:!1,localCodexNewWindow:!1,pageCreation:!1"#,
            ),
        ],
        main_edits,
    )?;
    main.add_javascript_edits(bootstrap, &[
        (r#"createFreshWindow:d,setDesktopFeatureAvailability:h,setAvatarOverlayFeedbackDiagnosticsEnabled:p"#, r#"createFreshWindow:d,setDesktopFeatureAvailability:h,setLocalCodexNewWindow,setAvatarOverlayFeedbackDiagnosticsEnabled:p"#),
        (r#"accountGeneration:eq.windowManager.accountWindows.generation},t),setAvatarOverlayFeedbackDiagnosticsEnabled:e=>"#, r#"accountGeneration:eq.windowManager.accountWindows.generation},t),setLocalCodexNewWindow:enabled=>ta.setDesktopFeatureAvailability({localCodexNewWindow:enabled}),setAvatarOverlayFeedbackDiagnosticsEnabled:e=>"#),
        (r#"setFeatures:e=>{h({ambientSuggestions:e.ambientSuggestions,"#, r#"setFeatures:e=>{if(typeof e.localCodexNewWindow==="boolean"&&Object.keys(e).length===1){setLocalCodexNewWindow(e.localCodexNewWindow);return}h({ambientSuggestions:e.ambientSuggestions,"#),
        (r#"c.multiWindow&&te.insert(e++,new tA.MenuItem(K))"#, r#"(c.multiWindow||s&&c.localCodexNewWindow)&&te.insert(e++,new tA.MenuItem(K))"#),
    ], main_edits)?;
    // 使用此构建的 Electron、文件系统、路径和 execFile 绑定。
    let (native_app, exec_file) = if build == "49946" {
        ("class ePz{options;spot;", "ePH(")
    } else {
        ("class ePJ{options;spot;", "ePG(")
    };
    let launcher = include_str!("skydive.js")
        .replace("26.1212.41730-42668-v0.4.16", install_key)
        .replace("tk.", "tA.")
        .replace("fs = rS, path = tv()", "fs = nG, path = tx()")
        .replace("eO4(", exec_file);
    main.add_javascript_edits(
        bootstrap,
        &[
            (native_app, &format!("{launcher}\n{native_app}")),
            ("te=e7?.submenu;if(te){let e=0;", r#"te=e7?.submenu;if(te){let e=0;if(!freedomSkydive().host)te.insert(e++,new tA.MenuItem({label:"Skydive…",click:freedomSkydive().launch}));"#),
        ],
        main_edits,
    )
}
