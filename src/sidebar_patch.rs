//! 为 macOS 的未登录用户恢复本地项目分区。

use anyhow::{Result, bail};

use crate::asar::Archive;

const LOCAL_SCOPE: (&str, &str) = (
    r#"n.d(t,{},{A:l,W:u})"#,
    concat!(
        r#"const localOwner="freedom-codex-local-sidebar-sections-v1";"#,
        r#"const sidebarOwner=(0,r.un)(o.u,({get:e})=>{"#,
        r#"if(!(0,s.x)({electron:!0}))return null;const owner=e(u);if(null!=owner)return owner;"#,
        r#"const auth=e(i.PO);return !auth.authLoading&&null==auth.authenticatedAccountId&&"#,
        r#"("apikey"===auth.authMethod||(null==auth.authMethod&&auth.requiresAuth===false))?localOwner:null});"#,
        r#"n.d(t,{},{A:l,W:u,L:sidebarOwner,D:localOwner})"#,
    ),
);

const PIN_UNDO: (&str, &str) = (
    r#"h:function(e,t){let n=e.get(i.W);if(null==t||null==n)return;let r=e.get(a.QV)"#,
    r#"h:function(e,t){let n=e.get(i.L);if(null==t||null==n)return;let r=e.get(a.QV)"#,
);
const PIN_UNDO_RESTORE: (&str, &str) = (
    r#"return()=>{e.get(i.W)===n&&(0,a.Y9)(e,r.id,t,s)}"#,
    r#"return()=>{e.get(i.L)===n&&(0,a.Y9)(e,r.id,t,s)}"#,
);

const SECTION_STATE_33981: &[(&str, &str)] = &[
    LOCAL_SCOPE,
    // Reuse the desktop persisted-atom store under a key independent of account sections.
    (
        r#"q=(0,L.Kn)(e=>e,void 0),Y=(0,o.T1)(E.u,e=>new Set)"#,
        concat!(
            r#"q=(0,L.Kn)(e=>e,void 0),"#,
            r#"localSectionState=(0,L.Kn)(e=>e,void 0),"#,
            r#"readLocalSections=e=>{const state=u.Eg.safeParse(e(localSectionState,S.D));"#,
            r#"return state.success?state.data:{...j,sectionOrder:e(q,B)??[]}},"#,
            r#"Y=(0,o.T1)(E.u,e=>new Set)"#,
        ),
    ),
    (
        r#"$=(0,o.un)(E.u,({get:e})=>{let t=e(S.A);return null==t?"#,
        r#"$=(0,o.un)(E.u,({get:e})=>{if(e(S.L)===S.D)return readLocalSections(e);let t=e(S.A);return null==t?"#,
    ),
    (
        r#"get:e})=>null==e(S.W)?j:e(Q)"#,
        r#"get:e})=>e(S.L)===S.D?readLocalSections(e):null==e(S.W)?j:e(Q)"#,
    ),
    // Local sections contain registered local projects and retain their original project IDs.
    (
        r#"function es(e,t){return!1}"#,
        concat!(
            r#"function es(e,t){if(e.get(S.L)!==S.D)return!1;"#,
            r#"if(!t.startsWith("codex:project:"))return!0;"#,
            r#"const projects=(0,g.F6)(e.get,l.Q2Y.LOCAL_PROJECTS)??{},id=t.slice(14);"#,
            r#"return !Object.hasOwn(projects,id)||null!=projects[id].chatGptBacking}"#,
        ),
    ),
    (
        r#"if(es(e,n)||null==e.get(S.W))return void o?.(!1)"#,
        r#"if(es(e,n)||null==e.get(S.L))return void o?.(!1)"#,
    ),
    (
        r#"l=e.get(o?S.A:S.W);if(null==l)return void a?.(!1);if(r?.kind==="#,
        concat!(
            r#"l=e.get(o?S.A:S.L);if(null==l)return void a?.(!1);"#,
            r#"if(l===S.D){if(r?.kind==="move"&&es(e,r.itemKey))return void a?.(!1);"#,
            r#"const previous=readLocalSections(e.get),next=t(previous);"#,
            r#"if(s()(previous,next))return void a?.(!1);"#,
            r#"const save=(from,to)=>{if(e.get(S.L)!==S.D||!s()(readLocalSections(e.get),from))return false;"#,
            r#"e.set(localSectionState,S.D,to);return true};"#,
            r#"const write=()=>{if(!save(previous,next))return void a?.(!1);"#,
            r#"(0,p.SY)(e,()=>({undo:()=>{save(next,previous)},redo:()=>{save(previous,next)}}));a?.(!0)};"#,
            r#"return null==n?write():(0,p.pA)(e,{label:n,transitionQueueKey:S.D},write).value}"#,
            r#"if(r?.kind==="#,
        ),
    ),
    (
        r#"0===i.length||null==e.get(S.W))return null;let a=crypto.randomUUID()"#,
        r#"0===i.length||null==e.get(S.L))return null;let a=crypto.randomUUID()"#,
    ),
    (
        r#"a=e.get(S.A),o=e.get(b.nm),l=null==a?void 0:o[a],d=null==a?e.get(q,B):l?.sectionOrder"#,
        r#"a=e.get(S.L)===S.D?S.D:e.get(S.A),o=e.get(b.nm),l=a===S.D?readLocalSections(e.get):null==a?void 0:o[a],d=null==a?e.get(q,B):l?.sectionOrder"#,
    ),
    (
        r#"s()(l,t)||(0,b.Nj)(e,{...o,[a]:t})}(0,R.sN)"#,
        r#"s()(l,t)||(a===S.D?e.set(localSectionState,S.D,t):(0,b.Nj)(e,{...o,[a]:t}))}(0,R.sN)"#,
    ),
    (
        r#"qF:function(e,t,n){let r=e.get(S.W),i=e.get(h.hp),a=e.get(Q)"#,
        r#"qF:function(e,t,n){let r=e.get(S.L),i=e.get(h.hp),a=e.get(r===S.D?X:Q)"#,
    ),
    (
        r#"if(null==r||null==a||!s||a.name===s)return;let o=n=>"#,
        r#"if(null==r||null==a||!s||a.name===s)return;if(r===S.D)return void eh(e,e=>(0,u.Og)(e,t,s),w.J.sectionUpdated);let o=n=>"#,
    ),
    PIN_UNDO,
    PIN_UNDO_RESTORE,
];

const SECTION_STATE_36969: &[(&str, &str)] = &[
    LOCAL_SCOPE,
    (
        r#"K=(0,F.Kn)(e=>e,void 0),V=(0,u.T1)(C.u,e=>new Set)"#,
        concat!(
            r#"K=(0,F.Kn)(e=>e,void 0),"#,
            r#"localSectionState=(0,F.Kn)(e=>e,void 0),"#,
            r#"readLocalSections=e=>{const state=p.Eg.safeParse(e(localSectionState,P.D));"#,
            r#"return state.success?state.data:{...q,sectionOrder:e(K,W)??[]}},"#,
            r#"V=(0,u.T1)(C.u,e=>new Set)"#,
        ),
    ),
    (
        r#"Q=(0,u.un)(C.u,({get:e})=>{let t=e(P.A);return null==t?"#,
        r#"Q=(0,u.un)(C.u,({get:e})=>{if(e(P.L)===P.D)return readLocalSections(e);let t=e(P.A);return null==t?"#,
    ),
    (
        r#"ee=(0,u.un)(C.u,({get:e})=>{let t=e(P.W);if(null==t)return q;"#,
        r#"ee=(0,u.un)(C.u,({get:e})=>{if(e(P.L)===P.D)return readLocalSections(e);let t=e(P.W);if(null==t)return q;"#,
    ),
    (
        r#"function eu(e,t){return!1}"#,
        concat!(
            r#"function eu(e,t){if(e.get(P.L)!==P.D)return!1;"#,
            r#"if(!t.startsWith("codex:project:"))return!0;"#,
            r#"const projects=(0,v.F6)(e.get,d.Q2Y.LOCAL_PROJECTS)??{},id=t.slice(14);"#,
            r#"return !Object.hasOwn(projects,id)||null!=projects[id].chatGptBacking}"#,
        ),
    ),
    (
        r#"if(eu(e,n)||null==e.get(P.W))return void o?.(!1)"#,
        r#"if(eu(e,n)||null==e.get(P.L))return void o?.(!1)"#,
    ),
    (
        r#"l=e.get(o?P.A:P.W);if(null==l)return void a?.(!1);if(r?.kind==="#,
        concat!(
            r#"l=e.get(o?P.A:P.L);if(null==l)return void a?.(!1);"#,
            r#"if(l===P.D){if(r?.kind==="move"&&eu(e,r.itemKey))return void a?.(!1);"#,
            r#"const previous=readLocalSections(e.get),next=t(previous);"#,
            r#"if(s()(previous,next))return void a?.(!1);"#,
            r#"const save=(from,to)=>{if(e.get(P.L)!==P.D||!s()(readLocalSections(e.get),from))return false;"#,
            r#"e.set(localSectionState,P.D,to);return true};"#,
            r#"const write=()=>{if(!save(previous,next))return void a?.(!1);"#,
            r#"(0,m.SY)(e,()=>({undo:()=>{save(next,previous)},redo:()=>{save(previous,next)}}));a?.(!0)};"#,
            r#"return null==n?write():(0,m.pA)(e,{label:n,transitionQueueKey:P.D},write).value}"#,
            r#"if(r?.kind==="#,
        ),
    ),
    (
        r#"0===i.length||null==e.get(P.W))return null;let a=crypto.randomUUID()"#,
        r#"0===i.length||null==e.get(P.L))return null;let a=crypto.randomUUID()"#,
    ),
    (
        r#"a=e.get(P.A),o=e.get(O.nm),l=null==a?void 0:o[a],u=null==a?e.get(K,W):l?.sectionOrder"#,
        r#"a=e.get(P.L)===P.D?P.D:e.get(P.A),o=e.get(O.nm),l=a===P.D?readLocalSections(e.get):null==a?void 0:o[a],u=null==a?e.get(K,W):l?.sectionOrder"#,
    ),
    (
        r#"s()(l,t)||(0,O.Nj)(e,{...o,[a]:t})}(0,x.sN)"#,
        r#"s()(l,t)||(a===P.D?e.set(localSectionState,P.D,t):(0,O.Nj)(e,{...o,[a]:t}))}(0,x.sN)"#,
    ),
    (
        r#"qF:function(e,t,n){let r=e.get(P.W),i=e.get(g.hp),a=e.get(J)"#,
        r#"qF:function(e,t,n){let r=e.get(P.L),i=e.get(g.hp),a=e.get(r===P.D?ee:J)"#,
    ),
    (
        r#"if(null==r||null==a||!s||a.name===s)return;let o=n=>"#,
        r#"if(null==r||null==a||!s||a.name===s)return;if(r===P.D)return void e_(e,e=>(0,p.Og)(e,t,s),R.J.sectionUpdated);let o=n=>"#,
    ),
    PIN_UNDO,
    PIN_UNDO_RESTORE,
];

const SECTION_STATE_38623: &[(&str, &str)] = &[
    LOCAL_SCOPE,
    (
        r#"$=(0,H.Kn)(e=>e,void 0),V=(0,d.T1)(S.u,e=>new Set)"#,
        concat!(
            r#"$=(0,H.Kn)(e=>e,void 0),"#,
            r#"localSectionState=(0,H.Kn)(e=>e,void 0),"#,
            r#"readLocalSections=e=>{const state=h.Eg.safeParse(e(localSectionState,O.D));"#,
            r#"return state.success?state.data:{...W,sectionOrder:e($,K)??[]}},"#,
            r#"V=(0,d.T1)(S.u,e=>new Set)"#,
        ),
    ),
    (
        r#"Z=(0,d.un)(S.u,({get:e})=>{let t=e(O.A);return null==t?"#,
        r#"Z=(0,d.un)(S.u,({get:e})=>{if(e(O.L)===O.D)return readLocalSections(e);let t=e(O.A);return null==t?"#,
    ),
    (
        r#"en=(0,d.un)(S.u,({get:e})=>{let t=e(O.W);if(null==t)return W;"#,
        r#"en=(0,d.un)(S.u,({get:e})=>{if(e(O.L)===O.D)return readLocalSections(e);let t=e(O.W);if(null==t)return W;"#,
    ),
    (
        r#"function ep(e,t,n,r,{wasPinned:i=!1,updateSidebarThreadPinned:a,threadHostId:s,onPlacementSettled:o}={}){if(null==e.get(O.W))"#,
        concat!(
            r#"function rejectNonlocalSectionItem(e,t){if(e.get(O.L)!==O.D)return!1;"#,
            r#"if(!t.startsWith("codex:project:"))return!0;"#,
            r#"const projects=(0,I.F6)(e.get,c.Q2Y.LOCAL_PROJECTS)??{},id=t.slice(14);"#,
            r#"return !Object.hasOwn(projects,id)||null!=projects[id].chatGptBacking}"#,
            r#"function ep(e,t,n,r,{wasPinned:i=!1,updateSidebarThreadPinned:a,threadHostId:s,onPlacementSettled:o}={}){if(rejectNonlocalSectionItem(e,n)||null==e.get(O.L))"#,
        ),
    ),
    (
        r#"l=e.get(s?O.A:O.W);if(null==l)return void a?.(!1);if(r?.kind==="#,
        concat!(
            r#"l=e.get(s?O.A:O.L);if(null==l)return void a?.(!1);"#,
            r#"if(l===O.D){if(r?.kind==="move"&&rejectNonlocalSectionItem(e,r.itemKey))return void a?.(!1);"#,
            r#"const previous=readLocalSections(e.get),next=t(previous);"#,
            r#"if(o()(previous,next))return void a?.(!1);"#,
            r#"const save=(from,to)=>{if(e.get(O.L)!==O.D||!o()(readLocalSections(e.get),from))return false;"#,
            r#"e.set(localSectionState,O.D,to);return true};"#,
            r#"const write=()=>{if(!save(previous,next))return void a?.(!1);"#,
            r#"(0,g.SY)(e,()=>({undo:()=>{save(next,previous)},redo:()=>{save(previous,next)}}));a?.(!0)};"#,
            r#"return null==n?write():(0,g.pA)(e,{label:n,transitionQueueKey:O.D},write).value}"#,
            r#"if(r?.kind==="#,
        ),
    ),
    (
        r#"if(0===i.length||null==e.get(O.W))return null;let a=crypto.randomUUID()"#,
        r#"if(n.some(t=>rejectNonlocalSectionItem(e,t))||0===i.length||null==e.get(O.L))return null;let a=crypto.randomUUID()"#,
    ),
    (
        r#"a=e.get(O.A),s=e.get(R.nm),l=null==a?void 0:s[a],u=null==a?e.get($,K):l?.sectionOrder"#,
        r#"a=e.get(O.L)===O.D?O.D:e.get(O.A),s=e.get(R.nm),l=a===O.D?readLocalSections(e.get):null==a?void 0:s[a],u=null==a?e.get($,K):l?.sectionOrder"#,
    ),
    (
        r#"o()(l,t)||(0,R.Nj)(e,{...s,[a]:t})}(0,x.sN)"#,
        r#"o()(l,t)||(a===O.D?e.set(localSectionState,O.D,t):(0,R.Nj)(e,{...s,[a]:t}))}(0,x.sN)"#,
    ),
    (
        r#"qF:function(e,t,n){let r=e.get(O.W),i=e.get(_.hp),a=e.get(et)"#,
        r#"qF:function(e,t,n){let r=e.get(O.L),i=e.get(_.hp),a=e.get(r===O.D?en:et)"#,
    ),
    (
        r#"if(null==r||null==a||!s||a.name===s)return null;let o=n=>"#,
        r#"if(null==r||null==a||!s||a.name===s)return null;if(r===O.D)return ev(e,e=>(0,h.Og)(e,t,s),N.J.sectionUpdated)??null;let o=n=>"#,
    ),
    (
        "sO:ei,tS:eg,uW:ea,uu:et,w7:eo,yY:el",
        "sO:ei,tS:eg,uW:ea,uu:et,w7:eo,x_:rejectNonlocalSectionItem,yY:el",
    ),
    PIN_UNDO,
    PIN_UNDO_RESTORE,
];

// Each copy of the native dialog and placement helper has independent minified aliases.
type JavaScriptEdit = (&'static str, &'static str);
const MENU_EDITS_33981: &[(&str, &[JavaScriptEdit])] = &[
    (
        "296224.637a037832.js",
        &[
            (
                "e.get(g.W),v=()=>null!=h&&e.get(g.W)===h&&e.get(p.QV)",
                "e.get(g.L),v=()=>null!=h&&e.get(g.L)===h&&!(0,p.x_)(e,n)&&e.get(p.QV)",
            ),
            (
                "T.get(p.W);if(null==t||null!=I&&!await I()||T.get(p.W)",
                "T.get(p.L);if(null==t||A.some(e=>(0,m.x_)(T,e))||null!=I&&!await I()||T.get(p.L)",
            ),
            (
                "if(null==e.get(p.W))return[];let c=r??e.get(m.QV)",
                "if(null==e.get(p.L))return[];let c=r??e.get(m.QV)",
            ),
        ],
    ),
    (
        "325804.08c696aeed.js",
        &[(
            "e.get(p.W),w=()=>null!=m&&e.get(p.W)===m&&e.get(h.QV)",
            "e.get(p.L),w=()=>null!=m&&e.get(p.L)===m&&!(0,h.x_)(e,r)&&e.get(h.QV)",
        )],
    ),
    (
        "471688.91d832a7d0.js",
        &[
            (
                "x.get(f.W);if(null==t||null!=S&&!await S()||x.get(f.W)",
                "x.get(f.L);if(null==t||A.some(e=>(0,h.x_)(x,e))||null!=S&&!await S()||x.get(f.L)",
            ),
            (
                "if(null==e.get(f.W))return[];let c=s??e.get(h.QV)",
                "if(null==e.get(f.L))return[];let c=s??e.get(h.QV)",
            ),
        ],
    ),
    (
        "517449.4152d8357f.js",
        &[
            (
                "A.get(m.W);if(null==t||null!=j&&!await j()||A.get(m.W)",
                "A.get(m.L);if(null==t||k.some(e=>(0,h.x_)(A,e))||null!=j&&!await j()||A.get(m.L)",
            ),
            (
                "if(null==e.get(m.W))return[];let c=s??e.get(h.QV)",
                "if(null==e.get(m.L))return[];let c=s??e.get(h.QV)",
            ),
        ],
    ),
    (
        "617465.0258672c51.js",
        &[(
            "e.get(h.W),C=()=>null!=f&&e.get(h.W)===f&&e.get(p.QV)",
            "e.get(h.L),C=()=>null!=f&&e.get(h.L)===f&&!(0,p.x_)(e,r)&&e.get(p.QV)",
        )],
    ),
    (
        "716376.e557df6c40.js",
        &[(
            "e.get(m.W),x=()=>null!=g&&e.get(m.W)===g&&e.get(h.QV)",
            "e.get(m.L),x=()=>null!=g&&e.get(m.L)===g&&!(0,h.x_)(e,o)&&e.get(h.QV)",
        )],
    ),
    (
        "899200.65dc3c182e.js",
        &[(
            "e.get(h.W),f=()=>null!=m&&e.get(h.W)===m&&e.get(C.QV)",
            "e.get(h.L),f=()=>null!=m&&e.get(h.L)===m&&!(0,C.x_)(e,r)&&e.get(C.QV)",
        )],
    ),
    (
        "938697.dc954367ad.js",
        &[
            ("Z=(0,i.Ul)(f.W),J=(0,i.Ul)", "Z=(0,i.Ul)(f.L),J=(0,i.Ul)"),
            (
                "let R=t;_[3]!==x",
                "let R=null==(0,c.Ul)(gY.W)?null:t;_[3]!==x",
            ),
            (
                "m=(0,r.jsx)(fM.M,{newChatMessage:R",
                "m=null==R?null:(0,r.jsx)(fM.M,{newChatMessage:R",
            ),
        ],
    ),
];

const MENU_EDITS_36969: &[(&str, &[JavaScriptEdit])] = &[
    (
        "330419.219b74672e.js",
        &[
            (
                "x.get(h.W);if(null==t||null!=S&&!await S()||x.get(h.W)",
                "x.get(h.L);if(null==t||A.some(e=>(0,f.x_)(x,e))||null!=S&&!await S()||x.get(h.L)",
            ),
            (
                "if(null==e.get(h.W))return[];let c=s??e.get(f.QV)",
                "if(null==e.get(h.L))return[];let c=s??e.get(f.QV)",
            ),
        ],
    ),
    (
        "351705.fc55aea18f.js",
        &[
            (
                "e.get(p.W),_=()=>null!=h&&e.get(p.W)===h&&e.get(g.QV)",
                "e.get(p.L),_=()=>null!=h&&e.get(p.L)===h&&!(0,g.x_)(e,n)&&e.get(g.QV)",
            ),
            (
                "P.get(g.W);if(null==t||null!=w&&!await w()||P.get(g.W)",
                "P.get(g.L);if(null==t||x.some(e=>(0,f.x_)(P,e))||null!=w&&!await w()||P.get(g.L)",
            ),
            (
                "if(null==e.get(g.W))return[];let c=s??e.get(f.QV)",
                "if(null==e.get(g.L))return[];let c=s??e.get(f.QV)",
            ),
        ],
    ),
    (
        "402554.aa14975590.js",
        &[(
            "e.get(p.W),w=()=>null!=m&&e.get(p.W)===m&&e.get(h.QV)",
            "e.get(p.L),w=()=>null!=m&&e.get(p.L)===m&&!(0,h.x_)(e,r)&&e.get(h.QV)",
        )],
    ),
    (
        "412145.69a008dc22.js",
        &[(
            "e.get(h.W),A=()=>null!=_&&e.get(h.W)===_&&e.get(p.QV)",
            "e.get(h.L),A=()=>null!=_&&e.get(h.L)===_&&!(0,p.x_)(e,i)&&e.get(p.QV)",
        )],
    ),
    (
        "469844.1281547518.js",
        &[
            (
                "e.get(g.W),x=()=>null!=m&&e.get(g.W)===m&&e.get(p.QV)",
                "e.get(g.L),x=()=>null!=m&&e.get(g.L)===m&&!(0,p.x_)(e,a)&&e.get(p.QV)",
            ),
            (
                "A.get(p.W);if(null==t||null!=_&&!await _()||A.get(p.W)",
                "A.get(p.L);if(null==t||k.some(e=>(0,h.x_)(A,e))||null!=_&&!await _()||A.get(p.L)",
            ),
            (
                "if(null==e.get(p.W))return[];let c=r??e.get(h.QV)",
                "if(null==e.get(p.L))return[];let c=r??e.get(h.QV)",
            ),
        ],
    ),
    (
        "682118.b87be7d2f5.js",
        &[(
            "e.get(m.W),v=()=>null!=g&&e.get(m.W)===g&&e.get(h.QV)",
            "e.get(m.L),v=()=>null!=g&&e.get(m.L)===g&&!(0,h.x_)(e,o)&&e.get(h.QV)",
        )],
    ),
    (
        "949260.10b0246b99.js",
        &[
            ("Z=(0,i.Ul)(f.W),J=(0,i.Ul)", "Z=(0,i.Ul)(f.L),J=(0,i.Ul)"),
            (
                "tD=(0,c.Ul)(ek?p5.W:null),tU=null==tD",
                "tD=(0,c.Ul)(ek?p5.L:null),tU=null==tD",
            ),
            (
                "let R=t;x[3]!==_",
                "let R=null==(0,c.Ul)(p5.W)?null:t;x[3]!==_",
            ),
            (
                "m=(0,r.jsx)(pF,{newChatMessage:R",
                "m=null==R?null:(0,r.jsx)(pF,{newChatMessage:R",
            ),
        ],
    ),
];

const MENU_EDITS_38623: &[(&str, &[JavaScriptEdit])] = &[
    (
        "316911.5e4f684c01.js",
        &[(
            "e.get(p.W),_=()=>null!=m&&e.get(p.W)===m&&e.get(f.QV)",
            "e.get(p.L),_=()=>null!=m&&e.get(p.L)===m&&!(0,f.x_)(e,r)&&e.get(f.QV)",
        )],
    ),
    (
        "514917.aa0116348a.js",
        &[(
            "e.get(h.W),v=()=>null!=f&&e.get(h.W)===f&&e.get(p.QV)",
            "e.get(h.L),v=()=>null!=f&&e.get(h.L)===f&&!(0,p.x_)(e,r)&&e.get(p.QV)",
        )],
    ),
    (
        "534700.82a27650fb.js",
        &[(
            "e.get(m.W),x=()=>null!=g&&e.get(m.W)===g&&e.get(h.QV)",
            "e.get(m.L),x=()=>null!=g&&e.get(m.L)===g&&!(0,h.x_)(e,o)&&e.get(h.QV)",
        )],
    ),
    (
        "802355.6376244ce2.js",
        &[(
            "e.get(h.W),w=()=>null!=m&&e.get(h.W)===m&&e.get(p.QV)",
            "e.get(h.L),w=()=>null!=m&&e.get(h.L)===m&&!(0,p.x_)(e,r)&&e.get(p.QV)",
        )],
    ),
    (
        "832892.4a1e44060a.js",
        &[
            (
                "I.get(m.W);if(null==t||null!=C&&!await C()||I.get(m.W)",
                "I.get(m.L);if(null==t||x.some(e=>(0,f.x_)(I,e))||null!=C&&!await C()||I.get(m.L)",
            ),
            (
                "if(null==e.get(m.W))return[];let c=s??e.get(f.QV),u=Array.isArray(t)?t:[t],h=",
                "if(null==e.get(m.L))return[];let c=s??e.get(f.QV),u=Array.isArray(t)?t:[t];if(u.some(t=>(0,f.x_)(e,t)))return[];let h=",
            ),
        ],
    ),
    (
        "874977.c45f07b0d1.js",
        &[
            (
                "e.get(p.W),v=()=>null!=f&&e.get(p.W)===f&&e.get(g.QV)",
                "e.get(p.L),v=()=>null!=f&&e.get(p.L)===f&&!(0,g.x_)(e,a)&&e.get(g.QV)",
            ),
            (
                "k.get(g.W);if(null==t||null!=I&&!await I()||k.get(g.W)",
                "k.get(g.L);if(null==t||P.some(e=>(0,h.x_)(k,e))||null!=I&&!await I()||k.get(g.L)",
            ),
            (
                "if(null==e.get(g.W))return[];let d=s??e.get(h.QV),u=Array.isArray(t)?t:[t],p=",
                "if(null==e.get(g.L))return[];let d=s??e.get(h.QV),u=Array.isArray(t)?t:[t];if(u.some(t=>(0,h.x_)(e,t)))return[];let p=",
            ),
        ],
    ),
];

const NEW_CHAT_MESSAGE: JavaScriptEdit = (
    "let T=t;b[3]!==I",
    "let T=null==(0,c.Ul)(gJ.W)?null:t;b[3]!==I",
);
const NEW_CHAT_BUTTON: JavaScriptEdit = (
    "m=(0,r.jsx)(pU,{newChatMessage:T",
    "m=null==T?null:(0,r.jsx)(pU,{newChatMessage:T",
);

const SIDEBAR_VIEW_EDITS_38623: &[JavaScriptEdit] = &[
    (
        "en=(0,l.Ul)(v.W),ea=(0,l.Ul)",
        "en=(0,l.Ul)(v.L),ea=(0,l.Ul)",
    ),
    NEW_CHAT_MESSAGE,
    NEW_CHAT_BUTTON,
];

const SIDEBAR_VIEW_EDITS_39845: &[JavaScriptEdit] = &[
    (
        "ei=(0,l.Ul)(v.W),el=(0,l.Ul)",
        "ei=(0,l.Ul)(v.L),el=(0,l.Ul)",
    ),
    NEW_CHAT_MESSAGE,
    NEW_CHAT_BUTTON,
];

/// Apply the sidebar edits after Fast so shared chunks are rewritten only once.
pub(crate) fn add_replacements(
    archive: &Archive,
    build_number: &str,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    let (sidebar, state, menus, sidebar_view) = match build_number {
        "33981" => (
            "710843.f4148803f3.js",
            SECTION_STATE_33981,
            MENU_EDITS_33981,
            None,
        ),
        "36969" => (
            "952782.9d28e6f4fa.js",
            SECTION_STATE_36969,
            MENU_EDITS_36969,
            None,
        ),
        "38623" => (
            "448563.36528c8104.js",
            SECTION_STATE_38623,
            MENU_EDITS_38623,
            Some(("925098.35be929f0b.js", SIDEBAR_VIEW_EDITS_38623)),
        ),
        "38863" => (
            "448563.6989a96064.js",
            SECTION_STATE_38623,
            MENU_EDITS_38623,
            Some(("925098.bb78be93a0.js", SIDEBAR_VIEW_EDITS_38623)),
        ),
        "39845" => (
            "448563.33b4b6548c.js",
            SECTION_STATE_38623,
            MENU_EDITS_38623,
            Some(("925098.0c15dd9d53.js", SIDEBAR_VIEW_EDITS_39845)),
        ),
        "40556" => (
            "448563.52dbe3f1e8.js",
            SECTION_STATE_38623,
            MENU_EDITS_38623,
            Some(("925098.04bcbc9e79.js", SIDEBAR_VIEW_EDITS_39845)),
        ),
        _ => bail!("Unsupported sidebar build {build_number}"),
    };
    if sidebar_view.is_some() {
        let visibility = match build_number {
            "40556" => (
                "r=n?t(k.W):null,i=null==r?void 0:n?.hiddenCustomByAccount",
                "r=n?t(k.L):null,i=null==r?void 0:n?.hiddenCustomByAccount",
            ),
            _ => (
                "r=n?t(N.W):null,i=null==r?void 0:n?.hiddenCustomByAccount",
                "r=n?t(N.L):null,i=null==r?void 0:n?.hiddenCustomByAccount",
            ),
        };
        archive.add_javascript_edits(
            &format!("webview/assets/async/{sidebar}"),
            &[visibility],
            replacements,
        )?;
    }
    for (file, edits) in std::iter::once((sidebar, state))
        .chain(menus.iter().copied())
        .chain(sidebar_view)
    {
        let file = match (build_number, file) {
            ("40556", "316911.5e4f684c01.js") => "316911.1bf9afb2b8.js",
            _ => file,
        };
        let path = format!("webview/assets/async/{file}");
        archive.add_javascript_edits(&path, edits, replacements)?;
    }
    Ok(())
}
