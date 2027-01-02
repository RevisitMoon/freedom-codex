//! 41015 更换了模块导出、分区状态和速度判断。仅在两份官方归档指纹均匹配后应用。
use crate::asar::Archive;
use anyhow::Result;

type Edits = &'static [(&'static str, &'static str)];
type Resources = &'static [(&'static str, Edits)];

pub(crate) fn apply(
    build: &str,
    renderer: &Archive,
    renderer_edits: &mut Vec<(String, Vec<u8>)>,
    main: &Archive,
    main_edits: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    if matches!(build, "48034" | "49173" | "49946") {
        return crate::desktop_48034::apply(build, renderer, renderer_edits, main, main_edits);
    }
    if build == "46709" {
        return crate::desktop_46709::apply(renderer, renderer_edits, main, main_edits);
    }
    for resources in [
        SPEED,
        LOCAL_ACCESS,
        DESKTOP,
        MINI,
        SECTIONS,
        PLACEMENT,
        WINDOWS,
        ACTIVITY,
    ] {
        for (path, edits) in resources {
            match build {
                "41015" => renderer.add_javascript_edits(path, edits, renderer_edits)?,
                "41890" | "42668" => {
                    crate::desktop_41890::apply(build, renderer, path, edits, renderer_edits)?
                }
                _ => anyhow::bail!("没有匹配的桌面资源布局 {build}"),
            }
        }
    }
    for (path, edits) in NATIVE_MENU {
        main.add_javascript_edits(path, edits, main_edits)?;
    }
    if build == "42668" {
        main.add_javascript_edits(
            ".vite/build/early-bootstrap-916-9df7c52764eb9540.js",
            &[
                ("class eO5{options;spot;", concat!(include_str!("skydive.js"), "\nclass eO5{options;spot;")),
                ("te=e7?.submenu;if(te){let e=0;", r#"te=e7?.submenu;if(te){let e=0;if(!freedomSkydive().host)te.insert(e++,new tk.MenuItem({label:"Skydive…",click:freedomSkydive().launch}));"#),
            ],
            main_edits,
        )?;
    }
    Ok(())
}

// 按主机解析当前认证状态。配置要求、模型档位与每模型速度历史仍由原生逻辑决定。
// ipV4 导出的认证判断同时供菜单和 laKk 的历史恢复使用。
// 无身份的配置继续使用原生空历史，避免不同供应商共享模型设置。
pub(crate) const HISTORY_ACCESS: (&str, &str) = (
    r#"return"chatgpt"===e||"personalAccessToken"===e||"amazonBedrock"===e}"#,
    r#"return"chatgpt"===e||"personalAccessToken"===e||"amazonBedrock"===e||"apikey"===e}"#,
);

const SPEED: Resources = &[
    (
        "webview/assets/async/4635.ff18bc4fdd.js",
        &[
            HISTORY_ACCESS,
            (
                r#"let E=l,M=v?.authMethod??null;"#,
                r#"let E=l||(h==="local"&&v?.authMethod==null&&v?.requiresAuth===false),M=v?.authMethod??null;"#,
            ),
        ],
    ),
    (
        "webview/assets/async/64255.fa20f50039.js",
        &[
            HISTORY_ACCESS,
            (
                r#"let b=t,y=v?.authMethod??null;"#,
                r#"let b=t||(g==="local"&&v?.authMethod==null&&v?.requiresAuth===false),y=v?.authMethod??null;"#,
            ),
        ],
    ),
    (
        "webview/assets/async/248810.60471c7895.js",
        &[
            HISTORY_ACCESS,
            (
                r#"let _=t,b=v?.authMethod??null;"#,
                r#"let _=t||(h==="local"&&v?.authMethod==null&&v?.requiresAuth===false),b=v?.authMethod??null;"#,
            ),
        ],
    ),
    (
        "webview/assets/async/355487.49568e6c2d.js",
        &[
            HISTORY_ACCESS,
            (
                r#"let w=l,_=h?.authMethod??null;"#,
                r#"let w=l||(v==="local"&&h?.authMethod==null&&h?.requiresAuth===false),_=h?.authMethod??null;"#,
            ),
        ],
    ),
    (
        "webview/assets/async/839916.12a57022aa.js",
        &[
            HISTORY_ACCESS,
            (
                r#"let _=t,v=y?.authMethod??null;"#,
                r#"let _=t||(p==="local"&&y?.authMethod==null&&y?.requiresAuth===false),v=y?.authMethod??null;"#,
            ),
        ],
    ),
    (
        "webview/assets/async/847549.73a9e8b43b.js",
        &[
            HISTORY_ACCESS,
            (
                r#"let E=l,b=v?.authMethod??null;"#,
                r#"let E=l||(h==="local"&&v?.authMethod==null&&v?.requiresAuth===false),b=v?.authMethod??null;"#,
            ),
        ],
    ),
    (
        "webview/assets/async/121293.fa058cd048.js",
        &[(
            r#"if("chatgpt"!==n&&"personalAccessToken"!==n&&"amazonBedrock"!==n)return null;"#,
            r#"if("chatgpt"!==n&&"personalAccessToken"!==n&&"amazonBedrock"!==n&&"apikey"!==n&&!(n==null&&t==="local"))return null;"#,
        )],
    ),
    (
        "webview/assets/async/153300.be72ce6b10.js",
        &[(
            r#"if("chatgpt"!==r&&"personalAccessToken"!==r&&"amazonBedrock"!==r)return null;"#,
            r#"if("chatgpt"!==r&&"personalAccessToken"!==r&&"amazonBedrock"!==r&&"apikey"!==r&&!(r==null&&t==="local"))return null;"#,
        )],
    ),
    (
        "webview/assets/async/405615.e14dd0a72a.js",
        &[(
            r#"if("chatgpt"!==r&&"personalAccessToken"!==r&&"amazonBedrock"!==r)return null;"#,
            r#"if("chatgpt"!==r&&"personalAccessToken"!==r&&"amazonBedrock"!==r&&"apikey"!==r&&!(r==null&&t==="local"))return null;"#,
        )],
    ),
    (
        "webview/assets/async/674917.25b8457c2a.js",
        &[(
            r#"if("chatgpt"!==n&&"personalAccessToken"!==n&&"amazonBedrock"!==n)return null;"#,
            r#"if("chatgpt"!==n&&"personalAccessToken"!==n&&"amazonBedrock"!==n&&"apikey"!==n&&!(n==null&&t==="local"))return null;"#,
        )],
    ),
    (
        "webview/assets/async/526419.e8b9b408ba.js",
        &[
            (
                r#"if(null==s||null==o)return null;let c=e(p.b"#,
                r#"if(void 0===s||void 0===o)return null;let c=e(p.b"#,
            ),
            (
                r#"("authLoading"in a?a.authLoading:a.isLoading))return null;let{authMethod:s}=a;return x.E(s,"chatgpt","personalAccessToken","amazonBedrock")?s:null"#,
                r#"("authLoading"in a?a.authLoading:a.isLoading))return void 0;let{authMethod:s}=a;return x.E(s,"chatgpt","personalAccessToken","amazonBedrock","apikey")?s:"local"===t&&s==null&&e(o.b,t)?.account?.requiresOpenaiAuth===false?null:void 0"#,
            ),
        ],
    ),
    (
        "webview/assets/async/905476.b183859eda.js",
        &[
            (
                r#"if(null==i||null==l)return null;let d=e(g.b"#,
                r#"if(void 0===i||void 0===l)return null;let d=e(g.b"#,
            ),
            (
                r#"("authLoading"in s?s.authLoading:s.isLoading))return null;let{authMethod:i}=s;return y.E(i,"chatgpt","personalAccessToken","amazonBedrock")?i:null"#,
                r#"("authLoading"in s?s.authLoading:s.isLoading))return void 0;let{authMethod:i}=s;return y.E(i,"chatgpt","personalAccessToken","amazonBedrock","apikey")?i:"local"===t&&i==null&&e(l.b,t)?.account?.requiresOpenaiAuth===false?null:void 0"#,
            ),
        ],
    ),
];

// 共享本机可用性判断，并同时检查会话和路由的共享状态。
const LOCAL_ACCESS: Resources = &[(
    "webview/assets/async/785732.4ce485c45f.js",
    &[
        (
            r#"OFP1:(function(e,t,n){n.d(t,{m:()=>C,"#,
            r#"OFP1:(function(e,t,n){n.d(t,{m:()=>C,localDesktop:()=>localDesktop,privateThread:()=>privateThread,localAvailable:()=>localAvailable});
function localDesktop(get,host="local"){
if(host!=="local"||get(n("XYHU").I)!=="macOS"||get(O).status!=="allowed")return false;
const auth=get(n("SPnB").P);
return !auth.authLoading&&(auth.authMethod==="apikey"||auth.authMethod==null&&auth.requiresAuth===false)}
function privateThread(get,host,id,access){
if(!id||host!=="local"||access==="shared"||!localDesktop(get,host))return false;
const state=n("Biv6");
return get(state.V,{hostId:host,threadId:id})!=="shared"&&get(state.ol,id)!=="shared"}
n.d(t,{"#,
        ),
        (
            r#"var r=n("RqCy"),i=n("fo2r"),a=n("jwbD"),s=n("skh7")"#,
            r#"var localAvailable=n("fo2r").u(n("OWtl").u,({get})=>localDesktop(get));var r=n("RqCy"),i=n("fo2r"),a=n("jwbD"),s=n("skh7")"#,
        ),
    ],
)];

// 恢复 Appshots、Toys、无障碍选项和快捷键，保留托管策略与系统权限。
const DESKTOP: Resources = &[
    (
        "webview/assets/async/785732.4ce485c45f.js",
        &[
            (
                r#"if(!y(n)||!t(u.J,"1304276663")"#,
                r#"if(!y(n)||!(t(u.J,"1304276663")||localAccess.localDesktop(t,e))"#,
            ),
            (
                r#"sT8g:(function(e,t,n){var r=n("fo2r")"#,
                r#"sT8g:(function(e,t,n){var localAccess=n("OFP1"),r=n("fo2r")"#,
            ),
            (
                r#"if(!y(r)||!u.i(e,"1304276663")"#,
                r#"if(!y(r)||!(u.i(e,"1304276663")||localAccess.localDesktop(e.get,t))"#,
            ),
            (
                r#"...r.statsig.map(n=>{let r=e.disableGateExposure?"#,
                r#"...r.statsig.map(n=>{if(n==="1485025891"&&localAccess.localDesktop(t,e.hostId??"local"))return{isLoading:false,isError:false,isCapable:true};let r=e.disableGateExposure?"#,
            ),
            (
                r#"ChYf:(function(e,t,n){n.d(t,{G:()=>E});"#,
                r#"ChYf:(function(e,t,n){const localAccess=n("OFP1");n.d(t,{G:()=>E});"#,
            ),
            (
                r#"if(!t(_))return"unavailable";if("readingFocusFollowMouse"===e)"#,
                r#"if(!t(_)&&(!["focusCompletedResponses","highContrast","readingFocus","readingFocusFollowMouse","plainLanguageReplies","explainSelection"].includes(e)||!localAccess.localDesktop(t)))return"unavailable";if("readingFocusFollowMouse"===e)"#,
            ),
            (
                r#"v=i.i(u.u,(e,{get:t})=>{if(!t(_)&&"#,
                r#"localAccess=n("OFP1"),v=i.i(u.u,(e,{get:t})=>{if(!t(_)&&"#,
            ),
        ],
    ),
    (
        "webview/assets/async/276681.9a38b12394.js",
        &[(
            r#"eU=eV.Z("3009531526"),eB=eV.Z("983842163")"#,
            r#"localDesktop="darwin"===n_.$()&&!a&&("apikey"===n||null==n&&!1===r)&&K.status==="allowed",eU=eV.Z("3009531526")||localDesktop,eB=eV.Z("983842163")||localDesktop"#,
        )],
    ),
    (
        "webview/assets/async/23815.01c51f6867.js",
        &[
            (
                r#"e(k.J,"983842163")"#,
                r#"(e(k.J,"983842163")||localShortcut)"#,
            ),
            (
                r#"e(k.J,"3009531526")"#,
                r#"(e(k.J,"3009531526")||localShortcut)"#,
            ),
            (
                r#"let t=e(m.W);return C.filter(s=>"#,
                r#"let t=e(m.W),localShortcut=t.codexLocal&&s("OFP1").localDesktop(e);return C.filter(s=>"#,
            ),
        ],
    ),
    (
        "webview/assets/async/905476.b183859eda.js",
        &[
            (
                r#"e(S.J,"983842163")"#,
                r#"(e(S.J,"983842163")||localShortcut)"#,
            ),
            (
                r#"e(S.J,"3009531526")"#,
                r#"(e(S.J,"3009531526")||localShortcut)"#,
            ),
            (
                r#"let t=e(m.W);return P.filter(s=>"#,
                r#"let t=e(m.W),localShortcut=t.codexLocal&&s("OFP1").localDesktop(e);return P.filter(s=>"#,
            ),
        ],
    ),
];

// Mini 仅在本机宠物功能开启时补充按需选项。
const MINI: Resources = &[
    (
        "webview/assets/async/276681.9a38b12394.js",
        &[(
            r#"u||"loading"===em||nE.r(v.appServices?.desktopApplication?.restoreOverlay({onDemandEnabled:L,petsEnabled:"enabled"===em}))},[L,u,em]"#,
            r#"const localMini=localDesktop&&"enabled"===em;u&&!localMini||"loading"===em||nE.r(v.appServices?.desktopApplication?.restoreOverlay({onDemandEnabled:L||localMini,petsEnabled:"enabled"===em}))},[L,u,em,localDesktop]"#,
        )],
    ),
    (
        "webview/assets/async/86448.129d650bc6.js",
        &[
            (
                r#"fSCS(e,t,s){var "#,
                r#"fSCS(e,t,s){var localMini=s("OFP1").localAvailable,"#,
            ),
            (
                r#"!e(x.R)&&e(x.J,"2635985366")"#,
                r#"(!e(x.R)&&e(x.J,"2635985366")||e(h.Y)&&e(localMini))"#,
            ),
            (
                r#"!e(x.R)&&e(v.P,"2635985366")"#,
                r#"(!e(x.R)&&e(v.P,"2635985366")||e(h.Y)&&e(localMini))"#,
            ),
            (
                r#"children:(0,l.jsx)(eE,{})}),t[0]=e"#,
                r#"children:[(0,l.jsx)(e1,{rowOnly:true},"visibility"),(0,l.jsx)(eE,{},"pets")]}),t[0]=e"#,
            ),
            (
                r#"function e1(){let e,t,s,o,c,d,u=(0,n.c)(11)"#,
                r#"function e1({rowOnly}){let e,t,s,o,c,d,u=(0,n.c)(11)"#,
            ),
            (
                r#"u[10]=d):d=u[10],d}function e2()"#,
                r#"u[10]=d):d=u[10],rowOnly?o:d}function e2()"#,
            ),
            (
                r#"...r?[y.customFolder]:[]];"#,
                r#"...r?[y.customFolder]:[],...e(h.Y)&&e(localMini)?[y.visibility]:[]];"#,
            ),
        ],
    ),
    (
        "webview/assets/async/905476.b183859eda.js",
        &[
            (
                r#"fSCS(e,t,s){var "#,
                r#"fSCS(e,t,s){var localMini=s("OFP1").localAvailable,"#,
            ),
            (
                r#"!e(y.R)&&e(y.J,"2635985366")"#,
                r#"(!e(y.R)&&e(y.J,"2635985366")||e(m.Y)&&e(localMini))"#,
            ),
            (
                r#"!e(y.R)&&e(w.P,"2635985366")"#,
                r#"(!e(y.R)&&e(w.P,"2635985366")||e(m.Y)&&e(localMini))"#,
            ),
            (
                r#"...r?[v.customFolder]:[]];"#,
                r#"...r?[v.customFolder]:[],...e(m.Y)&&e(localMini)?[v.visibility]:[]];"#,
            ),
        ],
    ),
];

// 沿用旧本地键，独立于账号与关联文件夹。写入和撤销都检查当前所有者。
const SECTIONS: Resources = &[
    (
        "webview/assets/async/785732.4ce485c45f.js",
        &[
            (
                r#"n.d(t,{},{A:l,W:u})"#,
                r#"const localOwner="freedom-codex-local-sidebar-sections-v1",
sidebarOwner=r.u(o.u,({get})=>{
const current=get(u);
if(current!=null||!s.x({electron:true}))return current;
return get(i.P).authenticatedAccountId==null&&a.localDesktop(get)?localOwner:null});
n.d(t,{},{A:l,W:u,L:sidebarOwner,D:localOwner})"#,
            ),
            (
                r#"z=G.K(e=>e,void 0),X=d.T(A.u,e=>new Set)"#,
                r#"z=G.K(e=>e,void 0),localState=G.K(e=>e,void 0),
readLocal=get=>{const parsed=h.E.safeParse(get(localState,w.D));
return parsed.success?parsed.data:{...Y,sectionOrder:get(z,K)??[]}},
rejectItem=(scope,key)=>{
if(scope.get(w.L)!==w.D)return false;
if(!key.startsWith("codex:project:"))return true;
const projects=n("Wbxh").F(scope.get,c.h6.LOCAL_PROJECTS)??{},id=key.slice(14);
return !Object.hasOwn(projects,id)||projects[id].chatGptBacking!=null},
X=d.T(A.u,e=>new Set)"#,
            ),
            (
                r#"J=a.l(A.u,(e,{get:t})=>e.derived$(null,()=>{let e=t(B.v);"#,
                r#"J=a.l(A.u,(e,{get:t})=>e.derived$(null,()=>{if(t(w.L)===w.D)return readLocal(t);let e=t(B.v);"#,
            ),
            (
                r#"ea=d.u(A.u,({get:e})=>{let t=e(w.W);if(null==t)return Y;"#,
                r#"ea=d.u(A.u,({get:e})=>{if(e(w.L)===w.D)return readLocal(e);let t=e(w.W);if(null==t)return Y;"#,
            ),
            (
                r#"if(0===i.length||e_(e)||null==e.get(w.W))return null;let a=crypto.randomUUID()"#,
                r#"if(0===i.length||n.some(key=>rejectItem(e,key))||e_(e)||null==e.get(w.L))return null;let a=crypto.randomUUID()"#,
            ),
            (
                r#"function ev(e,t,n){let r=e.get(w.W),i=e.get(g.h),a=e.get(ei).sections"#,
                r#"function ev(e,t,n){let r=e.get(w.L),i=e.get(g.h),a=e.get(r===w.D?ea:ei).sections"#,
            ),
            (
                r#"a.name===s||e_(e))return null;let o=e.get(B.v);"#,
                r#"a.name===s||e_(e))return null;if(r===w.D)return eO(e,state=>h.v(state,t,s),O.J.sectionUpdated)??null;let o=e.get(B.v);"#,
            ),
            (
                r#"if(null==e.get(w.W))return void o?.(!1);let l=eR(e,n);"#,
                r#"if(rejectItem(e,n)||null==e.get(w.L))return void o?.(!1);let l=eR(e,n);"#,
            ),
            (
                r#"l=e.get(s?w.A:w.W);if(null==l)return void a?.(!1);let u=e.get(P.n)"#,
                r#"l=e.get(s?w.A:w.L);if(null==l)return void a?.(!1);
if(l===w.D){
if(e_(e)||r?.kind==="move"&&rejectItem(e,r.itemKey))return void a?.(!1);
const previous=readLocal(e.get),next=t(previous);
if(o()(previous,next))return void a?.(!1);
const save=(from,to)=>{
if(e.get(w.L)!==w.D||!o()(readLocal(e.get),from))return false;
e.set(localState,w.D,to);return true};
const write=()=>{if(!save(previous,next))return void a?.(!1);
_.S(e,()=>({undo:()=>{save(next,previous)},redo:()=>{save(previous,next)}}));a?.(!0)};
return null==n?write():_.p(e,{label:n,transitionQueueKey:w.D},write).value}
let u=e.get(P.n)"#,
            ),
            (
                r#"a=e.get(w.A),s=e.get(P.n),l=e.get(B.v),u=l??(null==a?void 0:s[a])"#,
                r#"a=e.get(w.L)===w.D?w.D:e.get(w.A),s=e.get(P.n),l=a===w.D?null:e.get(B.v),u=a===w.D?readLocal(e.get):l??(null==a?void 0:s[a])"#,
            ),
            (
                r#"else o()(u,r)||P.N(e,{...s,[a]:r})"#,
                r#"else if(a===w.D)eO(e,()=>r);else o()(u,r)||P.N(e,{...s,[a]:r})"#,
            ),
            (
                r#"s:eo,t:ew,u:ei,w:ed,y:ec"#,
                r#"s:eo,t:ew,u:ei,w:ed,y:ec,rejectItem"#,
            ),
            (
                r#"h:function(e,t){let n=e.get(i.W);if(null==t||null==n)"#,
                r#"h:function(e,t){let n=e.get(i.L);if(null==t||null==n)"#,
            ),
            (
                r#"return()=>{e.get(i.W)===n&&a.Y(e,r.id,t,s)}"#,
                r#"return()=>{e.get(i.L)===n&&a.Y(e,r.id,t,s)}"#,
            ),
            (
                r#"r=n?t(G.W):null,i=null==r?void 0:n?.hiddenCustomByAccount"#,
                r#"r=n?t(G.L):null,i=null==r?void 0:n?.hiddenCustomByAccount"#,
            ),
        ],
    ),
    (
        "webview/assets/async/276681.9a38b12394.js",
        &[
            (
                r#"et=l.y(v.W),en=l.y(z&&null!=et?y.$:null)"#,
                r#"et=l.y(v.L),en=l.y(z&&null!=et?y.$:null)"#,
            ),
            (
                r#"let k=t;b[3]!==I||b[4]!==E"#,
                r#"let k=localSectionHooks.y(localSectionAccount.W)==null?null:t;b[3]!==I||b[4]!==E"#,
            ),
            (
                r#"m=(0,r.jsx)(hH,{newChatMessage:k"#,
                r#"m=k==null?null:(0,r.jsx)(hH,{newChatMessage:k"#,
            ),
        ],
    ),
];

// 各个异步菜单分别验证项目归属，阻止把远程和聊天项目加入本地分区。
const PLACEMENT: Resources = &[
    (
        "webview/assets/async/833796.9f54153f17.js",
        &[
            (
                r#"e.get(p.W),v=()=>null!=f&&e.get(p.W)===f&&e.get(g.Q)"#,
                r#"e.get(p.L),v=()=>null!=f&&e.get(p.L)===f&&!g.rejectItem(e,n)&&e.get(g.Q)"#,
            ),
            (
                r#"q.get(g.W);if(null==t||null!=_&&!await _()||q.get(g.W)"#,
                r#"q.get(g.L);if(null==t||k.some(key=>m.rejectItem(q,key))||null!=_&&!await _()||q.get(g.L)"#,
            ),
            (
                r#"if(null==e.get(g.W))return[];let u=o??e.get(m.Q),d=Array.isArray(t)?t:[t],"#,
                r#"if(null==e.get(g.L))return[];let u=o??e.get(m.Q),d=Array.isArray(t)?t:[t];if(d.some(key=>m.rejectItem(e,key)))return[];let "#,
            ),
        ],
    ),
    (
        "webview/assets/async/892994.24f9ddbcfc.js",
        &[(
            r#"e.get(h.W),_=()=>null!=g&&e.get(h.W)===g&&e.get(p.Q)"#,
            r#"e.get(h.L),_=()=>null!=g&&e.get(h.L)===g&&!p.rejectItem(e,r)&&e.get(p.Q)"#,
        )],
    ),
    (
        "webview/assets/async/470095.4dd2d33551.js",
        &[(
            r#"e.get(m.W),x=()=>null!=g&&e.get(m.W)===g&&e.get(h.Q)"#,
            r#"e.get(m.L),x=()=>null!=g&&e.get(m.L)===g&&!h.rejectItem(e,o)&&e.get(h.Q)"#,
        )],
    ),
    (
        "webview/assets/async/481680.6a62373f05.js",
        &[(
            r#"e.get(h.W),v=()=>null!=f&&e.get(h.W)===f&&e.get(p.Q)"#,
            r#"e.get(h.L),v=()=>null!=f&&e.get(h.L)===f&&!p.rejectItem(e,r)&&e.get(p.Q)"#,
        )],
    ),
    (
        "webview/assets/async/35707.40e8c370fb.js",
        &[(
            r#"e.get(p.W),v=()=>null!=h&&e.get(p.W)===h&&e.get(f.Q)"#,
            r#"e.get(p.L),v=()=>null!=h&&e.get(p.L)===h&&!f.rejectItem(e,n)&&e.get(f.Q)"#,
        )],
    ),
    (
        "webview/assets/async/832892.b097ba491a.js",
        &[
            (
                r#"x.get(f.W);if(null==t||null!=S&&!await S()||x.get(f.W)"#,
                r#"x.get(f.L);if(null==t||T.some(key=>m.rejectItem(x,key))||null!=S&&!await S()||x.get(f.L)"#,
            ),
            (
                r#"if(null==e.get(f.W))return[];let d=s??e.get(m.Q),u=Array.isArray(t)?t:[t],"#,
                r#"if(null==e.get(f.L))return[];let d=s??e.get(m.Q),u=Array.isArray(t)?t:[t];if(u.some(key=>m.rejectItem(e,key)))return[];let "#,
            ),
        ],
    ),
    (
        "webview/assets/async/276681.9a38b12394.js",
        &[(
            r#"function pt(e){let t,n,a,l,o,c,u,h,f,m,g,v,y,b=(0,i.c)(47)"#,
            r#"const localSectionHooks=n("fo2r"),localSectionAccount=n("r4QU");function pt(e){let t,n,a,l,o,c,u,h,f,m,g,v,y,b=(0,i.c)(47)"#,
        )],
    ),
];

// 沿用原生窗口路由，仅为本机私有会话补充入口。
const WINDOWS: Resources = &[
    (
        "webview/assets/async/832892.b097ba491a.js",
        &[
            (
                r#"ed=n("OMIV"),eu=n("Sybe")"#,
                r#"localWindow=n("OFP1"),ed=n("OMIV"),eu=n("Sybe")"#,
            ),
            (
                r#"ew=!j&&ed.i(i,"459748632")"#,
                r#"ew=!j&&(ed.i(i,"459748632")||localWindow.privateThread(i.get,S,C,e.historyAccess))"#,
            ),
        ],
    ),
    (
        "webview/assets/async/471129.81fdd63357.js",
        &[(
            r#"if(l.j(t)&&null!=c&&e.get(I.J,"459748632")){let n=o.cb(c),r=i.getAttribute("data-app-action-sidebar-thread-host-id"),a=f.p(e,r??u.f,c);h.v(e,t,r&&r!==u.f||null!=a?x.C(n,r??u.f,a):n);return}"#,
            r#"if(l.j(t)&&null!=c){let n=o.cb(c),r=i.getAttribute("data-app-action-sidebar-thread-host-id"),a=f.p(e,r??u.f,c);if(h.v(e,t,r&&r!==u.f||null!=a?x.C(n,r??u.f,a):n,{id:c,host:r,access:a}))return}"#,
        )],
    ),
    (
        "webview/assets/async/196559.5384201561.js",
        &[(
            r#"i=n("OMIV");n.d(t,{},{v:function(e,t,n){return!!a.j(t)&&!!e.get(i.J,"459748632")&&"#,
            r#"i=n("OMIV"),localWindow=n("OFP1");n.d(t,{},{v:function(e,t,n,thread){return!!a.j(t)&&(!!e.get(i.J,"459748632")||thread&&localWindow.privateThread(e.get,thread.host,thread.id,thread.access))&&"#,
        )],
    ),
    (
        "webview/assets/async/409195.7621894dd0.js",
        &[(
            r#"l=n("OMIV");n.d(t,{},{v:function(e,t,n){return!!r.j(t)&&!!e.get(l.J,"459748632")&&"#,
            r#"l=n("OMIV"),localWindow=n("OFP1");n.d(t,{},{v:function(e,t,n,thread){return!!r.j(t)&&(!!e.get(l.J,"459748632")||thread&&localWindow.privateThread(e.get,thread.host,thread.id,thread.access))&&"#,
        )],
    ),
    (
        "webview/assets/async/568254.5f0e206088.js",
        &[
            (
                r#"tV=n("hZax"),tY=n("Bc5r");function tH(e)"#,
                r#"tV=n("hZax"),tY=n("Bc5r"),localWindow=n("OFP1"),windowSignals=n("fo2r");
const privateConversation=windowSignals.i(v.u,(id,{get})=>id!=null&&localWindow.privateThread(get,get(f.n9,id),id));
function tH(e)"#,
            ),
            (
                r#"openThreadInNewWindow:D}=function(e){let t,n,l=(0,r.c)(8),{conversationId:o}=e,i=a.g(v.u),[d]=u.Ll(),c=tV.Z("459748632")&&null!=o;l[0]!==c||l[1]!==o||l[2]!==i||l[3]!==d?(t=()=>{if(!c||null==o)return;"#,
                r#"openThreadInNewWindow:D}=function(e){let t,n,l=(0,r.c)(9),{conversationId:o}=e,i=a.g(v.u),[d]=u.Ll(),stock=tV.Z("459748632"),privateLocal=windowSignals._(privateConversation,o),c=(stock||privateLocal&&["local-thread","client-local-thread"].includes(I.value.routeKind)&&(I.value.hostId==null||I.value.hostId===x.f)&&tY.$(d)!=="shared")&&null!=o;l[8]!==stock||l[0]!==c||l[1]!==o||l[2]!==i||l[3]!==d?(t=()=>{if(!c||null==o||!stock&&!i.get(privateConversation,o))return;"#,
            ),
            (
                r#"path:t===x.f?e:tY.C(e,t,n)}))},l[0]=c,l[1]=o"#,
                r#"path:t===x.f?e:tY.C(e,t,n)}))},l[8]=stock,l[0]=c,l[1]=o"#,
            ),
        ],
    ),
    (
        "webview/assets/async/276681.9a38b12394.js",
        &[(
            r#"(0,p.useEffect)(()=>{e.set(s9.u,eb?.enabled===!1)}"#,
            r#"(0,p.useEffect)(()=>{if(!a&&K.status!=="loading")nE.r(v.appServices?.desktopApplication?.setFeatures({localCodexNewWindow:localDesktop}))},[a,K.status,localDesktop]),(0,p.useEffect)(()=>{e.set(s9.u,eb?.enabled===!1)}"#,
        )],
    ),
];

// 单独发布新建窗口状态，避免同时改变其他多窗口能力。
const NATIVE_MENU: Resources = &[
    (
        ".vite/build/early-bootstrap-868-c90de5b8059c0e09.js",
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
    ),
    (
        ".vite/build/early-bootstrap-916-9df7c52764eb9540.js",
        &[
            (
                r#"createFreshWindow:u,setDesktopFeatureAvailability:h,setAvatarOverlayFeedbackDiagnosticsEnabled:p"#,
                r#"createFreshWindow:u,setDesktopFeatureAvailability:h,setLocalCodexNewWindow,setAvatarOverlayFeedbackDiagnosticsEnabled:p"#,
            ),
            (
                r#"accountGeneration:eN.windowManager.accountWindows.generation},t),setAvatarOverlayFeedbackDiagnosticsEnabled:e=>"#,
                r#"accountGeneration:eN.windowManager.accountWindows.generation},t),setLocalCodexNewWindow:enabled=>tn.setDesktopFeatureAvailability({localCodexNewWindow:enabled}),setAvatarOverlayFeedbackDiagnosticsEnabled:e=>"#,
            ),
            (
                r#"setFeatures:e=>{h({ambientSuggestions:e.ambientSuggestions,"#,
                r#"setFeatures:e=>{if(typeof e.localCodexNewWindow==="boolean"&&Object.keys(e).length===1){setLocalCodexNewWindow(e.localCodexNewWindow);return}h({ambientSuggestions:e.ambientSuggestions,"#,
            ),
            (
                r#"c.multiWindow&&te.insert(e++,new tk.MenuItem(G))"#,
                r#"(c.multiWindow||s&&c.localCodexNewWindow)&&te.insert(e++,new tk.MenuItem(G))"#,
            ),
        ],
    ),
];

// 仅向 Codex 侧栏补充本机活动，过滤共享会话、云任务和其他主机。
const ACTIVITY: Resources = &[
    (
        "webview/assets/async/276681.9a38b12394.js",
        &[(r#"eQ=sH.a(),eJ=eY"#, r#"eQ=sH.a(eZ),eJ=eY"#)],
    ),
    (
        "webview/assets/async/443093.704bb1a0b6.js",
        &[
            (
                r#"a:function(){return a.L(n.L(h))?"header_icon":"off"},c:h"#,
                r#"a:function(mode){const stock=a.L(n.L(h)),local=a.L(n.L(localActivity));return stock||mode==="codex"&&local?"header_icon":"off"},localActivity,c:h"#,
            ),
            (
                r#""4039078146")&&"denied"!==t(i.E).status));r.d(t,{},{L:"#,
                r#""4039078146")&&"denied"!==t(i.E).status)),localActivity=r("fo2r").u(l.u,({get})=>!get(h)&&i.localDesktop(get));r.d(t,{},{L:"#,
            ),
            (
                r#"let r=e(eE);if("codex"===t&&!e(es.z,t))"#,
                r#"let r=e(eE);if(t==="codex"&&e(ee.localActivity))return r.filter(({item})=>ta(e,item,t));if("codex"===t&&!e(es.z,t))"#,
            ),
            (
                r#"function ta(e,t,r){return"task"===t.kind?"#,
                r#"function ta(e,t,r){if(r==="codex"&&e(ee.localActivity))return t.kind==="task"&&m.privateThread(e,t.threadEntry.hostId??"local",t.threadEntry.conversationId);return"task"===t.kind?"#,
            ),
            (
                r#"if(!t(es.z,e))return!1;"#,
                r#"if(e==="codex"&&t(ee.localActivity)||!t(es.z,e))return!1;"#,
            ),
            (
                r#",e.get(es.z,t)){if("#,
                r#",!(t==="codex"&&e.get(ee.localActivity))&&e.get(es.z,t)){if("#,
            ),
            (
                r#"if(!e.get(es.z,t)||n<=l)"#,
                r#"if(t==="codex"&&e.get(ee.localActivity)||!e.get(es.z,t)||n<=l)"#,
            ),
            (
                r#"return e.hostIds.flatMap(e=>{let t=n?.[e];"#,
                r#"const localOnly=t==="codex"&&r(d.localActivity);return e.hostIds.flatMap(e=>{if(localOnly&&e!=="local")return[];let t=n?.[e];"#,
            ),
        ],
    ),
    (
        "webview/assets/async/448362.d33e0a8eaa.js",
        &[
            (
                r#"a:function(){return l.L(r.L(f))?"header_icon":"off"},c:f"#,
                r#"a:function(mode){const stock=l.L(r.L(f)),local=l.L(r.L(localActivity));return stock||mode==="codex"&&local?"header_icon":"off"},localActivity,c:f"#,
            ),
            (
                r#""4039078146")&&"denied"!==t(a.E).status));n.d(t,{},{L:"#,
                r#""4039078146")&&"denied"!==t(a.E).status)),localActivity=n("fo2r").u(i.u,({get})=>!get(f)&&a.localDesktop(get));n.d(t,{},{L:"#,
            ),
            (
                r#"let n=e(eb);if("codex"===t&&!e(eo.z,t))"#,
                r#"let n=e(eb);if(t==="codex"&&e(ee.localActivity))return n.filter(({item})=>tl(e,item,t));if("codex"===t&&!e(eo.z,t))"#,
            ),
            (
                r#"function tl(e,t,n){return"task"===t.kind?"#,
                r#"function tl(e,t,n){if(n==="codex"&&e(ee.localActivity))return t.kind==="task"&&m.privateThread(e,t.threadEntry.hostId??"local",t.threadEntry.conversationId);return"task"===t.kind?"#,
            ),
            (
                r#"if(!t(eo.z,e))return!1;"#,
                r#"if(e==="codex"&&t(ee.localActivity)||!t(eo.z,e))return!1;"#,
            ),
            (
                r#",e.get(eo.z,t)){if("#,
                r#",!(t==="codex"&&e.get(ee.localActivity))&&e.get(eo.z,t)){if("#,
            ),
            (
                r#"if(!e.get(eo.z,t)||r<=i)"#,
                r#"if(t==="codex"&&e.get(ee.localActivity)||!e.get(eo.z,t)||r<=i)"#,
            ),
            (
                r#"return e.hostIds.flatMap(e=>{let t=r?.[e];"#,
                r#"const localOnly=t==="codex"&&n(u.localActivity);return e.hostIds.flatMap(e=>{if(localOnly&&e!=="local")return[];let t=r?.[e];"#,
            ),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn speed_routes_have_separate_targets() {
        let paths: HashSet<_> = SPEED.iter().map(|(path, _)| path).collect();
        assert_eq!(paths.len(), 12);
        assert_eq!(
            SPEED
                .iter()
                .filter(|(_, edits)| edits.contains(&HISTORY_ACCESS))
                .count(),
            6
        );
        for (path, edits) in SPEED {
            assert!(
                edits.iter().any(|(_, after)| after.contains("apikey")),
                "{path}"
            );
            assert!(
                edits.iter().any(|(_, after)| after.contains("local")),
                "{path}"
            );
        }
    }

    #[test]
    fn merged_click_handlers_keep_all_edits() {
        for build in ["41890", "42668"] {
            check_merged_layout(build);
        }
    }

    fn check_merged_layout(build: &str) {
        use crate::desktop_41890::{adapt, resource};
        let mut files = HashSet::new();
        let mut changed = HashSet::new();
        let mut seen = HashSet::new();
        let mut variants = 0;
        for resources in [
            SPEED,
            LOCAL_ACCESS,
            DESKTOP,
            MINI,
            SECTIONS,
            PLACEMENT,
            WINDOWS,
            ACTIVITY,
        ] {
            for &(source, edits) in resources {
                let path = resource(build, source);
                files.insert(path);
                if path != source {
                    changed.insert(source);
                }
                for &edit in edits {
                    let (before, after) = adapt(edit);
                    variants += usize::from(before != edit.0);
                    assert_ne!(before, after);
                    assert!(seen.insert((path, before)), "重复的匹配项 {path}");
                }
            }
        }
        assert_eq!((files.len(), changed.len(), variants), (27, 14, 9));
        let (state, view) = match build {
            "41890" => (
                "webview/assets/async/785732.dc176e03e0.js",
                "webview/assets/async/832345.5104d7f7a2.js",
            ),
            "42668" => (
                "webview/assets/async/785732.399b7ee960.js",
                "webview/assets/async/832345.d5b6982085.js",
            ),
            _ => unreachable!(),
        };
        assert!(files.contains(state) && files.contains(view));
    }

    #[test]
    fn desktop_edits_are_unique_per_script() {
        let mut seen = HashSet::new();
        for resources in [
            SPEED,
            LOCAL_ACCESS,
            DESKTOP,
            MINI,
            SECTIONS,
            PLACEMENT,
            WINDOWS,
            ACTIVITY,
            NATIVE_MENU,
        ] {
            for (path, edits) in resources {
                for (before, after) in *edits {
                    assert_ne!(before, after);
                    assert!(seen.insert((path, before)), "重复的匹配项 {path}");
                }
            }
        }
    }
}
