//! 用桌面端已有的本地权限判定恢复 Spotlight 搜索与区域截图快捷键。

use anyhow::Result;

use crate::asar::Archive;

const FEATURE_PUBLISHER: &str = "webview/assets/async/925098.35be929f0b.js";

macro_rules! keyboard_settings_edits {
    ($capabilities:literal, $loader:literal, $rollout:literal) => {
        &[
            (
                concat!("let t=e(", $capabilities, ".Wi);return "),
                concat!(
                    "let t=e(", $capabilities, ".Wi),",
                    "{authLoading,authMethod,requiresAuth}=e(", $loader, r#"("SPnB").PO),"#,
                    r#"localDesktopShortcuts=t.codexLocal&&!authLoading&&("apikey"===authMethod||null==authMethod&&!1===requiresAuth);return "#,
                ),
            ),
            (
                concat!(r#""macOS"===e(u.IU)&&e("#, $rollout, r#".JW,"983842163")"#),
                concat!(r#""macOS"===e(u.IU)&&(e("#, $rollout, r#".JW,"983842163")||localDesktopShortcuts)"#),
            ),
            (
                concat!("e(", $rollout, r#".JW,"3009531526")"#),
                concat!("(e(", $rollout, r#".JW,"3009531526")||("macOS"===e(u.IU)&&localDesktopShortcuts))"#),
            ),
        ]
    };
}

/// 仅在已有本地 Codex 访问权限时补足桌面功能开关。
pub(crate) fn add_replacements(
    archive: &Archive,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    archive.add_javascript_edits(
        FEATURE_PUBLISHER,
        &[(
            r#"eD=(0,eU.Zj)("3009531526"),eF=(0,eU.Zj)("983842163")"#,
            concat!(
                r#"localDesktopShortcuts="darwin"===(0,ny.$M)()&&!i&&("apikey"===n||null==n&&!1===s)&&"allowed"===B.status,"#,
                r#"eD=(0,eU.Zj)("3009531526")||localDesktopShortcuts,"#,
                r#"eF=(0,eU.Zj)("983842163")||localDesktopShortcuts"#,
            ),
        )],
        replacements,
    )?;
    for (path, edits) in [
        (
            "webview/assets/async/323384.4bf0868370.js",
            keyboard_settings_edits!("m", "s", "M"),
        ),
        (
            "webview/assets/async/905476.459162c504.js",
            keyboard_settings_edits!("f", "i", "S"),
        ),
    ] {
        archive.add_javascript_edits(path, edits, replacements)?;
    }
    Ok(())
}
