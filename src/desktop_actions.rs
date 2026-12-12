//! 为本机 Codex 恢复 Appshots 和聊天菜单中的独立窗口入口。

use anyhow::Result;

use crate::asar::Archive;
use crate::desktop_assets::DesktopAssets;

const APPSHOTS: &[(&str, &str)] = &[(
    concat!(
        r#"sT8g:(function(e,t,n){var r=n("fo2r"),i=n("Biv6"),a=n("jEas"),"#,
        r#"s=n("XYHU"),o=n("B81s"),l=n("OWtl"),u=n("OMIV");"#,
        r#"let d=(0,r.i1)(l.u,(e,{get:t})=>{let n=t(s.IU);if(!f(n)||!t(u.JW,"1304276663")||"#,
    ),
    concat!(
        r#"sT8g:(function(e,t,n){var r=n("fo2r"),i=n("Biv6"),a=n("jEas"),"#,
        r#"s=n("XYHU"),o=n("B81s"),l=n("OWtl"),u=n("OMIV"),auth=n("SPnB"),codex=n("OFP1");"#,
        r#"function localAppshots(host,platform,get){"#,
        r#"if(host!=="local"||platform!=="macOS"||get(codex.VJ).status!=="allowed")return false;"#,
        r#"const {authLoading,authMethod,requiresAuth}=get(auth.PO);"#,
        r#"return !authLoading&&(authMethod==="apikey"||authMethod==null&&requiresAuth===false)}"#,
        r#"let d=(0,r.i1)(l.u,(e,{get:t})=>{let n=t(s.IU);if(!f(n)||!(t(u.JW,"1304276663")||localAppshots(e,n,t))||"#,
    ),
)];

const CHAT_WINDOW: &[(&str, &str)] = &[
    (
        r#"eu=n("P7x7"),eh=n("sS3i"),em=n("kB0c");let ef="#,
        concat!(
            r#"eu=n("P7x7"),eh=n("sS3i"),em=n("kB0c"),auth=n("SPnB"),codex=n("OFP1"),platform=n("XYHU");"#,
            r#"function localChatWindow(scope,host,historyAccess){"#,
            r#"if(host!==B.fI||historyAccess==="shared"||scope.get(platform.IU)!=="macOS"||scope.get(codex.VJ).status!=="allowed")return false;"#,
            r#"const {authLoading,authMethod,requiresAuth}=scope.get(auth.PO);"#,
            r#"return !authLoading&&(authMethod==="apikey"||authMethod==null&&requiresAuth===false)}let ef="#,
        ),
    ),
    (
        r#"ey=!N&&(0,ea.ie)(i,"459748632"),ew="#,
        r#"ey=!N&&((0,ea.ie)(i,"459748632")||localChatWindow(i,E,e.historyAccess)),ew="#,
    ),
];

/// 保留原版的托管策略、系统权限提示和原生窗口路由。
pub(crate) fn add_replacements(
    archive: &Archive,
    assets: &DesktopAssets,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    archive.add_javascript_edits(assets.layout, APPSHOTS, replacements)?;
    archive.add_javascript_edits(
        "webview/assets/async/832892.4a1e44060a.js",
        CHAT_WINDOW,
        replacements,
    )
}
