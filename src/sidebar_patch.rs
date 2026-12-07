//! 为 macOS 构建 33981 的未登录用户恢复本地项目分区。

use anyhow::{Context, Result, ensure};

use crate::asar::Archive;

const SIDEBAR: &str = "710843.f4148803f3.js";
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

const SECTION_STATE: &[(&str, &str)] = &[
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
    (
        r#"h:function(e,t){let n=e.get(i.W);if(null==t||null==n)return;let r=e.get(a.QV)"#,
        r#"h:function(e,t){let n=e.get(i.L);if(null==t||null==n)return;let r=e.get(a.QV)"#,
    ),
    (
        r#"return()=>{e.get(i.W)===n&&(0,a.Y9)(e,r.id,t,s)}"#,
        r#"return()=>{e.get(i.L)===n&&(0,a.Y9)(e,r.id,t,s)}"#,
    ),
];

// Each copy of the native dialog and placement helper has independent minified aliases.
type JavaScriptEdit = (&'static str, &'static str);
const MENU_EDITS: &[(&str, &[JavaScriptEdit])] = &[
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

/// Apply the sidebar edits after Fast so shared chunks are rewritten only once.
pub(crate) fn add_replacements(
    archive: &Archive,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    for (file, edits) in std::iter::once((SIDEBAR, SECTION_STATE)).chain(MENU_EDITS.iter().copied())
    {
        let path = format!("webview/assets/async/{file}");
        if let Some((_, bytes)) = replacements.iter_mut().find(|(name, _)| name == &path) {
            *bytes = patch_chunk(bytes, &path, edits)?;
        } else {
            let bytes = archive.read(&path)?;
            replacements.push((path.clone(), patch_chunk(&bytes, &path, edits)?));
        }
    }
    Ok(())
}

fn patch_chunk(bytes: &[u8], path: &str, edits: &[(&str, &str)]) -> Result<Vec<u8>> {
    let mut script = String::from_utf8(bytes.to_vec()).with_context(|| format!("Read {path}"))?;
    for (index, (before, after)) in edits.iter().enumerate() {
        let mut matches = script.match_indices(before);
        let (start, _) = matches
            .next()
            .with_context(|| format!("Missing sidebar edit {} in {path}", index + 1))?;
        ensure!(
            matches.next().is_none(),
            "Ambiguous sidebar edit {} in {path}",
            index + 1
        );
        script.replace_range(start..start + before.len(), after);
    }
    Ok(script.into_bytes())
}
