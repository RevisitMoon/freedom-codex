//! 46709 将快捷键、Mini 和分区拆分到不同的块。仅对已验证的双归档执行精确替换。
use crate::asar::Archive;
use anyhow::Result;

pub(crate) fn apply(
    renderer: &Archive,
    renderer_edits: &mut Vec<(String, Vec<u8>)>,
    main: &Archive,
    main_edits: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    renderer.add_javascript_edits("webview/assets/async/4635.f6ca16e1f0.js", &[
        crate::desktop_41015::HISTORY_ACCESS,
        (r#"let v=l,y=p?.authMethod??null;"#, r#"let v=l||(m==="local"&&p?.authMethod==null&&p?.requiresAuth===false),y=p?.authMethod??null;"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/382214.09c89ac29c.js", &[
        crate::desktop_41015::HISTORY_ACCESS,
        (r#"let x=t,v=h?.authMethod??null;"#, r#"let x=t||(m==="local"&&h?.authMethod==null&&h?.requiresAuth===false),v=h?.authMethod??null;"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/248810.e59e00c793.js", &[
        crate::desktop_41015::HISTORY_ACCESS,
        (r#"let v=t,y=p?.authMethod??null;"#, r#"let v=t||(g==="local"&&p?.authMethod==null&&p?.requiresAuth===false),y=p?.authMethod??null;"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/956539.5fab6ad09a.js", &[
        crate::desktop_41015::HISTORY_ACCESS,
        (r#"let h=l,w=m?.authMethod??null;"#, r#"let h=l||(p==="local"&&m?.authMethod==null&&m?.requiresAuth===false),w=m?.authMethod??null;"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/733693.8e3c374f16.js", &[
        crate::desktop_41015::HISTORY_ACCESS,
        (r#"let h=t,y=p?.authMethod??null;"#, r#"let h=t||(m==="local"&&p?.authMethod==null&&p?.requiresAuth===false),y=p?.authMethod??null;"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/80831.2e2d135cd8.js", &[
        crate::desktop_41015::HISTORY_ACCESS,
        (r#"let v=l,y=p?.authMethod??null;"#, r#"let v=l||(m==="local"&&p?.authMethod==null&&p?.requiresAuth===false),y=p?.authMethod??null;"#),
    ], renderer_edits)?;
    // 新版七个异步块各自包含相同的历史读取器，局部变量分为两组。
    for path in [
        "webview/assets/async/106147.d5ad9aa263.js",
        "webview/assets/async/441753.629ec4dc96.js",
        "webview/assets/async/454314.453af6ee1c.js",
        "webview/assets/async/674917.c85281676c.js",
    ] {
        renderer.add_javascript_edits(path, &[
        (r#"if("chatgpt"!==n&&"personalAccessToken"!==n&&"amazonBedrock"!==n)return null;"#, r#"if("chatgpt"!==n&&"personalAccessToken"!==n&&"amazonBedrock"!==n&&"apikey"!==n&&!(n==null&&t==="local"))return null;"#),
],renderer_edits)?;
    }
    for path in [
        "webview/assets/async/337632.e901b516df.js",
        "webview/assets/async/632354.1cd288f800.js",
        "webview/assets/async/638729.b857120457.js",
    ] {
        renderer.add_javascript_edits(path, &[
        (r#"if("chatgpt"!==r&&"personalAccessToken"!==r&&"amazonBedrock"!==r)return null;"#, r#"if("chatgpt"!==r&&"personalAccessToken"!==r&&"amazonBedrock"!==r&&"apikey"!==r&&!(r==null&&t==="local"))return null;"#),
],renderer_edits)?;
    }
    renderer.add_javascript_edits("webview/assets/async/632125.c8cb63f2d7.js", &[
        (r#"if(null==a||null==r)return null;let o=e(p.b"#, r#"if(void 0===a||void 0===r)return null;let o=e(p.b"#),
        (r#"("authLoading"in s?s.authLoading:s.isLoading))return null;let{authMethod:a}=s;return x.E(a,"chatgpt","personalAccessToken","amazonBedrock")?a:null"#, r#"("authLoading"in s?s.authLoading:s.isLoading))return void 0;let{authMethod:a}=s;return x.E(a,"chatgpt","personalAccessToken","amazonBedrock","apikey")?a:"local"===t&&a==null&&e(o.b,t)?.account?.requiresOpenaiAuth===false?null:void 0"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/905476.3687a8f7e1.js", &[
        (r#"if(null==i||null==o)return null;let l=e(g.b"#, r#"if(void 0===i||void 0===o)return null;let l=e(g.b"#),
        (r#"("authLoading"in a?a.authLoading:a.isLoading))return null;let{authMethod:i}=a;return y.E(i,"chatgpt","personalAccessToken","amazonBedrock")?i:null"#, r#"("authLoading"in a?a.authLoading:a.isLoading))return void 0;let{authMethod:i}=a;return y.E(i,"chatgpt","personalAccessToken","amazonBedrock","apikey")?i:"local"===t&&i==null&&e(l.b,t)?.account?.requiresOpenaiAuth===false?null:void 0"#),
        (r#"fSCS(e,t,a){var "#, r#"fSCS(e,t,a){var localMini=a("OFP1").localAvailable,"#),
        (r#"!e(y.R)&&e(y.J,"2635985366")"#, r#"(!e(y.R)&&e(y.J,"2635985366")||e(localMini))"#),
        (r#"!e(y.R)&&e(b.P,"2635985366")"#, r#"(!e(y.R)&&e(b.P,"2635985366")||e(localMini))"#),
        (r#"...r?[w.customFolder]:[]];"#, r#"...r?[w.customFolder]:[],...e(localMini)?[w.visibility]:[]];"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/749749.6870f08d49.js", &[
        (r#"OFP1:(function(e,t,n){n.d(t,{m:()=>C,"#, r#"OFP1:(function(e,t,n){n.d(t,{m:()=>C,localDesktop:()=>localDesktop,privateThread:()=>privateThread,localAvailable:()=>localAvailable});
function localDesktop(get,host="local"){
if(host!=="local"||get(n("XYHU").I)!=="macOS"||get(D).status!=="allowed")return false;
const auth=get(n("SPnB").P);
return !auth.authLoading&&(auth.authMethod==="apikey"||auth.authMethod==null&&auth.requiresAuth===false)}
function privateThread(get,host,id,access){
if(!id||host!=="local"||access==="shared"||!localDesktop(get,host))return false;
const state=n("Biv6");
return get(state.V,{hostId:host,threadId:id})!=="shared"&&get(state.ol,id)!=="shared"}
n.d(t,{"#),
        (r#"var r=n("RqCy"),i=n("fo2r"),a=n("jwbD"),s=n("skh7")"#, r#"var localAvailable=n("fo2r").u(n("OWtl").u,({get})=>localDesktop(get));var r=n("RqCy"),i=n("fo2r"),a=n("jwbD"),s=n("skh7")"#),
        (r#"if(!I(n)||!t(u.J,"1304276663")"#, r#"if(!I(n)||!(t(u.J,"1304276663")||localAccess.localDesktop(t,e))"#),
        (r#"sT8g:(function(e,t,n){var r=n("fo2r")"#, r#"sT8g:(function(e,t,n){var localAccess=n("OFP1"),r=n("fo2r")"#),
        (r#"if(!I(r)||!u.i(e,"1304276663")"#, r#"if(!I(r)||!(u.i(e,"1304276663")||localAccess.localDesktop(e.get,t))"#),
        (r#"...r.statsig.map(n=>{let r=e.disableGateExposure?"#, r#"...r.statsig.map(n=>{if(n==="1485025891"&&localAccess.localDesktop(t,e.hostId??"local"))return{isLoading:false,isError:false,isCapable:true};let r=e.disableGateExposure?"#),
        (r#"ChYf:(function(e,t,n){n.d(t,{G:()=>E});"#, r#"ChYf:(function(e,t,n){const localAccess=n("OFP1");n.d(t,{G:()=>E});"#),
        (r#"if(!t(g))return"unavailable";if("readingFocusFollowMouse"===e)"#, r#"if(!t(g)&&(!["focusCompletedResponses","highContrast","readingFocus","readingFocusFollowMouse","plainLanguageReplies","explainSelection"].includes(e)||!localAccess.localDesktop(t)))return"unavailable";if("readingFocusFollowMouse"===e)"#),
        (r#"v=i.i(u.u,(e,{get:t})=>{if(!t(g)&&"#, r#"localAccess=n("OFP1"),v=i.i(u.u,(e,{get:t})=>{if(!t(g)&&"#),
        (r#"n.d(t,{},{A:l,W:u})"#, r#"const localOwner="freedom-codex-local-sidebar-sections-v1",
sidebarOwner=r.u(o.u,({get})=>{
const current=get(u);
if(current!=null||!s.x({electron:true}))return current;
return get(i.P).authenticatedAccountId==null&&a.localDesktop(get)?localOwner:null});
n.d(t,{},{A:l,W:u,L:sidebarOwner,D:localOwner})"#),
        (r#"X=F.K(e=>e,void 0),Z=d.T(T.u,e=>new Set)"#, r#"X=F.K(e=>e,void 0),localState=F.K(e=>e,void 0),
readLocal=get=>{const parsed=h.E.safeParse(get(localState,w.D));
return parsed.success?parsed.data:{...Y,sectionOrder:get(X,z)??[]}},
rejectItem=(scope,key)=>{
if(scope.get(w.L)!==w.D)return false;
if(!key.startsWith("codex:project:"))return true;
const projects=n("Wbxh").F(scope.get,c.h6.LOCAL_PROJECTS)??{},id=key.slice(14);
return !Object.hasOwn(projects,id)||projects[id].chatGptBacking!=null},
Z=d.T(T.u,e=>new Set)"#),
        (r#"ee=a.l(T.u,(e,{get:t})=>e.derived$(null,()=>{let e=t(j.v);"#, r#"ee=a.l(T.u,(e,{get:t})=>e.derived$(null,()=>{if(t(w.L)===w.D)return readLocal(t);let e=t(j.v);"#),
        (r#"es=d.u(T.u,({get:e})=>{let t=e(w.W);if(null==t)return Y;"#, r#"es=d.u(T.u,({get:e})=>{if(e(w.L)===w.D)return readLocal(e);let t=e(w.W);if(null==t)return Y;"#),
        (r#"if(0===a.length||e_(e)||null==e.get(w.W))return null;let s=crypto.randomUUID()"#, r#"if(0===a.length||n.some(key=>rejectItem(e,key))||e_(e)||null==e.get(w.L))return null;let s=crypto.randomUUID()"#),
        (r#"function eE(e,t,n){let r=e.get(w.W),i=e.get(_.h),a=e.get(ea).sections"#, r#"function eE(e,t,n){let r=e.get(w.L),i=e.get(_.h),a=e.get(r===w.D?es:ea).sections"#),
        (r#"a.name===s||e_(e))return null;let o=e.get(j.v);"#, r#"a.name===s||e_(e))return null;if(r===w.D)return ek(e,state=>h.v(state,t,s),R.J.sectionUpdated)??null;let o=e.get(j.v);"#),
        (r#"if(null==e.get(w.W))return void o?.(!1);let l=ex(e,n);"#, r#"if(rejectItem(e,n)||null==e.get(w.L))return void o?.(!1);let l=ex(e,n);"#),
        (r#"l=e.get(s?w.A:w.W);if(null==l)return void a?.(!1);let u=e.get(O.n)"#, r#"l=e.get(s?w.A:w.L);if(null==l)return void a?.(!1);
if(l===w.D){
if(e_(e)||r?.kind==="move"&&rejectItem(e,r.itemKey))return void a?.(!1);
const previous=readLocal(e.get),next=t(previous);
if(o()(previous,next))return void a?.(!1);
const save=(from,to)=>{
if(e.get(w.L)!==w.D||!o()(readLocal(e.get),from))return false;
e.set(localState,w.D,to);return true};
const write=()=>{if(!save(previous,next))return void a?.(!1);
g.S(e,()=>({undo:()=>{save(next,previous)},redo:()=>{save(previous,next)}}));a?.(!0)};
return null==n?write():g.p(e,{label:n,transitionQueueKey:w.D},write).value}
let u=e.get(O.n)"#),
        (r#"a=e.get(w.A),s=e.get(O.n),l=e.get(j.v),u=l??(null==a?void 0:s[a])"#, r#"a=e.get(w.L)===w.D?w.D:e.get(w.A),s=e.get(O.n),l=a===w.D?null:e.get(j.v),u=a===w.D?readLocal(e.get):l??(null==a?void 0:s[a])"#),
        (r#"else o()(u,r)||O.N(e,{...s,[a]:r})"#, r#"else if(a===w.D)ek(e,()=>r);else o()(u,r)||O.N(e,{...s,[a]:r})"#),
        (r#"s:el,t:eP,u:ea,w:ec,y:ep"#, r#"s:el,t:eP,u:ea,w:ec,y:ep,rejectItem"#),
        (r#"h:function(e,t){let n=e.get(i.W);if(null==t||null==n)"#, r#"h:function(e,t){let n=e.get(i.L);if(null==t||null==n)"#),
        (r#"return()=>{e.get(i.W)===n&&a.Y(e,r.id,t,s)}"#, r#"return()=>{e.get(i.L)===n&&a.Y(e,r.id,t,s)}"#),
        (r#"r=n?t($.W):null,i=null==r?void 0:n?.hiddenCustomByAccount"#, r#"r=n?t($.L):null,i=null==r?void 0:n?.hiddenCustomByAccount"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/792831.00c5117c3c.js", &[
        (r#"eE=eq.Z("3009531526"),ej=eq.Z("983842163")"#, r#"localDesktop=ta.L(tn.L(to.localAvailable)),eE=eq.Z("3009531526")||localDesktop,ej=eq.Z("983842163")||localDesktop"#),
        (r#"t=_,r=(0,p.c)(5),i=eq.Z("2635985366"),s=ta.L(tn.L(cS.Q)),"#, r#"s=ta.L(tn.L(cS.Q)),t=_&&!(localDesktop&&s==="enabled"),r=(0,p.c)(5),i=eq.Z("2635985366")||localDesktop&&s==="enabled","#),
        (r#"ep=s.y(v.W),eh=s.y(et&&null!=ep?y.$:null)"#, r#"ep=s.y(v.L),eh=s.y(et&&null!=ep?y.$:null)"#),
        (r#"let k=t;b[3]!==I||b[4]!==C"#, r#"let k=localSectionHooks.y(localSectionAccount.W)==null?null:t;b[3]!==I||b[4]!==C"#),
        (r#"m=(0,a.jsx)(uK,{newChatMessage:k"#, r#"m=k==null?null:(0,a.jsx)(uK,{newChatMessage:k"#),
        (r#"function fL(e){let t,n,i,l,o,d,u,h,f,m,g,v,y,b=(0,r.c)(47)"#, r#"const localSectionHooks=n("fo2r"),localSectionAccount=n("r4QU");function fL(e){let t,n,i,l,o,d,u,h,f,m,g,v,y,b=(0,r.c)(47)"#),
        (r#"(0,h.useEffect)(n,a),x[2]!==G?.enabled"#, r#"(0,h.useEffect)(()=>{if(I)nE.r(v.appServices?.desktopApplication?.setFeatures({localCodexNewWindow:localDesktop}))},[I,localDesktop]),(0,h.useEffect)(n,a),x[2]!==G?.enabled"#),
        (r#"e5=s_.a(),e6=e4"#, r#"e5=s_.a(e2),e6=e4"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/242160.32662c940a.js", &[
        (r#"e(A.J,"983842163")"#, r#"(e(A.J,"983842163")||localShortcut)"#),
        (r#"e(A.J,"3009531526")"#, r#"(e(A.J,"3009531526")||localShortcut)"#),
        (r#"let t=e(f.W);return I.filter(r=>"#, r#"let t=e(f.W),localShortcut=t.codexLocal&&r("OFP1").localDesktop(e);return I.filter(r=>"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/227263.9da781085d.js", &[
        (r#"e(S.J,"983842163")"#, r#"(e(S.J,"983842163")||localShortcut)"#),
        (r#"e(S.J,"3009531526")"#, r#"(e(S.J,"3009531526")||localShortcut)"#),
        (r#"let t=e(f.W);return M.filter(a=>"#, r#"let t=e(f.W),localShortcut=t.codexLocal&&a("OFP1").localDesktop(e);return M.filter(a=>"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/667403.513d9ea923.js", &[
        (r#"fSCS(e,t,r){var "#, r#"fSCS(e,t,r){var localMini=r("OFP1").localAvailable,"#),
        (r#"!e(f.R)&&e(f.J,"2635985366")"#, r#"(!e(f.R)&&e(f.J,"2635985366")||e(localMini))"#),
        (r#"!e(f.R)&&e(T.P,"2635985366")"#, r#"(!e(f.R)&&e(T.P,"2635985366")||e(localMini))"#),
        (r#"children:(0,i.jsx)(eN,{})}),t[0]=e"#, r#"children:[(0,i.jsx)(e2,{rowOnly:true},"visibility"),(0,i.jsx)(eN,{},"pets")]}),t[0]=e"#),
        (r#"function e2(){let e,t,r,l,c,d,u,p=(0,n.c)(12)"#, r#"function e2({rowOnly}){let e,t,r,l,c,d,u,p=(0,n.c)(12)"#),
        (r#"u=p[11],u}function e4(e)"#, r#"u=p[11],rowOnly?c:u}function e4(e)"#),
        (r#"...o?[A.customFolder]:[]];"#, r#"...o?[A.customFolder]:[],...e(localMini)?[A.visibility]:[]];"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/616843.55cf355623.js", &[
        (r#"e.get(p.W),v=()=>null!=m&&e.get(p.W)===m&&e.get(g.Q)"#, r#"e.get(p.L),v=()=>null!=m&&e.get(p.L)===m&&!g.rejectItem(e,a)&&e.get(g.Q)"#),
        (r#"O.get(v.W);if(null==t||null!=A&&!await A()||O.get(v.W)"#, r#"O.get(v.L);if(null==t||R.some(key=>y.rejectItem(O,key))||null!=A&&!await A()||O.get(v.L)"#),
        (r#"if(null==e.get(v.W))return[];let d=l??e.get(y.Q),u=Array.isArray(t)?t:[t],"#, r#"if(null==e.get(v.L))return[];let d=l??e.get(y.Q),u=Array.isArray(t)?t:[t];if(u.some(key=>y.rejectItem(e,key)))return[];let "#),
    ], renderer_edits)?;
    renderer.add_javascript_edits(
        "webview/assets/async/23495.6136af1dba.js",
        &[(
            r#"e.get(p.W),_=()=>null!=m&&e.get(p.W)===m&&e.get(h.Q)"#,
            r#"e.get(p.L),_=()=>null!=m&&e.get(p.L)===m&&!h.rejectItem(e,r)&&e.get(h.Q)"#,
        )],
        renderer_edits,
    )?;
    renderer.add_javascript_edits(
        "webview/assets/async/620219.943e310e06.js",
        &[(
            r#"e.get(m.W),x=()=>null!=f&&e.get(m.W)===f&&e.get(h.Q)"#,
            r#"e.get(m.L),x=()=>null!=f&&e.get(m.L)===f&&!h.rejectItem(e,o)&&e.get(h.Q)"#,
        )],
        renderer_edits,
    )?;
    renderer.add_javascript_edits(
        "webview/assets/async/386283.73142ca767.js",
        &[(
            r#"e.get(p.W),v=()=>null!=f&&e.get(p.W)===f&&e.get(h.Q)"#,
            r#"e.get(p.L),v=()=>null!=f&&e.get(p.L)===f&&!h.rejectItem(e,r)&&e.get(h.Q)"#,
        )],
        renderer_edits,
    )?;
    renderer.add_javascript_edits(
        "webview/assets/async/511548.20390321e0.js",
        &[(
            r#"e.get(h.W),v=()=>null!=g&&e.get(h.W)===g&&e.get(m.Q)"#,
            r#"e.get(h.L),v=()=>null!=g&&e.get(h.L)===g&&!m.rejectItem(e,a)&&e.get(m.Q)"#,
        )],
        renderer_edits,
    )?;
    renderer.add_javascript_edits("webview/assets/async/986603.e3af34dfa4.js", &[
        (r#"O.get(v.W);if(null==t||null!=P&&!await P()||O.get(v.W)"#, r#"O.get(v.L);if(null==t||R.some(key=>b.rejectItem(O,key))||null!=P&&!await P()||O.get(v.L)"#),
        (r#"if(null==e.get(v.W))return[];let c=s??e.get(b.Q),u=Array.isArray(t)?t:[t],"#, r#"if(null==e.get(v.L))return[];let c=s??e.get(b.Q),u=Array.isArray(t)?t:[t];if(u.some(key=>b.rejectItem(e,key)))return[];let "#),
        (r#"eg=n("OMIV"),ep=n("Sybe")"#, r#"localWindow=n("OFP1"),eg=n("OMIV"),ep=n("Sybe")"#),
        (r#"eC=!j&&eg.i(r,"459748632")"#, r#"eC=!j&&(eg.i(r,"459748632")||localWindow.privateThread(r.get,C,b,e.historyAccess))"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/948336.1647b88045.js", &[
        (r#"if(o.j(t)&&null!=u&&e.get(I.J,"459748632")){let n=i.cb(u),r=l.getAttribute("data-app-action-sidebar-thread-host-id"),a=g.p(e,r??c.f,u);p.v(e,t,r&&r!==c.f||null!=a?w.C(n,r??c.f,a):n);return}"#, r#"if(o.j(t)&&null!=u){let n=i.cb(u),r=l.getAttribute("data-app-action-sidebar-thread-host-id"),a=g.p(e,r??c.f,u);if(p.v(e,t,r&&r!==c.f||null!=a?w.C(n,r??c.f,a):n,{id:u,host:r,access:a}))return}"#),
        (r#"l=n("OMIV");n.d(t,{},{v:function(e,t,n){return!!r.j(t)&&!!e.get(l.J,"459748632")&&"#, r#"l=n("OMIV"),localWindow=n("OFP1");n.d(t,{},{v:function(e,t,n,thread){return!!r.j(t)&&(!!e.get(l.J,"459748632")||thread&&localWindow.privateThread(e.get,thread.host,thread.id,thread.access))&&"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/246460.6eba4d1f9d.js", &[
        (r#"i=n("OMIV");n.d(t,{},{v:function(e,t,n){return!!a.j(t)&&!!e.get(i.J,"459748632")&&"#, r#"i=n("OMIV"),localWindow=n("OFP1");n.d(t,{},{v:function(e,t,n,thread){return!!a.j(t)&&(!!e.get(i.J,"459748632")||thread&&localWindow.privateThread(e.get,thread.host,thread.id,thread.access))&&"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/359005.80a43c0241.js", &[
        (r#"tD=n("hZax"),tG=n("Bc5r");function tz(e)"#, r#"tD=n("hZax"),tG=n("Bc5r"),localWindow=n("OFP1"),windowSignals=n("fo2r");
const privateConversation=windowSignals.i(v.u,(id,{get})=>id!=null&&localWindow.privateThread(get,get(g.n9,id),id));
function tz(e)"#),
        (r#"openThreadInNewWindow:B}=function(e){let t,n,l=(0,r.c)(8),{conversationId:o}=e,i=a.g(v.u),[d]=u.Ll(),c=tD.Z("459748632")&&null!=o;l[0]!==c||l[1]!==o||l[2]!==i||l[3]!==d?(t=()=>{if(!c||null==o)return;"#, r#"openThreadInNewWindow:B}=function(e){let t,n,l=(0,r.c)(9),{conversationId:o}=e,i=a.g(v.u),[d]=u.Ll(),stock=tD.Z("459748632"),privateLocal=windowSignals._(privateConversation,o),c=(stock||privateLocal&&["local-thread","client-local-thread"].includes(j.value.routeKind)&&(j.value.hostId==null||j.value.hostId===x.f)&&tG.$(d)!=="shared")&&null!=o;l[8]!==stock||l[0]!==c||l[1]!==o||l[2]!==i||l[3]!==d?(t=()=>{if(!c||null==o||!stock&&!i.get(privateConversation,o))return;"#),
        (r#"path:t===x.f?e:tG.C(e,t,n)}))},l[0]=c,l[1]=o"#, r#"path:t===x.f?e:tG.C(e,t,n)}))},l[8]=stock,l[0]=c,l[1]=o"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/443093.29a7e0a437.js", &[
        (r#"a:function(){return a.L(n.L(h))?"header_icon":"off"},c:h"#, r#"a:function(mode){const stock=a.L(n.L(h)),local=a.L(n.L(localActivity));return stock||mode==="codex"&&local?"header_icon":"off"},localActivity,c:h"#),
        (r#""4039078146")&&"denied"!==t(i.E).status));r.d(t,{},{L:"#, r#""4039078146")&&"denied"!==t(i.E).status)),localActivity=r("fo2r").u(o.u,({get})=>!get(h)&&i.localDesktop(get));r.d(t,{},{L:"#),
        (r#"let r=e(eM);if("codex"===t&&!e(eu.z,t))"#, r#"let r=e(eM);if(t==="codex"&&e(en.localActivity))return r.filter(({item})=>tu(e,item,t));if("codex"===t&&!e(eu.z,t))"#),
        (r#"function tu(e,t,r){return"task"===t.kind?"#, r#"function tu(e,t,r){if(r==="codex"&&e(en.localActivity))return t.kind==="task"&&p.privateThread(e,t.threadEntry.hostId??"local",t.threadEntry.conversationId);return"task"===t.kind?"#),
        (r#"if(!t(eu.z,e))return!1;"#, r#"if(e==="codex"&&t(en.localActivity)||!t(eu.z,e))return!1;"#),
        (r#",e.get(eu.z,t)){if("#, r#",!(t==="codex"&&e.get(en.localActivity))&&e.get(eu.z,t)){if("#),
        (r#"if(!e.get(eu.z,t)||n<=o)"#, r#"if(t==="codex"&&e.get(en.localActivity)||!e.get(eu.z,t)||n<=o)"#),
        (r#"return e.hostIds.flatMap(e=>{let t=n?.[e];"#, r#"const localOnly=t==="codex"&&r(d.localActivity);return e.hostIds.flatMap(e=>{if(localOnly&&e!=="local")return[];let t=n?.[e];"#),
    ], renderer_edits)?;
    renderer.add_javascript_edits("webview/assets/async/448362.a8fcdbf736.js", &[
        (r#"a:function(){return i.L(r.L(f))?"header_icon":"off"},c:f"#, r#"a:function(mode){const stock=i.L(r.L(f)),local=i.L(r.L(localActivity));return stock||mode==="codex"&&local?"header_icon":"off"},localActivity,c:f"#),
        (r#""4039078146")&&"denied"!==t(l.E).status));n.d(t,{},{L:"#, r#""4039078146")&&"denied"!==t(l.E).status)),localActivity=n("fo2r").u(a.u,({get})=>!get(f)&&l.localDesktop(get));n.d(t,{},{L:"#),
        (r#"let n=e(e_);if("codex"===t&&!e(ec.z,t))"#, r#"let n=e(e_);if(t==="codex"&&e(er.localActivity))return n.filter(({item})=>tc(e,item,t));if("codex"===t&&!e(ec.z,t))"#),
        (r#"function tc(e,t,n){return"task"===t.kind?"#, r#"function tc(e,t,n){if(n==="codex"&&e(er.localActivity))return t.kind==="task"&&y.privateThread(e,t.threadEntry.hostId??"local",t.threadEntry.conversationId);return"task"===t.kind?"#),
        (r#"if(!t(ec.z,e))return!1;"#, r#"if(e==="codex"&&t(er.localActivity)||!t(ec.z,e))return!1;"#),
        (r#",e.get(ec.z,t)){if("#, r#",!(t==="codex"&&e.get(er.localActivity))&&e.get(ec.z,t)){if("#),
        (r#"if(!e.get(ec.z,t)||r<=a)"#, r#"if(t==="codex"&&e.get(er.localActivity)||!e.get(ec.z,t)||r<=a)"#),
        (r#"return e.hostIds.flatMap(e=>{let t=r?.[e];"#, r#"const localOnly=t==="codex"&&n(u.localActivity);return e.hostIds.flatMap(e=>{if(localOnly&&e!=="local")return[];let t=r?.[e];"#),
    ], renderer_edits)?;
    main.add_javascript_edits(
        ".vite/build/early-bootstrap-928-658cc41b92052989.js",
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
    main.add_javascript_edits(".vite/build/early-bootstrap-134-ff7c3f7718821ee0.js", &[
        (r#"createFreshWindow:d,setDesktopFeatureAvailability:h,setAvatarOverlayFeedbackDiagnosticsEnabled:p"#, r#"createFreshWindow:d,setDesktopFeatureAvailability:h,setLocalCodexNewWindow,setAvatarOverlayFeedbackDiagnosticsEnabled:p"#),
        (r#"accountGeneration:eq.windowManager.accountWindows.generation},t),setAvatarOverlayFeedbackDiagnosticsEnabled:e=>"#, r#"accountGeneration:eq.windowManager.accountWindows.generation},t),setLocalCodexNewWindow:enabled=>ta.setDesktopFeatureAvailability({localCodexNewWindow:enabled}),setAvatarOverlayFeedbackDiagnosticsEnabled:e=>"#),
        (r#"setFeatures:e=>{h({ambientSuggestions:e.ambientSuggestions,"#, r#"setFeatures:e=>{if(typeof e.localCodexNewWindow==="boolean"&&Object.keys(e).length===1){setLocalCodexNewWindow(e.localCodexNewWindow);return}h({ambientSuggestions:e.ambientSuggestions,"#),
        (r#"c.multiWindow&&te.insert(e++,new tR.MenuItem(G))"#, r#"(c.multiWindow||s&&c.localCodexNewWindow)&&te.insert(e++,new tR.MenuItem(G))"#),
    ], main_edits)?;
    // 使用此构建的 Electron、文件系统、路径和 execFile 绑定。
    let launcher = include_str!("skydive.js")
        .replace("26.1212.41730-42668-v0.4.16", "26.1215.61830-46709-v0.4.17")
        .replace("tk.", "tR.")
        .replace("fs = rS, path = tv()", "fs = nJ, path = t_()")
        .replace("eO4(", "eRZ(");
    main.add_javascript_edits(
        ".vite/build/early-bootstrap-134-ff7c3f7718821ee0.js",
        &[
            ("class eR1{options;spot;", &format!("{launcher}\nclass eR1{{options;spot;")),
            ("te=e7?.submenu;if(te){let e=0;", r#"te=e7?.submenu;if(te){let e=0;if(!freedomSkydive().host)te.insert(e++,new tR.MenuItem({label:"Skydive…",click:freedomSkydive().launch}));"#),
        ],
        main_edits,
    )
}
