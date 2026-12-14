//! 用桌面端已有的本地权限判定恢复 Spotlight 搜索与区域截图快捷键。

use anyhow::Result;

use crate::asar::Archive;
use crate::desktop_assets::{DesktopAssets, PublisherLayout};

macro_rules! publisher_edits {
    ($rollout:literal, $platform:literal, $screenshot:literal, $spotlight:literal, $policy:literal) => {
        &[(
            concat!(
                $spotlight,
                "=(0,",
                $rollout,
                r#".Zj)("3009531526"),"#,
                $screenshot,
                "=(0,",
                $rollout,
                r#".Zj)("983842163")"#,
            ),
            concat!(
                r#"localDesktopShortcuts="darwin"===(0,"#,
                $platform,
                r#".$M)()&&!i&&("apikey"===n||null==n&&!1===s)&&"allowed"==="#,
                $policy,
                ".status,",
                $spotlight,
                "=(0,",
                $rollout,
                r#".Zj)("3009531526")||localDesktopShortcuts,"#,
                $screenshot,
                "=(0,",
                $rollout,
                r#".Zj)("983842163")||localDesktopShortcuts"#,
            ),
        )]
    };
}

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
    assets: &DesktopAssets,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    let publisher = match assets.publisher_layout {
        PublisherLayout::Build38623 => publisher_edits!("eU", "ny", "eF", "eD", "B"),
        PublisherLayout::Build39845 => publisher_edits!("eF", "nb", "eU", "eD", "B"),
        PublisherLayout::Build40556 => publisher_edits!("eF", "nb", "eB", "eU", "q"),
    };
    archive.add_javascript_edits(assets.publisher, publisher, replacements)?;
    for (path, edits) in [
        (
            assets.keyboard_settings,
            keyboard_settings_edits!("m", "s", "M"),
        ),
        (
            assets.keyboard_and_pets_settings,
            keyboard_settings_edits!("f", "i", "S"),
        ),
    ] {
        archive.add_javascript_edits(path, edits, replacements)?;
    }
    Ok(())
}
