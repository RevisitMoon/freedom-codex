//! 41890 沿用 41015 主进程和档位解析，仅替换发生变化的渲染器路径和局部变量。
use crate::asar::Archive;
use anyhow::Result;

type Edit = (&'static str, &'static str);

pub(crate) fn apply(
    build: &str,
    archive: &Archive,
    path: &str,
    edits: &[Edit],
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    let edits: Vec<_> = edits.iter().copied().map(adapt).collect();
    archive.add_javascript_edits(resource(build, path), &edits, replacements)
}

pub(crate) fn resource<'a>(build: &str, path: &'a str) -> &'a str {
    // 42668 仅这两份脚本的文件名变化，沿用 41890 的编辑顺序和匹配串。
    match path {
        "webview/assets/async/785732.4ce485c45f.js" if build == "42668" => {
            "webview/assets/async/785732.399b7ee960.js"
        }
        "webview/assets/async/276681.9a38b12394.js" if build == "42668" => {
            "webview/assets/async/832345.d5b6982085.js"
        }
        "webview/assets/async/64255.fa20f50039.js" => "webview/assets/async/726518.6112c00bcf.js",
        "webview/assets/async/355487.49568e6c2d.js" => "webview/assets/async/55359.86e5e26bd4.js",
        "webview/assets/async/526419.e8b9b408ba.js" => "webview/assets/async/526419.3c9e38d7a1.js",
        "webview/assets/async/905476.b183859eda.js" => "webview/assets/async/905476.264d99766b.js",
        "webview/assets/async/785732.4ce485c45f.js" => "webview/assets/async/785732.dc176e03e0.js",
        "webview/assets/async/276681.9a38b12394.js" => "webview/assets/async/832345.5104d7f7a2.js",
        "webview/assets/async/833796.9f54153f17.js" => "webview/assets/async/665886.3834f5920f.js",
        "webview/assets/async/892994.24f9ddbcfc.js" => "webview/assets/async/892994.bf4633cbd4.js",
        "webview/assets/async/35707.40e8c370fb.js" => "webview/assets/async/540240.173c338be6.js",
        "webview/assets/async/832892.b097ba491a.js" => "webview/assets/async/832892.134c440241.js",
        "webview/assets/async/471129.81fdd63357.js" => "webview/assets/async/471129.661820120b.js",
        "webview/assets/async/196559.5384201561.js" => "webview/assets/async/664182.db3f51042d.js",
        "webview/assets/async/409195.7621894dd0.js" => "webview/assets/async/471129.661820120b.js",
        "webview/assets/async/568254.5f0e206088.js" => "webview/assets/async/300888.7535067018.js",
        _ => path,
    }
}

// 仅对确切的原版匹配串选择变体，归档写入时仍要求每个目标唯一。
pub(crate) fn adapt(edit: Edit) -> Edit {
    match edit.0 {
        r#"let w=l,_=h?.authMethod??null;"# => (
            r#"let _=l,w=h?.authMethod??null;"#,
            r#"let _=l||(v==="local"&&h?.authMethod==null&&h?.requiresAuth===false),w=h?.authMethod??null;"#,
        ),
        r#"let k=t;b[3]!==I||b[4]!==E"# => (
            r#"let O=t;b[3]!==I||b[4]!==E"#,
            r#"let O=localSectionHooks.y(localSectionAccount.W)==null?null:t;b[3]!==I||b[4]!==E"#,
        ),
        r#"m=(0,r.jsx)(hH,{newChatMessage:k"# => (
            r#"m=(0,r.jsx)(hH,{newChatMessage:O"#,
            r#"m=O==null?null:(0,r.jsx)(hH,{newChatMessage:O"#,
        ),
        r#"q.get(g.W);if(null==t||null!=_&&!await _()||q.get(g.W)"# => (
            r#"k.get(g.W);if(null==t||null!=_&&!await _()||k.get(g.W)"#,
            r#"k.get(g.L);if(null==t||q.some(key=>m.rejectItem(k,key))||null!=_&&!await _()||k.get(g.L)"#,
        ),
        r#"if(l.j(t)&&null!=c&&e.get(I.J,"459748632")){let n=o.cb(c),r=i.getAttribute("data-app-action-sidebar-thread-host-id"),a=f.p(e,r??u.f,c);h.v(e,t,r&&r!==u.f||null!=a?x.C(n,r??u.f,a):n);return}"# => {
            (
                r#"if(l.j(t)&&null!=c&&e.get(I.J,"459748632")){let n=o.cb(c),r=i.getAttribute("data-app-action-sidebar-thread-host-id"),a=f.p(e,r??u.f,c);h.v(e,t,r&&r!==u.f||null!=a?C.C(n,r??u.f,a):n);return}"#,
                r#"if(l.j(t)&&null!=c){let n=o.cb(c),r=i.getAttribute("data-app-action-sidebar-thread-host-id"),a=f.p(e,r??u.f,c);if(h.v(e,t,r&&r!==u.f||null!=a?C.C(n,r??u.f,a):n,{id:c,host:r,access:a}))return}"#,
            )
        }
        r#"l=n("OMIV");n.d(t,{},{v:function(e,t,n){return!!r.j(t)&&!!e.get(l.J,"459748632")&&"# => {
            (
                r#"i=n("OMIV");n.d(t,{},{v:function(e,t,n){return!!r.j(t)&&!!e.get(i.J,"459748632")&&"#,
                r#"i=n("OMIV"),localWindow=n("OFP1");n.d(t,{},{v:function(e,t,n,thread){return!!r.j(t)&&(!!e.get(i.J,"459748632")||thread&&localWindow.privateThread(e.get,thread.host,thread.id,thread.access))&&"#,
            )
        }
        r#"tV=n("hZax"),tY=n("Bc5r");function tH(e)"# => (
            r#"tY=n("hZax"),tV=n("Bc5r");function tH(e)"#,
            r#"tY=n("hZax"),tV=n("Bc5r"),localWindow=n("OFP1"),windowSignals=n("fo2r");
const privateConversation=windowSignals.i(v.u,(id,{get})=>id!=null&&localWindow.privateThread(get,get(g.n9,id),id));
function tH(e)"#,
        ),
        r#"openThreadInNewWindow:D}=function(e){let t,n,l=(0,r.c)(8),{conversationId:o}=e,i=a.g(v.u),[d]=u.Ll(),c=tV.Z("459748632")&&null!=o;l[0]!==c||l[1]!==o||l[2]!==i||l[3]!==d?(t=()=>{if(!c||null==o)return;"# => {
            (
                r#"openThreadInNewWindow:D}=function(e){let t,n,l=(0,r.c)(8),{conversationId:o}=e,i=a.g(v.u),[d]=u.Ll(),c=tY.Z("459748632")&&null!=o;l[0]!==c||l[1]!==o||l[2]!==i||l[3]!==d?(t=()=>{if(!c||null==o)return;"#,
                r#"openThreadInNewWindow:D}=function(e){let t,n,l=(0,r.c)(9),{conversationId:o}=e,i=a.g(v.u),[d]=u.Ll(),stock=tY.Z("459748632"),privateLocal=windowSignals._(privateConversation,o),c=(stock||privateLocal&&["local-thread","client-local-thread"].includes(I.value.routeKind)&&(I.value.hostId==null||I.value.hostId===x.f)&&tV.$(d)!=="shared")&&null!=o;l[8]!==stock||l[0]!==c||l[1]!==o||l[2]!==i||l[3]!==d?(t=()=>{if(!c||null==o||!stock&&!i.get(privateConversation,o))return;"#,
            )
        }
        r#"path:t===x.f?e:tY.C(e,t,n)}))},l[0]=c,l[1]=o"# => (
            r#"path:t===x.f?e:tV.C(e,t,n)}))},l[0]=c,l[1]=o"#,
            r#"path:t===x.f?e:tV.C(e,t,n)}))},l[8]=stock,l[0]=c,l[1]=o"#,
        ),
        _ => edit,
    }
}
