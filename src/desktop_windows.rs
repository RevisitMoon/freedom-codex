//! 恢复 macOS 本机 Codex 的原生窗口入口。

use anyhow::Result;

use crate::asar::Archive;
use crate::desktop_assets::{DesktopAssets, PublisherLayout};

macro_rules! publish_native_menu {
    ($observe:literal) => {
        &[(
            r#"finally{(0,r._)(e)}},[X]),(0,h.useEffect)(()=>{d||ey.isLoading||eb.isLoading"#,
            concat!(
                r#"finally{(0,r._)(e)}},[X]),"#,
                r#"(0,h.useEffect)(()=>{if(!i&&"loading"!==B.status)(0,"#, $observe,
                r#".r)(m.appServices?.desktopApplication?.setFeatures({localCodexNewWindow:localDesktopShortcuts}))},"#,
                r#"[i,B.status,localDesktopShortcuts]),(0,h.useEffect)(()=>{d||ey.isLoading||eb.isLoading"#,
            ),
        )]
    };
}

const NATIVE_MENU_AVAILABILITY: &[(&str, &str)] = &[
    (
        "multiWindow:u.zMY(),pageCreation:u.zMY(),sidebarCollapsible:u.zMY()",
        "multiWindow:u.zMY(),localCodexNewWindow:u.zMY(),pageCreation:u.zMY(),sidebarCollapsible:u.zMY()",
    ),
    (
        "multiWindow:!1,pageCreation:!1,sidebarCollapsible:!0",
        "multiWindow:!1,localCodexNewWindow:!1,pageCreation:!1,sidebarCollapsible:!0",
    ),
];

const NATIVE_MENU: &[(&str, &str)] = &[
    (
        "createFreshWindow:u,setDesktopFeatureAvailability:h,setAvatarOverlayFeedbackDiagnosticsEnabled:p",
        "createFreshWindow:u,setDesktopFeatureAvailability:h,setLocalCodexNewWindow,setAvatarOverlayFeedbackDiagnosticsEnabled:p",
    ),
    (
        "createFreshWindow:eH,setDesktopFeatureAvailability:(e,t)=>tj({...e,accountGeneration:eW.windowManager.accountWindows.generation},t),setAvatarOverlayFeedbackDiagnosticsEnabled:e=>",
        concat!(
            "createFreshWindow:eH,setDesktopFeatureAvailability:(e,t)=>tj({...e,accountGeneration:eW.windowManager.accountWindows.generation},t),",
            "setLocalCodexNewWindow:enabled=>tn.setDesktopFeatureAvailability({localCodexNewWindow:enabled}),",
            "setAvatarOverlayFeedbackDiagnosticsEnabled:e=>",
        ),
    ),
    (
        "setFeatures:e=>{h({ambientSuggestions:e.ambientSuggestions,",
        concat!(
            r#"setFeatures:e=>{if(typeof e.localCodexNewWindow==="boolean"&&Object.keys(e).length===1){"#,
            r#"setLocalCodexNewWindow(e.localCodexNewWindow);return}"#,
            "h({ambientSuggestions:e.ambientSuggestions,",
        ),
    ),
    (
        "c.multiWindow&&e7.insert(e++,new th.MenuItem(V))",
        "(c.multiWindow||s&&c.localCodexNewWindow)&&e7.insert(e++,new th.MenuItem(V))",
    ),
];

const SIDEBAR_MODIFIER_CLICK: &[(&str, &str)] = &[(
    concat!(
        r#"if((0,s.j)(t)&&null!=d&&e.get(I.JW,"459748632")){"#,
        r#"let n=(0,i._RT)(d),o=r.getAttribute("data-app-action-sidebar-thread-host-id"),l=(0,f.p)(e,o??c.fI,d);"#,
        r#"(0,g.v)(e,t,o&&o!==c.fI||null!=l?(0,y.Ch)(n,o??c.fI,l):n);return}"#,
    ),
    concat!(
        r#"if((0,s.j)(t)&&null!=d){"#,
        r#"let n=(0,i._RT)(d),o=r.getAttribute("data-app-action-sidebar-thread-host-id"),l=(0,f.p)(e,o??c.fI,d);"#,
        r#"if((0,g.v)(e,t,o&&o!==c.fI||null!=l?(0,y.Ch)(n,o??c.fI,l):n,"#,
        r#"{conversationId:d,hostId:o,historyAccess:l}))return}"#,
    ),
)];

const MODIFIER_CLICK_HELPER: &[(&str, &str)] = &[(
    concat!(
        r#"JK00:(function(e,t,n){n("Ot7V");var a=n("mN6P"),r=n("GaA7"),l=n("TpZC"),i=n("OMIV");"#,
        r#"n.d(t,{},{v:function(e,t,n){return!!(0,a.j)(t)&&!!e.get(i.JW,"459748632")&&"#,
    ),
    concat!(
        r#"JK00:(function(e,t,n){n("Ot7V");var a=n("mN6P"),r=n("GaA7"),l=n("TpZC"),i=n("OMIV");"#,
        r#"function canOpenLocalThreadWindow(scope,path,thread){"#,
        r#"if(thread==null||thread.historyAccess==="shared")return false;"#,
        r#"const auth=n("SPnB"),codex=n("OFP1"),platform=n("XYHU"),"#,
        r#"threadState=n("Biv6"),threadRoute=n("meUz"),localHost=n("kfGJ").fI;"#,
        r#"if(thread.hostId!==localHost||"#,
        r#"path!==(0,threadRoute._RT)(thread.conversationId)||scope.get(threadState.qX,thread.conversationId)!==localHost||"#,
        r#"scope.get(threadState.Vn,{hostId:localHost,threadId:thread.conversationId})==="shared"||"#,
        r#"scope.get(threadState.bd,thread.conversationId)==="shared"||"#,
        r#"scope.get(platform.IU)!=="macOS"||scope.get(codex.VJ).status!=="allowed")return false;"#,
        r#"const {authLoading,authMethod,requiresAuth}=scope.get(auth.PO);"#,
        r#"return !authLoading&&(authMethod==="apikey"||authMethod==null&&requiresAuth===false)}"#,
        r#"n.d(t,{},{v:function(e,t,n,localThread){return!!(0,a.j)(t)&&"#,
        r#"(!!e.get(i.JW,"459748632")||canOpenLocalThreadWindow(e,n,localThread))&&"#,
    ),
)];

const COMMAND_PALETTE: &[(&str, &str)] = &[
    (
        r#"tV=n("hZax"),tH=n("Bc5r");function tz(e)"#,
        concat!(
            r#"tV=n("hZax"),tH=n("Bc5r");"#,
            r#"const windowSignals=n("fo2r");"#,
            r#"const localWindowConversation=(0,windowSignals.i1)(p.u,(conversationId,{get})=>{"#,
            r#"const windowAuth=n("SPnB"),windowAccess=n("OFP1"),windowPlatform=n("XYHU");"#,
            r#"if(conversationId==null||get(v.qX,conversationId)!==y.fI||"#,
            r#"get(v.Vn,{hostId:y.fI,threadId:conversationId})==="shared"||get(v.bd,conversationId)==="shared"||"#,
            r#"get(windowPlatform.IU)!=="macOS"||get(windowAccess.VJ).status!=="allowed")return false;"#,
            r#"const {authLoading,authMethod,requiresAuth}=get(windowAuth.PO);"#,
            r#"return !authLoading&&(authMethod==="apikey"||authMethod==null&&requiresAuth===false)});"#,
            r#"function canOpenLocalThreadRoute(route,location){"#,
            r#"return (route.routeKind==="local-thread"||route.routeKind==="client-local-thread")&&"#,
            r#"(route.hostId==null||route.hostId===y.fI)&&(0,tH.$Y)(location)!=="shared"}"#,
            "function tz(e)",
        ),
    ),
    (
        concat!(
            r#"openThreadInNewWindow:B}=function(e){let t,n,l=(0,r.c)(8),{conversationId:o}=e,"#,
            r#"i=(0,a.gh)(p.u),[d]=(0,u.ok)(),c=(0,tV.Zj)("459748632")&&null!=o;"#,
            r#"l[0]!==c||l[1]!==o||l[2]!==i||l[3]!==d?(t=()=>{if(!c||null==o)return;"#,
        ),
        concat!(
            r#"openThreadInNewWindow:B}=function(e){let t,n,l=(0,r.c)(10),{conversationId:o}=e,"#,
            r#"i=(0,a.gh)(p.u),[d]=(0,u.ok)(),officialWindow=(0,tV.Zj)("459748632"),"#,
            r#"localWindow=(0,windowSignals._U)(localWindowConversation,o),"#,
            r#"c=(officialWindow||localWindow&&canOpenLocalThreadRoute(w.value,d))&&null!=o;"#,
            r#"l[0]!==c||l[1]!==o||l[2]!==i||l[3]!==d||l[8]!==officialWindow||l[9]!==w?(t=()=>{"#,
            r#"if(!c||null==o||!officialWindow&&(!canOpenLocalThreadRoute(w.value,d)||!i.get(localWindowConversation,o)))return;"#,
        ),
    ),
    (
        "l[0]=c,l[1]=o,l[2]=i,l[3]=d,l[4]=t):t=l[4];let h=t;return l[5]!==c||l[6]!==h?",
        "l[0]=c,l[1]=o,l[2]=i,l[3]=d,l[4]=t,l[8]=officialWindow,l[9]=w):t=l[4];let h=t;return l[5]!==c||l[6]!==h?",
    ),
];

/// 将入口条件叠加到桌面快捷键补丁发布的本机权限状态上。
pub(crate) fn add_renderer_replacements(
    archive: &Archive,
    assets: &DesktopAssets,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    let publisher: &[(&str, &str)] = match assets.publisher_layout {
        PublisherLayout::Build38623 => publish_native_menu!("nI"),
        PublisherLayout::Build39845 => publish_native_menu!("n_"),
        PublisherLayout::Build40556 => &[(
            "},[Z]),(0,h.useEffect)(()=>{u||eb.isLoading||ex.isLoading",
            concat!(
                r#"},[Z]),(0,h.useEffect)(()=>{if(!i&&"loading"!==q.status)(0,n_.r)("#,
                "m.appServices?.desktopApplication?.setFeatures({localCodexNewWindow:localDesktopShortcuts}))},",
                "[i,q.status,localDesktopShortcuts]),(0,h.useEffect)(()=>{u||eb.isLoading||ex.isLoading",
            ),
        )],
    };
    for (file, edits) in [
        (assets.publisher, publisher),
        (
            "webview/assets/async/510451.b4b4995802.js",
            SIDEBAR_MODIFIER_CLICK,
        ),
        (
            "webview/assets/async/957932.cb59861af6.js",
            MODIFIER_CLICK_HELPER,
        ),
        (assets.command_palette, COMMAND_PALETTE),
    ] {
        archive.add_javascript_edits(file, edits, replacements)?;
    }
    Ok(())
}

/// 保留原生窗口管理，并为 File 菜单接收单独的本机权限状态。
pub(crate) fn add_main_replacements(
    archive: &Archive,
    assets: &DesktopAssets,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    for (file, edits) in [
        (assets.native_menu_availability, NATIVE_MENU_AVAILABILITY),
        (assets.native_menu, NATIVE_MENU),
    ] {
        archive.add_javascript_edits(file, edits, replacements)?;
    }
    Ok(())
}
