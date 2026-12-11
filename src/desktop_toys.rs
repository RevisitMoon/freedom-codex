//! 为 macOS 本机 Codex 恢复彩纸礼炮和音频可视化。

use anyhow::Result;

use crate::asar::Archive;

const CAPABILITIES: &str = "webview/assets/async/448563.36528c8104.js";

const TOYS_EDITS: &[(&str, &str)] = &[
    (
        r#"ChYf:(function(e,t,n){n.d(t,{G:()=>y});"#,
        concat!(
            r#"ChYf:(function(e,t,n){n.d(t,{G:()=>y});"#,
            r#"function localToysAvailable(hostId,get){"#,
            r#"if((hostId!=null&&hostId!=="local")||get(n("XYHU").IU)!=="macOS""#,
            r#"||get(n("OFP1").VJ).status!=="allowed")return false;"#,
            r#"const {authLoading,authMethod,requiresAuth}=get(n("SPnB").PO);"#,
            r#"return !authLoading&&(authMethod==="apikey"||authMethod==null&&requiresAuth===false)}"#,
        ),
    ),
    (
        r#"...r.statsig.map(n=>{let r=e.disableGateExposure?null==t(d.M9)&&t(d.RS):t(d.dx,n);"#,
        concat!(
            r#"...r.statsig.map(n=>{"#,
            r#"if(n==="1485025891"&&localToysAvailable(e.hostId,t))return{isLoading:!1,isError:!1,isCapable:!0};"#,
            r#"let r=e.disableGateExposure?null==t(d.M9)&&t(d.RS):t(d.dx,n);"#,
        ),
    ),
];

/// 仅放开本机 Toys 发布开关，沿用原有偏好和系统音频权限检查。
pub(crate) fn add_replacements(
    archive: &Archive,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    archive.add_javascript_edits(CAPABILITIES, TOYS_EDITS, replacements)
}
