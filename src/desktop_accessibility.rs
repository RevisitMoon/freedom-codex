//! 恢复本机 Codex 的无障碍设置，沿用原版选项的开关和行为。

use anyhow::Result;

use crate::asar::Archive;

const ACCESSIBILITY_STATE: &str = "webview/assets/async/448563.36528c8104.js";

const ACCESSIBILITY_EDITS: &[(&str, &str)] = &[(
    r#"if(!t(m))return"unavailable";let n="897510644",r=t(p.X,n)??(0,c.u0)(n);"#,
    concat!(
        "if(!t(m)){switch(e){",
        r#"case"focusCompletedResponses":case"highContrast":case"readingFocus":"#,
        r#"case"plainLanguageReplies":case"explainSelection":break;default:return"unavailable"}"#,
        "const{authLoading,authMethod,requiresAuth}=t(l.PO);",
        r#"if(authLoading||!("apikey"===authMethod||null==authMethod&&!1===requiresAuth)"#,
        r#"||"darwin"!==(0,n("gbzJ").$M)()||"allowed"!==t(n("OFP1").VJ).status)return"unavailable"}"#,
        r#"let configKey="897510644",r=t(p.X,configKey)??(0,c.u0)(configKey);"#,
    ),
)];

/// 只为已有本机 Codex 访问权限的模式补足五项无障碍设置。
pub(crate) fn add_replacements(
    archive: &Archive,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    archive.add_javascript_edits(ACCESSIBILITY_STATE, ACCESSIBILITY_EDITS, replacements)
}
