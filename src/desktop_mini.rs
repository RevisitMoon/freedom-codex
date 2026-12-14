//! 为 macOS 本机 Mini 恢复按需显示设置。

use anyhow::Result;

use crate::asar::Archive;
use crate::desktop_assets::{DesktopAssets, PublisherLayout};

const PETS_SETTINGS: &str = "webview/assets/async/877093.254850be83.js";

macro_rules! overlay_edits {
    ($pets:literal, $host:literal, $platform:literal, $observe:literal) => {
        &[
            (
                concat!("ep=(0,O.Ul)(", $pets, ".QZ),ef=(0,O.Ul)(", $host, ".Dc)"),
                concat!(
                    "ep=(0,O.Ul)(", $pets, ".QZ),",
                    r#"localMiniOnDemand="enabled"===ep&&"darwin"===(0,"#, $platform,
                    r#".$M)()&&"allowed"===B.status&&!i&&("apikey"===n||null==n&&!1===s),"#,
                    "ef=(0,O.Ul)(", $host, ".Dc)",
                ),
            ),
            (
                concat!(
                    r#"d||"loading"===ep||(0,"#, $observe, ".r)(m.appServices?.desktopApplication?",
                    r#".restoreOverlay({onDemandEnabled:M,petsEnabled:"enabled"===ep}))},[M,d,ep]"#,
                ),
                concat!(
                    r#"d&&!localMiniOnDemand||"loading"===ep||(0,"#, $observe,
                    ".r)(m.appServices?.desktopApplication?",
                    r#".restoreOverlay({onDemandEnabled:M||localMiniOnDemand,petsEnabled:"enabled"===ep}))},"#,
                    "[M,d,ep,localMiniOnDemand]",
                ),
            ),
        ]
    };
}

macro_rules! mini_settings_edits {
    ($loader:literal, $pets:literal, $rollout:literal, $search:literal, $copy:literal, $i18n:literal, $entries:literal, $shortcut:literal, $row:literal) => {
        &[
            (
                concat!(
                    $rollout, "=", $loader, r#"("OMIV"),"#,
                    $search, "=", $loader, r#"("jBHQ");let "#, $copy,
                    "=(0,", $i18n, ".YK)({createMini:",
                ),
                concat!(
                    $rollout, "=", $loader, r#"("OMIV"),"#,
                    $search, "=", $loader, r#"("jBHQ"),"#,
                    "miniAuth=", $loader, r#"("SPnB"),miniPlatform="#, $loader, r#"("XYHU");"#,
                    r#"function localMiniOnDemand(get){if("macOS"!==get(miniPlatform.IU)||!get("#,
                    $pets, r#".Yz)||"allowed"!==get(r.VJ).status)return false;"#,
                    r#"const{authLoading,authMethod,requiresAuth}=get(miniAuth.PO);"#,
                    r#"return !authLoading&&("apikey"===authMethod||null==authMethod&&!1===requiresAuth)}"#,
                    "let localMiniVisibility=(0,a.un)(h.u,({get:e})=>localMiniOnDemand(e)),",
                    $copy, "=(0,", $i18n, ".YK)({createMini:",
                ),
            ),
            (
                concat!("!e(", $rollout, ".RS)&&e(", $rollout, r#".JW,"2635985366")"#),
                concat!(
                    "(!e(", $rollout, ".RS)&&e(", $rollout,
                    r#".JW,"2635985366")||e(localMiniVisibility))"#,
                ),
            ),
            (
                concat!("!e(", $rollout, ".RS)&&e(", $search, r#".P,"2635985366")"#),
                concat!(
                    "(!e(", $rollout, ".RS)&&e(", $search,
                    r#".P,"2635985366")||e(localMiniVisibility))"#,
                ),
            ),
            (
                concat!("...r?[", $entries, ".customFolder]:[]];"),
                concat!(
                    "...r?[", $entries, ".customFolder]:[],",
                    "...e(localMiniVisibility)?[", $entries, ".visibility]:[]];",
                ),
            ),
            (
                concat!(",fA:C,iI:", $shortcut, ",lp:", $row, "})"),
                concat!(",fA:C,iI:", $shortcut, ",lp:", $row, ",localMiniVisibility})"),
            ),
        ]
    };
}

const LEGACY_PETS_LAYOUT: &[(&str, &str)] = &[
    (
        concat!(
            "function eP(){let e,t=(0,n.c)(1);return t[0]===Symbol.for(",
            r#""react.memo_cache_sentinel")?(e=(0,s.jsx)(ez.P,"#,
        ),
        concat!(
            "function legacyMiniVisibility(){return(0,a.Ul)(i.localMiniVisibility)",
            "?(0,s.jsx)(e1,{rowOnly:!0}):null}",
            "function eP(){let e,t=(0,n.c)(1);return t[0]===Symbol.for(",
            r#""react.memo_cache_sentinel")?(e=(0,s.jsxs)(ez.P,"#,
        ),
    ),
    (
        r#"title:(0,s.jsx)(eR.s,{slug:"pets"}),children:(0,s.jsx)(eO,{})"#,
        r#"title:(0,s.jsx)(eR.s,{slug:"pets"}),children:[(0,s.jsx)(legacyMiniVisibility,{}),(0,s.jsx)(eO,{})]"#,
    ),
    (
        "function e1(){let e,t,l,o,c,d,u=(0,n.c)(11),m=(0,a.gh)(F.u)",
        "function e1({rowOnly}){let e,t,l,o,c,d,u=(0,n.c)(11),m=(0,a.gh)(F.u)",
    ),
    (
        "u[9]=o,u[10]=d):d=u[10],d}function e2()",
        "u[9]=o,u[10]=d):d=u[10],rowOnly?o:d}function e2()",
    ),
];

/// 本机回退随宠物能力和授权就绪，原版条件仍随 Statsig 初始化。
pub(crate) fn add_replacements(
    archive: &Archive,
    assets: &DesktopAssets,
    replacements: &mut Vec<(String, Vec<u8>)>,
) -> Result<()> {
    let overlay: &[(&str, &str)] = match assets.publisher_layout {
        PublisherLayout::Build38623 => overlay_edits!("ci", "nN", "ny", "nI"),
        PublisherLayout::Build39845 => overlay_edits!("cl", "nL", "nb", "n_"),
        PublisherLayout::Build40556 => &[
            (
                "ef=(0,O.Ul)(cl.QZ),em=(0,O.Ul)(nL.Dc)",
                concat!(
                    "ef=(0,O.Ul)(cl.QZ),",
                    r#"localMiniOnDemand="enabled"===ef&&"darwin"===(0,nb.$M)()&&"allowed"===q.status&&!i&&("apikey"===n||null==n&&!1===s),"#,
                    "em=(0,O.Ul)(nL.Dc)",
                ),
            ),
            (
                r#"u||"loading"===ef||(0,n_.r)(m.appServices?.desktopApplication?.restoreOverlay({onDemandEnabled:N,petsEnabled:"enabled"===ef}))},[N,u,ef]"#,
                concat!(
                    r#"u&&!localMiniOnDemand||"loading"===ef||(0,n_.r)(m.appServices?.desktopApplication?."#,
                    r#"restoreOverlay({onDemandEnabled:N||localMiniOnDemand,petsEnabled:"enabled"===ef}))},[N,u,ef,localMiniOnDemand]"#,
                ),
            ),
        ],
    };
    archive.add_javascript_edits(assets.publisher, overlay, replacements)?;
    for (path, edits) in [
        (
            PETS_SETTINGS,
            mini_settings_edits!("l", "g", "x", "v", "y", "n", "b", "w", "A"),
        ),
        (
            assets.keyboard_and_pets_settings,
            mini_settings_edits!("i", "f", "y", "b", "w", "o", "v", "_", "k"),
        ),
    ] {
        archive.add_javascript_edits(path, edits, replacements)?;
    }
    archive.add_javascript_edits(PETS_SETTINGS, LEGACY_PETS_LAYOUT, replacements)
}
